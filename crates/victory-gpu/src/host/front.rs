//! What a submission refreshes in front of its steps, begun while it is
//! still being asked about (`VICTORY_FRONT_BESIDE=1`, off by default; needs the
//! lists' plans, [`plan`]).
//!
//! The submitting thread asks the write watch about a submission's memory and
//! puts the title's bytes in under flights' writes, 11 ms a frame alone, and
//! then brings the copies up to date with the threads of
//! `crate::shadow::wide`, 23 ms, of which the most is one copy: that of the
//! title's big heap, 174 MB of view memory looked at 11 times a frame (timeline
//! tl26-k: the flushes take as long as their longest refresh). View memory is
//! known by its guards, not by the asking, so its copies need not wait for it:
//! threads of ours begin with them as soon as the lists are known, and the
//! submitting thread finds them done, or does the rest with them.
//!
//! Nothing gives ranges of a copy to shaders before that is done
//! ([`Begun::finish`]), and what goes into the ranges flights in the air may
//! write is not touched by a refresh, whoever does it. If flights had to be
//! waited for in between, title memory has changed by what they wrote, and
//! all is refreshed again.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

type Spans = Vec<(Arc<crate::shadow::Shadow>, usize, usize)>;

fn on() -> bool {
    super::plan::on() && crate::watch::port_guard() && crate::watch::light() && crate::asked!("VICTORY_FRONT_BESIDE")
}

/// Threads kept for this. One has the big copy, the other the thousands of
/// small ones.
const THREADS: usize = 2;
/// From this many bytes on a span is a piece of work of its own.
const BIG: usize = 4 << 20;
/// Of the others so many are one.
const TOGETHER: usize = 64;

/// Since the last frame line: submissions begun so, their spans, pieces of
/// work, those of them our threads did, microseconds waited at the end, and
/// begun for nothing.
static STATS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

pub(super) struct Work {
    /// The big ones first.
    spans: Spans,
    /// Pieces: from and to in `spans`.
    pieces: Vec<(usize, usize)>,
    next: AtomicUsize,
    left: Mutex<usize>,
    done: Condvar,
}

impl Work {
    /// Does pieces until none is left to begin; how many.
    pub(super) fn help(&self) -> u64 {
        let mut did = 0;
        while let Some(&(from, to)) = self.pieces.get(self.next.fetch_add(1, Relaxed)) {
            for (shadow, a, b) in &self.spans[from..to] {
                if shadow.nothing_new(*a, *b - *a) {
                    #[cfg(feature = "diagnostics")]
                    super::FLUSHES[2].fetch_add(1, Relaxed);
                    continue;
                }
                super::Batch::update(shadow, *a, *b);
            }
            did += 1;
            let mut left = self.left.lock().unwrap_or_else(|e| e.into_inner());
            *left -= 1;
            if *left == 0 {
                self.done.notify_all();
            }
        }
        did
    }

