//! What the generator is given, kept on disk so that its pictures can be made
//! again without the title (`mvfg::tests::replay`), while its rules are worked
//! on. With diagnostics only.
//!
//! `VICTORY_MVFG_KEEP=<second>,<second>,...,<folder>`: from each of those
//! seconds of the process on, [`FRAMES`] of the title's frames, one file each
//! (`<second>-<n>.bin`): [`HEAD`] words, then the rows of the picture, the
//! depth and the motion vectors. They are the title's: never in the repository.

use super::*;
use std::path::PathBuf;

/// Frames kept from each second on: about half a second of them.
const FRAMES: u32 = 10;
/// Generations after which the list of one has surely run.
const AFTER: u64 = 20;
/// Words before the rows. For each of the three textures: width, height,
/// format, bytes a row, where its rows begin (from the first texture's), and
/// their bytes; then the render size, the vectors' scale, the planes, whether
/// the depth is inverted, whether the history was dropped, whether there is a
/// camera, its 16 numbers and whether the interface is apart.
pub(super) const HEAD: usize = 48;

struct Asked {
    seconds: Vec<f64>,
    folder: PathBuf,
}

fn parse(text: &str) -> Option<Asked> {
    let (seconds, folder) = text.rsplit_once(',')?;
    let seconds = seconds.split(',').map(|s| s.trim().parse().ok()).collect::<Option<Vec<f64>>>()?;
    Some(Asked { seconds, folder: PathBuf::from(folder.trim()) })
}

/// Seconds since the process began.
fn second() -> f64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let [mut created, mut other, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: plain queries of our own process and the clock.
    let now = unsafe {
        let _ = GetProcessTimes(GetCurrentProcess(), &mut created, &mut other, &mut kernel, &mut user);
        GetSystemTimePreciseAsFileTime()
    };
    let ticks = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    ticks(now).saturating_sub(ticks(created)) as f64 / 1e7
}

/// A frame whose copies the card has not made yet.
struct Waiting {
    buffer: ID3D12Resource,
    at: usize,
    bytes: usize,
    head: [u32; HEAD],
    file: PathBuf,
    made: u64,
}

#[derive(Default)]
struct State {
    generations: u64,
    /// The mark being kept, and how many of its frames are.
    mark: usize,
    kept: u32,
    waiting: Vec<Waiting>,
}

/// Records on `list` the copies of a generation's inputs (in the state
/// [`REST`]), if this is one to keep, and writes out those that have run.
///
/// # Safety
/// An open list that runs before 20 more generations do; live resources.
pub(super) unsafe fn keep(device: &ID3D12Device, list: &ID3D12GraphicsCommandList, inputs: [&ID3D12Resource; 3], f: &Frame) {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    static STATE: Mutex<Option<State>> = Mutex::new(None);
    let Some(asked) = ASKED.get_or_init(|| parse(&std::env::var("VICTORY_MVFG_KEEP").ok()?)) else {
        return;
    };
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = state.get_or_insert_default();
    state.generations += 1;
    let now = state.generations;
    while state.waiting.first().is_some_and(|w| w.made + AFTER <= now) {
        write(state.waiting.remove(0));
    }
    let Some(&from) = asked.seconds.get(state.mark) else {
        return;
    };
    let second = second();
    if second < from {
        return;
    }
    // (A second long past, as after a pause: its frames would be others.)
    if state.kept == FRAMES || (state.kept == 0 && second > from + 2.0) {
        state.mark += 1;
        state.kept = 0;
        return;
    }
    let file = asked.folder.join(format!("{from}-{}.bin", state.kept));
    state.kept += 1;
    // SAFETY: the caller's.
    if let Some((buffer, at, bytes, head)) = unsafe { copies(device, list, inputs, f) } {
        state.waiting.push(Waiting { buffer, at, bytes, head, file, made: now });
    }
}

