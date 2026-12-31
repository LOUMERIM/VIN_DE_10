//! Whether the card's memory gives back what was written in it, away from the
//! title: most of it is filled by a shader with words made from their own
//! address, read back by another, and every word that differs is told:
//! `cargo test -p victory-gpu --lib cardcheck -- --ignored --nocapture`
//! (`VICTORY_CARD_CHECK_MB`, 6,144 by default; `VICTORY_CARD_CHECK_PASSES`,
//! 24; `VICTORY_CARD_CHECK_OUT`: a folder for the differing pixels). Written
//! on 2026-12-24, when every run from one second on had dots of any colour and
//! black squares in its picture, whatever ran: the memory was right, and 0.29 %
//! of the pixels drawn were not, all of them in the 8 of every 64 tiles of 8x8
//! pixels that one of the card's eight render backends draws.

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::{Interface, PCSTR, s};

#[cfg(feature = "diagnostics")]
mod depth;
mod provoke;
mod turns;
mod watch;

const BLOCK: u64 = 256 << 20;
/// Differing words told of each look, at most.
const TOLD: u32 = 65536;

const SHADERS: &str = r#"
#ifdef PICTURES
#define RS "RootConstants(num32BitConstants=8, b0), DescriptorTable(SRV(t0)), UAV(u1)"
cbuffer A : register(b0) { uint seed; uint block; uint2 none; uint4 mask; };
RWByteAddressBuffer told : register(u1);
Texture2D<uint4> t : register(t0);
uint mix(uint x) { x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16; return x; }
// Of every three tiles one is flat, one a slope and one noise: what the
// card keeps compressed and what it cannot.
uint4 want(uint2 p) {
    uint tile = mix((p.y / 24) * 977 + p.x / 24 + seed);
    uint4 x = uint4(tile, tile >> 7, tile >> 13, tile >> 21);
    if (tile % 3 == 1) x += uint4(p.x, p.y, p.x + p.y, p.x);
    if (tile % 3 == 2) x = uint4(mix(p.y * 4099 + p.x + seed), mix(p.y * 8209 + p.x), mix(p.x * 4111 + p.y), mix(p.x + p.y * 131 + seed));
    return x & mask;
}
[RootSignature(RS)]
float4 vs(uint i : SV_VertexID) : SV_Position { return float4(i == 1 ? 3 : -1, i == 2 ? 3 : -1, 0.5, 1); }
[RootSignature(RS)]
uint4 ps(float4 p : SV_Position) : SV_Target { return want(uint2(p.xy)); }
[RootSignature(RS)] [numthreads(8, 8, 1)]
void look(uint3 id : SV_DispatchThreadID) {
    uint2 size;
    t.GetDimensions(size.x, size.y);
    if (any(id.xy >= size)) return;
    uint4 got = t.Load(int3(id.xy, 0)) & mask, w = want(id.xy);
    if (any(got != w)) {
        uint n, k = got.x != w.x ? 0 : got.y != w.y ? 1 : got.z != w.z ? 2 : 3;
        told.InterlockedAdd(0, 1, n);
        if (n < TOLD) told.Store4(16 + n * 16, uint4(block, id.y << 16 | id.x, got[k], w[k]));
    }
}
#else
#define RS "RootConstants(num32BitConstants=2, b0), UAV(u0), UAV(u1)"
cbuffer A : register(b0) { uint seed; uint block; };
RWByteAddressBuffer u : register(u0);
RWByteAddressBuffer told : register(u1);
uint word(uint at) {
    uint x = at ^ seed;
    x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16;
    return x;
}
uint4 words(uint at) { return uint4(word(at), word(at + 4), word(at + 8), word(at + 12)); }
[RootSignature(RS)] [numthreads(64, 1, 1)]
void fill(uint i : SV_GroupIndex, uint3 id : SV_GroupID) {
    uint at = (id.y * 1024 + id.x) * 1024 + i * 16;
    u.Store4(at, words(at));
}
[RootSignature(RS)] [numthreads(64, 1, 1)]
void check(uint i : SV_GroupIndex, uint3 id : SV_GroupID) {
    uint at = (id.y * 1024 + id.x) * 1024 + i * 16;
    uint4 got = u.Load4(at), want = words(at);
    for (uint k = 0; k < 4; k++) {
        if (got[k] != want[k]) {
            uint n;
            told.InterlockedAdd(0, 1, n);
            if (n < TOLD) told.Store4(16 + n * 16, uint4(block, at + k * 4, got[k], want[k]));
        }
    }
}
#endif
"#;

