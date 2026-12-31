//! Diagnostics (`VICTORY_SEEN_CHECK=<frame>`: from that frame on; off by
//! default): whether the card held, when a submission had run, what title
//! memory held when it was prepared, of the small ranges its lists read.
//!
//! What a refresh rests on (the write watch, the notes of our own writes, the
//! order of what goes up) is asked about a page at a time; a draw reads a
//! hundred bytes of it. Every small range the submission's lists bring up to
//! date is read here from title memory ahead of the refreshes and behind them,
//! and by the card from the buffers its shaders see, behind the lists and
//! ahead of whatever goes to the queue next. A dword the card held and title
//! memory held neither time is told, with what the copy's CPU side had:
//!
//! - title memory's: what should have gone up did not, or not in its place;
//! - the card's: the refresh took the page for one nobody wrote;
//! - neither's: something went over it on the card.
//!
//! Where shaders were declared to write lately it is said how many frames ago:
//! it is theirs, most likely. A copy with one side can also show what the
//! title wrote for the next frame, put in while this one ran.
//!
//! Beside that, of each range as it was asked for: whether the card held
//! something else in it for a frame or two and then what it had held before
//! (`seen-blink`). A material's block lies at one address for minutes; one
//! that blinks is an object drawn with something else for a frame, whoever
//! put it there: the line says whether title memory had it too.
//!
//! And whether title memory still held, when the submission was prepared, what
//! it had held when the list was recorded (`seen-late`): what the title wrote
//! after that, or something of ours put over it.
//!
//! The look costs a copy of some megabytes a frame over the bus and the CPU's
//! time for thousands of small ranges: not for runs that are timed.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use super::*;
use crate::shadow::Shadow;

pub(crate) mod drawn;
pub(crate) mod groups;
mod keep;
mod life;
pub(crate) mod passes;
pub(crate) mod tables;
pub(crate) mod targets;
pub(crate) mod up;

/// The largest range looked at dword by dword, the most bytes of a
/// submission, and the bytes between two ranges that are read with them.
const LARGEST: usize = 64 << 10;
const MOST: usize = 48 << 20;
const GAP: usize = 256;
/// Lines told of one submission.
const LINES: usize = 40;
/// The largest range looked at for blinks.
const BLOCK: usize = 2048;

/// What the card held in a range: from which frame to which, and whether
/// title memory held it too.
struct Held {
    bytes: Box<[u8]>,
    since: u64,
    last: u64,
    title: bool,
}

/// What it holds in the ranges read of late, and what it held before that.
#[allow(clippy::type_complexity)]
static HELD: Mutex<Option<HashMap<(usize, usize), (Held, Option<Held>)>>> = Mutex::new(None);

pub(crate) fn on() -> bool {
    static FROM: OnceLock<Option<u64>> = OnceLock::new();
    FROM.get_or_init(|| std::env::var("VICTORY_SEEN_CHECK").ok()?.trim().parse().ok())
        .is_some_and(|from| crate::queue::presented() >= from)
}

/// `VICTORY_SEEN_LARGEST=<KiB>` (64): larger ranges are looked at up to this
/// size, for [`Look::came`] and [`Look::dips`] alone. They are the arrays of
/// all objects, which shaders read by index.
fn largest() -> usize {
    static MOST: OnceLock<usize> = OnceLock::new();
    *MOST.get_or_init(|| {
        let asked = std::env::var("VICTORY_SEEN_LARGEST").ok().and_then(|v| v.trim().parse::<usize>().ok());
        asked.map_or(LARGEST, |kib| (kib << 10).max(LARGEST))
    })
}

/// `VICTORY_SEEN_DRAWS=<frame>`: from that frame on the draws of each frame of
/// the title's are counted by material and by shader ([`gone`]), without the
/// look at the card's bytes, which takes most of the frame rate.
pub(crate) fn counts() -> bool {
    static FROM: OnceLock<Option<u64>> = OnceLock::new();
    on()
        || FROM
            .get_or_init(|| std::env::var("VICTORY_SEEN_DRAWS").ok()?.trim().parse().ok())
            .is_some_and(|from| crate::queue::presented() >= from)
}

/// By copy, address and bytes, what title memory held of the small ranges a
/// list asks for, when it first did; and which of the addresses are material
/// records ([`record`]).
#[derive(Default)]
pub(super) struct Asked {
    ranges: HashMap<(usize, usize, usize), (Arc<Shadow>, Box<[u8]>)>,
    /// The title's frame that named each, and in how many draws.
    records: HashMap<usize, (u64, u32)>,
    /// The same by pixel or compute shader.
    drawn: HashMap<(u64, bool), (u64, u32)>,
    /// The slots that the draws asked about read through tables.
    tables: Vec<tables::Read>,
}

/// The bytes of a material's record looked at, and how many of its first
/// dwords may be texture slots.
const RECORD: usize = 64;
const SLOTS: usize = 6;

