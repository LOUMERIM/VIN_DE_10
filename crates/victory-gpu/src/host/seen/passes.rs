//! Diagnostics (`VICTORY_SEEN_PASSES=<frame>,<asked>,<file>`: from that frame
//! on, into that file; off by default): what chosen passes leave in their
//! textures. `<asked>` is a compute shader and the textures to look at, by
//! width, height and format as the host made them, and more such after a space:
//! `52a86f2c41d1882b:160x640f35 495c6013589afd60:768x432f61+48x27f62`. At the
//! end of a list that ran one of the shaders, every texture of its shapes that
//! the list has used is copied (the first level, whole), and written down once
//! the card is done. Where a frame shows something wrong, the first pass that
//! left something else than in the frames around it is where it began.
//!
//! A look is sixteen dwords, little endian: `PASS`, the title's frame, the
//! list (its address), the shader (two), width, height, format, bytes a row,
//! rows, the texture (its address), its state, when the card was there (its
//! clock, two), and two free; then the rows.

use std::io::Write;

use super::*;

/// The memory the copies are read in, taken in turn; the clock's places.
const ROOM: u64 = 192 << 20;
const TIMES: usize = 4096;
/// Frames after which a list that did not run will not.
const AFTER: u64 = 40;
const COPY_SOURCE: u32 = 0x800;

/// Width, height and format of a texture.
type Shape = (u64, u32, i32);

struct Asked {
    from: u64,
    passes: Vec<(u64, Vec<Shape>)>,
    file: String,
}

fn parsed(text: &str) -> Option<Asked> {
    let (from, rest) = text.split_once(',')?;
    let (passes, file) = rest.split_once(',')?;
    let shape = |text: &str| -> Option<Shape> {
        let (width, rest) = text.trim().split_once('x')?;
        let (height, format) = rest.split_once('f')?;
        Some((width.parse().ok()?, height.parse().ok()?, format.parse().ok()?))
    };
    let pass = |text: &str| -> Option<(u64, Vec<Shape>)> {
        let (shader, shapes) = text.split_once(':')?;
        Some((u64::from_str_radix(shader.trim(), 16).ok()?, shapes.split('+').map(shape).collect::<Option<_>>()?))
    };
    Some(Asked {
        from: from.trim().parse().ok()?,
        passes: passes.split_whitespace().map(pass).collect::<Option<_>>()?,
        file: file.trim().to_string(),
    })
}

fn asked() -> Option<&'static Asked> {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let text = std::env::var("VICTORY_SEEN_PASSES").ok()?;
            let asked = parsed(&text);
            if asked.is_none() {
                tracing::warn!("seen-passes: not understood: {text}");
            }
            asked
        })
        .as_ref()
}

fn on() -> Option<&'static Asked> {
    asked().filter(|a| crate::queue::presented() >= a.from)
}

struct Ring {
    back: ID3D12Resource,
    data: usize,
    clock: ID3D12QueryHeap,
    times: ID3D12Resource,
    time: usize,
}

fn ring() -> Option<&'static Ring> {
    static RING: OnceLock<Option<Ring>> = OnceLock::new();
    RING.get_or_init(|| {
        let host = host()?;
        let (back, data) = host.shared_buffer(ROOM)?;
        let (times, time) = host.shared_buffer((TIMES * 8) as u64)?;
        let desc = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: TIMES as u32, NodeMask: 0 };
        let mut clock: Option<ID3D12QueryHeap> = None;
        // SAFETY: a live device and a valid description.
        unsafe { host.device.CreateQueryHeap(&desc, &mut clock) }.ok()?;
        Some(Ring { back, data: data as usize, clock: clock?, times, time: time as usize })
    })
    .as_ref()
}

struct Look {
    frame: u64,
    /// Its record, but for the clock.
    head: [u32; 16],
    /// Its bytes, and where they begin: counted from the start of the run.
    at: u64,
    bytes: u64,
    time: usize,
}

