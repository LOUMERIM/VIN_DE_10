//! `VICTORY_STEADY=<rate>` (30, say; off by default): the window shows that
//! many pictures a second whatever the title's own rate is, with frames
//! generated between two of the title's (`crate::mvfg`) at the times
//! `crate::pace` gives. `docs/gtavilow/GERACAO-DE-QUADROS.md`.
//!
//! - The title's upscaling pass reads the depth and motion vectors a
//!   generation needs: behind its dispatch both are copied ([`take`]).
//! - At a present ([`Host::present_steady`]) a list of ours on the drawing
//!   queue generates the pictures due up to that frame from the title's
//!   picture without its interface, and puts the interface over each. It is
//!   sent ahead, not waited for.
//! - A thread of ours ([`shows`]) shows each picture at its time: a copy to the
//!   window on a queue of its own, so that it need not wait behind the title's
//!   next frame.
//!
//! Until the passes are compiled, and where the title presents without that
//! upscaling pass (its menus, films), the steps show the title's own frames.
//! shortcut: the overlay panel is not drawn on these pictures.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};
use std::sync::{Arc, Condvar};
use std::time::{Duration, Instant};

use super::*;
use crate::mvfg::{Context, Frame, MOST, Output};
use crate::pace::Pace;

/// From how late on a picture counts as late, in microseconds: its time lies in
/// the middle of a refresh of the screen (`crate::pace`), so up to half of one
/// (at 60 a second) it is still that refresh that shows it.
const LATE_US: u64 = 8_000;

/// Pictures made ahead or being shown, at most, where up to `fill` are made
/// between two of the title's frames: those of the longest way behind (or of
/// one frame, if they are more), the one shown and two being made.
fn pictures(fill: usize) -> usize {
    fill.max(crate::pace::FURTHEST as usize) + 3
}

/// Lists on the way to the window.
const LISTS: usize = 3;

/// Where the upscaling pass has the scene's depth and motion vectors: root
/// parameter and place in its table, in dwords. The vectors are in pixels of
/// the size drawn at, from this frame to the one before.
pub(crate) const DEPTH: (u8, u32) = (1, 32);
pub(crate) const VECTORS: (u8, u32) = (1, 80);

/// The rate asked for.
pub(crate) fn rate() -> Option<u32> {
    static RATE: OnceLock<Option<u32>> = OnceLock::new();
    *RATE.get_or_init(|| parse(&std::env::var("VICTORY_STEADY").ok()?))
}

fn parse(text: &str) -> Option<u32> {
    text.trim().parse().ok().filter(|r| (20..=120).contains(r))
}

/// The most pictures made between two of the title's frames
/// (`VICTORY_STEADY_FILL=n`, 1 to [`MOST`]; unset: 6, a title frame of 200 ms
/// at 30 a second). What takes the title longer is not filled: the window
/// stands still and then jumps. (With 4 it did so through every frame of 134 ms
/// and more: run std5-k.) With more, a frame of 300 ms or 400 is filled too:
/// what comes later than the longest way behind (`crate::pace::FURTHEST`) is
/// shown at once, a picture after the other, so that the window stands only
/// for the part beyond it. 12 take 72 MB more of the card's memory than 6 at
/// 1080p (six outputs and three pictures).
fn fill() -> usize {
    static FILL: OnceLock<usize> = OnceLock::new();
    *FILL.get_or_init(|| parse_fill(std::env::var("VICTORY_STEADY_FILL").ok().as_deref()))
}

fn parse_fill(text: Option<&str>) -> usize {
    text.and_then(|t| t.trim().parse().ok()).filter(|n| (1..=MOST).contains(n)).unwrap_or(6)
}

/// The queue the pictures go to the window on (`VICTORY_STEADY_QUEUE`).
///
/// A picture is copied one step before it is shown, so the wait for the card
/// that a queue of normal priority has (8 ms in nine of ten, 21 at worst;
/// `mvfg::tests::queues`) is never seen. One of high priority (`high`, what
/// this was until 2026-12-25) makes the card put the title's work aside half
/// way, 30 times a second, for nothing gained. (Not what hangs the card: it
/// hung without this too, run nost7-k. Whether it has to do with the wrong
/// pixels, S43 in SUSPEITAS.md, is not known.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Window {
    Normal,
    High,
    /// Diagnostic (`title`): the title's own queue, with no second drawing
    /// queue at all; the pictures wait behind the title's frames.
    Title,
}

fn window_queue(text: Option<&str>) -> Window {
    match text.map(str::trim) {
        Some("high") => Window::High,
        Some("title") => Window::Title,
        _ => Window::Normal,
    }
}

