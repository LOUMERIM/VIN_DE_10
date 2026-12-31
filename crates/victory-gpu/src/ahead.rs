//! The title told a frame early that the card is done with a frame
//! (`VICTORY_TELL_AHEAD=1`, or its phase of `VICTORY_AB`; off by default;
//! with `VICTORY_QUIET_WAIT`, whose waits it cuts short).
//!
//! Before it records a frame the title waits until the card has done the one
//! two before it: two frames are under way, and on the PC of this project
//! recording, translating and submitting one take as long as the card takes
//! for it. Each of the two is then late for the other every second frame or
//! so, and the card stands (15 to 18 ms of a frame of 70, timelines of
//! 2026-12-21).
//!
//! With the switch that wait is over as soon as all the title waits for was
//! given to the card and the wait before it is really over: one frame more is
//! under way, never two. What the title may then do too early, and why it is
//! all right or what is done about it:
//!
//! - Write memory the card's lists read: they read copies of ours, brought up
//!   to date when a list is submitted, and what the title submits after such a
//!   wait is held back until all it was told early of has landed
//!   ([`behind`]). The frame between keeps the card busy meanwhile.
//! - Read what the card wrote, or clear it: it stands until that is there
//!   ([`hold`]).
//! - Go on with data it had the card move: it is not told early of a frame
//!   that moves some ([`copies`]).
//! - Take memory the card wrote in for something new: the card's bytes are
//!   left out where it wrote since ([`newer`]).
//! - Write descriptors that draws on the card read in place: the host slots
//!   show them when those have run (`crate::descriptor::show_later`), and a
//!   draw that reads one before that has its table made afresh.

use std::sync::atomic::{
    AtomicU64,
    Ordering::{Acquire, Relaxed, Release},
};

pub(crate) mod copies;
pub(crate) mod hold;
pub(crate) mod newer;
#[cfg(feature = "diagnostics")]
pub mod trail;

/// The last submission of what the title was told early.
static FLIGHT: AtomicU64 = AtomicU64::new(0);

/// Since the last frame line: waits cut short; asked for while the one before
/// was not over; asked for what is not with the card yet; submissions held
/// back.
static STATS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Whether the wait for `fence` to reach `until` may be over now, all of it
/// being with the card; the fence says so then.
pub(crate) fn tell(fence: usize, until: u64) -> bool {
    if !crate::asked!("VICTORY_TELL_AHEAD") {
        return false;
    }
    if behind().is_some() {
        STATS[1].fetch_add(1, Relaxed);
        return false;
    }
    let Some(flight) = crate::host::signalled_behind(fence, until) else {
        STATS[2].fetch_add(1, Relaxed);
        return false;
    };
    if copies::holds(flight) {
        return false;
    }
    hold::close(&crate::host::may_write(flight));
    crate::watch::since::told();
    // (Before the title knows.)
    {
        let _told = crate::descriptor::telling();
        FLIGHT.fetch_max(flight, Release);
    }
    #[cfg(feature = "diagnostics")]
    trail::note(trail::What::Told, 0, 0, flight);
    crate::fence::set_ahead(fence, until);
    STATS[0].fetch_add(1, Relaxed);
    true
}

/// The submission that has to land before anything the title submits now is
/// begun, if there is one.
pub(crate) fn behind() -> Option<u64> {
    let flight = FLIGHT.load(Acquire);
    (flight > crate::host::landed()).then_some(flight)
}

/// Diagnostics: what the title was told of early lands so many milliseconds
/// later than it could (`VICTORY_LAND_SLOW=<ms>`, 0): what goes wrong between
/// the two then goes wrong in minutes, not once an hour. `first`: the first
/// submission of those about to land.
#[cfg(feature = "diagnostics")]
pub(crate) fn land_slowly(first: Option<u64>) {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let ms = *MS.get_or_init(|| std::env::var("VICTORY_LAND_SLOW").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    if ms > 0 && first.is_some_and(|first| first <= FLIGHT.load(Acquire)) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// Whether the title was ever told anything early.
pub(crate) fn was() -> bool {
    FLIGHT.load(Relaxed) != 0
}

/// A submission was held back.
pub(crate) fn held() {
    STATS[3].fetch_add(1, Relaxed);
}

/// For the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    hold::log(frames);
    newer::log(frames);
    crate::watch::since::log(frames);
    copies::log(frames);
    crate::descriptor::later::log(frames);
    let [cut, early, away, held] = [0, 1, 2, 3].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if crate::asked!("VICTORY_TELL_AHEAD") || was() {
        let ages: Vec<String> = crate::descriptor::host::REWRITTEN_AFTER
            .iter()
            .map(|n| format!("{:.0}", n.swap(0, Relaxed) as f64 / frames.max(1e-9)))
            .collect();
        tracing::info!(
            "per frame, descriptors of tables read in place made from another record 0, 1, 2, ... frames (at the end: or more) \
             after a draw last read them: {}; tables made afresh for that {:.1}, slots shown later for it {:.1}; buffer views written \
             into slots draws read and made at once {:.1}, {:.1} of them in place of another; left as they were for another record of the same {:.1}",
            ages.join(", "),
            crate::draw::CHANGED_UNDER.swap(0, Relaxed) as f64 / frames.max(1e-9),
            crate::descriptor::LATER_COUNT.swap(0, Relaxed) as f64 / frames.max(1e-9),
            crate::descriptor::host::READ_AT_ONCE[0].swap(0, Relaxed) as f64 / frames.max(1e-9),
            crate::descriptor::host::READ_AT_ONCE[1].swap(0, Relaxed) as f64 / frames.max(1e-9),
            crate::descriptor::host::SAME_VIEW.swap(0, Relaxed) as f64 / frames.max(1e-9)
        );
    }
    if cut + early + away + held > 0.0 {
        tracing::info!(
            "per frame, the title's waits for the card cut short by a frame (VICTORY_TELL_AHEAD): {cut:.2}; looked at while the \
             one before was not over {early:.1}, or while not all was with the card {away:.1}; submissions held back {held:.1}"
        );
    }
}
