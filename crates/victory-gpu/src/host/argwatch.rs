//! Diagnostics: what one program's indirect dispatches were asked to run
//! (`VICTORY_WATCH_INDIRECT=<start of the program's hash>`, diagnostics
//! builds): the groups as the card had them once clamped, copied back, beside
//! what title memory held at that address when the dispatch was recorded. A
//! line whenever the card's count is another than at the same address before,
//! 600 at most (those of `VICTORY_WATCH_INDIRECT_FROM` groups or more, or
//! whose word below is another than before). With
//! `VICTORY_WATCH_INDIRECT_VIEW=<bytes in the table>+<byte>` also one word the
//! program reads: in title memory then, and in our copy as the card has it.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;

use super::HostList;

/// Records the ring holds.
const RECORDS: u64 = 4096;

struct Asked {
    at: u64,
    frame: u64,
    address: u64,
    title: [u32; 3],
    /// The word: its address, what title memory held, and whether the card's
    /// was copied.
    word: Option<(u64, u32, bool)>,
}

struct Watch {
    buffer: ID3D12Resource,
    data: *const u8,
    next: u64,
    asked: VecDeque<Asked>,
    last: Option<(u32, u32)>,
    counts: BTreeMap<u32, u32>,
    said: u32,
}

// SAFETY: a mapped read-back buffer, used under the lock.
unsafe impl Send for Watch {}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

fn hash() -> Option<&'static str> {
    static HASH: OnceLock<Option<String>> = OnceLock::new();
    HASH.get_or_init(|| std::env::var("VICTORY_WATCH_INDIRECT").ok().filter(|v| v.len() >= 4)).as_deref()
}

/// Whether the program called `name` is the one watched.
pub(crate) fn wanted(name: &str) -> bool {
    hash().is_some_and(|h| name.contains(h))
}

fn from_groups() -> u32 {
    static FROM: OnceLock<u32> = OnceLock::new();
    *FROM.get_or_init(|| std::env::var("VICTORY_WATCH_INDIRECT_FROM").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

/// The view (its bytes in the program's table) and the byte in it to read.
pub(crate) fn view_word() -> Option<(u32, u32)> {
    static WORD: OnceLock<Option<(u32, u32)>> = OnceLock::new();
    *WORD.get_or_init(|| {
        let v = std::env::var("VICTORY_WATCH_INDIRECT_VIEW").ok()?;
        let (table, byte) = v.trim().split_once('+')?;
        Some((table.parse().ok()?, byte.parse().ok()?))
    })
}

/// Notes the record at `offset` of `from` (our clamped copy, readable as
/// arguments), asked for at `address` of title memory.
pub(crate) fn note(list: &HostList, from: &ID3D12Resource, offset: u64, address: u64, word: Option<u64>) {
    let mut guard = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let Some(buffer) = super::host().and_then(|h| h.read_back_buffer(RECORDS * 16)) else {
            return;
        };
        let mut data = std::ptr::null_mut();
        // SAFETY: a read-back buffer of ours, mapped for as long as it lives.
        if unsafe { buffer.Map(0, None, Some(&mut data)) }.is_err() || data.is_null() {
            return;
        }
        *guard = Some(Watch {
            buffer,
            data: data.cast::<u8>().cast_const(),
            next: 0,
            asked: VecDeque::new(),
            last: None,
            counts: BTreeMap::new(),
            said: 0,
        });
    }
    let Some(watch) = guard.as_mut() else { return };
    let now = crate::frame::current();
    while watch.asked.front().is_some_and(|a| a.frame + 8 < now) {
        let Some(a) = watch.asked.pop_front() else { break };
        // SAFETY: inside the mapping.
        let card = unsafe { watch.data.add((a.at * 16) as usize).cast::<[u32; 4]>().read_volatile() };
        *watch.counts.entry(card[0].next_power_of_two()).or_default() += 1;
        let told = a.word.map_or((0, 0), |(_, title, copied)| (title, if copied { card[3] } else { title }));
        if (card[0] >= from_groups() || watch.last != Some(told)) && watch.said < 600 {
            watch.said += 1;
            tracing::info!(
                frame = a.frame,
                at = format_args!("{:#x}", a.address),
                card = ?&card[..3],
                title = ?a.title,
                word = ?a.word.map(|(at, title, copied)| (format!("{at:#x}"), title, copied.then_some(card[3]))),
                counts = ?watch.counts,
                "an indirect dispatch watched (VICTORY_WATCH_INDIRECT)"
            );
        }
        watch.last = Some(told);
    }
    let mut bytes = [0u8; 12];
    super::read_into(address as *const u8, &mut bytes);
    let read = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let at = watch.next % RECORDS;
    let word = word.map(|from| {
        let mut bytes = [0u8; 4];
        super::read_into(from as *const u8, &mut bytes);
        let copy = crate::shadow::find_any(from, 4);
        if let Some(copy) = &copy {
            // SAFETY: an open list; both buffers live (the copy is kept by
            // the views the program reads it through).
            unsafe { list.list.CopyBufferRegion(&watch.buffer, at * 16 + 12, &copy.buffer, copy.offset(from), 4) };
        }
        (from, u32::from_le_bytes(bytes), copy.is_some())
    });
    watch.next += 1;
    watch.asked.push_back(Asked {
        at,
        frame: now,
        address,
        title: [read(0), read(4), read(8)],
        word,
    });
    let states = (D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
    // SAFETY: an open list; both buffers live (the list keeps `from`).
    unsafe {
        list.list.ResourceBarrier(&[super::transition(from, states.0, states.1)]);
        list.list.CopyBufferRegion(&watch.buffer, at * 16, from, offset, 12);
        list.list.ResourceBarrier(&[super::transition(from, states.1, states.0)]);
    }
}
