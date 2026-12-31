//! Command allocators several host lists share
//! (`VICTORY_SHARED_ALLOCATORS=<n>`, lists each of them takes; off by
//! default: every list has its own).
//!
//! An allocator takes 1 MB of the PC's memory shared with the card for the
//! first command recorded into it, whatever is recorded after that, and 1.1 ms
//! to make (RX 580, `lists_and_their_allocators`: 1.00 MB a list with one
//! list an allocator, 0.06 with 16). The world keeps ~1,250 host lists and
//! ~300 preludes alive: ~1.5 GB, of a budget of 7.5 GB and out of 16 GB of
//! RAM. In run mov58-k that memory passed 86 % while the camera moved, the
//! pool of idle lists shrank, the lists let go were made again in the same
//! frames (11 to 42 a frame, 1 to 2 ms each), and the title went down at
//! 7,597 MB.
//!
//! D3D12 lets lists be recorded into one allocator one after another, and
//! wants it reset only when all of them have run. So an allocator is a
//! list's alone from its opening to its close ([`take`], [`Share::done`]),
//! waits in [`KEPT`] for the next list while it has room, and is reset when
//! every list recorded into it has let go of its [`Share`], which a list does
//! once its last submission has run.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;

/// How many lists an allocator takes (0: every list has its own).
pub(crate) fn each() -> usize {
    static EACH: OnceLock<usize> = OnceLock::new();
    *EACH.get_or_init(|| std::env::var("VICTORY_SHARED_ALLOCATORS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

/// Allocators alive.
pub(crate) static ALIVE: AtomicU64 = AtomicU64::new(0);

/// How long an allocator with nothing in it stays, in milliseconds, and how
/// many of them stay for good.
const IDLE_MS: u64 = 10_000;
const IDLE_KEPT: usize = 4;

struct Allocator {
    of: ID3D12CommandAllocator,
    /// Lists opened on it since its last reset.
    lists: AtomicUsize,
    /// When it was last taken or reset (`now_ms`).
    at: AtomicU64,
}

// SAFETY: a D3D12 object may move between threads; it is used by the one list
// that has it open, or by whoever took it out of `KEPT` with no list left.
unsafe impl Send for Allocator {}
// SAFETY: as above.
unsafe impl Sync for Allocator {}

impl Drop for Allocator {
    fn drop(&mut self) {
        ALIVE.fetch_sub(1, Relaxed);
    }
}

/// The allocators no list records into now.
static KEPT: Mutex<Vec<Arc<Allocator>>> = Mutex::new(Vec::new());

/// A list's part in an allocator, from its opening until its last submission
/// has run.
pub(crate) struct Share {
    of: Option<Arc<Allocator>>,
    /// Being recorded into: nobody else may have it. (Let go of so, as after
    /// a `Close` that failed, the allocator goes with its last list.)
    open: bool,
}

/// An allocator for a list that opens now: the fullest that still has room,
/// or an empty one, or a new one.
pub(super) fn take(device: &ID3D12Device) -> windows::core::Result<Share> {
    let kept = {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        let most = each();
        let best = (0..kept.len())
            .filter(|&i| kept[i].lists.load(Relaxed) < most)
            .max_by_key(|&i| (kept[i].lists.load(Relaxed), kept[i].at.load(Relaxed)));
        best.map(|i| kept.swap_remove(i))
    };
    let of = match kept {
        Some(of) => of,
        None => {
            // SAFETY: plain object creation.
            let of = unsafe { device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT) }?;
            ALIVE.fetch_add(1, Relaxed);
            Arc::new(Allocator { of, lists: AtomicUsize::new(0), at: AtomicU64::new(0) })
        }
    };
    of.lists.fetch_add(1, Relaxed);
    of.at.store(super::now_ms(), Relaxed);
    Ok(Share { of: Some(of), open: true })
}

impl Share {
    /// The allocator, for the list that opens on it.
    pub(super) fn allocator(&self) -> Option<&ID3D12CommandAllocator> {
        self.of.as_ref().map(|a| &a.of)
    }

    /// The list is closed: the next one may record.
    pub(super) fn done(&mut self) {
        if !std::mem::replace(&mut self.open, false) {
            return;
        }
        if let Some(of) = &self.of {
            KEPT.lock().unwrap_or_else(|e| e.into_inner()).push(of.clone());
        }
    }
}

impl Drop for Share {
    /// The list has run, or was never sent. The last list of an allocator
    /// that has no room left resets it.
    fn drop(&mut self) {
        let Some(of) = self.of.take() else {
            return;
        };
        if self.open {
            return;
        }
        let which = Arc::as_ptr(&of);
        let full = of.lists.load(Relaxed) >= each();
        drop(of);
        if !full {
            return;
        }
        let now = super::now_ms();
        let (mine, old) = {
            let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
            // (Whether nobody else has it is asked with its place in `KEPT`
            // held: a share is only ever cloned out of an open one.)
            let mine = (0..kept.len())
                .find(|&i| Arc::as_ptr(&kept[i]) == which)
                .filter(|&i| Arc::get_mut(&mut kept[i]).is_some())
                .map(|i| kept.swap_remove(i));
            (mine, spare(&mut kept, now))
        };
        drop(old);
        let Some(mine) = mine else {
            return;
        };
        // SAFETY: every list recorded into it has run and let go of it.
        if unsafe { super::life::reset(&mine.of) }.is_ok() {
            mine.lists.store(0, Relaxed);
            mine.at.store(now, Relaxed);
            KEPT.lock().unwrap_or_else(|e| e.into_inner()).push(mine);
        }
        // (One that did not reset goes; a new one is made.)
    }
}

/// One allocator with nothing in it that none took for [`IDLE_MS`], past
/// [`IDLE_KEPT`] of them: to be dropped outside the lock.
fn spare(kept: &mut Vec<Arc<Allocator>>, now: u64) -> Option<Arc<Allocator>> {
    let empty = |a: &Arc<Allocator>| a.lists.load(Relaxed) == 0;
    if kept.iter().filter(|a| empty(a)).count() <= IDLE_KEPT {
        return None;
    }
    let i = kept.iter().position(|a| empty(a) && now.saturating_sub(a.at.load(Relaxed)) > IDLE_MS)?;
    Some(kept.swap_remove(i))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shared megabytes, and the process's private ones.
    fn used(host: &super::super::Host) -> [f64; 2] {
        let [_, _, _, shared] = host.video_memory().unwrap_or_default();
        #[cfg(feature = "diagnostics")]
        let own = super::super::private_bytes();
        #[cfg(not(feature = "diagnostics"))]
        let own = 0u64;
        [shared as f64 / 1048576.0, own as f64 / 1048576.0]
    }

    /// Lists recorded one after another, `each` of them to an allocator: what
    /// they add. On the card, by hand:
    /// `cargo test -p victory-gpu --lib --all-features lists_and_their_allocators -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement on the card"]
    fn lists_and_their_allocators() {
        let host = super::super::host().expect("a host");
        const LISTS: usize = 384;
        let from = host.upload_buffer(1 << 20).expect("a buffer").0;
        let to = host.read_back_buffer(1 << 20).expect("a buffer");
        for (copies, each) in [(0, 1), (0, 16), (60, 1), (60, 4), (60, 16), (60, 64), (600, 1), (600, 16)] {
            let before = used(host);
            let started = std::time::Instant::now();
            let mut allocators: Vec<ID3D12CommandAllocator> = Vec::new();
            let mut lists: Vec<ID3D12GraphicsCommandList> = Vec::new();
            for i in 0..LISTS {
                // SAFETY: plain objects of ours; an allocator has one open list at a time.
                unsafe {
                    if i % each == 0 {
                        allocators.push(host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("an allocator"));
                    }
                    let list: ID3D12GraphicsCommandList = host
                        .device
                        .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, allocators.last().expect("one"), None)
                        .expect("a list");
                    for c in 0..copies {
                        list.CopyBufferRegion(&to, c * 256, &from, c * 256, 128);
                    }
                    list.Close().expect("closed");
                    lists.push(list);
                }
            }
            let made = started.elapsed();
            let after = used(host);
            let started = std::time::Instant::now();
            for a in &allocators {
                // SAFETY: nothing of them was sent.
                unsafe { a.Reset().expect("reset") };
            }
            let reset = started.elapsed();
            println!(
                "{copies} copies a list, {each} lists an allocator: {:.2} MB shared a list, {:.2} MB private; {:.0} us to make and record one, {:.1} us a list to reset the allocators",
                (after[0] - before[0]) / LISTS as f64,
                (after[1] - before[1]) / LISTS as f64,
                made.as_micros() as f64 / LISTS as f64,
                reset.as_micros() as f64 / LISTS as f64,
            );
            drop(lists);
            drop(allocators);
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
    }

    /// Lists share an allocator one after another, and it is reset only when
    /// all of them have let go of it.
    #[test]
    fn an_allocator_serves_its_lists_and_is_reset_after_the_last() {
        let Some(host) = super::super::host() else {
            return;
        };
        let most = each();
        if most < 2 {
            // (Asked for by the environment: `VICTORY_SHARED_ALLOCATORS=2`.)
            return;
        }
        // (What other tests left would be filled first.)
        KEPT.lock().unwrap().clear();
        let first = {
            let mut a = take(&host.device).unwrap();
            let open = take(&host.device).unwrap();
            assert_ne!(
                a.of.as_ref().map(Arc::as_ptr),
                open.of.as_ref().map(Arc::as_ptr),
                "one that is open is nobody else's"
            );
            a.done();
            a
        };
        let which = first.of.as_ref().map(Arc::as_ptr);
        let mut others: Vec<Share> = (1..most)
            .map(|_| {
                let mut s = take(&host.device).unwrap();
                s.done();
                s
            })
            .collect();
        assert!(others.iter().all(|s| s.of.as_ref().map(Arc::as_ptr) == which));
        let next = take(&host.device).unwrap();
        assert_ne!(next.of.as_ref().map(Arc::as_ptr), which, "a full one takes no more");
        let last = others.pop().unwrap();
        drop(others);
        drop(first);
        assert_eq!(last.of.as_ref().map(|a| a.lists.load(Relaxed)), Some(most), "one of its lists may still run");
        drop(last);
        let again = KEPT.lock().unwrap().iter().any(|a| Some(Arc::as_ptr(a)) == which && a.lists.load(Relaxed) == 0);
        assert!(again, "reset, and kept for the next");
    }
}
