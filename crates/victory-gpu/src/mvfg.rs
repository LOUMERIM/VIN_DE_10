//! Frames generated between two of the title's, from its motion vectors and
//! depth. No vendor's runtime: ten compute passes (`mvfg.hlsl`), on any
//! card.
//!
//! Taken from LokesAMD (<https://github.com/capivaracode-br/LokesAMD>,
//! `crates/larp-gpu/src/mvfg.rs` as of `eb1438ef0`, GPL-3.0-or-later, by its
//! authors), who ported it from a PS5 frame generator of the same title. The
//! newer frame's texels are carried to the time asked for (the nearest wins a
//! place), the gaps that leaves get their motion from a pyramid fill checked
//! against the older frame's own motion, and each pixel is taken from both
//! frames where both see it, else from the one that does.
//!
//! Different here: every generated frame has a time of its own
//! ([`Output::time`]) instead of even steps between the title's two, so that
//! what is shown can fall on a fixed 30 a second whatever the title's own rate
//! is; the frames of one generation are made one after the other; and its
//! passes for the interface, anti-ghosting and shading rates are left out.
//!
//! What it is given, in this title (`docs/gtavilow/GERACAO-DE-QUADROS.md`):
//! the picture without the interface, which the title presents as a plane of
//! its own, and the depth and motion vectors `CS_TAA2_Resolve` reads.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

use crate::host::transition;

pub(crate) mod camera;
#[cfg(feature = "diagnostics")]
mod kept;

const SOURCE: &str = include_str!("mvfg.hlsl");

/// The most frames generated between two of the title's that can be asked for
/// (`VICTORY_STEADY_FILL`, `crate::host::steady`): at 30 a second shown, a
/// title frame of 400 ms.
pub(crate) const MOST: usize = 12;

/// Pyramid levels below the render size (7 textures in all).
const LEVELS: usize = 6;

/// Descriptors in one generated frame's table: t0-t5, then u0 (dilated
/// motion), u1 (keys), u2-u8 (the levels), u9 (the output), u10 (the frame
/// before's dilated motion).
const TABLE: u32 = 17;
const SRVS: u32 = 6;

/// Tables in our heap, used as a ring: each lasts until its list has run.
const TABLES: u32 = 64;

/// The constants' 32-bit values (`Constants` in the shader).
const CONSTANTS: u32 = 32;

// The passes, by the shader's PASS number.
const CLEAR: usize = 0;
const PREP: usize = 1;
const KEYS: usize = 2;
const SCATTER: usize = 3;
const DOWN: usize = 4;
const UP: usize = 5;
const RESOLVE: usize = 6;
const CLOSE: usize = 7;
const BEFORE_KEYS: usize = 8;
const BEFORE: usize = 9;
const BEHIND: usize = 10;
const STAYS: usize = 11;
const WIDE_KEYS: usize = 12;
const WIDE: usize = 13;
const PASSES: usize = 14;

/// The passes' names, by number.
#[cfg(feature = "diagnostics")]
const NAMES: [&str; PASSES] = [
    "clear", "prep", "keys", "scatter", "down", "up", "resolve", "close", "keys before", "before", "behind", "stays",
    "wide keys", "wide",
];

// The shader's flags.
const F_DEPTH_INVERTED: u32 = 1;
const F_SHOW_B: u32 = 4;
const F_CAMERA: u32 = 2048;
const F_NOCAMERA: u32 = 4096;
const F_APART: u32 = 8192;
const F_NOGLASS: u32 = 0x4000_0000;
const F_NOWIDE: u32 = 0x4000;

/// The rules turned off for comparing, as the shader's flag bits:
/// Blocks of 16 x 16 pixels of a picture (pass [`BEHIND`]).
fn blocks(size: [u32; 2]) -> [u32; 2] {
    size.map(|n| n.max(1).div_ceil(16))
}

/// The keys: one a render pixel, behind them one a block of the picture, the
/// open rows of the frame before and of this one (between the title's black
/// bars), and one a block again (pass [`STAYS`]).
fn key_count(render: [u32; 2], size: [u32; 2]) -> u32 {
    let blocks = blocks(size);
    render[0].max(1) * render[1].max(1) + 2 * blocks[0] * blocks[1] + 4
}

