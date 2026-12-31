//! What changed on the CPU's side of copies in the card's memory goes up on
//! a copy queue of its own (`VICTORY_UP_QUEUE=1`; off by default; A/B-able
//! with `VICTORY_AB=<s>,VICTORY_UP_QUEUE`).
//!
//! Without it the drawing queue copies the changed ranges from the PC's
//! memory to the card's side before a submission's lists: in a replay of
//! capture replay5, 269 copies and 76.6 MB, about 5 ms in which the drawing
//! queue does nothing else (PCIe-bound). With it the copy queue brings the
//! same bytes into a buffer of ours in the card's memory as soon as the
//! submission is prepared, while the drawing queue still runs earlier
//! submissions; the drawing queue waits for that copy (a fence) and then
//! copies from our buffer to the card's side, in the card's memory (about
//! 0.2 ms for those 76 MB), at the same place in its order as before. So
//! every list of the submission and of later ones finds the new bytes, and
//! no earlier one does: the card's side is still written only by the
//! drawing queue.
//!
//! With the sends of `send` (`VICTORY_SEND_OWN`, on by default) the bytes are
//! in the submission's own memory in the PC's: that comes up whole, in one
//! copy, and the sends (copies and pairs of offset and word) read it from our
//! buffer instead.
//!
//! The copy queue reads the CPU's side when the drawing queue would have,
//! or earlier, and never before the bytes were put there (it is sent after
//! that). Our buffer and lists belong to the submission's plan
//! (`CardPlan::up`) and come back with it when its submission has run
//! (`Host::card_done`), so they are not written again while in use.
//!
//! Each of our buffers grew to the most any submission it served had sent,
//! and stayed so: after a world load fourteen of them held 1,472 MB of a card
//! whose title sends some 10 MB a frame (run cen1). Now all submissions share
//! one buffer of a fixed size, each taking a piece of it until it has run
//! (`VICTORY_UP_SHARED_MB`, 192 by default); one that finds no room goes up on
//! the drawing queue. So nothing is made or let go of while the title plays.
//!
//! `VICTORY_UP_SHARED_MB=0`: a buffer for each, as before. A submission then
//! takes the smallest free one that holds its bytes, and one of which no
//! submission needed more than a quarter for ten seconds is let go of
//! (`VICTORY_UP_SHRINK`, on; `=0`: they only grow). The card hung in 2 of 10
//! long runs with that and in none of 11 without, and then in one without it
//! too (`sgc1-k`), at the same submission of the frame: it is not the cause
//! (S42 in SUSPEITAS.md).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

/// Whether it is on now (`VICTORY_UP_QUEUE=1`, or its phase of `VICTORY_AB`).
pub(super) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_UP_QUEUE") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_UP_QUEUE").is_some_and(|v| v == "1"))
}

/// The most bytes one submission sends this way; more go as before.
const MOST: u64 = 512 << 20;

/// Our buffers are made in sizes of powers of two from this on.
const LEAST: u64 = 4 << 20;

/// How long a buffer larger than [`LEAST`] stays with no submission that
/// needs its size, in milliseconds.
const KEPT_MS: u64 = 10_000;

/// Pieces of the shared buffer are whole numbers of these.
const STEP: u64 = 64 << 10;

