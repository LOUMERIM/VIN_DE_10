//! Which processors our own threads run on, where a processor has two kinds
//! of cores. `cpu_sets` and `keep_on_fast_cores` are fxceless/victory-fork's
//! (`framelog.rs`, commit 0b0074e0, GPL-3.0-or-later, as this).

/// The system's processor sets of group 0: each one's id, its efficiency
/// class (higher is faster) and its core (which two of them may share).
fn cpu_sets() -> Vec<(u32, u8, u8)> {
    use windows_sys::Win32::System::SystemInformation::{GetSystemCpuSetInformation, SYSTEM_CPU_SET_INFORMATION};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut bytes = 0u32;
    // SAFETY: a size query, then the call into a buffer of that size.
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut bytes, GetCurrentProcess(), 0) };
    let mut buffer = vec![0u64; (bytes as usize).div_ceil(8).max(1)];
    // SAFETY: as above; the buffer holds `bytes` bytes, aligned for the records.
    let ok = unsafe { GetSystemCpuSetInformation(buffer.as_mut_ptr().cast(), bytes, &mut bytes, GetCurrentProcess(), 0) };
    let mut sets = Vec::new();
    let mut at = 0usize;
    while ok != 0 && at + size_of::<SYSTEM_CPU_SET_INFORMATION>() <= bytes as usize {
        // SAFETY: a record inside the buffer; each says its own size.
        let info = unsafe { &*(buffer.as_ptr().cast::<u8>().add(at).cast::<SYSTEM_CPU_SET_INFORMATION>()) };
        if info.Size == 0 {
            break;
        }
        // SAFETY: the record's type is CpuSet (the only one there is).
        let set = unsafe { &info.Anonymous.CpuSet };
        if set.Group == 0 {
            sets.push((set.Id, set.EfficiencyClass, set.CoreIndex));
        }
        at += info.Size as usize;
    }
    sets
}

/// The bytes of the last-level cache each processor set of group 0 shares,
/// by set id (none known: empty).
fn l3_of_sets() -> Vec<(u32, u32)> {
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, GetSystemCpuSetInformation, RelationCache, SYSTEM_CPU_SET_INFORMATION,
        SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // The largest cache of each logical processor of group 0, by its index.
    let mut by_processor = [0u32; 64];
    let mut bytes = 0u32;
    // SAFETY: a size query, then the call into a buffer of that size.
    unsafe { GetLogicalProcessorInformationEx(RelationCache, std::ptr::null_mut(), &mut bytes) };
    let mut buffer = vec![0u64; (bytes as usize).div_ceil(8).max(1)];
    // SAFETY: as above; the buffer holds `bytes` bytes, aligned for the records.
    let ok = unsafe { GetLogicalProcessorInformationEx(RelationCache, buffer.as_mut_ptr().cast(), &mut bytes) };
    let mut at = 0usize;
    while ok != 0 && at + size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>() <= bytes as usize {
        // SAFETY: a record inside the buffer; each says its own size.
        let info = unsafe { &*(buffer.as_ptr().cast::<u8>().add(at).cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>()) };
        if info.Size == 0 {
            break;
        }
        if info.Relationship == RelationCache {
            // SAFETY: a cache record (asked for), with at least its first group mask.
            let cache = unsafe { &info.Anonymous.Cache };
            let mask = unsafe { cache.Anonymous.GroupMask };
            if mask.Group == 0 {
                for (p, size) in by_processor.iter_mut().enumerate() {
                    if mask.Mask >> p & 1 != 0 {
                        *size = (*size).max(cache.CacheSize);
                    }
                }
            }
        }
        at += info.Size as usize;
    }
    // Processor indices to set ids.
    let mut bytes = 0u32;
    // SAFETY: as for `cpu_sets`.
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut bytes, GetCurrentProcess(), 0) };
    let mut buffer = vec![0u64; (bytes as usize).div_ceil(8).max(1)];
    // SAFETY: as above.
    let ok = unsafe { GetSystemCpuSetInformation(buffer.as_mut_ptr().cast(), bytes, &mut bytes, GetCurrentProcess(), 0) };
    let mut sizes = Vec::new();
    let mut at = 0usize;
    while ok != 0 && at + size_of::<SYSTEM_CPU_SET_INFORMATION>() <= bytes as usize {
        // SAFETY: a record inside the buffer; each says its own size.
        let info = unsafe { &*(buffer.as_ptr().cast::<u8>().add(at).cast::<SYSTEM_CPU_SET_INFORMATION>()) };
        if info.Size == 0 {
            break;
        }
        // SAFETY: the record's type is CpuSet (the only one there is).
        let set = unsafe { &info.Anonymous.CpuSet };
        if set.Group == 0 && let Some(&size) = by_processor.get(set.LogicalProcessorIndex as usize) {
            sizes.push((set.Id, size));
        }
        at += info.Size as usize;
    }
    sizes
}

