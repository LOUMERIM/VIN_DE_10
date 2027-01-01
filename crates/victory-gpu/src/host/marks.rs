//! Where the card is (`VICTORY_MARKS=1` or `2`; diagnostics builds; off by
//! default): the card itself writes a number into memory of the PC as it goes
//! through our lists, so that a card that stops answering says at which draw
//! or dispatch it stopped.
//!
//! Three runs hung the card at the same place of the title (2026-12-24 and
//! 25, S42), and the device-removed data D3D12 keeps for that
//! (`VICTORY_D3D12_DRED=1`) costs too much memory to stay on in a long run.
//! This costs one small write of the card's front end per draw or dispatch
//! (`WriteBufferImmediate`), and one more once the work before it is over
//! where the card waits anyway (at a barrier group of the title's and at the
//! end of a list); with `2` that one too for every draw and dispatch.
//!
//! The memory is ours and opened as a heap (`crate::inplace::open`), not a
//! buffer of D3D12's: it can be read after the device is gone. Each list has
//! two words of it: the last number the front end passed and the last one
//! behind which all work is done. A number is one place of one recording, so
//! what a list holds from an earlier run of it is told apart.
//!
//! The places are those of [`super::rtstamps`], which calls this whether it
//! times anything or not.
//!
//! A compute program that stopped is told with what the slots of its tables
//! hold: who made them, when they were written last, and the descriptors'
//! bytes ([`tell_slots`]). The card stopped three times in one and the same
//! plain program (2026-12-25), so what differs is what it reads. Beside the
//! first 16 slots of each table, those at `VICTORY_MARKS_SLOTS` (`117,129`)
//! are told. `VICTORY_MARKS_TELL=<text>`: the same of the program with the text
//! in its name every 30 seconds, as it is recorded, to compare with.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

/// Lists with words of their own at once (by address; the next takes the
/// first one's again).
const LISTS: usize = 1 << 16;
/// Bytes of the numbers' memory: two words a list.
const BYTES: usize = LISTS * 8;
/// The most places kept of one recording.
const PLACES: usize = 1 << 14;

/// `VICTORY_MARKS=own`: only in the lists of ours that make and show the
/// steady pictures ([`ours`]), some seventy marks a frame. The card stopped in
/// one of them (2026-12-31, S65), and nothing told where.
fn own() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_MARKS").is_ok_and(|v| v.trim() == "own"))
}

/// How much is marked: 0 nothing.
pub(crate) fn level() -> u8 {
    static LEVEL: OnceLock<u8> = OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("VICTORY_MARKS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

struct Words {
    /// Held for as long as the process runs.
    _heap: ID3D12Heap,
    _buffer: ID3D12Resource,
    gpu: u64,
    at: usize,
}

/// The memory, made at the first mark; none if the host refuses it.
fn words() -> Option<&'static Words> {
    static WORDS: OnceLock<Option<Words>> = OnceLock::new();
    WORDS
        .get_or_init(|| {
            let made = make(&crate::host::host()?.device);
            match &made {
                Ok(_) => tracing::info!("the card marks where it is in our lists (VICTORY_MARKS={})", if own() { "own".to_owned() } else { level().to_string() }),
                Err(e) => tracing::warn!(error = %e, "no memory for the card's marks (VICTORY_MARKS)"),
            }
            made.ok()
        })
        .as_ref()
}

fn make(device: &ID3D12Device) -> windows::core::Result<Words> {
    use windows_sys::Win32::System::Memory as mem;
    // SAFETY: a plain allocation, kept for good.
    let at = unsafe { mem::VirtualAlloc(std::ptr::null(), BYTES, mem::MEM_RESERVE | mem::MEM_COMMIT, mem::PAGE_READWRITE) } as usize;
    if at == 0 {
        return Err(windows::core::Error::from_thread());
    }
    let heap = crate::inplace::open(device, crate::inplace::From::Region(at))?;
    let buffer = crate::inplace::place(device, &heap, 0, BYTES as u64)?;
    // SAFETY: a live buffer.
    let gpu = unsafe { buffer.GetGPUVirtualAddress() };
    Ok(Words { _heap: heap, _buffer: buffer, gpu, at })
}

/// The first words of a compute program's constants: where its tables begin,
/// in bytes into the view heap.
pub(super) type Constants = [u32; 16];

/// One recording of a list.
#[derive(Default)]
struct Recording {
    /// Its two words, by number.
    words: usize,
    /// The frame it was begun in, and when ([`crate::host::coarse_ms`]).
    frame: u64,
    since: u64,
    /// The constants its compute programs have now.
    constants: Constants,
    /// Nothing more comes into this recording: the next mark begins another.
    ended: bool,
    /// Its places in order: the number the card writes there, and what was
    /// recorded just before it, with the constants compute had.
    places: Vec<(u32, Box<str>, Constants)>,
    /// Places past [`PLACES`], not kept.
    more: u32,
}

static NUMBER: AtomicU32 = AtomicU32::new(1);
static WORDS_GIVEN: AtomicU32 = AtomicU32::new(0);

/// By the list's address, in parts so that threads that record do not wait
/// for each other.
static RECORDINGS: [Mutex<Option<HashMap<usize, Recording>>>; 32] = [const { Mutex::new(None) }; 32];

fn part_of(list: usize) -> &'static Mutex<Option<HashMap<usize, Recording>>> {
    &RECORDINGS[(list >> 4).wrapping_mul(0x9E37_79B9) >> 7 & 31]
}

