//! What shaders wrote through one address of a page, where the title shows the page at another one too
//! (`VICTORY_REUSED_PAGES`; on by default, `=0`: as before).
//!
//! The title gives out the memory of a frame's passes again and again, at another address for each use: the pages are
//! the same. What shaders write at one address goes into title memory when their flight lands, and is there at every
//! other address of the page from then on. The host copies of those were told of it, took it and sent it up: over what
//! shaders had written in them since, in flights sent before that one landed. In the store pieces of the characters'
//! skin were a list of screen tiles for a frame (S38): the tiles of the frame before, landed between the submission
//! that made the skin and the one that drew it.
//!
//! So each dword put into title memory is noted for the page's other addresses, with its value. While title memory
//! has that value there, and shaders wrote in the copy at that address in the same flight or a later one, the card has
//! the newer bytes and the dword is left out of what goes up. Not what the title itself copies there ([`title_wrote`]);
//! nor where the copy's shaders wrote before that flight: then the memory is what the flight left in it.
//!
//! Done for copies whose shaders' writes stay on the card (`crate::shadow::Shadow`'s `take_known`). Where they come
//! back, the title's bytes that go in under flights' writes are only counted ([`leave_under`]), and left out with
//! `VICTORY_REUSED_UNDER=1`.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::records::Dwords;
use super::{BLOCK, Bits, KERNEL_PAGE, PageHash};

fn on() -> bool {
    crate::toggled!("VICTORY_REUSED_PAGES")
}

fn under() -> bool {
    crate::asked!("VICTORY_REUSED_UNDER")
}

const DWORDS: usize = KERNEL_PAGE / 4;

/// What was put in at a 4 KiB page through its other addresses.
struct Page {
    set: Dwords,
    /// The values, and those before (title memory has either while a landing is under way).
    is: [u32; DWORDS],
    was: [u32; DWORDS],
    /// The last flight that did.
    flight: u64,
}

type Pages = HashMap<usize, Box<Page>, std::hash::BuildHasherDefault<PageHash>>;

/// By the number of the 4 KiB page.
static PAGES: [Mutex<Option<Pages>>; 64] = [const { Mutex::new(None) }; 64];
/// The most pages in one of them (8 KiB each: 32 MiB in all).
const MOST: usize = 64;

/// The blocks in which shaders write in a host copy: of others nothing is noted.
static WRITTEN: Bits = Bits::new();
/// The blocks something was ever noted for.
static NOTED: Bits = Bits::new();

/// The flight being landed.
static FLIGHT: AtomicU64 = AtomicU64::new(0);

/// Flight `number` is about to land (the first of several that land together).
pub(crate) fn flight(number: u64) {
    FLIGHT.store(number, Relaxed);
}

/// Shaders write in a host copy of title memory `[at, at + len)`.
pub(crate) fn shaders_write(at: usize, len: usize) {
    (at / BLOCK..at.saturating_add(len).div_ceil(BLOCK)).for_each(|block| WRITTEN.set(block));
}