#[derive(Default)]
struct Looks {
    /// The asked passes each open list ran, by their place in what was asked.
    ran: HashMap<usize, Vec<usize>>,
    waiting: VecDeque<Look>,
    next: u64,
    taken: usize,
    file: Option<std::io::BufWriter<std::fs::File>>,
    refused: bool,
    /// Looks not taken for want of room.
    full: u64,
}

static LOOKS: Mutex<Option<Looks>> = Mutex::new(None);

fn key(list: &HostList) -> usize {
    std::ptr::from_ref(&list.list) as usize
}

/// Where the next `bytes` go, when the oldest still in use begin at `oldest`:
/// in one piece, and not over them.
fn place(next: u64, bytes: u64, oldest: Option<u64>) -> Option<u64> {
    let mut at = next.next_multiple_of(512);
    if at % ROOM + bytes > ROOM {
        at = at.next_multiple_of(ROOM);
    }
    (bytes <= ROOM && at + bytes <= oldest.unwrap_or(at) + ROOM).then_some(at)
}

/// A dispatch of the program of this name was recorded in `list`.
pub(crate) fn ran(list: &HostList, name: &str) {
    let Some(asked) = on() else { return };
    let Some(which) = asked.passes.iter().position(|p| name.contains(&format!("{:016x}", p.0))) else { return };
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let ran = looks.get_or_insert_default().ran.entry(key(list)).or_default();
    if !ran.contains(&which) {
        ran.push(which);
    }
}

