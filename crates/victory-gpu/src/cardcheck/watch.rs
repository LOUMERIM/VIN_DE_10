//! The picture check made small enough to stand beside the title: a process of
//! its own draws three targets of 768x432 every so often, has a shader look at
//! every pixel and says when they stop being right, to the tenth of a second.
//!
//! The card's colour compression breaks for every program at once (S43 in
//! SUSPEITAS.md) and nothing tells of it: until 2026-12-25 it was found out
//! after the run, minutes later. With the time of it, the title's own log says
//! what went to the card just before.
//!
//! `VICTORY_CARD_WATCH_EVERY_MS` (500), `VICTORY_CARD_WATCH_SECONDS` (60). A
//! line at every change (right, wrong), one a minute, and one for every look
//! that took `VICTORY_CARD_WATCH_SLOW_MS` or more (0, the default: none); it
//! ends when the device is lost, with the time of that. About 0.3 ms of the card a look and
//! 12 MB of its memory.
//!
//! `VICTORY_CARD_WATCH_STABLE=1` (off): while it watches, the driver is asked
//! to hold the card's clocks still (`SetStablePowerState`, a lower core clock
//! than under load), for every program and only as long as this one runs: a
//! test of whether the card fails for want of voltage at its full clock.
//! Windows has to be in developer mode, or the device is lost.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::s;

use super::provoke::{Line, desc};
use super::{asked, buffer, compile, device};
use crate::host::transition;

const SIZE: (u32, u32) = (768, 432);
const FORMATS: [(DXGI_FORMAT, [u32; 4], &str); 3] = [
    (DXGI_FORMAT_R8G8B8A8_UINT, [0xff; 4], "rgba8"),
    (DXGI_FORMAT_R16G16B16A16_UINT, [0xffff; 4], "rgba16"),
    (DXGI_FORMAT_R32_UINT, [u32::MAX, 0, 0, 0], "r32"),
];
/// Differing pixels told of each look, at most.
const FIRST: usize = 1024;

/// Which of the card's eight render backends draws the pixel at `x`, `y`: the
/// tiles of 8x8 that were wrong on 2026-12-24 and, after a restart of the PC,
/// on 2026-12-25 are the eight of each 64 for which this is 0. (The numbers of
/// the others only tell them apart.)
fn backend(x: u32, y: u32) -> usize {
    let (x, y) = (x / 8, y / 8);
    (((x ^ y ^ (x >> 1)) & 1) | (((x >> 1) ^ (y >> 1)) & 1) << 1 | (((x >> 2) ^ (y >> 2)) & 1) << 2) as usize
}

#[test]
fn the_tiles_that_were_wrong_belong_to_one_backend() {
    let of_one: Vec<(u32, u32)> =
        (0..64).map(|i| (i % 8, i / 8)).filter(|(x, y)| backend(x * 8 + 3, y * 8 + 5) == 0).collect();
    assert_eq!(of_one, [(0, 0), (1, 1), (3, 2), (2, 3), (4, 4), (5, 5), (7, 6), (6, 7)]);
    // (Eight tiles each: a card's backends share its picture evenly.)
    let mut each = [0; 8];
    (0..64).for_each(|i| each[backend(i % 8 * 8, i / 8 * 8)] += 1);
    assert_eq!(each, [8; 8]);
}

/// The time of day (UTC, as in the title's log), to the millisecond.
fn clock() -> String {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let s = ms / 1000;
    format!("{:02}:{:02}:{:02}.{:03}Z", s / 3600 % 24, s / 60 % 60, s % 60, ms % 1000)
}

