//! Draws on the host GPU (decision 0007, step 3). A list keeps the state
//! the title sets for its draws (pipeline, descriptor heaps, root
//! arguments, vertex and index buffers, targets); each draw then brings the
//! host list up to date: the host pipeline and our root signature, the
//! user data the translated shaders read, the host copies of the buffers
//! and descriptors they read, and the states of the textures involved.
//! State the host keeps across draws (viewports, scissors, blend factor,
//! stencil reference, topology, targets) is set on the host list as the
//! title sets it.

use std::sync::atomic::{AtomicU64, Ordering};

use victory_shader::resource::RootIndexedView;
use victory_shader::{ResourceType, RootType, UsedResource};

use crate::descriptor::View;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::Interface;

use crate::host::HostList;
use crate::object::This;
use crate::pipeline::host::HostPipeline;

mod bake;

/// Shader interface metadata shared by every pipeline variant and draw.
pub(crate) struct TablePlan {
    groups: Vec<TableGroup>,
    // Direct entries can interleave slots. Preserve their declaration order
    // when recording resource reads, writes, and transitions.
    direct: Vec<(usize, usize)>,
}

/// Since the last frame line, of the tables made for draws with
/// [`named_slots`]: their slots, and those not made.
pub(crate) static LEFT_SLOTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Tables made afresh since the last frame line for
/// [`TableGroup::changed_under_draws`].
pub(crate) static CHANGED_UNDER: AtomicU64 = AtomicU64::new(0);

struct TableGroup {
    slot: u8,
    has_cbv: bool,
    has_uav: bool,
    max_dword: u32,
    entries: Vec<UsedResource>,
    indexed: Vec<RootIndexedView>,
    // Descriptor number -> first declaration, matching the bind-time search.
    by_descriptor: Vec<(u32, usize)>,
    /// A bit for each of the first 64 descriptors that is declared.
    named: u64,
    /// The descriptors the shader moves sixteen bits a channel through, as unsigned integers
    /// (`HostShader::half_views`).
    half: Vec<u32>,
}

impl TablePlan {
    pub(crate) fn new(used: &[UsedResource], indexed: &[RootIndexedView], half: &[(u8, u32)]) -> Self {
        let mut slots: Vec<_> = used
            .iter()
            .filter(|u| u.root == RootType::Table)
            .map(|u| u.slot)
            .chain(half.iter().map(|h| h.0))
            .collect();
        slots.sort_unstable();
        slots.dedup();
        let mut groups: Vec<_> = slots
            .iter()
            .map(|&slot| TableGroup {
                slot,
                has_cbv: false,
                has_uav: false,
                max_dword: 0,
                entries: Vec::new(),
                by_descriptor: Vec::new(),
                named: 0,
                half: half.iter().filter(|h| h.0 == slot).map(|h| h.1 / 8).collect(),
                indexed: indexed.iter().filter(|v| v.table_slot == slot).copied().collect(),
            })
            .collect();
        let mut direct = Vec::new();
        for &u in used.iter().filter(|u| u.root == RootType::Table) {
            let i = slots
                .binary_search(&u.slot)
                .expect("table slot collected from these declarations");
            let group = &mut groups[i];
            group.has_cbv |= u.kind == ResourceType::Cbv;
            group.has_uav |= u.kind == ResourceType::Uav;
            group.max_dword = group.max_dword.max(u.table_offset_dwords);
            group.named |= 1u64.checked_shl(u.table_offset_dwords / 8).unwrap_or(0);
            direct.push((i, group.entries.len()));
            group
                .by_descriptor
                .push((u.table_offset_dwords / 8, group.entries.len()));
            group.entries.push(u);
        }
        for group in &mut groups {
            for &k in &group.half {
                group.max_dword = group.max_dword.max(k * 8);
                group.named |= 1u64.checked_shl(k).unwrap_or(0);
            }
            group.by_descriptor.sort_unstable();
            group.by_descriptor.dedup_by_key(|item| item.0);
        }
        Self { groups, direct }
    }
}

/// The most descriptors of a table made afresh because the title wrote one
/// of them under a draw ([`TableGroup::changed_under_draws`]).
const AFRESH: u32 = 1024;

impl TableGroup {
    fn entry(&self, descriptor: u32) -> Option<&UsedResource> {
        let i = self
            .by_descriptor
            .binary_search_by_key(&descriptor, |item| item.0)
            .ok()?;
        Some(&self.entries[self.by_descriptor[i].1])
    }

    /// Whether the title wrote a descriptor of the table anew that a draw
    /// still under way reads in place: this draw then has the table afresh,
    /// and the slots stay as that one wants them (`crate::ahead`: with a
    /// frame more under way the title does so a frame too early).
    /// `picked`: the descriptors it picks by a constant.
    fn changed_under_draws(
        &self,
        heap: &crate::descriptor::Heap,
        host: &crate::descriptor::host::HostHeap,
        table: u64,
        picked: &[u32],
    ) -> bool {
        // (Tables that can be made afresh at all. Until 2026-12-22 not those
        // of more than 64 descriptors, nor those with some picked by a
        // constant: 70 slots a frame were made anew under the draws that
        // read them, and a pass of the title's light probes, whose size is
        // read through entry 20 of 89, found it in memory of another frame
        // and ran 43 ms instead of 0.1 until its loops gave up; other passes
        // wrote where a later frame wanted something.)
        let last = picked.last().copied().unwrap_or(0).max(self.max_dword / 8);
        if heap.samplers() || !(table - heap.start).is_multiple_of(32) || last >= AFRESH {
            return false;
        }
        let under = |handle: u64| heap.index(handle).is_some_and(|index| host.changed_under_draws(index, handle));
        let changed = self.entries.iter().any(|u| under(table + u64::from(u.table_offset_dwords) * 4))
            || picked.iter().any(|&k| under(table + u64::from(k) * 32));
        if changed {
            CHANGED_UNDER.fetch_add(1, Ordering::Relaxed);
        }
        changed
    }

    fn needs_snapshot(&self, heap: &crate::descriptor::Heap, host_count: u32, table: u64) -> bool {
        let index_at = |dword: u32| {
            table
                .checked_add(u64::from(dword) * 4)
                .and_then(|end| heap.index(end))
        };
        match index_at(self.max_dword) {
            Some(i) => i >= host_count,
            None => self
                .entries
                .iter()
                .any(|u| index_at(u.table_offset_dwords).is_some_and(|i| i >= host_count)),
        }
    }
}

/// A root argument as the title set it.
#[derive(Debug, Clone, Default)]
enum Root {
    #[default]
    None,
    /// A descriptor table's first descriptor (an address in a heap).
    Table(u64),
    Constants(Vec<u32>),
    /// A root view's GPU address.
    View(u64),
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct VertexView {
    address: u64,
    size: u32,
    stride: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct IndexView {
    address: u64,
    size: u32,
    format: u32,
}

/// Host states of a depth target, and of a texture shaders read.
const DEPTH_WRITE: u32 = 0x10;
const DEPTH_READ: u32 = 0x20;
const SHADER_RESOURCE: u32 = 0x40 | 0x80;

thread_local! {
    /// While a draw is prepared (`State::bind`, then its targets' states):
    /// the depth target the draw only tests (0: none, or one it writes),
    /// and whether a view its shaders read is of that same texture.
    static TESTED_DEPTH: std::cell::Cell<(usize, bool)> =
        const { std::cell::Cell::new((0, false)) };
    /// While a stage's tables are walked (`State::tables`): whether that
    /// stage's shader can store to buffers (`Translated::stores`).
    static STORES: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// While `State::early_textures` runs the texture pass: the
    /// milliseconds and the bytes that run may take, in place of the
    /// pass's own per frame.
    static PASS_BUDGET: std::cell::Cell<Option<(u64, u64, bool)>> = const { std::cell::Cell::new(None) };
}

/// The milliseconds of every frame the pass that uploads textures picked
/// by index takes before a shader that picks by index has asked for it
/// (`VICTORY_EARLY_TEXTURES_MS`, 12; 0: never, as before), and the
/// milliseconds it may take just before a draw of the title's decoration
/// bake (`VICTORY_BAKE_TEXTURES_MS`, 1500; 0: nothing special).
///
/// The pass ran only from the first world frame on, where it met some
/// 24,000 slots at once and needed 60-80 frames for them. The title bakes
/// its characters' skin and decorations into textures of its own while it
/// loads, 159-1,165 frames before that (runs 156-174), with a pixel shader
/// that picks its sources by index: whatever was not on the card then was
/// baked as nothing, once, for the run. On the console a texture is there
/// when its bytes are.
fn early_budgets() -> (u64, u64) {
    static MS: std::sync::OnceLock<(u64, u64)> = std::sync::OnceLock::new();
    *MS.get_or_init(|| {
        let ms = |name: &str, default: u64| {
            std::env::var(name).ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(default)
        };
        (ms("VICTORY_EARLY_TEXTURES_MS", 12), ms("VICTORY_BAKE_TEXTURES_MS", 1500))
    })
}

/// Whether a draw of the title's bake finds the textures it picks by index
/// as title memory has them at that moment (`VICTORY_BAKE_EXACT=0`: as the
/// pass leaves them, as before). The pass looks at a slot whose memory was
/// written or mapped a frame or two later, by when the rest of it has
/// landed, and at one uploaded whole a few frames later again, for a title
/// that fills memory unnoticed: a bake in between took the bytes from before
/// (another texture's), and what it bakes stays: coloured specks all over
/// the waitress's face for the whole diner scene (run n01), none in other
/// runs. So the pass ahead of a bake takes those slots too, and its uploads
/// wait for title memory that is being remapped (`crate::texture` `BAKING`).
fn bake_exact() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_BAKE_EXACT").is_none_or(|v| v != "0"))
}

/// Whether a texture found changed with nothing to tell of it is looked at
/// again in the next frame (`VICTORY_RECHECK_SOON=0`: after four, as
/// before).
fn recheck_soon() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_RECHECK_SOON").is_none_or(|v| v != "0"))
}

/// Frames ahead the pass before a bake takes slots from that are due only
/// then ([`bake_exact`]): those of notices (1 and 2), and the first looks
/// again ([`RECHECK_FRAMES`]), these at the frame's first bake alone (a
/// look reads 48 KiB, and a frame bakes up to sixteen times).
const BAKE_AHEAD: [u64; 2] = [12, 2];

/// What [`crate::descriptor::host::HostHeap::texture_news`] said when the
/// pass before a bake last served all there was, plus one (0: it did not):
/// until something is new, the next bakes of the frame need no pass.
static BAKE_SERVED: AtomicU64 = AtomicU64::new(0);

/// The pixel shaders of the title's decoration bake (the title:
/// `PS_BakeDecorations_*` and `PS_DecorationBlend_*`), by the first 16 hex
/// digits of their hash as the frame listings print it. They draw into a
/// 256x256 corner of 2048x2048 targets and name no texture in a table. The
/// last four are the blends for other sets of maps, after the title's own
/// list of names (two of them after gamingwithhomie/larp c048b3a): what they
/// pick was not looked at first.
const BAKE_PIXEL_SHADERS: [&str; 8] = [
    "c0a7fe77b1862e10",
    "0d1575a396dfe513",
    "b7cfd8dda91ebb6b",
    "280967ad158cee0b",
    "d126bcae5d5d8d26",
    "fa455c8a3c32577b",
    "fcee612943c008e0",
    "22d21ee7c2852275",
];

/// Says once a run that the bake drew with this program, the `n`th of
/// [`BAKE_PIXEL_SHADERS`], and whether its own textures are known from its
/// tables ([`bake::tables`]).
fn note_bake_program(n: usize, its_own: bool) {
    static TOLD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let bit = 1u32 << n;
    if TOLD.load(Ordering::Relaxed) & bit == 0 && TOLD.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        tracing::info!(program = BAKE_PIXEL_SHADERS[n], its_own_textures_known = its_own, "the title's decoration bake draws with this program");
    }
}

/// Since the start: early runs of the texture pass, and those of them
/// made for a bake draw.
pub(crate) static EARLY_TEXTURE_PASSES: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// Whether a buffer range a shader names through an unordered access view
/// is given to shaders as written (snapshot before the submission, compare
/// and write back after) only if that shader's code can store to buffers.
/// The title binds buffers its shaders only read through such views, and
/// every range declared costs a snapshot and a compare of its bytes: 3.97
/// GB a frame in 31 submissions, 0.49 s of snapshots and 0.28 s of
/// comparing (run 28). On by default; `VICTORY_WRITE_SKIP=0` declares
/// every such range, as before.
fn write_skip() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_WRITE_SKIP").is_none_or(|v| v != "0"))
}

/// A run of indirect records clamped in one pass ([`windows`]): the host
/// copy they came from (its number), their kind and stride, the offset of
/// the first in that copy, how many, and the list's scratch buffer that
/// holds them clamped, record `i` at `i * step`.
#[derive(Clone)]
struct Window {
    copy: u64,
    kind: u32,
    stride: u32,
    /// How far apart the records are in the copy, and in the scratch
    /// buffer: what the title walks them by ([`windows`]).
    step: u32,
    base: u64,
    records: u32,
    scratch: ID3D12Resource,
}

/// The most records clamped in one pass ([`windows`]).
const WINDOW_MOST: u64 = 64;

/// Whether indirect draws that read record after record of one argument
/// buffer are clamped a window at a time (`VICTORY_INDIRECT_WINDOW=1`; off
/// by default).
///
/// The title issues its mesh draws one record per call, each from the next
/// slot of the same argument buffer: 3,460 a frame in gameplay, and before
/// each our clamp ran as a compute dispatch of its own between two waits,
/// so the card went from drawing to compute and back for every record. In
/// the timing run of the lit scene (run 79) a shadow draw of next to
/// nothing cost 14-16 microseconds, 4,126 records a frame.
///
/// With the switch, when a draw asks for a record a short step after the
/// one drawn before, the clamp takes that record and the ones that step
/// apart after it (16, then twice as many each time, [`WINDOW_MOST`] at
/// most, never past the buffer) into
/// the list's scratch buffer in one pass, and the draws that follow read
/// their record there with no pass of ours and no barrier (the scratch
/// buffer stays readable as arguments until the next clamp), until one of
/// these: a compute
/// dispatch, a direct draw, an indirect call with a count buffer or more
/// than one record, a draw whose shaders can store to buffers, a record
/// outside the window, another host list.
///
/// The step is the one the title is seen to take, not the stride its
/// command signature names: it draws one record a call, for which the
/// stride means nothing, and the title names 12 bytes (the three
/// words of a mesh dispatch) for records it keeps 32 bytes apart (2,173 of
/// a frame's 3,349 mesh records in run 87's listed frame; 283 are 16
/// apart, which ends a window). Walked by the named stride the window
/// never opened: run 87, with the switch, still clamped 5,068 records a
/// frame one at a time.
///
/// What it costs the guard against garbage records: nothing against a
/// hang (every record is bounded as before and charged to the list's
/// budget as before), but the budget is charged when a window is clamped,
/// so also for records of the window's tail that are never drawn. Those
/// hold garbage in this title (slots of all ones: run 93 spent lists'
/// budgets on them and emptied the draws after), so in a window a record
/// that asks for more than can run is left empty and charges nothing
/// (`crate::indirect::bound_ahead`); a tail record that looks real is
/// charged what it asks, a few thousand of 2^27. And arguments the title's CPU side changes are seen as
/// before, at the next submission.
fn windows() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_INDIRECT_WINDOW").is_some_and(|v| v == "1"))
}

/// Whether indirect executions whose arguments or count lie in title memory
/// the card reads in place (renderer port 1, `VICTORY_PORT_CONSTANTS=1`) are
/// clamped alone, right before they run (`VICTORY_PORT_CONSTANTS_ORDER`; `=0`:
/// in batches and windows as any other).
///
/// A batch or a window clamps records ahead: in the pass recorded where it
/// was opened, before the commands between it and the execution that reads
/// the record. For a host copy that is fine, its bytes are the title's of
/// the submission. Where the card reads the title's memory in place, the
/// records the title's culling passes write between the two are read before
/// they are written: the execution draws the records of an earlier frame,
/// or none. With port 1 on, palms and trees in the boat mission's cutscene
/// were missing for runs of frames while the camera moved (runs pop-5,
/// pop-11 to pop-13), and with ports 1 and 5 off they were not (pop-10;
/// POPIN.md).
fn in_place_order() -> bool {
    crate::toggled!("VICTORY_PORT_CONSTANTS_ORDER")
}

/// With [`in_place_order`]: such executions never in a batch (unset or
/// `VICTORY_PORT_CONSTANTS_ORDER_ALONE=1`: the palms stayed in every frame,
/// run pop-14). `=0`: in a batch opened after the last shader that may
/// write buffers; not enough, the palms still came and went (run pop-15).
fn in_place_alone() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PORT_CONSTANTS_ORDER_ALONE").is_none_or(|v| v != "0"))
}

/// Since the last line: indirect executions with arguments in place, those
/// clamped alone for it, and the 1 MiB ranges they came from (diagnostics).
static IN_PLACE_INDIRECT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static IN_PLACE_RANGES: std::sync::Mutex<std::collections::BTreeMap<u64, [u64; 3]>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// An indirect execution of `kind` with its arguments at `arguments` in place.
fn in_place_indirect(arguments: u64, kind: u32) {
    IN_PLACE_INDIRECT[0].fetch_add(1, Ordering::Relaxed);
    IN_PLACE_INDIRECT[1].fetch_add(u64::from(in_place_order()), Ordering::Relaxed);
    let slot = match kind {
        2 => 1,
        10 => 2,
        _ => 0,
    };
    let mut ranges = IN_PLACE_RANGES.lock().unwrap_or_else(|e| e.into_inner());
    ranges.entry(arguments >> 20).or_default()[slot] += 1;
}

/// With the frame line: indirect executions with arguments in place per
/// frame over `frames`, and the ranges most of them came from.
pub(crate) fn in_place_indirect_line(frames: f64) {
    let [all, alone] = [0, 1].map(|i| IN_PLACE_INDIRECT[i].swap(0, Ordering::Relaxed));
    if all == 0 {
        return;
    }
    let ranges = std::mem::take(&mut *IN_PLACE_RANGES.lock().unwrap_or_else(|e| e.into_inner()));
    let mut by: Vec<(u64, [u64; 3])> = ranges.into_iter().collect();
    by.sort_by_key(|(_, n)| std::cmp::Reverse(n.iter().sum::<u64>()));
    let top: Vec<String> = by
        .iter()
        .take(6)
        .map(|(mb, n)| format!("{:#x}+1MiB: {:.0} draws {:.0} dispatches {:.0} mesh", mb << 20, n[0] as f64 / frames, n[1] as f64 / frames, n[2] as f64 / frames))
        .collect();
    tracing::info!(
        "renderer port 1: indirect executions with arguments or count in place per frame: {:.0}, of them {:.0} clamped after every shader write before them (VICTORY_PORT_CONSTANTS_ORDER); from {} ranges of 1 MiB, the busiest: {}",
        all as f64 / frames,
        alone as f64 / frames,
        by.len(),
        top.join("; ")
    );
}

/// Whether indirect executions of one record are clamped in batches
/// (`crate::indirect::batch`; `VICTORY_INDIRECT_BATCH=0`: each on its own,
/// or in windows ([`windows`])).
///
/// A frame of gameplay has 4,809 indirect executions (a capture: 3,523 mesh
/// draws, 948 dispatches, 338 draws), and with the windows still 2,355
/// clamps: each a dispatch between two full waits, with the scratch buffer
/// moved twice. The replayed frame's 84.6 ms are 75.3 ms with the clamps in
/// 133 passes, and 77.7 ms in the 980 of this.
///
/// A batch is opened by the first execution after a point where arguments
/// may have changed, and all executions up to the next such point read
/// theirs from it, each exactly the record it asks for (windows guess which
/// are next, and clamp what they do not know). Arguments in buffers change
/// by dispatches and by draws whose shaders store to buffers; those end the
/// batch, so the record an execution reads is clamped after all that was
/// recorded before it, and the pass waits for all of it, exactly as the
/// clamp of its own did. Between two executions of a batch is no wait of
/// ours: there is nothing between them to wait for but draws that store to
/// no buffer.
///
/// `VICTORY_INDIRECT_BATCH=2`: a dispatch does not end the batch before the
/// title waits for it (a barrier, or a pipeline sync) or draws: what a
/// dispatch writes is not there for a later command without a wait, and
/// dispatches the title runs side by side (its tile classes, up to 92 at a
/// time) are not held up by waits of ours. Off: whether the title has ways
/// to wait that do not pass through its lists' methods is not known.
fn batches() -> u8 {
    static ON: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *ON.get_or_init(|| match std::env::var("VICTORY_INDIRECT_BATCH").as_deref() {
        Ok("0") => 0,
        Ok("2") => 2,
        _ => 1,
    })
}

/// The records clamped by the pass opened last ([`batches`]).
struct Batch {
    table: crate::indirect::batch::Table,
    scratch: ID3D12Resource,
    /// Dispatches since, which may have written arguments
    /// (`VICTORY_INDIRECT_BATCH=2`).
    wrote: bool,
}

/// The host copies arguments were read from last: what a batch opens with,
/// as the executions after the first may read theirs from another one.
static ARGUMENT_COPIES: std::sync::Mutex<Vec<std::sync::Weak<crate::shadow::Shadow>>> = std::sync::Mutex::new(Vec::new());

/// [`ARGUMENT_COPIES`] that live, and `first` put in front of them.
fn argument_copies(first: &std::sync::Arc<crate::shadow::Shadow>) -> Vec<(u64, ID3D12Resource)> {
    let mut copies = ARGUMENT_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let live: Vec<_> = copies.iter().filter_map(std::sync::Weak::upgrade).filter(|s| s.id() != first.id()).collect();
    *copies = std::iter::once(first)
        .chain(&live)
        .take(crate::indirect::batch::SOURCES)
        .map(std::sync::Arc::downgrade)
        .collect();
    live.iter().map(|s| (s.id(), s.buffer.clone())).collect()
}

/// A mesh dispatch run as compute, held in its list's run
/// ([`State::mesh_run_call`]) with what it binds: the title pipeline, its
/// graphics root arguments and heaps as they were at the call.
struct HeldMesh {
    pipeline: usize,
    graphics: Vec<Root>,
    heaps: [usize; 2],
    groups: HeldGroups,
    /// The stencil reference at the call: the run's draw sets it
    /// ([`State::set_stencil_ref`] leaves the host list alone in a run).
    stencil: Option<u32>,
    /// A call of a program whose groups went past a slice once
    /// (`crate::mesh_indirect::is_big`): its run gives every call
    /// `crate::mesh_indirect::big_slice` instead.
    big: bool,
    /// The slice of output the call gets with
    /// `crate::mesh_indirect::own_slices` (0: the run's).
    slice: u64,
}

/// Diagnostics, to price the parts of a held mesh run: bit 1 records each
/// call's conversion pass twice, bit 2 adds a wait for all work before it
/// at the end of every run (`VICTORY_MESH_TWICE`; 0 by default). What a run
/// takes more than without is what one more conversion, or one more wait,
/// costs.
#[cfg(feature = "diagnostics")]
fn mesh_twice() -> u32 {
    static BITS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *BITS.get_or_init(|| std::env::var("VICTORY_MESH_TWICE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

/// Whether a run of held mesh dispatches stays open across the title's
/// stencil reference, topology and index buffer (`VICTORY_MESH_RUN_KEEP`, on
/// by default; `0`: they end it, as before 2026-12-18). Each held call keeps
/// the stencil reference it was made with and its draw sets it; the run's
/// draws set their own topology and index buffer and give the title's
/// topology back after them. In the world the runs held ~15 calls, and 146 of
/// the 238 a frame ended at a stencil reference, 19 at a topology and 12 at an
/// index buffer (run seg-mim-k): three waits for the card each.
pub(crate) fn run_keeps_state() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_MESH_RUN_KEEP").map_or(true, |v| v.trim() != "0"))
}

/// The groups of a held mesh dispatch.
#[derive(Clone, Copy)]
enum HeldGroups {
    /// Known now.
    Direct(u32),
    /// One record on the card, at a host GPU address (records `stride`
    /// apart), and its count at another, if the title gives one. (`title`:
    /// the record's address in title memory.)
    Record {
        args: u64,
        stride: u32,
        count: Option<u64>,
        #[cfg(feature = "diagnostics")]
        title: u64,
    },
}

/// What one title list has set, and what its host list was last given.
#[derive(Default)]
pub(crate) struct State {
    /// Mesh dispatches run as compute, held while the title only sets
    /// pipelines, root arguments and heaps between them
    /// ([`State::mesh_run_call`]).
    mesh_run: Vec<HeldMesh>,
    pipeline: usize,
    /// View heap, sampler heap.
    heaps: [usize; 2],
    graphics: Vec<Root>,
    compute: Vec<Root>,
    vertex: [VertexView; 32],
    index: IndexView,
    /// Bound render target and depth resources, for their host states.
    targets: Vec<usize>,
    depth: usize,
    /// The host state the bound depth view needs ([`depth_state`]).
    depth_state: u32,
    /// The title's primitive topology (the host's may differ).
    topology: u32,
    /// What the title set that goes straight onto the host list, kept for
    /// the host list that continues this one after a cut ([`State::replay`]):
    /// whether a topology was set, the render target and depth handles, the
    /// viewports, the scissors, the blend factor and the stencil reference.
    topology_set: bool,
    target_handles: Vec<u64>,
    depth_handle: u64,
    targets_set: bool,
    /// The depth texture's size when only a depth target is bound (a shadow
    /// map), `(0, 0)` otherwise: [`State::far_shadow_mesh`] reads the
    /// cascade from where the viewport sits in it.
    depth_only_size: (u32, u32),
    /// The render target views and the depth view the host list has, once
    /// it has any ([`State::set_targets`]): per view the host texture (0:
    /// a null view) and what its descriptor says.
    host_targets: Option<(Vec<TargetKey>, Option<TargetKey>)>,
    viewports: Vec<D3D12_VIEWPORT>,
    scissors: Vec<RECT>,
    blend: Option<[f32; 4]>,
    stencil: Option<u32>,
    depth_bounds: Option<[f32; 2]>,
    /// The indirect records clamped last, if later draws may still read
    /// them ([`windows`]).
    window: Option<Window>,
    /// The records clamped in a batch, if later executions may still read
    /// them ([`batches`]).
    batch: Option<Batch>,
    /// The view whose buffer was copied for programs that read it as it was,
    /// since the title's last barrier ([`State::keep_earlier`]).
    earlier: Option<u64>,
    /// The user data bound last, of the last stage that has some (for the
    /// report of a removed device, `crate::host::indirects`).
    #[cfg(feature = "diagnostics")]
    user: Vec<u32>,
    /// The tables the last bind made afresh for a program the stand-in for
    /// the indirect light follows (`crate::ambient`): root parameter, bytes
    /// into the view heap.
    ambient_tables: Vec<(u8, u32)>,
    /// What the host list has: pipeline, root signature, heaps.
    host_pipeline: usize,
    /// Graphics, compute.
    host_roots: [usize; 2],
    host_heaps: [usize; 2],
    host_heaps_set: bool,
    /// Tables made afresh in this list: (table, slot count, contents) → first
    /// dynamic slot.
    fresh_tables: std::collections::HashMap<(u64, u32, u64), FreshTable, std::hash::BuildHasherDefault<crate::host::AddressHash>>,
    /// The dynamic slots the list holds: title heap, first, count; given
    /// back when the list has run, is reset or released.
    dynamic: Vec<(usize, u32, u32)>,
    /// Root SRVs bound as one-view tables in this list: (title heap, title
    /// address; 0 for none) → dynamic slot, and the host copy the slot
    /// shows: later draws of the list bring that one up to date, whatever
    /// copy the address would find by then (`shadow.rs` `tails`).
    root_srv_slots: std::collections::HashMap<(usize, u64), RootSlot>,
    /// Root UAVs bound as one-view tables in this list, likewise.
    root_uav_slots: std::collections::HashMap<(usize, u64), RootSlot>,
    /// The list ran and its dynamic slots were given back.
    tables_gone: bool,
    /// This recording, for [`crate::descriptor::host::HostHeap::make_listed`]
    /// (0: it has none yet).
    recording: u64,
    /// The copy of the title's constants the last table read
    /// ([`crate::shadow::held_near`]).
    near: crate::shadow::Near,
    /// Slots of a table being made, on their way to the list ([`crate::host::slots`]).
    named: Vec<crate::host::slots::Slot>,
    /// Of the title's slots draws of this recording read in place, those noted
    /// lately and the records they held, by the slot's lowest bits.
    noted: Vec<(u64, u64)>,
}

impl Drop for State {
    fn drop(&mut self) {
        for &(heap, first, n) in &self.dynamic {
            crate::descriptor::release_dynamic(heap, first, n);
        }
    }
}

impl State {
    /// The list's submission has run (submissions are waited for): the
    /// dynamic slots its tables were made in are given back, not kept
    /// until the title resets the list. A frame of the opening cutscene
    /// asks for 12,500 tables; held until the resets they ran the 131,072
    /// slots out, and up to 4,900 draws a frame went without their tables.
    /// shortcut: a list the title runs a second time without a reset then
    /// reads slots others may have taken (logged once).
    pub(crate) fn tables_done(&mut self) {
        if self.tables_gone && self.dynamic.is_empty() {
            return;
        }
        if self.tables_gone {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| tracing::warn!("a list ran again after its descriptor tables were given back"));
        }
        for (heap, first, n) in self.dynamic.drain(..) {
            crate::descriptor::release_dynamic(heap, first, n);
        }
        self.fresh_tables.clear();
        self.recording = 0;
        self.near = Default::default();
        self.root_srv_slots.clear();
        self.root_uav_slots.clear();
        self.tables_gone = true;
    }
}

/// An experiment on the title's scissor rectangles (`VICTORY_SCISSOR_TEST=full`):
/// they are all widened to the whole target. The title's room at
/// the start of the prologue lost its walls in five runs of seven, and in
/// those runs the player's body and the world outside were cut by one
/// rectangle around the window (run 85, frame 2046): one run with this on
/// says whether the walls are drawn and cut away by such a rectangle, or
/// not drawn at all. Off by default: a rectangle the title sets is part of
/// its picture.
fn scissor_test() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_SCISSOR_TEST").as_deref() == Ok("full"))
}

/// An experiment on mesh draws (`VICTORY_MESH_TEST`): 1 for `skip` (none
/// is issued), 2 for `scissor` (each runs its shaders but rasterises one
/// pixel), 0 otherwise. It tells a card hung by a mesh shader from one hung
/// by what the shader's triangles cover.
fn mesh_test() -> u8 {
    static ON: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *ON.get_or_init(|| match std::env::var("VICTORY_MESH_TEST").as_deref() {
        Ok("skip") => 1,
        Ok("scissor") => 2,
        _ => 0,
    })
}

/// `VICTORY_MESH_TEST=keep:<hex digits>[:<hex digits>]`: only the mesh
/// draws whose mesh shader's hash ends in one of the first digits (and
/// whose digit before it is one of the second, if given) are issued: a
/// search for the shaders that stop the card.
/// `VICTORY_SKIP_SHADOW_MESH`: the sun's shadow cascades whose mesh draws are
/// kept, the nearest ones (`State::far_shadow_mesh`); `None` (unset, `0`):
/// all of them. `1` keeps two, `keep=N` keeps N. A trade of picture for
/// card time, as `VICTORY_CROWD`: the far shadows of what mesh programs draw
/// (most of the scenery) go. Read once.
fn far_shadow_keep() -> Option<u32> {
    static KEEP: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *KEEP.get_or_init(|| {
        let v = std::env::var("VICTORY_SKIP_SHADOW_MESH").ok()?;
        let v = v.trim();
        let keep = match v {
            "" | "0" => None,
            "1" => Some(2),
            _ => v.strip_prefix("keep=").and_then(|n| n.parse().ok()),
        };
        if let Some(keep) = keep {
            tracing::info!(keep, "the sun's far shadow cascades drawn without mesh draws (VICTORY_SKIP_SHADOW_MESH)");
        }
        keep
    })
}

fn mesh_kept(pipeline: usize) -> bool {
    static KEEP: std::sync::OnceLock<Option<(String, String)>> = std::sync::OnceLock::new();
    let Some((last, before)) = KEEP.get_or_init(|| {
        let value = std::env::var("VICTORY_MESH_TEST").ok()?;
        let mut parts = value.strip_prefix("keep:")?.split(':');
        Some((parts.next()?.to_owned(), parts.next().unwrap_or("").to_owned()))
    }) else {
        return true;
    };
    let Some(p) = crate::pipeline::host_pipeline(pipeline as This) else {
        return true;
    };
    let Some(at) = p.name.find("mesh ") else {
        return true;
    };
    let hash = p.name[at + 5..].as_bytes();
    if hash.len() < 16 {
        return true;
    }
    last.as_bytes().contains(&hash[15]) && (before.is_empty() || before.as_bytes().contains(&hash[14]))
}

/// Draws recorded on the host GPU since the last frame line.
static DRAWN: AtomicU64 = AtomicU64::new(0);

/// Draws run on the host so far.
pub(crate) fn drawn() -> u64 {
    DRAWN.load(Ordering::Relaxed)
}

/// The draws traced since the last present (diagnostics builds, with
/// debug logging for this module): logged when the frame comes out black.
#[cfg(feature = "diagnostics")]
static FRAME: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The draws traced since the last call.
#[cfg(feature = "diagnostics")]
pub(crate) fn take_frame() -> Vec<String> {
    std::mem::take(&mut *FRAME.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The draws dropped since [`take_dropped`].
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) fn dropped_now() -> u64 {
    DROPPED.load(Ordering::Relaxed)
}

/// Draws, mesh dispatches and dispatches recorded but not run on the host
/// (no host pipeline) since the last call.
pub(crate) fn take_dropped() -> u64 {
    DROPPED.swap(0, Ordering::Relaxed)
}
/// A root SRV's dynamic slot in a list, and the host copy it shows.
type RootSlot = (u32, Option<std::sync::Arc<crate::shadow::Shadow>>);

/// Buffer views of the heap whose slot showed another host buffer than
/// the copy the pass brought up to date for them, since the start
/// (diagnostics; for the memory line). It stays 0 while the pass and the
/// slots agree; with `VICTORY_VIEW_EXTENT=0` it counts the views that were
/// read stale.
#[cfg(feature = "diagnostics")]
pub(crate) static HEAP_VIEWS_ELSEWHERE: AtomicU64 = AtomicU64::new(0);
/// Passes over the view heap's buffer views for shaders that pick them by
/// index ([`State::heap_buffers`]), and the microseconds they took.
pub(crate) static HEAP_BUFFER_PASSES: AtomicU64 = AtomicU64::new(0);
pub(crate) static HEAP_BUFFER_MICROS: AtomicU64 = AtomicU64::new(0);
/// Of the passes, nanoseconds since the last frame line: looking at slots,
/// the spans and refreshes of their copies, the texture side.
#[cfg(feature = "diagnostics")]
pub(crate) static HEAP_SPLIT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
/// Of "looking at slots", nanoseconds since the last frame line: the slots
/// listed, looked at on the threads, their ranges kept; then the slots
/// looked at, of them written since the last pass, and the passes.
#[cfg(feature = "diagnostics")]
pub(crate) static HEAP_LOOK: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Passes after which every buffer slot of the heap was looked at again.
const HEAP_ROUND: u64 = 16;

/// `VICTORY_HEAP_ROUND=64` (or 32): a slot that shows a view of a buffer is
/// looked at again for no write after 64 passes, not [`HEAP_ROUND`]; one that
/// shows nothing after 16 all the same. The 16 are from when the world ran at
/// 5 frames a second: 3.2 s, as 64 are at 20; and of 43,000 slots a pass
/// looked at 18,000 were looked at for no write, of which 99.7 % or more
/// showed what they had (`VICTORY_HEAP_AGAIN=1`, 2026-12-23). With 64 the
/// median frame took 0.99 ms (+-0.21) less (`ab73-k`). (A/B-able: 64 or the
/// number set, against 16.)
fn heap_round() -> u64 {
    static ROUND: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let asked = *ROUND.get_or_init(|| {
        let set = std::env::var("VICTORY_HEAP_ROUND").ok().and_then(|v| v.trim().parse().ok());
        set.filter(|n| matches!(n, 32 | 64)).unwrap_or(HEAP_ROUND)
    });
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_HEAP_ROUND") {
        return if !on { HEAP_ROUND } else if asked == HEAP_ROUND { 64 } else { asked };
    }
    asked
}

/// Whether the slots looked at again for no write are a part of them at
/// every pass, each slot at every sixteenth (`VICTORY_HEAP_SPREAD=0`: all of
/// them at every sixteenth pass, as before).
///
/// All at once was some 115 ms on a thread that records the frame, every
/// sixteenth frame (72,000 slots; run record-1: 11 ms a pass in the lines
/// without such a pass, 22 in those of ten frames with one). A slot is
/// looked at as often as before.
fn heap_spread() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_SPREAD").is_none_or(|v| v != "0"))
}

