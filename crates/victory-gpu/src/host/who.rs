//! Diagnostics: which copies the words are of that submissions send up as pairs of offset and value,
//! and which the title's bytes put in under flights' writes (`VICTORY_WHO_SENDS=1`, off by default).
//!
//! With the title told early (`VICTORY_TELL_AHEAD`) the store sends 544,000 such words a frame, 103,000
//! without, in fewer bytes over all (runs fp2-k and tell0-k): if a few copies have nearly all of them,
//! those can go another way; if not, the form they are sent in has to be a smaller one, and then it counts
//! in how many pages of 4 KiB they lie.

use super::*;
use std::collections::HashMap;

/// Since the last frame line, by the copy's place and length: words, runs of them, pages of 4 KiB they lie
/// in, bytes sent as copies of their own, times; and of what went in under flights' writes, pages of 64 KiB
/// looked at, runs, bytes.
static BY_COPY: Mutex<Option<HashMap<(u64, u64), [u64; 8]>>> = Mutex::new(None);

pub(crate) fn on() -> bool {
    crate::asked!("VICTORY_WHO_SENDS")
}

fn add(copy: (u64, u64), at: usize, n: &[u64]) {
    let mut by = BY_COPY.lock().unwrap_or_else(|e| e.into_inner());
    let of = by.get_or_insert_default().entry(copy).or_default();
    for (of, n) in of[at..].iter_mut().zip(n) {
        *of += n;
    }
}

/// What of `ranges` (offsets in a copy, in order) goes as pairs, `short` says, and what not.
fn split(ranges: &[(usize, usize)], short: impl Fn(&(usize, usize)) -> bool) -> [u64; 5] {
    let mut n = [0, 0, 0, 0, 1];
    let mut last = usize::MAX;
    for r @ &(a, b) in ranges {
        if !short(r) {
            n[3] += (b - a) as u64;
            continue;
        }
        n[0] += (b - a) as u64 / 4;
        n[1] += 1;
        for page in a / 4096..b.div_ceil(4096) {
            if page != last {
                n[2] += 1;
                last = page;
            }
        }
    }
    n
}

/// A submission sends `ranges` of the copy up.
pub(super) fn sent(copy: (u64, u64), ranges: &[(usize, usize)], short: impl Fn(&(usize, usize)) -> bool) {
    add(copy, 0, &split(ranges, short));
}

/// The title's bytes went into the copy under flights' writes.
pub(crate) fn under(copy: (u64, u64), pages: usize, runs: u64, bytes: u64) {
    add(copy, 5, &[pages as u64, runs, bytes]);
}

/// For the frame-rate line.
pub(super) fn log(frames: f64) {
    let Some(by) = BY_COPY.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    let mut by: Vec<_> = by.into_iter().collect();
    let all: [f64; 8] = std::array::from_fn(|i| by.iter().map(|(_, of)| of[i]).sum::<u64>() as f64 / frames);
    let mut top = |key: usize| -> String {
        by.sort_unstable_by_key(|(_, of)| std::cmp::Reverse(of[key]));
        let of = |&((start, len), n): &((u64, u64), [u64; 8])| {
            let n = n.map(|n| n as f64 / frames);
            if key == 0 {
                format!("{start:#x}+{len:#x} {:.0} in {:.0} runs, {:.0} pages, {:.1}x", n[0], n[1], n[2], n[4])
            } else {
                format!("{start:#x}+{len:#x} {:.0} in {:.1} pages, {:.0} KB", n[6], n[5], n[7] / 1024.0)
            }
        };
        by.iter().filter(|(_, n)| n[key] > 0).take(8).map(of).collect::<Vec<_>>().join("; ")
    };
    let (words, runs) = (top(0), top(6));
    tracing::info!(
        "words sent up as pairs per frame, by copy (VICTORY_WHO_SENDS): {:.0} in {:.0} runs in {:.0} pages of 4 KiB of {} copies, \
         beside {:.1} MB as copies of their own: {words}; runs put in under flights' writes: {:.0} in {:.0} pages of 64 KiB, {:.0} KB: {runs}",
        all[0],
        all[1],
        all[2],
        by.len(),
        all[3] / (1 << 20) as f64,
        all[6],
        all[5],
        all[7] / 1024.0,
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn words_are_counted_by_the_pages_they_lie_in() {
        let ranges = [(0, 8), (16, 20), (4092, 4100), (8192, 8192 + 512), (12288, 12292)];
        let n = super::split(&ranges, |&(a, b)| b - a <= 256);
        // (2 + 1 + 2 + 1 words; pages 0, 1 and 3; the long one goes as a copy.)
        assert_eq!(n, [6, 4, 3, 512, 1]);
    }
}
