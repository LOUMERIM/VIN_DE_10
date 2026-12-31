//! Indirect mesh dispatches of pipelines drawn without mesh shaders (issue
//! #3). Each record's group count is on the GPU, so a pass of ours turns
//! the (clamped) records into two command lists for `ExecuteIndirect`:
//!
//! * for the mesh program run as compute: per record, the addresses of its
//!   `u0`-`u2` (root UAVs) in one buffer, then its dispatch;
//! * for the draw: per record, the address of its vertex records (`t0`),
//!   then an indexed draw of its triangles (or, for programs with
//!   per-primitive outputs, an unindexed draw of three vertices per
//!   primitive).
//!
//! Records follow each other in the buffer, so `t1` (indices) and `t2`
//! (per-primitive records) stay bound at the start of their regions: a
//! record's draw starts at its first index (`StartIndexLocation`) or its
//! first primitive's first vertex (`StartVertexLocation`, which
//! `SV_VertexID` includes).
//!
//! The pass is HLSL compiled by the system's compiler, like the argument
//! clamp ([`crate::indirect`]).
//!
//! shortcut: the buffer holds [`BYTES`] of output; the record that goes past
//! it runs the groups that fit, those after it none. The pass runs in one
//! thread, so very long record lists cost.
//!
//! Ported from avatarmanz/VIctory-7900XTX pull request 20 (`105c3e61`; Eduardo Bertozzi,
//! "GPU: draw mesh pipelines without mesh shaders through the compute fallback (#3)", and
//! Abdellah Khanani).

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

/// The output one indirect mesh dispatch may write (vertex, index and
/// per-primitive records of all its records' groups, with their regions'
/// alignment): a power of two, so the list's buffer is no bigger.
pub(crate) const BYTES: u64 = 32 << 20;
/// Bytes per compute command: three root UAV addresses, a dispatch, and
/// padding to keep addresses 8-byte aligned.
pub(crate) const COMPUTE_STRIDE: u32 = 40;
/// Bytes per draw command: a root SRV address and an indexed draw (padded)
/// or an unindexed one.
pub(crate) const fn draw_stride(expanded: bool) -> u32 {
    if expanded { 24 } else { 32 }
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=16, b0), UAV(u0), UAV(u1), UAV(u2), UAV(u3)"
cbuffer Plan : register(b0) {
    uint records; uint stride; uint counted; uint capacity;
    uint vertex_bytes; uint primitives; uint prim_bytes; uint expanded;
    uint2 vertices; uint2 indices; uint2 prims; uint draws; uint noting;
};
// The title's records (clamped: x groups, then 1, 1) and their count.
RWByteAddressBuffer args : register(u0);
RWByteAddressBuffer count : register(u1);
RWByteAddressBuffer commands : register(u2);
// The list's budget words when `noting` (`HostList::budget`): the largest
// group count asked for at 4, the groups asked at 8, the records that were
// cut (past the output's room) at 12, as the argument clamp notes them
// for mesh dispatches on the host; at 20 the program of a held call that
// was cut (`noting` from 2 on names it, its low 20 bits; the bits above
// say how often the least slice was doubled for this call's, and come back
// with the doublings its groups wanted).
RWByteAddressBuffer notes : register(u3);
uint2 at(uint2 base, uint offset) {
    uint lo = base.x + offset;
    return uint2(lo, base.y + (lo < base.x ? 1u : 0u));
}
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void main() {
    uint n = counted != 0 ? min(count.Load(0), records) : records;
    // Groups of the records so far: where the next record's output starts.
    uint used = 0;
    uint largest = 0;
    uint asked = 0;
    uint refused = 0;
    uint doublings = 0;
    for (uint i = 0; i < records; i++) {
        uint g = i < n ? args.Load(i * stride) : 0u;
        largest = max(largest, g);
        asked += g;
        if (g > capacity - used) {
            refused++;
            while (doublings < 8 && (capacity << doublings) < g) {
                doublings++;
            }
            // The groups that fit: most of the object, not none of it.
            g = capacity - used;
        }
        uint c = i * 40;
        commands.Store2(c, at(vertices, used * vertex_bytes));
        commands.Store2(c + 8, at(indices, used * primitives * 12));
        commands.Store2(c + 16, at(prims, used * prim_bytes));
        commands.Store3(c + 24, uint3(g, 1, 1));
        uint first = used * primitives * 3;
        uint d = draws + i * (expanded != 0 ? 24 : 32);
        commands.Store2(d, at(vertices, used * vertex_bytes));
        // Count, one instance, first index or vertex, then a base vertex
        // and first instance of 0 (indexed) or a first instance of 0.
        commands.Store4(d + 8, uint4(primitives * 3 * g, 1, first, 0));
        if (expanded == 0) {
            commands.Store(d + 24, 0);
        }
        used += g;
    }
    if (noting != 0) {
        uint was;
        notes.InterlockedMax(4, largest, was);
        notes.InterlockedAdd(8, asked, was);
        if (refused > 0) {
            notes.InterlockedAdd(12, refused, was);
            // A held call's program (`too_big`): from 2 on.
            if (noting > 1) {
                notes.InterlockedMax(20, noting + (doublings << 20), was);
            }
        }
    }
}
"#;

