//! What of a page that a range holds in part was taken, and when.
//!
//! A copy notes for each 64 KiB page the asking after which it took the page
//! whole. The pages at the two ends of a range that the range holds in part
//! were not noted: at each refresh of a range that was neither the last one
//! nor the longest they were copied again from title memory, written since
//! or not. Where what shaders write stays on the card
//! (`VICTORY_WC_NO_BACK`), title memory has old bytes there, and they went
//! over what a shader had written between the two refreshes.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Whether the parts are noted (`VICTORY_ENDS_TAKEN`, on by default; 0: as
/// before).
pub(super) fn on() -> bool {
    crate::toggled!("VICTORY_ENDS_TAKEN")
}

/// Parts not copied again, as nothing was written since, since the last
/// frame line: how many, their bytes, and how many of them in copies whose
/// shader writes stay on the card.
static KEPT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// A part of `bytes` was not copied again; `left`: of a copy whose shader
/// writes stay on the card.
pub(super) fn kept(bytes: usize, left: bool) {
    KEPT[0].fetch_add(1, Relaxed);
    KEPT[1].fetch_add(bytes as u64, Relaxed);
    KEPT[2].fetch_add(u64::from(left), Relaxed);
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    let [parts, bytes, left] = [0, 1, 2].map(|i| KEPT[i].swap(0, Relaxed) as f64 / frames);
    if parts > 0.0 {
        tracing::info!(
            "per frame, parts of pages at the ends of ranges not copied again (VICTORY_ENDS_TAKEN): {parts:.0}, {:.2} MB, {left:.1} \
             of them where what shaders write stays on the card",
            bytes / 1e6
        );
    }
}

/// The parts of a page noted at most: then the oldest goes.
const MOST: usize = 8;

/// By page (of title memory): parts of it that were taken, from and to, and
/// the asking after which each was.
#[derive(Default)]
pub(super) struct Ends(HashMap<usize, Vec<(usize, usize, u64)>>);

impl Ends {
    /// The latest asking after which `[from, to)` of `page` was taken (0:
    /// none is known).
    pub(super) fn taken(&self, page: usize, from: usize, to: usize) -> u64 {
        let parts = self.0.get(&page).map_or(&[][..], |parts| parts);
        parts.iter().filter(|p| p.0 <= from && to <= p.1).map(|p| p.2).max().unwrap_or(0)
    }

    /// `[from, to)` of `page` is taken after asking `now`; `write`: that of
    /// the title's last write in the page.
    pub(super) fn take(&mut self, page: usize, from: usize, to: usize, now: u64, write: u64) {
        let parts = self.0.entry(page).or_default();
        let (mut a, mut b) = (from, to);
        parts.retain(|&(l, h, at)| {
            // What was taken after the last write is still as it was: one
            // with this, if they touch.
            let joins = write <= at && l <= b && a <= h;
            if joins {
                (a, b) = (a.min(l), b.max(h));
            }
            !joins && !(from <= l && h <= to)
        });
        if parts.len() >= MOST
            && let Some(oldest) = (0..parts.len()).min_by_key(|&i| parts[i].2)
        {
            parts.swap_remove(oldest);
        }
        parts.push((a, b, now));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PAGE, Shadow};
    use super::*;

    #[test]
    fn parts_of_a_page() {
        let mut ends = Ends::default();
        assert_eq!(ends.taken(7, 100, 200), 0);
        ends.take(7, 100, 200, 5, 0);
        assert_eq!(ends.taken(7, 120, 200), 5);
        assert_eq!(ends.taken(7, 90, 200), 0);
        assert_eq!(ends.taken(8, 120, 200), 0);
        // Nothing written since: one with what it touches.
        ends.take(7, 200, 300, 6, 0);
        assert_eq!(ends.taken(7, 100, 300), 6);
        // Written since (at 7): the part taken before says so.
        ends.take(7, 250, 400, 8, 7);
        assert_eq!(ends.taken(7, 100, 300), 6);
        assert_eq!(ends.taken(7, 250, 400), 8);
        assert_eq!(ends.taken(7, 100, 400), 0);
        // No more than so many: the oldest goes.
        for i in 0..MOST {
            ends.take(7, 1000 + 20 * i, 1010 + 20 * i, 20 + i as u64, 0);
        }
        assert_eq!(ends.taken(7, 100, 300), 0);
        assert_eq!(ends.taken(7, 1000 + 20 * (MOST - 1), 1001 + 20 * (MOST - 1)), 19 + MOST as u64);
    }

    /// The ends of a range are not copied again over what a shader wrote in
    /// the copy, unless the title wrote there.
    #[test]
    fn the_ends_of_a_range_are_taken_once() {
        let room = vec![7u8; 5 * PAGE];
        let title = (room.as_ptr() as usize).next_multiple_of(PAGE);
        let mut side = vec![0u8; 4 * PAGE];
        let copy = Shadow::unbacked(title as u64, side.as_mut_ptr(), side.len() as u64, true);
        // Three ranges, each with a page in part at both ends.
        let ranges = [(100, PAGE + 300), (PAGE + 400, 2 * PAGE + 80), (2 * PAGE + 96, 4 * PAGE - 40)];
        let refresh = |i: usize, now, written: &[(usize, u64)]| {
            let (a, b): (usize, usize) = ranges[i];
            copy.copy_stale(title + a, title + b, now, written);
            super::super::joined(copy.take_dirty())
        };
        for (i, &range) in ranges.iter().enumerate() {
            assert_eq!(refresh(i, 1 + i as u64, &[]), [range]);
        }
        for i in 0..3 {
            assert_eq!(refresh(i, 4 + i as u64, &[]), []);
        }
        // The title wrote in the second page.
        let written = [(title / PAGE + 1, 8)];
        assert!(!refresh(0, 9, &written).is_empty());
        assert_eq!(refresh(2, 10, &written), []);
    }
}
