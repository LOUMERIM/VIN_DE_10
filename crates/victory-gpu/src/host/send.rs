//! What goes up to copies in the card's memory goes up as it was when its
//! submission was prepared (`VICTORY_SEND_OWN`, on by default; `0`: as
//! before).
//!
//! The sends were copies out of the copies' CPU sides, which the card makes
//! when it comes to the submission. By then later submissions are prepared
//! (two frames of them with `VICTORY_RELAY`), and their refreshes have
//! written the same CPU sides: the earlier submission's shaders then read a
//! later one's bytes. For what the title's CPU writes that is as on the
//! console (it does not write what the card still reads). But the title's
//! own buffer copies are commands in its lists, and those are done by us
//! when a submission is prepared: "a value to a buffer, a draw that reads
//! it" in one submission and the same with another value in the next is
//! ordinary, and both draws read the second value.
//!
//! So each submission's bytes are taken out of the CPU sides into memory of
//! the submission's own when they are taken from the dirty lists, and the
//! card copies them from there. Runs of a few words, which a refresh that
//! sends only what changed makes many of, go as pairs of offset and value,
//! stored by one dispatch per copy; the others as a copy each.

use super::*;
use crate::shadow::Shadow;

pub(super) fn own() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SEND_OWN").is_none_or(|v| v != "0"))
}

/// Runs up to this many bytes go as pairs.
const SHORT: usize = 256;

/// Whether a run of `len` bytes at offset `at` of a copy goes as pairs.
fn short(at: usize, len: usize) -> bool {
    len <= SHORT && at.is_multiple_of(4) && len.is_multiple_of(4)
}

/// Whether a run of `len` bytes at offset `at` of a copy in the card's memory
/// is no copy command of its own, but pairs of one dispatch.
pub(crate) fn goes_as_words(at: usize, len: usize) -> bool {
    own() && short(at, len)
}

/// Whether the title's bytes that go in under flights' writes
/// (`Shadow::merge_under_writes`) go in by whole words
/// (`VICTORY_UNDER_WORDS=0`: by the bytes that changed, as before).
///
/// By bytes nearly every run (a float's three low bytes) was a copy command
/// of its own, and a submission with more than 4,096 of them stood until the
/// flights had landed: 4 to 14 ms of a steady frame (session play-1125-0203:
/// "more changed runs than a submission sends up"), for some 20 KB. Whole
/// words are pairs of one dispatch, and are not counted.
///
/// A word is taken to be the title's or the shaders', not shared: where the
/// title changed a byte of a word of which a flight's shader writes another
/// byte, that byte is as it was before the flight. The landing rests on the
/// same ([`crate::shadow::exact_back`]).
pub(crate) fn words_under() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| own() && std::env::var_os("VICTORY_UNDER_WORDS").is_none_or(|v| v != "0"))
}

const SCATTER: &str = r#"
#define RS "RootConstants(num32BitConstants=2, b0), SRV(t0), UAV(u0)"
cbuffer Part : register(b0) { uint at; uint count; };
ByteAddressBuffer pairs : register(t0);
RWByteAddressBuffer card : register(u0);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= count) return;
    uint2 p = pairs.Load2(at + id.x * 8u);
    card.Store(p.x, p.y);
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

fn pass(host: &Host) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let code = compile(SCATTER, windows::core::s!("main"), windows::core::s!("cs_5_1")).ok()?;
        // SAFETY: the code lives through the calls; the root signature is
        // inside it.
        unsafe {
            let root: ID3D12RootSignature = host.device.CreateRootSignature(0, &code).ok()?;
            let pso: ID3D12PipelineState = host
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: code.as_ptr().cast(),
                        BytecodeLength: code.len(),
                    },
                    ..Default::default()
                })
                .ok()?;
            name(&pso, || "victory: changed words sent to the card".into());
            Some(Pass { root, pso })
        }
    })
    .as_ref()
}

