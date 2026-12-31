//! Slots of the title's heaps it wrote while the card still runs what it was
//! told early that the card had done (`crate::ahead`): they show what they
//! showed until that has landed (`VICTORY_SLOTS_LATER`, on; 0: they show the
//! title's writes at once, as before).
//!
//! The title gives a slot out anew when the card is done with the frames that
//! used it. Told of one early, it writes the slot while shaders of that frame
//! still pick it by index, and they find another object's texture there, or
//! none. (Slots read through a table have a rule of their own:
//! `super::show_later`.) A shader that takes the bytes of a texture's
//! descriptor for a buffer's likely reads at an address that is nobody's, and
//! the card stops: with the title told early and this off, the RX 580 was lost
//! in 11 of 11 passes made to provoke it on 2026-12-26 (44 to 110 s each), with
//! it in 1 of 9 of 180 s, and in none of 12 without the telling.
//!
//! What a slot has to wait for is what the title had been told of when it
//! wrote the slot ([`Later::written`]), not when one of our passes gets to it:
//! lists recorded and records copied before the next telling are brought to
//! the card after it. Records the title copies into its heap as bytes are
//! found by the pages it wrote in: those written before it was told are put
//! aside as it is told, with what they held (`super::telling`), and the
//! records of the others, and those that changed since, are of after it
//! ([`apart`]). Whatever makes a descriptor for such a slot, it stands in
//! a heap the card does not see until then, and goes into the title's before
//! the next submission is made ready ([`Later::show`]): all that the title
//! submits after the telling is held back until the landing. The thread that
//! lands submissions does most of it ([`at_landing`]).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Mutex, MutexGuard, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;

use crate::host::host;

pub(super) fn on() -> bool {
    crate::toggled!("VICTORY_SLOTS_LATER")
}

/// Whether a draw that finds in a slot what the title wrote after it was told
/// early, which no pass of ours has seen yet, has the slot wait as well
/// (`VICTORY_SLOTS_FOUND`, on; 0: it shows at once, under what still runs).
pub(super) fn found() -> bool {
    crate::toggled!("VICTORY_SLOTS_FOUND")
}

/// Whether a slot the title copied a record into that waits for a draw shows
/// nothing until then if what it shows is a buffer and the record a texture's,
/// or the other way round (`VICTORY_SLOTS_KIND`, on; 0: it goes on showing it).
/// A shader that picks the slot by index meanwhile takes the bytes of the one
/// for the other's, as with what is told of above, and with no telling at all:
/// 840 slots a frame showed so for four frames (run lpr1, 2026-12-26).
pub(super) fn by_kind() -> bool {
    crate::toggled!("VICTORY_SLOTS_KIND")
}

/// Whether the thread that lands submissions shows what waited for them, as
/// soon as they have (`VICTORY_SHOW_AT_LANDING`, on; 0: the submitting thread
/// does, before the next submission: 3.9 ms a frame of it in the 40 minutes of
/// lim3-k, 2026-12-27). The submitting thread looks either way, and finds what
/// was put off meanwhile.
pub(super) fn at_landing() -> bool {
    crate::toggled!("VICTORY_SHOW_AT_LANDING")
}

/// The words beside the heap that shaders read for a slot: a buffer view's
/// element stride, and its address.
pub(super) type Words = [u32; 3];

const PARTS: u32 = 16;
/// Descriptors that can wait at a time.
const PLACES: u32 = 1 << 16;

/// The slots whose number has the same lowest bits.
#[derive(Default)]
struct Part {
    /// By slot of the heap: the place its descriptor waits at, and the
    /// submission that has to land.
    slots: HashMap<u32, (u32, u64), Quick>,
    /// Places given back, and how many were ever given out.
    free: Vec<u32>,
    given: u32,
    words: HashMap<u32, (Words, u64), Quick>,
}

type Quick = std::hash::BuildHasherDefault<crate::host::AddressHash>;

