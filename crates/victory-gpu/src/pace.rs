//! Which pictures are shown when, for a steady rate whatever the title's own:
//! the clock of the frame generation (`crate::mvfg`).
//!
//! What is shown runs on the title's own time, a fixed way behind it
//! ([`Pace::due`]), in steps of the rate asked for. Each of the title's frames
//! brings the steps that lie between the frame before and itself
//! ([`Pace::frame`]): a step beside a frame's own time shows that frame, every
//! other one a frame generated for exactly that time. So the title at 20
//! frames a second gives 30 by one or two pictures a frame, in turns, and one
//! at 45 gives 30 by leaving steps out, none of which is a rule written here.
//!
//! How far behind: enough that any picture a frame can bring is there when its
//! time comes, wherever the steps fall between the title's frames. It starts at
//! two steps, grows at once by what is missing ([`Pace::made`]; that one step
//! is longer), up to [`FURTHEST`], and falls after ten seconds in which every
//! frame had more than half a step to spare: by that half, or by all of it
//! where it is more than two steps. (Going by the pictures there were, and not by
//! the earliest there could have been, it grew again whenever the steps came
//! to lie a little worse: a step of 40 ms every few seconds.)
//!
//! Where the screen's refreshes are a whole number to a step ([`Pace::screen`])
//! a step is just that many, and every picture's time is moved, too little at
//! a time to be seen, into the middle of a refresh: a millisecond early or
//! late it is still that one that shows it. (30 a second beside a screen's
//! 60.0008 would otherwise pass the border between two refreshes every quarter
//! of an hour, and be shown for one and three of them in turns for minutes.)
//!
//! The idea of adding only the pictures a rate needs is LumeGX's (`2f4f003e3`,
//! "Frame generation in small steps, and to a frame rate").
//!
//! Times are nanoseconds of any clock that does not go back.

/// A step this near to a frame's own time shows the frame itself, as part of a
/// step: sharper than a generated one, and no eye tells 3 ms.
const BESIDE: u64 = 10;

/// What a picture is wished to be ready ahead of its time: its copy to the
/// window waits up to 8.6 ms for the card (`mvfg::tests::queues`, RX 580).
const MARGIN: u64 = 10_000_000;

/// What a picture's time is moved by at most towards the middle of a refresh.
const NUDGE: f64 = 100_000.0;

/// How long every frame must have had time to spare before the way behind gets
/// shorter.
const CALM: u64 = 10_000_000_000;

/// The longest way behind, in steps: what is later than that is shown when it
/// is there. (A frame of a second while a place loads made the way behind 1.85
/// seconds, and every press was seen that much later for minutes.) A title at
/// 13 frames a second with a card 100 ms behind it needs 240 ms: with 6 steps
/// four pictures in ten came late there.
pub(crate) const FURTHEST: u64 = 9;

/// A picture to be shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Step {
    /// The title's time it shows.
    pub content: u64,
    /// Between the title's frame before (0) and this one (1); `None`: this
    /// frame itself.
    pub time: Option<f32>,
    /// The earliest time a step this frame brings could have had.
    pub earliest: u64,
}

pub(crate) struct Pace {
    step: u64,
    /// A gap between two of the title's frames that is not filled.
    longest: u64,
    /// The title's last frame, and the next step's time.
    last: Option<u64>,
    next: u64,
    behind: u64,
    /// When a refresh of the screen began, and how far apart they are.
    screen: Option<(u64, f64)>,
    /// Since when every frame was early, and the least by which.
    calm: Option<(u64, u64)>,
}

impl Pace {
    /// `rate` pictures a second, at most `most` of them between two of the
    /// title's frames.
    pub(crate) fn new(rate: u32, most: usize) -> Pace {
        let step = 1_000_000_000 / u64::from(rate.max(1));
        Pace { step, longest: step * most as u64, last: None, next: 0, behind: step * 2, screen: None, calm: None }
    }

    /// The screen began a refresh at `at` and does so every `period`.
    pub(crate) fn screen(&mut self, at: u64, period: f64) {
        let refreshes = (self.step as f64 / period).round();
        let step = refreshes * period;
        // (A screen that has no such rate: 75 a second, for 30.)
        let near = refreshes >= 1.0 && (step / self.step as f64 - 1.0).abs() < 0.01;
        self.screen = near.then_some((at, period));
        if near {
            self.step = step as u64;
        }
    }