/// The host copy and range the buffer view of each of a heap's slots reads
/// ([`State::heap_buffers`]), by slot.
#[derive(Default)]
struct HeapRanges<T>(Vec<Option<(T, u64, u64)>>);

/// Whether the heap buffer pass runs once a frame for each view heap a list
/// binds, not once for all of them, and a list holds each heap's table of
/// strides by its own key (`VICTORY_SWEEP_PER_HEAP=1`, from codec-d/cool_fox
/// c64fc9b4; off by default).
fn sweep_per_heap() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SWEEP_PER_HEAP").is_some_and(|v| v == "1"))
}

/// What the heap buffer pass keeps of a view heap, on the heap
/// ([`crate::descriptor::host::HostHeap`]), so that a heap made where one was
/// let go starts afresh (codec-d/cool_fox c64fc9b4).
pub(crate) struct BufferSweep {
    passes: u64,
    ranges: HeapRanges<std::sync::Arc<crate::shadow::Shadow>>,
    // Last refresh frame and covered interval for throttled, unwatched copies.
    unwatched: std::collections::HashMap<u64, (u64, u64, u64)>,
}

impl Default for BufferSweep {
    fn default() -> Self {
        Self { passes: 0, ranges: HeapRanges(Vec::new()), unwatched: Default::default() }
    }
}

/// `VICTORY_HEAP_PASS_WIDE=1`: the threads that look at the heap's slots
/// also keep what the slots show and join the spans of their copies, each for
/// slots of its own, in place of one thread after the looking (of 32 ms a
/// pass 11 were that: `mov67-k`, 2026-12-22), and a slot both written and due
/// is looked at once. The frame's lists wait for the pass: without it on
/// three frames of four the median frame took 3.4 ms less (`ab68-k`).
/// (A/B-able.)
fn heap_pass_wide() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_HEAP_PASS_WIDE") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_PASS_WIDE").is_some_and(|v| v == "1"))
}

/// A host copy and the span of title memory views of it cover.
type Span<T> = (std::sync::Arc<T>, u64, u64);
/// Per host copy (by address), its span.
type Spans<T> = crate::host::ByCopy<Span<T>>;
type SpansOf = Spans<crate::shadow::Shadow>;

/// `ranges` joined into `spans`, one per copy; how many there were.
fn join_spans<'a, T: 'a>(spans: &mut Spans<T>, ranges: impl Iterator<Item = &'a Span<T>>) -> u32 {
    let mut views = 0;
    for (shadow, from, to) in ranges {
        views += 1;
        let key = std::sync::Arc::as_ptr(shadow) as usize;
        let span = spans.entry(key).or_insert_with(|| (shadow.clone(), *from, *to));
        span.1 = span.1.min(*from);
        span.2 = span.2.max(*to);
    }
    views
}

/// What a slot shows ([`HeapRanges`]), and whether by an unordered view.
type Shown<T> = Option<(Span<T>, bool)>;

impl<T: Send + Sync> HeapRanges<std::sync::Arc<T>> {
    /// Looks at `slots` with `look` on the threads for it, having forgotten
    /// those of a part of so many (`forget`; at most 64); what they show is kept.
    /// The span of each copy, of how many views, and the ranges that
    /// unordered views among `slots` show. `after` is called after each piece.
    fn look_wide(
        &mut self,
        slots: &[u32],
        forget: Option<(usize, usize)>,
        look: &(dyn Fn(u32) -> Shown<T> + Sync),
        after: &(dyn Fn() + Sync),
    ) -> (Spans<T>, u32, Vec<Span<T>>) {
        // (Whole words of `asked` and whole rounds of parts.)
        const PIECE: usize = 2048;
        const { assert!(PIECE.is_multiple_of(64)) };
        let most = slots.iter().max().map_or(0, |&m| m as usize + 1).max(self.0.len());
        self.0.resize_with(most, || None);
        let mut asked = vec![0u64; most.div_ceil(64)];
        for &slot in slots {
            asked[slot as usize / 64] |= 1 << (slot % 64);
        }
        struct Piece<'a, T> {
            slots: &'a mut [Option<Span<T>>],
            spans: Spans<T>,
            views: u32,
            unordered: Vec<Span<T>>,
        }
        let pieces: Vec<std::sync::Mutex<Piece<T>>> = self
            .0
            .chunks_mut(PIECE)
            .map(|slots| std::sync::Mutex::new(Piece { slots, spans: Default::default(), views: 0, unordered: Vec::new() }))
            .collect();
        crate::land::each_view(false, pieces.len(), &|n| {
            let mut piece = pieces[n].lock().unwrap_or_else(|e| e.into_inner());
            let Piece { slots, spans, views, unordered } = &mut *piece;
            if let Some((part, parts)) = forget {
                slots.iter_mut().skip(part).step_by(parts).for_each(|r| *r = None);
            }
            for (word, &bits) in asked[n * PIECE / 64..].iter().take(PIECE / 64).enumerate() {
                let mut bits = bits;
                while bits != 0 {
                    let at = word * 64 + bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    slots[at] = look((n * PIECE + at) as u32).map(|(range, written)| {
                        if written {
                            unordered.push(range.clone());
                        }
                        range
                    });
                }
            }
            *views = join_spans(spans, slots.iter().flatten());
            after();
        });
        let (mut spans, mut views, mut unordered) = (Spans::default(), 0, Vec::new());
        for piece in pieces {
            let piece = piece.into_inner().unwrap_or_else(|e| e.into_inner());
            views += piece.views;
            unordered.extend(piece.unordered);
            if spans.is_empty() {
                spans = piece.spans;
            } else {
                join_spans(&mut spans, piece.spans.values());
            }
        }
        (spans, views, unordered)
    }
}

impl<T> HeapRanges<T> {
    fn set(&mut self, slot: u32, range: Option<(T, u64, u64)>) {
        let slot = slot as usize;
        if range.is_none() && slot >= self.0.len() {
            return;
        }
        if slot >= self.0.len() {
            self.0.resize_with(slot + 1, || None);
        }
        self.0[slot] = range;
    }

    /// Forgets the slots of one of `parts` parts
    /// (`HostHeap::buffer_slots_of`).
    fn forget_part(&mut self, part: u32, parts: u32) {
        self.0.iter_mut().skip(part as usize).step_by(parts as usize).for_each(|r| *r = None);
    }

    /// What each slot of a part shows.
    #[cfg(feature = "diagnostics")]
    fn of_part(&self, part: u32, parts: u32) -> Vec<Option<(usize, u64)>>
    where
        T: std::ops::Deref,
    {
        let of = |r: &Option<(T, u64, u64)>| r.as_ref().map(|(copy, from, _)| (std::ptr::from_ref::<T::Target>(&**copy).cast::<()>() as usize, *from));
        self.0.iter().skip(part as usize).step_by(parts as usize).map(of).collect()
    }

    fn ranges(&self) -> impl Iterator<Item = &(T, u64, u64)> {
        self.0.iter().flatten()
    }
}

#[cfg(test)]
mod heap_range_tests {
    use super::{HEAP_ROUND, HeapRanges};

    /// Round by round every slot is looked at again once, whatever was
    /// written between, and what a slot holds is what was found last.
    #[test]
    fn every_slot_is_looked_at_again_in_a_round() {
        const SLOTS: u32 = 1000;
        let mut ranges = HeapRanges(Vec::new());
        ranges.set(7, None);
        assert_eq!(ranges.ranges().count(), 0);
        for slot in (0..SLOTS).step_by(3) {
            ranges.set(slot, Some(((), 0, 1)));
        }
        let parts = HEAP_ROUND as u32;
        for pass in 1..=HEAP_ROUND {
            let part = (pass % HEAP_ROUND) as u32;
            ranges.forget_part(part, parts);
            for slot in (0..SLOTS).step_by(3).filter(|slot| slot % parts == part) {
                assert!(ranges.0[slot as usize].is_none(), "slot {slot} not forgotten");
                ranges.set(slot, Some(((), pass, pass)));
            }
            assert_eq!(ranges.ranges().count(), SLOTS.div_ceil(3) as usize);
        }
        assert!(ranges.ranges().all(|r| r.1 != 0), "a slot not looked at in a round");
        ranges.set(3, None);
        assert_eq!(ranges.ranges().count(), SLOTS.div_ceil(3) as usize - 1);
    }

    /// Looked at on several threads, the slots hold and their copies span
    /// what they do slot by slot, with slots named twice and past the end.
    #[test]
    fn slots_looked_at_wide_are_as_one_by_one() {
        use std::sync::Arc;
        let copies: Vec<Arc<u64>> = (0..37).map(Arc::new).collect();
        let shows = |round: u64, slot: u32| {
            let of = u64::from(slot).wrapping_mul(0x9e37_79b9_7f4a_7c15 ^ round) >> 7;
            let from = of % 100_000;
            (of % 3 != 0).then(|| ((copies[of as usize % 37].clone(), from, from + 16), of % 5 == 0))
        };
        let (mut wide, mut plain) = (HeapRanges(Vec::new()), HeapRanges(Vec::new()));
        for round in 0..20u64 {
            let mut slots: Vec<u32> = (0..3000).map(|i| (i * 7 + round as u32 * 13) % (5000 + round as u32 * 400)).collect();
            let part = (round % HEAP_ROUND) as usize;
            slots.extend((0..5000u32).filter(|s| *s as usize % HEAP_ROUND as usize == part));
            let after = std::sync::atomic::AtomicUsize::new(0);
            let (spans, views, unordered) = wide.look_wide(&slots, Some((part, HEAP_ROUND as usize)), &|s| shows(round, s), &|| {
                after.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            assert!(after.into_inner() > 1);
            plain.forget_part(part as u32, HEAP_ROUND as u32);
            let mut written = std::collections::BTreeSet::new();
            for &slot in &slots {
                let shown = shows(round, slot);
                if let Some(((copy, from, _), true)) = &shown {
                    written.insert((**copy, *from));
                }
                plain.set(slot, shown.map(|(range, _)| range));
            }
            let mut expected = super::Spans::default();
            assert_eq!(super::join_spans(&mut expected, plain.ranges()), views);
            let sorted = |spans: &super::Spans<u64>| {
                let mut all: Vec<_> = spans.values().map(|(c, from, to)| (**c, *from, *to)).collect();
                all.sort_unstable();
                all
            };
            assert_eq!(sorted(&expected), sorted(&spans));
            assert_eq!(written, unordered.iter().map(|(c, from, _)| (**c, *from)).collect());
            assert!(plain.0.iter().map(|r| r.as_ref().map(|r| (*r.0, r.1))).eq(
                wide.0.iter().take(plain.0.len()).map(|r| r.as_ref().map(|r| (*r.0, r.1)))
            ));
        }
    }

    /// The spans of 4,400 copies from the ranges of 72,000 slots, as a pass
    /// makes them, by slot and from the table they were in. Run with
    /// `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn spans_of_a_pass() {
        use std::collections::HashMap;
        use std::sync::Arc;
        let copies: Vec<Arc<u64>> = (0..4400).map(Arc::new).collect();
        let (mut table, mut slots) = (HashMap::new(), HeapRanges(Vec::new()));
        for slot in 0..72_000u32 {
            let copy = &copies[slot as usize * 7919 % 4400];
            table.insert(slot, (copy.clone(), u64::from(slot), u64::from(slot) + 64));
            slots.set(slot, Some((copy.clone(), u64::from(slot), u64::from(slot) + 64)));
        }
        fn join<S: std::hash::BuildHasher + Default>(ranges: &mut dyn Iterator<Item = &(Arc<u64>, u64, u64)>) -> usize {
            let mut spans: HashMap<usize, (Arc<u64>, u64, u64), S> = HashMap::default();
            for (copy, from, to) in ranges {
                let span = spans.entry(Arc::as_ptr(copy) as usize).or_insert_with(|| (copy.clone(), *from, *to));
                span.1 = span.1.min(*from);
                span.2 = span.2.max(*to);
            }
            spans.len()
        }
        let best = |f: &mut dyn FnMut() -> usize| {
            (0..30)
                .map(|_| {
                    let t = std::time::Instant::now();
                    assert_eq!(f(), 4400);
                    t.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::MAX, f64::min)
        };
        println!(
            "{:.2} ms from the table, {:.2} ms by slot",
            best(&mut || join::<std::hash::RandomState>(&mut table.values())),
            best(&mut || join::<std::hash::BuildHasherDefault<crate::host::AddressHash>>(&mut slots.ranges())),
        );
    }
}

/// Textures brought up to date for shaders that pick them by index
/// ([`State::heap_textures`]), the bytes of their memory, and the slots
/// still waiting.
pub(crate) static HEAP_TEXTURES: AtomicU64 = AtomicU64::new(0);
pub(crate) static HEAP_TEXTURE_BYTES: AtomicU64 = AtomicU64::new(0);
pub(crate) static HEAP_TEXTURES_WAITING: AtomicU64 = AtomicU64::new(0);
/// Passes that made no texture because the card had no room
/// (`crate::resource::room`), for the memory line.
pub(crate) static HEAP_TEXTURES_FULL: AtomicU64 = AtomicU64::new(0);

/// Textures a pass makes from their small levels for want of room at most
/// (`crate::resource::make_small`; 256 KiB each at most by default).
const SMALL_PER_PASS: u32 = 512;

/// Bytes (whole console layouts) of textures made small that a pass with room
/// lets grow to their levels at most (`crate::resource::grow_small`).
const GROW_PER_PASS: u64 = 64 << 20;
/// Free bytes of the texture pool kept when copies made small grow there with
/// the card short of room (`grow_small`).
const GROW_KEEP_FREE: u64 = 512 << 20;

/// Frames after a whole upload of a texture picked by index at which its
/// memory is looked at again, each counted from the look before.
const RECHECK_FRAMES: [u64; 5] = [4, 12, 40, 120, 400];

/// Looks at uploaded textures picked by index that found the memory as it
/// was, and that found it changed (uploaded again), since the start.
pub(crate) static HEAP_TEXTURES_RECHECKED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// Uploads of textures already on the card made while it had no room for
/// new ones, since the start.
pub(crate) static HEAP_TEXTURES_REUPLOADED_FULL: AtomicU64 = AtomicU64::new(0);

/// Whether a pass over the textures picked by index on a full card holds
/// back the slots that need a new host copy (`VICTORY_FULL_CARD_PASS=0`:
/// no, as before: they stay due, each pass looks at the same ones again
/// and stops at the 257th). Held back, such a slot is looked at again
/// after about four seconds or as soon as the card has room, and the pass
/// goes on to the slots behind it: the ones whose host copy exists and
/// only wants bringing up to date, and the ones whose memory went (letting
/// their host copies go is what makes room). What is uploaded while the
/// card has room is the same either way.
fn full_card_pass() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_FULL_CARD_PASS").is_none_or(|v| v != "0"))
}

/// Whether a texture that has its host copy is still brought up to date
/// while the card has no room for new ones (`VICTORY_REUPLOAD_WHEN_FULL=0`:
/// no).
fn reupload_when_full() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_REUPLOAD_WHEN_FULL").is_none_or(|v| v != "0"))
}

/// Whether textures picked by index are looked at again after their upload
/// (`VICTORY_HEAP_RECHECK=0`: no).
fn heap_recheck() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_RECHECK").is_none_or(|v| v != "0"))
}
/// Times a placed texture's slot was passed over because its memory is not
/// mapped.
pub(crate) static HEAP_TEXTURES_SAME: AtomicU64 = AtomicU64::new(0);
pub(crate) static HEAP_TEXTURES_AWAY: AtomicU64 = AtomicU64::new(0);
/// Slots the pass found up to date already: their texture is uploaded by
/// the draws that read it through a table (it has a staging buffer).
pub(crate) static HEAP_TEXTURES_TABLED: AtomicU64 = AtomicU64::new(0);
/// The queue of textures picked by index at the last pass
/// (`TextureQueue::census`): slots in it, due, waiting for their memory,
/// uploaded in part, and the frames the oldest due one has waited.
pub(crate) static HEAP_TEXTURES_QUEUE: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
/// Since the start: looks at a slot uploaded in part that found no more of
/// its memory mapped; uploads of textures not all mapped; and of those,
/// the ones whose first page was not there (asked by the first page alone,
/// as before, they counted as not there at all).
pub(crate) static HEAP_TEXTURES_PARTLY: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// Marks the last traced draw as not run on the host.
#[cfg(feature = "diagnostics")]
fn dropped(pipeline: usize) {
    crate::pipeline::note_drop(pipeline as This);
    if let Some(last) = FRAME.lock().unwrap_or_else(|e| e.into_inner()).last_mut() {
        last.push_str(" DROPPED");
    }
}

/// Dispatches run on the host so far.
static DISPATCHED: AtomicU64 = AtomicU64::new(0);

pub(crate) fn dispatched() -> u64 {
    DISPATCHED.load(Ordering::Relaxed)
}

/// What a render target or depth view of the host is made from: the host
/// texture, and [`crate::descriptor::RtvRecord::key`].
type TargetKey = (usize, (usize, [u32; 7]));

/// The host address of a root view: its buffer's host copy, or for a
/// constant buffer not 256-byte aligned there (the console needs 16) a
/// copy in upload memory.
/// shortcut: a root view has no size; constant buffers are taken as 64 KiB
/// (cut at their buffer's end), other views as all that is left of their
/// buffer. (They were taken as 1 MiB: 1,452 of the 2,021 mesh vertex
/// streams of a cutscene frame reach further, and what lay past the first
/// megabyte was never brought up to date - meshes without bodies, exploded
/// triangles. `VICTORY_ROOT_VIEW_MB` sets a limit again.)
fn root_view(list: &HostList, address: u64, srv: bool) -> Option<u64> {
    static LIMIT: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let limit = *LIMIT.get_or_init(|| {
        std::env::var("VICTORY_ROOT_VIEW_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(u64::MAX, |mb| mb << 20)
    });
    let shadow = crate::shadow::find(address, 1);
    #[cfg(feature = "diagnostics")]
    note_end(srv, address, shadow.as_deref());
    let shadow = shadow?;
    let len = shadow
        .left(address)
        .min(if srv { limit } else { 1 << 16 });
    let gpu = shadow.gpu(address);
    if srv || gpu % 256 == 0 {
        shadow.refresh(list, address, len);
        #[cfg(feature = "diagnostics")]
        crate::book::root(gpu, len);
        return Some(gpu);
    }
    list.fill_scratch(address as *const u8, len)
}

/// Tells `crate::rootends` of a root view at `address`, bound to `copy`.
#[cfg(feature = "diagnostics")]
fn note_end(srv: bool, address: u64, copy: Option<&crate::shadow::Shadow>) {
    if crate::rootends::on() {
        let window = || crate::shadow::in_buffer(address, 1).is_none();
        crate::rootends::note(srv, address, copy.map(|c| (c.left(address), window())));
    }
}

macro_rules! once {
    ($($arg:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::warn!($($arg)*));
    }};
}

impl TableGroup {
    /// Whether the table holds, where the shader moves halves as unsigned integers, a 16-bit
    /// float or signed buffer view: it is made afresh with that view's unsigned twin
    /// (`crate::descriptor::halves`), and the title's own slot keeps the title's format for the
    /// shaders that read it as floats.
    fn halves_shown(&self, table: u64) -> bool {
        let mut shown = false;
        for &k in &self.half {
            let Some(view) = crate::descriptor::view(table + u64::from(k) * 32) else {
                continue;
            };
            if crate::descriptor::halves::half_view(&view).is_some() {
                shown = true;
            } else if let Some(format) = crate::descriptor::halves::half_inexact(&view) {
                once!(
                    format,
                    "a shader moves a buffer's 16-bit channels as integers through a view whose values the console converts: they are read and written unconverted"
                );
            }
        }
        shown
    }

    /// The view shown in place of the title's at descriptor `k` of the table, if it is another.
    fn halved(&self, table: u64, k: u32) -> Option<View> {
        if !self.half.contains(&k) {
            return None;
        }
        crate::descriptor::halves::half_view(&crate::descriptor::view(table + u64::from(k) * 32)?)
    }
}

fn set(roots: &mut Vec<Root>, slot: u32, root: Root) {
    let slot = slot as usize;
    if roots.len() <= slot {
        roots.resize(slot + 1, Root::None);
    }
    roots[slot] = root;
}

/// Diagnostics (`VICTORY_HEAP_AGAIN=1`): one pass in sixteen, whether a look at
/// a slot for no write finds another thing than the last look did, which is
/// what [`heap_round`] puts off.
#[cfg(feature = "diagnostics")]
fn again_counted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_AGAIN").is_some_and(|v| v == "1"))
}

/// The part looked at again, of how many, the copy (by address) and place each
/// of its slots showed, and the slots written.
#[cfg(feature = "diagnostics")]
type Counted = (u32, u32, Vec<Option<(usize, u64)>>, std::collections::HashSet<u32>);

/// [`again_counted`]: `index`, whose record in title memory is `record`, shows
/// `range` now; compared if `counted`.
#[cfg(feature = "diagnostics")]
fn looked_again(
    counted: Option<&Counted>,
    index: u32,
    record: u64,
    range: Option<&(std::sync::Arc<crate::shadow::Shadow>, u64, u64)>,
) {
    // The record each slot had when last looked at.
    static RECORDS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
    // Looked at for no write; alike; and by whether the record is the same:
    // shown for the first time, no longer, another copy or place.
    static FOUND: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
    let same = {
        let mut records = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        if records.len() <= index as usize {
            records.resize(index as usize + 1, 0);
        }
        std::mem::replace(&mut records[index as usize], record) == record
    };
    let Some((part, parts, before, written)) = counted else {
        return;
    };
    if index % parts != *part || written.contains(&index) {
        return;
    }
    let was = before.get((index / parts) as usize).copied().flatten();
    let now = range.map(|(shadow, from, _)| (std::sync::Arc::as_ptr(shadow) as usize, *from));
    let kind = match (was, now) {
        (was, now) if was == now => 1,
        (None, Some(_)) => 2,
        (Some(_), None) => 4,
        _ => 6,
    };
    FOUND[if kind == 1 { 1 } else { kind + usize::from(!same) }].fetch_add(1, Ordering::Relaxed);
    if FOUND[0].fetch_add(1, Ordering::Relaxed) % 100_000 == 99_999 {
        let n: Vec<u64> = FOUND.iter().map(|n| n.swap(0, Ordering::Relaxed)).collect();
        tracing::info!(
            "heap slots looked at again for no write (VICTORY_HEAP_AGAIN), {}: {} as before; of the same record {} showing for the first time, {} no longer, {} another copy; of another {}, {}, {}",
            n[0], n[1], n[2], n[4], n[6], n[3], n[5], n[7]
        );
    }
}

/// Diagnostics (`VICTORY_AB` naming `what`): whether this frame goes without
/// a part of the pass over the heap, which every fourth has. What a frame
/// gains by it is at most what the pass costs it.
fn heap_pass_left(what: &str, frame: u64) -> bool {
    #[cfg(feature = "diagnostics")]
    return !frame.is_multiple_of(4) && crate::ab::pick(what) == Some(true);
    #[cfg(not(feature = "diagnostics"))]
    {
        let _ = (what, frame);
        false
    }
}

/// What the last pass found, for the frames without one ([`heap_pass_left`]).
static LAST_FOUND: std::sync::Mutex<Vec<crate::host::aside::Refresh>> = std::sync::Mutex::new(Vec::new());

#[allow(clippy::ptr_arg)] // (`Option::inspect` hands the vector.)
fn keep_found(found: &Vec<crate::host::aside::Refresh>) {
    #[cfg(feature = "diagnostics")]
    if crate::ab::bit("VICTORY_HEAP_VIEWS_4TH").is_some() {
        LAST_FOUND.lock().unwrap_or_else(|e| e.into_inner()).clone_from(found);
    }
    let _ = found;
}

/// The pass over the buffer views of `heap` that shaders pick by index
/// ([`State::heap_buffers`]): their host slots are made, and the host copies
/// they show are to be refreshed.
fn heap_buffer_pass(heap: &crate::descriptor::Heap, host: &crate::descriptor::host::HostHeap, frame: u64) -> Vec<crate::host::aside::Refresh> {
    let started = std::time::Instant::now();
    // Per host heap: the host copy and range each slot's buffer view
    // reads, kept from pass to pass. Only the slots written since the
    // last pass are looked at again (83,000 slots a pass otherwise, 0.1 s
    // at best); all of them every 16 passes, because a view of a
    // released resource goes stale without a write, and a slot written
    // before its memory had a host copy is only made then.
    let mut kept = host.buffer_sweep.lock().unwrap_or_else(|e| e.into_inner());
    let BufferSweep { passes, ranges, unwatched } = &mut *kept;
    let changed = host.buffer_changes();
    #[cfg(feature = "diagnostics")]
    let changed_count = changed.len() as u64;
    let all = *passes == 0 || (*passes % HEAP_ROUND == 0 && !heap_spread());
    let wide = heap_pass_wide();
    // The part of the slots forgotten before they are looked at (`wide`).
    let mut forget = None;
    #[cfg(feature = "diagnostics")]
    let mut counted: Option<Counted> = None;
    let slots = if all {
        ranges.0.clear();
        host.buffer_slots()
    } else if heap_spread() {
        // The written ones, and this pass's part of the others.
        let round = heap_round();
        let (part, parts) = ((*passes % round) as u32, round as u32);
        if wide {
            forget = Some((part as usize, parts as usize));
        } else {
            #[cfg(feature = "diagnostics")]
            if again_counted() && *passes % 16 == 5 {
                counted = Some((part, parts, ranges.of_part(part, parts), changed.iter().copied().collect()));
            }
            ranges.forget_part(part, parts);
        }
        // (Those that show nothing every [`HEAP_ROUND`] passes as ever: one
        // written before its memory had a host copy shows it from then on.)
        let mut slots = host.buffer_slots_of::<{ HEAP_ROUND as u32 }>(part % HEAP_ROUND as u32);
        if round > HEAP_ROUND {
            slots.retain(|&slot| slot % parts == part || ranges.0.get(slot as usize).is_none_or(Option::is_none));
        }
        slots.extend(changed);
        slots
    } else {
        changed
    };
    *passes += 1;
    #[cfg(feature = "diagnostics")]
    let listed = std::time::Instant::now();
    // Whether the device was there before the pass: a view that removes
    // it is named below.
    static GONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let alive = !GONE.load(Ordering::Relaxed) && crate::descriptor::host::device_removed().is_none();
    let mut unordered = Vec::new();
    /// The title's heap, for the threads that look.
    struct Shared<'a>(&'a crate::descriptor::Heap);
    // SAFETY: a heap is free-threaded (its methods are called by any thread of
    // the title's), and it lives until all of them have looked.
    unsafe impl Sync for Shared<'_> {}
    impl Shared<'_> {
        fn handle(&self, index: u32) -> Option<u64> {
            self.0.handle(index)
        }
    }
    let heap = Shared(heap);
    // What a slot of the title's shows: its copy and range, and whether it is
    // an unordered view.
    let look = |index: u32| {
        // A draw's table's: the draw brings what it reads up to date.
        if host.copied_tabled(index, frame) {
            return None;
        }
        let view = host.mirror(index, heap.handle(index)?, true)?;
        // The copy the slot shows (`buffer_copy`), not the one the
        // view's range alone would find.
        let (shadow, address, len) = crate::descriptor::host::buffer_copy(&view)?;
        // (Of one slot in 64 a pass: asked of each, it was 1.5 % of the
        // process's CPU, `prof76-k`.)
        #[cfg(feature = "diagnostics")]
        if u64::from(index % 64) == frame % 64 && host.on(index, &shadow.buffer) == Some(false) {
            HEAP_VIEWS_ELSEWHERE.fetch_add(1, Ordering::Relaxed);
        }
        let written = crate::picked::on() && view_kind(&view) == Some(ResourceType::Uav);
        Some(((shadow, address, address + len), written))
    };
    // Per host copy, the span its picked views cover, if made with the looks.
    let mut joined: Option<(SpansOf, u32)> = None;
    if wide {
        let (spans, views, written) = ranges.look_wide(&slots, forget, &look, &|| {
            if alive && let Some(why) = crate::descriptor::host::device_removed() && !GONE.swap(true, Ordering::Relaxed) {
                tracing::error!(why, "the host device went while buffer views of the heap were made (VICTORY_HEAP_PASS_WIDE)");
                crate::host::log_removal_context();
            }
        });
        unordered = written;
        joined = Some((spans, views));
    }
    #[cfg(feature = "diagnostics")]
    let slots_looked = slots.len();
    let slots = if wide { Vec::new() } else { slots };
    // Some slots at a time, on several threads.
    const AT_A_TIME: usize = 256;
    let parts: Vec<&[u32]> = slots.chunks(AT_A_TIME).collect();
    let found: Vec<std::sync::OnceLock<Vec<_>>> = parts.iter().map(|_| Default::default()).collect();
    crate::land::each_view(false, parts.len(), &|n| {
        let looked: Vec<_> = parts[n].iter().map(|&index| (index, look(index))).collect();
        // (After each piece while the device lives: a cheap query.)
        if alive
            && let Some(why) = crate::descriptor::host::device_removed()
            && !GONE.swap(true, Ordering::Relaxed)
        {
            let last: Vec<String> = parts[n]
                .iter()
                .filter_map(|&i| crate::descriptor::view(heap.handle(i)?).map(|v| format!("{i}: {v:?}")))
                .map(|s| s.chars().take(200).collect())
                .collect();
            tracing::error!(why, "the host device went while buffer views of the heap were made; perhaps one of: {last:#?}");
            crate::host::log_removal_context();
        }
        let _ = found[n].set(looked);
    });
    #[cfg(feature = "diagnostics")]
    let viewed = std::time::Instant::now();
    for (index, shows) in found.into_iter().filter_map(std::sync::OnceLock::into_inner).flatten() {
        let range = shows.map(|(range, written)| {
            if written {
                unordered.push(range.clone());
            }
            range
        });
        #[cfg(feature = "diagnostics")]
        if again_counted() && host.tabled_stamp(index) == 0 {
            // SAFETY: a descriptor slot of the title's heap.
            let record = heap.handle(index).map_or([0; 3], |at| unsafe { (at as *const [u32; 3]).read_unaligned() });
            let record = u64::from(record[2]) << 32 | u64::from(record[1]);
            looked_again(counted.as_ref(), index, record, range.as_ref());
        }
        ranges.set(index, range);
    }
    if crate::picked::on() {
        crate::picked::shown(unordered, all);
    }
    #[cfg(feature = "diagnostics")]
    let looked = std::time::Instant::now();
    #[cfg(feature = "diagnostics")]
    for (sum, n) in HEAP_LOOK.iter().zip([
        (listed - started).as_nanos() as u64,
        (viewed - listed).as_nanos() as u64,
        (looked - viewed).as_nanos() as u64,
        slots_looked as u64,
        changed_count,
        1,
    ]) {
        sum.fetch_add(n, Ordering::Relaxed);
    }
    // Per host copy, the span its picked views cover.
    let (spans, views) = joined.unwrap_or_else(|| {
        let mut spans = SpansOf::default();
        let views = join_spans(&mut spans, ranges.ranges());
        (spans, views)
    });
    let bytes: u64 = spans.values().map(|s| s.2 - s.1).sum();
    // Memory that is not write-watched is copied whole by every refresh.
    // It was once refreshed only every 120 frames (unmapped pages read
    // one by one cost 14 GB a frame in run 11, before they were
    // remembered): streamed geometry then drew from stale buffers, and
    // the garbage ended runs (the card stopped answering 14-90 frames
    // into the opening cutscene; with every frame it ran on). The pass
    // costs some 30 ms a frame this way.
    static EVERY: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    let every = *EVERY.get_or_init(|| {
        std::env::var("VICTORY_UNWATCHED_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(1)
    });
    let mut found = Vec::with_capacity(spans.len());
    let mut next_unwatched = std::collections::HashMap::new();
    for (shadow, from, to) in spans.values() {
        if every > 1 && shadow.unwatched() {
            let id = shadow.id();
            if let Some(&(last, low, high)) = unwatched.get(&id)
                && frame >= last && frame - last < every && low <= *from && *to <= high
            {
                next_unwatched.insert(id, (last, low, high));
                continue;
            }
            next_unwatched.insert(id, (frame, *from, *to));
        }
        found.push((shadow.clone(), *from, (*to).min(*from + shadow.left(*from))));
    }
    *unwatched = next_unwatched;
    drop(kept);
    #[cfg(feature = "diagnostics")]
    let refreshed = std::time::Instant::now();
    crate::watch::look_at_holes();
    #[cfg(feature = "diagnostics")]
    for (sum, time) in HEAP_SPLIT.iter().zip([looked - started, refreshed - looked]) {
        sum.fetch_add(time.as_nanos() as u64, Ordering::Relaxed);
    }
    static LOGGED: AtomicU64 = AtomicU64::new(0);
    // The first pass and every growth of the set by half.
    let seen = LOGGED.load(Ordering::Relaxed);
    if u64::from(views) > seen + seen / 2 {
        LOGGED.store(u64::from(views), Ordering::Relaxed);
        tracing::info!(
            slots = slots.len(),
            views,
            copies = spans.len(),
            mb = bytes >> 20,
            ms = started.elapsed().as_millis(),
            "buffer views of the heap made ready for shaders that pick them by index"
        );
    }
    found
}

impl State {
    pub(crate) fn reset(&mut self, pipeline: This) {
        *self = State::default();
        self.pipeline = pipeline as usize;
    }

