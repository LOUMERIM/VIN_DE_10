//! While the submitting thread prepares a submission, a thread of ours does
//! what can be done of those behind it in the line
//! (`VICTORY_PREPARE_AHEAD=1`, off by default; needs the lists' plans,
//! [`plan`]): it asks the write watch about what they refresh, puts the title's
//! bytes in under flights' writes, and brings their copies up to date.
//!
//! The submitting thread does all of it again when it comes to them, and
//! finds next to nothing left to copy; the kernel it asks only about what
//! this thread did not. So nothing rests on this thread having done
//! something right but the askings it leaves out, and those are right
//! because of when they were made. A submission reads what the title wrote
//! before it was submitted, and what stands behind a wait what was written before
//! the wait was met. This thread asks once the submission is in the line and
//! every wait before it is met, or will be by the card, in its order
//! (`crate::queue`): what the title's threads write after that is not for
//! it. What we write into title memory ourselves meanwhile:
//!
//! - copies done at submission are told to the journal (`crate::watch::wrote`);
//! - what flights land is noted here ([`landed`]), and asked about again;
//! - steps that write we do not know where ([`ran`]) make the askings worth
//!   nothing.
//!
//! What this thread copies into a host copy goes up with the next submission
//! sent, which may be one ahead of the one it is for. The console's card would
//! see the title's bytes in memory at that time too. What must not happen is
//! that it sends bytes up over what shaders of the submission ahead write:
//! ranges are given to shaders (`Shadow::writing`) and refreshed here under
//! one lock of the copy's, so that either the bytes are among what goes up
//! ahead of those shaders, or the range is seen declared and left alone. And
//! where the submitting thread itself is between writing title memory and
//! the copies' references ([`claim`]), this thread stays away.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar};

use super::plan::Plan;
use super::*;

pub(crate) fn on() -> bool {
    if !plan::on() || !relay() {
        return false;
    }
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_PREPARE_AHEAD") {
        return on;
    }
    // Read here: whether a thread prepares ahead.
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PREPARE_AHEAD"))
}

/// The thread has begun: from then on what it has to know of is noted,
/// whether [`on`] or not (it may come and go).
static STARTED: AtomicBool = AtomicBool::new(false);

pub(crate) fn wanted() -> bool {
    STARTED.load(Relaxed)
}

/// What was done ahead for the lists of some parts of submissions.
pub(super) struct Group {
    /// The page ranges asked about.
    asked: Vec<(usize, usize)>,
    /// [`RAN`] and the number of the next landing noted, before that.
    ran: u64,
    landed: u64,
}

#[derive(Default)]
enum State {
    #[default]
    None,
    Working,
    Done(Arc<Group>),
    /// The submitting thread has come to it, once: the title may submit a list
    /// again, with memory written since.
    Taken,
}

/// Of a list: whether it was asked about ahead, or is being. What it
/// refreshes is brought up to date after that, for as long as nobody took it.
#[derive(Default)]
pub(super) struct Mark(Mutex<State>);

/// Told when a mark is done, and when this thread leaves a range.
static MOVED: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

fn told() {
    drop(MOVED.0.lock().unwrap_or_else(|e| e.into_inner()));
    MOVED.1.notify_all();
}

impl Mark {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether the submitting thread has not come to the list yet.
    fn left(&self) -> bool {
        matches!(*self.state(), State::Done(_))
    }

    /// What was done for the list, once; waits while it
    /// is being asked about. (The refreshes still to be done are the
    /// submitting thread's then.)
    fn take(&self) -> Option<Arc<Group>> {
        let mut moved = MOVED.0.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            {
                let mut state = self.state();
                match std::mem::replace(&mut *state, State::Taken) {
                    State::None | State::Taken => return None,
                    State::Done(group) => return Some(group),
                    State::Working => *state = State::Working,
                }
            }
            moved = MOVED.1.wait(moved).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// The lists of a part of a submission that stands in the line.
#[derive(Clone)]
pub(crate) struct Part(Vec<Arc<Plan>>);

/// The parts being prepared by the submitting thread, which stand in the line no
/// longer and are not in the air yet.
static RUNNING: Mutex<Vec<Part>> = Mutex::new(Vec::new());

/// The submitting thread takes `lists` out of the line to prepare them, until
/// what this returns is dropped.
pub(crate) fn running<'a>(lists: impl Iterator<Item = &'a HostList>) -> Running {
    if wanted() {
        // (A list without a plan is none the helper may go past.)
        *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Part::of(lists).into_iter().collect();
    }
    Running
}

pub(crate) struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        if wanted() {
            RUNNING.lock().unwrap_or_else(|e| e.into_inner()).clear();
            poke();
        }
    }
}

