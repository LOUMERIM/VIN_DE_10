//! Where the title wrote since it was told of a frame early
//! (`crate::ahead`).
//!
//! What the card wrote for that frame lands after it was told, in memory the
//! title may have given out anew by then: a block it wrote in since is its
//! own (`crate::ahead::newer::block_stays`). The guards say so of a block
//! that is open. They say nothing of one whose bytes were put in beside the
//! guard ([`super::put_beside`]), nor of one the title wrote as it was, for
//! which nothing was done at all ([`super::nothing_put`]): some 300 stores
//! and 900 copies, and 800 stores and 5,000 descriptors a frame. They forget
//! one that an asking made read-only again between the telling and the
//! landing. And a block the title writes for the first time while the card's
//! bytes go in was looked at before that. A matrix of zeros and ones written
//! so was gone, and what is drawn with it was garbage for a frame (S35).
//!
//! So the title's writes are noted here from the telling until all of the
//! frame has landed ([`wrote`]), by blocks of 64 KiB, before they are made
//! and before what is there is looked at. A landing holds the block from
//! before it looks at the note until its bytes are in ([`Landing`]): what
//! the title writes comes after them, or none of them come. It takes hold
//! before it asks whether the title was told: told while a piece goes in, the
//! title's first write waits for that piece too.
//!
//! Taken out on 2026-12-24, as garbage was still seen with it: most of that
//! was the descriptors' (`crate::descriptor::later`). Without it 1,266 pieces
//! in 150 s went over blocks the title had written anew (run mk1-k).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};

use super::{BLOCK, Bits};

/// The blocks, by the address the title wrote at.
static WROTE: Bits = Bits::new();
/// The same, to be let go of at the next telling.
static LIST: Mutex<Vec<usize>> = Mutex::new(Vec::new());
/// The blocks an asking found written and made read-only again since the
/// telling, of which it is not known when they were written (diagnostics).
#[cfg(feature = "diagnostics")]
static UNSURE: Bits = Bits::new();
#[cfg(feature = "diagnostics")]
static UNSURE_LIST: Mutex<Vec<usize>> = Mutex::new(Vec::new());

thread_local! {
    /// Whether this thread has a [`Landing`]: a guard that one of its own
    /// writes opens is not waited for.
    static MINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A block's hold, by a few bits of its number.
static HOLDS: [AtomicBool; 1 << 10] = [const { AtomicBool::new(false) }; 1 << 10];

/// Since the last frame line: notes made; those that waited for a landing.
static COUNT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

fn hold_of(block: usize) -> usize {
    block.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 54
}

fn take(hold: usize) -> bool {
    let mut waited = false;
    for tries in 0u32.. {
        if HOLDS[hold].compare_exchange_weak(false, true, Acquire, Relaxed).is_ok() {
            break;
        }
        waited = true;
        if tries < 200 { std::hint::spin_loop() } else { std::thread::yield_now() }
    }
    waited
}

/// The title is about to be told of a frame early (and all it was told of
/// before has landed).
pub(crate) fn told() {
    for block in LIST.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        WROTE.clear_was(block);
    }
    #[cfg(feature = "diagnostics")]
    for block in UNSURE_LIST.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        UNSURE.clear_was(block);
    }
}

/// The title is about to write `[at, at + len)`, or to look whether that
/// would change anything.
#[inline]
pub(crate) fn wrote(at: usize, len: usize) {
    if len == 0 || crate::ahead::behind().is_none() {
        return;
    }
    noted(at, len);
}

/// [`wrote`], for any copy of the title's: those of its copies that go into
/// memory no host copy holds are not noted.
#[inline]
pub(crate) fn copied(at: usize, len: usize) {
    if len == 0 || crate::ahead::behind().is_none() || !super::VIEWS.any(at / BLOCK, (at.saturating_add(len.min(1 << 30)) - 1) / BLOCK + 1) {
        return;
    }
    noted(at, len);
}

