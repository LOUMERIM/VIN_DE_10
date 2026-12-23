//! Diagnostics: switches that change while the title runs, so that one run
//! measures both sides in the same scene. `VICTORY_AB=<seconds>,<switch>[,<switch>..]`:
//! every so many seconds, at a present, the next phase begins; switch number
//! n is on in the phases whose number has bit n, so that all combinations
//! come one after another, again and again. Each phase's frame times are
//! logged at its end (the frames of its first second left out). A switch
//! named here does not go by its own variable any more.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

struct Asked {
    seconds: f64,
    switches: Vec<String>,
    /// `drop:<from>+<seconds>`: all of them on until second `from`, then one
    /// after the other off for good, `seconds` apart: for what one of them
    /// leaves wrong in the picture, which going off puts right.
    drop: Option<f64>,
}

impl Asked {
    /// The phase at `at` seconds after the first frame.
    fn number(&self, at: f64) -> u64 {
        match self.drop {
            Some(from) if at < from => 0,
            Some(from) => (1 + ((at - from) / self.seconds) as u64).min(self.switches.len() as u64),
            None => (at / self.seconds) as u64,
        }
    }

    /// The switches on in phase `number`, a bit each.
    fn bits(&self, number: u64) -> u32 {
        let all = (1u32 << self.switches.len()) - 1;
        match self.drop {
            Some(_) => all & !((1u32 << number.min(31)) - 1),
            None => (number % (u64::from(all) + 1)) as u32,
        }
    }
}

fn parse(text: &str) -> Option<Asked> {
    let mut parts = text.split(',').map(str::trim);
    let first = parts.next()?;
    let (drop, seconds) = match first.strip_prefix("drop:") {
        Some(times) => {
            let (from, seconds) = times.split_once('+')?;
            (Some(from.parse::<f64>().ok()?), seconds)
        }
        None => (None, first),
    };
    let seconds = seconds.parse::<f64>().ok().filter(|s| *s > 1.0)?;
    let switches: Vec<String> = parts.filter(|s| !s.is_empty()).map(str::to_string).collect();
    (!switches.is_empty() && switches.len() <= 8).then_some(Asked { seconds, switches, drop })
}

fn asked() -> Option<&'static Asked> {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let asked = parse(&std::env::var("VICTORY_AB").ok()?)?;
            BITS.store(asked.bits(0), Relaxed);
            Some(asked)
        })
        .as_ref()
}

/// The switches that are on now, a bit each.
static BITS: AtomicU32 = AtomicU32::new(0);

/// Whether `switch` is on now, if it is one of those that change.
pub(crate) fn pick(switch: &str) -> Option<bool> {
    bit(switch).map(on)
}

/// The number of `switch` among those that change.
pub(crate) fn bit(switch: &str) -> Option<u32> {
    Some(asked()?.switches.iter().position(|s| s == switch)? as u32)
}

/// Whether the switch of that number is on now.
pub(crate) fn on(bit: u32) -> bool {
    BITS.load(Relaxed) >> bit & 1 != 0
}

/// The phase under way: a bit per switch, on or off (0 without `VICTORY_AB`).
pub(crate) fn bits() -> u32 {
    BITS.load(Relaxed)
}

/// What the run has seen of the phase under way.
struct Phase {
    started: std::time::Instant,
    number: u64,
    began: std::time::Instant,
    last: std::time::Instant,
    drawn: u64,
    frames: Vec<f32>,
    draws: u64,
    /// [`SPENT`] when the frames began to be counted.
    spent: [u64; 3],
}

/// Microseconds since the start, for the line of each phase: the submitting
/// thread's jobs, of them the refreshes in front of the lists, and the card
/// with nothing of ours queued.
static SPENT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

pub(crate) fn spent(what: usize, us: u64) {
    SPENT[what].fetch_add(us, Relaxed);
}

/// Counts the time until it is dropped ([`spent`]).
pub(crate) struct Spending(pub(crate) usize, pub(crate) std::time::Instant);