/// Memory a submission's sends come from, mapped.
pub(super) struct Memory {
    buffer: ID3D12Resource,
    data: usize,
    size: u64,
}

// SAFETY: a D3D12 object (free-threaded) and its mapping, with one owner.
unsafe impl Send for Memory {}

/// What submissions that have run gave back.
static SPARE: Mutex<Vec<Memory>> = Mutex::new(Vec::new());

/// At most this much is kept: 768 MiB, or 256 MiB of the card's memory with
/// [`on_card`]. `VICTORY_SEND_SPARE_MB` sets it instead (`0`: none kept, all
/// is freed when its submission has run).
fn kept() -> u64 {
    static ASKED: OnceLock<Option<u64>> = OnceLock::new();
    let asked = *ASKED.get_or_init(|| {
        std::env::var("VICTORY_SEND_SPARE_MB")
            .ok()
            .and_then(|v| v.trim().parse().ok())
    });
    // (The other phases of a comparison: what the low profile kept before.)
    #[cfg(feature = "diagnostics")]
    if crate::ab::pick("VICTORY_SEND_SPARE_MB") == Some(false) {
        return 64 << 20;
    }
    kept_for(asked, on_card())
}

/// [`kept`] for a limit asked in MiB and [`on_card`].
fn kept_for(asked_mb: Option<u64>, card: bool) -> u64 {
    match asked_mb {
        Some(mb) => mb.saturating_mul(1 << 20),
        None if card => 256 << 20,
        None => 768 << 20,
    }
}

/// Whether the memory lies in the card's memory, written by the CPU through
/// the bus (`VICTORY_SEND_BAR=1`): the copies on the card's drawing queue, which
/// nothing overlaps, then cross no bus. In a captured frame they took 5.4 ms of
/// the card's 30 (342 copies), and take 0.4 this way; but filling it takes the
/// submitting thread 8-9 ms a frame instead of 3 (73-93 MB, run card-3 against
/// card-1), so it is a loss while the card waits for that thread: off by
/// default.
fn on_card() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SEND_BAR").is_some_and(|v| v == "1"))
}

fn memory(host: &Host, size: u64) -> Option<Memory> {
    {
        let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
        let fit = spare.iter().enumerate().filter(|(_, m)| m.size >= size).min_by_key(|(_, m)| m.size).map(|(i, _)| i);
        if let Some(i) = fit {
            return Some(spare.swap_remove(i));
        }
    }
    let size = rounded(size);
    let mapped = if on_card() { host.mapped_card_buffer(size, false) } else { None };
    let (buffer, data) = match mapped {
        Some(made) => made,
        None => host.upload_buffer(size)?,
    };
    name(&buffer, || "bytes a submission sends up".into());
    Some(Memory {
        buffer,
        data: data as usize,
        size,
    })
}

/// The size made for a submission that sends `size` bytes: by doubles up to
/// 64 MiB, so that the next of about this size finds it (what submissions
/// send differs from frame to frame), then in steps of 32 MiB. Doubling past
/// that made buffers of 512 MiB and 1 GiB for sends of a little more than
/// half that when the world loads (5 buffers, 2.3 GB, run of 2026-11-28
/// 16:23), all of it PC memory shared with the card. The smallest is 1 MiB
/// (8 MiB before): a world submission sends ~2 MB (17 MB a frame in ~10), and
/// with 8 MiB each a pool kept spare (`VICTORY_SEND_SPARE_MB`) needed ~250 MB
/// to serve them; made anew each time instead, 77 MB a frame of new pages took
/// the submitting thread ~20 ms a frame (run spare-late-cut-k: 2.5 ms with the
/// spare, 9.99 -> 10.69 fps at the best cut).
fn rounded(size: u64) -> u64 {
    const DOUBLED: u64 = 64 << 20;
    let size = size.max(1 << 20);
    if size <= DOUBLED { size.next_power_of_two() } else { size.next_multiple_of(32 << 20) }
}