/// The copies' buffer, where it is mapped, its bytes, and what its file begins
/// with.
///
/// # Safety
/// As [`keep`].
unsafe fn copies(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    inputs: [&ID3D12Resource; 3],
    f: &Frame,
) -> Option<(ID3D12Resource, usize, usize, [u32; HEAD])> {
    let mut head = [0u32; HEAD];
    let mut end = 0u64;
    let mut places = [D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default(); 3];
    for (i, input) in inputs.iter().enumerate() {
        let mut bytes = 0;
        // SAFETY: a live resource; a plain query.
        let desc = unsafe { input.GetDesc() };
        // SAFETY: as above.
        unsafe { device.GetCopyableFootprints(&desc, 0, 1, end, Some(&mut places[i]), None, None, Some(&mut bytes)) };
        let rows = places[i].Footprint;
        let words = [rows.Width, rows.Height, desc.Format.0 as u32, rows.RowPitch, places[i].Offset as u32, bytes as u32];
        head[i * 6..i * 6 + 6].copy_from_slice(&words);
        end = (places[i].Offset + bytes).next_multiple_of(u64::from(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT));
    }
    let [sx, sy] = f.vectors_scale.map(f32::to_bits);
    let [near, far] = f.planes.map(f32::to_bits);
    let rest = [f.render[0], f.render[1], sx, sy, near, far, u32::from(f.depth_inverted), u32::from(f.reset)];
    head[18..26].copy_from_slice(&rest);
    head[26] = u32::from(f.camera.is_some());
    head[43] = u32::from(f.apart);
    for (word, x) in head[27..43].iter_mut().zip(f.camera.iter().flatten().flatten()) {
        *word = x.to_bits();
    }
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: end,
        Height: 1,
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..texture_desc([1, 1], DXGI_FORMAT_UNKNOWN, D3D12_RESOURCE_FLAG_NONE)
    };
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    let mut at = std::ptr::null_mut();
    let copied = D3D12_RESOURCE_STATE_COPY_SOURCE;
    // SAFETY: plain creation of a buffer, mapped for its life; an open list
    // and live resources in the states named.
    unsafe {
        device
            .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut made)
            .ok()?;
        let buffer = made?;
        buffer.Map(0, None, Some(&mut at)).ok()?;
        for (input, place) in inputs.into_iter().zip(places) {
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::ManuallyDrop::new(Some(buffer.clone())),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: place },
            };
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::ManuallyDrop::new(Some(input.clone())),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            list.ResourceBarrier(&[transition(input, REST, copied)]);
            list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            list.ResourceBarrier(&[transition(input, copied, REST)]);
            drop((std::mem::ManuallyDrop::into_inner(to.pResource), std::mem::ManuallyDrop::into_inner(from.pResource)));
        }
        Some((buffer, at as usize, end as usize, head))
    }
}

/// Writes a frame's file, on a thread of its own.
fn write(w: Waiting) {
    std::thread::spawn(move || {
        let head: Vec<u8> = w.head.iter().flat_map(|x| x.to_le_bytes()).collect();
        // SAFETY: the buffer's own mapped bytes; the list that wrote them has
        // run.
        let rows = unsafe { std::slice::from_raw_parts(w.at as *const u8, w.bytes) };
        let done = w.file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
            use std::io::Write;
            let mut file = std::fs::File::create(&w.file)?;
            file.write_all(&head)?;
            file.write_all(rows)
        });
        tracing::info!("the generator's inputs: {} ({done:?})", w.file.display());
        drop(w.buffer);
    });
}

#[cfg(test)]
#[test]
fn seconds_and_a_folder_are_read() {
    let asked = parse("353.5, 360,D:\\somewhere\\mvfg").unwrap();
    assert_eq!((asked.seconds, asked.folder), (vec![353.5, 360.0], PathBuf::from("D:\\somewhere\\mvfg")));
    assert!(parse("D:\\somewhere").is_none());
    assert!(parse("x,D:\\somewhere").is_none());
}
