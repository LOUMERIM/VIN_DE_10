//! Diagnostics (`VICTORY_SEEN_DRAWN=<frame>,<file>`: from that frame on, into
//! that file; off by default): how many primitives and pixels every draw made,
//! asked of the card around each (a pipeline statistics query). In a scene
//! that stands still each draw makes as many in every frame; in a frame where
//! an object loses a piece, the draw that lost it stands out, whatever kind of
//! draw it is, and one that made as many as ever was shaded with something
//! else.
//!
//! 32 bytes a draw, little endian: the title's frame, the pixels that passed
//! the depth test (and the pixel shader's, of one that drops some), the
//! program's number (told in the log with its name, `seen-drawn`) in the
//! high 12 bits and the draw's number in the list in the low 20, what the draw
//! was asked with (an indirect call's record, a direct one's numbers), the
//! primitives it was given, those it had left after clipping (all ones in
//! both: the list never ran), the pixels shaded, and the depth target, or with
//! none the first colour target (its address). Of a dispatch (its target is 0),
//! the threads that ran stand where a draw's primitives do.

use std::io::Write;

use super::*;

/// Queries, taken in turn: some frames of draws.
const QUERIES: usize = 1 << 17;
/// Answers read back, taken in turn: more than [`AFTER`] frames of draws.
const SLOTS: usize = 1 << 20;
/// A list takes so many at a time, and has them answered together.
const BLOCK: usize = 32;
/// An answer: eleven numbers of 8 bytes.
const BYTES: usize = 88;
/// Where the numbers of pixels that passed the depth test begin, 8 bytes each.
const PASSED: usize = BYTES * SLOTS;
/// Frames after which a frame's lists have surely run.
const AFTER: u64 = 40;

/// From which frame on, into which file, and whether only dispatches count
/// (`8000c,<file>`).
fn asked() -> Option<&'static (u64, String, bool)> {
    static ASKED: OnceLock<Option<(u64, String, bool)>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let text = std::env::var("VICTORY_SEEN_DRAWN").ok()?;
            let (from, file) = text.split_once(',')?;
            let (from, only) = from.trim().strip_suffix('c').map_or((from.trim(), false), |from| (from, true));
            Some((from.parse().ok()?, file.trim().to_string(), only))
        })
        .as_ref()
}

fn on() -> bool {
    asked().is_some_and(|a| crate::queue::presented() >= a.0) && ring().is_some()
}

/// The queries, the memory their answers are read in, and where it is mapped.
struct Ring {
    heap: ID3D12QueryHeap,
    passed: ID3D12QueryHeap,
    back: ID3D12Resource,
    data: usize,
}

fn ring() -> Option<&'static Ring> {
    static RING: OnceLock<Option<Ring>> = OnceLock::new();
    RING.get_or_init(|| {
        let host = host()?;
        let (back, data) = host.shared_buffer((PASSED + 8 * SLOTS) as u64)?;
        let make = |kind| {
            let desc = D3D12_QUERY_HEAP_DESC { Type: kind, Count: QUERIES as u32, NodeMask: 0 };
            let mut heap: Option<ID3D12QueryHeap> = None;
            // SAFETY: a live device and a valid description.
            unsafe { host.device.CreateQueryHeap(&desc, &mut heap) }.ok()?;
            heap
        };
        let heap = make(D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS)?;
        Some(Ring { heap, passed: make(D3D12_QUERY_HEAP_TYPE_OCCLUSION)?, back, data: data as usize })
    })
    .as_ref()
}

/// The queries a list takes from: the block's number, and how many are used.
struct Block {
    number: usize,
    used: usize,
    /// Draws of the list so far.
    draws: u32,
}

struct Draw {
    frame: u64,
    program: u32,
    asked: u32,
    slot: usize,
    target: u32,
}

#[derive(Default)]
struct Draws {
    /// By list.
    open: HashMap<usize, Block>,
    next: usize,
    waiting: VecDeque<Draw>,
    programs: HashMap<usize, u32>,
    file: Option<std::io::BufWriter<std::fs::File>>,
    refused: bool,
}

static DRAWS: Mutex<Option<Draws>> = Mutex::new(None);

/// Has the block's queries answered.
fn answer(list: &ID3D12GraphicsCommandList, ring: &Ring, block: &Block) {
    if block.used == 0 {
        return;
    }
    let (query, slot) = (block.number * BLOCK % QUERIES, block.number * BLOCK % SLOTS);
    // SAFETY: an open list; the queries were ended in it, the answers' place
    // is inside the buffer, which lives as long as the program.
    unsafe {
        list.ResolveQueryData(&ring.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, query as u32, block.used as u32, &ring.back, (BYTES * slot) as u64);
        let at = (PASSED + 8 * slot) as u64;
        list.ResolveQueryData(&ring.passed, D3D12_QUERY_TYPE_OCCLUSION, query as u32, block.used as u32, &ring.back, at);
    }
}