/// A draw of `list` reads its material's record at `at`: the slots of its
/// textures, by index, and what goes with them.
pub(crate) fn record(list: &HostList, at: u64) {
    if let Some(shadow) = crate::shadow::peek(at, RECORD as u64) {
        let mut deferred = list.deferred();
        let named = deferred.asked.records.entry(at as usize).or_insert_with(|| (crate::frame::current(), 0));
        named.1 += 1;
        if named.1 == 1 && on() {
            asked(&mut deferred.asked, &shadow, at as usize, RECORD);
        }
    }
}

/// A draw or dispatch of `pipeline` is recorded into `list`.
pub(crate) fn drew(list: &HostList, pipeline: crate::object::This) {
    if let Some(shader) = crate::pipeline::named(pipeline) {
        list.deferred().asked.drawn.entry(shader).or_insert_with(|| (crate::frame::current(), 0)).1 += 1;
    }
}

/// What a frame of the title's drew: how often each material's record was
/// named (by its address), and each shader run (by its hash).
#[derive(Default)]
struct Drawn {
    records: HashMap<u64, u32>,
    shaders: HashMap<u64, u32>,
    draws: u32,
    dispatches: u32,
}

static NAMED: Mutex<std::collections::BTreeMap<u64, Drawn>> = Mutex::new(std::collections::BTreeMap::new());

/// What was drawn in the frames before and after one and not in it, or half
/// as often, and what was drawn in it alone; empty if nothing.
fn odd(before: &HashMap<u64, u32>, here: &HashMap<u64, u32>, after: &HashMap<u64, u32>) -> String {
    let (mut gone, mut fewer) = (Vec::new(), Vec::new());
    for (&at, &n) in before {
        let Some(&later) = after.get(&at) else { continue };
        match here.get(&at) {
            None => gone.push(at),
            Some(&now) if 2 * now <= n.min(later) => fewer.push((at, n, now, later)),
            _ => {}
        }
    }
    let mut only: Vec<u64> = here.keys().filter(|at| !before.contains_key(at) && !after.contains_key(at)).copied().collect();
    gone.sort_unstable();
    fewer.sort_unstable();
    only.sort_unstable();
    if gone.len() + fewer.len() + only.len() == 0 {
        return String::new();
    }
    let list = |all: &[u64]| all.iter().take(60).map(|at| format!("{at:x}")).collect::<Vec<_>>().join(" ");
    let part: Vec<String> = fewer.iter().take(30).map(|f| format!("{:x}:{}/{}/{}", f.0, f.1, f.2, f.3)).collect();
    format!(
        "{} of {} gone for it: {}; {} half as often: {}; {} in it alone: {}",
        gone.len(),
        before.len(),
        list(&gone),
        fewer.len(),
        part.join(" "),
        only.len(),
        list(&only)
    )
}

/// Tells the materials and shaders that were drawn in the frame before and the
/// frame after one, and not in it, or half as often, and those drawn in it
/// alone (`seen-gone`, `seen-ran`), and how much each frame drew
/// (`seen-count`).
pub(super) fn gone(runs: &[&HostList]) {
    if !counts() {
        return;
    }
    let mut named = NAMED.lock().unwrap_or_else(|e| e.into_inner());
    for list in runs {
        let deferred = list.deferred();
        for (&at, &(frame, draws)) in &deferred.asked.records {
            *named.entry(frame).or_default().records.entry(at as u64).or_default() += draws;
        }
        for (&(shader, compute), &(frame, draws)) in &deferred.asked.drawn {
            let of = named.entry(frame).or_default();
            *of.shaders.entry(shader).or_default() += draws;
            *(if compute { &mut of.dispatches } else { &mut of.draws }) += draws;
        }
    }
    // (The lists of the last frames may still come.)
    let Some(&newest) = named.keys().next_back() else { return };
    while let Some((&first, _)) = named.first_key_value()
        && first + 5 <= newest
    {
        let before = named.remove(&first).unwrap_or_default();
        let (Some(here), Some(after)) = (named.get(&(first + 1)), named.get(&(first + 2))) else {
            continue;
        };
        let told = crate::queue::presented();
        tracing::info!(
            "seen-count F{} (told at f{told}): {} draws of {} materials, {} dispatches, {} shaders",
            first + 1,
            here.draws,
            here.records.len(),
            here.dispatches,
            here.shaders.len()
        );
        let (materials, shaders) = (odd(&before.records, &here.records, &after.records), odd(&before.shaders, &here.shaders, &after.shaders));
        if !materials.is_empty() {
            tracing::info!("seen-gone F{} (told at f{told}): materials: {materials}", first + 1);
        }
        if !shaders.is_empty() {
            tracing::info!("seen-ran F{} (told at f{told}): shaders: {shaders}", first + 1);
        }
    }
}

/// The upload of a texture placed at `at` goes out (diagnostics).
pub(crate) fn uploaded(at: (usize, usize), what: &str) {
    if on() {
        tracing::info!("seen-upload f{} F{} {:#x}+{:#x} {what}", crate::queue::presented(), crate::frame::current(), at.0, at.1);
    }
}

/// A list being recorded asks for `[at, at + len)` of `shadow`.
pub(super) fn asked(all: &mut Asked, shadow: &Arc<Shadow>, at: usize, len: usize) {
    if len == 0 || len > BLOCK || !on() {
        return;
    }
    all.ranges.entry((Arc::as_ptr(shadow) as usize, at, len)).or_insert_with(|| {
        let mut bytes = vec![0u8; len];
        copy_mapped(bytes.as_mut_ptr(), at as *const u8, len, false);
        (shadow.clone(), bytes.into())
    });
}

