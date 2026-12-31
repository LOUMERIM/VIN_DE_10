//! What one call of a held mesh run asks of the card, part by part: its
//! dispatch, given by the list or by a record in memory, empty or not; its
//! draw, the same way; and many records in one execution, with nothing else
//! in each, a root constant, or all that a held call binds anew (a constant
//! buffer, its slice of the output, a constant). Ignored by default; run it with
//! `cargo test -p victory-gpu --lib mesh_indirect::price -- --ignored --nocapture`.
//! It needs no title files: the programs are small ones of ours that bind as
//! many root arguments as the title's mesh programs do.

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::{Interface, PCSTR, s};

/// Calls a list, and lists timed of each case.
const CALLS: u32 = 2048;
const RUNS: usize = 9;
/// Triangles a group gives (the title's give 128, what they leave empty zeroed).
const TRIANGLES: u32 = 128;

const SHADERS: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0), CBV(b1), CBV(b2), SRV(t0), UAV(u0), UAV(u1), UAV(u2)"
#define RG "RootConstants(num32BitConstants=4, b0), CBV(b1), CBV(b2), SRV(t0), SRV(t1), SRV(t2)"
cbuffer C : register(b0) { uint4 c; };
cbuffer A : register(b1) { float4 a; };
cbuffer B : register(b2) { float4 b; };
ByteAddressBuffer t : register(t0);
ByteAddressBuffer t1 : register(t1);
RWByteAddressBuffer u : register(u0);
RWByteAddressBuffer v : register(u1);
RWByteAddressBuffer w : register(u2);
void one(uint i, uint group, float s) {
    uint at = group * 128 + i;
    float4 p = asfloat(t.Load4((i & 63) * 16)) * a + b * s;
    u.Store4(at * 16, asuint(p));
    v.Store3(at * 12, uint3(0, 0, 0));
    w.Store(at * 4, c.x);
}
[RootSignature(RS)] [numthreads(128, 1, 1)]
void cs(uint i : SV_GroupIndex, uint3 id : SV_GroupID) { one(i, id.x, 1); }
[RootSignature(RS)] [numthreads(128, 1, 1)]
void cs2(uint i : SV_GroupIndex, uint3 id : SV_GroupID) { one(i, id.x, 3); }
[RootSignature(RG)]
float4 vs(uint v : SV_VertexID) : SV_Position { return asfloat(t.Load4(v * 16)) * a + b + c.x * 1e-9; }
[RootSignature(RG)]
float4 vs2(uint v : SV_VertexID) : SV_Position { return asfloat(t.Load4(v * 16)) * a - b + c.x * 1e-9; }
"#;

fn compile(entry: &str, target: &str) -> Vec<u8> {
    let entry = std::ffi::CString::new(entry).unwrap();
    let target = std::ffi::CString::new(target).unwrap();
    let mut code: Option<ID3DBlob> = None;
    // SAFETY: the source and names outlive the call; the blob is read whole.
    unsafe {
        D3DCompile(
            SHADERS.as_ptr().cast(),
            SHADERS.len(),
            s!("price"),
            None,
            None,
            PCSTR(entry.as_ptr().cast()),
            PCSTR(target.as_ptr().cast()),
            0,
            0,
            &mut code,
            None,
        )
        .unwrap();
        let code = code.unwrap();
        std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize()).to_vec()
    }
}

/// How a case's calls reach the card.
#[derive(Clone, Copy, PartialEq)]
enum By {
    /// The list says how much.
    List,
    /// A record in the card's memory each.
    Record,
    /// All records in one execution, nothing bound between them.
    Together,
    /// All in one execution, a root constant in each.
    TogetherRooted,
    /// All in one execution, each with the addresses it binds and a constant.
    TogetherBound,
}