    /// The title's topology; console-only ones become host lists (see
    /// [`crate::primitive`]).
    pub(crate) fn set_topology(&mut self, list: &HostList, topology: u32) {
        self.topology = topology;
        self.topology_set = true;
        let host = match topology {
            RECTANGLES => 4,
            TRIANGLE_FAN | LINE_LOOP | QUADS | QUAD_STRIP => {
                once!(topology, "console topology drawn as a triangle list");
                4
            }
            t => t,
        };
        // SAFETY: an open list.
        unsafe {
            list.list
                .IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(host as i32))
        };
    }

    pub(crate) fn set_pipeline(&mut self, pipeline: This) {
        self.pipeline = pipeline as usize;
    }

    /// A host compute library bound its own pipeline, root signature and heaps.
    pub(crate) fn external_compute(&mut self) {
        self.host_pipeline = 0;
        self.host_roots = [0; 2];
        self.host_heaps = [usize::MAX; 2];
        self.host_heaps_set = false;
    }

    pub(crate) fn set_heaps(&mut self, heaps: &[This]) {
        self.heaps = [0; 2];
        for &h in heaps {
            if !h.is_null() {
                let samplers = crate::descriptor::heap(h).samplers();
                self.heaps[usize::from(samplers)] = h as usize;
            }
        }
    }

    fn roots(&mut self, compute: bool) -> &mut Vec<Root> {
        if compute {
            &mut self.compute
        } else {
            &mut self.graphics
        }
    }

    pub(crate) fn set_table(&mut self, compute: bool, slot: u32, handle: u64) {
        set(self.roots(compute), slot, Root::Table(handle));
    }

    pub(crate) fn set_view(&mut self, compute: bool, slot: u32, address: u64) {
        set(self.roots(compute), slot, Root::View(address));
    }

    pub(crate) fn set_constants(&mut self, compute: bool, slot: u32, values: &[u32], offset: u32) {
        let roots = self.roots(compute);
        let s = slot as usize;
        if !matches!(roots.get(s), Some(Root::Constants(_))) {
            set(roots, slot, Root::Constants(Vec::new()));
        }
        if let Root::Constants(c) = &mut roots[s] {
            let end = offset as usize + values.len();
            if c.len() < end {
                c.resize(end, 0);
            }
            c[offset as usize..end].copy_from_slice(values);
        }
    }

    pub(crate) fn set_vertex_buffers(&mut self, start: u32, views: &[VertexView]) {
        for (i, v) in views.iter().enumerate() {
            if let Some(slot) = self.vertex.get_mut(start as usize + i) {
                *slot = *v;
            }
        }
    }

    pub(crate) fn clear_vertex_buffers(&mut self, start: u32, count: u32) {
        for slot in self.vertex.iter_mut().skip(start as usize).take(count as usize) {
            *slot = VertexView::default();
        }
    }

    pub(crate) fn set_index_buffer(&mut self, view: Option<&IndexView>) {
        self.index = view.copied().unwrap_or_default();
    }

    /// Render targets and depth, set on the host list at once, unless it has
    /// the same ones already: the title sets the same targets again and
    /// again, each time a host view per target and a call of the driver
    /// (25,662 times in a frame of another fork). `VICTORY_BIND_CACHE=0`
    /// sets them every time.
    pub(crate) fn set_targets(&mut self, list: &HostList, handles: &[u64], depth: u64) {
        let Some(host) = crate::host::host() else {
            return;
        };
        self.target_handles.clear();
        self.target_handles.extend_from_slice(handles);
        self.depth_handle = depth;
        self.targets_set = true;
        self.targets.clear();
        let mut views = Vec::with_capacity(handles.len());
        let mut keys = Vec::with_capacity(handles.len());
        for &h in handles {
            let Some(record) = crate::descriptor::rtv_record(h) else {
                once!(
                    handle = format_args!("{h:#x}"),
                    "render target without a recorded view"
                );
                continue;
            };
            let Some(texture) = crate::resource::host_resource(record.resource) else {
                // A typed null view (or a target without a host copy) still
                // takes its slot: left out, the next live target would move
                // into it and the pixel shader's outputs reach the wrong
                // targets.
                // shortcut: a view without a description or a format has no
                // null view to stand for it and is left out, as before.
                let null = record
                    .desc()
                    .filter(|d| d.Format.0 != 0 && d.ViewDimension.0 != 0);
                if let Some(desc) = null {
                    views.push((None, Some(desc)));
                    keys.push((0, record.key()));
                }
                continue;
            };
            self.targets.push(record.resource as usize);
            #[cfg(feature = "diagnostics")]
            crate::capture::note_target(record.resource);
            views.push((Some(texture), record.desc()));
            keys.push((texture.as_raw() as usize, record.key()));
        }
        self.depth = 0;
        self.depth_state = DEPTH_WRITE;
        let dsv = crate::descriptor::dsv_record(depth).and_then(|record| {
            let texture = crate::resource::host_resource(record.resource)?;
            self.depth = record.resource as usize;
            self.depth_state = depth_state(texture, record.depth_desc().as_ref());
            if crate::resource::depth_and_unordered(record.resource) {
                crate::resource::DEPTH_UNORDERED[1].fetch_add(1, Ordering::Relaxed);
            }
            #[cfg(feature = "diagnostics")]
            crate::capture::note_target(record.resource);
            Some((texture, record))
        });
        self.depth_only_size = match &dsv {
            Some((texture, _)) if views.is_empty() => {
                // SAFETY: a live host texture.
                let d = unsafe { texture.GetDesc() };
                (u32::try_from(d.Width).unwrap_or(0), d.Height)
            }
            _ => (0, 0),
        };
        let now = (keys, dsv.as_ref().map(|(texture, record)| (texture.as_raw() as usize, record.key())));
        static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *CACHE.get_or_init(|| std::env::var("VICTORY_BIND_CACHE").map_or(true, |v| v != "0"))
            && self.host_targets.as_ref() == Some(&now)
        {
            return;
        }
        self.host_targets = Some(now);
        let rtvs: Vec<_> = views.iter().map(|(texture, desc)| host.rtv(*texture, desc.as_ref())).collect();
        let dsv = dsv.map(|(texture, record)| host.dsv(texture, record.depth_desc().as_ref()));
        // SAFETY: an open list; the views were just made.
        unsafe {
            list.list.OMSetRenderTargets(
                rtvs.len() as u32,
                (!rtvs.is_empty()).then_some(rtvs.as_ptr()),
                false,
                dsv.as_ref().map(std::ptr::from_ref),
            )
        };
    }

    /// Viewports, scissors, the blend factor and the stencil reference: set
    /// on the host list at once, and kept for [`State::replay`].
    pub(crate) fn set_viewports(&mut self, list: &HostList, viewports: &[D3D12_VIEWPORT]) {
        #[cfg(feature = "diagnostics")]
        if let Some(v) = viewports.first() {
            crate::host::spans::viewport(v.Width as u32, v.Height as u32);
        }
        self.viewports.clear();
        self.viewports.extend_from_slice(viewports);
        crate::draw::viewports(list, viewports);
    }

    pub(crate) fn set_scissors(&mut self, list: &HostList, rects: &[RECT]) {
        self.scissors.clear();
        self.scissors.extend_from_slice(rects);
        if scissor_test() {
            // The experiment: every rectangle the title sets is widened to
            // the largest target there is, so nothing is cut by one. What
            // the listing shows (`op_text`) stays the title's own.
            let full = RECT {
                left: 0,
                top: 0,
                right: 16384,
                bottom: 16384,
            };
            crate::draw::scissors(list, &vec![full; rects.len()]);
            return;
        }
        crate::draw::scissors(list, rects);
    }

    pub(crate) fn set_blend_factor(&mut self, list: &HostList, factor: Option<&[f32; 4]>) {
        self.blend = factor.copied();
        crate::draw::blend_factor(list, factor);
    }

    pub(crate) fn set_stencil_ref(&mut self, list: &HostList, reference: u32) {
        self.stencil = Some(reference);
        // In a run of held mesh dispatches each held call keeps the reference
        // it was made with, and the run's draws set it ([`run_keeps_state`]).
        if self.mesh_run.is_empty() {
            crate::draw::stencil_ref(list, reference);
        }
    }

    pub(crate) fn set_depth_bounds(&mut self, list: &HostList, min: f32, max: f32) {
        self.depth_bounds = Some([min, max]);
        crate::draw::depth_bounds(list, min, max);
    }

    /// `list` is a new host list that continues the title's list (it was
    /// cut at a wait for a memory value, `crate::list::cut`): a new host
    /// list has nothing set, so what the title set so far is set again.
    /// The pipeline, the root signatures and the heaps are set by the next
    /// draw or dispatch (`bind`, which is told here that the host list has
    /// none); root arguments, vertex and index buffers are set by every
    /// draw anyway. The dynamic descriptor slots and the tables made in
    /// them stay: the parts before the cut have not run yet, and they are
    /// given back when the title's list is reset.
    /// shortcut: the render target views are made again from the handles'
    /// descriptors as they are now, not as they were when the title set
    /// the targets (a descriptor rewritten in between names another view).
    pub(crate) fn replay(&mut self, list: &HostList) {
        self.host_pipeline = 0;
        self.host_roots = [0; 2];
        self.host_heaps = [0; 2];
        self.host_heaps_set = false;
        if self.topology_set {
            self.set_topology(list, self.topology);
        }
        self.host_targets = None;
        if self.targets_set {
            let handles = std::mem::take(&mut self.target_handles);
            self.set_targets(list, &handles, self.depth_handle);
        }
        if !self.viewports.is_empty() {
            crate::draw::viewports(list, &self.viewports);
        }
        if !self.scissors.is_empty() {
            let rects = std::mem::take(&mut self.scissors);
            self.set_scissors(list, &rects);
        }
        if let Some(factor) = self.blend {
            crate::draw::blend_factor(list, Some(&factor));
        }
        if let Some(reference) = self.stencil {
            crate::draw::stencil_ref(list, reference);
        }
        if let Some([min, max]) = self.depth_bounds {
            crate::draw::depth_bounds(list, min, max);
        }
    }

    /// The user-data value of a root argument, as translated shaders read
    /// it: a table's byte offset in its heap, a constant's value.
    fn user_value(&self, compute: bool, slot: u8, root: RootType, dword: u32) -> u32 {
        match (self.roots_ref(compute).get(usize::from(slot)), root) {
            (Some(Root::Table(handle)), RootType::Table) => match self.heap_of(*handle) {
                Some(heap) => (handle - heap.start) as u32,
                None => {
                    once!(
                        handle = format_args!("{handle:#x}"),
                        "descriptor table outside the bound heaps"
                    );
                    0
                }
            },
            (Some(Root::Constants(c)), RootType::Constants) => {
                c.get(dword as usize).copied().unwrap_or(0)
            }
            // The host's own ([`Self::host_word`]): no root argument.
            (_, RootType::Other(_)) => 0,
            _ => {
                once!(
                    slot,
                    ?root,
                    "a shader reads a root argument the title did not set"
                );
                0
            }
        }
    }

    /// A user-data dword the host computes for a translated shader
    /// (`victory_shader::emit::USER_MEMORY_BASE`, `USER_VIEW_ADDRESS`).
    fn host_word(
        &self,
        compute: bool,
        kind: u32,
        slot: u8,
        dword: u32,
        memory: Option<&crate::memory::Ready>,
    ) -> u32 {
        use victory_shader::emit::{USER_MEMORY_BASE, USER_ROOT_ADDRESS, USER_VIEW_ADDRESS, USER_VIEW_BIAS};
        if kind == USER_MEMORY_BASE {
            return memory.map_or(0, |m| m.base);
        }
        // All of every group, unless the dispatch says otherwise.
        if kind == victory_shader::emit::USER_DISPATCH_THREADS_X {
            return 0;
        }
        if kind == USER_ROOT_ADDRESS || kind == USER_ROOT_ADDRESS + 1 {
            return match self.roots_ref(compute).get(usize::from(slot)) {
                Some(&Root::View(address)) if kind == USER_ROOT_ADDRESS => address as u32,
                Some(&Root::View(address)) => (address >> 32) as u32,
                _ => 0,
            };
        }
        if kind == USER_VIEW_BIAS {
            // The view begins on 16 bytes of the copy the address finds
            // (`root_uav`, `root_srv_table`).
            // shortcut: found again here, not taken from the list's slot.
            return match self.roots_ref(compute).get(usize::from(slot)) {
                Some(&Root::View(address)) => crate::shadow::find(address, 1).map_or(0, |s| {
                    // SAFETY: a live buffer.
                    let base = unsafe { s.buffer.GetGPUVirtualAddress() };
                    ((s.gpu(address) - base) & 15) as u32
                }),
                _ => 0,
            };
        }
        if kind == victory_shader::emit::USER_DISPATCH_PAIRS_X {
            // One console group a host group, until the dispatch says otherwise ([`paired_groups`]).
            return 0;
        }
        if kind != USER_VIEW_ADDRESS && kind != USER_VIEW_ADDRESS + 1 {
            once!(kind, "a shader reads a host value this build does not know");
            return 0;
        }
        let address = self.view_address(compute, slot, dword);
        if address == 0 {
            // The first few say what lies there instead.
            static SAID: AtomicU64 = AtomicU64::new(0);
            if SAID.fetch_add(1, Ordering::Relaxed) < 8 {
                let view = match self.roots_ref(compute).get(usize::from(slot)) {
                    Some(&Root::Table(table)) => crate::descriptor::view(table + u64::from(dword) * 4),
                    _ => None,
                };
                tracing::warn!(slot, dword, ?view, "a shader takes the address of a buffer view that is not there: it reads 0");
            }
        }
        if kind == USER_VIEW_ADDRESS {
            address as u32
        } else {
            (address >> 32) as u32
        }
    }

    /// The title address the view at dword `dword` of the table in root
    /// slot `slot` starts at, 0 without one.
    fn view_address(&self, compute: bool, slot: u8, dword: u32) -> u64 {
        match self.roots_ref(compute).get(usize::from(slot)) {
            Some(&Root::Table(table)) => crate::descriptor::view(table + u64::from(dword) * 4)
                .and_then(|view| crate::descriptor::host::view_address(&view))
                .unwrap_or(0),
            _ => 0,
        }
    }

    /// For a shader that reads title memory by address
    /// ([`crate::memory`]): its directory, fault notes and view slots,
    /// with the pages made ready of the root views the list has set and of
    /// the views whose addresses it takes (`t`: the ray-tracing structures
    /// it walks).
    fn memory_ready(
        &self,
        list: &HostList,
        t: &crate::pipeline::Translated,
        compute: bool,
        use_: crate::memory::Use,
    ) -> Option<crate::memory::Ready> {
        let heap = match self.heaps[0] {
            0 => None,
            h => crate::descriptor::heap(h as This).host(),
        }?;
        let (mut addresses, mut constants) = (Vec::new(), Vec::new());
        // (What it may write: its root views of unordered access.)
        let written: Vec<u64> = t
            .used
            .iter()
            .filter(|u| u.kind == ResourceType::Uav && u.root == RootType::Descriptor)
            .filter_map(|u| match self.roots_ref(compute).get(usize::from(u.slot)) {
                Some(&Root::View(address)) => Some(address),
                _ => None,
            })
            .collect();
        for root in self.roots_ref(compute) {
            match root {
                // (Of a program that only walks structures, the structures'
                // views below: its root views are constants and tables.)
                Root::View(address) if use_ != crate::memory::Use::Reads => addresses.push(*address),
                Root::Constants(values) => constants.extend_from_slice(values),
                _ => {}
            }
        }
        for u in &t.host.user_data {
            if u.root == RootType::Other(victory_shader::emit::USER_VIEW_ADDRESS) {
                addresses.push(self.view_address(compute, u.slot, u.dword));
            }
        }
        crate::memory::ready(list, heap, &addresses, &written, &constants, use_, t.threads)
    }

    /// The bound heap holding `handle`.
    fn heap_of(&self, handle: u64) -> Option<&'static crate::descriptor::Heap> {
        self.heaps
            .iter()
            .filter(|&&h| h != 0)
            .map(|&h| crate::descriptor::heap(h as This))
            .find(|h| h.index(handle).is_some())
    }

    /// Brings the host list up to date for a draw; false if the draw cannot
    /// run on the host.
    fn prepare(&mut self, list: &HostList, indexed: bool) -> bool {
        self.prepare_for(list, indexed, false)
    }

    /// As [`State::prepare`], for draws (`mesh` false) or mesh dispatches.
    fn prepare_for(&mut self, list: &HostList, indexed: bool, mesh: bool) -> bool {
        #[cfg(feature = "diagnostics")]
        if crate::pipeline::is_skipped(self.pipeline as This) {
            return false;
        }
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return false;
        };
        if p.compute || p.mesh != mesh {
            once!(mesh, "a draw or mesh dispatch with another kind of pipeline");
            return false;
        }
        if p.rects && self.topology != RECTANGLES {
            // Its geometry stage would turn each triangle into a rectangle.
            once!("a rectangle pipeline drawn with another topology");
        }
        if !self.bind(list, p, false) {
            return false;
        }
        let l = &list.list;
        // Vertex buffers the input layout reads.
        let mut views = [D3D12_VERTEX_BUFFER_VIEW::default(); 32];
        let mut count = 0;
        for (slot, (view, &v)) in views.iter_mut().zip(&self.vertex).enumerate() {
            if p.slots & 1 << slot == 0 {
                continue;
            }
            count = slot + 1;
            if v.address == 0 || v.size == 0 {
                continue;
            }
            let Some(shadow) = crate::shadow::find_any(v.address, u64::from(v.size)) else {
                continue;
            };
            shadow.refresh(list, v.address, u64::from(v.size));
            *view = D3D12_VERTEX_BUFFER_VIEW {
                BufferLocation: shadow.gpu(v.address),
                SizeInBytes: v.size.min(u32::try_from(shadow.left(v.address)).unwrap_or(u32::MAX)),
                StrideInBytes: v.stride,
            };
        }
        // SAFETY: an open list; the views name live host buffers.
        unsafe {
            if count > 0 {
                l.IASetVertexBuffers(0, Some(&views[..count]));
            }
        }
        if indexed {
            let v = self.index;
            let Some(shadow) = crate::shadow::find_any(v.address, u64::from(v.size)) else {
                return false;
            };
            shadow.refresh(list, v.address, u64::from(v.size));
            let view = D3D12_INDEX_BUFFER_VIEW {
                BufferLocation: shadow.gpu(v.address),
                SizeInBytes: v.size.min(u32::try_from(shadow.left(v.address)).unwrap_or(u32::MAX)),
                Format: DXGI_FORMAT(v.format as i32),
            };
            // SAFETY: an open list; the view names a live host buffer.
            unsafe { l.IASetIndexBuffer(Some(&view)) };
        }
        self.target_states(list);
        true
    }

    /// Binds the draw of a mesh program run as compute: the fallback vertex
    /// shader's pipeline with the title's pixel stage, and the targets'
    /// states, as [`State::prepare_for`] does for a draw. The vertex shader
    /// reads only what the compute pass wrote, so the mesh stage's roots
    /// are not set again here. The draw bound the mesh stage alone before
    /// (from `b327e392`): the pixel shader ran without its root arguments
    /// and tables, the people dark shapes with only their hair lit
    /// (pop-k2's pictures, 2026-12-05). avatarmanz#20 binds it with
    /// `prepare_for`.
    fn bind_fallback_draw(&mut self, list: &HostList, p: &HostPipeline) -> bool {
        // Mesh as vertex shader: the mesh program is the vertex shader, and
        // reads the mesh stage's arguments too.
        let stages = if p.fallback.as_ref().is_some_and(|f| f.vs_mesh) {
            &p.stages[..]
        } else {
            p.stages.get(1..).unwrap_or(&[])
        };
        if !self.bind_as(list, p, &p.pso, stages, false, false) {
            return false;
        }
        self.target_states(list);
        true
    }

    /// The bound render targets and depth texture in the states a draw
    /// writes them in.
    fn target_states(&mut self, list: &HostList) {
        const RENDER_TARGET: u32 = 0x4;
        for &t in &self.targets {
            crate::list::ensure_state(list, t as This, RENDER_TARGET);
        }
        #[cfg(feature = "diagnostics")]
        crate::popwatch::drew_into(&self.targets);
        if self.depth != 0 {
            // A depth texture shaders also write: what they wrote, first.
            list.twin_use(self.depth as This, false, true);
            // A view that writes neither plane keeps the texture readable:
            // the depth read state, together with the shader read states
            // if this draw's shaders read the same texture (the write state
            // put it out of the state those views need, and a move to it
            // and back for every such draw).
            let state = if self.depth_state == DEPTH_READ {
                let (tested, read) = TESTED_DEPTH.get();
                if read && tested == self.depth {
                    DEPTH_READ | SHADER_RESOURCE
                } else {
                    DEPTH_READ
                }
            } else {
                DEPTH_WRITE
            };
            crate::list::ensure_state(list, self.depth as This, state);
        }
    }

    /// A descriptor a shader reads through a table: its host slot made if
    /// it changed, constant data copied, textures made readable.
    /// What draws and dispatches share: heaps, our root signature, the
    /// pipeline, and per stage the user data, root views and the
    /// descriptors its tables hold.
    /// False if the draw or dispatch must not run: a root SRV it reads
    /// could not be given a view.
    pub(crate) fn bind(&mut self, list: &HostList, p: &HostPipeline, compute: bool) -> bool {
        self.bind_as(list, p, &p.pso, &p.stages, compute, compute)
    }

    /// [`State::bind`] of `stages` with `pso`, reading the title's compute
    /// (`roots`) or graphics root arguments and setting them on the host's
    /// compute (`compute`) or graphics bindings: a mesh program run as
    /// compute reads the graphics arguments into the compute bindings.
    fn bind_as(
        &mut self,
        list: &HostList,
        p: &HostPipeline,
        pso: &ID3D12PipelineState,
        stages: &[crate::pipeline::host::Stage],
        roots: bool,
        compute: bool,
    ) -> bool {
        let l = &list.list;
        #[cfg(feature = "diagnostics")]
        crate::host::seen::targets::drew(list, self.pipeline as This, &self.targets);
        #[cfg(feature = "diagnostics")]
        if crate::host::seen::counts() {
            crate::host::seen::drew(list, self.pipeline as This);
            if !roots {
                self.note_record(list, p);
            }
        }
        // Textures picked by index, before anything asks for them.
        self.early_textures(list, p, compute);
        if crate::host::walls_trace() {
            self.walls_census(p, compute);
        }
        // A list without a view heap: one of the title's for the views the
        // host itself puts into heap slots.
        if self.heaps[0] == 0
            && stages.iter().any(|s| !s.root_uavs.is_empty() || !s.root_srvs.is_empty())
            && let Some(heap) = crate::descriptor::lent_heap()
        {
            once!("a dispatch without a view heap that needs one gets the title's");
            self.heaps[0] = heap;
        }
        // Heaps first: a root signature with directly indexed heaps must be
        // set after them, with both a view heap and a sampler heap bound.
        // (`VICTORY_FALLBACK_HEAPS=1`, codec-d/cool_fox 641835a4: a host
        // heap of one slot for one the title did not set; else only those it
        // set, as before.)
        let fallback = crate::host::fallback_heaps();
        if (fallback && !self.host_heaps_set) || self.host_heaps != self.heaps {
            let mut view_heap: Option<ID3D12DescriptorHeap> = None;
            let mut sampler_heap: Option<ID3D12DescriptorHeap> = None;
            for &h in &self.heaps {
                if h == 0 {
                    continue;
                }
                let title_heap = crate::descriptor::heap(h as This);
                if let Some(host_heap) = title_heap.host() {
                    if title_heap.samplers() {
                        sampler_heap = Some(host_heap.heap.clone());
                    } else {
                        view_heap = Some(host_heap.heap.clone());
                    }
                }
            }
            if fallback && view_heap.is_none() {
                view_heap = crate::host::host().and_then(|h| h.fallback_view_heap().cloned());
            }
            if fallback && sampler_heap.is_none() {
                sampler_heap = crate::host::host().and_then(|h| h.fallback_sampler_heap().cloned());
            }
            let mut heaps: Vec<Option<ID3D12DescriptorHeap>> = Vec::with_capacity(2);
            if let Some(h) = view_heap {
                list.keep(&h);
                heaps.push(Some(h));
            }
            if let Some(h) = sampler_heap {
                list.keep(&h);
                heaps.push(Some(h));
            }
            if !heaps.is_empty() {
                // SAFETY: an open list and shader-visible heaps.
                unsafe { l.SetDescriptorHeaps(&heaps) };
            }
            self.host_heaps = self.heaps;
            self.host_heaps_set = true;
            self.host_roots = [0; 2];
        }
        // The depth target a draw only tests, for the views of it that the
        // draw's shaders read (`readable`).
        let tested = if !roots && self.depth_state == DEPTH_READ {
            self.depth
        } else {
            0
        };
        TESTED_DEPTH.set((tested, false));
        // Below, `roots` says where the title's arguments are read from and
        // `compute` which of the host's bindings they are set on: a mesh
        // program run as compute reads graphics arguments into compute
        // bindings, so the root signature and every root argument go to the
        // compute side there. (Set on the graphics side, as they were, the
        // compute pass ran with whatever compute root signature the list
        // last had: on the project's RX 580, a title dispatch's of one
        // parameter, and SetComputeRootUnorderedAccessView(4) made the list
        // fail to close, 0x80070057.)
        let root = p.root.as_raw() as usize;
        if self.host_roots[usize::from(compute)] != root {
            // SAFETY: an open list and a live root signature.
            unsafe {
                if compute {
                    l.SetComputeRootSignature(&p.root);
                } else {
                    l.SetGraphicsRootSignature(&p.root);
                }
            }
            self.host_roots[usize::from(compute)] = root;
        }
        // By host object: a title pipeline released and another made at its
        // address is another host pipeline (the list keeps the old one).
        if self.host_pipeline != pso.as_raw() as usize {
            // SAFETY: an open list and a live pipeline.
            unsafe { l.SetPipelineState(pso) };
            self.host_pipeline = pso.as_raw() as usize;
            // The title may release the pipeline before it submits the list.
            list.bind_pipeline(&p.name, pso, &p.root);
        }
        for stage in stages {
            let t = stage.translated();
            STORES.set(t.stores);
            if t.stores && crate::picked::on() && crate::picked::picks(&stage.shader, &t.picks) {
                crate::picked::runs_in(list);
            }
            let reads = if named_slots() { stage.shader.table_reads() } else { None };
            let made = self.tables(list, &t.tables, roots, reads);
            STORES.set(true);
            if made.iter().any(|m| m.1 == u32::MAX) {
                once!("a draw whose descriptor table found no free slots is dropped");
                return false;
            }
            if stage.shader.ambient.is_some() || stage.shader.probe.is_some() {
                self.ambient_tables.clear();
                self.ambient_tables.extend(made.iter().copied());
            }
            // What the shader stores through root views and raw addresses is
            // copied back into title memory afterwards.
            let writes = (t.stores || !write_skip())
                && !crate::pipeline::builder_quarantined(self.pipeline as This);
            // Title memory by address: what the shader finds it by.
            let memory = if t.host.root_srvs.contains(&victory_shader::emit::SLOT_MEMORY) {
                // Only through a store by address: what it stores through
                // views is declared with them.
                let use_ = if crate::pipeline::is_builder(self.pipeline as This) || writes && t.stores_by_address {
                    crate::memory::Use::Builds { back: writes }
                } else {
                    crate::memory::Use::Reads
                };
                let Some(ready) = self.memory_ready(list, t, roots, use_) else {
                    once!("a shader that reads title memory by address without a view heap to hold its views: the draw is dropped");
                    return false;
                };
                Some(ready)
            } else {
                None
            };
            if let Some((param, dwords)) = stage.user_data {
                // (A root signature holds 64 dwords.)
                let mut room = [0u32; 64];
                let mut more = Vec::new();
                let values: &mut [u32] = match room.get_mut(..dwords as usize) {
                    Some(values) => values,
                    None => {
                        more.resize(dwords as usize, 0);
                        &mut more
                    }
                };
                for u in &t.host.user_data {
                    if let RootType::Other(kind) = u.root {
                        values[u.index as usize] =
                            self.host_word(roots, kind, u.slot, u.dword, memory.as_ref());
                        continue;
                    }
                    let fresh = made
                        .iter()
                        .find(|m| m.0 == u.slot && u.root == RootType::Table);
                    values[u.index as usize] = match fresh {
                        Some(&(_, offset)) => offset,
                        None => self.user_value(roots, u.slot, u.root, u.dword),
                    };
                }
                #[cfg(feature = "diagnostics")]
                {
                    self.user.clear();
                    self.user.extend_from_slice(values);
                }
                // SAFETY: an open list; `values` covers the parameter.
                unsafe {
                    if compute {
                        #[cfg(feature = "diagnostics")]
                        crate::host::marks::constants(&list.list, values);
                        l.SetComputeRoot32BitConstants(param, dwords, values.as_ptr().cast(), 0);
                    } else {
                        l.SetGraphicsRoot32BitConstants(param, dwords, values.as_ptr().cast(), 0);
                    }
                }
            }
            for (views, srv) in [(&stage.root_cbvs, false), (&stage.root_srvs, true)] {
                for &(slot, param) in views {
                    if srv && slot == victory_shader::emit::SLOT_MEMORY {
                        // Ours: the directory of title memory by address.
                        if let Some(m) = &memory {
                            // SAFETY: an open list; the directory lives as
                            // long as the process and the list holds it.
                            unsafe {
                                if compute {
                                    l.SetComputeRootShaderResourceView(param, m.directory);
                                } else {
                                    l.SetGraphicsRootShaderResourceView(param, m.directory);
                                }
                            }
                        }
                        continue;
                    }
                    if srv && slot == victory_shader::emit::SLOT_STRIDES {
                        // Ours, not the title's: the shader picks buffers
                        // from the view heap by an index it computes.
                        match self.heap_buffers(list) {
                            // SAFETY: an open list; the table lives as long
                            // as the heap the list holds.
                            Some(gpu) => unsafe {
                                if compute {
                                    l.SetComputeRootShaderResourceView(param, gpu);
                                } else {
                                    l.SetGraphicsRootShaderResourceView(param, gpu);
                                }
                            },
                            None => once!("a shader picks buffers from a view heap that is not set"),
                        }
                        continue;
                    }
                    let tabled = srv && crate::pipeline::host::bounded_root_srvs();
                    let Some(&Root::View(address)) = self.roots_ref(roots).get(usize::from(slot))
                    else {
                        once!(slot, "a shader reads a root view the title did not set");
                        // A table left unset is undefined: a null view.
                        if tabled && !self.root_srv_table(list, None, param, compute, false) {
                            return false;
                        }
                        continue;
                    };
                    // The shader adds the bytes a raw view begins early by.
                    let biased = srv
                        && t.host.user_data.iter().any(|u| {
                            u.slot == slot
                                && u.root == RootType::Other(victory_shader::emit::USER_VIEW_BIAS)
                        });
                    if tabled {
                        if !self.root_srv_table(list, Some(address), param, compute, biased) {
                            return false;
                        }
                        continue;
                    }
                    let Some(mut gpu) = root_view(list, address, srv) else {
                        continue;
                    };
                    if biased {
                        gpu -= u64::from(self.host_word(
                            roots,
                            victory_shader::emit::USER_VIEW_BIAS,
                            slot,
                            0,
                            None,
                        ));
                    }
                    // SAFETY: an open list; the address is in live memory.
                    unsafe {
                        match (compute, srv) {
                            (false, false) => l.SetGraphicsRootConstantBufferView(param, gpu),
                            (false, true) => l.SetGraphicsRootShaderResourceView(param, gpu),
                            (true, false) => l.SetComputeRootConstantBufferView(param, gpu),
                            (true, true) => l.SetComputeRootShaderResourceView(param, gpu),
                        }
                    }
                }
            }
            for &(slot, param) in &stage.root_uavs {
                if slot == victory_shader::emit::SLOT_EARLIER {
                    // Ours: a buffer the program writes, as it was
                    // (`keep_earlier`).
                    if let Some(gpu) = crate::earlier::address() {
                        // SAFETY: an open list; the buffer lives as long as
                        // the process.
                        unsafe {
                            if compute {
                                l.SetComputeRootUnorderedAccessView(param, gpu);
                            } else {
                                l.SetGraphicsRootUnorderedAccessView(param, gpu);
                            }
                        }
                    }
                    continue;
                }
                if slot == victory_shader::emit::SLOT_FAULTS {
                    // Ours: where shaders note the pages they found empty.
                    if let Some(m) = &memory {
                        // SAFETY: an open list; the buffer lives as long as
                        // the process and the list holds it.
                        unsafe {
                            if compute {
                                l.SetComputeRootUnorderedAccessView(param, m.faults);
                            } else {
                                l.SetGraphicsRootUnorderedAccessView(param, m.faults);
                            }
                        }
                    }
                    continue;
                }
                let address = match self.roots_ref(roots).get(usize::from(slot)) {
                    Some(&Root::View(address)) => Some(address),
                    _ => {
                        once!(slot, "a shader writes through a root view the title did not set");
                        None
                    }
                };
                if !self.root_uav(list, address, param, compute, writes) {
                    return false;
                }
            }
        }
        // Depth textures it writes through unordered access: their colour
        // twins hold what they lack from here on.
        list.twins_written();
        true
    }

    /// Binds a root UAV: a raw unordered access view of the title buffer's
    /// host copy from `address` on, as a one-view table (a null view
    /// without an address, without a host copy shaders can write, or at an
    /// address not on 16 bytes), or as a root descriptor with
    /// `VICTORY_ROOT_SRV_DIRECT=1` (the dispatch is dropped then if there
    /// is nothing to bind). With `writes`, what the shader stored is copied
    /// back into title memory when the list has run. False if the draw
    /// must be dropped.
    /// shortcut: a root view has no size: the view, the refresh and the
    /// copy back cover all that is left of the title's buffer
    /// (`VICTORY_ROOT_UAV_MB` sets a limit for all three).
    fn root_uav(
        &mut self,
        list: &HostList,
        address: Option<u64>,
        param: u32,
        compute: bool,
        writes: bool,
    ) -> bool {
        const UNORDERED: i32 = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0;
        static LIMIT: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        let limit = *LIMIT.get_or_init(|| {
            std::env::var("VICTORY_ROOT_UAV_MB")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .map_or(u64::MAX, |mb| mb << 20)
        });
        let find = |a: u64| {
            let s = crate::shadow::find(a, 1)?;
            // SAFETY: a live buffer.
            let flags = unsafe { s.buffer.GetDesc() }.Flags;
            if flags.0 & UNORDERED == 0 {
                once!("a root UAV of a buffer whose host copy shaders cannot write");
                return None;
            }
            Some(s)
        };
        let ready = |a: u64, s: &std::sync::Arc<crate::shadow::Shadow>| {
            let len = s.left(a).min(limit);
            s.refresh(list, a, len);
            if writes {
                #[cfg(feature = "diagnostics")]
                crate::host::wide_write(a, len, self.pipeline);
                s.gpu_writes(list, a, len);
            }
        };
        if !crate::pipeline::host::bounded_root_srvs() {
            let Some((a, s)) = address.and_then(|a| Some((a, find(a)?))) else {
                once!("a root UAV with nothing to bind: the draw is dropped");
                return false;
            };
            ready(a, &s);
            // From the 16 bytes below: the shader adds the rest.
            // SAFETY: a live buffer.
            let base = unsafe { s.buffer.GetGPUVirtualAddress() };
            let gpu = base + ((s.gpu(a) - base) & !15);
            // SAFETY: an open list; the address is in a live buffer.
            unsafe {
                if compute {
                    list.list.SetComputeRootUnorderedAccessView(param, gpu);
                } else {
                    list.list.SetGraphicsRootUnorderedAccessView(param, gpu);
                }
            }
            return true;
        }
        let heap = match self.heaps[0] {
            0 => None,
            h => Some(crate::descriptor::heap(h as This)),
        };
        let Some((heap, host)) = heap.and_then(|h| Some((h, h.host()?))) else {
            once!("a root UAV without a bound view heap: the draw is dropped");
            return false;
        };
        let key = (std::ptr::from_ref(heap) as usize, address.unwrap_or(0));
        let (index, shadow) = match self.root_uav_slots.get(&key) {
            Some((index, shadow)) => (*index, address.zip(shadow.clone())),
            None => {
                let shadow = address.and_then(|a| find(a).map(|s| (a, s)));
                let Some(index) = host.dynamic(1) else {
                    return false;
                };
                self.dynamic.push((key.0, index, 1));
                if let Some((a, s)) = &shadow {
                    // SAFETY: a live buffer.
                    let base = unsafe { s.buffer.GetGPUVirtualAddress() };
                    let offset = s.gpu(*a) - base;
                    // Raw views start on 16 bytes: from the 16 bytes
                    // below, and the shader adds the rest to its offsets
                    // (`victory_shader::emit::USER_VIEW_BIAS`). (An address
                    // not on 16 bytes got a null view at first: the
                    // builder's counters are at such addresses.)
                    let bias = offset & 15;
                    host.raw_uav_at(index, &s.buffer, offset - bias, s.left(*a).min(limit) + bias);
                }
                if shadow.is_none() {
                    host.null_raw_uav_at(index);
                }
                self.root_uav_slots
                    .insert(key, (index, shadow.as_ref().map(|(_, s)| s.clone())));
                (index, shadow)
            }
        };
        if let Some((a, s)) = &shadow {
            ready(*a, s);
        }
        let handle = host.gpu_handle(index);
        // SAFETY: an open list; the slot is in the bound view heap.
        unsafe {
            if compute {
                list.list.SetComputeRootDescriptorTable(param, handle);
            } else {
                list.list.SetGraphicsRootDescriptorTable(param, handle);
            }
        }
        true
    }

    /// Binds a root SRV as a one-view table
    /// ([`crate::pipeline::host::bounded_root_srvs`]): a raw view of the
    /// title buffer's host copy from `address` to the copy's end, or a null
    /// view (no address, no host copy, or an address not on 16 bytes). One
    /// dynamic slot per address per list, given back with the list's
    /// others. False if no slot could be had or no view heap is bound.
    fn root_srv_table(
        &mut self,
        list: &HostList,
        address: Option<u64>,
        param: u32,
        compute: bool,
        biased: bool,
    ) -> bool {
        let heap = match self.heaps[0] {
            0 => None,
            h => Some(crate::descriptor::heap(h as This)),
        };
        let Some((heap, host)) = heap.and_then(|h| Some((h, h.host()?))) else {
            once!("a root SRV without a bound view heap: the draw is dropped");
            return false;
        };
        // A view that begins early is another view than one that does not
        // (title addresses stay below bit 63).
        let key = (
            std::ptr::from_ref(heap) as usize,
            address.unwrap_or(0) | u64::from(biased) << 63,
        );
        let (index, shadow) = match self.root_srv_slots.get(&key) {
            Some((index, shadow)) => (*index, address.zip(shadow.clone())),
            None => {
                let shadow = address.and_then(|a| crate::shadow::find(a, 1).map(|s| (a, s)));
                #[cfg(feature = "diagnostics")]
                if let Some(a) = address {
                    note_end(true, a, shadow.as_ref().map(|(_, s)| &**s));
                }
                let Some(index) = host.dynamic(1) else {
                    return false;
                };
                self.dynamic.push((key.0, index, 1));
                self.root_srv_slots
                    .insert(key, (index, shadow.as_ref().map(|(_, s)| s.clone())));
                match &shadow {
                    Some((a, s)) => {
                        // SAFETY: a live buffer.
                        let base = unsafe { s.buffer.GetGPUVirtualAddress() };
                        let offset = s.gpu(*a) - base;
                        if biased {
                            // From the 16 bytes below; the shader adds the
                            // rest (`victory_shader::emit::USER_VIEW_BIAS`).
                            let bias = offset & 15;
                            host.raw_at(index, &s.buffer, offset - bias, s.left(*a) + bias);
                        } else if offset.is_multiple_of(16) {
                            host.raw_at(index, &s.buffer, offset, s.left(*a));
                        } else {
                            // Raw views start on 16 bytes; one from the
                            // aligned start would shift every read.
                            once!(
                                address = format_args!("{a:#x}"),
                                "a root SRV not on 16 bytes reads zeros"
                            );
                            host.null_raw_at(index);
                        }
                    }
                    None => host.null_raw_at(index),
                }
                (index, shadow)
            }
        };
        // As for root descriptors (`root_view`): all that is left of the
        // buffer is brought up to date. The first 1 MiB only left what lay
        // past it stale (most mesh vertex streams reach further).
        if let Some((a, s)) = &shadow {
            s.refresh(list, *a, s.left(*a));
        }
        let handle = host.gpu_handle(index);
        // SAFETY: an open list; the slot is in the bound view heap.
        unsafe {
            if compute {
                list.list.SetComputeRootDescriptorTable(param, handle);
            } else {
                list.list.SetGraphicsRootDescriptorTable(param, handle);
            }
        }
        true
    }

    /// For a shader that picks buffers from the view heap by an index it
    /// computes (SM 6.6 dynamic resources): the GPU address of the heap's
    /// table of element strides, with every buffer view of the heap given
    /// its host slot and its memory brought up to date when `list` is
    /// submitted. Tables tell us which views a draw reads; nothing tells
    /// us which of the heap's a computed index names, so all of them are
    /// made ready, once per list.
    /// shortcut: the buffers are read, not written: what such a shader
    /// writes through a picked unordered access view stays in the host
    /// copy. A list refreshes them where it first runs such a shader;
    /// title writes recorded later in the same list are not seen.
    fn heap_buffers(&self, list: &HostList) -> Option<u64> {
        let heap = self
            .heaps
            .iter()
            .filter(|&&h| h != 0)
            .map(|&h| crate::descriptor::heap(h as This))
            .find(|h| !h.samplers())?;
        let host = heap.host()?;
        let gpu = host.strides_gpu()?;
        // One key per list, as textures have: no title resource is there.
        // (`VICTORY_SWEEP_PER_HEAP=1`, codec-d/cool_fox c64fc9b4: one per
        // heap's table of strides, whose GPU address is aligned; tagged so it
        // is not a title resource's.)
        const ONCE: usize = usize::MAX - 0x5e;
        let per_heap = sweep_per_heap();
        if !list.first_use(if per_heap { gpu as usize | 1 } else { ONCE }) {
            return Some(gpu);
        }
        // The list may outlive the title's heap object, which owns the table.
        if let Some(buffer) = host.strides_buffer() {
            list.keep(buffer);
        }
        // The pass itself once per frame: per list it ran up to 51 times a
        // frame over 81,000 views and 4,100 host copies, 18 s of every
        // frame (2026-11-24, run 11).
        // shortcut: what the title writes into such buffers between lists
        // of one frame is seen a frame late.
        static FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
        let frame = crate::frame::current();
        let last = if per_heap { &host.buffer_frame } else { &FRAME };
        if last.swap(frame, Ordering::Relaxed) == frame {
            return Some(gpu);
        }
        let started = std::time::Instant::now();
        let mut stage = crate::timeline::span("the heap pass: begun, or done here");
        #[cfg(windows)]
        crate::cores::raise_this_list();
        if heap_pass_left("VICTORY_HEAP_VIEWS_4TH", frame) {
            for (shadow, from, to) in LAST_FOUND.lock().unwrap_or_else(|e| e.into_inner()).iter() {
                shadow.refresh(list, *from, *to - *from);
            }
        } else if crate::host::aside::on() {
            let at = std::ptr::from_ref(heap) as usize;
            list.refreshes_coming(move || {
                crate::descriptor::with_heap(at, |heap| {
                    // The list retains the original stride buffer. A newly
                    // allocated heap at the same CPU address has another one.
                    heap.host()
                        .filter(|h| !per_heap || h.strides_gpu() == Some(gpu))
                        .map(|h| heap_buffer_pass(heap, h, frame))
                })
                    .flatten()
                    .inspect(keep_found)
                    .unwrap_or_default()
            });
        } else {
            for (shadow, from, to) in heap_buffer_pass(heap, host, frame) {
                shadow.refresh(list, from, to - from);
            }
        }
        #[cfg(feature = "diagnostics")]
        let refreshed = std::time::Instant::now();
        stage.next("the heap pass: textures");
        if !heap_pass_left("VICTORY_HEAP_TEXTURES_4TH", frame) {
            self.heap_textures(list, heap, host);
        }
        stage.end();
        #[cfg(feature = "diagnostics")]
        HEAP_SPLIT[2].fetch_add(refreshed.elapsed().as_nanos() as u64, Ordering::Relaxed);
        HEAP_BUFFER_PASSES.fetch_add(1, Ordering::Relaxed);
        HEAP_BUFFER_MICROS.fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        Some(gpu)
    }

    /// Runs the pass that uploads textures picked by index
    /// ([`State::heap_textures`]) where nothing has asked for it yet
    /// ([`early_budgets`]): once a frame for a few milliseconds, at the
    /// frame's first draw with a view heap set, and with a larger budget
    /// of its own before every draw whose pixel shader is one of the
    /// title's bake programs. The uploads are recorded into `list` ahead
    /// of the draw being bound, as the world's pass records them.
    fn early_textures(&self, list: &HostList, p: &HostPipeline, compute: bool) {
        let (early_ms, bake_ms) = early_budgets();
        if compute {
            return;
        }
        let tables = bake::tables(p);
        if early_ms == 0 && bake_ms == 0 && tables.is_none() {
            return;
        }
        let program = (bake_ms > 0)
            .then(|| p.stages.iter().find_map(|s| BAKE_PIXEL_SHADERS.iter().position(|&b| b == s.shader.hash)))
            .flatten();
        if let Some(n) = program {
            note_bake_program(n, tables.is_some());
        }
        let bake = program.is_some();
        static FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
        // The milliseconds this frame's bake draws have taken so far: a
        // frame has several, and together they get `bake_ms`.
        static BAKED_MS: AtomicU64 = AtomicU64::new(0);
        let frame = crate::frame::current();
        let first = FRAME.swap(frame, Ordering::Relaxed) != frame;
        if first {
            BAKED_MS.store(0, Ordering::Relaxed);
        }
        let left = bake_ms.saturating_sub(BAKED_MS.load(Ordering::Relaxed));
        let budget = if bake && left > 0 {
            // What a bake may read must be there now: up to 2 GiB.
            Some((left, 2 << 30))
        } else if first && early_ms > 0 {
            Some((early_ms, 64 << 20))
        } else {
            None
        };
        if budget.is_none() && tables.is_none() {
            return;
        }
        let Some(heap) = self
            .heaps
            .iter()
            .filter(|&&h| h != 0)
            .map(|&h| crate::descriptor::heap(h as This))
            .find(|h| !h.samplers())
        else {
            return;
        };
        let Some(host) = heap.host() else {
            return;
        };
        let bake = bake && left > 0;
        // What this very draw samples, by the draw's own constants: served
        // whether or not the budgeted pass below gets to it.
        let sources = tables.and_then(|tables| self.bake_sources(tables, heap, host));
        let force =
            bake::forced() && sources.as_ref().is_some_and(|s| !s.queued.is_empty() || !s.unmade.is_empty());
        let mut budget = budget;
        if bake && !first && bake_exact() {
            let (writes, noted) = host.texture_news();
            if !noted && BAKE_SERVED.load(Ordering::Relaxed) == writes + 1 {
                // All there was has been served: this draw's own at most.
                budget = None;
            }
        }
        if budget.is_none() && !force {
            if let Some(sources) = &sources {
                bake::note(p, sources, [0; 4], 0, host, false);
            }
            return;
        }
        let bake = bake && budget.is_some();
        let n = match budget {
            Some(_) => EARLY_TEXTURE_PASSES[usize::from(bake)].fetch_add(1, Ordering::Relaxed) + 1,
            None => 0,
        };
        if bake && n.is_power_of_two() {
            let [slots, due, ..] = HEAP_TEXTURES_QUEUE.each_ref().map(|c| c.load(Ordering::Relaxed));
            tracing::info!(
                frame,
                bakes = n,
                queued_at_the_last_pass = slots,
                due_at_the_last_pass = due,
                uploaded_so_far = HEAP_TEXTURES.load(Ordering::Relaxed),
                "a draw of the title's decoration bake: textures picked by index are uploaded first (VICTORY_BAKE_TEXTURES_MS=0: not)"
            );
        }
        let began = std::time::Instant::now();
        let (ms, bytes) = budget.unwrap_or((0, 0));
        PASS_BUDGET.set(Some((ms, bytes, bake)));
        if force && let Some(sources) = &sources {
            host.texture_slots_requeue(&sources.unmade, frame);
            let slots = sources.queued.iter().chain(&sources.unmade).copied().collect();
            bake::FIRST.set(Some((slots, budget.is_none())));
        }
        bake::DONE.set([0; 4]);
        crate::texture::BAKING.set(bake && bake_exact());
        self.heap_textures(list, heap, host);
        crate::texture::BAKING.set(false);
        PASS_BUDGET.set(None);
        bake::FIRST.set(None);
        if let Some(sources) = &sources {
            let lacked = if force { Self::bake_shown(sources, host) } else { 0 };
            bake::note(p, sources, bake::DONE.get(), lacked, host, force);
        }
        if bake {
            BAKED_MS.fetch_add(began.elapsed().as_millis() as u64, Ordering::Relaxed);
        }
    }

    /// The queue's side of the card accounting line
    /// (`crate::resource::card_accounting`, which says what the line
    /// holds): the slots that are due, by what their texture has on the
    /// card. Off unless `VICTORY_CARD_ACCOUNTING=1`; then at the first pass
    /// that finds the card without room, and every five seconds after it.
    /// Nothing is made, uploaded or counted as used here. For 18,000 due
    /// slots: 18,000 looks at a title slot and at the texture it views, a
    /// lock each, some milliseconds of the thread that records the frame.
    fn card_accounting(
        heap: &crate::descriptor::Heap,
        host: &crate::descriptor::host::HostHeap,
        frame: u64,
        room: bool,
    ) {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ON.get_or_init(|| std::env::var_os("VICTORY_CARD_ACCOUNTING").is_some_and(|v| v == "1")) {
            return;
        }
        // When the next line is due (0: none yet, the card has had room).
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = crate::host::now_ms().max(1);
        let next = NEXT.load(Ordering::Relaxed);
        // (With levels on demand the card may never be without room: the
        // lines then start with the first texture made that way.)
        let by_level = crate::tiles::STATS[4].load(Ordering::Relaxed) > 0;
        let due_now = if next == 0 { !room || by_level } else { now >= next };
        if !due_now || NEXT.compare_exchange(next, now + 5000, Ordering::Relaxed, Ordering::Relaxed).is_err() {
            return;
        }
        // Due slots; of them uploaded before; of them viewing nothing the
        // title fills; and the textures (each once) whose host copy is
        // alive, with their bytes on the card.
        let mut due = [0u64; 5];
        // Textures (each once) that never had a host copy, and ones whose
        // host copy was let go: where their memory is, and its bytes.
        let (mut never, mut gone) = (Vec::new(), Vec::new());
        let mut seen = std::collections::BTreeSet::new();
        for (index, uploaded) in host.texture_slots_all_due(frame) {
            due[0] += 1;
            due[1] += u64::from(uploaded);
            let state = match heap.handle(index).and_then(crate::descriptor::view) {
                Some(View::Placed(false, resource, desc)) if resource[0] != 1 => {
                    let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
                    match crate::resource::placed_known(address, &resource) {
                        Some(texture) => crate::resource::copy_state(texture),
                        // No title texture was made for it: the pass never
                        // got as far as making one.
                        None => Some((0, crate::resource::placed_bytes(&resource).unwrap_or(0), address)),
                    }
                }
                Some(View::Shader(object, _)) if crate::resource::title_fills(object as This) => {
                    crate::resource::copy_state(object as This)
                }
                _ => None,
            };
            let Some((state, bytes, memory)) = state else {
                due[2] += 1;
                continue;
            };
            if !seen.insert(memory) {
                continue;
            }
            match state {
                2 => {
                    due[3] += 1;
                    due[4] += bytes;
                }
                1 => gone.push((memory, bytes)),
                _ => never.push((memory, bytes)),
            }
        }
        crate::resource::card_accounting(room, due, never, gone);
    }

    /// The texture side of [`State::heap_buffers`]: textures the title fills
    /// itself (streamed pages, layout-library copies) whose views sit in the
    /// view heap are created (placed textures have no host texture until
    /// something reads them) and uploaded, as a table read would do, for
    /// shaders that pick them by a computed index. Within a budget of bytes
    /// per frame and in all; the rest waits for later lists and frames.
    /// The most recently written slots first (`TextureQueue::due`); slots
    /// draws read through tables are not in the queue.
    /// shortcut: uploaded once, and again only when the title rewrites the
    /// slot. A placed texture not all mapped yet is uploaded with what is
    /// there and looked at again (1, 2, 4, ... frames later, at most about
    /// a second): uploaded again when more of it is mapped. Pages mapped
    /// in place of others, and contents changed with no descriptor write,
    /// are missed (hook the page-mapping events for those).
    /// `VICTORY_HEAP_TEXTURES=0` turns it off.
    fn heap_textures(
        &self,
        list: &HostList,
        heap: &crate::descriptor::Heap,
        host: &crate::descriptor::host::HostHeap,
    ) {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ON.get_or_init(|| std::env::var_os("VICTORY_HEAP_TEXTURES").is_none_or(|v| v != "0")) {
            return;
        }
        let memory = crate::host::host().and_then(|h| h.video_memory());
        // `VICTORY_TEXTURE_STAGE_MB` sets it: a backlog of tens of thousands of
        // textures (a scene's first minutes) then drains in fewer frames.
        static PER_FRAME_MB: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let asked = *PER_FRAME_MB.get_or_init(|| {
            std::env::var("VICTORY_TEXTURE_STAGE_MB").ok().and_then(|v| v.trim().parse::<u64>().ok())
        });
        let per_frame = match asked {
            Some(mb) => mb << 20,
            None => {
                let base = staging_budget_per_frame(memory.map(|[budget, ..]| budget));
                // (`VICTORY_RESIDENCY=1` with 32 GiB of RAM or less: 128 MiB.)
                if crate::residency::limited_host_ram() { base.min(128 << 20) } else { base }
            }
        };
        static FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
        static SPENT: AtomicU64 = AtomicU64::new(0);
        let frame = crate::frame::current();
        if FRAME.swap(frame, Ordering::Relaxed) != frame {
            SPENT.store(0, Ordering::Relaxed);
        }
        // No more of them are made while the card has no room
        // (`resource::room`): by what is alive now, not by what was ever
        // staged (4 GB in all, after which later textures stayed empty for
        // the run). The ones nothing names any more are let go, which
        // makes room again: so the slots are still looked at (the pass
        // returned here, and a slot whose texture had been streamed out
        // kept its host copy for as long as the card was full).
        let mut room = crate::resource::room(memory);
        // A bake draw's own textures (`State::early_textures`), and whether
        // this run is for them alone: then nothing of the queue's upkeep is
        // done, which a pass of this frame did or will do.
        let sources = bake::FIRST.take();
        let only = sources.as_ref().is_some_and(|s| s.1);
        // Bytes uploaded by this pass since the card was last asked
        // whether it has room: asked again every 32 MiB (a pass may upload
        // 192 MB and more, and one asking a pass let the queue run some
        // 400 MB past its line while the world loaded: run 193).
        let mut since_asked = 0u64;
        if !room && !only {
            HEAP_TEXTURES_FULL.fetch_add(1, Ordering::Relaxed);
            once!("textures picked by index: the card has no room for more; they wait");
        }
        let mut refused = 0;
        // Textures made from their small levels this pass for want of room
        // (`resource::make_small`), at most `SMALL_PER_PASS`.
        let mut small_made = 0u32;
        // Room again: the slots held back while the card was full are due
        // now (`full_card_pass`).
        if room && !only {
            host.texture_slots_room(frame);
            // And the textures made small for want of room get their levels,
            // a part each pass (their copies are made at the next pass; the
            // queue asks for room every 32 MiB).
            if crate::resource::small_when_full() {
                crate::resource::grow_small(GROW_PER_PASS);
            }
        } else if !only
            && crate::resource::small_when_full()
            && let Some(free) = crate::pool::texture_room().checked_sub(GROW_KEEP_FREE).filter(|&f| f > 0)
        {
            // No room on the card, but blocks of the texture pool that are
            // the card's already stand partly free: copies grown there take
            // no more of it, and the small ones they replace go back there.
            crate::resource::grow_small(free.min(GROW_PER_PASS));
        }
        if !only {
            // Slots whose texture's memory the runtime mapped, unmapped or
            // wrote since the last pass are due again.
            host.texture_slots_remapped(frame);
            host.texture_slots_short(frame);
            // The slots of textures whose first level with memory (levels on
            // demand), or whose host copy for one with more levels, changed since
            // the last pass are made again from it; those whose new view's upload
            // has run are made from that.
            host.texture_views_remade();
            host.texture_slots_flip();
        }
        // And with room, the textures whose upload left a held level
        // without the card's memory are uploaded again.
        if room && !only {
            host.texture_slots_waiting(frame);
        }
        let baking = crate::texture::BAKING.get();
        // (A run for a draw's own textures alone needs none of the queue's
        // others, and leaves the counts as the last whole pass had them.)
        let (mut due, census) = if only {
            Default::default()
        } else {
            host.texture_slots_due(frame, if baking { 1 << 16 } else { 4096 })
        };
        // (Those that are due later after all that are due.)
        let on_time = due.len();
        if baking {
            let known: std::collections::HashSet<u32> = due.iter().map(|&(index, _)| index).collect();
            static AHEAD: AtomicU64 = AtomicU64::new(u64::MAX);
            let again = AHEAD.swap(frame, Ordering::Relaxed) == frame;
            let (ahead, _) = host.texture_slots_due(frame + BAKE_AHEAD[usize::from(again)], 1 << 16);
            due.extend(ahead.into_iter().filter(|(index, _)| !known.contains(index)));
        }
        if !only {
            HEAP_TEXTURES_WAITING.store(census[0], Ordering::Relaxed);
            for (count, now) in HEAP_TEXTURES_QUEUE.iter().zip(census) {
                count.store(now, Ordering::Relaxed);
            }
        }
        // The bake draw's own come first, due or not, and once.
        let sourced = match &sources {
            Some((slots, _)) => {
                let first = host.texture_slots_queued(slots);
                due.retain(|d| !first.iter().any(|f| f.0 == d.0));
                let n = first.len();
                due.splice(0..0, first);
                n
            }
            None => 0,
        };
        let mut sourced_bytes = 0u64;
        // Where the card's memory is, and what the due slots would need
        // (`VICTORY_CARD_ACCOUNTING=1`; a line when the card first has no
        // room, and every five seconds after it).
        if !only {
            Self::card_accounting(heap, host, frame, room);
        }
        // The frames in about four seconds, between 16 and 256: how long a
        // slot with nothing to upload waits at most for its next look. In
        // frames alone it was 120: four minutes at the opening cutscene's
        // half a frame per second, while the title streams by the clock.
        // (About a second before the runtime told of the memory it maps:
        // the looks are now only for what that does not tell.)
        static PASSED: AtomicU64 = AtomicU64::new(0);
        let now = crate::host::now_ms();
        let took = if only { 100 } else { now.saturating_sub(PASSED.swap(now, Ordering::Relaxed)).max(1) };
        // (`took` is since the last pass, of any heap and list: several a
        // frame, so this was often 256 frames, 13-18 s at 14-20 frames a
        // second; `VICTORY_TEXTURE_LOOK_MS` counts by the frame's time.)
        let most = match look_ms() {
            Some(ms) => (ms / frame_ms(frame, now)).clamp(1, 256),
            None => (4000 / took).clamp(16, 256),
        };
        // What a table entry of a texture a shader samples says.
        let sampled = UsedResource {
            kind: ResourceType::Srv,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 8,
            user_data: 0,
            slot: 0,
        };
        // Also within a time per pass: the pass runs on a thread that
        // records the frame, and making and staging 192 MB of textures took
        // 1.6-2.2 s of each of the world's first twenty frames (run 20).
        // The rest waits for the next frames, as it does past the bytes.
        static SPAN_MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        let span = std::time::Duration::from_millis(*SPAN_MS.get_or_init(|| {
            std::env::var("VICTORY_TEXTURE_STAGE_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(250)
        }));
        // A backlog (a scene's first minutes: 22,000 slots due, 2-3 minutes of black
        // surfaces at 192 MB a frame) gets three times the bytes and the time until it
        // drains; `VICTORY_TEXTURE_CATCHUP=0` keeps the plain budget.
        static CATCHUP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let catchup = *CATCHUP.get_or_init(|| std::env::var_os("VICTORY_TEXTURE_CATCHUP").is_none_or(|v| v != "0"));
        let (per_frame, span) = if catchup && on_time >= 1024 { (per_frame * 3, span * 3) } else { (per_frame, span) };
        // A run made early (`State::early_textures`) has a budget of its
        // own: its bytes on top of what the frame has spent so far.
        // (Not `most`: that is the longest wait between looks, used below.)
        let (span, bytes_at_most) = match PASS_BUDGET.get() {
            Some((ms, bytes, _)) => {
                (std::time::Duration::from_millis(ms), SPENT.load(Ordering::Relaxed).saturating_add(bytes))
            }
            None => (span, per_frame),
        };
        // (`VICTORY_RESIDENCY=1`, codec-d/cool_fox: the frame's ceiling while
        // the system is short of memory, after the catch-up and early budgets;
        // not for a bake, which samples its textures at once.)
        let required = PASS_BUDGET.get().is_some_and(|(_, _, bake)| bake);
        let bytes_at_most = if required || asked.is_some() {
            bytes_at_most
        } else {
            crate::residency::prefetch_limit(
                bytes_at_most,
                crate::residency::pressured(),
                crate::residency::critical_commit(),
                crate::residency::limited_host_ram(),
                crate::texture::live_staging_bytes(),
            )
        };
        let began = std::time::Instant::now();
        if !only {
            BAKE_SERVED.store(0, Ordering::Relaxed);
        }
        let mut served = true;
        for (n, (index, write)) in due.into_iter().enumerate() {
            // One of a bake draw's own: now, whatever the budget and the
            // card's room, up to bytes of its own.
            let source = n < sourced && sourced_bytes < bake::at_most();
            if n < sourced && !source {
                once!("a decoration bake draw samples more than VICTORY_BAKE_SOURCES_MB megabytes of textures not on the card yet: the rest take their turn");
            }
            if !source && (SPENT.load(Ordering::Relaxed) >= bytes_at_most || began.elapsed() > span) {
                served = false;
                break;
            }
            // One of a bake draw's own is made as the bake's are: its upload
            // waits for title memory that is being remapped.
            if sourced > 0 {
                crate::texture::BAKING.set(baking || (source && bake_exact()));
            }
            let baking = baking || source;
            // A placed texture whose memory is not mapped (not streamed in
            // yet, or streamed out again: the heap keeps tens of thousands
            // of such views) gets no host texture; looked at again soon (a
            // title writes a texture's view before its pages are mapped,
            // and the pass runs early in a frame). One of which some is
            // mapped (a texture streaming in: its smaller mips lie at the
            // start of its memory and arrive first) is uploaded with what
            // is there, and again when more is. (It was uploaded again
            // every 120 frames, changed or not; and asked by its first
            // page alone, one whose first page is the one missing counted
            // as not there.)
            // A slot uploaded whole is looked at again a few times
            // (`RECHECK_FRAMES`): the title writes a texture's view, and
            // may fill the texture's memory itself only afterwards, with
            // no descriptor write and nothing from the runtime to tell of
            // it. The host copy then kept what the memory held at the
            // first look for the rest of the run. The look reads 48 KiB;
            // only a changed texture is uploaded again.
            // `VICTORY_HEAP_RECHECK=0`: uploaded once, as before.
            // One found changed by such a look is looked at in the next frame
            // again: the textures left that change unnoticed are ones the
            // title paints all the time through another view of their pages
            // (all their blocks are shown at other addresses too), and each
            // was shown four frames late, over and over.
            let mut again_in = RECHECK_FRAMES[0];
            if let Some((at, len, print, looks, uploaded)) = host.texture_slot_checked(index) {
                if crate::texture::fingerprint(at, len) == print {
                    HEAP_TEXTURES_RECHECKED[0].fetch_add(1, Ordering::Relaxed);
                    match RECHECK_FRAMES.get(usize::from(looks) + 1) {
                        Some(wait) => {
                            host.texture_slot_recheck(index, write, frame + wait, (at, len), print, looks + 1, uploaded)
                        }
                        None => host.texture_slot_done(index, write, None),
                    }
                    continue;
                }
                if recheck_soon() {
                    again_in = 1;
                }
                let n = HEAP_TEXTURES_RECHECKED[1].fetch_add(1, Ordering::Relaxed);
                if n < 200 || n.is_multiple_of(1000) {
                    // Whether its pages are the title's at other addresses
                    // too: what is written there is told of there alone.
                    let elsewhere = crate::inplace::shown_elsewhere(at as usize & !0xffff, (at + len) as usize);
                    let first = heap.handle(index).and_then(crate::descriptor::view).map_or(0, |view| match view {
                        View::Placed(false, _, desc) => crate::resource::first_mip(&desc),
                        _ => 0,
                    });
                    tracing::warn!(
                        first_level = first,
                        blocks_shown_elsewhere = elsewhere.len(),
                        slot = index,
                        address = format_args!("{at:#x}"),
                        bytes = len,
                        frames_after_upload = frame.saturating_sub(uploaded),
                        looks,
                        changed = n + 1,
                        "a texture picked by index changed after its upload with nothing to tell of it: uploaded again"
                    );
                }
            }
            let mut partly = None;
            let mut there = None;
            if let Some(View::Placed(false, resource, desc)) = heap.handle(index).and_then(crate::descriptor::view) {
                let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
                let first = crate::resource::first_mip(&desc);
                let len = crate::resource::placed_bytes_from(&resource, first).unwrap_or(1);
                let mapped = crate::texture::mapped_bytes(address as *const u8, len as usize);
                if mapped == 0 {
                    if source {
                        bake::done(0, 0, 1, 0);
                    }
                    HEAP_TEXTURES_AWAY.fetch_add(1, Ordering::Relaxed);
                    // Streamed out: what the slot showed is let go.
                    host.texture_slot_gone(index);
                    host.texture_slot_later(index, write, frame, most);
                    continue;
                }
                host.texture_slot_here(index);
                there = Some(mapped);
                if mapped < len {
                    // (One of a bake draw's own is left so only if the
                    // host slot shows what was uploaded then.)
                    if mapped <= host.texture_slot_mapped(index)
                        && !(source
                            && !heap.handle(index).is_some_and(|handle| host.texture_slot_made_from(index, handle)))
                    {
                        if source {
                            bake::done(0, 0, 0, 1);
                        }
                        HEAP_TEXTURES_PARTLY[0].fetch_add(1, Ordering::Relaxed);
                        host.texture_slot_later(index, write, frame, most);
                        continue;
                    }
                    if !crate::texture::committed(address as *const u8, 1) {
                        HEAP_TEXTURES_PARTLY[2].fetch_add(1, Ordering::Relaxed);
                    }
                    partly = Some(mapped);
                }
            }
            // A texture object the host renders to or writes holds the
            // host's own contents: nothing to bring up to date, and this
            // pass is no use of it (its host copy is made when something
            // uses it, and its slots then: `descriptor::make_waiting`).
            if let Some(View::Shader(object, _)) = heap.handle(index).and_then(crate::descriptor::view)
                && crate::resource::buffer_bytes(object as This).is_none()
                && !crate::resource::title_fills(object as This)
            {
                host.texture_slot_done(index, write, None);
                continue;
            }
            // From here on a host texture is made: not without room. The
            // slot stays due.
            // Not so a slot already made from this very view: its host
            // texture exists, and uploading it again takes none of the
            // card's memory. It was refused all the same, so a texture the
            // title filled after its first upload kept its empty host copy
            // from the moment the card reached the line, which is the first
            // world frame in eight launches of nine: the same slots were
            // found changed again at every pass and never uploaded (run
            // 179: 33,000 such findings), and the main character's face
            // had its colour only in the launches that entered the world
            // under the line. `VICTORY_REUPLOAD_WHEN_FULL=0`: refused, as
            // before.
            if !room && !source {
                let has_its_texture = reupload_when_full()
                    && heap.handle(index).is_some_and(|handle| host.texture_slot_made_from(index, handle));
                if !has_its_texture {
                    // Not admitted whole: the texture is made from its small
                    // levels instead of waiting (`resource::make_small`), so its
                    // slot shows it, blurred, not the neutral texture or the
                    // texture it showed before (black faces and models indoors);
                    // it grows when there is room (`resource::grow_small`).
                    // From cxchhh's trustno1-coder/VIctory-NVIDIA 38b983ea2.
                    let small = crate::resource::small_when_full()
                        && if small_made >= SMALL_PER_PASS {
                            crate::resource::SMALL_WHY[7].fetch_add(1, Ordering::Relaxed);
                            false
                        } else if !crate::resource::small_room(memory) {
                            crate::resource::SMALL_WHY[8].fetch_add(1, Ordering::Relaxed);
                            false
                        } else {
                            match heap.handle(index).and_then(crate::descriptor::view) {
                                Some(View::Shader(object, _)) => crate::resource::make_small(object as This),
                                // A texture placed in the title's heap (what
                                // the title streams in, a face's skin among
                                // them): its resource, as `placed_texture`
                                // finds it.
                                Some(View::Placed(false, resource, desc)) if resource[0] != 1 => {
                                    let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
                                    crate::resource::texture_at(address, &resource).is_some_and(crate::resource::make_small)
                                }
                                other => {
                                    crate::resource::SMALL_WHY[9].fetch_add(1, Ordering::Relaxed);
                                    let kind = match other {
                                        None => 0,
                                        Some(View::Placed(false, ..)) => 1,
                                        Some(View::Unordered(..) | View::Placed(true, ..)) => 2,
                                        Some(_) => 3,
                                    };
                                    crate::resource::SMALL_NO_VIEW[kind].fetch_add(1, Ordering::Relaxed);
                                    false
                                }
                            }
                        };
                    if !small {
                        refused += 1;
                        if let Some(handle) = heap.handle(index) {
                            host.texture_slot_waits(index, handle);
                        }
                        if full_card_pass() {
                            // Held back for the frames of about four seconds
                            // (`most`), or until the card has room; the pass
                            // goes on, within a count that bounds one pass.
                            host.texture_slot_held(index, write, frame + most);
                            if refused > 1024 {
                                break;
                            }
                        } else if refused > 256 {
                            break;
                        }
                        continue;
                    }
                    small_made += 1;
                } else {
                    let n = HEAP_TEXTURES_REUPLOADED_FULL.fetch_add(1, Ordering::Relaxed) + 1;
                    if n == 1 || n.is_multiple_of(500) {
                        tracing::info!(
                            so_far = n,
                            slot = index,
                            "a texture already on the card is brought up to date although the card has no room for new ones"
                        );
                    }
                }
            }
            // (`VICTORY_RESIDENCY=1`: no new host texture or staging while
            // commit is short; after the unmapped slots above were let go.)
            if !crate::residency::admit_texture_pass(required || source) {
                served = false;
                break;
            }
            // A slot that shows the texture by an earlier view of it (one
            // from another level) goes on doing so until the upload of what
            // the new one shows has run.
            let shows_other = !baking
                && crate::resource::held_only()
                && heap.handle(index).is_some_and(|handle| host.texture_slot_shows_other(index, handle));
            // A slot that shows nothing of it yet, or something else, shows it
            // when the upload has run too.
            let late = !shows_other
                && !baking
                && crate::descriptor::host::show_after()
                && heap.handle(index).is_some_and(|handle| !host.texture_slot_made_from(index, handle));
            let view = heap.handle(index).and_then(|handle| {
                if shows_other || late { crate::descriptor::view(handle) } else { host.mirror(index, handle, true) }
            });
            let at_once = || {
                if late && let Some(handle) = heap.handle(index) {
                    let _ = host.mirror(index, handle, true);
                }
            };
            let placed = view.as_ref().and_then(crate::descriptor::host::placed_texture);
            let resource = match placed.as_ref().or(view.as_ref()) {
                Some(&View::Shader(resource, _)) => resource as This,
                _ => {
                    at_once();
                    host.texture_slot_done(index, write, None);
                    continue;
                }
            };
            let texture = crate::resource::host_resource(resource);
            // No host copy for want of the card's memory: the slot stays in
            // the queue and is looked at again once the card may have room
            // (marked done, it was never uploaded, #256).
            if texture.is_none() && crate::resource::retrying(resource) {
                host.texture_slot_held(index, write, frame + 1);
                continue;
            }
            let title_fills = texture.is_some_and(crate::texture::title_written);
            if !title_fills {
                at_once();
                // a render target, a depth or unordered access texture: the host's own
                host.texture_slot_done(index, write, None);
                continue;
            }
            // A texture that has a staging buffer now is one draws read
            // through a table: they upload it, and check it at every
            // submission that samples it.
            let tabled = crate::texture::is_staged(resource);
            // The host copy holds these very bytes: nothing to upload.
            let first = match (&placed, &view) {
                (Some(_), Some(View::Placed(_, _, desc))) => crate::resource::first_mip(desc),
                _ => 0,
            };
            let same = !tabled && crate::texture::unchanged(resource, first);
            if same {
                HEAP_TEXTURES_SAME.fetch_add(1, Ordering::Relaxed);
                if shows_other && let Some(handle) = heap.handle(index) {
                    let _ = host.mirror(index, handle, true);
                }
                // Its bytes are in, or on the way there in a list before.
                if late && texture.is_some_and(crate::pool::fresh) && !crate::texture::ahead::there(resource) {
                    if let Some(handle) = heap.handle(index) {
                        host.texture_slot_show_after(list, index, handle);
                    }
                } else {
                    at_once();
                }
                let again = partly.map(|mapped| (frame + 1, mapped));
                let memory = if again.is_none() && heap_recheck() { crate::texture::title_span(resource, first) } else { None };
                match memory {
                    Some((at, len)) => {
                        let print = crate::texture::fingerprint(at, len);
                        host.texture_slot_recheck(index, write, frame + again_in, (at, len), print, 0, frame);
                    }
                    None => host.texture_slot_done(index, write, again),
                }
                continue;
            }
            // The first upload of a texture no list has used: on a queue of
            // its own, and the slot shows it as soon as that has run.
            let ahead = if late && !tabled && texture.is_some_and(crate::pool::fresh) {
                crate::texture::ahead::take(resource, first, there.filter(|_| partly.is_none()).unwrap_or(u64::MAX))
            } else {
                None
            };
            if let Some(ahead) = &ahead {
                use crate::texture::ahead::Taken;
                let (Taken::New(job) | Taken::Known(job)) = ahead;
                if let Some(handle) = heap.handle(index) {
                    host.texture_slot_show_ahead(job, index, handle);
                }
                if let Taken::New(job) = ahead {
                    crate::texture::ahead::send(job);
                }
            }
            let late = late && ahead.is_none();
            if let Some(view) = &view
                && ahead.is_none()
            {
                // (What was found mapped of it a moment ago is not asked
                // again, unless the host copy may need more.)
                crate::texture::PICKING.set(Some(there.filter(|_| partly.is_none()).unwrap_or(u64::MAX)));
                let _ = crate::residency::take_staging_deferred();
                readable(list, sampled.kind, view);
                crate::texture::PICKING.set(None);
            }
            // A staging buffer refused or put off (`crate::residency`) leaves
            // the slot due: marking it served would lose its only retry.
            if ahead.is_none()
                && (crate::residency::take_staging_deferred() || crate::residency::upload_refused())
            {
                served = false;
                break;
            }
            if let Some((since, waited, away)) = host.texture_slot_since(index) {
                use crate::texlate::{Kind, note};
                note(if waited { Kind::Waited } else { Kind::Ready }, since);
                note(Kind::Noticed, away);
            }
            if shows_other && let Some(handle) = heap.handle(index) {
                host.texture_slot_flip(list, index, handle);
            }
            if late && let Some(handle) = heap.handle(index) {
                host.texture_slot_show_after(list, index, handle);
            }
            #[cfg(feature = "diagnostics")]
            if crate::book::on()
                && let Some(texture) = texture.filter(|t| crate::pool::fresh(t))
            {
                use windows::core::Interface;
                let raw = texture.as_raw() as usize;
                let asked = crate::host::submissions();
                list.defer_host(move || {
                    let (started, finished) = crate::host::submissions();
                    crate::book::note(raw, || {
                        format!(
                            "; upload for slot {index} recorded at submissions {asked:?}, sent as submission {started} (finished {finished}) at {:.3} s",
                            crate::host::now_ms() as f64 / 1e3
                        )
                    });
                });
            }
            // A texture view the host refuses removes the device: name it.
            static GONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !GONE.load(Ordering::Relaxed)
                && let Some(why) = crate::descriptor::host::device_removed()
            {
                GONE.store(true, Ordering::Relaxed);
                let text: String = format!("{view:?}").chars().take(300).collect();
                tracing::error!(why, slot = index, "the host device went while textures picked by index were made ready; last: {text}");
                crate::host::log_removal_context();
                return;
            }
            let (bytes, whole) = crate::texture::staged(resource, there.is_none()).unwrap_or((0, true));
            // Not all of it there: looked at again next frame, and from
            // then on as a slot with nothing new (a placed texture: until
            // more of it is mapped; a texture object at an address the
            // title mapped: again in 120 frames, as before).
            let again = match partly {
                Some(mapped) => Some((frame + 1, mapped)),
                None => (!whole).then_some((frame + 120, 0)),
            };
            if again.is_some() {
                HEAP_TEXTURES_PARTLY[1].fetch_add(1, Ordering::Relaxed);
            }
            if source {
                bake::done(1, if tabled { 0 } else { bytes }, 0, 0);
                sourced_bytes += bytes;
            }
            if tabled {
                // Nothing was staged here, so nothing is counted or spent,
                // and the staging buffer stays: taking it away made the
                // next draw that reads the texture through a table stage,
                // detile and upload all of it once more.
                HEAP_TEXTURES_TABLED.fetch_add(1, Ordering::Relaxed);
                host.texture_slot_done(index, write, again);
                continue;
            }
            // Uploaded: the list holds the staging buffer until it has run;
            // a table read, or the next look at a texture not all mapped
            // yet, makes it anew. (Kept for those until now: every partly
            // streamed texture of the heap held a staging buffer of its full
            // size for good.)
            let memory = if again.is_none() && heap_recheck() {
                crate::texture::staged_memory(resource)
            } else {
                None
            };
            crate::texture::unstage(resource);
            SPENT.fetch_add(bytes, Ordering::Relaxed);
            since_asked += bytes;
            if room && since_asked >= 32 << 20 {
                since_asked = 0;
                room = crate::resource::room(crate::host::host().and_then(|h| h.video_memory()));
            }
            HEAP_TEXTURE_BYTES.fetch_add(bytes, Ordering::Relaxed);
            HEAP_TEXTURES.fetch_add(1, Ordering::Relaxed);
            match memory {
                // Whole and uploaded: looked at again (see above).
                Some((at, len)) => {
                    let print = crate::texture::fingerprint(at, len);
                    host.texture_slot_recheck(index, write, frame + again_in, (at, len), print, 0, frame);
                }
                None => host.texture_slot_done(index, write, again),
            }
        }
        if sourced > 0 {
            crate::texture::BAKING.set(baking);
        }
        if baking && served {
            BAKE_SERVED.store(host.texture_news().0 + 1, Ordering::Relaxed);
        }
    }

    /// For the frame listing, after a dropped dispatch's line: its group
    /// counts and the compute root arguments it was recorded with (root
    /// constants as hex dwords, root views with the title buffer they
    /// point into). A program that does not translate has no bindings to
    /// list; these say which memory it would have read and written (the
    /// ray-tracing structure builder passes its buffers this way).
    #[cfg(feature = "diagnostics")]
    fn list_dropped_roots(&self, groups: [u32; 3]) {
        crate::capture::op(0, || {
            use std::fmt::Write;
            let [x, y, z] = groups;
            let mut text = format!("  its roots ({x}x{y}x{z}):");
            for (slot, root) in self.compute.iter().enumerate() {
                match root {
                    Root::None => {}
                    Root::Table(a) => {
                        let _ = write!(text, " {slot}=table {a:#x}");
                    }
                    Root::Constants(v) => {
                        let _ = write!(text, " {slot}=constants {:x?}", &v[..v.len().min(48)]);
                    }
                    Root::View(a) => {
                        let _ = write!(text, " {slot}=view {a:#x}");
                        match crate::shadow::extent(*a) {
                            Some((start, len)) => {
                                let _ = write!(text, " in buffer {start:#x}+{len:#x}");
                            }
                            None => text.push_str(" in no buffer"),
                        }
                    }
                }
            }
            text
        });
    }

    /// Diagnostics: the second stamp around a draw just recorded, with the
    /// draw's pipeline.
    #[cfg(feature = "diagnostics")]
    fn stamp_draw(&self, list: &HostList, stamp: Option<usize>) {
        if stamp.is_none() {
            return;
        }
        let name = crate::pipeline::host_pipeline(self.pipeline as This).map_or("?", |p| p.name.as_str());
        crate::host::rtstamps::after(&list.list, stamp, crate::host::rtstamps::Kind::Draw, self.pipeline, name);
    }

    /// Diagnostics: the draw just recorded, if it is asked about
    /// ([`crate::host::seen::drawn`]): what it was asked with.
    #[cfg(feature = "diagnostics")]
    fn drawn(&self, list: &HostList, begun: bool, asked: u32) {
        if !begun {
            return;
        }
        let name = crate::pipeline::host_pipeline(self.pipeline as This).map_or("?", |p| p.name.as_str());
        let target = if self.depth != 0 { self.depth } else { self.targets.first().copied().unwrap_or(0) };
        crate::host::seen::drawn::end(&list.list, begun, (self.pipeline, name), asked, target);
    }

    /// Diagnostics: what kind of dispatch `p` is, for the stamps around it.
    #[cfg(feature = "diagnostics")]
    fn stamp_kind(&self, p: &HostPipeline) -> crate::host::rtstamps::Kind {
        use crate::host::rtstamps::Kind;
        if crate::pipeline::is_builder(self.pipeline as This) {
            Kind::Builder
        } else if p.stages.iter().any(|s| s.translated().host.root_srvs.contains(&victory_shader::emit::SLOT_MEMORY)) {
            Kind::Walks
        } else {
            Kind::Other
        }
    }

    /// Runs a dispatch on the host.
    pub(crate) fn dispatch(&mut self, list: &HostList, x: u32, y: u32, z: u32, flags: u32) {
        // It may write the arguments a window holds clamped.
        self.window = None;
        #[cfg(feature = "diagnostics")]
        if crate::pipeline::is_skipped(self.pipeline as This) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            crate::pipeline::note_drop(self.pipeline as This);
            return;
        }
        // The ray-tracing structure builder's stages run all or none.
        if crate::pipeline::is_builder(self.pipeline as This) && !crate::pipeline::builder_runs() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "diagnostics")]
            {
                crate::pipeline::note_builder_drop();
                self.list_dropped_roots([x, y, z]);
            }
            return;
        }
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            once!(
                pipeline = format_args!("{:#x}", self.pipeline),
                "a dispatch without a host pipeline dropped"
            );
            DROPPED.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "diagnostics")]
            {
                crate::pipeline::note_drop(self.pipeline as This);
                self.list_dropped_roots([x, y, z]);
            }
            return;
        };
        if !p.compute {
            once!("a dispatch with a graphics pipeline");
            return;
        }
        if !self.bind(list, p, true) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            // A stage of the structure builder that cannot be bound is a
            // dropped stage: the others stop too.
            if crate::pipeline::is_builder(self.pipeline as This) {
                crate::pipeline::builder_rests("one of its dispatches could not be bound");
            }
            return;
        }
        if self.keep_earlier(list, p) && !self.bind(list, p, true) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            return;
        }
        #[cfg(feature = "diagnostics")]
        list.note_op(|| self.op_text(format!("dispatch {x}x{y}x{z}"), true));
        #[cfg(feature = "diagnostics")]
        if crate::pipeline::is_builder(self.pipeline as This) {
            crate::capture::op(list as *const _ as usize, || format!("builder {}", p.name));
            self.list_dropped_roots([x, y, z]);
        }
        // Counted in threads: whole groups of them, and the program is told
        // how many of the last one run, where it asks (its `bind` set that to
        // all of them).
        let size = (flags & THREAD_DIMENSIONS != 0 && thread_dimensions())
            .then(|| p.stages.first().and_then(|s| s.translated().threads))
            .flatten();
        let threads = [x, y, z];
        let [x, y, z] = size.map_or(threads, |size| dispatch_groups(threads, size));
        if size.is_some() {
            if !crate::pipeline::is_builder(self.pipeline as This) {
                once!(pipeline = p.name, "a dispatch counted in threads that is not the structure builder's");
            }
            if let Some((param, word)) = compute_word(p, victory_shader::emit::USER_DISPATCH_THREADS_X) {
                // SAFETY: an open list; the root signature has the word.
                unsafe { list.list.SetComputeRoot32BitConstant(param, threads[0], word) };
            }
        }
        // A program of paired groups (`USER_DISPATCH_PAIRS_X`): half as many
        // host groups along X, each running two of the console's, and the
        // program told the console's count; or one by one, told 0.
        let x = paired_groups(list, p, x);
        #[cfg(feature = "diagnostics")]
        crate::host::rtstamps::note_groups(p.pso.as_raw() as usize, u64::from(x) * u64::from(y) * u64::from(z));
        #[cfg(feature = "diagnostics")]
        let stamp = crate::host::rtstamps::before(&list.list);
        #[cfg(feature = "diagnostics")]
        let begun = crate::host::seen::drawn::begin_dispatch(&list.list);
        // SAFETY: an open list with everything set.
        unsafe { list.list.Dispatch(x, y, z) };
        #[cfg(feature = "diagnostics")]
        crate::host::seen::drawn::end(&list.list, begun, (self.pipeline, &p.name), 1 << 31 | x.wrapping_mul(y).wrapping_mul(z), 0);
        #[cfg(feature = "diagnostics")]
        crate::host::seen::passes::ran(list, &p.name);
        #[cfg(feature = "diagnostics")]
        if stamp.is_some() {
            crate::host::rtstamps::after(&list.list, stamp, self.stamp_kind(p), p.pso.as_raw() as usize, &p.name);
        }
        self.buffers_written();
        DISPATCHED.fetch_add(1, Ordering::Relaxed);
        if let Some(role) = p.stages.first().and_then(|s| s.shader.ambient)
            && crate::ambient::on()
            && self.ambient(list, p, role)
        {
            self.host_pipeline = 0;
            self.host_roots[1] = 0;
        }
        if p.stages.first().is_some_and(|s| s.shader.probe.is_some()) {
            self.light_probe(list, p, true);
        }
        if p.stages.first().is_some_and(|s| s.shader.upscales) {
            use crate::host::steady::{CONSTANTS, DEPTH, VECTORS};
            let texture = |at| self.table_texture(p.stages.first()?.translated(), at);
            if let (Some(depth), Some(vectors)) = (texture(DEPTH), texture(VECTORS)) {
                let constants = match self.roots_ref(true).get(usize::from(CONSTANTS.0)) {
                    Some(Root::Table(table)) => table + u64::from(CONSTANTS.1) * 4,
                    _ => 0,
                };
                crate::host::steady::take(list, depth, vectors, constants);
            } else {
                once!("the upscaling pass has its inputs elsewhere: no frames are generated");
            }
        }
    }

    /// Before a bound program that reads a buffer it writes as it was when the
    /// step began ([`crate::earlier`]): the copy it reads, once behind each
    /// barrier of the title's. Whether it was taken: the program is to be
    /// bound again.
    fn keep_earlier(&mut self, list: &HostList, p: &HostPipeline) -> bool {
        use victory_shader::emit::SLOT_EARLIER;
        let Some(stage) = p.stages.first().filter(|s| s.root_uavs.iter().any(|u| u.0 == SLOT_EARLIER)) else {
            return false;
        };
        let t = stage.translated();
        let state = t.used.iter().find(|u| u.kind == ResourceType::Uav && u.root == RootType::Table && u.stride >= 4);
        let Some(now) = state.and_then(|u| self.table_handle(t, true, ResourceType::Uav, (u.slot, u.table_offset_dwords))) else {
            once!(pipeline = p.name, "a program that reads a buffer as it was has it elsewhere");
            return false;
        };
        if self.earlier == Some(now.ptr) || !crate::earlier::keep(list, now) {
            return false;
        }
        self.earlier = Some(now.ptr);
        self.host_pipeline = 0;
        self.host_roots[1] = 0;
        true
    }

    /// The title texture a compute program of the bound pipeline reads through
    /// a table, at (root parameter, dwords into the table).
    fn table_texture(&self, t: &crate::pipeline::Translated, (slot, offset): (u8, u32)) -> Option<This> {
        t.used.iter().find(|u| {
            u.kind == ResourceType::Srv && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, offset)
        })?;
        let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else {
            return None;
        };
        match crate::descriptor::view(table + u64::from(offset) * 4)? {
            View::Shader(texture, _) => Some(texture as This),
            _ => None,
        }
    }

    /// The stand-in for the indirect light after a dispatch of `p`
    /// (`crate::ambient`). Whether it recorded anything.
    fn ambient(&self, list: &HostList, p: &HostPipeline, role: crate::ambient::Role) -> bool {
        use crate::ambient::{AIR, DEPTH, LIGHT, RADIANCE, Role, Views};
        let Some(t) = p.stages.first().map(|s| s.translated()) else {
            return false;
        };
        let entry = |kind: ResourceType, at: (u8, u32)| self.table_view(t, true, kind, at);
        let at = match role {
            Role::Resolve => LIGHT,
            Role::Radiance => RADIANCE,
            Role::Air => AIR,
        };
        let image = entry(ResourceType::Uav, at);
        let depth = match role {
            Role::Resolve => entry(ResourceType::Srv, DEPTH),
            Role::Radiance | Role::Air => image,
        };
        let (Some((of, image)), Some((seen, depth))) = (image, depth) else {
            once!(?role, "no stand-in for the indirect light: other tables");
            return false;
        };
        // (R32_UINT holding R9G9B9E5; R11G11B10_FLOAT.)
        let format = if role == Role::Resolve { 42 } else { 26 };
        let volume = of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
        if of.Format.0 != format || (seen.Width, seen.Height) != (of.Width, of.Height) || volume != (role == Role::Air) {
            once!(?role, format = of.Format.0, "no stand-in for the indirect light: another image");
            return false;
        }
        crate::ambient::after(list, role, &Views {
            image,
            depth,
            size: [of.Width as u32, of.Height],
            slices: u32::from(of.DepthOrArraySize),
        })
    }

    /// The view a shader of the bound pipeline reads through a table, at
    /// (root parameter, dwords into the table): its texture's or buffer's
    /// description and its place in the bound view heap. Tables made afresh
    /// for the draw are found where they were made (`ambient_tables`).
    fn table_view(
        &self,
        t: &crate::pipeline::Translated,
        compute: bool,
        kind: ResourceType,
        (slot, offset): (u8, u32),
    ) -> Option<(D3D12_RESOURCE_DESC, D3D12_GPU_DESCRIPTOR_HANDLE)> {
        let heap = (self.heaps[0] != 0).then(|| crate::descriptor::heap(self.heaps[0] as This).host()).flatten()?;
        t.used.iter().find(|u| {
            u.kind == kind && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, offset)
        })?;
        let Some(Root::Table(table)) = self.roots_ref(compute).get(usize::from(slot)) else {
            return None;
        };
        let resource = match crate::descriptor::view(table + u64::from(offset) * 4)? {
            View::Shader(r, _) | View::Unordered(r, ..) => r,
            _ => return None,
        };
        let start = match self.ambient_tables.iter().find(|m| m.0 == slot) {
            Some(m) => m.1,
            None => self.user_value(compute, slot, RootType::Table, 0),
        };
        let host = crate::resource::host_resource(resource as This)?;
        // SAFETY: a live resource.
        let desc = unsafe { host.GetDesc() };
        Some((desc, heap.gpu_handle((start + offset * 4) / 32)))
    }

    /// The place in the bound view heap of the view a shader of the bound
    /// pipeline reads through a table at (root parameter, dwords into the
    /// table), whatever it views (buffers too).
    fn table_handle(
        &self,
        t: &crate::pipeline::Translated,
        compute: bool,
        kind: ResourceType,
        (slot, offset): (u8, u32),
    ) -> Option<D3D12_GPU_DESCRIPTOR_HANDLE> {
        let heap = (self.heaps[0] != 0).then(|| crate::descriptor::heap(self.heaps[0] as This).host()).flatten()?;
        t.used.iter().find(|u| {
            u.kind == kind && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, offset)
        })?;
        let start = match self.ambient_tables.iter().find(|m| m.0 == slot) {
            Some(m) => m.1,
            None => self.user_value(compute, slot, RootType::Table, 0),
        };
        Some(heap.gpu_handle((start + offset * 4) / 32))
    }

    /// The light probe after a draw or dispatch (`crate::lightprobe`).
    fn light_probe(&mut self, list: &HostList, p: &HostPipeline, compute: bool) {
        use crate::lightprobe::{AVERAGE, BEFORE, LUX_IN, LUX_OUT, Role};
        let Some(stage) = p.stages.iter().find(|s| s.shader.probe.is_some()) else {
            return;
        };
        let t = stage.translated();
        let done = match (stage.shader.probe, compute) {
            (Some(Role::Exposure), false) => match (
                self.table_handle(t, false, ResourceType::Srv, AVERAGE),
                self.table_handle(t, false, ResourceType::Srv, BEFORE),
            ) {
                (Some(a), Some(b)) => crate::lightprobe::after_exposure(list, a, b),
                _ => {
                    once!("light probe: the exposure program's inputs are not where they were");
                    false
                }
            },
            (Some(Role::Lux), true) => match (
                self.table_handle(t, true, ResourceType::Srv, LUX_IN),
                self.table_handle(t, true, ResourceType::Uav, LUX_OUT),
            ) {
                (Some(a), Some(b)) => crate::lightprobe::after_lux(list, a, b),
                _ => {
                    once!("light probe: the lux program's views are not where they were");
                    false
                }
            },
            _ => false,
        };
        if done {
            self.host_pipeline = 0;
            self.host_roots[1] = 0;
        }
    }

    /// What a draw or dispatch runs, for the device-removed report
    /// (diagnostics): the pipeline, then per stage the user data it gets
    /// (with the view at that heap index, if one is), the host addresses
    /// of its root views and the views its tables name.
    #[cfg(feature = "diagnostics")]
    fn op_text(&self, kind: String, compute: bool) -> String {
        use std::fmt::Write;
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return kind;
        };
        let mut text = format!("{kind} {}", p.name);
        // What it draws into (a dispatch writes through its views below).
        if !compute {
            let described = |t: usize| {
                crate::resource::host_made(t as This).map(|r| {
                    // SAFETY: a live resource.
                    let d = unsafe { r.GetDesc() };
                    format!("{t:#x} {}x{} f{}", d.Width, d.Height, d.Format.0)
                })
            };
            let targets: Vec<String> = self.targets.iter().filter_map(|&t| described(t)).collect();
            let _ = write!(text, " targets {targets:?} depth {:?} state [{}]", described(self.depth), p.state);
            // The title's scissor and viewport at this draw (the first of
            // each): the title draws what it sees through a
            // portal (a window, from inside a room) under the portal's
            // rectangle, and the listing did not say which draws those are.
            if let Some(r) = self.scissors.first() {
                let _ = write!(text, " scissor [{} {} {} {}]", r.left, r.top, r.right, r.bottom);
            }
            if let Some(v) = self.viewports.first() {
                let _ = write!(
                    text,
                    " viewport [{} {} {} {} depth {}..{}]",
                    v.TopLeftX, v.TopLeftY, v.Width, v.Height, v.MinDepth, v.MaxDepth
                );
            }
        }
        let views = (self.heaps[0] != 0)
            .then(|| crate::descriptor::heap(self.heaps[0] as This).host())
            .flatten();
        for stage in &p.stages {
            let t = stage.translated();
            let _ = write!(text, " | {}:", stage.shader.hash);
            for u in &t.host.user_data {
                let v = match u.root {
                    RootType::Other(kind) => self.host_word(compute, kind, u.slot, u.dword, None),
                    _ => self.user_value(compute, u.slot, u.root, u.dword),
                };
                let _ = write!(text, " u{}={v:#x}", u.index);
                let index = if u.root == RootType::Table { v / 32 } else { v };
                if let Some(slot) = views.and_then(|h| h.describe_slot(index)) {
                    let _ = write!(text, " [heap {index}: {slot}]");
                }
            }
            for &(slot, _) in stage.root_cbvs.iter().chain(&stage.root_srvs).chain(&stage.root_uavs) {
                if let Some(Root::View(address)) = self.roots_ref(compute).get(usize::from(slot)) {
                    let host = crate::shadow::find(*address, 1)
                        .map(|s| (s.gpu(*address), s.left(*address)));
                    let _ = write!(text, " root{slot}={address:#x} host {host:#x?}");
                }
            }
        }
        let _ = write!(text, " tables {:?}", self.reads(compute));
        if !compute && !list_slots().is_empty() {
            text.push_str(&self.slots_text());
        }
        text
    }

    /// For the frame listing, after a draw whose shader `VICTORY_LIST_SLOTS`
    /// names: the heap slots it will pick textures from by index, and what
    /// the title and the host hold there (one `~slot` line each), with the
    /// words they were read from (`~raw` lines, to decode offline what is
    /// not decoded here).
    ///
    /// Where the slots are, for the title's character shaders
    /// (`PS_DeferredPedTexturedNC`, from their native code): in the small
    /// buffers and constants of the draw's own table (every word of those
    /// that names a texture view gets a line); in the material record, at
    /// the byte offset the draw's constants (table 1, dword 56) hold at
    /// 0x1c, of the buffer at table 0, dword 160; and in the record at the
    /// byte offset the second root constant holds of the buffer at table 0,
    /// dword 688. A word that is a small number by chance and names a
    /// texture gets a line too.
    #[cfg(feature = "diagnostics")]
    fn slots_text(&self) -> String {
        use std::fmt::Write;
        const MATERIALS: u32 = 160;
        const GLOBAL: u32 = 688;
        const DRAW_CONSTANTS: u32 = 56;
        let wanted = list_slots();
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return String::new();
        };
        let Some(stage) = p.stages.iter().find(|s| wanted.iter().any(|w| s.shader.hash.starts_with(w.as_str())))
        else {
            return String::new();
        };
        let Some(heap) = self
            .heaps
            .iter()
            .filter(|&&h| h != 0)
            .map(|&h| crate::descriptor::heap(h as This))
            .find(|h| !h.samplers())
        else {
            return String::new();
        };
        let t = stage.translated();
        let mut text = String::new();
        let entry = |slot: u8, dwords: u32| -> Option<View> {
            let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(slot)) else {
                return None;
            };
            crate::descriptor::view(table + u64::from(dwords) * 4)
        };
        let mut material = None;
        for u in t.used.iter().filter(|u| u.root == RootType::Table && u.kind != ResourceType::Sampler) {
            let label = format!("s{}+{}", u.slot, u.table_offset_dwords);
            let Some(view) = entry(u.slot, u.table_offset_dwords) else {
                let _ = write!(text, "\n    ~table {label} no view");
                continue;
            };
            let range = match &view {
                View::Constant(address, size) => Some((*address, u64::from(*size))),
                other => crate::descriptor::host::buffer_range(other),
            };
            match range {
                // A small buffer or constants: its words.
                Some((address, len)) if len <= 2048 => {
                    Self::slot_words(&mut text, heap, &label, address, len as usize);
                    if u.slot == 1 && u.table_offset_dwords == DRAW_CONSTANTS && len >= 0x20 {
                        let mut word = [0u8; 4];
                        if crate::host::read_into((address + 0x1c) as *const u8, &mut word) {
                            material = Some(u32::from_le_bytes(word));
                        }
                    }
                }
                Some(_) => {}
                // A texture read through the table: the title slot it sits in.
                None => {
                    let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else {
                        continue;
                    };
                    match heap.index(table + u64::from(u.table_offset_dwords) * 4) {
                        Some(index) => text.push_str(&Self::slot_line(heap, &format!("table:{label}"), 0, index)),
                        None => {
                            let _ = write!(text, "\n    ~table {label} title=[{}]", view_state(Some(&view)));
                        }
                    }
                }
            }
        }
        let uses = |slot: u8, dwords: u32| {
            t.used.iter().any(|u| u.root == RootType::Table && u.slot == slot && u.table_offset_dwords == dwords)
        };
        if let Some(at) = material
            && uses(0, MATERIALS)
            && let Some((base, len)) = entry(0, MATERIALS).as_ref().and_then(crate::descriptor::host::buffer_range)
        {
            let at = u64::from(at);
            let _ = write!(text, "\n    ~material record at {at:#x} of the buffer at {base:#x} bytes {len}");
            if at + 64 <= len {
                Self::slot_words(&mut text, heap, "M", base + at, 64);
            }
            if at + 1936 + 512 <= len {
                Self::slot_words(&mut text, heap, "M+1936", base + at + 1936, 512);
            }
        }
        if uses(0, GLOBAL)
            && let Some(slot) = t.used.iter().find(|u| u.root == RootType::Constants).map(|u| u.slot)
            && let Some(Root::Constants(words)) = self.roots_ref(false).get(usize::from(slot))
            && let Some(&at) = words.get(1)
            && let Some((base, len)) = entry(0, GLOBAL).as_ref().and_then(crate::descriptor::host::buffer_range)
        {
            let at = u64::from(at);
            let _ = write!(text, "\n    ~root constants {words:08x?}: record at {at:#x} of the buffer at {base:#x} bytes {len}");
            if at + 64 <= len {
                Self::slot_words(&mut text, heap, "G", base + at, 64);
            }
        }
        text
    }

    /// For `crate::host::seen`: the draw's material record, at the byte offset
    /// its second root constant holds of the buffer at table 0, dword 688
    /// ([`State::slots_text`]).
    #[cfg(feature = "diagnostics")]
    fn note_record(&self, list: &HostList, p: &HostPipeline) {
        const GLOBAL: u32 = 688;
        let used = || p.stages.iter().flat_map(|s| s.translated().used.iter());
        if !used().any(|u| u.root == RootType::Table && u.slot == 0 && u.table_offset_dwords == GLOBAL) {
            return;
        }
        let roots = self.roots_ref(false);
        let Some(Root::Constants(words)) = used().find(|u| u.root == RootType::Constants).and_then(|u| roots.get(usize::from(u.slot))) else {
            return;
        };
        let (Some(&at), Some(Root::Table(table))) = (words.get(1), roots.first()) else {
            return;
        };
        let view = crate::descriptor::view(table + u64::from(GLOBAL) * 4);
        if let Some((base, len)) = view.as_ref().and_then(crate::descriptor::host::buffer_range)
            && u64::from(at) + 64 <= len
        {
            crate::host::seen::record(list, base + u64::from(at));
        }
    }

    /// Up to 512 bytes of title memory at `address` as hex words (a `~raw`
    /// line), and a `~slot` line for every word of them that names a
    /// texture view in `heap`.
    #[cfg(feature = "diagnostics")]
    fn slot_words(text: &mut String, heap: &crate::descriptor::Heap, label: &str, address: u64, len: usize) {
        use std::fmt::Write;
        let mut bytes = vec![0u8; len.min(512) & !3];
        if bytes.is_empty() || !crate::host::read_into(address as *const u8, &mut bytes) {
            let _ = write!(text, "\n    ~raw {label} at {address:#x} bytes {len}: unreadable");
            return;
        }
        let words: Vec<u32> =
            bytes.chunks_exact(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
        let _ = write!(text, "\n    ~raw {label} at {address:#x} bytes {len}:");
        for w in &words {
            let _ = write!(text, " {w:08x}");
        }
        for (i, &index) in words.iter().enumerate() {
            let names = index != 0
                && heap
                    .handle(index)
                    .and_then(crate::descriptor::view)
                    .as_ref()
                    .is_some_and(crate::descriptor::host::is_texture_view);
            if names {
                text.push_str(&Self::slot_line(heap, label, i * 4, index));
            }
        }
    }

    /// One `~slot` line: where the slot number was read (`from`, byte
    /// `at`), what the title's heap holds in slot `index` with the state
    /// of that texture ([`view_state`]), what the host slot was made from,
    /// and what the queue of textures picked by index knows of it.
    #[cfg(feature = "diagnostics")]
    fn slot_line(heap: &crate::descriptor::Heap, from: &str, at: usize, index: u32) -> String {
        let title = heap.handle(index).and_then(crate::descriptor::view);
        let host: String = heap
            .host()
            .and_then(|h| h.describe_slot(index))
            .unwrap_or_else(|| "none".into())
            .chars()
            .take(90)
            .collect();
        let queue = match heap.host() {
            Some(h) => h.texture_slot_state(index, crate::frame::current()),
            None => "no host heap".into(),
        };
        format!(
            "\n    ~slot from={from}+{at:#x} slot={index} title=[{}] host=[{host}] queue=[{queue}]",
            view_state(title.as_ref())
        )
    }

    /// A mesh draw under `VICTORY_MESH_TEST=scissor` rasterises one pixel:
    /// the scissors before it (`on`), the title's after it.
    fn mesh_scissor(&self, list: &HostList, on: bool) {
        if mesh_test() != 2 {
            return;
        }
        if on {
            let one = RECT { left: 0, top: 0, right: 1, bottom: 1 };
            crate::draw::scissors(list, &vec![one; self.scissors.len().max(1)]);
        } else if !self.scissors.is_empty() {
            crate::draw::scissors(list, &self.scissors);
        }
    }

    /// Runs a mesh dispatch of `x` groups whose mesh program runs as compute
    /// (no mesh shaders on the host): the program writes its vertices and
    /// triangles to a buffer of the list, and the fallback vertex shader
    /// draws them with the title's pixel shader and graphics state.
    fn mesh_fallback(&mut self, list: &HostList, x: u32) -> bool {
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return false;
        };
        let Some(f) = &p.fallback else {
            return false;
        };
        if x == 0 {
            return true;
        }
        let [vertices, indices, prims] = f.layout.bytes(x);
        let aligned = |n: u64| n.next_multiple_of(256);
        let (at_indices, at_prims) = (aligned(vertices), aligned(vertices) + aligned(indices));
        let Ok(index_bytes) = u32::try_from(indices) else {
            once!(x, "a mesh fallback draw with more than 4 GiB of indices");
            return false;
        };
        // (At least a little past `u2`'s start, so its address is in the
        // region even when the program has no per-primitive outputs.)
        // In the card's own memory, the list's (`HostList::mesh_out`): the
        // compute pass writes it, which upload memory may not take.
        let Some((buffer, state)) = list.mesh_out(at_prims + prims.max(16)) else {
            return false;
        };
        list.keep(&buffer);
        // SAFETY: a live buffer.
        let base = unsafe { buffer.GetGPUVirtualAddress() };
        let l = &list.list;
        let uav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let read =
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_INDEX_BUFFER;
        // Common at its first use in the recording; after that, unordered
        // access, where the previous fallback draw left it.
        if state != uav {
            // SAFETY: an open list and a live buffer the list holds.
            unsafe {
                l.ResourceBarrier(&[crate::host::transition(&buffer, state, uav)]);
            }
        }
        // The mesh stage, with the title's graphics arguments, as compute.
        if !self.bind_as(list, p, &f.compute, &p.stages[..1], false, true) {
            return false;
        }
        // SAFETY: an open list with the compute pass bound.
        unsafe {
            for (param, at) in f.outputs.into_iter().zip([0, at_indices, at_prims]) {
                l.SetComputeRootUnorderedAccessView(param, base + at);
            }
            #[cfg(feature = "diagnostics")]
            list.note_op(|| self.op_text(format!("mesh {x} as compute"), false));
            l.Dispatch(x, 1, 1);
            l.ResourceBarrier(&[crate::host::transition(&buffer, uav, read)]);
        }
        // Then the draw, with the fallback vertex shader's pipeline.
        if !self.bind_fallback_draw(list, p) {
            return false;
        }
        // SAFETY: an open list with the draw bound.
        unsafe {
            for (param, at) in f.inputs.into_iter().zip([0, at_indices, at_prims]) {
                l.SetGraphicsRootShaderResourceView(param, base + at);
            }
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(4)); // triangle list
            #[cfg(feature = "diagnostics")]
            list.note_op(|| self.op_text(format!("mesh {x} drawn"), false));
            let n = 3 * f.layout.max_primitives * x;
            if f.expanded {
                // Three corners per primitive, read through t1 and t2.
                l.DrawInstanced(n, 1, 0, 0);
            } else {
                l.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW {
                    BufferLocation: base + at_indices,
                    SizeInBytes: index_bytes,
                    Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_UINT,
                }));
                l.DrawIndexedInstanced(n, 1, 0, 0, 0);
            }
        }
        // Later draws keep the title's topology.
        self.set_topology(list, self.topology);
        // SAFETY: an open list; the buffer is back in UNORDERED_ACCESS for the
        // list's next fallback draws (and `HostList::close` makes it common).
        unsafe {
            l.ResourceBarrier(&[crate::host::transition(&buffer, read, uav)]);
        }
        self.drew(list, crate::pipeline::host_pipeline(self.pipeline as This));
        true
    }

    /// An indirect mesh dispatch of a pipeline whose mesh program runs as
    /// compute: `records` records `stride` bytes apart at host GPU address
    /// `args` (each its group count), their number at `count` if given. A
    /// pass of ours (`crate::mesh_indirect`) turns them into one compute
    /// command (the program's `u0`-`u2` and its dispatch) and one draw per
    /// record, in shader-writable memory of the list
    /// (`HostList::mesh_scratch`); then both are executed, the draw with the
    /// fallback vertex shader as [`State::mesh_fallback`] draws. Ported from
    /// avatarmanz#20 (Eduardo Bertozzi, Abdellah Khanani).
    fn indirect_mesh_fallback(
        &mut self,
        list: &HostList,
        p: &HostPipeline,
        f: &crate::pipeline::host::MeshFallback,
        (args, stride, records): (u64, u32, u32),
        count: Option<u64>,
    ) -> bool {
        use crate::host::{ScratchPool, transition};
        use crate::mesh_indirect::{COMPUTE_STRIDE, draw_stride};
        let (Some(signatures), Some(convert)) = (&f.signatures, crate::mesh_indirect::convert()) else {
            once!("indirect mesh dispatches without mesh shaders dropped: no command signatures or no conversion pass");
            return false;
        };
        if records == 0 {
            return true;
        }
        let regions = crate::mesh_indirect::regions(&f.layout);
        let draws = (u64::from(records) * u64::from(COMPUTE_STRIDE)).next_multiple_of(256);
        let commands_len = draws + u64::from(records) * u64::from(draw_stride(f.expanded));
        let (Ok(draws32), Ok(index_bytes)) = (u32::try_from(draws), u32::try_from(regions.index_bytes)) else {
            once!(records, "an indirect mesh dispatch too large for the fallback");
            return false;
        };
        // (What a held run left in its read states is moved back first: this
        // uses the first set of the shared memory, which may be it.)
        list.mesh_back_now();
        let (Some(data), Some(commands)) = (
            list.mesh_scratch(ScratchPool::Data, regions.bytes),
            list.mesh_scratch(ScratchPool::Commands, commands_len),
        ) else {
            return false;
        };
        list.keep(&data.buffer);
        list.keep(&commands.buffer);
        let l = &list.list;
        // SAFETY: live buffers.
        let (base, commands_gpu) = unsafe {
            (data.buffer.GetGPUVirtualAddress() + data.offset, commands.buffer.GetGPUVirtualAddress() + commands.offset)
        };
        let plan = crate::mesh_indirect::plan((records, stride, count.is_some()), &f.layout, &regions, f.expanded, base, draws32);
        let read = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_INDEX_BUFFER;
        let (common, uav, argument) = (
            D3D12_RESOURCE_STATE_COMMON,
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT,
        );
        // SAFETY: an open list and live buffers the list holds.
        unsafe {
            if data.first {
                l.ResourceBarrier(&[transition(&data.buffer, common, uav)]);
            }
            if commands.first {
                l.ResourceBarrier(&[transition(&commands.buffer, common, uav)]);
            }
        }
        crate::mesh_indirect::note(records, count.is_some());
        // One record: its output is at the start of each region (the pass
        // lays records out from there), so our root views are set here and
        // plain signatures execute its dispatch (at byte 24 of its compute
        // command) and its draw (at byte 8 of its draw command): no root
        // views set per record, which the AMD driver turns into commands
        // built on the card, with a wait, for every call
        // ([`crate::mesh_indirect::one`]).
        let plain = (records == 1 && crate::mesh_indirect::one())
            .then(|| {
                // D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, _DRAW, _DRAW_INDEXED.
                let draw = if f.expanded { host_signature(0, 16) } else { host_signature(1, 20) };
                Some((host_signature(2, 12)?, draw?))
            })
            .flatten();
        // (Its groups noted in the list's budget words: the frame line's
        // "indirect mesh dispatches" counts them.)
        crate::mesh_indirect::record(l, convert, &plan, args, count, commands_gpu, list.budget(), 0);
        use crate::mesh_indirect::{Use, enhanced};
        if !enhanced(l, &[(&commands.buffer, Use::Written, Use::Arguments)]) {
            // SAFETY: as above.
            unsafe { l.ResourceBarrier(&[transition(&commands.buffer, uav, argument)]) };
        }
        // The conversion pass set a pipeline and a root signature of its own.
        self.host_pipeline = 0;
        self.host_roots[1] = 0;
        let mut drawn = false;
        let mut computed = false;
        // The mesh stage, with the title's graphics arguments, as compute.
        if self.bind_as(list, p, &f.compute, &p.stages[..1], false, true) {
            computed = true;
            // SAFETY: an open list with the compute pass bound.
            unsafe {
                #[cfg(feature = "diagnostics")]
                list.note_op(|| self.op_text(format!("indirect mesh {records} as compute"), false));
                match &plain {
                    Some((dispatch, _)) => {
                        for (param, at) in f.outputs.into_iter().zip([0, regions.indices, regions.prims]) {
                            l.SetComputeRootUnorderedAccessView(param, base + at);
                        }
                        l.ExecuteIndirect(dispatch, 1, &commands.buffer, commands.offset + 24, None, 0);
                    }
                    None => {
                        l.ExecuteIndirect(&signatures.compute, records, &commands.buffer, commands.offset, None, 0);
                    }
                }
                if !enhanced(l, &[(&data.buffer, Use::Written, Use::Read)]) {
                    l.ResourceBarrier(&[transition(&data.buffer, uav, read)]);
                }
            }
            // Then the draws, with the fallback vertex shader's pipeline.
            drawn = self.bind_fallback_draw(list, p);
            if drawn {
                // SAFETY: an open list with the draw bound.
                unsafe {
                    for (param, at) in f.inputs.into_iter().zip([0, regions.indices, regions.prims]) {
                        l.SetGraphicsRootShaderResourceView(param, base + at);
                    }
                    l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(4)); // triangle list
                    if !f.expanded {
                        l.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW {
                            BufferLocation: base + regions.indices,
                            SizeInBytes: index_bytes,
                            Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_UINT,
                        }));
                    }
                    #[cfg(feature = "diagnostics")]
                    list.note_op(|| self.op_text(format!("indirect mesh {records} drawn"), false));
                    match &plain {
                        // `t0` is at the region's start, set above.
                        Some((_, draw)) => {
                            l.ExecuteIndirect(draw, 1, &commands.buffer, commands.offset + draws + 8, None, 0);
                        }
                        None => {
                            l.ExecuteIndirect(&signatures.draw, records, &commands.buffer, commands.offset + draws, None, 0);
                        }
                    }
                }
                // Later draws keep the title's topology.
                self.set_topology(list, self.topology);
                self.drew(list, Some(p));
            }
        }
        // Both buffers back for the next call, in one barrier: one wait for
        // the card instead of two.
        let moved = if computed {
            enhanced(l, &[(&data.buffer, Use::Read, Use::Written), (&commands.buffer, Use::Arguments, Use::Written)])
        } else {
            enhanced(l, &[(&commands.buffer, Use::Arguments, Use::Written)])
        };
        if !moved {
            let back = transition(&commands.buffer, argument, uav);
            // SAFETY: as above.
            unsafe {
                if computed {
                    l.ResourceBarrier(&[transition(&data.buffer, read, uav), back]);
                } else {
                    l.ResourceBarrier(&[back]);
                }
            }
        }
        list.mesh_scratch_recycle();
        drawn
    }

    /// Holds a mesh dispatch run as compute in the list's run, when
    /// `VICTORY_MESH_RUN=1` ([`crate::mesh_indirect::run`]): its passes are
    /// recorded when the run ends ([`State::end_mesh_run`]): the run's
    /// conversion passes, one wait, its compute passes, one wait, its draws,
    /// one wait. Three waits for the card a run, where each call alone waits
    /// three times, and the card ran dry at each: ~3,000 calls a frame in
    /// the world on the RX 580 (abdellahgh01/VIctory-RX580 batches its own
    /// mesh emulation so, `VICTORY_MESH_BATCH`). Each call writes a slice
    /// of its own, so nothing waits between them. `None`: it cannot be held
    /// (a program that stores to buffers keeps its place among the draws;
    /// a direct call of more groups than a slice holds), and the run is to
    /// be ended for it to run alone.
    fn mesh_run_call(
        &mut self,
        list: &HostList,
        p: &HostPipeline,
        f: &crate::pipeline::host::MeshFallback,
        groups: HeldGroups,
    ) -> Option<bool> {
        let (slice, calls) = crate::mesh_indirect::run()?;
        let capacity = crate::mesh_indirect::regions_in(&f.layout, slice).capacity;
        let big = matches!(groups, HeldGroups::Record { .. }) && crate::mesh_indirect::is_big(self.pipeline);
        // A big program's calls go in runs whose every call has the larger
        // slice, fewer calls a run (`VICTORY_MESH_BIG_SLICE_KB`); with it 0,
        // each runs alone.
        // (`own_slices`: a slice of its own, and the run ends when its memory
        // is taken.)
        let direct = if let HeldGroups::Direct(x) = groups { x } else { 0 };
        let own = if crate::mesh_indirect::own_slices() {
            let fits = |s| crate::mesh_indirect::regions_in(&f.layout, s).capacity >= direct;
            crate::mesh_indirect::slice_for(self.pipeline, slice, fits)
        } else {
            None
        };
        let big_calls = crate::mesh_indirect::big_slice().map(|s| (crate::mesh_indirect::BIG_RUN_BYTES / s).max(1) as usize);
        let alone = if p.stages.first().is_none_or(|s| s.translated().stores) {
            Some(2)
        } else if own.is_none() && (direct > capacity || big && big_calls.is_none()) {
            // (A record's groups are known on the card only: its program's
            // went past a slice once, `crate::mesh_indirect::too_big`.)
            Some(3)
        } else {
            None
        };
        if let Some(why) = alone {
            crate::mesh_indirect::note_run(why, 1);
            return None;
        }
        // (A run with a big call in it holds at most `big_calls`.)
        let most = match big_calls {
            Some(n) if big || self.mesh_run.iter().any(|c| c.big) => n.min(calls),
            _ => calls,
        };
        let full = match own {
            Some(own) => {
                let taken: u64 = self.mesh_run.iter().map(|c| c.slice).sum();
                self.mesh_run.iter().any(|c| c.slice == 0) || !self.mesh_run.is_empty() && taken + own > slice * calls as u64
            }
            None => self.mesh_run.len() >= most || self.mesh_run.iter().any(|c| c.slice != 0),
        };
        if full {
            self.end_mesh_run(list);
        }
        if let HeldGroups::Record { count, .. } = groups {
            crate::mesh_indirect::note(1, count.is_some());
        }
        if big {
            crate::mesh_indirect::note_run(5, 1);
        }
        self.mesh_run.push(HeldMesh {
            pipeline: self.pipeline,
            graphics: self.graphics.clone(),
            heaps: self.heaps,
            groups,
            stencil: self.stencil,
            big,
            slice: own.unwrap_or(0),
        });
        Some(true)
    }

    /// Records the list's held mesh dispatches ([`State::mesh_run_call`]),
    /// if any: every call's conversion pass (one record each) into commands
    /// of its own, then every call's mesh program as compute into its slice
    /// of the output, then every call's draw, each bound as at its call.
    #[track_caller]
    pub(crate) fn end_mesh_run(&mut self, list: &HostList) {
        if self.mesh_run.is_empty() {
            return;
        }
        #[cfg(feature = "diagnostics")]
        let stamp = crate::host::rtstamps::before(&list.list);
        // The host list has the stencil reference of the run's first call
        // (one set in the run waited for its draws), or what the draws set.
        let had = self.record_mesh_run(list);
        // Later draws keep the title's stencil reference.
        if self.stencil != had
            && let Some(reference) = self.stencil
        {
            crate::draw::stencil_ref(list, reference);
        }
        #[cfg(feature = "diagnostics")]
        crate::host::rtstamps::after(&list.list, stamp, crate::host::rtstamps::Kind::MeshRun, 1, "a held mesh run");
    }

    /// [`State::end_mesh_run`]'s recording: the stencil reference the host
    /// list has after it.
    #[track_caller]
    fn record_mesh_run(&mut self, list: &HostList) -> Option<u32> {
        use crate::host::{ScratchPool, transition};
        use crate::mesh_indirect::{RUN_COMMANDS, Use, enhanced, enhanced_on, regions_in};
        if self.mesh_run.is_empty() {
            return self.stencil;
        }
        crate::mesh_indirect::note_end(std::panic::Location::caller());
        let run = std::mem::take(&mut self.mesh_run);
        let first = run.first().and_then(|c| c.stencil);
        let n = run.len() as u64;
        let Some((slice, _)) = crate::mesh_indirect::run() else {
            return first;
        };
        // A run with a big program's call in it: every call the larger
        // slice ([`State::mesh_run_call`] held at most so many of them).
        // Or each call its own (`crate::mesh_indirect::own_slices`).
        let least = slice;
        let slice = match crate::mesh_indirect::big_slice() {
            Some(big) if run.iter().any(|c| c.big) => big.max(slice),
            _ => slice,
        };
        let slices: Vec<(u64, u64)> = run
            .iter()
            .scan(0, |at, c| {
                let size = if c.slice != 0 { c.slice } else { slice };
                let mine = (*at, size);
                *at += size;
                Some(mine)
            })
            .collect();
        let bytes = slices.last().map_or(0, |(at, size)| at + size);
        crate::mesh_indirect::note_run(0, n);
        // Runs take turns between two sets of the shared memory: this one
        // takes the set the last run did not leave in its read states, and
        // moves that run's buffers back in its own first barrier
        // ([`crate::mesh_indirect::flip_on`]).
        // Only runs of up to 32 MiB: the second set is no bigger, where the
        // first grows to the largest run (256 MiB; most runs have one or
        // two calls of 4 MiB). A larger run moves the last one's buffers
        // back first, in a barrier of their own, and uses the first set.
        const FLIP_MOST: u64 = 32 << 20;
        let flip = crate::mesh_indirect::flip_on() && !enhanced_on() && bytes <= FLIP_MOST;
        if !flip {
            list.mesh_back_now();
        }
        let set = if flip { list.mesh_back_set().map_or(0, |s| 1 - s) } else { 0 };
        let (Some(data), Some(commands)) = (
            list.mesh_scratch_in(set, ScratchPool::Data, bytes),
            list.mesh_scratch_in(set, ScratchPool::Commands, RUN_COMMANDS * n),
        ) else {
            DROPPED.fetch_add(n, Ordering::Relaxed);
            return first;
        };
        list.keep(&data.buffer);
        list.keep(&commands.buffer);
        let l = &list.list;
        // SAFETY: live buffers.
        let (base, commands_gpu) = unsafe {
            (data.buffer.GetGPUVirtualAddress() + data.offset, commands.buffer.GetGPUVirtualAddress() + commands.offset)
        };
        let fallback = |c: &HeldMesh| {
            let p = crate::pipeline::host_pipeline(c.pipeline as This)?;
            let f = p.fallback.as_ref()?;
            Some((p, f))
        };
        let uav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let read = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_INDEX_BUFFER;
        let argument = D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT;
        #[cfg(feature = "diagnostics")]
        let seen = crate::host::seen::groups::on() && !enhanced_on() && !flip;
        #[cfg(feature = "diagnostics")]
        let argument = if seen { argument | D3D12_RESOURCE_STATE_COPY_SOURCE } else { argument };
        // The conversion passes, one per call of one record: nothing between
        // them, each writes its own commands.
        let records = run.iter().any(|c| matches!(c.groups, HeldGroups::Record { .. }));
        #[cfg(feature = "diagnostics")]
        let (size, calls) = (self.depth_only_size, run.len());
        #[cfg(feature = "diagnostics")]
        let phase = |phase: usize, waited: bool| crate::host::rtstamps::mesh_phase(l, phase, waited, size, calls);
        #[cfg(feature = "diagnostics")]
        if records {
            phase(0, false);
        }
        if records {
            let Some(convert) = crate::mesh_indirect::convert() else {
                once!("held indirect mesh dispatches dropped: no conversion pass");
                DROPPED.fetch_add(n, Ordering::Relaxed);
                return first;
            };
            let notes = list.budget();
            for (k, c) in run.iter().enumerate() {
                let HeldGroups::Record { args, stride, count, .. } = c.groups else {
                    continue;
                };
                let Some((_, f)) = fallback(c) else {
                    continue;
                };
                let (at, slice) = slices[k];
                let regions = regions_in(&f.layout, slice);
                let at = base + at;
                let plan = crate::mesh_indirect::plan((1, stride, count.is_some()), &f.layout, &regions, f.expanded, at, 256);
                let program = crate::mesh_indirect::tag_of(c.pipeline, slice, least);
                crate::mesh_indirect::record(l, convert, &plan, args, count, commands_gpu + k as u64 * RUN_COMMANDS, notes, program);
                // (Diagnostics: each conversion twice, which costs what one
                // more of them costs: `VICTORY_MESH_TWICE` bit 1.)
                #[cfg(feature = "diagnostics")]
                if mesh_twice() & 1 != 0 {
                    crate::mesh_indirect::record(l, convert, &plan, args, count, commands_gpu + k as u64 * RUN_COMMANDS, notes, program);
                }
            }
            if !enhanced(l, &[(&commands.buffer, Use::Written, Use::Arguments)]) {
                let mut barriers = vec![transition(&commands.buffer, uav, argument)];
                // (And the last run's buffers back, in the same wait.)
                if flip && let Some(back) = list.mesh_back_take() {
                    barriers.extend(back.barriers());
                }
                // SAFETY: an open list and live buffers the list holds.
                unsafe { l.ResourceBarrier(&barriers) };
            }
            self.host_pipeline = 0;
            self.host_roots[1] = 0;
        }
        #[cfg(feature = "diagnostics")]
        if seen {
            let held: Vec<crate::host::seen::groups::Held> = run
                .iter()
                .enumerate()
                .filter_map(|(k, c)| {
                    let groups = match c.groups {
                        HeldGroups::Direct(x) => Ok(x),
                        HeldGroups::Record { title, .. } => Err((title, commands.offset + k as u64 * RUN_COMMANDS + 24)),
                    };
                    Some((k as u32, c.pipeline, fallback(c)?.0.name.as_str(), groups))
                })
                .collect();
            crate::host::seen::groups::note(l, records.then_some(&commands.buffer), self.depth, &held);
        }
        #[cfg(feature = "diagnostics")]
        phase(1, records);
        let dispatch = host_signature(2, 12);
        let now = (self.pipeline, std::mem::take(&mut self.graphics), self.heaps);
        // The mesh programs as compute, each bound as at its call, with the
        // title's graphics arguments.
        let mut computed = vec![false; run.len()];
        for (k, c) in run.iter().enumerate() {
            let Some((p, f)) = fallback(c) else {
                continue;
            };
            (self.pipeline, self.heaps) = (c.pipeline, c.heaps);
            self.graphics.clone_from(&c.graphics);
            if !self.bind_as(list, p, &f.compute, &p.stages[..1], false, true) {
                continue;
            }
            let (at, slice) = slices[k];
            let regions = regions_in(&f.layout, slice);
            crate::mesh_indirect::note_output(
                f.layout.bytes(1).iter().sum(),
                if let HeldGroups::Direct(x) = c.groups { Some(x) } else { None },
            );
            let at = base + at;
            // SAFETY: an open list with the compute pass bound; the commands
            // are readable as arguments, the output writable.
            unsafe {
                for (param, offset) in f.outputs.into_iter().zip([0, regions.indices, regions.prims]) {
                    l.SetComputeRootUnorderedAccessView(param, at + offset);
                }
                #[cfg(feature = "diagnostics")]
                list.note_op(|| self.op_text(format!("held mesh {k} of {n} as compute"), false));
                #[cfg(feature = "diagnostics")]
                let stamp = if crate::host::rtstamps::parts() { crate::host::rtstamps::before(l) } else { None };
                match (c.groups, &dispatch) {
                    (HeldGroups::Direct(x), _) => l.Dispatch(x, 1, 1),
                    (HeldGroups::Record { .. }, Some(signature)) => {
                        l.ExecuteIndirect(signature, 1, &commands.buffer, commands.offset + k as u64 * RUN_COMMANDS + 24, None, 0);
                    }
                    (HeldGroups::Record { .. }, None) => continue,
                }
                // Each program's compute by itself (its draw below), inside the run's own pair.
                #[cfg(feature = "diagnostics")]
                if stamp.is_some() {
                    let what = format!("held compute {}", p.name);
                    crate::host::rtstamps::after(l, stamp, crate::host::rtstamps::Kind::MeshPart, p.pso.as_raw() as usize ^ 1, &what);
                }
            }
            computed[k] = true;
        }
        if !enhanced(l, &[(&data.buffer, Use::Written, Use::Read)]) {
            let mut barriers = vec![transition(&data.buffer, uav, read)];
            // (The last run's buffers back, if the conversions' barrier did
            // not take them.)
            if flip && let Some(back) = list.mesh_back_take() {
                barriers.extend(back.barriers());
            }
            // SAFETY: as above.
            unsafe { l.ResourceBarrier(&barriers) };
        }
        #[cfg(feature = "diagnostics")]
        phase(2, true);
        // The draws, with the fallback vertex shader's pipeline, in order,
        // each with the stencil reference of its call.
        let mut stencil = first;
        for (k, c) in run.iter().enumerate() {
            let Some((p, f)) = fallback(c).filter(|_| computed[k]) else {
                DROPPED.fetch_add(1, Ordering::Relaxed);
                continue;
            };
            (self.pipeline, self.heaps) = (c.pipeline, c.heaps);
            self.graphics.clone_from(&c.graphics);
            if !self.bind_fallback_draw(list, p) {
                DROPPED.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            if c.stencil != stencil
                && let Some(reference) = c.stencil
            {
                crate::draw::stencil_ref(list, reference);
                stencil = c.stencil;
            }
            let (at, slice) = slices[k];
            let regions = regions_in(&f.layout, slice);
            let at = base + at;
            let draw = if f.expanded { host_signature(0, 16) } else { host_signature(1, 20) };
            // SAFETY: an open list with the draw bound; the output readable.
            unsafe {
                for (param, offset) in f.inputs.into_iter().zip([0, regions.indices, regions.prims]) {
                    l.SetGraphicsRootShaderResourceView(param, at + offset);
                }
                l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY(4)); // triangle list
                if !f.expanded {
                    l.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW {
                        BufferLocation: at + regions.indices,
                        SizeInBytes: u32::try_from(regions.index_bytes).unwrap_or(u32::MAX),
                        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_UINT,
                    }));
                }
                #[cfg(feature = "diagnostics")]
                list.note_op(|| self.op_text(format!("held mesh {k} of {n} drawn"), false));
                #[cfg(feature = "diagnostics")]
                let stamp = if crate::host::rtstamps::parts() { crate::host::rtstamps::before(l) } else { None };
                #[cfg(feature = "diagnostics")]
                let begun = crate::host::seen::drawn::begin(l);
                match (c.groups, &draw) {
                    (HeldGroups::Direct(x), _) => {
                        let vertices = 3 * f.layout.max_primitives * x;
                        if f.expanded {
                            l.DrawInstanced(vertices, 1, 0, 0);
                        } else {
                            l.DrawIndexedInstanced(vertices, 1, 0, 0, 0);
                        }
                    }
                    (HeldGroups::Record { .. }, Some(signature)) => {
                        l.ExecuteIndirect(signature, 1, &commands.buffer, commands.offset + k as u64 * RUN_COMMANDS + 256 + 8, None, 0);
                    }
                    (HeldGroups::Record { .. }, None) => {}
                }
                #[cfg(feature = "diagnostics")]
                self.drawn(list, begun, match c.groups {
                    HeldGroups::Direct(x) => 1 << 31 | x,
                    HeldGroups::Record { title, .. } => (title >> 2) as u32 & 0x7fff_ffff,
                });
                #[cfg(feature = "diagnostics")]
                if stamp.is_some() {
                    let what = format!("held draw {}", p.name);
                    crate::host::rtstamps::after(l, stamp, crate::host::rtstamps::Kind::MeshPart, p.pso.as_raw() as usize ^ 2, &what);
                }
            }
            self.drew(list, Some(p));
        }
        (self.pipeline, self.graphics, self.heaps) = now;
        // Later draws keep the title's topology.
        self.set_topology(list, self.topology);
        // Both buffers back for the next run, in one barrier; or, taking
        // turns, in the next run's first barrier.
        let moved = if flip {
            list.mesh_back_leave(crate::host::MeshBack {
                set,
                data: data.buffer.clone(),
                commands: records.then(|| commands.buffer.clone()),
            });
            true
        } else if records {
            enhanced(l, &[(&data.buffer, Use::Read, Use::Written), (&commands.buffer, Use::Arguments, Use::Written)])
        } else {
            enhanced(l, &[(&data.buffer, Use::Read, Use::Written)])
        };
        if !moved {
            let back = transition(&data.buffer, read, uav);
            // SAFETY: as above.
            unsafe {
                if records {
                    l.ResourceBarrier(&[back, transition(&commands.buffer, argument, uav)]);
                } else {
                    l.ResourceBarrier(&[back]);
                }
            }
        }
        // (Diagnostics: one more wait for the work before it, which costs
        // what a run's own waits cost each: `VICTORY_MESH_TWICE` bit 2.)
        #[cfg(feature = "diagnostics")]
        if mesh_twice() & 2 != 0 {
            // SAFETY: an open list.
            unsafe {
                l.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
                    Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                    Anonymous: D3D12_RESOURCE_BARRIER_0 {
                        UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER { pResource: std::mem::ManuallyDrop::new(None) }),
                    },
                }]);
            }
        }
        stencil
    }

    /// Runs a mesh dispatch of `x` groups on the host (the title's mesh
    /// programs are one-dimensional).
    /// Whether this mesh draw goes to a far cascade of the sun's shadow atlas
    /// that `VICTORY_SKIP_SHADOW_MESH` leaves out ([`far_shadow_keep`]). A
    /// cascade is a square cell of a depth-only target larger than the
    /// viewport (768x3072 at low quality: four cells one above the other,
    /// near to far); a depth-only target the viewport fills (a lamp's shadow,
    /// a slice of an array of them) is always drawn. From darner's
    /// nomesh patch (`LARP_SKIP_SHADOW_MESH`) as VODKA pull request 381 has it
    /// (`State::far_shadow_mesh`, which added the last rule).
    fn far_shadow_mesh(&self) -> bool {
        let Some(keep) = far_shadow_keep() else {
            return false;
        };
        let (w, h) = self.depth_only_size;
        let Some(vp) = self.viewports.first() else {
            return false;
        };
        if w == 0
            || !(vp.Width >= 1.0 && vp.Width == vp.Height)
            || (w as f32) < vp.Width * 1.5 && (h as f32) < vp.Height * 1.5
        {
            return false;
        }
        let cols = ((w as f32 / vp.Width).round() as u32).max(1);
        let cell = ((vp.TopLeftY / vp.Height).round().max(0.0) as u32)
            .saturating_mul(cols)
            .saturating_add((vp.TopLeftX / vp.Width).round().max(0.0) as u32);
        cell >= keep
    }

    pub(crate) fn dispatch_mesh(&mut self, list: &HostList, x: u32) {
        self.window = None;
        #[cfg(feature = "diagnostics")]
        self.trace("mesh", x, 0);
        // A pipeline whose mesh program runs as compute: no mesh shaders on
        // the host, so the program writes its vertices and triangles to a
        // buffer and the fallback vertex shader draws them.
        if let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This)
            && let Some(f) = &p.fallback
        {
            let kept = mesh_test() != 1 && mesh_kept(self.pipeline) && !self.far_shadow_mesh();
            #[cfg(feature = "diagnostics")]
            let kept = kept && !crate::pipeline::is_skipped(self.pipeline as This);
            // Held in the list's run, if runs are on; else after it, alone.
            let held = if kept && x > 0 { self.mesh_run_call(list, p, f, HeldGroups::Direct(x)) } else { None };
            if held.is_none() {
                self.end_mesh_run(list);
            }
            let ran = kept
                && held.unwrap_or_else(|| {
                    #[cfg(feature = "diagnostics")]
                    let stamp = crate::host::rtstamps::before(&list.list);
                    #[cfg(feature = "diagnostics")]
                    let begun = crate::host::seen::drawn::begin(&list.list);
                    let ran = self.mesh_fallback(list, x);
                    #[cfg(feature = "diagnostics")]
                    self.drawn(list, begun, 1 << 31 | x);
                    #[cfg(feature = "diagnostics")]
                    crate::host::rtstamps::after(&list.list, stamp, crate::host::rtstamps::Kind::MeshAlone, p.pso.as_raw() as usize, &p.name);
                    ran
                });
            if ran {
                crate::mesh_indirect::note_direct();
                DRAWN.fetch_add(1, Ordering::Relaxed);
            } else {
                DROPPED.fetch_add(1, Ordering::Relaxed);
            }
            return;
        }
        self.end_mesh_run(list);
        let ran = mesh_test() != 1
            && mesh_kept(self.pipeline)
            && self.prepare_for(list, false, true)
            && match list.list.cast::<ID3D12GraphicsCommandList6>() {
                Ok(l6) => {
                    #[cfg(feature = "diagnostics")]
                    list.note_op(|| self.op_text(format!("mesh {x}"), false));
                    self.mesh_scissor(list, true);
                    #[cfg(feature = "diagnostics")]
                    if let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) {
                        list.ran_indirect(p.pso.as_raw() as usize, &p.name, crate::host::indirects::DIRECT, x, &self.user);
                    }
                    // (The host takes 65,535 groups in a dimension: more is
                    // undefined there.)
                    if x > 65_535 {
                        once!(x, "a mesh dispatch of more groups than the host takes: cut");
                    }
                    // SAFETY: an open list with everything set.
                    unsafe { l6.DispatchMesh(x.min(65_535), 1, 1) };
                    self.drew(list, crate::pipeline::host_pipeline(self.pipeline as This));
                    self.mesh_scissor(list, false);
                    DRAWN.fetch_add(1, Ordering::Relaxed);
                    true
                }
                Err(_) => false,
            };
        if !ran {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "diagnostics")]
            dropped(self.pipeline);
        }
    }

    /// The walls trace (`crate::host::walls_trace`): one log line per
    /// frame with the draws of its main pass (four or more colour targets)
    /// by scissor rectangle, and how often each of the title's culling
    /// programs was dispatched. The title clips what it draws
    /// through a window or door to that opening's rectangle while it holds
    /// the camera to be in a room (run 182, frame 1529: 1,386 draws under
    /// `531 0 1789 1337`); in a launch without the room's walls the same
    /// shot has no such rectangle (run 187, frame 1414). The line shows
    /// the frame in which that changes.
    fn walls_census(&self, p: &HostPipeline, compute: bool) {
        const CULL: [(&str, &str); 9] = [
            ("55679a0547649d0b", "tree"),
            ("89d08e561897d4e5", "tree_imposter"),
            ("9209777e8face9dd", "grass"),
            ("17af15c4015cb4b6", "prop"),
            ("fdd56d97a806bcca", "prop_nocull"),
            ("42f717f1b4d18e94", "simple"),
            ("1c4b3c0547e3e6fa", "slod"),
            ("9146291b38ea9ce1", "meshlet_args"),
            ("42683eebec081520", "depth_pyramid_cpu_occlusion"),
        ];
        type Census = (u64, std::collections::BTreeMap<[i32; 4], u32>, [u32; 9]);
        static CENSUS: std::sync::Mutex<Census> =
            std::sync::Mutex::new((u64::MAX, std::collections::BTreeMap::new(), [0; 9]));
        let frame = crate::frame::current();
        let mut census = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
        if census.0 != frame {
            let draws: u32 = census.1.values().sum();
            if draws > 0 {
                let mut rects: Vec<([i32; 4], u32)> = census.1.iter().map(|(r, n)| (*r, *n)).collect();
                rects.sort_unstable_by_key(|r| std::cmp::Reverse(r.1));
                let scissors: Vec<String> = rects
                    .iter()
                    .take(5)
                    .map(|(r, n)| format!("{} {} {} {} x{n}", r[0], r[1], r[2], r[3]))
                    .collect();
                let counts = census.2;
                let culling: Vec<String> = CULL
                    .iter()
                    .zip(counts)
                    .filter(|(_, n)| *n > 0)
                    .map(|(c, n)| format!("{}={n}", c.1))
                    .collect();
                tracing::info!(
                    frame = census.0,
                    main_pass_draws = draws,
                    rectangles = rects.len(),
                    scissors = ?scissors,
                    culling = ?culling,
                    "walls trace: the frame's main pass by scissor rectangle, and its culling dispatches"
                );
            }
            census.0 = frame;
            census.1.clear();
            census.2 = [0; 9];
        }
        if compute {
            for (i, c) in CULL.iter().enumerate() {
                if p.stages.iter().any(|s| s.shader.hash.as_str() == c.0) {
                    census.2[i] += 1;
                }
            }
        } else if self.targets.iter().filter(|&&t| t != 0).count() >= 4 {
            let r = self.scissors.first().map_or([0; 4], |r| [r.left, r.top, r.right, r.bottom]);
            *census.1.entry(r).or_insert(0) += 1;
        }
    }

    fn roots_ref(&self, compute: bool) -> &Vec<Root> {
        if compute {
            &self.compute
        } else {
            &self.graphics
        }
    }

    /// Brings what the record at `handle` names up to date for a draw that
    /// reads it as `kind`; not again if nothing that rests on changed in the
    /// list since a draw of it did ([`ready_keys`]).
    fn bring(&self, list: &HostList, kind: ResourceType, handle: u64) {
        let words = crate::descriptor::record_at(handle).filter(|_| ready_keys() && kind == ResourceType::Srv);
        let Some(words) = words else {
            if let Some(view) = crate::descriptor::view(handle) {
                readable(list, kind, &view);
            }
            return;
        };
        if let Some(ready) = crate::descriptor::host::ready_of(self.recording, words)
            && still_ready(list, &ready)
        {
            return;
        }
        let view = crate::descriptor::host::listed_view(self.recording, words).or_else(|| crate::descriptor::view(handle));
        if let Some(view) = view {
            let ready = brought(list, kind, &view);
            crate::descriptor::host::note_ready(self.recording, words, ready);
        }
    }

    /// A slot of the title's that a draw reads in place, once for the record it
    /// has: the list's submission looks at it again ([`crate::host::slots`]).
    fn note_in_place(&mut self, slot: crate::host::slots::Slot) {
        const LATELY: usize = 1024;
        if self.noted.is_empty() {
            self.noted.resize(LATELY, (0, 0));
        }
        let last = &mut self.noted[(slot.handle >> 5) as usize % LATELY];
        // (The record's number may be 0: none is there.)
        if *last != (slot.handle, slot.record) {
            *last = (slot.handle, slot.record);
            self.named.push(slot);
        }
    }

    /// The slot of the title's the draw reads there, if the list's submission
    /// is to look at it again.
    fn table_entry(&self, list: &HostList, u: &UsedResource, compute: bool) -> Option<crate::host::slots::Slot> {
        let Some(Root::Table(table)) = self.roots_ref(compute).get(usize::from(u.slot)) else {
            return None;
        };
        let handle = table + u64::from(u.table_offset_dwords) * 4;
        let heap = self.heap_of(handle)?;
        let (Some(host), Some(index)) = (heap.host(), heap.index(handle)) else {
            return None;
        };
        // (What it holds now: written since, it is another at submission.)
        let slot = crate::host::slots::in_place().then(|| crate::host::slots::Slot {
            heap: std::ptr::from_ref(heap) as usize,
            handle,
            record: crate::descriptor::record_name(handle),
            index,
            in_place: true,
        });
        // Its slot as it was made, and what it shows brought up to date in
        // the list already.
        let words = crate::descriptor::record_at(handle).filter(|_| ready_keys() && u.kind == ResourceType::Srv);
        if let Some(words) = words
            && host.made_from(index, words)
            && let Some(ready) = crate::descriptor::host::ready_of(self.recording, words)
            && still_ready(list, &ready)
        {
            host.read_in_place(index);
            if ready.resource != 0 {
                host.texture_slot_tabled(index, true);
            } else {
                host.slot_tabled(index);
            }
            return slot;
        }
        if let Some(view) = host.mirror(index, handle, true) {
            match words {
                Some(words) => {
                    let ready = brought(list, u.kind, &view);
                    crate::descriptor::host::note_ready(self.recording, words, ready);
                }
                None => {
                    readable(list, u.kind, &view);
                }
            }
            host.read_in_place(index);
            // Up to date by this draw: not the texture pass's to make.
            if crate::descriptor::host::is_texture_view(&view) {
                host.texture_slot_tabled(index, true);
            } else {
                host.slot_tabled(index);
            }
        }
        slot
    }

    /// The descriptors of the table `group` that its shader picks by a
    /// constant, in order.
    fn picked(&self, group: &TableGroup, compute: bool) -> Vec<u32> {
        let mut picked: Vec<u32> = group
            .indexed
            .iter()
            .map(|index| {
                let constant = self.user_value(compute, index.constant_slot, RootType::Constants, index.constant_dword);
                // The shader adds i32 byte offsets and shifts by 5.
                index.byte_offset.wrapping_add(constant << index.shift) / 32
            })
            .collect();
        picked.sort_unstable();
        picked.dedup();
        picked
    }

    /// Makes the slots `which` (a bit each; those past the 64th always) of the
    /// `n` from dynamic slot `first` on from the title's table at `table`, and
    /// brings what the group reads of them up to date.
    #[allow(clippy::too_many_arguments)]
    fn fill_table(
        &self,
        list: &HostList,
        (near, named): (&mut crate::shadow::Near, &mut Vec<crate::host::slots::Slot>),
        (heap, host): (&crate::descriptor::Heap, &crate::descriptor::host::HostHeap),
        (group, selected): (&TableGroup, &[u32]),
        (table, title_first): (u64, Option<u32>),
        (first, n): (u32, u32),
        which: u64,
    ) {
        let list_views = crate::descriptor::host::list_views();
        let batched = list_views && crate::descriptor::host::table_batch();
        let quick = batched && table_quick() && crate::port_cbv::copies_on() && !crate::port::on();
        let recording = self.recording;
        let again = crate::host::slots::on();
        // The whole range: a shader may index past the entries its
        // used-resource list names (descriptor arrays).
        for k in (0..n).filter(|&k| k >= 64 || which >> k & 1 != 0) {
            let index = first + k;
            // (Constants, or nothing: what the slot names is looked at again
            // when the list is submitted.)
            let mut name = |record: Option<[u32; 3]>| {
                if again {
                    let record = record.map_or(0, |[_, i, generation]| u64::from(generation) << 32 | u64::from(i));
                    named.push(crate::host::slots::Slot {
                        heap: std::ptr::from_ref(heap) as usize,
                        handle: table + u64::from(k) * 32,
                        record,
                        index,
                        in_place: false,
                    });
                }
            };
            // Constants read where the copy has them, as below: most
            // tables' first slot.
            if quick
                && let Some(words) = crate::descriptor::record_at(table + u64::from(k) * 32)
                && let Some((address, size)) = crate::descriptor::constant_in(words)
                && let Some(shadow) = crate::shadow::held_near(near, address, u64::from(size))
                && (shadow.carded() || shadow.written())
                && !shadow.in_place()
                && host.constant_batched(recording, index, shadow, address, size)
            {
                shadow.refresh(list, address, u64::from(size));
                crate::port_cbv::in_copy(size);
                name(Some(words));
                continue;
            }
            let halved = group.halved(table, k);
            // A view this list has made before: its descriptor copied,
            // and nothing more if nothing changed in the list since.
            if list_views
                && halved.is_none()
                && let Some(words) = crate::descriptor::record_at(table + u64::from(k) * 32)
                && let Some(mut listed) = host.make_listed(list, recording, words, index, batched)
            {
                let kind = group
                    .entry(k)
                    .map(|u| u.kind)
                    .or_else(|| selected.binary_search(&k).ok().and(listed.kind));
                let was = (listed.ready, listed.tabled);
                if let Some(kind) = kind {
                    if kind == ResourceType::Srv && still_ready(list, &listed.ready) {
                        // (Up to date.)
                    } else if let Some(view) = crate::descriptor::host::listed_view(recording, words) {
                        let ready = brought(list, kind, &view);
                        if kind == ResourceType::Srv {
                            listed.ready = ready;
                        }
                    }
                }
                if let Some(title) = title_first
                    && listed.texture
                    && listed.tabled != Some((title + k, kind.is_some()))
                {
                    listed.tabled = Some((title + k, kind.is_some()));
                    host.texture_slot_tabled(title + k, kind.is_some());
                    if kind.is_some() {
                        host.mirror_after(list, title + k, table + u64::from(k) * 32);
                    }
                }
                // (Where the title has it changes with nearly every
                // table: not worth another look in the list's views.)
                if was.0 != listed.ready || !quick && was.1 != listed.tabled {
                    crate::descriptor::host::note_listed(recording, words, listed);
                }
                continue;
            }
            let used = group.entry(k);
            let words = crate::descriptor::record_at(table + u64::from(k) * 32);
            match crate::descriptor::view(table + u64::from(k) * 32) {
                Some(View::Constant(address, size)) => {
                    name(words);
                    // Renderer port 5: title memory in place (and, with
                    // `VICTORY_PORT_CBV_COPIES=1`, host copies too) is the
                    // card's to read where it is; nothing is copied.
                    let in_place = crate::port_cbv::in_place_on();
                    let copies = crate::port_cbv::copies_on();
                    if in_place || copies {
                        // (Without renderer port 1 nothing is in place, and
                        // only a copy that is there is looked at, in the
                        // card's memory or written by shaders: a small one
                        // that a copy at its place in the list writes else
                        // has the fill wait for the flights that write its
                        // source. None is made for constants.)
                        let shadow = if crate::port::on() {
                            crate::shadow::find(address, u64::from(size))
                        } else {
                            crate::shadow::held(address, u64::from(size)).filter(|s| s.carded() || s.written())
                        };
                        let choice = crate::port_cbv::table_use(
                            in_place,
                            copies,
                            shadow.is_some(),
                            shadow.as_ref().is_some_and(|s| s.in_place()),
                        );
                        match (choice, shadow) {
                            (crate::port_cbv::TableUse::InPlace, Some(shadow)) => {
                                if host.constant_raw_at(index, &shadow.buffer, shadow.gpu(address), size) {
                                    crate::port_cbv::in_place(size);
                                    continue;
                                }
                                crate::port_cbv::copied(false);
                            }
                            (crate::port_cbv::TableUse::HostCopy, Some(shadow)) => {
                                if batched && host.constant_batched(recording, index, &shadow, address, size)
                                    || host.constant_raw_at(index, &shadow.buffer, shadow.gpu(address), size) {
                                    shadow.refresh(list, address, u64::from(size));
                                    crate::port_cbv::in_copy(size);
                                    continue;
                                }
                                crate::port_cbv::copied(false);
                            }
                            _ => crate::port_cbv::copied(true),
                        }
                    }
                    let Some((buffer, gpu, to)) = list.scratch_held(u64::from(size)) else {
                        host.make_null(index);
                        continue;
                    };
                    let slot = (std::ptr::from_ref(heap) as usize, index);
                    list.defer_constants(to, address as *const u8, size as usize, slot);
                    host.constant_at(index, &buffer, gpu, size);
                }
                Some(view) => {
                    // (A null view of the title's is nothing too: it fills
                    // its tables with them and sets them after, maybe once
                    // the draw is recorded here.)
                    if view.shows_nothing() {
                        name(words);
                    }
                    host.make_at(index, halved.as_ref().unwrap_or(&view));
                    let kind = used.map(|u| u.kind).or_else(|| {
                        selected.binary_search(&k).ok().and_then(|_| view_kind(&view))
                    });
                    if let Some(kind) = kind {
                        readable(list, kind, &view);
                    }
                    // The title's slot is a table's: out of the queue
                    // of textures picked by index if the draw read it
                    // (its texture is up to date now), and made in
                    // place as the texture pass would have made it,
                    // for a shader that picks it by index all the same.
                    if let Some(title) = title_first
                        && crate::descriptor::host::is_texture_view(&view)
                    {
                        host.texture_slot_tabled(title + k, kind.is_some());
                        if kind.is_some() {
                            host.mirror_after(list, title + k, table + u64::from(k) * 32);
                        }
                    }
                }
                None => {
                    host.make_null(index);
                    if used.is_some() {
                        name(words);
                        once!(slot = group.slot, "a table entry without a view");
                    }
                }
            }
        }
        if batched {
            host.made_together();
        }
    }

    /// The descriptors a shader reads through tables. Tables holding a
    /// constant buffer are made afresh for the draw in dynamic slots, with
    /// the constant data copied to upload memory when the list is
    /// submitted: the host wants constant buffers 256-byte aligned, the
    /// console only 16. Returns those tables' new byte offsets by root
    /// parameter; the other tables' slots are made from the title's.
    ///
    /// Within a list, the same table holding the same descriptors is made
    /// once: its constant data is copied at submission either way, and the
    /// big tables the world binds would otherwise take hundreds of slots per
    /// draw, wrapping the dynamic slots onto lists not yet submitted.
    pub(crate) fn tables(
        &mut self,
        list: &HostList,
        plan: &TablePlan,
        compute: bool,
        reads: Option<&[(u8, u64)]>,
    ) -> Few<(u8, u32), 16> {
        if self.recording == 0 {
            static NEXT: AtomicU64 = AtomicU64::new(1);
            self.recording = NEXT.fetch_add(1, Ordering::Relaxed);
            self.noted.clear();
        }
        let mut fresh = [0u64; 4];
        let mut halves = [0u64; 4];
        let tell_ahead = crate::asked!("VICTORY_TELL_AHEAD");
        let selected_slot = |mask: &[u64; 4], slot: u8| mask[usize::from(slot / 64)] & (1u64 << (slot % 64)) != 0;
        for group in &plan.groups {
            let slot = group.slot;
            let needs_snapshot = group.has_cbv
                || match self.roots_ref(compute).get(usize::from(slot)) {
                    Some(&Root::Table(table)) => self.heap_of(table).is_some_and(|heap| {
                        heap.host().is_some_and(|host| {
                            group.needs_snapshot(heap, host.count(), table)
                                || tell_ahead && group.changed_under_draws(heap, host, table, &self.picked(group, compute))
                        })
                    }),
                    _ => false,
                };
            let halved = !group.half.is_empty()
                && matches!(self.roots_ref(compute).get(usize::from(slot)), Some(&Root::Table(table)) if group.halves_shown(table));
            if halved {
                halves[usize::from(slot / 64)] |= 1u64 << (slot % 64);
            }
            if needs_snapshot || halved {
                fresh[usize::from(slot / 64)] |= 1u64 << (slot % 64);
            }
        }
        for &(g, e) in &plan.direct {
            let group = &plan.groups[g];
            if !selected_slot(&fresh, group.slot)
                && let Some(slot) = self.table_entry(list, &group.entries[e], compute)
            {
                self.note_in_place(slot);
            }
        }
        let mut made = Few::default();
        let mut near = std::mem::take(&mut self.near);
        let mut named = std::mem::take(&mut self.named);
        for group in &plan.groups {
            let slot = group.slot;
            if !selected_slot(&fresh, slot) {
                continue;
            }
            let Some(&Root::Table(table)) = self.roots_ref(compute).get(usize::from(slot)) else {
                continue;
            };
            let entries = &group.entries;
            let Some(heap) = self.heap_of(table) else {
                continue;
            };
            if heap.samplers() || (table - heap.start) % 32 != 0 {
                continue;
            }
            let Some(host) = heap.host() else {
                continue;
            };
            let mut selected = self.picked(group, compute);
            let halved = selected_slot(&halves, slot);
            if halved {
                // (Half places past the start of the range that declares them.)
                selected.extend(group.half.iter().filter(|&&k| group.entry(k).is_none()));
                selected.sort_unstable();
                selected.dedup();
            }
            let n = (group.max_dword / 8).max(selected.last().copied().unwrap_or(0)) + 1;
            let last = table.checked_add(u64::from(n - 1) * 32);
            if n > crate::descriptor::host::DYNAMIC
                || last.and_then(|handle| heap.index(handle)).is_none()
            {
                once!(slot, n, "fresh descriptor table exceeds the available span");
                continue;
            }
            // The table and what its entries hold (record words).
            let key = {
                let mut h = RecordHash::default();
                for k in 0..n {
                    let at = table + u64::from(k) * 32;
                    // SAFETY: a descriptor slot in title memory.
                    h.add(unsafe { (at as *const [u32; 3]).read_unaligned() });
                }
                // (Another table than the same slots made for a shader that reads them in the
                // title's formats.)
                for &k in group.half.iter().filter(|_| halved) {
                    h.add([u32::MAX, k, 0x4861_6c66]);
                }
                (table, n, h.0)
            };
            // Of the table's slots, those made: the ones the shader's code
            // reads or names, where that is known.
            let want = match reads {
                Some(reads) if n <= 64 => {
                    let read = reads.iter().find(|r| r.0 == slot).map_or(0, |r| r.1);
                    selected.iter().fold(read | group.named, |bits, &k| bits | 1 << k)
                }
                _ => u64::MAX,
            };
            // Who reads of it, and as what, as far as [`readable`] goes by it.
            let reader = (std::ptr::from_ref(plan) as usize, plan.direct.len(), STORES.get(), TESTED_DEPTH.get().0);
            if let Some(known) = self.fresh_tables.get_mut(&key) {
                let first = known.first;
                // This reader had it brought up to date, and nothing in the
                // list changed since: nothing to do again.
                let once = ready_once() && selected.is_empty() && !group.has_uav;
                if once
                    && known.epoch == list.epoch()
                    && let Some((_, depth)) = known.ready.iter().find(|(r, _)| *r == reader)
                {
                    if *depth {
                        TESTED_DEPTH.set((reader.3, true));
                    }
                    made.push((slot, first * 32));
                    continue;
                }
                // Slots of it this reader reads and the ones before did not.
                let missing = want & !known.filled;
                known.filled |= missing;
                if n <= 64 && missing & (u64::MAX >> (64 - n)) != 0 {
                    let title_first = heap.index(table).filter(|first| first + n <= host.count());
                    self.fill_table(list, (&mut near, &mut named), (heap, host), (group, &selected), (table, title_first), (first, n), missing);
                }
                let depth_before = TESTED_DEPTH.get();
                TESTED_DEPTH.set((depth_before.0, false));
                for u in entries.iter().filter(|u| u.kind != ResourceType::Cbv) {
                    self.bring(list, u.kind, table + u64::from(u.table_offset_dwords) * 4);
                }
                for k in selected {
                    if group.entry(k).is_some() {
                        continue;
                    }
                    let handle = table + u64::from(k) * 32;
                    if let Some(view) = crate::descriptor::view(handle)
                        && let Some(kind) = view_kind(&view)
                    {
                        readable(list, kind, &view);
                    }
                }
                let depth = TESTED_DEPTH.get().1;
                TESTED_DEPTH.set((depth_before.0, depth_before.1 || depth));
                if once && let Some(known) = self.fresh_tables.get_mut(&key) {
                    // (The epoch as it is now: what this changed itself it
                    // need not do again.)
                    let epoch = list.epoch();
                    if known.epoch != epoch {
                        known.epoch = epoch;
                        known.ready.clear();
                    }
                    if known.ready.len() < 16 {
                        known.ready.push((reader, depth));
                    }
                }
                made.push((slot, first * 32));
                continue;
            }
            let Some(first) = host.dynamic(n) else {
                // No room: the draw must not run with the title's own
                // offsets (slots never made for it); `bind` drops it.
                made.push((slot, u32::MAX));
                continue;
            };
            #[cfg(feature = "diagnostics")]
            tables_seen::note(key);
            self.fresh_tables.insert(key, FreshTable { first, filled: want, epoch: 0, ready: Vec::new() });
            self.dynamic
                .push((std::ptr::from_ref(heap) as usize, first, n));
            // The title's own slots of this table: what the draw reads of
            // them it brings up to date here, in the dynamic slots.
            let title_first = heap.index(table).filter(|first| first + n <= host.count());
            // They are such a table's, whatever they hold. (Of a big one,
            // which may lie over slots shaders pick by index, only the ones
            // the shader names.)
            if let Some(title) = title_first {
                for k in (0..n).filter(|&k| n <= 64 || group.entry(k).is_some()) {
                    host.slot_tabled(title + k);
                }
            }
            if reads.is_some() && n <= 64 {
                LEFT_SLOTS[0].fetch_add(u64::from(n), Ordering::Relaxed);
                LEFT_SLOTS[1].fetch_add(u64::from(n - (want & (u64::MAX >> (64 - n))).count_ones()), Ordering::Relaxed);
            }
            self.fill_table(list, (&mut near, &mut named), (heap, host), (group, &selected), (table, title_first), (first, n), want);
            made.push((slot, first * 32));
        }
        self.near = near;
        if !named.is_empty() {
            list.slots_made(&mut named);
        }
        self.named = named;
        #[cfg(feature = "diagnostics")]
        if let Some(shader) = crate::host::seen::tables::watched(self.pipeline as This) {
            for group in &plan.groups {
                let Some(&Root::Table(table)) = self.roots_ref(compute).get(usize::from(group.slot)) else { continue };
                let Some(heap) = self.heap_of(table).filter(|heap| !heap.samplers()) else { continue };
                let fresh = made.iter().find(|m| m.0 == group.slot && m.1 != u32::MAX).map(|m| m.1 / 32);
                let Some(first) = fresh.or_else(|| heap.index(table)) else { continue };
                let numbers = group.entries.iter().map(|u| u.table_offset_dwords / 8).chain(self.picked(group, compute));
                let start = heap.index(table).map_or(0, |i| table - u64::from(i) * 32);
                crate::host::seen::tables::read(list, shader, (group.slot, table, start), (first, fresh.is_some()), numbers);
            }
        }
        made
    }

    /// Draws of a pipeline `VICTORY_DRAW_NOTE` names (`crate::pipeline::noted`),
    /// logged with their arguments: the first 64, then every 64th, and any
    /// with more than a million vertices or instances.
    #[cfg(feature = "diagnostics")]
    fn note_draw(&self, kind: &str, count: u32, instances: u32, first: u32, first_instance: u32) {
        static NOTED: AtomicU64 = AtomicU64::new(0);
        let Some(hash) = crate::pipeline::noted(self.pipeline as This) else { return };
        let n = NOTED.fetch_add(1, Ordering::Relaxed);
        let big = count > 1_000_000 || instances > 1_000_000;
        if n < 64 || n.is_multiple_of(64) || big {
            let v = self.vertex[0];
            tracing::info!(
                n,
                hash,
                kind,
                count,
                instances,
                first,
                first_instance,
                topology = self.topology,
                frame = crate::frame::current(),
                vb = format_args!("{:#x}+{} stride {}", v.address, v.size, v.stride),
                "a noted draw (VICTORY_DRAW_NOTE)"
            );
            // What it reads, view by view: the full-screen draw that hangs the card reads three
            // textures, a constant buffer and a sampler from the heap by an index the title computes.
            if n < 16 {
                for read in self.reads(false) {
                    tracing::info!(n, hash, read, "a noted draw reads (VICTORY_DRAW_NOTE)");
                }
                // The heaps it has bound: a shader that picks samplers from the heap with no sampler
                // heap bound reads nothing defined. And its targets, against the textures it reads.
                let heaps: Vec<String> = self
                    .heaps
                    .iter()
                    .filter(|&&h| h != 0)
                    .map(|&h| {
                        let heap = crate::descriptor::heap(h as This);
                        format!(
                            "{h:#x} {} of {} slots, host heap {}",
                            if heap.samplers() { "samplers" } else { "views" },
                            heap.count(),
                            heap.host().is_some()
                        )
                    })
                    .collect();
                let targets: Vec<String> = self
                    .targets
                    .iter()
                    .map(|&t| match crate::resource::host_made(t as This) {
                        // SAFETY: a live resource.
                        Some(r) => {
                            let d = unsafe { r.GetDesc() };
                            format!("{}x{} f{} of {:?}", d.Width, d.Height, d.Format.0, t as This)
                        }
                        None => format!("{t:#x} without a host resource"),
                    })
                    .collect();
                tracing::info!(
                    n,
                    hash,
                    heaps = ?heaps,
                    fallback_heaps = crate::host::fallback_heaps(),
                    targets = ?targets,
                    "a noted draw's heaps and targets (VICTORY_DRAW_NOTE)"
                );
                self.note_constants(n, &hash);
            }
        }
    }

    /// For a noted draw: each constant buffer its shaders read, word by word,
    /// and the title's sampler-heap slots its words could name. The pixel
    /// shader that hangs the RX 580 picks its two samplers from the heap by
    /// words of its constant buffer (masked to 2047), while the title's
    /// sampler heap has 128 slots: a slot past them is only in ours.
    #[cfg(feature = "diagnostics")]
    fn note_constants(&self, n: u64, hash: &str) {
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else { return };
        let mut words: Vec<u32> = Vec::new();
        for stage in &p.stages {
            for u in &stage.translated().used {
                if u.kind != ResourceType::Cbv || u.root != RootType::Table {
                    continue;
                }
                let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else { continue };
                let handle = table + u64::from(u.table_offset_dwords) * 4;
                let Some(View::Constant(address, size)) = crate::descriptor::view(handle) else { continue };
                let len = (size as usize).min(1024);
                if !crate::texture::committed(address as *const u8, len) {
                    continue;
                }
                // SAFETY: committed title memory of that many bytes.
                let bytes = unsafe { std::slice::from_raw_parts(address as *const u8, len) };
                let these: Vec<u32> =
                    bytes.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
                let text: Vec<String> = these
                    .chunks(4)
                    .enumerate()
                    .map(|(line, w)| format!("{line}: {:08x} {:08x} {:08x} {:08x}", w[0], w.get(1).copied().unwrap_or(0), w.get(2).copied().unwrap_or(0), w.get(3).copied().unwrap_or(0)))
                    .collect();
                tracing::info!(
                    n,
                    hash,
                    stage = stage.shader.hash,
                    at = format_args!("{address:#x}+{size}"),
                    words = %text.join(" | "),
                    "a noted draw's constant buffer (VICTORY_DRAW_NOTE)"
                );
                words.extend(these);
            }
        }
        // The sampler-heap slots that small words name, as the title wrote them.
        let Some(&samplers) = self.heaps.iter().find(|&&h| h != 0 && crate::descriptor::heap(h as This).samplers()) else {
            return;
        };
        let heap = crate::descriptor::heap(samplers as This);
        let mut seen = std::collections::BTreeSet::new();
        for &w in &words {
            let index = w & 2047;
            if w > 2047 || !seen.insert(index) || seen.len() > 24 {
                continue;
            }
            let slot = match heap.handle(index) {
                Some(at) if crate::texture::committed(at as *const u8, 16) => {
                    // SAFETY: committed title memory of 16 bytes.
                    let d = unsafe { (at as *const [u32; 4]).read_unaligned() };
                    format!("{:08x} {:08x} {:08x} {:08x}", d[0], d[1], d[2], d[3])
                }
                Some(_) => "not committed".into(),
                None => format!("past the title's {} slots", heap.count()),
            };
            tracing::info!(n, hash, index, slot, "a noted draw's sampler slot (VICTORY_DRAW_NOTE)");
        }
    }

    /// The first draws, at debug level: what they bind and read
    /// (diagnostics builds).
    #[cfg(feature = "diagnostics")]
    fn trace(&self, kind: &str, count: u32, first: u32) {
        static TRACED: AtomicU64 = AtomicU64::new(0);
        if !tracing::enabled!(tracing::Level::DEBUG) {
            return;
        }
        let listed = crate::capture::listed(crate::queue::presented() + 1);
        let logged = listed || TRACED.fetch_add(1, Ordering::Relaxed) < 64;
        let targets: Vec<String> = self
            .targets
            .iter()
            .filter_map(|&t| crate::resource::host_made(t as This))
            .map(|t| {
                // SAFETY: a live resource.
                let d = unsafe { t.GetDesc() };
                format!("{}x{} f{}", d.Width, d.Height, d.Format.0)
            })
            .collect();
        let v = self.vertex[0];
        let line = format!(
            "{kind} {count} from {first} topology {} pipeline {:#x} targets {targets:?} vb {:#x}+{} stride {} reads {:?}",
            self.topology,
            self.pipeline,
            v.address,
            v.size,
            v.stride,
            self.reads(false)
        );
        if logged {
            tracing::debug!("draw {line}");
        }
        let mut frame = FRAME.lock().unwrap_or_else(|e| e.into_inner());
        if frame.len() < 256 {
            frame.push(line);
        }
    }

    /// What a draw's shaders read, one line per used resource (diagnostics
    /// builds).
    #[cfg(feature = "diagnostics")]
    fn reads(&self, compute: bool) -> Vec<String> {
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return vec!["no host pipeline".into()];
        };
        let mut out = Vec::new();
        for stage in &p.stages {
            let t = stage.translated();
            for u in &t.used {
                let what = match (u.root, self.roots_ref(compute).get(usize::from(u.slot))) {
                    (RootType::Table, Some(Root::Table(table))) => {
                        let handle = table + u64::from(u.table_offset_dwords) * 4;
                        describe(crate::descriptor::view(handle).as_ref())
                    }
                    (root, _) => format!("{root:?}"),
                };
                out.push(format!(
                    "{} {:?} s{}+{}: {what}",
                    stage.shader.hash, u.kind, u.slot, u.table_offset_dwords
                ));
            }
        }
        out
    }

    pub(crate) fn draw(
        &mut self,
        list: &HostList,
        vertices: u32,
        instances: u32,
        first: u32,
        first_instance: u32,
    ) {
        self.window = None;
        #[cfg(feature = "diagnostics")]
        self.trace("draw", vertices, first);
        #[cfg(feature = "diagnostics")]
        self.note_draw("draw", vertices, instances, first, first_instance);
        let ready = self.prepare(list, false);
        // A pipeline with the rectangle geometry stage draws the title's
        // vertices as they are; any other gets its rectangles expanded.
        let rects = self.topology == RECTANGLES && !self.completes_rects();
        let ran = ready && (!rects || self.rectangles(list, vertices, first));
        if ran {
            // Rectangles were expanded into their own vertex buffers.
            let (count, from) = if rects {
                (vertices / 3 * 6, 0)
            } else {
                (vertices, first)
            };
            #[cfg(feature = "diagnostics")]
            list.note_op(|| self.op_text(format!("draw {count}x{instances}"), false));
            #[cfg(feature = "diagnostics")]
            let stamp = crate::host::rtstamps::before(&list.list);
            #[cfg(feature = "diagnostics")]
            let begun = crate::host::seen::drawn::begin(&list.list);
            // SAFETY: an open list with everything set.
            unsafe {
                list.list
                    .DrawInstanced(count, instances, from, first_instance)
            };
            #[cfg(feature = "diagnostics")]
            self.drawn(list, begun, count ^ from.rotate_left(12) ^ instances.rotate_left(24) ^ first_instance.rotate_left(6));
            #[cfg(feature = "diagnostics")]
            self.stamp_draw(list, stamp);
            self.drew(list, crate::pipeline::host_pipeline(self.pipeline as This));
            DRAWN.fetch_add(1, Ordering::Relaxed);
        }
        if !ran {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "diagnostics")]
            dropped(self.pipeline);
        }
    }

    /// Whether the bound pipeline completes rectangles itself, in the
    /// geometry stage rectangle pipelines get (`HostPipeline::rects`).
    fn completes_rects(&self) -> bool {
        crate::pipeline::host_pipeline(self.pipeline as This).is_some_and(|p| p.rects)
    }

    /// Binds vertex buffers holding the rectangles of vertices `first..first
    /// + count` as triangles, made when the list is submitted.
    fn rectangles(&self, list: &HostList, count: u32, first: u32) -> bool {
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            return false;
        };
        let rects = u64::from(count / 3);
        for slot in 0..32 {
            let elements: Vec<(u32, u32)> = p
                .inputs
                .iter()
                .filter(|e| e.slot == slot && !e.per_instance)
                .map(|e| (e.offset, e.format))
                .collect();
            if elements.is_empty() {
                continue;
            }
            let v = self.vertex[slot as usize];
            let stride = u64::from(v.stride);
            let from = v.address + u64::from(first) * stride;
            if v.address == 0
                || stride == 0
                || u64::from(first + count) * stride > u64::from(v.size)
                || crate::shadow::find(from, rects * 3 * stride).is_none()
            {
                once!(slot, "rectangle vertices outside their buffer");
                return false;
            }
            let Some((gpu, to)) = list.scratch(rects * 6 * stride) else {
                return false;
            };
            let (from, to, stride) = (from as usize, to as usize, stride as usize);
            let n = rects as usize;
            list.defer_host_read(from, n * 3 * stride, move || {
                // The vertices are read through the kernel, at submission; in
                // place only if that fails, with no change of mapping under
                // the read (see `crate::watch::title_memory_reading`): while
                // the world streams a change is under way most of the time,
                // and this is the thread that submits.
                let mut read = vec![0u8; n * 3 * stride];
                let held = (!crate::host::read_into(from as *const u8, &mut read)).then(crate::watch::title_memory_reading);
                // SAFETY: the vertices lie in a title buffer (checked when
                // recorded) and the scratch memory is the list's.
                let (src, dst) = unsafe {
                    (
                        if held.is_some() { std::slice::from_raw_parts(from as *const u8, n * 3 * stride) } else { &read[..] },
                        std::slice::from_raw_parts_mut(to as *mut u8, n * 6 * stride),
                    )
                };
                crate::primitive::expand_rects(src, dst, stride, &elements);
            });
            let view = D3D12_VERTEX_BUFFER_VIEW {
                BufferLocation: gpu,
                SizeInBytes: (rects * 6 * stride as u64) as u32,
                StrideInBytes: v.stride,
            };
            // SAFETY: an open list; the view names live scratch memory.
            unsafe { list.list.IASetVertexBuffers(slot, Some(&[view])) };
        }
        true
    }

    pub(crate) fn draw_indexed(
        &mut self,
        list: &HostList,
        indices: u32,
        instances: u32,
        first: u32,
        base: i32,
        first_instance: u32,
    ) {
        self.window = None;
        #[cfg(feature = "diagnostics")]
        self.trace("indexed", indices, first);
        #[cfg(feature = "diagnostics")]
        self.note_draw("indexed", indices, instances, first, first_instance);
        // Indexed rectangles are drawn by the rectangle geometry stage
        // alone (nothing expands them on the CPU).
        let lost = self.topology == RECTANGLES && !self.completes_rects();
        if lost {
            once!("indexed rectangles not drawn");
        }
        let ran = !lost && self.prepare(list, true);
        if ran {
            #[cfg(feature = "diagnostics")]
            list.note_op(|| self.op_text(format!("indexed {indices}x{instances}"), false));
            #[cfg(feature = "diagnostics")]
            let stamp = crate::host::rtstamps::before(&list.list);
            #[cfg(feature = "diagnostics")]
            let begun = crate::host::seen::drawn::begin(&list.list);
            // SAFETY: an open list with everything set.
            unsafe {
                list.list
                    .DrawIndexedInstanced(indices, instances, first, base, first_instance)
            };
            #[cfg(feature = "diagnostics")]
            self.drawn(list, begun, indices ^ first.rotate_left(12) ^ instances.rotate_left(24) ^ first_instance.rotate_left(6) ^ base as u32);
            #[cfg(feature = "diagnostics")]
            self.stamp_draw(list, stamp);
            self.drew(list, crate::pipeline::host_pipeline(self.pipeline as This));
            DRAWN.fetch_add(1, Ordering::Relaxed);
        }
        if !ran {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            #[cfg(feature = "diagnostics")]
            dropped(self.pipeline);
        }
    }
}

