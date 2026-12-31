//! Reads that lie one behind the other in a file, done with one read of the
//! drive. `VICTORY_DSTORAGE_JOIN=1`, off by default.
//!
//! The title asks for most of what it streams in pieces of 64 KiB unpacked or
//! less, one behind the other with up to 511 bytes between them. A drive that
//! is behind answers so many reads a second, and hardly fewer if each brings
//! more: on the machine this was written on 290 MB a second in the title's own
//! pieces, 400 with neighbours together (twelve threads, nothing else going
//! on, `cost.rs`). So when more reads wait than there are workers, a worker
//! takes with its own those that lie behind it in the same queue and file,
//! reads them all at once and unpacks each into its place.
//!
//! - Nothing waits for a neighbour to come: only what is queued already goes
//!   along, and as many reads as there are workers stay for the others.
//! - Each request stays one, charged to its queue and to the staging buffer,
//!   with a result of its own that is there before the next one is unpacked.
//! - A request the read did not bring whole, or whose bytes do not unpack, is
//!   run alone, as if it had never been with the others.
//!
//! After LarpCity (gamingwithhomie, 6808b818dc) and, before it, Darner's
//! `reads.rs` (trustno1-coder, e4e587eb50), both GPL-3.0-or-later.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{HRESULT, INVALID_DATA, Job, Lanes, PAGE_DESTINATION, Request, ZLIB, execute, read_into, staging_bytes, turns};

/// The most requests one read serves, and the bytes it has at most: one
/// thread unpacks them all, and the last one waits for those before it.
const MOST: usize = 16;
const TOGETHER: u64 = 256 << 10;
/// Up to so much that nobody asked for is read between two of them.
const GAP: u64 = 4 << 10;

/// `VICTORY_DSTORAGE_JOIN=1`.
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| turns::is("VICTORY_DSTORAGE_JOIN", "1"))
}

/// Where a request's bytes are, if one read may have them and others beside
/// them.
#[derive(Clone, Copy)]
struct Piece {
    file: *const c_void,
    at: u64,
    end: u64,
}

impl Piece {
    /// None for a source in memory, for BCPack (large by itself), and for a
    /// request that fails before it is read.
    fn of(request: &Request) -> Option<Piece> {
        let plain = request.options & ZLIB == 0;
        if request.options & !(ZLIB | PAGE_DESTINATION) != 0
            || request.source.is_null()
            || request.destination.is_null()
            || request.source_size == 0
            || plain && request.source_size > request.destination_size
        {
            return None;
        }
        let end = request.offset.checked_add(u64::from(request.source_size))?;
        Some(Piece { file: request.source, at: request.offset, end })
    }

    /// Whether `next` lies behind this one, and one read from `from` can have
    /// both.
    fn goes_on_with(&self, next: &Piece, from: u64) -> bool {
        self.file == next.file
            && next.at.checked_sub(self.end).is_some_and(|gap| gap <= GAP)
            && next.end - from <= TOGETHER
    }
}

impl Lanes {
    /// Starts the reads that go along with `first`, for the same worker.
    pub(super) fn take_behind(&mut self, first: &Job, workers: usize) -> Vec<Job> {
        let mut behind = Vec::new();
        let Some(mut last) = Piece::of(&first.request) else { return behind };
        let from = last.at;
        let mut spare = None;
        while behind.len() + 1 < MOST {
            let next = self.lanes.get(&first.lane).and_then(|lane| lane.reads.front());
            let Some((piece, staging)) =
                next.and_then(|(_, read)| Some((Piece::of(&read.request)?, staging_bytes(&read.request))))
            else {
                break;
            };
            if !last.goes_on_with(&piece, from)
                || *spare.get_or_insert_with(|| self.spare(first.lane, workers)) <= behind.len()
                || self.staged + staging > self.staging
            {
                break;
            }
            let Some(job) = self.begin(first.lane) else { break };
            behind.push(job);
            last = piece;
        }
        behind
    }

