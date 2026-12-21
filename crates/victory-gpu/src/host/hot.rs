//! The compare of a large declared range of a copy in the card's memory
//! looks only at the pieces found changed lately and at a turn of the
//! others (`VICTORY_HOT_COMPARE=1`; off by default).
//!
//! A view over a whole heap declares a shader's writes as the whole copy:
//! the title's 174 MB heap (a table view, ~11 a frame), compared twice a
//! frame, was 5,568 of the 5,946 pieces the card compared a frame, and ~48
//! of its pieces were found changed (run cmp-k, 2026-12-19). The compare
//! read ~380 MB a frame for that, ~3 ms of the card's.
//!
//! What changes: a piece of such a range that the card writes for the first
//! time (or for the first time in [`KEEP`] compares) is found by the turn,
//! within [`TURN`] compares of the range, not by the next compare; until
//! then what was there before stays in title memory. A piece is compared
//! against the hash it had when it was last compared or sent up, so a write
//! is not lost by waiting, only seen later. A piece sent up that the latest
//! compare did not look at is not hashed again ([`split`]): its new hash
//! would hold a write of the card's that no compare has found.
//!
//! Measured (seg-hot1-k, before [`split`], when every piece sent up was
//! left to the next compare): 1,240 pieces compared as lately changed and
//! ~270 in turn of the 5,568, none found late; the compare 1.54 ms of the
//! card's against 2.98; but ~200 pieces a frame sent up came back as
//! changed (the CPU's own writes), fetched for nothing.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::shadow::{CardSpan, Shadow};

/// Declared spans of at least this many pieces (16 MiB) are taken so.
const LARGE: u32 = 256;
/// Each compare of such a range also looks at this share of its other
/// pieces, in turn.
const TURN: u32 = 16;
/// A piece found changed is looked at in every compare of its range for
/// this many compares after.
const KEEP: u64 = 2048;

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HOT_COMPARE").is_some_and(|v| v == "1"))
}

/// What is known of one copy's large range.
struct Copy {
    /// The compare (of this copy, numbered from 1) that last found each
    /// piece changed; 0: none.
    last: Vec<u64>,
    /// The compare that last looked at each piece; 0: none.
    seen: Vec<u64>,
    /// Compares of the copy so far.
    compares: u64,
    /// Where the next turn starts, in the range's pieces.
    cursor: u32,
}

static COPIES: Mutex<Option<HashMap<u64, Copy>>> = Mutex::new(None);

/// Since the last frame line: pieces declared in large ranges, compared as
/// lately changed, compared in turn; changed among the first, changed among
/// the second (found late); sent up and left to the next compare.
static COUNTS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// The parts of `span` of `shadow` to compare, each with whether it is of
/// the turn (`Some(true)`), lately changed (`Some(false)`), or the whole
/// range as before (`None`).
pub(crate) fn parts(shadow: &Shadow, span: CardSpan) -> Vec<(CardSpan, Option<bool>)> {
    if !on() || span.pieces < LARGE {
        return vec![(span, None)];
    }
    let mut all = COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let copy = all.get_or_insert_with(HashMap::new).entry(shadow.id()).or_insert(Copy { last: Vec::new(), seen: Vec::new(), compares: 0, cursor: 0 });
    copy.compares += 1;
    let now = copy.compares;
    let end = (span.first + span.pieces) as usize;
    if copy.last.len() < end {
        copy.last.resize(end, 0);
    }
    if copy.seen.len() < end {
        copy.seen.resize(end, 0);
    }
    COUNTS[0].fetch_add(u64::from(span.pieces), Ordering::Relaxed);
    // The first compares whole, as before.
    if now <= 2 {
        copy.seen[span.first as usize..end].iter_mut().for_each(|s| *s = now);
        return vec![(span, None)];
    }
    let n = span.pieces;
    let turn = n.div_ceil(TURN);
    let start = copy.cursor % n;
    copy.cursor = (start + turn) % n;
    let kind = |i: u32| {
        let l = copy.last[(span.first + i) as usize];
        if l != 0 && now - l <= KEEP {
            Some(false)
        } else if (i + n - start) % n < turn {
            Some(true)
        } else {
            None
        }
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let Some(t) = kind(i) else {
            i += 1;
            continue;
        };
        let mut j = i + 1;
        while j < n && kind(j) == Some(t) {
            j += 1;
        }
        let (lo, _) = shadow.card_piece(&span, i);
        let (_, hi) = shadow.card_piece(&span, j - 1);
        if lo < hi {
            let part = shadow.card_run(lo, hi);
            COUNTS[if t { 2 } else { 1 }].fetch_add(u64::from(part.pieces), Ordering::Relaxed);
            let seen = (part.first + part.pieces) as usize;
            if copy.seen.len() < seen {
                copy.seen.resize(seen, 0);
            }
            copy.seen[part.first as usize..seen].iter_mut().for_each(|s| *s = now);
            out.push((part, Some(t)));
        }
        i = j;
    }
    out
}