/// Whether a bottom-of-pipe write of what is being prepared meets `wait`.
pub(crate) fn running_meets(wait: &crate::list::ValueWait) -> bool {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|p| p.meets(wait) == Some(true))
}

impl Part {
    /// `None` if one of them has no plan.
    pub(crate) fn of<'a>(lists: impl Iterator<Item = &'a HostList>) -> Option<Part> {
        lists.map(HostList::plan_made).collect::<Option<Vec<_>>>().map(Part)
    }

    /// Those not taken yet are to be prepared by the caller.
    pub(crate) fn claim(&self) -> Option<Part> {
        let mine: Vec<Arc<Plan>> = self
            .0
            .iter()
            .filter(|plan| {
                let mut state = plan.early.state();
                let free = matches!(*state, State::None);
                if free {
                    *state = State::Working;
                }
                free
            })
            .cloned()
            .collect();
        (!mine.is_empty()).then_some(Part(mine))
    }

    /// The last bottom-of-pipe write of its lists where `wait` looks:
    /// whether it meets it. `None`: there is none.
    pub(crate) fn meets(&self, wait: &crate::list::ValueWait) -> Option<bool> {
        let (address, bytes) = wait.place();
        let last = self.0.iter().rev().flat_map(|p| p.writes.iter().rev()).find(|(at, _, n)| *at < address + bytes && address < *at + *n)?;
        Some(matches!(last, (at, crate::queue::Written::Value(v), n) if *at == address && *n >= bytes && wait.holds_for(*v)))
    }
}

/// Steps of ours that wrote title memory nobody knows where, so far.
static RAN: AtomicU64 = AtomicU64::new(0);

pub(super) fn ran() {
    RAN.fetch_add(1, Relaxed);
}

/// What flights put into title memory (pages, the first and past the last),
/// and the number of the first of these.
static LANDED: Mutex<(u64, std::collections::VecDeque<(usize, usize)>)> = Mutex::new((0, std::collections::VecDeque::new()));
/// The most of them kept: past these an older asking is worth nothing.
const KEPT: usize = 1 << 14;
const PAGE: usize = 64 << 10;

/// What the card wrote goes, or went, into title memory at `[at, at + len)`.
pub(crate) fn landed(at: usize, len: usize) {
    // (Said before the write too: `crate::watch::writing`.)
    crate::watch::records::ours(at, len);
    if !wanted() || len == 0 {
        return;
    }
    let pages = (at / PAGE, (at + len).div_ceil(PAGE));
    let mut landed = LANDED.lock().unwrap_or_else(|e| e.into_inner());
    landed.1.push_back(pages);
    if landed.1.len() > KEPT {
        landed.1.pop_front();
        landed.0 += 1;
    }
}

fn landed_so_far() -> u64 {
    let landed = LANDED.lock().unwrap_or_else(|e| e.into_inner());
    landed.0 + landed.1.len() as u64
}

/// The pages landed since number `since`, each once, in order; `None` if that
/// is not known any more.
fn landed_since(since: u64) -> Option<Vec<usize>> {
    let landed = LANDED.lock().unwrap_or_else(|e| e.into_inner());
    let from = since.checked_sub(landed.0)? as usize;
    let mut pages: Vec<usize> = landed.1.iter().skip(from).flat_map(|&(a, b)| a..b).collect();
    drop(landed);
    pages.sort_unstable();
    pages.dedup();
    Some(pages)
}

