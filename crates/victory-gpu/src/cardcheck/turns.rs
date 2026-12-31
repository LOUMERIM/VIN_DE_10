//! Two drawing queues of one program taking turns, away from the title. The
//! card stops in the title idle, not busy, always at the same plain compute
//! work of a long submission (S42 in SUSPEITAS.md): as if that work had been
//! put aside for another queue and never taken up again. The title's own work
//! goes to one drawing queue; the pictures shown at a steady rate
//! (`VICTORY_STEADY`) go to a second one of high priority, 30 times a second.
//!
//! Here a drawing queue is sent long submissions like the title's (draws to
//! compressed targets, then compute with memory of its groups, counters,
//! texture atomics and indirect work, each behind a wait), while another
//! queues ask for a turn every so often: `VICTORY_TURNS` = `high` (a drawing
//! queue of high priority; the default), `normal` (one of the same), `compute`
//! or `copy` (engines of their own), `awake` (compute without a pause, as
//! `VICTORY_CARD_AWAKE`), `none`; several at once joined by `+`.
//! `VICTORY_TURNS_EVERY_US` (1000), `VICTORY_TURNS_SECONDS` (30),
//! `VICTORY_TURNS_PIECES` (8; 6 ms a submission on the RX 580).
//! **It may hang the card.** What is said at the end: how long the long
//! submissions took, how long a turn waited (shorter than a submission: the
//! card was taken from it half way), and whether every counter came out right.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, RECT};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Interface, s};

use super::provoke::{Line, desc};
use super::{asked, buffer, build, device};
use crate::host::transition;

const SHADERS: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0)), UAV(u0), UAV(u1), DescriptorTable(UAV(u2, numDescriptors=2)), StaticSampler(s0)"
cbuffer A : register(b0) { uint seed; uint kind; uint spins; uint none; };
Texture2D<float4> t : register(t0);
SamplerState s : register(s0);
RWByteAddressBuffer counts : register(u0);
RWByteAddressBuffer places : register(u1);
RWTexture2D<uint> bits : register(u2);
RWTexture2D<uint> shown : register(u3);
groupshared uint hit[128];
uint mix(uint x) { x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16; return x; }
float part(uint x) { return (mix(x) & 0xffff) / 65535.0; }
struct V { float4 at : SV_Position; float2 uv : UV; };
[RootSignature(RS)] V vs(uint i : SV_VertexID) {
    float2 a = float2(part(seed), part(seed + 1)), b = float2(part(seed + 2), part(seed + 3));
    V v; v.uv = float2(i & 1, i >> 1); v.at = float4(lerp(a, b, v.uv) * 2 - 1, 0.5, 1); return v;
}
[RootSignature(RS)] float4 ps(V v) : SV_Target {
    float4 c = float4(part(seed + 4), part(seed + 5), part(seed + 6), 0.5);
    if (kind == 1) c.xyz += v.at.xyx / 1024;
    if (kind == 2) c = lerp(c, t.SampleLevel(s, v.uv, 0), 0.75);
    for (uint i = 0; i < spins; i++) c.x = frac(c.x * 1.7 + c.y);
    return c;
}
// Like the title's sorting of what is on the screen into tiles.
[RootSignature(RS)] [numthreads(8, 8, 1)] void tiles(uint3 id : SV_DispatchThreadID, uint3 g : SV_GroupID, uint i : SV_GroupIndex) {
    if (i == 0) hit[0] = 0;
    float4 near = t.GatherRed(s, (id.xy + 0.5) / float2(384, 216));
    if (any(near != 0)) { uint had; InterlockedOr(hit[1 + (i & 7)], 1, had); }
    if (i == 0) {
        uint at;
        counts.InterlockedAdd(0, 1, at);
        places.Store4(at % 1296 * 16, uint4(g.x | g.y << 16, seed, hit[1], at));
        counts.InterlockedAdd(4, 2);
        InterlockedOr(bits[uint2(g.x >> 3, g.y >> 2)], 1u << ((g.x & 7) + (g.y & 3) * 8));
    }
    shown[id.xy] = seed + id.x;
}
[RootSignature(RS)] [numthreads(64, 1, 1)] void long_one(uint3 id : SV_DispatchThreadID) {
    uint x = id.x;
    [loop] for (uint i = 0; i < 400000u; i++) x = x * 1664525u + 1013904223u;
    counts.Store(1024 + id.x * 4, x);
}
[RootSignature(RS)] [numthreads(64, 1, 1)] void clear(uint3 id : SV_DispatchThreadID) {
    counts.Store(1024 + (id.x & 8191) * 4, id.x + seed);
    if (id.x == 0) counts.InterlockedAdd(8, 1);
}
"#;