/// Title memory `[at, at + len)` of `shadow`, at `off` in the bytes read.
struct Span {
    shadow: Arc<Shadow>,
    at: usize,
    len: usize,
    off: usize,
}

/// What title memory held of a submission's ranges.
pub(super) struct Before {
    frame: u64,
    submission: u64,
    spans: Vec<Span>,
    /// By span: address and bytes.
    ranges: Vec<(usize, usize, usize)>,
    /// Those that draws asked about read through tables: root parameter,
    /// descriptor, address and bytes ([`keep`]).
    named: Vec<tables::Named>,
    /// The small ones as they were asked for, by span: address and bytes, and
    /// what title memory held then.
    asked: Vec<(usize, usize, usize, Box<[u8]>)>,
    /// The material records among them (span, address).
    records: Vec<(usize, usize)>,
    /// The slots those name, and what the card's heap held there when the
    /// submission had been prepared.
    slots: Vec<u32>,
    shown: Vec<crate::descriptor::host::Shown>,
    ahead: Vec<u8>,
    behind: Vec<u8>,
    cpu: Vec<u8>,
    left_out: usize,
}

/// Shaders' declared writes of late, by copy: from, to, the frame.
type Wrote = HashMap<u64, VecDeque<(usize, usize, u64)>>;
static WROTE: Mutex<Option<Wrote>> = Mutex::new(None);

/// Shaders may write `[at, at + len)` of copy `id`.
pub(crate) fn wrote(id: u64, at: usize, len: usize) {
    if !on() {
        return;
    }
    let now = crate::queue::presented();
    let mut all = WROTE.lock().unwrap_or_else(|e| e.into_inner());
    let ranges = all.get_or_insert_default().entry(id).or_default();
    while ranges.front().is_some_and(|r| r.2 + 32 < now) {
        ranges.pop_front();
    }
    if !ranges.iter().rev().take(16).any(|r| *r == (at, at + len, now)) {
        ranges.push_back((at, at + len, now));
    }
}

/// How many frames before `frame` shaders were last declared to write the
/// dword at `at` of copy `id`.
fn wrote_ago(id: u64, at: usize, frame: u64) -> Option<(u64, usize, usize)> {
    let all = WROTE.lock().unwrap_or_else(|e| e.into_inner());
    let last = all.as_ref()?.get(&id)?.iter().rev().find(|r| r.0 < at + 4 && at < r.1)?;
    Some((frame.saturating_sub(last.2), last.0, last.1 - last.0))
}

/// A submission is about to be prepared: what title memory holds of what its
/// lists read.
pub(super) fn before(runs: &[&HostList], submission: u64) -> Option<Before> {
    if crate::asked!("VICTORY_SEEN_LATE") {
        let sent = SENT.lock().unwrap_or_else(|e| e.into_inner());
        sent.iter().for_each(|(value, look)| look.it.rewritten(*value));
    }
    let mut all: Vec<(u64, usize, usize, Arc<Shadow>)> = Vec::new();
    let mut named: Vec<tables::Named> = Vec::new();
    for (number, list) in runs.iter().enumerate() {
        let deferred = list.deferred();
        for name in tables::followed(&deferred.asked.tables) {
            if let Some(shadow) = crate::shadow::peek_any(name.at as u64, name.len as u64) {
                all.push((shadow.id(), name.at, name.at + name.len, shadow));
                if keep::on() {
                    named.push(name.of(number));
                }
            }
        }
        for read in &deferred.asked.tables {
            if let Some((at, len)) = tables::range(read.handle).filter(|b| b.1 as usize <= largest() && (read.first.is_none() || keep::on()))
                && let Some(shadow) = crate::shadow::peek_any(at, len)
            {
                all.push((shadow.id(), at as usize, (at + len) as usize, shadow));
                if keep::on() {
                    named.push(read.named(at, len).of(number));
                }
            }
        }
    }
    if !on() && all.is_empty() {
        return None;
    }
    for list in runs.iter().filter(|_| on()) {
        for step in &list.deferred().copies {
            if let Step::Refresh(shadow, at, len) = step
                && (1..=largest()).contains(len)
                && !shadow.in_place()
            {
                all.push((shadow.id(), *at, *at + *len, shadow.clone()));
            }
        }
        // (A material's record is read through a view of the whole buffer.)
        for (&(_, at, len), (shadow, _)) in &list.deferred().asked.ranges {
            if !shadow.in_place() {
                all.push((shadow.id(), at, at + len, shadow.clone()));
            }
        }
    }
    all.sort_unstable_by_key(|r| (r.0, r.1));
    named.sort_unstable();
    named.dedup();
    let mut it = Before {
        named,
        frame: crate::queue::presented(),
        submission,
        spans: Vec::new(),
        ranges: Vec::new(),
        asked: Vec::new(),
        records: Vec::new(),
        slots: Vec::new(),
        shown: Vec::new(),
        ahead: Vec::new(),
        behind: Vec::new(),
        cpu: Vec::new(),
        left_out: 0,
    };
    let mut total = 0;
    for (id, from, to, shadow) in all {
        let (start, len) = shadow.span();
        let (from, to) = (from.max(start as usize), to.min((start + len) as usize));
        if from >= to {
            continue;
        }
        if let Some(span) = it.spans.last_mut()
            && span.shadow.id() == id
            && from <= span.at + span.len + GAP
        {
            let grown = to.max(span.at + span.len) - span.at;
            total += grown - span.len;
            span.len = grown;
        } else {
            if total + (to - from) > MOST {
                it.left_out += 1;
                continue;
            }
            // (Each at a dword of its own place in memory.)
            total = total.next_multiple_of(16) + from % 16;
            it.spans.push(Span { shadow, at: from, len: to - from, off: total });
            total += to - from;
        }
        let span = it.spans.len() - 1;
        match it.ranges.last_mut() {
            Some((s, at, len)) if *s == span && from <= *at + *len => *len = (*len).max(to - *at),
            _ => it.ranges.push((span, from, to - from)),
        }
    }
    if it.spans.is_empty() {
        return None;
    }
    it.ahead = it.title();
    let mut seen = std::collections::HashSet::new();
    for list in runs {
        let deferred = list.deferred();
        for (&(copy, at, len), (shadow, bytes)) in &deferred.asked.ranges {
            // The span that holds it, if its refresh is among those looked at.
            let key = (shadow.id(), at);
            let next = it.spans.partition_point(|s| (s.shadow.id(), s.at) <= key);
            if let Some(span) = next.checked_sub(1).and_then(|i| it.spans.get(i))
                && span.shadow.id() == key.0
                && at + len <= span.at + span.len
                && seen.insert((copy, at, len))
            {
                it.asked.push((next - 1, at, len, bytes.clone()));
                if len == RECORD && deferred.asked.records.contains_key(&at) {
                    it.records.push((next - 1, at));
                }
            }
        }
    }
    it.late();
    Some(it)
}

