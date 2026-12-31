//! Title memory of textures the card has, let out of the PC's memory before
//! room is short.
//!
//! The console has one memory: a texture is there once, and the card reads
//! it where the title put it. Here the card has its own, and what the title
//! put down stays behind in the PC's memory, read by nobody, until Windows
//! needs the room. It then takes pages in the order it has seen them used,
//! some that are needed again at once among them, and whoever asked for
//! memory waits while they are written to the page file: at the way to the
//! store free memory went from 1.6 GB to 351 MB in a minute, and one frame
//! took 1,044 ms, 855 of them copying 84 MB (run way1-k, 2026-12-29).
//!
//! A block whose bytes were read for the card and not again for some seconds
//! is taken out of the process's working set. Nothing is lost and nothing
//! moves: the page stays in memory as long as nobody needs the room, is
//! written to the page file in the background, and comes back when touched.
//!
//! So are the windows of title memory outside buffers (`crate::shadow`),
//! what the title's meshes are read from: the card reads a copy, and the
//! title's page is read again only where the title wrote it.
//!
//! `VICTORY_COOL_TEXTURES=<seconds>`, `VICTORY_COOL_WINDOWS=<seconds>`: how
//! long a block must have been left alone; unset or 0: nothing is done.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

/// What is let go at once: the console's page, and a texture's tile.
const BLOCK: usize = 64 << 10;
/// The most let go in one look, and how often there is one: 256 MB a second.
const AT_ONCE: usize = 64 << 20;
const EVERY_MS: u64 = 250;
/// When a block let go is looked at again, and how long one that had come
/// back by then is left alone.
const LOOK_AGAIN_MS: u64 = 20_000;
const LEFT_ALONE_MS: u64 = 300_000;
/// Free memory from which on nothing is let go.
const ENOUGH: u64 = 6 << 30;

/// What is let go: textures' memory, windows'.
const KINDS: usize = 2;
const TEXTURES: usize = 0;
const WINDOWS: usize = 1;

/// How long a block of each kind must not have been read, in ms; `None`:
/// that kind is off.
fn after() -> [Option<u64>; KINDS] {
    static AFTER: OnceLock<[Option<u64>; KINDS]> = OnceLock::new();
    *AFTER.get_or_init(|| {
        ["VICTORY_COOL_TEXTURES", "VICTORY_COOL_WINDOWS"]
            .map(|name| std::env::var(name).ok()?.trim().parse::<u64>().ok().filter(|&s| s > 0).map(|s| s * 1000))
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Read for the card at this time and there since.
    Read(u64),
    /// Let go at this time.
    Gone(u64),
    /// Came back soon after it was let go; left alone until this time.
    Needed(u64),
}

/// The blocks read for the card, by number (address / [`BLOCK`]).
#[derive(Default)]
struct Blocks(BTreeMap<usize, State>);

impl Blocks {
    /// `[at, at + len)` was read at `now`: its whole blocks (what shares a
    /// block with something else is left alone).
    fn read(&mut self, at: usize, len: usize, now: u64) {
        for block in at.div_ceil(BLOCK)..(at + len) / BLOCK {
            let state = self.0.entry(block).or_insert(State::Read(now));
            if !matches!(state, State::Needed(until) if *until > now) {
                *state = State::Read(now);
            }
        }
    }

    /// The runs (first block, blocks) to let go at `now`, up to `most`
    /// blocks: not read for `after`. They are gone from then on.
    fn cold(&mut self, now: u64, after: u64, most: usize) -> Vec<(usize, usize)> {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut left = most;
        for (&block, state) in &mut self.0 {
            if left == 0 {
                break;
            }
            if !matches!(*state, State::Read(at) if at + after <= now) {
                continue;
            }
            *state = State::Gone(now);
            left -= 1;
            match runs.last_mut() {
                Some((first, n)) if *first + *n == block => *n += 1,
                _ => runs.push((block, 1)),
            }
        }
        runs
    }

    /// The blocks let go long enough before `now` to be looked at again.
    fn due(&self, now: u64) -> Vec<usize> {
        self.0.iter().filter(|(_, s)| matches!(s, State::Gone(at) if at + LOOK_AGAIN_MS <= now)).map(|(&b, _)| b).collect()
    }

    /// `block` was looked at again: `back`, if it is in memory again.
    fn looked(&mut self, block: usize, back: bool, now: u64) {
        if back {
            self.0.insert(block, State::Needed(now + LEFT_ALONE_MS));
        } else {
            self.0.remove(&block);
        }
    }
}

static BLOCKS: [Mutex<Blocks>; KINDS] = [const { Mutex::new(Blocks(BTreeMap::new())) }; KINDS];

fn blocks(kind: usize) -> std::sync::MutexGuard<'static, Blocks> {
    BLOCKS[kind].lock().unwrap_or_else(|e| e.into_inner())
}

/// By kind, since the start, in bytes: in the working set when let go,
/// looked at again, of those there again.
static LET_GO: [[AtomicU64; 3]; KINDS] = [const { [const { AtomicU64::new(0) }; 3] }; KINDS];

/// `[at, at + len)` of title memory was read to fill a texture of the card's.
pub(crate) fn read(at: usize, len: usize) {
    start();
    if after()[TEXTURES].is_none() || len < BLOCK {
        return;
    }
    let now = crate::host::now_ms();
    blocks(TEXTURES).read(at, len, now);
}

/// The thread, once, if anything is asked for.
fn start() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if after().iter().all(Option::is_none) || STARTED.load(Relaxed) || STARTED.swap(true, Relaxed) {
        return;
    }
    if let Err(e) = std::thread::Builder::new().name("victory-cool".into()).spawn(run) {
        tracing::warn!("no thread lets title memory the card has a copy of go: {e}");
    }
}

