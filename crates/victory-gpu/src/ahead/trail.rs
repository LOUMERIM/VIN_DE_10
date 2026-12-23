//! Diagnostics: what went into and out of title memory lately
//! (`VICTORY_TRAIL=1`, off by default), told when the title ends in a fault,
//! for the places its registers point to: whether a value it tripped over
//! was put there by a landing, and what came before.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum What {
    /// The card's bytes were put into title memory.
    Put,
    /// The card's bytes were left out ([`super::newer`]).
    Left,
    /// The title's bytes went into a copy under flights' writes.
    Under,
    /// A copy was brought up to date.
    Refreshed,
    /// A copy of the title's was left to the landing, to here.
    Copied,
    /// A copy or fill of the title's was done here as its list was prepared.
    Moved,
    /// ... from here.
    MovedFrom,
    /// Bytes of a texture or a read-back were put here.
    ReadBack,
    /// The title was told early (no address: the submission).
    Told,
}

const NAMES: [&str; 9] = [
    "put",
    "left out",
    "taken under writes",
    "refreshed",
    "copy left to the landing",
    "copied to in preparing",
    "copied from in preparing",
    "read back",
    "told early",
];
/// So many of each kind are told of.
const OF_A_KIND: usize = 5;
const ENTRIES: usize = 1 << 19;

struct Trail {
    began: std::time::Instant,
    next: AtomicU64,
    /// Address and kind, bytes, when (µs) and a number.
    entries: Vec<[AtomicU64; 3]>,
    /// Copies brought up to date, of which there are ten times as many.
    refreshed: AtomicU64,
}
/// The first so many entries are for those.
const FRESH: usize = ENTRIES / 4;

fn trail() -> Option<&'static Trail> {
    static TRAIL: OnceLock<Option<Trail>> = OnceLock::new();
    TRAIL
        .get_or_init(|| {
            std::env::var_os("VICTORY_TRAIL").is_some_and(|v| v == "1").then(|| Trail {
                began: std::time::Instant::now(),
                next: AtomicU64::new(0),
                entries: (0..ENTRIES).map(|_| Default::default()).collect(),
                refreshed: AtomicU64::new(0),
            })
        })
        .as_ref()
}

pub(crate) fn on() -> bool {
    trail().is_some()
}

/// `len` bytes at `at`, with `number` (a submission's, or whatever the kind has).
pub(crate) fn note(what: What, at: usize, len: usize, number: u64) {
    let Some(t) = trail() else {
        return;
    };
    let entry = if matches!(what, What::Refreshed) {
        &t.entries[t.refreshed.fetch_add(1, Relaxed) as usize % FRESH]
    } else {
        &t.entries[FRESH + t.next.fetch_add(1, Relaxed) as usize % (ENTRIES - FRESH)]
    };
    entry[0].store((at as u64) << 8 | what as u64, Relaxed);
    entry[1].store((len as u64) << 32 | number & 0xffff_ffff, Relaxed);
    entry[2].store(t.began.elapsed().as_micros() as u64, Relaxed);
}

/// Where the title's image lies ([`look`]).
static IMAGE: AtomicU64 = AtomicU64::new(0);

/// The title's image lies at `base`.
pub fn image_at(base: usize) {
    IMAGE.store(base as u64, Relaxed);
}

/// So much is looked at behind a pointer of the title's ([`look`]).
const LOOKED: usize = 256 << 10;

/// `VICTORY_TRAIL_LOOK=<place>,<place>,...,<file>`: the title's pointers at
/// these places of its image (hex, from its beginning): what they point to
/// goes into `<file>.<place>.bin`, with the last entries in it told.
fn look(all: &[(usize, u64, usize, u64, u64)], now: u64) {
    let base = IMAGE.load(Relaxed) as usize;
    let Some(asked) = std::env::var("VICTORY_TRAIL_LOOK").ok().filter(|_| base != 0) else {
        return;
    };
    let Some((places, file)) = asked.rsplit_once(',') else {
        return;
    };
    for place in places.split(',').filter_map(|p| usize::from_str_radix(p.trim(), 16).ok()) {
        let mut pointer = [0u8; 8];
        // SAFETY: an array of ours; what cannot be read is said so.
        if !unsafe { crate::safecopy::copy(pointer.as_mut_ptr(), (base + place) as *const u8, 8) } {
            continue;
        }
        let from = usize::from_le_bytes(pointer);
        let mut bytes: Vec<u8> = Vec::with_capacity(LOOKED);
        while bytes.len() < LOOKED {
            let at = from + bytes.len();
            let mut part = vec![0u8; 0x1000 - at % 0x1000];
            // SAFETY: as above.
            if from < 0x1_0000 || !unsafe { crate::safecopy::copy(part.as_mut_ptr(), at as *const u8, part.len()) } {
                break;
            }
            bytes.append(&mut part);
        }
        let written = std::fs::write(format!("{file}.{place:x}.bin"), &bytes);
        eprintln!("  the pointer at +{place:#x}: {from:#x}, {} bytes there ({written:?})", bytes.len());
        let mut within: Vec<_> = all.iter().filter(|e| e.0 < from + bytes.len() && e.0 + e.2 > from).collect();
        within.sort_by_key(|e| std::cmp::Reverse(e.4));
        for (at, what, len, number, when) in within.iter().take(40) {
            let name = NAMES.get(*what as usize).copied().unwrap_or_default();
            eprintln!(
                "    {name} +{:#x}, {len:#x} bytes, {:.1} ms before, number {number}",
                *at as i64 - from as i64,
                (now - when) as f64 / 1e3
            );
        }
        eprintln!("    ({} entries)", within.len());
    }
}