/// Whether a compute program is the upscaling pass, by its name in the
/// container.
pub(crate) fn upscales(container: &[u8]) -> bool {
    const NAME: &[u8] = b"CS_TAA2_Resolve";
    container.windows(NAME.len()).any(|w| w == NAME)
}

fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// When the screen's last refresh began and how far apart they are, as the
/// desktop's compositor has it.
fn refreshes() -> Option<(u64, f64)> {
    use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let mut info = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
    let (mut ticks, mut second) = (0i64, 0i64);
    // SAFETY: plain queries into locals.
    unsafe {
        DwmGetCompositionTimingInfo(HWND::default(), &mut info).ok()?;
        QueryPerformanceCounter(&mut ticks).ok()?;
        QueryPerformanceFrequency(&mut second).ok()?;
    }
    let now = now();
    let tick = 1e9 / second.max(1) as f64;
    let ago = (ticks - info.qpcVBlank as i64) as f64 * tick;
    let period = info.qpcRefreshPeriod as f64 * tick;
    // (Not a clock that stands still, nor one from before a sleep.)
    ((1e6..1e8).contains(&period) && ago.abs() < 1e9).then(|| (now.saturating_add_signed(-ago as i64), period))
}

/// The size of the pictures shown, once one was (width, height).
static SHOWN_SIZE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// Copies of the upscaling pass's inputs recorded so far.
static TAKEN: AtomicU64 = AtomicU64::new(0);

/// Where the upscaling pass reads its constants: root parameter, dwords into
/// the table.
pub(crate) const CONSTANTS: (u8, u32) = (1, 176);

/// In them, the word that is 1 from the frame on that begins another shot, for
/// two or three frames (run `cut1-k`: at both cuts of the scene, where the
/// camera turned 17 and 47 degrees within a frame, at none of the 960 other
/// frames, and when a place is loaded).
const ANOTHER_SHOT: usize = 0x64;

/// The table entries of the constants of the last copies, by their number.
static CONSTANTS_OF: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

/// Whether the title says of the frame of copy number `copy` that another shot
/// has just begun; the first of such frames is the cut. Read when the frame is
/// presented: the title may write a table after recording a pass that reads
/// it, but not after submitting it.
fn new_shot(copy: u64) -> bool {
    let entry = CONSTANTS_OF[(copy % CONSTANTS_OF.len() as u64) as usize].load(Ordering::Relaxed);
    let Some(crate::descriptor::View::Constant(address, size)) = crate::descriptor::view(entry) else {
        said("the upscaling pass has its constants elsewhere: cuts of the camera are not seen");
        return false;
    };
    let mut word = [0u8; 4];
    size as usize >= ANOTHER_SHOT + word.len()
        && super::read((address as usize + ANOTHER_SHOT) as *const u8, word.as_mut_ptr(), word.len())
        && word != [0; 4]
}

/// Dwords into the same table where the title's camera is, of this frame and of
/// the one before.
const CAMERA: u64 = 168;

/// The camera's way between the frame of copy number `copy` and the one
/// before it, for inputs of `render`.
fn camera(copy: u64, render: [u32; 2]) -> Option<[[f32; 4]; 4]> {
    use crate::mvfg::camera::{BYTES, before};
    let entry = CONSTANTS_OF[(copy % CONSTANTS_OF.len() as u64) as usize].load(Ordering::Relaxed);
    let at = entry.checked_sub((u64::from(CONSTANTS.1) - CAMERA) * 4)?;
    let Some(crate::descriptor::View::Constant(address, size)) = crate::descriptor::view(at) else {
        said("the camera is elsewhere: what a near thing covers is guessed from around it");
        return None;
    };
    let mut bytes = [0u8; BYTES];
    let read = size as usize >= BYTES && super::read(address as *const u8, bytes.as_mut_ptr(), BYTES);
    read.then(|| before(&bytes, render)).flatten()
}

