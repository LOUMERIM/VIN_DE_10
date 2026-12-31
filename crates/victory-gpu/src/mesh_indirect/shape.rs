//! What the order of a mesh group's output in memory costs the card, away
//! from the title: groups that write vertices of so many elements a vertex
//! after the other (each element of a wave lands in another cache line) or an
//! element after the other (four of a wave share one), whole or dword by
//! dword, and the draws that read them back:
//! `cargo test -p victory-gpu --lib mesh_indirect::shape -- --ignored --nocapture`.

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::{Interface, PCSTR, s};

/// Groups a list, and lists timed of each case.
const GROUPS: u32 = 2048;
const RUNS: usize = 9;

const SHADERS: &str = r#"
#define RS "CBV(b0), SRV(t0), UAV(u0), UAV(u1)"
cbuffer A : register(b0) { float4 a; };
ByteAddressBuffer t : register(t0);
RWByteAddressBuffer u : register(u0);
RWByteAddressBuffer v : register(u1);
uint place(uint g, uint i, uint e) {
    if (ORDER == 0 || ORDER == 3) return (g * 128 + i) * (N * 16) + e * 16;
    if (ORDER == 1 || ORDER == 4) return g * (N * 2048) + e * 2048 + i * 16;
    return (g * 128 + i) * (N * 8) + e * 8;
}
[RootSignature(RS)] [numthreads(128, 1, 1)]
void cs(uint i : SV_GroupIndex, uint3 id : SV_GroupID) {
    float4 p = float4((id.x % 64) / 32.0 - 1 + i * 1e-6, (id.x / 64) / 32.0 - 1 + i * 1e-6, 0.5, 1);
    [unroll] for (uint e = 0; e < N; e++) {
        float4 x = e == 0 ? p : p * a.x + e;
        uint at = place(id.x, i, e);
        if (ORDER == 2) u.Store2(at, asuint(x.xy));
        else if (ORDER >= 3) { u.Store(at, asuint(x.x)); u.Store(at + 4, asuint(x.y)); u.Store(at + 8, asuint(x.z)); u.Store(at + 12, asuint(x.w)); }
        else u.Store4(at, asuint(x));
    }
    uint base = id.x * 128;
    v.Store3((base + i) * 12, uint3(base + i, base + min(i + 1, 127), base + min(i + 2, 127)));
}
struct Out { float4 p : SV_Position; float4 x[N - 1] : T; };
[RootSignature(RS)]
Out vs(uint at : SV_VertexID) {
    Out o;
    uint g = at >> 7, i = at & 127;
    [unroll] for (uint e = 0; e < N; e++) {
        uint from = place(g, i, e);
        float4 x;
        if (ORDER == 2) x = float4(asfloat(t.Load2(from)), 0.5, 1);
        else if (ORDER >= 3) x = float4(asfloat(t.Load(from)), asfloat(t.Load(from + 4)), asfloat(t.Load(from + 8)), asfloat(t.Load(from + 12)));
        else x = asfloat(t.Load4(from));
        if (e == 0) o.p = x; else o.x[e - 1] = x;
    }
    return o;
}
[RootSignature(RS)]
float4 ps(Out o) : SV_Target {
    float4 sum = 0;
    [unroll] for (uint e = 0; e < N - 1; e++) sum += o.x[e];
    return sum;
}
"#;

