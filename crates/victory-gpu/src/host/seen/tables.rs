//! `VICTORY_SEEN_TABLES=<shader>,<shader>…` (off by default): what the card
//! finds in the slots of the tables that draws with these pixel shaders read,
//! looked at every half millisecond from when their submission is sent until
//! it has run (`seen-tables`): a slot that shows nothing or something else in
//! place of what the title has there, a table made for the draw that holds
//! something else than the title's does by now, or a slot that changes
//! meanwhile. `=all`: of every draw and dispatch, told only where something is
//! wrong, and only the title's own slots watched.
//! `VICTORY_SEEN_FROM=<frame>`: from that presented frame on.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use super::*;

/// A slot that a draw reads through a table.
#[derive(Clone)]
pub(crate) struct Read {
    pub(super) shader: u64,
    pub(super) draw: u32,
    /// The root parameter, and the descriptor's number in the table.
    pub(super) root: u8,
    pub(super) k: u32,
    pub(super) handle: u64,
    /// Where the title's heap that holds the table begins.
    heap: u64,
    /// The slot of the card's heap, and whether it was made for the draw.
    place: u32,
    fresh: bool,
    words: Option<[u32; 3]>,
    /// Of a constant buffer: its first two dwords.
    pub(super) first: Option<[u32; 2]>,
    /// Whether anything told early was in the air.
    behind: bool,
}

impl Read {
    pub(super) fn named(&self, at: u64, len: u64) -> Named {
        Named { draw: self.draw, root: self.root, k: self.k, at: at as usize, len: len as usize, shader: self.shader as u32 }
    }
}

/// A range that a draw reads, and how it is named.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) struct Named {
    /// The draw among those asked about in its list; the list's number in the
    /// submission goes above it ([`Named::of`]).
    pub(super) draw: u32,
    pub(super) root: u8,
    pub(super) k: u32,
    pub(super) at: usize,
    pub(super) len: usize,
    /// The low half of its program's hash.
    pub(super) shader: u32,
}

impl Named {
    pub(super) fn of(self, list: usize) -> Named {
        Named { draw: (list as u32) << 20 | self.draw & 0xf_ffff, ..self }
    }
}

/// The number the hash of the pixel shader of `pipeline` is, if it is asked
/// about.
pub(crate) fn watched(pipeline: crate::object::This) -> Option<u64> {
    static ALL: OnceLock<Vec<u64>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let value = std::env::var("VICTORY_SEEN_TABLES").unwrap_or_default();
        value.split(',').filter_map(|v| u64::from_str_radix(v.trim(), 16).ok()).collect()
    });
    static FROM: OnceLock<u64> = OnceLock::new();
    let from = *FROM.get_or_init(|| std::env::var("VICTORY_SEEN_FROM").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    if all.is_empty() && !every() || crate::queue::presented() < from {
        return None;
    }
    crate::pipeline::named(pipeline).map(|named| named.0).filter(|shader| every() || all.contains(shader))
}

/// Whether every draw and dispatch is asked about.
fn every() -> bool {
    static EVERY: OnceLock<bool> = OnceLock::new();
    *EVERY.get_or_init(|| std::env::var("VICTORY_SEEN_TABLES").is_ok_and(|v| v.trim() == "all"))
}

/// A draw recorded in `list` reads the descriptors `numbers` of the title's
/// table at `table` as root parameter `root`, in the card's heap from slot
/// `first` on; the title's heap that holds it begins at `heap`.
pub(crate) fn read(
    list: &HostList,
    shader: u64,
    (root, table, heap): (u8, u64, u64),
    (first, fresh): (u32, bool),
    numbers: impl Iterator<Item = u32>,
) {
    let mut deferred = list.deferred();
    let all = &mut deferred.asked.tables;
    let draw = match all.last() {
        // (A draw's tables come one behind another, by rising parameter.)
        Some(last) if last.shader == shader && last.root < root => last.draw,
        Some(last) => last.draw + 1,
        None => 0,
    };
    let behind = crate::ahead::behind().is_some();
    for k in numbers {
        let handle = table + u64::from(k) * 32;
        let first_two = match crate::descriptor::view(handle) {
            Some(crate::descriptor::View::Constant(at, size)) if size >= 8 => {
                let mut bytes = [0u8; 8];
                copy_mapped(bytes.as_mut_ptr(), at as *const u8, 8, false);
                let [a, b, c, d, e, f, g, h] = bytes;
                Some([u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h])])
            }
            _ => None,
        };
        if life::asked(shader)
            && let Some((at, len)) = small_result(handle)
        {
            life::recorded(at, len);
        }
        let words = crate::descriptor::record_at(handle);
        all.push(Read { shader, draw, root, k, handle, heap, place: first + k, fresh, words, first: first_two, behind });
    }
}

