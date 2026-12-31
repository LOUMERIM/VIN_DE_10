//! Which read goes next, how many workers a submit wakes, and where a worker
//! stands while the drive works. Three switches, all off by default:
//!
//! - `VICTORY_DSTORAGE_OLDEST=1`: the title's streamer sends its reads in
//!   batches to sixteen queues in turn, and takes the batches strictly in the
//!   order it sent them. A batch that is done behind an older one is of no use
//!   yet, so those queues share one turn, in which the oldest read goes first.
//!   After LumeGX (SonicRaT, 8b37ccb6ae, GPL-3.0-or-later).
//! - `VICTORY_DSTORAGE_WAKE=one`: a submit wakes one worker for each read it
//!   brings, not all of them. The others find nothing, and each has taken the
//!   scheduler's lock and a processor for it. After Darner (trustno1-coder,
//!   b381888346, GPL-3.0-or-later) by way of LarpCity (6808b818dc).
//! - `VICTORY_DSTORAGE_PRIORITY=read`: a worker stands above normal while it
//!   waits for the drive, so that it runs again as soon as the drive has
//!   answered, and is back at normal before it unpacks. After Darner
//!   (028244ff29) by way of LarpCity, as above.

use std::marker::PhantomData;
use std::sync::OnceLock;

use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
};

use super::{Lanes, Scheduler};

/// The first queues the title makes are its streamer's, sixteen in one loop;
/// the next one is the sound's.
pub(super) const RING_QUEUES: u64 = 16;

/// Longer reads stay at normal: what the file cache holds is copied by the
/// thread itself.
const MOST: usize = 1 << 20;

pub(super) fn is(name: &str, value: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v.trim() == value)
}

/// `VICTORY_DSTORAGE_OLDEST=1`.
pub(super) fn oldest_first() -> bool {
    is("VICTORY_DSTORAGE_OLDEST", "1")
}

/// `VICTORY_DSTORAGE_WAKE=one`.
pub(super) fn wake_one() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| is("VICTORY_DSTORAGE_WAKE", "one"))
}

/// `VICTORY_DSTORAGE_PRIORITY=read`.
pub(super) fn raise_reads() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| is("VICTORY_DSTORAGE_PRIORITY", "read"))
}

impl Scheduler {
    /// Submits a queue's commands and wakes workers for the reads among them.
    /// No read is left with all workers asleep: a worker sleeps only when
    /// [`Lanes::start`] gave it nothing under the lock taken here too, so what
    /// waits now came later and has a wake-up of its own, or waits for room in
    /// the staging buffer, and then all are woken.
    pub(super) fn submit(&self, lanes: &mut Lanes, id: u64, early: bool) {
        let waiting = |lanes: &Lanes| lanes.lanes.get(&id).map_or(0, |l| l.reads.len());
        let before = waiting(lanes);
        lanes.submit(id, early);
        // (One that is held back now would keep the wake-up to itself.)
        if !wake_one() || super::play::readers().is_some() {
            self.work.notify_all();
            return;
        }
        let workers = self.workers.load(std::sync::atomic::Ordering::Relaxed);
        let added = waiting(lanes) - before;
        wake(added, workers, lanes.starved, || self.work.notify_one(), || self.work.notify_all());
    }
}

/// Wakes workers for `added` reads.
fn wake(added: usize, workers: usize, starved: bool, one: impl Fn(), all: impl FnOnce()) {
    if added == 0 {
        // What waited before has had its wake-up.
    } else if starved || added >= workers {
        all();
    } else {
        (0..added).for_each(|_| one());
    }
}

/// This thread stands above normal while it is there.
pub(super) struct Raised {
    /// It is this thread's: not `Send`.
    _here: PhantomData<*const ()>,
}

/// Raises this thread for a read of `bytes`, where the switch asks for it.
pub(super) fn raised(bytes: usize) -> Option<Raised> {
    (bytes <= MOST && raise_reads()).then(raise).flatten()
}