pub(crate) struct Convert {
    pub(crate) root: ID3D12RootSignature,
    pub(crate) pso: ID3D12PipelineState,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Convert {}
// SAFETY: as above.
unsafe impl Sync for Convert {}

/// The conversion pass on the host device, made once.
pub(crate) fn convert() -> Option<&'static Convert> {
    static CONVERT: std::sync::OnceLock<Option<Convert>> = std::sync::OnceLock::new();
    CONVERT
        .get_or_init(|| {
            let device = &crate::host::host()?.device;
            match make(device) {
                Ok(c) => Some(c),
                Err(e) => {
                    tracing::warn!(error = %e, "no mesh fallback argument pass: indirect mesh dispatches dropped");
                    None
                }
            }
        })
        .as_ref()
}

fn make(device: &ID3D12Device) -> windows::core::Result<Convert> {
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; out pointers ours.
    let compiled = unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            s!("mesh_indirect"),
            None,
            None,
            s!("main"),
            s!("cs_5_1"),
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = compiled {
        if let Some(errors) = errors {
            // SAFETY: the blob's own bytes.
            let text = unsafe {
                std::slice::from_raw_parts(
                    errors.GetBufferPointer().cast::<u8>(),
                    errors.GetBufferSize(),
                )
            };
            tracing::warn!(
                "mesh fallback argument pass: {}",
                String::from_utf8_lossy(text)
            );
        }
        return Err(e);
    }
    let code = code.ok_or_else(windows::core::Error::empty)?;
    // SAFETY: the blob's own bytes; the root signature is inside the shader.
    unsafe {
        let bytes =
            std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
        let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes)?;
        let pso = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: bytes.as_ptr().cast(),
                BytecodeLength: bytes.len(),
            },
            ..Default::default()
        })?;
        Ok(Convert { root, pso })
    }
}

/// The command signatures a fallback pipeline's indirect mesh dispatches
/// execute, under its root signature `root` (`outputs`: the root
/// parameters of `u0`-`u2`; `vertices`: of `t0`).
pub(crate) struct Signatures {
    pub(crate) compute: ID3D12CommandSignature,
    pub(crate) draw: ID3D12CommandSignature,
}

pub(crate) fn signatures(
    device: &ID3D12Device,
    (compute_root, draw_root): (&ID3D12RootSignature, &ID3D12RootSignature),
    outputs: [u32; 3],
    vertices: u32,
    expanded: bool,
) -> windows::core::Result<Signatures> {
    let uav = |index| D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
            UnorderedAccessView: D3D12_INDIRECT_ARGUMENT_DESC_0_4 {
                RootParameterIndex: index,
            },
        },
    };
    let plain = |kind| D3D12_INDIRECT_ARGUMENT_DESC {
        Type: kind,
        ..Default::default()
    };
    let compute = [
        uav(outputs[0]),
        uav(outputs[1]),
        uav(outputs[2]),
        plain(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH),
    ];
    let draw = [
        D3D12_INDIRECT_ARGUMENT_DESC {
            Type: D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW,
            Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
                ShaderResourceView: D3D12_INDIRECT_ARGUMENT_DESC_0_3 {
                    RootParameterIndex: vertices,
                },
            },
        },
        plain(if expanded {
            D3D12_INDIRECT_ARGUMENT_TYPE_DRAW
        } else {
            D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED
        }),
    ];
    let make = |args: &[D3D12_INDIRECT_ARGUMENT_DESC], stride, root: &ID3D12RootSignature| {
        let desc = D3D12_COMMAND_SIGNATURE_DESC {
            ByteStride: stride,
            NumArgumentDescs: args.len() as u32,
            pArgumentDescs: args.as_ptr(),
            NodeMask: 0,
        };
        let mut signature: Option<ID3D12CommandSignature> = None;
        // SAFETY: the description points at live arguments.
        unsafe { device.CreateCommandSignature(&desc, root, &mut signature)? };
        signature.ok_or_else(windows::core::Error::empty)
    };
    Ok(Signatures {
        compute: make(&compute, COMPUTE_STRIDE, compute_root)?,
        draw: make(&draw, draw_stride(expanded), draw_root)?,
    })
}