impl Before {
    /// Tells the ranges that title memory holds something else in now than when
    /// their list was recorded.
    fn late(&self) {
        let (mut told, mut words) = (0, 0);
        for (span, at, len, was) in &self.asked {
            let span = &self.spans[*span];
            let off = span.off + (at - span.at);
            let now = &self.ahead[off..off + len];
            if *now == **was {
                continue;
            }
            let word = |b: &[u8], i: usize| u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
            let differ: Vec<usize> = (0..len / 4).filter(|&i| word(now, i) != word(was, i)).collect();
            let Some(&first) = differ.first() else {
                continue;
            };
            told += 1;
            words += differ.len();
            if told <= LINES {
                let (start, whole) = span.shadow.span();
                tracing::info!(
                    "seen-late f{} s{} {at:#x}+{len:#x} words {}/{} first +{:#x} recorded {:#x} prepared {:#x} copy {start:#x}+{whole:#x}",
                    self.frame,
                    self.submission,
                    differ.len(),
                    len / 4,
                    4 * first,
                    word(was, first),
                    word(now, first),
                );
            }
        }
        if told > 0 {
            tracing::info!("seen-late f{} s{}: {told} of {} ranges, {words} words", self.frame, self.submission, self.asked.len());
        }
    }

    /// The spans' bytes in title memory now.
    fn title(&self) -> Vec<u8> {
        let mut bytes = vec![0u8; self.bytes()];
        for span in &self.spans {
            // SAFETY: inside the allocation (`bytes`).
            copy_mapped(unsafe { bytes.as_mut_ptr().add(span.off) }, span.at as *const u8, span.len, false);
        }
        bytes
    }

    fn bytes(&self) -> usize {
        self.spans.last().map_or(0, |s| s.off + s.len)
    }

    /// `VICTORY_SEEN_LATE=1`: what the title wrote in the ranges since the
    /// submission was prepared, while the card is not done with it
    /// (`seen-wrote`): a console's card would have read that, ours reads the
    /// copy made before. (Told early of a frame, the title writes for a later
    /// one: to be run without.)
    fn rewritten(&self, value: u64) {
        let Some(host) = host() else { return };
        // SAFETY: a plain query.
        let done = || unsafe { host.fence.GetCompletedValue() } >= value;
        if done() {
            return;
        }
        let now = self.title();
        // (Not over yet when it was read: nothing the title wrote was for a
        // later frame in the same place.)
        if done() {
            return;
        }
        let word = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let (mut told, mut words, mut shaders) = (0, 0, 0);
        for &(span, at, len) in &self.ranges {
            let span = &self.spans[span];
            let from = span.off + (at - span.at);
            if now[from..from + len] == self.behind[from..from + len] {
                continue;
            }
            let differ: Vec<usize> = (0..len / 4).map(|i| from + 4 * i).filter(|&i| word(&now, i) != word(&self.behind, i)).collect();
            let Some(&first) = differ.first() else { continue };
            let where_ = at + (first - from);
            if wrote_ago(span.shadow.id(), where_, self.frame).is_some_and(|a| a.0 <= 6) {
                shaders += 1;
                continue;
            }
            told += 1;
            words += differ.len();
            if told <= LINES {
                let (start, whole) = span.shadow.span();
                tracing::info!(
                    "seen-wrote f{} s{} {at:#x}+{len:#x} words {} first {where_:#x} prepared {:#x} now {:#x} last {:#x} copy {start:#x}+{whole:#x}{}",
                    self.frame,
                    self.submission,
                    differ.len(),
                    word(&self.behind, first),
                    word(&now, first),
                    at + (differ[differ.len() - 1] - from),
                    if crate::ahead::behind().is_some() { " told" } else { "" },
                );
            }
        }
        if told + shaders > 0 {
            tracing::info!("seen-wrote f{} s{}: {told} ranges, {words} words; {shaders} where shaders write", self.frame, self.submission);
        }
    }