/// What a submission has from this thread: the page ranges that need not be asked
/// about, but for those (addresses) that have to be again.
#[derive(Default)]
pub(super) struct Had {
    pub(super) asked: Vec<(usize, usize)>,
    pub(super) again: Vec<(usize, usize)>,
}

/// Takes what was done for `plans`.
pub(super) fn take(plans: &[Arc<Plan>]) -> Had {
    let mut had = Had::default();
    if !wanted() {
        return had;
    }
    let began = std::time::Instant::now();
    let mut groups: Vec<Arc<Group>> = Vec::new();
    let now = RAN.load(Relaxed);
    let mut since = u64::MAX;
    let mut found = 0;
    for plan in plans {
        let Some(group) = plan.early.take().filter(|g| g.ran == now) else {
            continue;
        };
        found += 1;
        if !groups.iter().any(|g| Arc::ptr_eq(g, &group)) {
            since = since.min(group.landed);
            groups.push(group);
        }
    }
    STATS[WAITED].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    STATS[LISTS].fetch_add(plans.len() as u64, Relaxed);
    if groups.is_empty() {
        return had;
    }
    let Some(pages) = landed_since(since) else {
        return had;
    };
    STATS[FOUND].fetch_add(found, Relaxed);
    had.asked = groups.iter().flat_map(|g| g.asked.iter().copied()).collect();
    had.asked.sort_unstable();
    let mut most = 0;
    // For each range the furthest end of those up to it.
    let ends: Vec<usize> = had
        .asked
        .iter()
        .map(|r| {
            most = most.max(r.1);
            most
        })
        .collect();
    for page in pages {
        let n = had.asked.partition_point(|r| r.0 <= page);
        if n == 0 || ends[n - 1] <= page {
            continue;
        }
        STATS[AGAIN].fetch_add(1, Relaxed);
        match had.again.last_mut() {
            Some(last) if last.1 == page * PAGE => last.1 += PAGE,
            _ => had.again.push((page * PAGE, (page + 1) * PAGE)),
        }
    }
    had
}

/// Where the submitting thread is between a write of its own into title
/// memory and the sends of the submission being taken, and where this one is
/// at work.
struct Limbo {
    ranges: Vec<(usize, usize)>,
    at_work: Option<(usize, usize)>,
}

static LIMBO: Mutex<Limbo> = Mutex::new(Limbo { ranges: Vec::new(), at_work: None });

fn limbo() -> std::sync::MutexGuard<'static, Limbo> {
    LIMBO.lock().unwrap_or_else(|e| e.into_inner())
}

fn meet(a: (usize, usize), b: (usize, usize)) -> bool {
    a.0 < b.1 && b.0 < a.1
}

/// The submitting thread is about to write title memory `[at, at + len)`:
/// until [`settled`] this thread leaves copies of it alone.
pub(super) fn claim(at: usize, len: usize) {
    if !wanted() {
        return;
    }
    let mut limbo = limbo();
    limbo.ranges.push((at, at + len));
    drop(left(limbo, (at, at + len)));
}

