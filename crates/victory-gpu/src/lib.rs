//! D3D12.X on host D3D12.
//!
//! D3D12.X records commands from code inlined into the title, which writes
//! packets into the command list while its put pointer is below a limit and
//! calls the list's method otherwise. Our lists keep the limits at zero, so
//! every command arrives here as a call, to be run on host D3D12. The
//! title's GPU addresses are CPU addresses (console memory is unified).
//!
//! [`device`] is the device object titles create, [`dxgi`] its adapter side,
//! [`resource`] heaps and resources, [`fence`] fences, [`queue`] command
//! queues, [`list`] command allocators and lists, [`descriptor`]
//! descriptor heaps, [`root`] root signatures, [`query`] query heaps,
//! [`signature`] command signatures, [`pipeline`] pipeline states,
//! [`frame`] frame pacing, [`object`] what all console graphics objects
//! share, [`console`] which console model the title sees. Planned:
//! `present` (swap chain).

#[cfg(windows)]
mod ambient;
#[cfg(windows)]
mod earlier;
#[cfg(windows)]
mod lightprobe;
#[cfg(windows)]
mod texlate;
#[cfg(windows)]
mod texstore;
#[cfg(all(windows, feature = "diagnostics"))]
mod capture;
#[cfg(all(windows, test))]
mod cardcheck;
#[cfg(windows)]
mod compose;
pub mod console;
#[cfg(windows)]
mod cool;
#[cfg(all(windows, feature = "diagnostics"))]
mod copystat;
#[cfg(all(windows, feature = "diagnostics"))]
mod faultbook;
#[cfg(feature = "diagnostics")]
mod born;
#[cfg(all(windows, feature = "diagnostics"))]
mod census;
#[cfg(windows)]
mod cores;
pub mod descriptor;
pub mod device;
#[cfg(windows)]
mod draw;
pub mod dxgi;
#[cfg(windows)]
pub mod external;
pub mod fence;
pub mod frame;
pub mod heapfeed;
#[cfg(all(windows, feature = "diagnostics"))]
mod book;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod indirect;
#[cfg(windows)]
mod inplace;
#[cfg(windows)]
mod port;
#[cfg(windows)]
mod port_cbv;
#[cfg(windows)]
pub mod port_descriptors;
#[cfg(windows)]
mod port_journal;
#[cfg(windows)]
mod port_rt;
#[cfg(windows)]
mod land;
pub mod list;
pub mod object;
#[cfg(windows)]
mod mvfg;
#[cfg(windows)]
mod pace;
pub mod pipeline;
#[cfg(windows)]
mod picked;
#[cfg(windows)]
mod pool;
#[cfg(all(windows, feature = "diagnostics"))]
mod popwatch;
#[cfg(windows)]
mod primitive;
pub mod query;
pub mod queue;
#[cfg(all(windows, feature = "diagnostics"))]
pub mod replay;
#[cfg(windows)]
mod residency;
pub mod resource;
#[cfg(all(windows, feature = "diagnostics"))]
mod rootends;
pub mod root;
#[cfg(windows)]
mod safecopy;
#[cfg(windows)]
mod sampler;
#[cfg(windows)]
pub mod shader_cache;
#[cfg(windows)]
mod memory;
mod mesh_indirect;
#[cfg(windows)]
mod shadow;
#[cfg(windows)]
mod tiles;
pub mod signature;
pub mod system;
mod switch;
#[cfg(all(windows, feature = "diagnostics"))]
mod ab;
#[cfg(windows)]
mod tdr;
#[cfg(windows)]
mod texture;
pub mod timeline;
#[cfg(windows)]
mod ahead;
#[cfg(feature = "diagnostics")]
pub use ahead::trail::{image_at as trail_image_at, tell as tell_trail};
#[cfg(windows)]
pub mod quiet;
#[cfg(windows)]
pub mod titlewrite;
#[cfg(windows)]
mod upload;
#[cfg(windows)]
mod watch;
#[cfg(windows)]
mod texback;

#[cfg(windows)]
pub use host::on_failure;

/// Whether `switch` is on now, if it is one of those `VICTORY_AB` turns on and
/// off while the title runs (`ab`).
#[cfg(all(windows, feature = "diagnostics"))]
pub fn switched(switch: &str) -> Option<bool> {
    ab::pick(switch)
}

/// The process's Rust allocator: mimalloc, whose per-thread heaps keep our
/// threads from queueing on the system heap's lock. Before it (the system's
/// `HeapAlloc`), the CPU profile `prof-low-k` (17/12, the cut) had the
/// submitting thread 16 % of its time in the heap, 9.2 % of it waiting for
/// the heap's lock (`take_steps`, `Held::range`), the list threads 8.2 %
/// waiting there, and the heaps' sync, aside and relay threads 4-7 %. As in
/// VODKA v0.4.0 (`apps/larp/src/main.rs`). Only Rust's allocations go through
/// it: the title's, D3D12's and the driver's keep the system heaps, so the
/// memory watch's heap summary no longer sees ours (`copystat`'s count does).
/// Diagnostics builds count every block around it (`copystat::Counting`).
#[cfg(not(all(windows, feature = "diagnostics")))]
#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// mimalloc's options as VODKA sets them (DarlingLucia `03ad2d8`, a low-spec
/// preset): freed pages purged after 200 ms instead of 1000, page memory
/// committed on demand, for a lower commit charge. Ids of `mi_option_e` in
/// the mimalloc v3 that `libmimalloc-sys` 0.1.49 builds (checked against its
/// `c_src/mimalloc/v3/include/mimalloc.h`): `mi_option_purge_delay` = 15,
/// `mi_option_page_commit_on_demand` = 40; check again when it changes.
/// Defaults only: `MIMALLOC_PURGE_DELAY` and `MIMALLOC_PAGE_COMMIT_ON_DEMAND`
/// in the environment still win.
pub fn tune_allocator() {
    const PURGE_DELAY: i32 = 15;
    const PAGE_COMMIT_ON_DEMAND: i32 = 40;
    unsafe extern "C" {
        // Exported by the library the `mimalloc` crate links.
        fn mi_option_set_default(option: i32, value: std::ffi::c_long);
    }
    // SAFETY: valid option ids of the linked mimalloc (above).
    unsafe {
        mi_option_set_default(PURGE_DELAY, 200);
        mi_option_set_default(PAGE_COMMIT_ON_DEMAND, 1);
    }
}

/// What the frame is at (`copystat::phase`), for the sampling profiler.
#[cfg(all(windows, feature = "diagnostics"))]
pub fn frame_phase() -> u32 {
    copystat::phase()
}

/// Frames the title has begun (its frame waits that ended), for logs.
pub fn frames_begun() -> u64 {
    frame::current()
}

/// Command lists the title has sent: a few a frame on its loading screens and
/// menus, some two hundred in the world.
pub fn lists_sent() -> u64 {
    queue::lists_sent()
}
#[cfg(windows)]
pub use inplace::{title_memory_freeing, title_memory_section, title_memory_section_gone, title_memory_view, title_memory_views};
#[cfg(windows)]
pub use shadow::title_memory_write_combined;
#[cfg(windows)]
pub use watch::{
    kernel_writing, title_memory_allocated, title_memory_freed, title_memory_reading, title_memory_remapped,
    Remapping, title_memory_all_remapped, title_memory_all_unmapping, title_memory_remapping, title_memory_splitting, title_memory_unmapping,
    title_memory_written,
    kernel_will_write,
};
