//! What the title wrote after it was told early stays ([`super::tell`]).
//!
//! On the console all the card wrote for a frame is in memory when the title
//! hears that the frame is done, and what the title does with that memory
//! afterwards comes on top. Told early here, it takes memory for its next
//! frame (the frame's own memory is one of two or three pieces in turns, which
//! the card writes in as well) and the card's bytes of the frame before come
//! last: they went over an array made anew and over a note at the end of a
//! piece, and the title ended in memory that is not there (six runs of
//! 2026-12-22, one to five minutes in).
//!
//! So while submissions it was told of early have not landed, the card's
//! bytes are left out where the title wrote since: where title memory holds
//! neither what the card's work began with nor what the card wrote. A dword
//! the title wrote may hold one of those by chance, so within a page all
//! between the first and the last such block of 256 bytes is the title's.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const BLOCK: usize = 256;
const PAGE: usize = 4096;

/// Since the last frame line: stretches left out, and bytes of the card's in
/// them.
static LEFT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// Runs the title had written in copies in the PC's memory before the shaders
/// of a frame it was told of early wrote there, given back to it, and their
/// bytes (`crate::shadow::Shadow::taken_early`).
pub(crate) static EARLY: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// Since the last frame line: stretches left out between what a submission
/// prepared meanwhile had found in a page ([`keep_between`]).
static BETWEEN: AtomicU64 = AtomicU64::new(0);
/// The same by page of title memory: how often, bytes, and the first of them.
#[cfg(feature = "diagnostics")]
static WHERE: std::sync::Mutex<std::collections::BTreeMap<usize, (u64, u64, [u32; 3])>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// What lands now may come after writes of the title that it should have come
/// before.
pub(crate) fn late() -> bool {
    super::behind().is_some()
}

/// Of a stretch at `at` within one page of title memory, which holds `title`:
/// what the title wrote since the card's work began with `held`; the card's
/// memory holds `now`. Offsets, from and to.
fn rewritten(at: usize, title: &[u8], held: &[u8], now: &[u8]) -> Option<(usize, usize)> {
    if title == held {
        return None;
    }
    let theirs = |i: usize| {
        let to = (i + 4).min(title.len());
        title[i..to] != held[i..to] && title[i..to] != now[i..to]
    };
    // (From a dword's beginning: the parts of a page are cut at any byte.)
    let head = (4 - at % 4) % 4;
    let mut at_dwords = (0..head.min(title.len()).div_ceil(4)).map(|_| 0).chain((head..title.len()).step_by(4));
    let first = at_dwords.find(|&i| theirs(i))?;
    let last = (head..title.len()).step_by(4).rev().find(|&i| theirs(i)).unwrap_or(first);
    let from = ((at + first) / BLOCK * BLOCK).saturating_sub(at);
    let to = ((at + last) / BLOCK * BLOCK + BLOCK - at).min(title.len());
    Some((from, to))
}

/// The parts of `[0, len)` at `at` that end where a page does.
fn pages(at: usize, len: usize) -> impl Iterator<Item = (usize, usize)> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let to = (from + PAGE - (at + from) % PAGE).min(len);
        (from < len).then(|| (std::mem::replace(&mut from, to), to))
    })
}

