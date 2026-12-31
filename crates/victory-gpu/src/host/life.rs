//! Watches the memory our lists are recorded into (`VICTORY_LIFE=1`, a
//! diagnostic; off by default and then a plain call).
//!
//! An allocator may be reset only once the card has run every list recorded
//! into it, and a list may be sent only while its allocator still holds what
//! was recorded. D3D12 looks at neither before it is too late: a list sent
//! after its allocator's reset has the device removed with
//! `DXGI_ERROR_INVALID_CALL` and no word on which list it was (`old6-k`,
//! 2026-12-25), and an allocator reset under a list the card still runs gives
//! it other commands to read, which hangs it. Who let go too early is some
//! other code on another thread, some time before.
//!
//! So the runtime's resets, sends and signals come through here: each send
//! has a number on its queue, a signal covers the sends that had come back
//! before it, and what breaks one of the two rules is told with the places in
//! our code that opened, sent and reset. `VICTORY_LIFE=2` also waits, up to
//! two seconds, before a reset that comes too early.

use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{Interface, Result};
use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;

/// How the watch is set.
fn mode() -> u32 {
    static MODE: OnceLock<u32> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = std::env::var("VICTORY_LIFE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if mode > 0 {
            tracing::info!("the memory lists are recorded into is watched (VICTORY_LIFE={mode})");
        }
        mode
    })
}

const DEEP: usize = 14;
type Place = [usize; DEEP];

fn place() -> Place {
    let mut frames = [std::ptr::null_mut::<c_void>(); DEEP];
    // SAFETY: an array of as many places as are asked for.
    unsafe { RtlCaptureStackBackTrace(2, DEEP as u32, frames.as_mut_ptr(), std::ptr::null_mut()) };
    frames.map(|f| f as usize)
}

/// A send: its queue and its number there.
type Sent = (usize, u64);

#[derive(Default)]
struct Queue {
    sends: u64,
    /// Sends given to the queue whose call has not come back.
    giving: Vec<u64>,
    /// Signals not seen reached: the last send each covers.
    signals: VecDeque<(u64, ID3D12Fence, u64)>,
    /// Every send up to this one has run.
    done: u64,
}

// SAFETY: D3D12 fences are free-threaded.
unsafe impl Send for Queue {}

impl Queue {
    fn ran(&mut self, send: u64) -> bool {
        while let Some((upto, fence, value)) = self.signals.front() {
            // SAFETY: a plain query of a fence held here.
            if unsafe { fence.GetCompletedValue() } < *value {
                break;
            }
            self.done = self.done.max(*upto);
            self.signals.pop_front();
        }
        send <= self.done
    }
}

#[derive(Default)]
struct Memory {
    resets: u64,
    /// Sends of what was recorded into it since its last reset.
    sent: Vec<Sent>,
    reset_at: Place,
    sent_at: Place,
}

struct List {
    memory: usize,
    /// The memory's resets when the list was opened on it.
    resets: u64,
    opened_at: Place,
    /// Not closed since, or its `Close` failed.
    open: bool,
}

#[derive(Default)]
struct State {
    queues: HashMap<usize, Queue>,
    memories: HashMap<usize, Memory>,
    lists: HashMap<usize, List>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// Rules broken so far: a list sent after its memory's reset, memory reset
/// under a list the card has not run, a list named twice by one send (its
/// prelude of ours is then recorded over while the first still goes out), a
/// list sent that is open.
static BROKEN: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
/// Resets and sent lists looked at; lists sent that are not known here.
static LOOKED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn state() -> MutexGuard<'static, Option<State>> {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    state.get_or_insert_default();
    state
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(state().get_or_insert_default())
}

/// `list` was opened on `allocator` (made, or reset on it).
pub(super) fn opened(list: &ID3D12GraphicsCommandList, allocator: &ID3D12CommandAllocator) {
    if mode() == 0 {
        return;
    }
    let (at, memory) = (place(), allocator.as_raw() as usize);
    with(|s| {
        let resets = s.memories.entry(memory).or_default().resets;
        s.lists.insert(list.as_raw() as usize, List { memory, resets, opened_at: at, open: true });
    });
}

/// `ID3D12GraphicsCommandList::Reset` with no pipeline.
///
/// # Safety
/// The call's: a closed list, an allocator no other list has open.
pub(super) unsafe fn open(list: &ID3D12GraphicsCommandList, allocator: &ID3D12CommandAllocator) -> Result<()> {
    // SAFETY: the caller's.
    unsafe { list.Reset(allocator, None) }?;
    opened(list, allocator);
    Ok(())
}

/// `ID3D12GraphicsCommandList::Close`.
///
/// # Safety
/// The call's: an open list, nobody recording into it.
pub(super) unsafe fn close(list: &ID3D12GraphicsCommandList) -> Result<()> {
    // SAFETY: the caller's.
    unsafe { list.Close() }?;
    if mode() > 0 {
        with(|s| {
            if let Some(l) = s.lists.get_mut(&(list.as_raw() as usize)) {
                l.open = false;
            }
        });
    }
    Ok(())
}

