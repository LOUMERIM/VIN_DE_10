//! Diagnostics (`VICTORY_LOOK_AT=de460401:4.0,5.0`; needs `VICTORY_MARKS`; off by default):
//! what a program of the title's finds in the small buffers of its tables, as the card has it.
//!
//! The program named (a part of its name in the marks) takes loop bounds from two buffers of 16
//! and 20 bytes the CPU writes, and with zeros there it never ends (2026-12-27, S42). So behind
//! every submission that runs it, a pass of ours reads the first 32 bytes behind the same slots
//! of the view heap (root constant `word`, slot `offset` of the table it names) and leaves them
//! in memory of the PC, beside what title memory and the copy's CPU side held when the
//! submission was made. What differs, or has a zero among its first two words, is told: whether
//! it is the bytes that did not go up, the slot, or the title that was not done writing.

//!
//! `a5b1c338:4.3+e0` looks at the 32 bytes from byte 0xe0 on instead, and tells when the
//! numbers there jump (the sun's direction, S38).
//!
//! `4a05640e+c47e03e0:4.21+f0=336;8` looks at a table of records of 336 bytes, in the one that
//! root constant 8 names, from byte 0xf0 on: where the part of a shared buffer is that the run
//! writes, and where the one it reads was (`super::moved`; S51). Told is a run whose card had
//! other numbers there than title memory, and a step (the runs of a submission) with a part
//! read where the step before wrote none: that run took another character's state.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use super::*;

struct Asked {
    programs: Vec<String>,
    /// Root constant and slot of its table, and the byte to look from.
    slots: Vec<(usize, u32, u32)>,
    /// Of each slot: the bytes of a record, and the root constant that says which one.
    records: Vec<Option<(u32, usize)>>,
}

impl Asked {
    fn names(&self, what: &str) -> bool {
        self.programs.iter().any(|p| what.contains(p.as_str()))
    }
}

/// `4.3`, `4.3+e0` or `4.21+f0=336;8`.
fn slot_of(text: &str) -> Option<((usize, u32, u32), Option<(u32, usize)>)> {
    let (text, record) = match text.split_once('=') {
        Some((text, record)) => {
            let (size, which) = record.split_once(';')?;
            (text, Some((size.parse().ok()?, which.parse().ok()?)))
        }
        None => (text, None),
    };
    let (text, from) = text.split_once('+').unwrap_or((text, "0"));
    let (w, o) = text.split_once('.')?;
    Some(((w.parse().ok()?, o.parse().ok()?, u32::from_str_radix(from, 16).ok()? & !15), record))
}

fn asked() -> Option<&'static Asked> {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let text = std::env::var("VICTORY_LOOK_AT").ok()?;
            let (programs, slots) = text.trim().split_once(':')?;
            let programs: Vec<String> = programs.split('+').filter(|p| !p.is_empty()).map(String::from).collect();
            let (slots, records): (Vec<_>, Vec<_>) = slots.split(',').filter_map(slot_of).unzip();
            (!programs.is_empty() && !slots.is_empty()).then_some(Asked { programs, slots, records })
        })
        .as_ref()
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=3, b0), DescriptorTable(SRV(t0)), UAV(u0)"
cbuffer Look : register(b0) { uint to; uint number; uint from; };
ByteAddressBuffer it : register(t0);
RWByteAddressBuffer found : register(u0);
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void main() {
    found.Store4(to, it.Load4(from));
    found.Store4(to + 16, it.Load4(from + 16));
    found.Store(to + 32, number);
}
"#;

/// Looks whose answers are kept, and the bytes of one.
const LOOKS: usize = 4096;
const ANSWER: usize = 64;
/// Submissions whose lists are kept before the first is used again.
const LISTS: usize = 128;
/// Looks told in all.
const TOLD: u64 = 400;

type Bytes = Option<[u32; 8]>;

