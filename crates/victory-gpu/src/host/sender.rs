//! The last steps of a submission sent ahead, on a thread of their own
//! (`VICTORY_SEND_ASIDE=1`, or its phase of `VICTORY_AB`; off by default).
//!
//! The submitting thread prepares every submission, one after the other, and
//! is what the frame waits for on the PC of this project (64 of 71 ms a
//! frame, run fx1-k). Some of what it does at the end of each only has to be
//! done in the queue's order and before the lists run, not before the next
//! preparing begins:
//!
//! - what the CPU changed in copies in the card's memory is recorded into a
//!   list of ours and goes to the queue (`Host::card_before`; its bytes were
//!   taken into the submission's own memory already, `super::send`), and the
//!   compare that follows the lists is recorded;
//! - the round of the heaps' records is waited for (3 to 8 ms a frame), and
//!   the views that waited for a texture are made;
//! - the lists go to the queue, and the signal behind them.
//!
//! With it a submission becomes a [`Job`] at that point and the submitting
//! thread goes on with the next one. The jobs are done by one thread in the
//! order they were given, so the queue gets what it got before, in the same
//! order. What goes to the drawing queue from elsewhere waits until every job
//! given so far is done ([`drain`]): a submission that is waited for, and the
//! swap chain's present. A fetch of what shaders wrote goes to the queue
//! between jobs, as before between submissions; it counts the sends that are
//! on the queue ([`super::QUEUE_ORDER`]), not those numbered.
//!
//! A flight joins the line with its fence's value before that is signalled:
//! who waits for the value waits for the job too.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::{Host, Prelude, fail, host};
use crate::shadow::{CardSpan, Shadow};

/// Whether a submission sent ahead goes this way now. Not with what looks
/// into those last steps from the submitting thread, or gives textures
/// memory on the queue's own time line (`crate::tiles`).
pub(super) fn on() -> bool {
    static CAN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let can = *CAN.get_or_init(|| super::send::own() && !super::upcheck::on() && !crate::tiles::wanted());
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_SEND_ASIDE") {
        return on && can;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    can && *ON.get_or_init(|| std::env::var_os("VICTORY_SEND_ASIDE").is_some_and(|v| v == "1"))
}

/// What our hash passes run with (`super::CardWork`).
#[derive(Clone)]
pub(super) struct Passes {
    pub(super) root: ID3D12RootSignature,
    pub(super) pso: ID3D12PipelineState,
    pub(super) differs: ID3D12Resource,
}

/// The passes over one copy: the copy, its size as hashed, and the pieces,
/// each with where its results go and the pass's mode (`super::card_pass`).
pub(super) type Hashed = (Arc<Shadow>, Vec<(CardSpan, u32, u32)>);

/// The list ahead of the submission's: what goes up to copies in the card's
/// memory, and the pieces hashed again.
pub(super) struct Up {
    pub(super) list: Prelude,
    /// Whether its allocator was reset already.
    pub(super) fresh: bool,
    pub(super) sends: super::send::Sends,
    pub(super) dirty: Vec<(Arc<Shadow>, Vec<(usize, usize)>)>,
    pub(super) hashed: Vec<Hashed>,
    /// With `super::upq`: where what it is brought up through goes.
    pub(super) through: Option<super::upq::Later>,
}

/// The compare behind the submission's lists; the list is one of them.
pub(super) struct Compare {
    pub(super) list: Prelude,
    pub(super) fresh: bool,
    pub(super) hashed: Vec<Hashed>,
}

/// A submission's last steps.
#[derive(Default)]
pub(super) struct Job {
    /// The number of its send (`super::QUEUE_ORDER`).
    pub(super) sent_as: u64,
    pub(super) passes: Option<Passes>,
    pub(super) up: Option<Up>,
    pub(super) compare: Option<Compare>,
    pub(super) heaps: Option<crate::descriptor::SyncedHeaps>,
    /// Its lists, and where a call of its own begins.
    pub(super) lists: Vec<Option<ID3D12CommandList>>,
    pub(super) cuts: Vec<usize>,
    /// What the host's fence is signalled with behind them.
    pub(super) value: u64,
    #[cfg(feature = "diagnostics")]
    pub(super) stamp: Option<usize>,
}

// SAFETY: D3D12 objects (free-threaded), used by one thread at a time.
unsafe impl Send for Job {}

struct Line {
    jobs: VecDeque<Job>,
    given: u64,
    done: u64,
}