/// `list` was reset and is about to be recorded.
pub(crate) fn opened(list: &ID3D12GraphicsCommandList) {
    if level() > 0 {
        mark(list, "its beginning", true, false, false);
    }
}

/// `what` of a list of ours that makes or shows the steady pictures was just
/// recorded into `list`; `first`: a new recording of it begins here.
pub(crate) fn ours(list: &ID3D12GraphicsCommandList, what: &str, first: bool) {
    if level() > 0 || own() {
        mark(list, what, first, true, false);
    }
}

/// The compute constants of `list` are `values` from here on.
pub(crate) fn constants(list: &ID3D12GraphicsCommandList, values: &[u32]) {
    if level() == 0 {
        return;
    }
    let key = list.as_raw() as usize;
    if let Some(r) = part_of(key).lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|p| p.get_mut(&key)) {
        r.constants = std::array::from_fn(|i| values.get(i).copied().unwrap_or(0));
    }
}

/// `what` was just recorded into `list`.
pub(crate) fn passed(list: &ID3D12GraphicsCommandList, what: &str) {
    if level() > 0 {
        mark(list, what, false, level() > 1, false);
        tell_now(list, what);
    }
}

/// `VICTORY_MARKS_TELL`: what the slots of `what` hold while nothing is wrong.
fn tell_now(list: &ID3D12GraphicsCommandList, what: &str) {
    static OF: OnceLock<Option<String>> = OnceLock::new();
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let of = OF.get_or_init(|| std::env::var("VICTORY_MARKS_TELL").ok().filter(|v| !v.is_empty()));
    if !of.as_ref().is_some_and(|of| what.contains(of.as_str())) {
        return;
    }
    let (now, next) = (crate::host::now_ms() as u32, NEXT.load(Relaxed));
    if now < next || NEXT.compare_exchange(next, now + 30_000, Relaxed, Relaxed).is_err() {
        return;
    }
    let key = list.as_raw() as usize;
    let told = {
        let part = part_of(key).lock().unwrap_or_else(|e| e.into_inner());
        part.as_ref().and_then(|p| p.get(&key)).map(|r| (r.since, r.constants))
    };
    if let Some((since, constants)) = told {
        tell_slots("recorded now, nothing wrong", since, what, &constants);
    }
}

/// `list` waits here for the work before (or ends here: `last`).
pub(crate) fn waits(list: &ID3D12GraphicsCommandList, what: &str, last: bool) {
    if level() > 0 {
        mark(list, what, false, true, last);
    }
}

fn mark(list: &ID3D12GraphicsCommandList, what: &str, first: bool, done: bool, last: bool) {
    let Some(words) = words() else {
        return;
    };
    let key = list.as_raw() as usize;
    let number = NUMBER.fetch_add(1, Relaxed);
    let at = {
        let mut part = part_of(key).lock().unwrap_or_else(|e| e.into_inner());
        let r = part.get_or_insert_with(HashMap::new).entry(key).or_insert_with(|| Recording {
            words: WORDS_GIVEN.fetch_add(1, Relaxed) as usize % LISTS,
            ended: true,
            ..Default::default()
        });
        let begins = first || r.ended;
        if begins {
            r.places.clear();
            (r.ended, r.more, r.frame) = (false, 0, crate::frame::current());
            (r.since, r.constants) = (crate::host::coarse_ms(), Default::default());
        }
        if r.places.len() < PLACES {
            r.places.push((number, what.into(), r.constants));
        } else {
            r.more += 1;
        }
        super::lookat::recorded(key, what, &r.constants);
        super::moved::recorded(key, what, &r.constants, begins);
        r.ended |= last;
        r.words
    };
    let Ok(list) = list.cast::<ID3D12GraphicsCommandList2>() else {
        return;
    };
    let dest = words.gpu + at as u64 * 8;
    let values = [
        D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: dest, Value: number },
        D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: dest + 4, Value: number },
    ];
    let modes = [D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_IN, D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_OUT];
    // SAFETY: an open list; two words inside our buffer, which stays for
    // good, and as many modes as words.
    unsafe { list.WriteBufferImmediate(if done { 2 } else { 1 }, values.as_ptr(), Some(modes.as_ptr())) };
}