/// Where an indirect mesh dispatch's output goes in its buffer, and how
/// many groups fit: vertex records at 0, indices at `indices`, per-primitive
/// records at `prims`; `bytes` in all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Regions {
    pub(crate) capacity: u32,
    pub(crate) indices: u64,
    pub(crate) prims: u64,
    pub(crate) index_bytes: u64,
    pub(crate) bytes: u64,
}

pub(crate) fn regions(layout: &victory_shader::emit::MeshLayout) -> Regions {
    regions_in(layout, BYTES)
}

/// [`regions`] in `bytes` of output (a slice of a run's buffer,
/// [`run`]).
pub(crate) fn regions_in(layout: &victory_shader::emit::MeshLayout, bytes: u64) -> Regions {
    let per_group: u64 = layout.bytes(1).iter().sum();
    // Alignment adds at most 2 * 255 bytes, the end 16.
    let room = bytes.saturating_sub(1024);
    let capacity = (room / per_group.max(1)).clamp(1, u64::from(u32::MAX)) as u32;
    let [v, i, p] = layout.bytes(capacity);
    let aligned = |n: u64| n.next_multiple_of(256);
    Regions {
        capacity,
        indices: aligned(v),
        prims: aligned(v) + aligned(i),
        index_bytes: i,
        // At least a little past `u2`'s start (see `draw`).
        bytes: aligned(v) + aligned(i) + p.max(16),
    }
}

/// The pass's root constants (see `SOURCE`'s `Plan`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan(
    (records, stride, counted): (u32, u32, bool),
    layout: &victory_shader::emit::MeshLayout,
    regions: &Regions,
    expanded: bool,
    data: u64,
    draws: u32,
) -> [u32; 16] {
    let split = |a: u64| [a as u32, (a >> 32) as u32];
    let [v, _, p] = layout.bytes(1);
    let [vl, vh] = split(data);
    let [il, ih] = split(data + regions.indices);
    let [pl, ph] = split(data + regions.prims);
    [
        records,
        stride,
        u32::from(counted),
        regions.capacity,
        v as u32,
        layout.max_primitives,
        p as u32,
        u32::from(expanded),
        vl,
        vh,
        il,
        ih,
        pl,
        ph,
        draws,
        0,
    ]
}

/// Records the pass: `records` title records `stride` bytes apart at
/// `args` (and their count at `count`, if the title gives one), both in
/// UNORDERED_ACCESS; the commands go to `commands`, in UNORDERED_ACCESS
/// too; what it asked for is noted in the list's budget words at `notes`
/// (`HostList::budget`), if given. Replaces the list's compute root
/// signature and pipeline. `program`: a held call's [`tag`] (0: none), told
/// back if its groups do not fit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn record(
    list: &ID3D12GraphicsCommandList,
    c: &Convert,
    plan: &[u32; 16],
    args: u64,
    count: Option<u64>,
    commands: u64,
    notes: Option<u64>,
    program: u32,
) {
    let mut plan = *plan;
    plan[15] = if notes.is_some() { program.max(1) } else { 0 };
    // SAFETY: an open list; our root signature and pipeline, and buffers
    // the caller's list keeps alive.
    unsafe {
        list.SetComputeRootSignature(&c.root);
        list.SetPipelineState(&c.pso);
        list.SetComputeRoot32BitConstants(0, 16, plan.as_ptr().cast(), 0);
        list.SetComputeRootUnorderedAccessView(1, args);
        list.SetComputeRootUnorderedAccessView(2, count.unwrap_or(args));
        list.SetComputeRootUnorderedAccessView(3, commands);
        list.SetComputeRootUnorderedAccessView(4, notes.unwrap_or(commands));
        list.Dispatch(1, 1, 1);
    }
}

