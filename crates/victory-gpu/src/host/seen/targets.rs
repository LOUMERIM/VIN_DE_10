//! Diagnostics (`VICTORY_SEEN_TARGETS=<frame>,<pixel shader>,<file>`: from that
//! frame on, into that file; off by default): what stands in the render targets
//! of the draws with that pixel shader: in the first at the end of every list
//! that paints it, in the first, the fifth and the sixth at the end of every
//! list that touches one of the last two, and in the others at the end of the
//! list with those draws. Where a frame shows something wrong, the list after
//! which it is gone from them stands out beside the same list of the frames
//! around it.
//!
//! A frame in which that list leaves far fewer texels of the types 5 and 26 in
//! the first target than the frame before has its first four targets written
//! to `<file>.img`, and so have the two frames beside it: eight dwords
//! (`PICT`, which target, the title's frame, bytes a row, rows, three free),
//! then the rows.
//!
//! A look is 128 dwords, little endian: `TRGS`, what it is (1: a look at a
//! list's end; 2: the target is cleared here; 3: the first draw with that
//! shader in a list), the title's frame, the list (its address), which target
//! (from 0 on), when the card was there (its clock, two dwords), its state,
//! how many texels are all ones, how many all zeros, the sums of the four
//! channels, a hash, and one free; then how many texels have each value of
//! alpha's low five bits; then, by parts of the picture (16 across, 9 down;
//! two to a dword), how many are neither ones nor zeros; then zeros.

use std::io::Write;

use super::*;

/// Looks on their way at a time, the most bytes of one, and the clock's.
const LOOKS: usize = 224;
const BYTES: usize = 3072 * 512;
/// Frames after which a list that did not run will not.
const AFTER: u64 = 40;
const COPY_SOURCE: u32 = 0x800;
/// The states a list paints a target in: as a target, or by unordered access.
const PAINTED: u32 = 0x4 | 0x8;
const WORDS: usize = 128;

struct Asked {
    from: u64,
    file: String,
    shader: u64,
}

fn asked() -> Option<&'static Asked> {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let text = std::env::var("VICTORY_SEEN_TARGETS").ok()?;
            let mut parts = text.split(',');
            let (from, shader, file) = (parts.next()?, parts.next()?, parts.next()?);
            Some(Asked {
                from: from.trim().parse().ok()?,
                file: file.trim().to_string(),
                shader: u64::from_str_radix(shader.trim(), 16).ok()?,
            })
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
        let (back, data) = host.shared_buffer((LOOKS * BYTES) as u64)?;
        let (times, time) = host.shared_buffer((LOOKS * 8) as u64)?;
        let desc = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: LOOKS as u32, NodeMask: 0 };
        let mut clock: Option<ID3D12QueryHeap> = None;
        // SAFETY: a live device and a valid description.
        unsafe { host.device.CreateQueryHeap(&desc, &mut clock) }.ok()?;
        Some(Ring { back, data: data as usize, clock: clock?, times, time: time as usize })
    })
    .as_ref()
}

struct Look {
    kind: u32,
    frame: u64,
    list: usize,
    which: u32,
    state: u32,
    slot: usize,
    /// Its rows' bytes, and how many (none: only when it was).
    size: (usize, usize),
    /// Of the list with the draws.
    ours: bool,
}

#[derive(Default)]
struct Looks {
    /// The targets, by their host textures: which each is.
    watched: Vec<(usize, u32)>,
    /// The lists that drew with the shader since they were begun.
    drew: std::collections::HashSet<usize>,
    waiting: VecDeque<Look>,
    next: usize,
    file: Option<std::io::BufWriter<std::fs::File>>,
    refused: bool,
    /// Looks not taken for want of a place.
    full: u64,
    /// The last frame's pictures, while they are not asked for; how many
    /// texels of the types looked for it had; of how many frames more the
    /// pictures are written.
    last: Vec<([u32; 8], Vec<u8>)>,
    types: u32,
    left: u32,
}

static LOOKS_NOW: Mutex<Option<Looks>> = Mutex::new(None);

fn key(list: &HostList) -> usize {
    std::ptr::from_ref(&list.list) as usize
}