    /// Moves the next step's time towards the middle of a refresh.
    fn settle(&mut self) {
        let Some((at, period)) = self.screen else { return };
        let past = (self.due(self.next) as f64 - at as f64).rem_euclid(period) - period / 2.0;
        self.next = self.next.saturating_add_signed(-past.clamp(-NUDGE, NUDGE) as i64);
    }

    /// The title's frame of time `now` is there: the pictures up to it, in
    /// order. After a gap longer than can be filled (a load, a cut away), and
    /// for the first frame, the frame itself, from which the steps go on.
    pub(crate) fn frame(&mut self, now: u64) -> Vec<Step> {
        let from = self.last.replace(now);
        let Some(from) = from.filter(|&f| now > f && now - f <= self.longest) else {
            // (Never before what was given out last.)
            let content = now.max(self.next);
            self.next = content + self.step;
            self.settle();
            self.calm = None;
            return vec![Step { content, time: None, earliest: content }];
        };
        let beside = self.step / BESIDE;
        let mut steps = Vec::new();
        while self.next <= now + beside {
            let own = self.next + beside >= now;
            // (A step a little past the frame before was not shown as that
            // frame only if it is further from it than `beside`.)
            let time = self.next.saturating_sub(from) as f32 / (now - from) as f32;
            let earliest = (from + beside).min(self.next);
            steps.push(Step { content: self.next, time: (!own).then_some(time), earliest });
            self.next += self.step;
            self.settle();
        }
        steps
    }

    /// The longest time between two of the title's frames that is filled.
    pub(crate) fn longest(&self) -> u64 {
        self.longest
    }

    /// When the picture of the title's time `content` is to be shown.
    pub(crate) fn due(&self, content: u64) -> u64 {
        content + self.behind
    }

