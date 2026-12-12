//! `victory doctor`: what this PC offers that the layer depends on, the
//! checks each profile needs, and the profile that fits (GTAVILOW).
//!
//! It reads only: the adapter's D3D12 features and memory budgets, the
//! machine's memory and commit limit, and free space where the configured
//! game, cache and data folders are. Nothing is started or written.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::Result;
use victory_shader::emit::host::{AdapterReport, adapter_report};

/// Free space below this on a drive the layer writes to is a warning
/// (`docs/gtavilow/DECISIONS.md`, D-007).
const DISK_FLOOR_GB: u64 = 15;
/// The commit limit 16 GB PCs needed to reach the world (upstream #465).
const COMMIT_FLOOR_GB: u64 = 40;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct System {
    pub ram_mb: u64,
    pub ram_free_mb: u64,
    pub commit_limit_mb: u64,
    pub commit_free_mb: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Check {
    pub level: Level,
    pub what: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Profile {
    Low,
    Mid,
    High,
}

impl Profile {
    fn name(self) -> &'static str {
        match self {
            Profile::Low => "low",
            Profile::Mid => "mid",
            Profile::High => "high",
        }
    }
}

fn sm(v: u32) -> String {
    if v == 0 {
        "unknown".into()
    } else {
        format!("{}.{}", v >> 4, v & 0xf)
    }
}

/// The profile this hardware fits: `high` wants a card of 16 GB or more with
/// mesh shaders and 64 GB of RAM; `low` is anything without mesh shaders,
/// under 6 GB of card memory or under 24 GB of RAM.
pub(crate) fn profile(a: &AdapterReport, s: &System) -> Profile {
    let mesh = a.mesh_shader_tier > 0;
    if mesh && a.dedicated_mb >= 15 * 1024 && s.ram_mb >= 60 * 1024 {
        Profile::High
    } else if !mesh || a.dedicated_mb < 6 * 1024 || s.ram_mb < 24 * 1024 {
        Profile::Low
    } else {
        Profile::Mid
    }
}

/// The checks, worst first within the order they are listed in.
pub(crate) fn checks(a: &AdapterReport, s: &System, disks: &[(String, u64)]) -> Vec<Check> {
    let mut out = Vec::new();
    let mut push = |level, what: String| out.push(Check { level, what });
    if a.shader_model >= 0x66 {
        push(
            Level::Ok,
            format!("shader model {} (6.6 needed)", sm(a.shader_model)),
        );
    } else {
        push(
            Level::Fail,
            format!(
                "shader model {}: 6.6 is needed (on Windows 10 the Agility SDK beside victory.exe gives it)",
                sm(a.shader_model)
            ),
        );
    }
    if a.mesh_shader_tier > 0 {
        push(Level::Ok, "mesh shaders".into());
    } else {
        push(
            Level::Warn,
            "no mesh shaders: the mesh-to-compute fallback is needed (GTAVILOW phase 3)".into(),
        );
    }
    if a.wave_lanes_min >= 64 {
        push(
            Level::Warn,
            format!(
                "{}-lane waves only: compute programs that need 32-lane waves are refused (GTAVILOW phase 3)",
                a.wave_lanes_min
            ),
        );
    } else if a.wave_lanes_min > 0 {
        push(
            Level::Ok,
            format!("wave lanes {}-{}", a.wave_lanes_min, a.wave_lanes_max),
        );
    }
    if !a.barycentrics {
        push(
            Level::Warn,
            "no barycentrics: pixel programs that read them take the triangle's centre (an approximation)".into(),
        );
    }
    if a.resource_binding_tier < 3 {
        push(
            Level::Fail,
            format!(
                "resource binding tier {} (3 needed)",
                a.resource_binding_tier
            ),
        );
    }
    if a.dedicated_mb < 6 * 1024 {
        push(
            Level::Warn,
            format!(
                "{} MiB of card memory (budget {} MiB): textures need the low profile's budgets",
                a.dedicated_mb, a.local_budget_mb
            ),
        );
    }
    let commit_gb = s.commit_limit_mb / 1024;
    if commit_gb < COMMIT_FLOOR_GB {
        push(
            Level::Warn,
            format!(
                "commit limit {commit_gb} GB: under {COMMIT_FLOOR_GB} GB the title may run out of memory; grow the pagefile on a fast drive"
            ),
        );
    } else {
        push(Level::Ok, format!("commit limit {commit_gb} GB"));
    }
    if s.ram_mb < 32 * 1024 {
        push(
            Level::Warn,
            format!(
                "{} GB of RAM: the low profile's memory settings are needed",
                s.ram_mb.div_ceil(1024)
            ),
        );
    }
    for (drive, free_gb) in disks {
        if *free_gb < DISK_FLOOR_GB {
            push(
                Level::Warn,
                format!("{drive} has {free_gb} GB free (floor {DISK_FLOOR_GB} GB)"),
            );
        } else {
            push(Level::Ok, format!("{drive} has {free_gb} GB free"));
        }
    }
    out
}

pub(crate) fn render(a: &AdapterReport, s: &System, disks: &[(String, u64)]) -> String {
    let yes = |b: bool| if b { "yes" } else { "no" };
    let mut t = String::new();
    let _ = writeln!(
        t,
        "adapter            : {} (vendor {:#06x}, device {:#06x})",
        a.name, a.vendor_id, a.device_id
    );
    let _ = writeln!(
        t,
        "card memory        : {} MiB dedicated, {} MiB shared",
        a.dedicated_mb, a.shared_mb
    );
    let _ = writeln!(
        t,
        "card budget (OS)   : local {} MiB ({} used), PC memory {} MiB ({} used)",
        a.local_budget_mb, a.local_usage_mb, a.non_local_budget_mb, a.non_local_usage_mb
    );
    let _ = writeln!(t, "shader model       : {}", sm(a.shader_model));
    let _ = writeln!(t, "binding tier       : {}", a.resource_binding_tier);
    let _ = writeln!(
        t,
        "wave lanes         : {}-{}",
        a.wave_lanes_min, a.wave_lanes_max
    );
    let _ = writeln!(t, "mesh shader tier   : {}", a.mesh_shader_tier);
    let _ = writeln!(t, "raytracing tier    : {}", a.raytracing_tier);
    let _ = writeln!(t, "sampler feedback   : {}", a.sampler_feedback_tier);
    let _ = writeln!(t, "16-bit shader ops  : {}", yes(a.native_16bit_ops));
    let _ = writeln!(t, "barycentrics       : {}", yes(a.barycentrics));
    let _ = writeln!(t, "GPU upload heap    : {} (resizable BAR)", yes(a.gpu_upload_heap));
    let _ = writeln!(t, "int64 shader ops   : {}", yes(a.int64_shader_ops));
    let _ = writeln!(
        t,
        "int64 atomics      : typed {}, group shared {}, heap {}",
        yes(a.atomic_int64_typed),
        yes(a.atomic_int64_group_shared),
        yes(a.atomic_int64_heap)
    );
    let _ = writeln!(
        t,
        "RAM                : {} MiB ({} free)",
        s.ram_mb, s.ram_free_mb
    );
    let _ = writeln!(
        t,
        "commit limit       : {} MiB ({} free)",
        s.commit_limit_mb, s.commit_free_mb
    );
    let _ = writeln!(t);
    for c in checks(a, s, disks) {
        let tag = match c.level {
            Level::Ok => "  ok  ",
            Level::Warn => " WARN ",
            Level::Fail => " FAIL ",
        };
        let _ = writeln!(t, "[{tag}] {}", c.what);
    }
    let _ = writeln!(t);
    let _ = writeln!(t, "profile            : {}", profile(a, s).name());
    t
}

#[cfg(windows)]
fn system() -> System {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: a sized structure for the call to fill.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return System::default();
    }
    System {
        ram_mb: m.ullTotalPhys >> 20,
        ram_free_mb: m.ullAvailPhys >> 20,
        commit_limit_mb: m.ullTotalPageFile >> 20,
        commit_free_mb: m.ullAvailPageFile >> 20,
    }
}