struct Look {
    number: u32,
    slot: u32,
    place: (usize, u32, u32),
    /// The record looked at, and the submission it was looked at behind.
    record: Option<u32>,
    step: u64,
    /// It is the raw twin of the slot the program names.
    twin: bool,
    /// The slot has a twin.
    beside: bool,
    /// Title address, if a copy of ours is behind the slot.
    title: Option<usize>,
    frame: u64,
    at_ms: u64,
    was: Bytes,
    held: Bytes,
    /// The title's record of the slot when the dispatch was recorded and when it was submitted.
    recorded: Bytes,
    submitted: Bytes,
    /// Of a slot with no copy of the card's behind it: its bytes, whose they are, what was
    /// done to it.
    how: String,
}

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    /// The answers' memory, held for good.
    found: ID3D12Resource,
    answers: usize,
}

#[derive(Default)]
struct State {
    lists: Vec<(ID3D12CommandAllocator, ID3D12GraphicsCommandList)>,
    sent: usize,
    waiting: std::collections::VecDeque<Look>,
    number: u32,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static SAID: AtomicU64 = AtomicU64::new(0);
/// Slots that showed nothing, whose twins do.
static NULLS: AtomicU64 = AtomicU64::new(0);
static LOOKED: AtomicU64 = AtomicU64::new(0);
static WRONG: AtomicU64 = AtomicU64::new(0);
/// Slots whose record was another when the dispatch was recorded.
static CHANGED: AtomicU64 = AtomicU64::new(0);

fn pass(host: &Host) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let code = compile(SOURCE, windows::core::s!("main"), windows::core::s!("cs_5_1")).ok()?;
        let (found, answers) = host.shared_buffer((LOOKS * ANSWER) as u64)?;
        // SAFETY: the code lives through the calls, the root signature is inside it; a mapping
        // of the size asked for.
        unsafe {
            std::ptr::write_bytes(answers, 0, LOOKS * ANSWER);
            let root: ID3D12RootSignature = host.device.CreateRootSignature(0, &code).ok()?;
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            let pso = host.device.CreateComputePipelineState(&desc).ok();
            drop(std::mem::ManuallyDrop::into_inner(desc.pRootSignature));
            tracing::info!("what {} finds in its tables is looked at (VICTORY_LOOK_AT)", asked().map_or_else(String::new, |a| a.programs.join(" and ")));
            Some(Pass { root, pso: pso?, found, answers: answers as usize })
        }
    })
    .as_ref()
}

/// The title's record of `slot`; none for a slot of ours.
fn record_of(slot: u32) -> Bytes {
    let at = crate::descriptor::with_view_heap_at(|host, start| (slot < host.count()).then(|| start as usize + slot as usize * 32))??;
    let mut bytes = [0u8; 32];
    read_into(at as *const u8, &mut bytes).then(|| words(&bytes)).flatten()
}

/// What the slots held when a dispatch of the program was recorded, by list and first constants.
static RECORDED: Mutex<Vec<((usize, marks::Constants), Vec<Bytes>)>> = Mutex::new(Vec::new());

/// The dispatch `what` is being recorded in `list` with `constants`.
pub(super) fn recorded(list: usize, what: &str, constants: &marks::Constants) {
    let Some(asked) = asked().filter(|a| a.names(what)) else { return };
    let held = asked.slots.iter().map(|&(word, offset, _)| constants.get(word).and_then(|w| record_of(w / 32 + offset))).collect();
    let mut all = RECORDED.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|r| r.0 != (list, *constants));
    if all.len() >= 64 {
        all.remove(0);
    }
    all.push(((list, *constants), held));
}

fn words(bytes: &[u8]) -> Bytes {
    let mut all = [0u32; 8];
    for (to, from) in all.iter_mut().zip(bytes.chunks_exact(4)) {
        *to = u32::from_le_bytes([from[0], from[1], from[2], from[3]]);
    }
    (bytes.len() >= 32).then_some(all)
}

