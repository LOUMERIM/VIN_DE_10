//! What might leave the card with broken colour compression, done on purpose
//! and away from the title. A run of the title now and then leaves the RX 580
//! reading the blocks of its compressed render targets by the wrong
//! description, in every program, until the PC is restarted (S43 in
//! SUSPEITAS.md), or hung (S42). Each way below is something that title or we
//! may do to a target that Direct3D does not allow; whichever leaves the
//! picture check with wrong pixels names the cause.
//!
//! `VICTORY_PROVOKE=<way>` with `cargo test -p victory-gpu --lib
//! what_might_break_the_compression -- --ignored --nocapture`, then the
//! picture check. `VICTORY_PROVOKE_SECONDS`: 30. **It may hang the card.**
//! The ways:
//! - `plain`: targets drawn and read with every barrier (what is allowed);
//! - `read`: a target read while it is still in the state to be drawn to;
//! - `garbage`: targets placed over noise, drawn to with nothing cleared or
//!   discarded first;
//! - `cast`: one target drawn through views of two formats by turns;
//! - `queues`: a target read by another queue while this one draws to it;
//! - `copies`: a target copied by the copy queue while this one draws to it.

use windows::Win32::Foundation::{HANDLE, RECT};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Interface, s};

use super::{asked, buffer, build, device};
use crate::host::transition;

const SHADERS: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0)), UAV(u0), StaticSampler(s0)"
cbuffer A : register(b0) { uint seed; uint kind; uint words; uint none; };
Texture2D<float4> t : register(t0);
SamplerState s : register(s0);
RWByteAddressBuffer u : register(u0);
uint mix(uint x) { x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16; return x; }
float part(uint x) { return (mix(x) & 0xffff) / 65535.0; }
struct V { float4 at : SV_Position; float2 uv : UV; };
// A rectangle somewhere on the target, of any size.
[RootSignature(RS)] V vs(uint i : SV_VertexID) {
    float2 a = float2(part(seed), part(seed + 1)), b = float2(part(seed + 2), part(seed + 3));
    V v; v.uv = float2(i & 1, i >> 1); v.at = float4(lerp(a, b, v.uv) * 2 - 1, 0.5, 1); return v;
}
[RootSignature(RS)] float4 ps(V v) : SV_Target {
    float4 c = float4(part(seed + 4), part(seed + 5), part(seed + 6), 0.5);
    if (kind % 3 == 1) c.xyz += v.at.xyx / 1024;
    if (kind % 3 == 2) c.xyz = float3(part(v.at.x * 71 + v.at.y * 9973), part(v.at.y * 31), part(v.at.x));
    if (kind >= 3) c = lerp(c, t.SampleLevel(s, v.uv, 0), 0.75);
    return c;
}
[RootSignature(RS)] [numthreads(64, 1, 1)] void noise(uint3 id : SV_DispatchThreadID) {
    uint at = id.y * 65536 * 64 + id.x;
    if (at * 16 < words) u.Store4(at * 16, uint4(mix(at + seed), mix(at * 3 + seed), mix(at * 5 + seed), mix(at * 7 + seed)));
}
"#;

/// What the title draws to: the format of the memory, and of two views of it.
const FORMATS: [[DXGI_FORMAT; 3]; 6] = [
    [DXGI_FORMAT_R8G8B8A8_TYPELESS, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB],
    [DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R11G11B10_FLOAT],
    [DXGI_FORMAT_R16G16B16A16_TYPELESS, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R16G16B16A16_UNORM],
    [DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM],
    [DXGI_FORMAT_R16G16_TYPELESS, DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R16G16_UNORM],
    [DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8_UNORM, DXGI_FORMAT_R8_UNORM],
];
const SIZES: [(u32, u32); 4] = [(768, 432), (1920, 1080), (1280, 2560), (384, 384)];
const DRAWN: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_RENDER_TARGET;
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;

struct Target {
    resource: ID3D12Resource,
    format: usize,
    size: (u32, u32),
}

/// A queue with a list of its own, and a fence to wait for it.
pub(super) struct Line {
    pub(super) queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    pub(super) list: ID3D12GraphicsCommandList,
    pub(super) fence: ID3D12Fence,
    pub(super) sent: u64,
}