/// The submission has run.
pub(super) fn give_back(memory: Memory) {
    let mut spare = SPARE.lock().unwrap_or_else(|e| e.into_inner());
    spare.push(memory);
    spare.sort_by_key(|m| std::cmp::Reverse(m.size));
    while spare.iter().map(|m| m.size).sum::<u64>() > kept() {
        spare.remove(0);
    }
}

/// Since the last frame-rate line: bytes copied, runs copied, words stored,
/// microseconds of taking them out of the CPU sides.
pub(super) static STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// One copy's sends: ranges copied (offset in the copy, in the memory,
/// bytes), and its pairs (where in the memory, how many).
struct Copy {
    runs: Vec<(usize, u64, usize)>,
    pairs: (u64, u32),
}

/// Where a submission's bytes are taken to.
pub(super) struct Own {
    memory: Memory,
    copies: Vec<Copy>,
    /// Bytes of memory used.
    used: u64,
}

/// Runs whose pairs are one piece of work.
const RUNS_AT_A_TIME: usize = 4096;

/// Takes what `dirty` sends up out of the CPU sides.
pub(super) fn take(host: &Host, dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)]) -> Option<Own> {
    let began = std::time::Instant::now();
    pass(host)?;
    // Runs of whole words of the copy: only those are pairs. (A byte beside
    // them in a word may be the card's.) Not of a window whose CPU side is
    // title memory (`Shadow::in_title`): its runs are read through the kernel,
    // where a page may be missing, so each goes as a copy.
    let short_of = |shadow: &Shadow, &(a, b): &(usize, usize)| !shadow.in_title() && short(a, b - a);
    let mut at = 0u64;
    let mut copies = Vec::with_capacity(dirty.len());
    // (One pass over each copy's ranges for both kinds; after
    // Dipuuu111/VIctory-NVIDIA-Lite `113c513f`.)
    let mut all_runs = 0usize;
    for (shadow, ranges) in dirty {
        let short = |r: &(usize, usize)| short_of(shadow, r);
        #[cfg(feature = "diagnostics")]
        if who::on() {
            who::sent(shadow.span(), ranges, short);
        }
        let mut runs = Vec::new();
        let mut words = 0usize;
        for r @ &(a, b) in ranges {
            if short(r) {
                words += (b - a) / 4;
            } else {
                runs.push((a, at, b - a));
                at += ((b - a) as u64).next_multiple_of(16);
            }
        }
        all_runs += runs.len();
        copies.push(Copy { runs, pairs: (at, words as u32) });
        at += (words as u64 * 8).next_multiple_of(16);
    }
    if at == 0 {
        return None;
    }
    let memory = memory(host, at)?;
    let mut moves: Vec<(usize, usize, usize)> = Vec::with_capacity(all_runs);
    // Runs read out of title memory (`Shadow::in_title`), (from, to, bytes).
    let mut title_moves: Vec<(usize, usize, usize)> = Vec::new();
    let mut work: Vec<(usize, &[(usize, usize)], usize)> = Vec::new();
    for ((shadow, ranges), copy) in dirty.iter().zip(&copies) {
        let short = |r: &(usize, usize)| short_of(shadow, r);
        let from = shadow.card_data() as usize;
        let runs = copy.runs.iter().map(|&(a, to, n)| (from + a, memory.data + to as usize, n));
        if shadow.in_title() {
            title_moves.extend(runs);
        } else {
            moves.extend(runs);
        }
        if copy.pairs.1 == 0 {
            continue;
        }
        // (80,000 runs of some words a frame: in pieces of work.)
        let mut to = memory.data + copy.pairs.0 as usize;
        for ranges in ranges.chunks(RUNS_AT_A_TIME) {
            let words: usize = ranges.iter().filter(|r| short(r)).map(|r| (r.1 - r.0) / 4).sum();
            if words > 0 {
                work.push((from, ranges, to));
                to += words * 8;
            }
        }
    }
    let one = |i: usize| {
        let (from, ranges, to) = work[i];
        let mut to = to as *mut [u32; 2];
        for &(a, b) in ranges.iter().filter(|&&(a, b)| short(a, b - a)) {
            for offset in (a..b).step_by(4) {
                // SAFETY: inside the copy's mapping (its CPU side, which
                // the thread that asked, and waits, alone writes in these
                // ranges) and inside the memory, which has room for every
                // pair, a piece of work's behind the last one's.
                unsafe {
                    let word = ((from + offset) as *const u32).read_unaligned();
                    to.write([offset as u32, word]);
                    to = to.add(1);
                }
            }
        }
    };
    crate::land::each_under(work.len(), &one);
    STATS[0].fetch_add(moves.iter().chain(&title_moves).map(|m| m.2 as u64).sum(), Ordering::Relaxed);
    STATS[1].fetch_add((moves.len() + title_moves.len()) as u64, Ordering::Relaxed);
    STATS[2].fetch_add(copies.iter().map(|c| u64::from(c.pairs.1)).sum(), Ordering::Relaxed);
    crate::shadow::copy_all(moves);
    // (A page of title memory that is missing reads as zeros.)
    crate::land::each_under(title_moves.len(), &|i: usize| {
        let (from, to, n) = title_moves[i];
        crate::host::copy_mapped(to as *mut u8, from as *const u8, n, false);
    });
    STATS[3].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    Some(Own { memory, copies, used: at })
}

