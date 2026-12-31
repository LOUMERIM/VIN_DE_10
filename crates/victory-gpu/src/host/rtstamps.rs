//! Diagnostics: how long the card works on each draw and dispatch, by its own
//! timestamps (`VICTORY_RT_STAMPS=1`, diagnostics builds; first for the
//! ray-tracing port (`crate::port_rt`), now for every kind of work). A
//! timestamp goes in front of and behind every draw and dispatch the title
//! records (direct and indirect), every mesh program run by the fallback
//! (alone, or a held run of them whole, its waits inside), and every list of
//! steps done on the card, and the pair is read back some frames later. The
//! sums are kept by pipeline and by kind; what no pair holds (waits between
//! them, our own copies and barriers, idle time) is the frame's rest.
//!
//! What a pair measures: from the moment the work ahead of the first stamp
//! was done to the moment the dispatch's was. Work of other queues that runs
//! at the same time is in it; a dispatch that overlaps the one ahead of it is
//! counted from the end of that one. Sums of many dispatches are the card's
//! time on them to within that.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface as _;

use super::Host;

/// Pairs of stamps in the ring: they are read long before they come round.
const PAIRS: usize = 1 << 17;

/// What kind of dispatch a pair is of.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Kind {
    /// A stage of the structure builder.
    Builder,
    /// A program that reads title memory by address (walks the structures).
    Walks,
    /// Any other compute dispatch.
    Other,
    /// A draw (instanced or indexed).
    Draw,
    /// A draw or dispatch whose arguments are on the card (not a mesh one).
    Indirect,
    /// A mesh program run by the fallback alone: compute, then a draw.
    MeshAlone,
    /// A held run of mesh programs, whole: conversions, computes, draws and
    /// the three waits between them (`VICTORY_MESH_RUN`).
    MeshRun,
    /// A list of steps done on the card (fills and copies of title bytes,
    /// `VICTORY_CARD_STEPS`).
    Steps,
    /// One mesh program's compute or draw inside a held run: by program, and
    /// already counted in [`Kind::MeshRun`] (not added to the frame's sum).
    MeshPart,
}

/// Every kind, in the order the line names them.
const KINDS: [Kind; 9] = [
    Kind::Draw,
    Kind::Indirect,
    Kind::MeshRun,
    Kind::MeshAlone,
    Kind::Other,
    Kind::Builder,
    Kind::Walks,
    Kind::Steps,
    Kind::MeshPart,
];

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Builder => "the structure builder",
            Kind::Walks => "programs that walk the structures",
            Kind::Other => "other dispatches",
            Kind::Draw => "draws",
            Kind::Indirect => "indirect draws and dispatches",
            Kind::MeshAlone => "mesh programs alone",
            Kind::MeshRun => "held mesh runs",
            Kind::Steps => "steps on the card",
            Kind::MeshPart => "their computes and draws (inside them)",
        }
    }
}

struct Ring {
    heap: ID3D12QueryHeap,
    back: ID3D12Resource,
    /// The mapping of `back`: two tick counts a pair.
    data: usize,
    ticks_per_ms: f64,
}

// SAFETY: free-threaded objects, and a mapping read and cleared behind a lock.
unsafe impl Send for Ring {}
// SAFETY: as above.
unsafe impl Sync for Ring {}

static RING: std::sync::OnceLock<Option<Ring>> = std::sync::OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(0);

/// A pair of stamps asked for and not read yet.
struct Pending {
    pair: usize,
    kind: Kind,
    /// The pipeline (its state object's address) and its name.
    pso: usize,
    frame: u64,
}

#[derive(Default)]
struct Sums {
    pending: Vec<Pending>,
    names: HashMap<usize, String>,
    /// By kind: dispatches, ticks.
    kinds: HashMap<Kind, (u64, u64)>,
    /// By pipeline: its kind, dispatches, ticks.
    pipelines: HashMap<usize, (Kind, u64, u64)>,
    /// Pairs never written (their list did not run).
    lost: u64,
    /// By pipeline: direct dispatches and the groups they asked for
    /// ([`note_groups`]).
    groups: HashMap<usize, (u64, u64, u64)>,
}

static SUMS: Mutex<Option<Sums>> = Mutex::new(None);

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RT_STAMPS").is_some_and(|v| v == "1" || v == "2" || v == "3"))
}

/// `VICTORY_RT_STAMPS=3`: stamps only where the card waits anyway, at the
/// title's barrier groups and at the close of a list, none around each draw
/// and dispatch (which serialize them: `=1` made the frame ~210 ms out of
/// ~100, and a pass of many small dispatches looked many times its cost).
/// A segment runs from the first work after a barrier to the next barrier,
/// and its time goes to the pipelines recorded in it, shared by how many of
/// each it holds; segments of the same pipelines are summed together.
pub(crate) fn segments() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RT_STAMPS").is_some_and(|v| v == "3"))
}

/// What [`before`] gives in segment mode: no pair of its own.
const IN_SEGMENT: usize = usize::MAX;
/// The pair of a work that is only marked ([`super::marks`]), not timed.
const MARKED: usize = usize::MAX - 1;

