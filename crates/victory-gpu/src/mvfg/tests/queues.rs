//! How soon a queue of its own gets a picture copied while the card is busy
//! with the title's next frames: what showing pictures at a steady rate rests
//! on.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use super::*;

const LOAD: &str = r#"
#define RS "RootConstants(num32BitConstants=1, b0), UAV(u0)"
uint rounds : register(b0);
RWByteAddressBuffer o : register(u0);
uint work(uint v) { [loop] for (uint i = 0; i < rounds; ++i) v = (v * 1664525u + 1013904223u) ^ (v >> 7); return v; }
[RootSignature(RS)] [numthreads(64, 1, 1)] void cs(uint3 id : SV_DispatchThreadID) { o.Store((id.x & 0xffff) * 4, work(id.x)); }
[RootSignature(RS)] float4 vs(uint id : SV_VertexID) : SV_Position
{ return float4(float2((id << 1) & 2, id & 2) * float2(2, -2) + float2(-1, 1), 0, 1); }
[RootSignature(RS)] float4 ps(float4 at : SV_Position) : SV_Target { return (work(uint(at.x) + uint(at.y) * 4096u) & 255) / 255.0; }
"#;

/// The title's part: lists that keep the card busy.
struct Load {
    root: ID3D12RootSignature,
    draw: ID3D12PipelineState,
    run: ID3D12PipelineState,
    target: ID3D12Resource,
    views: ID3D12DescriptorHeap,
    out: ID3D12Resource,
}

impl Load {
    fn new(bench: &Bench) -> Load {
        let [cs, vs, ps] = [
            (windows::core::s!("cs"), windows::core::s!("cs_5_1")),
            (windows::core::s!("vs"), windows::core::s!("vs_5_1")),
            (windows::core::s!("ps"), windows::core::s!("ps_5_1")),
        ]
        .map(|(entry, target)| crate::host::compile(LOAD, entry, target).unwrap());
        let code = |c: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: c.as_ptr().cast(), BytecodeLength: c.len() };
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let target = make_resource(
            &bench.device,
            &texture_desc([1920, 1080], format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET),
            D3D12_RESOURCE_STATE_RENDER_TARGET,
            "a target",
        )
        .unwrap();
        let out = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 1 << 18,
            Height: 1,
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..texture_desc([1, 1], DXGI_FORMAT_UNKNOWN, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
        };
        let out = make_resource(&bench.device, &out, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, "a buffer").unwrap();
        // SAFETY: plain D3D12 object creation with valid descriptions.
        unsafe {
            let root: ID3D12RootSignature = bench.device.CreateRootSignature(0, &cs).unwrap();
            let run = bench
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: code(&cs),
                    ..Default::default()
                })
                .unwrap();
            let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
            formats[0] = format;
            let mut blend = D3D12_BLEND_DESC::default();
            blend.RenderTarget[0].RenderTargetWriteMask = 15;
            let draw = bench
                .device
                .CreateGraphicsPipelineState(&D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    VS: code(&vs),
                    PS: code(&ps),
                    BlendState: blend,
                    SampleMask: u32::MAX,
                    RasterizerState: D3D12_RASTERIZER_DESC {
                        FillMode: D3D12_FILL_MODE_SOLID,
                        CullMode: D3D12_CULL_MODE_NONE,
                        ..Default::default()
                    },
                    PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                    NumRenderTargets: 1,
                    RTVFormats: formats,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    ..Default::default()
                })
                .unwrap();
            let views: ID3D12DescriptorHeap = bench
                .device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                    NumDescriptors: 1,
                    ..Default::default()
                })
                .unwrap();
            bench.device.CreateRenderTargetView(&target, None, views.GetCPUDescriptorHandleForHeapStart());
            Load { root, draw, run, target, views, out }
        }
    }

    /// `n` draws over the whole target and as many dispatches, of `rounds`.
    fn record(&self, list: &ID3D12GraphicsCommandList, n: u32, rounds: [u32; 2]) {
        // SAFETY: an open list; live objects in the states they need.
        unsafe {
            list.SetGraphicsRootSignature(&self.root);
            list.SetComputeRootSignature(&self.root);
            list.SetGraphicsRootUnorderedAccessView(1, self.out.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(1, self.out.GetGPUVirtualAddress());
            list.OMSetRenderTargets(1, Some(&self.views.GetCPUDescriptorHandleForHeapStart()), false, None);
            list.RSSetViewports(&[D3D12_VIEWPORT { Width: 1920.0, Height: 1080.0, MaxDepth: 1.0, ..Default::default() }]);
            list.RSSetScissorRects(&[windows::Win32::Foundation::RECT { right: 1920, bottom: 1080, ..Default::default() }]);
            list.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            for _ in 0..n {
                list.SetPipelineState(&self.draw);
                list.SetGraphicsRoot32BitConstant(0, rounds[0], 0);
                list.DrawInstanced(3, 1, 0, 0);
                list.SetPipelineState(&self.run);
                list.SetComputeRoot32BitConstant(0, rounds[1], 0);
                list.Dispatch(8192, 1, 1);
            }
            let _ = &self.target;
        }
    }
}