fn left(_at: usize, _title: &[u8], held: &mut [u8], now: &[u8]) {
    let n = held.iter().zip(now).filter(|(h, n)| h != n).count();
    if n > 0 {
        LEFT[0].fetch_add(1, Relaxed);
        LEFT[1].fetch_add(n as u64, Relaxed);
        #[cfg(feature = "diagnostics")]
        {
            // (The first dword not alike, for the frame line: what the title
            // has there, what the card's work began with, what it wrote.)
            let i = held.iter().zip(now).position(|(h, n)| h != n).unwrap_or(0) & !3;
            let dword = |b: &[u8]| b.get(i..i + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            let mut places = WHERE.lock().unwrap_or_else(|e| e.into_inner());
            let place = places.entry((_at + i) / PAGE * PAGE).or_insert((0, 0, [0; 3]));
            *place = (place.0 + 1, place.1 + n as u64, [dword(_title), dword(held), dword(now)]);
        }
        held.copy_from_slice(now);
    }
}

/// The stretch of the page at `title` that is the title's own by now, if
/// any: `held` takes the card's bytes there, and nothing is to be put.
///
/// # Safety
/// As `crate::safecopy::merge`'s, whose arguments these are.
pub(crate) unsafe fn keep(title: *const u8, now: *const u8, held: *mut u8, len: usize) -> Option<(usize, usize)> {
    let (mut is, mut new) = ([0u8; PAGE], [0u8; PAGE]);
    let len = len.min(PAGE);
    // SAFETY: the caller's.
    unsafe {
        if !crate::safecopy::copy(is.as_mut_ptr(), title, len) {
            return None;
        }
        std::ptr::copy_nonoverlapping(now, new.as_mut_ptr(), len);
        let held = std::slice::from_raw_parts_mut(held, len);
        let (from, to) = rewritten(title.addr(), &is[..len], held, &new[..len])?;
        left(title.addr() + from, &is[from..to], &mut held[from..to], &new[from..to]);
        Some((from, to))
    }
}

/// Whether what the title is known to have written since, but no comparison
/// shows, is kept too (`VICTORY_LATE_KEEP=1`, off by default):
/// [`keep_between`], [`a_note_stays`].
pub(crate) fn by_block() -> bool {
    crate::asked!("VICTORY_LATE_KEEP")
}

/// Of title memory, what a note is at the end of, and the note's length.
const KEPT: usize = 64 << 10;
const NOTE: usize = 24;

/// Whether `end`, the last bytes of a block of the title's heap, is the note
/// that a page of small pieces has there: the note of the next page or none,
/// whose the page is, and how many pieces (of 16 bytes at least). (The title's
/// memory lies below 1 TiB: with any address taken for one, a buffer of the
/// card's with `7fff` in every other word was taken for a note, run
/// slow60-r1.)
fn a_note(end: &[u8; NOTE]) -> bool {
    let word = |at: usize| u64::from_le_bytes(end[at..at + 8].try_into().unwrap_or_default());
    let (next, whose, pieces) = (word(0), word(8), word(16) as u32);
    (next == 0 || next % KEPT as u64 == (KEPT - NOTE) as u64 && next < 1 << 40)
        && whose.is_multiple_of(8)
        && (1 << 32..1 << 40).contains(&whose)
        && whose as u32 != 0
        && (1..=(KEPT / 16) as u32).contains(&pieces)
}

/// Whether nothing of a piece at `title`, within one 64 KiB block of title
/// memory, is to be put, though the card's bytes in `parts` (`now`, offsets)
/// are others than were `held`: the block ends in a note of the title's heap
/// now, so it is a page of small pieces, which the card does not write.
///
/// What comes is of what the page was before. The title gave back a table,
/// and made a page of small pieces of its memory before the table was landed:
/// it was told early, or the write was found late, a range as large as the
/// heap being compared by turns (`crate::host::hot`: up to 16 compares
/// later). What the title writes there as it was before (zeros; the note
/// itself, made for pieces of the same size as the time before) no comparison
/// shows, and the table came through there. Three runs ended in memory that is
/// not there with it over such a note (slow60-n1, slow60-k2, slow60-q1), and
/// it went into 49 pages in front of their notes in nine minutes, one in
/// eight of them with nothing told early (slow60-t1).
///
/// `heap`: whether the block is of a view, and what the note says is whose
/// the page is, is there.
///
/// # Safety
/// As [`keep`]'s, for each part.
pub(crate) unsafe fn a_note_stays(
    title: usize,
    now: *const u8,
    held: *const u8,
    parts: &[(usize, usize)],
    heap: impl Fn(usize) -> bool,
    about: impl Fn() -> String,
) -> bool {
    let end = title / KEPT * KEPT + KEPT - title;
    let Some(from) = end.checked_sub(NOTE) else {
        return false;
    };
    if parts.is_empty() {
        return false;
    }
    let mut is = [0u8; NOTE];
    // SAFETY: an array of ours; what cannot be read is said so.
    let there = unsafe { crate::safecopy::copy(is.as_mut_ptr(), (title + from) as *const u8, NOTE) };
    let whose = u64::from_le_bytes(is[8..16].try_into().unwrap_or_default());
    if !there || !a_note(&is) || !heap(whose as usize) {
        return false;
    }
    let differ = |from: usize, to: usize| {
        parts.iter().any(|&(a, b)| {
            let (a, b) = (a.max(from), b.min(to));
            // SAFETY: the caller's.
            a < b && unsafe { std::slice::from_raw_parts(now.add(a), b - a) != std::slice::from_raw_parts(held.add(a), b - a) }
        })
    };
    let over = differ(from, end);
    if !over && !differ(0, from) {
        return false;
    }
    let n = NOTES[usize::from(!over)].fetch_add(1, Relaxed);
    if n < 40 {
        let words = |b: &[u8]| b.chunks_exact(4).map(|w| format!("{:x}", u32::from_le_bytes([w[0], w[1], w[2], w[3]]))).collect::<Vec<_>>().join(" ");
        let of = |at: *const u8| {
            let mut bytes = [0u8; NOTE];
            for &(a, b) in parts {
                let (a, b) = (a.max(from), b.min(end));
                if a < b {
                    // SAFETY: the caller's.
                    bytes[a - from..b - from].copy_from_slice(unsafe { std::slice::from_raw_parts(at.add(a), b - a) });
                }
            }
            words(&bytes)
        };
        tracing::warn!(
            "a page of the title's heap stays, its note at {:#x} ({}){}: the card's copy holds {}, held before {} ({})",
            title + from,
            words(&is),
            if over { " too" } else { "" },
            of(now),
            of(held),
            about()
        );
    }
    true
}

/// Pages of the title's heap the card's bytes were kept from, those over the
/// note and the others, since the start.
static NOTES: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// `parts` (offsets) of a piece at `title`, within one 64 KiB block of title
/// memory, readable at `into`: with [`by_block`], `held` takes the card's
/// bytes where the title wrote since though [`rewritten`] sees nothing of it,
/// so that none is put there.
///
/// `known`: what is not in `parts`, the title having written it since; a
/// submission prepared meanwhile found it and put it into `held`. It found
/// what differed: between two fields of something made anew are the title's
/// zeros, as they were before, and the card's bytes went over those. So what
/// lies between such finds within a page is left out (some 150 stretches a
/// frame, 0.5 KiB, run slow60-q1).
///
/// Not more than that: with all of a block left out where the title wrote
/// anything in it, what the card had cleared kept the title's old bytes, the
/// next submission took them for new and sent them up, and so in every frame
/// (140 to 240 pages a frame, run slow60-p1).
///
/// # Safety
/// As [`keep`]'s, for each part.
pub(crate) unsafe fn keep_between(
    title: usize,
    into: *const u8,
    now: *const u8,
    held: *mut u8,
    parts: &[(usize, usize)],
    known: &[(usize, usize)],
) {
    for (from, to) in between(title, known) {
        for &(a, b) in parts {
            let (from, to) = (from.max(a), to.min(b));
            if from >= to {
                continue;
            }
            // SAFETY: the caller's.
            let (held, now) = unsafe {
                (std::slice::from_raw_parts_mut(held.add(from), to - from), std::slice::from_raw_parts(now.add(from), to - from))
            };
            if held != now {
                BETWEEN.fetch_add(1, Relaxed);
                let mut is = [0u8; PAGE];
                // SAFETY: the caller's. (What cannot be read is told as 0.)
                unsafe { crate::safecopy::copy(is.as_mut_ptr(), into.wrapping_add(from), to - from) };
                left(title + from, &is[..to - from], held, now);
            }
        }
    }
}

/// Of the stretches `known` (offsets from `at`): for each page, from the
/// first block of 256 bytes with one to the last.
fn between(at: usize, known: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut all: std::collections::BTreeMap<usize, (usize, usize)> = std::collections::BTreeMap::new();
    for &(from, to) in known {
        for (a, b) in pages(at + from, to.saturating_sub(from)) {
            let (a, b) = (at + from + a, at + from + b);
            let whole = (a / BLOCK * BLOCK, b.next_multiple_of(BLOCK));
            let had = all.entry(a / PAGE).or_insert(whole);
            *had = (had.0.min(whole.0), had.1.max(whole.1));
        }
    }
    all.into_values().map(|(a, b)| (a.saturating_sub(at), b - at)).collect()
}

/// [`keep`] for a stretch of any length already read into `title`: `held`
/// takes the card's bytes where they are left out, so that a merge after this
/// puts none there.
pub(crate) fn keep_all(at: usize, title: &[u8], held: &mut [u8], now: &[u8]) {
    for (a, b) in pages(at, title.len()) {
        if let Some((from, to)) = rewritten(at + a, &title[a..b], &held[a..b], &now[a..b]) {
            left(at + a + from, &title[a + from..a + to], &mut held[a + from..a + to], &now[a + from..a + to]);
        }
    }
}

/// Whether a block of 64 KiB of the title's frame memory it wrote in since is
/// its own, whole (`VICTORY_LATE_BLOCK=1`, off by default, on in the low
/// profile): [`block_stays`]. Told early, the title gives out anew blocks the
/// card's bytes have not come to yet. Where it writes there what was there
/// before (the zeros and ones of a matrix), nothing shows that it wrote: the
/// card's bytes went over it, and the world seen through a cell's window was
/// garbage for a frame, in 1.6 to 4.9 frames of a hundred; with this in 1 of
/// 875 (2026-12-23).
pub(crate) fn by_whole_block() -> bool {
    crate::asked!("VICTORY_LATE_BLOCK")
}

/// Whether the title's writes since it was told say which blocks are its own
/// too (`VICTORY_LATE_MARKS=1`, off by default), not only that a block is open:
/// what its copies put in beside the guard leaves it as it was
/// ([`crate::watch::since`]).
pub(crate) fn by_marks() -> bool {
    #[cfg(test)]
    if MARKS_IN_TEST.get() {
        return true;
    }
    crate::asked!("VICTORY_LATE_MARKS")
}

#[cfg(test)]
thread_local! {
    /// [`by_marks`], for what this thread does.
    pub(crate) static MARKS_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Since the last frame line: pieces that came late for blocks only the marks
/// tell the title wrote in; the same in copies too small for the block to be
/// the title's whole ([`crate::ahead::hold::small`]), which go in as before; for blocks an
/// asking found written since, of which it is not known when (diagnostics).
pub(crate) static MARKED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// Since the last frame line, of pieces that came late for frame memory:
/// all; in blocks the title wrote in since; of those, with nothing in them
/// that shows it; dwords the title has as they were before the card's work;
/// dwords it wrote.
static BLOCKS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// A piece of the card's came late for frame memory: `touched` if the title
/// wrote in its block since. Then nothing of it is to be put, and the runs
/// (offsets) of what the card is to get again as it was before are returned:
/// all it wrote there.
///
/// # Safety
/// As [`keep`]'s, for each part.
pub(crate) unsafe fn block_stays(
    title: usize,
    now: *const u8,
    held: *const u8,
    parts: &[(usize, usize)],
    touched: bool,
) -> Option<Vec<(usize, usize)>> {
    BLOCKS[0].fetch_add(1, Relaxed);
    if !touched {
        return None;
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let (mut same, mut wrote) = (0, 0);
    for &(a, b) in parts {
        for (from, to) in pages(title + a, b - a).map(|(from, to)| (a + from, a + to)) {
            let mut is = [0u8; PAGE];
            // SAFETY: the caller's; what cannot be read is said so.
            let (there, now, held) = unsafe {
                (
                    crate::safecopy::copy(is.as_mut_ptr(), (title + from) as *const u8, to - from),
                    std::slice::from_raw_parts(now.add(from), to - from),
                    std::slice::from_raw_parts(held.add(from), to - from),
                )
            };
            let is = if there { &is[..to - from] } else { held };
            let mut at = 0;
            while at < to - from {
                // (Dwords of title memory; what a part has of one at its ends.)
                let next = ((title + from + at) / 4 * 4 + 4 - (title + from)).min(to - from);
                if now[at..next] != held[at..next] {
                    if is[at..next] == held[at..next] {
                        same += 1;
                    } else if is[at..next] != now[at..next] {
                        wrote += 1;
                    }
                    match runs.last_mut() {
                        Some(last) if last.1 == from + at => last.1 = from + next,
                        _ => runs.push((from + at, from + next)),
                    }
                }
                at = next;
            }
        }
    }
    if !runs.is_empty() {
        BLOCKS[1].fetch_add(1, Relaxed);
        BLOCKS[2].fetch_add(u64::from(wrote == 0), Relaxed);
        BLOCKS[3].fetch_add(same, Relaxed);
        BLOCKS[4].fetch_add(wrote, Relaxed);
    }
    Some(runs)
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(super) fn log(frames: f64) {
    let [n, bytes] = [0, 1].map(|i| EARLY[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if n > 0.0 {
        tracing::info!(
            "per frame, runs the title wrote in copies in the PC's memory that the frame it was told of early went over, given \
             back: {n:.2}, {bytes:.0} bytes"
        );
    }
    let [all, touched, unseen, same, wrote] = [0, 1, 2, 3, 4].map(|i| BLOCKS[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if all > 0.0 {
        tracing::info!(
            "per frame, pieces of the card's that came late for frame memory: {all:.1}; in blocks the title wrote in since \
             (VICTORY_LATE_BLOCK): {touched:.1}, {unseen:.1} of them with nothing that shows it; dwords there as before the card's \
             work {same:.0}, written by the title {wrote:.0}"
        );
    }
    let [marked, small, unsure] = [0, 1, 2].map(|i| MARKED[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if marked + small + unsure > 0.0 {
        tracing::info!(
            "per frame, pieces that came late for blocks whose guard does not tell that the title wrote there since \
             (VICTORY_LATE_MARKS): {marked:.2}; in smaller copies, put in all the same: {small:.2}; for blocks found written \
             since and guarded again, when they were is not known: {unsure:.2}"
        );
    }
    let between = BETWEEN.swap(0, Relaxed) as f64 / frames.max(1e-9);
    if between > 0.0 {
        tracing::info!(
            "per frame, stretches of the card's bytes left out between what the title was found to have written since \
             (VICTORY_LATE_KEEP): {between:.2}; pages of its heap kept since the start: {} \
             with their notes, {} others",
            NOTES[0].load(Relaxed),
            NOTES[1].load(Relaxed)
        );
    }
    let [n, bytes] = [0, 1].map(|i| LEFT[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if n > 0.0 {
        let mut places: Vec<_> = std::mem::take(&mut *WHERE.lock().unwrap_or_else(|e| e.into_inner())).into_iter().collect();
        places.sort_by_key(|p| std::cmp::Reverse(p.1.1));
        let places: Vec<String> =
            places.iter().take(6).map(|(at, (n, b, [t, h, c]))| format!("{at:#x} {n}x {b} B {t:x}/{h:x}/{c:x}")).collect();
        tracing::info!(
            "per frame, stretches of title memory the title had written anew when bytes of the card's came for them, which were left \
             out: {n:.1}, {:.2} KiB; the most (there now/before the card/the card's): {}",
            bytes / 1024.0,
            places.join("; ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A piece that came late for a block the title wrote in since: nothing
    /// of it is put, and the card gets back all it wrote there.
    #[test]
    fn a_block_it_wrote_in_is_its_own_whole() {
        let held = vec![1u8; 2 * PAGE];
        let mut now = held.clone();
        now[0x100..0x200].fill(2);
        now[0x1000..0x1010].fill(3);
        // One word is the title's; the rest it left, or wrote the same.
        let mut title = held.clone();
        title[0x100..0x104].fill(9);
        let parts = [(0, 0x180), (0x180, 2 * PAGE)];
        let at = title.as_ptr() as usize;
        // SAFETY: the parts lie inside the three buffers.
        let stays = |touched| unsafe { block_stays(at, now.as_ptr(), held.as_ptr(), &parts, touched) };
        assert_eq!(stays(false), None);
        assert_eq!(stays(true), Some(vec![(0x100, 0x200), (0x1000, 0x1010)]));
    }

    #[test]
    fn what_the_title_wrote_since_stays() {
        let held = vec![1u8; 2 * PAGE];
        let mut now = held.clone();
        now[0x100..0x1800].fill(2);
        // Untouched by the title: nothing is left out.
        let mut h = held.clone();
        keep_all(0x10000, &held, &mut h, &now);
        assert_eq!(h, held);
        // What the card's bytes are there already is no write of its own.
        keep_all(0x10000, &now, &mut h, &now);
        assert_eq!(h, held);
        // Two words of its own, and what lies between; whole blocks.
        let mut title = held.clone();
        title[0x204..0x208].fill(9);
        title[0x7fc] = 9;
        keep_all(0x10000, &title, &mut h, &now);
        assert!(h[0x200..0x800].iter().all(|&b| b == 2));
        assert!(h[..0x200].iter().chain(&h[0x800..]).all(|&b| b == 1));
        // At any address.
        for at in [0x10001, 0x100fe, 0x10ffc] {
            let mut h = held.clone();
            keep_all(at, &title, &mut h, &now);
            assert!((0x204..0x208).chain([0x7fc]).all(|i| h[i] == now[i]), "{at:#x}");
            assert!(h[0x1000..].iter().all(|&b| b == 1), "{at:#x}");
        }
    }

    #[test]
    fn a_note_of_the_title_s_heap_stays() {
        // A block of title memory (its own alignment, as in the title), all
        // of it the card's to write.
        const END: usize = KEPT - NOTE;
        let mut memory = vec![1u8; 2 * KEPT];
        let from = memory.as_ptr().addr().next_multiple_of(KEPT) - memory.as_ptr().addr();
        let title = &mut memory[from..from + KEPT];
        // A page of 0x66a small pieces, the last of its kind.
        title[END..END + 8].fill(0);
        title[END + 8..END + 16].copy_from_slice(&0x9_0418_9c50u64.to_le_bytes());
        title[END + 16..].copy_from_slice(&0x66au64.to_le_bytes());
        let mut now = title.to_vec();
        now[END - 8..END + 4].fill(2);
        let held = title.to_vec();
        let stays = |title: &[u8], now: &[u8], parts: &[(usize, usize)], heap: bool| {
            // SAFETY: arrays of this test's own.
            unsafe { a_note_stays(title.as_ptr().addr(), now.as_ptr(), held.as_ptr(), parts, |whose| heap && whose == 0x9_0418_9c50, String::new) }
        };
        assert!(stays(title, &now, &[(0, KEPT)], true));
        let parts = [(0, 16), (END - 4, END + 16), (END + 20, KEPT)];
        assert!(stays(title, &now, &parts, true));
        // Not of a view, not the card's to write, nothing new of the card's.
        assert!(!stays(title, &now, &[(0, KEPT)], false));
        assert!(!stays(title, &now, &[(0, END - 8)], true));
        // In front of the note only.
        assert!(stays(title, &now, &[(0, END)], true));
        assert!(!stays(title, &held, &[(0, KEPT)], true));
        // The note of another page after it, and what is none.
        title[END + 2] = 0xad;
        title[END] = 0xe8;
        title[END + 1] = 0xff;
        assert!(stays(title, &now, &[(0, KEPT)], true));
        title[END + 1] = 7;
        assert!(!stays(title, &now, &[(0, KEPT)], true));
        for (i, w) in [0u32, 0, 0, 0x7fff, 0x7fff, 0x7fff].iter().enumerate() {
            title[END + 4 * i..END + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
        assert!(!stays(title, &now, &[(0, KEPT)], true));
    }

    #[test]
    fn what_lies_between_the_title_s_writes_stays_too() {
        let title = vec![1u8; 4 * PAGE];
        let (now, mut held) = (vec![2u8; 4 * PAGE], title.clone());
        let at = 0x10000;
        // Four bytes found in one page, two stretches in the next.
        let known = [(0x1010, 0x1014), (0x2010, 0x2014), (0x2320, 0x2324)];
        let parts = [(0, 0x1010), (0x1014, 0x2010), (0x2014, 0x2320), (0x2324, 0x4000)];
        // SAFETY: arrays of this test's own.
        unsafe { keep_between(at, title.as_ptr(), now.as_ptr(), held.as_mut_ptr(), &parts, &known) };
        let left: Vec<usize> = (0..held.len()).filter(|&i| held[i] == 2).collect();
        let expected = (0x1000..0x1100).chain(0x2000..0x2400).filter(|i| known.iter().all(|k| !(k.0..k.1).contains(i)));
        assert_eq!(left, expected.collect::<Vec<usize>>());
        assert_eq!(between(at, &[(0x5010, 0x5014), (0x5f00, 0x6001)]), [(0x5000, 0x6000), (0x6000, 0x6100)]);
    }

    #[test]
    fn a_page_in_place() {
        let (mut title, mut held, mut now) = ([1u8; 512], [1u8; 512], [1u8; 512]);
        now[300] = 7;
        // SAFETY: arrays of this test's own.
        unsafe {
            assert_eq!(keep(title.as_ptr(), now.as_ptr(), held.as_mut_ptr(), 512), None);
            title[296] = 5;
            let (from, to) = keep(title.as_ptr(), now.as_ptr(), held.as_mut_ptr(), 512).unwrap();
            assert!(from <= 296 && to > 300 && (to - from) <= 256 && held[300] == 7);
        }
    }
}
