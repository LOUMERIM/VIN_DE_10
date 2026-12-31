//! Diagnostics (`VICTORY_CENSUS=1`; off by default): what the card's memory
//! is used for, by kind, every half minute.
//!
//! Every host resource that is given a name ([`crate::host::name`]) is counted
//! under it, without its numbers, from then until it goes, by the kind of heap
//! it lies in; a second line has the textures the host renders to or writes by
//! shape, with how long ago the last of each was used, and the copies of those
//! the title fills by how long ago they were asked for (not: read by a shader),
//! those no descriptor slot or list holds apart. What the system counts and
//! no line has is memory no name was given to.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{GUID, HRESULT, IUnknown, Interface};

pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CENSUS").is_some_and(|v| v == "1"))
}

/// By heap (`card`, `shared`, …) and name: how many are alive, their bytes.
static KINDS: Mutex<BTreeMap<String, [u64; 2]>> = Mutex::new(BTreeMap::new());

fn kinds() -> std::sync::MutexGuard<'static, BTreeMap<String, [u64; 2]>> {
    KINDS.lock().unwrap_or_else(|e| e.into_inner())
}

/// `name` without what tells one object of a kind from another: a word with a
/// digit in it is a `#`, and what stands between braces is left out.
fn kind(name: &str) -> String {
    let name = name.split(['[', '{']).next().unwrap_or(name);
    let numbered = |w: &str| w.contains(|c: char| c.is_ascii_digit()) && !w.contains(".rs:");
    let words = name.split_whitespace().map(|w| if numbered(w) { "#" } else { w });
    words.collect::<Vec<_>>().join(" ")
}

/// An object the resource holds and lets go of when it goes.
#[repr(C)]
struct Counted {
    methods: &'static [*const (); 3],
    references: AtomicU32,
    kind: String,
    bytes: u64,
}

struct Methods([*const (); 3]);
// SAFETY: function addresses only.
unsafe impl Sync for Methods {}

static COUNTED: Methods = Methods([query as *const (), add_ref as *const (), release as *const ()]);

unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    // SAFETY: COM's arguments.
    unsafe {
        if out.is_null() {
            return HRESULT(0x8000_4003_u32 as i32);
        }
        if iid.as_ref().is_some_and(|iid| *iid == IUnknown::IID) {
            add_ref(this);
            *out = this;
            return HRESULT(0);
        }
        *out = std::ptr::null_mut();
    }
    HRESULT(0x8000_4002_u32 as i32)
}

unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
    // SAFETY: one of ours, alive while a reference to it is.
    unsafe { (*this.cast::<Counted>()).references.fetch_add(1, Ordering::Relaxed) + 1 }
}

unsafe extern "system" fn release(this: *mut c_void) -> u32 {
    // SAFETY: as above; the last reference frees the box it was made as.
    unsafe {
        let left = (*this.cast::<Counted>()).references.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            let gone = Box::from_raw(this.cast::<Counted>());
            if let Some(n) = kinds().get_mut(&gone.kind) {
                n[0] = n[0].saturating_sub(1);
                n[1] = n[1].saturating_sub(gone.bytes);
            }
        }
        left
    }
}

/// Counts `object`, which is called `name`, until it goes. (One named again is
/// counted under its last name.)
pub(crate) fn note(object: &impl Interface, name: &str) {
    const KEY: GUID = GUID::from_u128(0x2b6d1b0e_8f0c_4a53_9d5e_61c3a7f0e4d2);
    let Ok(resource) = object.cast::<ID3D12Resource>() else { return };
    let mut heap = D3D12_HEAP_PROPERTIES::default();
    // SAFETY: plain queries of a live resource.
    let (known, desc) = unsafe { (resource.GetHeapProperties(Some(&mut heap), None).is_ok(), resource.GetDesc()) };
    let place = match heap.Type {
        _ if !known => "tiles",
        D3D12_HEAP_TYPE_DEFAULT => "card",
        D3D12_HEAP_TYPE_CUSTOM if heap.MemoryPoolPreference == D3D12_MEMORY_POOL_L1 => "card",
        _ => "shared",
    };
    let bytes = if desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER {
        desc.Width
    } else {
        // SAFETY: as above.
        crate::host::host().map_or(0, |h| unsafe { h.device.GetResourceAllocationInfo(0, &[desc]) }.SizeInBytes)
    };
    let kind = format!("{place}: {}", kind(name));
    {
        let mut kinds = kinds();
        let n = kinds.entry(kind.clone()).or_default();
        n[0] += 1;
        n[1] += bytes;
    }
    let made = Box::into_raw(Box::new(Counted { methods: &COUNTED.0, references: AtomicU32::new(1), kind, bytes }));
    // SAFETY: a COM object of ours with one reference, which this takes and
    // drops at the end; the resource takes its own.
    unsafe {
        let object = IUnknown::from_raw(made.cast());
        let _ = resource.SetPrivateDataInterface(&KEY, &object);
    }
}