/// How far a recording got, by the words the card wrote.
#[derive(Debug, PartialEq, Eq)]
enum Reached {
    /// Not begun since it was recorded.
    Nothing,
    /// The front end is past the place of this index; all is done up to the
    /// other, if to any.
    Part { passed: usize, done: Option<usize> },
    /// Done to its last place.
    All,
}

/// How far a recording with these `numbers` got, the card having written
/// `passed` and `done`.
fn reached(numbers: &[u32], passed: u32, done: u32) -> Reached {
    let at = |n: u32| numbers.binary_search(&n).ok();
    if numbers.is_empty() || (at(done).is_some() && at(done) == numbers.len().checked_sub(1)) {
        return Reached::All;
    }
    match at(passed) {
        None => Reached::Nothing,
        Some(passed) => Reached::Part { passed, done: at(done) },
    }
}

/// For the report of a device that is gone: every list the card began and
/// did not end, and what of it was under way.
pub(crate) fn at_loss() -> String {
    /// Places told around where a list stopped.
    const TOLD: usize = 12;
    if level() == 0 && !own() {
        return String::new();
    }
    let Some(words) = words() else {
        return "; no marks of the card's".into();
    };
    let mut begun: Vec<(u32, String)> = Vec::new();
    let mut running: Vec<(u32, u64, String, Constants)> = Vec::new();
    let (mut all, mut nothing) = (0, 0);
    for part in &RECORDINGS {
        let part = part.lock().unwrap_or_else(|e| e.into_inner());
        for r in part.iter().flat_map(HashMap::values) {
            // SAFETY: two words of our allocation, which stays for good; the
            // card writes whole words.
            let (passed, done) = unsafe {
                let at = (words.at + r.words * 8) as *const u32;
                (at.read_volatile(), at.add(1).read_volatile())
            };
            let numbers: Vec<u32> = r.places.iter().map(|p| p.0).collect();
            match reached(&numbers, passed, done) {
                Reached::All => all += 1,
                Reached::Nothing => nothing += 1,
                Reached::Part { passed: at, done } => {
                    // What may be running: from behind the last place all of
                    // which is done to the first the front end has not passed.
                    let from = done.map_or(0, |d| d + 1);
                    let to = (at + 2).min(r.places.len());
                    let first = from.max(to.saturating_sub(TOLD));
                    let told: Vec<String> = (first..to)
                        .map(|i| format!("{}{}", if i <= at { "" } else { "(not begun) " }, r.places[i].1))
                        .collect();
                    let compute = r.places[from.min(to)..to].iter().filter(|p| p.1.starts_with("[compute"));
                    running.extend(compute.take(TOLD).map(|p| (passed, r.since, p.1.to_string(), p.2)));
                    begun.push((
                        passed,
                        format!(
                            "a list of frame {} at place {} of {}{}, done to {}; {} places may be running, the last: {}",
                            r.frame,
                            at + 1,
                            r.places.len(),
                            if r.more > 0 { format!(" and {} more", r.more) } else { String::new() },
                            done.map_or(0, |d| d + 1),
                            to - from,
                            told.join(" | ")
                        ),
                    ));
                }
            }
        }
    }
    begun.sort_unstable_by_key(|b| b.0);
    running.sort_by_key(|r| r.0);
    for (_, since, what, constants) in running.iter().take(TOLD) {
        tell_slots("it may have been running", *since, what, constants);
    }
    let lists: Vec<String> = begun.into_iter().map(|b| b.1).collect();
    format!(
        "; the card's marks (VICTORY_MARKS): {all} lists done, {nothing} not begun, {} begun and not done{}{}",
        lists.len(),
        if lists.is_empty() { "" } else { ": " },
        lists.join("; ")
    )
}

/// The constants of every compute program with `name` in its name in the recording of `list`
/// ([`super::lookat`]).
pub(super) fn constants_of(list: &ID3D12GraphicsCommandList, name: &str) -> Vec<Constants> {
    let key = list.as_raw() as usize;
    let part = part_of(key).lock().unwrap_or_else(|e| e.into_inner());
    let places = part.as_ref().and_then(|p| p.get(&key)).map_or(&[][..], |r| &r.places[..]);
    places.iter().filter(|p| p.1.starts_with("[compute") && p.1.contains(name)).map(|p| p.2).collect()
}