/// A draw is about to be recorded in `list`: whether it is asked about, for
/// [`end`].
pub(crate) fn begin(list: &ID3D12GraphicsCommandList) -> bool {
    asked().is_some_and(|a| !a.2) && begin_dispatch(list)
}

/// As [`begin`], of a dispatch.
pub(crate) fn begin_dispatch(list: &ID3D12GraphicsCommandList) -> bool {
    if !on() {
        return false;
    }
    let Some(ring) = ring() else { return false };
    let mut draws = DRAWS.lock().unwrap_or_else(|e| e.into_inner());
    let draws = draws.get_or_insert_default();
    let key = std::ptr::from_ref(list) as usize;
    let (mut had, mut count) = (None, 0);
    if let Some(block) = draws.open.get(&key) {
        if block.used < BLOCK {
            had = Some(block.number * BLOCK % QUERIES + block.used);
        } else {
            answer(list, ring, block);
            count = block.draws;
        }
    }
    let query = had.unwrap_or_else(|| {
        let number = draws.next;
        draws.next += 1;
        draws.open.insert(key, Block { number, used: 0, draws: count });
        number * BLOCK % QUERIES
    });
    // SAFETY: an open list; the queries are inside the heaps.
    unsafe {
        list.BeginQuery(&ring.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, query as u32);
        list.BeginQuery(&ring.passed, D3D12_QUERY_TYPE_OCCLUSION, query as u32);
    }
    true
}

/// The draw was recorded: its program and that one's name, what it was asked
/// with, and its target.
pub(crate) fn end(list: &ID3D12GraphicsCommandList, begun: bool, (pipeline, name): (usize, &str), asked: u32, target: usize) {
    let Some(ring) = ring().filter(|_| begun) else { return };
    let mut draws = DRAWS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(draws) = draws.as_mut() else { return };
    let key = std::ptr::from_ref(list) as usize;
    let Some(block) = draws.open.get_mut(&key) else { return };
    let (query, slot) = (block.number * BLOCK % QUERIES + block.used, block.number * BLOCK % SLOTS + block.used);
    // SAFETY: an open list and the queries begun in it; the slot is inside the
    // mapping.
    unsafe {
        list.EndQuery(&ring.passed, D3D12_QUERY_TYPE_OCCLUSION, query as u32);
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, query as u32);
        ((ring.data + BYTES * slot) as *mut [u64; 11]).write_volatile([u64::MAX; 11]);
    }
    block.used += 1;
    block.draws += 1;
    let n = block.draws;
    let known = draws.programs.len() as u32;
    let program = *draws.programs.entry(pipeline).or_insert_with(|| {
        tracing::info!("seen-drawn program {known} is {name}");
        known
    });
    draws.waiting.push_back(Draw {
        frame: crate::frame::current(),
        program: program << 20 | n & 0xf_ffff,
        asked,
        slot,
        target: (target >> 4) as u32,
    });
}

/// `list` is about to be closed.
pub(crate) fn close(list: &ID3D12GraphicsCommandList) {
    if asked().is_none() {
        return;
    }
    let mut draws = DRAWS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(block) = draws.as_mut().and_then(|d| d.open.remove(&(std::ptr::from_ref(list) as usize))) else { return };
    if let Some(ring) = ring() {
        answer(list, ring, &block);
    }
}

/// Writes down the draws of the frames that are surely over.
pub(crate) fn tell() {
    let Some((_, path, _)) = asked() else { return };
    let mut draws = DRAWS.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(draws), Some(ring)) = (draws.as_mut(), ring()) else { return };
    let over = crate::frame::current();
    let mut out = Vec::new();
    while draws.waiting.front().is_some_and(|d| d.frame + AFTER <= over) {
        let Some(d) = draws.waiting.pop_front() else { break };
        // SAFETY: inside the mapping.
        let (found, passed) = unsafe {
            (
                ((ring.data + BYTES * d.slot) as *const [u64; 11]).read_volatile(),
                ((ring.data + PASSED + 8 * d.slot) as *const u64).read_volatile(),
            )
        };
        let short = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
        let given = if found[10] != 0 { found[10] } else { found[1] };
        for word in [d.frame as u32, short(passed), d.program, d.asked, short(given), short(found[6]), short(found[7]), d.target] {
            out.extend_from_slice(&word.to_le_bytes());
        }
    }
    if out.is_empty() || draws.refused {
        return;
    }
    if draws.file.is_none() {
        match std::fs::File::create(path) {
            Ok(file) => draws.file = Some(std::io::BufWriter::with_capacity(1 << 20, file)),
            Err(error) => {
                tracing::warn!(%error, "seen-drawn: no file to write to");
                draws.refused = true;
                return;
            }
        }
    }
    if let Some(file) = draws.file.as_mut() {
        let _ = file.write_all(&out);
        // (A run is closed from outside: what is in the buffer would be lost.)
        let _ = file.flush();
    }
}
