//! A host list's D3D12 list, with barrier calls joined
//! (`VICTORY_JOIN_BARRIERS=1`; off by default; A/B-able with
//! `VICTORY_AB=<s>,VICTORY_JOIN_BARRIERS`).
//!
//! The state changes the host asks for (`crate::list::ensure_state`, the
//! aliasing before a texture's first upload) and the title's own barriers
//! wait here instead of going to the list at once; they go, in the order
//! they were asked for, in one call, at the next use of the list for
//! anything else. Every use goes through [`Rec`]'s `Deref`, so nothing is
//! recorded before a barrier asked for earlier. In a replay of capture
//! replay5 joining the calls that had no work between them saved 2.4 ms of
//! 79.5 (2,490 calls joined, 1,619 of them a texture's state change after
//! its upload followed by the next texture's aliasing).
//!
//! What only sets state for the next work (pipeline, root arguments, heaps,
//! viewports, targets) does not end the holding: [`Rec`] has methods of its
//! own for those, which D3D12 orders with barriers in no way. So the waits
//! and state changes ahead of one draw or dispatch go in one call, for which
//! the card stands once. A second wait for every shader write with no work
//! since the first is left out.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use std::ffi::c_void;

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Param;

/// Whether barriers are held now (`VICTORY_JOIN_BARRIERS=1`, or its phase
/// of `VICTORY_AB`).
pub(crate) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_JOIN_BARRIERS") {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_JOIN_BARRIERS").is_some_and(|v| v == "1"))
}

/// Barriers held. Their resources are borrowed: the list's states hold the
/// textures (`HostList::transition`), and the title's barriers name what
/// the title keeps alive until the list has run.
struct Held(Vec<D3D12_RESOURCE_BARRIER>);

// SAFETY: borrowed interface pointers of free-threaded objects.
unsafe impl Send for Held {}

/// Since the last frame-rate line: barrier calls asked for while held, calls
/// made of them, and waits for every shader write left out as said already.
pub(crate) static STATS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

pub(crate) struct Rec {
    list: ID3D12GraphicsCommandList,
    any: AtomicBool,
    held: Mutex<Held>,
}

impl Rec {
    pub(crate) fn new(list: ID3D12GraphicsCommandList) -> Self {
        Self { list, any: AtomicBool::new(false), held: Mutex::new(Held(Vec::new())) }
    }

    /// Records `barriers` now, or holds them for the next use of the list.
    ///
    /// # Safety
    /// As `ResourceBarrier`'s: an open list, live resources.
    pub(crate) unsafe fn barriers(&self, barriers: &[D3D12_RESOURCE_BARRIER]) {
        if barriers.is_empty() {
            return;
        }
        // (`VICTORY_RT_STAMPS=3`: counted against the list's prologue.)
        #[cfg(feature = "diagnostics")]
        crate::host::rtstamps::barriers_recorded(&self.list, barriers.len());
        if !on() {
            // (What was held while it was on goes first.)
            if self.any.load(Relaxed) {
                self.flush();
            }
            // SAFETY: the caller's.
            unsafe { self.list.ResourceBarrier(barriers) };
            #[cfg(feature = "diagnostics")]
            crate::host::layer::look();
            return;
        }
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        // A resource whose state changes again: what is held goes first, so
        // that no call holds two changes of one resource.
        if barriers.iter().filter_map(named).any(|r| held.0.iter().filter_map(named).any(|h| h == r)) {
            // SAFETY: as in `flush`.
            unsafe { self.list.ResourceBarrier(&held.0) };
            #[cfg(feature = "diagnostics")]
            crate::host::layer::look();
            held.0.clear();
            STATS[1].fetch_add(1, Relaxed);
        }
        for b in barriers {
            if waits_for_all(b) && held.0.iter().any(waits_for_all) {
                STATS[2].fetch_add(1, Relaxed);
                continue;
            }
            // SAFETY: a plain copy of the description; nothing is released
            // through it (its pointers are borrowed, `ManuallyDrop`).
            held.0.push(unsafe { std::ptr::read(b) });
        }
        STATS[0].fetch_add(1, Relaxed);
        self.any.store(true, Relaxed);
    }

    /// What is held goes to the list, in one call.
    fn flush(&self) {
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        self.any.store(false, Relaxed);
        if held.0.is_empty() {
            return;
        }
        // SAFETY: the barriers were asked for on this open list, in order;
        // their resources are alive (`Held`).
        unsafe { self.list.ResourceBarrier(&held.0) };
        #[cfg(feature = "diagnostics")]
        crate::host::layer::look();
        held.0.clear();
        STATS[1].fetch_add(1, Relaxed);
    }
}

/// Whether `b` waits for every shader write (it names no resource).
fn waits_for_all(b: &D3D12_RESOURCE_BARRIER) -> bool {
    // SAFETY: the union's member is the one `Type` says; a pointer read.
    b.Type == D3D12_RESOURCE_BARRIER_TYPE_UAV && unsafe { b.Anonymous.UAV.pResource.is_none() }
}