/// A list that looks, to go behind `runs` in their submission; none if they do not run it.
pub(super) fn behind(host: &Host, runs: &[&HostList]) -> Option<ID3D12CommandList> {
    let asked = asked()?;
    let of = |r: &&HostList| {
        let key = r.list.as_raw() as usize;
        let runs = asked.programs.iter().flat_map(|p| marks::constants_of(&r.list, p));
        runs.map(move |c| (key, c)).collect::<Vec<_>>()
    };
    let found: Vec<(usize, marks::Constants)> = runs.iter().flat_map(of).collect();
    if found.is_empty() {
        return None;
    }
    let pass = pass(host)?;
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let state = state.get_or_insert_with(State::default);
    tell(state, pass, false);
    if state.lists.len() < LISTS {
        state.lists.push(host.make_prelude()?);
    }
    let (allocator, list) = state.lists[state.sent % state.lists.len()].clone();
    state.sent += 1;
    // SAFETY: a list and allocator last used 128 submissions ago; the heap and the pass stay;
    // the answers' ring holds the place written.
    unsafe {
        allocator.Reset().ok()?;
        list.Reset(&allocator, None).ok()?;
        crate::descriptor::with_view_heap(|heap| list.SetDescriptorHeaps(&[Some(heap.heap.clone())]))?;
        list.SetComputeRootSignature(&pass.root);
        list.SetPipelineState(&pass.pso);
        list.SetComputeRootUnorderedAccessView(2, pass.found.GetGPUVirtualAddress());
        for key in found {
            let constants = key.1;
            let then = {
                let all = RECORDED.lock().unwrap_or_else(|e| e.into_inner());
                all.iter().find(|r| r.0 == key).map(|r| r.1.clone()).unwrap_or_default()
            };
            // (Each slot and its raw twin, which programs read constant buffers through.)
            let both = asked.slots.iter().enumerate().flat_map(|(i, &s)| [(i, s, false), (i, s, true)]);
            for (i, (word, offset, from), twin) in both {
                let Some(slot) = constants.get(word).map(|w| w / 32 + offset) else { continue };
                let record = asked.records[i].and_then(|(size, which)| constants.get(which).map(|&n| (size, n)));
                let from = from + record.map_or(0, |(size, n)| size.wrapping_mul(n));
                let beside = crate::descriptor::host::twin_of(slot);
                let slot = match beside {
                    Some(at) if twin => at,
                    None if twin => continue,
                    _ => slot,
                };
                if twin && record.is_some() {
                    continue;
                }
                let Some((gpu, bytes)) = crate::descriptor::host::slot_shown(slot) else { continue };
                state.number += 1;
                let place = state.number as usize % LOOKS * ANSWER;
                list.SetComputeRoot32BitConstants(0, 3, [place as u32, state.number, from].as_ptr().cast(), 0);
                list.SetComputeRootDescriptorTable(1, gpu);
                list.Dispatch(1, 1, 1);
                let va = bytes.as_ref().and_then(crate::book::of_gcn).filter(|b| !b.0).map(|b| b.1 + u64::from(from));
                let copy = va.and_then(crate::shadow::on_card_at);
                let title = copy.as_ref().map(|(s, at)| s.span().0 as usize + at);
                let mut now = [0u8; 32];
                let how = if title.is_none() {
                    format!(
                        "; shown {bytes:x?}: {}; {}",
                        va.map_or_else(String::new, |va| format!("{va:#x}, {}", crate::shadow::whose(va))),
                        crate::descriptor::host::how::told(constants.get(word).map_or(0, |w| w / 32 + offset))
                    )
                } else {
                    String::new()
                };
                state.waiting.push_back(Look {
                    how,
                    number: state.number,
                    slot,
                    twin,
                    beside: beside.is_some(),
                    place: (word, offset, from),
                    record: record.map(|r| r.1),
                    step: state.sent as u64,
                    title,
                    frame: crate::frame::current(),
                    at_ms: crate::host::now_ms(),
                    was: title.filter(|t| read_into(*t as *const u8, &mut now)).and_then(|_| words(&now)),
                    held: copy.and_then(|(s, at)| words(&s.card_held(at, 32))),
                    recorded: then.get(i).copied().flatten(),
                    submitted: record_of(slot),
                });
            }
        }
        list.Close().ok()?;
    }
    list.cast().ok()
}