static LINE: Mutex<Line> = Mutex::new(Line {
    jobs: VecDeque::new(),
    given: 0,
    done: 0,
});
/// Told when a job is given.
static GIVEN: Condvar = Condvar::new();
/// Told when one is done.
static DONE: Condvar = Condvar::new();
/// Jobs given and not done: [`drain`] costs nothing without any.
static OUT: AtomicU64 = AtomicU64::new(0);

/// What the host's fence was last signalled with here.
static SIGNALLED: AtomicU64 = AtomicU64::new(0);

/// Whether the submission the host's fence is signalled with `value` behind is
/// on the queue.
pub(super) fn sent(value: u64) -> bool {
    use std::sync::atomic::Ordering::Acquire;
    SIGNALLED.load(Acquire) >= value || OUT.load(Acquire) == 0
}

/// Since the last frame-rate line: jobs; microseconds recording, waiting for
/// the heaps' records, giving lists to the queue; microseconds others waited
/// in [`drain`]; jobs that found another in the line; nanoseconds of giving
/// jobs.
static STATS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

fn line() -> std::sync::MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Gives a job to the thread. Under the submission lock, as every
/// submission.
pub(super) fn give(job: Job) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        if let Err(e) = std::thread::Builder::new().name("victory-sender".into()).spawn(work) {
            fail(format_args!("no thread to send submissions with (VICTORY_SEND_ASIDE=1): {e}"));
        }
    });
    let began = std::time::Instant::now();
    let mut line = line();
    STATS[5].fetch_add(u64::from(!line.jobs.is_empty()), Relaxed);
    line.jobs.push_back(job);
    line.given += 1;
    OUT.fetch_add(1, std::sync::atomic::Ordering::Release);
    drop(line);
    GIVEN.notify_one();
    STATS[6].fetch_add(began.elapsed().as_nanos() as u64, Relaxed);
}

/// Waits until every job given so far is done: what the caller gives to the
/// queue then comes behind them.
pub(super) fn drain() {
    if OUT.load(std::sync::atomic::Ordering::Acquire) == 0 {
        return;
    }
    let _span = crate::timeline::span("waiting for the thread that sends");
    let began = std::time::Instant::now();
    let mut line = line();
    let upto = line.given;
    while line.done < upto {
        line = DONE.wait(line).unwrap_or_else(|e| e.into_inner());
    }
    drop(line);
    STATS[4].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
}

fn work() {
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL};
        // SAFETY: this thread's own priority: the submitting thread's.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
    }
    crate::cores::keep_on_fast_cores("victory-sender");
    let Some(host) = host() else {
        return;
    };
    loop {
        let job = {
            let mut line = line();
            loop {
                match line.jobs.pop_front() {
                    Some(job) => break job,
                    None => line = GIVEN.wait(line).unwrap_or_else(|e| e.into_inner()),
                }
            }
        };
        let value = job.value;
        if let Err(e) = host.send_job(job) {
            fail(format_args!("a submission sent ahead could not go to the queue ({e}, VICTORY_SEND_ASIDE=1)"));
        }
        SIGNALLED.fetch_max(value, std::sync::atomic::Ordering::Release);
        let mut line = line();
        line.done += 1;
        OUT.fetch_sub(1, std::sync::atomic::Ordering::Release);
        drop(line);
        DONE.notify_all();
        crate::fence::moved();
    }
}

