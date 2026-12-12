//! Fewer people and cars in the world (`VICTORY_CROWD`, `VICTORY_TRAFFIC`): the title's population
//! density getters return their multiplier times ours, so it spawns fewer ambient and scenario
//! peds, road vehicles and parked vehicles. Less of the title's own work (its threads) and fewer
//! draws to translate and draw.
//!
//! Ported from skuza-oss/vodka `225e47f8a` (`apps/larp/src/hooks.rs` `population`,
//! `crates/larp-hle/src/population.rs`, from larpcity/larp #2563), GPL-3.0-or-later. There the
//! scales change live from a menu; here they are set once, at the start.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use victory_game::hooks::Function;

/// The most either scale may be (more people and cars than the title's own).
const MOST: f32 = 1.5;

static ORIG_PED_DESIRED_SCALE: AtomicUsize = AtomicUsize::new(0);
static ORIG_PED_DENSITY: AtomicUsize = AtomicUsize::new(0);
static ORIG_PED_SCENARIO_DENSITY: AtomicUsize = AtomicUsize::new(0);
static ORIG_VEHICLE_DENSITY: AtomicUsize = AtomicUsize::new(0);
static ORIG_VEHICLE_PARKED_DENSITY: AtomicUsize = AtomicUsize::new(0);

/// The scales the hooks multiply by, as `f32` bits: the crowd's capped at 1 for the desired count
/// fraction, the crowd's, the traffic's.
static CROWD_CAP: AtomicU32 = AtomicU32::new(0x3F80_0000);
static CROWD: AtomicU32 = AtomicU32::new(0x3F80_0000);
static TRAFFIC: AtomicU32 = AtomicU32::new(0x3F80_0000);

/// A detour that calls the title's getter and multiplies the `f32` it returns in `xmm0`. Every
/// argument register passes as it is; the flags are kept as vodka's are.
macro_rules! density_hook {
    ($name:ident, $orig:ident, $scale:ident) => {
        #[unsafe(naked)]
        extern "C" fn $name() {
            core::arch::naked_asm!(
                "pushfq",
                "sub rsp, 0x20",
                "call qword ptr [rip + {orig}]",
                "vmulss xmm0, xmm0, dword ptr [rip + {scale}]",
                "add rsp, 0x20",
                "popfq",
                "ret",
                orig = sym $orig,
                scale = sym $scale,
            )
        }
    };
}

density_hook!(ped_desired_scale_hook, ORIG_PED_DESIRED_SCALE, CROWD_CAP);
density_hook!(ped_density_hook, ORIG_PED_DENSITY, CROWD);
density_hook!(ped_scenario_density_hook, ORIG_PED_SCENARIO_DENSITY, CROWD);
density_hook!(vehicle_density_hook, ORIG_VEHICLE_DENSITY, TRAFFIC);
density_hook!(vehicle_parked_density_hook, ORIG_VEHICLE_PARKED_DENSITY, TRAFFIC);

/// `name` (`0..=1.5`, 1 the title's own) if it is set and not 1.
fn asked(name: &str) -> Option<f32> {
    let spec = std::env::var(name).ok()?;
    match spec.trim().parse::<f32>() {
        Ok(v) if v.is_finite() && (0.0..=MOST).contains(&v) => (v != 1.0).then_some(v),
        _ => {
            tracing::warn!("{name}={spec}: expected a number from 0 to {MOST} (1: the title's own); left as it is");
            None
        }
    }
}

/// Detours the population getters of the image at `base` (BLAKE3 `blake3_hex`) for the scales
/// asked for. All of a group's or none.
pub fn population(blake3_hex: &str, base: usize) {
    let (crowd, traffic) = (asked("VICTORY_CROWD"), asked("VICTORY_TRAFFIC"));
    if crowd.is_none() && traffic.is_none() {
        return;
    }
    let Some(p) = victory_game::hooks::population(blake3_hex) else {
        tracing::warn!("hook: no population getters for this build: VICTORY_CROWD and VICTORY_TRAFFIC do nothing");
        return;
    };
    if let Some(c) = crowd {
        CROWD_CAP.store(c.min(1.0).to_bits(), Ordering::Release);
        CROWD.store(c.to_bits(), Ordering::Release);
    }
    if let Some(t) = traffic {
        TRAFFIC.store(t.to_bits(), Ordering::Release);
    }
    let place = |name: &str, f: &Function, hook: usize, slot: &AtomicUsize| -> bool {
        // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
        // code runs yet; the detour checks the entry's bytes.
        match unsafe { victory_loader::detour::detour(base + f.rva, f.entry, f.rip_relative, hook, slot) } {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("hook: {name} at title+{:#x} not placed: {e}", f.rva);
                false
            }
        }
    };
    if let Some(c) = crowd {
        let placed = [
            ("ped desired scale", &p.ped_desired_scale, ped_desired_scale_hook as *const () as usize, &ORIG_PED_DESIRED_SCALE),
            ("ped density", &p.ped_density, ped_density_hook as *const () as usize, &ORIG_PED_DENSITY),
            (
                "ped scenario density",
                &p.ped_scenario_density,
                ped_scenario_density_hook as *const () as usize,
                &ORIG_PED_SCENARIO_DENSITY,
            ),
        ]
        .into_iter()
        .take_while(|&(name, f, hook, slot)| place(name, f, hook, slot))
        .count();
        tracing::info!("the title's crowd density times {c} (VICTORY_CROWD): {placed} of 3 getters hooked");
    }
    if let Some(t) = traffic {
        let placed = [
            ("vehicle density", &p.vehicle_density, vehicle_density_hook as *const () as usize, &ORIG_VEHICLE_DENSITY),
            (
                "vehicle parked density",
                &p.vehicle_parked_density,
                vehicle_parked_density_hook as *const () as usize,
                &ORIG_VEHICLE_PARKED_DENSITY,
            ),
        ]
        .into_iter()
        .take_while(|&(name, f, hook, slot)| place(name, f, hook, slot))
        .count();
        tracing::info!("the title's traffic density times {t} (VICTORY_TRAFFIC): {placed} of 2 getters hooked");
    }
}
