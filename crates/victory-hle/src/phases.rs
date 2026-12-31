//! Where the time of a kind of call goes, part by part, by the clock and on
//! the processor. What the clock has and the processor has not was spent
//! waiting: for the drive, for a lock, or for a processor.
//!
//! - `VICTORY_DSTORAGE_PHASES=1`: the title's DirectStorage requests. One that
//!   takes 0.3 ms by itself takes 1.8 beside the title, while two or three of
//!   the twelve processors stand idle (SUSPEITAS S14).
//! - `VICTORY_MAP_PHASES=1`: the title's mapping calls (`xmem.rs`).
//!
//! Off by default; on, a line every two seconds.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryThreadCycleTime(thread: *mut std::ffi::c_void, cycles: *mut u64) -> i32;
}

/// A kind of call, with the names of its parts.
pub(crate) struct Meter {
    /// The switch: `<switch>=1`.
    switch: &'static str,
    what: &'static str,
    parts: &'static [&'static str],
    on: OnceLock<bool>,
    /// Nanoseconds and the threads' cycles in each part.
    sums: [[AtomicU64; 2]; Meter::PARTS],
    /// Calls, and in how many goes they were counted.
    calls: [AtomicU64; 2],
    /// When the last line was, by the clock and by the processor's.
    last: Mutex<Option<(Instant, u64)>>,
}

thread_local! {
    /// The part this thread is in, since when, and its cycles then.
    static AT: Cell<Option<(&'static Meter, usize, Instant, u64)>> = const { Cell::new(None) };
}

fn cycles() -> u64 {
    let mut cycles = 0;
    // SAFETY: the calling thread's pseudo-handle, and a number of ours.
    unsafe { QueryThreadCycleTime(-2isize as *mut _, &mut cycles) };
    cycles
}

type Part = Option<(&'static Meter, usize)>;

/// Goes over to `part`, counting the time of the one before, which it returns.
fn go(part: Part) -> Part {
    let (now, ran) = (Instant::now(), cycles());
    let before = AT.replace(part.map(|(meter, i)| (meter, i, now, ran)));
    before.map(|(meter, i, since, had)| {
        meter.sums[i][0].fetch_add((now - since).as_nanos() as u64, Relaxed);
        meter.sums[i][1].fetch_add(ran - had, Relaxed);
        (meter, i)
    })
}

/// In a part until dropped, then back in the one before.
pub(crate) struct Within(Option<Part>);

impl Drop for Within {
    fn drop(&mut self) {
        if let Some(before) = self.0 {
            go(before);
        }
    }
}

impl Meter {
    const PARTS: usize = 8;

    pub(crate) const fn new(switch: &'static str, what: &'static str, parts: &'static [&'static str]) -> Meter {
        assert!(parts.len() <= Meter::PARTS);
        Meter {
            switch,
            what,
            parts,
            on: OnceLock::new(),
            sums: [const { [const { AtomicU64::new(0) }; 2] }; Meter::PARTS],
            calls: [const { AtomicU64::new(0) }; 2],
            last: Mutex::new(None),
        }
    }

    fn on(&self) -> bool {
        *self.on.get_or_init(|| std::env::var(self.switch).is_ok_and(|v| v.trim() == "1"))
    }

    pub(crate) fn within(&'static self, part: usize) -> Within {
        Within(self.on().then(|| go(Some((self, part)))))
    }

    /// Counts calls that are done, and says the sums when it is time.
    pub(crate) fn count(&self, calls: u64) {
        if !self.on() {
            return;
        }
        self.calls[0].fetch_add(calls, Relaxed);
        self.calls[1].fetch_add(1, Relaxed);
        // (Nobody waits for who says it.)
        let Ok(mut last) = self.last.try_lock() else { return };
        // SAFETY: every x86-64 processor has it.
        let (now, ticks) = (Instant::now(), unsafe { std::arch::x86_64::_rdtsc() });
        let Some((since, ticks_then)) = *last else {
            *last = Some((now, ticks));
            return;
        };
        let ms = (now - since).as_secs_f64() * 1000.0;
        if ms < 2000.0 {
            return;
        }
        *last = Some((now, ticks));
        drop(last);
        // (A thread's cycles are counted by the clock `rdtsc` reads.)
        let a_ms = (ticks - ticks_then) as f64 / ms;
        let sums: Vec<_> = self.sums[..self.parts.len()]
            .iter()
            .map(|[ns, ran]| [ns.swap(0, Relaxed) as f64 / 1e6, ran.swap(0, Relaxed) as f64 / a_ms])
            .collect();
        tracing::info!("{}", self.said(self.calls.each_ref().map(|n| n.swap(0, Relaxed)), ms, &sums));
    }

    fn said(&self, [calls, goes]: [u64; 2], ms: f64, sums: &[[f64; 2]]) -> String {
        let parts: Vec<_> =
            self.parts.iter().zip(sums).map(|(name, [clock, ran])| format!("{name} {clock:.1} {ran:.1}")).collect();
        format!(
            "where {} spend their time ({}): {calls} by {goes} in {ms:.0} ms; ms by the clock and on the processor: {}",
            self.what,
            self.switch,
            parts.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TRIED: Meter = Meter::new("VICTORY_NO_SUCH_SWITCH", "tries", &["one", "other"]);

    #[test]
    fn a_part_within_another_takes_its_time_from_it() {
        let of = |part: usize| TRIED.sums[part][0].load(Relaxed) as f64 / 1e6;
        let ms = |n| std::thread::sleep(std::time::Duration::from_millis(n));
        assert!(go(Some((&TRIED, 0))).is_none());
        let within = Within(Some(go(Some((&TRIED, 1)))));
        ms(30);
        drop(within);
        ms(5);
        assert!(go(None).is_some_and(|(_, part)| part == 0));
        assert!(of(1) >= 30.0 && of(0) >= 5.0);
        assert!(of(0) < of(1));
        assert!(AT.get().is_none());
    }

    #[test]
    fn a_meter_that_is_off_counts_nothing() {
        static OFF: Meter = Meter::new("VICTORY_NO_SUCH_SWITCH", "tries", &["one"]);
        drop(OFF.within(0));
        OFF.count(1);
        assert_eq!((OFF.calls[0].load(Relaxed), OFF.sums[0][0].load(Relaxed)), (0, 0));
    }

    #[test]
    fn the_line_names_every_part() {
        let line = TRIED.said([12, 3], 2000.4, &[[1.0, 0.5], [2.0, 2.0]]);
        assert!(line.ends_with("12 by 3 in 2000 ms; ms by the clock and on the processor: one 1.0 0.5, other 2.0 2.0"), "{line}");
    }
}