/// Whether the cores of the largest last-level cache count as the fast
/// ones where all cores are of one class (`VICTORY_CACHE_CORES=0`: not).
/// On a processor with two core complexes of which one has the stacked cache
/// (Ryzen 7900X3D, 7950X3D, 9900X3D, 9950X3D) every core reports the same
/// efficiency class, so nothing was asked for: our threads ran on either
/// complex. Their work (compares, hashes, copies of tens of megabytes a
/// frame) is the kind the larger cache serves. Nothing changes on a processor
/// whose caches are all alike, or with two kinds of cores.
fn cache_cores() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_CACHE_CORES") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CACHE_CORES").is_none_or(|v| v != "0"))
}

/// The sets of the fastest class, if there are slower ones too.
fn fast_by_class(sets: &[(u32, u8, u8)]) -> Vec<u32> {
    let best = sets.iter().map(|c| c.1).max().unwrap_or(0);
    let fast: Vec<u32> = sets.iter().filter(|c| c.1 == best).map(|c| c.0).collect();
    if fast.len() == sets.len() { Vec::new() } else { fast }
}

/// The sets on the largest last-level cache (`l3`: bytes by set id), if
/// another one is smaller and the largest serves at least eight sets.
fn fast_by_cache(sets: &[(u32, u8, u8)], l3: &[(u32, u32)]) -> Vec<u32> {
    let size = |id: u32| l3.iter().find(|s| s.0 == id).map_or(0, |s| s.1);
    let sizes: Vec<u32> = sets.iter().map(|s| size(s.0)).collect();
    let (Some(&most), Some(&least)) = (sizes.iter().max(), sizes.iter().min()) else {
        return Vec::new();
    };
    if least == 0 || least == most {
        return Vec::new();
    }
    let fast: Vec<u32> = sets.iter().filter(|s| size(s.0) == most).map(|s| s.0).collect();
    if fast.len() < 8 { Vec::new() } else { fast }
}

/// The fast sets: those of the fastest class if there are slower ones, else
/// those of the largest cache ([`cache_cores`]). `now`: as things are at this
/// moment (else whether there could be any, for threads to ask at all).
fn fast_sets(sets: &[(u32, u8, u8)], now: bool) -> Vec<u32> {
    let by_class = fast_by_class(sets);
    if !by_class.is_empty() || (now && !cache_cores()) {
        return by_class;
    }
    static L3: std::sync::OnceLock<Vec<(u32, u32)>> = std::sync::OnceLock::new();
    fast_by_cache(sets, L3.get_or_init(l3_of_sets))
}

fn fast_of(sets: &[(u32, u8, u8)]) -> Vec<u32> {
    fast_sets(sets, true)
}

