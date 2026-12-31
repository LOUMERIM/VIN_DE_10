//! Which depth textures the card's driver has shaders read through their
//! compression. The card stops, idle, in programs that read the title's depth
//! (S42 in docs/gtavilow/SUSPEITAS.md, 2026-12-27): of its lists' marks two of
//! two stops at the frame's start were in the two programs that reduce the
//! 768x432 depth image, whose descriptor said "compressed, and what says how
//! lies there". Direct3D has no switch for it; the driver decides by what the
//! texture is. This makes one of each kind and reads the descriptor. (A texture
//! said to be read by no shader is no way out: Direct3D removes the device at
//! the view of it.)
//!
//! What is left for the kinds that are always compressed: at the transition
//! from being drawn to being read the driver has the card open the texture
//! where it lies, so a descriptor that says "not compressed" reads the same.
//! `depth_is_read_right_without_its_compression` says whether it does, by each
//! way of states the title takes. (`D3D12_RESOLVE_MODE_DECOMPRESS` in place
//! opens nothing: 94 % of the pixels came out wrong behind it.)

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::{Interface, s};

use crate::host::transition;

/// A way of making a depth texture.
#[derive(Clone, Copy, Debug)]
enum How {
    Committed,
    Shared,
    Placed,
    /// In a heap that takes textures of every kind.
    PlacedAnywhere,
    Reserved,
    /// With this depth and stencil as the value it is cleared to.
    Cleared(f32, u8),
    /// In memory of the processor's kind, on the card.
    Custom,
}

/// The descriptor the driver makes of `view` on `texture`: whether shaders
/// read it through its compression. `None`: not a card this can read.
fn compressed(device: &ID3D12Device, texture: &ID3D12Resource, view: &D3D12_SHADER_RESOURCE_VIEW_DESC) -> Option<bool> {
    let desc = D3D12_DESCRIPTOR_HEAP_DESC {
        Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
        NumDescriptors: 1,
        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
        ..Default::default()
    };
    // SAFETY: a heap of our own; a live texture and a view its format takes.
    let at = unsafe {
        let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&desc).ok()?;
        let at = heap.GetCPUDescriptorHandleForHeapStart();
        device.CreateShaderResourceView(texture, Some(view), at);
        // (Kept: read below.)
        std::mem::forget(heap);
        at.ptr
    };
    let mut to = [0u8; 8];
    crate::host::read_into(at as *const u8, &mut to).then_some(())?;
    let mut bytes = [0u8; 32];
    crate::host::read_into(usize::from_le_bytes(to) as *const u8, &mut bytes).then_some(())?;
    let words = std::array::from_fn(|i| u32::from_le_bytes([bytes[4 * i], bytes[4 * i + 1], bytes[4 * i + 2], bytes[4 * i + 3]]));
    crate::book::of_gcn(&words).map(|(_, _, packed)| packed.is_some())
}

