//! Diagnostics, `VICTORY_WARM_RECORD=1`: `victory warm --these <n>,...`
//! records a use of each pipeline the moment it is made, as a draw that
//! waited for it does, and says whether the list closes: in play some lists
//! do not (0x80004005) when a pipeline is used within milliseconds of being
//! made. Once in a list opened before the pipeline was made, as in play, and
//! once in one opened after. Nothing is sent to the card.
//! `VICTORY_WARM_FILL=<MB>`: with so much of the card's memory taken before.

use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use windows::core::Result;

use super::HostPipeline;

pub(super) struct Open {
    _allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
}

pub(super) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("VICTORY_WARM_RECORD").is_some_and(|v| v == "1");
        if on {
            let mb = std::env::var("VICTORY_WARM_FILL").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            eprintln!("the card's memory: {} MB taken", fill(mb));
        }
        on
    })
}

/// Takes `mb` of the card's memory for the life of the process; how much
/// there was to take.
fn fill(mb: u64) -> u64 {
    const EACH: u64 = 128;
    let Some(host) = crate::host::host() else { return 0 };
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: EACH << 20,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: DXGI_FORMAT_UNKNOWN,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut taken = 0;
    while taken < mb {
        let mut buffer: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        let made = unsafe {
            host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut buffer)
        };
        if made.is_err() {
            break;
        }
        std::mem::forget(buffer);
        taken += EACH;
    }
    taken
}

/// An open list, if first uses are recorded.
pub(super) fn open() -> Option<Open> {
    let host = crate::host::host().filter(|_| on())?;
    let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
    // SAFETY: plain creation of our own objects.
    unsafe {
        let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(kind).ok()?;
        let list = host.device.CreateCommandList(0, kind, &allocator, None).ok()?;
        Some(Open { _allocator: allocator, list })
    }
}

/// Records what a draw or dispatch with `p` does and closes the list.
fn used(open: &Open, p: &HostPipeline) -> Result<()> {
    let l = &open.list;
    // SAFETY: an open list of ours that is never sent; live objects.
    unsafe {
        let compute = p.fallback.as_ref().map(|f| &f.compute).or(p.compute.then_some(&p.pso));
        if let Some(pso) = compute {
            l.SetComputeRootSignature(&p.root);
            l.SetPipelineState(pso);
            l.Dispatch(1, 1, 1);
        }
        if !p.compute {
            l.SetGraphicsRootSignature(&p.root);
            l.SetPipelineState(&p.pso);
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            l.DrawInstanced(3, 1, 0, 0);
        }
        l.Close()
    }
}

/// Pipeline `n`, made just now, in the list opened `before` and in a new one.
pub(super) fn say(n: usize, before: Option<Open>, p: &HostPipeline) {
    let Some(before) = before else { return };
    let first = used(&before, p);
    let second = open().map(|after| used(&after, p));
    let told = |r: &Result<()>| r.as_ref().err().map_or("closed".into(), |e| format!("DID NOT CLOSE {:#x}", e.code().0));
    eprintln!("first use of {n}: {}; in a list opened after: {}; {}", told(&first), second.as_ref().map_or("none".into(), told), p.name);
}
