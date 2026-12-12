//! The title's graphics heap fed to the card from the title's own statements
//! that a range of it is written (`VICTORY_HEAP_FEED=1`, off by default).
//!
//! Port of gamingwithhomie/larp's heap feed (`81c1e1d8`,
//! `crates/larp-gpu/src/heapfeed.rs`, from the original larp source
//! `1c2a608`, GPL-3.0-or-later). There the heap's title buffer gets one
//! buffer in the card's memory, filled once and then fed with each range the
//! title announces (a cache write-back, the frame heaps' flip, a transient
//! page's kick and release, the material constants, the record pool, a
//! view's instance lists), over the copy queue ahead of the submissions that
//! read it: no page is guarded, watched, compared or read back for it. Here
//! the same heap is a host copy whose writes the write watch finds and the
//! refreshes send up (~17 MB a frame in ~600 pieces on the RX 580), with what
//! shaders wrote fetched back and merged.
//!
//! **Stage 1:** the title-side hooks (`apps/victory` `heap_events`, the 17
//! functions of `victory_game::hooks::HeapEvents`) are placed and their
//! statements heard and counted per frame, by kind (the line [`line`]).
//!
//! **Stage 2 (this):** the heap's title buffer (below 4 GiB, 64 MiB or more:
//! the 174 MB buffer over the transient pool, frame heaps and pools) is, at
//! its first ask, one copy in the card's memory whose CPU side is title
//! memory itself (`crate::shadow` `fed_copy`, as the windows of
//! `VICTORY_WINDOW_IN_TITLE`); every other title buffer inside it shares
//! that copy ([`holding`]). No refresh asks the write watch about it or
//! copies it; what shaders write there stays on the card, as larp's. What
//! goes up is its whole range once, then what the title states written,
//! less the ranges the card alone writes ([`cards_own`]): marked for the
//! next submission's sends, which read it from title memory then.
//!
//! shortcut: larp takes a statement's bytes into upload memory at the
//! statement and queues their copy; here they are read at the next
//! submission's sends, so a range the title writes again in between (a
//! transient page reused) goes up as it is then.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::shadow::Shadow;

/// What the title's announcement was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A cache write-back of cached heap memory.
    WriteBack,
    /// The frame heaps' flip: what was allocated after the write-back job.
    Flip,
    /// A transient page released.
    TransientRelease,
    /// A kept transient page at a kick, up to its cursor.
    TransientKick,
    /// A transient page its context retired and still holds, at the enqueue
    /// of lists that read it.
    TransientRetired,
    /// The material constants pool.
    Material,
    /// The record pool.
    RecordPool,
    /// The instance lists a view's finish job fills (frame heap 5).
    InstanceLists,
    /// A write of the layer's own into title memory.
    Layer,
}

impl Event {
    const ALL: [Event; EVENTS] = [
        Event::WriteBack,
        Event::Flip,
        Event::TransientRelease,
        Event::TransientKick,
        Event::TransientRetired,
        Event::Material,
        Event::RecordPool,
        Event::InstanceLists,
        Event::Layer,
    ];

    fn words(self) -> &'static str {
        match self {
            Event::WriteBack => "cache write-backs",
            Event::Flip => "the flip",
            Event::TransientRelease => "transient releases",
            Event::TransientKick => "transient kicks",
            Event::TransientRetired => "retired transient pages",
            Event::Material => "material constants",
            Event::RecordPool => "the record pool",
            Event::InstanceLists => "views' instance lists",
            Event::Layer => "writes of ours",
        }
    }
}

const EVENTS: usize = 9;

/// `VICTORY_HEAP_FEED=1`: the title-side hooks are placed (`apps/victory`
/// asks before the title runs).
pub fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_HEAP_FEED").is_ok_and(|v| v.trim() == "1"))
}

/// Whether the title-side hooks are all in ([`hooked`]).
static HOOKED: AtomicBool = AtomicBool::new(false);

/// The title-side hooks are all in: announcements will come.
pub fn hooked() {
    HOOKED.store(true, Ordering::Relaxed);
    tracing::info!("graphics heap feed: the title's statements that a range of its graphics heap is written are heard (VICTORY_HEAP_FEED, stage 1: counted, nothing fed)");
}

/// Whether the hooks have anything to tell: they are all in.
pub fn on() -> bool {
    HOOKED.load(Ordering::Relaxed)
}