/// The sets of one fast core of the last, and all the others, for
/// [`lane_core`]; `None` with fewer than six fast cores.
fn one_core(sets: &[(u32, u8, u8)]) -> Option<(Vec<u32>, Vec<u32>)> {
    let best = sets.iter().map(|c| c.1).max()?;
    let mut cores: Vec<u8> = sets.iter().filter(|c| c.1 == best).map(|c| c.2).collect();
    cores.sort_unstable();
    cores.dedup();
    let core = *cores.last().filter(|_| cores.len() >= 6)?;
    let of = |own: bool| sets.iter().filter(|c| (c.2 == core) == own).map(|c| c.0).collect();
    Some((of(true), of(false)))
}

/// Whether the submitting thread has a fast core to itself, as far as this
/// process goes (`VICTORY_LANE_CORE=1`): nothing else of it runs on the
/// core's two threads. It was the one a frame waited for (94 % of it in a
/// street), and shared its core's units with whatever ran beside it.
/// On a processor whose cores are all alike too (it did nothing there: no
/// thread asked, so nothing was settled).
fn lane_core() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_LANE_CORE") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_LANE_CORE").is_some_and(|v| v == "1"))
}

/// Threads that asked: a handle of each, and whether it is the submitting one.
static ASKED: std::sync::Mutex<Vec<(usize, bool)>> = std::sync::Mutex::new(Vec::new());

/// What the threads of the process, and those that asked, are told now
/// ([`lane_core`], which may have changed).
pub(crate) fn settle() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessDefaultCpuSets, SetThreadSelectedCpuSets};
    if stage() == 0 {
        return;
    }
    let sets = cpu_sets();
    let fast = fast_of(&sets);
    let one = one_core(&sets).filter(|_| lane_core());
    let others: &[u32] = one.as_ref().map_or(&[], |o| &o.1);
    let null = std::ptr::null::<u32>();
    // SAFETY: our own process and the system's own set ids (none: all).
    unsafe {
        let at = if others.is_empty() { null } else { others.as_ptr() };
        SetProcessDefaultCpuSets(GetCurrentProcess(), at, others.len() as u32);
    }
    let helpers: Vec<u32> = match &one {
        Some((own, _)) => fast.iter().copied().filter(|id| !own.contains(id)).collect(),
        None => fast.clone(),
    };
    for &(thread, lane) in ASKED.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        let sets = match &one {
            Some((own, _)) if lane => own,
            _ => &helpers,
        };
        // SAFETY: a handle kept open, and the system's own set ids.
        unsafe { SetThreadSelectedCpuSets(thread as _, sets.as_ptr(), sets.len() as u32) };
    }
    tracing::info!(on = one.is_some(), core = ?one.as_ref().map(|o| &o.0), "the submitting thread has a core of its own (VICTORY_LANE_CORE)");
    tracing::info!(
        fast = fast.len(),
        of = sets.len(),
        by_cache = fast_by_class(&sets).is_empty() && !fast.is_empty(),
        threads = ASKED.lock().unwrap_or_else(|e| e.into_inner()).len(),
        "our threads' processors (VICTORY_CACHE_CORES)"
    );
}

/// `VICTORY_FAST_CORES`: 0: no thread asks; 1: the threads a frame waits for
/// one by one; 2 (the default): the threads they share their work with too;
/// 3: those that work beside the rest as well (lists translated, descriptors
/// made): more threads by then than the fast cores run at a time, while the
/// slow ones stood idle.
fn stage() -> u32 {
    static STAGE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *STAGE.get_or_init(|| std::env::var("VICTORY_FAST_CORES").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(2))
}

/// Asks the system to run the calling thread, which a frame waits for, on
/// the fast cores only, where the processor has two kinds. That fork's submit
/// thread was found on a slow one in 1,529 looks of 24,021. (A selection of
/// processors is a preference the scheduler keeps unless nothing of it is
/// free.) The title's threads are not asked for.
pub(crate) fn keep_on_fast_cores(what: &str) {
    ask(what, 1);
}