impl Part {
    /// A place for the descriptor of slot `to` until `flight` has landed: its
    /// own if one waits there already. `None`: all are taken.
    fn place(&mut self, to: u32, flight: u64) -> Option<u32> {
        if let Some((place, until)) = self.slots.get_mut(&to) {
            *until = flight.max(*until);
            return Some(*place);
        }
        let place = self.free.pop().or_else(|| {
            (self.given < PLACES / PARTS).then(|| {
                self.given += 1;
                self.given - 1
            })
        })?;
        self.slots.insert(to, (place, flight));
        Some(place)
    }

    /// Nothing waits for slot `to` any more.
    fn forget(&mut self, to: u32) -> bool {
        let was = self.slots.remove(&to);
        self.free.extend(was.map(|was| was.0));
        was.is_some()
    }

    /// The slots that waited for submissions up to `landed`, with their
    /// places, and the words; each in the order of the slots.
    fn due(&mut self, landed: u64) -> (Vec<(u32, u32)>, Vec<(u32, Words)>) {
        let mut slots: Vec<(u32, u32)> = self.slots.extract_if(|_, s| s.1 <= landed).map(|(to, s)| (to, s.0)).collect();
        slots.sort_unstable();
        self.free.extend(slots.iter().map(|s| s.1));
        let mut words: Vec<(u32, Words)> = self.words.extract_if(|_, w| w.1 <= landed).map(|(index, w)| (index, w.0)).collect();
        words.sort_unstable_by_key(|w| w.0);
        (slots, words)
    }
}

pub(super) struct Later {
    /// By title slot: the submission of which the title had been told early,
    /// not landed then, when it wrote the slot last.
    wrote: Vec<AtomicU64>,
    sampler: bool,
    heap: OnceLock<Option<(ID3D12DescriptorHeap, usize, u32)>>,
    parts: [Mutex<Part>; PARTS as usize],
    /// How many wait, and the first submission one waits for (or one before
    /// it; `u64::MAX`: none).
    n: AtomicUsize,
    first: AtomicU64,
    /// The landing up to which slots were shown last ([`Later::show`]).
    shown: AtomicU64,
    /// Held while slots are shown: who comes after finds all of it done.
    turn: Mutex<()>,
}

// SAFETY: descriptor heaps are free-threaded; a place is written and read
// under its part's lock.
unsafe impl Send for Later {}
// SAFETY: as above.
unsafe impl Sync for Later {}

/// Since the last frame line: slots the title wrote after it was told early;
/// descriptors that waited; words that did; no place for one; bytes of its
/// heaps written both before and after it was told.
static COUNT: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// Diagnostics: slots that showed something and got another record while what
/// the title was told of early had not landed, since the last frame line: put
/// off; at once, for a draw; at once, for something else. Each: another view of
/// the same kind, and one of another kind (a buffer's where a texture's was).
#[cfg(feature = "diagnostics")]
static UNDER: [[AtomicU64; 2]; 3] = [const { [const { AtomicU64::new(0) }; 2] }; 3];

/// Diagnostics: records that waited some frames for a draw's table and none
/// came, so that a shader may have picked their slot by index meanwhile; and
/// those whose slot showed a view of another kind all that time.
#[cfg(feature = "diagnostics")]
pub(super) static WAITED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Diagnostics: slots a draw found with another record while what the title
/// was told of early had not landed, that no pass had seen: written after it
/// was told ([`found`]), and before.
#[cfg(feature = "diagnostics")]
pub(super) static FOUND: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Diagnostics: slots that show nothing for [`by_kind`].
#[cfg(feature = "diagnostics")]
pub(super) static KINDS: AtomicU64 = AtomicU64::new(0);

/// Diagnostics: nanoseconds spent in [`Later::show`] by the submitting thread,
/// and by the one that lands submissions.
#[cfg(feature = "diagnostics")]
pub(super) static SHOWING: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Diagnostics: counts such a slot ([`UNDER`]).
#[cfg(feature = "diagnostics")]
pub(super) fn changed_under(put_off: bool, for_draw: bool, other_kind: bool) {
    let how = if put_off { 0 } else if for_draw { 1 } else { 2 };
    UNDER[how][usize::from(other_kind)].fetch_add(1, Relaxed);
}

/// When the title wrote in a range of its heap: before it was told of a frame
/// early, after that, or both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Before,
    After,
    Both,
}

