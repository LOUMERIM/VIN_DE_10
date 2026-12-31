//! The parts of a request, for `VICTORY_DSTORAGE_PHASES=1` (`crate::phases`).

use crate::phases::{Meter, Within};

#[derive(Clone, Copy)]
pub(super) enum Phase {
    /// The file.
    Read,
    /// Finding where it goes: the page list, a view, the guards opened.
    Open,
    /// Unpacking into the title's memory, or a buffer.
    Unpack,
    /// Telling the card's side that the bytes are there: the guards again.
    Said,
    /// Handing the result in: the scheduler's lock.
    HandIn,
    /// All else.
    Rest,
}

static REQUESTS: Meter = Meter::new(
    "VICTORY_DSTORAGE_PHASES",
    "DirectStorage requests",
    &["reading", "opening", "unpacking", "saying so", "handing in", "the rest"],
);

pub(super) fn within(phase: Phase) -> Within {
    REQUESTS.within(phase as usize)
}

/// Counts a request that is done.
pub(super) fn count() {
    REQUESTS.count(1);
}