/// Diagnostic (`VICTORY_STEADY_KEEP=<file>`): the constants of the upscaling
/// pass of every frame presented, one record after the other: the number of
/// its copy, then 512 bytes of each of the buffers at 0, 168 and 176 of its
/// table (zeros where one is shorter).
#[cfg(feature = "diagnostics")]
fn keep_constants(copy: u64) {
    use std::io::Write as _;
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let file = FILE.get_or_init(|| {
        let path = std::env::var_os("VICTORY_STEADY_KEEP")?;
        std::fs::File::create(path).map(Mutex::new).map_err(|e| said(&format!("no file for the constants ({e})"))).ok()
    });
    let Some(file) = file else { return };
    let entry = CONSTANTS_OF[(copy % CONSTANTS_OF.len() as u64) as usize].load(Ordering::Relaxed);
    let mut record = copy.to_le_bytes().to_vec();
    for offset in [0, 168, u64::from(CONSTANTS.1)] {
        let mut bytes = [0u8; 512];
        let at = (entry + offset * 4).saturating_sub(u64::from(CONSTANTS.1) * 4);
        if let Some(crate::descriptor::View::Constant(address, size)) = crate::descriptor::view(at) {
            super::read(address as *const u8, bytes.as_mut_ptr(), (size as usize).min(bytes.len()));
        }
        record.extend_from_slice(&bytes);
    }
    _ = file.lock().unwrap_or_else(|e| e.into_inner()).write_all(&record);
}

/// The generator: made on a thread of its own (its passes take about a second
/// to compile), from the sizes of the first inputs and the first picture.
fn context(render: Option<[u32; 2]>) -> Option<&'static Context> {
    static MADE: OnceLock<Option<Context>> = OnceLock::new();
    static ASKED: AtomicBool = AtomicBool::new(false);
    if let Some(made) = MADE.get() {
        return made.as_ref();
    }
    let render = render?;
    let size = SHOWN_SIZE.each_ref().map(|s| s.load(Ordering::Relaxed));
    if size[0] == 0 || ASKED.swap(true, Ordering::Relaxed) {
        return None;
    }
    let make = move || {
        let made = host().ok_or_else(|| "no host device".to_owned()).and_then(|h| {
            Context::make(&h.device, size, DXGI_FORMAT_R8G8B8A8_UNORM, render)
        });
        match &made {
            Ok(_) => tracing::info!(?size, ?render, "steady pictures: frames are generated from here on"),
            Err(e) => tracing::warn!("steady pictures: no frames are generated: {e}"),
        }
        let _ = MADE.set(made.ok());
    };
    if let Err(e) = std::thread::Builder::new().name("frame generation".into()).spawn(make) {
        tracing::warn!(error = %e, "steady pictures: no thread to make the generator on");
    }
    None
}

/// Behind the upscaling pass's dispatch: records the copies of its `depth` and
/// `vectors` (title textures) in the title's list. `constants` is the table
/// entry of its constants.
pub(crate) fn take(list: &HostList, depth: crate::object::This, vectors: crate::object::This, constants: u64) {
    let resources = [depth, vectors];
    let Some(size) = crate::resource::host_resource(vectors).map(|t| {
        // SAFETY: a live resource.
        let desc = unsafe { t.GetDesc() };
        [desc.Width as u32, desc.Height]
    }) else {
        return;
    };
    let Some(context) = context(Some(size)) else {
        return;
    };
    let source = D3D12_RESOURCE_STATE_COPY_SOURCE;
    // (The pass has just read both, so the list knows their states.)
    let moved = resources.map(|r| list.transition(r, source.0 as u32));
    let there: Vec<_> = moved
        .iter()
        .flatten()
        .map(|(texture, before)| transition(texture, D3D12_RESOURCE_STATES(*before as i32), source))
        .collect();
    let textures = resources.map(crate::resource::host_resource);
    // SAFETY: an open list; live textures the list's states hold, moved to the
    // state of a copy's source and back.
    unsafe {
        list.list.ResourceBarrier(&there);
        if let [Some(depth), Some(vectors)] = textures {
            match context.take(&list.list, depth, vectors) {
                Ok(()) => {
                    // (The pass runs once a frame: no two threads are here.)
                    let copy = TAKEN.load(Ordering::Relaxed) + 1;
                    CONSTANTS_OF[(copy % CONSTANTS_OF.len() as u64) as usize].store(constants, Ordering::Relaxed);
                    TAKEN.store(copy, Ordering::Release);
                }
                Err(e) => said(&e),
            }
        }
        for (resource, moved) in resources.into_iter().zip(moved) {
            let Some((texture, before)) = moved else { continue };
            list.transition(resource, before);
            list.list.ResourceBarrier(&[transition(texture, source, D3D12_RESOURCE_STATES(before as i32))]);
        }
    }
}

/// A failure, the first few times.
fn said(what: &str) {
    static TIMES: AtomicU32 = AtomicU32::new(0);
    if TIMES.fetch_add(1, Ordering::Relaxed) < 8 {
        tracing::warn!("steady pictures: {what}");
    }
}

/// Whether there is a copy of the inputs for the frame being shown, `taken`
/// copies having been recorded: one a frame, of which the title may have
/// recorded the next frame's already. (Which one the card finds there is the
/// queue's order: [`Context::take`].)
fn next_copy(used: &mut u64, taken: u64) -> bool {
    if taken <= *used {
        return false;
    }
    // (Of frames never shown at most one is left to count.)
    *used = (*used + 1).max(taken - 1);
    true
}

