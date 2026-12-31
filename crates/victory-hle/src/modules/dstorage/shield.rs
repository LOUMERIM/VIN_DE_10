//! Two workers that get a processor at once. `VICTORY_DSTORAGE_SHIELD=1`, off
//! by default.
//!
//! What the title waits for on its way into a new place is not late for the
//! drive's sake: on six cores a read that takes 0.3 ms by itself takes 1.8
//! beside the title, whose threads stand above the workers (`cost.rs`,
//! SUSPEITAS S14). So the first two workers stand at the highest class for a
//! whole request, reading, unpacking and handing in, not for the read alone
//! as with `VICTORY_DSTORAGE_PRIORITY=read`, which changed nothing.
//!
//! The title keeps the processor: both together have 60 ms in any 100, the
//! time the drive works not counted, and stand one step above normal once
//! that is used up. A worker that would have to wait for a lock steps down
//! first, since who holds it may stand below.
//!
//! After VODKA (skuzadev, 68313d9646 and 871134b4bb, from an idea of
//! disc0veryHL's), GPL-3.0-or-later, by way of VODKA Continued.

use std::cell::Cell;
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_HIGHEST,
    THREAD_PRIORITY_NORMAL,
};

use super::{Job, turns};

/// The workers that are raised, and what both may use up in how long.
const READERS: usize = 2;
const MOST: Duration = Duration::from_millis(60);
const WINDOW: Duration = Duration::from_millis(100);

/// `VICTORY_DSTORAGE_SHIELD=1`.
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| turns::is("VICTORY_DSTORAGE_SHIELD", "1"))
}

/// What the raised workers used up lately.
struct Used {
    lately: VecDeque<(Instant, Duration)>,
    sum: Duration,
}

impl Used {
    const fn new() -> Used {
        Used { lately: VecDeque::new(), sum: Duration::ZERO }
    }

    fn room(&mut self, now: Instant) -> bool {
        while let Some(&(_, time)) = self.lately.front().filter(|(at, _)| now.saturating_duration_since(*at) >= WINDOW) {
            self.lately.pop_front();
            self.sum -= time;
        }
        self.sum < MOST
    }

    fn add(&mut self, now: Instant, time: Duration) {
        self.lately.push_back((now, time));
        self.sum += time;
    }
}

static USED: Mutex<Used> = Mutex::new(Used::new());

/// Requests at the highest class, those one step above normal because the
/// time was used up, and the time of the first in µs without the drive's.
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

