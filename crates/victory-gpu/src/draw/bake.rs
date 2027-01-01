//! The textures a draw of the title's decoration bake samples, found in the
//! draw's own constants and records and uploaded before it
//! (`VICTORY_BAKE_SOURCES=0`: only counted).
//!
//! The title paints its characters' clothes and skin once, into textures of
//! its own, and what a paint lacks then is lacking for the run. The pass
//! before such a draw ([`super::early_budgets`]) serves the whole queue of
//! textures picked by index, in the queue's order, and leaves out what the
//! card has no room for: nothing told whether the ones this very draw picks
//! were among those it served. One pass of the opening in 44 had a
//! character's shirt under another outfit's pattern for all of the scene
//! (S46 in docs/gtavilow/SUSPEITAS.md).
//!
//! From fxceless/victory-fork#1264, as merged by tmart06 in
//! Belobug/VIctory-Belobug-AMD#611 (02216cb04).
//!
//! Here that was not enough: a texture made while submissions begun before it
//! may still run is shown only once those have finished
//! ([`crate::descriptor::host::show_new_later`]), and until then its slot
//! shows the neutral texture, or another one that can stand for it. A frame
//! or two of that is nothing to a draw of the scene; a paint keeps it. Six of
//! an opening's 286 bake draws sampled one to four such slots (run bak1-k,
//! 2026-12-31), and with their uploads made first still did (bak2-k). So such
//! a draw waits for those submissions ([`State::bake_shown`]).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use victory_shader::{ResourceType, RootType};

use super::{HostPipeline, Root, State};
use crate::descriptor::View;
use crate::descriptor::host::HostHeap;

/// Where a pixel shader of the title's decoration bake finds what it
/// samples: the root slot of its table and the table's places, in dwords, of
/// its buffer of decoration records and of its constants.
///
/// The bake names no texture in a table. Its constants hold the view heap
/// indices of the base maps and which records to walk, its records those of
/// each decoration's maps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tables {
    slot: u8,
    records: u32,
    constants: u32,
}

/// The stride of the bake's records.
const RECORD: u64 = 304;
/// Where its constants and each of its records hold view heap indices.
const CONSTANT_INDICES: [usize; 5] = [0x20, 0x30, 0x40, 0x50, 0x60];
const RECORD_INDICES: [usize; 5] = [0, 0x10, 0x20, 0x30, 0x40];

thread_local! {
    /// The tables a pixel shader reads as a bake does ([`tables`]), by the
    /// shader's hash: asked at every draw.
    static TABLES: RefCell<HashMap<String, Option<Tables>>> = RefCell::new(HashMap::new());
    /// For the run of the texture pass made before a bake draw: the title
    /// slots that draw samples, which the pass serves first, whatever their
    /// turn, the card's room and the pass's budget; and whether it serves
    /// nothing else.
    pub(super) static FIRST: RefCell<Option<(Vec<u32>, bool)>> = const { RefCell::new(None) };
    /// What that run did with them: uploaded, their bytes, left because
    /// their memory is not mapped, and left because no more of their memory
    /// is mapped than at their last upload.
    pub(super) static DONE: Cell<[u64; 4]> = const { Cell::new([0; 4]) };
}

/// Adds to what the pass did ([`DONE`]).
pub(super) fn done(uploaded: u64, bytes: u64, unmapped: u64, as_before: u64) {
    let [a, b, c, d] = DONE.get();
    DONE.set([a + uploaded, b + bytes, c + unmapped, d + as_before]);
}

/// [`Tables`] of pipeline `p`, if its pixel shader reads one table with a
/// buffer of 304-byte records and constants and nothing else through tables.
pub(super) fn tables(p: &HostPipeline) -> Option<Tables> {
    let stage = p.stages.iter().find(|s| s.shader.stage == "pixel")?;
    let read = || {
        let mut tabled = stage.translated().used.iter().filter(|u| u.root == RootType::Table);
        let (a, b) = (tabled.next()?, tabled.next()?);
        if tabled.next().is_some() {
            return None;
        }
        let (records, constants) = if a.kind == ResourceType::Srv { (a, b) } else { (b, a) };
        (records.kind == ResourceType::Srv
            && u64::from(records.stride) == RECORD
            && constants.kind == ResourceType::Cbv
            && records.slot == constants.slot)
            .then_some(Tables {
                slot: records.slot,
                records: records.table_offset_dwords,
                constants: constants.table_offset_dwords,
            })
    };
    TABLES.with_borrow_mut(|known| match known.get(stage.shader.hash.as_str()) {
        Some(&tables) => tables,
        None => {
            let tables = read();
            known.insert(stage.shader.hash.clone(), tables);
            tables
        }
    })
}