/// Records `hashed`'s passes into `list` with `passes`; how many.
///
/// # Safety
/// An open list of ours; the copies are kept until it has run.
pub(super) unsafe fn hash(list: &ID3D12GraphicsCommandList, passes: &Passes, hashed: &[Hashed]) -> u32 {
    let mut n = 0;
    // SAFETY: the caller's; live objects.
    unsafe {
        list.SetComputeRootSignature(&passes.root);
        list.SetPipelineState(&passes.pso);
        list.SetComputeRootUnorderedAccessView(3, passes.differs.GetGPUVirtualAddress());
        for (shadow, runs) in hashed {
            let (Some((_, Some(before), _)), size) = (shadow.card_sides(), shadow.card_hash_size()) else {
                continue;
            };
            list.SetComputeRootShaderResourceView(1, shadow.buffer.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(2, before.GetGPUVirtualAddress());
            for (run, at, mode) in runs {
                super::card_pass(list, run, size as u32, *at, *mode);
                n += 1;
            }
        }
    }
    n
}

impl Host {
    /// Does a job: the thread's.
    fn send_job(&self, job: Job) -> windows::core::Result<()> {
        let recording = std::time::Instant::now();
        let mut stage = crate::timeline::span("sender: what goes up, recorded");
        if let (Some(up), Some(passes)) = (&job.up, &job.passes) {
            let (allocator, list) = &up.list;
            // SAFETY: the list's last run finished (`Host::card_done` gave it
            // back); live buffers, which the submission's plan keeps, and the
            // ranges lie in them.
            unsafe {
                if !up.fresh {
                    super::life::reset(allocator)?;
                }
                super::life::open(list, allocator)?;
                #[cfg(feature = "diagnostics")]
                let timed = super::rtstamps::compare_start(list);
                // (With `upq` the submission's memory comes whole into the
                // card's on the copy queue first, as in `Host::card_before`.)
                let slot = up.through.as_ref().and_then(|_| {
                    let (memory, used) = up.sends.source();
                    super::upq::send(self, &self.queue, &[(memory, 0, memory, used)], |_, _, _| {})
                });
                up.sends.record(self, list, &up.dirty, slot.as_ref().and_then(super::upq::Slot::bounce));
                if let Some(through) = &up.through {
                    *through.lock().unwrap_or_else(|e| e.into_inner()) = slot;
                }
                #[cfg(feature = "diagnostics")]
                let timed = {
                    let ranges: usize = up.dirty.iter().map(|d| d.1.len()).sum();
                    super::rtstamps::prelude_end(list, timed, 6, ranges as u32);
                    super::rtstamps::compare_start(list)
                };
                let _passes = hash(list, passes, &up.hashed);
                #[cfg(feature = "diagnostics")]
                super::rtstamps::prelude_end(list, timed, 7, _passes);
                super::life::close(list)?;
                let mut order = super::QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner());
                super::life::execute(&self.queue, &[Some(list.cast()?)]);
                *order = (*order).max(job.sent_as);
            }
        } else {
            let mut order = super::QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner());
            *order = (*order).max(job.sent_as);
        }
        stage.next("sender: the compare, recorded");
        if let (Some(compare), Some(passes)) = (&job.compare, &job.passes) {
            // SAFETY: as above.
            unsafe { super::record_compare(&compare.list, compare.fresh, passes, &compare.hashed)? };
        }
        STATS[1].fetch_add(recording.elapsed().as_micros() as u64, Relaxed);
        stage.next("sender: waiting for the heaps' records");
        let heaps = std::time::Instant::now();
        drop(job.heaps);
        // The slots that waited for a texture's host copy, before the
        // lists that may read them run.
        crate::descriptor::make_waiting();
        STATS[2].fetch_add(heaps.elapsed().as_micros() as u64, Relaxed);
        stage.next("sender: sending");
        let sending = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        let ticks = crate::timeline::ticks();
        // SAFETY: closed lists, kept by their flight until they have run; the
        // fence is ours.
        unsafe {
            let mut from = 0;
            for to in job.cuts.iter().copied().chain([job.lists.len()]) {
                super::life::execute(&self.queue, &job.lists[from..to]);
                from = to;
            }
            super::life::signal(&self.queue, &self.fence, job.value)?;
        }
        super::awake::sent(&self.device);
        #[cfg(feature = "diagnostics")]
        crate::timeline::sent(ticks, job.value, job.stamp);
        self.card_sent();
        STATS[3].fetch_add(sending.elapsed().as_micros() as u64, Relaxed);
        STATS[0].fetch_add(1, Relaxed);
        Ok(())
    }
}

/// The frame line.
pub(super) fn log(frames: f64) {
    let t: Vec<f64> = STATS.iter().map(|s| s.swap(0, Relaxed) as f64 / frames).collect();
    if t[0] == 0.0 {
        return;
    }
    tracing::info!(
        "submissions sent by a thread of their own per frame (VICTORY_SEND_ASIDE=1): {:.1}, {:.1} of them behind another; {:.2} ms \
         recording what goes up and the compares, {:.2} waiting for the heaps' records, {:.2} giving lists to the queue; {:.2} ms \
         giving it the submissions; {:.2} ms others waited until it was done",
        t[0],
        t[5],
        t[1] / 1000.0,
        t[2] / 1000.0,
        t[3] / 1000.0,
        t[6] / 1e6,
        t[4] / 1000.0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`drain`] comes back only once the jobs given before it are done, and
    /// at once when there are none.
    #[test]
    fn a_drain_waits_for_what_was_given() {
        drain();
        {
            let mut line = line();
            line.given += 1;
            OUT.fetch_add(1, std::sync::atomic::Ordering::Release);
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let waiting = std::thread::spawn(move || {
            drain();
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(std::time::Duration::from_millis(50)).is_err());
        {
            let mut line = line();
            line.done += 1;
            OUT.fetch_sub(1, std::sync::atomic::Ordering::Release);
        }
        DONE.notify_all();
        rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        waiting.join().unwrap();
        drain();
    }
}