/// An open segment of a list: its pair (the start stamp written), and the
/// work recorded in it so far (pipeline, kind).
struct Seg {
    pair: usize,
    work: Vec<(usize, Kind)>,
    /// The pair of the list's prologue, if the segment is its first: told
    /// the segment's first work ([`PROLOGUE_FIRST`]).
    prologue: Option<usize>,
}

/// The first work after a list's prologue, by the prologue's pair: its
/// pipeline (as the sums name them), for the prologues' time by what follows.
static PROLOGUE_FIRST: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

/// Open segments by list (the command list's address).
static OPEN: Mutex<Option<HashMap<usize, Seg>>> = Mutex::new(None);

/// A closed segment not read yet; `compute`: of a list of the title's compute
/// queues ([`title_kind`]).
struct SegPending {
    pair: usize,
    work: Vec<(usize, Kind)>,
    frame: u64,
    compute: bool,
}

/// The host lists that record a list of the title's compute queues
/// (`D3D12_COMMAND_LIST_TYPE_COMPUTE`, 2), by address, set at each reset
/// ([`title_kind`]): their segments, gaps and prologues are also summed apart,
/// the most a compute queue of the host beside the drawing could take off the
/// graphics queue (2026-12-18: everything runs on one host queue).
static COMPUTE_LISTS: Mutex<Option<std::collections::HashSet<usize>>> = Mutex::new(None);

/// A host list was reset to record a title list of type `kind` (2: compute).
pub(crate) fn title_kind(list: &ID3D12GraphicsCommandList, kind: u32) {
    if !segments() {
        return;
    }
    let key = list.as_raw() as usize;
    let mut set = COMPUTE_LISTS.lock().unwrap_or_else(|e| e.into_inner());
    let set = set.get_or_insert_with(Default::default);
    if kind == 2 {
        set.insert(key);
    } else {
        set.remove(&key);
    }
}

fn is_compute(list: &ID3D12GraphicsCommandList) -> bool {
    COMPUTE_LISTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|set| set.contains(&(list.as_raw() as usize)))
}

#[derive(Default)]
struct SegSums {
    pending: Vec<SegPending>,
    /// By the segment's pipelines (distinct, sorted, at most four): segments, ticks, and the work in them.
    by_content: HashMap<Vec<usize>, (u64, u64, u64)>,
    /// By pipeline: its kind, its share of segment ticks, its dispatches.
    by_pipeline: HashMap<usize, (Kind, f64, u64)>,
    segments: u64,
    lost: u64,
    /// Gaps inside a list, from a segment's end (after the title's
    /// barrier) to the next segment's start: pairs not read yet (pair,
    /// frame, a prologue, of a compute queue's list), and those read (count, ticks).
    gap_pending: Vec<(usize, u64, bool, bool, u32)>,
    gaps: u64,
    gap_ticks: u64,
    /// The same from a list's start to its first segment (ours ahead of the
    /// title's first work: [list_opened]).
    prologues: u64,
    prologue_ticks: u64,
    /// The preludes' parts ([`prelude_start`]): pairs not read yet (pair,
    /// frame, part, items), and by part those read (count, ticks, items).
    prelude_pending: Vec<(usize, u64, usize, u32)>,
    prelude_parts: [(u64, u64, u64); PRELUDE_PARTS.len()],
    /// The preludes' transitions to the states their lists start with, by
    /// (state before, state after): how many.
    prelude_states: HashMap<(u32, u32), u64>,
    /// Of the lists of the title's compute queues ([`title_kind`]): segments
    /// and their ticks, gaps' ticks, prologues and their ticks, and by
    /// pipeline (kind, share of ticks, works).
    compute_segments: u64,
    compute_ticks: u64,
    compute_gap_ticks: u64,
    compute_prologues: u64,
    compute_prologue_ticks: u64,
    compute_pipelines: HashMap<usize, (Kind, f64, u64)>,
    /// Of the prologues, those with barriers recorded in them
    /// ([`barriers_recorded`]): how many, their ticks, the barriers.
    prologues_barred: u64,
    prologue_barred_ticks: u64,
    prologue_barriers: u64,
    /// The prologues by the first work after them ([`PROLOGUE_FIRST`]):
    /// how many, their ticks.
    prologue_by_first: HashMap<usize, (u64, u64)>,
    /// Every window read since the last line, by the card's own clock:
    /// start, end, what it began and ended with ([`Told`]). What lies between
    /// them is in no window ([`holes`]).
    windows: Vec<(u64, u64, Told, Told)>,
}

/// What a window of the card's time is, for the time between windows: a
/// pipeline (as the sums name them), a gap inside a list, a list's start, or
/// a part of a list of ours ([`PRELUDE_PARTS`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Told {
    Work(usize),
    Gap,
    Start,
    Ours(usize),
}

