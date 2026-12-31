//! Which bytes of title memory the title's copies wrote, and which we did,
//! where shaders write what stays on the card (`VICTORY_COPY_RECORDS=1`; off
//! by default).
//!
//! In write-combined memory what shaders write is not put into title memory
//! (`VICTORY_WC_NO_BACK`), and of the title's own writes the kernel tells the
//! 4 KiB page, not the bytes. Sent whole, the page's other bytes, old ones in
//! title memory, go over what shaders wrote there: for a frame a face had a
//! hole, a door was not there (S35). Sent as far as title memory differs from
//! what was sent last, what the title wrote again as it was before stays out,
//! and a shader's bytes from another use of the memory stand in its place:
//! for a frame a quad had some other object's textures.
//!
//! The title fills such memory with `memcpy`, which is ours
//! (`crate::titlewrite`): the bytes of each copy are noted here, and those of
//! our own writes (what shaders wrote elsewhere, landed). Where all of a
//! 4 KiB page's bytes that changed are in notes, the notes are all that was
//! written: what the title copied goes up, as it is, and what we changed
//! ([`crate::shadow::Shadow`]'s `take_known`). Else the page goes up whole, as
//! before.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::{BLOCK, Bits, KERNEL_PAGE, PARTS, PageHash};

pub(crate) fn on() -> bool {
    #[cfg(test)]
    if ON_IN_TEST.get() {
        return true;
    }
    crate::asked!("VICTORY_COPY_RECORDS")
}

#[cfg(test)]
thread_local! {
    pub(crate) static ON_IN_TEST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A bit for each dword of a 4 KiB page.
pub(crate) type Dwords = [u64; KERNEL_PAGE / 4 / 64];

/// Sets the bits of the dwords that hold bytes of `[from, to)`.
pub(crate) fn set(bits: &mut Dwords, from: usize, to: usize) {
    let (first, last) = (from / 4, to.min(KERNEL_PAGE).div_ceil(4));
    for word in first / 64..last.div_ceil(64) {
        let (a, b) = (first.max(word * 64) - word * 64, last.min(word * 64 + 64) - word * 64);
        if a < b {
            bits[word] |= u64::MAX >> (64 - (b - a)) << a;
        }
    }
}

/// The runs of bits set, as bytes `[from, to)` of the page.
pub(crate) fn runs(bits: &Dwords) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (word, &all) in bits.iter().enumerate() {
        let mut left = all;
        while left != 0 {
            let first = left.trailing_zeros() as usize;
            let n = (!(left >> first)).trailing_zeros() as usize;
            let (from, to) = ((word * 64 + first) * 4, (word * 64 + first + n) * 4);
            match out.last_mut() {
                Some(last) if last.1 == from => last.1 = to,
                _ => out.push((from, to)),
            }
            left &= if first + n >= 64 { 0 } else { u64::MAX << (first + n) };
        }
    }
    out
}

/// The blocks in which shaders write what stays on the card: of others nothing
/// is noted.
static WANTED: Bits = Bits::new();

pub(crate) fn want(at: usize, len: usize) {
    (at / BLOCK..at.saturating_add(len).div_ceil(BLOCK)).for_each(|block| WANTED.set(block));
}

fn wanted(block: usize) -> bool {
    WANTED.any(block, block + 1)
}

/// [`wanted`], of the block or of another view of its page.
pub(super) fn wanted_anywhere(block: usize) -> bool {
    wanted(block) || crate::inplace::pages_of(block * BLOCK).iter().any(|page| wanted(page / BLOCK))
}

/// Bytes `[from, to)` of a page, written when `last` was the last asking.
#[derive(Clone, Copy)]
struct Note {
    from: u16,
    to: u16,
    ours: bool,
    last: u64,
}

#[derive(Default)]
struct Page {
    notes: Vec<Note>,
    /// The newest note let go of.
    dropped: u64,
}

/// The most notes of a page.
const MOST: usize = 128;

