//! Copies of the title's whose bytes reach title memory only when their
//! submission lands ([`super::tell`]).
//!
//! A buffer copy is done in title memory when its list is submitted, unless
//! flights in the air may write its source or destination: then the landing
//! puts there what the card made (`crate::host::place`, `card_steps`). The
//! skinning passes write through a view of the title's whole 174 MB heap, so
//! that is every copy into that heap. The title moves its loaded data about
//! in it with such copies and goes on with the data at the new place as soon
//! as it hears that the card is done: told early it read what lay there
//! before (run nodred2-k of 2026-12-22: a list's node in an array of indices,
//! six minutes in).
//!
//! So the title is not told early of a frame with such a copy into a large
//! buffer; it waits for the landing, as without the switch. Copies into small
//! buffers are the title's read-backs, every frame's: those are numbers, and
//! it reads the ones of a frame before.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// A destination's host copy of this many bytes is memory things are loaded
/// into.
const LARGE: u64 = 16 << 20;

/// The submissions with such copies that may still be in the air.
static LEFT: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// Since the last frame line: copies noted, the title's waits that were not
/// cut short for them.
static STATS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// By source's and destination's host copies (from, bytes): how many, bytes,
/// the last destination.
#[cfg(feature = "diagnostics")]
type Pairs = std::collections::BTreeMap<((u64, u64), (u64, u64)), (u64, u64, usize)>;
#[cfg(feature = "diagnostics")]
static PAIRS: Mutex<Pairs> = Mutex::new(Pairs::new());

/// The submission being prepared leaves a copy of `_len` bytes to its
/// landing, to `_dst` in the host copy `to` (from, bytes), out of `_from`.
pub(crate) fn left_to_landing(_from: (u64, u64), to: (u64, u64), _dst: usize, _len: usize) {
    #[cfg(feature = "diagnostics")]
    {
        super::trail::note(super::trail::What::Copied, _dst, _len, crate::shadow::being_prepared());
        let mut pairs = PAIRS.lock().unwrap_or_else(|e| e.into_inner());
        let pair = pairs.entry((_from, to)).or_insert((0, 0, 0));
        *pair = (pair.0 + 1, pair.1 + _len as u64, _dst);
    }
    if to.1 < LARGE {
        return;
    }
    STATS[0].fetch_add(1, Relaxed);
    let number = crate::shadow::being_prepared();
    let mut left = LEFT.lock().unwrap_or_else(|e| e.into_inner());
    if left.last() != Some(&number) {
        let landed = crate::host::landed();
        left.retain(|&n| n > landed);
        left.push(number);
    }
}

/// Whether the title has to wait for `flight` itself: it, or one ahead of it
/// still in the air, has such a copy.
pub(super) fn holds(flight: u64) -> bool {
    let landed = crate::host::landed();
    let holds = LEFT.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|&n| n > landed && n <= flight);
    STATS[1].fetch_add(u64::from(holds), Relaxed);
    holds
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(super) fn log(frames: f64) {
    let [n, held] = [0, 1].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    let mut pairs: Vec<_> = std::mem::take(&mut *PAIRS.lock().unwrap_or_else(|e| e.into_inner())).into_iter().collect();
    pairs.sort_by_key(|p| std::cmp::Reverse(p.1.0));
    if !pairs.is_empty() {
        let most: Vec<String> = pairs
            .iter()
            .take(8)
            .map(|(((a, n), (b, m)), (times, bytes, last))| {
                format!("{a:#x}+{n:#x} to {b:#x}+{m:#x} {:.2}x {:.1} KB (last {last:#x})", *times as f64 / frames.max(1e-9), *bytes as f64 / 1024.0 / frames.max(1e-9))
            })
            .collect();
        tracing::info!(
            "per frame, the title's copies left to their landing: {n:.2} into large buffers, {held:.1} looks at a wait that was \
             not cut short for them (VICTORY_TELL_AHEAD); by source and destination: {}",
            most.join("; ")
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_copies_into_large_buffers_hold_the_title() {
        crate::shadow::preparing(u64::MAX - 1);
        super::left_to_landing((0x1000, 0x100), (0x2000, 0x1000), 0x2000, 16);
        assert!(!super::holds(u64::MAX));
        super::left_to_landing((0x1000, 0x100), (0x1000_0000, super::LARGE), 0x1000_0000, 16);
        assert!(super::holds(u64::MAX));
        assert!(!super::holds(u64::MAX - 2));
        super::LEFT.lock().unwrap().clear();
        crate::shadow::preparing(0);
    }
}