/// Of `len` bytes at title address `at`, all in one 4 KiB page, those of `now` that are not `held`'s are about to be put
/// into title memory: shaders wrote them.
///
/// # Safety
/// `now` and `held` hold `len` bytes.
pub(crate) unsafe fn landing(at: usize, now: *const u8, held: *const u8, len: usize) {
    if len == 0 || !on() {
        return;
    }
    let others: Vec<usize> = super::elsewhere(at, len)
        .into_iter()
        .flat_map(|(_, others)| others)
        .filter(|other| WRITTEN.any(other / BLOCK, other / BLOCK + 1))
        .collect();
    if others.is_empty() {
        return;
    }
    let into = at % KERNEL_PAGE;
    debug_assert!(into + len <= KERNEL_PAGE);
    let (mut new, mut old) = ([0u32; DWORDS], [0u32; DWORDS]);
    // SAFETY: the caller's bytes; both arrays hold a page.
    unsafe {
        std::ptr::copy_nonoverlapping(now, new.as_mut_ptr().cast::<u8>().add(into), len);
        std::ptr::copy_nonoverlapping(held, old.as_mut_ptr().cast::<u8>().add(into), len);
    }
    let mut set = Dwords::default();
    // (Whole dwords.)
    for k in (into.div_ceil(4)..(into + len) / 4).filter(|&k| new[k] != old[k]) {
        set[k / 64] |= 1 << (k % 64);
    }
    if set == Dwords::default() {
        return;
    }
    let flight = FLIGHT.load(Relaxed);
    for other in others {
        NOTED.set(other / BLOCK);
        let page = (other / BLOCK * BLOCK + at % BLOCK) / KERNEL_PAGE;
        let mut pages = PAGES[page % PAGES.len()].lock().unwrap_or_else(|e| e.into_inner());
        let pages = pages.get_or_insert_default();
        if pages.len() >= MOST
            && !pages.contains_key(&page)
            && let Some(oldest) = pages.iter().min_by_key(|(_, noted)| noted.flight).map(|(&page, _)| page)
        {
            pages.remove(&oldest);
            COUNT[GONE].fetch_add(1, Relaxed);
        }
        let noted = pages
            .entry(page)
            .or_insert_with(|| Box::new(Page { set: Dwords::default(), is: [0; DWORDS], was: [0; DWORDS], flight }));
        for k in (0..DWORDS).filter(|k| set[k / 64] >> (k % 64) & 1 != 0) {
            if noted.set[k / 64] >> (k % 64) & 1 == 0 {
                noted.was[k] = new[k];
            } else if noted.is[k] != new[k] {
                noted.was[k] = noted.is[k];
            }
            noted.is[k] = new[k];
        }
        noted.set.iter_mut().zip(set).for_each(|(all, set)| *all |= set);
        noted.flight = noted.flight.max(flight);
        COUNT[PUT].fetch_add(u64::from(set.iter().map(|word| word.count_ones()).sum::<u32>()), Relaxed);
    }
}

/// The title copies into `[at, at + len)`: what is there is its own from now on.
pub(crate) fn title_wrote(at: usize, len: usize) {
    if len == 0 {
        return;
    }
    // (The length may be what the title takes for no end.)
    let end = at.saturating_add(len.min(1 << 30));
    if !NOTED.any(at / BLOCK, end.div_ceil(BLOCK)) {
        return;
    }
    for page in at / KERNEL_PAGE..end.div_ceil(KERNEL_PAGE) {
        if !NOTED.any(page * KERNEL_PAGE / BLOCK, page * KERNEL_PAGE / BLOCK + 1) {
            continue;
        }
        let mut pages = PAGES[page % PAGES.len()].lock().unwrap_or_else(|e| e.into_inner());
        if let Some(noted) = pages.as_mut().and_then(|pages| pages.get_mut(&page)) {
            let start = page * KERNEL_PAGE;
            let mut its = Dwords::default();
            super::records::set(&mut its, at.max(start) - start, end.min(start + KERNEL_PAGE) - start);
            noted.set.iter_mut().zip(its).for_each(|(all, its)| *all &= !its);
        }
    }
}

/// Whether something was ever noted near `at`, a page about to be taken into a copy whose shaders' writes come back.
#[cfg(feature = "diagnostics")]
pub(crate) fn noted(at: usize) -> bool {
    let noted = NOTED.any(at / BLOCK, at / BLOCK + 1);
    LOOKED[usize::from(noted)].fetch_add(1, Relaxed);
    noted
}

/// Pages [`noted`] was asked of since the last frame line: with nothing noted near them, and with something.
#[cfg(feature = "diagnostics")]
static LOOKED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The dwords (of the 4 KiB page `at` lies in) that title memory, whose bytes from `at` on are `title`, has from
/// shaders that wrote them through another address of the page, no later than in flight `last`.
pub(crate) fn theirs(at: usize, title: &[u8], last: u64) -> Option<Dwords> {
    if !NOTED.any(at / BLOCK, at / BLOCK + 1) || !at.is_multiple_of(4) || !on() {
        return None;
    }
    debug_assert!(at % KERNEL_PAGE + title.len() <= KERNEL_PAGE);
    let page = at / KERNEL_PAGE;
    let pages = PAGES[page % PAGES.len()].lock().unwrap_or_else(|e| e.into_inner());
    let noted = pages.as_ref()?.get(&page).filter(|noted| noted.flight <= last)?;
    let mut out = Dwords::default();
    for (k, dword) in (at % KERNEL_PAGE / 4..).zip(title.chunks_exact(4)) {
        let value = u32::from_le_bytes([dword[0], dword[1], dword[2], dword[3]]);
        if noted.set[k / 64] >> (k % 64) & 1 != 0 && (value == noted.is[k] || value == noted.was[k]) {
            out[k / 64] |= 1 << (k % 64);
        }
    }
    (out != Dwords::default()).then_some(out)
}