impl State {
    /// Shaders that can write buffers were recorded: arguments may be others
    /// from here on.
    fn buffers_written(&mut self) {
        match &mut self.batch {
            Some(batch) if batches() == 2 => batch.wrote = true,
            batch => *batch = None,
        }
    }

    /// A draw with the pipeline `p` was recorded (as [`State::buffers_written`]
    /// if its shaders can store to buffers).
    fn drew(&mut self, list: &HostList, p: Option<&HostPipeline>) {
        if p.is_none_or(|p| p.stages.iter().any(|stage| stage.translated().stores)) {
            self.batch = None;
        }
        if let Some(p) = p
            && p.stages.iter().any(|s| s.shader.probe.is_some())
        {
            self.light_probe(list, p, false);
        }
    }

    /// A buffer was copied to: what was clamped of it ahead is clamped anew.
    pub(crate) fn copied(&mut self) {
        self.window = None;
        self.batch = None;
    }

    /// The title waits for earlier work (a barrier or a pipeline sync).
    pub(crate) fn synced(&mut self) {
        self.earlier = None;
        if self.batch.as_ref().is_some_and(|b| b.wrote) {
            self.batch = None;
        }
    }

    /// Where the clamped record of `kind` at `arguments` of the copy `args`
    /// is, from the open batch or a new one ([`batches`]). `None` if it
    /// cannot be clamped in one.
    fn batched(
        &mut self,
        list: &HostList,
        args: &std::sync::Arc<crate::shadow::Shadow>,
        arguments: u64,
        kind: u32,
    ) -> Option<(ID3D12Resource, u64)> {
        const BATCH_USE: usize = usize::MAX - 0x78;
        const DISPATCH: u32 = 2;
        // Another host list, or this one after its reset ([`windows`]).
        if list.first_use(BATCH_USE) {
            self.batch = None;
        }
        // A draw after dispatches waits for them.
        if kind != DISPATCH {
            self.synced();
        }
        let (id, offset) = (args.id(), args.offset(arguments));
        if let Some(b) = &mut self.batch
            && let Some(at) = b.table.place(id, offset, kind)
        {
            return Some((b.scratch.clone(), at));
        }
        self.batch = None;
        let (mut table, scratch) = crate::indirect::open_batch(list, (id, &args.buffer), &argument_copies(args))?;
        self.host_pipeline = 0;
        self.host_roots[1] = 0;
        let at = table.place(id, offset, kind)?;
        self.batch = Some(Batch { table, scratch: scratch.clone(), wrote: false });
        Some((scratch, at))
    }