/// Every place in the recording of `list`, in order ([`super::tally`]).
pub(super) fn each(list: &ID3D12GraphicsCommandList, mut f: impl FnMut(&str)) {
    let key = list.as_raw() as usize;
    let part = part_of(key).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = part.as_ref().and_then(|p| p.get(&key)) {
        r.places.iter().for_each(|p| f(&p.1));
    }
}

/// Says what the tables of a compute program that may have been running hold.
fn tell_slots(why: &str, since: u64, what: &str, constants: &Constants) {
    let more = std::env::var("VICTORY_MARKS_SLOTS").unwrap_or_default();
    let more = more.split(',').filter_map(|v| v.trim().parse::<u32>().ok());
    let offsets: Vec<u32> = (0..16).chain(more).collect();
    tracing::warn!(
        "{why}: {what}, its list begun at {:.1} s, now {:.1} s, constants {constants:x?}",
        since as f64 / 1e3,
        crate::host::now_ms() as f64 / 1e3
    );
    // (A table's place is one of the view heap's slots, in bytes.)
    let tables = constants.iter().enumerate().filter(|(_, w)| **w >= 32 && **w % 32 == 0 && **w >> 26 == 0);
    for (word, at) in tables {
        for offset in &offsets {
            let slot = at / 32 + offset;
            tracing::warn!("  word {word} + {offset}: slot {slot}: {}", crate::descriptor::host::slot_told(slot));
        }
    }
}

/// For the report of a device that is gone, marked or not: the lists of each
/// submission in the air, the oldest first, and the pipelines of the oldest:
/// it is the one the card did not end. (Five losses of 2026-12-24 and 25 had
/// 11 submissions of 446 lists, twice, or 8 of 317, three times: always the
/// same submission of a frame.)
pub(crate) fn flights(lists: impl Iterator<Item = usize>, runs: &[&super::HostList]) -> String {
    let lists: Vec<usize> = lists.collect();
    let oldest: std::collections::BTreeSet<String> = runs
        .iter()
        .take(lists.first().copied().unwrap_or(0))
        .flat_map(|r| r.pipelines.lock().unwrap_or_else(|e| e.into_inner()).clone())
        .collect();
    format!(
        "; lists by submission, the oldest first: {lists:?}; pipelines of the oldest: {}",
        oldest.into_iter().collect::<Vec<_>>().join(" | ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_far_a_recording_got() {
        let numbers = [10, 14, 15, 22];
        assert_eq!(reached(&numbers, 9, 9), Reached::Nothing, "what an earlier recording left");
        assert_eq!(reached(&numbers, 10, 9), Reached::Part { passed: 0, done: None });
        assert_eq!(reached(&numbers, 15, 14), Reached::Part { passed: 2, done: Some(1) });
        assert_eq!(reached(&numbers, 22, 14), Reached::Part { passed: 3, done: Some(1) }, "its last work is still running");
        assert_eq!(reached(&numbers, 22, 22), Reached::All);
        assert_eq!(reached(&[], 0, 0), Reached::All);
    }

    /// The card writes the numbers into memory that is not D3D12's.
    #[test]
    fn the_card_writes_its_marks() {
        let Some(host) = crate::host::host() else {
            return;
        };
        let words = make(&host.device).expect("our memory opened as a heap");
        // SAFETY: a list of our own, waited for; two words inside the buffer.
        unsafe {
            let queue: ID3D12CommandQueue = host
                .device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .expect("a queue");
            let allocator: ID3D12CommandAllocator =
                host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("an allocator");
            let list: ID3D12GraphicsCommandList2 =
                host.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).expect("a list");
            let values = [
                D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: words.gpu + 64, Value: 7 },
                D3D12_WRITEBUFFERIMMEDIATE_PARAMETER { Dest: words.gpu + 68, Value: 8 },
            ];
            let modes = [D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_IN, D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_OUT];
            list.WriteBufferImmediate(2, values.as_ptr(), Some(modes.as_ptr()));
            list.Close().expect("closed");
            queue.ExecuteCommandLists(&[Some(list.cast().expect("a list"))]);
            let fence: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).expect("a fence");
            queue.Signal(&fence, 1).expect("signalled");
            let started = std::time::Instant::now();
            while fence.GetCompletedValue() < 1 && started.elapsed().as_secs() < 5 {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let at = (words.at + 64) as *const u32;
            assert_eq!((at.read_volatile(), at.add(1).read_volatile()), (7, 8));
        }
    }
}
