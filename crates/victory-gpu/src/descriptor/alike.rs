//! Whether the texture a slot shows can stand for the one it was just
//! written with (`VICTORY_KEEP_ALIKE=1`, off by default; `0`: only judged and
//! counted). Off: no defect was seen to come of it (al2-k to al7-k,
//! 2026-12-28).
//!
//! A title that streams textures puts one elsewhere in its memory and writes
//! the slots that show it again; until the new place is uploaded, a frame or
//! two, the slot goes on showing the old one ([`super::keep_shown`]). Which
//! texture it is was judged by the description alone. But textures of one
//! description are common (a level of detail has the same size and format on
//! every other thing), and a title gives the slot of something gone to
//! something new: that one was drawn with another thing's picture until its
//! own came. Two views of one description are the same texture if its memory
//! begins alike: the small levels are first there. One of another is not kept:
//! the slot shows the neutral texture meanwhile, as for a texture that is new
//! altogether.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::{Kin, View};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alike {
    Yes,
    No,
    /// Nothing is in the new place yet.
    Empty,
    /// How the old one begins was not noted, or its size says nothing.
    Unknown,
}

/// Address and description of a placed texture's view.
fn place(view: &View) -> Option<(u64, &[u32; 14])> {
    match view {
        View::Placed(false, resource, desc) if resource[0] != 1 => Some((u64::from(desc[10]) | u64::from(desc[11]) << 32, resource)),
        _ => None,
    }
}

fn judge(kin: Kin, old: &View, new: &View) -> Alike {
    let (Some((from, was)), Some((to, is))) = (place(old), place(new)) else {
        return Alike::Unknown;
    };
    let began = crate::resource::texture_at_made(from, was).and_then(crate::resource::texture_began);
    let Some((len, held)) = began else {
        return Alike::Unknown;
    };
    let len = len as usize;
    // (Of another size: only the first block, whose small levels they share.)
    if kin == Kin::Sized && len < crate::texture::BEGINNING || crate::resource::placed_bytes(is).is_none_or(|b| b < len as u64) {
        return Alike::Unknown;
    }
    if crate::texture::mapped_bytes(to as *const u8, len) < len as u64 {
        return Alike::Empty;
    }
    thread_local! {
        static BYTES: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    BYTES.with(|bytes| {
        let mut bytes = bytes.borrow_mut();
        bytes.resize(crate::texture::BEGINNING, 0);
        let bytes = &mut bytes[..len];
        crate::host::copy_mapped(bytes.as_mut_ptr(), to as *const u8, len, false);
        if bytes.iter().all(|&b| b == 0) {
            Alike::Empty
        } else if crate::texture::beginning(bytes).1 == held {
            Alike::Yes
        } else {
            Alike::No
        }
    })
}

/// Judged since the start: of the same description by [`Alike`], of another
/// size by [`Alike`].
static JUDGED: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

/// Whether slot `index` goes on showing `old`.
pub(super) fn stays(index: u32, kin: Kin, old: &View, new: &View) -> bool {
    let row = match kin {
        Kin::Moved => 0,
        Kin::Sized => 4,
        _ => return true,
    };
    static SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = crate::asked!("VICTORY_KEEP_ALIKE");
    let counted = cfg!(feature = "diagnostics") && *SET.get_or_init(|| std::env::var_os("VICTORY_KEEP_ALIKE").is_some());
    if !on && !counted {
        return true;
    }
    let alike = judge(kin, old, new);
    #[cfg(feature = "diagnostics")]
    DECIDED.lock().unwrap_or_else(|e| e.into_inner()).insert(index, alike);
    #[cfg(not(feature = "diagnostics"))]
    let _ = index;
    let n = JUDGED[row + alike as usize].fetch_add(1, Relaxed) + 1;
    if n.is_multiple_of(2000) {
        let [a, b, c, d, e, f, g, h] = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| JUDGED[i].load(Relaxed));
        tracing::info!(
            "slots written with another texture of the same description (VICTORY_KEEP_ALIKE), since the start: {a} the same picture, {b} another, {c} not there yet, \
             {d} not known; in another size: {e}, {f}, {g}, {h}"
        );
    }
    !(on && kin == Kin::Moved && alike == Alike::No)
}