/// The size of the shared buffer; 0: none.
fn shared_bytes() -> u64 {
    static BYTES: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *BYTES.get_or_init(|| {
        std::env::var("VICTORY_UP_SHARED_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(192) << 20
    })
}

/// The buffer all submissions share, and the pieces (start, end) of it in use,
/// in order.
struct Shared {
    buffer: ID3D12Resource,
    size: u64,
    taken: Vec<(u64, u64)>,
}

/// The first place with `bytes` free in a buffer of `size` with `taken` in use
/// (start, end; in order), and where in `taken` it goes.
fn room(taken: &[(u64, u64)], size: u64, bytes: u64) -> Option<(u64, usize)> {
    let mut from = 0;
    for (i, &(start, end)) in taken.iter().enumerate() {
        if start - from >= bytes {
            return Some((from, i));
        }
        from = end;
    }
    (size - from >= bytes).then_some((from, taken.len()))
}

impl Shared {
    fn take(&mut self, bytes: u64) -> Option<u64> {
        let (start, i) = room(&self.taken, self.size, bytes)?;
        self.taken.insert(i, (start, start + bytes));
        STATS[4].fetch_max(self.taken.iter().map(|t| t.1 - t.0).sum(), Relaxed);
        Some(start)
    }

    fn leave(&mut self, start: u64) {
        self.taken.retain(|t| t.0 != start);
    }
}

fn shrinks() -> bool {
    crate::toggled!("VICTORY_UP_SHRINK")
}

/// Which of the free slots, by the sizes of their buffers (0: none), takes
/// `total` bytes: the smallest that holds them, else the smallest of all, whose
/// buffer is made anew.
fn best(sizes: impl Iterator<Item = u64> + Clone, total: u64) -> Option<usize> {
    let holds = sizes.clone().enumerate().filter(|&(_, size)| size >= total).min_by_key(|&(_, size)| size);
    holds.or_else(|| sizes.enumerate().min_by_key(|&(_, size)| size)).map(|(i, _)| i)
}

/// Whether a submission of `total` bytes needs a buffer of `size`, and not one
/// of a fourth of it.
fn needs(size: u64, total: u64) -> bool {
    size <= LEAST || total > size / 4
}

/// Whether a buffer of `size` last needed at `needed` goes at `now` (both in
/// milliseconds).
fn rested(size: u64, needed: u64, now: u64) -> bool {
    size > LEAST && now.saturating_sub(needed) >= KEPT_MS
}

/// One submission's: a copy list and our buffer in the card's memory.
pub(super) struct Slot {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    /// A buffer of its own, and its size.
    bounce: Option<(ID3D12Resource, u64)>,
    /// Or its piece of the shared one: where that begins.
    piece: Option<(ID3D12Resource, u64)>,
    /// When a submission last needed a buffer of that size ([`needs`]).
    needed: u64,
}

// SAFETY: free-threaded D3D12 objects, used by one submission at a time.
unsafe impl Send for Slot {}

impl Slot {
    /// Our buffer, which holds what went up, and where in it that begins.
    pub(super) fn bounce(&self) -> Option<(&ID3D12Resource, u64)> {
        self.piece.as_ref().map(|p| (&p.0, p.1)).or_else(|| self.bounce.as_ref().map(|b| (&b.0, 0)))
    }
}

/// A slot that the thread that sends (`super::sender`) fills in, for the
/// submission's plan, which it comes back with.
pub(super) type Later = std::sync::Arc<Mutex<Option<Slot>>>;

struct Queue {
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    sent: u64,
    free: Vec<Slot>,
    /// `None` inside: it could not be made (then each has its own).
    shared: Option<Option<Shared>>,
}

impl Queue {
    fn shared(&mut self, host: &super::Host) -> Option<&mut Shared> {
        let size = shared_bytes();
        if size == 0 {
            return None;
        }
        self.shared
            .get_or_insert_with(|| {
                let buffer = host.uav_buffer(size)?;
                super::name(&buffer, || format!("copies in the card's memory: what goes up, {} MB for all", size >> 20));
                Some(Shared { buffer, size, taken: Vec::new() })
            })
            .as_mut()
    }

    /// `slot` is free again, its piece too.
    fn take_back(&mut self, mut slot: Slot) {
        if let (Some((_, start)), Some(Some(shared))) = (slot.piece.take(), self.shared.as_mut()) {
            shared.leave(start);
        }
        self.free.push(slot);
    }
}

// SAFETY: as `Slot`.
unsafe impl Send for Queue {}

/// `None` inside: none could be made (then nothing goes this way).
static QUEUE: Mutex<Option<Option<Queue>>> = Mutex::new(None);

/// Since the last frame-rate line: submissions, bytes, copies sent this
/// way; submissions that went as before because they were too big, found no
/// room or something could not be made; the most bytes of the shared buffer
/// in use at once.
pub(super) static STATS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

fn make_queue(device: &ID3D12Device) -> Option<Queue> {
    // SAFETY: plain object creation.
    let made = unsafe {
        (|| -> windows::core::Result<Queue> {
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_COPY,
                Priority: D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0,
                ..Default::default()
            })?;
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            Ok(Queue { queue, fence, sent: 0, free: Vec::new(), shared: None })
        })()
    };
    match made {
        Ok(q) => {
            super::name(&q.queue, || "copies in the card's memory: up queue".into());
            Some(q)
        }
        Err(e) => {
            tracing::warn!(error = %e, "no copy queue for what goes up to copies in the card's memory: it goes on the drawing queue");
            None
        }
    }
}

