//! Diagnostics (`VICTORY_MOVED_AT=4a05640e+c47e03e0:4.21:8:336:240:244`; needs `VICTORY_MARKS`;
//! off by default): which of a program's runs find their part of a shared buffer elsewhere than
//! the frame before.
//!
//! The title keeps what a simulation knows of every character in one buffer, a part for each,
//! and its record of a character has where its part is now and where it was. The program named
//! reads the part that was while another run of it, with no barrier between, writes the part
//! that is: harmless as long as each part stays in its place, and a race where they move
//! (2026-12-28, S51). So for every submission that runs one of the programs (parts of their
//! names, `+` between) the records are read in title memory: root constant 4 names a table, its
//! slot 21 has the records of 336 bytes, constant 8 says which, and the words at 240 and 244 are
//! the part's place now and before. Reads the PC's memory only.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use super::*;

struct Asked {
    programs: Vec<String>,
    /// Root constant that names the table, and the records' slot in it.
    table: (usize, u32),
    /// Root constant that says which record.
    which: usize,
    /// Bytes of a record, and where in it the place now and before are.
    record: [usize; 3],
}

fn asked() -> Option<&'static Asked> {
    static ASKED: OnceLock<Option<Asked>> = OnceLock::new();
    ASKED.get_or_init(|| std::env::var("VICTORY_MOVED_AT").ok().and_then(|text| parsed(&text))).as_ref()
}

fn parsed(text: &str) -> Option<Asked> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    let [programs, table, which, size, now, before] = parts[..] else { return None };
    let (word, slot) = table.split_once('.')?;
    let asked = Asked {
        programs: programs.split('+').filter(|p| !p.is_empty()).map(String::from).collect(),
        table: (word.parse().ok()?, slot.parse().ok()?),
        which: which.parse().ok()?,
        record: [size.parse().ok()?, now.parse().ok()?, before.parse().ok()?],
    };
    (!asked.programs.is_empty() && asked.record[1].max(asked.record[2]) + 4 <= asked.record[0]).then_some(asked)
}

/// The constants of the programs' runs in each list recorded and not sent yet.
static RECORDED: Mutex<Option<HashMap<usize, Vec<marks::Constants>>>> = Mutex::new(None);
/// Submissions with runs, runs, runs whose part moved, submissions with one that did.
static SEEN: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// A run of `what` is recorded in `list`; `first`: the list begins.
pub(super) fn recorded(list: usize, what: &str, constants: &marks::Constants, first: bool) {
    let Some(asked) = asked() else { return };
    let ours = asked.programs.iter().any(|p| what.contains(p.as_str()));
    if !ours && !first {
        return;
    }
    let mut all = RECORDED.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_default();
    if first {
        all.remove(&list);
    }
    if ours {
        all.entry(list).or_default().push(*constants);
    }
}

/// `runs` are being sent.
pub(super) fn sent(runs: &[&HostList]) {
    let Some(asked) = asked() else { return };
    let found: Vec<marks::Constants> = {
        let mut all = RECORDED.lock().unwrap_or_else(|e| e.into_inner());
        let Some(all) = all.as_mut() else { return };
        runs.iter().filter_map(|r| all.remove(&(r.list.as_raw() as usize))).flatten().collect()
    };
    if found.is_empty() {
        return;
    }
    let [size, now, before] = asked.record;
    let mut bases: HashMap<u32, Option<usize>> = HashMap::new();
    let mut parts: Vec<[u32; 3]> = Vec::new();
    for constants in &found {
        let (Some(table), Some(&which)) = (constants.get(asked.table.0), constants.get(asked.which)) else { continue };
        let base = *bases.entry(table / 32 + asked.table.1).or_insert_with_key(|&slot| records_at(slot));
        let mut bytes = vec![0u8; size];
        let Some(at) = base.map(|b| b + which as usize * size) else { continue };
        if !read_into(at as *const u8, &mut bytes) {
            continue;
        }
        let word = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        parts.push([which, word(now), word(before)]);
    }
    let moved: Vec<&[u32; 3]> = parts.iter().filter(|p| p[1] != p[2]).collect();
    SEEN[0].fetch_add(1, Relaxed);
    SEEN[1].fetch_add(parts.len() as u64, Relaxed);
    SEEN[2].fetch_add(moved.len() as u64, Relaxed);
    if moved.is_empty() {
        return;
    }
    SEEN[3].fetch_add(1, Relaxed);
    let some: Vec<String> = moved.iter().take(12).map(|p| format!("{}: {} from {}", p[0], p[1], p[2])).collect();
    tracing::info!(
        "frame {}: {} of {} parts moved (VICTORY_MOVED_AT; {} runs): {}",
        crate::frame::current(),
        moved.len(),
        parts.len(),
        found.len(),
        some.join(", ")
    );
}

/// Where title memory has what slot `slot` of the view heap names.
fn records_at(slot: u32) -> Option<usize> {
    let (_, bytes) = crate::descriptor::host::slot_shown(slot)?;
    let va = bytes.as_ref().and_then(crate::book::of_gcn).filter(|b| !b.0).map(|b| b.1)?;
    let (shadow, at) = crate::shadow::on_card_at(va)?;
    Some(shadow.span().0 as usize + at)
}

pub(super) fn line(frames: f64) {
    if asked().is_none() {
        return;
    }
    let [sent, runs, moved, some] = SEEN.each_ref().map(|s| s.swap(0, Relaxed) as f64);
    tracing::info!(
        "parts of shared buffers per frame (VICTORY_MOVED_AT): {:.1} runs in {:.1} submissions, {:.2} moved; submissions with one: {some}",
        runs / frames.max(1e-9),
        sent / frames.max(1e-9),
        moved / frames.max(1e-9)
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_asked_is_read_whole_or_not_at_all() {
        let asked = super::parsed("4a05640e+c47e03e0:4.21:8:336:240:244").unwrap();
        assert_eq!((asked.programs.len(), asked.table, asked.which, asked.record), (2, (4, 21), 8, [336, 240, 244]));
        assert!(super::parsed("4a05640e:4.21:8:336:240").is_none());
        assert!(super::parsed("4a05640e:4.21:8:240:240:244").is_none());
        assert!(super::parsed("").is_none());
    }
}