#[test]
#[ignore = "it watches the card beside the title: run it by name with --ignored --nocapture"]
fn the_card_is_watched() {
    let Some(device) = device() else {
        eprintln!("no host GPU");
        return;
    };
    let every = Duration::from_millis(asked("VICTORY_CARD_WATCH_EVERY_MS", 500));
    let slow = Duration::from_millis(asked("VICTORY_CARD_WATCH_SLOW_MS", 0));
    let whole = Duration::from_secs(asked("VICTORY_CARD_WATCH_SECONDS", 60));
    // SAFETY: plain D3D12 with live objects of our own, all of which outlive
    // what is sent: every pass is waited for before the next is recorded.
    unsafe {
        if asked("VICTORY_CARD_WATCH_STABLE", 0) != 0 {
            let held = device.SetStablePowerState(true);
            eprintln!("{} the card's clocks held still: {held:?}, {:?}", clock(), device.GetDeviceRemovedReason());
        }
        let mut line = Line::new(&device, D3D12_COMMAND_LIST_TYPE_DIRECT, 0);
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
        let heap = |kind, flags| -> ID3D12DescriptorHeap {
            let count = FORMATS.len() as u32;
            device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: count, Flags: flags, NodeMask: 0 })
                .unwrap()
        };
        let rtvs = heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_FLAG_NONE);
        let srvs = heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE);
        let step = [D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV]
            .map(|k| device.GetDescriptorHandleIncrementSize(k));
        let targets: Vec<(ID3D12Resource, ID3D12PipelineState, D3D12_CPU_DESCRIPTOR_HANDLE)> = FORMATS
            .iter()
            .enumerate()
            .map(|(k, &(format, ..))| {
                let mut formats = [DXGI_FORMAT_UNKNOWN; 8];
                formats[0] = format;
                let mut blend = D3D12_BLEND_DESC::default();
                blend.RenderTarget[0].RenderTargetWriteMask = 15;
                let draw = device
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
                    .unwrap();
                let mut made: Option<ID3D12Resource> = None;
                device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                        D3D12_HEAP_FLAG_NONE,
                        &desc(format, SIZE),
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                        None,
                        &mut made,
                    )
                    .unwrap();
                let rtv = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: rtvs.GetCPUDescriptorHandleForHeapStart().ptr + k * step[0] as usize,
                };
                let srv = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: srvs.GetCPUDescriptorHandleForHeapStart().ptr + k * step[1] as usize,
                };
                device.CreateRenderTargetView(made.as_ref(), None, rtv);
                device.CreateShaderResourceView(made.as_ref(), None, srv);
                (made.unwrap(), draw, rtv)
            })
            .collect();
        // (As many as the shader may tell; only the first are copied back.)
        let told = buffer(&device, D3D12_HEAP_TYPE_DEFAULT, 16 + u64::from(super::TOLD) * 16).unwrap();
        // (New buffers hold zeros.)
        let zeros = buffer(&device, D3D12_HEAP_TYPE_UPLOAD, 16).unwrap();
        let some = 16 + FIRST as u64 * 16;
        let back = buffer(&device, D3D12_HEAP_TYPE_READBACK, some).unwrap();
        let (drawn, read) = (D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
        let (uav, copied) = (D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_DEST);
        let from = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let begun = Instant::now();
        let (mut pass, mut wrong_passes, mut was) = (0u32, 0u32, None::<bool>);
        let (mut said, mut longest) = (Instant::now(), Duration::ZERO);
        eprintln!("{} the card is watched, a look every {every:?}", clock());
        while begun.elapsed() < whole {
            let sent = Instant::now();
            let list = line.list.clone();
            list.ResourceBarrier(&[transition(&told, uav, copied)]);
            list.CopyBufferRegion(&told, 0, &zeros, 0, 16);
            list.ResourceBarrier(&[transition(&told, copied, uav)]);
            list.SetDescriptorHeaps(&[Some(srvs.clone())]);
            list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let constants = |k: usize| {
                let m = FORMATS[k].1;
                [pass.wrapping_mul(0x9E37_79B9).wrapping_add(k as u32 * 7919), k as u32, 0, 0, m[0], m[1], m[2], m[3]]
            };
            list.SetGraphicsRootSignature(&root);
            list.RSSetViewports(&[D3D12_VIEWPORT {
                Width: SIZE.0 as f32,
                Height: SIZE.1 as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]);
            list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: SIZE.0 as i32, bottom: SIZE.1 as i32 }]);
            for (k, (_, draw, rtv)) in targets.iter().enumerate() {
                list.SetPipelineState(draw);
                list.SetGraphicsRoot32BitConstants(0, 8, constants(k).as_ptr().cast(), 0);
                list.SetGraphicsRootDescriptorTable(1, srvs.GetGPUDescriptorHandleForHeapStart());
                list.SetGraphicsRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
                list.ClearRenderTargetView(*rtv, &[0.0; 4], None);
                list.OMSetRenderTargets(1, Some(rtv), false, None);
                list.DrawInstanced(3, 1, 0, 0);
            }
            let moves = |from, to| -> Vec<_> { targets.iter().map(|t| transition(&t.0, from, to)).collect() };
            list.ResourceBarrier(&moves(drawn, read));
            list.SetComputeRootSignature(&root);
            list.SetPipelineState(&look);
            list.SetComputeRootUnorderedAccessView(2, told.GetGPUVirtualAddress());
            for k in (0..targets.len()).map(|k| (k + pass as usize) % targets.len()) {
                list.SetComputeRoot32BitConstants(0, 8, constants(k).as_ptr().cast(), 0);
                let table = srvs.GetGPUDescriptorHandleForHeapStart().ptr + k as u64 * u64::from(step[1]);
                list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: table });
                list.Dispatch(SIZE.0.div_ceil(8), SIZE.1.div_ceil(8), 1);
            }
            list.ResourceBarrier(&moves(read, drawn));
            list.ResourceBarrier(&[transition(&told, uav, from)]);
            list.CopyBufferRegion(&back, 0, &told, 0, some);
            list.ResourceBarrier(&[transition(&told, from, uav)]);
            // (By hand, not `Line::again`: a device that is lost is what this
            // is to tell of, not to stop at.)
            let done = line.try_again();
            let took = sent.elapsed();
            if let Err(e) = done.and_then(|()| device.GetDeviceRemovedReason()) {
                eprintln!("{} the device is lost at look {pass}, {took:?} after it was sent: {e}", clock());
                return;
            }
            longest = longest.max(took);
            if !slow.is_zero() && took >= slow {
                eprintln!("{} look {pass} took {took:?}", clock());
            }
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let words = std::slice::from_raw_parts(data.cast::<[u32; 4]>(), 1 + FIRST).to_vec();
            back.Unmap(0, None);
            let wrong = words[0][0];
            wrong_passes += u32::from(wrong > 0);
            if was != Some(wrong > 0) {
                eprintln!("{} look {pass}: {} ({wrong} pixels differ), {took:?}", clock(), if wrong > 0 { "WRONG" } else { "right" });
                if wrong > 0 {
                    let mut by = [[0; 8]; FORMATS.len()];
                    for [k, at, ..] in words[1..].iter().take(wrong as usize) {
                        by[*k as usize % FORMATS.len()][backend(at & 0xffff, at >> 16)] += 1;
                    }
                    eprintln!("  of the first {FIRST}, by format and by the card's render backend: {by:?}");
                }
                for [k, at, got, want] in words[1..].iter().take((wrong as usize).min(12)) {
                    let name = FORMATS.get(*k as usize).map_or("?", |f| f.2);
                    eprintln!("  {name:<7} at {:4},{:4}: {got:08x} for {want:08x}", at & 0xffff, at >> 16);
                }
                was = Some(wrong > 0);
            }
            pass += 1;
            if said.elapsed() >= Duration::from_secs(60) {
                eprintln!("{} {pass} looks, {wrong_passes} wrong; the longest of the last minute {longest:?}", clock());
                (said, longest) = (Instant::now(), Duration::ZERO);
            }
            std::thread::sleep(every.saturating_sub(sent.elapsed()));
        }
        eprintln!("{} over: {pass} looks, {wrong_passes} wrong", clock());
    }
}