#[test]
#[ignore = "a measurement on the card: run it by name with --ignored --nocapture"]
fn what_a_held_call_costs() {
    let Some(host) = crate::host::host() else {
        eprintln!("no host GPU");
        return;
    };
    let device = &host.device;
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
        let frequency = queue.GetTimestampFrequency().unwrap() as f64;

        let codes: Vec<Vec<u8>> = ["cs", "cs2"].iter().map(|e| compile(e, "cs_5_1")).collect();
        let compute_root: ID3D12RootSignature = device.CreateRootSignature(0, &codes[0]).unwrap();
        let programs: Vec<ID3D12PipelineState> = codes
            .iter()
            .map(|code| {
                device
                    .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                        pRootSignature: std::mem::transmute_copy(&compute_root),
                        CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                        ..Default::default()
                    })
                    .unwrap()
            })
            .collect();
        let codes: Vec<Vec<u8>> = ["vs", "vs2"].iter().map(|e| compile(e, "vs_5_1")).collect();
        let draw_root: ID3D12RootSignature = device.CreateRootSignature(0, &codes[0]).unwrap();
        let drawers: Vec<ID3D12PipelineState> = codes
            .iter()
            .map(|code| {
                let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&draw_root),
                    VS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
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
                        DepthFunc: D3D12_COMPARISON_FUNC_LESS,
                        ..Default::default()
                    },
                    PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                    DSVFormat: DXGI_FORMAT_D32_FLOAT,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    ..Default::default()
                };
                device.CreateGraphicsPipelineState(&desc).unwrap()
            })
            .collect();
        let mut target: Option<ID3D12Resource> = None;
        device
            .CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: 1280,
                    Height: 1280,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: DXGI_FORMAT_D32_FLOAT,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Flags: D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_DEPTH_WRITE,
                None,
                &mut target,
            )
            .unwrap();
        let target = target.unwrap();
        let views: ID3D12DescriptorHeap = device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
                NumDescriptors: 1,
                ..Default::default()
            })
            .unwrap();
        let dsv = views.GetCPUDescriptorHandleForHeapStart();
        device.CreateDepthStencilView(&target, None, dsv);

        // Constants, a block a call; the output, 64 slices in turn; an index
        // buffer of zeros.
        let (constants, at) = host.shared_buffer(u64::from(CALLS) * 256).unwrap();
        std::ptr::write_bytes(at, 0, CALLS as usize * 256);
        let constants = constants.GetGPUVirtualAddress();
        let out = host.uav_buffer(48 << 20).unwrap();
        let out_at = out.GetGPUVirtualAddress();
        let indices = host.uav_buffer(u64::from(CALLS * TRIANGLES) * 12).unwrap();
        // The records: a block for each amount, plain ones first (a dispatch's
        // three words and one over, a draw's five), then with a constant before.
        const AMOUNTS: [u32; 3] = [0, 1, 4];
        const BLOCK: u64 = CALLS as u64 * (16 + 20 + 16 + 24 + 48 + 40);
        let (up, words) = host.shared_buffer(BLOCK * 3).unwrap();
        for (i, &x) in AMOUNTS.iter().enumerate() {
            let mut w = words.add(i * BLOCK as usize).cast::<u32>();
            let n = CALLS as usize;
            let corners = 3 * TRIANGLES * x;
            for kind in 0..6 {
                for k in 0..n as u32 {
                    let half = |at: u64| [at as u32, (at >> 32) as u32];
                    let block = half(constants + u64::from(k) * 256);
                    let slice = [0, 128 << 10, 256 << 10].map(|part: u64| half(out_at + u64::from(k % 64) * (512 << 10) + part));
                    let [v, i, p] = slice;
                    let record: &[u32] = match kind {
                        0 => &[x, 1, 1, 0],
                        1 => &[corners, u32::from(x > 0), 0, 0, 0],
                        2 => &[k, x, 1, 1],
                        3 => &[k, corners, u32::from(x > 0), 0, 0, 0],
                        4 => &[k, block[0], block[1], v[0], v[1], i[0], i[1], p[0], p[1], x, 1, 1],
                        _ => &[k, block[0], block[1], v[0], v[1], corners, u32::from(x > 0), 0, 0, 0],
                    };
                    std::ptr::copy_nonoverlapping(record.as_ptr(), w, record.len());
                    w = w.add(record.len());
                }
            }
        }
        let records = host.uav_buffer(BLOCK * 3).unwrap();
        let signature = |what: D3D12_INDIRECT_ARGUMENT_TYPE, stride: u32, root: Option<&ID3D12RootSignature>| {
            let mut args = [D3D12_INDIRECT_ARGUMENT_DESC::default(); 2];
            args[0].Type = D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT;
            args[0].Anonymous.Constant = D3D12_INDIRECT_ARGUMENT_DESC_0_1 {
                RootParameterIndex: 0,
                DestOffsetIn32BitValues: 0,
                Num32BitValuesToSet: 1,
            };
            args[1].Type = what;
            let args = if root.is_some() { &args[..] } else { &args[1..] };
            let mut sig: Option<ID3D12CommandSignature> = None;
            device
                .CreateCommandSignature(
                    &D3D12_COMMAND_SIGNATURE_DESC {
                        ByteStride: stride,
                        NumArgumentDescs: args.len() as u32,
                        pArgumentDescs: args.as_ptr(),
                        NodeMask: 0,
                    },
                    root,
                    &mut sig,
                )
                .unwrap();
            sig.unwrap()
        };
        // (Root arguments go by their parameter, the lowest first, or there is no signature.)
        let bound = |what: D3D12_INDIRECT_ARGUMENT_TYPE, stride: u32, root: &ID3D12RootSignature, outputs: u32| {
            let of = |what: D3D12_INDIRECT_ARGUMENT_TYPE| D3D12_INDIRECT_ARGUMENT_DESC { Type: what, ..Default::default() };
            let mut args = vec![of(D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT), of(D3D12_INDIRECT_ARGUMENT_TYPE_CONSTANT_BUFFER_VIEW)];
            args[0].Anonymous.Constant =
                D3D12_INDIRECT_ARGUMENT_DESC_0_1 { RootParameterIndex: 0, DestOffsetIn32BitValues: 0, Num32BitValuesToSet: 1 };
            args[1].Anonymous.ConstantBufferView.RootParameterIndex = 1;
            for i in 0..outputs {
                let mut view = D3D12_INDIRECT_ARGUMENT_DESC::default();
                if outputs == 1 {
                    view.Type = D3D12_INDIRECT_ARGUMENT_TYPE_SHADER_RESOURCE_VIEW;
                    view.Anonymous.ShaderResourceView.RootParameterIndex = 3;
                } else {
                    view.Type = D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW;
                    view.Anonymous.UnorderedAccessView.RootParameterIndex = 4 + i;
                }
                args.push(view);
            }
            args.push(of(what));
            let mut sig: Option<ID3D12CommandSignature> = None;
            device
                .CreateCommandSignature(
                    &D3D12_COMMAND_SIGNATURE_DESC {
                        ByteStride: stride,
                        NumArgumentDescs: args.len() as u32,
                        pArgumentDescs: args.as_ptr(),
                        NodeMask: 0,
                    },
                    root,
                    &mut sig,
                )
                .unwrap();
            sig.unwrap()
        };
        let signatures = [
            signature(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, 16, None),
            signature(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, 20, None),
            signature(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, 16, Some(&compute_root)),
            signature(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, 24, Some(&draw_root)),
            bound(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH, 48, &compute_root, 3),
            bound(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED, 40, &draw_root, 1),
        ];

        let mut stamps: Option<ID3D12QueryHeap> = None;
        device
            .CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 2, NodeMask: 0 },
                &mut stamps,
            )
            .unwrap();
        let stamps = stamps.unwrap();
        let mut back: Option<ID3D12Resource> = None;
        device
            .CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() },
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: 16,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut back,
            )
            .unwrap();
        let back = back.unwrap();
        let mut submitted = 0u64;
        // A list of `CALLS` calls: the card's ms and those the recording took.
        let mut frame = |draws: bool, by: By, amount: usize, turns: bool, first: bool| -> [f64; 2] {
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
            if first {
                list.CopyBufferRegion(&records, 0, &up, 0, BLOCK * 3);
                list.ResourceBarrier(&[crate::host::transition(
                    &records,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT,
                )]);
            }
            let began = std::time::Instant::now();
            let x = AMOUNTS[amount];
            let n = u64::from(CALLS);
            let kind = usize::from(draws) + 2 * usize::from(by == By::TogetherRooted) + 4 * usize::from(by == By::TogetherBound);
            let start = amount as u64 * BLOCK + n * [0, 16, 36, 52, 76, 124][kind];
            let stride = [16, 20, 16, 24, 48, 40][kind];
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            let sets = if draws { &drawers } else { &programs };
            if draws {
                list.SetGraphicsRootSignature(&draw_root);
                list.OMSetRenderTargets(0, None, false, Some(&dsv));
                list.RSSetViewports(&[D3D12_VIEWPORT { Width: 1280.0, Height: 1280.0, MaxDepth: 1.0, ..Default::default() }]);
                list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: 1280, bottom: 1280 }]);
                list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            } else {
                list.SetComputeRootSignature(&compute_root);
            }
            list.SetPipelineState(&sets[0]);
            let together = matches!(by, By::Together | By::TogetherRooted | By::TogetherBound);
            for k in 0..if together { 1 } else { n } {
                if turns {
                    list.SetPipelineState(&sets[(k & 1) as usize]);
                }
                let slice = out_at + (k % 64) * (512 << 10);
                let blocks = [constants + k * 256, constants + (k * 7 % n) * 256];
                if draws {
                    list.SetGraphicsRoot32BitConstant(0, k as u32, 0);
                    list.SetGraphicsRootConstantBufferView(1, blocks[0]);
                    list.SetGraphicsRootConstantBufferView(2, blocks[1]);
                    for (i, offset) in [0, 128 << 10, 256 << 10].into_iter().enumerate() {
                        list.SetGraphicsRootShaderResourceView(3 + i as u32, slice + offset);
                    }
                    list.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW {
                        BufferLocation: indices.GetGPUVirtualAddress() + if together { 0 } else { k * 12 },
                        SizeInBytes: 3 * TRIANGLES * 4 * 4,
                        Format: DXGI_FORMAT_R32_UINT,
                    }));
                } else {
                    list.SetComputeRoot32BitConstant(0, k as u32, 0);
                    list.SetComputeRootConstantBufferView(1, blocks[0]);
                    list.SetComputeRootConstantBufferView(2, blocks[1]);
                    list.SetComputeRootShaderResourceView(3, constants);
                    for (i, offset) in [0, 128 << 10, 256 << 10].into_iter().enumerate() {
                        list.SetComputeRootUnorderedAccessView(4 + i as u32, slice + offset);
                    }
                }
                match by {
                    By::List if draws => list.DrawIndexedInstanced(3 * TRIANGLES * x, u32::from(x > 0), 0, 0, 0),
                    By::List => list.Dispatch(x, 1, 1),
                    By::Record => {
                        list.ExecuteIndirect(&signatures[kind], 1, &records, start + k * stride, None, 0);
                    }
                    _ => list.ExecuteIndirect(&signatures[kind], CALLS, &records, start, None, 0),
                }
            }
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            list.ResolveQueryData(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &back, 0);
            list.Close().unwrap();
            let recorded = began.elapsed().as_secs_f64() * 1e3;
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            submitted += 1;
            queue.Signal(&fence, submitted).unwrap();
            fence.SetEventOnCompletion(submitted, event).unwrap();
            WaitForSingleObject(event, INFINITE);
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let t = std::slice::from_raw_parts(data.cast::<u64>(), 2);
            let gpu = t[1].saturating_sub(t[0]) as f64 / frequency * 1e3;
            back.Unmap(0, None);
            [gpu, recorded]
        };

        let mut cases = Vec::new();
        for draws in [false, true] {
            for (by, amounts, turns) in [
                (By::List, &[1usize, 2][..], false),
                (By::Record, &[0, 1, 2], false),
                (By::Record, &[0, 1], true),
                (By::List, &[1], true),
                (By::Together, &[0, 1], false),
                (By::TogetherRooted, &[0, 1], false),
                (By::TogetherBound, &[0, 1, 2], false),
            ] {
                cases.extend(amounts.iter().map(|&a| (draws, by, a, turns)));
            }
        }
        // Once to warm up (the records go up with the first), then in turn.
        for (i, &(draws, by, a, turns)) in cases.iter().enumerate() {
            frame(draws, by, a, turns, i == 0);
        }
        let mut times: Vec<Vec<[f64; 2]>> = vec![Vec::new(); cases.len()];
        for _ in 0..RUNS {
            for (i, &(draws, by, a, turns)) in cases.iter().enumerate() {
                times[i].push(frame(draws, by, a, turns, false));
            }
        }
        eprintln!("{CALLS} calls a list, medians of {RUNS} lists: the card's us and the recording's us a call");
        for (i, &(draws, by, a, turns)) in cases.iter().enumerate() {
            let median = |k: usize| {
                let mut x: Vec<f64> = times[i].iter().map(|t| t[k]).collect();
                x.sort_by(f64::total_cmp);
                x[x.len() / 2] * 1e3 / f64::from(CALLS)
            };
            eprintln!(
                "  {} {:<34} {} groups{}: card {:6.3}, recording {:6.3}",
                if draws { "draw    " } else { "dispatch" },
                match by {
                    By::List => "said by the list",
                    By::Record => "from a record",
                    By::Together => "all records in one execution",
                    By::TogetherRooted => "the same, a root constant in each",
                    By::TogetherBound => "the same, all a call binds in each",
                },
                AMOUNTS[a],
                if turns { ", two programs in turn" } else { "" },
                median(0),
                median(1),
            );
        }
    }
}