/// The sends of `memory` the card has not run.
fn unfinished(memory: usize) -> Vec<Sent> {
    with(|s| {
        let State { queues, memories, .. } = s;
        let Some(m) = memories.get_mut(&memory) else {
            return Vec::new();
        };
        m.sent.retain(|(queue, send)| queues.get_mut(queue).is_some_and(|q| !q.ran(*send)));
        m.sent.clone()
    })
}

/// `ID3D12CommandAllocator::Reset`.
///
/// # Safety
/// The call's: every list recorded into it has run.
pub(super) unsafe fn reset(allocator: &ID3D12CommandAllocator) -> Result<()> {
    if mode() > 0 {
        LOOKED[0].fetch_add(1, Relaxed);
        let memory = allocator.as_raw() as usize;
        let left = unfinished(memory);
        if !left.is_empty() {
            let waited = std::time::Instant::now();
            while mode() > 1 && !unfinished(memory).is_empty() && waited.elapsed().as_secs() < 2 {
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
            let sent_at = with(|s| s.memories.get(&memory).map(|m| m.sent_at)).unwrap_or_default();
            told(1, || {
                format!(
                    "the memory of {} sends the card has not run is reset (waited {} ms); sent at {}",
                    left.len(),
                    waited.elapsed().as_millis(),
                    names(&sent_at)
                )
            });
        }
        let at = place();
        with(|s| {
            let m = s.memories.entry(memory).or_default();
            m.resets += 1;
            m.sent.clear();
            m.reset_at = at;
        });
    }
    // SAFETY: the caller's.
    unsafe { allocator.Reset() }
}

/// `ID3D12CommandQueue::ExecuteCommandLists`.
///
/// # Safety
/// The call's: closed lists, kept until they have run.
pub(super) unsafe fn execute(queue: &ID3D12CommandQueue, lists: &[Option<ID3D12CommandList>]) {
    if mode() == 0 {
        // SAFETY: the caller's.
        return unsafe { queue.ExecuteCommandLists(lists) };
    }
    let (at, on) = (place(), queue.as_raw() as usize);
    let (mut stale, mut still_open) = (Vec::new(), Vec::new());
    let mut named: Vec<usize> = lists.iter().flatten().map(|l| l.as_raw() as usize).collect();
    named.sort_unstable();
    if let Some(twice) = named.windows(2).find(|w| w[0] == w[1]) {
        let opened_at = with(|s| s.lists.get(&twice[0]).map(|l| l.opened_at)).unwrap_or_default();
        told(2, || format!("a list is named twice by one send of {}; opened at {}", lists.len(), names(&opened_at)));
    }
    let send = with(|s| {
        let q = s.queues.entry(on).or_default();
        q.sends += 1;
        let send = q.sends;
        q.giving.push(send);
        for (i, list) in lists.iter().enumerate() {
            let Some(list) = list else { continue };
            LOOKED[1].fetch_add(1, Relaxed);
            let Some(l) = s.lists.get(&(list.as_raw() as usize)) else {
                LOOKED[2].fetch_add(1, Relaxed);
                continue;
            };
            let m = s.memories.entry(l.memory).or_default();
            if m.resets != l.resets {
                stale.push((i, l.opened_at, m.reset_at));
            }
            if l.open {
                still_open.push((i, l.opened_at));
            }
            if !m.sent.contains(&(on, send)) {
                m.sent.push((on, send));
            }
            m.sent_at = at;
        }
        send
    });
    for (i, opened_at) in still_open {
        told(3, || format!("list {i} of {} is sent open; opened at {}", lists.len(), names(&opened_at)));
    }
    for (i, opened_at, reset_at) in stale {
        told(0, || {
            format!(
                "list {i} of {} is sent after its memory was reset; opened at {}; its memory was reset at {}",
                lists.len(),
                names(&opened_at),
                names(&reset_at)
            )
        });
    }
    // SAFETY: the caller's.
    unsafe { queue.ExecuteCommandLists(lists) };
    with(|s| {
        if let Some(q) = s.queues.get_mut(&on) {
            q.giving.retain(|&n| n != send);
        }
    });
}

/// `ID3D12CommandQueue::Signal`.
///
/// # Safety
/// The call's.
pub(super) unsafe fn signal(queue: &ID3D12CommandQueue, fence: &ID3D12Fence, value: u64) -> Result<()> {
    if mode() > 0 {
        with(|s| {
            let q = s.queues.entry(queue.as_raw() as usize).or_default();
            // (Those still being given may come behind the signal.)
            let upto = q.giving.iter().min().map_or(q.sends, |first| first - 1);
            q.signals.push_back((upto, fence.clone(), value));
        });
    }
    // SAFETY: the caller's.
    unsafe { queue.Signal(fence, value) }
}

/// Tells a broken rule: the first times, then each time their number doubles.
fn told(rule: usize, what: impl FnOnce() -> String) {
    let n = BROKEN[rule].fetch_add(1, Relaxed) + 1;
    if n <= 6 || n.is_power_of_two() {
        let here = std::backtrace::Backtrace::force_capture().to_string();
        // (Our own lines of it alone.)
        #[cfg(feature = "diagnostics")]
        let here = super::layer::ours(&here);
        tracing::error!("LIFE {rule}, {n} times: {}; now at {here}", what());
    }
}

/// The places as symbols, or as they are where the system knows none.
fn names(places: &Place) -> String {
    use windows_sys::Win32::System::Diagnostics::Debug::{SYMBOL_INFO, SymFromAddr};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // (Has the standard library load the process's symbols.)
    let _ = std::backtrace::Backtrace::force_capture().to_string();
    let mut out = Vec::new();
    for &at in places.iter().filter(|&&at| at != 0) {
        const NAME: usize = 256;
        let mut memory = [0u64; (size_of::<SYMBOL_INFO>() + NAME).div_ceil(8)];
        let info = memory.as_mut_ptr().cast::<SYMBOL_INFO>();
        let mut off = 0;
        // SAFETY: a description with room for a name of `NAME` bytes behind it.
        let name = unsafe {
            (*info).SizeOfStruct = size_of::<SYMBOL_INFO>() as u32;
            (*info).MaxNameLen = NAME as u32 - 1;
            if SymFromAddr(GetCurrentProcess(), at as u64, &mut off, info) == 0 {
                out.push(format!("{at:#x}"));
                continue;
            }
            std::ffi::CStr::from_ptr((*info).Name.as_ptr().cast()).to_string_lossy().into_owned()
        };
        if name.contains("victory") && !name.contains("host::life::") {
            out.push(format!("{name}+{off:#x}"));
        }
        if out.len() == 6 {
            break;
        }
    }
    out.join(" < ")
}

/// What was looked at since the last frame line; nothing without the watch.
pub(super) fn log() {
    if mode() == 0 {
        return;
    }
    let [resets, lists, unknown] = [0, 1, 2].map(|i| LOOKED[i].swap(0, Relaxed));
    let kept = with(|s| (s.memories.len(), s.lists.len(), s.queues.values().map(|q| q.signals.len()).sum::<usize>()));
    tracing::info!(
        "lists' memory watched (VICTORY_LIFE): {resets} resets and {lists} lists sent looked at, {unknown} not known; so far {} \
         sent after a reset, {} resets too early, {} named twice, {} open; {} memories, {} lists, {} signals kept",
        BROKEN[0].load(Relaxed),
        BROKEN[1].load(Relaxed),
        BROKEN[2].load(Relaxed),
        BROKEN[3].load(Relaxed),
        kept.0,
        kept.1,
        kept.2,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both rules, broken on purpose, are seen; kept, nothing is said.
    /// (Asked for by the environment: `VICTORY_LIFE=1`.)
    #[test]
    fn what_goes_too_early_is_seen() {
        let Some(host) = super::super::host() else {
            return;
        };
        if mode() != 1 {
            return;
        }
        let broken = || [0, 1, 2, 3].map(|i| BROKEN[i].load(Relaxed));
        // SAFETY: plain objects of ours; the queue waits for a fence this
        // test signals, so nothing sent runs before, and the list that is
        // sent too late is only looked at.
        unsafe {
            let d = &host.device;
            let queue: ID3D12CommandQueue = d
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .unwrap();
            let gate: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let fence: ID3D12Fence = d.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let memory: ID3D12CommandAllocator = d.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let list: ID3D12GraphicsCommandList = d.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &memory, None).unwrap();
            opened(&list, &memory);
            close(&list).unwrap();
            let one = [Some(list.cast::<ID3D12CommandList>().unwrap())];
            assert_eq!(one[0].as_ref().unwrap().as_raw(), list.as_raw(), "a list is known by its address");
            let before = broken();
            queue.Wait(&gate, 1).unwrap();
            execute(&queue, &one);
            signal(&queue, &fence, 1).unwrap();
            assert_eq!(unfinished(memory.as_raw() as usize).len(), 1);
            gate.Signal(1).unwrap();
            fence.SetEventOnCompletion(1, Default::default()).unwrap();
            assert!(unfinished(memory.as_raw() as usize).is_empty());
            reset(&memory).unwrap();
            assert_eq!(broken(), before, "it had run");
            // The list still names what the reset took: seen, not sent.
            let stale = with(|s| s.lists[&(list.as_raw() as usize)].resets != s.memories[&(memory.as_raw() as usize)].resets);
            assert!(stale);
            open(&list, &memory).unwrap();
            assert!(with(|s| s.lists[&(list.as_raw() as usize)].open));
            close(&list).unwrap();
            queue.Wait(&gate, 2).unwrap();
            execute(&queue, &one);
            // No signal behind it yet: not known to have run.
            assert_eq!(unfinished(memory.as_raw() as usize).len(), 1);
            signal(&queue, &fence, 2).unwrap();
            gate.Signal(2).unwrap();
            fence.SetEventOnCompletion(2, Default::default()).unwrap();
            assert!(unfinished(memory.as_raw() as usize).is_empty());
            assert_eq!(broken(), before);
        }
    }
}
