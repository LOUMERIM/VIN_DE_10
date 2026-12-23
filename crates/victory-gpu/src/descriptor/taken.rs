//! Which of a heap's dynamic slots are taken (by lists not yet reset), and
//! where the next free ones are.
//!
//! Taken and given back without a lock: it was a list of bytes under one,
//! which every table a draw makes and every list that has run go by, and a
//! thread that lost its core in there kept all others out, 3 to 8 ms a frame
//! of the translating threads (timelines of 2026-12-21).

use std::sync::atomic::{
    AtomicU32, AtomicU64,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
};

pub(super) struct Taken {
    /// A bit for each slot.
    words: Box<[AtomicU64]>,
    count: u32,
    /// Where the search starts.
    next: AtomicU32,
    /// How many slots are free: with fewer than a table needs, the search is
    /// not made. Once the world had taken them all, every later table of the
    /// frame searched every slot before it was refused.
    free: AtomicU32,
    /// The shortest table that found no run of free slots since slots were
    /// last given back (`u32::MAX`: none). Until something is given back the
    /// free runs only shrink, so a table of that length or longer is refused
    /// without the search. Enough slots were free, but in pieces, and every
    /// such table walked the whole ring before it was refused: 0.33 ms each
    /// with 131,072 slots, 1.0 s of the recording threads in a frame that
    /// refused 3,143 (run 45).
    too_long: AtomicU32,
    /// Times slots were given back.
    given: AtomicU64,
}

/// The words `first..first + n` lie in, each with their bits of it.
fn parts(first: u32, n: u32) -> impl DoubleEndedIterator<Item = (usize, u64)> {
    let end = first + n;
    (first / 64..end.div_ceil(64)).map(move |word| {
        let from = first.max(word * 64) - word * 64;
        let to = end.min(word * 64 + 64) - word * 64;
        (word as usize, (u64::MAX >> (64 - (to - from))) << from)
    })
}

impl Taken {
    pub(super) fn new(count: u32) -> Self {
        Taken {
            words: (0..count.div_ceil(64)).map(|_| AtomicU64::new(0)).collect(),
            count,
            next: AtomicU32::new(0),
            free: AtomicU32::new(count),
            too_long: AtomicU32::new(u32::MAX),
            given: AtomicU64::new(0),
        }
    }

    /// Whether slot `at` is taken.
    #[cfg(feature = "diagnostics")]
    pub(super) fn is(&self, at: u32) -> Option<bool> {
        (at < self.count).then(|| self.words[at as usize / 64].load(Relaxed) >> (at % 64) & 1 != 0)
    }

    /// The first run of `n` free slots within `from..to`.
    fn run(&self, n: u32, from: u32, to: u32) -> Option<u32> {
        let mut at = from;
        // Free from `began` up to `at`.
        let mut began = from;
        while at < to {
            // The slots from `at` on in its word, as far as they are the same.
            let word = self.words[at as usize / 64].load(Relaxed) >> (at % 64);
            let left = 64 - at % 64;
            if word & 1 != 0 {
                at += word.trailing_ones().min(left);
                began = at;
            } else {
                at += word.trailing_zeros().min(left);
                if at.min(to) - began >= n {
                    return Some(began);
                }
            }
        }
        None
    }

    /// Takes `n` consecutive free slots: the first one.
    pub(super) fn take(&self, n: u32) -> Option<u32> {
        if n == 0 || n > self.count {
            return None;
        }
        loop {
            if self.free.load(Relaxed) < n || n >= self.too_long.load(Relaxed) {
                return None;
            }
            let given = self.given.load(Acquire);
            let next = self.next.load(Relaxed);
            // From `next` on, then from the start (up to where a run that
            // lies across `next` ends; none lies across the end).
            let found = self.run(n, next, self.count).or_else(|| self.run(n, 0, (next + n - 1).min(self.count)));
            let Some(first) = found else {
                self.too_long.fetch_min(n, AcqRel);
                if self.given.load(Acquire) != given {
                    self.too_long.store(u32::MAX, Release);
                }
                return None;
            };
            // Who moves the start on takes the run: the others look behind it.
            let after = (first + n) % self.count;
            if self.next.compare_exchange(next, after, AcqRel, Relaxed).is_err() || !self.claim(first, n) {
                std::hint::spin_loop();
                continue;
            }
            self.free.fetch_sub(n, Relaxed);
            return Some(first);
        }
    }