    /// How many waiting reads the other workers can do without. None while a
    /// queue of a higher class waits, or a read for its room in the staging
    /// buffer: a queue then takes one turn at a time.
    fn spare(&self, lane: u64, workers: usize) -> usize {
        let Some(class) = self.lanes.get(&lane).map(|lane| lane.class) else { return 0 };
        let mut busy = self.lanes.values().filter(|lane| !lane.reads.is_empty());
        if self.starved || busy.clone().any(|lane| lane.class > class) {
            return 0;
        }
        busy.by_ref().map(|lane| lane.reads.len()).sum::<usize>().saturating_sub(workers)
    }
}

/// What one read brought for several requests.
pub(super) struct Together {
    from: u64,
    bytes: Vec<u8>,
}

/// Reads for `first` and those `behind` it. None without any, or if the read
/// fails: each is run alone then.
pub(super) fn read(first: &Job, behind: &[Job]) -> Option<Together> {
    let last = &behind.last()?.request;
    let from = first.request.offset;
    // (At most `TOGETHER`: `Piece::goes_on_with`.)
    let size = (last.offset - from) as u32 + last.source_size;
    let mut bytes = vec![0; size as usize];
    read_into(&Request { options: 0, source_size: size, ..first.request }, &mut bytes).ok()?;
    said(behind.len() as u64);
    Some(Together { from, bytes })
}

/// Runs one request, with its part of what was read for several.
pub(super) fn run_request(request: &Request, together: Option<&Together>) -> Result<(), HRESULT> {
    match together.and_then(|t| t.of(request)) {
        // (Bytes that do not unpack are read again for it alone.)
        Some(bytes) => match execute(request, Some(bytes)) {
            Err(INVALID_DATA) => execute(request, None),
            result => result,
        },
        None => execute(request, None),
    }
}

impl Together {
    /// The bytes of one of the requests.
    fn of(&self, request: &Request) -> Option<&[u8]> {
        let at = request.offset.checked_sub(self.from)? as usize;
        self.bytes.get(at..at + request.source_size as usize)
    }
}