impl Page {
    fn note(&mut self, new: Note) {
        // One behind another, as a buffer is filled, or in one that is there
        // (within one asking: what was written before it may have been taken
        // since); or the same again.
        if let Some(last) = self.notes.last_mut()
            && (last.ours, last.last) == (new.ours, new.last)
            && (last.from..=last.to).contains(&new.from)
        {
            last.to = last.to.max(new.to);
            return;
        }
        if let Some(same) = self.notes.iter_mut().find(|n| (n.from, n.to, n.ours) == (new.from, new.to, new.ours)) {
            same.last = same.last.max(new.last);
            return;
        }
        if self.notes.len() == MOST {
            self.notes.sort_unstable_by_key(|n| n.last);
            self.dropped = self.dropped.max(self.notes[MOST / 2 - 1].last);
            self.notes.drain(..MOST / 2);
        }
        self.notes.push(new);
    }

    /// What was written since asking `taken`, by the title's copies and by
    /// us. `None`: not all of it is known any more.
    fn since(&self, taken: u64) -> Option<[Dwords; 2]> {
        if self.dropped >= taken {
            return None;
        }
        let mut all = [Dwords::default(); 2];
        for note in self.notes.iter().filter(|n| n.last >= taken) {
            set(&mut all[usize::from(note.ours)], usize::from(note.from), usize::from(note.to));
        }
        Some(all)
    }
}

type Pages = HashMap<usize, Page, std::hash::BuildHasherDefault<PageHash>>;

/// By the number of the 4 KiB page.
static PAGES: [Mutex<Option<Pages>>; 64] = [const { Mutex::new(None) }; 64];

fn note(at: usize, len: usize, ours: bool) {
    let last = super::last_asking();
    let (mut from, end) = (at, at.saturating_add(len));
    while from < end {
        let page = from / KERNEL_PAGE;
        let next = ((page + 1) * KERNEL_PAGE).min(end);
        if wanted(page / PARTS) {
            let note = Note { from: (from % KERNEL_PAGE) as u16, to: (next - page * KERNEL_PAGE) as u16, ours, last };
            let mut pages = PAGES[page % PAGES.len()].lock().unwrap_or_else(|e| e.into_inner());
            pages.get_or_insert_default().entry(page).or_default().note(note);
            COUNT[usize::from(ours)].fetch_add(1, Relaxed);
        }
        from = next;
    }
}

/// A copy of the title's writes `[at, at + len)`: said before it does and
/// when it has (an asking in between was told of the page, and has to know
/// why).
pub(crate) fn title(at: usize, len: usize) {
    super::reused::title_wrote(at, len);
    if len == 0 || !on() {
        return;
    }
    // (The length may be what the title takes for no end.)
    let len = len.min(1 << 30);
    note(at, len, false);
    if super::known_views(at / BLOCK, (at + len - 1) / BLOCK + 1) {
        for (page, others) in super::elsewhere(at, len) {
            let (from, to) = (at.max(page), (at + len).min(page + BLOCK));
            others.iter().for_each(|other| note(other + from - page, to - from, false));
        }
    }
}

/// We write `[at, at + len)`.
pub(crate) fn ours(at: usize, len: usize) {
    if len != 0 && on() {
        note(at, len, true);
    }
}

/// The dwords of 4 KiB page `page` written since asking `taken`: by the
/// title's copies, and by us. `None`: not all are known.
pub(crate) fn since(page: usize, taken: u64) -> Option<[Dwords; 2]> {
    let pages = PAGES[page % PAGES.len()].lock().unwrap_or_else(|e| e.into_inner());
    match pages.as_ref().and_then(|all| all.get(&page)) {
        Some(notes) => notes.since(taken),
        None => Some(Default::default()),
    }
}

/// How a page that was told as written went up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Went {
    /// The bytes that are in notes.
    Known,
    /// Whole: bytes of it changed that are in no note.
    Changed,
    /// Whole: nothing of it changed, and there is no note.
    Unsaid,
}

/// Since the last frame line: notes of the title's copies, of ours; pages
/// taken, by [`Went`]; bytes of theirs, and bytes sent.
static COUNT: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

/// Diagnostics: the pages of [`Went::Changed`] and [`Went::Unsaid`] by copy
/// (where it begins, its bytes), and the first of them.
#[cfg(feature = "diagnostics")]
static WHOLE: Mutex<Option<HashMap<(u64, u64), ([u64; 2], usize)>>> = Mutex::new(None);