    fn wait(&self) {
        let mut left = self.left.lock().unwrap_or_else(|e| e.into_inner());
        while *left > 0 {
            left = self.done.wait(left).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// The refreshes of a submission, some of them begun.
pub(super) struct Begun {
    pub(super) work: Arc<Work>,
    /// The spans not begun.
    rest: Spans,
}

impl Begun {
    /// The spans begun.
    pub(super) fn spans(&self) -> &[(Arc<crate::shadow::Shadow>, usize, usize)] {
        &self.work.spans
    }

    pub(super) fn take_rest(&mut self) -> Spans {
        std::mem::take(&mut self.rest)
    }

    /// All of them are done after this.
    pub(super) fn finish(&self) {
        self.work.help();
        let began = std::time::Instant::now();
        let _waiting = crate::timeline::span("refreshes begun beside: the last of them");
        self.work.wait();
        STATS[4].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    }
}

impl Drop for Begun {
    fn drop(&mut self) {
        self.finish();
    }
}

struct Threads {
    /// The work, and which it is: a thread joins each once.
    now: Mutex<(Option<Arc<Work>>, u64)>,
    more: Condvar,
}

fn threads() -> &'static Threads {
    static THREADS_HERE: OnceLock<&'static Threads> = OnceLock::new();
    THREADS_HERE.get_or_init(|| {
        let threads: &'static Threads = Box::leak(Box::new(Threads { now: Mutex::new((None, 0)), more: Condvar::new() }));
        for i in 0..THREADS {
            // (One that is not there is only missed.)
            let _ = std::thread::Builder::new().name(format!("victory-front-{i}")).spawn(move || {
                crate::cores::keep_helper_on_fast_cores("victory-front");
                // What it takes of a long copy it shares with threads that
                // take no other work meanwhile (`Shadow::take_all`): the
                // copy's lock is held.
                crate::watch::ahead_here();
                let mut seen = 0;
                loop {
                    let work = {
                        let mut now = threads.now.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if now.1 != seen {
                                seen = now.1;
                                if let Some(work) = now.0.clone() {
                                    break work;
                                }
                            }
                            now = threads.more.wait(now).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    let working = crate::timeline::span("refreshes begun beside");
                    let did = work.help();
                    working.end();
                    STATS[3].fetch_add(did, Relaxed);
                }
            });
        }
        threads
    })
}

/// The refreshes in front ([`super::plan::front`]) of the submission that is
/// about to be asked about: those of memory the kernel is not asked about are
/// begun. `None`: not so many that it pays, or not wanted.
pub(super) fn begin(plans: &[Arc<super::plan::Plan>], parts: &[usize]) -> Option<Begun> {
    if !on() {
        return None;
    }
    let (mut spans, rest): (Spans, Spans) =
        super::plan::front(plans, parts).into_iter().partition(|(shadow, ..)| shadow.known_by_guards());
    let big = |s: &(Arc<crate::shadow::Shadow>, usize, usize)| s.2 - s.1 >= BIG;
    if spans.len() < TOGETHER && !spans.iter().any(big) {
        return None;
    }
    spans.sort_by_key(|s| std::cmp::Reverse(if big(s) { s.2 - s.1 } else { 0 }));
    let bigs = spans.iter().take_while(|s| big(s)).count();
    let mut pieces: Vec<(usize, usize)> = (0..bigs).map(|i| (i, i + 1)).collect();
    pieces.extend((bigs..spans.len()).step_by(TOGETHER).map(|i| (i, (i + TOGETHER).min(spans.len()))));
    STATS[0].fetch_add(1, Relaxed);
    STATS[1].fetch_add(spans.len() as u64, Relaxed);
    STATS[2].fetch_add(pieces.len() as u64, Relaxed);
    let work = Arc::new(Work { spans, left: Mutex::new(pieces.len()), pieces, next: AtomicUsize::new(0), done: Condvar::new() });
    let threads = threads();
    {
        let mut now = threads.now.lock().unwrap_or_else(|e| e.into_inner());
        *now = (Some(work.clone()), now.1 + 1);
    }
    threads.more.notify_all();
    Some(Begun { work, rest })
}

/// Flights were waited for after [`begin`]: what was begun is done with and
/// counts for nothing.
pub(super) fn again(begun: Option<Begun>) {
    if let Some(begun) = begun {
        STATS[5].fetch_add(1, Relaxed);
        drop(begun);
    }
}

/// For the frame-rate line.
pub(super) fn log(frames: f64) {
    let s = [0, 1, 2, 3, 4, 5].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if s[0] > 0.0 {
        tracing::info!(
            "refreshes begun while their submission is asked about, per frame (VICTORY_FRONT_BESIDE): {:.1} submissions, {:.0} copies \
             in {:.0} pieces, {:.0} of them done by our threads; waited for the last {:.2} ms; begun for nothing {:.2}",
            s[0],
            s[1],
            s[2],
            s[3],
            s[4] / 1000.0,
            s[5]
        );
    }
}