impl Line {
    pub(super) unsafe fn new(device: &ID3D12Device, kind: D3D12_COMMAND_LIST_TYPE, priority: i32) -> Line {
        // SAFETY: plain creation.
        unsafe {
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: kind, Priority: priority, ..Default::default() };
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
            Line {
                queue: device.CreateCommandQueue(&desc).unwrap(),
                list: device.CreateCommandList(0, kind, &allocator, None).unwrap(),
                allocator,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap(),
                sent: 0,
            }
        }
    }

    pub(super) unsafe fn send(&mut self) {
        // SAFETY: our own list, closed once.
        unsafe {
            self.list.Close().unwrap();
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().unwrap())]);
            self.sent += 1;
            self.queue.Signal(&self.fence, self.sent).unwrap();
        }
    }

    /// Sends the list, waits for it and opens it again; what went wrong if
    /// the device is lost meanwhile.
    pub(super) unsafe fn try_again(&mut self) -> windows::core::Result<()> {
        // SAFETY: as `send` and `again`.
        unsafe {
            self.list.Close()?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast()?)]);
            self.sent += 1;
            self.queue.Signal(&self.fence, self.sent)?;
            self.fence.SetEventOnCompletion(self.sent, HANDLE::default())?;
            self.allocator.Reset()?;
            self.list.Reset(&self.allocator, None)
        }
    }

    /// Waits for what was sent and opens the list again.
    pub(super) unsafe fn again(&mut self) {
        // SAFETY: no event: the call returns when the fence is there.
        unsafe {
            self.fence.SetEventOnCompletion(self.sent, HANDLE::default()).unwrap();
            self.allocator.Reset().unwrap();
            self.list.Reset(&self.allocator, None).unwrap();
        }
    }
}

pub(super) fn desc(format: DXGI_FORMAT, size: (u32, u32)) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(size.0),
        Height: size.1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        ..Default::default()
    }
}