fn noted(at: usize, len: usize) {
    if !crate::ahead::newer::by_marks() || MINE.get() {
        return;
    }
    // (A length no memory has is no write.)
    for block in at / BLOCK..=(at.saturating_add(len.min(1 << 30)) - 1) / BLOCK {
        if WROTE.any(block, block + 1) {
            continue;
        }
        let hold = hold_of(block);
        let waited = take(hold);
        let new = WROTE.try_set(block);
        HOLDS[hold].store(false, Release);
        if new {
            LIST.lock().unwrap_or_else(|e| e.into_inner()).push(block);
            COUNT[0].fetch_add(1, Relaxed);
        }
        COUNT[1].fetch_add(u64::from(waited), Relaxed);
    }
}

/// An asking found `block` written and makes it read-only again.
#[cfg(feature = "diagnostics")]
pub(super) fn asked(block: usize) {
    if crate::ahead::behind().is_some() && UNSURE.try_set(block) {
        UNSURE_LIST.lock().unwrap_or_else(|e| e.into_inner()).push(block);
    }
}

/// The card's bytes go into a block of title memory: until this is dropped
/// the title's first write into it since the telling waits.
pub(crate) struct Landing {
    views: Vec<usize>,
    holds: Vec<usize>,
}

impl Landing {
    /// For the block at `at`, and the other addresses the title sees it at.
    pub(crate) fn new(at: usize) -> Landing {
        let block = at / BLOCK;
        let mut views: Vec<usize> = crate::inplace::pages_of(block * BLOCK).into_iter().map(|page| page / BLOCK).collect();
        if !views.contains(&block) {
            views.push(block);
        }
        // (In order, each once: two landings wait for no holds of each
        // other's.)
        let mut holds: Vec<usize> = views.iter().map(|&view| hold_of(view)).collect();
        holds.sort_unstable();
        holds.dedup();
        for &hold in &holds {
            take(hold);
        }
        MINE.set(true);
        Landing { views, holds }
    }

    /// Whether the title wrote in the block since the telling.
    pub(crate) fn wrote(&self) -> bool {
        self.views.iter().any(|&view| WROTE.any(view, view + 1))
    }

    /// Whether an asking found it written since, when is not known.
    #[cfg(feature = "diagnostics")]
    pub(crate) fn unsure(&self) -> bool {
        self.views.iter().any(|&view| UNSURE.any(view, view + 1))
    }
}

impl Drop for Landing {
    fn drop(&mut self) {
        MINE.set(false);
        self.holds.iter().for_each(|&hold| HOLDS[hold].store(false, Release));
    }
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    let [notes, waited] = [0, 1].map(|i| COUNT[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if notes > 0.0 {
        tracing::info!(
            "per frame, blocks the title wrote in between being told of a frame early and its landing (VICTORY_LATE_MARKS): \
             {notes:.0}; writes that waited for a landing {waited:.2}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ahead::newer::MARKS_IN_TEST;

    /// (Of the notes and the holds alone: what the title is told of early is
    /// the whole process's.)
    #[test]
    fn a_first_write_waits_for_the_landing() {
        let (at, other) = (0x7a5_0000_0000usize, 0x7a5_0100_0000usize);
        let landing = Landing::new(at);
        assert!(!landing.wrote());
        // Of another block nothing waits (but for one of the same hold).
        assert_ne!(hold_of(at / BLOCK), hold_of(other / BLOCK));
        MARKS_IN_TEST.set(true);
        MINE.set(false);
        noted(other, 1);
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let writer = std::thread::spawn({
            let done = done.clone();
            move || {
                MARKS_IN_TEST.set(true);
                noted(at + 100, BLOCK);
                done.store(true, SeqCst);
            }
        });
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(!done.load(SeqCst) && !landing.wrote());
        // A guard this thread's own landing opens is waited for by nobody.
        MINE.set(true);
        noted(at + 200, 1);
        assert!(!landing.wrote());
        drop(landing);
        writer.join().unwrap();
        assert!(Landing::new(at).wrote() && Landing::new(at + BLOCK).wrote(), "both blocks of it");
        assert!(!Landing::new(at + 2 * BLOCK).wrote());
        for block in [at / BLOCK, at / BLOCK + 1, other / BLOCK] {
            WROTE.clear_was(block);
        }
        LIST.lock().unwrap().retain(|&block| ![at / BLOCK, at / BLOCK + 1, other / BLOCK].contains(&block));
    }
}