    /// The submission's refreshes are done.
    pub(super) fn after(&mut self) {
        self.behind = self.title();
        self.cpu = vec![0u8; self.bytes()];
        for span in self.spans.iter().filter(|span| !span.shadow.in_place()) {
            let at = span.at - span.shadow.span().0 as usize;
            // SAFETY: inside the mapping of the copy's CPU side and the
            // allocation; diagnostics: a landing may write there meanwhile.
            copy_mapped(
                unsafe { self.cpu.as_mut_ptr().add(span.off) },
                unsafe { span.shadow.card_data().add(at) },
                span.len,
                false,
            );
        }
        let mut slots = std::collections::BTreeSet::new();
        for &(span, at) in &self.records {
            let span = &self.spans[span];
            let off = span.off + (at - span.at);
            for word in self.behind[off..off + 4 * SLOTS].chunks_exact(4) {
                let slot = u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
                if (0x100..0x100000).contains(&slot) {
                    slots.insert(slot);
                }
            }
        }
        self.slots = slots.into_iter().collect();
        self.shown = crate::descriptor::host::shown_now(&self.slots);
        // Slots that show something else than the title's record there says.
        let mut told = 0;
        for (slot, shown) in self.slots.iter().zip(&self.shown) {
            if shown.title != 0 && shown.made != shown.title {
                told += 1;
                if told <= LINES {
                    tracing::info!(
                        "seen-other f{} s{} slot {slot} shows [{}] where the title has [{}]",
                        self.frame,
                        self.submission,
                        crate::descriptor::host::told(shown.made),
                        crate::descriptor::host::told(shown.title)
                    );
                }
            }
        }
        if told > 0 {
            tracing::info!("seen-other f{} s{}: {told} of {} slots", self.frame, self.submission, self.slots.len());
        }
    }

    /// Records the card's look at the ranges: for a call of its own behind the
    /// submission's lists, where every buffer is in its common state.
    pub(super) fn record(self, host: &Host) -> Option<(ID3D12CommandList, Look)> {
        let size = self.bytes() as u64;
        let (list, to) = {
            let mut free = FREE.lock().unwrap_or_else(|e| e.into_inner());
            let at = free.iter().position(|(_, to)| to.2 >= size);
            at.map(|at| free.swap_remove(at))
        }
        .or_else(|| {
            let size = size.next_multiple_of(4 << 20);
            let (buffer, data) = host.shared_buffer(size)?;
            Some((host.make_prelude()?, (buffer, data as usize, size)))
        })?;
        // SAFETY: the list's last run finished (it was in `FREE`, or is new);
        // the ranges lie in the copies' buffers and in `to`; the copies are
        // kept until the look was read.
        unsafe {
            list.0.Reset().ok()?;
            list.1.Reset(&list.0, None).ok()?;
            for span in &self.spans {
                let from = span.shadow.offset(span.at as u64);
                list.1.CopyBufferRegion(&to.0, span.off as u64, &span.shadow.buffer, from, span.len as u64);
            }
            list.1.Close().ok()?;
        }
        let sent = list.1.cast().ok()?;
        Some((sent, Look { it: self, list, to }))
    }
}

/// Lists and buffers of looks that were read.
#[allow(clippy::type_complexity)]
static FREE: Mutex<Vec<(Prelude, (ID3D12Resource, usize, u64))>> = Mutex::new(Vec::new());

/// A look on its way.
pub(super) struct Look {
    it: Before,
    list: Prelude,
    to: (ID3D12Resource, usize, u64),
}

/// The looks sent, each with what the host's fence is signalled with behind it.
static SENT: Mutex<VecDeque<(u64, Look)>> = Mutex::new(VecDeque::new());

pub(super) fn sent(look: Look, value: u64) {
    SENT.lock().unwrap_or_else(|e| e.into_inner()).push_back((value, look));
}

/// Tells what the looks found that the card is done with (`done`: the fence).
pub(super) fn read(done: u64) {
    loop {
        let look = {
            let mut sent = SENT.lock().unwrap_or_else(|e| e.into_inner());
            match sent.front() {
                Some((value, _)) if *value <= done => sent.pop_front(),
                _ => None,
            }
        };
        let Some((_, look)) = look else {
            return;
        };
        look.tell();
        FREE.lock().unwrap_or_else(|e| e.into_inner()).push((look.list, look.to));
    }
}

