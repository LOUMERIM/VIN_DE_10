//! Diagnostics (`VICTORY_SLOTS_ALOFT=1`; off by default): whether the title's slots that draws
//! read in place ([`super::slots`]) stay as they were while the card runs the submission whose
//! lists read them.
//!
//! What a slot holds counts when the draw runs. One that shows nothing for a moment gives its
//! draw zeros: a sun without a direction (red, on the horizon), a mesh that is nowhere, a
//! material that is black (S36, S38: a frame each, every other minute in the shop). So the
//! descriptors as the card has them are read when a submission goes to it and again when it
//! has finished, before anybody is told so, and what differs is told by its slot.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::*;
use crate::descriptor;

struct Seen {
    heap: usize,
    handle: u64,
    index: u32,
    shown: [u32; 8],
    made: u64,
}

struct Aloft {
    number: u64,
    frame: u64,
    at_ms: u64,
    seen: Vec<Seen>,
}

static ALOFT: Mutex<std::collections::VecDeque<Aloft>> = Mutex::new(std::collections::VecDeque::new());
/// Since the last frame line: submissions, slots looked at; those that showed nothing though the
/// title names something, those that showed another record's view, as a submission went; those
/// that had changed when it had finished, and those of them that showed nothing then; microseconds.
static STATS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static SAID: AtomicU64 = AtomicU64::new(0);
const TOLD: u64 = 3000;

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_SLOTS_ALOFT").is_ok_and(|v| v == "1"))
}

fn kind(handle: u64) -> &'static str {
    match descriptor::view(handle) {
        Some(descriptor::View::Constant(..)) => "constants",
        Some(view) if descriptor::host::is_texture_view(&view) => "a texture",
        Some(view) if view.is_buffer() => "a buffer",
        Some(_) => "another view",
        None => "nothing",
    }
}

/// Submission `number` with `runs` goes to the card now.
pub(super) fn sent(runs: &[&HostList], number: u64) {
    if !on() {
        return;
    }
    let started = std::time::Instant::now();
    let mut own: Vec<(usize, u32, u64)> = Vec::new();
    for list in runs {
        own.extend(list.deferred().slots.iter().filter(|s| s.in_place).map(|s| (s.heap, s.index, s.handle)));
    }
    own.sort_unstable();
    own.dedup();
    let mut seen = Vec::with_capacity(own.len());
    for of_heap in own.chunk_by(|a, b| a.0 == b.0) {
        descriptor::with_heap_at(of_heap[0].0, |host| {
            for &(heap, index, handle) in of_heap {
                let Some((made, shown)) = host.shown_words(index) else { continue };
                let named = descriptor::record_name(handle);
                if made != named && named != 0 {
                    let nothing = made == 0;
                    STATS[if nothing { 2 } else { 3 }].fetch_add(1, Relaxed);
                    let what = kind(handle);
                    if what != "nothing" && SAID.fetch_add(1, Relaxed) < TOLD {
                        tracing::info!(
                            "aloft f{} s{number}: slot {index} goes showing {} though the title names {what} ({named:x}, made of {made:x}): {shown:x?}",
                            crate::frame::current(),
                            if nothing { "nothing" } else { "another" },
                        );
                    }
                }
                seen.push(Seen { heap, handle, index, shown, made });
            }
        });
    }
    STATS[0].fetch_add(1, Relaxed);
    STATS[1].fetch_add(seen.len() as u64, Relaxed);
    let aloft = Aloft { number, frame: crate::frame::current(), at_ms: now_ms(), seen };
    ALOFT.lock().unwrap_or_else(|e| e.into_inner()).push_back(aloft);
    STATS[6].fetch_add(started.elapsed().as_micros() as u64, Relaxed);
}

/// The card has finished submission `last` and all before it; nobody has been told.
pub(super) fn landed(last: u64) {
    if !on() {
        return;
    }
    let started = std::time::Instant::now();
    loop {
        let flight = {
            let mut aloft = ALOFT.lock().unwrap_or_else(|e| e.into_inner());
            if aloft.front().is_none_or(|a| a.number > last) {
                break;
            }
            aloft.pop_front()
        };
        let Some(flight) = flight else { break };
        let mut changed = 0;
        for of_heap in flight.seen.chunk_by(|a, b| a.heap == b.heap) {
            descriptor::with_heap_at(of_heap[0].heap, |host| {
                for slot in of_heap {
                    let Some((made, shown)) = host.shown_words(slot.index) else { continue };
                    if shown == slot.shown {
                        continue;
                    }
                    changed += 1;
                    STATS[4].fetch_add(1, Relaxed);
                    STATS[5].fetch_add(u64::from(made == 0), Relaxed);
                    if changed <= 12 && SAID.fetch_add(1, Relaxed) < TOLD {
                        tracing::info!(
                            "aloft f{} s{}: slot {} changed while the card ran it ({} ms): made of {:x} {:x?}, now of {made:x} {shown:x?}; the title names {} {:x}",
                            flight.frame,
                            flight.number,
                            slot.index,
                            now_ms().saturating_sub(flight.at_ms),
                            slot.made,
                            slot.shown,
                            kind(slot.handle),
                            descriptor::record_name(slot.handle),
                        );
                    }
                }
            });
        }
        if changed > 0 {
            tracing::info!("aloft f{} s{}: {changed} of {} slots changed while the card ran it", flight.frame, flight.number, flight.seen.len());
        }
    }
    STATS[6].fetch_add(started.elapsed().as_micros() as u64, Relaxed);
}

/// For the frame-rate line.
pub(super) fn line(frames: f64) {
    let [n, slots, nothing, another, changed, gone, us] = std::array::from_fn(|i| STATS[i].swap(0, Relaxed));
    if n > 0 {
        tracing::info!(
            "slots read in place while the card ran (VICTORY_SLOTS_ALOFT): {:.1} submissions and {:.0} slots per frame, {:.2} ms; as they went, {nothing} showed \
             nothing and {another} another record's view; {changed} changed before the card had finished, {gone} of them to nothing",
            n as f64 / frames,
            slots as f64 / frames,
            us as f64 / frames / 1e3
        );
    }
}