/// The title memory a slot names now, a constant buffer's too: its address and
/// bytes.
pub(super) fn range(handle: u64) -> Option<(u64, u64)> {
    match crate::descriptor::view(handle) {
        Some(crate::descriptor::View::Constant(at, size)) => Some((at, u64::from(size))),
        _ => buffer(handle),
    }
}

/// How many bytes a [`Rule`] looks at: so many, or the dword at a byte of its
/// first range, and four more, times this.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bytes {
    All(u64),
    Each(u64, u64),
}

/// `VICTORY_SEEN_FOLLOW=<rule>+<rule>…`: ranges that the draws asked about read
/// by a number that another of their ranges holds. A rule is
/// `<root>.<descriptor>.<byte>.<mask>.<each>=<root>.<descriptor>.<bytes>`: the
/// dword at `byte` of what the first descriptor names, under a mask (hex) and
/// times `each`, is where in what the second names `bytes` are looked at too.
/// `heap.<bytes>` in place of the second: the slot of that number in the
/// title's heap, from the start of what it names. `<byte>x<each>` for `bytes`:
/// see [`Bytes`]. In the file ([`keep`]) their root parameter is 15 and their
/// descriptor the rule's number.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Rule {
    from: (u8, u32),
    byte: u64,
    mask: u32,
    each: u64,
    to: Option<(u8, u32)>,
    bytes: Bytes,
}

fn rule(text: &str) -> Option<Rule> {
    let (from, to) = text.split_once('=')?;
    let mut from = from.split('.');
    let mut next = || from.next().map(str::trim);
    let (root, k, byte) = (next()?.parse().ok()?, next()?.parse().ok()?, next()?.parse().ok()?);
    let (mask, each) = (u32::from_str_radix(next()?, 16).ok()?, next()?.parse().ok()?);
    let (to, bytes) = to.trim().rsplit_once('.')?;
    let bytes = match bytes.split_once('x') {
        Some((byte, each)) => Bytes::Each(byte.parse().ok()?, each.parse().ok()?),
        None => Bytes::All(bytes.parse().ok()?),
    };
    let to = match to.split_once('.') {
        Some((root, k)) => Some((root.parse().ok()?, k.parse().ok()?)),
        None => (to == "heap").then_some(None)?,
    };
    Some(Rule { from: (root, k), byte, mask, each, to, bytes })
}