    /// Indirect execution of a one-argument signature of `kind` (PC
    /// numbering: 0 draw, 1 indexed draw, 2 dispatch, 10 mesh dispatch) with
    /// records `stride` bytes apart at title address `arguments`, and the
    /// record count at `count` if the title gives one: the GPU reads them
    /// from the buffer's host copy, where earlier dispatches may have
    /// written them. False if it cannot run on the host.
    pub(crate) fn execute_indirect(
        &mut self,
        list: &HostList,
        (kind, stride, max): (u32, u32, u32),
        arguments: u64,
        count: Option<u64>,
    ) -> bool {
        // Only a mesh dispatch run as compute may join the list's run of held
        // ones ([`State::mesh_run_call`]): anything else comes after them.
        if kind != 10 || crate::pipeline::host_pipeline(self.pipeline as This).is_none_or(|p| p.fallback.is_none()) {
            self.end_mesh_run(list);
        }
        // Skip before the argument clamp can mutate the indirect buffer.
        #[cfg(feature = "diagnostics")]
        if crate::pipeline::is_skipped(self.pipeline as This) {
            crate::pipeline::note_drop(self.pipeline as This);
            return false;
        }
        if crate::pipeline::is_builder(self.pipeline as This) && !crate::pipeline::builder_runs() {
            return false;
        }
        const DRAW: u32 = 0;
        const INDEXED: u32 = 1;
        const DISPATCH: u32 = 2;
        const MESH: u32 = 10;
        #[cfg(feature = "diagnostics")]
        let why = |what: &str| crate::pipeline::note_why(format!("indirect kind {kind}: {what}"));
        #[cfg(not(feature = "diagnostics"))]
        let why = |_: &str| {};
        let Some(p) = crate::pipeline::host_pipeline(self.pipeline as This) else {
            #[cfg(feature = "diagnostics")]
            crate::pipeline::note_drop(self.pipeline as This);
            return false;
        };
        // Indirect rectangles (the title's tiled lighting, 256
        // indirect draws a frame, makes their corners from the vertex
        // number) are completed by the pipeline's geometry stage: the
        // arguments stay the title's, three vertices a rectangle. They
        // cannot be expanded on the CPU, which does not know their count.
        // shortcut: in a pipeline without that stage, a rectangle with no
        // per-vertex inputs is drawn as its first triangle (three vertices,
        // half of it), and one with vertex buffers is not drawn.
        let made_rects = !p.rects
            && kind == DRAW
            && self.topology == RECTANGLES
            && !p.inputs.iter().any(|e| !e.per_instance);
        if made_rects {
            once!("indirect rectangles without vertex inputs drawn as their first triangle");
        }
        let matches_kind = match kind {
            DRAW | INDEXED => {
                (self.topology != RECTANGLES || made_rects || p.rects) && !p.compute && !p.mesh
            }
            MESH => !p.compute && p.mesh,
            DISPATCH => p.compute,
            _ => false,
        };
        if !matches_kind {
            why(&format!(
                "pipeline mismatch (compute {}, mesh {}, topology {})",
                p.compute, p.mesh, self.topology
            ));
            return false;
        }
        let len = u64::from(stride) * u64::from(max.max(1));
        let Some(args) = crate::shadow::find_any(arguments, len) else {
            why("arguments outside title buffers");
            return false;
        };
        let counter = match count {
            Some(at) => match crate::shadow::find_any(at, 4) {
                Some(s) => Some((s, at)),
                None => {
                    why("count outside title buffers");
                    return false;
                }
            },
            None => None,
        };
        let Some(signature) = matches!(kind, DRAW | INDEXED | DISPATCH | MESH)
            .then(|| host_signature(kind, stride))
            .flatten()
        else {
            why("no host signature");
            return false;
        };
        if kind == MESH && (mesh_test() == 1 || !mesh_kept(self.pipeline)) {
            why("mesh draws are switched off (VICTORY_MESH_TEST=skip)");
            return false;
        }
        if kind == MESH && self.far_shadow_mesh() {
            why("a far cascade of the sun's shadows (VICTORY_SKIP_SHADOW_MESH)");
            return false;
        }
        // A pipeline whose mesh program runs as compute (no mesh shaders on
        // the host) has no mesh pipeline for a mesh command signature, and
        // its records' group counts are on the card: a pass of ours turns
        // them into commands of its own (`crate::mesh_indirect`, from
        // avatarmanz#20), executed as the direct fallback draws are
        // ([`State::indirect_mesh_fallback`]). Until then ~3,000 a frame were
        // dropped in the world on the RX 580: the scenery and the people,
        // with only what is drawn otherwise (hair) left on the screen.
        // (Executed with the fallback vertex shader's pipeline as it stands,
        // D3D12 leaves them undefined: "A Vertex Shader PSO is currently set
        // ... the ExecuteIndirect configuration expects a different type of
        // PSO", 508 times a run.)
        if kind == MESH
            && let Some(f) = &p.fallback
        {
            args.refresh(list, arguments, len);
            if let Some((shadow, at)) = &counter {
                shadow.refresh(list, *at, 4);
            }
            // The program run as compute stores to buffers: a window of
            // records clamped ahead ends here, as for any such draw.
            self.window = None;
            let count = counter.as_ref().map(|(shadow, at)| shadow.gpu(*at));
            // One record: held in the list's run, if runs are on.
            if max == 1 {
                let groups = HeldGroups::Record {
                    args: args.gpu(arguments),
                    stride,
                    count,
                    #[cfg(feature = "diagnostics")]
                    title: arguments,
                };
                if let Some(ran) = self.mesh_run_call(list, p, f, groups) {
                    return ran;
                }
            } else if crate::mesh_indirect::run().is_some() {
                crate::mesh_indirect::note_run(4, 1);
            }
            self.end_mesh_run(list);
            self.host_pipeline = 0;
            self.host_roots[1] = 0;
            #[cfg(feature = "diagnostics")]
            let stamp = crate::host::rtstamps::before(&list.list);
            #[cfg(feature = "diagnostics")]
            let begun = crate::host::seen::drawn::begin(&list.list);
            let ran = self.indirect_mesh_fallback(list, p, f, (args.gpu(arguments), stride, max), count);
            #[cfg(feature = "diagnostics")]
            self.drawn(list, begun, (arguments >> 2) as u32 & 0x7fff_ffff);
            #[cfg(feature = "diagnostics")]
            crate::host::rtstamps::after(&list.list, stamp, crate::host::rtstamps::Kind::MeshAlone, p.pso.as_raw() as usize, &p.name);
            if !ran {
                why("mesh fallback could not run");
            }
            return ran;
        }
        // Renderer port 1: arguments (or their count) in the title's memory
        // read in place ([`in_place_order`]): clamped alone, right before
        // their execution, after a wait for every earlier shader write.
        let in_place = args.in_place() || counter.as_ref().is_some_and(|(s, _)| s.in_place());
        if in_place {
            in_place_indirect(arguments, kind);
        }
        let ordered = in_place && in_place_order();
        // Alone (`VICTORY_PORT_CONSTANTS_ORDER_ALONE=1`): no batch at all.
        // Else a batch that a shader writing buffers was recorded after is
        // not used: a new one is opened here, after it (what
        // `VICTORY_INDIRECT_BATCH=1` does for every batch).
        let alone = ordered && in_place_alone();
        if ordered {
            if alone || self.batch.as_ref().is_some_and(|b| b.wrote) {
                self.batch = None;
            }
            self.window = None;
        }
        // One record without a count: clamped in a batch (`batches`).
        let batch = if !alone && batches() > 0 && max == 1 && count.is_none() {
            args.refresh(list, arguments, len);
            self.batched(list, &args, arguments, kind)
        } else {
            None
        };
        if batch.is_some() {
            self.window = None;
        }
        // A window of records clamped in one pass (`windows`): for single
        // records without a count buffer, drawn by shaders that store to no
        // buffer. Anything else ends the window: it uses the scratch buffer
        // or may write the arguments.
        const WINDOW_USE: usize = usize::MAX - 0x77;
        let offset = args.offset(arguments);
        let windowed = windows()
            && !ordered
            && kind != DISPATCH
            && max == 1
            && count.is_none()
            && !p.stages.iter().any(|stage| stage.translated().stores);
        // Another host list (a new one after a cut, or this one after its
        // reset) has another scratch buffer, or this one's with old bytes.
        if !windowed || list.first_use(WINDOW_USE) {
            self.window = None;
        }
        let same = |w: &Window| w.copy == args.id() && w.kind == kind && w.stride == stride;
        let hit = self
            .window
            .as_ref()
            .filter(|w| same(w) && offset >= w.base)
            .filter(|w| (offset - w.base) % u64::from(w.step) == 0 && (offset - w.base) / u64::from(w.step) < u64::from(w.records))
            .map(|w| (w.scratch.clone(), offset - w.base));
        let (bounded, at) = match batch.or(hit) {
            Some(hit) => hit,
            None => {
                // A record a short step after the last window's last one
                // (the same step as that window's, if it had one): the
                // title walks the buffer, so the ones that step apart
                // after it are clamped with it.
                let (step, records) = match &self.window {
                    Some(w) if windowed && same(w) => {
                        let last = w.base + u64::from(w.records - 1) * u64::from(w.step);
                        let step = offset.saturating_sub(last);
                        let walks = step >= u64::from(stride)
                            && step <= 256
                            && step % 4 == 0
                            && (w.records == 1 || step == u64::from(w.step));
                        if walks {
                            let fit = (args.left(arguments) / step).min(WINDOW_MOST) as u32;
                            (step as u32, (if w.records == 1 { 16 } else { w.records * 2 }).min(fit).max(1))
                        } else {
                            (stride, max)
                        }
                    }
                    _ => (stride, max),
                };
                args.refresh(list, arguments, len.max(u64::from(step) * u64::from(records)));
                if let Some((s, at)) = &counter {
                    s.refresh(list, *at, 4);
                }
                // Bounded first: the clamp binds a compute pipeline of its
                // own and copies clamped active records into a scratch
                // buffer at offset 0.
                let count_arg = counter.as_ref().map(|(s, at)| (&s.buffer, s.offset(*at)));
                // More than the record asked for: a window clamped ahead,
                // whose unfilled slots must not spend the list's budget.
                let bounded = if windowed && records > 1 {
                    crate::indirect::bound_ahead(list, (&args.buffer, offset), (kind, step, records))
                } else {
                    crate::indirect::bound(list, (&args.buffer, offset), count_arg, (kind, step, records))
                };
                let Some(bounded) = bounded else {
                    self.window = None;
                    why("not bounded (no clamp, or arguments not 4-byte aligned)");
                    return false;
                };
                self.host_pipeline = 0;
                self.host_roots[1] = 0;
                self.window = windowed.then(|| Window {
                    copy: args.id(),
                    kind,
                    stride,
                    step,
                    base: offset,
                    records,
                    scratch: bounded.clone(),
                });
                (bounded, 0)
            }
        };
        let ran = match kind {
            DRAW | INDEXED => self.prepare(list, kind == INDEXED),
            MESH => self.prepare_for(list, false, true),
            DISPATCH => self.bind(list, p, true),
            _ => false,
        };
        if !ran {
            why("prepare failed");
            return false;
        }
        // (The count is the card's: a program of paired groups runs one
        // console group per host group.)
        if kind == DISPATCH
            && let Some((param, word)) = compute_word(p, victory_shader::emit::USER_DISPATCH_PAIRS_X)
        {
            // SAFETY: an open list; the root signature has the word.
            unsafe { list.list.SetComputeRoot32BitConstant(param, 0, word) };
        }
        #[cfg(feature = "diagnostics")]
        list.note_op(|| {
            self.op_text(format!("indirect kind {kind} max {max} at {arguments:#x}"), kind == DISPATCH)
        });
        #[cfg(feature = "diagnostics")]
        list.ran_indirect(p.pso.as_raw() as usize, &p.name, kind, max, &self.user);
        #[cfg(feature = "diagnostics")]
        if kind == DISPATCH && crate::host::argwatch::wanted(&p.name) {
            // `VICTORY_WATCH_INDIRECT_VIEW=<bytes in the table>+<byte>`: a word
            // the program reads through a view of its table, beside.
            let word = crate::host::argwatch::view_word().and_then(|(table, byte)| {
                let heap = (self.heaps[0] != 0).then(|| crate::descriptor::heap(self.heaps[0] as This))?;
                self.user.iter().find_map(|&user| {
                    let view = heap.handle((user.checked_add(table)?) / 32).and_then(crate::descriptor::view)?;
                    let (from, len) = crate::descriptor::host::buffer_range(&view)?;
                    (len >= u64::from(byte) + 4).then_some(from + u64::from(byte))
                })
            });
            crate::host::argwatch::note(list, &bounded, at, arguments, word);
        }
        if kind == MESH {
            self.mesh_scissor(list, true);
        }
        // SAFETY: an open list with everything set; the scratch buffer and
        // host copies are kept alive by the list, and the signature is cached.
        #[cfg(feature = "diagnostics")]
        let stamp = crate::host::rtstamps::before(&list.list);
        #[cfg(feature = "diagnostics")]
        let begun = match kind {
            DISPATCH => crate::host::seen::drawn::begin_dispatch(&list.list),
            _ => crate::host::seen::drawn::begin(&list.list),
        };
        unsafe {
            list.list.ExecuteIndirect(
                &signature,
                max,
                &bounded,
                at,
                counter.as_ref().map(|(s, _)| &s.buffer),
                counter.as_ref().map_or(0, |(s, at)| s.offset(*at)),
            )
        };
        #[cfg(feature = "diagnostics")]
        if kind == DISPATCH {
            crate::host::seen::drawn::end(&list.list, begun, (self.pipeline, &p.name), (arguments >> 2) as u32 & 0x7fff_ffff, 0);
            crate::host::seen::passes::ran(list, &p.name);
        } else {
            self.drawn(list, begun, (arguments >> 2) as u32 & 0x7fff_ffff);
        }
        if kind == MESH {
            self.mesh_scissor(list, false);
        }
        #[cfg(feature = "diagnostics")]
        if stamp.is_some() {
            let what = if kind == DISPATCH { self.stamp_kind(p) } else { crate::host::rtstamps::Kind::Indirect };
            crate::host::rtstamps::after(&list.list, stamp, what, p.pso.as_raw() as usize, &p.name);
        }
        if kind == DISPATCH {
            self.buffers_written();
        } else {
            self.drew(list, Some(p));
        }
        // The scratch buffer stays readable as arguments: the next draw of
        // the window reads it with no barrier, and the next clamp moves it
        // back (`crate::indirect`).
        if kind == DISPATCH {
            DISPATCHED.fetch_add(1, Ordering::Relaxed);
        } else {
            DRAWN.fetch_add(1, Ordering::Relaxed);
        }
        true
    }
}