fn compile(entry: &str, target: PCSTR, pictures: bool) -> Vec<u8> {
    let most = std::ffi::CString::new(TOLD.to_string()).unwrap();
    let told = D3D_SHADER_MACRO { Name: s!("TOLD"), Definition: PCSTR(most.as_ptr().cast()) };
    let which = D3D_SHADER_MACRO { Name: s!("PICTURES"), Definition: s!("1") };
    let names = [told, which];
    build(SHADERS, entry, target, &names[..if pictures { 2 } else { 1 }])
}

/// `entry` of `source` compiled for `target`, with the names in `defined`.
fn build(source: &str, entry: &str, target: PCSTR, defined: &[D3D_SHADER_MACRO]) -> Vec<u8> {
    let entry = std::ffi::CString::new(entry).unwrap();
    let defines = [defined, &[D3D_SHADER_MACRO::default()]].concat();
    let (mut code, mut said): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
    // SAFETY: the source, the names and the definitions outlive the call; the
    // blobs are read whole.
    unsafe {
        let blob = |b: ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()).to_vec();
        let done = D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            s!("cardcheck"),
            Some(defines.as_ptr()),
            None,
            PCSTR(entry.as_ptr().cast()),
            target,
            0,
            0,
            &mut code,
            Some(&mut said),
        );
        if let Err(e) = done {
            panic!("{e}: {}", said.map_or(String::new(), |b| String::from_utf8_lossy(&blob(b)).into_owned()));
        }
        blob(code.unwrap())
    }
}

/// The card, or the software adapter with `VICTORY_CARD_CHECK_WARP=1` (what
/// the checks themselves are checked with: it differs nowhere).
fn device() -> Option<ID3D12Device> {
    if asked("VICTORY_CARD_CHECK_WARP", 0) == 0 {
        return Some(crate::host::host()?.device.cast().unwrap());
    }
    let mut made = None;
    // SAFETY: a live adapter.
    unsafe { D3D12CreateDevice(&crate::host::warp_adapter().ok()?, D3D_FEATURE_LEVEL_12_0, &mut made).ok()? };
    made
}

/// A buffer of `bytes`: written by shaders (default heap), filled by the
/// processor (upload) or read by it (readback).
fn buffer(device: &ID3D12Device, kind: D3D12_HEAP_TYPE, bytes: u64) -> Option<ID3D12Resource> {
    let (flags, state) = match kind {
        D3D12_HEAP_TYPE_DEFAULT => (D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
        D3D12_HEAP_TYPE_UPLOAD => (D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_GENERIC_READ),
        _ => (D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST),
    };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a valid description of a buffer.
    unsafe {
        device
            .CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: bytes,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                },
                state,
                None,
                &mut made,
            )
            .ok()?;
    }
    made
}

fn asked(name: &str, unset: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(unset)
}