/// The ranges of `before` and `now`, in order and apart from one another, each
/// with whose it is.
pub(super) fn apart(before: &[(usize, usize)], now: &[(usize, usize)]) -> Vec<(usize, usize, Side)> {
    let mut ends: Vec<(usize, i32, i32)> = Vec::with_capacity(2 * (before.len() + now.len()));
    before.iter().for_each(|&(from, to)| ends.extend([(from, 1, 0), (to, -1, 0)]));
    now.iter().for_each(|&(from, to)| ends.extend([(from, 0, 1), (to, 0, -1)]));
    ends.sort_unstable();
    let mut out: Vec<(usize, usize, Side)> = Vec::new();
    let (mut b, mut n, mut last) = (0, 0, 0);
    for (at, of_before, of_now) in ends {
        if at > last && b + n > 0 {
            if b > 0 && n > 0 {
                COUNT[4].fetch_add((at - last) as u64, Relaxed);
            }
            let side = match (b > 0, n > 0) {
                (true, true) => Side::Both,
                (true, false) => Side::Before,
                _ => Side::After,
            };
            match out.last_mut() {
                Some((_, to, last_side)) if *to == last && *last_side == side => *to = at,
                _ => out.push((last, at, side)),
            }
        }
        (b, n, last) = (b + of_before, n + of_now, at);
    }
    out
}

impl Later {
    pub(super) fn new(sampler: bool, count: u32) -> Self {
        Later {
            wrote: (0..count).map(|_| AtomicU64::new(0)).collect(),
            sampler,
            heap: OnceLock::new(),
            parts: Default::default(),
            n: AtomicUsize::new(0),
            first: AtomicU64::new(u64::MAX),
            shown: AtomicU64::new(0),
            turn: Mutex::new(()),
        }
    }

    fn part(&self, index: u32) -> MutexGuard<'_, Part> {
        self.parts[(index % PARTS) as usize].lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The title is about to write slots `slots`; `behind`: what it was told
    /// of early and has not landed.
    pub(super) fn written(&self, slots: std::ops::Range<u32>, behind: u64) {
        for wrote in self.wrote.get(slots.start as usize..slots.end.min(self.wrote.len() as u32) as usize).into_iter().flatten() {
            wrote.store(behind, Release);
            COUNT[0].fetch_add(1, Relaxed);
        }
    }

    /// Slot `index` shows nothing any more for what the title wrote in slot
    /// `by`.
    pub(super) fn as_written(&self, index: u32, by: u32) {
        if let (Some(wrote), Some(by)) = (self.wrote.get(index as usize), self.wrote.get(by as usize)) {
            let by = by.load(Acquire);
            if by > wrote.load(Acquire) {
                wrote.fetch_max(by, AcqRel);
            }
        }
    }

    /// What has to land before slot `index` shows what the title wrote there.
    pub(super) fn waits(&self, index: u32) -> Option<u64> {
        let wrote = self.wrote.get(index as usize)?.load(Acquire);
        (wrote != 0 && wrote > crate::host::landed()).then_some(wrote)
    }