/// Since the last line, per [`Event`]: statements, and bytes they name.
static CALLS: [AtomicU64; EVENTS] = [const { AtomicU64::new(0) }; EVENTS];
static BYTES: [AtomicU64; EVENTS] = [const { AtomicU64::new(0) }; EVENTS];
/// The frame heaps' flips since the last line.
static FLIPS: AtomicU64 = AtomicU64::new(0);

/// The fed heap's copy, once made ([`fed`]); it is never let go.
static FED: OnceLock<Arc<Shadow>> = OnceLock::new();
/// Its title range `[start, end)` (0, 0 before).
static RANGE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// Since the last line: bytes of statements that went up, and bytes refused
/// as the card's own.
static FED_BYTES: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Whether the title buffer `[start, start + len)` is the one to feed: the
/// hooks are in, nothing is fed yet, and it is the heap's buffer (below
/// 4 GiB, 64 MiB or more: the 174 MB buffer over the transient pool, frame
/// heaps and pools; the title's other big buffers lie above).
pub(crate) fn wants(start: u64, len: u64) -> bool {
    on() && FED.get().is_none() && start.saturating_add(len) <= 1 << 32 && len >= 64 << 20
}

/// The fed heap's copy, if it holds title memory `[start, start + len)`.
pub(crate) fn holding(start: u64, len: u64) -> Option<Arc<Shadow>> {
    let end = RANGE[1].load(Ordering::Acquire);
    if end == 0 || start < RANGE[0].load(Ordering::Acquire) || start.saturating_add(len) > end {
        return None;
    }
    FED.get().cloned()
}

/// The fed heap's copy is made (`crate::shadow` `fed_copy`).
pub(crate) fn fed(shadow: &Arc<Shadow>) {
    if FED.set(shadow.clone()).is_err() {
        return;
    }
    let (start, len) = shadow.span();
    RANGE[0].store(start, Ordering::Release);
    RANGE[1].store(start + len, Ordering::Release);
    tracing::info!(
        "the title's graphics heap {start:#x}+{len:#x}: one buffer in the card's memory, fed from title memory at the title's statements (VICTORY_HEAP_FEED); no refresh, no write watch, what shaders write stays on the card"
    );
}

/// The title states that `[address, address + len)` of its graphics heap is
/// written and final: what of it lies in the fed heap, less the card's own
/// ranges ([`cards_own`]), goes up before the next submission.
pub fn written(address: usize, len: usize, event: Event) {
    let i = event as usize;
    CALLS[i].fetch_add(1, Ordering::Relaxed);
    BYTES[i].fetch_add(len as u64, Ordering::Relaxed);
    let Some(fed) = FED.get() else {
        return;
    };
    let (start, end) = (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize);
    let (from, to) = (address.max(start), address.saturating_add(len).min(end));
    if from >= to {
        return;
    }
    let own = CARDS_OWN.lock().unwrap_or_else(|e| e.into_inner());
    let mut kept = 0;
    for (a, b) in outside(from, to, &own) {
        fed.resend(a - start, b - start);
        kept += b - a;
    }
    drop(own);
    FED_BYTES[0].fetch_add(kept as u64, Ordering::Relaxed);
    FED_BYTES[1].fetch_add((to - from - kept) as u64, Ordering::Relaxed);
}

/// The layer itself wrote title memory `[at, at + len)` on the CPU (a value
/// a title list writes when it has run, a title copy carried out in
/// memory): what of it lies in the fed heap goes up as a statement's does,
/// since title memory is the truth of every byte the CPU writes there.
pub(crate) fn layer_wrote(at: usize, len: usize) {
    let (start, end) = (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize);
    if end != 0 && at < end && at.saturating_add(len) > start {
        written(at, len, Event::Layer);
    }
}

/// `[from, to)` without the ranges in `skip` (sorted and apart), in order.
fn outside(from: usize, to: usize, skip: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = from;
    for &(a, b) in skip.iter().filter(|&&(a, b)| a < to && b > from) {
        if a > at {
            out.push((at, a));
        }
        at = at.max(b);
    }
    if at < to {
        out.push((at, to));
    }
    out
}

/// A named part of the heap's title memory, `[from, to)` ([`regions`]).
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub name: &'static str,
    pub from: usize,
    pub to: usize,
}

/// The heap's named parts, as the hooks last told them.
static REGIONS: Mutex<Vec<Region>> = Mutex::new(Vec::new());

/// The heap's named parts (the frame heaps' buffers, the gpupool region).
pub fn regions(named: &[Region]) {
    let mut regions = REGIONS.lock().unwrap_or_else(|e| e.into_inner());
    if regions.is_empty() {
        for r in named {
            tracing::debug!(name = r.name, from = format_args!("{:#x}", r.from), to = format_args!("{:#x}", r.to), "graphics heap feed: a region of the heap");
        }
    }
    regions.clear();
    regions.extend_from_slice(named);
}

