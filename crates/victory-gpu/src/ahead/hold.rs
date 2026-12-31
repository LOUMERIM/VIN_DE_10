//! What the card is still to write in title memory is kept from the title
//! while it was told early that the card is done ([`super::tell`]).
//!
//! The title reads some of it on the CPU: once a frame a few buffers, taken in
//! turns, 13 to 37 ms after it was told (a run of 2026-12-22). The bytes came
//! at some moment of that very time, so it read a count of one frame with the
//! entries of another now and then, and ended in memory that is not there
//! (run ab-ta-k, after half a minute); and what it cleared after reading was
//! put back.
//!
//! So the pages the card's bytes were ever put in, among those the
//! submissions told early may write, cannot be touched from that moment on.
//! A thread of the title that touches one stands until they have landed: it
//! finds what it would have found without this module. Two pages a frame are
//! enough, and nobody else waits. Our own threads (the one that lands reads
//! and writes there) open a page as they touch it.
//!
//! Only with `VICTORY_TELL_HOLD=1` (off by default): what ended the title was
//! the card's bytes going over what it had written since, which
//! [`super::newer`] keeps them from. Without this the title reads what the
//! card wrote for the frame before in some places, and stands 10 to 13 ms a
//! frame less.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, RtlLookupFunctionEntry, RtlVirtualUnwind, UNW_FLAG_NHANDLER};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, VirtualProtect, VirtualQuery,
};

const PAGE: usize = 4096;
/// A range the submissions may write of at most this many bytes is closed
/// whole if the card's bytes were ever put anywhere in it: a list that grows
/// into its next page.
const WHOLE: usize = 256 << 10;
/// Larger ranges are the memory the title gives out anew every frame,
/// declared whole: they stay open ([`super::newer`] is for those).
const LARGEST: usize = 16 << 20;
/// No thread of the title stands longer than this.
const LONGEST: Duration = Duration::from_secs(2);

/// A page closed this often in a row with no thread of the title at it is
/// left open from then on. Of 84 stretches a frame one or two were read
/// before the bytes were there, and closed pages make what is asked of the
/// kernel about their neighbours slow: `GetWriteWatch` took 97 ms a frame
/// instead of 7 (run tl23-k).
const TIRED: u8 = 64;

/// Pages the card's bytes were ever put in, and how often in a row they were
/// closed for nothing.
static PUT: RwLock<BTreeMap<usize, u8>> = RwLock::new(BTreeMap::new());

/// A run of pages closed: `[from, to)`, the protection it had, the submission
/// whose landing ends it, whether one of ours opened it already, and whether
/// the title was at it.
struct Run {
    from: usize,
    to: usize,
    was: u32,
    flight: u64,
    open: bool,
    used: bool,
}

static CLOSED: Mutex<Vec<Run>> = Mutex::new(Vec::new());
static CLOSED_N: AtomicUsize = AtomicUsize::new(0);
/// Told when runs end.
static ENDED: Condvar = Condvar::new();
/// Anything was ever closed.
static EVER: AtomicBool = AtomicBool::new(false);

/// Since the last frame line: runs closed; of those, opened by ours before
/// the end; times the title stood; microseconds of it; stood too long.
static STATS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// Who touched closed pages since the last frame line: code address and
/// whether to write; how often, microseconds since they were closed at the
/// least and the most.
#[cfg(feature = "diagnostics")]
static WHO: Mutex<std::collections::BTreeMap<(usize, bool), (u64, u64, u64)>> = Mutex::new(std::collections::BTreeMap::new());
#[cfg(feature = "diagnostics")]
static CLOSED_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Diagnostics: what the title touches of pages closed, and what the landing
/// then makes of them (`VICTORY_HOLD_SAY=<lines>`, 0; with
/// `VICTORY_TELL_HOLD=1`). With `VICTORY_HOLD_LOOK=1` it does not stand: the
/// page is opened, and what goes wrong for want of standing still does.
#[cfg(feature = "diagnostics")]
mod say {
    use super::*;

