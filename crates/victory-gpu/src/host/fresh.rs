//! The allocators of our own lists (the sends to copies in the card's
//! memory and their compare, `Host::card_before`) reset on a thread of
//! their own when the lists come back (`Host::card_done`), so the
//! submitting thread takes them ready (`VICTORY_RESET_ASIDE=1`; off by
//! default). An allocator's reset is the driver's work: ~5 % of the
//! submitting thread's CPU on the RX 580 (profile prof-now-k), on the path
//! where the card may stand idle behind that thread.
//!
//! The title's host lists of a flight that landed are reset and kept there
//! too ([`land`]; `VICTORY_LISTS_ASIDE=1`, off by default): some 30 a frame,
//! 1.5 ms of that thread's (timeline tl26-k), and letting go what they held.

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

use super::Prelude;

/// A list and its allocator moved between threads (D3D12 objects are
/// free-threaded; one thread at a time has it).
struct Moved(bool, Prelude);
// SAFETY: free-threaded objects, used by one thread at a time.
unsafe impl Send for Moved {}

/// Lists whose allocators were reset: the compare's, then the sends'.
static READY: Mutex<(Vec<Moved>, Vec<Moved>)> = Mutex::new((Vec::new(), Vec::new()));

static TO_RESET: Mutex<Option<Sender<Moved>>> = Mutex::new(None);

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RESET_ASIDE").is_some_and(|v| v == "1"))
}

/// A list come back: `None` if it went to be reset (it comes back through
/// [`take`]), else the list, for the pool as before.
pub(super) fn give(check: bool, list: Prelude) -> Option<Prelude> {
    if !on() {
        return Some(list);
    }
    let mut to = TO_RESET.lock().unwrap_or_else(|e| e.into_inner());
    if to.is_none() {
        let (tx, rx) = channel::<Moved>();
        let started = std::thread::Builder::new().name("victory-reset".into()).spawn(move || {
            crate::cores::keep_helper_on_fast_cores("victory-reset");
            for Moved(check, list) in rx {
                // SAFETY: the list's submission has run (`Host::card_done`)
                // and nothing records into it until it is taken.
                if unsafe { super::life::reset(&list.0) }.is_ok() {
                    let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
                    if check { ready.0.push(Moved(true, list)) } else { ready.1.push(Moved(false, list)) }
                }
                // (One whose reset failed is dropped: a new one is made.)
            }
        });
        if started.is_err() {
            return Some(list);
        }
        *to = Some(tx);
    }
    match to.as_ref().map(|tx| tx.send(Moved(check, list))) {
        Some(Ok(())) => None,
        Some(Err(back)) => Some(back.0.1),
        None => None,
    }
}

/// A list of the kind (`check`: the compare's) whose allocator was reset.
pub(super) fn take(check: bool) -> Option<Prelude> {
    if !on() {
        return None;
    }
    let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
    let pool = if check { &mut ready.0 } else { &mut ready.1 };
    pool.pop().map(|Moved(_, list)| list)
}

/// The lists of a flight, and the ones of them that ran.
type Landed = (Vec<crate::list::Detached>, Vec<usize>);
struct MovedLists(Landed);
// SAFETY: as [`Moved`]'s; a flight's lists go from the queue's thread to the
// submitting one as they are, and nobody else has them.
unsafe impl Send for MovedLists {}

static LANDED: Mutex<Option<Sender<MovedLists>>> = Mutex::new(None);

/// `landed`, if it is not taken off to a thread of ours, which resets them.
pub(super) fn land(landed: Vec<Landed>) -> Vec<Landed> {
    if landed.is_empty() || !crate::asked!("VICTORY_LISTS_ASIDE") {
        return landed;
    }
    let mut to = LANDED.lock().unwrap_or_else(|e| e.into_inner());
    if to.is_none() {
        let (tx, rx) = channel::<MovedLists>();
        let started = std::thread::Builder::new().name("victory-landed".into()).spawn(move || {
            crate::cores::keep_helper_on_fast_cores("victory-landed");
            for MovedLists((lists, order)) in rx {
                crate::list::recycle(lists, &order);
            }
        });
        if started.is_err() {
            return landed;
        }
        *to = Some(tx);
    }
    let Some(to) = to.as_ref() else {
        return landed;
    };
    landed.into_iter().filter_map(|l| to.send(MovedLists(l)).err().map(|back| back.0.0)).collect()
}