impl Own {
    /// Records the sends into `list`; the copies that `looked` says are in
    /// `COPY_DEST`, the others in the common state. Those with a "before" are
    /// left readable by compute shaders.
    ///
    /// # Safety
    /// An open list of ours, whose compute state is set anew behind this.
    pub(super) unsafe fn record(
        &self,
        host: &Host,
        list: &ID3D12GraphicsCommandList,
        dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
        looked: impl Fn(&Shadow) -> bool,
        from: Option<(&ID3D12Resource, u64)>,
    ) {
        // (With `crate::host::upq`: a copy of the memory in the card's.)
        let source = from.unwrap_or((&self.memory.buffer, 0));
        // SAFETY: the caller's.
        unsafe { record(host, list, dirty, &self.copies, source, looked) };
    }

    /// The memory, to be kept until the submission has run, and the sends
    /// from it, to be recorded later ([`Sends::record`]).
    pub(super) fn apart(self) -> (Memory, Sends) {
        let source = self.memory.buffer.clone();
        (self.memory, Sends { copies: self.copies, source, used: self.used })
    }

    /// The memory and the bytes of it used.
    pub(super) fn source(&self) -> (&ID3D12Resource, u64) {
        (&self.memory.buffer, self.used)
    }

    /// The memory, to be kept until the submission has run.
    pub(super) fn memory(self) -> Memory {
        self.memory
    }
}

/// A submission's sends without the memory they come from ([`Own::apart`]).
pub(super) struct Sends {
    copies: Vec<Copy>,
    source: ID3D12Resource,
    used: u64,
}

// SAFETY: a D3D12 object (free-threaded).
unsafe impl Send for Sends {}

impl Sends {
    /// [`Own::record`], of copies that nothing looked at.
    ///
    /// # Safety
    /// As there; and the memory is kept.
    pub(super) unsafe fn record(
        &self,
        host: &Host,
        list: &ID3D12GraphicsCommandList,
        dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
        from: Option<(&ID3D12Resource, u64)>,
    ) {
        // SAFETY: the caller's.
        unsafe { record(host, list, dirty, &self.copies, from.unwrap_or((&self.source, 0)), |_| false) };
    }

    /// The memory and the bytes of it used ([`Own::source`]).
    pub(super) fn source(&self) -> (&ID3D12Resource, u64) {
        (&self.source, self.used)
    }
}