/// Diagnostics: how the slots that went on showing another texture were judged
/// when they were written, and how many were by how they are judged once the
/// new one is shown ([`Alike`] each).
#[cfg(feature = "diagnostics")]
static DECIDED: std::sync::Mutex<std::collections::BTreeMap<u32, Alike>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
#[cfg(feature = "diagnostics")]
static TURNED: [[AtomicU64; 4]; 4] = [const { [const { AtomicU64::new(0) }; 4] }; 4];

/// Diagnostics: the slots of a frame that showed another picture until now.
#[cfg(feature = "diagnostics")]
#[derive(Default)]
struct Frame {
    frame: u64,
    slots: u32,
    /// Submissions were begun meanwhile: their draws may have read it.
    sent: u32,
    most_sent: u64,
    most_ms: u64,
    names: Vec<String>,
}

/// Diagnostics: slot `index` showed `was` since `asked` (ms) and `begun`
/// submissions until now, when it shows `key`. A line for every frame with
/// slots that showed another picture.
#[cfg(feature = "diagnostics")]
pub(super) fn shown(index: u32, was: u64, key: u64, asked: u64, begun: u64) {
    let view = |key: u64| super::view_at(key as u32, (key >> 32) as u32);
    let (Some(old), Some(new)) = (view(was), view(key)) else { return };
    let kin = super::kin(&old, &new);
    let (Some((_, a)), Some((to, _))) = (place(&old), place(&new)) else { return };
    if !matches!(kin, Kin::Moved | Kin::Sized) {
        return;
    }
    let now = judge(kin, &old, &new);
    let then = DECIDED.lock().unwrap_or_else(|e| e.into_inner()).remove(&index).unwrap_or(Alike::Unknown);
    TURNED[then as usize][now as usize].fetch_add(1, Relaxed);
    let all: u64 = TURNED.iter().flatten().map(|n| n.load(Relaxed)).sum();
    if all.is_multiple_of(2000) {
        let rows = TURNED.each_ref().map(|row| row.each_ref().map(|n| n.load(Relaxed)));
        tracing::info!(
            "slots that showed another texture meanwhile, by how they were judged when written (same, other, nothing there, not known), and then when shown: {rows:?}"
        );
    }
    if matches!(now, Alike::Yes | Alike::Unknown) {
        return;
    }
    static FRAME: std::sync::Mutex<Option<Frame>> = std::sync::Mutex::new(None);
    let mut slot = FRAME.lock().unwrap_or_else(|e| e.into_inner());
    let current = crate::frame::current();
    if slot.as_ref().is_some_and(|f| f.frame != current)
        && let Some(f) = slot.take()
    {
        tracing::info!(
            "frame {}: {} slots had shown another picture ({} of them while submissions were begun, {} at most; {} ms at most): {}",
            f.frame,
            f.slots,
            f.sent,
            f.most_sent,
            f.most_ms,
            f.names.join(", ")
        );
    }
    let f = slot.get_or_insert_with(|| Frame { frame: current, ..Default::default() });
    let sent = crate::host::submissions().0.saturating_sub(begun);
    f.slots += 1;
    f.sent += u32::from(sent > 0);
    f.most_sent = f.most_sent.max(sent);
    f.most_ms = f.most_ms.max(crate::host::now_ms().saturating_sub(asked));
    if f.names.len() < 6 {
        f.names.push(format!("{index}: {}x{} format {} at {to:#x}, {sent}", a[4], a[6], a[8]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(address: u64, width: u32) -> View {
        let mut resource = [0; 14];
        resource[0] = 3;
        resource[4] = width;
        let mut desc = [0; 16];
        desc[1] = 4;
        desc[10] = address as u32;
        desc[11] = (address >> 32) as u32;
        View::Placed(false, resource, desc)
    }

    #[test]
    fn what_was_not_noted_is_not_judged() {
        let (old, new) = (at(0x1000, 64), at(0x9000, 64));
        assert_eq!(judge(Kin::Moved, &old, &new), Alike::Unknown);
        assert!(stays(1, Kin::Moved, &old, &new));
        assert!(stays(1, Kin::Other, &old, &new), "judged by its kind only");
    }

    #[test]
    fn a_beginning_is_the_first_block() {
        let mut bytes = vec![7u8; crate::texture::BEGINNING + 100];
        let whole = crate::texture::beginning(&bytes);
        bytes[crate::texture::BEGINNING + 5] = 9;
        assert_eq!(crate::texture::beginning(&bytes), whole);
        bytes[5] = 9;
        assert_ne!(crate::texture::beginning(&bytes), whole);
        assert_eq!(crate::texture::beginning(&bytes[..64]).0, 64);
    }
}