/// The ranges that the rules name for the draws of `reads`, as [`Before::named`]
/// has them.
pub(super) fn followed(reads: &[Read]) -> Vec<Named> {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    let rules = RULES.get_or_init(|| std::env::var("VICTORY_SEEN_FOLLOW").unwrap_or_default().split('+').filter_map(rule).collect());
    let mut found = Vec::new();
    if rules.is_empty() {
        return found;
    }
    for reads in reads.chunk_by(|a, b| a.draw == b.draw) {
        let named = |(root, k): (u8, u32)| reads.iter().find(|r| (r.root, r.k) == (root, k)).and_then(|r| range(r.handle));
        for (number, rule) in rules.iter().enumerate() {
            let Some((at, len)) = named(rule.from) else { continue };
            let dword = |byte: u64| {
                let mut bytes = [0u8; 4];
                (byte + 4 <= len).then(|| copy_mapped(bytes.as_mut_ptr(), (at + byte) as *const u8, 4, false))?;
                Some(u32::from_le_bytes(bytes))
            };
            let Some(n) = dword(rule.byte).map(|n| u64::from(n & rule.mask)) else { continue };
            let bytes = match rule.bytes {
                Bytes::All(bytes) => bytes,
                Bytes::Each(byte, each) => dword(byte).map_or(0, |n| (u64::from(n) + 4) * each),
            };
            let (there, off) = match rule.to {
                Some(to) => (named(to), n * rule.each),
                None => (range(reads[0].heap + n * 32), 0),
            };
            if let Some((start, len)) = there.filter(|t| off < t.1 && bytes > 0) {
                let bytes = bytes.min(len - off).min(largest() as u64);
                found.push(Named { root: 15, k: number as u32, ..reads[0].named(start + off, bytes) });
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// The short buffer that a slot has shaders write: its address and bytes.
fn small_result(handle: u64) -> Option<(usize, usize)> {
    use crate::descriptor::View;
    let view = crate::descriptor::view(handle).filter(|v| matches!(v, View::Unordered(..) | View::Placed(true, ..)))?;
    let (at, len) = crate::descriptor::host::buffer_range(&view)?;
    (1..=life::MOST).contains(&(len as usize)).then_some((at as usize & !3, len as usize))
}

/// The buffer a slot names now: its address and bytes.
pub(super) fn buffer(handle: u64) -> Option<(u64, u64)> {
    crate::descriptor::view(handle).as_ref().and_then(crate::descriptor::host::buffer_range)
}

struct Job {
    frame: u64,
    submission: u64,
    value: u64,
    fence: ID3D12Fence,
    sent: Instant,
    /// When the submissions before it had run.
    began: Option<Instant>,
    reads: Vec<Read>,
    /// By slot of the card's heap: what it held when the submission was sent,
    /// what it was seen to hold last, and when that changed.
    slots: BTreeMap<u32, ([u8; 32], [u8; 32], Vec<Instant>)>,
    /// The records the slots of tables made for draws were made of, as looked
    /// at again ([`super::super::slots`]).
    anew: std::collections::HashMap<u32, u64>,
    wrong: Vec<String>,
    /// Slots recorded with another record than the title has there now; those
    /// that show nothing in place of it, or something else; and those of
    /// tables made for the draw that hold something else.
    counts: [usize; 4],
}

/// The submission is about to go to the card, which then signals `value`.
pub(in crate::host) fn sent(runs: &[&HostList], submission: u64, value: u64, fence: &ID3D12Fence) {
    let mut reads: Vec<Read> = Vec::new();
    for list in runs {
        let more = std::mem::take(&mut list.deferred().asked.tables);
        let from = reads.last().map_or(0, |r| r.draw + 1);
        reads.extend(more.into_iter().map(|r| Read { draw: r.draw + from, ..r }));
    }
    let mut lives: Vec<usize> = reads.iter().filter(|r| life::asked(r.shader)).filter_map(|r| small_result(r.handle)).map(|r| r.0).collect();
    lives.dedup();
    if !lives.is_empty() {
        life::sent(lives, submission, value, fence);
    }
    // (Kept in a file, what the ranges held is looked at there; the slots of
    // many shaders' draws would take a thread to themselves.)
    if reads.is_empty() || keep::on() {
        return;
    }
    let mut places: Vec<u32> = reads.iter().filter(|r| !r.fresh || !every()).map(|r| r.place).collect();
    places.sort_unstable();
    places.dedup();
    let bytes = crate::descriptor::host::slots_now(&places);
    let anew = runs.iter().flat_map(|list| list.deferred().slots.iter().map(|slot| (slot.index, slot.record)).collect::<Vec<_>>()).collect();
    let slots = places.into_iter().zip(bytes).map(|(place, (bytes, _))| (place, (bytes, bytes, Vec::new()))).collect();
    let mut job = Job {
        frame: crate::queue::presented(),
        submission,
        value,
        fence: fence.clone(),
        sent: Instant::now(),
        began: None,
        reads,
        slots,
        anew,
        wrong: Vec::new(),
        counts: [0; 4],
    };
    job.first();
    static TO: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let (to, from) = std::sync::mpsc::channel();
        let _ = std::thread::Builder::new().name("seen-tables".into()).spawn(move || watch(&from));
        Mutex::new(to)
    });
    let _ = to.lock().unwrap_or_else(|e| e.into_inner()).send(job);
}

fn watch(from: &Receiver<Job>) {
    let mut jobs: Vec<Job> = Vec::new();
    loop {
        if jobs.is_empty() {
            match from.recv() {
                Ok(job) => jobs.push(job),
                Err(_) => return,
            }
        }
        jobs.extend(from.try_iter());
        jobs.retain_mut(|job| {
            let now = Instant::now();
            let changed = job.changed();
            // SAFETY: a plain query.
            let done = unsafe { job.fence.GetCompletedValue() };
            if job.began.is_none() && done + 1 >= job.value {
                job.began = Some(now);
            }
            if done >= job.value {
                job.tell(now);
                return false;
            }
            for (place, bytes) in changed {
                if let Some(slot) = job.slots.get_mut(&place) {
                    slot.1 = bytes;
                    slot.2.push(now);
                }
            }
            true
        });
        std::thread::sleep(std::time::Duration::from_micros(500));
    }
}

fn key(words: Option<[u32; 3]>) -> u64 {
    words.map_or(0, |[_, i, generation]| u64::from(generation) << 32 | u64::from(i))
}

impl Job {
    /// What is wrong with the slots as the submission goes.
    fn first(&mut self) {
        let mut seen = std::collections::HashSet::new();
        let made = crate::descriptor::host::slots_now(&self.reads.iter().map(|r| r.place).collect::<Vec<_>>());
        use crate::descriptor::host::told;
        for (r, (_, made)) in self.reads.iter().zip(made) {
            let then = self.anew.get(&r.place).filter(|_| r.fresh).copied().unwrap_or(key(r.words));
            let now = key(crate::descriptor::record_at(r.handle));
            if now == then && (r.fresh || made == now) {
                continue;
            }
            // (Another record may say the same.)
            let other = |key: u64| key != now && told(key) != told(now);
            let mut what = Vec::new();
            if now != then {
                self.counts[0] += 1;
                if !every() || other(then) {
                    what.push(format!("recorded with [{}] ({then:x} then, {now:x} now)", told(then)));
                }
                self.counts[3] += usize::from(r.fresh && other(then));
            }
            if !r.fresh && other(made) {
                self.counts[if made == 0 { 1 } else { 2 }] += 1;
                what.push(format!("made from [{}]", told(made)));
            }
            if !what.is_empty() && seen.insert((r.place, r.handle)) && self.wrong.len() < 24 {
                self.wrong.push(format!(
                    "{:06x} d{}{} s{}+{}{} {} [{}] {}",
                    r.shader >> 40,
                    r.draw,
                    if r.behind { "b" } else { "" },
                    r.root,
                    8 * r.k,
                    if r.fresh { "*" } else { "" },
                    r.place,
                    told(now),
                    what.join(", ")
                ));
            }
        }
    }

    /// The slots that hold something else than when looked at last.
    fn changed(&self) -> Vec<(u32, [u8; 32])> {
        let places: Vec<u32> = self.slots.keys().copied().collect();
        let now = crate::descriptor::host::slots_now(&places);
        places.into_iter().zip(now).filter(|(place, now)| self.slots[place].1 != now.0).map(|(place, now)| (place, now.0)).collect()
    }

    fn tell(&self, ended: Instant) {
        let ms = |at: Instant| at.saturating_duration_since(self.sent).as_secs_f64() * 1e3;
        let mut during = Vec::new();
        let mut n = 0;
        for (place, (_, _, changes)) in &self.slots {
            if changes.is_empty() {
                continue;
            }
            n += 1;
            if during.len() < 24
                && let Some(r) = self.reads.iter().find(|r| r.place == *place)
            {
                let at: Vec<String> = changes.iter().take(3).map(|&at| format!("{:.1}", ms(at))).collect();
                during.push(format!(
                    "s{}+{}{} {place} of {} [{}] at {} ms",
                    r.root,
                    8 * r.k,
                    if r.fresh { "*" } else { "" },
                    self.reads.iter().filter(|r| r.place == *place).count(),
                    crate::descriptor::host::told(key(r.words)),
                    at.join(" ")
                ));
            }
        }
        let [rewritten, null, other, older] = self.counts;
        if every() && n + null + other + older == 0 {
            return;
        }
        tracing::info!(
            "seen-tables f{} s{} {:x}: draws {} slots {} afresh {} rewritten {rewritten} null {null} other {other} older {older} \
             changed-while-it-ran {n}; ran {:.1} to {:.1} ms{}{}{}{}",
            self.frame,
            self.submission,
            self.reads[0].shader,
            self.reads.last().map_or(0, |r| r.draw + 1),
            self.slots.len(),
            self.reads.iter().filter(|r| r.fresh).map(|r| r.place).collect::<std::collections::HashSet<_>>().len(),
            self.began.map_or(-1.0, ms),
            ms(ended),
            if self.wrong.is_empty() { "" } else { "; as sent: " },
            self.wrong.join(" | "),
            if during.is_empty() { "" } else { "; meanwhile: " },
            during.join(" | "),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_says_where_a_range_leads() {
        let bones = Rule { from: (1, 8), byte: 40, mask: 0xffff_ffff, each: 48, to: Some((0, 1)), bytes: Bytes::All(12288) };
        assert_eq!(rule("1.8.40.ffffffff.48=0.1.12288"), Some(bones));
        let out = Rule { from: (1, 8), byte: 52, mask: 0xff_ffff, each: 16, to: Some((0, 25)), bytes: Bytes::Each(56, 12) };
        assert_eq!(rule("1.8.52.ffffff.16=0.25.56x12"), Some(out));
        let mesh = Rule { from: (1, 8), byte: 64, mask: 0x1f_ffff, each: 0, to: None, bytes: Bytes::All(256) };
        assert_eq!(rule("1.8.64.1fffff.0=heap.256"), Some(mesh));
        assert_eq!(rule("1.8.64.1fffff.0=pile.256"), None);
        assert_eq!(rule("1.8.64=0.1.256"), None);
    }
}