impl Drop for Spending {
    fn drop(&mut self) {
        spent(self.0, self.1.elapsed().as_micros() as u64);
    }
}

/// The frames' mean, median and nine tenths.
fn summary(frames: &mut [f32]) -> (f32, f32, f32) {
    if frames.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mean = frames.iter().sum::<f32>() / frames.len() as f32;
    frames.sort_by(f32::total_cmp);
    (mean, frames[frames.len() / 2], frames[frames.len() * 9 / 10])
}

/// The title's present ends on this thread. `change`: called when another
/// phase begins, before any switch changes, with what `switch` is and what it
/// will be.
pub(crate) fn presented(change: impl Fn(&str, bool, bool)) {
    let Some(asked) = asked() else {
        return;
    };
    static PHASE: Mutex<Option<Phase>> = Mutex::new(None);
    let now = std::time::Instant::now();
    let drawn = crate::draw::drawn();
    let mut phase = PHASE.lock().unwrap_or_else(|e| e.into_inner());
    let p = phase.get_or_insert_with(|| Phase {
        started: now,
        number: 0,
        began: now,
        last: now,
        drawn,
        frames: Vec::new(),
        draws: 0,
        spent: [0; 3],
    });
    let spent = SPENT.each_ref().map(|s| s.load(Relaxed));
    if (now - p.began).as_secs_f64() <= 1.0 {
        p.spent = spent;
    } else {
        p.frames.push((now - p.last).as_secs_f32() * 1000.0);
        p.draws += drawn.saturating_sub(p.drawn);
    }
    (p.last, p.drawn) = (now, drawn);
    let number = asked.number((now - p.started).as_secs_f64());
    if number == p.number {
        return;
    }
    let (was, will) = (asked.bits(p.number), asked.bits(number));
    let (mean, median, most) = summary(&mut p.frames);
    let each = [0, 1, 2].map(|i| spent[i].saturating_sub(p.spent[i]) as f64 / 1000.0 / p.frames.len().max(1) as f64);
    let on: Vec<&str> = asked.switches.iter().enumerate().filter(|(n, _)| was >> n & 1 != 0).map(|(_, s)| s.as_str()).collect();
    tracing::info!(
        "A/B phase {} bits {was} on [{}]: {} frames, mean {mean:.1} ms, median {median:.1}, p90 {most:.1}, {:.0} draws a frame; the submitting thread {:.2} ms a frame, refreshes in front {:.2}, the card without work {:.2}",
        p.number,
        on.join(" "),
        p.frames.len(),
        p.draws as f64 / p.frames.len().max(1) as f64,
        each[0],
        each[1],
        each[2]
    );
    for (n, switch) in asked.switches.iter().enumerate() {
        change(switch, was >> n & 1 != 0, will >> n & 1 != 0);
    }
    BITS.store(will, Relaxed);
    (p.number, p.began, p.draws) = (number, now, 0);
    p.frames.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_and_seconds_are_read_and_frames_summed_up() {
        let a = parse("10, VICTORY_A,VICTORY_B").unwrap();
        assert_eq!((a.seconds, a.switches.clone()), (10.0, vec!["VICTORY_A".to_string(), "VICTORY_B".to_string()]));
        assert_eq!([0, 1, 2, 3, 4].map(|n| a.bits(n)), [0, 1, 2, 3, 0]);
        assert_eq!(a.number(25.0), 2);
        let d = parse("drop:300+20,VICTORY_A,VICTORY_B").unwrap();
        assert_eq!([0.0, 299.0, 300.0, 319.0, 321.0, 900.0].map(|at| d.bits(d.number(at))), [3, 3, 2, 2, 0, 0]);
        assert!(parse("10").is_none());
        assert!(parse("x,VICTORY_A").is_none());
        assert!(parse("0,VICTORY_A").is_none());
        assert_eq!(summary(&mut [30.0, 10.0, 20.0]), (20.0, 20.0, 30.0));
        assert_eq!(summary(&mut []), (0.0, 0.0, 0.0));
        assert_eq!(pick("VICTORY_NONE_SUCH"), None);
    }
}