/// The ranges the card alone writes (the frame heaps the title's CPU never
/// writes), `[from, to)`.
static CARDS_OWN: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

/// The ranges the card alone writes, as of this flip: sorted, and those
/// that touch joined (what [`written`] leaves out).
pub fn cards_own(ranges: &[(usize, usize)]) {
    let mut sorted: Vec<(usize, usize)> = ranges.iter().copied().filter(|&(a, b)| a < b).collect();
    sorted.sort_unstable();
    let mut own = CARDS_OWN.lock().unwrap_or_else(|e| e.into_inner());
    own.clear();
    for (a, b) in sorted {
        match own.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => own.push((a, b)),
        }
    }
}

/// The transient pool's title range `[from, to)`.
static TRANSIENT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The title's transient pool is `[range.0, range.1)` of title memory.
pub fn transient_pool(range: (usize, usize)) {
    TRANSIENT[0].store(range.0 as u64, Ordering::Relaxed);
    TRANSIENT[1].store(range.1 as u64, Ordering::Relaxed);
}

/// The title's frame heaps flipped (after the flip's own ranges were told).
pub fn flipped() {
    FLIPS.fetch_add(1, Ordering::Relaxed);
}

/// For the frame-rate line: what the title stated written, per frame, by kind.
pub(crate) fn line(frames: f64) {
    if !on() || frames <= 0.0 {
        return;
    }
    let mut parts = Vec::with_capacity(EVENTS);
    let mut all = 0.0;
    for e in Event::ALL {
        let calls = CALLS[e as usize].swap(0, Ordering::Relaxed) as f64 / frames;
        let mb = BYTES[e as usize].swap(0, Ordering::Relaxed) as f64 / frames / (1 << 20) as f64;
        all += mb;
        if calls > 0.0 {
            parts.push(format!("{} {calls:.1} ({mb:.2} MB)", e.words()));
        }
    }
    let flips = FLIPS.swap(0, Ordering::Relaxed) as f64 / frames;
    let own: usize = CARDS_OWN.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(a, b)| b - a).sum();
    let [sent, refused] = [0, 1].map(|i| FED_BYTES[i].swap(0, Ordering::Relaxed) as f64 / frames / (1 << 20) as f64);
    let fed = if FED.get().is_some() {
        format!("{sent:.2} MB of it marked to go up, {refused:.2} MB in the card's own ranges left out")
    } else {
        "the heap not fed (yet)".to_owned()
    };
    tracing::info!(
        "graphics heap feed, per frame: {all:.2} MB stated written by the title in {}; {fed}; {flips:.2} flips; {:.0} MB of the heap the card's own",
        if parts.is_empty() { "nothing".to_owned() } else { parts.join(", ") },
        own as f64 / (1 << 20) as f64,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kinds are counted apart, and a line takes the counts.
    #[test]
    fn statements_are_counted_by_kind() {
        HOOKED.store(true, Ordering::Relaxed);
        written(0x1000, 64, Event::WriteBack);
        written(0x2000, 32, Event::WriteBack);
        written(0x3000, 16, Event::Material);
        assert_eq!(CALLS[Event::WriteBack as usize].load(Ordering::Relaxed), 2);
        assert_eq!(BYTES[Event::WriteBack as usize].load(Ordering::Relaxed), 96);
        assert_eq!(BYTES[Event::Material as usize].load(Ordering::Relaxed), 16);
        line(1.0);
        assert_eq!(CALLS[Event::WriteBack as usize].load(Ordering::Relaxed), 0);
    }

    /// The card's own ranges are cut out of a statement, and touching ones
    /// joined first.
    #[test]
    fn the_cards_own_ranges_are_left_out() {
        assert_eq!(outside(0, 100, &[(10, 20), (30, 40)]), vec![(0, 10), (20, 30), (40, 100)]);
        assert_eq!(outside(15, 35, &[(10, 20), (30, 40)]), vec![(20, 30)]);
        assert_eq!(outside(0, 10, &[(10, 20)]), vec![(0, 10)]);
        assert!(outside(12, 18, &[(10, 20)]).is_empty());
        cards_own(&[(30, 40), (10, 20), (20, 25), (50, 50)]);
        assert_eq!(*CARDS_OWN.lock().unwrap(), vec![(10, 25), (30, 40)]);
    }
}
