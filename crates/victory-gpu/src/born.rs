//! Diagnostics: the host objects made while the world runs, by what they are
//! and which thread made them, and how long that thread stood at each. Making
//! one asks the kernel for memory of the card's and waits until it is there:
//! of the samples of the threads that translate lists, one in seven that was
//! not idle stood in it (profile `prof67-k`, 2026-12-23).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

/// By (what, thread's name without its number): how many, microseconds, bytes.
static BORN: Mutex<BTreeMap<(&'static str, String), (u64, u64, u64)>> = Mutex::new(BTreeMap::new());

/// An object being made: counted when this goes.
pub(crate) struct Born(&'static str, u64, Instant);

/// The calling thread makes a `what` of `bytes` from here until the value goes.
pub(crate) fn of(what: &'static str, bytes: u64) -> Born {
    Born(what, bytes, Instant::now())
}

impl Drop for Born {
    fn drop(&mut self) {
        let us = self.2.elapsed().as_micros() as u64;
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("the title's").trim_end_matches(|c: char| c.is_ascii_digit() || c == '-');
        let mut born = BORN.lock().unwrap_or_else(|e| e.into_inner());
        let sum = born.entry((self.0, name.to_owned())).or_default();
        *sum = (sum.0 + 1, sum.1 + us, sum.2 + self.1);
    }
}

/// For the frame-rate line.
pub(crate) fn line(frames: f64) {
    let born = std::mem::take(&mut *BORN.lock().unwrap_or_else(|e| e.into_inner()));
    if born.is_empty() {
        return;
    }
    let mut all: Vec<_> = born.into_iter().collect();
    all.sort_by_key(|(_, sum)| std::cmp::Reverse(sum.1));
    let told: Vec<String> = all
        .iter()
        .map(|((what, thread), (n, us, bytes))| {
            format!(
                "{what} on {thread} {:.1} in {:.2} ms ({:.1} KB each)",
                *n as f64 / frames,
                *us as f64 / 1000.0 / frames,
                *bytes as f64 / 1024.0 / *n as f64
            )
        })
        .collect();
    tracing::info!("host objects made, per frame: {}", told.join("; "));
}

#[cfg(test)]
mod tests {
    #[test]
    fn objects_are_counted_by_what_and_thread() {
        drop(super::of("a thing", 10));
        let made = || drop(super::of("a thing", 20));
        std::thread::Builder::new().name("maker-7".into()).spawn(made).unwrap().join().unwrap();
        let born = super::BORN.lock().unwrap();
        assert_eq!(born.get(&("a thing", "maker".to_owned())).map(|b| (b.0, b.2)), Some((1, 20)));
    }
}
