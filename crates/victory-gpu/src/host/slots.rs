//! What tables made for a draw show, against what the title's slots name when
//! the list is submitted.
//!
//! A table with constant buffers is made for the draw in slots of ours
//! (`crate::draw::State::tables`), of what the title's slots name when the
//! draw is recorded. The card reads the title's own slots when it draws, and
//! the title goes by that: it names the constants of a view in a table that
//! draws other threads of it recorded already read. In the cell, with every
//! draw's tables looked at (`all1-k`, 2026-12-24), 111 of ~1,177 frames had
//! tables with such a slot as it had been, mostly some 24 of them and up to
//! 2,516: with the constants of another view or another frame, or with
//! nothing.
//!
//! So the slots that showed a constant buffer or nothing are looked at again
//! when the list is submitted, which is after the title set them and before it
//! may set them for a later frame, and made anew where they name something
//! else (`VICTORY_SLOTS_AT_SUBMIT`; `=0`: as they were recorded). No slot
//! that showed a texture or another buffer was seen to change so.
//!
//! A null view of the title's is nothing too (`VICTORY_SLOTS_NULL`, on; 0: such
//! slots stay as they were recorded, and are only counted). The title sets a
//! table's slots to null views and to what they name after, from other threads;
//! a list translated in between had the slot of the sun's direction null for one
//! frame, now and then (5 of 17,000 frames, al4-k, 2026-12-28): the sun was red
//! and weak in that frame.
//!
//! The title's own slots, which draws read in place where a table has no
//! constant buffer, are looked at too (`VICTORY_SLOTS_DUE`, on; 0: they are
//! not), for two things:
//!
//! - One that waits for a landing (`descriptor::later`) shows what was made for
//!   it now. It waits because a thread of ours found it written while the title
//!   had been told of a frame early; but what is sent now may have been
//!   submitted before the title was told, and then it stands behind no landing
//!   (`crate::queue::behind`): the card would read what the slot showed before,
//!   another buffer or none, unless the next submission was made ready in time
//!   to put it right. The title wrote the slot before it submitted this, so by
//!   its own rule nothing the card still runs reads it. The program that takes
//!   its loops' bounds from two small buffers never ended with another one's
//!   zeros there: the card was lost some ten minutes into ordinary play, and
//!   its slots were right when looked at after that (2026-12-27, S42).
//! - One that names another buffer than when its draw was recorded is made of
//!   it, and what it names is brought up to date: only what was named then had
//!   been (three times in 16,000 frames for that program, lok1-k, 2026-12-27).
//!   Threads of ours translate a list while the title still fills its tables.
//!   This needs no telling early; one loss at that program had none (cs8-k).

use super::*;
use crate::descriptor::{self, View};

/// Since the last frame line: slots looked at; made anew of a copy, of bytes
/// copied for the list, of another view than a constant buffer; not made (a
/// texture, or a heap that is gone); microseconds.
static STATS: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

/// Since the last frame line, of the title's own slots: looked at; shown now
/// that waited; made of another buffer, and those of them with bytes that had
/// not gone up; a texture or something shaders write there instead (left); of
/// all that named something else, those that still showed what they had.
static IN_PLACE: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

/// Since the last frame line, of slots made of a null view: made anew as they
/// name a buffer by now; name a texture; left as they were (the switch); of
/// the textures, those made.
static OF_NULLS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// A slot of a table made for a draw.
#[derive(Clone, Copy)]
pub(crate) struct Slot {
    /// The title's heap (its address), its slot, and the record that held
    /// ([`descriptor::record_name`]).
    pub(crate) heap: usize,
    pub(crate) handle: u64,
    pub(crate) record: u64,
    /// The slot made of it, or its own.
    pub(crate) index: u32,
    /// Its own: the draw reads the title's slot where it is.
    pub(crate) in_place: bool,
}

pub(crate) fn on() -> bool {
    crate::toggled!("VICTORY_SLOTS_AT_SUBMIT")
}

/// Whether those made of a null view are made anew too.
fn nulls() -> bool {
    crate::toggled!("VICTORY_SLOTS_NULL")
}

/// Whether the title's own slots are looked at again too.
pub(crate) fn in_place() -> bool {
    on() && crate::toggled!("VICTORY_SLOTS_DUE")
}