/// `list` is about to be closed.
pub(crate) fn close(list: &HostList) {
    let Some(asked) = asked() else { return };
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(looks) = looks.as_mut() else { return };
    let Some(ran) = looks.ran.remove(&key(list)) else { return };
    let (Some(host), Some(ring)) = (host(), ring()) else { return };
    let used: Vec<(u32, Arc<crate::resource::HostTexture>)> = {
        let states = list.states.lock().unwrap_or_else(|e| e.into_inner());
        states.values().map(|s| (s.1, s.2.clone())).collect()
    };
    for (state, copy) in used {
        // SAFETY: a live texture.
        let desc = unsafe { copy.texture.GetDesc() };
        let shape = (desc.Width, desc.Height, desc.Format.0);
        let Some(&which) = ran.iter().find(|&&p| asked.passes[p].1.contains(&shape)) else { continue };
        let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let (mut rows, mut bytes) = (0u32, 0u64);
        // SAFETY: a valid description, and places for the answers.
        unsafe {
            host.device.GetCopyableFootprints(&desc, 0, 1, 0, Some(&mut footprint), Some(&mut rows), None, Some(&mut bytes));
        }
        let pitch = footprint.Footprint.RowPitch;
        // (The last row is counted without what fills it up.)
        let bytes = bytes.max(u64::from(pitch) * u64::from(rows));
        let oldest = looks.waiting.front().map(|l| l.at);
        let Some(at) = place(looks.next, bytes, oldest).filter(|_| looks.waiting.len() < TIMES) else {
            looks.full += 1;
            continue;
        };
        looks.next = at + bytes;
        let time = looks.taken % TIMES;
        looks.taken += 1;
        footprint.Offset = at % ROOM;
        let to = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer; the location never releases it.
            pResource: unsafe { std::mem::transmute_copy(&ring.back) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as above.
            pResource: unsafe { std::mem::transmute_copy(&copy.texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let states = |a: u32, b: u32| transition(&copy.texture, D3D12_RESOURCE_STATES(a as i32), D3D12_RESOURCE_STATES(b as i32));
        // SAFETY: an open list in which the texture is in `state`; the places
        // are inside the buffers and the heap, and the look that had them was
        // read.
        unsafe {
            ((ring.time + 8 * time) as *mut u64).write_volatile(0);
            if state != COPY_SOURCE {
                list.list.ResourceBarrier(&[states(state, COPY_SOURCE)]);
            }
            list.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            if state != COPY_SOURCE {
                list.list.ResourceBarrier(&[states(COPY_SOURCE, state)]);
            }
            list.list.EndQuery(&ring.clock, D3D12_QUERY_TYPE_TIMESTAMP, time as u32);
            list.list.ResolveQueryData(&ring.clock, D3D12_QUERY_TYPE_TIMESTAMP, time as u32, 1, &ring.times, (8 * time) as u64);
        }
        let shader = asked.passes[which].0;
        let frame = crate::frame::current();
        let head = [
            0x5353_4150,
            frame as u32,
            (key(list) >> 4) as u32,
            shader as u32,
            (shader >> 32) as u32,
            desc.Width as u32,
            desc.Height,
            desc.Format.0 as u32,
            pitch,
            rows,
            (Arc::as_ptr(&copy) as usize >> 4) as u32,
            state,
            0,
            0,
            0,
            0,
        ];
        looks.waiting.push_back(Look { frame, head, at, bytes: u64::from(pitch) * u64::from(rows), time });
    }
}

/// Writes down the looks the card took.
pub(crate) fn tell() {
    let Some(asked) = asked() else { return };
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(looks) = looks.as_mut() else { return };
    if looks.waiting.is_empty() {
        return;
    }
    let Some(ring) = ring() else { return };
    let now = crate::frame::current();
    if looks.full > 0 {
        tracing::info!("seen-passes: {} looks not taken for want of room", std::mem::take(&mut looks.full));
    }
    if looks.file.is_none() && !looks.refused {
        match std::fs::File::create(&asked.file) {
            Ok(file) => looks.file = Some(std::io::BufWriter::with_capacity(4 << 20, file)),
            Err(error) => {
                tracing::warn!(%error, "seen-passes: no file to write to");
                looks.refused = true;
            }
        }
    }
    let mut wrote = false;
    while let Some(look) = looks.waiting.front() {
        // SAFETY: inside the mapping.
        let when = unsafe { ((ring.time + 8 * look.time) as *const u64).read_volatile() };
        // (A frame more than the clock says, for the copy beside it.)
        if look.frame + 1 >= now || when == 0 && look.frame + AFTER > now {
            break;
        }
        let Some(mut look) = looks.waiting.pop_front() else { break };
        let Some(file) = looks.file.as_mut().filter(|_| when != 0) else { continue };
        (look.head[12], look.head[13]) = (when as u32, (when >> 32) as u32);
        let head: Vec<u8> = look.head.iter().flat_map(|w| w.to_le_bytes()).collect();
        // SAFETY: inside the mapping; the card is done with it.
        let rows = unsafe { std::slice::from_raw_parts((ring.data + (look.at % ROOM) as usize) as *const u8, look.bytes as usize) };
        // (Diagnostics: what cannot be written is missing from the file.)
        let _ = file.write_all(&head).and_then(|()| file.write_all(rows));
        wrote = true;
    }
    if wrote && let Some(file) = looks.file.as_mut() {
        // (A run is closed from outside: what is in the buffer would be lost.)
        let _ = file.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_and_the_shapes_of_their_textures_are_read() {
        let asked = parsed("8000,52a86f2c41d1882b:160x640f35 495c6013589afd60:768x432f61+48x27f62,D:\\a, b.bin").unwrap();
        assert_eq!((asked.from, asked.file.as_str()), (8000, "D:\\a, b.bin"));
        assert_eq!(asked.passes[0], (0x52a8_6f2c_41d1_882b, vec![(160, 640, 35)]));
        assert_eq!(asked.passes[1], (0x495c_6013_589a_fd60, vec![(768, 432, 61), (48, 27, 62)]));
        assert!(parsed("8000,52a86f2c41d1882b,D:\\a.bin").is_none());
    }

    #[test]
    fn a_look_goes_in_one_piece_and_not_over_one_still_in_use() {
        assert_eq!(place(0, 100, None), Some(0));
        assert_eq!(place(100, 100, Some(0)), Some(512));
        // Not across the end.
        assert_eq!(place(ROOM - 512, 1024, Some(ROOM - 512)), Some(ROOM));
        // Nor over the oldest.
        assert_eq!(place(ROOM - 512, 1024, Some(0)), None);
        assert_eq!(place(ROOM, 1024, Some(1024)), Some(ROOM));
        assert_eq!(place(ROOM, 1025, Some(1024)), None);
        assert_eq!(place(0, ROOM + 1, None), None);
    }
}