/// `cargo test -p victory-gpu --lib queues -- --ignored --nocapture`
#[test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
fn how_soon_another_queue_copies_a_picture() {
    let Some(mut bench) = Bench::new() else {
        eprintln!("no host GPU");
        return;
    };
    let load = Load::new(&bench);
    // Rounds for ~1.5 ms a draw and a dispatch.
    let mut rounds = [64u32; 2];
    for kind in 0..2 {
        for _ in 0..4 {
            let mut one = [0; 2];
            one[kind] = rounds[kind];
            load.record(&bench.list, 8, one);
            let begun = Instant::now();
            bench.run();
            let ms = begun.elapsed().as_secs_f64() * 1000.0 / 8.0;
            rounds[kind] = ((f64::from(rounds[kind]) * 1.5 / ms.max(0.01)) as u32).clamp(1, 200_000);
        }
    }
    // A frame: 5 lists of 3 draws and 3 dispatches, sent one by one.
    let device = bench.device.clone();
    let direct = D3D12_COMMAND_LIST_TYPE_DIRECT;
    let (stop, frames) = (AtomicBool::new(false), std::sync::atomic::AtomicU32::new(0));
    let begun = Instant::now();
    std::thread::scope(|threads| {
        threads.spawn(|| {
            // SAFETY: plain creation; a list is recorded again once its last
            // run is over.
            unsafe {
                let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
                let lists: Vec<(ID3D12CommandAllocator, ID3D12GraphicsCommandList)> = (0..15)
                    .map(|_| {
                        let a: ID3D12CommandAllocator = device.CreateCommandAllocator(direct).unwrap();
                        let l: ID3D12GraphicsCommandList = device.CreateCommandList(0, direct, &a, None).unwrap();
                        load.record(&l, 3, rounds);
                        l.Close().unwrap();
                        (a, l)
                    })
                    .collect();
                let mut sent = 0u64;
                while !stop.load(Relaxed) {
                    // Three frames ahead at most.
                    if sent >= 15 {
                        fence.SetEventOnCompletion(sent - 14, HANDLE::default()).unwrap();
                    }
                    let list = &lists[(sent % 15) as usize].1;
                    bench.queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
                    sent += 1;
                    bench.queue.Signal(&fence, sent).unwrap();
                    if sent.is_multiple_of(5) {
                        frames.fetch_add(1, Relaxed);
                    }
                }
                fence.SetEventOnCompletion(sent, HANDLE::default()).unwrap();
            }
        });
        std::thread::sleep(Duration::from_millis(300));
        for (name, kind, priority) in [
            ("direct, normal", direct, D3D12_COMMAND_QUEUE_PRIORITY_NORMAL),
            ("direct, high", direct, D3D12_COMMAND_QUEUE_PRIORITY_HIGH),
            ("copy, high", D3D12_COMMAND_LIST_TYPE_COPY, D3D12_COMMAND_QUEUE_PRIORITY_HIGH),
        ] {
            let common = D3D12_RESOURCE_STATE_COMMON;
            let desc = texture_desc([1920, 1080], DXGI_FORMAT_R8G8B8A8_UNORM, D3D12_RESOURCE_FLAG_NONE);
            let [from, to] = [0, 1].map(|_| make_resource(&device, &desc, common, "a picture").unwrap());
            // SAFETY: as above.
            unsafe {
                let queue: ID3D12CommandQueue = device
                    .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, Priority: priority.0, ..Default::default() })
                    .unwrap();
                let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
                let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None).unwrap();
                list.CopyResource(&to, &from);
                list.Close().unwrap();
                let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
                let (mut took, first) = (Vec::new(), Instant::now());
                for i in 0..90u32 {
                    std::thread::sleep((first + Duration::from_micros(33_333) * i).saturating_duration_since(Instant::now()));
                    let sent = Instant::now();
                    queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
                    queue.Signal(&fence, u64::from(i) + 1).unwrap();
                    fence.SetEventOnCompletion(u64::from(i) + 1, HANDLE::default()).unwrap();
                    took.push(sent.elapsed().as_secs_f64() * 1000.0);
                }
                took.sort_by(f64::total_cmp);
                eprintln!(
                    "{name}: copied after {:.2} ms (median of 90; 9 in 10 within {:.2}, the longest {:.2})",
                    took[45], took[81], took[89]
                );
            }
        }
        stop.store(true, Relaxed);
    });
    let frame = begun.elapsed().as_secs_f64() * 1000.0 / f64::from(frames.load(Relaxed).max(1));
    eprintln!("the load beside it: {frame:.1} ms a frame of 5 lists, 3 ahead; rounds {rounds:?}");
}