/// `VICTORY_MVFG_OFF`, names separated by commas (nogap, noedge, noshade,
/// nocore, noboth, noclose, noaround, nocamera, nofringe, noglass, nobars), and `mvflip` for vectors that point the
/// other way.
fn switches() -> u32 {
    static FLAGS: OnceLock<u32> = OnceLock::new();
    *FLAGS.get_or_init(|| std::env::var("VICTORY_MVFG_OFF").map_or(0, |list| switches_of(&list)))
}

fn switches_of(list: &str) -> u32 {
    list.split(',')
        .map(|name| match name.trim() {
            "nogap" => 8,
            "noedge" => 16,
            "noshade" => 32,
            "nocore" => 64,
            "noboth" => 128,
            "mvflip" => 256,
            "noclose" => 512,
            "noaround" => 1024,
            "nocamera" => F_NOCAMERA,
            "noglass" => F_NOGLASS,
            "nowide" => F_NOWIDE,
            "nobars" => 0x2000_0000,
            "nofringe" => 0x8000_0000,
            _ => 0,
        })
        .fold(0, |all, bit| all | bit)
}

/// `Constants` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Constants {
    rsz: [u32; 2],
    rsz_a: [u32; 2],
    osz: [u32; 2],
    vscale: [f32; 2],
    vscale_a: [f32; 2],
    t: f32,
    level: u32,
    flags: u32,
    near: f32,
    far: f32,
    pad: u32,
    /// The way of what stands still: to the frame before in the prep pass,
    /// from it in the others.
    camera: [[f32; 4]; 4],
}
const _: () = assert!(size_of::<Constants>() == CONSTANTS as usize * 4);

/// A generated frame: where it goes (in the state of unordered access, left in
/// it) and its time, 0 (the title's frame before) to 1 (this one).
pub(crate) struct Output {
    pub picture: ID3D12Resource,
    pub time: f32,
}

/// What one generation is given.
pub(crate) struct Frame<'a> {
    /// The title's picture, in the state of a shader's read outside the pixel
    /// stage, left in it.
    pub picture: &'a ID3D12Resource,
    pub outputs: &'a [Output],
    /// The part of the depth and motion vectors in use, and the vectors' scale
    /// to its pixels.
    pub render: [u32; 2],
    pub vectors_scale: [f32; 2],
    /// The distances of the near and far planes.
    pub planes: [f32; 2],
    pub depth_inverted: bool,
    /// Nothing of the frame before belongs to this one (a cut).
    pub reset: bool,
    /// The interface and its texts are not in the picture: nothing in it stays
    /// in place on the screen while the scene behind it moves.
    pub apart: bool,
    /// Where what stands still was in the frame before ([`camera::before`]).
    pub camera: Option<[[f32; 4]; 4]>,
}

/// The root signature, the pipelines (for one kind of picture) and the heap,
/// made once.
struct Shared {
    root: ID3D12RootSignature,
    pipelines: Vec<ID3D12PipelineState>,
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

impl Shared {
    /// `hdr`: for linear pictures, not display-encoded ones.
    fn new(device: &ID3D12Device, hdr: bool) -> Result<Shared, String> {
        let range = |kind, count, at| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: count,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: at,
        };
        let ranges = [
            range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, SRVS, 0),
            range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, TABLE - SRVS, SRVS),
        ];
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: CONSTANTS },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            MaxLOD: f32::MAX,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: the description points at the live parameters, ranges and
        // sampler; the blob's bytes are used before it is dropped; plain heap
        // creation.
        let (root, views) = unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)
                .map_err(|e| format!("its root signature ({e})"))?;
            let blob = blob.ok_or("its root signature (no blob)")?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature =
                device.CreateRootSignature(0, bytes).map_err(|e| format!("its root signature ({e})"))?;
            let views: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: TABLE * TABLES,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .map_err(|e| format!("its heap ({e})"))?;
            (root, views)
        };
        let started = std::time::Instant::now();
        let mut pipelines = Vec::with_capacity(PASSES);
        for pass in 0..PASSES {
            #[cfg(not(test))]
            let rules = SOURCE;
            // (Rules being worked on: `tests::replay`.)
            #[cfg(test)]
            let rules = std::env::var("MVFG_SOURCE")
                .map_or(SOURCE.to_owned(), |file| std::fs::read_to_string(file).expect("MVFG_SOURCE"));
            let source = format!("#define PASS {pass}\n#define HDR {}\n{rules}", u32::from(hdr));
            let code = crate::host::compile(&source, windows::core::s!("main"), windows::core::s!("cs_5_1"))
                .map_err(|e| format!("its pass {pass} did not compile ({e})"))?;
            // SAFETY: the description points at the live code and root
            // signature through the call.
            let pipeline = unsafe {
                device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
            };
            pipelines.push(pipeline.map_err(|e| format!("its pass {pass}'s pipeline ({e})"))?);
        }
        tracing::info!(ms = started.elapsed().as_millis() as u64, "frame generation: {PASSES} passes compiled");
        // SAFETY: plain queries of a live heap and device.
        unsafe {
            Ok(Shared {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                root,
                pipelines,
                next: AtomicU32::new(0),
            })
        }
    }
}