/// The card's time between `windows` (sorted here by their start), by what
/// ended before it and what began after it: how many holes, their ticks. Holes
/// of `idle` ticks or more, the card without work rather than between two
/// works, are summed apart (last).
#[allow(clippy::type_complexity)]
fn holes(windows: &mut [(u64, u64, Told, Told)], idle: u64) -> (HashMap<(Told, Told), (u64, u64)>, (u64, u64)) {
    windows.sort_unstable_by_key(|w| (w.0, w.1));
    let mut by: HashMap<(Told, Told), (u64, u64)> = HashMap::new();
    let mut stood = (0, 0);
    let mut last: Option<(u64, Told)> = None;
    for &(start, end, first, then) in windows.iter() {
        if let Some((until, what)) = last
            && start > until
        {
            let hole = start - until;
            let e = if hole >= idle { &mut stood } else { by.entry((what, first)).or_default() };
            *e = (e.0 + 1, e.1 + hole);
        }
        if last.is_none_or(|(until, _)| end > until) {
            last = Some((end, then));
        }
    }
    (by, stood)
}

/// The parts of a prelude (`HostList::prelude`) timed in segment mode, and
/// (last) the compare of copies in the card's memory after a submission's
/// lists (2026-12-15: ~10 ms a frame in 24 lists in a timing run); then the
/// list ahead of a submission that brings those copies up to date, in its two
/// parts (in no window until 2026-12-21).
pub(crate) const PRELUDE_PARTS: [&str; 8] = [
    "preludes, whole",
    "preludes, into the copy states",
    "preludes, copies between depth textures and their colour twins",
    "preludes, uploads of title-written textures",
    "preludes, transitions to the states the list starts with",
    "the compare of copies in the card's memory after the lists, its passes",
    "what the CPU changed sent up to copies in the card's memory ahead of a submission",
    "the pieces of those copies hashed again",
];

/// Segment mode: a stamp in a prelude ahead of a part of it; its pair, for
/// [`prelude_end`]. A prelude runs in its own list right ahead of its list
/// (2026-12-15: 60 a frame in a timing run, ~10 ms, against 61.7 list
/// starts that held ~24 ms of the card's time).
pub(crate) fn prelude_start(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    super::marks::passed(list, "a part of a prelude, begun");
    if !preludes_timed() {
        return None;
    }
    part_start(list)
}

/// `VICTORY_PRELUDE_STAMPS=1` (segment mode): the preludes timed by part.
/// Off by default: each pair's read-back waits for the card, and with them
/// (`seg-pre-k`, 2026-12-16) the lists' starts fell from ~24 ms to 0 while
/// the frame did not get faster: the time moved out of every window. The
/// preludes themselves came to 0.6 ms a frame, those waits included.
pub(crate) fn preludes_timed() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| segments() && std::env::var_os("VICTORY_PRELUDE_STAMPS").is_some_and(|v| v == "1"))
}

/// Segment mode: a stamp ahead of the compare's passes (or of a part of a
/// prelude, [`prelude_start`]); its pair, for [`prelude_end`].
pub(crate) fn compare_start(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    super::marks::passed(list, "a compare or what goes up, begun");
    part_start(list)
}

fn part_start(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    if !segments() {
        return None;
    }
    let ring = ring()?;
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    Some(pair)
}

/// The end of a part of a prelude, `items` barriers or copies in it.
pub(crate) fn prelude_end(list: &ID3D12GraphicsCommandList, pair: Option<usize>, part: usize, items: u32) {
    // (The whole prelude, the compare after the lists and what goes up ahead
    // of them each end their list.)
    super::marks::waits(list, PRELUDE_PARTS[part], matches!(part, 0 | 5 | 7));
    let (Some(pair), Some(ring)) = (pair, RING.get().and_then(Option::as_ref)) else {
        return;
    };
    // SAFETY: an open list; queries and destination inside heap and buffer.
    unsafe {
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32 + 1);
        list.ResolveQueryData(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32, 2, &ring.back, 16 * pair as u64);
    }
    let mut sums = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    sums.get_or_insert_with(Default::default).prelude_pending.push((pair, crate::frame::current(), part, items));
}

/// Segment mode: the transitions a prelude records to its list's first
/// states, by (state before, state after).
pub(crate) fn prelude_states(states: &[(u32, u32)]) {
    if !segments() || states.is_empty() {
        return;
    }
    let mut sums = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    let sums = sums.get_or_insert_with(Default::default);
    for &key in states {
        *sums.prelude_states.entry(key).or_default() += 1;
    }
}

/// `VICTORY_PRELUDE_DRAIN=1` (segment mode): a prelude ends with a barrier
/// that waits for all of its work, so that its window holds that work
/// whether a stamp waits for the work ahead of it or not.
pub(crate) fn prelude_drain() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| segments() && std::env::var_os("VICTORY_PRELUDE_DRAIN").is_some_and(|v| v == "1"))
}

static SEGS: Mutex<Option<SegSums>> = Mutex::new(None);

/// Open gaps by list: the pair whose start stamp went in after a segment
/// ended at a barrier of the title's ([`gap_after_barrier`]).
static GAPS: Mutex<Option<HashMap<usize, (usize, bool, u32)>>> = Mutex::new(None);

/// After a barrier group of the title's ended a segment of `list`
/// ([`boundary`]): a gap's start stamp, closed by the list's next segment
/// ([`open_segment`]). What falls in it is ours (transitions, copies, heap
/// and root setting between the title's works) and the card's front end.
pub(crate) fn gap_after_barrier(list: &ID3D12GraphicsCommandList) {
    if !segments() {
        return;
    }
    let Some(ring) = RING.get().and_then(Option::as_ref) else {
        return;
    };
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    GAPS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(list.as_raw() as usize, (pair, false, 0));
}