/// `at`, of the copy `copy` (where it begins, its bytes), of `bytes`.
pub(crate) fn went(how: Went, at: usize, bytes: usize, sent: usize, copy: (u64, u64)) {
    #[cfg(feature = "diagnostics")]
    if how != Went::Known {
        let mut whole = WHOLE.lock().unwrap_or_else(|e| e.into_inner());
        whole.get_or_insert_with(Default::default).entry(copy).or_insert(([0; 2], at)).0[how as usize - 1] += 1;
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = (at, copy);
    COUNT[2 + how as usize].fetch_add(1, Relaxed);
    COUNT[5].fetch_add(bytes as u64, Relaxed);
    COUNT[6].fetch_add(sent as u64, Relaxed);
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    super::reused::log(frames);
    let n: [f64; 7] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed) as f64 / frames);
    if n.iter().any(|&n| n > 0.0) {
        tracing::info!(
            "per frame, where what shaders write stays on the card (VICTORY_COPY_RECORDS): {:.0} notes of the title's copies, {:.0} of \
             our writes; pages of 4 KiB told as written: {:.0} of known bytes, {:.0} whole for other changes, {:.0} whole with nothing \
             changed or noted; {:.2} MB, {:.2} MB sent",
            n[0],
            n[1],
            n[2],
            n[3],
            n[4],
            n[5] / 1048576.0,
            n[6] / 1048576.0
        );
        let mut whole: Vec<_> = WHOLE.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default().into_iter().collect();
        whole.sort_unstable_by_key(|(_, (pages, _))| std::cmp::Reverse(pages[0] + pages[1]));
        let whole: Vec<String> = whole
            .iter()
            .take(10)
            .map(|((start, len), (pages, first))| {
                let [changed, unsaid] = pages.map(|n| n as f64 / frames);
                format!("{start:#x}+{len:#x} {changed:.1} and {unsaid:.1} (first {first:#x})")
            })
            .collect();
        if !whole.is_empty() {
            tracing::info!("those pages sent whole, by copy (for other changes, and with nothing changed): {}", whole.join(", "));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dwords_of_bytes_and_back() {
        let mut bits = Dwords::default();
        set(&mut bits, 5, 6);
        assert_eq!(runs(&bits), [(4, 8)]);
        set(&mut bits, 8, 16);
        set(&mut bits, 250, 260);
        set(&mut bits, 4092, 4096);
        assert_eq!(runs(&bits), [(4, 16), (248, 260), (4092, 4096)]);
        set(&mut bits, 0, 4096);
        assert_eq!(runs(&bits), [(0, 4096)]);
        assert_eq!(bits, [u64::MAX; 16]);
        let mut none = Dwords::default();
        set(&mut none, 8, 8);
        assert!(runs(&none).is_empty());
    }

    #[test]
    fn notes_of_a_page() {
        let mut page = Page::default();
        let of = |page: &Page, taken: u64| page.since(taken).map(|all| all.map(|bits| runs(&bits)));
        assert_eq!(of(&page, 3), Some([vec![], vec![]]));
        page.note(Note { from: 0, to: 64, ours: false, last: 5 });
        page.note(Note { from: 64, to: 128, ours: false, last: 6 });
        page.note(Note { from: 512, to: 516, ours: true, last: 6 });
        assert_eq!(of(&page, 5), Some([vec![(0, 128)], vec![(512, 516)]]));
        assert_eq!(of(&page, 6), Some([vec![(64, 128)], vec![(512, 516)]]), "what was written before that asking may have been taken");
        assert_eq!(of(&page, 7), Some([vec![], vec![]]), "before that asking");
        // The same again.
        page.note(Note { from: 512, to: 516, ours: true, last: 9 });
        assert_eq!(of(&page, 7), Some([vec![], vec![(512, 516)]]));
        for k in 0..MOST as u16 {
            page.note(Note { from: 1024 + 8 * k, to: 1028 + 8 * k, ours: false, last: 20 + u64::from(k) });
        }
        assert!(page.notes.len() <= MOST);
        assert_eq!(of(&page, 9), None, "the oldest are let go of");
        assert!(of(&page, 20 + MOST as u64 - 1).is_some_and(|all| all[0] == [(1024 + 8 * (MOST - 1), 1028 + 8 * (MOST - 1))]));
    }
}
