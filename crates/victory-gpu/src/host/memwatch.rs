//! `VICTORY_MEMWATCH=<seconds>` (diagnostics builds; off by default): one CSV
//! line every so many seconds of the process's memory, the card's, and what
//! each class of the layer holds, for telling over a long run what grows and
//! what pressure gives back (GTAVILOW phase 2: a leak is a column that keeps
//! rising after the warm-up). `VICTORY_MEMWATCH_FILE=<path>` says where the
//! file goes (by default `victory-memwatch-<pid>.csv` in the temp folder);
//! each line is flushed as it is written, so a run that ends in a crash
//! keeps everything up to its last second.
//!
//! The classes are those of the memory bench's census
//! (`host::membench`), read the same way, one column each, in MiB or counts.

use std::io::Write as _;
use std::sync::Mutex;
use std::sync::atomic::Ordering::Relaxed;

const MB: u64 = 1 << 20;

/// The columns, in the order [`sample`] gives the values.
pub(crate) const COLUMNS: [&str; 38] = [
    "unix_ms",
    "seconds",
    "frame",
    "private_mb",
    "working_mb",
    "heaps_allocated_mb",
    "heaps_committed_mb",
    "private_combined_mb",
    "private_regions",
    "ram_free_mb",
    "commit_free_mb",
    "card_own_used_mb",
    "card_own_budget_mb",
    "card_shared_used_mb",
    "card_shared_budget_mb",
    "ram_band",
    "lists_alive",
    "lists_idle",
    "lists_idle_scratch_mb",
    "scratch_chunks",
    "scratch_mb",
    "scratch_spare_mb",
    "list_uploads_mb",
    "host_copies",
    "host_copies_mb",
    "windows",
    "windows_mb",
    "snapshots_mb",
    "staging_mb",
    "texture_blocks_mb",
    "staging_blocks_mb",
    "host_textures",
    "retired",
    "made_upload_mb",
    "made_shared_mb",
    "made_card_mb",
    "preludes_alive",
    "preludes_kept",
];

struct Out {
    file: std::io::BufWriter<std::fs::File>,
    every_ms: u64,
    last_ms: u64,
    started_ms: u64,
}

/// `None` once it was found off or the file could not be made.
static OUT: Mutex<Option<Option<Out>>> = Mutex::new(None);

/// The interval `VICTORY_MEMWATCH` asks for, in milliseconds (0 or unset: off).
pub(crate) fn every_ms(value: Option<&str>) -> Option<u64> {
    let seconds: u64 = value?.trim().parse().ok()?;
    (seconds > 0).then(|| seconds.saturating_mul(1000))
}

