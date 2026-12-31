//! A slow look, by a thread of its own, at every placed texture the title
//! fills that has a host copy: whether the copy was filled at all, with the
//! levels its views show, and from the bytes title memory still holds
//! (`VICTORY_TEXTURE_AUDIT=1`: says so; `2`: and brings up to date what is
//! not; off by default).
//!
//! What tells that a texture's memory changed is many things (descriptor
//! writes, guards, notices of the runtime's, looks at 48 KiB some frames
//! after an upload), and a change none of them sees stays wrong until the
//! title writes the slot again. A guard in the prison corridor had both
//! forearms covered in small blocks of green and blue for all of the scene
//! (runs nrm1, pca1, 2026-12-26 and 27, S46 in docs/gtavilow/SUSPEITAS.md).
//! What this finds, or does not find while that shows, says on which side of
//! the upload it comes about.
//!
//! What is found is looked at again a second later: a texture being streamed
//! in is different for some frames, and is no fault.

use std::collections::HashMap;
use std::time::Duration;

use super::Digest;
use crate::resource::Filled;

/// 0: off; 1: looks and says; 2: brings up to date too.
fn mode() -> u8 {
    static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| mode_of(std::env::var("VICTORY_TEXTURE_AUDIT").ok().as_deref()))
}

fn mode_of(asked: Option<&str>) -> u8 {
    match asked.map(str::trim) {
        Some("1") => 1,
        Some("2") => 2,
        _ => 0,
    }
}

/// Between two looks, and the bytes of title memory read at each: 80 MB a
/// second, a hundredth of the memory's own pace.
const TICK: Duration = Duration::from_millis(50);
const BYTES: usize = 4 << 20;
/// Entries of the table gone through at each, with the table held.
const ENTRIES: usize = 1024;
/// Until what was found is looked at again.
const AGAIN_MS: u64 = 1000;
/// Lines said of single textures: of pictures ([`picture`]) alone.
const SAY: u64 = 3000;

/// Whether `t`, which a slot shows or draws read through tables if `seen`, is
/// a picture somebody may see. Of the first run's 7,400 found wrong most were
/// copies no slot showed any more, their memory another's since, and small
/// tables the title writes anew every frame.
fn picture(t: &Filled, seen: bool) -> bool {
    // (The block compressed formats.)
    seen && matches!(t.shape[4], 70..=84 | 94..=99) && t.bytes >= 16 << 10
}

/// What is wrong with a host copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrong {
    /// No upload was ever noted: it shows what lay there before.
    Never,
    /// A view shows levels it was not filled with.
    Levels,
    /// Title memory holds other bytes than it was filled from.
    Old,
    /// The card copied into it, which holds uploads off for good, and title
    /// memory has changed since the first look at it.
    Under,
}

/// `first`: what title memory held at the first look, of a texture the card
/// copied into (`None`: it did not). `shown`: the level its views begin at,
/// as the layout is read, if any shows it. `now`: what title memory holds.
fn judge(t: &Filled, first: Option<Digest>, shown: Option<u32>, now: Digest) -> Option<Wrong> {
    if let Some(first) = first {
        return (first != now).then_some(Wrong::Under);
    }
    let Some((from, held)) = t.held else {
        return Some(Wrong::Never);
    };
    if shown.is_some_and(|shown| shown.max(t.base) < from) {
        return Some(Wrong::Levels);
    }
    (held != now).then_some(Wrong::Old)
}

/// A texture found wrong, to be looked at again.
struct Suspect {
    wrong: Wrong,
    now: Digest,
    held: Option<(u32, Digest)>,
    serial: u64,
    due: u64,
}

#[derive(Default)]
struct Counts {
    rounds: u64,
    looked: u64,
    bytes: u64,
    away: u64,
    suspected: u64,
    passed: u64,
    wrong: [u64; 4],
    /// Of the wrong ones: that a slot shows; read through tables.
    shown: u64,
    tabled: u64,
    /// Pictures of them, by what is wrong.
    pictures: [u64; 4],
    healed: u64,
}