/// The parts the last steps wrote, the newest at the end: the step's number and the places.
static STEPS: Mutex<std::collections::VecDeque<(u64, Vec<u32>)>> = Mutex::new(std::collections::VecDeque::new());
/// Lines for runs of records, told apart from the others ([`TOLD`]): a place that loads has hundreds.
static RECORDS_SAID: AtomicU64 = AtomicU64::new(0);

/// A run of step `step` writes the part at `now` and reads the one at `before`: how many steps
/// ago that one was written last (1: by the step before, as it should be; 0: by none that is
/// remembered), and how many parts this step has so far and the one before had.
fn chained(step: u64, now: u32, before: u32) -> (usize, usize, usize) {
    let mut steps = STEPS.lock().unwrap_or_else(|e| e.into_inner());
    if steps.back().is_none_or(|s| s.0 != step) {
        if steps.len() == 16 {
            steps.pop_front();
        }
        steps.push_back((step, Vec::new()));
    }
    steps.back_mut().expect("just there").1.push(now);
    let ago = steps.iter().rev().skip(1).position(|s| s.1.contains(&before)).map_or(0, |i| i + 1);
    let last = steps.iter().rev().nth(1).map_or(0, |s| s.1.len());
    // (The first step has none before it.)
    (if steps.len() == 1 { 1 } else { ago }, steps.back().map_or(0, |s| s.1.len()), last)
}

/// Reads the answers that have come; `all`: also says those that have not (the card is gone).
fn tell(state: &mut State, pass: &Pass, all: bool) {
    while let Some(look) = state.waiting.front() {
        // SAFETY: inside the mapping, which stays; the card writes whole words.
        let got: [u32; 9] = unsafe {
            let at = (pass.answers + look.number as usize % LOOKS * ANSWER) as *const u32;
            std::array::from_fn(|i| at.add(i).read_volatile())
        };
        // (Behind the last answer of a submission still in the air nothing has come either.)
        let come = got[8] == look.number && state.number - look.number >= 8;
        if !come && !all && state.waiting.len() < LOOKS / 2 {
            return;
        }
        let look = state.waiting.pop_front().expect("the front");
        let card: [u32; 8] = std::array::from_fn(|i| got[i]);
        // (From a byte on: words 3 to 5 count, the direction; a clock may stand beside it.)
        let part = match look.record {
            Some(_) => 0..2,
            None if look.place.2 == 0 => 0..4,
            None => 3..6,
        };
        let same = |b: Bytes| b.is_none_or(|b| b[part.clone()] == card[part.clone()]);
        // (What the slot showed as the submission was made ready is where `title` comes from: if
        // that is not what the title's record names, the slot was put right only after that.)
        let late = look.submitted.zip(look.title).is_some_and(|(record, title)| look.place.2 == 0 && record[1] != title as u32);
        let mut wrong = !come || late || !same(look.was) || !same(look.held);
        if let Some(record) = look.record {
            let (ago, parts, last) = if come { chained(look.step, card[0], card[1]) } else { (0, 0, 0) };
            LOOKED.fetch_add(1, Relaxed);
            if !wrong && ago == 1 {
                continue;
            }
            WRONG.fetch_add(1, Relaxed);
            if RECORDS_SAID.fetch_add(1, Relaxed) < 10 * TOLD {
                tracing::warn!(
                    "part {} in frame {} at {:.2} s, step {}: record {record} writes {} and reads {}, written {ago} steps ago (run {parts} of the step, \
                     {last} in the one before); it ends in {:x?}; title memory had {:?}, the copy {:?}",
                    if wrong { "NOT AS THE TITLE HAS IT" } else { "not of the step before" },
                    look.frame,
                    look.at_ms as f64 / 1e3,
                    look.step,
                    card[0],
                    card[1],
                    &card[2..],
                    look.was.map(|w| [w[0], w[1]]),
                    look.held.map(|w| [w[0], w[1]]),
                );
            }
            continue;
        } else if look.place.2 == 0 {
            wrong |= card[0] == 0 || card[1] == 0;
        } else {
            type Lasts = Vec<((usize, u32, u32, bool), [u32; 8])>;
            static LAST: Mutex<Lasts> = Mutex::new(Vec::new());
            // (A slot that shows nothing beside a twin that does is as it should be.)
            if !look.twin && look.beside && look.title.is_none() {
                NULLS.fetch_add(1, Relaxed);
                continue;
            }
            let last = {
                let mut lasts = LAST.lock().unwrap_or_else(|e| e.into_inner());
                let key = (look.place.0, look.place.1, look.place.2, look.twin);
                match lasts.iter_mut().find(|l| l.0 == key) {
                    Some(last) => Some(std::mem::replace(&mut last.1, card)),
                    None => {
                        lasts.push((key, card));
                        None
                    }
                }
            };
            let far = |(a, b): (&u32, &u32)| (f32::from_bits(*a) - f32::from_bits(*b)).abs() > 0.05;
            wrong |= last.is_none_or(|last| last[3..6].iter().zip(&card[3..6]).any(far)) || card[3..6] == [0; 3] || card == [0; 8];
        }
        LOOKED.fetch_add(1, Relaxed);
        CHANGED.fetch_add(u64::from(look.recorded.is_some() && look.recorded != look.submitted), Relaxed);
        if !wrong {
            continue;
        }
        WRONG.fetch_add(1, Relaxed);
        if SAID.fetch_add(1, Relaxed) < TOLD || all {
            let mut now = [0u8; 32];
            let now = look.title.filter(|t| read_into(*t as *const u8, &mut now)).and_then(|_| words(&now));
            tracing::warn!(
                "looked at (VICTORY_LOOK_AT) in frame {} at {:.2} s, step {} record {:?}{}: word {} + {}, from {:#x}, slot {}{}, title {:x?}: the card has {}{card:x?}; title memory had {:x?}, the copy {:x?}; title memory has now {now:x?}; the slot's record when recorded {:x?}, when submitted {:x?}{}",
                look.frame,
                look.at_ms as f64 / 1e3,
                look.step,
                look.record,
                if late { ", the slot showed something else as this was made ready" } else { "" },
                look.place.0,
                look.place.1,
                look.place.2,
                look.slot,
                if look.twin { " (its twin)" } else { "" },
                look.title,
                if come { "" } else { "not answered: " },
                look.was,
                look.held,
                look.recorded,
                look.submitted,
                look.how,
            );
        }
    }
}

