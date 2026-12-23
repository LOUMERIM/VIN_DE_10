//! The title's wait for the card, made to stand still
//! (`VICTORY_QUIET_WAIT=1`, off by default).
//!
//! The title waits for a fence by looking at its value in memory
//! (`fence.rs`, `gpu_address`): `monitorx` and `mwaitx`, its processor's wait
//! for a store, some 0.4 ms at a time, then `Sleep(0)`, and again. On the
//! console nothing else wants that core. Here Windows counts all of it as
//! work: half a core, 30 ms of each frame's CPU, the most any one function of
//! the process takes, while the threads that make what the card waits for
//! stand in line for a core.
//!
//! So `Sleep(0)`, called from such a loop that looks at one of our fences,
//! waits here until the fence is where the loop wants it (the loop's own
//! registers say which fence and where), and is awake first when it is.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// The system's `Sleep`.
static REAL: AtomicUsize = AtomicUsize::new(0);

/// The longest a call stands: the loop looks for itself again after it.
const LONGEST: Duration = Duration::from_millis(10);

/// Calls that stood, and how long in all (us), since the last frame line.
static STOOD: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// What the title's import of `name`, which the host has at `address`, is
/// bound to.
pub fn import(name: &str, address: usize) -> usize {
    if name != "Sleep" {
        return address;
    }
    #[cfg(feature = "diagnostics")]
    let on = crate::ab::bit("VICTORY_QUIET_WAIT").is_some() || crate::asked!("VICTORY_QUIET_WAIT");
    #[cfg(not(feature = "diagnostics"))]
    let on = crate::asked!("VICTORY_QUIET_WAIT");
    if !on {
        return address;
    }
    REAL.store(address, Relaxed);
    sleep as *const () as usize
}

/// The title's `Sleep(ms)`: [`slept`] with where it was called from and the
/// caller's `rdi` and `rsi`, which a call leaves as they are.
#[unsafe(naked)]
unsafe extern "system" fn sleep(ms: u32) {
    core::arch::naked_asm!(
        "mov rdx, [rsp]",
        "mov r8, rdi",
        "mov r9, rsi",
        "jmp {slept}",
        slept = sym slept,
    )
}

unsafe extern "system" fn slept(ms: u32, from: usize, at: usize, until: u64) {
    if ms == 0
        && crate::asked!("VICTORY_QUIET_WAIT")
        // SAFETY: the code that called us.
        && unsafe { waits_for_a_store(from) }
        && crate::fence::is_value(at)
    {
        let began = Instant::now();
        // (It has a core at once when the fence is there.)
        let mut first = crate::cores::First::default();
        first.settle(true);
        // SAFETY: the value of a fence the title has.
        unsafe { crate::fence::stand(at, until, LONGEST) };
        first.settle(false);
        if cfg!(feature = "diagnostics") {
            STOOD[0].fetch_add(1, Relaxed);
            STOOD[1].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        }
        return;
    }
    // SAFETY: the system's function, noted by `import`; the caller's call.
    unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(u32)>(REAL.load(Relaxed))(ms) }
}

/// Whether there is an `mwaitx` in the 64 bytes before `from`.
///
/// # Safety
/// `from` is an address in code, a call's return.
unsafe fn waits_for_a_store(from: usize) -> bool {
    const BEFORE: usize = 64;
    if from % 4096 < BEFORE {
        // (Before it lies another page, which may not be there.)
        return false;
    }
    // SAFETY: the same page as code that runs.
    unsafe { std::slice::from_raw_parts((from - BEFORE) as *const u8, BEFORE) }.windows(3).any(|w| w == [0x0f, 0x01, 0xfb])
}

/// The calls that stood per frame and for how long, for the frame-rate line.
#[cfg(feature = "diagnostics")]
pub(crate) fn log(frames: f64) {
    let [calls, us] = [0, 1].map(|i| STOOD[i].swap(0, Relaxed) as f64 / frames.max(1e-9));
    if calls > 0.0 {
        tracing::info!(
            "per frame, the title's waits for the card that stood still instead of spinning (VICTORY_QUIET_WAIT): {calls:.1}, \
             {:.1} ms in all",
            us / 1000.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_for_a_store_is_told_by_its_instruction() {
        #[repr(align(4096))]
        struct Page([u8; 4096]);
        let mut code = Box::new(Page([0x90; 4096]));
        let from = |at: usize, page: &Page| page.0.as_ptr() as usize + at;
        // SAFETY: inside the page.
        unsafe {
            assert!(!waits_for_a_store(from(300, &code)));
            code.0[260..263].copy_from_slice(&[0x0f, 0x01, 0xfb]);
            assert!(waits_for_a_store(from(300, &code)));
            assert!(!waits_for_a_store(from(340, &code)));
            assert!(!waits_for_a_store(from(10, &code)));
        }
    }

    #[test]
    fn the_shim_hands_on_the_callers_registers() {
        static GOT: AtomicU64 = AtomicU64::new(0);
        unsafe extern "system" fn real(ms: u32) {
            GOT.store(u64::from(ms) + 1, Relaxed);
        }
        REAL.store(real as *const () as usize, Relaxed);
        // SAFETY: `Sleep`'s arguments; not from a loop of the kind.
        unsafe { sleep(6) };
        assert_eq!(GOT.load(Relaxed), 7);
    }
}