/// What the card's heap last held in a slot a material named: the
/// descriptor, the title's record it was made from, and since which frame.
static SHOWN: Mutex<Option<HashMap<u32, (crate::descriptor::host::Shown, u64)>>> = Mutex::new(None);

/// By page of title memory in a larger range: the frame and submission after
/// which the card held dwords of it otherwise than title memory had them when
/// it was prepared, and those (place, the card's, title memory's).
#[allow(clippy::type_complexity)]
static WRONG: Mutex<Option<HashMap<usize, (u64, u64, Vec<(u16, u32, u32)>)>>> = Mutex::new(None);

/// What the card last held in a page of a larger range, and the dwords of it
/// that changed of late: place, what stood there before, since which frame,
/// and what title memory had then.
struct Page {
    bytes: Box<[u8]>,
    changed: Vec<(u16, u32, u64, u32)>,
}
static PAGES: Mutex<Option<HashMap<usize, Page>>> = Mutex::new(None);

impl Look {
    /// Dwords of the larger ranges that held something else for a few frames
    /// and then what they had held before (`seen-dip`).
    fn dips(&self, card: &[u8]) {
        const PAGE: usize = 4096;
        let it = &self.it;
        let word = |bytes: &[u8], at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let mut all = PAGES.lock().unwrap_or_else(|e| e.into_inner());
        let all = all.get_or_insert_default();
        let (mut words, mut titles, mut first) = (0, 0, u64::MAX);
        let (mut pages, mut told) = (std::collections::BTreeSet::new(), Vec::new());
        for &(span, at, len) in it.ranges.iter().filter(|r| r.2 > LARGEST) {
            let span = &it.spans[span];
            for page in (at.next_multiple_of(PAGE)..(at + len) & !(PAGE - 1)).step_by(PAGE) {
                let off = span.off + (page - span.at);
                let now = &card[off..off + PAGE];
                let held = match all.entry(page) {
                    std::collections::hash_map::Entry::Vacant(new) => {
                        new.insert(Page { bytes: now.into(), changed: Vec::new() });
                        continue;
                    }
                    std::collections::hash_map::Entry::Occupied(held) => held.into_mut(),
                };
                held.changed.retain(|c| c.2 + 16 >= it.frame);
                if *held.bytes == *now {
                    continue;
                }
                for i in 0..PAGE / 4 {
                    let (then, now) = (word(&held.bytes, 4 * i), word(now, 4 * i));
                    if then == now {
                        continue;
                    }
                    let mut before = held.changed.iter().filter(|c| usize::from(c.0) == i);
                    if let (Some(&(_, usual, since, title)), None) = (before.next(), before.next())
                        && usual == now
                        && since + 4 >= it.frame
                    {
                        words += 1;
                        titles += usize::from(title == then);
                        first = first.min(since);
                        pages.insert(page);
                        if told.len() < 24 {
                            told.push(format!("{:x}:{usual:x}/{then:x}/{title:x}@{since}", page + 4 * i));
                        }
                    }
                    if held.changed.len() < 4096 {
                        held.changed.push((i as u16, then, it.frame, word(&it.behind, off + 4 * i)));
                    }
                }
                held.bytes.copy_from_slice(now);
            }
        }
        if words > 0 {
            tracing::info!(
                "seen-dip f{} s{}: {words} dwords of {} pages held something else since f{first} ({titles} as title memory did; at:usual/then/title@frame): {}",
                it.frame,
                it.submission,
                pages.len(),
                told.join(" ")
            );
        }
    }

    /// Dwords of the larger ranges that the card held wrong after one
    /// submission and right after the next look: they came too late, and what
    /// that submission drew with them it drew with what had stood there
    /// (`seen-came`). (What shaders write there stays another than title
    /// memory's.)
    fn came(&self, card: &[u8]) {
        const PAGE: usize = 4096;
        let it = &self.it;
        let word = |bytes: &[u8], at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let mut all = WRONG.lock().unwrap_or_else(|e| e.into_inner());
        let all = all.get_or_insert_default();
        let (mut words, mut pages, mut still, mut told) = (0, 0, 0, Vec::new());
        let mut since = (u64::MAX, u64::MAX);
        for &(span, at, len) in it.ranges.iter().filter(|r| r.2 > LARGEST) {
            let span = &it.spans[span];
            for page in (at.next_multiple_of(PAGE)..(at + len) & !(PAGE - 1)).step_by(PAGE) {
                let off = span.off + (page - span.at);
                let was = all.remove(&page);
                let here = off..off + PAGE;
                let same = it.behind[here.clone()] == card[here];
                if let Some((frame, submission, wrong)) = was {
                    let mut any = false;
                    for (i, c, t) in wrong {
                        let k = off + 4 * usize::from(i);
                        let now = word(card, k);
                        if now != c && now == word(&it.behind, k) {
                            any = true;
                            words += 1;
                            since = since.min((frame, submission));
                            if told.len() < 24 {
                                told.push(format!("{:x}:{c:x}/{t:x}/{now:x}", page + 4 * usize::from(i)));
                            }
                        }
                    }
                    pages += usize::from(any);
                }
                if !same {
                    let wrong: Vec<(u16, u32, u32)> = (0..PAGE / 4)
                        .filter_map(|i| {
                            let (c, t) = (word(card, off + 4 * i), word(&it.behind, off + 4 * i));
                            (c != t && c != word(&it.ahead, off + 4 * i)).then_some((i as u16, c, t))
                        })
                        .collect();
                    still += wrong.len();
                    if !wrong.is_empty() {
                        all.insert(page, (it.frame, it.submission, wrong));
                    }
                }
            }
        }
        if words > 0 {
            tracing::info!(
                "seen-came f{} s{}: {words} dwords of {pages} pages were wrong since f{} s{} (at:card/title/now): {}; {still} wrong now",
                it.frame,
                it.submission,
                since.0,
                since.1,
                told.join(" ")
            );
        } else if it.submission.is_multiple_of(256) && it.ranges.iter().any(|r| r.2 > LARGEST) {
            tracing::info!("seen-came f{} s{}: none; {still} wrong now", it.frame, it.submission);
        }
    }

