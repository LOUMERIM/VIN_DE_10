//! Diagnostics: which programs ran otherwise in one frame alone (`VICTORY_TALLY=1`, with
//! `VICTORY_MARKS=1`, whose places it counts; off by default).
//!
//! In a shop of the title's the room is gone for one frame, now and then: walls, floor and
//! ceiling not drawn, the sky behind them (S38). This says whether that frame asked for other
//! draws than the one before and the one after, which agree, and for which; if it asked for the
//! same, the card had something else to draw them from.
//!
//! What comes and goes so all the time (a pass of every second frame) is counted and not told.

use super::*;
use std::collections::HashMap;

type Counts = HashMap<Box<str>, u32>;

#[derive(Default)]
struct State {
    frame: u64,
    since: u64,
    now: Counts,
    /// The two frames before, newest first, with their numbers and when they began.
    last: [(u64, u64, Counts); 2],
    /// In how many frames each program was the odd one.
    odd: Counts,
    frames: u32,
    told: u32,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_TALLY").is_some_and(|v| v == "1") && marks::level() > 0)
}

/// Whether a count of `y` stands out between `x` and `z`, which agree.
fn odd(x: u32, y: u32, z: u32) -> bool {
    let (low, high) = (x.min(z), x.max(z));
    high - low <= low / 8 && (y < low - low / 4 || y > high + high / 4) && y.abs_diff(low).min(y.abs_diff(high)) > 0
}

/// The lists `runs` are being submitted.
pub(super) fn sent(runs: &[&HostList]) {
    if !on() {
        return;
    }
    let frame = crate::frame::current();
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = state.get_or_insert_with(State::default);
    if state.frame != frame {
        state.turn();
        (state.frame, state.since) = (frame, now_ms());
    }
    let now = &mut state.now;
    for list in runs {
        marks::each(&list.list, |what| {
            // (Of held mesh calls each run says how many.)
            let (what, n) = match what.split_once("], ") {
                Some((run, calls)) if what.starts_with("held mesh") => (run, calls.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(1)),
                _ => (what, 1),
            };
            match now.get_mut(what) {
                Some(count) => *count += n,
                None => drop(now.insert(what.into(), n)),
            }
        });
    }
}

impl State {
    /// The frame is over: looks at the one before it.
    fn turn(&mut self) {
        /// Lines in all, and programs in one.
        const LINES: u32 = 4000;
        const MOST: usize = 40;
        let ended = std::mem::take(&mut self.now);
        let [(frame, at, middle), (_, _, before)] = &self.last;
        self.frames += 1;
        let total = |c: &Counts| c.values().sum::<u32>();
        let mut rare = Vec::new();
        for name in ended.keys().chain(middle.keys().filter(|k| !ended.contains_key(*k))) {
            let of = |c: &Counts| c.get(name).copied().unwrap_or(0);
            let (x, y, z) = (of(before), of(middle), of(&ended));
            if !odd(x, y, z) {
                continue;
            }
            let times = self.odd.entry(name.clone()).or_default();
            *times += 1;
            if *times <= 3 + self.frames / 500 {
                rare.push((y.abs_diff(x), format!("{name} {x}>{y}>{z} ({times})")));
            }
        }
        if !rare.is_empty() && !before.is_empty() && self.told < LINES {
            self.told += 1;
            rare.sort_by_key(|r| std::cmp::Reverse(r.0));
            let programs: Vec<String> = rare.iter().take(MOST).map(|r| r.1.clone()).collect();
            tracing::info!(
                "a frame unlike its neighbours (VICTORY_TALLY): f{frame} at {:.2} s, {} places against {} and {}; {} programs: {}",
                *at as f64 / 1e3,
                total(middle),
                total(before),
                total(&ended),
                rare.len(),
                programs.join("; ")
            );
        }
        self.last.swap(0, 1);
        self.last[0] = (self.frame, self.since, ended);
    }
}

/// With the frame line: how many frames were looked at.
pub(super) fn line() {
    if on()
        && let Some(state) = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
    {
        tracing::info!("frames counted by program (VICTORY_TALLY): {}, {} told", state.frames, state.told);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_that_stands_out_alone() {
        assert!(odd(1, 0, 1) && odd(0, 1, 0) && odd(100, 60, 104) && odd(100, 140, 104));
        assert!(!odd(1, 1, 1) && !odd(100, 90, 104) && !odd(100, 50, 40) && !odd(0, 0, 0) && !odd(0, 1, 1));
    }
}