/// Says now and then how many reads have gone along with another.
fn said(more: u64) {
    const EACH: u64 = 20_000;
    static ALONG: AtomicU64 = AtomicU64::new(0);
    let before = ALONG.fetch_add(more, Ordering::Relaxed);
    if before / EACH != (before + more) / EACH {
        tracing::info!(along = before + more, "dstorage: reads that went along with their neighbour's");
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{compress_zlib, file_with, lanes, pattern, request};
    use super::super::{Command, END_OF_FILE, Lane, Note, Read, STAGING};
    use super::*;

    /// A queue with these reads (file, offset, size, options), submitted.
    fn queue(lanes: &mut Lanes, id: u64, priority: i8, reads: &[(usize, u64, usize, u64)]) {
        let mut lane = Lane::new(priority, 4096);
        let to = std::ptr::dangling_mut::<c_void>();
        for &(file, offset, size, options) in reads {
            let request = request(options, to, 1 << 20, file as *const c_void, offset, size);
            lane.unsubmitted.push(Command::Read(Read { request, note: Note::default() }));
        }
        lanes.lanes.insert(id, lane);
        lanes.submit(id, false);
    }

    /// How many go along with the first read.
    fn along(reads: &[(usize, u64, usize, u64)], workers: usize) -> usize {
        let mut l = lanes(STAGING);
        queue(&mut l, 0, 0, reads);
        let first = l.start().unwrap();
        let behind = l.take_behind(&first, workers);
        assert!(behind.iter().map(|job| job.seq).is_sorted());
        let staged: u64 = behind.iter().chain([&first]).map(|job| job.staging).sum();
        assert_eq!(l.staged, staged, "each has its room");
        let n = behind.len();
        for job in behind.iter().chain([&first]) {
            l.finish(job, Ok(()));
        }
        assert_eq!((l.staged, l.lanes[&0].running.len(), l.lanes[&0].reads.len()), (0, 0, reads.len() - 1 - n));
        n
    }

    #[test]
    fn only_what_waits_directly_behind_goes_along() {
        let four = [(8, 0, 1000, ZLIB), (8, 1024, 1000, ZLIB), (8, 2048, 1000, 0), (8, 3072, 1000, ZLIB)];
        assert_eq!(along(&four, 0), 3);
        // As many as there are workers stay for the others.
        assert_eq!(along(&four, 1), 2);
        assert_eq!(along(&four, 3), 0);
        let with = |second| along(&[four[0], second, four[2], four[3]], 0);
        assert_eq!(with((16, 1024, 1000, ZLIB)), 0, "another file");
        assert_eq!(with((8, 900, 1000, ZLIB)), 0, "not behind it");
        assert_eq!(with((8, 1000 + GAP + 1, 1000, ZLIB)), 0, "too far");
        assert_eq!(with((8, 1024, 1000, 7 << 1)), 0, "BCPack");
        assert_eq!(with((8, 1024, TOGETHER as usize, ZLIB)), 0, "too much");
        let many: Vec<_> = (0..40).map(|n| (8, n * 1024, 1000, ZLIB)).collect();
        assert_eq!(along(&many, 0), MOST - 1);
    }

    #[test]
    fn nothing_goes_along_while_a_higher_class_waits() {
        let reads: Vec<_> = (0..8).map(|n| (8, n * 1024, 1000, ZLIB)).collect();
        for (priority, expected) in [(-1, 7), (0, 7), (1, 0)] {
            let mut l = lanes(STAGING);
            queue(&mut l, 0, 0, &reads);
            let first = l.start().unwrap();
            queue(&mut l, 1, priority, &[(8, 0, 10, 0)]);
            assert_eq!(l.take_behind(&first, 0).len(), expected, "priority {priority}");
        }
    }

    #[test]
    fn each_request_gets_its_own_bytes_and_its_own_failure() {
        let plain = pattern(50_000);
        let packed = compress_zlib(&plain);
        let mut contents = packed.clone();
        contents.resize(packed.len().next_multiple_of(512), 0xee);
        let second = contents.len();
        contents.extend(pattern(700));
        let bad = contents.len();
        contents.extend([0x55; 300]);
        let (_dir, file) = file_with(&contents);
        let mut out = [vec![0u8; 50_000], vec![0; 700], vec![0; 300], vec![0; 300]];
        // The last one ends behind the end of the file.
        let end = contents.len() - 100;
        let list = [(ZLIB, 0, packed.len()), (0, second, 700), (ZLIB, bad, 300), (0, end, 300)];
        let jobs: Vec<Job> = out
            .iter_mut()
            .zip(list)
            .map(|(out, (options, at, n))| {
                let request = request(options, out.as_mut_ptr().cast(), out.len(), file, at as u64, n);
                Job { lane: 0, class: 0, seq: 0, request, note: Note::default(), staging: 0 }
            })
            .collect();
        let run = |jobs: &[Job]| -> (bool, Vec<Result<(), HRESULT>>) {
            let together = read(&jobs[0], &jobs[1..]);
            let results = jobs.iter().map(|job| run_request(&job.request, together.as_ref()));
            (together.is_some(), results.collect())
        };
        assert_eq!(run(&jobs[..3]), (true, vec![Ok(()), Ok(()), Err(INVALID_DATA)]));
        assert_eq!((&out[0], &out[1]), (&plain, &pattern(700)));
        out[1].fill(0);
        let bad_end = vec![Ok(()), Ok(()), Err(INVALID_DATA), Err(END_OF_FILE)];
        assert_eq!(run(&jobs), (false, bad_end), "the read fails: each alone");
        assert_eq!((&out[0], &out[1]), (&plain, &pattern(700)));
        assert!(read(&jobs[0], &[]).is_none(), "alone");
    }
}