/// Waits until this thread is not at work in `range`.
fn left(mut limbo: std::sync::MutexGuard<'static, Limbo>, range: (usize, usize)) -> std::sync::MutexGuard<'static, Limbo> {
    while limbo.at_work.is_some_and(|w| meet(w, range)) {
        limbo = LEFT.wait(limbo).unwrap_or_else(|e| e.into_inner());
    }
    limbo
}

static LEFT: Condvar = Condvar::new();

/// The submission's sends are taken, and its references written.
pub(super) fn settled() {
    if !wanted() {
        return;
    }
    limbo().ranges.clear();
}

/// Does `work` on the parts of a copy of `[from, to)` (4 MiB, so that the
/// submitting thread never waits for more), but for those with something that
/// it [`claim`]ed.
fn beside(from: usize, to: usize, mut work: impl FnMut(usize, usize)) {
    const PART: usize = 4 << 20;
    let mut at = from;
    while at < to {
        let part = (at, ((at / PART + 1) * PART).min(to));
        at = part.1;
        {
            let mut limbo = limbo();
            if limbo.ranges.iter().any(|&r| meet(r, part)) {
                STATS[AWAY].fetch_add(1, Relaxed);
                continue;
            }
            limbo.at_work = Some(part);
        }
        work(part.0, part.1);
        limbo().at_work = None;
        LEFT.notify_all();
    }
}

/// Told when there may be something new to prepare.
static MORE: (Mutex<u64>, Condvar) = (Mutex::new(0), Condvar::new());

pub(crate) fn poke() {
    if wanted() {
        *MORE.0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        MORE.1.notify_one();
    }
}

/// Starts the thread, once, if there is to be one. `next`: the parts free to be
/// prepared, in order, taken ([`Part::claim`]).
pub(crate) fn start(next: fn() -> Vec<Part>) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if !on() || ONCE.is_completed() {
        return;
    }
    ONCE.call_once(|| {
        let made = std::thread::Builder::new().name("victory-ahead".into()).spawn(move || {
            use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL};
            // SAFETY: this thread's own priority.
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
            crate::cores::keep_on_fast_cores("victory-ahead");
            crate::watch::ahead_here();
            crate::queue::no_drain_here();
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                loop {
                    let seen = *MORE.0.lock().unwrap_or_else(|e| e.into_inner());
                    let parts = if on() { next() } else { Vec::new() };
                    if !parts.is_empty() {
                        prepare(&parts);
                        continue;
                    }
                    let more = MORE.0.lock().unwrap_or_else(|e| e.into_inner());
                    if *more == seen {
                        // (A value the line stands at may be written without a
                        // word to us.)
                        let _ = MORE.1.wait_timeout(more, std::time::Duration::from_millis(2));
                    }
                }
            }));
            if ended.is_err() {
                // The submitting thread would wait for it for good.
                fail(format_args!("the thread that prepares submissions ahead panicked"));
            }
        });
        match made {
            Ok(_) => {
                STARTED.store(true, Relaxed);
                tracing::info!("submissions in the line are prepared ahead by a thread of ours (VICTORY_PREPARE_AHEAD=1)");
            }
            Err(e) => tracing::warn!(error = %e, "no thread to prepare submissions ahead: the submitting thread does"),
        }
    });
}

/// What can be done now for the lists of `parts`: one asking for all of them,
/// the rest part by part, each done with as soon as it is.
fn prepare(parts: &[Part]) {
    let began = std::time::Instant::now();
    let _preparing = crate::timeline::span("ahead: parts prepared");
    let (ran, landed) = (RAN.load(Relaxed), landed_so_far());
    let asking = crate::timeline::span("ahead: asking the write watch");
    let asked = crate::watch::ask_beside(&plan::asks(parts.iter().flat_map(|p| &p.0).map(|p| &**p)));
    asking.end();
    let group = Arc::new(Group { asked, ran, landed });
    STATS[ASKING].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    for plan in parts.iter().flat_map(|p| &p.0) {
        *plan.early.state() = State::Done(group.clone());
    }
    told();
    STATS[ROUNDS].fetch_add(1, Relaxed);
    for part in parts {
        if !bring_up_to_date(&part.0) {
            STATS[OVERTAKEN].fetch_add(1, Relaxed);
        }
    }
    STATS[PARTS].fetch_add(parts.len() as u64, Relaxed);
    STATS[WORKED].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
}

/// The copies that the lists of `plans` refresh, for as long as the
/// submitting thread has not come to them; whether it had not before the end.
fn bring_up_to_date(plans: &[Arc<Plan>]) -> bool {
    let left_to_us = || plans.iter().all(|p| p.early.left());
    let began = std::time::Instant::now();
    let mut stage = crate::timeline::span("ahead: title bytes under flights' writes");
    // (As for a submission: `stale_under_flights`.)
    let mut left = 4096;
    for (shadow, from, to) in plan::under(plans.iter().map(|p| &**p)) {
        if !left_to_us() {
            return false;
        }
        if shadow.carded() {
            beside(from, to, |from, to| {
                shadow.merge_under_writes(from, to - from, &mut left);
            });
        }
    }
    STATS[UNDER].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
    stage.next("ahead: refreshes");
    for (shadow, from, to) in plan::front(plans, &[]) {
        // (Copies in the PC's memory have snapshots taken when the submission
        // is prepared: left to it.)
        if !shadow.carded() || shadow.nothing_new(from, to - from) {
            continue;
        }
        if !left_to_us() {
            return false;
        }
        STATS[COPIES].fetch_add(1, Relaxed);
        beside(from, to, |from, to| {
            if !shadow.nothing_new(from, to - from) {
                STATS[BYTES].fetch_add(shadow.update_ahead(from, to - from) as u64, Relaxed);
            }
        });
    }
    stage.end();
    true
}

