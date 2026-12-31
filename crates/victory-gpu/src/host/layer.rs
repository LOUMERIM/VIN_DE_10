//! Where in our code the errors of D3D12's debug layer come from
//! (`VICTORY_D3D12_DEBUG=1`, diagnostics builds). The messages name objects
//! by address alone: 53,000 of them in 160 s of the title said that some
//! barrier was wrong, and not which (2026-12-25, S42). With the layer on, host
//! objects get their names ([`on`], `super::name`), and after our barriers
//! [`look`] asks whether the layer said something: the stack then says which
//! of our lines it was. (The layer of this Windows does not call back;
//! `ID3D12InfoQueue1` came later.) Another thread's message may be taken for
//! this one's now and then: the counts tell. Each place is told in full once,
//! and again with its count at each doubling.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;
use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;

/// Frames looked at to tell places apart, and places kept.
const DEEP: usize = 24;
const PLACES: usize = 96;

/// How often each message came from each stack.
static SEEN: Mutex<Option<HashMap<(i32, u32), u64>>> = Mutex::new(None);

static QUEUE: OnceLock<ID3D12InfoQueue> = OnceLock::new();
/// The messages there were at the last look.
static LAST: AtomicU64 = AtomicU64::new(0);

/// Whether the debug layer is on.
pub(super) fn on() -> bool {
    QUEUE.get().is_some()
}

/// What the layer says of us that was looked into and is not so, some of it
/// hundreds of times a second (2026-12-25): a title buffer copied to and read
/// behind `place::wait_for_all`, which is no change of state to it; the image
/// `crate::ambient` puts in the place of a depth its passes do not read.
const KNOWN: [D3D12_MESSAGE_ID; 2] = [D3D12_MESSAGE_ID(538), D3D12_MESSAGE_ID(646)];

/// The debug layer of `device` is on: its errors are looked at, but for those
/// [`KNOWN`] and the warnings (`VICTORY_D3D12_DEBUG_ALL=1`: everything).
pub(super) fn listen(device: &ID3D12Device) {
    if let Ok(queue) = device.cast::<ID3D12InfoQueue>() {
        if !std::env::var_os("VICTORY_D3D12_DEBUG_ALL").is_some_and(|v| v == "1") {
            let mut ids = KNOWN;
            let mut below = [D3D12_MESSAGE_SEVERITY_WARNING, D3D12_MESSAGE_SEVERITY_INFO, D3D12_MESSAGE_SEVERITY_MESSAGE];
            let filter = D3D12_INFO_QUEUE_FILTER {
                DenyList: D3D12_INFO_QUEUE_FILTER_DESC {
                    NumIDs: ids.len() as u32,
                    pIDList: ids.as_mut_ptr(),
                    NumSeverities: below.len() as u32,
                    pSeverityList: below.as_mut_ptr(),
                    ..Default::default()
                },
                ..Default::default()
            };
            // SAFETY: the lists outlive the call, which copies them.
            if let Err(e) = unsafe { queue.PushStorageFilter(&filter) } {
                tracing::warn!(error = %e, "the debug layer takes no filter: everything it says is told");
            }
        }
        let _ = QUEUE.set(queue);
        tracing::info!("the debug layer's errors are told with the place in our code they come from");
    }
}

/// After something was recorded: tells the place if the layer said an error.
pub(crate) fn look() {
    let Some(queue) = QUEUE.get() else {
        return;
    };
    // SAFETY: plain queries; a message is read into a buffer of its size.
    unsafe {
        let n = queue.GetNumStoredMessages();
        let last = LAST.swap(n, Relaxed);
        if n <= last {
            return;
        }
        let mut size = 0;
        if queue.GetMessage(n - 1, None, &mut size).is_err() || size == 0 {
            return;
        }
        let mut buffer = vec![0u64; size.div_ceil(8)];
        let message = buffer.as_mut_ptr().cast::<D3D12_MESSAGE>();
        if queue.GetMessage(n - 1, Some(message), &mut size).is_err() {
            return;
        }
        let m = &*message;
        let text = std::slice::from_raw_parts(m.pDescription, m.DescriptionByteLength);
        said(m.Severity, m.ID, &String::from_utf8_lossy(text));
    }
}

/// The lines of a backtrace that name our own code, the innermost first.
pub(super) fn ours(trace: &str) -> String {
    let mut out = Vec::new();
    let mut lines = trace.lines().map(str::trim).peekable();
    while let Some(line) = lines.next() {
        let name = line.split_once(": ").map_or(line, |(_, n)| n);
        if !name.starts_with("victory") || name.contains("host::layer") || name.contains("host::life") {
            continue;
        }
        let at = lines.peek().and_then(|l| l.strip_prefix("at ")).and_then(|l| l.rsplit(['\\', '/']).next()).unwrap_or("?");
        out.push(format!("{name} ({at})"));
        if out.len() == 8 {
            break;
        }
    }
    out.join(" < ")
}

fn said(severity: D3D12_MESSAGE_SEVERITY, id: D3D12_MESSAGE_ID, text: &str) {
    if severity.0 > D3D12_MESSAGE_SEVERITY_ERROR.0 {
        return;
    }
    let mut hash = 0;
    let mut frames = [std::ptr::null_mut(); DEEP];
    // SAFETY: an array of as many places as are asked for.
    unsafe { RtlCaptureStackBackTrace(1, DEEP as u32, frames.as_mut_ptr(), &mut hash) };
    let count = {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        let seen = seen.get_or_insert_with(HashMap::new);
        if seen.len() >= PLACES && !seen.contains_key(&(id.0, hash)) {
            return;
        }
        let n = seen.entry((id.0, hash)).or_default();
        *n += 1;
        *n
    };
    if count.is_power_of_two() && (count == 1 || count >= 64) {
        let place = if count == 1 { ours(&std::backtrace::Backtrace::force_capture().to_string()) } else { String::new() };
        tracing::warn!("LAYER {} from place {hash:08x}, {count} times: {place}; {}", id.0, text.trim_end_matches('\0'));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_trace_is_cut_to_our_own_lines() {
        let trace = "   0: std::backtrace::Backtrace::force_capture\n             at /rustc/x/library/std/src/backtrace.rs:313\n   1: victory_gpu::host::layer::said\n             at C:\\x\\host\\layer.rs:70\n   2: D3D12Core\n   3: victory_gpu::host::place::copy\n             at C:\\x\\host\\place.rs:120\n   4: victory_gpu::draw::Draws::go\n";
        assert_eq!(super::ours(trace), "victory_gpu::host::place::copy (place.rs:120) < victory_gpu::draw::Draws::go (?)");
    }
}