/// [`keep_on_fast_cores`] for one of the threads a submission's preparing or
/// a landing shares its work with.
pub(crate) fn keep_helper_on_fast_cores(what: &str) {
    ask(what, 2);
}

/// [`keep_on_fast_cores`] for one of many threads whose work is ahead of what
/// a frame waits for.
pub(crate) fn keep_many_on_fast_cores(what: &str) {
    ask(what, 3);
}

/// `VICTORY_HELPERS_ABOVE`: which of the threads named to this module run
/// above the normal priority, as the submitting thread does: 0 (the default)
/// none more; 1: those a frame waits for one by one and those they share
/// their work with (landing, the heaps' records, refreshes); 2: also those
/// that share the rest of a landing's and the records' work. Never those that
/// translate the title's lists.
///
/// On a processor whose every thread is busy (6 cores: ~9 of 12 logical ones
/// at work in the world, half of it lists translated) a helper woken at the
/// normal priority stands until some other thread's turn ends: on the RX 580
/// PC a job given by the submitting thread began up to 12 ms late, the
/// landing's and the records' up to 17 (timeline of 2026-12-20: 12 ms of a
/// frame's chain were threads woken and not running yet). Their jobs are
/// short; what they push aside is work ahead of the frame.
/// (A/B-able with `VICTORY_AB=<s>,VICTORY_HELPERS_ABOVE`: 1 against 0;
/// `VICTORY_HELPERS_ABOVE_2`: 2 against 1.)
fn helpers_above() -> u32 {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_HELPERS_ABOVE") {
        return u32::from(on);
    }
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_HELPERS_ABOVE_2") {
        return 1 + u32::from(on);
    }
    static ABOVE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ABOVE.get_or_init(|| {
        let above = std::env::var("VICTORY_HELPERS_ABOVE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if above > 0 {
            tracing::info!(above, "threads a frame waits for run above the normal priority (VICTORY_HELPERS_ABOVE)");
        }
        above
    })
}

/// `VICTORY_LANE_PRIORITY` (1 or unset: as it was): the priority of the
/// submitting thread and of those its refreshes are shared with, 2 (the
/// highest a thread usually has) or 15 (before all others of the process).
/// The title's twelve threads for jobs run at 2 and take a processor from ours,
/// at 1, whenever they wake; the frame waits for ours.
/// (A/B-able: `VICTORY_LANE_PRIORITY_AB`, 15 or the number set, against 1.)
fn lane_priority() -> i32 {
    static ASKED: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    let asked = *ASKED.get_or_init(|| std::env::var("VICTORY_LANE_PRIORITY").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(1));
    #[cfg(feature = "diagnostics")]
    match crate::ab::pick("VICTORY_LANE_PRIORITY_AB") {
        Some(true) => return if asked > 1 { asked } else { 15 },
        Some(false) => return 1,
        None => {}
    }
    asked
}

/// The priority of the thread `what` of kind `from` ([`ask`]).
fn priority_of(what: &str, from: u32) -> i32 {
    use windows_sys::Win32::System::Threading::{THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL};
    let lane = lane_priority();
    if lane > 1 && matches!(what, "victory-submit" | "victory-wide") {
        return lane;
    }
    if what == "victory-submit" || raises(helpers_above(), what, from) { THREAD_PRIORITY_ABOVE_NORMAL } else { THREAD_PRIORITY_NORMAL }
}

/// Whether [`helpers_above`] `above` raises the thread `what` of kind `from`
/// ([`ask`]).
fn raises(above: u32, what: &str, from: u32) -> bool {
    what != "victory-list" && above > 0 && from <= above + 1
}

/// Diagnostics: the threads [`helpers_above`] may raise (a handle, name, kind),
/// for its phases of `VICTORY_AB`.
#[cfg(feature = "diagnostics")]
static HELPERS: std::sync::Mutex<Vec<(usize, String, u32)>> = std::sync::Mutex::new(Vec::new());