/// `VICTORY_MESH_INDIRECT_ONE`: unset or `1`, an indirect mesh dispatch of
/// one record executes its compute and its draw with plain signatures (a
/// dispatch, a draw) and our root views set by the CPU: its output is at the
/// start of the buffer. `0`: as any other, with the signatures that set
/// the root views per record. A signature that sets root views makes the
/// AMD driver build each call's commands on the card, a pass of its own
/// and a wait: ~14 µs a call against ~2 (abdellahgh01/VIctory-RX580's
/// `mesh_emu.rs`, run batch2).
pub(crate) fn one() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VICTORY_MESH_INDIRECT_ONE").map_or(true, |v| v.trim() != "0");
        tracing::info!(on, "indirect mesh dispatches of one record without per-record root views (VICTORY_MESH_INDIRECT_ONE)");
        // What a later way to these calls' waits would need.
        if let Some(host) = crate::host::host() {
            host.enhanced_barriers();
        }
        on
    })
}

/// Mesh dispatches run as compute, held in runs (`crate::draw`'s
/// `MeshRun`): `VICTORY_MESH_RUN=1` (off by default). The slice of output
/// each call of a run gets (`VICTORY_MESH_RUN_SLICE_KB`, 4096 by default:
/// its groups past it do not run, as past [`BYTES`] alone) and the most
/// calls a run holds (`VICTORY_MESH_RUN_MB`, 256 by default, of output in
/// all, made once and shared by the lists).
pub(crate) fn run() -> Option<(u64, usize)> {
    static RUN: std::sync::OnceLock<Option<(u64, usize)>> = std::sync::OnceLock::new();
    *RUN.get_or_init(|| {
        let number = |name: &str, default: u64| {
            std::env::var(name).ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n > 0).unwrap_or(default)
        };
        let on = std::env::var("VICTORY_MESH_RUN").is_ok_and(|v| v.trim() == "1");
        let slice = (number("VICTORY_MESH_RUN_SLICE_KB", 4096) << 10).next_multiple_of(256);
        let calls = ((number("VICTORY_MESH_RUN_MB", 256) << 20) / slice).clamp(1, 4096) as usize;
        tracing::info!(on, slice, calls, "mesh dispatches run as compute held in runs (VICTORY_MESH_RUN)");
        on.then_some((slice, calls))
    })
}

/// The title's mesh pipelines held in runs, by a number of their own (from 2,
/// for the conversion pass to tell back: [`record`]'s `program`), and those
/// whose groups did not fit a run's slice once: their later calls get a
/// larger one (`VICTORY_MESH_BIG=0`: never). An indirect call's groups are
/// known only on the card, and one record a frame asked for up to ~520 groups
/// of 44.5 KiB where a slice of 4 MiB holds 94: it ran empty, an object left
/// out of the picture (2026-12-19). Its first calls run the groups that fit,
/// until the list tells what it wanted; which programs these are is kept from
/// run to run ([`kept`]).
#[derive(Default)]
struct Programs {
    tags: std::collections::HashMap<usize, u32>,
    /// By number: the pipeline, and its mesh shader's hash (0: not kept).
    pipelines: Vec<(usize, u64)>,
    /// How often a run's slice is doubled for its groups to fit: of the
    /// pipelines asked about (0: not at all).
    big: std::collections::HashMap<usize, u32>,
}

impl Programs {
    /// How often the least slice is doubled for `pipeline` (a live one), as
    /// this run or an earlier one found.
    fn doubled(&mut self, pipeline: usize) -> u32 {
        *self.big.entry(pipeline).or_insert_with(|| {
            let kept = kept();
            if kept.is_empty() {
                return 0;
            }
            let bytes = crate::pipeline::mesh_hash(pipeline as crate::object::This).and_then(|hash| kept.get(&hash).copied());
            bytes.map_or(0, |bytes| doublings_for(bytes, run().map_or(1, |r| r.0)))
        })
    }
}

/// How often a slice of `least` bytes is doubled to hold `bytes`.
fn doublings_for(bytes: u64, least: u64) -> u32 {
    bytes.div_ceil(least.max(1)).max(1).next_power_of_two().ilog2()
}