/// The lists of `runs` are being submitted, and what they refresh has been
/// asked about. How many slots named something else.
pub(crate) fn look_again(runs: &[&HostList]) -> usize {
    if !on() {
        return 0;
    }
    let mut changed = 0;
    let started = std::time::Instant::now();
    // Constants many tables name, brought up to date once.
    let mut brought: Vec<(u64, u64)> = Vec::new();
    for list in runs {
        let mut slots = std::mem::take(&mut list.deferred().slots);
        STATS[0].fetch_add(slots.len() as u64, Ordering::Relaxed);
        for i in 0..slots.len() {
            #[cfg(target_arch = "x86_64")]
            if let Some(next) = slots.get(i + 12) {
                use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
                // SAFETY: a hint about memory that need not be there.
                unsafe { _mm_prefetch::<_MM_HINT_T0>(next.handle as *const i8) };
            }
            let slot = &mut slots[i];
            let now = descriptor::record_name(slot.handle);
            if slot.in_place {
                if now != slot.record && now != 0 {
                    remake(list, slot, &mut brought);
                    slot.record = now;
                    changed += 1;
                }
                continue;
            }
            if now != slot.record && now != 0 {
                if !of_null(slot) {
                    make_anew(list, slot, &mut brought);
                }
                slot.record = now;
                changed += 1;
            }
        }
        // (One look at the heaps' list for many slots of the same.)
        for of_heap in slots.chunk_by(|a, b| a.heap == b.heap) {
            let mut own = of_heap.iter().filter(|s| s.in_place).peekable();
            if own.peek().is_none() {
                continue;
            }
            descriptor::with_heap_at(of_heap[0].heap, |host| {
                for slot in own {
                    IN_PLACE[0].fetch_add(1, Ordering::Relaxed);
                    if host.show_due(slot.index) {
                        IN_PLACE[1].fetch_add(1, Ordering::Relaxed);
                        #[cfg(feature = "diagnostics")]
                        say_due(slot);
                    }
                }
            });
        }
        list.deferred().slots = slots;
    }
    STATS[5].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
    changed
}

/// The first slots that waited, told one by one.
#[cfg(feature = "diagnostics")]
fn say_due(slot: &Slot) {
    static SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if SAID.fetch_add(1, Ordering::Relaxed) < 200 {
        let kind = match descriptor::view(slot.handle) {
            Some(View::Constant(..)) => "constants",
            Some(view) if descriptor::host::is_texture_view(&view) => "a texture",
            Some(view) if view.is_buffer() => "a buffer",
            Some(_) => "another view",
            None => "nothing",
        };
        tracing::info!(
            "a slot the lists read would have shown what it did before (VICTORY_SLOTS_DUE): f{} slot {}, now {kind}, record {:x}",
            crate::frame::current(),
            slot.index,
            slot.record
        );
    }
}

/// The slot names something else now: whether it was made of a null view and
/// stays so (`VICTORY_SLOTS_NULL=0`, or it names nothing still).
fn of_null(slot: &Slot) -> bool {
    if !descriptor::view_named(slot.record).is_some_and(|v| v.shows_nothing()) {
        return false;
    }
    let Some(view) = descriptor::view(slot.handle).filter(|v| !v.shows_nothing()) else { return true };
    let texture = descriptor::host::is_texture_view(&view);
    let left = !nulls();
    OF_NULLS[if left { 2 } else { usize::from(texture) }].fetch_add(1, Ordering::Relaxed);
    #[cfg(feature = "diagnostics")]
    {
        static SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        if SAID.fetch_add(1, Ordering::Relaxed) < 1000 {
            tracing::info!(
                "a slot made of a null view of the title's names {} by now{} (VICTORY_SLOTS_NULL): f{} at {:.2} s slot {}: {view:x?}",
                if texture { "a texture" } else if view.is_buffer() { "a buffer" } else { "another view" },
                if left { ", left" } else { "" },
                crate::frame::current(),
                now_ms() as f64 / 1e3,
                slot.index
            );
        }
    }
    left
}

/// The title's own slot names something else than when its draw was recorded.
fn remake(list: &HostList, slot: &Slot, brought: &mut Vec<(u64, u64)>) {
    let Some(view) = descriptor::view(slot.handle) else { return };
    let made = |words| descriptor::with_heap_at(slot.heap, |host| host.made_from(slot.index, words)).unwrap_or(true);
    if descriptor::record_at(slot.handle).is_some_and(|words| !made(words)) {
        IN_PLACE[5].fetch_add(1, Ordering::Relaxed);
    }
    // (A texture would have to be made ready for shaders in the list, and what
    // shaders write declared.)
    if descriptor::host::is_texture_view(&view) || matches!(view, View::Unordered(..) | View::Placed(true, ..)) {
        IN_PLACE[4].fetch_add(1, Ordering::Relaxed);
        return;
    }
    descriptor::with_heap_at(slot.heap, |host| host.mirror(slot.index, slot.handle, true));
    IN_PLACE[2].fetch_add(1, Ordering::Relaxed);
    if let Some((shadow, address, len)) = descriptor::host::buffer_copy(&view) {
        if !brought.contains(&(address, len)) {
            brought.push((address, len));
            let copied = shadow.update(address as usize, len as usize);
            IN_PLACE[3].fetch_add(u64::from(copied > 0), Ordering::Relaxed);
        }
        list.deferred().hold_copy(&shadow);
    }
}