fn raise() -> Option<Raised> {
    // SAFETY: the pseudo-handle of the calling thread, for its own priority.
    let raised = unsafe {
        let this = GetCurrentThread();
        GetThreadPriority(this) == THREAD_PRIORITY_NORMAL && SetThreadPriority(this, THREAD_PRIORITY_ABOVE_NORMAL) != 0
    };
    // (Not `then_some`: a guard made for nothing would end the raise.)
    raised.then(|| Raised { _here: PhantomData })
}

impl Drop for Raised {
    fn drop(&mut self) {
        // SAFETY: as in `raise`, which makes one only where the thread stood
        // at normal.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL) };
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::tests::{lanes, read};
    use super::super::{Lane, STAGING};
    use super::*;

    #[test]
    fn a_submit_wakes_one_worker_for_each_read() {
        let woken = |added, workers, starved| {
            let (ones, alls) = (Cell::new(0), Cell::new(0));
            wake(added, workers, starved, || ones.set(ones.get() + 1), || alls.set(alls.get() + 1));
            (ones.get(), alls.get())
        };
        assert_eq!(woken(0, 8, false), (0, 0));
        assert_eq!(woken(1, 8, false), (1, 0));
        assert_eq!(woken(7, 8, false), (7, 0));
        assert_eq!(woken(8, 8, false), (0, 1));
        assert_eq!(woken(500, 8, false), (0, 1));
        assert_eq!(woken(1, 8, true), (0, 1));
    }

    #[test]
    fn a_thread_stands_above_normal_for_the_read_only() {
        // SAFETY: this thread's own priority.
        let priority = || unsafe { GetThreadPriority(GetCurrentThread()) };
        // A thread of its own: the test runner's may stand anywhere.
        std::thread::spawn(move || {
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
            let read = raise().expect("raised");
            assert_eq!(priority(), THREAD_PRIORITY_ABOVE_NORMAL);
            assert!(raise().is_none(), "one inside another leaves the end to the outer one");
            assert_eq!(priority(), THREAD_PRIORITY_ABOVE_NORMAL);
            drop(read);
            assert_eq!(priority(), THREAD_PRIORITY_NORMAL);
        })
        .join()
        .unwrap();
    }

    /// The order in which reads start: three streamer queues with a batch of
    /// large, small and small reads, and the sound's queue.
    fn order(oldest: bool) -> Vec<(u64, u64)> {
        let mut l = lanes(STAGING);
        l.oldest = oldest;
        for id in [0, 1, 2, RING_QUEUES] {
            let mut lane = Lane::new(0, 4096);
            lane.ring = id < RING_QUEUES;
            l.lanes.insert(id, lane);
        }
        for (id, size) in [(0, 4096), (1, 16), (2, 16)] {
            (0..3).for_each(|_| read(&mut l, id, 0, size));
            l.submit(id, false);
        }
        read(&mut l, RING_QUEUES, 0, 16);
        l.submit(RING_QUEUES, false);
        std::iter::from_fn(|| {
            let job = l.start()?;
            let at = (job.lane, job.seq);
            l.finish(&job, Ok(()));
            Some(at)
        })
        .collect()
    }

    #[test]
    fn the_oldest_batch_goes_first_and_the_sound_still_has_its_turn() {
        let as_before: Vec<u64> = order(false).iter().map(|x| x.0).collect();
        assert_eq!(as_before[..3], [0, 1, 2], "each queue has a turn: {as_before:?}");
        let oldest = order(true);
        let streamer: Vec<u64> = oldest.iter().filter(|x| x.0 < RING_QUEUES).map(|x| x.1).collect();
        assert!(streamer.is_sorted(), "{oldest:?}");
        let sound = oldest.iter().position(|x| x.0 == RING_QUEUES).unwrap();
        assert_eq!(sound, 1, "beside the streamer's queues as beside one: {oldest:?}");
        assert_eq!(oldest.len(), 10);
    }
}
