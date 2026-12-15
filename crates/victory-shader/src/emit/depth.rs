//! Depth tests before the pixel program, as the console runs them.
//!
//! From larp (gamingwithhomie/larp `85b5b41a9`, the initial import of larp
//! 1c2a608, GPL-3.0-or-later), as kept by VODKA (skuza-oss/vodka
//! `crates/larp-shader/src/emit/lower.rs`, `early_depth`).

use super::container::SigElement;
use crate::native::StageIo;

/// `VICTORY_EARLY_DEPTH=0` leaves the host to pick when it tests depth (the
/// old behaviour: after the program whenever it stores through views or
/// discards). Default on.
pub fn early_depth_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICTORY_EARLY_DEPTH").map_or(true, |v| v.trim() != "0"))
}

/// Whether the console runs a pixel program's depth and stencil tests
/// before the program (`DB_SHADER_CONTROL` bit 12, DEPTH_BEFORE_SHADER: what
/// HLSL's `[earlydepthstencil]` sets), so that the host can be told the same
/// (ShaderFlags ForceEarlyDepthStencil). Not for a program that exports
/// depth, a stencil value or a coverage mask (bits 0 to 2 and 8, or such an
/// output), which the host cannot test before it has run. Without it the
/// host tests after a program that discards or stores through views: it runs
/// the program for pixels the test then rejects, and keeps their stores.
pub(super) fn early_depth(io: &StageIo, outputs: &[SigElement]) -> bool {
    const DEPTH_BEFORE_SHADER: u32 = 1 << 12;
    // Z_EXPORT_ENABLE, STENCIL_TEST_VAL_EXPORT_ENABLE,
    // STENCIL_OP_VAL_EXPORT_ENABLE, MASK_EXPORT_ENABLE.
    const EXPORTS: u32 = 0b111 | 1 << 8;
    let StageIo::Ps { db_shader_control, .. } = io else {
        return false;
    };
    // Coverage, depth, depth less-equal, depth greater-equal, stencil ref.
    early_depth_on()
        && db_shader_control & DEPTH_BEFORE_SHADER != 0
        && db_shader_control & EXPORTS == 0
        && !outputs.iter().any(|o| matches!(o.kind, 14 | 17 | 18 | 19 | 20))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ps(control: u32) -> StageIo {
        StageIo::Ps { inputs: Vec::new(), input_addr: 0, db_shader_control: control, patches: Vec::new() }
    }

    #[test]
    fn only_the_console_bit_without_exports_tests_first() {
        assert!(early_depth(&ps(1 << 12), &[]));
        assert!(!early_depth(&ps(0), &[]));
        for export in [1, 2, 4, 1 << 8] {
            assert!(!early_depth(&ps(1 << 12 | export), &[]), "export bit {export:#x}");
        }
        assert!(!early_depth(&StageIo::None, &[]));
    }
}