/// The slices that earlier runs found programs to need, by the hash of the
/// mesh shader: `mesh-rooms.txt` in the folder of the compiled pipelines, a
/// line a program (the hash, the KiB), the largest one counting
/// (`VICTORY_MESH_BIG_KEPT=0`: not kept). Without it every run lost such an
/// object for the frames it takes the card to tell: 22 times in the first 16
/// minutes of run stc2-k (2026-12-23), an object gone for a moment each.
fn kept() -> &'static std::collections::HashMap<u64, u64> {
    static KEPT: std::sync::OnceLock<std::collections::HashMap<u64, u64>> = std::sync::OnceLock::new();
    KEPT.get_or_init(|| {
        let text = rooms_file().and_then(|file| std::fs::read_to_string(file).ok()).unwrap_or_default();
        let kept = rooms(&text);
        if !kept.is_empty() {
            ANY_BIG.store(true, std::sync::atomic::Ordering::Relaxed);
            tracing::info!(programs = kept.len(), "mesh programs known from earlier runs to need a larger slice (VICTORY_MESH_BIG_KEPT)");
        }
        kept
    })
}

/// The lines of [`kept`]'s file.
fn rooms(text: &str) -> std::collections::HashMap<u64, u64> {
    let mut kept = std::collections::HashMap::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let hash = words.next().and_then(|w| u64::from_str_radix(w, 16).ok());
        let kib = words.next().and_then(|w| w.parse::<u64>().ok()).filter(|&n| n > 0 && n <= 1 << 20);
        if let (Some(hash), Some(kib)) = (hash, kib) {
            let bytes: &mut u64 = kept.entry(hash).or_default();
            *bytes = (*bytes).max(kib << 10);
        }
    }
    kept
}

/// Where [`kept`]'s lines are, if anything is kept.
fn rooms_file() -> Option<std::path::PathBuf> {
    if !big_on() || std::env::var("VICTORY_MESH_BIG_KEPT").is_ok_and(|v| v.trim() == "0") {
        return None;
    }
    Some(crate::pipeline::cache_folder()?.join("mesh-rooms.txt"))
}

/// Adds a program's line for the runs to come.
fn keep_room(hash: u64, bytes: u64) {
    use std::io::Write;
    let Some(file) = rooms_file() else {
        return;
    };
    let added = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(format!("{hash:016x} {}\n", bytes >> 10).as_bytes()));
    if let Err(error) = added {
        tracing::warn!(%error, "a mesh program's slice is not kept for the next run");
    }
}

/// The bits of [`record`]'s `program` that are a program's number; above them
/// how often the least slice was doubled for the call's.
const TAG_BITS: u32 = 20;

/// Whether each call of a held run gets a slice of its own size
/// (`VICTORY_MESH_OWN_SLICES=1`; off by default): the run's least slice,
/// doubled as often as its program's groups were found to need, 32 MiB at
/// most, and runs hold as many calls as fit their memory
/// (`VICTORY_MESH_RUN_MB`). Without it a run with one big program's call in
/// it gives all its calls 32 MiB and holds six. A program is big from the
/// first call that did not fit, for good: from 12 calls a frame early in the
/// night's runs to 677 after 8 minutes in the same place and 1,749 while the
/// camera moved, where 6,200 calls made 543 runs of 11 instead of ~160 of 23,
/// each with its three waits for the card (runs seg47-k and mov59-k).
pub(crate) fn own_slices() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_MESH_OWN_SLICES") {
        return on && big_slice().is_some();
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_MESH_OWN_SLICES").is_ok_and(|v| v.trim() == "1") && big_slice().is_some())
}

/// The slice [`own_slices`] gives a call of `pipeline`, `least` being the
/// run's, and `fits` whether a direct call's groups go in one (an indirect
/// one's are known on the card only). `None`: no slice holds them.
pub(crate) fn slice_for(pipeline: usize, least: u64, fits: impl Fn(u64) -> bool) -> Option<u64> {
    let most = big_slice()?.max(least);
    let known = if any_big() { programs(|p| p.doubled(pipeline)) } else { 0 };
    (known..=16).map(|d| (least << d).min(most)).find(|&s| fits(s) || s == most).filter(|&s| fits(s))
}

/// [`record`]'s `program` of a call of `pipeline` whose slice is `slice`,
/// the least one being `least`.
pub(crate) fn tag_of(pipeline: usize, slice: u64, least: u64) -> u32 {
    let tag = tag(pipeline);
    if tag == 0 || tag >> TAG_BITS != 0 {
        return 0;
    }
    tag | (slice / least.max(1)).max(1).ilog2() << TAG_BITS
}