#[test]
#[ignore = "a check of the card itself, with most of its memory: run it by name with --ignored --nocapture"]
fn the_cards_memory_gives_back_what_was_written() {
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    // SAFETY: plain D3D12 object creation with valid descriptions; the
    // objects outlive every list recorded and run below.
    unsafe {
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
            .unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
        let list: ID3D12GraphicsCommandList =
            device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).unwrap();
        list.Close().unwrap();
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();

        let codes = ["fill", "check"].map(|entry| compile(entry, s!("cs_5_1"), false));
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &codes[0]).unwrap();
        let [fill, check] = codes.each_ref().map(|code| {
            device
                .CreateComputePipelineState::<ID3D12PipelineState>(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
                .unwrap()
        });
        let blocks: Vec<ID3D12Resource> =
            (0..(asked("VICTORY_CARD_CHECK_MB", 6144) << 20) / BLOCK).map_while(|_| buffer(&device, D3D12_HEAP_TYPE_DEFAULT, BLOCK)).collect();
        let told_bytes = 16 + u64::from(TOLD) * 16;
        let told = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, told_bytes).unwrap();
        // (New buffers hold zeros.)
        let zeros = buffer(&device, D3D12_HEAP_TYPE_UPLOAD, 16).unwrap();
        let back = buffer(&device, D3D12_HEAP_TYPE_READBACK, told_bytes).unwrap();
        let mut submitted = 0u64;
        // Fills every block with `seed`'s words or looks at them: how many
        // words differed, and the first of those.
        let mut run = |write: bool, seed: u32| -> (u32, Vec<[u32; 4]>) {
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
            let (written, copied) = (D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_DEST);
            list.ResourceBarrier(&[crate::host::transition(&told, written, copied)]);
            list.CopyBufferRegion(&told, 0, &zeros, 0, 16);
            list.ResourceBarrier(&[crate::host::transition(&told, copied, written)]);
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(if write { &fill } else { &check });
            list.SetComputeRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
            for (k, block) in blocks.iter().enumerate() {
                list.SetComputeRoot32BitConstant(0, seed ^ (k as u32) << 28, 0);
                list.SetComputeRoot32BitConstant(0, k as u32, 1);
                list.SetComputeRootUnorderedAccessView(1, block.GetGPUVirtualAddress());
                list.Dispatch(1024, (BLOCK >> 20) as u32, 1);
            }
            let from = D3D12_RESOURCE_STATE_COPY_SOURCE;
            list.ResourceBarrier(&[crate::host::transition(&told, written, from)]);
            list.CopyBufferRegion(&back, 0, &told, 0, told_bytes);
            list.ResourceBarrier(&[crate::host::transition(&told, from, written)]);
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            submitted += 1;
            queue.Signal(&fence, submitted).unwrap();
            fence.SetEventOnCompletion(submitted, event).unwrap();
            WaitForSingleObject(event, INFINITE);
            device.GetDeviceRemovedReason().unwrap();
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let words = std::slice::from_raw_parts(data.cast::<[u32; 4]>(), 1 + TOLD as usize);
            let count = words[0][0];
            let first = words[1..=(count.min(TOLD) as usize)].to_vec();
            back.Unmap(0, None);
            (count, first)
        };
        eprintln!("{} blocks of {} MB", blocks.len(), BLOCK >> 20);
        let mut all = 0u64;
        for pass in 0..asked("VICTORY_CARD_CHECK_PASSES", 24) as u32 {
            let seed = pass.wrapping_mul(0x9E37_79B9) & 0x0FFF_FFFC;
            run(true, seed);
            let (once, first) = run(false, seed);
            let (again, second) = run(false, seed);
            all += u64::from(once) + u64::from(again);
            if once + again > 0 {
                let kept = first.iter().filter(|w| second.contains(w)).take(4096).count();
                eprintln!("pass {pass}: {once} words differ, {again} at the second look, {kept} the same");
                for [block, at, got, want] in first.iter().take(12) {
                    eprintln!("  block {block:2} at {at:#010x}: {got:08x} for {want:08x}, bits {:08x}", got ^ want);
                }
            }
        }
        eprintln!("{all} words differed in all");
        assert_eq!(all, 0, "the card's memory does not give back what was written");
    }
}