/// Every heap of the process (ours through the system allocator, the
/// runtime's and the driver's that use heaps): the bytes allocated in them
/// and the bytes they keep committed. Committed far above allocated is memory
/// the heaps keep after it was freed; private bytes far above committed is
/// memory taken outside heaps (`VirtualAlloc`, as the D3D12 runtime and the
/// driver do).
fn heaps() -> (u64, u64) {
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::Memory::{GetProcessHeaps, HEAP_SUMMARY, HeapSummary};
    let mut handles: Vec<HANDLE> = vec![std::ptr::null_mut(); 256];
    // SAFETY: a buffer of that many handles.
    let n = unsafe { GetProcessHeaps(handles.len() as u32, handles.as_mut_ptr()) } as usize;
    let (mut allocated, mut committed) = (0u64, 0u64);
    for &heap in &handles[..n.min(handles.len())] {
        let mut s = HEAP_SUMMARY {
            cb: size_of::<HEAP_SUMMARY>() as u32,
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: a live heap of this process and a sized structure.
        if unsafe { HeapSummary(heap, 0, &mut s) } != 0 {
            allocated += s.cbAllocated as u64;
            committed += s.cbCommitted as u64;
        }
    }
    (allocated, committed)
}

/// The process's committed private memory that is write-combined or not
/// cached (how the D3D12 runtime maps upload heaps and the driver its
/// CPU-visible card memory), and how many committed private regions there
/// are, from a walk of the address space (a few thousand regions: done only
/// with the watch on).
fn private_kinds() -> (u64, u64) {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_NOCACHE, PAGE_WRITECOMBINE,
        VirtualQuery,
    };
    let (mut combined, mut regions) = (0u64, 0u64);
    let mut at = 0usize;
    // (The user half of the address space ends below 2^47.)
    while at < (1usize << 47) {
        let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a query of our own address space into a sized structure.
        let got = unsafe {
            VirtualQuery(
                at as *const _,
                &mut m,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };
        if got == 0 || m.RegionSize == 0 {
            break;
        }
        if m.State == MEM_COMMIT && m.Type == MEM_PRIVATE {
            regions += 1;
            if m.Protect & (PAGE_WRITECOMBINE | PAGE_NOCACHE) != 0 {
                combined += m.RegionSize as u64;
            }
        }
        at = (m.BaseAddress as usize).saturating_add(m.RegionSize);
    }
    (combined, regions)
}

/// The band as a number for a column: 0 calm, 1 watch, 2 high.
fn band_number(band: super::RamBand) -> u64 {
    match band {
        super::RamBand::Calm => 0,
        super::RamBand::Watch => 1,
        super::RamBand::High => 2,
    }
}

/// One line's values, in the order of [`COLUMNS`].
fn sample(now_unix_ms: u64, seconds: u64) -> [u64; 38] {
    static TAKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static LAST: std::sync::Mutex<[u64; 4]> = std::sync::Mutex::new([0; 4]);
    let began = std::time::Instant::now();
    let (working, private, free, commit_free, _, _) = super::ram_sample().unwrap_or_default();
    let deep = TAKEN.fetch_add(1, Relaxed).is_multiple_of(deep_every());
    let [heap_allocated, heap_committed, combined, regions] = if deep {
        let (heap_allocated, heap_committed) = heaps();
        let heaps_done = std::time::Instant::now();
        let (combined, regions) = private_kinds();
        PARTS_US[0].fetch_add((heaps_done - began).as_micros() as u64, Relaxed);
        PARTS_US[1].fetch_add(heaps_done.elapsed().as_micros() as u64, Relaxed);
        let now = [heap_allocated, heap_committed, combined, regions];
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = now;
        now
    } else {
        *LAST.lock().unwrap_or_else(|e| e.into_inner())
    };
    let rest = std::time::Instant::now();
    let values = sample_rest(now_unix_ms, seconds, [working, private, free, commit_free], [
        heap_allocated,
        heap_committed,
        combined,
        regions,
    ]);
    PARTS_US[2].fetch_add(rest.elapsed().as_micros() as u64, Relaxed);
    values
}

/// Every how many samples the two walks ([`heaps`], [`private_kinds`]) are
/// done; the lines between repeat their last values. Both stop the title:
/// `HeapSummary` holds each heap's lock while it walks it (the process heap
/// every allocation of ours goes through among them), and the walk of the
/// address space takes some 1.5 µs a region with the title's tens of
/// thousands of views: 1.5 s a sample in the world in run `sweep-aside-k`
/// (2026-12-01), longer than the interval. `VICTORY_MEMWATCH_DEEP=<n>`
/// (unset: 10; 1: every sample, as before).
fn deep_every() -> u64 {
    static N: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *N.get_or_init(|| deep_line(std::env::var("VICTORY_MEMWATCH_DEEP").ok().as_deref()))
}

fn deep_line(value: Option<&str>) -> u64 {
    value.and_then(|v| v.trim().parse().ok()).filter(|&n| n >= 1).unwrap_or(10)
}

/// Microseconds of the samples' parts since the last [`sample_parts`]: the
/// heaps, the walk of the address space, the rest.
static PARTS_US: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// The samples' parts since the last call, in microseconds: the heaps, the
/// walk of the address space, the rest; and every how many samples the
/// first two are done.
pub(crate) fn sample_parts() -> ([u64; 3], u64) {
    (PARTS_US.each_ref().map(|n| n.swap(0, Relaxed)), deep_every())
}

fn sample_rest(now_unix_ms: u64, seconds: u64, ram: [u64; 4], walks: [u64; 4]) -> [u64; 38] {
    let [working, private, free, commit_free] = ram;
    let [heap_allocated, heap_committed, combined, regions] = walks;
    let [own, shared] = super::host()
        .and_then(|h| h.video_memory_groups())
        .unwrap_or_default();
    let band = *super::TRIM_BAND.lock().unwrap_or_else(|e| e.into_inner());
    let alive = super::ALIVE.each_ref().map(|a| a.load(Relaxed));
    let made = super::MADE.each_ref().map(|m| m.load(Relaxed));
    let (idle, idle_bytes) = crate::list::idle();
    let copies = crate::shadow::memory();
    let staged = crate::texture::memory();
    let blocks = crate::pool::memory();
    let retired: usize = super::RETIRED
        .iter()
        .map(|p| p.lock().unwrap_or_else(|e| e.into_inner()).len())
        .sum();
    [
        now_unix_ms,
        seconds,
        crate::frame::current(),
        private / MB,
        working / MB,
        heap_allocated / MB,
        heap_committed / MB,
        combined / MB,
        regions,
        free / MB,
        commit_free / MB,
        own[1] / MB,
        own[0] / MB,
        shared[1] / MB,
        shared[0] / MB,
        band_number(band),
        alive[0],
        idle as u64,
        idle_bytes / MB,
        alive[1],
        alive[2] / MB,
        alive[4] / MB,
        alive[7] / MB,
        copies[0],
        copies[1] / MB,
        copies[2],
        copies[3] / MB,
        copies[5] / MB,
        staged[1] / MB,
        blocks[0],
        blocks[1],
        crate::resource::HOST_TEXTURES[0].load(Relaxed),
        retired as u64,
        made[1] / MB,
        made[3] / MB,
        made[5] / MB,
        super::PRELUDES_ALIVE.load(Relaxed),
        super::preludes_kept() as u64,
    ]
}

/// A CSV line of `values`.
pub(crate) fn line(values: &[u64]) -> String {
    let mut s = values
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    s.push('\n');
    s
}

fn open() -> Option<Out> {
    let every_ms = every_ms(std::env::var("VICTORY_MEMWATCH").ok().as_deref())?;
    let path = std::env::var_os("VICTORY_MEMWATCH_FILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("victory-memwatch-{}.csv", std::process::id()))
        });
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(dir);
    }
    let file = match std::fs::File::create(&path) {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "memory watch: the file could not be made");
            return None;
        }
    };
    let mut file = std::io::BufWriter::new(file);
    let header = COLUMNS.join(",") + "\n";
    if file
        .write_all(header.as_bytes())
        .and_then(|()| file.flush())
        .is_err()
    {
        return None;
    }
    tracing::info!(path = %path.display(), every_s = every_ms / 1000, "memory watch on");
    let now = super::now_ms();
    Some(Out {
        file,
        every_ms,
        last_ms: 0,
        started_ms: now,
    })
}