/// The notes at the ends of 64 KiB pages that memory around `at` points to,
/// and those they point to in turn.
fn ends(at: usize) -> Vec<usize> {
    const NOTE: usize = 0xffe8;
    let words = |at: usize| {
        let mut bytes = [0u8; 128];
        // SAFETY: an array of ours; what cannot be read is said so.
        let there = unsafe { crate::safecopy::copy(bytes.as_mut_ptr(), (at.saturating_sub(48) & !7) as *const u8, bytes.len()) };
        let words: Vec<usize> = bytes.chunks_exact(8).map(|w| usize::from_le_bytes(w.try_into().unwrap_or_default())).collect();
        words.into_iter().filter(|w| there && w % 0x1_0000 == NOTE && (0x1_0000..1 << 47).contains(w)).collect::<Vec<usize>>()
    };
    let mut found = words(at);
    let mut next = 0;
    while next < found.len() && found.len() < 8 {
        let more: Vec<usize> = words(found[next]).into_iter().filter(|w| !found.contains(w)).collect();
        found.extend(more);
        next += 1;
    }
    found
}

/// The title ends in a fault with these registers: the last entries near
/// where each points.
pub fn tell(registers: &[usize]) {
    let Some(t) = trail() else {
        return;
    };
    let now = t.began.elapsed().as_micros() as u64;
    let all: Vec<(usize, u64, usize, u64, u64)> = t
        .entries
        .iter()
        .map(|e| [0, 1, 2].map(|i| e[i].load(Relaxed)))
        .filter(|e| e[2] != 0)
        .map(|[a, b, c]| ((a >> 8) as usize, a & 0xff, (b >> 32) as usize, b & 0xffff_ffff, c))
        .collect();
    let oldest = all.iter().map(|e| e.4).min().unwrap_or(now);
    eprintln!(
        "what went into title memory (VICTORY_TRAIL): {} entries of the last {:.1} s; landed {}, told early up to {:?}",
        all.len(),
        (now - oldest) as f64 / 1e6,
        crate::host::landed(),
        super::behind()
    );
    let mut tells: Vec<_> = all.iter().filter(|e| e.1 == What::Told as u64).collect();
    tells.sort_by_key(|e| std::cmp::Reverse(e.4));
    let tells: Vec<String> = tells.iter().take(8).map(|e| format!("{} {:.1} ms before", e.3, (now - e.4) as f64 / 1e3)).collect();
    eprintln!("  told early: {}", tells.join(", "));
    look(&all, now);
    let mut told: Vec<usize> = Vec::new();
    // (The title's notes at the ends of its free 64 KiB pages are reached
    // through what the registers point to, up to eight on.)
    let notes = registers.iter().filter(|r| (0x1_0000..1 << 47).contains(*r)).flat_map(|&r| ends(r)).collect::<Vec<usize>>();
    for &r in registers.iter().filter(|r| (0x1_0000..1 << 47).contains(*r)).chain(&notes) {
        if told.iter().any(|t| t.abs_diff(r) < 256) {
            continue;
        }
        told.push(r);
        let mut bytes = [0u8; 128];
        let from = r.saturating_sub(48) & !7;
        // SAFETY: an array of ours; what cannot be read is said so.
        if unsafe { crate::safecopy::copy(bytes.as_mut_ptr(), from as *const u8, bytes.len()) } {
            let words: Vec<String> = bytes.chunks_exact(8).map(|w| w.iter().rev().map(|b| format!("{b:02x}")).collect()).collect();
            eprintln!("  at {from:#x}: {}", words.join(" "));
        }
        let mut near: Vec<_> = all.iter().filter(|e| e.0 < r + 256 && e.0 + e.2 > r.saturating_sub(64)).collect();
        near.sort_by_key(|e| std::cmp::Reverse(e.4));
        let mut kinds = [0usize; NAMES.len()];
        for (at, what, len, number, when) in near {
            let Some(n) = kinds.get_mut(*what as usize) else { continue };
            *n += 1;
            if *n > OF_A_KIND {
                continue;
            }
            eprintln!(
                "  near {r:#x}: {} {at:#x}+{len:#x}, {:.1} ms before, number {number}",
                NAMES[*what as usize],
                (now - when) as f64 / 1e3
            );
        }
    }
}