/// A frame this long after the one before has nothing to do with it (a load, a
/// menu): nothing is generated between the two. This much more than the
/// [`fill`] steps `crate::pace` goes by, in nanoseconds.
const APART: u64 = 10_000_000;

/// The pictures shown, for the tests.
#[cfg(test)]
struct Presented {
    at: u64,
    content: u64,
    generated: bool,
}

#[cfg(test)]
static PRESENTED: Mutex<Vec<Presented>> = Mutex::new(Vec::new());

/// A picture waiting for its time.
struct Waiting {
    /// Its place among [`Show::pictures`].
    picture: usize,
    content: u64,
    earliest: u64,
    generated: bool,
    /// The submission that makes it, and whether that is known to have run.
    flown: u64,
    made: bool,
}

/// What the presents hand to the thread that shows.
struct Line {
    pace: Pace,
    waiting: VecDeque<Waiting>,
    /// How many of the steps not shown yet use each picture.
    used: Vec<u32>,
    counts: Counts,
}

/// Since the last line in the log.
#[derive(Default)]
struct Counts {
    shown: u32,
    generated: u32,
    title: u32,
    /// Shown so much later than wished that it was another refresh ([`LATE_US`]),
    /// and by how much in all; the most any was late by.
    late: u32,
    late_us: u64,
    most_us: u64,
    /// Steps left out for want of a picture to make them in.
    left_out: u32,
    grown: u32,
    /// Frames that began another shot ([`new_shot`]).
    cuts: u32,
    /// The title's frames that came too long after the one before for the time
    /// between to be filled, and the longest such time.
    gaps: u32,
    gap_us: u64,
    /// The title's frames that took longer than 200 ms: up to 250, 300, 400
    /// and more.
    long: [u32; 4],
    /// Pictures that stood on the screen for more than 100 ms, how long in all
    /// and the longest: what the eye sees of all this.
    stood: u32,
    stood_us: u64,
    stood_most_us: u64,
}

impl Counts {
    /// A frame of the title's came `gap` nanoseconds after the one before.
    fn frame(&mut self, gap: u64) {
        let ms = gap / 1_000_000;
        if ms > 200 {
            self.long[[250, 300, 400].iter().position(|&most| ms <= most).unwrap_or(3)] += 1;
        }
    }

    /// A picture was followed by the next after `us` microseconds.
    fn stands(&mut self, us: u64) {
        self.stood_most_us = self.stood_most_us.max(us);
        if us > 100_000 {
            self.stood += 1;
            self.stood_us += us;
        }
    }
}

/// The window's side.
struct Show {
    line: Mutex<Line>,
    changed: Condvar,
    pictures: Vec<ID3D12Resource>,
    size: (u32, u32),
    queue: ID3D12CommandQueue,
    swap_chain: SwapChain,
    hwnd: usize,
}

// SAFETY: D3D12 and DXGI objects are free-threaded; the swap chain is used by
// the thread that shows alone.
unsafe impl Send for Show {}
// SAFETY: as above.
unsafe impl Sync for Show {}

/// The presents' side.
struct Makes {
    show: Arc<Show>,
    composer: crate::compose::Composer,
    outputs: Vec<ID3D12Resource>,
    /// Lists, and the submission each was last sent with.
    lists: Vec<(HostList, u64)>,
    /// Copies of the inputs used ([`next_copy`]).
    used: u64,
    /// When the last frame with inputs came, if that was the one before.
    before: Option<u64>,
    /// Whether the frame before was one of a shot just begun ([`new_shot`]).
    new_shot: bool,
    /// Pictures the pop watch was given.
    watched: u64,
    /// The title's own frames, for the frame-rate line.
    meter: Meter,
}

// SAFETY: D3D12 objects are free-threaded; used under its lock.
unsafe impl Send for Makes {}

static MAKES: Mutex<Option<Makes>> = Mutex::new(None);

fn picture_desc((width, height): (u32, u32), flags: D3D12_RESOURCE_FLAGS) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(width),
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: flags,
        ..Default::default()
    }
}