/// The view heap indices a bake draw names, in order and each once, and the
/// records it walks with how many of them were read: from its constants, and
/// from the records `first..end` they give and the one after them, which the
/// program looks at as well; no more records than the buffer holds (`held`),
/// and no more than 256. `record` reads the start of one.
fn named(
    constants: &[u8; 0x80],
    held: u32,
    mut record: impl FnMut(u32) -> Option<[u8; 0x44]>,
) -> (Vec<u32>, (u32, u32)) {
    let word = |bytes: &[u8], at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let mut named: Vec<u32> = CONSTANT_INDICES.iter().map(|&at| word(constants, at)).collect();
    let (first, end) = (word(constants, 0x78), word(constants, 0x7c));
    let mut read = 0;
    // (No record is looked at where none is walked.)
    let last = if end > first { end.saturating_add(1) } else { first };
    for i in first..last.min(held).min(first.saturating_add(256)) {
        let Some(record) = record(i) else {
            break;
        };
        named.extend(RECORD_INDICES.iter().map(|&at| word(&record, at)));
        read += 1;
    }
    named.sort_unstable();
    named.dedup();
    (named, (end.saturating_sub(first), read))
}

/// Whether the textures a bake draw samples are uploaded before it, whatever
/// the queue's order and the card's room (`VICTORY_BAKE_SOURCES=0`: they are
/// only counted).
pub(super) fn forced() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_BAKE_SOURCES").is_none_or(|v| v != "0"))
}

/// The bytes one draw may have uploaded so (`VICTORY_BAKE_SOURCES_MB`, 256:
/// a quarter of the PR's, for a card of 8 GB that is full).
pub(super) fn at_most() -> u64 {
    static MB: OnceLock<u64> = OnceLock::new();
    *MB.get_or_init(|| {
        std::env::var("VICTORY_BAKE_SOURCES_MB").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(256u64)
    }) << 20
}