static PROGRAMS: std::sync::Mutex<Option<Programs>> = std::sync::Mutex::new(None);
/// The slice every call of a run with a big program's call in it gets
/// (`VICTORY_MESH_BIG_SLICE_KB`, 32,768 by default: 736 groups of the
/// largest program's 44.5 KiB, where one record asked for up to 465; `0`:
/// those calls run alone, as on 2026-12-20 morning, each with its three
/// waits for the card: 77 calls a frame, 4.0 ms of the card, run
/// segflip0-k). Such a run holds at most [`BIG_RUN_BYTES`] of output.
pub(crate) fn big_slice() -> Option<u64> {
    static SLICE: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *SLICE.get_or_init(|| {
        let kb = std::env::var("VICTORY_MESH_BIG_SLICE_KB").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(32 << 10);
        tracing::info!(kb, "big mesh programs' calls held in runs with a larger slice (VICTORY_MESH_BIG_SLICE_KB; 0: alone)");
        (kb > 0).then(|| (kb << 10).next_multiple_of(256))
    })
}

/// The most output a run with a big program's call in it holds: the
/// shared buffer already grows to 256 MiB for the largest runs.
pub(crate) const BIG_RUN_BYTES: u64 = 192 << 20;

/// Whether [`Programs::big`] has any, or [`kept`]: most calls look no further.
static ANY_BIG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn any_big() -> bool {
    // (Read before the first question.)
    let _ = kept();
    ANY_BIG.load(std::sync::atomic::Ordering::Relaxed)
}

fn big_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_MESH_BIG").map_or(true, |v| v.trim() != "0"))
}

/// Whether held mesh runs take turns between two sets of the shared memory
/// (`VICTORY_MESH_FLIP=1`; off by default), and a run's buffers go back to
/// being written in the next run's first barrier instead of one of their
/// own (`crate::draw` `record_mesh_run`). Each run waited for the card three
/// times: after its conversions, after its compute, and after its draws
/// before the buffers could be written again. That last wait fell on the
/// next draw (~25 us, 105 runs a frame; item 8 of the 2026-12-19
/// diagnosis); with two sets the buffers the last run's draws read are moved
/// in a barrier the next run makes anyway. Not with enhanced barriers, which
/// move buffers without waiting for unrelated work.
pub(crate) fn flip_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VICTORY_MESH_FLIP").is_ok_and(|v| v.trim() == "1");
        tracing::info!(on, "held mesh runs take turns between two sets of memory (VICTORY_MESH_FLIP)");
        on
    })
}

fn programs<T>(f: impl FnOnce(&mut Programs) -> T) -> T {
    let mut p = PROGRAMS.lock().unwrap_or_else(|e| e.into_inner());
    f(p.get_or_insert_default())
}

/// `pipeline`'s number for [`record`] (0 with `VICTORY_MESH_BIG=0`).
pub(crate) fn tag(pipeline: usize) -> u32 {
    if !big_on() {
        return 0;
    }
    programs(|p| {
        let next = p.pipelines.len() as u32 + 2;
        *p.tags.entry(pipeline).or_insert_with(|| {
            let hash = rooms_file().and_then(|_| crate::pipeline::mesh_hash(pipeline as crate::object::This));
            p.pipelines.push((pipeline, hash.unwrap_or(0)));
            next
        })
    })
}

/// The program a pass told back ([`record`]: its number, and how often the
/// least slice wants doubling) had a held call whose groups did not fit (0:
/// none).
pub(crate) fn too_big(told: u32) {
    let Some(at) = (told & ((1 << TAG_BITS) - 1)).checked_sub(2) else {
        return;
    };
    let doublings = (told >> TAG_BITS).max(1);
    programs(|p| {
        if let Some(&(pipeline, hash)) = p.pipelines.get(at as usize)
            && p.big.get(&pipeline).is_none_or(|&d| d < doublings)
        {
            p.big.insert(pipeline, doublings);
            ANY_BIG.store(true, std::sync::atomic::Ordering::Relaxed);
            tracing::info!(
                pipeline = format_args!("{pipeline:#x}"),
                shader = format_args!("{hash:016x}"),
                doublings,
                "a mesh program's groups did not fit a held run's slice: its calls get a larger one from now on"
            );
            if hash != 0
                && let Some((least, _)) = run()
            {
                keep_room(hash, (least << doublings.min(16)).min(big_slice().unwrap_or(BYTES).max(least)));
            }
        }
    });
}