impl Host {
    fn picture(
        &self,
        size: (u32, u32),
        flags: D3D12_RESOURCE_FLAGS,
        state: D3D12_RESOURCE_STATES,
    ) -> windows::core::Result<ID3D12Resource> {
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut made = None;
        // SAFETY: plain creation of a texture.
        unsafe {
            let desc = picture_desc(size, flags);
            self.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made)?;
        }
        made.ok_or_else(windows::core::Error::empty)
    }

    fn steady_makes(&self, size: (u32, u32), rate: u32) -> windows::core::Result<Makes> {
        let hwnd = match title_window() {
            Some(hwnd) => hwnd,
            None => window(size.0, size.1)?,
        };
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let on = window_queue(std::env::var("VICTORY_STEADY_QUEUE").ok().as_deref());
        // SAFETY: plain creation of objects for our window.
        let (queue, swap_chain) = unsafe {
            let own = |priority: D3D12_COMMAND_QUEUE_PRIORITY| {
                self.device.CreateCommandQueue::<ID3D12CommandQueue>(&D3D12_COMMAND_QUEUE_DESC {
                    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                    Priority: priority.0,
                    ..Default::default()
                })
            };
            let queue = match on {
                Window::Normal => own(D3D12_COMMAND_QUEUE_PRIORITY_NORMAL)?,
                Window::High => own(D3D12_COMMAND_QUEUE_PRIORITY_HIGH)?,
                Window::Title => self.queue.clone(),
            };
            let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: size.0,
                Height: size.1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: LISTS as u32,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                ..Default::default()
            };
            let chain = factory.CreateSwapChainForHwnd(&queue, hwnd, &desc, None, None)?.cast::<IDXGISwapChain3>()?;
            (queue, chain)
        };
        // Drawn on the title's queue and read on this one.
        let kept = if crate::resource::targets_simultaneous() {
            D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
        } else {
            D3D12_RESOURCE_FLAG_NONE
        };
        let (fill, count) = (fill(), pictures(fill()));
        let pictures = (0..count)
            .map(|_| self.picture(size, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | kept, D3D12_RESOURCE_STATE_COMMON))
            .collect::<Result<Vec<_>, _>>()?;
        let outputs = (0..fill)
            .map(|_| {
                let written = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
                self.picture(size, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, written)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let show = Arc::new(Show {
            line: Mutex::new(Line {
                pace: Pace::new(rate, fill),
                waiting: VecDeque::new(),
                used: vec![0; count],
                counts: Counts::default(),
            }),
            changed: Condvar::new(),
            pictures,
            size,
            queue,
            swap_chain: SwapChain(swap_chain),
            hwnd: hwnd.0 as usize,
        });
        let shown = show.clone();
        std::thread::Builder::new()
            .name("steady pictures".into())
            .spawn(move || {
                if let Err(e) = shows(&shown) {
                    fail(format_args!("the thread that shows the pictures ended ({e})"));
                }
            })
            .map_err(|_| windows::core::Error::empty())?;
        tracing::info!(rate, width = size.0, height = size.1, queue = ?on, fill, "steady pictures: shown by a thread of ours (VICTORY_STEADY)");
        Ok(Makes {
            show,
            composer: crate::compose::Composer::new(self, format)?,
            outputs,
            lists: Vec::new(),
            used: 0,
            before: None,
            new_shot: false,
            watched: 0,
            meter: Meter::new(),
        })
    }

    /// As [`Host::present_planes`], for pictures at a steady `rate`. `None`:
    /// this frame cannot be shown so (its format, a failure).
    pub(super) fn present_steady(
        &self,
        rate: u32,
        (texture, state): (&ID3D12Resource, u32),
        overlay: Option<(&ID3D12Resource, u32)>,
    ) -> Option<bool> {
        let now = now();
        // SAFETY: live resources.
        let desc = unsafe { texture.GetDesc() };
        let size = (desc.Width as u32, desc.Height);
        let base = crate::compose::view(&desc)?;
        // (Without a second plane the first is put over itself: the same
        // picture where it is opaque, which a presented one is.)
        let (over, over_state, over_format) = overlay
            .and_then(|(over, state)| {
                // SAFETY: as above.
                Some((over, state, crate::compose::view(&unsafe { over.GetDesc() })?))
            })
            .unwrap_or((texture, state, base));
        for (to, of) in SHOWN_SIZE.iter().zip([size.0, size.1]) {
            to.store(of, Ordering::Relaxed);
        }
        let mut makes = MAKES.lock().unwrap_or_else(|e| e.into_inner());
        if makes.is_none() {
            match self.steady_makes(size, rate) {
                Ok(made) => *makes = Some(made),
                Err(e) => {
                    said(&format!("the window's side could not be made ({e})"));
                    return None;
                }
            }
        }
        let makes = makes.as_mut()?;
        if makes.show.size != size {
            said(&format!("a picture of {}x{} is not shown: the window's are {:?}", size.0, size.1, makes.show.size));
            return None;
        }
        // A frame the upscaling pass ran for, since the present before.
        let inputs = next_copy(&mut makes.used, TAKEN.load(Ordering::Acquire));
        let generator = context(None).filter(|_| inputs);
        let before = std::mem::replace(&mut makes.before, generator.map(|_| now));
        let new_shot = generator.is_some() && new_shot(makes.used);
        let cut = !std::mem::replace(&mut makes.new_shot, new_shot) && new_shot;
        #[cfg(feature = "diagnostics")]
        if generator.is_some() {
            keep_constants(makes.used);
        }
        let apart = makes.show.line.lock().unwrap_or_else(|e| e.into_inner()).pace.longest() + APART;
        let follows = !cut && before.is_some_and(|b| now - b <= apart);
        let gap = before.map_or(0, |b| now - b);

        let finished = FINISHED.load(Ordering::Acquire);
        let at = match makes.lists.iter().position(|(_, flown)| *flown <= finished) {
            Some(at) => at,
            None => {
                let list = self.new_list().ok()?;
                list.close();
                makes.lists.push((list, 0));
                makes.lists.len() - 1
            }
        };
        // What is made for which step: the title's own picture once, however
        // many steps show it.
        let (mut plan, mut own): (Vec<(crate::pace::Step, usize)>, Option<usize>) = (Vec::new(), None);
        {
            let mut line = makes.show.line.lock().unwrap_or_else(|e| e.into_inner());
            let steps = line.pace.frame(now);
            for mut step in steps {
                if !follows || generator.is_none() {
                    step.time = None;
                }
                let free = |line: &Line| line.used.iter().position(|&n| n == 0);
                let picture = match (step.time, own) {
                    (None, Some(picture)) => Some(picture),
                    _ => free(&line),
                };
                let Some(picture) = picture else {
                    line.counts.left_out += 1;
                    continue;
                };
                if step.time.is_none() {
                    own = Some(picture);
                }
                line.used[picture] += 1;
                plan.push((step, picture));
            }
            line.counts.title += 1;
            line.counts.cuts += u32::from(cut);
            line.counts.frame(gap);
            if gap > line.pace.longest() {
                line.counts.gaps += 1;
                line.counts.gap_us = line.counts.gap_us.max(gap / 1000);
            }
        }

        let list = &makes.lists[at].0;
        list.reset();
        list.keep(texture);
        list.keep(over);
        let l = &list.list;
        let readable = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
        let drawn_from = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        let written = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let [state, over_state] = [state, over_state].map(|s| D3D12_RESOURCE_STATES(s as i32));
        let same = over.as_raw() == texture.as_raw();
        let moved = |r: &ID3D12Resource, from: D3D12_RESOURCE_STATES, to: D3D12_RESOURCE_STATES| {
            if from != to {
                // SAFETY: an open list and a live texture in that state.
                unsafe { l.ResourceBarrier(&[transition(r, from, to)]) };
            }
        };
        let outputs: Vec<Output> = plan
            .iter()
            .filter_map(|(step, _)| step.time)
            .zip(&makes.outputs)
            .map(|(time, picture)| Output { picture: picture.clone(), time })
            .collect();
        moved(texture, state, readable);
        #[cfg(feature = "diagnostics")]
        super::marks::ours(l, "the frame's end, begun", true);
        let mut generated = false;
        if let Some(context) = generator {
            let of = Frame {
                picture: texture,
                outputs: &outputs,
                render: context.render(),
                vectors_scale: [1.0, 1.0],
                planes: PLANES,
                depth_inverted: true,
                reset: !follows,
                apart: !same,
                camera: camera(makes.used, context.render()),
            };
            match context.generate(l, &of) {
                Ok(()) => generated = true,
                Err(e) => said(&e),
            }
        }
        moved(texture, readable, drawn_from);
        if !same {
            moved(over, over_state, drawn_from);
        }
        for output in &outputs {
            moved(&output.picture, written, drawn_from);
        }
        let mut composed: Vec<usize> = Vec::new();
        let mut watched = Vec::new();
        let mut made = outputs.iter();
        for (step, picture) in &plan {
            let source = match step.time {
                Some(_) => made.next().filter(|_| generated).map_or((texture, base), |o| (&o.picture, DXGI_FORMAT_R8G8B8A8_UNORM)),
                None if composed.contains(picture) => continue,
                None => (texture, base),
            };
            composed.push(*picture);
            let to = &makes.show.pictures[*picture];
            moved(to, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_RENDER_TARGET);
            // (Each list's compositions have view heaps of their own.)
            let slot = at * (MOST + 1) + composed.len() - 1;
            let planes = [source, if same { source } else { (over, over_format) }];
            if let Err(e) = makes.composer.record(self, slot, l, planes, to, size) {
                said(&format!("a picture could not be put together ({e})"));
            }
            #[cfg(feature = "diagnostics")]
            super::marks::ours(l, if step.time.is_some() { "a generated picture put together" } else { "the title's put together" }, false);
            #[cfg(feature = "diagnostics")]
            if crate::popwatch::on() {
                moved(to, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_SOURCE);
                makes.watched += 1;
                tracing::info!(number = makes.watched, time = ?step.time, cut, copy = makes.used, "steady pictures: one for the pop watch");
                watched.extend(crate::popwatch::take(&self.device, l, to).map(|t| (t, makes.watched)));
                moved(to, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON);
                continue;
            }
            moved(to, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COMMON);
        }
        for output in &outputs {
            moved(&output.picture, drawn_from, written);
        }
        if !same {
            moved(over, drawn_from, over_state);
        }
        moved(texture, drawn_from, state);
        #[cfg(feature = "diagnostics")]
        super::marks::ours(l, "the frame's end, done", false);
        list.close();
        let flown = self.execute_own(list);
        makes.lists[at].1 = flown;
        #[cfg(feature = "diagnostics")]
        for (taken, number) in watched {
            crate::popwatch::sent(taken, flown, number, [texture.as_raw() as usize, over.as_raw() as usize]);
        }
        #[cfg(not(feature = "diagnostics"))]
        let _: (&mut Vec<()>, u64) = (&mut watched, makes.watched);
        let mut line = makes.show.line.lock().unwrap_or_else(|e| e.into_inner());
        for (step, picture) in plan {
            line.waiting.push_back(Waiting {
                picture,
                content: step.content,
                earliest: step.earliest,
                generated: step.time.is_some(),
                flown,
                made: false,
            });
        }
        drop(line);
        makes.show.changed.notify_one();
        let hwnd = HWND(makes.show.hwnd as *mut _);
        makes.meter.record_present(hwnd, windows::Win32::Foundation::S_OK);
        Some(false)
    }
}