/// The same of pictures: patterns drawn into render targets of several
/// formats (flat, sloping and noisy tiles: what the card keeps compressed
/// and what it cannot), read back by a compute shader pixel by pixel.
#[test]
#[ignore = "a check of the card itself: run it by name with --ignored --nocapture"]
fn the_cards_render_targets_hold_what_was_drawn() {
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    const FORMATS: [(DXGI_FORMAT, [u32; 4], &str); 6] = [
        (DXGI_FORMAT_R8G8B8A8_UINT, [0xff; 4], "rgba8"),
        (DXGI_FORMAT_R16G16B16A16_UINT, [0xffff; 4], "rgba16"),
        (DXGI_FORMAT_R10G10B10A2_UINT, [0x3ff, 0x3ff, 0x3ff, 3], "rgb10a2"),
        (DXGI_FORMAT_R32_UINT, [u32::MAX, 0, 0, 0], "r32"),
        (DXGI_FORMAT_R16G16_UINT, [0xffff, 0xffff, 0, 0], "rg16"),
        (DXGI_FORMAT_R8_UINT, [0xff, 0, 0, 0], "r8"),
    ];
    const SIZES: [(u64, u32); 3] = [(1920, 1080), (768, 432), (2048, 2048)];
    /// Targets of each format and size: together ~1.8 GB.
    const EACH: usize = 10;
    // SAFETY: plain D3D12 object creation with valid descriptions; the
    // objects outlive every list recorded and run below.
    unsafe {
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
            .unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
        let list: ID3D12GraphicsCommandList =
            device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).unwrap();
        list.Close().unwrap();
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let event = CreateEventW(None, false, false, None).unwrap();
        let [vs, ps, cs] =
            [("vs", s!("vs_5_1")), ("ps", s!("ps_5_1")), ("look", s!("cs_5_1"))].map(|(e, t)| compile(e, t, true));
        let code = |code: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() };
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &cs).unwrap();
        let look: ID3D12PipelineState = device
            .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: code(&cs),
                ..Default::default()
            })
            .unwrap();
        let draws = FORMATS.map(|(format, ..)| {
            let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
            formats[0] = format;
            let mut blend = D3D12_BLEND_DESC::default();
            blend.RenderTarget[0].RenderTargetWriteMask = 15;
            device
                .CreateGraphicsPipelineState::<ID3D12PipelineState>(&D3D12_GRAPHICS_PIPELINE_STATE_DESC {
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
        let count = (FORMATS.len() * SIZES.len() * EACH) as u32;
        let heap = |kind, flags| -> ID3D12DescriptorHeap {
            device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: count, Flags: flags, NodeMask: 0 })
                .unwrap()
        };
        let rtvs = heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let srvs = heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
        let step = [D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV]
            .map(|k| device.GetDescriptorHandleIncrementSize(k));
        let rtv = |k: usize| D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: rtvs.GetCPUDescriptorHandleForHeapStart().ptr + k * step[0] as usize,
        };
        let mut targets = Vec::new();
        // `VICTORY_CARD_CHECK_KIND`: `uav` (shaders may write them too) or
        // `shared` (more queues at once): kinds this card keeps without
        // colour compression.
        let besides = match std::env::var("VICTORY_CARD_CHECK_KIND").as_deref() {
            Ok("uav") => D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            Ok("shared") => D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS,
            _ => D3D12_RESOURCE_FLAG_NONE,
        };
        for (f, &(format, ..)) in FORMATS.iter().enumerate() {
            for (width, height) in SIZES.into_iter().flat_map(|s| [s; EACH]) {
                let mut made: Option<ID3D12Resource> = None;
                device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                        D3D12_HEAP_FLAG_NONE,
                        &D3D12_RESOURCE_DESC {
                            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                            Width: width,
                            Height: height,
                            DepthOrArraySize: 1,
                            MipLevels: 1,
                            Format: format,
                            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                            Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | besides,
                            ..Default::default()
                        },
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                        None,
                        &mut made,
                    )
                    .unwrap();
                let k = targets.len();
                device.CreateRenderTargetView(made.as_ref(), None, rtv(k));
                device.CreateShaderResourceView(
                    made.as_ref(),
                    None,
                    D3D12_CPU_DESCRIPTOR_HANDLE {
                        ptr: srvs.GetCPUDescriptorHandleForHeapStart().ptr + k * step[1] as usize,
                    },
                );
                targets.push((made.unwrap(), f, width as u32, height));
            }
        }
        let told_bytes = 16 + u64::from(TOLD) * 16;
        let told = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, told_bytes).unwrap();
        // (New buffers hold zeros.)
        let zeros = buffer(&device, D3D12_HEAP_TYPE_UPLOAD, 16).unwrap();
        let back = buffer(&device, D3D12_HEAP_TYPE_READBACK, told_bytes).unwrap();
        let (drawn, read) = (D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
        let (uav, copied) = (D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_DEST);
        let passes = asked("VICTORY_CARD_CHECK_PASSES", 24) as u32;
        eprintln!("{} targets, {passes} passes", targets.len());
        let mut all = 0u64;
        for pass in 0..passes {
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
            list.ResourceBarrier(&[crate::host::transition(&told, uav, copied)]);
            list.CopyBufferRegion(&told, 0, &zeros, 0, 16);
            list.ResourceBarrier(&[crate::host::transition(&told, copied, uav)]);
            list.SetDescriptorHeaps(&[Some(srvs.clone())]);
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let constants = |k: usize, f: usize| {
                let m = FORMATS[f].1;
                [pass.wrapping_mul(0x9E37_79B9).wrapping_add(k as u32 * 7919), k as u32, 0, 0, m[0], m[1], m[2], m[3]]
            };
            list.SetGraphicsRootSignature(&root);
            for (k, &(_, f, width, height)) in targets.iter().enumerate() {
                list.SetPipelineState(&draws[f]);
                list.SetGraphicsRoot32BitConstants(0, 8, constants(k, f).as_ptr().cast(), 0);
                list.SetGraphicsRootDescriptorTable(1, srvs.GetGPUDescriptorHandleForHeapStart());
                list.SetGraphicsRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
                list.ClearRenderTargetView(rtv(k), &[0.0; 4], None);
                list.OMSetRenderTargets(1, Some(&rtv(k)), false, None);
                list.RSSetViewports(&[D3D12_VIEWPORT {
                    Width: width as f32,
                    Height: height as f32,
                    MaxDepth: 1.0,
                    ..Default::default()
                }]);
                list.RSSetScissorRects(&[windows::Win32::Foundation::RECT {
                    left: 0,
                    top: 0,
                    right: width as i32,
                    bottom: height as i32,
                }]);
                list.DrawInstanced(3, 1, 0, 0);
            }
            let moves = |from, to| -> Vec<_> { targets.iter().map(|t| crate::host::transition(&t.0, from, to)).collect() };
            list.ResourceBarrier(&moves(drawn, read));
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&look);
            list.SetComputeRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
            // (Another target looked at first each pass, for all to be told of.)
            let turn = pass as usize * 37 % targets.len();
            for (k, &(_, f, width, height)) in targets.iter().enumerate().cycle().skip(turn).take(targets.len()) {
                list.SetComputeRoot32BitConstants(0, 8, constants(k, f).as_ptr().cast(), 0);
                let table = srvs.GetGPUDescriptorHandleForHeapStart().ptr + k as u64 * u64::from(step[1]);
                list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: table });
                list.Dispatch(width.div_ceil(8), height.div_ceil(8), 1);
            }
            list.ResourceBarrier(&moves(read, drawn));
            let from = D3D12_RESOURCE_STATE_COPY_SOURCE;
            list.ResourceBarrier(&[crate::host::transition(&told, uav, from)]);
            list.CopyBufferRegion(&back, 0, &told, 0, told_bytes);
            list.ResourceBarrier(&[crate::host::transition(&told, from, uav)]);
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            queue.Signal(&fence, u64::from(pass) + 1).unwrap();
            fence.SetEventOnCompletion(u64::from(pass) + 1, event).unwrap();
            WaitForSingleObject(event, INFINITE);
            device.GetDeviceRemovedReason().unwrap();
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let words = std::slice::from_raw_parts(data.cast::<[u32; 4]>(), 1 + TOLD as usize);
            let wrong = words[0][0];
            all += u64::from(wrong);
            if wrong > 0 {
                let first = &words[1..=wrong.min(TOLD) as usize];
                if let Some(to) = std::env::var_os("VICTORY_CARD_CHECK_OUT") {
                    let bytes = std::slice::from_raw_parts(first.as_ptr().cast::<u8>(), size_of_val(first));
                    std::fs::write(std::path::Path::new(&to).join(format!("pass{pass}.bin")), bytes).unwrap();
                }
                let mut by = std::collections::BTreeMap::<(&str, u32, u32), u32>::new();
                for w in first {
                    let (_, f, width, height) = &targets[w[0] as usize];
                    *by.entry((FORMATS[*f].2, *width, *height)).or_default() += 1;
                }
                eprintln!("pass {pass}: {wrong} pixels differ: {by:?}");
                for [k, at, got, want] in first.iter().take(16) {
                    let (_, f, width, _) = &targets[*k as usize];
                    let (x, y) = (at & 0xffff, at >> 16);
                    eprintln!("  {:<8} {width:4} target {k:3} at {x:4},{y:4}: {got:08x} for {want:08x}, bits {:08x}", FORMATS[*f].2, got ^ want);
                }
            }
            back.Unmap(0, None);
        }
        eprintln!("{all} pixels differed in all");
        assert_eq!(all, 0, "the card's render targets do not hold what was drawn");
    }
}