    fn heap(&self) -> Option<(usize, u32)> {
        let made = self.heap.get_or_init(|| {
            let host = host()?;
            let kind = if self.sampler { D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER } else { D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV };
            let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: PLACES, ..Default::default() };
            // SAFETY: plain heap creation.
            let heap: ID3D12DescriptorHeap = unsafe { host.device.CreateDescriptorHeap(&desc) }
                .inspect_err(|e| tracing::warn!(error = %e, "no heap for descriptors to wait in: slots show at once what the title writes"))
                .ok()?;
            // SAFETY: a live heap; plain queries.
            let (start, step) = unsafe { (heap.GetCPUDescriptorHandleForHeapStart().ptr, host.device.GetDescriptorHandleIncrementSize(kind)) };
            Some((heap, start, step))
        });
        made.as_ref().map(|(_, start, step)| (*start, *step))
    }

    fn at(heap: (usize, u32), part: u32, place: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: heap.0 + ((part * (PLACES / PARTS) + place) * heap.1) as usize }
    }

    /// A descriptor was made for slot `to` of the heap, which is title slot
    /// `index` or belongs to it: whether it waits (`copy` puts it into the
    /// given place then). Under the title slot's lock.
    pub(super) fn put(&self, index: u32, to: u32, copy: impl FnOnce(D3D12_CPU_DESCRIPTOR_HANDLE)) -> bool {
        let waits = if on() { self.waits(index) } else { None };
        if waits.is_none() && self.n.load(Acquire) == 0 {
            return false;
        }
        let Some(flight) = waits else {
            if self.part(to).forget(to) {
                self.n.fetch_sub(1, AcqRel);
            }
            return false;
        };
        let Some(heap) = self.heap() else { return false };
        let mut part = self.part(to);
        let new = !part.slots.contains_key(&to);
        let Some(place) = part.place(to, flight) else {
            COUNT[3].fetch_add(1, Relaxed);
            return false;
        };
        copy(Self::at(heap, to % PARTS, place));
        self.first.fetch_min(flight, AcqRel);
        if new {
            self.n.fetch_add(1, AcqRel);
        }
        COUNT[1].fetch_add(1, Relaxed);
        true
    }

    /// The same of the words of title slot `index`.
    pub(super) fn words(&self, index: u32, words: Words) -> bool {
        let waits = if on() { self.waits(index) } else { None };
        if waits.is_none() && self.n.load(Acquire) == 0 {
            return false;
        }
        let mut part = self.part(index);
        let Some(flight) = waits else {
            if part.words.remove(&index).is_some() {
                self.n.fetch_sub(1, AcqRel);
            }
            return false;
        };
        self.first.fetch_min(flight, AcqRel);
        if part.words.insert(index, (words, flight)).is_none() {
            self.n.fetch_add(1, AcqRel);
        }
        COUNT[2].fetch_add(1, Relaxed);
        true
    }

    /// What waited for submissions up to `landed` is shown: `copy` brings
    /// descriptors to their slots, `write` a title slot's words.
    ///
    /// All of a part in one call: 27,000 a frame one by one were 7 ms of the
    /// submitting thread (2026-12-26, pass pro2).
    ///
    /// What waits is counted off, and the landing said to be shown, only when
    /// the slots show it: with none counted a slot is written at once
    /// ([`Later::put`]), and one still on its way would come over that.
    pub(super) fn show(&self, landed: u64, mut copy: impl FnMut(&[u32], &[D3D12_CPU_DESCRIPTOR_HANDLE]), mut write: impl FnMut(u32, Words)) {
        let _turn = self.turn.lock().unwrap_or_else(|e| e.into_inner());
        if self.n.load(Acquire) == 0 || self.first.load(Acquire) > landed {
            self.shown.fetch_max(landed, AcqRel);
            return;
        }
        // (Before the parts are looked at: what is put into one meanwhile
        // says so again, or is found there.)
        self.first.store(u64::MAX, Release);
        for k in 0..PARTS {
            // (Held until they are shown: one made meanwhile comes after.)
            let mut part = self.part(k);
            let (slots, words) = part.due(landed);
            let left = part.slots.values().map(|s| s.1).chain(part.words.values().map(|w| w.1)).min();
            self.first.fetch_min(left.unwrap_or(u64::MAX), AcqRel);
            let done = slots.len() + words.len();
            if let Some(heap) = self.heap.get().and_then(Option::as_ref).map(|h| (h.1, h.2)) {
                let (to, from): (Vec<u32>, Vec<D3D12_CPU_DESCRIPTOR_HANDLE>) =
                    slots.into_iter().map(|(to, place)| (to, Self::at(heap, k, place))).unzip();
                if !to.is_empty() {
                    copy(&to, &from);
                }
            }
            words.into_iter().for_each(|(index, words)| write(index, words));
            self.n.fetch_sub(done, AcqRel);
        }
        self.shown.fetch_max(landed, AcqRel);
    }

    /// Whether title slot `index` may still show something else than what was
    /// made for it: what it waits for had not landed when slots were shown
    /// last.
    pub(super) fn may_wait(&self, index: u32) -> bool {
        self.n.load(Acquire) != 0 && self.wrote.get(index as usize).is_some_and(|w| w.load(Acquire) > self.shown.load(Acquire))
    }

    #[cfg(test)]
    pub(super) fn holds(&self, to: u32) -> bool {
        self.part(to).slots.contains_key(&to)
    }

    /// Title slot `index` and those that belong to it (`all`) show what waits
    /// for them, whatever has landed. Whether something did.
    pub(super) fn show_slot(&self, index: u32, all: &[u32], mut copy: impl FnMut(u32, D3D12_CPU_DESCRIPTOR_HANDLE), write: impl FnOnce(Words)) -> bool {
        let mut waited = false;
        let heap = self.heap.get().and_then(Option::as_ref).map(|h| (h.1, h.2));
        for &to in all {
            // (Held until it is shown: one made meanwhile comes after.)
            let mut part = self.part(to);
            if let (Some(heap), Some((place, _))) = (heap, part.slots.get(&to).copied()) {
                copy(to, Self::at(heap, to % PARTS, place));
                part.forget(to);
                self.n.fetch_sub(1, AcqRel);
                waited = true;
            }
        }
        let mut part = self.part(index);
        if let Some((words, _)) = part.words.remove(&index) {
            write(words);
            self.n.fetch_sub(1, AcqRel);
            waited = true;
        }
        waited
    }
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    let [wrote, slots, words, full, both] = [0, 1, 2, 3, 4].map(|i| COUNT[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    let under: [[f64; 2]; 3] = [0, 1, 2].map(|how| [0, 1].map(|kind| UNDER[how][kind].swap(0, Relaxed) as f64 / frames.max(1e-9)));
    let [showing, landing] = [0, 1].map(|i| SHOWING[i].swap(0, Relaxed) as f64 / 1e6 / frames.max(1e-9));
    let waited = [0, 1].map(|i| WAITED[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    let [after, before] = [0, 1].map(|i| FOUND[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    let kinds = KINDS.swap(0, Relaxed) as f64 / frames.max(1e-9);
    if after + before + kinds > 0.0 {
        tracing::info!(
            "per frame, slots a draw found written after the title was told early, seen by no pass (VICTORY_SLOTS_FOUND) \
             {after:.1}, and before that {before:.1}; slots that show nothing, a texture's record waiting where a buffer showed \
             or the other way round (VICTORY_SLOTS_KIND) {kinds:.1}"
        );
    }
    if under.iter().flatten().any(|n| *n > 0.0) {
        tracing::info!(
            "per frame, slots that showed something and got another record before what the title was told of early had landed \
             (of these, a view of another kind): put off {:.1} ({:.1}); at once for a draw {:.1} ({:.1}); at once for something \
             else {:.1} ({:.1}); showing those put off {showing:.2} ms of the submitting thread and {landing:.2} of the one that \
             lands (VICTORY_SHOW_AT_LANDING); slots made some frames after \
             the title wrote them, no draw's table having come {:.1}, of them showing a view of another kind until then {:.1}",
            under[0][0] + under[0][1],
            under[0][1],
            under[1][0] + under[1][1],
            under[1][1],
            under[2][0] + under[2][1],
            under[2][1],
            waited[0],
            waited[1]
        );
    }
    if wrote + slots + words + full > 0.0 {
        tracing::info!(
            "per frame, slots the title wrote after it was told of a frame early (VICTORY_SLOTS_LATER): {wrote:.1}; descriptors made \
             for such slots shown after the landing {slots:.1}, words beside them {words:.1}, at once for want of room {full:.1}; \
             {:.1} KB of its heaps written both before and after that",
            both / 1024.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_waits_for_its_landing() {
        let mut part = Part::default();
        let first = part.place(32, 7);
        assert_eq!(first, Some(0));
        assert_eq!(part.place(48, 8), Some(1));
        assert_eq!(part.place(32, 7), first, "made again: in the same place");
        part.words.insert(16, ([4, 0, 1], 8));
        assert_eq!(part.due(6), (vec![], vec![]));
        assert_eq!(part.due(7), (vec![(32, 0)], vec![]));
        assert!(part.forget(48), "made at once since");
        assert!(!part.forget(48));
        assert_eq!(part.due(9), (vec![], vec![(16, [4, 0, 1])]));
        let places: std::collections::HashSet<u32> = (0..PLACES / PARTS).filter_map(|k| part.place(k * PARTS, 9)).collect();
        assert_eq!(places.len() as u32, PLACES / PARTS);
        assert_eq!(part.place(1 << 20, 9), None, "no more than there are");
        assert!(part.place(0, 10).is_some(), "but the ones that wait");
    }

    #[test]
    fn pages_of_before_and_after() {
        assert_eq!(apart(&[], &[]), []);
        use Side::*;
        assert_eq!(apart(&[], &[(0, 16), (32, 48)]), [(0, 16, After), (32, 48, After)]);
        assert_eq!(apart(&[(16, 32)], &[(0, 16), (32, 48)]), [(0, 16, After), (16, 32, Before), (32, 48, After)]);
        assert_eq!(apart(&[(0, 32)], &[(16, 48)]), [(0, 16, Before), (16, 32, Both), (32, 48, After)]);
        assert_eq!(apart(&[(0, 16), (0, 32), (32, 48)], &[]), [(0, 48, Before)], "of two tellings");
        assert_eq!(apart(&[(16, 32)], &[(0, 64)]), [(0, 16, After), (16, 32, Both), (32, 64, After)]);
    }

    #[test]
    fn descriptors_that_waited_are_shown_together() {
        if host().is_none() {
            return;
        }
        let later = Later::new(false, 100);
        // (Nothing has landed in a test.)
        later.written(0..40, 5);
        later.written(40..50, 6);
        let made = std::cell::RefCell::new(HashMap::new());
        for index in (0..50).rev() {
            assert!(later.put(index, index, |place| {
                made.borrow_mut().insert(index, place.ptr);
            }));
        }
        assert!(!later.put(60, 60, |_| unreachable!()), "not written since");
        let mut shown = HashMap::new();
        let mut calls = 0;
        let mut show = |landed: u64| {
            later.show(
                landed,
                |to, from| {
                    calls += 1;
                    assert!(to.is_sorted());
                    assert_eq!(to.len(), from.len());
                    to.iter().zip(from).for_each(|(&to, from)| assert!(shown.insert(to, from.ptr).is_none()));
                },
                |_, _| {},
            );
            shown.len()
        };
        assert_eq!([show(4), show(5), show(5), show(6), show(7)], [0, 40, 40, 50, 50]);
        assert_eq!(calls, 2 * PARTS as usize - 6, "a call for all of a part");
        assert_eq!(shown, *made.borrow());
    }

    #[test]
    fn a_slot_written_while_others_are_shown_stays_as_written() {
        if host().is_none() {
            return;
        }
        let later = Later::new(false, 100);
        later.written(0..1, 5);
        assert!(later.put(0, 0, |_| {}));
        assert!(later.words(0, [4, 0, 1]));
        let seen = std::cell::Cell::new(0);
        later.show(
            5,
            |_, _| {
                seen.set(seen.get() + 1);
                assert_eq!(later.n.load(Acquire), 2, "counted until the slot shows it");
                assert!(later.may_wait(0));
            },
            |_, _| {
                seen.set(seen.get() + 1);
                assert!(later.may_wait(0));
            },
        );
        assert_eq!(seen.get(), 2);
        assert_eq!(later.n.load(Acquire), 0);
        assert!(!later.may_wait(0));
        later.show(4, |_, _| unreachable!(), |_, _| unreachable!());
        assert_eq!(later.shown.load(Acquire), 5, "not taken back by who comes late");
    }

    #[test]
    fn a_slot_waits_for_what_was_told_when_it_was_written() {
        let later = Later::new(false, 8);
        assert_eq!(later.waits(3), None);
        // (Nothing has landed in a test.)
        later.written(2..4, 5);
        assert_eq!([1, 2, 3, 4].map(|i| later.waits(i)), [None, Some(5), Some(5), None]);
        later.as_written(4, 3);
        assert_eq!(later.waits(4), Some(5));
        later.as_written(3, 0);
        assert_eq!(later.waits(3), Some(5), "not taken back");
        later.written(7..12, 6);
        assert_eq!(later.waits(7), Some(6));
        assert_eq!(later.waits(9), None);
    }
}
