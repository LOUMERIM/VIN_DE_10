//! Upload memory for lists' scratch data, in chunks that lists hand each
//! other: a list takes a chunk when it first needs one and gives all of
//! them back when it is reset or dropped ([`give`]), for the next list
//! ([`take`]).
//!
//! A descriptor slot that shows bytes of a chunk (a draw's constants,
//! `HostList::scratch_held`) keeps the chunk's buffer until it shows
//! something else, long after the list is done with it. Letting such a
//! chunk go frees nothing: with the system short of memory, which a 16 GB PC
//! is every second, the sweep let all spare chunks go, the slots kept them,
//! and the next lists made new ones, 4 to 6 ms each (17 a second in
//! `pool2-k`, 2026-12-25). After 16 minutes 3,141 chunks stood, 1,074 MB of
//! the PC's memory, with 50 MB of them counted as ours (`win1-k`'s census).
//! So a chunk that something else holds is kept for the next list
//! ([`held_too`]; `VICTORY_SCRATCH_HELD=0`: let go as before).

use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

use super::{ALIVE, Host, keep_freed, name, references};

/// A chunk of upload memory for lists' scratch data: the buffer, its
/// mapping.
pub(super) struct Chunk {
    pub(super) buffer: ID3D12Resource,
    pub(super) data: usize,
}

// SAFETY: a D3D12 resource (free-threaded) and its persistent mapping,
// written only by the list that holds the chunk.
unsafe impl Send for Chunk {}

/// Upload chunks handed out front to back: the chunks (each with its
/// bytes), the one in use and the bytes used in it.
#[derive(Default)]
pub(super) struct Scratch {
    pub(super) chunks: Vec<(Chunk, u64)>,
    pub(super) current: usize,
    pub(super) used: u64,
}

// SAFETY: the chunk pointers are persistent mappings of upload buffers.
unsafe impl Send for Scratch {}

impl Drop for Scratch {
    fn drop(&mut self) {
        give(std::mem::take(&mut self.chunks));
    }
}

/// A chunk's bytes.
pub(super) const CHUNK: u64 = 4 << 20;
/// A list's first chunk when the chunks are shared ([`pool`]): most
/// lists put a few constants or a rectangle's corners there, and every
/// list that did took 4 MiB of the PC's memory for it.
pub(super) const FIRST: u64 = 256 << 10;
/// The most bytes of chunks kept while no list holds them.
pub(super) const SPARE_MOST: u64 = 128 << 20;
/// The same with [`keep_freed`].
const SPARE_KEPT: u64 = 1 << 30;

/// The most bytes of chunks kept while no list holds them: [`SPARE_KEPT`]
/// with [`keep_freed`] unless [`crate::residency::limited_host_ram`], else
/// [`SPARE_MOST`].
/// `VICTORY_SCRATCH_SPARE_MB` sets it instead (`0`: none kept, every chunk
/// is freed when its list gives it back). Lower, more chunks are freed at
/// give-back and made anew by the next list; nothing else changes.
fn spare_most() -> u64 {
    static ASKED: OnceLock<Option<u64>> = OnceLock::new();
    let asked = *ASKED.get_or_init(|| {
        std::env::var("VICTORY_SCRATCH_SPARE_MB")
            .ok()
            .and_then(|v| v.trim().parse().ok())
    });
    spare_limit(asked, keep_freed(), crate::residency::limited_host_ram())
}

/// [`spare_most`] for a limit asked in MiB, [`keep_freed`] and
/// [`crate::residency::limited_host_ram`] (`limited`).
fn spare_limit(asked_mb: Option<u64>, keep: bool, limited: bool) -> u64 {
    match asked_mb {
        Some(mb) => mb.saturating_mul(1 << 20),
        None if keep && !limited => SPARE_KEPT,
        None => SPARE_MOST,
    }
}

/// Whether lists share their scratch chunks: a list takes a chunk when it
/// first needs one, a small one first, and gives all of them back when it
/// is reset or dropped, for the next list. Before, a list kept every chunk
/// it ever took (4 MiB each) for as long as it lived, used or not, and the
/// host lists of held submissions, which live for one submission, each
/// made theirs anew: some 57 upload buffers of 4 MiB made, zeroed and
/// freed per frame of gameplay (run 60).
/// `VICTORY_SCRATCH_POOL=0`: chunks of 4 MiB kept by their list, as before.
pub(super) fn pool() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SCRATCH_POOL").is_none_or(|v| v != "0"))
}