/// `DispatchX`: the counts are threads (the console's dispatch initiator bit
/// "use thread dimensions"; DexNom/VIctory bc3cd4b0). Taken for groups, a
/// rehydration stage of the structure builder ran up to 64 times its threads
/// and stored over the structures after its own (runs light-1 to light-9).
const THREAD_DIMENSIONS: u32 = 0x20;

/// `VICTORY_THREAD_DIMENSIONS=0`: such counts are taken for groups, as before.
fn thread_dimensions() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_THREAD_DIMENSIONS").is_none_or(|v| v != "0"))
}

/// The groups of `size` threads that hold `threads`.
fn dispatch_groups(threads: [u32; 3], size: [u32; 3]) -> [u32; 3] {
    std::array::from_fn(|i| threads[i].div_ceil(size[i]))
}

/// Where a compute pipeline's user data has a word the host computes: the
/// root parameter and the dword in it.
/// The host groups along X for a direct dispatch of `x` console groups of
/// `p`: for a program of paired groups (`USER_DISPATCH_PAIRS_X`), half of them
/// rounded up, with the program told `x` (`VICTORY_WAVE_PAIRS`; with
/// `VICTORY_AB` naming it, by turns: else the program is told 0 and runs one
/// console group per host group, as for an indirect dispatch); `x` for any
/// other program.
fn paired_groups(list: &HostList, p: &HostPipeline, x: u32) -> u32 {
    let Some((param, word)) = compute_word(p, victory_shader::emit::USER_DISPATCH_PAIRS_X) else {
        return x;
    };
    #[cfg(feature = "diagnostics")]
    let on = crate::ab::pick("VICTORY_WAVE_PAIRS").unwrap_or(true);
    #[cfg(not(feature = "diagnostics"))]
    let on = true;
    let told = if on { x } else { 0 };
    // SAFETY: an open list; the root signature has the word.
    unsafe { list.list.SetComputeRoot32BitConstant(param, told, word) };
    PAIRED[usize::from(on)].fetch_add(1, Ordering::Relaxed);
    if on { x.div_ceil(2) } else { x }
}

