//! Pages of title memory that are away for a moment, met by a copy of it
//! (`VICTORY_READ_AGAIN`, on; 0: zeros are put for them, as before).
//!
//! The runtime does not change a mapping in one step: to take one page of a
//! view away it unmaps the whole view and maps what stays again
//! ([`crate::watch::title_memory_remapping`]). A copy that came by just then
//! found pages missing that the title never gave up, and put zeros for them
//! into what the card reads: constants, where pieces stand, materials, for the
//! one frame until the next refresh. The title's own threads wait for the end
//! of such a change, and what is written into title memory is written again
//! after it; a read did neither.
//!
//! Now a page that cannot be read is asked for again if a change of mapping
//! that is under way, or has ended since the copy began, took it away
//! ([`crate::watch::went`]), once that is over. One that was not there before
//! is a hole, or new to the title, and reads as zeros at once: waiting for
//! those as well took up to 70 ms a frame while the world loads (run al4-k,
//! 2026-12-28).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

pub(super) fn on() -> bool {
    crate::toggled!("VICTORY_READ_AGAIN")
}

/// How many changes a copy waits for at most, and how long for one: who
/// changes the mapping may want a lock its thread holds.
const TIMES: u32 = 16;
const MOST: Duration = Duration::from_millis(30);

/// The step at which a stretch that was not committed is looked at again.
const K64: usize = 64 << 10;

/// Since the last frame line: copies that met pages which came back, their
/// bytes, waits given up, and microseconds waited.
static STATS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// A copy of title memory that met pages it could not read.
pub(super) struct Away {
    src: usize,
    len: usize,
    /// What [`crate::watch::changes`] said when it was known last that they
    /// were not there.
    since: u64,
    left: u32,
    back: usize,
    waited: Duration,
}

impl Away {
    /// `since`: from before the first page was asked for.
    pub(super) fn new(src: *const u8, len: usize, since: u64) -> Self {
        Away { src: src as usize, len, since, left: TIMES, back: 0, waited: Duration::ZERO }
    }

    /// Whether to ask again for the `n` bytes at `at`, which were not there: a
    /// change of mapping that took them away has ended since.
    fn over(&mut self, at: usize, n: usize) -> bool {
        if self.left == 0 || !on() && !cfg!(feature = "diagnostics") {
            return false;
        }
        if !crate::watch::went(self.since, at, n) {
            return false;
        }
        let started = Instant::now();
        let now = crate::watch::change_within(MOST);
        self.waited += started.elapsed();
        let Some(now) = now else {
            STATS[2].fetch_add(1, Relaxed);
            self.left = 0;
            return false;
        };
        let changed = now != self.since;
        self.since = now;
        self.left -= u32::from(changed);
        changed
    }

    /// `n` bytes at `at` could not be read to `to`: whether they are there
    /// now, a change of mapping being over, and were.
    pub(super) fn read(&mut self, at: *const u8, to: *mut u8, n: usize) -> bool {
        while self.over(at as usize, n) {
            if super::read(at, to, n) {
                self.back += n;
                // (Off, they are counted only.)
                return on();
            }
        }
        false
    }

    /// None of the `n` bytes from `at` on was committed: whether some are now.
    pub(super) fn there(&mut self, at: *const u8, n: usize) -> bool {
        while self.over(at as usize, n) {
            let (from, end) = (at as usize, at as usize + n);
            let starts = std::iter::successors(Some(from), |a| Some((a / K64 + 1) * K64)).take_while(|a| *a < end);
            let back: usize = starts
                .filter(|a| super::read(*a as *const u8, [0u8].as_mut_ptr(), 1))
                .map(|a| ((a / K64 + 1) * K64).min(end) - a)
                .sum();
            if back > 0 {
                self.back += back;
                return on();
            }
        }
        false
    }
}

impl Drop for Away {
    fn drop(&mut self) {
        STATS[3].fetch_add(self.waited.as_micros() as u64, Relaxed);
        if self.back == 0 {
            return;
        }
        STATS[0].fetch_add(1, Relaxed);
        STATS[1].fetch_add(self.back as u64, Relaxed);
        tracing::debug!(
            "away f{} {:#x}+{:#x}: {:#x} bytes were away for a moment, {} ({} us)",
            crate::frame::current(),
            self.src,
            self.len,
            self.back,
            if on() { "read again" } else { "zeros put" },
            self.waited.as_micros()
        );
    }
}

/// For the frame-rate line.
pub(super) fn line(frames: f64) {
    let [copies, bytes, late, us] = std::array::from_fn(|i| STATS[i].swap(0, Relaxed));
    if copies + late > 0 {
        tracing::info!(
            "title memory away for a moment, met by copies of it (VICTORY_READ_AGAIN): {copies} copies, {} KB, {}; {:.2} ms of waiting per \
             frame; {late} waits given up",
            bytes >> 10,
            if on() { "read again" } else { "zeros put for them" },
            us as f64 / 1e3 / frames.max(1e-9)
        );
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Memory::*;

    /// Pages a change of mapping takes away are read once it is over; pages
    /// that were not there before are zeros at once, whatever changes.
    #[test]
    fn pages_away_for_a_moment_are_read_after_it() {
        for size in [0x4000usize, 0x4_0000] {
            // SAFETY: a reservation of ours; only committed pages are written.
            let at = unsafe { VirtualAlloc(std::ptr::null(), size, MEM_RESERVE, PAGE_NOACCESS) } as usize;
            assert_ne!(at, 0);
            let mut out = vec![0x77u8; size];
            crate::host::copy_mapped(out.as_mut_ptr(), at as *const u8, size, false);
            assert!(out.iter().all(|&b| b == 0), "a hole");

            let changing = crate::watch::title_memory_remapping();
            let started = std::time::Instant::now();
            let new = std::thread::spawn(move || {
                let mut out = vec![0x77u8; size];
                crate::host::copy_mapped(out.as_mut_ptr(), at as *const u8, size, false);
                out.iter().all(|&b| b == 0)
            });
            assert!(new.join().unwrap(), "not there before");
            assert!(started.elapsed() < super::MOST, "and not waited for");
            crate::watch::title_memory_unmapping(at, size);
            let copy = std::thread::spawn(move || {
                let mut out = vec![0x77u8; size];
                crate::host::copy_mapped(out.as_mut_ptr(), at as *const u8, size, false);
                out
            });
            std::thread::sleep(std::time::Duration::from_millis(1));
            // SAFETY: as above.
            unsafe {
                assert!(!VirtualAlloc(at as *const _, size, MEM_COMMIT, PAGE_READWRITE).is_null());
                (at as *mut u8).write_bytes(0x5a, size);
            }
            drop(changing);
            let out = copy.join().unwrap();
            assert!(out.iter().all(|&b| b == 0x5a), "{size:#x} bytes that came back");
            // SAFETY: as above.
            unsafe { VirtualFree(at as *mut _, 0, MEM_RELEASE) };
        }
    }

    /// The thread that makes the change does not wait for itself.
    #[test]
    fn who_changes_the_mapping_does_not_wait() {
        let _changing = crate::watch::title_memory_remapping();
        let started = std::time::Instant::now();
        assert_eq!(crate::watch::change_within(std::time::Duration::from_secs(5)), None);
        assert!(started.elapsed().as_secs() < 1);
    }
}