/// A host list was reset to be recorded: a prologue's start stamp, closed by
/// its first segment ([open_segment]).
pub(crate) fn list_opened(list: &ID3D12GraphicsCommandList) {
    super::marks::opened(list);
    if !segments() {
        return;
    }
    let Some(ring) = RING.get().and_then(Option::as_ref) else {
        return;
    };
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    GAPS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(list.as_raw() as usize, (pair, true, 0));
}

/// `n` barriers were recorded into `list` (`crate::host::rec::Rec::barriers`,
/// the host's state changes and the title's barriers): counted against its
/// open prologue, if any, to tell what the lists' starts spend their time on.
pub(crate) fn barriers_recorded(list: &ID3D12GraphicsCommandList, n: usize) {
    if !segments() {
        return;
    }
    if let Some(gaps) = GAPS.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
        && let Some(open) = gaps.get_mut(&(list.as_raw() as usize))
        && open.1
    {
        open.2 = open.2.saturating_add(n as u32);
    }
}

/// At the close of `list`: its open gap, if any, is left unread (what follows
/// is the next list's, counted outside both).
pub(crate) fn drop_gap(list: &ID3D12GraphicsCommandList) {
    super::marks::waits(list, "its end", true);
    if let Some(gaps) = GAPS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        gaps.remove(&(list.as_raw() as usize));
    }
}

/// Closes the open gap of `list`, if any, ahead of its next segment; the
/// pair, if it was the list's prologue.
fn close_gap(list: &ID3D12GraphicsCommandList, ring: &Ring) -> Option<usize> {
    let pair = GAPS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .and_then(|gaps| gaps.remove(&(list.as_raw() as usize)));
    let (pair, prologue, barriers) = pair?;
    // SAFETY: an open list; queries and destination inside heap and buffer.
    unsafe {
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32 + 1);
        list.ResolveQueryData(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32, 2, &ring.back, 16 * pair as u64);
    }
    let compute = is_compute(list);
    let mut sums = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    sums.get_or_insert_with(Default::default).gap_pending.push((pair, crate::frame::current(), prologue, compute, barriers));
    prologue.then_some(pair)
}

/// Opens a segment for `list` if none is open: its start stamp goes ahead of
/// the work about to be recorded.
fn open_segment(list: &ID3D12GraphicsCommandList, ring: &Ring) {
    let key = list.as_raw() as usize;
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let open = open.get_or_insert_with(HashMap::new);
    if open.contains_key(&key) {
        return;
    }
    let prologue = close_gap(list, ring);
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    open.insert(key, Seg { pair, work: Vec::new(), prologue });
}

/// Where the card waits anyway (a barrier group of the title's, the close of
/// a list): the open segment of `list`, if any, ends here.
pub(crate) fn boundary(list: &ID3D12GraphicsCommandList) {
    super::marks::waits(list, "a wait", false);
    if !segments() {
        return;
    }
    let Some(ring) = RING.get().and_then(Option::as_ref) else {
        return;
    };
    let seg = OPEN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .and_then(|open| open.remove(&(list.as_raw() as usize)));
    let Some(seg) = seg else {
        return;
    };
    // SAFETY: an open list; queries and destination inside heap and buffer.
    unsafe {
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * seg.pair as u32 + 1);
        list.ResolveQueryData(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * seg.pair as u32, 2, &ring.back, 16 * seg.pair as u64);
    }
    let compute = is_compute(list);
    let mut sums = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    sums.get_or_insert_with(Default::default).pending.push(SegPending {
        pair: seg.pair,
        work: seg.work,
        frame: crate::frame::current(),
        compute,
    });
}

/// Segment mode: a held mesh run waits for its own work between its phases
/// (the conversions of its records, its programs as compute, its draws):
/// each is a segment of its own, told by what it draws to (the size of a
/// target with depth alone; 0: with colour).
pub(crate) fn mesh_phase(list: &ID3D12GraphicsCommandList, phase: usize, waited: bool, (w, h): (u32, u32), calls: usize) {
    const PHASES: [&str; 3] = ["records", "programs", "draws"];
    if super::marks::level() > 0 {
        let what = format!("held mesh {} [{w}x{h}], {calls} calls, begun", PHASES[phase]);
        if waited { super::marks::waits(list, &what, false) } else { super::marks::passed(list, &what) }
    }
    if !segments() {
        return;
    }
    if waited {
        boundary(list);
    }
    let pair = before(list);
    let id = 16 + phase + 4 * (w as usize + ((h as usize) << 16));
    for _ in 0..calls {
        after(list, pair, Kind::MeshRun, id, &format!("held mesh {} [{w}x{h}]", PHASES[phase]));
    }
}