/// For the report of a device that is gone: the looks not answered.
pub(super) fn at_loss() {
    let Ok(mut state) = STATE.try_lock() else { return };
    if let (Some(state), Some(host)) = (state.as_mut(), host())
        && let Some(pass) = pass(host)
    {
        tell(state, pass, true);
    }
}

/// For the frame-rate line.
pub(crate) fn line(frames: f64) {
    let (looked, wrong, changed) = (LOOKED.swap(0, Relaxed), WRONG.swap(0, Relaxed), CHANGED.swap(0, Relaxed));
    if looked > 0 {
        tracing::info!(
            "looked at (VICTORY_LOOK_AT): {:.1} per frame, {wrong} not as title memory had it, or with a zero; {changed} slots written since the dispatch was recorded; {} showed nothing, their twins did",
            looked as f64 / frames,
            NULLS.swap(0, Relaxed)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_read_with_their_byte_and_record() {
        assert_eq!(slot_of("4.0"), Some(((4, 0, 0), None)));
        assert_eq!(slot_of("4.3+e0"), Some(((4, 3, 0xe0), None)));
        assert_eq!(slot_of("4.21+f0=336;8"), Some(((4, 21, 0xf0), Some((336, 8)))));
        assert_eq!(slot_of("4.21+f0=336"), None);
    }

    #[test]
    fn a_part_read_where_none_was_written_is_told() {
        assert_eq!((chained(1, 100, 7), chained(1, 200, 8)), ((1, 1, 0), (1, 2, 0)));
        assert_eq!((chained(2, 300, 100), chained(2, 100, 200)), ((1, 1, 2), (1, 2, 2)));
        assert_eq!(chained(3, 100, 200), (2, 1, 2), "step 1 wrote it, step 2 did not");
        assert_eq!(chained(3, 200, 9), (0, 2, 2));
    }
}
