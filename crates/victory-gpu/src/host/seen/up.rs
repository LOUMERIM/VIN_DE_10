//! Diagnostics (`VICTORY_SEEN_UP=<bytes>[,<bytes>…]`, the sizes of the copies asked about; off by default): each
//! submission that sends title memory up into the card's side of such a copy.
//!
//! What shaders write in write-combined title memory stays on the card (`VICTORY_WC_NO_BACK=1`): title memory has older
//! bytes there. In a buffer only shaders write nothing should ever go up again once its copy is made; what does puts
//! the older bytes over a shader's.

use std::sync::{Arc, OnceLock};

use crate::shadow::Shadow;

/// Ranges named in a line.
const NAMED: usize = 8;

fn asked() -> &'static [u64] {
    static SIZES: OnceLock<Vec<u64>> = OnceLock::new();
    SIZES.get_or_init(|| sizes(&std::env::var("VICTORY_SEEN_UP").unwrap_or_default()))
}

fn sizes(text: &str) -> Vec<u64> {
    text.split(',').filter_map(|v| v.trim().parse().ok()).collect()
}

/// `dirty`: the offsets of each copy that go up ahead of the submission being prepared.
pub(crate) fn tell(dirty: &[(Arc<Shadow>, Vec<(usize, usize)>)]) {
    if asked().is_empty() {
        return;
    }
    for (shadow, ranges) in dirty {
        let (start, len) = shadow.span();
        if !asked().contains(&len) {
            continue;
        }
        let bytes: usize = ranges.iter().map(|&(a, b)| b - a).sum();
        let named: Vec<String> = ranges
            .iter()
            .take(NAMED)
            .map(|&(a, b)| {
                let mut there = vec![0u8; (b - a).min(1 << 16)];
                let read = crate::host::read_into((start as usize + a) as *const u8, &mut there);
                let set = there.iter().filter(|&&v| v != 0).count();
                format!("{a:#x}+{:#x} ({} not 0)", b - a, if read { set as i64 } else { -1 })
            })
            .collect();
        tracing::info!(
            "seen-up f{} s{} {start:#x}+{len:#x}: {bytes} bytes in {} ranges: {}",
            crate::queue::presented(),
            crate::shadow::being_prepared(),
            ranges.len(),
            named.join(", ")
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes_are_read_and_what_is_no_number_is_left_out() {
        assert_eq!(super::sizes("52428800, 26214400,x"), [52_428_800, 26_214_400]);
        assert!(super::sizes("").is_empty());
    }
}