/// Diagnostics: [`helpers_above`] changed (`VICTORY_AB`).
#[cfg(feature = "diagnostics")]
pub(crate) fn settle_helpers() {
    use windows_sys::Win32::System::Threading::SetThreadPriority;
    for (thread, what, from) in HELPERS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        // SAFETY: a handle kept open.
        unsafe { SetThreadPriority(*thread as _, priority_of(what, *from)) };
    }
}

/// The priority of the title's threads that record its lists, if they are to
/// have another than the title gave them (`VICTORY_RECORDERS_PRIORITY`: 1
/// above normal, 2 highest; unset or 0: as they are).
///
/// The title's main thread (above normal) waits for five threads (normal) that
/// record, its jobs' twelve run at the highest priority, and ours that
/// translate the lists at the normal one: with every processor thread taken, a
/// recorder that was woken, or whose turn ended with the main thread waiting
/// for it, stood for milliseconds (some 5 ms of a frame's chain in the timeline
/// of 2026-12-22).
fn recorders_priority() -> i32 {
    #[cfg(feature = "diagnostics")]
    if crate::ab::pick("VICTORY_RECORDERS_PRIORITY") == Some(false) {
        return 0;
    }
    static PRIORITY: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *PRIORITY.get_or_init(|| {
        std::env::var("VICTORY_RECORDERS_PRIORITY").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0).clamp(0, 2)
    })
}

/// Diagnostics: the threads that record (a handle, the title's priority), for
/// the phases of `VICTORY_AB`.
#[cfg(feature = "diagnostics")]
static RECORDERS: std::sync::Mutex<Vec<(usize, i32)>> = std::sync::Mutex::new(Vec::new());

/// Called by a thread of the title that resets a list to record it.
pub(crate) fn records() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority, SetThreadPriority};
    thread_local! {
        static KNOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if KNOWN.replace(true) {
        return;
    }
    // SAFETY: this thread's own priority.
    let was = unsafe { GetThreadPriority(GetCurrentThread()) };
    let priority = recorders_priority();
    if was < priority {
        // SAFETY: as above.
        unsafe { SetThreadPriority(GetCurrentThread(), priority) };
    }
    #[cfg(feature = "diagnostics")]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThreadId, OpenThread, THREAD_SET_LIMITED_INFORMATION};
        // SAFETY: as above.
        let id = unsafe { GetCurrentThreadId() };
        tracing::info!(id, was, priority, "a thread of the title's records lists");
        if crate::ab::bit("VICTORY_RECORDERS_PRIORITY").is_some() {
            // SAFETY: our own process's thread; the handle stays open.
            let thread = unsafe { OpenThread(THREAD_SET_LIMITED_INFORMATION, 0, id) };
            if !thread.is_null() {
                RECORDERS.lock().unwrap_or_else(|e| e.into_inner()).push((thread as usize, was));
            }
        }
    }
}

/// Diagnostics: [`recorders_priority`] changed (`VICTORY_AB`).
#[cfg(feature = "diagnostics")]
pub(crate) fn settle_recorders() {
    use windows_sys::Win32::System::Threading::SetThreadPriority;
    let priority = recorders_priority();
    for (thread, was) in RECORDERS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        // SAFETY: a handle kept open.
        unsafe { SetThreadPriority(*thread as _, priority.max(*was)) };
    }
}