/// The distances of the near and far planes, in the title's metres: its
/// projection gives 0.05 / distance as depth, the nearest 1, with no far plane
/// (from the camera's constants of the upscaling pass, table 1 at 168).
/// shortcut: taken as fixed, not read each frame.
const PLANES: [f32; 2] = [0.05, 1.0e7];

/// The thread that shows the pictures.
fn shows(show: &Show) -> windows::core::Result<()> {
    let host = host().ok_or_else(windows::core::Error::empty)?;
    let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
    // SAFETY: plain creation of our own objects.
    let (fence, lists) = unsafe {
        let fence: ID3D12Fence = host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
        let lists = (0..LISTS)
            .map(|_| {
                let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(kind)?;
                let list: ID3D12GraphicsCommandList = host.device.CreateCommandList(0, kind, &allocator, None)?;
                list.Close()?;
                Ok((allocator, list))
            })
            .collect::<windows::core::Result<Vec<_>>>()?;
        (fence, lists)
    };
    let chain = &show.swap_chain.0;
    let mut sent = 0u64;
    // The picture copied to the window's next buffer, not shown yet.
    let mut copied: Option<Waiting> = None;
    let mut told = Instant::now();
    let mut looked: Option<Instant> = None;
    let mut before: Option<Instant> = None;
    // SAFETY: a plain call: waits of a millisecond, not of a sixtieth second.
    unsafe { windows::Win32::Media::timeBeginPeriod(1) };
    loop {
        if looked.is_none_or(|l| l.elapsed() >= Duration::from_secs(1)) {
            looked = Some(Instant::now());
            if let Some((at, period)) = refreshes() {
                let mut line = show.line.lock().unwrap_or_else(|e| e.into_inner());
                line.pace.screen(at, period);
            }
        }
        // The next picture is copied as soon as it is known to be made and the
        // one before it was shown: the copy waits up to 9 ms for the card (its
        // queue has to be let in between two of the title's submissions;
        // `mvfg::tests::queues`), the present behind it for nothing.
        let (next, late) = {
            let mut line = show.line.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                let finished = FINISHED.load(Ordering::Acquire);
                let at = now();
                let Line { pace, waiting, counts, .. } = &mut *line;
                for w in waiting.iter_mut().filter(|w| !w.made && w.flown <= finished) {
                    w.made = true;
                    counts.grown += u32::from(pace.made(w.earliest, at));
                }
                let unknown = waiting.iter().any(|w| !w.made);
                let mut wait = Duration::from_millis(100);
                match &copied {
                    Some(w) => {
                        let due = pace.due(w.content);
                        if at >= due {
                            break (copied.take(), at - due);
                        }
                        wait = Duration::from_nanos(due - at);
                    }
                    None if waiting.front().is_some_and(|w| w.made) => {
                        copied = waiting.pop_front();
                        break (None, 0);
                    }
                    None => {}
                }
                // (Whether one was made is looked at every half millisecond.)
                if unknown {
                    wait = wait.min(Duration::from_micros(500));
                }
                line = show.changed.wait_timeout(line, wait).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        let Some(next) = next else {
            let Some(w) = &copied else { continue };
            let (allocator, list) = &lists[(sent % LISTS as u64) as usize];
            // SAFETY: our own live objects; a list is recorded again once the
            // submission before it has run; the picture was made (its
            // submission has finished) and nothing writes it before it is
            // given back.
            unsafe {
                if sent >= LISTS as u64 {
                    fence.SetEventOnCompletion(sent + 1 - LISTS as u64, HANDLE::default())?;
                }
                let back = chain.GetBuffer::<ID3D12Resource>(chain.GetCurrentBackBufferIndex())?;
                super::life::reset(allocator)?;
                super::life::open(list, allocator)?;
                #[cfg(feature = "diagnostics")]
                super::marks::ours(list, "a copy to the window, begun", true);
                // (The picture is in the common state, from which it is read
                // as a copy's source and falls back to.)
                let (shown, copied) = (D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_DEST);
                list.ResourceBarrier(&[transition(&back, shown, copied)]);
                list.CopyResource(&back, &show.pictures[w.picture]);
                list.ResourceBarrier(&[transition(&back, copied, shown)]);
                #[cfg(feature = "diagnostics")]
                super::marks::ours(list, "a picture copied to the window", false);
                super::life::close(list)?;
                super::life::execute(&show.queue, &[Some(list.cast()?)]);
                sent += 1;
                super::life::signal(&show.queue, &fence, sent)?;
            }
            continue;
        };
        // SAFETY: our swap chain, whose buffer the list before wrote.
        let status = unsafe { chain.Present(0, DXGI_PRESENT(0)) };
        if status.is_err() {
            said(&format!("a present to {:#x} failed ({status:?})", show.hwnd));
        }
        let stood = before.replace(Instant::now()).map_or(0, |b| b.elapsed().as_micros() as u64);
        #[cfg(test)]
        PRESENTED.lock().unwrap_or_else(|e| e.into_inner()).push(Presented {
            at: now(),
            content: next.content,
            generated: next.generated,
        });
        // Its copy has run: the picture may be made anew.
        // SAFETY: our fence.
        unsafe { fence.SetEventOnCompletion(sent, HANDLE::default())? };
        let picture = next.picture;
        let mut line = show.line.lock().unwrap_or_else(|e| e.into_inner());
        line.used[picture] -= 1;
        let counts = &mut line.counts;
        counts.shown += 1;
        counts.stands(stood);
        counts.generated += u32::from(next.generated);
        let us = late / 1000;
        if us > LATE_US {
            counts.late += 1;
            counts.late_us += us;
        }
        counts.most_us = counts.most_us.max(us);
        let seconds = told.elapsed().as_secs_f64();
        if seconds >= 10.0 {
            told = Instant::now();
            let c = std::mem::take(&mut line.counts);
            let behind = line.pace.due(0) as f64 / 1e6;
            drop(line);
            tracing::info!(
                "steady pictures: {:.1} a second shown, {:.1} of them generated, from {:.1} frames of the title; {} shown \
                 a refresh late (by {:.1} ms in the mean; {:.1} the latest of all), {} left out; {behind:.0} ms behind the title \
                 (grown {} times); {} cuts of the camera; {} times the title took too long for the gap to be filled ({:.0} ms \
                 at most); frames of the title of 200 to 250 ms, to 300, to 400 and longer: {:?}; pictures that stood for more \
                 than 100 ms: {}, {:.0} ms in all, the longest of all {:.0}",
                f64::from(c.shown) / seconds,
                f64::from(c.generated) / seconds,
                f64::from(c.title) / seconds,
                c.late,
                c.late_us as f64 / 1000.0 / f64::from(c.late.max(1)),
                c.most_us as f64 / 1000.0,
                c.left_out,
                c.grown,
                c.cuts,
                c.gaps,
                c.gap_us as f64 / 1000.0,
                c.long,
                c.stood,
                c.stood_us as f64 / 1000.0,
                c.stood_most_us as f64 / 1000.0,
            );
        }
    }
}

#[cfg(test)]
mod tests;