/// Whether `pipeline`'s groups went past the least slice once ([`too_big`]).
pub(crate) fn is_big(pipeline: usize) -> bool {
    any_big() && programs(|p| p.doubled(pipeline) > 0)
}

/// Bytes of a run's commands per call: the pass's compute command at 0
/// (its dispatch at 24), its draw command at 256 (the draw at 264).
pub(crate) const RUN_COMMANDS: u64 = 512;

/// A use of the buffers an indirect mesh dispatch works with, for
/// [`enhanced`]: written by our passes, read as indirect arguments, read by
/// the fallback vertex shader (and as its index buffer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    Written,
    Arguments,
    Read,
}

impl Use {
    fn sync_access(self) -> (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS) {
        match self {
            Use::Written => (D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_ACCESS_UNORDERED_ACCESS),
            Use::Arguments => (D3D12_BARRIER_SYNC_EXECUTE_INDIRECT, D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT),
            Use::Read => (
                D3D12_BARRIER_SYNC_VERTEX_SHADING | D3D12_BARRIER_SYNC_INDEX_INPUT,
                D3D12_BARRIER_ACCESS_SHADER_RESOURCE | D3D12_BARRIER_ACCESS_INDEX_BUFFER,
            ),
        }
    }
}

/// `VICTORY_MESH_ENHANCED=1`, where the driver takes enhanced barriers
/// (`Host::enhanced_barriers`): an indirect mesh dispatch's buffers move
/// between uses with barriers that name the stages to wait for, not with
/// state transitions. A legacy transition out of a state a shader wrote
/// waits for every stage on AMD's drivers: the next call's passes waited
/// for the last one's pixels too. Here a pass of ours waits for the vertex
/// shader that read the buffer, and the draws' pixel work may go on beside
/// it. Off by default.
pub(crate) fn enhanced_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("VICTORY_MESH_ENHANCED").is_ok_and(|v| v.trim() == "1");
        let taken = asked && crate::host::host().is_some_and(|h| h.enhanced_barriers());
        tracing::info!(asked, taken, "indirect mesh dispatches' buffers moved with enhanced barriers (VICTORY_MESH_ENHANCED)");
        taken
    })
}

/// Moves each buffer from one use to the other in one barrier group, when
/// [`enhanced_on`]; false otherwise, or when the list takes no enhanced
/// barriers (the caller then makes legacy transitions).
pub(crate) fn enhanced(list: &ID3D12GraphicsCommandList, moves: &[(&ID3D12Resource, Use, Use)]) -> bool {
    use windows::core::Interface;
    if !enhanced_on() {
        return false;
    }
    let Ok(list7) = list.cast::<ID3D12GraphicsCommandList7>() else {
        return false;
    };
    let barriers: Vec<D3D12_BUFFER_BARRIER> = moves
        .iter()
        .map(|&(buffer, from, to)| {
            let ((sync_before, access_before), (sync_after, access_after)) = (from.sync_access(), to.sync_access());
            D3D12_BUFFER_BARRIER {
                SyncBefore: sync_before,
                SyncAfter: sync_after,
                AccessBefore: access_before,
                AccessAfter: access_after,
                // SAFETY: a borrowed pointer; the barrier never releases it.
                pResource: unsafe { std::mem::transmute_copy(buffer) },
                Offset: 0,
                // The whole buffer, as buffer barriers must name it.
                Size: u64::MAX,
            }
        })
        .collect();
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_BUFFER,
        NumBarriers: barriers.len() as u32,
        Anonymous: D3D12_BARRIER_GROUP_0 { pBufferBarriers: barriers.as_ptr() },
    };
    // SAFETY: an open list; the barriers name live buffers the caller's list
    // keeps.
    unsafe { list7.Barrier(&[group]) };
    true
}

/// Since the last line: indirect mesh dispatches run, of them of one
/// record, of them with a count, their records summed; direct mesh
/// dispatches run as compute.
static CALLS: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// Since the last line: runs recorded, calls held in them; calls run alone
/// because their program stores to buffers, because their groups did not
/// fit a slice, because their dispatch had more than one record.
static RUNS: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

/// Since the last line: what ended runs, by the line that ended them.
static ENDS: std::sync::Mutex<Vec<(&'static std::panic::Location<'static>, u64)>> = std::sync::Mutex::new(Vec::new());