    /// The pictures of a frame ([`Step::earliest`]) were ready at `ready`.
    /// Whether the way behind changed.
    pub(crate) fn made(&mut self, earliest: u64, ready: u64) -> bool {
        let due = self.due(earliest);
        if ready + MARGIN > due {
            // (By half steps: whole refreshes, on most screens.)
            let half = self.step / 2;
            let was = self.behind;
            self.behind = (was + (ready + MARGIN - due).div_ceil(half) * half).min(was.max(self.step * FURTHEST));
            self.calm = None;
            return self.behind != was;
        }
        let spare = due - ready;
        let (since, least) = self.calm.map_or((ready, spare), |(since, least)| (since, least.min(spare)));
        self.calm = Some((since, least));
        if ready.saturating_sub(since) < CALM {
            return false;
        }
        self.calm = None;
        // (What is left must still be a margin and a bit more, or the next
        // slow frame takes it back.)
        let half = self.step / 2;
        let halves = least.saturating_sub(2 * MARGIN) / half;
        self.behind -= half * if halves > 4 { halves } else { halves.min(1) };
        halves > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    /// Runs the title's frames, each `gap` after the one before and ready
    /// `takes` after its own time; what was shown: (when, title's time).
    fn shown(pace: &mut Pace, gaps: impl Iterator<Item = u64>, takes: u64) -> Vec<(u64, f64)> {
        let mut now = 1_000 * MS;
        let (mut all, mut before): (Vec<(u64, f64)>, u64) = (Vec::new(), now);
        for gap in gaps {
            now += gap;
            for step in pace.frame(now) {
                pace.made(step.earliest, now + takes);
                let of = step.time.map_or(now as f64, |t| before as f64 + f64::from(t) * (now - before) as f64);
                all.push((pace.due(step.content), of));
            }
            before = now;
        }
        all
    }

    /// The steps between what was shown, in ms, but for the first `skip`.
    fn steps(shown: &[(u64, f64)], skip: usize) -> Vec<f64> {
        shown[skip..].windows(2).map(|w| (w[1].0 - w[0].0) as f64 / 1e6).collect()
    }

    #[test]
    fn thirty_a_second_come_out_of_any_rate() {
        for (gap, takes) in [(50, 45), (55, 60), (33, 30), (22, 25), (66, 70), (95, 90), (16, 16)] {
            let mut pace = Pace::new(30, 4);
            let all = shown(&mut pace, std::iter::repeat_n(gap * MS, 200), takes * MS);
            let even = steps(&all, 8);
            assert!(even.iter().all(|s| (s - 33.333).abs() < 0.01), "{gap} ms frames: {even:?}");
            // What is shown is where the title was then, to a tenth of a step.
            for w in all[8..].windows(2) {
                assert!(((w[1].1 - w[0].1) / 1e6 - 33.333).abs() < 6.7, "{gap} ms frames: {w:?}");
            }
            let seconds = 200.0 * gap as f64 / 1000.0;
            assert!((all.len() as f64 - seconds * 30.0).abs() < 4.0, "{gap} ms frames: {} in {seconds} s", all.len());
        }
    }

    #[test]
    fn uneven_frames_are_shown_evenly() {
        let gaps = [48, 61, 44, 70, 52, 39, 88, 50, 47, 63].map(|g| g * MS);
        let mut pace = Pace::new(30, 4);
        let all = shown(&mut pace, gaps.into_iter().cycle().take(400), 50 * MS);
        // The way behind has met the longest frame once: from there on no step
        // is another length.
        let even = steps(&all, 40);
        assert!(even.iter().all(|s| (s - 33.333).abs() < 0.01), "{even:?}");
        assert!(all.windows(2).all(|w| w[1].1 > w[0].1), "never back in time");
    }

    #[test]
    fn a_stop_is_not_filled_and_no_burst_follows() {
        let mut pace = Pace::new(30, 4);
        pace.frame(1_000 * MS);
        assert_eq!(pace.frame(1_050 * MS).len(), 1);
        // Two seconds of nothing: the frame after it alone.
        let after = pace.frame(3_050 * MS);
        assert_eq!(after, [Step { content: 3_050 * MS, time: None, earliest: 3_050 * MS }]);
        assert_eq!(pace.frame(3_090 * MS).len(), 1);
        // The title's clock standing still or two frames at once give nothing
        // twice.
        assert!(pace.frame(3_090 * MS).iter().all(|s| s.content > 3_083 * MS));
    }

    #[test]
    fn a_slow_place_still_gets_thirty_on_time() {
        // 13 frames a second, uneven, on a card 110 ms behind the title.
        let mut pace = Pace::new(30, 4);
        let gaps = [78, 60, 95, 70, 130, 66, 82, 74, 61, 88];
        let mut now = 1_000 * MS;
        let (mut late, mut all, mut last) = (0, 0, 0);
        for i in 0..600 {
            now += gaps[i % gaps.len()] * MS;
            for step in pace.frame(now) {
                pace.made(step.earliest, now + 110 * MS);
                if i >= 50 {
                    all += 1;
                    late += u32::from(pace.due(step.content) < now + 110 * MS);
                    assert!(last == 0 || step.content - last < 34 * MS, "a step left out");
                    last = step.content;
                }
            }
        }
        assert!(all > 1_200 && late == 0, "{late} of {all} late, {} ms behind", pace.behind / MS);
        assert!(pace.behind < pace.step * FURTHEST, "{} ms behind", pace.behind / MS);
    }

    /// How long the pictures stand: the title's frames come 60 ms apart, but
    /// every fortieth takes `long`; the most and the mean of the longest stand
    /// of each, with up to `most` pictures a gap.
    fn stands(most: usize, long: u64) -> (f64, f64) {
        let mut pace = Pace::new(30, most);
        let (mut now, mut at, mut each, mut worst) = (1_000 * MS, 0, Vec::new(), 0u64);
        for i in 0..800 {
            now += if i % 40 == 39 { long } else { 60 } * MS;
            let ready = now + 70 * MS;
            for step in pace.frame(now) {
                pace.made(step.earliest, ready);
                // Shown when due, or as soon as there: the thread that shows
                // takes some 5 ms a picture.
                let shown = pace.due(step.content).max(ready).max(at + 5 * MS);
                worst = worst.max(shown - at);
                at = shown;
            }
            if i % 40 == 0 {
                if i > 0 {
                    each.push(worst as f64 / 1e6);
                }
                worst = 0;
            }
        }
        // (The first ones: the way behind is still growing.)
        let rest = &each[2..];
        (rest.iter().copied().fold(0.0, f64::max), rest.iter().sum::<f64>() / rest.len() as f64)
    }

    #[test]
    fn a_long_frame_stands_only_for_what_is_beyond_the_way_behind() {
        for long in [230, 280, 350, 390] {
            let (six, twelve) = (stands(6, long), stands(12, long));
            println!("a frame of {long} ms: up to 6 pictures {six:.0?} ms (most, mean), up to 12 {twelve:.0?}");
            assert!(twelve.0 < six.0 - 60.0, "{long}: {six:?} {twelve:?}");
        }
        // Beyond what is filled nothing changes.
        assert_eq!(stands(6, 700), stands(12, 700));
    }

    #[test]
    fn a_load_leaves_no_long_way_behind() {
        let mut pace = Pace::new(30, 4);
        // Frames of 55 ms, then a load: frames of a second, each ready later
        // than the next one comes; then frames of 55 ms again.
        shown(&mut pace, std::iter::repeat_n(55 * MS, 100), 60 * MS);
        let usual = pace.behind;
        let mut now = 100_000 * MS;
        for _ in 0..20 {
            now += 1_000 * MS;
            for step in pace.frame(now) {
                pace.made(step.earliest, now + 1_700 * MS);
                assert!(pace.behind <= pace.step * FURTHEST, "{} ms behind", pace.behind / MS);
            }
        }
        for _ in 0..800 {
            now += 55 * MS;
            for step in pace.frame(now) {
                pace.made(step.earliest, now + 60 * MS);
            }
        }
        // (The steps are not whole nanoseconds.)
        assert!(pace.behind <= usual + MS, "{} ms behind, {} before the load", pace.behind / MS, usual / MS);
    }

    #[test]
    fn a_frame_beside_a_step_is_shown_itself() {
        let mut pace = Pace::new(25, 4);
        pace.frame(1_000 * MS);
        assert_eq!(pace.frame(1_042 * MS), [Step { content: 1_040 * MS, time: None, earliest: 1_004 * MS }]);
        assert_eq!(pace.frame(1_078 * MS), [Step { content: 1_080 * MS, time: None, earliest: 1_046 * MS }]);
        let two = pace.frame(1_178 * MS);
        assert_eq!(two.len(), 2);
        assert_eq!(two[0], Step { content: 1_120 * MS, time: Some(0.42), earliest: 1_082 * MS });
    }

    #[test]
    fn the_way_behind_grows_at_once_and_falls_after_calm() {
        let mut pace = Pace::new(30, 4);
        pace.frame(0);
        let before = pace.due(0);
        assert!(pace.made(0, before + 10 * MS));
        assert_eq!(pace.due(0), before + pace.step / 2 * 2);
        // Early by far for ten seconds: half a step less.
        for i in 1..=305 {
            let content = i * pace.step;
            pace.made(content, content + MS);
        }
        assert_eq!(pace.due(0), before + pace.step / 2);
    }

    #[test]
    fn pictures_are_shown_in_the_middle_of_the_screens_refreshes() {
        let period = 16_666_386.9;
        let gaps = [48, 61, 44, 70, 52, 39, 88, 50, 47, 63].map(|g| g * MS);
        let mut pace = Pace::new(30, 4);
        pace.screen(1_003 * MS, period);
        let all = shown(&mut pace, gaps.into_iter().cycle().take(4_000), 50 * MS);
        // (At most half a refresh to go, a tenth of a millisecond a picture.)
        for w in all[120..].windows(2) {
            let into = ((w[0].0 - 1_003 * MS) as f64 / period).fract();
            assert!((into - 0.5).abs() < 0.02, "{into} of a refresh");
            assert!(((w[1].0 - w[0].0) as f64 / period - 2.0).abs() < 0.001, "two refreshes a picture");
        }
        // A screen of 75 a second has none for 30: the pictures go by the clock.
        let mut pace = Pace::new(30, 4);
        pace.screen(0, 1e9 / 75.0);
        assert_eq!((pace.step, pace.screen), (33_333_333, None));
    }
}