thread_local! {
    /// How long the drive has worked for the raised request this thread runs.
    static DRIVE: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// This thread stands above the others while it is there.
pub(super) struct Shield {
    /// Since when at the highest class; none: one step above normal.
    highest: Option<Instant>,
    /// It is this thread's: not `Send`.
    _here: PhantomData<*const ()>,
}

/// Raises worker `reader` for a job the title waits for: one of its streamer's
/// queues or of another as urgent.
pub(super) fn raise(reader: usize, job: &Job) -> Option<Shield> {
    (on() && reader < READERS && job.class == 2).then(raised).flatten()
}

fn raised() -> Option<Shield> {
    let room = USED.lock().unwrap_or_else(|e| e.into_inner()).room(Instant::now());
    // SAFETY: the pseudo-handle of the calling thread, for its own priority.
    let stands = |class| unsafe {
        let this = GetCurrentThread();
        GetThreadPriority(this) == THREAD_PRIORITY_NORMAL && SetThreadPriority(this, class) != 0
    };
    let highest = room && stands(THREAD_PRIORITY_HIGHEST);
    if !highest && !stands(THREAD_PRIORITY_ABOVE_NORMAL) {
        return None;
    }
    DRIVE.set(highest.then_some(Duration::ZERO));
    Some(Shield { highest: highest.then(Instant::now), _here: PhantomData })
}

impl Drop for Shield {
    fn drop(&mut self) {
        // (The clock first: stepping down can cost the thread its processor.)
        let time = self.highest.map(|since| since.elapsed().saturating_sub(DRIVE.take().unwrap_or_default()));
        // SAFETY: as in `raised`, which makes one only where the thread stood
        // at normal.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL) };
        if let Some(time) = time {
            USED.lock().unwrap_or_else(|e| e.into_inner()).add(Instant::now(), time);
            COUNTS[2].fetch_add(time.as_micros() as u64, Relaxed);
        }
        said(usize::from(time.is_none()));
    }
}

/// Runs `read`, whose time is the drive's and not the shield's.
pub(super) fn drive<T>(read: impl FnOnce() -> T) -> T {
    let Some(before) = DRIVE.get() else { return read() };
    let since = Instant::now();
    let result = read();
    DRIVE.set(Some(before + since.elapsed()));
    result
}

/// Takes a lock, without the shield if it is held.
pub(super) fn lock<'a, T>(mutex: &'a Mutex<T>, shield: &mut Option<Shield>) -> MutexGuard<'a, T> {
    if shield.is_some() {
        match mutex.try_lock() {
            Ok(held) => return held,
            Err(TryLockError::Poisoned(e)) => return e.into_inner(),
            Err(TryLockError::WouldBlock) => drop(shield.take()),
        }
    }
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Counts a request, and says now and then how many there were.
fn said(kind: usize) {
    const EACH: u64 = 20_000;
    COUNTS[kind].fetch_add(1, Relaxed);
    let [highest, above, us] = [0, 1, 2].map(|i| COUNTS[i].load(Relaxed));
    if (highest + above).is_multiple_of(EACH) {
        tracing::info!(highest, above, ms = us / 1000, "dstorage: requests of the two raised workers");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class() -> i32 {
        // SAFETY: the pseudo-handle of the test's thread.
        unsafe { GetThreadPriority(GetCurrentThread()) }
    }

    #[test]
    fn a_held_lock_ends_the_shield_and_a_free_one_does_not() {
        let mutex = Mutex::new(());
        let mut shield = raised();
        assert!(shield.is_some() && class() > THREAD_PRIORITY_NORMAL);
        let held = lock(&mutex, &mut shield);
        assert!(shield.is_some() && class() > THREAD_PRIORITY_NORMAL);
        std::thread::scope(|s| {
            let waits = s.spawn(|| {
                let mut shield = raised();
                assert!(shield.is_some());
                drop(lock(&mutex, &mut shield));
                (shield.is_none(), class())
            });
            // (Until it stands at the lock, or a moment later: both end alike.)
            std::thread::sleep(Duration::from_millis(50));
            drop(held);
            assert_eq!(waits.join().unwrap(), (true, THREAD_PRIORITY_NORMAL));
        });
        drop(shield);
        assert_eq!(class(), THREAD_PRIORITY_NORMAL);
    }

    #[test]
    fn an_unwinding_worker_steps_down() {
        let unwound = std::panic::catch_unwind(|| {
            let _shield = raised().unwrap();
            assert!(class() > THREAD_PRIORITY_NORMAL);
            panic!("on purpose");
        });
        assert!(unwound.is_err());
        assert_eq!(class(), THREAD_PRIORITY_NORMAL);
    }

    #[test]
    fn what_was_used_up_comes_back_after_the_window() {
        let ms = Duration::from_millis;
        let at = Instant::now();
        let mut used = Used::new();
        used.add(at, ms(40));
        assert!(used.room(at + ms(20)));
        used.add(at + ms(30), ms(21));
        assert!(!used.room(at + ms(99)));
        assert!(used.room(at + ms(100)));
        assert_eq!(used.sum, ms(21));
        assert!(used.room(at + ms(130)));
        assert_eq!(used.sum, Duration::ZERO);
    }

    #[test]
    fn the_drives_time_is_not_the_shields() {
        assert_eq!(drive(|| 5), 5);
        assert_eq!(DRIVE.get(), None);
        DRIVE.set(Some(Duration::ZERO));
        drive(|| std::thread::sleep(Duration::from_millis(5)));
        assert!(DRIVE.take().unwrap() >= Duration::from_millis(5));
    }
}