/// When the copies last took each block of the windows (a time of
/// `crate::watch`'s): one taken again since the last look was read.
#[derive(Default)]
struct Taken(HashMap<usize, u64>);

impl Taken {
    /// `now`'s look at all the windows' blocks: those taken since the last
    /// look, or not there then. Forgets the ones of windows that are gone.
    fn look(&mut self, taken: &[(usize, u64)]) -> Vec<usize> {
        let before = std::mem::take(&mut self.0);
        self.0.reserve(taken.len());
        let mut new = Vec::new();
        for &(block, at) in taken {
            // (A block in two windows: the later of the two.)
            let known = self.0.entry(block).or_insert(0);
            *known = at.max(*known);
        }
        for (&block, at) in &self.0 {
            if before.get(&block).is_none_or(|was| was < at) {
                new.push(block);
            }
        }
        new
    }
}

fn run() {
    let mut said = 0;
    let mut taken = Taken::default();
    let mut looked_at_windows = 0;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(EVERY_MS));
        let now = crate::host::now_ms();
        if after()[WINDOWS].is_some() && now >= looked_at_windows + 2000 {
            looked_at_windows = now;
            let new = taken.look(&crate::shadow::blocks_taken(BLOCK));
            let mut blocks = blocks(WINDOWS);
            for block in new {
                blocks.read(block * BLOCK, BLOCK, now);
            }
        }
        let short = crate::host::available_physical_ram().is_some_and(|free| free < ENOUGH);
        for (kind, after) in after().into_iter().enumerate() {
            if let Some(after) = after {
                pass(kind, now, after, short);
            }
        }
        if now >= said + 10_000 {
            said = now;
            let told = |kind: usize| {
                let mb = |k: usize| LET_GO[kind][k].load(Relaxed) >> 20;
                let known = (blocks(kind).0.len() * BLOCK) >> 20;
                format!("{} MB; of {} MB looked at again {} MB were back; {known} MB known now", mb(0), mb(1), mb(2))
            };
            tracing::info!(
                "title memory the card has a copy of let out of the PC's memory, since the start: textures' (VICTORY_COOL_TEXTURES) {}; windows' (VICTORY_COOL_WINDOWS) {}",
                told(TEXTURES),
                told(WINDOWS)
            );
        }
    }
}

/// Lets go what of `kind` was not read for `after`, if memory is `short`,
/// and looks again at what went a while ago.
fn pass(kind: usize, now: u64, after: u64, short: bool) {
    if short {
        let cold = blocks(kind).cold(now, after, AT_ONCE / BLOCK);
        for (first, n) in cold {
            LET_GO[kind][0].fetch_add(present(first * BLOCK, n * BLOCK), Relaxed);
            let_go(first * BLOCK, n * BLOCK);
        }
    }
    let due = blocks(kind).due(now);
    let mut looked = Vec::with_capacity(due.len());
    for block in due {
        let there = present(block * BLOCK, BLOCK);
        LET_GO[kind][1].fetch_add(BLOCK as u64, Relaxed);
        LET_GO[kind][2].fetch_add(there, Relaxed);
        looked.push((block, there > BLOCK as u64 / 4));
    }
    let mut blocks = blocks(kind);
    for (block, back) in looked {
        // (Read again meanwhile: it is not gone any more.)
        if matches!(blocks.0.get(&block), Some(State::Gone(_))) {
            blocks.looked(block, back, now);
        }
    }
}

/// The bytes of `[at, at + len)`, whole pages, in the process's working set.
fn present(at: usize, len: usize) -> u64 {
    use windows_sys::Win32::System::ProcessStatus::K32QueryWorkingSetEx;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    const PAGE: usize = 4096;
    let mut asked: Vec<[usize; 2]> = (at..at + len).step_by(PAGE).map(|at| [at, 0]).collect();
    // SAFETY: our own process; that many entries of two words each, as the
    // call fills them in.
    let ok = unsafe { K32QueryWorkingSetEx(GetCurrentProcess(), asked.as_mut_ptr().cast(), (asked.len() * 16) as u32) } != 0;
    // Bit 0 of the answer: the page is in the process's memory.
    if ok { asked.iter().filter(|a| a[1] & 1 != 0).count() as u64 * PAGE as u64 } else { 0 }
}