/// Reads the segments of frames that have run.
fn read_segments(ring: &Ring, sums: &mut SegSums, now: u64) {
    let parts = std::mem::take(&mut sums.prelude_pending);
    for (pair, frame, part, items) in parts {
        if frame + 3 > now {
            sums.prelude_pending.push((pair, frame, part, items));
            continue;
        }
        // SAFETY: inside the mapping; the card writes whole words.
        let (start, end) = unsafe {
            let at = (ring.data as *mut u64).add(2 * pair);
            (at.read_volatile(), at.add(1).read_volatile())
        };
        if start == 0 || end == 0 {
            if frame + 30 > now {
                sums.prelude_pending.push((pair, frame, part, items));
            }
            continue;
        }
        // SAFETY: as above.
        unsafe {
            let at = (ring.data as *mut u64).add(2 * pair);
            at.write_volatile(0);
            at.add(1).write_volatile(0);
        }
        sums.windows.push((start, end, Told::Ours(part), Told::Ours(part)));
        let p = &mut sums.prelude_parts[part];
        *p = (p.0 + 1, p.1 + end.saturating_sub(start), p.2 + u64::from(items));
    }
    let gaps = std::mem::take(&mut sums.gap_pending);
    for (pair, frame, prologue, compute, barriers) in gaps {
        if frame + 3 > now {
            sums.gap_pending.push((pair, frame, prologue, compute, barriers));
            continue;
        }
        // SAFETY: inside the mapping; the card writes whole words.
        let (start, end) = unsafe {
            let at = (ring.data as *mut u64).add(2 * pair);
            (at.read_volatile(), at.add(1).read_volatile())
        };
        if start == 0 || end == 0 {
            if frame + 30 > now {
                sums.gap_pending.push((pair, frame, prologue, compute, barriers));
            }
            continue;
        }
        // SAFETY: as above.
        unsafe {
            let at = (ring.data as *mut u64).add(2 * pair);
            at.write_volatile(0);
            at.add(1).write_volatile(0);
        }
        let took = end.saturating_sub(start);
        let told = if prologue { Told::Start } else { Told::Gap };
        sums.windows.push((start, end, told, told));
        if prologue {
            sums.prologues += 1;
            sums.prologue_ticks += took;
            if compute {
                sums.compute_prologues += 1;
                sums.compute_prologue_ticks += took;
            }
            if barriers > 0 {
                sums.prologues_barred += 1;
                sums.prologue_barred_ticks += took;
                sums.prologue_barriers += u64::from(barriers);
            }
            let first = PROLOGUE_FIRST.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|f| f.remove(&pair));
            let e = sums.prologue_by_first.entry(first.unwrap_or(0)).or_default();
            *e = (e.0 + 1, e.1 + took);
        } else {
            sums.gaps += 1;
            sums.gap_ticks += took;
            if compute {
                sums.compute_gap_ticks += took;
            }
        }
    }
    let pending = std::mem::take(&mut sums.pending);
    for p in pending {
        if p.frame + 3 > now {
            sums.pending.push(p);
            continue;
        }
        // SAFETY: inside the mapping; the card writes whole words.
        let (start, end) = unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            (at.read_volatile(), at.add(1).read_volatile())
        };
        if start == 0 || end == 0 {
            if p.frame + 30 > now {
                sums.pending.push(p);
            } else {
                sums.lost += 1;
            }
            continue;
        }
        // SAFETY: as above.
        unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            at.write_volatile(0);
            at.add(1).write_volatile(0);
        }
        let took = end.saturating_sub(start);
        if let (Some(first), Some(last)) = (p.work.first(), p.work.last()) {
            sums.windows.push((start, end, Told::Work(first.0), Told::Work(last.0)));
        }
        sums.segments += 1;
        let n = p.work.len().max(1) as f64;
        let mut content: Vec<usize> = p.work.iter().map(|&(pso, _)| pso).collect();
        content.sort_unstable();
        content.dedup();
        for &(pso, kind) in &p.work {
            let e = sums.by_pipeline.entry(pso).or_insert((kind, 0.0, 0));
            e.1 += took as f64 / n;
            e.2 += 1;
        }
        if p.compute {
            sums.compute_segments += 1;
            sums.compute_ticks += took;
            for &(pso, kind) in &p.work {
                let e = sums.compute_pipelines.entry(pso).or_insert((kind, 0.0, 0));
                e.1 += took as f64 / n;
                e.2 += 1;
            }
        }
        content.truncate(4);
        let c = sums.by_content.entry(content).or_default();
        *c = (c.0 + 1, c.1 + took, c.2 + p.work.len() as u64);
    }
}

/// `VICTORY_RT_STAMPS=2`: also each mesh program's compute and draw inside a held run
/// ([`Kind::MeshPart`]). Their stamps serialize the run (2026-12-08: the held runs went from
/// 22 to 102 ms a frame), so the parts rank the programs and the run's own sum is no longer its
/// time. (Also with `VICTORY_MARKS=2` and nothing timed: each is marked.)
pub(crate) fn parts() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RT_STAMPS").is_some_and(|v| v == "2") || (!on() && super::marks::level() > 1))
}

fn ring() -> Option<&'static Ring> {
    RING.get_or_init(|| {
        let host = super::host()?;
        host.make_rt_ring()
            .inspect_err(|e| tracing::warn!(error = %e, "no stamps around dispatches"))
            .ok()
    })
    .as_ref()
}