fn ask(what: &str, from: u32) {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, GetCurrentThreadId, OpenThread, SetThreadPriority, THREAD_SET_LIMITED_INFORMATION,
    };
    if raises(helpers_above(), what, from) || lane_priority() > 1 && priority_of(what, from) > 1 {
        // SAFETY: this thread's own priority.
        unsafe { SetThreadPriority(GetCurrentThread(), priority_of(what, from)) };
    }
    #[cfg(feature = "diagnostics")]
    if ["VICTORY_HELPERS_ABOVE", "VICTORY_HELPERS_ABOVE_2", "VICTORY_LANE_PRIORITY_AB"].iter().any(|n| crate::ab::bit(n).is_some()) {
        // SAFETY: our own thread; the handle stays open.
        let thread = unsafe { OpenThread(THREAD_SET_LIMITED_INFORMATION, 0, GetCurrentThreadId()) };
        if !thread.is_null() {
            HELPERS.lock().unwrap_or_else(|e| e.into_inner()).push((thread as usize, what.to_owned(), from));
        }
    }
    if stage() < from {
        return;
    }
    static FAST: std::sync::OnceLock<(Vec<u32>, usize)> = std::sync::OnceLock::new();
    let (fast, of) = FAST.get_or_init(|| {
        let sets = cpu_sets();
        // (whether there can be fast sets at all: `VICTORY_CACHE_CORES` may
        // change while the title runs, and `settle` follows it)
        (fast_sets(&sets, false), sets.len())
    });
    // All alike (or nothing known): nothing to ask for, unless the submitting
    // thread is to have a core to itself ([`lane_core`]), fast or not.
    #[cfg(feature = "diagnostics")]
    let changes = crate::ab::bit("VICTORY_LANE_CORE").is_some();
    #[cfg(not(feature = "diagnostics"))]
    let changes = false;
    if fast.is_empty() && !changes && !lane_core() {
        return;
    }
    // SAFETY: our own thread; the handle stays open.
    let thread = unsafe { OpenThread(THREAD_SET_LIMITED_INFORMATION, 0, GetCurrentThreadId()) };
    if thread.is_null() {
        tracing::warn!(what, error = %std::io::Error::last_os_error(), "the thread could not be kept on the fast cores");
        return;
    }
    ASKED.lock().unwrap_or_else(|e| e.into_inner()).push((thread as usize, what == "victory-submit"));
    settle();
    if !fast.is_empty() {
        tracing::info!(what, fast = fast.len(), of, "the thread is kept on the fast cores (VICTORY_FAST_CORES=0: not)");
    }
}

thread_local! {
    /// The priority this thread had before [`raise_this_list`].
    static RAISED: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

/// `VICTORY_HEAP_LIST_ABOVE=1`: the thread that translates the list with the
/// frame's pass over the heap runs above the normal priority until that list
/// is closed ([`list_closed`]): the submitting thread stands at that list. Its
/// textures took 18 ms on the clock and 7 of the processor's (2026-12-22).
/// (A/B-able.)
pub(crate) fn raise_this_list() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL};
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_LIST_ABOVE").is_some_and(|v| v == "1"));
    #[cfg(feature = "diagnostics")]
    let on = crate::ab::pick("VICTORY_HEAP_LIST_ABOVE").unwrap_or(on);
    if !on || RAISED.get().is_some() {
        return;
    }
    // SAFETY: plain calls on this thread's own handle.
    unsafe {
        let had = GetThreadPriority(GetCurrentThread());
        if had < THREAD_PRIORITY_ABOVE_NORMAL {
            RAISED.set(Some(had));
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
    }
}

/// A list was closed on this thread: it runs as it did before
/// [`raise_this_list`].
pub(crate) fn list_closed() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
    if let Some(had) = RAISED.take() {
        // SAFETY: a plain call on this thread's own handle.
        unsafe { SetThreadPriority(GetCurrentThread(), had) };
    }
}

/// Whether the thread that has this runs before all others of the process,
/// and what priority it had.
#[derive(Default)]
pub(crate) struct First(Option<i32>);

