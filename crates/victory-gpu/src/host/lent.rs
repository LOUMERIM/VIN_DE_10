//! `VICTORY_KEEP_COPY_BUFFERS=1`: the buffers that lists' copies go through (a
//! texture's texels on their way from or to title memory) are kept when their
//! list is done with them, for the next copy that wants one.
//!
//! Each copy had one of its own, made and let go: the kernel finds it memory,
//! maps it for the card, and the thread that translates the list stands until
//! it has. On the RX 580 PC five a frame in the world, standing still, took
//! 26-31 ms of those threads, 4 to 7 ms each (run `born74-k`, 2026-12-23), and
//! half of a frame's chain runs through those threads. (A/B-able.)

use super::{Host, ID3D12Resource};
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use windows::core::Interface;

/// What a buffer is for: the CPU fills it, or reads it back.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum For {
    Upload,
    ReadBack,
}

/// A buffer of [`Lent::size`] bytes (whole steps of [`STEP`]), lent to a list.
pub(super) struct Lent {
    pub(super) buffer: ID3D12Resource,
    /// Where it is mapped (0: a read-back buffer, mapped when it is read).
    pub(super) data: usize,
    pub(super) size: u64,
    what: For,
}

/// A buffer takes as much memory whatever it holds under this.
const STEP: u64 = 64 << 10;
/// A bigger copy has a buffer of its own, as ever.
const BIGGEST: u64 = 2 << 20;
/// The bytes kept of each kind; past it those kept longest are let go.
const MOST: u64 = 32 << 20;

/// Those no list has, the one given back last at the end.
struct Kept<T>(VecDeque<(T, u64)>, u64);

impl<T> Kept<T> {
    const fn new() -> Self {
        Kept(VecDeque::new(), 0)
    }

    /// The smallest that holds `size` bytes, if it is not over twice that.
    fn take(&mut self, size: u64) -> Option<(T, u64)> {
        let fits = self.0.iter().enumerate().filter(|(_, (_, s))| (size..=size * 2).contains(s));
        let at = fits.min_by_key(|(_, (_, s))| *s)?.0;
        let taken = self.0.remove(at)?;
        self.1 -= taken.1;
        Some(taken)
    }

    /// Keeps `thing`; what goes for it.
    fn give(&mut self, thing: T, size: u64, most: u64) -> Vec<T> {
        self.0.push_back((thing, size));
        self.1 += size;
        let mut gone = Vec::new();
        while self.1 > most
            && let Some((thing, size)) = self.0.pop_front()
        {
            self.1 -= size;
            gone.push(thing);
        }
        gone
    }
}

static KEPT: [Mutex<Kept<(ID3D12Resource, usize)>>; 2] = [const { Mutex::new(Kept::new()) }; 2];

fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_KEEP_COPY_BUFFERS") {
        return on;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_KEEP_COPY_BUFFERS").is_some_and(|v| v == "1"))
}

/// A buffer for a copy of `size` bytes, kept or made; `None` if copies have
/// buffers of their own (the switch, or one this big). What it holds is
/// whatever the last copy left.
pub(super) fn take(host: &Host, what: For, size: u64) -> Option<Lent> {
    if !on() || size > BIGGEST {
        return None;
    }
    let size = size.max(1).next_multiple_of(STEP);
    let kept = KEPT[what as usize].lock().unwrap_or_else(|e| e.into_inner()).take(size);
    if let Some(((buffer, data), size)) = kept {
        return Some(Lent { buffer, data, size, what });
    }
    let (buffer, data) = match what {
        For::Upload if super::card_steps::stage() > 1 => host.shared_buffer(size)?,
        For::Upload => host.upload_buffer(size)?,
        For::ReadBack => (host.read_back_buffer(size)?, std::ptr::null_mut()),
    };
    super::name(&buffer, || format!("a list's copies {size:#x}"));
    Some(Lent { buffer, data: data as usize, size, what })
}

/// Whether nothing else holds `buffer`.
fn held_by_us_alone(buffer: &ID3D12Resource) -> bool {
    let raw = buffer.as_raw();
    // SAFETY: a live COM object; its count is raised and put back, and what
    // `Release` returns is the count then.
    unsafe {
        let calls = &**raw.cast::<*const windows::core::IUnknown_Vtbl>();
        (calls.AddRef)(raw);
        (calls.Release)(raw) == 1
    }
}

/// The list `lent` was lent to has run and was reset (or never ran). One that
/// something still holds (a view in a descriptor heap) is let go.
pub(super) fn give_back(lent: Vec<Lent>) {
    for Lent { buffer, data, size, what } in lent {
        if held_by_us_alone(&buffer) {
            let gone = KEPT[what as usize].lock().unwrap_or_else(|e| e.into_inner()).give((buffer, data), size, MOST);
            drop(gone);
        }
    }
}

/// Every one kept is let go (the system refused a buffer).
pub(super) fn relieve() {
    for kept in &KEPT {
        let gone = std::mem::replace(&mut *kept.lock().unwrap_or_else(|e| e.into_inner()), Kept::new());
        drop(gone);
    }
}

#[cfg(test)]
mod tests {
    use super::Kept;

    #[test]
    fn the_smallest_that_holds_a_copy_is_taken_and_the_oldest_goes() {
        let mut kept = Kept::new();
        for (name, size) in [("a", 4), ("b", 2), ("c", 3), ("d", 2)] {
            assert!(kept.give(name, size, 11).is_empty());
        }
        assert_eq!(kept.take(1), Some(("b", 2)));
        assert_eq!(kept.take(3), Some(("c", 3)));
        assert_eq!(kept.take(5), None);
        // (Over twice what is asked for.)
        assert_eq!(kept.take(1), Some(("d", 2)));
        assert_eq!(kept.take(1), None);
        assert_eq!(kept.1, 4);
        assert_eq!(kept.give("e", 9, 11), ["a"]);
        assert_eq!((kept.0.len(), kept.1), (1, 9));
        // One bigger than all that may be kept is not.
        assert_eq!(kept.give("f", 12, 11), ["e", "f"]);
        assert_eq!((kept.0.len(), kept.1), (0, 0));
    }
}