/// Starts the looks, once, if they are asked for.
pub(crate) fn start() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if mode() == 0 {
        return;
    }
    ONCE.call_once(|| {
        let _ = std::thread::Builder::new().name("victory-texture-audit".into()).spawn(walk);
    });
}

fn walk() {
    let mut from = 0;
    let mut suspects: HashMap<usize, Suspect> = HashMap::new();
    // Of textures the card copied into: the copy, and what title memory held
    // at the first look.
    let mut first_looks: HashMap<usize, (u64, Digest)> = HashMap::new();
    // Said already: the copy and what title memory held.
    let mut known: HashMap<usize, (u64, Digest)> = HashMap::new();
    let mut count = Counts::default();
    let mut said = crate::host::now_ms();
    loop {
        std::thread::sleep(TICK);
        let now = crate::host::now_ms();
        let due: Vec<usize> = suspects.iter().filter(|(_, s)| s.due <= now).map(|(&at, _)| at).take(256).collect();
        for at in due {
            let Some(before) = suspects.remove(&at) else { continue };
            // (Gone since, or not to be had now: the next round finds it.)
            let Some((t, _)) = crate::resource::filled(at, 1, 1).and_then(|(mut t, _)| t.pop().filter(|t| t.this == at).map(|t| (t, ()))) else {
                continue;
            };
            let Some((wrong, holds)) = look(&t, &mut first_looks, &mut count) else {
                count.passed += 1;
                continue;
            };
            if wrong != before.wrong || holds != before.now || t.held != before.held || t.serial != before.serial {
                // Still on its way.
                suspects.insert(at, Suspect { wrong, now: holds, held: t.held, serial: t.serial, due: now + AGAIN_MS });
                continue;
            }
            if known.insert(at, (t.serial, holds)) == Some((t.serial, holds)) {
                continue;
            }
            found(&t, wrong, &mut count);
        }
        let Some((some, next)) = crate::resource::filled(from, ENTRIES, BYTES) else { continue };
        from = next;
        count.rounds += u64::from(next == 0);
        for t in some {
            if suspects.contains_key(&t.this) {
                continue;
            }
            if let Some((wrong, holds)) = look(&t, &mut first_looks, &mut count) {
                if known.get(&t.this) == Some(&(t.serial, holds)) {
                    continue;
                }
                count.suspected += 1;
                suspects.insert(t.this, Suspect { wrong, now: holds, held: t.held, serial: t.serial, due: now + AGAIN_MS });
            }
        }
        if now.saturating_sub(said) >= 10_000 {
            said = now;
            tracing::info!(
                "textures looked at against title memory (VICTORY_TEXTURE_AUDIT={}), since the start: {} rounds, {} looks, {} MB, {} away; {} not right at a look, {} of them right a second later; wrong for good: {} never filled, {} without levels a view shows, {} with other bytes than title memory, {} the card copied into with title memory changed since; {} of them in a slot, {} read through tables; pictures in a slot or a table: {:?} of those kinds, {} brought up again",
                mode(),
                count.rounds,
                count.looked,
                count.bytes >> 20,
                count.away,
                count.suspected,
                count.passed,
                count.wrong[0],
                count.wrong[1],
                count.wrong[2],
                count.wrong[3],
                count.shown,
                count.tabled,
                count.pictures,
                count.healed,
            );
        }
    }
}