const SIZES: [(u32, u32); 4] = [(768, 432), (1920, 1080), (1280, 2560), (256, 256)];
const FORMATS: [DXGI_FORMAT; 3] = [DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R16G16B16A16_FLOAT];
const DRAWN: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_RENDER_TARGET;
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(
    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0 | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0,
);
/// Targets; the last is the other queue's.
const COUNT: usize = 13;
const DRAWS: usize = 60;

#[test]
#[ignore = "it may hang the card: run it by name with VICTORY_TURNS, --ignored and --nocapture"]
fn two_queues_take_turns() {
    let way = std::env::var("VICTORY_TURNS").unwrap_or_else(|_| "high".into());
    let ways: Vec<&str> = way.split('+').filter(|w| *w != "none").collect();
    let queue_of = |way: &str| match way {
        "high" => (D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0),
        "normal" => (D3D12_COMMAND_LIST_TYPE_DIRECT, 0),
        "compute" => (D3D12_COMMAND_LIST_TYPE_COMPUTE, D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0),
        "awake" => (D3D12_COMMAND_LIST_TYPE_COMPUTE, 0),
        "copy" => (D3D12_COMMAND_LIST_TYPE_COPY, D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0),
        _ => panic!("no such way: {way}"),
    };
    // Of these pieces, each draws and then compute, a submission is made.
    let pieces_each = asked("VICTORY_TURNS_PIECES", 8) as u32;
    let every = Duration::from_micros(asked("VICTORY_TURNS_EVERY_US", 1000));
    let seconds = asked("VICTORY_TURNS_SECONDS", 30);
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    // SAFETY: plain D3D12 with live objects of our own, each list used again
    // only when it has run.
    unsafe {
        let [vs, ps, tiles, clear, long_one] =
            [("vs", s!("vs_5_1")), ("ps", s!("ps_5_1")), ("tiles", s!("cs_5_1")), ("clear", s!("cs_5_1")), ("long_one", s!("cs_5_1"))]
            .map(|(e, t)| build(SHADERS, e, t, &[]));
        let code = |c: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() };
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &clear).unwrap();
        let [tiles, clear, long_one] = [&tiles, &clear, &long_one].map(|c| -> ID3D12PipelineState {
            device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: code(c),
                    ..Default::default()
                })
                .unwrap()
        });
        let pipelines = FORMATS.map(|format| -> ID3D12PipelineState {
            let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
            formats[0] = format;
            let mut blend = D3D12_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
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
        });
        let own = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let texture = |d: &D3D12_RESOURCE_DESC, state| -> ID3D12Resource {
            let mut made: Option<ID3D12Resource> = None;
            device.CreateCommittedResource(&own, D3D12_HEAP_FLAG_NONE, d, state, None, &mut made).unwrap();
            made.unwrap()
        };
        let targets: Vec<(ID3D12Resource, usize, (u32, u32))> = (0..COUNT)
            .map(|k| {
                let (format, size) = (k % FORMATS.len(), SIZES[k % SIZES.len()]);
                (texture(&desc(FORMATS[format], size), DRAWN), format, size)
            })
            .collect();
        let views = |kind, many, flags| -> ID3D12DescriptorHeap {
            device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: many, Flags: flags, NodeMask: 0 }).unwrap()
        };
        let rtvs = views(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, COUNT as u32, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let shown = views(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, COUNT as u32 + 2, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
        let steps = [D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV].map(|k| device.GetDescriptorHandleIncrementSize(k));
        let rtv = |k: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: rtvs.GetCPUDescriptorHandleForHeapStart().ptr + k * steps[0] as usize };
        let made_at = |k: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: shown.GetCPUDescriptorHandleForHeapStart().ptr + k * steps[1] as usize };
        let table = |k: usize| D3D12_GPU_DESCRIPTOR_HANDLE { ptr: shown.GetGPUDescriptorHandleForHeapStart().ptr + k as u64 * u64::from(steps[1]) };
        for (k, (t, ..)) in targets.iter().enumerate() {
            device.CreateRenderTargetView(t, None, rtv(k));
            device.CreateShaderResourceView(t, None, made_at(k));
        }
        let written = [(6, 7), (384, 216)].map(|size| {
            let mut d = desc(DXGI_FORMAT_R32_UINT, size);
            d.Flags = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
            texture(&d, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)
        });
        for (k, t) in written.iter().enumerate() {
            device.CreateUnorderedAccessView(t, None, None, made_at(COUNT + k));
        }
        let counts = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 1 << 16).unwrap();
        let places = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 1 << 16).unwrap();
        let theirs = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 1 << 16).unwrap();
        let copied = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 1 << 16).unwrap();
        let back = buffer(&device, D3D12_HEAP_TYPE_READBACK, 256).unwrap();
        let args = buffer(&device, D3D12_HEAP_TYPE_UPLOAD, 256).unwrap();
        let mut at = std::ptr::null_mut();
        args.Map(0, None, Some(&mut at)).unwrap();
        at.cast::<[u32; 3]>().write_volatile([4, 1, 1]);
        args.Unmap(0, None);
        let mut signature: Option<ID3D12CommandSignature> = None;
        let argument = D3D12_INDIRECT_ARGUMENT_DESC { Type: D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, ..Default::default() };
        device
            .CreateCommandSignature(
                &D3D12_COMMAND_SIGNATURE_DESC { ByteStride: 12, NumArgumentDescs: 1, pArgumentDescs: &argument, NodeMask: 0 },
                None,
                &mut signature,
            )
            .unwrap();
        let signature = signature.unwrap();

        let set = |list: &ID3D12GraphicsCommandList, counts: &ID3D12Resource| {
            list.SetDescriptorHeaps(&[Some(shown.clone())]);
            list.SetGraphicsRootSignature(&root);
            list.SetComputeRootSignature(&root);
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            list.SetGraphicsRootUnorderedAccessView(2, counts.GetGPUVirtualAddress());
            list.SetGraphicsRootUnorderedAccessView(3, places.GetGPUVirtualAddress());
            list.SetGraphicsRootDescriptorTable(4, table(COUNT));
            list.SetComputeRootUnorderedAccessView(2, counts.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(3, places.GetGPUVirtualAddress());
            list.SetComputeRootDescriptorTable(4, table(COUNT));
        };
        let draw = |list: &ID3D12GraphicsCommandList, k: usize, from: usize, words: [u32; 4]| {
            let (_, format, (width, height)) = targets[k];
            list.SetPipelineState(&pipelines[format]);
            list.SetGraphicsRoot32BitConstants(0, 4, words.as_ptr().cast(), 0);
            list.SetGraphicsRootDescriptorTable(1, table(from));
            list.OMSetRenderTargets(1, Some(&rtv(k)), false, None);
            list.RSSetViewports(&[D3D12_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]);
            list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 }]);
            list.DrawInstanced(4, 1, 0, 0);
        };
        let wait = |list: &ID3D12GraphicsCommandList| {
            list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() }]);
        };
        let mut state = 0x1234_5678u32;
        let mut chance = move |below: usize| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as usize % below
        };

        // The other queues' lists, one each, sent over and over.
        let mut others: Vec<Line> = Vec::new();
        for &way in &ways {
            let (kind, priority) = queue_of(way);
            let other = Line::new(&device, kind, priority);
            match way {
                "copy" => other.list.CopyBufferRegion(&copied, 0, &theirs, 0, 1 << 16),
                "compute" | "awake" => {
                    other.list.SetDescriptorHeaps(&[Some(shown.clone())]);
                    other.list.SetComputeRootSignature(&root);
                    other.list.SetComputeRootUnorderedAccessView(2, theirs.GetGPUVirtualAddress());
                    other.list.SetPipelineState(if way == "awake" { &long_one } else { &clear });
                    other.list.Dispatch(if way == "awake" { 1 } else { 512 }, 1, 1);
                }
                _ => {
                    set(&other.list, &theirs);
                    draw(&other.list, COUNT - 1, COUNT - 1, [7, 1, 0, 0]);
                    other.list.SetPipelineState(&clear);
                    other.list.Dispatch(512, 1, 1);
                }
            }
            other.list.Close().unwrap();
            others.push(other);
        }

        let mut lines: Vec<Line> = (0..3).map(|_| Line::new(&device, D3D12_COMMAND_LIST_TYPE_DIRECT, 0)).collect();
        // (One queue for all three, as the title has.)
        for k in 1..lines.len() {
            lines[k].queue = lines[0].queue.clone();
        }
        let stop = AtomicBool::new(false);
        let begun = Instant::now();
        let mut sent = 0u64;
        let turns: Vec<(u64, Duration, Duration)> = std::thread::scope(|scope| {
            struct Sent<T>(T);
            // SAFETY: device objects are free-threaded; the lists are closed.
            unsafe impl<T> Send for Sent<T> {}
            let take = |other, pause: Duration| {
                let theirs = Sent((other, &stop, &device));
                scope.spawn(move || {
                    let whole = theirs;
                    let (other, stop, device): (&mut Line, &AtomicBool, &ID3D12Device) = whole.0;
                    let (mut turns, mut waited, mut longest) = (0u64, Duration::ZERO, Duration::ZERO);
                    while !stop.load(Relaxed) {
                        let from = Instant::now();
                        other.queue.ExecuteCommandLists(&[Some(other.list.cast().unwrap())]);
                        other.sent += 1;
                        other.queue.Signal(&other.fence, other.sent).ok();
                        other.fence.SetEventOnCompletion(other.sent, HANDLE::default()).ok();
                        if device.GetDeviceRemovedReason().is_err() {
                            break;
                        }
                        let took = from.elapsed();
                        (turns, waited, longest) = (turns + 1, waited + took, longest.max(took));
                        while from.elapsed() < pause {
                            std::hint::spin_loop();
                        }
                    }
                    (turns, waited, longest)
                })
            };
            let taking: Vec<_> =
                others.iter_mut().zip(&ways).map(|(o, w)| take(o, if *w == "awake" { Duration::ZERO } else { every })).collect();
            while begun.elapsed().as_secs() < seconds {
                let line = &mut lines[(sent % 3) as usize];
                if line.sent > 0 {
                    line.again();
                }
                if let Err(e) = device.GetDeviceRemovedReason() {
                    eprintln!("{way}: THE CARD STOPPED after {sent} long submissions, {:.1} s: {e}", begun.elapsed().as_secs_f32());
                    break;
                }
                set(&line.list, &counts);
                for _ in 0..pieces_each {
                    for _ in 0..DRAWS {
                        let (k, from) = (chance(COUNT - 1), chance(COUNT - 1));
                        if k == from {
                            continue;
                        }
                        line.list.ResourceBarrier(&[transition(&targets[from].0, DRAWN, READ)]);
                        draw(&line.list, k, from, [chance(1 << 30) as u32, chance(3) as u32, 0, 0]);
                        line.list.ResourceBarrier(&[transition(&targets[from].0, READ, DRAWN)]);
                    }
                    let from = chance(COUNT - 1);
                    line.list.ResourceBarrier(&[transition(&targets[from].0, DRAWN, READ)]);
                    line.list.SetComputeRoot32BitConstants(0, 4, [chance(1 << 30) as u32, 0, 0, 0].as_ptr().cast(), 0);
                    line.list.SetComputeRootDescriptorTable(1, table(from));
                    line.list.SetPipelineState(&clear);
                    line.list.Dispatch(1, 1, 1);
                    wait(&line.list);
                    line.list.SetPipelineState(&tiles);
                    line.list.Dispatch(48, 27, 1);
                    line.list.SetPipelineState(&clear);
                    line.list.Dispatch(1, 1, 1);
                    line.list.Dispatch(129, 1, 1);
                    wait(&line.list);
                    line.list.ExecuteIndirect(&signature, 1, &args, 0, None, 0);
                    wait(&line.list);
                    line.list.ResourceBarrier(&[transition(&targets[from].0, READ, DRAWN)]);
                }
                line.send();
                sent += 1;
            }
            stop.store(true, Relaxed);
            taking.into_iter().map(|t| t.join().unwrap()).collect()
        });
        let lasted = begun.elapsed();
        for line in &mut lines {
            if line.sent > 0 {
                line.again();
            }
        }
        device.GetDeviceRemovedReason().unwrap_or_else(|e| panic!("{way}: the card stopped: {e}"));
        let line = &mut lines[0];
        line.list.ResourceBarrier(&[transition(&counts, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
        line.list.CopyBufferRegion(&back, 0, &counts, 0, 256);
        line.send();
        line.again();
        let mut at = std::ptr::null_mut();
        back.Map(0, None, Some(&mut at)).unwrap();
        let found = at.cast::<[u32; 3]>().read_volatile();
        back.Unmap(0, None);
        let pieces = sent as u32 * pieces_each;
        let wanted = [pieces.wrapping_mul(1296), pieces.wrapping_mul(2592), pieces.wrapping_mul(4)];
        eprintln!(
            "{way}: {sent} long submissions of {:.1} ms; counters {}",
            lasted.as_secs_f64() * 1000.0 / sent.max(1) as f64,
            if found == wanted { "right".into() } else { format!("WRONG: {found:?}, not {wanted:?}") }
        );
        for (way, (turns, waited, longest)) in ways.iter().zip(&turns) {
            let ms = |d: &Duration| d.as_secs_f64() * 1000.0;
            eprintln!("{way}: {turns} turns, each done after {:.2} ms, the longest {:.1}", ms(waited) / (*turns).max(1) as f64, ms(longest));
        }
        assert_eq!(found, wanted, "work was lost or done twice");
    }
}