impl Host {
    fn make_rt_ring(&self) -> windows::core::Result<Ring> {
        // SAFETY: plain object creation; the mapping holds `PAIRS` pairs.
        unsafe {
            let mut heap: Option<ID3D12QueryHeap> = None;
            self.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: 2 * PAIRS as u32,
                    NodeMask: 0,
                },
                &mut heap,
            )?;
            let heap = heap.ok_or_else(windows::core::Error::empty)?;
            let back = self.read_back_buffer(16 * PAIRS as u64).ok_or_else(windows::core::Error::empty)?;
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data))?;
            std::ptr::write_bytes(data.cast::<u8>(), 0, 16 * PAIRS);
            Ok(Ring {
                heap,
                back,
                data: data as usize,
                ticks_per_ms: self.queue.GetTimestampFrequency()? as f64 / 1000.0,
            })
        }
    }
}

/// The first stamp of a dispatch about to be recorded into `list`; the pair's
/// place, for [`after`].
/// In segment mode ([`segments`]): a copy, clear or resolve of the title's
/// about to be recorded into `list` is work, in a segment as a draw is (until
/// 15/12 it fell in the list's prologue or a gap, counted as ours).
pub(crate) fn title_op(list: &ID3D12GraphicsCommandList) {
    super::marks::passed(list, "a copy, clear or resolve of the title's, begun");
    if !segments() {
        return;
    }
    let pair = before(list);
    after(list, pair, Kind::Other, 2, "the title's copies, clears and resolves");
}

pub(crate) fn before(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    if !on() {
        return (super::marks::level() > 0).then_some(MARKED);
    }
    let ring = ring()?;
    if segments() {
        open_segment(list, ring);
        return Some(IN_SEGMENT);
    }
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    Some(pair)
}

/// The second stamp of the dispatch just recorded, and its pair read back.
pub(crate) fn after(list: &ID3D12GraphicsCommandList, pair: Option<usize>, kind: Kind, pso: usize, name: &str) {
    super::marks::passed(list, name);
    if pair == Some(MARKED) {
        return;
    }
    let (Some(pair), Some(ring)) = (pair, RING.get().and_then(Option::as_ref)) else {
        return;
    };
    if pair == IN_SEGMENT {
        // Segment mode: no stamp here, the work counts in the open segment.
        if let Some(seg) = OPEN
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
            .and_then(|open| open.get_mut(&(list.as_raw() as usize)))
        {
            if seg.work.is_empty()
                && let Some(prologue) = seg.prologue.take()
            {
                PROLOGUE_FIRST.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(prologue, pso);
            }
            seg.work.push((pso, kind));
        }
        let mut sums = SUMS.lock().unwrap_or_else(|e| e.into_inner());
        sums.get_or_insert_with(Default::default).names.entry(pso).or_insert_with(|| name.to_owned());
        return;
    }
    // SAFETY: an open list; queries and destination inside heap and buffer
    // (a read-back buffer is always a copy's destination).
    unsafe {
        list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32 + 1);
        list.ResolveQueryData(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32, 2, &ring.back, 16 * pair as u64);
    }
    let mut sums = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    let sums = sums.get_or_insert_with(Default::default);
    sums.names.entry(pso).or_insert_with(|| name.to_owned());
    sums.pending.push(Pending {
        pair,
        kind,
        pso,
        frame: crate::frame::current(),
    });
    if sums.pending.len().is_multiple_of(4096) {
        read(ring, sums, crate::frame::current());
    }
}

/// A direct dispatch of pipeline `pso` asked for `groups` thread groups: the
/// line gives each pipeline's groups per dispatch beside its time.
pub(crate) fn note_groups(pso: usize, groups: u64) {
    if !on() {
        return;
    }
    let mut sums = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    let e = sums.get_or_insert_with(Default::default).groups.entry(pso).or_default();
    *e = (e.0 + 1, e.1 + groups, e.2.max(groups));
}

/// Reads the pairs of frames that have run.
fn read(ring: &Ring, sums: &mut Sums, now: u64) {
    let pending = std::mem::take(&mut sums.pending);
    for p in pending {
        if p.frame + 3 > now {
            sums.pending.push(p);
            continue;
        }
        // SAFETY: inside the mapping; the card writes whole words.
        let (start, end) = unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            (at.read_volatile(), at.add(1).read_volatile())
        };
        if start == 0 || end == 0 {
            if p.frame + 30 > now {
                sums.pending.push(p);
            } else {
                sums.lost += 1;
            }
            continue;
        }
        // SAFETY: as above.
        unsafe {
            let at = (ring.data as *mut u64).add(2 * p.pair);
            at.write_volatile(0);
            at.add(1).write_volatile(0);
        }
        let took = end.saturating_sub(start);
        let k = sums.kinds.entry(p.kind).or_default();
        *k = (k.0 + 1, k.1 + took);
        let e = sums.pipelines.entry(p.pso).or_insert((p.kind, 0, 0));
        *e = (e.0, e.1 + 1, e.2 + took);
    }
}