/// Things of some sizes that nothing holds now, kept for whoever next asks
/// for one of the same size.
struct Spare<T> {
    kept: Vec<(T, u64)>,
    bytes: u64,
}

impl<T> Spare<T> {
    const fn new() -> Self {
        Spare { kept: Vec::new(), bytes: 0 }
    }

    /// A kept thing of `size` bytes, the one given last.
    fn take(&mut self, size: u64) -> Option<T> {
        let at = self.kept.iter().rposition(|(_, s)| *s == size)?;
        self.bytes -= size;
        Some(self.kept.remove(at).0)
    }

    /// Keeps `thing` (`size` bytes) unless that takes the kept bytes past
    /// `most`: then it comes back.
    fn give(&mut self, thing: T, size: u64, most: u64) -> Option<T> {
        if self.bytes.saturating_add(size) > most {
            return Some(thing);
        }
        self.bytes += size;
        self.kept.push((thing, size));
        None
    }

    /// Takes kept things out, those kept longest first, until no more than
    /// `limit` bytes are kept or `stays` holds the rest back.
    fn let_go(&mut self, limit: u64, stays: impl Fn(&T) -> bool) -> Vec<(T, u64)> {
        if self.bytes <= limit {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut left = Vec::with_capacity(self.kept.len());
        for (thing, size) in self.kept.drain(..) {
            if self.bytes > limit && !stays(&thing) {
                self.bytes -= size;
                out.push((thing, size));
            } else {
                left.push((thing, size));
            }
        }
        self.kept = left;
        out
    }
}

/// Scratch chunks no list holds.
static SPARE: Mutex<Spare<Chunk>> = Mutex::new(Spare::new());

/// Whether something beside the chunk's owner holds its buffer: a
/// descriptor slot, for all that is known here. Letting it go frees nothing.
fn held_too(chunk: &Chunk) -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SCRATCH_HELD").is_none_or(|v| v != "0")) && references(&chunk.buffer) > 1
}

/// Every spare scratch chunk that nothing else holds let go (an upload
/// buffer was refused). The number let go.
pub(super) fn relieve() -> usize {
    trim(0)
}

/// A scratch chunk of `size` bytes: one kept ([`SPARE`]) or a new one.
pub(super) fn take(host: &Host, size: u64) -> Option<Chunk> {
    if pool()
        && let Some(chunk) = SPARE.lock().unwrap_or_else(|e| e.into_inner()).take(size)
    {
        ALIVE[3].fetch_sub(1, Ordering::Relaxed);
        ALIVE[4].fetch_sub(size, Ordering::Relaxed);
        ALIVE[5].fetch_add(1, Ordering::Relaxed);
        return Some(chunk);
    }
    let (buffer, data) = host.upload_buffer(size)?;
    name(&buffer, || "list scratch".into());
    ALIVE[1].fetch_add(1, Ordering::Relaxed);
    ALIVE[2].fetch_add(size, Ordering::Relaxed);
    Some(Chunk {
        buffer,
        data: data as usize,
    })
}

/// A list is done with `chunks` (it was reset after its submissions ran,
/// or dropped): kept for the next list, or freed past [`spare_most`] (unless
/// something else holds it) and without the pool.
pub(super) fn give(chunks: Vec<(Chunk, u64)>) {
    if chunks.is_empty() {
        return;
    }
    let mut freed = Vec::new();
    {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        for (chunk, size) in chunks {
            let back = if pool() {
                let most = if held_too(&chunk) { u64::MAX } else { spare_most() };
                spare.give(chunk, size, most)
            } else {
                Some(chunk)
            };
            match back {
                None => {
                    ALIVE[3].fetch_add(1, Ordering::Relaxed);
                    ALIVE[4].fetch_add(size, Ordering::Relaxed);
                }
                Some(chunk) => {
                    ALIVE[1].fetch_sub(1, Ordering::Relaxed);
                    ALIVE[2].fetch_sub(size, Ordering::Relaxed);
                    freed.push(chunk);
                }
            }
        }
    }
    // Freed outside the lock.
    drop(freed);
}