    /// Tells the slots of the submission's materials that changed: while it was
    /// in the air, or since a submission that named them before.
    fn slots(&self) {
        let it = &self.it;
        let now = crate::descriptor::host::shown_now(&it.slots);
        if it.shown.len() != it.slots.len() || now.len() != it.slots.len() {
            return;
        }
        let mut last = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        let last = last.get_or_insert_default();
        let mut told = 0;
        let mut say = |when: &str, slot: u32, was: &crate::descriptor::host::Shown, now: &crate::descriptor::host::Shown, since: u64| {
            told += 1;
            if told <= LINES {
                tracing::info!(
                    "seen-slot f{} s{} slot {slot} {when} was [{}] since f{since} now [{}]{}",
                    it.frame,
                    it.submission,
                    crate::descriptor::host::told(was.made),
                    crate::descriptor::host::told(now.made),
                    if was.made == now.made { " (the same record)" } else { "" },
                );
            }
        };
        for ((&slot, then), now) in it.slots.iter().zip(&it.shown).zip(&now) {
            if let Some((was, since)) = last.get(&slot)
                && was.bytes != then.bytes
            {
                say("before", slot, was, then, *since);
            }
            if then.bytes != now.bytes {
                say("in-the-air", slot, then, now, it.frame);
            }
            let since = match last.get(&slot) {
                Some((was, since)) if was.bytes == now.bytes => *since,
                _ => it.frame,
            };
            last.insert(slot, (*now, since));
        }
        if told > LINES {
            tracing::info!("seen-slot f{} s{}: {} more", it.frame, it.submission, told - LINES);
        }
    }

    /// Tells the ranges that held something else for a few frames only.
    fn blinks(&self, card: &[u8]) {
        let it = &self.it;
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let held = held.get_or_insert_default();
        let records: std::collections::HashSet<usize> = it.records.iter().map(|r| r.1).collect();
        let (mut told, mut changed) = (0, 0);
        for &(span, at, len, _) in &it.asked {
            let span = &it.spans[span];
            let off = span.off + (at - span.at);
            let bytes = &card[off..off + len];
            let new = || Held {
                bytes: bytes.into(),
                since: it.frame,
                last: it.frame,
                title: it.behind[off..off + len] == *bytes,
            };
            let (now, before) = held.entry((at, len)).or_insert_with(|| (new(), None));
            if *now.bytes == *bytes {
                now.last = it.frame;
                continue;
            }
            if records.contains(&at) && len == RECORD {
                changed += 1;
                if changed <= LINES {
                    let hex = |b: &[u8]| b[..4 * SLOTS].chunks_exact(4).map(|w| format!("{:x}", u32::from_le_bytes([w[0], w[1], w[2], w[3]]))).collect::<Vec<_>>().join(" ");
                    tracing::info!(
                        "seen-record f{} s{} {at:#x} was {} since f{} last f{} now {}",
                        it.frame,
                        it.submission,
                        hex(&now.bytes),
                        now.since,
                        now.last,
                        hex(bytes)
                    );
                }
            }
            if let Some(before) = before
                && *before.bytes == *bytes
                && now.since >= before.since + 3
                && it.frame <= now.since + 4
            {
                told += 1;
                if told <= LINES {
                    let differ: Vec<usize> = (0..len / 4).filter(|i| before.bytes[4 * i..4 * i + 4] != now.bytes[4 * i..4 * i + 4]).collect();
                    let word = |b: &[u8], i: usize| u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
                    let first = differ.first().copied().unwrap_or(0);
                    let (start, whole) = span.shadow.span();
                    tracing::info!(
                        "seen-blink f{}-f{} back f{} s{} {at:#x}+{len:#x} words {}/{} first +{:#x} usual {:#x} then {:#x} title-too {} {}{}{} shaders {} copy {start:#x}+{whole:#x}",
                        now.since,
                        now.last,
                        it.frame,
                        it.submission,
                        differ.len(),
                        len / 4,
                        4 * first,
                        if len >= 4 { word(&before.bytes, first) } else { 0 },
                        if len >= 4 { word(&now.bytes, first) } else { 0 },
                        now.title,
                        if span.shadow.carded() { "two" } else { "one" },
                        if span.shadow.in_title() { "-title" } else { "" },
                        if span.shadow.stays_on_card() { "-stays" } else { "" },
                        match wrote_ago(span.shadow.id(), at + 4 * first, it.frame) {
                            Some((ago, at, len)) => format!("{ago} ago {at:#x}+{len:#x}"),
                            None => "none".into(),
                        },
                    );
                }
            }
            *before = Some(std::mem::replace(now, new()));
        }
        if told > LINES {
            tracing::info!("seen-blink f{} s{}: {} more", it.frame, it.submission, told - LINES);
        }
        // (Of the title's ring no address is read twice in a while.)
        static KEPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        if it.frame >= KEPT.load(Ordering::Relaxed) + 64 {
            KEPT.store(it.frame, Ordering::Relaxed);
            held.retain(|_, (now, _)| now.last + 64 >= it.frame);
        }
    }