/// [`note`] of a buffer that may get no name: under the line that asked for it.
pub(crate) fn note_from(buffer: &ID3D12Resource, line: &std::panic::Location) {
    if on() {
        let file = line.file().rsplit(['/', '\\']).next().unwrap_or_default();
        note(buffer, &format!("a buffer of {file}:{}", line.line()));
    }
}

/// The lines, if half a minute has passed since the last.
pub(crate) fn say() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if !on() || now.saturating_sub(LAST.load(Ordering::Relaxed)) < 30_000 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    let mb = |b: u64| b as f64 / (1 << 20) as f64;
    let mut all: Vec<(String, [u64; 2])> = kinds().iter().map(|(k, n)| (k.clone(), *n)).collect();
    all.sort_by_key(|(_, n)| std::cmp::Reverse(n[1]));
    let line = |all: &[(String, [u64; 2])]| {
        all.iter().map(|(k, n)| format!("[{k}] {} of {:.0} MB", n[0], mb(n[1]))).collect::<Vec<_>>().join("; ")
    };
    let card: u64 = all.iter().filter(|(k, _)| k.starts_with("card")).map(|(_, n)| n[1]).sum();
    let used = crate::host::host().and_then(|h| h.video_memory()).map_or(0, |m| m[1]);
    tracing::info!(
        "census (VICTORY_CENSUS=1): {:.0} MB of the card in use, {:.0} MB of it with a name; {}",
        mb(used),
        mb(card),
        line(&all[..all.len().min(24)])
    );
    // By shape: how many, their bytes, how long ago one was last used.
    let mut shapes: BTreeMap<String, ([u64; 2], u64)> = BTreeMap::new();
    let mut ages = [[0u64; 2]; 5];
    let mut loose = [[0u64; 2]; 5];
    crate::resource::host_copies(|filled, held, bytes, idle_ms, shape| {
        if filled {
            let age = [1_000, 5_000, 30_000, 120_000].iter().position(|&most| idle_ms < most).unwrap_or(4);
            for n in [&mut ages[age]].into_iter().chain((!held).then_some(&mut loose[age])) {
                n[0] += 1;
                n[1] += bytes;
            }
        } else {
            let e = shapes.entry(shape()).or_insert(([0; 2], u64::MAX));
            e.0[0] += 1;
            e.0[1] += bytes;
            e.1 = e.1.min(idle_ms);
        }
    });
    let mut shapes: Vec<_> = shapes.into_iter().collect();
    shapes.sort_by_key(|(_, n)| std::cmp::Reverse(n.0[1]));
    let idle: u64 = shapes.iter().filter(|(_, n)| n.1 >= 5_000).map(|(_, n)| n.0[1]).sum();
    let told = |(shape, (n, idle)): &(String, ([u64; 2], u64))| {
        format!("{shape}: {} of {:.1} MB, {:.0} s", n[0], mb(n[1]), *idle as f64 / 1000.0)
    };
    tracing::info!(
        "census: textures the host renders to or writes, by shape, and since when none of it was used: {} shapes, {:.0} MB in \
         shapes not used for 5 s; {}",
        shapes.len(),
        mb(idle),
        shapes.iter().take(40).map(told).collect::<Vec<_>>().join("; ")
    );
    let of = |n: &[[u64; 2]; 5]| {
        ["within 1 s", "5 s", "30 s", "2 min", "before"]
            .iter()
            .zip(n)
            .map(|(when, n)| format!("{when} {} of {:.0} MB", n[0], mb(n[1])))
            .collect::<Vec<_>>()
            .join(", ")
    };
    tracing::info!(
        "census: copies of textures the title fills, by when they were last asked for: {}; of them in no slot and no list: {}",
        of(&ages),
        of(&loose)
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_kind_has_no_numbers() {
        assert_eq!(super::kind("title memory 0x1000+0x2000 on the card"), "title memory # on the card");
        assert_eq!(super::kind("texture 64x64 f71 flags 0x4"), "texture # # flags #");
        assert_eq!(super::kind("[0x1, 0x2] fallback"), "");
        assert_eq!(super::kind("a buffer of draw.rs:120"), "a buffer of draw.rs:120");
    }

    #[test]
    fn a_resource_is_counted_until_it_goes() {
        let Some(host) = crate::host::host() else { return };
        let count = || super::kinds().get("shared: a thing counted by a test").copied().unwrap_or_default();
        let (buffer, _) = host.upload_buffer(4096).unwrap();
        super::note(&buffer, "a thing counted by a test");
        assert_eq!(count(), [1, 4096]);
        super::note(&buffer, "a thing counted by a test");
        assert_eq!(count(), [1, 4096]);
        drop(buffer);
        assert_eq!(count(), [0, 0]);
    }
}
