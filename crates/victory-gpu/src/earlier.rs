//! What a buffer held when a step of a simulation began, for programs whose
//! runs read what other runs of theirs write
//! (`victory_shader::emit::SLOT_EARLIER`, `VICTORY_EARLIER`).
//!
//! Before the first run of such a program behind a barrier of the title's, a
//! pass of ours copies the buffer, through the very view the program has, to
//! memory of ours, and the runs up to the next barrier read that. One copy is
//! enough: a list waits for the work before it wherever it takes it anew.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};

const SOURCE: &str = r#"
#define RS "DescriptorTable(UAV(u0)), UAV(u1)"
RWByteAddressBuffer now : register(u0);
RWByteAddressBuffer kept : register(u1);
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint at : SV_DispatchThreadID) {
    uint bytes;
    now.GetDimensions(bytes);
    if (at * 16 < bytes) { kept.Store4(at * 16, now.Load4(at * 16)); }
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    kept: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn make(device: &ID3D12Device, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Pass> {
    let code = crate::host::compile(SOURCE, s!("main"), s!("cs_5_1"))?;
    // SAFETY: the root signature is inside the shader; plain creations.
    unsafe {
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &code)?;
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        let pso = device.CreateComputePipelineState(&desc)?;
        let kept = buffer(u64::from(victory_shader::emit::EARLIER_BYTES)).ok_or_else(windows::core::Error::empty)?;
        Ok(Pass { root, pso, kept })
    }
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = host()?;
        make(&host.device, |bytes| host.uav_buffer(bytes))
            .inspect(|_| tracing::info!("programs that read what other runs of theirs write read a copy (VICTORY_EARLIER)"))
            .inspect_err(|e| tracing::warn!(error = %e, "no copy for programs that read what other runs of theirs write"))
            .ok()
    })
    .as_ref()
}

/// Where the programs find the copy.
pub(crate) fn address() -> Option<u64> {
    // SAFETY: a live buffer.
    pass().map(|p| unsafe { p.kept.GetGPUVirtualAddress() })
}

/// Copies taken.
static TAKEN: AtomicU64 = AtomicU64::new(0);

/// Copies the buffer behind the view `now`, in `list` with its view heap set.
/// Replaces the list's compute root signature and pipeline; false if it
/// recorded nothing.
pub(crate) fn keep(list: &HostList, now: D3D12_GPU_DESCRIPTOR_HANDLE) -> bool {
    let Some(pass) = pass() else {
        return false;
    };
    TAKEN.fetch_add(1, Ordering::Relaxed);
    // SAFETY: an open list with the view's heap set; the pass lives as long
    // as the process.
    unsafe { record(&list.list, pass, now) };
    true
}

/// # Safety
/// An open list with the heap of `now` set; `pass` outlives its execution.
unsafe fn record(list: &ID3D12GraphicsCommandList, pass: &Pass, now: D3D12_GPU_DESCRIPTOR_HANDLE) {
    let wait = [D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() }];
    // SAFETY: the caller's.
    unsafe {
        // (The copy before may still be read by a list before this one.)
        list.ResourceBarrier(&wait);
        list.SetComputeRootSignature(&pass.root);
        list.SetPipelineState(&pass.pso);
        list.SetComputeRootDescriptorTable(0, now);
        list.SetComputeRootUnorderedAccessView(1, pass.kept.GetGPUVirtualAddress());
        list.Dispatch(victory_shader::emit::EARLIER_BYTES / (16 * 64), 1, 1);
        list.ResourceBarrier(&wait);
    }
}

/// For the log: copies taken since the last line.
#[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
pub(crate) fn line(frames: f64) {
    let taken = TAKEN.swap(0, Ordering::Relaxed);
    if taken > 0 {
        tracing::info!("copies for programs that read what other runs of theirs write: {:.2} per frame", taken as f64 / frames.max(1e-9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pass compiles with the system's compiler and the host takes it.
    #[test]
    fn the_pass_builds() {
        let Some(host) = host() else {
            return;
        };
        make(&host.device, |bytes| host.uav_buffer(bytes)).expect("the pass");
    }
}