    /// What the submissions told early last may write.
    static RANGES: Mutex<Vec<(usize, usize, u64)>> = Mutex::new(Vec::new());
    static TOUCHES: Mutex<Vec<Touch>> = Mutex::new(Vec::new());

    /// A page as the title found it.
    pub(super) struct Touch {
        at: usize,
        write: bool,
        code: usize,
        flight: u64,
        frame: u64,
        ms: f64,
        range: Option<(usize, usize, u64)>,
        page: Option<Box<[u32; PAGE / 4]>>,
    }

    fn lines() -> u64 {
        static LINES: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        *LINES.get_or_init(|| std::env::var("VICTORY_HOLD_SAY").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
    }

    pub(super) fn looks() -> bool {
        crate::asked!("VICTORY_HOLD_LOOK")
    }

    pub(super) fn ranges(ranges: &[(usize, usize, u64)]) {
        if lines() > 0 {
            *held(&RANGES) = ranges.to_vec();
        }
    }

    /// The page of title memory at `at`, through a view that is never closed.
    fn page(at: usize) -> Option<Box<[u32; PAGE / 4]>> {
        let _reading = crate::watch::title_memory_reading_now()?;
        let from = crate::inplace::beside(at & !(PAGE - 1), PAGE)?;
        let mut page = Box::new([0; PAGE / 4]);
        // SAFETY: committed title memory in our own view of its section,
        // which stays while the lock is held.
        page.iter_mut().enumerate().for_each(|(i, d)| *d = unsafe { (from as *const u32).add(i).read_volatile() });
        Some(page)
    }

    /// The title is at `at`, by the code at `code`.
    pub(super) fn note(at: usize, write: bool, code: usize, flight: u64) {
        if lines() == 0 {
            return;
        }
        let range = held(&RANGES).iter().filter(|r| (r.0..r.1).contains(&at)).map(|r| (r.0, r.1 - r.0, r.2)).min_by_key(|r| r.1);
        let ms = held(&CLOSED_AT).map_or(0.0, |since| since.elapsed().as_secs_f64() * 1e3);
        let touch = Touch { at, write, code, flight, frame: crate::queue::presented(), ms, range, page: page(at) };
        held(&TOUCHES).push(touch);
    }

    /// Submissions up to `flight` have landed.
    pub(super) fn landed(flight: u64) {
        static SAID: AtomicU64 = AtomicU64::new(0);
        if lines() == 0 {
            return;
        }
        let due: Vec<Touch> = held(&TOUCHES).extract_if(.., |t| t.flight <= flight).collect();
        for t in due {
            if SAID.fetch_add(1, Ordering::Relaxed) >= lines() {
                return;
            }
            let place = crate::titlewrite::place(t.code).map_or("?".into(), |(file, at)| format!("{file:.10}+{at:#x}"));
            let range = t.range.map_or("beside what the card writes".into(), |(from, len, n)| {
                format!("{:#x} in {from:#x}+{len:#x} of {n}", t.at - from)
            });
            let own = t.at % PAGE / 4;
            let changed: Option<Vec<String>> = t.page.as_ref().zip(page(t.at)).map(|(was, is)| {
                let mut out: Vec<(usize, u32, u32)> =
                    was.iter().zip(is.iter()).enumerate().filter(|(_, (w, i))| w != i).map(|(n, (w, i))| (n, *w, *i)).collect();
                out.sort_by_key(|o| o.0.abs_diff(own));
                let n = out.len();
                let near = out.iter().take(6).map(|(n, w, i)| format!("{:x}:{w:x}>{i:x}", n * 4));
                std::iter::once(format!("{n}")).chain(near).collect()
            });
            let own = t.page.as_ref().map_or("?".into(), |p| format!("{:x}", p[own]));
            tracing::info!(
                "hold-say f{} {place} {} {:#x}, {range}, {:.1} ms after, until {}: found {own}; dwords of the page others by the \
                 landing: {}",
                t.frame,
                if t.write { "writes" } else { "reads" },
                t.at,
                t.ms,
                t.flight,
                changed.map_or("?".into(), |c| c.join(" "))
            );
        }
    }
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The title may be told early in this run.
fn may() -> bool {
    static MAY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *MAY.get_or_init(|| {
        #[cfg(feature = "diagnostics")]
        if crate::ab::bit("VICTORY_TELL_AHEAD").is_some() {
            return true;
        }
        std::env::var_os("VICTORY_TELL_AHEAD").is_some_and(|v| v == "1")
    })
}

/// Whether a copy of `len` bytes is of memory that is kept from the title.
pub(crate) fn small(len: u64) -> bool {
    may() && len <= LARGEST as u64
}

/// The card's bytes make `was` at `at` into `now`.
pub(crate) fn put(at: usize, was: &[u8], now: &[u8]) {
    if !may() {
        return;
    }
    let mut from = 0;
    while from < now.len() {
        let to = (from + PAGE - (at + from) % PAGE).min(now.len());
        if was[from..to] != now[from..to] {
            put_all(at + from, to - from);
        }
        from = to;
    }
}

/// The card's bytes are put at `[at, at + len)`.
pub(crate) fn put_all(at: usize, len: usize) {
    if !may() || len == 0 {
        return;
    }
    let pages = at / PAGE..=(at + len - 1) / PAGE;
    let known = PUT.read().unwrap_or_else(|e| e.into_inner());
    let new: Vec<usize> = pages.filter(|p| !known.contains_key(p)).collect();
    drop(known);
    if !new.is_empty() {
        PUT.write().unwrap_or_else(|e| e.into_inner()).extend(new.into_iter().map(|p| (p, 0)));
    }
}

/// What to close of `ranges` (start, end, and the submission that writes
/// there), given the pages `put`: runs of whole pages in order, none twice,
/// each until the last submission that writes in it.
fn to_close(ranges: &[(usize, usize, u64)], put: &BTreeMap<usize, u8>) -> Vec<(usize, usize, u64)> {
    let mut pages: BTreeMap<usize, u64> = BTreeMap::new();
    let mut add = |page: usize, flight: u64| {
        let last = pages.entry(page).or_insert(flight);
        *last = flight.max(*last);
    };
    for &(from, to, flight) in ranges.iter().filter(|r| r.0 < r.1 && r.1 - r.0 <= LARGEST) {
        let (first, last) = (from / PAGE, (to - 1) / PAGE);
        let mut inside = put.range(first..=last).filter(|p| *p.1 < TIRED);
        if to - from > WHOLE {
            inside.for_each(|(&p, _)| add(p, flight));
        } else if inside.next().is_some() {
            (first..=last).for_each(|p| add(p, flight));
        }
    }
    let mut runs: Vec<(usize, usize, u64)> = Vec::new();
    for (page, flight) in pages {
        match runs.last_mut() {
            Some(last) if last.1 == page * PAGE && last.2 == flight => last.1 += PAGE,
            _ => runs.push((page * PAGE, (page + 1) * PAGE, flight)),
        }
    }
    runs
}

/// The title is about to be told early of submissions that may write
/// `ranges`.
pub(super) fn close(ranges: &[(usize, usize, u64)]) {
    if !crate::asked!("VICTORY_TELL_HOLD") {
        return;
    }
    #[cfg(feature = "diagnostics")]
    say::ranges(ranges);
    let runs = to_close(ranges, &PUT.read().unwrap_or_else(|e| e.into_inner()));
    if runs.is_empty() {
        return;
    }
    let mut closed = held(&CLOSED);
    for (from, to, flight) in runs {
        let mut at = from;
        while at < to {
            let Some((protection, end)) = protection(at) else {
                break;
            };
            let end = end.min(to);
            // (Noted first: a touch right after finds it, and waits for
            // this lock.)
            if matches!(protection, PAGE_READWRITE | PAGE_READONLY) && protect(at, end, PAGE_NOACCESS) {
                closed.push(Run { from: at, to: end, was: protection, flight, open: false, used: false });
                STATS[0].fetch_add(1, Ordering::Relaxed);
            }
            at = end;
        }
    }
    CLOSED_N.store(closed.len(), Ordering::Release);
    EVER.store(true, Ordering::Release);
    #[cfg(feature = "diagnostics")]
    {
        *held(&CLOSED_AT) = Some(Instant::now());
    }
}

/// Submissions up to `flight` have landed in title memory.
pub(crate) fn over(flight: u64) {
    if CLOSED_N.load(Ordering::Acquire) == 0 {
        return;
    }
    let mut closed = held(&CLOSED);
    let mut ended = Vec::new();
    closed.retain(|run| {
        if run.flight > flight {
            return true;
        }
        open(run);
        ended.push((run.from / PAGE..run.to / PAGE, run.used));
        false
    });
    CLOSED_N.store(closed.len(), Ordering::Release);
    drop(closed);
    // (While whoever stands there has not gone on.)
    #[cfg(feature = "diagnostics")]
    say::landed(flight);
    ENDED.notify_all();
    let mut put = PUT.write().unwrap_or_else(|e| e.into_inner());
    for (pages, used) in ended {
        for (_, idle) in put.range_mut(pages) {
            *idle = if used { 0 } else { idle.saturating_add(1) };
        }
    }
}

/// The run as it was, unless somebody changed it since.
fn open(run: &Run) {
    let mut at = run.from;
    while !run.open && at < run.to {
        let Some((now, end)) = protection(at) else {
            break;
        };
        let end = end.min(run.to);
        if now == PAGE_NOACCESS {
            protect(at, end, run.was);
        }
        at = end;
    }
}

/// The protection at `at` (0: not committed), and where the pages alike end.
fn protection(at: usize) -> Option<(u32, usize)> {
    // SAFETY: plain data filled in by the query, which has room for it.
    unsafe {
        let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        let n = VirtualQuery(at as *const _, &mut info, size_of_val(&info));
        (n != 0).then(|| (if info.State == MEM_COMMIT { info.Protect } else { 0 }, info.BaseAddress as usize + info.RegionSize))
    }
}

fn protect(from: usize, to: usize, protection: u32) -> bool {
    let mut old = 0;
    // SAFETY: committed title memory; who touches it meanwhile comes to
    // [`touched`].
    unsafe { VirtualProtect(from as *const _, to - from, protection, &mut old) != 0 }
}

/// A fault at `at`, to write or not, in `context`: whether it was of a page
/// closed here (or just opened) and the access may be made again, for a thread
/// of the title when what the card writes there is there.
///
/// # Safety
/// `context` is the faulting thread's own, in its exception handler.
pub(crate) unsafe fn touched(at: usize, write: bool, context: *const CONTEXT) -> bool {
    if !EVER.load(Ordering::Acquire) {
        return false;
    }
    let mut closed = held(&CLOSED);
    let Some(i) = closed.iter().position(|r| (r.from..r.to).contains(&at)) else {
        // (It ended between the fault and here. Looked at under the lock:
        // the title may be told again at this moment, which closes the page
        // anew, and that made of this a fault of the title's, run ab-wo-k.)
        return PUT.read().unwrap_or_else(|e| e.into_inner()).range((at / PAGE).saturating_sub(WHOLE / PAGE)..=at / PAGE + WHOLE / PAGE).next().is_some()
            && protection(at).is_some_and(|(p, _)| p == PAGE_READWRITE || p == PAGE_READONLY && !write);
    };
    // SAFETY: the caller's.
    let (ours, from) = unsafe { ours(context) };
    #[cfg(feature = "diagnostics")]
    if let Some(since) = *held(&CLOSED_AT) {
        let us = since.elapsed().as_micros() as u64;
        let mut who = held(&WHO);
        let w = who.entry((from, write)).or_insert((0, u64::MAX, 0));
        *w = (w.0 + 1, w.1.min(us), w.2.max(us));
    }
    let _ = from;
    let flight = closed[i].flight;
    if ours {
        open(&closed[i]);
        closed[i].open = true;
        STATS[1].fetch_add(1, Ordering::Relaxed);
        return true;
    }
    closed[i].used = true;
    #[cfg(feature = "diagnostics")]
    {
        say::note(at, write, from, flight);
        if say::looks() {
            open(&closed[i]);
            closed[i].open = true;
            return true;
        }
    }
    let _standing = crate::timeline::span("the title waits for what the card writes there");
    let began = Instant::now();
    let there = |closed: &Vec<Run>| closed.iter().any(|r| r.flight <= flight && (r.from..r.to).contains(&at));
    let (mut closed, late) =
        ENDED.wait_timeout_while(closed, LONGEST, |closed| there(closed)).unwrap_or_else(|e| e.into_inner());
    if late.timed_out() {
        STATS[4].fetch_add(1, Ordering::Relaxed);
        if let Some(run) = closed.iter_mut().find(|r| (r.from..r.to).contains(&at)) {
            open(run);
            run.open = true;
        }
    }
    drop(closed);
    STATS[2].fetch_add(1, Ordering::Relaxed);
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    true
}

/// Whether the code at `context` is ours, or was called from ours by way of
/// the C runtime (a copy); and the address in ours or the title's.
///
/// # Safety
/// As [`touched`]'s.
unsafe fn ours(context: *const CONTEXT) -> (bool, usize) {
    // (Aligned: the unwinding stores the registers so.)
    #[repr(align(16))]
    struct Aligned(CONTEXT);
    static MODULES: std::sync::OnceLock<[usize; 2]> = std::sync::OnceLock::new();
    let [us, runtime] = *MODULES.get_or_init(|| {
        let name: Vec<u16> = "VCRUNTIME140.dll\0".encode_utf16().collect();
        // SAFETY: a name that ends, or none.
        unsafe { [GetModuleHandleW(std::ptr::null()) as usize, GetModuleHandleW(name.as_ptr()) as usize] }
    });
    // SAFETY: the caller's; what is unwound are frames of this thread's
    // stack, above the handler's.
    unsafe {
        let mut at = Aligned(*context);
        let first = at.0.Rip as usize;
        for _ in 0..4 {
            let mut image = 0;
            let entry = RtlLookupFunctionEntry(at.0.Rip, &mut image, std::ptr::null_mut());
            if entry.is_null() {
                // A leaf: its return address is on top.
                at.0.Rip = (at.0.Rsp as *const u64).read();
                at.0.Rsp += 8;
                continue;
            }
            if image as usize == us {
                return (true, at.0.Rip as usize);
            }
            if image as usize != runtime {
                return (false, at.0.Rip as usize);
            }
            let (mut data, mut frame) = (std::ptr::null_mut(), 0);
            RtlVirtualUnwind(UNW_FLAG_NHANDLER, image, at.0.Rip, entry, &mut at.0, &mut data, &mut frame, std::ptr::null_mut());
        }
        // Not known: nobody of ours may stand here.
        (true, first)
    }
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(super) fn log(frames: f64) {
    let [closed, ours, stood, us, late] = [0, 1, 2, 3, 4].map(|i| STATS[i].swap(0, Ordering::Relaxed) as f64);
    let who = std::mem::take(&mut *held(&WHO));
    if closed + stood == 0.0 {
        return;
    }
    let mut who: Vec<_> = who.into_iter().collect();
    who.sort_by_key(|w| std::cmp::Reverse(w.1.0));
    let who: Vec<String> = who
        .iter()
        .take(12)
        .map(|((from, write), (n, least, most))| {
            let place = crate::titlewrite::place(*from).map_or("?".into(), |(file, at)| format!("{file:.10}+{at:#x}"));
            let does = if *write { "writes" } else { "reads" };
            format!("{place} {does} {n}x after {:.1} to {:.1} ms", *least as f64 / 1e3, *most as f64 / 1e3)
        })
        .collect();
    let f = frames.max(1e-9);
    tracing::info!(
        "per frame, stretches of title memory kept from the title until the card's bytes are there: {:.1} ({:.1} opened by ours before \
         that); it stood {:.2} times, {:.2} ms in all ({late:.0} given up); touched by: {}",
        closed / f,
        ours / f,
        stood / f,
        us / 1e3 / f,
        who.join("; ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ranges_close_whole_and_big_ones_by_page() {
        let put = BTreeMap::from([(0x10, 0), (0x11, TIRED), (0x12, 0), (0x20, TIRED), (0x400, 5), (0x401, TIRED), (0x9000, 0)]);
        let p = |a: usize, b: usize, flight: u64| (a * PAGE, b * PAGE, flight);
        // A small range with a page of them, one with none, a big one, and
        // one too big.
        let ranges = [(0x10 * PAGE + 8, 0x14 * PAGE, 1), p(0x20, 0x21, 2), p(0x300, 0x500, 3), (5, 5, 4), p(0x8000, 0xa000, 5)];
        assert_eq!(to_close(&ranges, &put), [p(0x10, 0x14, 1), p(0x400, 0x401, 3)]);
        // Overlapping ones once, each part until the last that writes it.
        assert_eq!(to_close(&[p(0x10, 0x12, 2), p(0x11, 0x15, 1)], &put), [p(0x10, 0x12, 2), p(0x12, 0x15, 1)]);
        assert!(to_close(&[], &put).is_empty());
    }

    #[test]
    #[ignore = "wants VICTORY_TELL_HOLD=1"]
    fn a_closed_page_opens_as_it_was() {
        use windows_sys::Win32::System::Memory::{MEM_RELEASE, MEM_RESERVE, VirtualAlloc, VirtualFree};
        // SAFETY: pages of this test's own, given back at the end.
        unsafe {
            let pages = VirtualAlloc(std::ptr::null(), 4 * PAGE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) as usize;
            assert_ne!(pages, 0);
            assert!(protect(pages, pages + PAGE, PAGE_READONLY));
            PUT.write().unwrap().insert(pages / PAGE + 1, 0);
            close(&[(pages, pages + 3 * PAGE, 7)]);
            assert_eq!([0, 1, 2, 3].map(|p| protection(pages + p * PAGE).unwrap().0), [
                PAGE_NOACCESS,
                PAGE_NOACCESS,
                PAGE_NOACCESS,
                PAGE_READWRITE
            ]);
            over(6);
            assert_eq!(protection(pages).unwrap().0, PAGE_NOACCESS);
            over(7);
            assert_eq!([0, 1, 2, 3].map(|p| protection(pages + p * PAGE).unwrap().0), [
                PAGE_READONLY,
                PAGE_READWRITE,
                PAGE_READWRITE,
                PAGE_READWRITE
            ]);
            // Closed for nothing often enough, it stays open.
            for n in 1..TIRED {
                close(&[(pages, pages + 3 * PAGE, 8)]);
                assert_eq!(protection(pages).unwrap().0, PAGE_NOACCESS, "{n}");
                over(8);
            }
            close(&[(pages, pages + 3 * PAGE, 9)]);
            assert_eq!(protection(pages).unwrap().0, PAGE_READONLY);
            VirtualFree(pages as *mut _, 0, MEM_RELEASE);
        }
    }

    #[test]
    fn faults_elsewhere_are_not_ours() {
        EVER.store(true, Ordering::Release);
        for at in [0, 8, usize::MAX] {
            // SAFETY: nothing is closed there, so the context is not read.
            assert!(!unsafe { touched(at, false, std::ptr::null()) });
        }
    }

    #[test]
    fn our_own_code_is_known_as_ours() {
        #[repr(align(16))]
        struct Aligned(CONTEXT);
        // SAFETY: plain data, filled in with this thread's own registers.
        unsafe {
            let mut context: Aligned = std::mem::zeroed();
            windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureContext(&mut context.0);
            assert!(ours(&context.0).0);
        }
    }
}