impl Looks {
    /// A picture of the list with the draws was read: written if its frame, the
    /// one before or the one after has far fewer texels of the types looked
    /// for than the frame before it, `types` of them if it is the first target.
    fn picture(&mut self, asked: &Asked, look: &Look, types: u32, texels: &[u8]) {
        let head = [0x5443_4950, look.which, look.frame as u32, look.size.0 as u32, look.size.1 as u32, 0, 0, 0];
        let mut out = Vec::new();
        if look.which == 0 {
            let fewer = self.types > 400 && u64::from(types) * 10 < u64::from(self.types) * 6;
            self.types = types;
            let last = std::mem::take(&mut self.last);
            if fewer {
                out = last;
                self.left = 2;
            } else {
                self.left = self.left.saturating_sub(1);
            }
        }
        if self.left > 0 {
            out.push((head, texels.to_vec()));
        } else {
            self.last.push((head, texels.to_vec()));
        }
        if out.is_empty() {
            return;
        }
        let file = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}.img", asked.file));
        let Ok(mut file) = file.inspect_err(|error| tracing::warn!(%error, "seen-targets: no file for the pictures")) else {
            return;
        };
        // (Diagnostics: what cannot be written is missing from the file.)
        for (head, rows) in out {
            let head: Vec<u8> = head.iter().flat_map(|w| w.to_le_bytes()).collect();
            let _ = file.write_all(&head).and_then(|()| file.write_all(&rows));
        }
    }

    /// Notes when the card comes here in `list`: the place of it.
    fn when(&mut self, list: &HostList, ring: &Ring) -> Option<usize> {
        if self.waiting.len() >= LOOKS {
            self.full += 1;
            return None;
        }
        let slot = self.next % LOOKS;
        self.next += 1;
        // SAFETY: an open list; the slot is inside the heap, the buffer and
        // its mapping, and the look that had it was read.
        unsafe {
            ((ring.time + 8 * slot) as *mut u64).write_volatile(0);
            list.list.EndQuery(&ring.clock, D3D12_QUERY_TYPE_TIMESTAMP, slot as u32);
            list.list.ResolveQueryData(&ring.clock, D3D12_QUERY_TYPE_TIMESTAMP, slot as u32, 1, &ring.times, (8 * slot) as u64);
        }
        Some(slot)
    }
}

/// A draw of `pipeline` into `targets` (the title's textures) is about to be
/// recorded in `list`.
pub(crate) fn drew(list: &HostList, pipeline: crate::object::This, targets: &[usize]) {
    let Some(asked) = on() else { return };
    if targets.len() < 6 || crate::pipeline::named(pipeline).is_none_or(|n| n.0 != asked.shader) {
        return;
    }
    let Some(ring) = ring() else { return };
    let mut looks = LOOKS_NOW.lock().unwrap_or_else(|e| e.into_inner());
    let looks = looks.get_or_insert_default();
    let found: Vec<(usize, u32)> = (0..6usize)
        .filter_map(|k| Some((Arc::as_ptr(&crate::resource::host_copy(targets[k] as crate::object::This)?) as usize, k as u32)))
        .collect();
    if looks.watched != found {
        tracing::info!("seen-targets {found:x?}");
        looks.watched = found;
    }
    if looks.drew.insert(key(list))
        && let Some(slot) = looks.when(list, ring)
    {
        looks.waiting.push_back(Look {
            kind: 3,
            frame: crate::frame::current(),
            list: key(list),
            which: 4,
            state: 0,
            slot,
            size: (0, 0),
            ours: true,
        });
    }
}

/// The title clears `resource` in `list`.
pub(crate) fn cleared(list: &HostList, resource: crate::object::This) {
    let (Some(_), Some(copy)) = (on(), crate::resource::host_copy(resource)) else { return };
    let mut looks = LOOKS_NOW.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(looks), Some(ring)) = (looks.as_mut(), ring()) else { return };
    let of = Arc::as_ptr(&copy) as usize;
    let Some(&(_, which)) = looks.watched.iter().find(|w| w.0 == of) else { return };
    if let Some(slot) = looks.when(list, ring) {
        looks.waiting.push_back(Look { kind: 2, frame: crate::frame::current(), list: key(list), which, state: 0, slot, size: (0, 0), ours: false });
    }
}

/// `list` is about to be closed.
pub(crate) fn close(list: &HostList) {
    if on().is_none() {
        return;
    }
    let mut looks = LOOKS_NOW.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(looks), Some(ring)) = (looks.as_mut(), ring()) else { return };
    let ours = looks.drew.remove(&key(list));
    let mut here: Vec<(u32, u32, Arc<crate::resource::HostTexture>)> = {
        let states = list.states.lock().unwrap_or_else(|e| e.into_inner());
        looks.watched.iter().filter_map(|&(of, which)| states.get(&of).map(|s| (which, s.1, s.2.clone()))).collect()
    };
    let touches = here.iter().any(|h| h.0 >= 4);
    here.retain(|h| match h.0 {
        0 => touches || h.1 & PAINTED != 0,
        1..=3 => ours,
        _ => true,
    });
    here.sort_unstable_by_key(|h| h.0);
    for (which, state, copy) in here {
        // SAFETY: a live texture.
        let desc = unsafe { copy.texture.GetDesc() };
        let (width, height) = (desc.Width as usize, desc.Height as usize);
        let pitch = (4 * width).next_multiple_of(256);
        if pitch * height > BYTES {
            continue;
        }
        let Some(slot) = looks.when(list, ring) else { continue };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: a borrowed pointer; the location never releases it.
            pResource: unsafe { std::mem::transmute_copy(&ring.back) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: (slot * BYTES) as u64,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        Width: width as u32,
                        Height: height as u32,
                        Depth: 1,
                        RowPitch: pitch as u32,
                    },
                },
            },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as above.
            pResource: unsafe { std::mem::transmute_copy(&copy.texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let states = |a: u32, b: u32| transition(&copy.texture, D3D12_RESOURCE_STATES(a as i32), D3D12_RESOURCE_STATES(b as i32));
        // SAFETY: an open list in which the texture is in `state`; the place
        // is inside the buffer.
        unsafe {
            if state != COPY_SOURCE {
                list.list.ResourceBarrier(&[states(state, COPY_SOURCE)]);
            }
            list.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            if state != COPY_SOURCE {
                list.list.ResourceBarrier(&[states(COPY_SOURCE, state)]);
            }
        }
        looks.waiting.push_back(Look {
            kind: 1,
            frame: crate::frame::current(),
            list: key(list),
            which,
            state,
            slot,
            size: (pitch, height),
            ours,
        });
    }
}

