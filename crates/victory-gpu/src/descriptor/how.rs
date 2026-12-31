//! Diagnostics: how the slots of the view heap came to show what they do, for a slot found
//! wrong (`VICTORY_LOOK_AT`; nothing is kept without it). The last things done to each slot,
//! newest last, with the frame, the time and the record of the title's it was made of.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const SLOTS: usize = 1 << 21;
/// Things kept of each slot.
const KEPT: usize = 4;

/// What is done to a slot.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum How {
    Taken = 1,
    GivenBack,
    /// Constants, noted to be made with their table.
    Constants,
    /// A view this list had made before; one made now; one it could not make.
    Again,
    Made,
    NotMade,
    /// Written with its table's others.
    Together,
    At,
    /// As that, but the host has no such view.
    AtNothing,
    Null,
    Copied,
    Raw,
}

const NAMES: [&str; 13] = [
    "?", "taken", "given back", "constants", "again", "made", "not made", "together", "at", "at: nothing", "null", "copied", "raw",
];

fn all() -> Option<&'static [[AtomicU64; 2]]> {
    static ALL: OnceLock<Option<Box<[[AtomicU64; 2]]>>> = OnceLock::new();
    ALL.get_or_init(|| {
        std::env::var_os("VICTORY_LOOK_AT").filter(|v| !v.is_empty() && v != "0")?;
        Some((0..SLOTS * KEPT).map(|_| [const { AtomicU64::new(0) }; 2]).collect())
    })
    .as_deref()
}

/// `how` was done to `n` slots from `first` on, of the title's record `words`.
pub(super) fn note(first: u32, n: u32, how: How, words: [u32; 3]) {
    let Some(all) = all() else { return };
    let what = (how as u64) << 56 | (crate::frame::current() & 0xff_ffff) << 32 | (crate::host::now_ms() & 0xffff_ffff);
    let of = u64::from(words[2]) << 32 | u64::from(words[1]);
    for slot in first as usize..(first as usize + n as usize).min(SLOTS) {
        let mine = &all[slot * KEPT..(slot + 1) * KEPT];
        for i in 1..KEPT {
            mine[i - 1][0].store(mine[i][0].load(Relaxed), Relaxed);
            mine[i - 1][1].store(mine[i][1].load(Relaxed), Relaxed);
        }
        mine[KEPT - 1][0].store(what, Relaxed);
        mine[KEPT - 1][1].store(of, Relaxed);
    }
}

/// What was done to `slot`.
pub(crate) fn told(slot: u32) -> String {
    let Some(mine) = all().and_then(|all| all.get(slot as usize * KEPT..(slot as usize + 1) * KEPT)) else {
        return String::new();
    };
    let one = |m: &[AtomicU64; 2]| {
        let (what, of) = (m[0].load(Relaxed), m[1].load(Relaxed));
        let how = NAMES.get((what >> 56) as usize).copied().unwrap_or("?");
        let view = (of != 0).then(|| super::super::view_at(of as u32, (of >> 32) as u32));
        format!("{how} f{} {:.3} s {of:x} {view:x?}", what >> 32 & 0xff_ffff, (what & 0xffff_ffff) as f64 / 1e3)
    };
    mine.iter().filter(|m| m[0].load(Relaxed) != 0).map(one).collect::<Vec<_>>().join("; ")
}
