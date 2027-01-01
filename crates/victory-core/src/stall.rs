//! Diagnostics: how long the title's submissions have stood at one value in
//! memory. The thread that sends them tells it here, and the one that prints
//! stacks (`victory-loader`, `VICTORY_STACKS=stall:...`) asks, to see what
//! every other thread does meanwhile.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// The value's address, since when and until when they stood at it, in
/// microseconds of [`now`].
static AT: AtomicU64 = AtomicU64::new(0);
static FROM: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);

/// Looks at a value further apart than this are waits of their own.
const APART: u64 = 5_000;

fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// They stood at the value at `at` for `us` microseconds until now. (One
/// thread tells.)
pub fn stood(at: u64, us: u64) {
    let now = now();
    let from = now.saturating_sub(us);
    if AT.swap(at, Relaxed) != at || from > LAST.load(Relaxed) + APART {
        FROM.store(from, Relaxed);
    }
    LAST.store(now, Relaxed);
}

/// Since when nothing has been in the line (0: something is).
static EMPTY: AtomicU64 = AtomicU64::new(0);

/// Nothing is in the line from now on (`true`), or something is again. (Told
/// by the same thread.)
pub fn empty(is: bool) {
    EMPTY.store(if is { now().max(1) } else { 0 }, Relaxed);
}

/// The value they stand at and for how long already, if they do; 0 for the
/// value while the title has sent nothing.
pub fn standing() -> Option<(u64, Duration)> {
    let empty = EMPTY.load(Relaxed);
    if empty != 0 {
        return Some((0, Duration::from_micros(now().saturating_sub(empty))));
    }
    let last = LAST.load(Relaxed);
    let from = FROM.load(Relaxed);
    (last != 0 && now() <= last + APART).then(|| (AT.load(Relaxed), Duration::from_micros(last.saturating_sub(from))))
}

/// When the title's last present was over (0: none was yet).
static FRAME: AtomicU64 = AtomicU64::new(0);

/// A present of the title's is over.
pub fn frame() {
    FRAME.store(now().max(1), Relaxed);
}

/// For how long the title has shown no frame, once it has shown one.
pub fn without_frame() -> Option<Duration> {
    let last = FRAME.load(Relaxed);
    (last != 0).then(|| Duration::from_micros(now().saturating_sub(last)))
}

#[cfg(test)]
#[test]
fn the_time_without_a_frame_begins_at_the_last() {
    assert!(without_frame().is_none());
    frame();
    std::thread::sleep(Duration::from_millis(3));
    assert!(without_frame().is_some_and(|t| t >= Duration::from_millis(3)));
    frame();
    assert!(without_frame().is_some_and(|t| t < Duration::from_millis(3)));
}

#[cfg(test)]
#[test]
fn looks_at_one_value_are_one_wait() {
    assert!(standing().is_none());
    // (The clock begins when it is first asked.)
    now();
    std::thread::sleep(Duration::from_millis(2));
    stood(0x100, 1_000);
    std::thread::sleep(Duration::from_millis(1));
    stood(0x100, 1_000);
    let (at, long) = standing().unwrap();
    assert!(at == 0x100 && (Duration::from_millis(2)..Duration::from_millis(50)).contains(&long), "{long:?}");
    stood(0x200, 10);
    assert!(standing().is_some_and(|(at, long)| at == 0x200 && long < Duration::from_millis(1)));
    empty(true);
    std::thread::sleep(Duration::from_millis(2));
    assert!(standing().is_some_and(|(at, long)| at == 0 && long >= Duration::from_millis(2)));
    empty(false);
    assert!(standing().is_none_or(|(at, _)| at == 0x200));
}
