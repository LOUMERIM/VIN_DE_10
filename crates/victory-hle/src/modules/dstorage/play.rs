//! Fewer readers while the title draws its world.
//!
//! `VICTORY_DSTORAGE_PLAY=n[,below]` (off by default): once the world is
//! loaded, only the first `n` workers read; with `below`, below normal
//! priority. The title streams in bursts of thousands of requests, and one
//! worker per logical processor takes the frame's threads' processors all at
//! once: on the way into the store (30/12, 12 passes,
//! `VICTORY_DSTORAGE_WORKERS=4` with `VICTORY_DSTORAGE_PRIORITY=below` against
//! 12 workers), 1.5 to 6.8 % of the seconds were under 10 fps against 5.8 to
//! 11.8 %.
//!
//! Below normal has a price: a frame that waits for a request waits for a
//! worker that gets no processor. The title's frames of 0.4 s and more, which
//! frame generation cannot fill, were 3 to 14 a pass away from the store with 4
//! or with 12 workers below normal (10 passes), and 0 to 3 at normal (4).
//!
//! The same readers from the start make the world come in later (the load's
//! requests done at 165 s against 150), so a load has all of them. The title
//! sends 4 command lists a frame on its loading screens and menus and 170 or
//! more in the world; the load is over when, in the world, the requests have
//! not piled up for [`CALM`].

use std::cell::Cell;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL,
};

/// Requests waiting from which on they pile up.
const MANY: usize = 100;

/// How long they must not have, for the load to be over.
const CALM: Duration = Duration::from_secs(10);

/// How far apart the looks at the frames are, and how many frames there must
/// have been: with one frame of 0.5 s between two looks, only just begun, the
/// world itself was "a loading screen" of one list a frame, and had every
/// reader for 66 s (run rdr4-k, 30/12).
const LOOKS: Duration = Duration::from_millis(500);
const FRAMES: u64 = 10;

/// A frame of the world has at least so many command lists, one of a loading
/// screen at most so many.
const WORLD: u64 = 60;
const SCREEN: u64 = 20;

/// How often a worker that is held back looks whether it still is.
pub(super) const HELD: Duration = Duration::from_millis(250);

/// `VICTORY_DSTORAGE_PLAY`.
pub(super) fn readers() -> Option<usize> {
    asked().map(|(readers, _)| readers)
}

/// How many workers, and whether below normal priority.
fn asked() -> Option<(usize, bool)> {
    static ASKED: OnceLock<Option<(usize, bool)>> = OnceLock::new();
    *ASKED.get_or_init(|| parse(&std::env::var("VICTORY_DSTORAGE_PLAY").ok()?))
}

fn parse(text: &str) -> Option<(usize, bool)> {
    let (readers, below) = match text.split_once(',') {
        Some((readers, "below")) => (readers, true),
        Some(_) => return None,
        None => (text, false),
    };
    readers.trim().parse().ok().filter(|n| (1..=64).contains(n)).map(|n| (n, below))
}

/// Whether the world is loaded, by what the title sends.
#[derive(Default)]
pub(super) struct Play {
    loaded: bool,
    /// When requests were last piled up, or a loading screen was shown.
    busy: Option<Instant>,
    /// The last look: when, the frames and the command lists by then.
    look: Option<(Instant, u64, u64)>,
}

impl Play {
    /// Whether worker `reader` is held back now, with `waiting` requests to
    /// start.
    pub(super) fn holds(&mut self, reader: usize, waiting: impl FnOnce() -> usize) -> bool {
        let Some(readers) = readers() else { return false };
        self.look(Instant::now(), waiting(), victory_gpu::frames_begun(), victory_gpu::lists_sent());
        self.loaded && reader >= readers
    }

    /// Whether those that read do so below normal priority.
    pub(super) fn below(&self) -> bool {
        self.loaded && asked().is_some_and(|(_, below)| below)
    }