/// Whether the samples are taken by a thread of their own, every interval,
/// not by the sweep on the submitting thread (`VICTORY_MEMWATCH_ASIDE=0`: in
/// the sweep, as before). A sample walks the whole address space a region at
/// a time ([`private_kinds`]) and every heap of the process ([`heaps`]); the
/// title maps its memory in views by the ten thousand, and with every batch
/// run watched (`-MemWatch 1`) the night runs of 2026-12-01 spent 250-420 ms
/// of the submitting thread in the intervals with a sweep.
pub(crate) fn aside() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_MEMWATCH_ASIDE").is_none_or(|v| v != "0"))
}

/// Since the last [`sample_times`]: samples, their microseconds, the longest.
static SAMPLED: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// Samples taken since the last call, their microseconds and the longest one's.
pub(crate) fn sample_times() -> [u64; 3] {
    SAMPLED.each_ref().map(|n| n.swap(0, Relaxed))
}

/// Called from the once-a-second sweep: a line when the interval is over, or
/// (with [`aside`]) the thread that writes them started at the first call.
pub(crate) fn tick() {
    if !aside() {
        write_due();
        return;
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let Some(every_ms) = write_due() else {
            return;
        };
        let _ = std::thread::Builder::new().name("victory-memwatch".into()).spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(every_ms));
                if write_due().is_none() {
                    return;
                }
            }
        });
    });
}

/// Writes a line if the interval is over; the interval, or `None` with the
/// watch off.
fn write_due() -> Option<u64> {
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    let out = out.get_or_insert_with(open).as_mut()?;
    let now = super::now_ms();
    // (A thread's sleep may end a little early: a tenth of the interval is
    // forgiven.)
    if out.last_ms != 0 && now.saturating_sub(out.last_ms) + out.every_ms / 10 < out.every_ms {
        return Some(out.every_ms);
    }
    out.last_ms = now;
    let unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let took = std::time::Instant::now();
    let values = sample(unix_ms, now.saturating_sub(out.started_ms) / 1000);
    let us = took.elapsed().as_micros() as u64;
    SAMPLED[0].fetch_add(1, Relaxed);
    SAMPLED[1].fetch_add(us, Relaxed);
    SAMPLED[2].fetch_max(us, Relaxed);
    // (A failed write is dropped: the run goes on without its watch.)
    let _ = out
        .file
        .write_all(line(&values).as_bytes())
        .and_then(|()| out.file.flush());
    Some(out.every_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interval_is_whole_seconds_and_zero_is_off() {
        assert_eq!(deep_line(None), 10);
        assert_eq!(deep_line(Some("1")), 1);
        assert_eq!(deep_line(Some(" 30 ")), 30);
        assert_eq!(deep_line(Some("0")), 10);
        assert_eq!(deep_line(Some("x")), 10);
        assert_eq!(every_ms(None), None);
        assert_eq!(every_ms(Some("0")), None);
        assert_eq!(every_ms(Some("x")), None);
        assert_eq!(every_ms(Some("1")), Some(1000));
        assert_eq!(every_ms(Some(" 5 ")), Some(5000));
    }

    #[test]
    fn a_line_has_one_value_per_column() {
        let values = sample(1, 2);
        let text = line(&values);
        assert!(text.ends_with('\n'));
        assert_eq!(text.trim_end().split(',').count(), COLUMNS.len());
        assert!(text.starts_with("1,2,"));
        let unique: std::collections::BTreeSet<_> = COLUMNS.iter().collect();
        assert_eq!(unique.len(), COLUMNS.len(), "a column named twice");
    }
}
