//! Diagnostics (`VICTORY_SEEN_LIFE=<shader>,<shader>…`: compute shaders that
//! `VICTORY_SEEN_TABLES` asks about too; off by default): the life of the
//! small results a shader leaves for the title's CPU.
//!
//! The title reads some results of its shaders with the CPU: a dword that says
//! whether the sun can be seen, say, of which it may set 0 before each frame's
//! dispatch. What our side lands there, what the title sets, and when, says
//! whether the title could read a value no shader left. So the ranges of up to
//! [`MOST`] bytes that the shaders asked about write are looked at every
//! fraction of a millisecond from the first time on, and each change is told
//! (`seen-life`), with the dispatch recorded, sent and run.

use super::*;

/// The largest result looked at (bytes).
pub(super) const MOST: usize = 64;

struct Look {
    at: usize,
    len: usize,
    held: Vec<u32>,
}

#[derive(Default)]
struct Lives {
    looks: Vec<Look>,
    /// Sent and not yet run: submission, fence value, fence, addresses.
    sent: Vec<(u64, u64, Option<ID3D12Fence>, Vec<usize>)>,
}

static LIVES: Mutex<Option<Lives>> = Mutex::new(None);

pub(super) fn asked(shader: u64) -> bool {
    static ASKED: OnceLock<Vec<u64>> = OnceLock::new();
    ASKED
        .get_or_init(|| {
            let value = std::env::var("VICTORY_SEEN_LIFE").unwrap_or_default();
            value.split(',').filter_map(|v| u64::from_str_radix(v.trim(), 16).ok()).collect()
        })
        .contains(&shader)
}

fn told(at: usize, what: std::fmt::Arguments) {
    tracing::info!("seen-life {at:#x} f{} F{} {} ms: {what}", crate::queue::presented(), crate::frame::current(), now_ms());
}

/// A dispatch of a shader asked about is recorded, and writes `[at, at + len)`.
pub(super) fn recorded(at: usize, len: usize) {
    told(at, format_args!("recorded"));
    let mut lives = LIVES.lock().unwrap_or_else(|e| e.into_inner());
    let new = lives.is_none();
    let all = lives.get_or_insert_default();
    if !all.looks.iter().any(|look| look.at == at) {
        all.looks.push(Look { at, len, held: Vec::new() });
    }
    drop(lives);
    if new {
        let _ = std::thread::Builder::new().name("seen-life".into()).spawn(watch);
    }
}

/// The submission that has the dispatches that write at `places` goes out.
pub(super) fn sent(places: Vec<usize>, submission: u64, value: u64, fence: &ID3D12Fence) {
    for &at in &places {
        told(at, format_args!("sent s{submission}"));
    }
    if let Some(all) = LIVES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        all.sent.push((submission, value, Some(fence.clone()), places));
    }
}

fn held(at: usize, len: usize) -> Vec<u32> {
    // SAFETY: a view of the title's names the memory, which it keeps; a dword
    // is read whole.
    (0..len.div_ceil(4)).map(|i| unsafe { ((at + 4 * i) as *const u32).read_volatile() }).collect()
}

fn watch() {
    loop {
        if let Some(all) = LIVES.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            for look in &mut all.looks {
                let now = held(look.at, look.len);
                if now != look.held {
                    let was = std::mem::replace(&mut look.held, now);
                    told(look.at, format_args!("{was:x?} -> {:x?}", look.held));
                }
            }
            all.sent.retain(|(submission, value, fence, places)| {
                // SAFETY: a plain query.
                let ran = fence.as_ref().is_none_or(|fence| unsafe { fence.GetCompletedValue() } >= *value);
                if ran {
                    for &at in places {
                        told(at, format_args!("s{submission} ran"));
                    }
                }
                !ran
            });
        }
        std::thread::sleep(std::time::Duration::from_micros(200));
    }
}