    fn look(&mut self, now: Instant, waiting: usize, frames: u64, lists: u64) {
        if waiting >= MANY {
            self.busy = Some(now);
        }
        let Some((at, frames_then, lists_then)) = self.look else {
            self.look = Some((now, frames, lists));
            return;
        };
        // (Too few frames since: the next look covers both.)
        if now.saturating_duration_since(at) < LOOKS || frames < frames_then + FRAMES {
            return;
        }
        self.look = Some((now, frames, lists));
        let a_frame = lists.saturating_sub(lists_then) / (frames - frames_then);
        let was = self.loaded;
        if a_frame <= SCREEN {
            self.loaded = false;
            self.busy = Some(now);
        } else if a_frame >= WORLD && self.busy.is_none_or(|b| now.saturating_duration_since(b) >= CALM) {
            self.loaded = true;
        }
        if was != self.loaded {
            tracing::info!(
                loaded = self.loaded,
                lists_a_frame = a_frame,
                readers = ?readers(),
                below = self.below(),
                "dstorage: the world is loaded, or no longer (VICTORY_DSTORAGE_PLAY)"
            );
        }
    }
}

/// Puts this worker below normal, or back. (Not with the scheduler's lock:
/// it may lose its processor here.)
pub(super) fn stand(below: bool) {
    thread_local! {
        static BELOW: Cell<bool> = const { Cell::new(false) };
    }
    if readers().is_none() || BELOW.replace(below) == below {
        return;
    }
    let priority = if below { THREAD_PRIORITY_BELOW_NORMAL } else { THREAD_PRIORITY_NORMAL };
    // SAFETY: the pseudo-handle of the calling thread, for its own priority.
    unsafe { SetThreadPriority(GetCurrentThread(), priority) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_of_readers_is_asked_for() {
        assert_eq!(parse(" 4 "), Some((4, false)));
        assert_eq!(parse("4,below"), Some((4, true)));
        assert_eq!(parse("4,above"), None);
        assert_eq!(parse("0"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("all"), None);
    }

    /// Plays seconds of the title: (how many, frames a second, lists a frame,
    /// requests waiting); whether the world was loaded after each.
    fn plays(parts: &[(u32, u64, u64, usize)]) -> Vec<bool> {
        let (mut play, began) = (Play::default(), Instant::now());
        let (mut tenths, mut frames, mut lists) = (0u32, 0, 0);
        let mut after = Vec::new();
        for &(seconds, rate, each, waiting) in parts {
            for i in 0..seconds * 10 {
                tenths += 1;
                if u64::from(i) % (10 / rate.min(10)) == 0 {
                    let new = (rate / 10).max(1);
                    frames += new;
                    lists += new * each;
                }
                play.look(began + Duration::from_millis(100) * tenths, waiting, frames, lists);
            }
            after.push(play.loaded);
        }
        after
    }

    #[test]
    fn a_load_has_every_reader_and_play_the_few() {
        let menu = (60, 30, 4, 0);
        let load = (15, 30, 4, 2000);
        let coming_in = (40, 10, 230, 1500);
        let hole = (5, 10, 230, 3);
        // The menu and the load; the world coming in, with a hole in it; calm.
        assert_eq!(plays(&[menu, load, coming_in, hole, coming_in]), [false; 5]);
        assert_eq!(plays(&[menu, load, coming_in, (12, 20, 200, 0)]), [false, false, false, true]);
        // Bursts change nothing once it is loaded; another load does.
        let played = plays(&[menu, coming_in, (12, 20, 200, 5), (30, 10, 200, 3000), load, coming_in]);
        assert_eq!(played, [false, false, true, true, false, false]);
    }

    #[test]
    fn a_title_that_stands_still_changes_nothing() {
        let (mut play, began) = (Play::default(), Instant::now());
        let at = |s: u64| began + Duration::from_secs(s);
        play.look(at(0), 0, 100, 1_000);
        play.look(at(1), 0, 110, 1_300);
        play.look(at(20), 0, 110, 1_300);
        assert!(!play.loaded, "30 lists a frame are neither");
        play.look(at(21), 0, 120, 3_600);
        assert!(play.loaded);
        play.look(at(40), 0, 120, 3_600);
        assert!(play.loaded);
        // A long frame, and the one after it with its first list only.
        play.look(at(41), 0, 121, 3_601);
        play.look(at(42), 0, 129, 5_200);
        assert!(play.loaded);
        play.look(at(43), 0, 135, 6_400);
        assert!(play.loaded);
        play.look(at(44), 0, 165, 6_520);
        assert!(!play.loaded, "4 lists a frame");
    }
}