/// What sets state for later work, recorded without what is held (see the
/// module's text): each as the interface's method of its name, with its
/// safety rules.
#[allow(non_snake_case, clippy::missing_safety_doc)]
impl Rec {
    pub(crate) unsafe fn ResourceBarrier(&self, barriers: &[D3D12_RESOURCE_BARRIER]) {
        // SAFETY: the caller's.
        unsafe { self.barriers(barriers) }
    }
    pub(crate) unsafe fn SetPipelineState<P: Param<ID3D12PipelineState>>(&self, pipeline: P) {
        // SAFETY: the caller's.
        unsafe { self.list.SetPipelineState(pipeline) }
    }
    pub(crate) unsafe fn SetDescriptorHeaps(&self, heaps: &[Option<ID3D12DescriptorHeap>]) {
        // SAFETY: the caller's.
        unsafe { self.list.SetDescriptorHeaps(heaps) }
    }
    pub(crate) unsafe fn SetComputeRootSignature<P: Param<ID3D12RootSignature>>(&self, root: P) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRootSignature(root) }
    }
    pub(crate) unsafe fn SetGraphicsRootSignature<P: Param<ID3D12RootSignature>>(&self, root: P) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRootSignature(root) }
    }
    pub(crate) unsafe fn SetComputeRootDescriptorTable(&self, at: u32, table: D3D12_GPU_DESCRIPTOR_HANDLE) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRootDescriptorTable(at, table) }
    }
    pub(crate) unsafe fn SetGraphicsRootDescriptorTable(&self, at: u32, table: D3D12_GPU_DESCRIPTOR_HANDLE) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRootDescriptorTable(at, table) }
    }
    pub(crate) unsafe fn SetComputeRoot32BitConstants(&self, at: u32, n: u32, data: *const c_void, offset: u32) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRoot32BitConstants(at, n, data, offset) }
    }
    pub(crate) unsafe fn SetGraphicsRoot32BitConstants(&self, at: u32, n: u32, data: *const c_void, offset: u32) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRoot32BitConstants(at, n, data, offset) }
    }
    pub(crate) unsafe fn SetComputeRootConstantBufferView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRootConstantBufferView(at, address) }
    }
    pub(crate) unsafe fn SetGraphicsRootConstantBufferView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRootConstantBufferView(at, address) }
    }
    pub(crate) unsafe fn SetComputeRootShaderResourceView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRootShaderResourceView(at, address) }
    }
    pub(crate) unsafe fn SetGraphicsRootShaderResourceView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRootShaderResourceView(at, address) }
    }
    pub(crate) unsafe fn SetComputeRootUnorderedAccessView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetComputeRootUnorderedAccessView(at, address) }
    }
    pub(crate) unsafe fn SetGraphicsRootUnorderedAccessView(&self, at: u32, address: u64) {
        // SAFETY: the caller's.
        unsafe { self.list.SetGraphicsRootUnorderedAccessView(at, address) }
    }
    pub(crate) unsafe fn RSSetViewports(&self, viewports: &[D3D12_VIEWPORT]) {
        // SAFETY: the caller's.
        unsafe { self.list.RSSetViewports(viewports) }
    }
    pub(crate) unsafe fn RSSetScissorRects(&self, rects: &[windows::Win32::Foundation::RECT]) {
        // SAFETY: the caller's.
        unsafe { self.list.RSSetScissorRects(rects) }
    }
    pub(crate) unsafe fn OMSetBlendFactor(&self, factor: Option<&[f32; 4]>) {
        // SAFETY: the caller's.
        unsafe { self.list.OMSetBlendFactor(factor) }
    }
    pub(crate) unsafe fn OMSetStencilRef(&self, reference: u32) {
        // SAFETY: the caller's.
        unsafe { self.list.OMSetStencilRef(reference) }
    }
    pub(crate) unsafe fn IASetPrimitiveTopology(&self, topology: windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY) {
        // SAFETY: the caller's.
        unsafe { self.list.IASetPrimitiveTopology(topology) }
    }
    pub(crate) unsafe fn IASetIndexBuffer(&self, view: Option<*const D3D12_INDEX_BUFFER_VIEW>) {
        // SAFETY: the caller's.
        unsafe { self.list.IASetIndexBuffer(view) }
    }
    pub(crate) unsafe fn IASetVertexBuffers(&self, at: u32, views: Option<&[D3D12_VERTEX_BUFFER_VIEW]>) {
        // SAFETY: the caller's.
        unsafe { self.list.IASetVertexBuffers(at, views) }
    }
}

/// The resource a state change or aliasing names (its interface pointer).
fn named(b: &D3D12_RESOURCE_BARRIER) -> Option<usize> {
    // SAFETY: the union's member is the one `Type` says; a pointer read.
    unsafe {
        let p: Option<&ID3D12Resource> = match b.Type {
            D3D12_RESOURCE_BARRIER_TYPE_TRANSITION => b.Anonymous.Transition.pResource.as_ref(),
            D3D12_RESOURCE_BARRIER_TYPE_ALIASING => b.Anonymous.Aliasing.pResourceAfter.as_ref(),
            _ => None,
        };
        p.map(|r| windows::core::Interface::as_raw(r) as usize)
    }
}

impl std::ops::Deref for Rec {
    type Target = ID3D12GraphicsCommandList;

    /// The list, with what is held recorded first.
    fn deref(&self) -> &ID3D12GraphicsCommandList {
        if self.any.load(Relaxed) {
            self.flush();
        }
        &self.list
    }
}

/// For the frame-rate line.
pub(crate) fn line(frames: f64) {
    let [asked, made, again] = [0, 1, 2].map(|i| STATS[i].swap(0, Relaxed) as f64 / frames);
    if asked > 0.0 {
        tracing::info!(
            "barrier calls per frame (VICTORY_JOIN_BARRIERS): {asked:.0} asked for, {made:.0} made of them; {again:.0} waits for every shader write left out, said already"
        );
    }
}
