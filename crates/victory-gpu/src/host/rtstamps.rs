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
    groups: HashMap<usize, (u64, u64)>,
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

/// An open segment of a list: its pair (the start stamp written), and the
/// work recorded in it so far (pipeline, kind).
struct Seg {
    pair: usize,
    work: Vec<(usize, Kind)>,
}

/// Open segments by list (the command list's address).
static OPEN: Mutex<Option<HashMap<usize, Seg>>> = Mutex::new(None);

/// A closed segment not read yet.
struct SegPending {
    pair: usize,
    work: Vec<(usize, Kind)>,
    frame: u64,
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
}

static SEGS: Mutex<Option<SegSums>> = Mutex::new(None);

/// Opens a segment for `list` if none is open: its start stamp goes ahead of
/// the work about to be recorded.
fn open_segment(list: &ID3D12GraphicsCommandList, ring: &Ring) {
    let key = list.as_raw() as usize;
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let open = open.get_or_insert_with(HashMap::new);
    if open.contains_key(&key) {
        return;
    }
    let pair = (NEXT.fetch_add(1, Relaxed) as usize) % PAIRS;
    // SAFETY: an open list; the query is inside the heap.
    unsafe { list.EndQuery(&ring.heap, D3D12_QUERY_TYPE_TIMESTAMP, 2 * pair as u32) };
    open.insert(key, Seg { pair, work: Vec::new() });
}

/// Where the card waits anyway (a barrier group of the title's, the close of
/// a list): the open segment of `list`, if any, ends here.
pub(crate) fn boundary(list: &ID3D12GraphicsCommandList) {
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
    let mut sums = SEGS.lock().unwrap_or_else(|e| e.into_inner());
    sums.get_or_insert_with(Default::default).pending.push(SegPending {
        pair: seg.pair,
        work: seg.work,
        frame: crate::frame::current(),
    });
}

/// Reads the segments of frames that have run.
fn read_segments(ring: &Ring, sums: &mut SegSums, now: u64) {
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
        content.truncate(4);
        let c = sums.by_content.entry(content).or_default();
        *c = (c.0 + 1, c.1 + took, c.2 + p.work.len() as u64);
    }
}

/// `VICTORY_RT_STAMPS=2`: also each mesh program's compute and draw inside a held run
/// ([`Kind::MeshPart`]). Their stamps serialize the run (2026-12-08: the held runs went from
/// 22 to 102 ms a frame), so the parts rank the programs and the run's own sum is no longer its
/// time.
pub(crate) fn parts() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RT_STAMPS").is_some_and(|v| v == "2"))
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
pub(crate) fn before(list: &ID3D12GraphicsCommandList) -> Option<usize> {
    if !on() {
        return None;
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
    *e = (e.0 + 1, e.1 + groups);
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
        let groups = sums.groups.get(&pso).map_or(String::new(), |&(d, g)| format!(", {:.0} groups a dispatch", g as f64 / d.max(1) as f64));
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
    let name = |pso: &usize| names.get(pso).map_or("?", String::as_str).to_owned();
    let mut top: Vec<(usize, (Kind, f64, u64))> = sums.by_pipeline.drain().collect();
    top.sort_unstable_by(|a, b| b.1.1.total_cmp(&a.1.1));
    for (pso, (kind, share, n)) in top.into_iter().take(30) {
        tracing::info!(
            "the card's time per frame by segments, by pipeline: {:.2} ms (its share) in {:.1} ({}) {}",
            ms(share),
            n as f64 / frames,
            kind.name(),
            name(&pso)
        );
    }
    let mut contents: Vec<(Vec<usize>, (u64, u64, u64))> = sums.by_content.drain().collect();
    contents.sort_unstable_by_key(|(_, (_, t, _))| std::cmp::Reverse(*t));
    for (content, (n, t, work)) in contents.into_iter().take(20) {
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