/// Takes `[at, at + len)` out of the process's working set.
fn let_go(at: usize, len: usize) {
    // SAFETY: unlocking pages nobody locked changes nothing but the working
    // set they leave (the call then says they were not locked); memory that
    // is gone by now is refused.
    unsafe { windows_sys::Win32::System::Memory::VirtualUnlock(at as *const _, len) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_go_when_left_alone_and_the_needed_stay() {
        let mut blocks = Blocks::default();
        // Three whole blocks of five touched, and two more later.
        blocks.read(BLOCK * 10 + 1, BLOCK * 4, 1000);
        blocks.read(BLOCK * 13, BLOCK * 2, 3000);
        assert_eq!(blocks.0.keys().copied().collect::<Vec<_>>(), [11, 12, 13, 14]);
        assert_eq!(blocks.cold(5999, 5000, 100), []);
        assert_eq!(blocks.cold(6000, 5000, 100), [(11, 2)]);
        // Once; then the later ones, no more than asked for.
        assert_eq!(blocks.cold(8000, 5000, 1), [(13, 1)]);
        assert_eq!(blocks.cold(8000, 5000, 100), [(14, 1)]);
        assert_eq!(blocks.cold(9000, 5000, 100), []);
        // Looked at again: one is back and stays for a while, one is not.
        assert_eq!(blocks.due(6000 + LOOK_AGAIN_MS), [11, 12]);
        blocks.looked(11, true, 30_000);
        blocks.looked(12, false, 30_000);
        blocks.read(BLOCK * 11, BLOCK * 2, 31_000);
        assert_eq!(blocks.cold(60_000, 5000, 100), [(12, 1)]);
        blocks.read(BLOCK * 11, BLOCK, 30_000 + LEFT_ALONE_MS);
        assert_eq!(blocks.cold(40_000 + LEFT_ALONE_MS, 5000, 100), [(11, 1)]);
    }

    #[test]
    fn a_windows_block_is_read_when_it_was_taken_again() {
        let mut taken = Taken::default();
        let sorted = |mut v: Vec<usize>| {
            v.sort_unstable();
            v
        };
        assert_eq!(sorted(taken.look(&[(1, 5), (2, 5), (3, 5), (3, 7)])), [1, 2, 3]);
        assert_eq!(sorted(taken.look(&[(1, 5), (2, 6), (3, 7), (3, 5)])), [2]);
        // A window that went and came back: its blocks are new.
        assert_eq!(sorted(taken.look(&[(2, 6)])), []);
        assert_eq!(sorted(taken.look(&[(1, 5), (2, 6)])), [1]);
    }

    /// Pages let go leave the working set and keep their bytes: private
    /// memory, a view of a section, and one the guards made read-only.
    #[test]
    fn pages_let_go_keep_their_bytes() {
        use windows_sys::Win32::System::Memory as mem;
        const LEN: usize = BLOCK * 4;
        // SAFETY: memory and a section of our own, filled whole before it is read.
        unsafe {
            let private = mem::VirtualAlloc(std::ptr::null(), LEN, mem::MEM_COMMIT | mem::MEM_RESERVE, mem::PAGE_READWRITE);
            let section = mem::CreateFileMappingW(
                windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE,
                std::ptr::null(),
                mem::PAGE_READWRITE,
                0,
                LEN as u32,
                std::ptr::null(),
            );
            let view = mem::MapViewOfFile(section, mem::FILE_MAP_WRITE, 0, 0, LEN).Value;
            for (at, guard) in [(private, false), (view, false), (view, true)] {
                assert!(!at.is_null());
                let bytes = std::slice::from_raw_parts_mut(at.cast::<u32>(), LEN / 4);
                if !guard {
                    for (k, word) in bytes.iter_mut().enumerate() {
                        *word = k as u32 ^ 0x5a5a_0000;
                    }
                }
                let mut was = 0;
                if guard {
                    assert_ne!(mem::VirtualProtect(at, LEN, mem::PAGE_READONLY, &mut was), 0);
                    assert!(bytes.iter().enumerate().all(|(k, &word)| word == k as u32 ^ 0x5a5a_0000));
                }
                assert_eq!(present(at as usize, LEN), LEN as u64);
                let_go(at as usize, LEN);
                assert_eq!(present(at as usize, LEN), 0, "out of the working set");
                assert!(bytes.iter().enumerate().all(|(k, &word)| word == k as u32 ^ 0x5a5a_0000));
                assert_eq!(present(at as usize, LEN), LEN as u64, "there again once read");
            }
            // Memory that is not there is refused, not a fault.
            mem::VirtualFree(private, 0, mem::MEM_RELEASE);
            let_go(private as usize, LEN);
            assert_eq!(present(private as usize, LEN), 0);
            mem::UnmapViewOfFile(mem::MEMORY_MAPPED_VIEW_ADDRESS { Value: view });
            windows_sys::Win32::Foundation::CloseHandle(section);
        }
    }
}