/// `VICTORY_SCRATCH_LEAST_MB=32`: with the system short of memory, spare
/// scratch chunks are let go down to so many MB, not all of them, as is done
/// without it. On a 16 GB PC memory is short every second, some 10 MB were
/// spare, and the next frames made the same chunks again, 1.3 a frame at 4 to
/// 6 ms each, on the threads that translate lists (`ab75-k`, 2026-12-23).
/// (A/B-able: 32 or the number set, against none.)
pub(super) fn spare_least() -> u64 {
    static ASKED: OnceLock<u64> = OnceLock::new();
    let asked = *ASKED.get_or_init(|| std::env::var("VICTORY_SCRATCH_LEAST_MB").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    #[cfg(feature = "diagnostics")]
    match crate::ab::pick("VICTORY_SCRATCH_LEAST_MB") {
        Some(true) => return if asked > 0 { asked << 20 } else { 32 << 20 },
        Some(false) => return 0,
        None => {}
    }
    asked << 20
}

/// Lets go of spare scratch chunks down to `limit` bytes, those kept longest
/// first and none that something else holds ([`held_too`]). The number let
/// go.
pub(super) fn trim(limit: u64) -> usize {
    let freed = SPARE.lock().unwrap_or_else(|e| e.into_inner()).let_go(limit, held_too);
    let count = freed.len() as u64;
    let bytes: u64 = freed.iter().map(|(_, s)| *s).sum();
    ALIVE[1].fetch_sub(count, Ordering::Relaxed);
    ALIVE[2].fetch_sub(bytes, Ordering::Relaxed);
    ALIVE[3].fetch_sub(count, Ordering::Relaxed);
    ALIVE[4].fetch_sub(bytes, Ordering::Relaxed);
    // (Freed here, outside the lock.)
    freed.len()
}

#[cfg(test)]
mod tests {
    use super::{SPARE_KEPT, SPARE_MOST, Spare, spare_limit};

    /// Unset, the limit is as it was: 1 GiB with `keep_freed` unless the
    /// host's RAM is limited, 128 MiB otherwise. An asked limit wins.
    #[test]
    fn spare_limit_is_as_before_unless_asked() {
        assert_eq!(SPARE_KEPT, 1 << 30);
        assert_eq!(SPARE_MOST, 128 << 20);
        assert_eq!(spare_limit(None, true, false), 1 << 30);
        assert_eq!(spare_limit(None, true, true), 128 << 20);
        assert_eq!(spare_limit(None, false, false), 128 << 20);
        assert_eq!(spare_limit(None, false, true), 128 << 20);
        for (keep, limited) in [(true, false), (true, true), (false, false), (false, true)] {
            assert_eq!(spare_limit(Some(64), keep, limited), 64 << 20);
            assert_eq!(spare_limit(Some(0), keep, limited), 0);
        }
        assert_eq!(spare_limit(Some(u64::MAX), true, false), u64::MAX);
    }

    /// Kept things come back by size, the last given first, and nothing is
    /// kept past the limit.
    #[test]
    fn kept_things_come_back_by_size_within_the_limit() {
        let mut spare: Spare<u32> = Spare::new();
        assert_eq!(spare.take(4), None);
        assert_eq!(spare.give(1, 4, 10), None);
        assert_eq!(spare.give(2, 1, 10), None);
        assert_eq!(spare.give(3, 4, 10), None);
        assert_eq!(spare.bytes, 9);
        // Past the limit: handed back, nothing changes.
        assert_eq!(spare.give(4, 4, 10), Some(4));
        assert_eq!(spare.bytes, 9);
        assert_eq!(spare.take(2), None, "no thing of that size");
        assert_eq!(spare.take(4), Some(3));
        assert_eq!(spare.take(4), Some(1));
        assert_eq!(spare.take(4), None);
        assert_eq!(spare.take(1), Some(2));
        assert_eq!(spare.bytes, 0);
        assert!(spare.kept.is_empty());
    }

    /// With memory short, what nothing else holds goes, the longest kept
    /// first; what something else holds stays for the next list, whatever
    /// the limit.
    #[test]
    fn what_something_else_holds_is_not_let_go() {
        let mut spare: Spare<u32> = Spare::new();
        for (thing, size) in [(1, 4), (2, 1), (3, 4), (4, 1)] {
            assert_eq!(spare.give(thing, size, u64::MAX), None);
        }
        assert_eq!(spare.let_go(10, |_| false), []);
        assert_eq!(spare.let_go(6, |_| false), [(1, 4)], "down to the limit");
        assert_eq!(spare.let_go(0, |&t| t == 3), [(2, 1), (4, 1)]);
        assert_eq!((spare.bytes, spare.kept.len()), (4, 1));
        assert_eq!(spare.take(4), Some(3), "and the next list takes it");
        assert_eq!(spare.bytes, 0);
    }
}