fn compile(entry: &str, target: &str, elements: u32, order: u32) -> Vec<u8> {
    let text = |s: &str| std::ffi::CString::new(s).unwrap();
    let (entry, target) = (text(entry), text(target));
    let (n, order) = (text(&elements.to_string()), text(&order.to_string()));
    let defines = [
        D3D_SHADER_MACRO { Name: s!("N"), Definition: PCSTR(n.as_ptr().cast()) },
        D3D_SHADER_MACRO { Name: s!("ORDER"), Definition: PCSTR(order.as_ptr().cast()) },
        D3D_SHADER_MACRO::default(),
    ];
    let (mut code, mut said): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
    // SAFETY: the source, the names and the definitions outlive the call; the
    // blobs are read whole.
    unsafe {
        let blob = |b: ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()).to_vec();
        let done = D3DCompile(
            SHADERS.as_ptr().cast(),
            SHADERS.len(),
            s!("shape"),
            Some(defines.as_ptr()),
            None,
            PCSTR(entry.as_ptr().cast()),
            PCSTR(target.as_ptr().cast()),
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

fn bytecode(code: &[u8]) -> D3D12_SHADER_BYTECODE {
    D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() }
}

#[test]
#[ignore = "a measurement on the card: run it by name with --ignored --nocapture"]
fn what_a_vertex_record_costs() {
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

        let (constants, at) = host.shared_buffer(256).unwrap();
        at.cast::<f32>().write(0.25);
        let constants = constants.GetGPUVirtualAddress();
        const MOST: u32 = 20;
        let vertices = host.uav_buffer(u64::from(GROUPS * 128 * MOST) * 16).unwrap();
        let triangles = host.uav_buffer(u64::from(GROUPS * 128) * 12).unwrap();
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut target: Option<ID3D12Resource> = None;
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: 768,
                    Height: 432,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                None,
                &mut target,
            )
            .unwrap();
        let views: ID3D12DescriptorHeap = device
            .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                NumDescriptors: 1,
                ..Default::default()
            })
            .unwrap();
        let rtv = views.GetCPUDescriptorHandleForHeapStart();
        device.CreateRenderTargetView(target.as_ref(), None, rtv);

        let cases: Vec<(u32, u32)> = [2u32, 8, 20].into_iter().flat_map(|n| [(n, 3u32), (n, 0), (n, 1), (n, 4), (n, 2)]).collect();
        let mut root: Option<ID3D12RootSignature> = None;
        let programs: Vec<[ID3D12PipelineState; 2]> = cases
            .iter()
            .map(|&(n, order)| {
                let [cs, vs, ps] =
                    [("cs", "cs_5_1"), ("vs", "vs_5_1"), ("ps", "ps_5_1")].map(|(e, t)| compile(e, t, n, order));
                let root = root.get_or_insert_with(|| device.CreateRootSignature(0, &cs).unwrap());
                let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
                formats[0] = DXGI_FORMAT_R8G8B8A8_UNORM;
                let mut blend = D3D12_BLEND_DESC::default();
                blend.RenderTarget[0].RenderTargetWriteMask = 15;
                [
                    device
                        .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                            pRootSignature: std::mem::transmute_copy(root),
                            CS: bytecode(&cs),
                            ..Default::default()
                        })
                        .unwrap(),
                    device
                        .CreateGraphicsPipelineState(&D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                            pRootSignature: std::mem::transmute_copy(root),
                            VS: bytecode(&vs),
                            PS: bytecode(&ps),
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
                        .unwrap(),
                ]
            })
            .collect();
        let root = root.unwrap();

        let mut stamps: Option<ID3D12QueryHeap> = None;
        device
            .CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 4, NodeMask: 0 },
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
                    Width: 32,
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
        let (written, read) = (
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_INDEX_BUFFER,
        );
        let mut submitted = 0u64;
        // The card's ms: the groups, and the draw of what they wrote.
        let mut frame = |case: usize| -> [f64; 2] {
            allocator.Reset().unwrap();
            list.Reset(&allocator, None).unwrap();
            let [groups, draw] = &programs[case];
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(groups);
            list.SetComputeRootConstantBufferView(0, constants);
            list.SetComputeRootShaderResourceView(1, constants);
            list.SetComputeRootUnorderedAccessView(2, vertices.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(3, triangles.GetGPUVirtualAddress());
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            for _ in 0..4 {
                list.Dispatch(GROUPS, 1, 1);
            }
            list.ResourceBarrier(&[&vertices, &triangles].map(|b| crate::host::transition(b, written, read)));
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            list.SetGraphicsRootSignature(&root);
            list.SetPipelineState(draw);
            list.SetGraphicsRootConstantBufferView(0, constants);
            list.SetGraphicsRootShaderResourceView(1, vertices.GetGPUVirtualAddress());
            list.SetGraphicsRootUnorderedAccessView(2, constants);
            list.SetGraphicsRootUnorderedAccessView(3, constants);
            list.OMSetRenderTargets(1, Some(&rtv), false, None);
            list.RSSetViewports(&[D3D12_VIEWPORT { Width: 768.0, Height: 432.0, MaxDepth: 1.0, ..Default::default() }]);
            list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: 768, bottom: 432 }]);
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            list.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW {
                BufferLocation: triangles.GetGPUVirtualAddress(),
                SizeInBytes: GROUPS * 128 * 12,
                Format: DXGI_FORMAT_R32_UINT,
            }));
            for _ in 0..4 {
                list.DrawIndexedInstanced(GROUPS * 128 * 3, 1, 0, 0, 0);
            }
            list.ResourceBarrier(&[&vertices, &triangles].map(|b| crate::host::transition(b, read, written)));
            list.EndQuery(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 2);
            list.ResolveQueryData(&stamps, D3D12_QUERY_TYPE_TIMESTAMP, 0, 3, &back, 0);
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast::<ID3D12CommandList>().unwrap())]);
            submitted += 1;
            queue.Signal(&fence, submitted).unwrap();
            fence.SetEventOnCompletion(submitted, event).unwrap();
            WaitForSingleObject(event, INFINITE);
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let t = std::slice::from_raw_parts(data.cast::<u64>(), 3);
            let ms = [0, 1].map(|k| t[k + 1].saturating_sub(t[k]) as f64 / frequency * 1e3);
            back.Unmap(0, None);
            ms
        };
        for case in 0..cases.len() {
            frame(case);
        }
        let mut times = vec![Vec::new(); cases.len()];
        for _ in 0..RUNS {
            for (case, times) in times.iter_mut().enumerate() {
                times.push(frame(case));
            }
        }
        eprintln!("{GROUPS} groups of 128 vertices four times, medians of {RUNS} lists: the card's us a group");
        for (&(n, order), times) in cases.iter().zip(&times) {
            let median = |k: usize| {
                let mut x: Vec<f64> = times.iter().map(|t| t[k]).collect();
                x.sort_by(f64::total_cmp);
                x[x.len() / 2] * 1e3 / f64::from(GROUPS * 4)
            };
            eprintln!(
                "  {n:2} elements, {:<42}: written {:6.3}, drawn {:6.3}",
                [
                    "a vertex after the other",
                    "an element after the other",
                    "a vertex after the other, by halves",
                    "a vertex after the other, dword by dword",
                    "an element after the other, dword by dword"
                ][order as usize],
                median(0),
                median(1)
            );
        }
    }
}