/// Has Windows restart the video driver: one group of a shader that never
/// ends, until the system gives up on the card (2 s, or the registry's
/// `TdrDelay`) and starts it anew. The restart Windows' own shortcut makes
/// (scripts/card-restart.ps1) leaves the card's colour compression as broken
/// as it was; this one resets the card itself. Everything that draws at that
/// moment loses its device, so never beside the title.
#[test]
#[ignore = "it hangs the card on purpose, for Windows to restart the driver: run it by name with --ignored --nocapture"]
fn the_driver_starts_anew() {
    const SPIN: &str = r#"
globallycoherent RWByteAddressBuffer u : register(u0);
[RootSignature("UAV(u0)")] [numthreads(1, 1, 1)]
void spin() { uint n = 0; while (u.Load(0) == 0) n++; u.Store(4, n); }
"#;
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    // SAFETY: plain D3D12 with objects that outlive what is sent; the device
    // is lost at the end, as meant.
    unsafe {
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
        let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None).unwrap();
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        let code = build(SPIN, "spin", s!("cs_5_1"), &[]);
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &code).unwrap();
        let pso: ID3D12PipelineState = device
            .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })
            .unwrap();
        // (New buffers hold zeros.)
        let words = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 256).unwrap();
        list.SetComputeRootSignature(&root);
        list.SetPipelineState(&pso);
        list.SetComputeRootUnorderedAccessView(0, words.GetGPUVirtualAddress());
        list.Dispatch(1, 1, 1);
        list.Close().unwrap();
        let begun = std::time::Instant::now();
        queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
        queue.Signal(&fence, 1).unwrap();
        // (A device that is gone completes its fences with the last number.)
        while device.GetDeviceRemovedReason().is_ok() && begun.elapsed().as_secs() < 60 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        eprintln!("after {:.1} s: {:?}", begun.elapsed().as_secs_f32(), device.GetDeviceRemovedReason());
    }
}