#[test]
#[ignore = "says how the card's driver keeps depth textures"]
fn which_depth_textures_shaders_read_compressed() {
    let Some(device) = super::device() else { return };
    let formats = [
        ("R32G8X24", DXGI_FORMAT_R32G8X24_TYPELESS, DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS),
        ("R32", DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_FLOAT),
        ("R16", DXGI_FORMAT_R16_TYPELESS, DXGI_FORMAT_R16_UNORM),
        ("R24G8", DXGI_FORMAT_R24G8_TYPELESS, DXGI_FORMAT_R24_UNORM_X8_TYPELESS),
    ];
    let kinds: [(&str, How, u16, u16, u64, u32); 19] = [
        ("eight levels", How::Committed, 8, 1, 768, 432),
        ("256x128", How::Committed, 1, 1, 256, 128),
        ("128x128", How::Committed, 1, 1, 128, 128),
        ("placed anywhere", How::PlacedAnywhere, 1, 1, 768, 432),
        ("cleared to 0", How::Cleared(0.0, 0), 1, 1, 768, 432),
        ("cleared to 1", How::Cleared(1.0, 0), 1, 1, 768, 432),
        ("cleared to 0.5", How::Cleared(0.5, 0), 1, 1, 768, 432),
        ("cleared to 0, 7", How::Cleared(0.0, 7), 1, 1, 768, 432),
        ("cleared to 0.5, 7", How::Cleared(0.5, 7), 1, 1, 768, 432),
        ("custom", How::Custom, 1, 1, 768, 432),
        ("committed", How::Committed, 1, 1, 768, 432),
        ("committed 1920x1080", How::Committed, 1, 1, 1920, 1080),
        ("committed 64x64", How::Committed, 1, 1, 64, 64),
        ("two levels", How::Committed, 2, 1, 768, 432),
        ("two layers", How::Committed, 1, 2, 768, 432),
        ("shared", How::Shared, 1, 1, 768, 432),
        ("placed", How::Placed, 1, 1, 768, 432),
        ("reserved", How::Reserved, 1, 1, 768, 432),
        ("reserved 1920x1080", How::Reserved, 1, 1, 1920, 1080),
    ];
    for (name, format, seen_as) in formats {
        let cleared_as = match format {
            DXGI_FORMAT_R32G8X24_TYPELESS => DXGI_FORMAT_D32_FLOAT_S8X24_UINT,
            DXGI_FORMAT_R32_TYPELESS => DXGI_FORMAT_D32_FLOAT,
            DXGI_FORMAT_R16_TYPELESS => DXGI_FORMAT_D16_UNORM,
            _ => DXGI_FORMAT_D24_UNORM_S8_UINT,
        };
        for (what, how, levels, layers, width, height) in kinds {
            let mut desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: width,
                Height: height,
                DepthOrArraySize: layers,
                MipLevels: levels,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL,
                ..Default::default()
            };
            let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
            let mut made: Option<ID3D12Resource> = None;
            let state = D3D12_RESOURCE_STATE_DEPTH_WRITE;
            // SAFETY: plain creations with our own out pointer.
            let ok = unsafe {
                match how {
                    How::Committed => device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made),
                    How::Shared => device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_SHARED, &desc, state, None, &mut made),
                    How::Cleared(depth, stencil) => {
                        let value = D3D12_CLEAR_VALUE {
                            Format: cleared_as,
                            Anonymous: D3D12_CLEAR_VALUE_0 {
                                DepthStencil: D3D12_DEPTH_STENCIL_VALUE { Depth: depth, Stencil: stencil },
                            },
                        };
                        device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, Some(&value), &mut made)
                    }
                    How::Custom => {
                        let heap = D3D12_HEAP_PROPERTIES {
                            Type: D3D12_HEAP_TYPE_CUSTOM,
                            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE,
                            MemoryPoolPreference: D3D12_MEMORY_POOL_L1,
                            ..Default::default()
                        };
                        device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made)
                    }
                    How::Placed | How::PlacedAnywhere => {
                        let info = device.GetResourceAllocationInfo(0, &[desc]);
                        let place = D3D12_HEAP_DESC {
                            SizeInBytes: info.SizeInBytes,
                            Properties: heap,
                            Alignment: info.Alignment,
                            Flags: if matches!(how, How::Placed) {
                                D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES
                            } else {
                                D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES
                            },
                        };
                        let mut held: Option<ID3D12Heap> = None;
                        device
                            .CreateHeap(&place, &mut held)
                            .and_then(|()| device.CreatePlacedResource(held.as_ref(), 0, &desc, state, None, &mut made))
                    }
                    How::Reserved => {
                        desc.Layout = D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE;
                        device.CreateReservedResource(&desc, state, None, &mut made)
                    }
                }
            };
            let texture = match (ok, made) {
                (Ok(()), Some(texture)) => texture,
                (e, _) => {
                    println!("{name:>9} {what:<20} not made: {e:?}");
                    continue;
                }
            };
            let view = if layers > 1 {
                D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: seen_as,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2DARRAY,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2DArray: D3D12_TEX2D_ARRAY_SRV { MipLevels: 1, ArraySize: 1, ..Default::default() },
                    },
                }
            } else {
                D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: seen_as,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                    },
                }
            };
            // SAFETY: a live device and texture; plain queries.
            let bytes = unsafe { device.GetResourceAllocationInfo(0, &[texture.GetDesc()]) }.SizeInBytes;
            match compressed(&device, &texture, &view) {
                Some(yes) => println!("{name:>9} {what:<20} {} {} KiB", if yes { "COMPRESSED" } else { "plain     " }, bytes >> 10),
                None => println!("{name:>9} {what:<20} no descriptor to read"),
            }
        }
    }
}