fn make_slot(device: &ID3D12Device) -> Option<Slot> {
    // SAFETY: plain object creation.
    unsafe {
        (|| -> windows::core::Result<Slot> {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &allocator, None)?;
            list.Close()?;
            Ok(Slot { allocator, list, bounce: None, piece: None, needed: 0 })
        })()
        .ok()
    }
}

/// One range: the card side, its offset, the CPU side, the bytes.
pub(super) type Range<'a> = (&'a ID3D12Resource, u64, &'a ID3D12Resource, u64);

/// Sends `ranges` (card side, offset, CPU side, bytes; the same offset on
/// both sides) up on the copy queue into our buffer and makes the drawing
/// queue wait for that; then `record` gets, for each range, our buffer and
/// the range's offset in it, to copy from there on the drawing queue.
/// `None`: nothing was sent (too many bytes, or nothing could be made); the
/// caller copies as before.
///
/// # Safety
/// Live buffers, the ranges lie in them; the CPU's sides hold the bytes to
/// send; `drawing` is the queue the lists that read the card sides go to.
pub(super) unsafe fn send(
    host: &super::Host,
    drawing: &ID3D12CommandQueue,
    ranges: &[Range<'_>],
    mut record: impl FnMut(usize, &ID3D12Resource, u64),
) -> Option<Slot> {
    let total: u64 = ranges.iter().map(|r| r.3.next_multiple_of(256)).sum();
    if total == 0 || total > MOST {
        STATS[3].fetch_add(1, Relaxed);
        return None;
    }
    let mut guard = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(q) = guard.get_or_insert_with(|| make_queue(&host.device)).as_mut() else {
        STATS[3].fetch_add(1, Relaxed);
        return None;
    };
    let now = super::now_ms();
    let piece = match q.shared(host) {
        Some(shared) => match shared.take(total.next_multiple_of(STEP)) {
            Some(start) => Some((shared.buffer.clone(), start)),
            None => {
                STATS[3].fetch_add(1, Relaxed);
                return None;
            }
        },
        None => None,
    };
    let taken = if piece.is_some() {
        q.free.pop()
    } else if shrinks() {
        // (No submission that reads a free one's buffer is still to run.)
        for slot in &mut q.free {
            if slot.bounce.as_ref().is_some_and(|b| rested(b.1, slot.needed, now)) {
                slot.bounce = None;
            }
        }
        best(q.free.iter().map(|s| s.bounce.as_ref().map_or(0, |b| b.1)), total).map(|i| q.free.swap_remove(i))
    } else {
        q.free.pop()
    };
    let Some(mut slot) = taken.or_else(|| make_slot(&host.device)) else {
        if let (Some((_, start)), Some(shared)) = (piece, q.shared(host)) {
            shared.leave(start);
        }
        STATS[3].fetch_add(1, Relaxed);
        return None;
    };
    slot.piece = piece;
    if slot.piece.is_none() && slot.bounce.as_ref().is_none_or(|b| b.1 < total) {
        let size = total.next_power_of_two().max(LEAST);
        slot.bounce = None;
        let Some(made) = host.uav_buffer(size) else {
            q.free.push(slot);
            STATS[3].fetch_add(1, Relaxed);
            return None;
        };
        super::name(&made, || format!("copies in the card's memory: what goes up, {} MB", size >> 20));
        slot.bounce = Some((made, size));
    }
    if slot.bounce.as_ref().is_some_and(|b| needs(b.1, total)) {
        slot.needed = now;
    }
    let (bounce, start) = slot.bounce().map(|(b, start)| (b.clone(), start))?;
    // SAFETY: the slot's last submission has run (it came back with its
    // plan); the caller's for the buffers.
    let recorded = unsafe {
        (|| -> windows::core::Result<()> {
            super::life::reset(&slot.allocator)?;
            super::life::open(&slot.list, &slot.allocator)?;
            let mut at = start;
            for &(_, offset, cpu, bytes) in ranges {
                slot.list.CopyBufferRegion(&bounce, at, cpu, offset, bytes);
                at += bytes.next_multiple_of(256);
            }
            super::life::close(&slot.list)?;
            super::life::execute(&q.queue, &[Some(windows::core::Interface::cast(&slot.list)?)]);
            q.sent += 1;
            super::life::signal(&q.queue, &q.fence, q.sent)?;
            Ok(())
        })()
    };
    if let Err(e) = recorded {
        // (Nothing waits for a copy that was not sent.)
        tracing::warn!(error = %e, "what goes up to copies in the card's memory could not go on the copy queue: as before");
        q.take_back(slot);
        STATS[3].fetch_add(1, Relaxed);
        return None;
    }
    // SAFETY: a fence of ours that the copy queue signals.
    if let Err(e) = unsafe { drawing.Wait(&q.fence, q.sent) } {
        // The drawing queue cannot be made to wait: wait here, so that
        // what follows still finds the bytes.
        tracing::warn!(error = %e, "the drawing queue could not wait for the up queue: waited on the CPU");
        // SAFETY: as above; a null event waits until the value is reached.
        let _ = unsafe { q.fence.SetEventOnCompletion(q.sent, windows::Win32::Foundation::HANDLE::default()) };
    }
    let mut at = start;
    for (i, r) in ranges.iter().enumerate() {
        record(i, &bounce, at);
        at += r.3.next_multiple_of(256);
    }
    STATS[0].fetch_add(1, Relaxed);
    STATS[1].fetch_add(ranges.iter().map(|r| r.3).sum::<u64>(), Relaxed);
    STATS[2].fetch_add(ranges.len() as u64, Relaxed);
    Some(slot)
}

/// A plan's slot, back once its submission has run.
pub(super) fn give_back(slot: Slot) {
    let mut guard = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(Some(q)) = guard.as_mut() {
        q.take_back(slot);
    }
}

/// For the frame-rate line.
pub(super) fn line(frames: f64) {
    let [subs, bytes, copies, before] = [0, 1, 2, 3].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames);
    if subs + before > 0.0 {
        tracing::info!(
            "copies in the card's memory brought up on a copy queue per frame (VICTORY_UP_QUEUE): {subs:.1} submissions, \
             {copies:.0} ranges, {:.1} MB; {before:.1} submissions sent up on the drawing queue (too big, no room, or nothing to \
             send with); at most {} of the {} MB they share in use (VICTORY_UP_SHARED_MB)",
            bytes / 1048576.0,
            STATS[4].swap(0, Relaxed) >> 20,
            shared_bytes() >> 20,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_of_the_shared_buffer_do_not_meet() {
        assert_eq!(room(&[], 100, 100), Some((0, 0)));
        assert_eq!(room(&[], 100, 101), None);
        let taken = [(10, 30), (30, 50), (70, 90)];
        assert_eq!(room(&taken, 100, 10), Some((0, 0)));
        assert_eq!(room(&taken, 100, 20), Some((50, 2)));
        assert_eq!(room(&taken, 100, 21), None);
        assert_eq!(room(&taken, 120, 30), Some((90, 3)));
        // Taken and left in turns, by a rule that is no pattern, none meet.
        let (mut taken, mut left): (Vec<(u64, u64)>, u64) = (Vec::new(), 1);
        for i in 0..5_000u64 {
            left = left.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(i | 1);
            let bytes = 1 + (left >> 40) % 200;
            if let Some((start, at)) = room(&taken, 1_000, bytes) {
                taken.insert(at, (start, start + bytes));
            } else {
                taken.remove((left >> 20) as usize % taken.len());
            }
            assert!(taken.windows(2).all(|w| w[0].1 <= w[1].0) && taken.last().is_none_or(|t| t.1 <= 1_000), "{taken:?}");
        }
    }

    #[test]
    fn a_submission_takes_the_smallest_buffer_that_holds_it() {
        let sizes = [256 << 20, 0, 8 << 20, 64 << 20];
        let best = |total: u64| best(sizes.iter().copied(), total);
        assert_eq!(best(1 << 20), Some(2));
        assert_eq!(best(9 << 20), Some(3));
        assert_eq!(best(100 << 20), Some(0));
        // None holds it: the one with the least to lose is made anew.
        assert_eq!(best(300 << 20), Some(1));
        assert_eq!(super::best(std::iter::empty(), 1), None);
    }

    #[test]
    fn a_large_buffer_goes_when_nothing_needs_it_for_a_while() {
        let big = 128 << 20;
        assert!(needs(big, 40 << 20) && !needs(big, 2 << 20));
        assert!(!rested(big, 1_000, 1_000 + KEPT_MS - 1));
        assert!(rested(big, 1_000, 1_000 + KEPT_MS));
        // The least there is stays, whatever is sent through it.
        assert!(needs(LEAST, 1) && !rested(LEAST, 0, u64::MAX));
    }
}
