//! `VICTORY_SEEN_KEEP=<file>` (off by default): what the card held in the
//! ranges looked at, and what title memory held when their submission was
//! prepared, whenever either is another than at the last look: to be compared
//! between a frame that shows something wrong and those beside it. (With
//! `VICTORY_SEEN_TABLES` and `VICTORY_SEEN_LARGEST`: the arrays that the draws
//! of a material read by index.)
//!
//! A record is sixteen dwords and what they say follows them:
//! `KEEP`, 1, frame, submission, address (two), bytes, flags (1: the card's
//! bytes follow, else they are those of the look before; 2: title memory's
//! follow, else they are the card's), whether something told early was in the
//! air, milliseconds. Or `KEEP`, 2, frame, submission, address (two), bytes,
//! root parameter and descriptor, by which a draw reads it, the low half of
//! its program's hash, the list's number in the submission (high 12 bits) and
//! the draw's among those asked about in the list.

use std::fs::File;
use std::io::{BufWriter, Write};

use super::*;

struct Kept {
    to: BufWriter<File>,
    /// By range: what the card held at the last look, and the frame of it.
    last: HashMap<(usize, usize), (Box<[u8]>, u64)>,
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

pub(super) fn on() -> bool {
    static FILE: OnceLock<Option<String>> = OnceLock::new();
    let Some(name) = FILE.get_or_init(|| std::env::var("VICTORY_SEEN_KEEP").ok().filter(|v| !v.is_empty())) else {
        return false;
    };
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if kept.is_none()
        && let Ok(file) = File::create(name)
    {
        *kept = Some(Kept { to: BufWriter::with_capacity(4 << 20, file), last: HashMap::new() });
    }
    kept.is_some()
}

fn head(kind: u32, it: &Before, (at, len): (usize, usize), more: u32) -> [u8; 64] {
    let told = u32::from(crate::ahead::behind().is_some());
    let words = [
        0x5045_454b,
        kind,
        it.frame as u32,
        it.submission as u32,
        at as u32,
        (at as u64 >> 32) as u32,
        len as u32,
        more,
        told,
        now_ms() as u32,
    ];
    let mut bytes = [0u8; 64];
    for (to, word) in bytes.chunks_exact_mut(4).zip(words) {
        to.copy_from_slice(&word.to_le_bytes());
    }
    bytes
}

/// The look `it` was read: `card` is what the card held.
pub(super) fn put(it: &Before, card: &[u8]) {
    if !on() {
        return;
    }
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let Some(Kept { to, last }) = kept.as_mut() else { return };
    // (Diagnostics: what cannot be written is missing from the file.)
    for name in &it.named {
        let mut bytes = head(2, it, (name.at, name.len), u32::from(name.root) << 16 | name.k);
        bytes[32..36].copy_from_slice(&name.shader.to_le_bytes());
        bytes[36..40].copy_from_slice(&name.draw.to_le_bytes());
        let _ = to.write_all(&bytes);
    }
    for &(span, at, len) in &it.ranges {
        let span = &it.spans[span];
        let off = span.off + (at - span.at);
        let (card, title) = (&card[off..off + len], &it.behind[off..off + len]);
        let new = last.get(&(at, len)).is_none_or(|(was, _)| **was != *card);
        let other = title != card;
        let _ = to.write_all(&head(1, it, (at, len), u32::from(new) | u32::from(other) << 1));
        if new {
            let _ = to.write_all(card);
        }
        if other {
            let _ = to.write_all(title);
        }
        match last.get_mut(&(at, len)) {
            Some(held) if !new => held.1 = it.frame,
            _ => _ = last.insert((at, len), (card.into(), it.frame)),
        }
    }
    let _ = to.flush();
    last.retain(|_, (_, frame)| *frame + 64 >= it.frame);
}