/// What a look's texels say: the dwords from the ninth on.
fn told(texels: &[u8], pitch: usize) -> [u32; WORDS - 8] {
    let mut out = [0u32; WORDS - 8];
    let height = texels.len() / pitch.max(1);
    let mut hash = 0u32;
    for (y, row) in texels.chunks_exact(pitch).enumerate() {
        for (x, t) in row.chunks_exact(4).enumerate() {
            let word = u32::from_le_bytes([t[0], t[1], t[2], t[3]]);
            out[0] += u32::from(word == u32::MAX);
            out[1] += u32::from(word == 0);
            for (sum, &c) in out[2..6].iter_mut().zip(t) {
                *sum += u32::from(c);
            }
            hash = hash.rotate_left(5) ^ word.wrapping_mul(0x9e37_79b1);
            out[8 + usize::from(t[3] & 31)] += 1;
            if word != 0 && word != u32::MAX {
                let part = y * 9 / height * 16 + x * 64 / pitch;
                out[40 + part / 2] += 1 << (16 * (part % 2));
            }
        }
    }
    out[6] = hash;
    out
}

/// Writes down the looks the card took.
pub(crate) fn tell() {
    let Some(asked) = asked() else { return };
    let mut looks = LOOKS_NOW.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(looks), Some(ring)) = (looks.as_mut(), ring()) else { return };
    let now = crate::frame::current();
    let mut out = Vec::new();
    while let Some(look) = looks.waiting.front() {
        // SAFETY: inside the mapping.
        let at = unsafe { ((ring.time + 8 * look.slot) as *const u64).read_volatile() };
        // (A frame longer than it takes for what was copied before the clock
        // was asked to be there.)
        if look.frame + 1 >= now || at == 0 && look.frame + AFTER > now {
            break;
        }
        let Some(look) = looks.waiting.pop_front() else { break };
        let mut words = [0u32; WORDS];
        words[..8].copy_from_slice(&[
            0x5347_5254,
            look.kind,
            look.frame as u32,
            (look.list >> 4) as u32,
            look.which,
            at as u32,
            (at >> 32) as u32,
            look.state,
        ]);
        if look.size.0 > 0 && at != 0 {
            // SAFETY: inside the mapping; the card is done with it.
            let texels = unsafe { std::slice::from_raw_parts((ring.data + look.slot * BYTES) as *const u8, look.size.0 * look.size.1) };
            words[8..].copy_from_slice(&told(texels, look.size.0));
            if look.ours && look.which < 4 {
                looks.picture(asked, &look, words[16 + 5] + words[16 + 26], texels);
            }
        }
        words.iter().for_each(|w| out.extend_from_slice(&w.to_le_bytes()));
    }
    if looks.full > 0 {
        tracing::info!("seen-targets: {} looks not taken for want of room", std::mem::take(&mut looks.full));
    }
    if out.is_empty() || looks.refused {
        return;
    }
    if looks.file.is_none() {
        match std::fs::File::create(&asked.file) {
            Ok(file) => looks.file = Some(std::io::BufWriter::with_capacity(1 << 20, file)),
            Err(error) => {
                tracing::warn!(%error, "seen-targets: no file to write to");
                looks.refused = true;
                return;
            }
        }
    }
    if let Some(file) = looks.file.as_mut() {
        let _ = file.write_all(&out);
        // (A run is closed from outside: what is in the buffer would be lost.)
        let _ = file.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texels_are_counted_by_what_they_hold_and_where() {
        // Two rows of 32 texels: ones, but for a zero and one with alpha 5.
        let mut texels = vec![0xffu8; 256];
        texels[0..4].copy_from_slice(&[0; 4]);
        texels[252..256].copy_from_slice(&[1, 2, 3, 5]);
        let out = told(&texels, 128);
        assert_eq!((out[0], out[1]), (62, 1));
        assert_eq!(out[2..6], [62 * 255 + 1, 62 * 255 + 2, 62 * 255 + 3, 62 * 255 + 5]);
        assert_eq!((out[8], out[8 + 5], out[8 + 31]), (1, 1, 62));
        // (The last part of the row that is the fifth of nine.)
        assert_eq!(out[40 + (4 * 16 + 15) / 2], 1 << 16);
        assert_eq!(out[40..].iter().sum::<u32>(), 1 << 16);
    }
}
