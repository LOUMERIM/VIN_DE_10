//! `VICTORY_BVH_SKIP=1` (off by default): with the ray-tracing structure
//! builder off (`VICTORY_BVH_BUILDER` unset, as on the low profile), the
//! executable's three recording calls into `XboxBvhBuilder.dll` return at
//! once: the batched build, the copy and the batched rehydrate.
//!
//! With the builder off the layer already drops every dispatch of its
//! programs (`victory_gpu::pipeline`'s builder, all or none), but each call
//! still records its stages into the title's list: about 2,500 dispatches a
//! frame translated and bound by the layer and then dropped (victory-amd
//! issue #58, after crossducking/RAZDA4A-XEN `61678c5`). The structures they
//! would write are never written either way, so nothing that reads them
//! changes. The prebuild-info call is left alone: it fills in the sizes the
//! title allocates by, on the CPU.
//!
//! The calls are member functions (`this` first), so a function that takes
//! nothing and returns 0 stands in for all three under the x64 calling
//! convention: the caller cleans up, and the rehydrate's HRESULT is S_OK.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// The builder's DLL as the executable imports it.
pub const DLL: &str = "XboxBvhBuilder.dll";

/// The recording calls, by the start of their decorated names.
const RECORDING: [&str; 3] = [
    "?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@",
    "?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@",
    "?RehydrateRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@",
];

/// Whether the switch is on, and the builder is not asked to run.
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("VICTORY_BVH_SKIP").is_ok_and(|v| v.trim() == "1");
        let builder = std::env::var("VICTORY_BVH_BUILDER").is_ok_and(|v| v.trim() == "1");
        if asked && builder {
            tracing::warn!("VICTORY_BVH_SKIP is left out with VICTORY_BVH_BUILDER=1: the builder runs");
        }
        asked && !builder
    })
}

/// Calls skipped since the start.
static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// Calls skipped since the start.
pub fn skipped() -> u64 {
    SKIPPED.load(Ordering::Relaxed)
}

/// What the three recording calls run instead: nothing.
extern "system" fn skip() -> i32 {
    SKIPPED.fetch_add(1, Ordering::Relaxed);
    0
}

/// Whether `name` is one of the recording calls.
fn recording(name: &str) -> bool {
    RECORDING.iter().any(|r| name.starts_with(r))
}

/// For [`DLL`]'s import `name` bound to `original`: the function to bind
/// instead, when the switch is on and the import is a recording call.
pub fn wrap(name: &str, original: usize) -> Option<usize> {
    if original == 0 || !recording(name) || !on() {
        return None;
    }
    tracing::info!(name, "BVH builder call bound to a stand-in that does nothing (VICTORY_BVH_SKIP=1)");
    Some(skip as *const () as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three recording calls as the executable imports them are
    /// matched; the constructor, the prebuild info and the rest are not.
    #[test]
    fn only_the_recording_calls_are_matched() {
        let imported = [
            ("??0XboxBvhBuilder@@QEAA@PEAUID3D12Device11@@_N@Z", false),
            ("??1XboxBvhBuilder@@QEAA@XZ", false),
            (
                "?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList6@@IPEBUD3D12XBOX_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_BATCHED_DESC2@@@Z",
                true,
            ),
            (
                "?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList4@@_K1W4D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE@@@Z",
                true,
            ),
            (
                "?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBuilder@@QEAAXPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS@@PEBUD3D12XBOX_XDXR_STREAM_DESC@@PEAUD3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO@@@Z",
                false,
            ),
            (
                "?RehydrateRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@QEAAJPEAUID3D12GraphicsCommandList8@@IPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@PEB_K@Z",
                true,
            ),
            ("?Set64BitMortonCodes@XboxBvhBuilder@@QEAAX_N@Z", false),
        ];
        for (name, want) in imported {
            assert_eq!(recording(name), want, "{name}");
        }
    }

    /// What stands in returns S_OK and counts.
    #[test]
    fn the_stand_in_returns_zero() {
        let before = skipped();
        assert_eq!(skip(), 0);
        assert!(skipped() > before);
    }
}
