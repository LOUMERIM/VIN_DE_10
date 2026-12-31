//! Programs that read, of a buffer they write, what it held before (`VICTORY_EARLIER`, on
//! unless `=0`).
//!
//! The title keeps the hair of every character in one buffer of nodes, a part for each, and
//! gives the parts out anew every frame. Its solver (`CS_SolvePerVertConstraint`) runs once per
//! character with no barrier between the runs: each writes the part its character has now and
//! reads speeds and normals from the part it had the frame before, which is by then another
//! character's. Whoever is late reads another head's hair: a run whose groups the card holds
//! back for a moment throws a strand, or a whole ponytail, across the picture (S51,
//! 2026-12-28, RX 580: the same memory gave another result in 59 runs of 59, and one and the
//! same in 59 of 59 with a wait behind every run). Nothing in the program orders the two, so
//! the console has the race too.
//!
//! So such a program reads the buffer as it was when the step began: every load of the buffers
//! it writes goes to the root UAV [`SLOT_EARLIER`], where the host puts the contents before the
//! first run behind a barrier; the stores go where they went. A lane's own node reads the same
//! either way (its store is the last it does).

use super::super::shader::{EARLIER_BYTES, SLOT_EARLIER};
use super::{Lower, V, pred};
use crate::native::ResourceType;

/// Whether the programs of [`reads_earlier`] are translated so.
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_EARLIER").is_none_or(|v| v != "0"))
}

/// The programs meant, by their name in the container. (The others of the solver read the part
/// of the frame alone.)
const NAME: &[u8] = b"CS_SolvePerVertConstraint_";

/// Whether the program in `container` is one of them.
pub fn reads_earlier(container: &[u8]) -> bool {
    container.windows(NAME.len()).any(|w| w == NAME)
}

thread_local! {
    /// The program being translated on this thread is one.
    static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `translate`, the translation of `container`.
pub(in crate::emit) fn told<T>(container: &[u8], translate: impl FnOnce() -> T) -> T {
    ASKED.set(on() && reads_earlier(container));
    let done = translate();
    ASKED.set(false);
    done
}

/// Whether the program this thread translates is one ([`told`]).
pub(super) fn asked() -> bool {
    ASKED.get()
}

impl Lower<'_> {
    /// The view a raw load of a buffer of `kind` at byte `off` reads instead, and the byte
    /// there; `None` if it reads the buffer itself.
    pub(super) fn earlier(&mut self, kind: Option<ResourceType>, off: V) -> Option<(V, V)> {
        if !asked() || kind != Some(ResourceType::Uav) {
            return None;
        }
        // (A root view has no end of its own: an offset past it stays inside.)
        let c = self.cur;
        let last = self.s.m.i32(EARLIER_BYTES - 16);
        let inside = self.s.m.cmp(c, pred::IULT, off, last);
        let at = self.s.m.select(c, inside, off, last);
        Some((self.s.root_uav_handle(SLOT_EARLIER), at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_solver_that_reads_the_part_before_is_meant() {
        assert!(reads_earlier(b"..CS_SolvePerVertConstraint_00000000_Wrapped.."));
        assert!(!reads_earlier(b"..CS_SolvePerSplineConstraint_00000000_Wrapped.."));
        assert!(!reads_earlier(b""));
    }

    /// A program of one thread that loads a dword of the buffer in its table
    /// and stores it one further, and the root UAVs its translation has.
    fn copies_a_dword(name: &[u8]) -> Vec<u8> {
        use crate::ir;
        use crate::native::*;
        let words = [
            0xBE85_0380u32, // s_mov_b32 s5, 0
            0xF408_0202,    // s_load_dwordx4 s[8:11], s[4:5], 0
            0xFA00_0000,
            0xE030_0000, // buffer_load_dword v0, off, s[8:11], 0
            0x8002_0000,
            0xE070_0004, // buffer_store_dword v0, off, s[8:11], 4
            0x8002_0000,
            0xBF81_0000, // s_endpgm
        ];
        let native = NativeProgram {
            stage: HwStage::Cs,
            wave64: false,
            vgprs: 8,
            layout: vec![RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            }],
            used: vec![UsedResource {
                kind: ResourceType::Uav,
                root: RootType::Table,
                table_offset_dwords: 0,
                lower_bound: 0,
                stride: 0,
                dwords: 4,
                user_data: 4,
                slot: 1,
            }],
            io: StageIo::Cs(ComputeIo { rsrc2: 5 << 1, threads: [1, 1, 1] }),
            code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
        };
        let p = ir::build(&native.code, false, 8).unwrap();
        let st = crate::structure::structure(&p).unwrap();
        let res = crate::resource::track(&p, &native.layout, native.stage, Some(&st)).unwrap();
        let io = crate::io::raise(&p, &native).unwrap();
        let lowered = told(name, || {
            super::super::lower(&super::super::Parts {
                native: &native,
                p: &p,
                st: &st,
                io: &io,
                res: &res,
                inputs: vec![],
                outputs: vec![],
                prims: vec![],
                mesh_stride: 0,
                mesh_as_compute: false,
            })
        })
        .unwrap();
        use crate::emit::validator::Validator;
        if let Ok(mut v) = Validator::load(Validator::default_path().as_deref()) {
            v.validate(&mut lowered.dxil.clone()).expect("DXIL validation");
        }
        lowered.root_uavs
    }

    #[test]
    fn the_solver_loads_from_the_copy_and_others_do_not() {
        assert!(!copies_a_dword(b"CS_Other_").contains(&SLOT_EARLIER));
        assert_eq!(copies_a_dword(b"CS_SolvePerVertConstraint_").contains(&SLOT_EARLIER), on());
    }

    #[test]
    fn a_program_is_told_for_its_own_translation_only() {
        assert!(told(b"CS_SolvePerVertConstraint_", asked) == on());
        assert!(!asked());
        assert!(!told(b"CS_Other_", asked));
    }
}