/// For the frame-rate line: the sums since the last one, per frame.
pub(crate) fn line(frames: f64) {
    let Some(ring) = RING.get().and_then(Option::as_ref) else {
        return;
    };
    if segments() {
        segment_line(ring, frames);
        return;
    }
    let mut guard = SUMS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(sums) = guard.as_mut() else {
        return;
    };
    read(ring, sums, crate::frame::current());
    let ms = |ticks: u64| ticks as f64 / ring.ticks_per_ms / frames;
    let all: u64 = sums.kinds.iter().filter(|(k, _)| **k != Kind::MeshPart).map(|(_, (_, t))| t).sum();
    let mut kinds: Vec<String> = KINDS
        .iter()
        .map(|k| {
            let (n, t) = sums.kinds.get(k).copied().unwrap_or_default();
            format!("{} {:.1} ms in {:.0}", k.name(), ms(t), n as f64 / frames)
        })
        .collect();
    kinds.push(format!("{:.1} ms in all", ms(all)));
    kinds.push(format!("{:.1} pairs not written", sums.lost as f64 / frames));
    tracing::info!("the card's time per frame by its own stamps (VICTORY_RT_STAMPS=1): {}", kinds.join(", "));
    let mut top: Vec<(usize, (Kind, u64, u64))> = sums.pipelines.drain().collect();
    top.sort_unstable_by_key(|(_, (_, _, t))| std::cmp::Reverse(*t));
    for (pso, (kind, n, t)) in top.into_iter().take(40) {
        let name = sums.names.get(&pso).map_or("?", String::as_str);
        let groups = sums.groups.get(&pso).map_or(String::new(), |&(d, g, _)| format!(", {:.0} groups a dispatch", g as f64 / d.max(1) as f64));
        tracing::info!(
            "the card's time per frame by its own stamps, by pipeline: {:.2} ms in {:.1} ({}{groups}) {name}",
            ms(t),
            n as f64 / frames,
            kind.name()
        );
    }
    sums.groups.clear();
    sums.kinds.clear();
    sums.lost = 0;
}