/// What is wrong with `t` now, and what title memory holds; `None`: nothing,
/// or none of its memory is mapped.
fn look(t: &Filled, first_looks: &mut HashMap<usize, (u64, Digest)>, count: &mut Counts) -> Option<(Wrong, Digest)> {
    let now = super::with_read(t.bytes, |read| {
        (crate::host::read_there(t.memory as *const u8, read) != 0).then(|| super::digest(read))
    });
    count.looked += 1;
    count.bytes += t.bytes as u64;
    let Some(now) = now else {
        count.away += 1;
        return None;
    };
    let first = super::host_wrote(t.this).then(|| {
        let first = first_looks.entry(t.this).or_insert((t.serial, now));
        if first.0 != t.serial {
            *first = (t.serial, now);
        }
        first.1
    });
    let shown = crate::descriptor::host::first_viewed(t.memory as u64).map(|level| t.reads.get(level as usize).copied().unwrap_or(0));
    judge(t, first, shown, now).map(|wrong| (wrong, now))
}

/// `t` was wrong the same way a second ago: said, and brought up to date.
fn found(t: &Filled, wrong: Wrong, count: &mut Counts) {
    let shown = crate::descriptor::host::first_viewed(t.memory as u64);
    let tabled = super::is_staged(t.this as super::This);
    count.wrong[wrong as usize] += 1;
    count.shown += u64::from(shown.is_some());
    count.tabled += u64::from(tabled);
    if !picture(t, shown.is_some() || tabled) {
        return;
    }
    count.pictures[wrong as usize] += 1;
    let n: u64 = count.pictures.iter().sum();
    if n <= SAY {
        let [width, height, layers, levels, format] = t.shape;
        tracing::warn!(
            ?wrong,
            address = format_args!("{:#x}", t.memory),
            bytes = t.bytes,
            shape = format_args!("{width}x{height}x{layers} l{levels} f{format}"),
            base = t.base,
            filled_from = t.held.map(|held| held.0),
            ever_filled_from = t.ever.trailing_zeros(),
            shown_from = shown,
            tabled,
            the_card_writes_there = ?crate::resource::target_at(t.memory as u64),
            n,
            "a texture's host copy does not hold what title memory holds"
        );
    }
    // (What the card copied into it may be what the title wants there.)
    if mode() == 2 && wrong != Wrong::Under {
        super::forget_filling(t.this);
        crate::descriptor::host::remapped(t.memory, 1);
        count.healed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(base: u32, held: Option<(u32, Digest)>) -> Filled {
        Filled { this: 1, memory: 0x1000, bytes: 4096, shape: [4, 4, 1, 1, 98], base, held, ever: 0, serial: 7, reads: vec![0, 1, 2, 2] }
    }

    #[test]
    fn a_copy_is_judged_by_what_filled_it() {
        let (a, b) = (Digest(1), Digest(2));
        assert_eq!(judge(&filled(0, Some((0, a))), None, Some(0), a), None);
        assert_eq!(judge(&filled(0, Some((0, a))), None, Some(0), b), Some(Wrong::Old));
        assert_eq!(judge(&filled(0, None), None, None, a), Some(Wrong::Never));
        // Filled from level 2 on, and a view shows level 0 of the copy.
        assert_eq!(judge(&filled(0, Some((2, a))), None, Some(0), a), Some(Wrong::Levels));
        assert_eq!(judge(&filled(0, Some((2, a))), None, Some(2), a), None);
        // The copy has no level above 2: the view shows none either.
        assert_eq!(judge(&filled(2, Some((2, a))), None, Some(0), a), None);
        // The card copied into it: judged by what title memory did since.
        assert_eq!(judge(&filled(0, None), Some(a), Some(0), a), None);
        assert_eq!(judge(&filled(0, None), Some(a), Some(0), b), Some(Wrong::Under));
    }

    #[test]
    fn the_audit_is_off_unless_asked_for() {
        assert!(picture(&Filled { bytes: 1 << 16, ..filled(0, None) }, true));
        assert!(!picture(&Filled { bytes: 1 << 16, ..filled(0, None) }, false));
        assert!(!picture(&Filled { bytes: 1 << 16, shape: [16, 4, 1, 1, 10], ..filled(0, None) }, true));
        assert_eq!([None, Some("0"), Some(""), Some("1"), Some(" 2 ")].map(mode_of), [0, 0, 0, 1, 2]);
    }
}