/// The compare's results for a part [`parts`] gave: `changed(p)` for its
/// piece `p`.
pub(crate) fn found(shadow: &Shadow, span: &CardSpan, turn: bool, changed: impl Fn(u32) -> bool) {
    let mut all = COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(copy) = all.as_mut().and_then(|all| all.get_mut(&shadow.id())) else {
        return;
    };
    let now = copy.compares;
    let mut n = 0;
    for p in 0..span.pieces {
        if changed(p)
            && let Some(l) = copy.last.get_mut((span.first + p) as usize)
        {
            *l = now;
            n += 1;
        }
    }
    COUNTS[if turn { 4 } else { 3 }].fetch_add(n, Ordering::Relaxed);
}

/// Whether the pieces of `shadow` sent up go through [`split`]: a copy
/// whose large range is taken in parts, past its first compares. Hashed
/// again, a piece the card wrote and no compare has looked at since would
/// hold the card's write in its new hash, and the write would never be
/// found.
pub(crate) fn tracked(shadow: &Shadow) -> bool {
    on() && COPIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|all| all.get(&shadow.id())).is_some_and(|c| c.compares > 2)
}

/// Of pieces `run` of a [`tracked`] copy just sent up: the parts to hash
/// again, as before, which the copy's latest compare looked at (what the
/// card wrote there before it was found by that compare). The others are
/// not hashed again: the copy's next compare looks at them (they differ
/// from their hash, are fetched and merged once: what the CPU wrote is in
/// title memory already, what the card wrote goes there), and they stay
/// looked at for [`KEEP`] compares, so the next time they are sent up they
/// are hashed again.
pub(crate) fn split(shadow: &Shadow, run: CardSpan) -> Vec<CardSpan> {
    let mut all = COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(copy) = all.as_mut().and_then(|all| all.get_mut(&shadow.id())) else {
        return vec![run];
    };
    let now = copy.compares;
    let end = (run.first + run.pieces) as usize;
    if copy.last.len() < end {
        copy.last.resize(end, 0);
    }
    if copy.seen.len() < end {
        copy.seen.resize(end, 0);
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < run.pieces {
        let fresh = |i: u32| copy.seen[(run.first + i) as usize] == now;
        let kind = fresh(i);
        let mut j = i + 1;
        while j < run.pieces && fresh(j) == kind {
            j += 1;
        }
        if kind {
            let (lo, _) = shadow.card_piece(&run, i);
            let (_, hi) = shadow.card_piece(&run, j - 1);
            if lo < hi {
                out.push(shadow.card_run(lo, hi));
            }
        } else {
            copy.last[(run.first + i) as usize..(run.first + j) as usize].iter_mut().for_each(|l| *l = now);
            COUNTS[5].fetch_add(u64::from(j - i), Ordering::Relaxed);
        }
        i = j;
    }
    out
}

/// The frame line, if on.
pub(crate) fn line(frames: f64) {
    if !on() {
        return;
    }
    let [declared, hot, turn, hot_changed, late, sent] = COUNTS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    let tracked = COPIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, HashMap::len);
    tracing::info!(
        "the compare of large declared ranges per frame (VICTORY_HOT_COMPARE): {declared:.0} pieces declared in {tracked} copies, \
         {hot:.0} compared as lately changed ({hot_changed:.1} changed), {turn:.0} in turn ({late:.1} changed: found late), \
         {sent:.0} sent up and left to the next compare"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_covers_every_piece_in_turn_compares() {
        // The cursor goes round the range in TURN steps.
        let n = 1000u32;
        let turn = n.div_ceil(TURN);
        let mut seen = vec![false; n as usize];
        let mut cursor = 0u32;
        for _ in 0..TURN {
            let start = cursor % n;
            for i in 0..n {
                if (i + n - start) % n < turn {
                    seen[i as usize] = true;
                }
            }
            cursor = (start + turn) % n;
        }
        assert!(seen.iter().all(|&s| s));
    }
}