impl First {
    /// Has the calling thread run before the others from now on, or as it
    /// did.
    pub(crate) fn settle(&mut self, first: bool) {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL};
        // SAFETY: plain calls on this thread's own handle.
        unsafe {
            match (first, self.0) {
                (true, None) => {
                    self.0 = Some(GetThreadPriority(GetCurrentThread()));
                    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
                }
                (false, Some(had)) => {
                    self.0 = None;
                    SetThreadPriority(GetCurrentThread(), had);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_cores_are_those_of_the_best_class_if_there_is_a_worse_one() {
        assert_eq!(fast_by_class(&[(256, 1, 0), (257, 1, 0), (258, 0, 2)]), [256, 257]);
        assert!(fast_by_class(&[(256, 0, 0), (257, 0, 1)]).is_empty());
        assert!(one_core(&[(256, 1, 0), (257, 1, 0), (258, 0, 2)]).is_none());
        let eight: Vec<(u32, u8, u8)> = (0..16).map(|n| (n, 1, n as u8 / 2 * 2)).chain((16..24).map(|n| (n, 0, n as u8))).collect();
        let (own, others) = one_core(&eight).unwrap();
        assert_eq!((own, others.len()), (vec![14, 15], 22));
        assert!(fast_by_class(&[]).is_empty());
        assert!(!cpu_sets().is_empty());
        std::thread::spawn(|| keep_on_fast_cores("test")).join().unwrap();
    }

    #[test]
    fn helpers_are_raised_by_kind_and_lists_never() {
        assert!(!raises(0, "victory-relay", 1));
        assert!(raises(1, "victory-relay", 1) && raises(1, "victory-wide", 2));
        assert!(!raises(1, "victory-records", 3) && raises(2, "victory-records", 3));
        assert!(!raises(2, "victory-list", 3));
    }

    const MB: u32 = 1 << 20;

    /// `n` sets of one class, two to a core, from id 256.
    fn alike(n: u32) -> Vec<(u32, u8, u8)> {
        (0..n).map(|i| (256 + i, 0, (i / 2) as u8)).collect()
    }

    #[test]
    fn the_largest_cache_is_fast_only_where_the_caches_differ() {
        // Two complexes, one with the stacked cache (9950X3D: 16 sets each).
        let sets = alike(32);
        let l3: Vec<(u32, u32)> = (0..32).map(|i| (256 + i, if i < 16 { 96 * MB } else { 32 * MB })).collect();
        assert_eq!(fast_by_cache(&sets, &l3), (256..272).collect::<Vec<_>>());
        // The stacked cache on the second complex: that one.
        let flipped: Vec<(u32, u32)> = (0..32).map(|i| (256 + i, if i < 16 { 32 * MB } else { 96 * MB })).collect();
        assert_eq!(fast_by_cache(&sets, &flipped), (272..288).collect::<Vec<_>>());
        // Two complexes alike (9950X): nothing.
        let even: Vec<(u32, u32)> = (0..32).map(|i| (256 + i, 32 * MB)).collect();
        assert!(fast_by_cache(&sets, &even).is_empty());
        // One complex (7800X3D, 9800X3D): nothing.
        let one: Vec<(u32, u32)> = (0..16).map(|i| (256 + i, 96 * MB)).collect();
        assert!(fast_by_cache(&alike(16), &one).is_empty());
        // Caches not known: nothing.
        assert!(fast_by_cache(&sets, &[]).is_empty());
        assert!(fast_by_cache(&sets, &l3[..16]).is_empty());
        // A larger cache of under eight sets: nothing.
        let few: Vec<(u32, u32)> = (0..32).map(|i| (256 + i, if i < 4 { 64 * MB } else { 32 * MB })).collect();
        assert!(fast_by_cache(&sets, &few).is_empty());
    }

    #[test]
    fn two_kinds_of_cores_still_go_by_their_class() {
        // Eight fast cores (two sets each) and eight slow ones, the caches
        // told to differ too: the class decides, whatever the caches say.
        let sets: Vec<(u32, u8, u8)> =
            (0..16).map(|n| (n, 1, n as u8 / 2 * 2)).chain((16..24).map(|n| (n, 0, n as u8))).collect();
        assert_eq!(fast_sets(&sets, true), (0..16).collect::<Vec<_>>());
        assert_eq!(fast_sets(&sets, false), (0..16).collect::<Vec<_>>());
    }
}