/// The motion levels' sizes for inputs of `render`, the finest first.
fn level_sizes(render: [u32; 2]) -> Vec<[u32; 2]> {
    std::iter::successors(Some(render), |s| Some([s[0].div_ceil(2).max(1), s[1].div_ceil(2).max(1)]))
        .take(LEVELS + 1)
        .collect()
}

/// The frame before: our copies of its picture and inputs (depth and motion
/// vectors), the part of the latter in use and their scale, and which of the two dilated
/// motions is its (this frame's goes to the other); `valid` once a generation
/// has copied them.
struct History {
    picture: ID3D12Resource,
    inputs: Option<[ID3D12Resource; 2]>,
    /// The depth and motion vectors of the last list that ran
    /// [`Context::take`], in the state of a copy's destination between lists.
    latest: Option<[ID3D12Resource; 2]>,
    /// Those of another size or format, which a list may still name (few: a
    /// context is made for one render size).
    old: Vec<ID3D12Resource>,
    render: [u32; 2],
    vectors_scale: [f32; 2],
    dilated: usize,
    valid: bool,
}

/// A frame generation context: for pictures of one size and format, and inputs
/// of one render size at most.
pub(crate) struct Context {
    device: ID3D12Device,
    shared: Shared,
    size: [u32; 2],
    format: DXGI_FORMAT,
    render: [u32; 2],
    /// The prep pass's motion, of this frame and of the one before, taking
    /// turns: the resolve asks both for the nearest depth beside a place.
    dilated: [ID3D12Resource; 2],
    /// The scatter's keys, and the motion's levels at the time generated.
    keys: ID3D12Resource,
    levels: Vec<ID3D12Resource>,
    level_size: Vec<[u32; 2]>,
    history: Mutex<History>,
}

// SAFETY: D3D12 objects are free-threaded; the history is behind its lock.
unsafe impl Send for Context {}
// SAFETY: as above.
unsafe impl Sync for Context {}

fn make_resource(
    device: &ID3D12Device,
    desc: &D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
    what: &str,
) -> Result<ID3D12Resource, String> {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a resource.
    unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, desc, state, None, &mut made) }
        .map_err(|e| format!("{what} could not be made ({e})"))?;
    made.ok_or_else(|| format!("{what} could not be made"))
}

fn texture_desc(size: [u32; 2], format: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(size[0].max(1)),
        Height: size[1].max(1),
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: flags,
        ..Default::default()
    }
}

/// The state our copies rest in: a shader's read outside the pixel stage, as
/// the inputs.
const REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

/// A format a shader can read a texture of `format` through: depth formats and
/// typeless ones by their data.
fn read_format(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_TYPELESS => DXGI_FORMAT_R32_FLOAT,
        DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_R32G8X24_TYPELESS => DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS,
        DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24G8_TYPELESS => DXGI_FORMAT_R24_UNORM_X8_TYPELESS,
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_TYPELESS => DXGI_FORMAT_R16_UNORM,
        DXGI_FORMAT_R16G16_TYPELESS => DXGI_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        other => other,
    }
}

/// A format the generated pictures can be written through (no sRGB storage).
fn write_format(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match read_format(format) {
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => DXGI_FORMAT_B8G8R8A8_UNORM,
        other => other,
    }
}

/// A texture like `r`, less what only its own use needs.
fn like(r: &ID3D12Resource) -> D3D12_RESOURCE_DESC {
    // SAFETY: a live resource.
    let mut d = unsafe { r.GetDesc() };
    d.Alignment = 0;
    d.Flags &= D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
    d
}

