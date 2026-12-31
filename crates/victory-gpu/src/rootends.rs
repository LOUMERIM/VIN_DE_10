//! Diagnostics (`VICTORY_ROOT_ENDS=1`; off by default): root views that may
//! read on past the end of the host copy they are bound to.
//!
//! A root view has no length. Outside the title's buffer objects it is bound
//! to the copy of its 4 MiB window (`crate::shadow::find` without a length),
//! and what a program reads behind the window's end is not the title's: zeros
//! for a view with a bound (`crate::pipeline::host::bounded_root_srvs`),
//! whatever lies there, or no memory at all, for a constant buffer. The title
//! sees one stretch of memory there.
//!
//! Every half minute: how many root views were bound, how many of them outside
//! buffer objects, how many of those with their window's end near ([`NEAR`])
//! and the title's memory going on behind it, with bytes that are not zero;
//! and each such place once, the first [`TOLD`] of them.
//!
//! Whether anything reaches over an end: of each such place, the last view
//! before the end and the first one ever bound behind it. What the title puts
//! side by side begins where the one before ends: a first one that begins on
//! the end itself says nothing lies across it, one that begins behind it says
//! that the last view may ([`across`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// How near an end counts, for constants and for other views: a constant
/// buffer has 64 KiB at most, and most have less than 4; a vertex stream may
/// reach megabytes.
const NEAR: [u64; 2] = [4 << 10, 256 << 10];

/// Windows end on multiples of this.
const WINDOW: u64 = 4 << 20;

/// Places told of.
const TOLD: usize = 32;

const KINDS: [&str; 2] = ["constant buffers", "other views"];

pub(crate) fn on() -> bool {
    crate::asked!("VICTORY_ROOT_ENDS")
}

/// By kind: bound, bound without a copy, outside buffer objects, near an end,
/// near one with the title's bytes behind it.
static COUNTS: [[AtomicU64; 5]; 2] = [const { [const { AtomicU64::new(0) }; 5] }; 2];

/// The places near an end with bytes behind it (window's end, kind): how often
/// bound, and the fewest bytes left.
static PLACES: Mutex<BTreeMap<(u64, usize), (u64, u64)>> = Mutex::new(BTreeMap::new());

/// Addresses bound within the first [`NEAR`] of a window (views of kind 1).
static STARTS: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());

/// Of the ends `places` (end, fewest bytes left before it): those where the
/// first of `starts` behind it does not begin on it, as (end, bytes before,
/// bytes behind); and how many begin on it. Ends with no start behind them in
/// reach are in neither.
fn across(places: impl Iterator<Item = (u64, u64)>, starts: &BTreeSet<u64>) -> (Vec<(u64, u64, u64)>, usize) {
    let (mut over, mut flush) = (Vec::new(), 0);
    for (end, before) in places {
        match starts.range(end..end + NEAR[1]).next() {
            Some(&start) if start == end => flush += 1,
            Some(&start) => over.push((end, before, start - end)),
            None => {}
        }
    }
    (over, flush)
}

/// Of a view at `address` with `left` bytes to its copy's end: whether that end
/// is a window's and near.
fn near(kind: usize, address: u64, left: u64) -> bool {
    left < NEAR[kind] && (address + left).is_multiple_of(WINDOW)
}

/// Whether the title's memory from `at` on is there and not all zeros.
fn goes_on(at: u64) -> bool {
    const LOOK: usize = 256;
    let mut bytes = [0u8; LOOK];
    // (Through the kernel: a page that is missing reads as zeros.)
    crate::host::copy_mapped(bytes.as_mut_ptr(), at as *const u8, LOOK, false);
    bytes.iter().any(|&b| b != 0)
}

/// A root view is bound at `address`; `copy`: the bytes left of its copy and
/// whether that is a window outside the title's buffer objects.
pub(crate) fn note(srv: bool, address: u64, copy: Option<(u64, bool)>) {
    if !on() {
        return;
    }
    let kind = usize::from(srv);
    let count = |i: usize| COUNTS[kind][i].fetch_add(1, Relaxed);
    count(0);
    let Some((left, window)) = copy else {
        count(1);
        return;
    };
    if !window {
        return;
    }
    count(2);
    if srv && address % WINDOW < NEAR[1] {
        STARTS.lock().unwrap_or_else(|e| e.into_inner()).insert(address);
    }
    if !near(kind, address, left) {
        return;
    }
    count(3);
    let end = address + left;
    let mut places = PLACES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(place) = places.get_mut(&(end, kind)) {
        *place = (place.0 + 1, place.1.min(left));
        count(4);
    } else if goes_on(end) {
        count(4);
        places.insert((end, kind), (1, left));
        if places.len() <= TOLD {
            tracing::info!(
                "root ends: {} at {address:#x}, {left} bytes before the end of its window; the title's memory goes on there",
                KINDS[kind]
            );
        }
    }
}

/// With the memory lines.
pub(crate) fn say() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if !on() || now.saturating_sub(LAST.load(Relaxed)) < 30_000 {
        return;
    }
    LAST.store(now, Relaxed);
    let ends: Vec<(u64, u64)> =
        PLACES.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(k, _)| k.1 == 1).map(|(k, v)| (k.0, v.1)).collect();
    let places = ends.len();
    let (over, flush) = across(ends.into_iter(), &STARTS.lock().unwrap_or_else(|e| e.into_inner()));
    let shown: Vec<String> = over.iter().take(12).map(|(end, before, behind)| format!("{end:#x} -{before} +{behind}")).collect();
    tracing::info!(
        "root ends: at {flush} ends the next view begins on the end, at {} behind it (the last view may lie across): {}",
        over.len(),
        shown.join(", ")
    );
    let told = (0..2)
        .map(|k| {
            let [bound, none, windows, near, on] = [0, 1, 2, 3, 4].map(|i| COUNTS[k][i].swap(0, Relaxed));
            format!(
                "{} {bound} bound, {none} without a copy, {windows} outside buffer objects, {near} near their window's end, {on} \
                 of those with the title's bytes behind it",
                KINDS[k]
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    tracing::info!("root ends (VICTORY_ROOT_ENDS=1), since the last line: {told}; {places} such places since the start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_lies_across_an_end_the_next_does_not_begin_on() {
        let starts = BTreeSet::from([4 * WINDOW, 5 * WINDOW + 4096, 9 * WINDOW]);
        let places = [(4 * WINDOW, 100), (5 * WINDOW, 8192), (6 * WINDOW, 16)];
        assert_eq!(across(places.into_iter(), &starts), (vec![(5 * WINDOW, 8192, 4096)], 1));
    }

    #[test]
    fn only_a_near_end_of_a_window_counts() {
        let end = 7 * WINDOW;
        assert!(near(0, end - 256, 256));
        assert!(!near(0, end - (8 << 10), 8 << 10));
        assert!(near(1, end - (8 << 10), 8 << 10));
        // A copy that ends elsewhere is a buffer object's.
        assert!(!near(0, end - 512, 256));
    }
}