/// The sends `copies` (one for each of `dirty`) out of `source`, whose memory
/// begins `begins` bytes into it, into `list`
/// ([`Own::record`]).
///
/// # Safety
/// As there.
unsafe fn record(
    host: &Host,
    list: &ID3D12GraphicsCommandList,
    dirty: &[(std::sync::Arc<Shadow>, Vec<(usize, usize)>)],
    copies: &[Copy],
    (source, begins): (&ID3D12Resource, u64),
    looked: impl Fn(&Shadow) -> bool,
) {
    let read = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
    let write = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
    let dest = D3D12_RESOURCE_STATE_COPY_DEST;
    let (mut first, mut last) = (Vec::new(), Vec::new());
    for ((shadow, _), copy) in dirty.iter().zip(copies) {
        for &(a, from, n) in &copy.runs {
            // SAFETY: the caller's; live buffers, ranges inside them.
            unsafe { list.CopyBufferRegion(&shadow.buffer, a as u64, source, begins + from, n as u64) };
        }
        let mut state = (looked(shadow) || !copy.runs.is_empty()).then_some(dest);
        if copy.pairs.1 > 0 {
            if let Some(was) = state {
                first.push(transition(&shadow.buffer, was, write));
            }
            state = Some(write);
        }
        let hashed = shadow.card_sides().is_some_and(|(_, before, _)| before.is_some());
        if let Some(was) = state
            && hashed
            && (!copy.runs.is_empty() || copy.pairs.1 > 0)
        {
            last.push(transition(&shadow.buffer, was, read));
        }
    }
    // SAFETY: the caller's; live objects.
    unsafe {
        if !first.is_empty() {
            list.ResourceBarrier(&first);
            #[cfg(feature = "diagnostics")]
            crate::host::layer::look();
        }
        if let Some(pass) = pass(host)
            && copies.iter().any(|c| c.pairs.1 > 0)
        {
            list.SetComputeRootSignature(&pass.root);
            list.SetPipelineState(&pass.pso);
            list.SetComputeRootShaderResourceView(1, source.GetGPUVirtualAddress() + begins);
            for ((shadow, _), copy) in dirty.iter().zip(copies).filter(|(_, c)| c.pairs.1 > 0) {
                list.SetComputeRootUnorderedAccessView(2, shadow.buffer.GetGPUVirtualAddress());
                const MOST: u32 = 64 * D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION;
                let (at, words) = copy.pairs;
                let mut done = 0;
                while done < words {
                    let n = (words - done).min(MOST);
                    let constants = [at as u32 + done * 8, n];
                    list.SetComputeRoot32BitConstants(0, 2, constants.as_ptr().cast(), 0);
                    list.Dispatch(n.div_ceil(64), 1, 1);
                    done += n;
                }
            }
        }
        if !last.is_empty() {
            list.ResourceBarrier(&last);
            #[cfg(feature = "diagnostics")]
            crate::host::layer::look();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{kept_for, rounded};

    #[test]
    fn sizes_double_to_64_mib_then_go_by_32() {
        const M: u64 = 1 << 20;
        assert_eq!(rounded(1), M);
        assert_eq!(rounded(3 * M), 4 * M);
        assert_eq!(rounded(9 * M), 16 * M);
        assert_eq!(rounded(64 * M), 64 * M);
        assert_eq!(rounded(64 * M + 1), 96 * M);
        assert_eq!(rounded(300 * M), 320 * M);
        assert_eq!(rounded(513 * M), 544 * M);
    }

    /// Unset, as before: 768 MiB, 256 MiB in the card's memory. An asked
    /// limit wins.
    #[test]
    fn kept_is_as_before_unless_asked() {
        assert_eq!(kept_for(None, false), 768 << 20);
        assert_eq!(kept_for(None, true), 256 << 20);
        for card in [false, true] {
            assert_eq!(kept_for(Some(64), card), 64 << 20);
            assert_eq!(kept_for(Some(0), card), 0);
        }
    }
}