/// Title memory's bytes `title`, from `at` on, are about to go into a copy (`len` bytes of title memory from `start` on)
/// where shaders of flights in the air may be writing it; `held` is what it had of them. What other addresses' shaders
/// wrote landed before those flights did: it is counted, and with [`under`] `title` is made `held`'s there.
pub(crate) fn leave_under(at: usize, title: &mut [u8], held: &[u8], copy: (u64, u64)) {
    if !NOTED.any(at / BLOCK, (at + title.len()).div_ceil(BLOCK)) {
        return;
    }
    let mut from = 0;
    while from < title.len() {
        let next = (((at + from) / KERNEL_PAGE + 1) * KERNEL_PAGE - at).min(title.len());
        if let Some(theirs) = theirs(at + from, &title[from..next], u64::MAX) {
            let base = (at + from) / KERNEL_PAGE * KERNEL_PAGE;
            let mut dwords = 0;
            for (a, b) in super::records::runs(&theirs) {
                let (a, b) = (base + a - at, base + b - at);
                dwords += (a..b).step_by(4).filter(|&k| title[k..k + 4] != held[k..k + 4]).count() as u64;
                if under() {
                    title[a..b].copy_from_slice(&held[a..b]);
                }
            }
            left(if under() { UNDER } else { WOULD }, dwords, copy);
        }
        from = next;
    }
}

/// Since the last frame line: dwords noted; pages let go of; dwords left out of copies whose shaders' writes stay on
/// the card, left out under flights' writes, sent up there; sent up into copies whose shaders wrote since.
static COUNT: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
const PUT: usize = 0;
const GONE: usize = 1;
pub(crate) const STAYS: usize = 2;
const UNDER: usize = 3;
const WOULD: usize = 4;
#[cfg(feature = "diagnostics")]
pub(crate) const SINCE: usize = 5;

/// Diagnostics: the last four of [`COUNT`], by copy (where it begins, its bytes): times, dwords.
#[cfg(feature = "diagnostics")]
static BY_COPY: Mutex<Option<HashMap<(usize, (u64, u64)), [u64; 2]>>> = Mutex::new(None);

pub(crate) fn left(what: usize, dwords: u64, copy: (u64, u64)) {
    if dwords == 0 {
        return;
    }
    COUNT[what].fetch_add(dwords, Relaxed);
    #[cfg(feature = "diagnostics")]
    {
        let mut by = BY_COPY.lock().unwrap_or_else(|e| e.into_inner());
        let of = by.get_or_insert_with(Default::default).entry((what, copy)).or_default();
        *of = [of[0] + 1, of[1] + dwords];
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = copy;
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    let n: [f64; 6] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed) as f64 / frames);
    let looked = LOOKED.each_ref().map(|n| n.swap(0, Relaxed) as f64 / frames);
    if n.iter().all(|&n| n == 0.0) {
        return;
    }
    let mut by: Vec<_> = BY_COPY.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default().into_iter().collect();
    by.sort_unstable_by_key(|(_, of)| std::cmp::Reverse(of[1]));
    let by: Vec<String> = by
        .iter()
        .take(12)
        .map(|((what, (start, len)), of)| {
            let what = match *what {
                STAYS => "left",
                UNDER => "left under",
                WOULD => "sent under",
                _ => "sent since",
            };
            format!("{what} {start:#x}+{len:#x} {:.2}x {:.0}", of[0] as f64 / frames, of[1] as f64 / frames)
        })
        .collect();
    tracing::info!(
        "per frame, what shaders wrote through another address of a page (VICTORY_REUSED_PAGES): {:.0} dwords noted, {:.1} pages let go of; \
         dwords left out of copies whose shaders' writes stay on the card {:.0}, under flights' writes {:.0}; sent up under flights' \
         writes {:.0}, over what shaders wrote since {:.0} (of {:.0} pages, {:.0} with something noted near); by copy (pages, dwords): {}",
        n[PUT],
        n[GONE],
        n[STAYS],
        n[UNDER],
        n[WOULD],
        n[SINCE],
        looked[0] + looked[1],
        looked[1],
        by.join(", ")
    );
}

#[cfg(test)]
mod tests {
    use super::super::tests::{drop_views, two_views};
    use super::*;
    use crate::shadow::Shadow;

