//! `VICTORY_LAND_EACH=1` (off by default): a landing ends at the first fence
//! signal in the line, with the writes and signals right behind it.
//!
//! A landing tells the title nothing before the work of all its flights is
//! done (`Host::relay_land`). Where the card has run several flights by
//! then, a thread of the title that waits for the first of their signals
//! waits for the read-backs, compares and merges of the others too. With the
//! switch those stay first in the line and land next, with no wait between.
//! Flights with no signal between them still land as one, so the merge over
//! several flights is kept where nobody waits.
//!
//! After LarpCity (da4210b8d2, GPL-3.0-or-later), whose idea is from
//! VIctory-RTX3050-4gb (ImTaneax) by way of Vodka Continued.

use super::Late;

fn on() -> bool {
    crate::asked!("VICTORY_LAND_EACH")
}

/// How many of the first `n` things of the line, all of which can land, one
/// landing takes.
pub(super) fn take(line: &[Late], n: usize) -> usize {
    if on() { at_signal(&line[..n], |l| matches!(l, Late::Signal(..)), |l| matches!(l, Late::Run(..))) } else { n }
}

/// Up to the first signal, and on to the next flight behind it.
fn at_signal<T>(line: &[T], signal: impl Fn(&T) -> bool, flight: impl Fn(&T) -> bool) -> usize {
    let Some(first) = line.iter().position(signal) else {
        return line.len();
    };
    line[first..].iter().position(flight).map_or(line.len(), |behind| first + behind)
}

#[cfg(test)]
mod tests {
    use super::at_signal;

    /// What a line lands in one landing after the other: `F` a flight, `W` a
    /// write, `S` a signal, all of them landable.
    fn landings(things: &str) -> Vec<String> {
        let mut line: Vec<char> = things.chars().collect();
        let mut out = Vec::new();
        while !line.is_empty() {
            let n = at_signal(&line, |&c| c == 'S', |&c| c == 'F');
            assert!(n > 0, "a landing of nothing: {things}");
            out.push(line.drain(..n).collect());
        }
        out
    }

    #[test]
    fn a_landing_ends_at_the_first_signal_with_flights_behind_it() {
        assert_eq!(landings("FSFS"), ["FS", "FS"]);
        assert_eq!(landings("FFWFS"), ["FFWFS"]);
        assert_eq!(landings("FFF"), ["FFF"]);
        assert_eq!(landings("FWSWSSFFWSF"), ["FWSWSS", "FFWS", "F"]);
        assert_eq!(landings("SF"), ["S", "F"]);
        assert_eq!(landings("SSWF"), ["SSW", "F"]);
        assert_eq!(at_signal::<char>(&[], |_| true, |_| true), 0);
    }
}