impl HostList {
    /// A shader of this list, closed by now, reads the title's texture
    /// `resource`, which was not known as it was recorded: whether it can. The
    /// list has the texture brought to that state before it runs, if it does
    /// not use it otherwise. Only what the card draws or computes: a texture
    /// the title fills would have to be uploaded in the list, and one with a
    /// colour twin brought up to date there.
    fn reads_late(&self, resource: crate::object::This) -> bool {
        const SHADER_RESOURCE: u32 = 0x40 | 0x80;
        const MADE_ON_THE_CARD: u32 = 0x7;
        let Some(copy) = crate::resource::host_copy(resource).filter(|c| c.flags() & MADE_ON_THE_CARD != 0) else { return false };
        if crate::resource::twin(resource).is_some() || crate::resource::alias_of(resource).is_some() {
            return false;
        }
        let wanted = legal_for(copy.flags(), SHADER_RESOURCE);
        let mut states = self.states.lock().unwrap_or_else(|e| e.into_inner());
        let (first, last, _) = states.entry(std::sync::Arc::as_ptr(&copy) as usize).or_insert((wanted, wanted, copy));
        (*first, *last) == (wanted, wanted)
    }
}

/// Makes the slot of what the title's names now.
fn make_anew(list: &HostList, slot: &Slot, brought: &mut Vec<(u64, u64)>) {
    let mut bring = |shadow: &std::sync::Arc<crate::shadow::Shadow>, address: u64, len: u64| {
        if !brought.contains(&(address, len)) {
            brought.push((address, len));
            Batch::update(shadow, address as usize, (address + len) as usize);
        }
        list.deferred().hold_copy(shadow);
    };
    let how = descriptor::with_heap_at(slot.heap, |host| match descriptor::view(slot.handle) {
        Some(View::Constant(address, size)) => {
            let shadow = crate::shadow::held(address, u64::from(size)).filter(|s| s.carded() || s.written());
            if let Some(shadow) = shadow.filter(|s| !s.in_place() && crate::port_cbv::copies_on())
                && host.constant_raw_at(slot.index, &shadow.buffer, shadow.gpu(address), size)
            {
                bring(&shadow, address, u64::from(size));
                return 1;
            }
            let Some((buffer, gpu, to)) = list.scratch_held(u64::from(size)) else { return 4 };
            copy_mapped(to, address as *const u8, size as usize, false);
            host.constant_at(slot.index, &buffer, gpu, size);
            2
        }
        Some(view) if descriptor::host::is_texture_view(&view) => {
            let placed = descriptor::host::placed_texture(&view);
            let View::Shader(resource, _) = placed.as_ref().unwrap_or(&view) else { return 4 };
            if !list.reads_late(*resource as crate::object::This) {
                return 4;
            }
            host.make_at(slot.index, &view);
            OF_NULLS[3].fetch_add(1, Ordering::Relaxed);
            3
        }
        Some(view) if view.is_buffer() => {
            if let Some((shadow, address, len)) = descriptor::host::buffer_copy(&view) {
                bring(&shadow, address, len);
            }
            host.make_at(slot.index, &view);
            3
        }
        _ => 4,
    });
    STATS[how.unwrap_or(4)].fetch_add(1, Ordering::Relaxed);
}

/// The frame line.
pub(super) fn log(frames: f64) {
    let [looked, of_copies, copied, others, left, us] = [0, 1, 2, 3, 4, 5].map(|i| STATS[i].swap(0, Ordering::Relaxed) as f64 / frames.max(1e-9));
    if looked > 0.0 {
        tracing::info!(
            "slots of tables made for draws looked at again at submission, per frame (VICTORY_SLOTS_AT_SUBMIT): {looked:.0} in {:.2} ms; the \
             title had named something else in {:.1}: constants {of_copies:.1}, copied {copied:.1}, other views {others:.1}, left {left:.1}",
            us / 1e3,
            of_copies + copied + others + left
        );
    }
    let [buffers, textures, null, made] = [0, 1, 2, 3].map(|i| OF_NULLS[i].swap(0, Ordering::Relaxed));
    if buffers + textures + null > 0 {
        tracing::info!(
            "slots made of null views of the title's that name something by the submission (VICTORY_SLOTS_NULL): {buffers} buffers or \
             constants, {textures} textures ({made} of them made), {null} left null"
        );
    }
    let [own, due, other, stale, not, old] = [0, 1, 2, 3, 4, 5].map(|i| IN_PLACE[i].swap(0, Ordering::Relaxed));
    if own > 0 {
        tracing::info!(
            "slots of the title's that draws read in place, looked at again at submission (VICTORY_SLOTS_DUE): {:.0} per frame; in all, \
             {due} waited for a landing the submission did not and were shown, {other} named another buffer since, {stale} of those with \
             bytes that had not gone up, {not} a texture or something shaders write (left); {old} of those still showed what they had",
            own as f64 / frames.max(1e-9)
        );
    }
}