    /// Puts `now` where it is not `held` into title memory at `at`, as a landing of `number` does.
    fn land(number: u64, at: usize, now: &[u8], held: &mut [u8]) {
        flight(number);
        let mut notes = crate::land::Notes::default();
        // SAFETY: this test's bytes, in one block.
        unsafe {
            crate::land::piece(at, now.as_ptr(), held.as_mut_ptr(), &[(0, now.len())], &[], true, &mut notes, std::ptr::null());
        }
        notes.flush();
    }

    /// What a flight's shaders wrote at one address stays out of the copy at another whose shaders wrote since, and is
    /// sent into it if they did not; and what the title copies there is sent.
    #[test]
    fn what_landed_at_another_address_is_not_sent_over_newer_writes() {
        super::super::records::ON_IN_TEST.set(true);
        let (section, one, two) = two_views(BLOCK);
        let mut cpu = vec![0u8; BLOCK];
        let copy = Shadow::unbacked(two as u64, cpu.as_mut_ptr(), BLOCK as u64, true);
        copy.shaders_wrote_for_test(7);
        copy.update(two, BLOCK);
        copy.take_dirty();
        let (page, mut held) = (one + 3 * KERNEL_PAGE, vec![0u8; 256]);
        // Flight 5 landed after flight 7 was sent.
        land(5, page, &[1; 256], &mut held);
        copy.update(two, BLOCK);
        assert_eq!(copy.take_dirty(), [], "flight 7's shaders wrote there since");
        // SAFETY: the views' own memory.
        let title = unsafe { ((two + 3 * KERNEL_PAGE) as *const [u8; 256]).read_volatile() };
        assert_eq!(title, [1; 256], "title memory has them");
        // The same bytes again, and others beside them.
        land(6, page, &[[1; 128], [2; 128]].concat(), &mut held);
        copy.update(two, BLOCK);
        assert_eq!(copy.take_dirty(), []);
        // The title's own copy into some of them.
        let at = two + 3 * KERNEL_PAGE + 64;
        super::super::records::title(at, 16);
        // SAFETY: as above.
        unsafe { (at as *mut [u8; 16]).write([2; 16]) };
        super::super::records::title(at, 16);
        super::super::wrote(at, 16);
        copy.update(two, BLOCK);
        // (Its write opened the block, whose other pages count as written: they go up whole.)
        let page_of = |r: &(usize, usize)| r.0 / KERNEL_PAGE <= 3 && 3 < r.1.div_ceil(KERNEL_PAGE);
        let sent: Vec<(usize, usize)> = copy.take_dirty().into_iter().filter(page_of).collect();
        assert_eq!(sent, [(3 * KERNEL_PAGE + 64, 3 * KERNEL_PAGE + 80)]);
        // A flight sent after the last whose shaders wrote in the copy.
        land(8, page, &[[1; 128], [3; 128]].concat(), &mut held);
        copy.update(two, BLOCK);
        assert!(copy.take_dirty().iter().any(|r| r.0 <= 3 * KERNEL_PAGE + 128 && 3 * KERNEL_PAGE + 256 <= r.1), "flight 8 wrote it last");
        super::super::records::ON_IN_TEST.set(false);
        drop_views(section, &[one, two], BLOCK);
    }

    /// The oldest pages are let go of, and no more are kept than may be.
    #[test]
    fn no_more_pages_are_kept_than_may_be() {
        const BLOCKS: usize = 2 * MOST * 64 / 16;
        let (section, one, two) = two_views(BLOCKS * BLOCK);
        shaders_write(two, BLOCKS * BLOCK);
        for page in 0..BLOCKS * 16 {
            flight(page as u64);
            // SAFETY: the arrays' own bytes.
            unsafe { landing(one + page * KERNEL_PAGE, [1u8; 4].as_ptr(), [0u8; 4].as_ptr(), 4) };
        }
        let one_dword = |page: usize| theirs(two + page * KERNEL_PAGE, &[1, 1, 1, 1], u64::MAX).is_some();
        assert!((BLOCKS * 8..BLOCKS * 16).all(one_dword) && !(0..BLOCKS * 8).any(one_dword));
        assert!(theirs(two + BLOCKS * 12 * KERNEL_PAGE, &[2, 1, 1, 1], u64::MAX).is_none(), "another value");
        drop_views(section, &[one, two], BLOCKS * BLOCK);
    }
}