    fn tell(&self) {
        let it = &self.it;
        // SAFETY: the mapping holds as many; the card is done with it.
        let card = unsafe { std::slice::from_raw_parts(self.to.1 as *const u8, it.bytes()) };
        let word = |bytes: &[u8], at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        // Ranges that differ, those of them no shader was declared to write
        // lately, and the lines told.
        let (mut differ, mut plain, mut told) = (0, 0, 0);
        keep::put(it, card);
        if on() || largest() > LARGEST {
            self.came(card);
            self.dips(card);
        }
        for &(span, at, len) in it.ranges.iter().filter(|r| r.2 <= LARGEST) {
            let span = &it.spans[span];
            let off = span.off + (at - span.at);
            let (n, from) = (len / 4, off);
            if it.behind[from..from + 4 * n] == card[from..from + 4 * n] {
                continue;
            }
            let wrong: Vec<usize> = (0..n)
                .map(|i| from + 4 * i)
                .filter(|&k| {
                    let c = word(card, k);
                    c != word(&it.behind, k) && c != word(&it.ahead, k)
                })
                .collect();
            let Some(&first) = wrong.first() else {
                continue;
            };
            differ += 1;
            let where_ = at + (first - from);
            let ago = wrote_ago(span.shadow.id(), where_, it.frame);
            let by_shaders = ago.is_some_and(|a| a.0 <= 3);
            plain += usize::from(!by_shaders);
            if told >= LINES || by_shaders && differ - plain > 4 {
                continue;
            }
            told += 1;
            // What stands in title memory by now: a copy with one side may
            // have been given it for the next frame.
            let mut now = [0u8; 4];
            copy_mapped(now.as_mut_ptr(), where_ as *const u8, 4, false);
            // (Which of the wrong dwords the CPU's side has as the card.)
            let as_card = wrong.iter().filter(|&&k| word(&it.cpu, k) == word(card, k)).count();
            let as_title = wrong.iter().filter(|&&k| word(&it.cpu, k) == word(&it.behind, k)).count();
            let (start, whole) = span.shadow.span();
            tracing::info!(
                "seen f{} s{} {at:#x}+{len:#x} first +{:#x} words {}/{n} cpu-as-title {as_title} cpu-as-card {as_card} title {:#x} {:#x} now {:#x} cpu {:#x} card {:#x} {}{}{} shaders {} copy {start:#x}+{whole:#x}",
                it.frame,
                it.submission,
                first - from,
                wrong.len(),
                word(&it.ahead, first),
                word(&it.behind, first),
                u32::from_le_bytes(now),
                word(&it.cpu, first),
                word(card, first),
                if span.shadow.carded() { "two" } else { "one" },
                if span.shadow.in_title() { "-title" } else { "" },
                if span.shadow.stays_on_card() { "-stays" } else { "" },
                match ago {
                    Some((ago, at, len)) => format!("{ago} ago {at:#x}+{len:#x}"),
                    None => "none".into(),
                },
            );
        }
        self.blinks(card);
        self.slots();
        if differ > 0 {
            tracing::info!(
                "seen-sum f{} s{} ranges {} bytes {} differ {differ} plain {plain} left-out {}",
                it.frame,
                it.submission,
                it.ranges.len(),
                it.ranges.iter().map(|r| r.2).sum::<usize>(),
                it.left_out
            );
        }
        // So that a run that finds nothing says that it looked.
        static LOOKED: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];
        LOOKED[0].fetch_add(1, Ordering::Relaxed);
        LOOKED[1].fetch_add(it.ranges.len() as u64, Ordering::Relaxed);
        LOOKED[2].fetch_add(it.bytes() as u64, Ordering::Relaxed);
        let now = now_ms();
        let last = LOOKED[3].load(Ordering::Relaxed);
        if now > last + 4000 {
            LOOKED[3].store(now, Ordering::Relaxed);
            tracing::info!(
                "seen-looks f{} submissions {} ranges {} bytes {}",
                it.frame,
                LOOKED[0].swap(0, Ordering::Relaxed),
                LOOKED[1].swap(0, Ordering::Relaxed),
                LOOKED[2].swap(0, Ordering::Relaxed)
            );
        }
    }
}