const SHADERS: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0, numDescriptors=3)), UAV(u0)"
cbuffer A : register(b0) { uint seed; uint mark; uint width; uint height; };
Texture2D<float> depth : register(t0);
Texture2D<uint2> stencil : register(t1);
Texture2D<float2> want : register(t2);
RWByteAddressBuffer told : register(u0);
uint mix(uint x) { x ^= x >> 16; x *= 0x7feb352d; x ^= x >> 15; x *= 0x846ca68b; x ^= x >> 16; return x; }
float part(uint x) { return (mix(x) & 0xffff) / 65535.0; }
[RootSignature(RS)] float4 vs(uint i : SV_VertexID) : SV_Position {
    float2 a = float2(part(seed), part(seed + 1)), b = float2(part(seed + 2), part(seed + 3));
    float z = part(seed + 4), slope = seed & 1 ? part(seed + 5 + i) * 0.2 : 0;
    return float4(lerp(a, b, float2(i & 1, i >> 1)) * 2 - 1, saturate(z * 0.8 + slope), 1);
}
[RootSignature(RS)] float2 ps(float4 at : SV_Position) : SV_Target { return float2(at.z, mark); }
[RootSignature(RS)] [numthreads(8, 8, 1)] void look(uint3 at : SV_DispatchThreadID) {
    if (at.x >= width || at.y >= height) return;
    float2 w = want[at.xy];
    float off = abs(depth[at.xy] - w.x);
    if (!(off <= 1e-6)) told.InterlockedAdd(0, 1);
    if (stencil[at.xy].y != uint(w.y)) told.InterlockedAdd(4, 1);
    told.InterlockedAdd(8, 1);
}
"#;

/// Has the descriptor at `at` of a heap shaders read say that its texture is
/// not compressed. Whether it said so before.
fn say_plain(at: usize) -> bool {
    let mut to = [0u8; 16];
    if !crate::host::read_into(at as *const u8, &mut to) {
        return false;
    }
    let mut was = false;
    // (Both sides the driver keeps of it.)
    for to in [&to[..8], &to[8..]] {
        let to = usize::from_le_bytes(to.try_into().unwrap());
        let mut words = [0u8; 32];
        if to <= 1 << 16 || !crate::host::read_into(to as *const u8, &mut words) {
            continue;
        }
        let word = u32::from_le_bytes(words[24..28].try_into().unwrap());
        was |= word >> 21 & 1 != 0;
        // SAFETY: the driver's memory of a live descriptor of ours, read just
        // now; nothing else writes it.
        unsafe {
            ((to + 24) as *mut u32).write_volatile(word & !(1 << 21));
            ((to + 28) as *mut u32).write_volatile(0);
        }
    }
    was
}