/// Since the last frame-rate line, by the places below.
static STATS: [AtomicU64; 13] = [const { AtomicU64::new(0) }; 13];
const PARTS: usize = 0;
const WORKED: usize = 1;
const ASKING: usize = 2;
const UNDER: usize = 3;
const COPIES: usize = 4;
const BYTES: usize = 5;
/// Parts of copies left alone for a [`claim`].
const AWAY: usize = 6;
/// Of the submissions prepared: lists, those found done ahead, the time
/// waited for that, and pages asked about again.
const LISTS: usize = 7;
const FOUND: usize = 8;
const WAITED: usize = 9;
const AGAIN: usize = 10;
/// Askings, and parts the submitting thread came to before all of their
/// refreshes were done.
const ROUNDS: usize = 11;
const OVERTAKEN: usize = 12;

pub(super) fn log(frames: f64) {
    if !wanted() {
        return;
    }
    let s: Vec<f64> = STATS.iter().map(|s| s.swap(0, Relaxed) as f64 / frames).collect();
    tracing::info!(
        "submissions prepared ahead per frame (VICTORY_PREPARE_AHEAD=1): {:.1} parts in {:.1} askings, {:.1} of them \
         taken over before they were done, in {:.1} ms ({:.1} asking the write watch, {:.1} the title's bytes under \
         flights' writes, the rest {:.0} refreshes of {:.1} MB), {:.1} parts of copies left alone for the submitting \
         thread's own writes; of the {:.0} lists it came to {:.0} were done, {:.2} ms waited for that, {:.0} pages landed meanwhile and asked about again",
        s[PARTS],
        s[ROUNDS],
        s[OVERTAKEN],
        s[WORKED] / 1e3,
        s[ASKING] / 1e3,
        s[UNDER] / 1e3,
        s[COPIES],
        s[BYTES] / 1048576.0,
        s[AWAY],
        s[LISTS],
        s[FOUND],
        s[WAITED] / 1e3,
        s[AGAIN],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_landed_since_a_number_is_told_once_in_order() {
        // (Only this test notes landings: the thread is not started in tests.)
        STARTED.store(true, Relaxed);
        landed(5 * PAGE + 10, 20);
        let since = landed_so_far();
        landed(9 * PAGE, 2 * PAGE);
        landed(3 * PAGE - 1, 2);
        landed(9 * PAGE + 7, 1);
        assert_eq!(landed_since(since), Some(vec![2, 3, 9, 10]));
        assert_eq!(landed_since(landed_so_far()), Some(Vec::new()));
        for _ in 0..KEPT + 1 {
            landed(PAGE, 1);
        }
        assert_eq!(landed_since(since), None);
        STARTED.store(false, Relaxed);
    }

    #[test]
    fn a_claimed_range_is_left_alone_until_the_submission_is_settled() {
        // (What `claim` does when the thread runs.)
        limbo().ranges.push((100, 200));
        let mut did = 0;
        beside(150, 160, |_, _| did += 1);
        beside(200, 300, |_, _| did += 1);
        assert_eq!(did, 1);
        limbo().ranges.clear();
        // (In parts of 4 MiB.)
        let mut parts = Vec::new();
        beside(150, (8 << 20) + 5, |from, to| parts.push((from, to)));
        assert_eq!(parts, [(150, 4 << 20), (4 << 20, 8 << 20), (8 << 20, (8 << 20) + 5)]);
        assert!(limbo().at_work.is_none());
    }
}