/// [`line`] in segment mode ([`segments`]): the segments' sum, each
/// pipeline's share of them, and the segments of the same pipelines summed.
fn segment_line(ring: &Ring, frames: f64) {
    let names = SUMS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|s| s.names.clone())
        .unwrap_or_default();
    let groups = SUMS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .map(|s| std::mem::take(&mut s.groups))
        .unwrap_or_default();
    let mut guard = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(sums) = guard.as_mut() else {
        return;
    };
    read_segments(ring, sums, crate::frame::current());
    let ms = |ticks: f64| ticks / ring.ticks_per_ms / frames;
    let all: u64 = sums.by_content.values().map(|c| c.1).sum();
    tracing::info!(
        "the card's time per frame by segments between the title's barriers (VICTORY_RT_STAMPS=3): {:.1} segments, {:.1} ms in all, {:.1} not written",
        sums.segments as f64 / frames,
        ms(all as f64),
        sums.lost as f64 / frames
    );
    tracing::info!(
        "the card's time per frame in the gaps inside lists, from a segment's end to the next one's start (ours between the title's works): {:.1} gaps, {:.1} ms",
        sums.gaps as f64 / frames,
        ms(sums.gap_ticks as f64)
    );
    tracing::info!(
        "the card's time per frame from a list's start to its first segment (ours ahead of the title's first work): {:.1} lists, {:.1} ms; of them, with barriers recorded before the first work: {:.1} lists, {:.1} ms, {:.1} barriers",
        sums.prologues as f64 / frames,
        ms(sums.prologue_ticks as f64),
        sums.prologues_barred as f64 / frames,
        ms(sums.prologue_barred_ticks as f64),
        sums.prologue_barriers as f64 / frames
    );
    sums.prologues_barred = 0;
    sums.prologue_barred_ticks = 0;
    sums.prologue_barriers = 0;
    {
        let named = |pso: usize| if pso == 0 { "(no work told)".to_owned() } else { names.get(&pso).map_or("?", String::as_str).to_owned() };
        let mut by: Vec<(usize, (u64, u64))> = sums.prologue_by_first.drain().collect();
        by.sort_unstable_by_key(|(_, (_, t))| std::cmp::Reverse(*t));
        let text: Vec<String> = by.iter().take(12).map(|(pso, (n, t))| format!("{:.2} ms in {:.1} {}", ms(*t as f64), *n as f64 / frames, named(*pso))).collect();
        tracing::info!("the lists' prologues per frame by the first work after them: {}", text.join(", "));
    }
    for (part, (n, ticks, items)) in std::mem::take(&mut sums.prelude_parts).into_iter().enumerate() {
        if n > 0 {
            tracing::info!(
                "the card's time per frame in lists of ours, {}: {:.1} lists, {:.2} ms, {:.1} barriers, copies or passes{}",
                PRELUDE_PARTS[part],
                n as f64 / frames,
                ms(ticks as f64),
                items as f64 / frames,
                if prelude_drain() { " (each prelude drained at its end)" } else { "" }
            );
        }
    }
    {
        let mut windows = std::mem::take(&mut sums.windows);
        // (The card stands 1.5 ms or more only for want of a submission.)
        let (by, stood) = holes(&mut windows, (ring.ticks_per_ms * 1.5) as u64);
        let told = |t: Told| match t {
            Told::Work(pso) => names.get(&pso).map_or("?", String::as_str).to_owned(),
            Told::Gap => "a gap inside a list".to_owned(),
            Told::Start => "a list's start".to_owned(),
            Told::Ours(part) => PRELUDE_PARTS[part].to_owned(),
        };
        let (n, ticks) = by.values().fold((0, 0), |a, e| (a.0 + e.0, a.1 + e.1));
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_unstable_by_key(|e| std::cmp::Reverse(e.1.1));
        let text: Vec<String> =
            by.iter().take(24).map(|((a, b), (n, t))| format!("{:.2} ms in {:.1}: {} to {}", ms(*t as f64), *n as f64 / frames, told(*a), told(*b))).collect();
        tracing::info!(
            "the card's time per frame in no window, between one's end and the next one's start: {:.1} holes, {:.1} ms (of 1.5 ms or more, the card without work: {:.1}, {:.1} ms); by what ends and begins there: {}",
            n as f64 / frames,
            ms(ticks as f64),
            stood.0 as f64 / frames,
            ms(stood.1 as f64),
            text.join("; ")
        );
    }
    let mut states: Vec<((u32, u32), u64)> = sums.prelude_states.drain().collect();
    states.sort_unstable_by_key(|s| std::cmp::Reverse(s.1));
    if !states.is_empty() {
        let text: Vec<String> = states.iter().take(12).map(|((a, b), n)| format!("{a:#x}->{b:#x} {:.1}", *n as f64 / frames)).collect();
        tracing::info!("the preludes' transitions to their lists' first states per frame, by states: {}", text.join(", "));
    }
    sums.gaps = 0;
    sums.gap_ticks = 0;
    sums.prologues = 0;
    sums.prologue_ticks = 0;
    let name = |pso: &usize| names.get(pso).map_or("?", String::as_str).to_owned();
    let mut top: Vec<(usize, (Kind, f64, u64))> = sums.compute_pipelines.drain().collect();
    top.sort_unstable_by(|a, b| b.1.1.total_cmp(&a.1.1));
    let pipes: Vec<String> = top.iter().take(12).map(|(pso, (_, share, n))| format!("{:.2} ms in {:.1} {}", ms(*share), *n as f64 / frames, name(pso))).collect();
    tracing::info!(
        "the card's time per frame in lists of the title's compute queues (all on the one host queue): {:.1} segments {:.2} ms, gaps inside them {:.2} ms, {:.1} prologues {:.2} ms; by pipeline: {}",
        sums.compute_segments as f64 / frames,
        ms(sums.compute_ticks as f64),
        ms(sums.compute_gap_ticks as f64),
        sums.compute_prologues as f64 / frames,
        ms(sums.compute_prologue_ticks as f64),
        pipes.join(", ")
    );
    sums.compute_segments = 0;
    sums.compute_ticks = 0;
    sums.compute_gap_ticks = 0;
    sums.compute_prologues = 0;
    sums.compute_prologue_ticks = 0;
    let mut top: Vec<(usize, (Kind, f64, u64))> = sums.by_pipeline.drain().collect();
    top.sort_unstable_by(|a, b| b.1.1.total_cmp(&a.1.1));
    for (pso, (kind, share, n)) in top.into_iter().take(160) {
        let asked = groups.get(&pso).map_or(String::new(), |&(d, g, most)| {
            format!(", {:.0} groups a dispatch, at most {most}", g as f64 / d.max(1) as f64)
        });
        tracing::info!(
            "the card's time per frame by segments, by pipeline: {:.2} ms (its share) in {:.1} ({}{asked}) {}",
            ms(share),
            n as f64 / frames,
            kind.name(),
            name(&pso)
        );
    }
    let mut contents: Vec<(Vec<usize>, (u64, u64, u64))> = sums.by_content.drain().collect();
    contents.sort_unstable_by_key(|(_, (_, t, _))| std::cmp::Reverse(*t));
    for (content, (n, t, work)) in contents.into_iter().take(120) {
        let what: Vec<String> = content.iter().map(name).collect();
        tracing::info!(
            "the card's time per frame by segments, by content: {:.2} ms in {:.1} segments of {:.1} works: {}",
            ms(t as f64),
            n as f64 / frames,
            work as f64 / n.max(1) as f64,
            what.join(" + ")
        );
    }
    sums.segments = 0;
    sums.lost = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_holes_are_the_time_in_no_window() {
        let w = |a, b, t| (a, b, t, t);
        let mut windows = vec![
            w(100, 110, Told::Gap),
            w(0, 50, Told::Work(7)),
            // Inside another: no hole at its end.
            w(10, 20, Told::Ours(5)),
            w(60, 100, Told::Start),
            w(1110, 1120, Told::Work(7)),
        ];
        let (by, stood) = holes(&mut windows, 500);
        assert_eq!(by.len(), 1);
        assert_eq!(by[&(Told::Work(7), Told::Start)], (1, 10));
        assert_eq!(stood, (1, 1000));
    }
}