/// Whether `ours` has `theirs`' size and format.
fn fits(ours: &ID3D12Resource, theirs: &ID3D12Resource) -> bool {
    // SAFETY: live resources.
    let (a, b) = unsafe { (ours.GetDesc(), theirs.GetDesc()) };
    (a.Width, a.Height, a.Format) == (b.Width, b.Height, b.Format)
}

/// Records `from` copied to `to`, both read by shaders outside the pixel stage
/// before and after.
///
/// # Safety
/// An open list; live resources alike in size and format, in that state.
unsafe fn keep(list: &ID3D12GraphicsCommandList, from: &ID3D12Resource, to: &ID3D12Resource) {
    // SAFETY: the caller's.
    unsafe {
        list.ResourceBarrier(&[
            transition(from, REST, D3D12_RESOURCE_STATE_COPY_SOURCE),
            transition(to, REST, D3D12_RESOURCE_STATE_COPY_DEST),
        ]);
        list.CopyResource(to, from);
        list.ResourceBarrier(&[
            transition(from, D3D12_RESOURCE_STATE_COPY_SOURCE, REST),
            transition(to, D3D12_RESOURCE_STATE_COPY_DEST, REST),
        ]);
    }
}

impl Context {
    /// A context for pictures of `size` and `format`, from inputs of `render`
    /// at most. Compiles the passes (~a second): not on a thread that shows
    /// pictures.
    pub(crate) fn make(
        device: &ID3D12Device,
        size: [u32; 2],
        format: DXGI_FORMAT,
        render: [u32; 2],
    ) -> Result<Context, String> {
        let shared = Shared::new(device, read_format(format) == DXGI_FORMAT_R16G16B16A16_FLOAT)?;
        let uav = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
        let written = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
        let motion = |size, what| {
            make_resource(device, &texture_desc(size, DXGI_FORMAT_R16G16B16A16_FLOAT, uav), written, what)
        };
        let dilated = [motion(render, "the dilated motion")?, motion(render, "the dilated motion")?];
        let level_size = level_sizes(render);
        let levels = level_size.iter().map(|&s| motion(s, "a motion level")).collect::<Result<Vec<_>, _>>()?;
        let keys_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: u64::from(key_count(render, size)) * 4,
            Height: 1,
            Format: DXGI_FORMAT_UNKNOWN,
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..texture_desc([1, 1], DXGI_FORMAT_UNKNOWN, uav)
        };
        let keys = make_resource(device, &keys_desc, written, "the scatter keys")?;
        let picture =
            make_resource(device, &texture_desc(size, format, D3D12_RESOURCE_FLAG_NONE), REST, "the picture before")?;
        Ok(Context {
            device: device.clone(),
            shared,
            size,
            format,
            render,
            dilated,
            keys,
            levels,
            level_size,
            history: Mutex::new(History {
                picture,
                inputs: None,
                latest: None,
                old: Vec::new(),
                render: [0, 0],
                vectors_scale: [0.0, 0.0],
                dilated: 0,
                valid: false,
            }),
        })
    }

    /// The size of the inputs it was made for.
    pub(crate) fn render(&self) -> [u32; 2] {
        self.render
    }

    /// Records on `list` the copies of a frame's `depth` and `vectors` (in the
    /// state of a copy's source) that its generation reads. Always to the same
    /// two textures: the lists of the title's next frame are recorded before
    /// this one is shown, but not run before it, so what [`Context::generate`]
    /// finds there when the card gets to it is this frame's. Both lists must
    /// run on one queue. Err: what failed.
    pub(crate) fn take(
        &self,
        list: &ID3D12GraphicsCommandList,
        depth: &ID3D12Resource,
        vectors: &ID3D12Resource,
    ) -> Result<(), String> {
        let mut history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        if !history.latest.as_ref().is_some_and(|l| fits(&l[0], depth) && fits(&l[1], vectors)) {
            let to = D3D12_RESOURCE_STATE_COPY_DEST;
            let made = [
                make_resource(&self.device, &like(depth), to, "the frame's depth")?,
                make_resource(&self.device, &like(vectors), to, "the frame's motion vectors")?,
            ];
            let before = history.latest.replace(made);
            history.old.extend(before.into_iter().flatten());
        }
        if let Some([d, v]) = &history.latest {
            // SAFETY: an open list; live resources in the states named, alike
            // in size and format.
            unsafe {
                list.CopyResource(d, depth);
                list.CopyResource(v, vectors);
            }
        }
        Ok(())
    }

    fn texture_views(&self, slot: u32) -> impl Fn(u32, &ID3D12Resource, DXGI_FORMAT, bool) + '_ {
        move |at, resource, format, written| {
            let to = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.shared.cpu + ((slot + at) * self.shared.step) as usize };
            // SAFETY: a live resource and a slot of our heap.
            unsafe {
                if written {
                    let desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                        Format: format,
                        ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                        Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
                    };
                    self.device.CreateUnorderedAccessView(resource, None::<&ID3D12Resource>, Some(&desc), to);
                } else {
                    let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                        Format: read_format(format),
                        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                            Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                        },
                    };
                    self.device.CreateShaderResourceView(resource, Some(&desc), to);
                }
            }
        }
    }

    /// Records the generation of `f.outputs` between the frame before and `f`'s
    /// picture on `list` (with none, only what the next one needs of this
    /// frame). Sets the list's descriptor heaps, root signature and pipeline.
    /// Err: what failed.
    pub(crate) fn generate(&self, list: &ID3D12GraphicsCommandList, f: &Frame) -> Result<(), String> {
        if f.render[0] > self.render[0] || f.render[1] > self.render[1] {
            return Err(format!("inputs of {}x{} do not fit the context", f.render[0], f.render[1]));
        }
        let outputs = &f.outputs[..f.outputs.len().min(MOST)];
        let mut history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let Some(inputs) = history.latest.clone() else {
            return Err("the frame's depth and motion vectors were not taken".to_owned());
        };
        if !history.inputs.as_ref().is_some_and(|h| fits(&h[0], &inputs[0]) && fits(&h[1], &inputs[1])) {
            let made = [
                make_resource(&self.device, &like(&inputs[0]), REST, "the depth before")?,
                make_resource(&self.device, &like(&inputs[1]), REST, "the motion vectors before")?,
            ];
            let before = history.inputs.replace(made);
            history.old.extend(before.into_iter().flatten());
            history.valid = false;
        }
        let Some(before) = history.inputs.clone() else {
            return Err("no copies of the frame before".to_owned());
        };
        let show_b = !history.valid || f.reset;
        let mut flags = switches();
        let ways = f.camera.filter(|_| flags & F_NOCAMERA == 0).and_then(|way| Some([way, camera::back(&way)?]));
        for (on, flag) in [
            (f.depth_inverted, F_DEPTH_INVERTED),
            (show_b, F_SHOW_B),
            (ways.is_some(), F_CAMERA),
            (f.apart, F_APART),
        ] {
            flags |= if on { flag } else { 0 };
        }
        let (a_render, a_scale) =
            if history.valid { (history.render, history.vectors_scale) } else { (f.render, f.vectors_scale) };
        let base = Constants {
            rsz: f.render.map(|s| s.max(1)),
            rsz_a: a_render.map(|s| s.max(1)),
            osz: self.size,
            vscale: f.vectors_scale,
            vscale_a: a_scale,
            t: 0.5,
            level: 0,
            flags,
            near: f.planes[0],
            far: f.planes[1],
            pad: 0,
            camera: ways.map_or([[0.0; 4]; 4], |w| w[0]),
        };

        // The tables: one per generated frame (one with none: the prep pass's),
        // alike but for the output.
        let count = outputs.len().max(1) as u32;
        let first = self.shared.next.fetch_add(count, Relaxed);
        let ours = 1 - history.dilated;
        let format_of = |r: &ID3D12Resource| {
            // SAFETY: a live resource.
            unsafe { r.GetDesc() }.Format
        };
        let motion = DXGI_FORMAT_R16G16B16A16_FLOAT;
        let table = |k: u32| {
            let slot = (first.wrapping_add(k)) % TABLES * TABLE;
            let view = self.texture_views(slot);
            view(0, &history.picture, self.format, false);
            view(1, f.picture, self.format, false);
            for (at, input) in (2..).zip(inputs.iter().chain(&before)) {
                view(at, input, format_of(input), false);
            }
            view(6, &self.dilated[ours], motion, true);
            let keys = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: DXGI_FORMAT_R32_UINT,
                ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                    Buffer: D3D12_BUFFER_UAV {
                        NumElements: key_count(self.render, self.size),
                        ..Default::default()
                    },
                },
            };
            let to = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: self.shared.cpu + ((slot + 7) * self.shared.step) as usize };
            // SAFETY: a live buffer and a slot of our heap.
            unsafe { self.device.CreateUnorderedAccessView(&self.keys, None::<&ID3D12Resource>, Some(&keys), to) };
            for (l, level) in self.levels.iter().enumerate() {
                view(8 + l as u32, level, motion, true);
            }
            // (With nothing to generate no pass writes the output: any texture
            // that can be written stands in for it.)
            match outputs.get(k as usize) {
                Some(o) => view(15, &o.picture, write_format(self.format), true),
                None => view(15, &self.levels[0], motion, true),
            }
            view(16, &self.dilated[1 - ours], motion, true);
            D3D12_GPU_DESCRIPTOR_HANDLE { ptr: self.shared.gpu + u64::from(slot * self.shared.step) }
        };
        let tables: Vec<_> = (0..count).map(table).collect();

        let all_written = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                    pResource: std::mem::ManuallyDrop::new(None),
                }),
            },
        };
        // SAFETY: an open list; our heap, root signature and pipelines, and
        // resources that live at least as long as the list (the context's,
        // kept by the caller until its lists have run; the caller's inputs and
        // pictures, likewise); tables written above.
        unsafe {
            let dispatch = |pass: usize, table: D3D12_GPU_DESCRIPTOR_HANDLE, c: Constants, size: [u32; 2]| {
                list.SetPipelineState(&self.shared.pipelines[pass]);
                list.SetComputeRoot32BitConstants(0, CONSTANTS, (&raw const c).cast(), 0);
                list.SetComputeRootDescriptorTable(1, table);
                list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
                list.ResourceBarrier(std::slice::from_ref(&all_written));
                #[cfg(feature = "diagnostics")]
                crate::host::marks::ours(list, NAMES[pass], false);
                #[cfg(test)]
                tests::mark(list, pass);
            };
            let all = |from, to| inputs.each_ref().map(|input| transition(input, from, to));
            list.ResourceBarrier(&all(D3D12_RESOURCE_STATE_COPY_DEST, REST));
            #[cfg(feature = "diagnostics")]
            kept::keep(&self.device, list, [f.picture, &inputs[0], &inputs[1]], f);
            list.SetDescriptorHeaps(&[Some(self.shared.views.clone())]);
            list.SetComputeRootSignature(&self.shared.root);
            #[cfg(test)]
            tests::mark(list, PASSES + 1);
            // With no frame before too: the next generation reads this one's.
            dispatch(PREP, tables[0], base, f.render);
            let base = Constants { camera: ways.map_or(base.camera, |w| w[1]), ..base };
            if !show_b && !outputs.is_empty() {
                dispatch(STAYS, tables[0], base, blocks(self.size));
            }
            for (output, &table) in outputs.iter().zip(&tables) {
                let at = Constants { t: output.time.clamp(0.0, 1.0), ..base };
                if !show_b {
                    let wide = if flags & F_NOWIDE == 0 { &[WIDE_KEYS, WIDE][..] } else { &[] };
                    for &pass in [CLEAR, KEYS, SCATTER, CLOSE].iter().chain(wide) {
                        dispatch(pass, table, at, f.render);
                    }
                    for pass in [BEFORE_KEYS, BEFORE].into_iter().filter(|_| ways.is_some()) {
                        dispatch(pass, table, at, a_render);
                    }
                    for l in 0..LEVELS {
                        dispatch(DOWN, table, Constants { level: l as u32, ..at }, self.level_size[l + 1]);
                    }
                    for l in (0..LEVELS).rev() {
                        dispatch(UP, table, Constants { level: l as u32, ..at }, self.level_size[l]);
                    }
                    if ways.is_some() && flags & F_NOGLASS == 0 {
                        dispatch(BEHIND, table, at, blocks(self.size));
                    }
                }
                dispatch(RESOLVE, table, at, self.size);
            }
            // This frame becomes the frame before.
            keep(list, f.picture, &history.picture);
            for (from, to) in inputs.iter().zip(&before) {
                keep(list, from, to);
            }
            list.ResourceBarrier(&all(REST, D3D12_RESOURCE_STATE_COPY_DEST));
            #[cfg(feature = "diagnostics")]
            crate::host::marks::ours(list, "the frame kept as the one before", false);
            #[cfg(test)]
            tests::mark(list, PASSES);
        }
        history.render = f.render;
        history.dilated = ours;
        history.vectors_scale = f.vectors_scale;
        history.valid = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