    /// Takes these slots, if all of them are free.
    fn claim(&self, first: u32, n: u32) -> bool {
        for (i, (word, bits)) in parts(first, n).enumerate() {
            let had = self.words[word].fetch_or(bits, AcqRel);
            if had & bits != 0 {
                self.words[word].fetch_and(!(bits & !had), AcqRel);
                for (word, bits) in parts(first, n).take(i) {
                    self.words[word].fetch_and(!bits, AcqRel);
                }
                return false;
            }
        }
        true
    }

    /// Gives back slots `first..first + n`.
    pub(super) fn give(&self, first: u32, n: u32) {
        let n = n.min(self.count.saturating_sub(first));
        if n == 0 {
            return;
        }
        let given: u32 = parts(first, n).map(|(word, bits)| (self.words[word].fetch_and(!bits, AcqRel) & bits).count_ones()).sum();
        self.free.fetch_add(given, Relaxed);
        self.given.fetch_add(1, AcqRel);
        self.too_long.store(u32::MAX, Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_held_until_given_back() {
        let taken = Taken::new(1000);
        assert_eq!((taken.take(900), taken.take(60)), (Some(0), Some(900)));
        assert_eq!(taken.take(50), None);
        assert_eq!(taken.take(1001), None);
        taken.give(0, 50);
        assert_eq!(taken.take(50), Some(0));
        assert_eq!(taken.take(40), Some(960));
        assert_eq!((taken.take(1), taken.free.load(Relaxed)), (None, 0));
        // Given back twice counts once.
        taken.give(7, 3);
        taken.give(5, 5);
        assert_eq!(taken.free.load(Relaxed), 5);
        assert_eq!((taken.take(6), taken.take(5)), (None, Some(5)));
    }

    #[test]
    fn a_run_across_the_start_of_the_search_is_found_and_none_across_the_end() {
        let taken = Taken::new(200);
        assert_eq!((taken.take(1), taken.take(2), taken.take(2), taken.take(195)), (Some(0), Some(1), Some(3), Some(5)));
        taken.give(1, 2);
        assert_eq!(taken.take(2), Some(1));
        taken.give(1, 4);
        assert_eq!((taken.take(4), taken.take(1)), (Some(1), None));
        taken.give(0, 1);
        taken.give(199, 1);
        assert_eq!(taken.take(2), None);
        // (The next is refused without a search.)
        assert_eq!(taken.too_long.load(Relaxed), 2);
        assert_eq!((taken.take(1), taken.take(1)), (Some(199), Some(0)));
    }

    #[test]
    fn threads_never_hold_the_same_slot() {
        let taken = Taken::new(4096);
        let owner: Vec<AtomicU32> = (0..4096).map(|_| AtomicU32::new(0)).collect();
        std::thread::scope(|s| {
            for me in 1..=6u32 {
                let (taken, owner) = (&taken, &owner);
                s.spawn(move || {
                    let mut mine = std::collections::VecDeque::new();
                    for round in 0..20_000u32 {
                        let n = 1 + (round * 7 + me * 13) % 90;
                        if let Some(first) = taken.take(n) {
                            for at in first..first + n {
                                assert_eq!(owner[at as usize].swap(me, AcqRel), 0);
                            }
                            mine.push_back((first, n));
                        }
                        if mine.len() > 8 {
                            let (first, n) = mine.pop_front().unwrap();
                            for at in first..first + n {
                                assert_eq!(owner[at as usize].swap(0, AcqRel), me);
                            }
                            taken.give(first, n);
                        }
                    }
                    for (first, n) in mine {
                        (first..first + n).for_each(|at| owner[at as usize].store(0, Relaxed));
                        taken.give(first, n);
                    }
                });
            }
        });
        assert_eq!(taken.free.load(Relaxed), 4096);
        assert!(taken.words.iter().all(|w| w.load(Relaxed) == 0));
    }
}