/// The longest one bake draw waits for the submissions begun before it, so
/// that its own textures are shown (`VICTORY_BAKE_WAIT_MS`, 250; 0: it does
/// not wait).
fn wait_at_most() -> std::time::Duration {
    static MS: OnceLock<u64> = OnceLock::new();
    std::time::Duration::from_millis(*MS.get_or_init(|| {
        std::env::var("VICTORY_BAKE_WAIT_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(250)
    }))
}

/// Since the start: bake draws that waited ([`State::bake_shown`]), their
/// microseconds, and those the wait ran out for.
static WAITS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// What a bake draw samples ([`State::bake_sources`]).
#[derive(Default, Debug)]
pub(super) struct Sources {
    /// The records the draw walks, and how many of them were read.
    records: (u32, u32),
    /// Slots named that hold a texture view, and their handles.
    textures: Vec<(u32, u64)>,
    /// Of them: with their host slot made from that view and nothing waiting.
    ready: u32,
    /// Waiting in the queue of textures picked by index.
    pub(super) queued: Vec<u32>,
    /// Neither, and a texture the title placed in memory that is there: the
    /// host slot shows nothing, and nothing would make it (the title wrote a
    /// newer view of memory this one clashes with, which made this one stale
    /// to the layer; the bake reads it all the same).
    pub(super) unmade: Vec<u32>,
    /// Neither, and something else: a texture the host itself writes.
    other: u32,
}

/// Whether the view at `handle` is of a texture the title placed in memory,
/// some of which is there.
fn placed_there(handle: u64) -> bool {
    matches!(
        crate::descriptor::view(handle),
        Some(View::Placed(false, resource, desc)) if crate::texture::mapped_bytes(
            (u64::from(desc[10]) | u64::from(desc[11]) << 32) as *const u8,
            crate::resource::placed_bytes(&resource).unwrap_or(1) as usize,
        ) > 0
    )
}

/// Whether the texture the view at `handle` is of has a host copy of its
/// small levels only, for want of room (`crate::resource::make_small`).
fn small(handle: u64) -> bool {
    let texture = match crate::descriptor::view(handle) {
        Some(View::Shader(object, _)) => Some(object as crate::object::This),
        Some(View::Placed(false, resource, desc)) => {
            crate::resource::texture_at_made(u64::from(desc[10]) | u64::from(desc[11]) << 32, &resource)
        }
        _ => None,
    };
    texture.is_some_and(crate::resource::small_now)
}

/// Since the start: bytes uploaded for bake draws as their own textures.
static BYTES: AtomicU64 = AtomicU64::new(0);

impl State {
    /// The textures a draw of the title's decoration bake samples
    /// ([`Tables`]), by what the queue of textures picked by index holds of
    /// them. `None`: the draw's table does not hold what a bake's does.
    pub(super) fn bake_sources(
        &self,
        tables: Tables,
        heap: &crate::descriptor::Heap,
        host: &HostHeap,
    ) -> Option<Sources> {
        let Some(&Root::Table(table)) = self.roots_ref(false).get(usize::from(tables.slot)) else {
            return None;
        };
        let View::Constant(constants, size) = crate::descriptor::view(table + u64::from(tables.constants) * 4)? else {
            return None;
        };
        let mut words = [0u8; 0x80];
        if (size as usize) < words.len() || !crate::host::read_into(constants as *const u8, &mut words) {
            return None;
        }
        let (address, len) = crate::descriptor::view(table + u64::from(tables.records) * 4)
            .and_then(|view| crate::descriptor::host::buffer_range(&view))
            .unwrap_or((0, 0));
        let held = u32::try_from(len / RECORD).unwrap_or(u32::MAX);
        let (named, records) = named(&words, held, |i| {
            let mut record = [0u8; 0x44];
            crate::host::read_into((address + u64::from(i) * RECORD) as *const u8, &mut record).then_some(record)
        });
        let mut sources = Sources { records, ..Default::default() };
        for index in named {
            let Some(handle) = heap.handle(index) else {
                continue;
            };
            if crate::descriptor::view(handle).is_some_and(|view| crate::descriptor::host::is_texture_view(&view)) {
                sources.textures.push((index, handle));
            }
        }
        let indices: Vec<u32> = sources.textures.iter().map(|t| t.0).collect();
        sources.queued = host.texture_slots_queued(&indices).into_iter().map(|q| q.0).collect();
        for &(index, handle) in &sources.textures {
            if sources.queued.contains(&index) {
                continue;
            }
            if host.texture_slot_made_from(index, handle) {
                sources.ready += 1;
            } else if placed_there(handle) {
                sources.unmade.push(index);
            } else {
                sources.other += 1;
            }
        }
        Some(sources)
    }

    /// Shows a bake draw's own textures now, whose uploads the pass before it
    /// has recorded: the slots held back for the submissions begun before
    /// ([`crate::descriptor::host::show_new_later`]) once those have finished,
    /// waited for here ([`wait_at_most`]). The draw's list is sent after
    /// them, so nothing it needs is waited for. Returns how many it lacked.
    pub(super) fn bake_shown(sources: &Sources, host: &HostHeap) -> u64 {
        let most = wait_at_most();
        let lacked = missing(sources, host);
        if most.is_zero() || lacked == 0 {
            return 0;
        }
        let began = std::time::Instant::now();
        let begun = crate::host::submissions().0;
        let mut there = true;
        while crate::host::submissions().1 < begun {
            if began.elapsed() >= most {
                there = false;
                break;
            }
            std::thread::sleep(std::time::Duration::from_micros(500));
        }
        host.texture_slots_flip();
        if there {
            for &(index, handle) in &sources.textures {
                if !host.texture_slot_made_from(index, handle) && placed_there(handle) {
                    let _ = host.mirror(index, handle, true);
                }
            }
        }
        WAITS[0].fetch_add(1, Ordering::Relaxed);
        WAITS[1].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
        WAITS[2].fetch_add(u64::from(!there), Ordering::Relaxed);
        lacked
    }
}

/// Of a bake draw's textures, the ones the draw samples wrong: placed by the
/// title in memory that is there, with a host slot that shows nothing of
/// them. Counted when the passes before the draw are done.
fn missing(sources: &Sources, host: &HostHeap) -> u64 {
    let missing = |&&(index, handle): &&(u32, u64)| !host.texture_slot_made_from(index, handle) && placed_there(handle);
    sources.textures.iter().filter(missing).count() as u64
}

/// A line for a bake draw's sources, `done` with them what the pass before
/// the draw did and `lacked` how many it waited for: for the first draws,
/// then at counts that double, and for up to 256 draws that waited or sample
/// some of theirs wrong.
pub(super) fn note(p: &HostPipeline, sources: &Sources, done: [u64; 4], lacked: u64, host: &HostHeap, forced: bool) {
    static DRAWS: AtomicU64 = AtomicU64::new(0);
    static SHORT: AtomicU64 = AtomicU64::new(0);
    static TOTALS: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
    let missing = missing(sources, host);
    // Of those, the slots that show another texture meanwhile.
    let another = sources.textures.iter().filter(|t| host.texture_slot_shows_another(t.0, t.1)).count() as u64;
    let n = DRAWS.fetch_add(1, Ordering::Relaxed) + 1;
    let [uploaded, bytes, unmapped, as_before] = done;
    BYTES.fetch_add(bytes, Ordering::Relaxed);
    let waiting = sources.queued.len() as u64;
    let unmade = sources.unmade.len() as u64;
    // Of those the slot shows: blurred, from their small levels.
    let small = sources.textures.iter().filter(|t| small(t.1)).count() as u64;
    let now =
        [waiting, uploaded, unmapped, u64::from(sources.other), unmade, as_before, missing, u64::from(missing > 0), small];
    for (total, now) in TOTALS.iter().zip(now) {
        total.fetch_add(now, Ordering::Relaxed);
    }
    if !(n.is_power_of_two() || (missing + lacked > 0 && SHORT.fetch_add(1, Ordering::Relaxed) < 256)) {
        return;
    }
    let pixel = p.stages.iter().find(|s| s.shader.stage == "pixel").map_or("", |s| s.shader.hash.as_str());
    let totals = TOTALS.each_ref().map(|t| t.load(Ordering::Relaxed));
    tracing::info!(
        frame = crate::frame::current(),
        draws = n,
        pixel,
        records = sources.records.0,
        records_read = sources.records.1,
        textures = sources.textures.len(),
        on_the_card = sources.ready,
        waiting,
        made_stale = unmade,
        the_host_s_own = sources.other,
        forced,
        uploaded,
        kilobytes = bytes >> 10,
        as_far_as_mapped_already = as_before,
        not_mapped = unmapped,
        waited_for = lacked,
        sampled_wrong = missing,
        of_them_another_texture = another,
        sampled_small = small,
        draws_with_some_wrong_so_far = totals[7],
        sampled_wrong_so_far = totals[6],
        sampled_small_so_far = totals[8],
        waited_so_far = totals[0],
        uploaded_so_far = totals[1],
        megabytes_so_far = BYTES.load(Ordering::Relaxed) >> 20,
        not_mapped_so_far = totals[2],
        the_host_s_own_so_far = totals[3],
        made_stale_so_far = totals[4],
        as_far_as_mapped_already_so_far = totals[5],
        draws_that_waited = WAITS[0].load(Ordering::Relaxed),
        ms_waited = WAITS[1].load(Ordering::Relaxed) / 1000,
        waits_that_ran_out = WAITS[2].load(Ordering::Relaxed),
        "a decoration bake draw's own textures, by its constants and records: the ones still waiting are uploaded before it (VICTORY_BAKE_SOURCES=0: only counted)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bake draw names the indices in its constants, and those in the
    /// records its constants give and in the one after them; not those of
    /// records past the buffer, nor of one that cannot be read.
    #[test]
    fn a_bake_draw_names_the_indices_of_its_constants_and_records() {
        let mut constants = [0u8; 0x80];
        let put = |bytes: &mut [u8], at: usize, value: u32| bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        for (n, at) in CONSTANT_INDICES.into_iter().enumerate() {
            put(&mut constants, at, 100 + n as u32);
        }
        // Records 2 and 3, of 9 in all.
        put(&mut constants, 0, 9);
        put(&mut constants, 0x78, 2);
        put(&mut constants, 0x7c, 4);
        // Record `i` names 1000 + 10 i + n at its n-th place; record 3 the
        // index of the constants' first once more.
        let record = |i: u32| {
            let mut record = [0xffu8; 0x44];
            for (n, at) in RECORD_INDICES.into_iter().enumerate() {
                put(&mut record, at, 1000 + 10 * i + n as u32);
            }
            if i == 3 {
                put(&mut record, 0, 100);
            }
            Some(record)
        };
        let (all, records) = named(&constants, 9, record);
        assert_eq!(records, (2, 3), "two records walked, and the one after them looked at");
        let mut expected: Vec<u32> = (100..105).collect();
        expected.extend((1020..1025).chain(1031..1035).chain(1040..1045));
        assert_eq!(all, expected);
        // The buffer ends with record 3: the one after is not there.
        assert_eq!(named(&constants, 4, record).1, (2, 2));
        // A record that cannot be read ends the walk.
        let (all, records) = named(&constants, 9, |i| if i == 3 { None } else { record(i) });
        assert_eq!(records, (2, 1));
        assert!(all.contains(&1024) && !all.contains(&1040));
        // No records at all: the constants' own.
        put(&mut constants, 0x7c, 2);
        assert_eq!(named(&constants, 0, record), ((100..105).collect(), (0, 0)));
    }
}
