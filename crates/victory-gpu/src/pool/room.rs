//! What a small texture takes of the card's memory, away from the title: as
//! an allocation of its own, or placed in a block at multiples of 64 KiB or of
//! 4 KiB. The title keeps some 35,000 textures, many of a few hundred bytes.
//! `cargo test -p victory-gpu --lib pool::room -- --ignored --nocapture`.

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const MANY: usize = 4000;
const BLOCK: u64 = 64 << 20;

fn desc(side: u32, levels: u16, format: DXGI_FORMAT, alignment: u64) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Alignment: alignment,
        Width: u64::from(side),
        Height: side,
        DepthOrArraySize: 1,
        MipLevels: levels,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        ..Default::default()
    }
}

/// The card's memory this process uses, in bytes, once it stands still.
fn used(host: &crate::host::Host) -> u64 {
    let ask = || host.video_memory().map_or(0, |m| m[1]);
    let mut last = ask();
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let now = ask();
        if now == last {
            break;
        }
        last = now;
    }
    last
}

#[test]
#[ignore = "a measurement on the card: run it by name with --ignored --nocapture"]
fn what_a_small_texture_takes() {
    let Some(host) = crate::host::host() else { return };
    let kinds = [
        ("16x16 rgba8, 1 level", 16, 1, DXGI_FORMAT_R8G8B8A8_UNORM),
        ("64x64 bc7, 7 levels", 64, 7, DXGI_FORMAT_BC7_UNORM),
        ("128x128 bc7, 8 levels", 128, 8, DXGI_FORMAT_BC7_UNORM),
        ("256x256 bc7, 9 levels", 256, 9, DXGI_FORMAT_BC7_UNORM),
        ("256x256 bc1, 9 levels", 256, 9, DXGI_FORMAT_BC1_UNORM),
        ("512x512 bc7, 10 levels", 512, 10, DXGI_FORMAT_BC7_UNORM),
    ];
    let own = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    for (name, side, levels, format) in kinds {
        let mut line = format!("{name:<24}");
        // Allocations of their own.
        let before = used(host);
        let clock = std::time::Instant::now();
        let d = desc(side, levels, format, 0);
        let kept: Vec<ID3D12Resource> = (0..MANY)
            .map(|_| {
                let mut made = None;
                // SAFETY: a plain texture.
                unsafe {
                    host.device.CreateCommittedResource(&own, D3D12_HEAP_FLAG_NONE, &d, D3D12_RESOURCE_STATE_COMMON, None, &mut made)
                }
                .unwrap();
                made.unwrap()
            })
            .collect();
        let took = clock.elapsed().as_secs_f64() * 1e6 / MANY as f64;
        let each = used(host).saturating_sub(before) as f64 / MANY as f64 / 1024.0;
        line += &format!(" its own {each:7.1} KB {took:6.1} us |");
        drop(kept);
        for step in [D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT] {
            let d = desc(side, levels, format, u64::from(step));
            // SAFETY: a plain query.
            let info = unsafe { host.device.GetResourceAllocationInfo(0, &[d]) };
            if info.SizeInBytes == u64::MAX || info.Alignment != u64::from(step) {
                line += &format!(" at {} KB: refused |", step / 1024);
                continue;
            }
            let before = used(host);
            let clock = std::time::Instant::now();
            let (mut heaps, mut kept, mut at) = (Vec::<ID3D12Heap>::new(), Vec::<ID3D12Resource>::new(), BLOCK);
            for _ in 0..MANY {
                if at + info.SizeInBytes > BLOCK {
                    let block = D3D12_HEAP_DESC {
                        SizeInBytes: BLOCK,
                        Properties: own,
                        Alignment: 0,
                        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES,
                    };
                    let mut heap = None;
                    // SAFETY: plain creation.
                    unsafe { host.device.CreateHeap(&block, &mut heap) }.unwrap();
                    heaps.push(heap.unwrap());
                    at = 0;
                }
                let mut made = None;
                // SAFETY: a piece of the block no other texture has.
                unsafe {
                    host.device.CreatePlacedResource(
                        heaps.last().unwrap(),
                        at,
                        &d,
                        D3D12_RESOURCE_STATE_COMMON,
                        None,
                        &mut made,
                    )
                }
                .unwrap();
                kept.push(made.unwrap());
                at += info.SizeInBytes;
            }
            let took = clock.elapsed().as_secs_f64() * 1e6 / MANY as f64;
            let each = used(host).saturating_sub(before) as f64 / MANY as f64 / 1024.0;
            line += &format!(" at {} KB: {each:6.1} KB {took:5.1} us |", step / 1024);
            drop(kept);
            drop(heaps);
        }
        eprintln!("{line}");
    }
}