#[test]
#[ignore = "a check of the card itself: run it by name with --ignored --nocapture"]
fn depth_is_read_right_without_its_compression() {
    let Some(device) = super::device() else { return };
    let (width, height) = (768u32, 432u32);
    let loops = super::asked("VICTORY_DEPTH_LOOPS", 60) as u32;
    // SAFETY: plain D3D12 work with valid descriptions; every object outlives
    // the lists run below, each of which is waited for.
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
        let [vs, ps, cs] = [("vs", s!("vs_5_1")), ("ps", s!("ps_5_1")), ("look", s!("cs_5_1"))]
            .map(|(e, t)| super::build(SHADERS, e, t, &[]));
        let code = |code: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() };
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &cs).unwrap();
        let look: ID3D12PipelineState = device
            .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: code(&cs),
                ..Default::default()
            })
            .unwrap();
        let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
        formats[0] = DXGI_FORMAT_R32G32_FLOAT;
        let mut blend = D3D12_BLEND_DESC::default();
        blend.RenderTarget[0].RenderTargetWriteMask = 15;
        let face = D3D12_DEPTH_STENCILOP_DESC {
            StencilFailOp: D3D12_STENCIL_OP_KEEP,
            StencilDepthFailOp: D3D12_STENCIL_OP_KEEP,
            StencilPassOp: D3D12_STENCIL_OP_REPLACE,
            StencilFunc: D3D12_COMPARISON_FUNC_ALWAYS,
        };
        let draw: ID3D12PipelineState = device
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
                DepthStencilState: D3D12_DEPTH_STENCIL_DESC {
                    DepthEnable: true.into(),
                    DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ALL,
                    DepthFunc: D3D12_COMPARISON_FUNC_GREATER,
                    StencilEnable: true.into(),
                    StencilReadMask: 0xff,
                    StencilWriteMask: 0xff,
                    FrontFace: face,
                    BackFace: face,
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: formats,
                DSVFormat: DXGI_FORMAT_D32_FLOAT_S8X24_UINT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            })
            .unwrap();
        let texture = |format, flags, state| {
            let mut made: Option<ID3D12Resource> = None;
            device
                .CreateCommittedResource(
                    &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                    D3D12_HEAP_FLAG_NONE,
                    &D3D12_RESOURCE_DESC {
                        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                        Width: width.into(),
                        Height: height,
                        DepthOrArraySize: 1,
                        MipLevels: 1,
                        Format: format,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Flags: flags,
                        ..Default::default()
                    },
                    state,
                    None,
                    &mut made,
                )
                .unwrap();
            made.unwrap()
        };
        let depth = texture(
            DXGI_FORMAT_R32G8X24_TYPELESS,
            D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL,
            D3D12_RESOURCE_STATE_DEPTH_WRITE,
        );
        // (Never compressed itself: what the depth is held against.)
        let want = texture(
            DXGI_FORMAT_R32G32_FLOAT,
            D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
        );
        let heap = |kind, count, flags| -> ID3D12DescriptorHeap {
            device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: count, Flags: flags, NodeMask: 0 })
                .unwrap()
        };
        let rtv = heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, 1, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let dsv = heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let views = heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 6, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
        let (rtv_at, dsv_at) = (rtv.GetCPUDescriptorHandleForHeapStart(), dsv.GetCPUDescriptorHandleForHeapStart());
        device.CreateRenderTargetView(&want, None, rtv_at);
        device.CreateDepthStencilView(
            &depth,
            Some(&D3D12_DEPTH_STENCIL_VIEW_DESC {
                Format: DXGI_FORMAT_D32_FLOAT_S8X24_UINT,
                ViewDimension: D3D12_DSV_DIMENSION_TEXTURE2D,
                ..Default::default()
            }),
            dsv_at,
        );
        let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
        let seen = |format, plane| D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, PlaneSlice: plane, ..Default::default() },
            },
        };
        // Three views as the driver makes them, then the same said to be plain.
        for table in 0..2 {
            let at = |k: usize| D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: views.GetCPUDescriptorHandleForHeapStart().ptr + (table * 3 + k) * step,
            };
            device.CreateShaderResourceView(&depth, Some(&seen(DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS, 0)), at(0));
            device.CreateShaderResourceView(&depth, Some(&seen(DXGI_FORMAT_X32_TYPELESS_G8X24_UINT, 1)), at(1));
            device.CreateShaderResourceView(&want, None, at(2));
            if table == 1 {
                println!("compressed before: depth {}, stencil {}", say_plain(at(0).ptr), say_plain(at(1).ptr));
            }
        }
        let told = super::buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 256).unwrap();
        let zeros = super::buffer(&device, D3D12_HEAP_TYPE_UPLOAD, 256).unwrap();
        let back = super::buffer(&device, D3D12_HEAP_TYPE_READBACK, 256).unwrap();
        let mut times: Option<ID3D12QueryHeap> = None;
        device
            .CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 4, NodeMask: 0 },
                &mut times,
            )
            .unwrap();
        let times = times.unwrap();
        let per_us = queue.GetTimestampFrequency().unwrap() as f64 / 1e6;
        let (uav, copied) = (D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_DEST);
        let (drawn, read) = (D3D12_RESOURCE_STATE_DEPTH_WRITE, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
        // The states the title moves its depth through before it reads it.
        let tested = D3D12_RESOURCE_STATE_DEPTH_READ;
        let all = read | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        let both = all | tested;
        let pixel = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        let source = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let mut value = 0u64;
        let ways: [(&str, &[D3D12_RESOURCE_STATES], usize); 12] = [
            ("as the driver has it", &[read], 0usize),
            ("plain: compute", &[read], 1),
            ("plain: all shaders", &[all], 1),
            ("plain: all, tested", &[both], 1),
            ("plain: tested, all", &[tested, all], 1),
            ("plain: tested, both", &[tested, both], 1),
            ("plain: all, both", &[all, both], 1),
            ("plain: pixel, compute", &[pixel, read], 1),
            ("plain: copied, all", &[source, all], 1),
            ("plain: copied, tested", &[source, tested, both], 1),
            ("one call: copied, all", &[source, all], 1),
            ("one call: copied, both", &[source, both], 1),
        ];
        for (way, path, table) in ways {
            let (mut wrong, mut us) = ([0u64; 3], [0f64; 2]);
            for turn in 0..loops {
                allocator.Reset().unwrap();
                list.Reset(&allocator, None).unwrap();
                list.ResourceBarrier(&[transition(&told, uav, copied)]);
                list.CopyBufferRegion(&told, 0, &zeros, 0, 16);
                list.ResourceBarrier(&[transition(&told, copied, uav)]);
                list.SetDescriptorHeaps(&[Some(views.clone())]);
                let area = RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 };
                list.RSSetViewports(&[D3D12_VIEWPORT { Width: width as f32, Height: height as f32, MaxDepth: 1.0, ..Default::default() }]);
                list.RSSetScissorRects(&[area]);
                list.OMSetRenderTargets(1, Some(&rtv_at), false, Some(&dsv_at));
                // (Every other turn draws on over what was read.)
                if turn % 2 == 0 {
                    list.ClearRenderTargetView(rtv_at, &[0.0; 4], None);
                    list.ClearDepthStencilView(dsv_at, D3D12_CLEAR_FLAG_DEPTH | D3D12_CLEAR_FLAG_STENCIL, 0.0, 0, None);
                }
                list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
                list.SetGraphicsRootSignature(&root);
                list.SetPipelineState(&draw);
                for k in 0..200u32 {
                    let mark = (turn * 200 + k) & 0xff;
                    list.SetGraphicsRoot32BitConstants(0, 2, [(turn * 7919 + k) * 16 + (k & 1), mark].as_ptr().cast(), 0);
                    list.OMSetStencilRef(mark);
                    list.DrawInstanced(4, 1, 0, 0);
                }
                list.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0);
                let mut now = drawn;
                let mut turns = Vec::new();
                for &next in path {
                    turns.push(transition(&depth, now, next));
                    now = next;
                }
                if way.starts_with("one call") {
                    list.ResourceBarrier(&turns);
                } else {
                    turns.iter().for_each(|t| list.ResourceBarrier(std::slice::from_ref(t)));
                }
                list.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 1);
                list.ResourceBarrier(&[transition(&want, D3D12_RESOURCE_STATE_RENDER_TARGET, read)]);
                list.SetComputeRootSignature(&root);
                list.SetPipelineState(&look);
                list.SetComputeRoot32BitConstants(0, 4, [0, 0, width, height].as_ptr().cast(), 0);
                list.SetComputeRootDescriptorTable(
                    1,
                    D3D12_GPU_DESCRIPTOR_HANDLE {
                        ptr: views.GetGPUDescriptorHandleForHeapStart().ptr + (table * 3 * step) as u64,
                    },
                );
                list.SetComputeRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
                list.Dispatch(width.div_ceil(8), height.div_ceil(8), 1);
                list.EndQuery(&times, D3D12_QUERY_TYPE_TIMESTAMP, 2);
                list.ResourceBarrier(&[
                    transition(&want, read, D3D12_RESOURCE_STATE_RENDER_TARGET),
                    transition(&depth, now, drawn),
                    transition(&told, uav, D3D12_RESOURCE_STATE_COPY_SOURCE),
                ]);
                list.CopyBufferRegion(&back, 0, &told, 0, 16);
                list.ResolveQueryData(&times, D3D12_QUERY_TYPE_TIMESTAMP, 0, 3, &back, 64);
                list.ResourceBarrier(&[transition(&told, D3D12_RESOURCE_STATE_COPY_SOURCE, uav)]);
                list.Close().unwrap();
                queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
                value += 1;
                queue.Signal(&fence, value).unwrap();
                fence.SetEventOnCompletion(value, event).unwrap();
                if WaitForSingleObject(event, 5000).0 != 0 {
                    println!("{way}: the card gave no answer at turn {turn}");
                    return;
                }
                let mut at = std::ptr::null_mut();
                back.Map(0, None, Some(&mut at)).unwrap();
                let words = std::slice::from_raw_parts(at.cast::<u32>(), 64);
                (0..3).for_each(|k| wrong[k] += u64::from(words[k]));
                let when = std::slice::from_raw_parts(at.cast::<u64>().add(8), 3);
                us[0] += when[1].wrapping_sub(when[0]) as f64 / per_us;
                us[1] += when[2].wrapping_sub(when[1]) as f64 / per_us;
                back.Unmap(0, None);
            }
            println!(
                "{way:<22} depth wrong {} stencil wrong {} of {} pixels; until it may be read {:.1} us, read {:.1} us",
                wrong[0],
                wrong[1],
                wrong[2],
                us[0] / f64::from(loops),
                us[1] / f64::from(loops)
            );
        }
        device.GetDeviceRemovedReason().unwrap();
    }
}