/// The drive root of a path, as `C:\`.
fn drive_of(p: &Path) -> Option<String> {
    let s = p.to_string_lossy();
    let b = s.as_bytes();
    (b.len() >= 2 && b[1] == b':').then(|| format!("{}:\\", (b[0] as char).to_ascii_uppercase()))
}

#[cfg(windows)]
fn free_gb(root: &str) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: a NUL-terminated path and an out value; the others may be null.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(free >> 30)
}

#[cfg(windows)]
pub(crate) fn run() -> Result<()> {
    let adapter = adapter_report().map_err(|e| anyhow::anyhow!("no D3D12 device: {e}"))?;
    let system = system();
    let mut places: Vec<PathBuf> = Vec::new();
    if let Ok(cfg) = victory_core::Config::load() {
        places.extend(cfg.game_dir);
        places.push(cfg.cache_dir);
        places.push(cfg.data_dir);
    }
    if let Some(sys) = std::env::var_os("SystemDrive") {
        places.push(PathBuf::from(sys));
    }
    let mut drives: Vec<String> = places.iter().filter_map(|p| drive_of(p)).collect();
    drives.sort();
    drives.dedup();
    let disks: Vec<(String, u64)> = drives
        .into_iter()
        .filter_map(|d| free_gb(&d).map(|f| (d, f)))
        .collect();
    print!("{}", render(&adapter, &system, &disks));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The project's PC as `victory doctor` reads it with the Agility SDK
    /// (docs/gtavilow/HARDWARE.md): RX 580 8 GB, 16 GB of RAM.
    fn rx580() -> (AdapterReport, System) {
        let a = AdapterReport {
            name: "AMD Radeon RX 580 2048SP".into(),
            vendor_id: 0x1002,
            dedicated_mb: 8135,
            shader_model: 0x66,
            resource_binding_tier: 3,
            wave_lanes_min: 64,
            wave_lanes_max: 64,
            mesh_shader_tier: 0,
            local_budget_mb: 7367,
            ..Default::default()
        };
        let s = System {
            ram_mb: 16251,
            commit_limit_mb: 49_019,
            ..Default::default()
        };
        (a, s)
    }

    #[test]
    fn the_project_pc_is_low_and_names_what_it_lacks() {
        let (a, s) = rx580();
        assert_eq!(profile(&a, &s), Profile::Low);
        let c = checks(&a, &s, &[("C:\\".into(), 48)]);
        assert!(c.iter().all(|c| c.level != Level::Fail), "{c:?}");
        let warns: Vec<_> = c
            .iter()
            .filter(|c| c.level == Level::Warn)
            .map(|c| c.what.as_str())
            .collect();
        assert!(warns.iter().any(|w| w.contains("mesh")), "{warns:?}");
        assert!(warns.iter().any(|w| w.contains("64-lane")), "{warns:?}");
        assert!(warns.iter().any(|w| w.contains("RAM")), "{warns:?}");
        assert!(warns.iter().any(|w| w.contains("barycentrics")), "{warns:?}");
        assert!(
            !warns.iter().any(|w| w.contains("card memory")),
            "{warns:?}"
        );
        assert!(!warns.iter().any(|w| w.contains("commit")), "{warns:?}");
    }

    #[test]
    fn a_4_gb_card_is_warned_about() {
        let (mut a, s) = rx580();
        a.dedicated_mb = 4095;
        a.local_budget_mb = 3500;
        let c = checks(&a, &s, &[]);
        assert!(
            c.iter()
                .any(|c| c.level == Level::Warn && c.what.contains("4095 MiB of card memory"))
        );
    }

    #[test]
    fn a_7900_xtx_with_64_gb_is_high() {
        let a = AdapterReport {
            dedicated_mb: 24 * 1024,
            shader_model: 0x68,
            resource_binding_tier: 3,
            wave_lanes_min: 32,
            wave_lanes_max: 64,
            mesh_shader_tier: 1,
            ..Default::default()
        };
        let s = System {
            ram_mb: 64 * 1024 - 300,
            commit_limit_mb: 80_000,
            ..Default::default()
        };
        assert_eq!(profile(&a, &s), Profile::High);
        let mid = System {
            ram_mb: 32 * 1024,
            ..s.clone()
        };
        assert_eq!(profile(&a, &mid), Profile::Mid);
    }

    #[test]
    fn missing_shader_model_and_small_disk_are_reported() {
        let (mut a, mut s) = rx580();
        a.shader_model = 0x65;
        s.commit_limit_mb = 20_000;
        let c = checks(&a, &s, &[("D:\\".into(), 3)]);
        assert!(
            c.iter()
                .any(|c| c.level == Level::Fail && c.what.contains("6.6"))
        );
        assert!(
            c.iter()
                .any(|c| c.level == Level::Warn && c.what.contains("commit limit 19"))
        );
        assert!(
            c.iter()
                .any(|c| c.level == Level::Warn && c.what.contains("D:\\ has 3 GB"))
        );
    }

    #[test]
    fn drives_are_taken_from_paths() {
        assert_eq!(
            drive_of(Path::new(r"c:\victory-data\cache")).as_deref(),
            Some("C:\\")
        );
        assert_eq!(drive_of(Path::new(r"\\server\share")), None);
        assert_eq!(sm(0x66), "6.6");
        assert_eq!(sm(0), "unknown");
    }
}