/// Direct dispatches of programs of paired groups, since the start: [one by
/// one, paired].
pub(crate) static PAIRED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// For the frame-rate line: [`PAIRED`], when there were any, and of the programs of two console
/// waves a host wave translated in this run, their heap handles and what was refused.
pub(crate) fn pairs_line() {
    let [one, two] = [0, 1].map(|i| PAIRED[i].load(Ordering::Relaxed));
    if one + two > 0 {
        tracing::info!(
            "direct dispatches of programs of paired groups since the start (VICTORY_WAVE_PAIRS): {two} paired, {one} one console group per host group"
        );
    }
    let [handles, varying] = [0, 1].map(|i| victory_shader::emit::HALVES_HANDLES[i].load(Ordering::Relaxed));
    let refused: u32 = victory_shader::emit::PAIRS_REFUSED.iter().map(|n| n.load(Ordering::Relaxed)).sum();
    if handles > 0 || refused > 0 {
        tracing::info!(
            "programs of two console waves a host wave, translated since the start: {handles} heap handles, {varying} of them different by lane, {refused} programs refused"
        );
    }
}

fn compute_word(p: &HostPipeline, kind: u32) -> Option<(u32, u32)> {
    let stage = p.stages.first().filter(|_| p.compute)?;
    let (param, _) = stage.user_data?;
    let word = stage.translated().host.user_data.iter().find(|u| u.root == RootType::Other(kind))?;
    Some((param, word.index))
}