#[test]
#[ignore = "it may hang the card: run it by name with VICTORY_PROVOKE, --ignored and --nocapture"]
fn what_might_break_the_compression() {
    const COUNT: usize = 24;
    const HEAP: u64 = 256 << 20;
    let way = std::env::var("VICTORY_PROVOKE").unwrap_or_else(|_| "plain".into());
    assert!(["plain", "read", "garbage", "cast", "queues", "copies"].contains(&way.as_str()), "no such way: {way}");
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    // SAFETY: plain D3D12 with live objects of our own; what is not allowed
    // of it is what the test is for.
    unsafe {
        let direct = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let mut line = Line::new(&device, direct, 0);
        let mut other = match way.as_str() {
            "queues" => Some(Line::new(&device, direct, D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0)),
            "copies" => Some(Line::new(&device, D3D12_COMMAND_LIST_TYPE_COPY, 0)),
            _ => None,
        };
        let [vs, ps, cs] = [("vs", s!("vs_5_1")), ("ps", s!("ps_5_1")), ("noise", s!("cs_5_1"))].map(|(e, t)| build(SHADERS, e, t, &[]));
        let code = |c: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() };
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &cs).unwrap();
        let noise: ID3D12PipelineState = device
            .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: code(&cs),
                ..Default::default()
            })
            .unwrap();
        // By format, view and whether the draw is mixed with what is there.
        let pipeline = |format: DXGI_FORMAT, mixed: bool| -> ID3D12PipelineState {
            let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
            formats[0] = format;
            let mut blend = D3D12_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
                BlendEnable: mixed.into(),
                SrcBlend: D3D12_BLEND_SRC_ALPHA,
                DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D12_BLEND_OP_ADD,
                SrcBlendAlpha: D3D12_BLEND_ONE,
                DestBlendAlpha: D3D12_BLEND_ZERO,
                BlendOpAlpha: D3D12_BLEND_OP_ADD,
                RenderTargetWriteMask: 15,
                ..Default::default()
            };
            device
                .CreateGraphicsPipelineState(&D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    VS: code(&vs),
                    PS: code(&ps),
                    BlendState: blend,
                    SampleMask: u32::MAX,
                    RasterizerState: D3D12_RASTERIZER_DESC {
                        FillMode: D3D12_FILL_MODE_SOLID,
                        CullMode: D3D12_CULL_MODE_NONE,
                        DepthClipEnable: true.into(),
                        ..Default::default()
                    },
                    PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                    NumRenderTargets: 1,
                    RTVFormats: formats,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    ..Default::default()
                })
                .unwrap()
        };
        let pipelines = FORMATS.map(|[_, a, b]| [a, b].map(|f| [false, true].map(|m| pipeline(f, m))));
        let views = |kind, many, flags| -> ID3D12DescriptorHeap {
            device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: many, Flags: flags, NodeMask: 0 }).unwrap()
        };
        let rtvs = views(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, 2 * COUNT as u32, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let srvs = views(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, COUNT as u32, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
        let steps = [D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV].map(|k| device.GetDescriptorHandleIncrementSize(k));
        let rtv = |k: usize, view: usize| D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: rtvs.GetCPUDescriptorHandleForHeapStart().ptr + (2 * k + view) * steps[0] as usize,
        };
        let srv = |k: usize| D3D12_GPU_DESCRIPTOR_HANDLE {
            ptr: srvs.GetGPUDescriptorHandleForHeapStart().ptr + k as u64 * u64::from(steps[1]),
        };
        let show = |k: usize, t: &Target| {
            for view in 0..2 {
                let desc = D3D12_RENDER_TARGET_VIEW_DESC {
                    Format: FORMATS[t.format][1 + view],
                    ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D,
                    ..Default::default()
                };
                device.CreateRenderTargetView(&t.resource, Some(&desc), rtv(k, view));
            }
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: FORMATS[t.format][1],
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
            };
            let at = srvs.GetCPUDescriptorHandleForHeapStart().ptr + k * steps[1] as usize;
            device.CreateShaderResourceView(&t.resource, Some(&desc), D3D12_CPU_DESCRIPTOR_HANDLE { ptr: at });
        };
        // For `garbage`: memory for anything, and a buffer over all of it.
        let mut heap: Option<ID3D12Heap> = None;
        let mut whole: Option<ID3D12Resource> = None;
        if way == "garbage" {
            device
                .CreateHeap(
                    &D3D12_HEAP_DESC {
                        SizeInBytes: HEAP,
                        Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                        ..Default::default()
                    },
                    &mut heap,
                )
                .expect("a heap for buffers and targets alike");
            let mut d = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 256).unwrap().GetDesc();
            d.Width = HEAP;
            device.CreatePlacedResource(heap.as_ref().unwrap(), 0, &d, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, None, &mut whole).unwrap();
        }
        let mut state = 0x1234_5678u32;
        let mut chance = move |below: usize| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as usize % below
        };
        let make = |chance: &mut dyn FnMut(usize) -> usize| -> Vec<Target> {
            let mut at = 0u64;
            let mut made = Vec::new();
            while made.len() < COUNT {
                let (format, size) = (chance(FORMATS.len()), SIZES[chance(SIZES.len())]);
                let d = desc(FORMATS[format][0], size);
                let mut resource: Option<ID3D12Resource> = None;
                if let Some(heap) = &heap {
                    let info = device.GetResourceAllocationInfo(0, &[d]);
                    at = at.next_multiple_of(info.Alignment);
                    if at + info.SizeInBytes > HEAP {
                        at = 0;
                    }
                    device.CreatePlacedResource(heap, at, &d, DRAWN, None, &mut resource).unwrap();
                    at += info.SizeInBytes;
                } else {
                    let own = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
                    device.CreateCommittedResource(&own, D3D12_HEAP_FLAG_NONE, &d, DRAWN, None, &mut resource).unwrap();
                }
                let t = Target { resource: resource.unwrap(), format, size };
                show(made.len(), &t);
                made.push(t);
            }
            made
        };
        let mut targets = make(&mut chance);
        let copied: Vec<ID3D12Resource> = if way == "copies" {
            let own = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
            let to = |t: &Target| {
                let mut made: Option<ID3D12Resource> = None;
                let d = desc(FORMATS[t.format][0], t.size);
                device.CreateCommittedResource(&own, D3D12_HEAP_FLAG_NONE, &d, D3D12_RESOURCE_STATE_COMMON, None, &mut made).unwrap();
                made.unwrap()
            };
            targets.iter().map(to).collect()
        } else {
            Vec::new()
        };
        let begun = std::time::Instant::now();
        let (mut frames, mut draws) = (0u64, 0u64);
        while begun.elapsed().as_secs() < asked("VICTORY_PROVOKE_SECONDS", 30) {
            let set = |list: &ID3D12GraphicsCommandList| {
                list.SetDescriptorHeaps(&[Some(srvs.clone())]);
                list.SetGraphicsRootSignature(&root);
                list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            };
            if let Some(whole) = &whole {
                // Other targets over new noise, nothing said to the card but
                // that the memory changes hands.
                let over = |list: &ID3D12GraphicsCommandList| {
                    list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING, ..Default::default() }]);
                };
                targets.clear();
                targets = make(&mut chance);
                over(&line.list);
                line.list.SetComputeRootSignature(&root);
                line.list.SetPipelineState(&noise);
                line.list.SetComputeRoot32BitConstants(0, 4, [chance(1 << 30) as u32, 0, HEAP as u32, 0].as_ptr().cast(), 0);
                line.list.SetComputeRootUnorderedAccessView(2, whole.GetGPUVirtualAddress());
                line.list.Dispatch(65535, (HEAP / 16 / 64).div_ceil(65536) as u32, 1);
                let wait = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
                line.list.ResourceBarrier(&[wait]);
                over(&line.list);
            }
            set(&line.list);
            for _ in 0..300 {
                let (k, from) = (chance(COUNT), chance(COUNT));
                if k == from {
                    continue;
                }
                let t = &targets[k];
                let barriers = way != "read";
                let source = &targets[from].resource;
                if barriers {
                    line.list.ResourceBarrier(&[transition(source, DRAWN, READ)]);
                }
                let view = if way == "cast" { chance(2) } else { 0 };
                line.list.SetPipelineState(&pipelines[t.format][view][chance(2)]);
                line.list.SetGraphicsRoot32BitConstants(0, 4, [chance(1 << 30) as u32, chance(6) as u32, 0, 0].as_ptr().cast(), 0);
                line.list.SetGraphicsRootDescriptorTable(1, srv(from));
                line.list.OMSetRenderTargets(1, Some(&rtv(k, view)), false, None);
                let (width, height) = t.size;
                line.list.RSSetViewports(&[D3D12_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]);
                line.list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 }]);
                if whole.is_none() && chance(20) == 0 {
                    line.list.ClearRenderTargetView(rtv(k, view), &[0.25, 0.5, 1.0, 0.0], None);
                }
                line.list.DrawInstanced(4, 1, 0, 0);
                draws += 1;
                if barriers {
                    line.list.ResourceBarrier(&[transition(source, READ, DRAWN)]);
                }
            }
            if let Some(other) = &mut other {
                if way == "copies" {
                    for (t, to) in targets.iter().zip(&copied) {
                        other.list.CopyResource(to, &t.resource);
                    }
                } else {
                    set(&other.list);
                    // Into the last target, which is its own.
                    let k = COUNT - 1;
                    let (width, height) = targets[k].size;
                    other.list.SetPipelineState(&pipelines[targets[k].format][0][1]);
                    other.list.OMSetRenderTargets(1, Some(&rtv(k, 0)), false, None);
                    other.list.RSSetViewports(&[D3D12_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]);
                    other.list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 }]);
                    for from in 0..k {
                        other.list.SetGraphicsRoot32BitConstants(0, 4, [chance(1 << 30) as u32, 5, 0, 0].as_ptr().cast(), 0);
                        other.list.SetGraphicsRootDescriptorTable(1, srv(from));
                        other.list.DrawInstanced(4, 1, 0, 0);
                    }
                }
            }
            line.send();
            if let Some(other) = &mut other {
                other.send();
                other.again();
            }
            line.again();
            device.GetDeviceRemovedReason().unwrap_or_else(|e| panic!("{way}: the card stopped after {frames} lists, {draws} draws: {e}"));
            frames += 1;
        }
        eprintln!("{way}: {frames} lists of up to 300 draws, {draws} draws in all, the card still answers");
    }
}