/// A run ended at `at` (`State::end_mesh_run`'s caller, through the
/// `#[track_caller]` calls before it: the title's call in `crate::list`).
pub(crate) fn note_end(at: &'static std::panic::Location<'static>) {
    let mut ends = ENDS.lock().unwrap_or_else(|e| e.into_inner());
    match ends.iter_mut().find(|(l, _)| l.line() == at.line() && l.file() == at.file()) {
        Some((_, n)) => *n += 1,
        None => ends.push((at, 1)),
    }
}

/// The output of the calls held in runs, since the last frame line: the
/// largest bytes of one group of their programs, the largest a direct call
/// asked for (its groups), and the calls whose program's groups take more
/// than 16 KiB each.
static OUTPUT: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// A call held in a run: its program's bytes per group, and its groups if
/// they are known here (a direct call).
pub(crate) fn note_output(per_group: u64, groups: Option<u32>) {
    use std::sync::atomic::Ordering::Relaxed;
    OUTPUT[0].fetch_max(per_group, Relaxed);
    if let Some(x) = groups {
        OUTPUT[1].fetch_max(per_group * u64::from(x), Relaxed);
    }
    if per_group > 16 << 10 {
        OUTPUT[2].fetch_add(1, Relaxed);
    }
}

/// What the runs did ([`RUNS`]): `what` 0 a run recorded of `n` calls, 2
/// one alone for its stores, 3 for its groups, 4 for its records, 5 a big
/// program's call held with the larger slice ([`big_slice`]).
pub(crate) fn note_run(what: usize, n: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    if what == 0 {
        RUNS[0].fetch_add(1, Relaxed);
        RUNS[1].fetch_add(n, Relaxed);
    } else if let Some(c) = RUNS.get(what) {
        c.fetch_add(1, Relaxed);
    }
}

/// An indirect mesh dispatch of `records` records run as compute.
pub(crate) fn note(records: u32, counted: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    CALLS[0].fetch_add(1, Relaxed);
    if records == 1 {
        CALLS[1].fetch_add(1, Relaxed);
    }
    if counted {
        CALLS[2].fetch_add(1, Relaxed);
    }
    CALLS[3].fetch_add(u64::from(records), Relaxed);
}

/// A direct mesh dispatch run as compute.
pub(crate) fn note_direct() {
    CALLS[4].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The frame line of the mesh programs run as compute.
pub(crate) fn line(frames: f64) {
    let [indirect, single, counted, records, direct] =
        CALLS.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed));
    if indirect + direct == 0 {
        return;
    }
    let per = |n: u64| n as f64 / frames;
    tracing::info!(
        "mesh programs run as compute, per frame: {:.0} direct dispatches, {:.0} indirect ({:.0} of one record, {:.0} with a count, {:.0} records in all)",
        per(direct),
        per(indirect),
        per(single),
        per(counted),
        per(records)
    );
    let [runs, held, stores, groups, many, big] = RUNS.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed));
    if runs + stores + groups + many > 0 {
        tracing::info!(
            "mesh runs per frame (VICTORY_MESH_RUN): {:.0} runs of {:.1} calls; alone {:.0} for their stores, {:.0} for groups past a slice, {:.0} of more records; {:.0} calls of big programs held with the larger slice (VICTORY_MESH_BIG_SLICE_KB)",
            per(runs),
            held as f64 / runs.max(1) as f64,
            per(stores),
            per(groups),
            per(many),
            per(big)
        );
        let mut ends = std::mem::take(&mut *ENDS.lock().unwrap_or_else(|e| e.into_inner()));
        ends.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        let top: Vec<String> = ends
            .iter()
            .take(6)
            .map(|(at, n)| format!("{}:{} {:.0}", at.file().rsplit(['/', '\\']).next().unwrap_or(""), at.line(), per(*n)))
            .collect();
        tracing::info!("mesh runs ended per frame, by the line that ended them: {}", top.join(", "));
        let [per_group, direct, big] = OUTPUT.each_ref().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed));
        tracing::info!(
            "mesh runs' output: the largest group's {per_group} bytes (a slice of {} KiB holds {} such groups), the largest direct call's \
             {:.1} KiB, {:.1} calls a frame of programs whose groups take more than 16 KiB",
            run().map_or(0, |(slice, _)| slice >> 10),
            run().map_or(0, |(slice, _)| slice.saturating_sub(1024) / per_group.max(1)),
            direct as f64 / 1024.0,
            per(big)
        );
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod price;
#[cfg(test)]
mod shape;