#[cfg(test)]
mod thread_tests {
    use super::*;

    #[test]
    fn threads_are_counted_in_the_programs_groups() {
        assert_eq!(dispatch_groups([8847, 1, 1], [64, 1, 1]), [139, 1, 1]);
        assert_eq!(dispatch_groups([74, 1, 1], [64, 1, 1]), [2, 1, 1]);
        assert_eq!(dispatch_groups([32, 1, 1], [32, 1, 1]), [1, 1, 1]);
        assert_eq!(dispatch_groups([0, 12, 9], [64, 4, 4]), [0, 3, 3]);
    }
}

/// The host command signature for one argument of `kind` with records
/// `stride` bytes apart (no root arguments, so no root signature), made
/// once.
fn host_signature(kind: u32, stride: u32) -> Option<ID3D12CommandSignature> {
    static MADE: std::sync::Mutex<Vec<((u32, u32), ID3D12CommandSignature)>> =
        std::sync::Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, s)) = made.iter().find(|(k, _)| *k == (kind, stride)) {
        return Some(s.clone());
    }
    let argument = D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE(kind as i32),
        ..Default::default()
    };
    let desc = D3D12_COMMAND_SIGNATURE_DESC {
        ByteStride: stride,
        NumArgumentDescs: 1,
        pArgumentDescs: &argument,
        NodeMask: 0,
    };
    let mut signature: Option<ID3D12CommandSignature> = None;
    // SAFETY: a description of one argument; no root arguments.
    let result = unsafe {
        crate::host::host()?.device.CreateCommandSignature(
            &desc,
            None::<&ID3D12RootSignature>,
            &mut signature,
        )
    };
    if let Err(e) = result {
        once!(error = %e, kind, stride, "host command signature refused");
        return None;
    }
    let signature = signature?;
    made.push(((kind, stride), signature.clone()));
    Some(signature)
}

/// Gets what a shader reads or writes through a view ready: buffer data
/// copied, textures moved to the state they need.
pub(crate) fn view_kind(view: &View) -> Option<ResourceType> {
    match view {
        View::Shader(..) | View::Placed(false, ..) => Some(ResourceType::Srv),
        View::Unordered(..) | View::Placed(true, ..) => Some(ResourceType::Uav),
        _ => None,
    }
}

/// The host state a depth view needs of its texture: the read state if the
/// view writes no plane the format has (the title's read-only flags), else
/// the write state.
/// shortcut: whole textures have one state, so a view that writes one of
/// two planes counts as writing.
fn depth_state(texture: &ID3D12Resource, desc: Option<&D3D12_DEPTH_STENCIL_VIEW_DESC>) -> u32 {
    // D16_UNORM and D32_FLOAT: depth formats without a stencil plane.
    const ONE_PLANE: [i32; 2] = [55, 40];
    let Some(desc) = desc else {
        return DEPTH_WRITE;
    };
    let format = if desc.Format.0 == 0 {
        // SAFETY: a live texture; a view without a format has its own.
        unsafe { texture.GetDesc() }.Format.0
    } else {
        desc.Format.0
    };
    let mut needed = D3D12_DSV_FLAG_READ_ONLY_DEPTH.0;
    if !ONE_PLANE.contains(&format) {
        needed |= D3D12_DSV_FLAG_READ_ONLY_STENCIL.0;
    }
    if desc.Flags.0 & needed == needed {
        DEPTH_READ
    } else {
        DEPTH_WRITE
    }
}

/// A few things, up to `N` of them without memory of the heap: what a draw's
/// tables are gone through with, some six lists a stage.
pub(crate) struct Few<T, const N: usize> {
    few: [T; N],
    len: usize,
    /// All of them, if they are more.
    many: Vec<T>,
}

impl<T: Copy + Default, const N: usize> Default for Few<T, N> {
    fn default() -> Self {
        Few { few: [T::default(); N], len: 0, many: Vec::new() }
    }
}

impl<T: Copy, const N: usize> Few<T, N> {
    fn push(&mut self, what: T) {
        if self.many.is_empty() && self.len < N {
            self.few[self.len] = what;
            self.len += 1;
        } else {
            if self.many.is_empty() {
                self.many.extend_from_slice(&self.few);
            }
            self.many.push(what);
        }
    }
}

impl<T, const N: usize> std::ops::Deref for Few<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        if self.many.is_empty() { &self.few[..self.len] } else { &self.many }
    }
}

impl<T, const N: usize> std::ops::DerefMut for Few<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        if self.many.is_empty() { &mut self.few[..self.len] } else { &mut self.many }
    }
}

/// A table made afresh in dynamic slots, in a list ([`State::tables`]).
struct FreshTable {
    first: u32,
    /// Those of its slots that are made, a bit each (`named_slots`).
    filled: u64,
    /// The list's epoch ([`HostList::epoch`]) at which all its entries that
    /// these readers (a stage's list of what it reads, whether it stores, the
    /// tested depth target) read were brought up to date, and whether that read the
    /// tested depth target.
    epoch: u64,
    ready: Vec<((usize, usize, bool, usize), bool)>,
}

/// Whether only those slots of a table made for a draw are made that the
/// shader's code reads or its interface names (`VICTORY_NAMED_SLOTS=1`): of
/// 52,000 a frame 20,000 were neither (`ab79-k`, 2026-12-23). A table read at
/// a computed place, and one whose shader is not followed yet or cannot be,
/// is made whole ([`crate::pipeline::Shader::table_reads`]).
fn named_slots() -> bool {
    crate::asked!("VICTORY_NAMED_SLOTS")
}

/// Whether a table a list reads again, with nothing changed in the list
/// since, is left as it is (`VICTORY_READY_ONCE=0`: every entry is gone
/// through again at every draw).
fn ready_once() -> bool {
    crate::toggled!("VICTORY_READY_ONCE")
}

/// A hash of records' words: 64 bits, two multiplications a record. (The
/// standard library's took 3 % of the recording threads' time.)
#[derive(Default)]
struct RecordHash(u64);

impl RecordHash {
    fn add(&mut self, [a, b, c]: [u32; 3]) {
        let fold = |x: u64, y: u64| {
            let p = u128::from(x) * u128::from(y);
            p as u64 ^ (p >> 64) as u64
        };
        let words = u64::from(a) << 32 | u64::from(b);
        let first = fold(self.0 ^ words ^ 0x2d35_8dcc_aa6c_78a5, 0x8bb8_4b93_962e_acc9 ^ u64::from(c));
        self.0 = fold(first ^ 0x4b33_a62e_d433_d4a3, 0x4d5a_2da5_1de1_aa47 ^ self.0.rotate_left(23)) ^ first;
    }
}

/// What a shader view that was brought up to date rests on (its texture, the
/// host copy of that, whether on more than that copy's state in the list;
/// `Ready`'s fields).
fn readable(list: &HostList, kind: ResourceType, view: &View) -> (usize, usize, bool) {
    const UNORDERED_ACCESS: u32 = 0x8;
    let mut rests = (0, 0, true);
    let placed = crate::descriptor::host::placed_texture(view);
    let view = placed.as_ref().unwrap_or(view);
    // Buffer views read title memory: their range is copied at submission;
    // what shaders write through unordered access goes back to it after.
    if let Some((shadow, address, len)) = crate::descriptor::host::buffer_copy(view) {
        shadow.refresh(list, address, len);
        rests.2 = false;
        if kind == ResourceType::Uav {
            // A shader that cannot store to buffers leaves the range as
            // the title has it: nothing to find afterwards.
            if STORES.get() || !write_skip() {
                #[cfg(feature = "diagnostics")]
                crate::host::wide_write(address, len, 0);
                shadow.gpu_writes(list, address, len);
            } else {
                #[cfg(feature = "diagnostics")]
                {
                    crate::copystat::add(crate::copystat::C::GpuWritesLeftOut, 1);
                    crate::copystat::add(crate::copystat::C::GpuWritesLeftOutBytes, len);
                }
            }
        }
    }
    match (view, kind) {
        (View::Shader(resource, _), ResourceType::Srv) => {
            // A view the title placed, in another format, in the memory of
            // a texture the host writes: that texture's texels, copied on
            // the host (title memory does not have them).
            let source = crate::resource::alias_of(*resource as This);
            let aliased = source.is_some_and(|source| crate::texture::alias(list, *resource as This, source));
            if !aliased
                && let Some(t) = crate::resource::host_copy(*resource as This)
                && t.flags() & 0x7 == 0
            {
                // (A texture the title writes: no target, depth or unordered
                // access, `crate::texture::title_written`.)
                // Of a texture the title placed, the levels the view shows.
                let first = match (&placed, view) {
                    (Some(_), View::Shader(_, Some(desc))) => crate::resource::first_mip(desc),
                    _ => 0,
                };
                crate::texture::upload_from(list, *resource as This, first);
            }
            // A depth texture shaders also write: what they wrote, first.
            list.twin_use(*resource as This, false, false);
            // The depth target the draw only tests is read in both ways at
            // once: both read states, which its preparation asks for too.
            let (tested, _) = TESTED_DEPTH.get();
            let state = if tested != 0 && tested == *resource {
                TESTED_DEPTH.set((tested, true));
                DEPTH_READ | SHADER_RESOURCE
            } else {
                SHADER_RESOURCE
            };
            crate::list::ensure_state(list, *resource as This, state);
            if ready_keys()
                && rests.2
                && let Some(copy) = crate::resource::host_copy(*resource as This)
            {
                let more = source.is_some() || crate::resource::twin(*resource as This).is_some();
                rests = (*resource, std::sync::Arc::as_ptr(&copy) as usize, more);
            }
            #[cfg(feature = "diagnostics")]
            if tracing::enabled!(tracing::Level::DEBUG)
                && let Some(t) = crate::resource::host_resource(*resource as This)
            {
                // SAFETY: a live resource.
                let d = unsafe { t.GetDesc() };
                if d.Flags.0 & 7 == 0 {
                    tracing::debug!(
                        resource = format_args!("{resource:#x}"),
                        ?d,
                        "a shader reads a texture the title fills"
                    );
                }
            }
        }
        (View::Unordered(resource, _, _), ResourceType::Uav) => {
            #[cfg(feature = "diagnostics")]
            crate::capture::note_target(*resource as This);
            // Some compute-written textures are also read by the title CPU.
            list.texture_written(*resource as This);
            // Unordered access to a depth texture is its colour twin's.
            if !list.twin_use(*resource as This, true, true) {
                crate::list::ensure_state(list, *resource as This, UNORDERED_ACCESS);
            }
        }
        _ => {}
    }
    rests
}

/// Which fresh tables another list, or a frame before, made just so
/// (`VICTORY_TABLES_SEEN=1`): what keeping them longer than a list would save.
#[cfg(feature = "diagnostics")]
mod tables_seen {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::{Mutex, OnceLock};

    type By = HashMap<(u64, u32, u64), u64, std::hash::BuildHasherDefault<crate::host::AddressHash>>;
    /// With the table's place, and by what it holds alone.
    static SEEN: [Mutex<Option<By>>; 2] = [const { Mutex::new(None) }; 2];
    /// In this frame, the last, up to 4 back, up to 64, not at all.
    static COUNTS: [[AtomicU64; 5]; 2] = [const { [const { AtomicU64::new(0) }; 5] }; 2];
    static SLOTS: AtomicU64 = AtomicU64::new(0);

    fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| crate::switch::on("VICTORY_TABLES_SEEN"))
    }

    pub(super) fn note((table, n, hash): (u64, u32, u64)) {
        if !on() {
            return;
        }
        SLOTS.fetch_add(u64::from(n), Relaxed);
        let now = crate::frame::current();
        for (i, table) in [table, 0].into_iter().enumerate() {
            let mut seen = SEEN[i].lock().unwrap_or_else(|e| e.into_inner());
            let seen = seen.get_or_insert_default();
            if seen.len() > 1 << 20 {
                seen.retain(|_, at| now - *at < 64);
            }
            let bucket = match seen.insert((table, n, hash), now).map(|at| now.saturating_sub(at)) {
                Some(0) => 0,
                Some(1) => 1,
                Some(2..=4) => 2,
                Some(5..=64) => 3,
                _ => 4,
            };
            COUNTS[i][bucket].fetch_add(1, Relaxed);
        }
    }

    pub(super) fn tell(frames: f64) {
        if !on() {
            return;
        }
        for (i, by) in ["at the same place", "anywhere"].into_iter().enumerate() {
            let [here, last, four, long, new] = COUNTS[i].each_ref().map(|n| n.swap(0, Relaxed) as f64 / frames);
            tracing::info!(
                "fresh tables per frame, one just so {by}: {here:.0} in the same frame, {last:.0} in the last, {four:.0} up to 4 \
                 back, {long:.0} up to 64, {new:.0} not"
            );
        }
        tracing::info!("slots of fresh tables per frame: {:.0}", SLOTS.swap(0, Relaxed) as f64 / frames);
    }
}

/// Whether tables' constant buffers are found by the last one's copy, before
/// the views a list has made are looked through for them
/// (`VICTORY_TABLE_QUICK=1`, with `VICTORY_TABLE_BATCH=1` and
/// `VICTORY_PORT_CBV_COPIES=1`).
fn table_quick() -> bool {
    crate::asked!("VICTORY_TABLE_QUICK")
}

/// Whether a view stays up to date in a list while only other textures change
/// their states there (`VICTORY_READY_KEYS=1`): else any change has every
/// view a draw reads gone through again. The title's passes go from target to
/// target, each a few changes of state, over tables of the same thirty views.
fn ready_keys() -> bool {
    crate::asked!("VICTORY_READY_KEYS")
}

/// Views draws read through tables: up to date as nothing changed in the list
/// since, as nothing changed that they rest on, and gone through again.
static READ_AGAIN: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// For the frame-rate line.
pub(crate) fn tables_line(frames: f64) {
    #[cfg(feature = "diagnostics")]
    tables_seen::tell(frames);
    let [same, keyed, again] = READ_AGAIN.each_ref().map(|n| n.swap(0, Ordering::Relaxed) as f64 / frames);
    tracing::info!(
        "views draws read through tables, per frame: {same:.0} up to date with nothing changed in the list, {keyed:.0} with \
         nothing of theirs changed (VICTORY_READY_KEYS), {again:.0} gone through; {:.0} refreshes of small ranges joined to one \
         beside them (VICTORY_JOIN_REFRESH)",
        crate::host::joined_refreshes() as f64 / frames
    );
}

/// Whether the view `ready` is of need not be gone through for the draw being
/// prepared.
fn still_ready(list: &HostList, ready: &crate::descriptor::host::Ready) -> bool {
    let (tested, _) = TESTED_DEPTH.get();
    if ready.epoch == 0 {
        return false;
    }
    let same = ready.epoch == list.epoch() && ready.tested == tested;
    let holds = same
        || ready_keys()
            && !ready.strict
            && (ready.tested == tested || !ready.depth && (ready.resource == 0 || ready.resource != tested))
            && ready.targets == crate::resource::targets_come()
            && list.unchanged_for(ready.changes, ready.copy);
    if holds {
        if ready.depth {
            TESTED_DEPTH.set((tested, true));
        }
        if cfg!(feature = "diagnostics") {
            READ_AGAIN[usize::from(!same)].fetch_add(1, Ordering::Relaxed);
        }
    }
    holds
}

/// [`readable`], and what it rests on, for [`still_ready`].
fn brought(list: &HostList, kind: ResourceType, view: &View) -> crate::descriptor::host::Ready {
    if cfg!(feature = "diagnostics") {
        READ_AGAIN[2].fetch_add(1, Ordering::Relaxed);
    }
    let targets = crate::resource::targets_come();
    let before = TESTED_DEPTH.get();
    TESTED_DEPTH.set((before.0, false));
    let (resource, copy, strict) = readable(list, kind, view);
    let depth = TESTED_DEPTH.get().1;
    TESTED_DEPTH.set((before.0, before.1 || depth));
    // (The epoch as it is now: what this changed itself it need not do again.)
    crate::descriptor::host::Ready {
        epoch: list.epoch(),
        tested: before.0,
        depth,
        changes: list.changes(),
        resource,
        copy,
        strict,
        targets,
    }
}

/// The pixel shaders whose draws get their slots listed
/// ([`State::slots_text`]): `VICTORY_LIST_SLOTS`, hash prefixes separated
/// by commas. None by default.
#[cfg(feature = "diagnostics")]
fn list_slots() -> &'static [String] {
    static LIST: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        std::env::var("VICTORY_LIST_SLOTS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    })
}

/// A fingerprint of the 4 KiB of title memory at `at` (FNV-1a, 64 bits; of
/// 4 KiB of zeros it is always the same value, which `slots.py` knows), or
/// "unreadable".
#[cfg(feature = "diagnostics")]
fn print_4k(at: u64) -> String {
    let mut bytes = [0u8; 4096];
    if at == 0 || !crate::host::read_into(at as *const u8, &mut bytes) {
        return "unreadable".into();
    }
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for b in bytes {
        hash = (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The `bytes` of title memory at `at`: how many are mapped, and the
/// fingerprints of the first and the last 4 KiB (a texture's smallest
/// levels lie first, its largest last).
#[cfg(feature = "diagnostics")]
fn memory_state(at: u64, bytes: u64) -> String {
    let mapped = crate::texture::mapped_bytes(at as *const u8, bytes as usize);
    let last = at + bytes.saturating_sub(4096);
    format!("memory={at:#x} mapped={mapped}/{bytes} first4k={} last4k={}", print_4k(at), print_4k(last))
}

/// Title texture `this` for the frame listing: its size, whether it has a
/// host copy (not made here), its staging buffer's state, whether the host
/// copied into it, and its memory ([`memory_state`]).
#[cfg(feature = "diagnostics")]
fn texture_state(this: This) -> String {
    let Some((at, desc)) = crate::resource::texture_memory(this) else {
        return "not a texture".into();
    };
    // SAFETY: 56 bytes in the description's layout.
    let words = unsafe { std::ptr::from_ref(&desc).cast::<[u32; 14]>().read_unaligned() };
    let bytes = crate::resource::placed_bytes(&words).unwrap_or(0);
    let staged = match crate::texture::staged_state(this) {
        Some((uploaded, dirty)) => format!("staged=yes uploaded={uploaded} dirty={dirty}"),
        None => "staged=no".into(),
    };
    format!(
        "{}x{} f{} levels={} host_copy={} {staged} host_written={} title_fills={} {}",
        u64::from(words[4]) | u64::from(words[5]) << 32,
        words[6],
        words[8],
        words[7] >> 16,
        crate::resource::host_made(this).is_some(),
        crate::texture::host_wrote(this as usize),
        crate::resource::title_fills(this),
        memory_state(at as u64, bytes)
    )
}

/// A view of the title's heap for the frame listing: a texture with its
/// state ([`texture_state`]; a placed one that has no resource yet with
/// its memory alone), anything else in a few words.
#[cfg(feature = "diagnostics")]
fn view_state(view: Option<&View>) -> String {
    match view {
        None => "no view".into(),
        Some(View::Placed(false, r, d)) if r[0] != 1 => {
            let address = u64::from(d[10]) | u64::from(d[11]) << 32;
            let state = match crate::resource::texture_at_made(address, r) {
                Some(this) => texture_state(this),
                None => format!(
                    "{}x{} f{} levels={} resource=none {}",
                    u64::from(r[4]) | u64::from(r[5]) << 32,
                    r[6],
                    r[8],
                    r[7] >> 16,
                    memory_state(address, crate::resource::placed_bytes(r).unwrap_or(0))
                ),
            };
            // (Last, so that readers of the older lines still find
            // theirs: the level the view starts at, and how many it shows.)
            format!("placed texture view_format={} {state} view_levels={}+{}", d[0], d[4], d[5] as i32)
        }
        Some(View::Shader(r, d)) if crate::resource::texture_memory(*r as This).is_some() => {
            format!(
                "texture object {r:#x} view_format={} {} view_levels={}",
                d.as_ref().map_or(0, |d| d[0]),
                texture_state(*r as This),
                d.as_ref().map_or("all".to_owned(), |d| format!("{}+{}", d[4], d[5] as i32))
            )
        }
        Some(v) => format!("{v:?}").chars().take(80).collect(),
    }
}

/// A view in a few words (diagnostics builds).
#[cfg(feature = "diagnostics")]
fn describe(view: Option<&View>) -> String {
    let texture = |r: This| {
        crate::resource::host_made(r).map(|t| {
            // SAFETY: a live resource.
            let d = unsafe { t.GetDesc() };
            format!("{}x{} f{} flags {:#x} of {r:?}", d.Width, d.Height, d.Format.0, d.Flags.0)
        })
    };
    match view {
        None => "no view".into(),
        Some(v @ View::Shader(r, _)) => texture(*r as This)
            .unwrap_or_else(|| format!("buffer {:?}", crate::descriptor::host::buffer_range(v))),
        Some(v @ View::Unordered(r, ..)) => match texture(*r as This) {
            Some(t) => format!("uav texture {t}"),
            None => format!(
                "uav resource {r:#x} buffer {:?}",
                crate::descriptor::host::buffer_range(v)
            ),
        },
        Some(View::Placed(u, r, d)) => format!(
            "placed uav={u} dim {} {}x{} f{} layout {:#x} at {:#x}",
            r[0],
            u64::from(r[4]) | u64::from(r[5]) << 32,
            r[6],
            r[8],
            r[11],
            u64::from(d[10]) | u64::from(d[11]) << 32
        ),
        // The first four values, as a colour rectangle's constants are.
        Some(View::Constant(address, size))
            if *size >= 16 && crate::texture::committed(*address as *const u8, 16) =>
        {
            // SAFETY: 16 committed bytes of title memory.
            let v = unsafe { (*address as *const [f32; 4]).read_unaligned() };
            format!("Constant({address:#x}, {size}) {v:?}")
        }
        Some(v) => format!("{v:?}").chars().take(60).collect(),
    }
}

/// The console's own primitive topologies.
const TRIANGLE_FAN: u32 = 6;
const RECTANGLES: u32 = 17;
const LINE_LOOP: u32 = 18;
const QUADS: u32 = 19;
const QUAD_STRIP: u32 = 20;

/// Fixed-function state, straight onto the host list.
pub(crate) fn viewports(list: &HostList, viewports: &[D3D12_VIEWPORT]) {
    // SAFETY: an open list.
    unsafe { list.list.RSSetViewports(viewports) };
}

pub(crate) fn scissors(list: &HostList, rects: &[RECT]) {
    // SAFETY: an open list.
    unsafe { list.list.RSSetScissorRects(rects) };
}

pub(crate) fn blend_factor(list: &HostList, factor: Option<&[f32; 4]>) {
    // SAFETY: an open list.
    unsafe { list.list.OMSetBlendFactor(factor) };
}

pub(crate) fn stencil_ref(list: &HostList, reference: u32) {
    #[cfg(feature = "diagnostics")]
    crate::capture::op(std::ptr::from_ref(list) as usize, || format!("STENCIL REF {reference:#x}"));
    // SAFETY: an open list.
    unsafe { list.list.OMSetStencilRef(reference) };
}

pub(crate) fn depth_bounds(list: &HostList, min: f32, max: f32) {
    #[cfg(feature = "diagnostics")]
    crate::capture::op(std::ptr::from_ref(list) as usize, || {
        format!("DEPTH BOUNDS {min}..{max}")
    });
    if crate::host::host().is_some_and(|h| h.depth_bounds())
        && let Ok(l1) = list.list.cast::<ID3D12GraphicsCommandList1>()
    {
        // SAFETY: an open list on a device that supports depth bounds.
        unsafe { l1.OMSetDepthBounds(min, max) };
    }
}

/// The longest wait, in milliseconds, between two looks at a texture slot
/// whose memory is not there yet (`VICTORY_TEXTURE_LOOK_MS`; unset: about
/// four seconds counted in passes, as before). The looks back off 1, 2, 4,
/// ... frames up to it. Measured (run light-22, `crate::texlate`): from
/// the last look that found a slot's memory away to its upload, half under
/// 0.5 s but nine in ten under 32 s: the memory had come long before.
fn look_ms() -> Option<u64> {
    static MS: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *MS.get_or_init(|| {
        let ms = std::env::var("VICTORY_TEXTURE_LOOK_MS").ok()?.trim().parse::<u64>().ok().filter(|&ms| ms > 0)?;
        tracing::info!(ms, "texture slots waiting for their memory are looked at at least this often (VICTORY_TEXTURE_LOOK_MS)");
        Some(ms)
    })
}

/// The milliseconds of a frame lately (a mean over the last frames), from
/// the pass's frame number and clock.
fn frame_ms(frame: u64, now: u64) -> u64 {
    use std::sync::Mutex;
    static LAST: Mutex<(u64, u64, f64)> = Mutex::new((0, 0, 50.0));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let (was_frame, was_ms, mean) = *last;
    if frame > was_frame {
        if was_frame != 0 {
            let each = now.saturating_sub(was_ms) as f64 / (frame - was_frame) as f64;
            last.2 = mean * 0.9 + each.clamp(1.0, 2000.0) * 0.1;
        }
        last.0 = frame;
        last.1 = now;
    }
    (last.2 as u64).max(1)
}

/// Per-frame texture staging byte budget scaled from the adapter's local VRAM
/// budget (`None` keeps the 192 MiB 12 GiB baseline).
fn staging_budget_per_frame(vram_budget: Option<u64>) -> u64 {
    const GIB: u64 = 1 << 30;
    const MIB: u64 = 1 << 20;
    match vram_budget {
        Some(budget) if budget <= 6 * GIB => 96 * MIB,
        Some(budget) if budget >= 20 * GIB => 384 * MIB,
        Some(budget) if budget > 12 * GIB => 256 * MIB,
        _ => 192 * MIB,
    }
}

#[cfg(test)]
mod tests {
    use super::staging_budget_per_frame;

    #[test]
    fn staging_budget_scales_with_vram_budget() {
        const GIB: u64 = 1 << 30;
        const MIB: u64 = 1 << 20;
        assert_eq!(staging_budget_per_frame(None), 192 * MIB);
        assert_eq!(staging_budget_per_frame(Some(4 * GIB)), 96 * MIB);
        assert_eq!(staging_budget_per_frame(Some(6 * GIB)), 96 * MIB);
        assert_eq!(staging_budget_per_frame(Some(8 * GIB)), 192 * MIB);
        assert_eq!(staging_budget_per_frame(Some(12 * GIB)), 192 * MIB);
        assert_eq!(staging_budget_per_frame(Some(13 * GIB)), 256 * MIB);
        assert_eq!(staging_budget_per_frame(Some(14 * GIB)), 256 * MIB);
        assert_eq!(staging_budget_per_frame(Some(16 * GIB)), 256 * MIB);
        assert_eq!(staging_budget_per_frame(Some(20 * GIB)), 384 * MIB);
        assert_eq!(staging_budget_per_frame(Some(24 * GIB)), 384 * MIB);
        assert_eq!(staging_budget_per_frame(Some(32 * GIB)), 384 * MIB);
    }
}

#[cfg(test)]
mod record_hash_tests {
    use super::{Few, RecordHash};

    #[test]
    fn a_few_things_are_kept_in_order_however_many() {
        for n in 0..10u32 {
            let mut few: Few<u32, 4> = Few::default();
            (0..n).for_each(|i| few.push(n - i));
            assert_eq!(few.to_vec(), (0..n).map(|i| n - i).collect::<Vec<_>>());
            few.sort_unstable();
            assert_eq!(few.to_vec(), (1..=n).collect::<Vec<_>>());
        }
    }

    #[test]
    fn records_that_differ_hash_apart() {
        let of = |records: &[[u32; 3]]| {
            let mut h = RecordHash::default();
            records.iter().for_each(|r| h.add(*r));
            h.0
        };
        let mut seen = std::collections::HashSet::new();
        // One record, one word or two of it different; runs of zeros; order.
        for a in 0..64u32 {
            for b in 0..64u32 {
                for c in [0, 1, 0x8000_0000, u32::MAX] {
                    assert!(seen.insert(of(&[[a, b, c]])));
                    assert!(seen.insert(of(&[[1, 2, 3], [a, b, c]])));
                    assert!(seen.insert(of(&[[a, b, c], [1, 2, 3], [0, 0, 0]])));
                }
            }
        }
        assert!(seen.insert(of(&[])));
        // (One record of zeros is among the above.)
        let zeros: Vec<u64> = (2..100).map(|n| of(&vec![[0; 3]; n])).collect();
        assert!(zeros.iter().all(|h| seen.insert(*h)));
    }
}
