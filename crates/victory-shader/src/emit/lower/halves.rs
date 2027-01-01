//! Typed buffer accesses that move 16-bit halves as they are (`VICTORY_HALF_VIEWS`, on unless
//! `=0`).
//!
//! The title keeps half floats, and indices beside them, in buffers it views as
//! `R16G16B16A16_UINT` and `R16_UINT`, and its programs move them with
//! `buffer_load_format_d16_*` and `buffer_store_format_d16_*`: on the console each channel's 16
//! bits go as they are, whatever kind the view's format is. By way of 32-bit floats (load as
//! float, `legacyF32ToF16`; `legacyF16ToF32`, store as float) only a float view carries them:
//! through the integer view every value read came out 0. The network that drives the faces
//! works in such buffers, so its output was all zeros and no character's mouth moved (seen by
//! the user on 2026-12-31).
//!
//! So such an access through a view of a table moves unsigned integers, and
//! [`super::super::HostShader::half_views`] names the table's descriptors it is done through:
//! the host shows the program a 16-bit float or signed view there as its unsigned twin.
//!
//! From fxceless/victory-fork#927 by tippythetaidum (in that fork's main as 58de9bf4c), by way
//! of the port in pull request 578 of VIctory-Belobug-AMD (pr0vId3nce, 1a29b5cfc).

use std::collections::{BTreeSet, HashSet};

use super::super::bitcode::{Attr, Bin, V};
use super::{Lower, Numeric, Site, Why, buffer_format};
use crate::gfx10::{Fields, Operand};
use crate::ir::{Inst, Reg, Value};
use crate::native::RootType;
use crate::resource::{Role, Source};

/// Whether halves are moved so.
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HALF_VIEWS").is_none_or(|v| v != "0"))
}

#[cfg(test)]
thread_local! {
    /// The programs lowered on this thread move halves by way of floats, as with
    /// `VICTORY_HALF_VIEWS=0`.
    pub(in crate::emit) static TEST_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the programs of `container` may move halves: the test the shader cache keys on. The
/// code sits compressed in its container, so it is unpacked for this (what a scan of the
/// container's own bytes finds is chance: it missed 21 of the face network's 22 programs).
pub fn may_move_halves(container: &[u8]) -> bool {
    let Ok(c) = crate::Container::parse(container) else {
        return false;
    };
    let part = c.part(crate::FourCC::DXIL).or(c.part(crate::FourCC::ACCC));
    part.and_then(|p| crate::native_programs(p.data).ok())
        .is_some_and(|all| all.iter().any(|p| code_may_move_halves(&p.code)))
}

/// Whether console code has a d16 typed buffer access, or a format load beside something that
/// reads a half float. A literal that looks like one makes it say yes for nothing, which costs
/// one translation.
pub(in crate::emit) fn code_may_move_halves(code: &[u8]) -> bool {
    let (mut load, mut half) = (false, false);
    for w in code.chunks_exact(4) {
        let word = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
        match word >> 26 {
            // MUBUF: buffer_load_format_d16_x to buffer_store_format_d16_xyzw, and
            // buffer_load_format_x to _xyzw.
            0x38 => match word >> 18 & 0xFF {
                0x80..=0x87 => return true,
                0..=3 => load = true,
                _ => {}
            },
            // VOP3P v_fma_mix_f32, _mixlo_f16, _mixhi_f16; VOP3 v_cvt_f32_f16.
            0x33 => half |= matches!(word >> 16 & 0x7F, 0x20..=0x22),
            0x35 => half |= word >> 16 & 0x3FF == 0x18B,
            // VOP1 v_cvt_f32_f16.
            _ => half |= word >> 25 == 0x3F && word >> 9 & 0xFF == 0x0B,
        }
    }
    load && half
}

/// The component type and count of a typed buffer handle: four unsigned integers where the
/// access moves halves, four floats otherwise.
pub(super) const fn component(halves: bool) -> u32 {
    if halves { 0x405 } else { 0x409 }
}

/// The table descriptors a program moves halves through.
#[derive(Default)]
pub(super) struct Halves {
    /// The places every access through which moves halves ([`Lower::find_halves`]).
    only: BTreeSet<(u8, u32)>,
    /// Those of them an access was made through.
    pub(super) used: BTreeSet<(u8, u32)>,
}

impl Lower<'_> {
    /// Finds the places of tables that move halves alone, before the code is lowered.
    pub(super) fn find_halves(&mut self) {
        #[cfg(test)]
        if TEST_OFF.get() {
            return;
        }
        if on() {
            self.moved.only = self.places_read_as_halves();
        }
    }

    /// Whether the typed buffer access `inst` through `src` moves halves; the host is told of
    /// the place.
    pub(super) fn moves_halves(&mut self, src: &Source, inst: &Inst) -> bool {
        let place = self.half_place(src, inst);
        self.moved.used.extend(place);
        place.is_some()
    }

    /// The place `inst` moves halves through, if it does.
    pub(super) fn half_place(&self, src: &Source, inst: &Inst) -> Option<(u8, u32)> {
        if self.moved.only.is_empty() {
            return None;
        }
        // (A d16 access too only where every access does: a whole float read through the same
        // place would see the unsigned twin.)
        self.table_place(src)
            .filter(|p| self.moved.only.contains(p) && self.accesses_halves(inst))
    }

    /// The table descriptor `src` is, as (root parameter, dword in the table), when the code
    /// loads it from a fixed place in a table: the load's own place, not the start of the range
    /// its used-resource entry describes. `None` for a descriptor picked at run time, built in
    /// the code or chosen by control flow.
    fn table_place(&self, src: &Source) -> Option<(u8, u32)> {
        let Source::Loaded { load, first } = src else {
            return None;
        };
        let a = self.scalar.get(load)?;
        let rp = self.x.native.layout.get(a.param)?;
        (rp.root == RootType::Table && a.dynamic.is_none())
            .then(|| (rp.slot, a.offset / 4 + u32::from(*first)))
    }

    /// Whether every use of `value`, a typed buffer load's result, reads one 16-bit half of it
    /// as a half float: a `v_fma_mix*` source with its `op_sel_hi` bit set, or `v_cvt_f32_f16`.
    /// A program that takes a format load apart like that reads a 16-bit integer view on the
    /// console. A use is a read as an operand ([`crate::ir::operand_reads`]): a later write of
    /// the register reads the value only to keep it in the lanes EXEC leaves alone, and a phi
    /// carries it on, its own uses counting. False without a use.
    fn read_only_as_halves(&self, value: Value) -> bool {
        let p = self.x.p;
        let mut used = false;
        let mut seen = HashSet::from([value]);
        let mut todo = vec![value];
        while let Some(value) = todo.pop() {
            for b in &p.blocks {
                for phi in b.phis.iter().filter(|phi| phi.args.contains(&value)) {
                    if seen.insert(phi.value) {
                        todo.push(phi.value);
                    }
                }
                for i in b.insts.iter().filter(|i| i.reads.iter().any(|r| r.1 == value)) {
                    let operands = crate::ir::operand_reads(p, i);
                    let read = |r: &&(Reg, Value)| r.1 == value && operands.contains(&r.0);
                    let regs: Vec<Reg> = i.reads.iter().filter(read).map(|r| r.0).collect();
                    if regs.is_empty() {
                        continue;
                    }
                    used = true;
                    let Fields::Valu(v) = &i.fields else {
                        return false;
                    };
                    match i.name() {
                        "v_cvt_f32_f16" => {}
                        "v_fma_mix_f32" | "v_fma_mixlo_f16" | "v_fma_mixhi_f16" => {
                            let whole = v.src.iter().enumerate().any(|(k, op)| {
                                matches!(*op, Operand::Vector { reg, .. } if regs.contains(&Reg::V(reg)))
                                    && v.opsel_hi >> k & 1 == 0
                            });
                            if whole {
                                return false;
                            }
                        }
                        _ => return false,
                    }
                }
            }
        }
        used
    }

    /// Whether `inst` moves halves by itself: a d16 typed access, or a format load of whole
    /// dwords whose every channel is read only as halves (the head program reads the face
    /// network's output so).
    fn accesses_halves(&self, inst: &Inst) -> bool {
        let name = inst.name();
        if name.starts_with("buffer_") && name.contains("_format_d16_") {
            return true;
        }
        let Fields::Buffer { data: Some(Operand::Vector { reg, .. }), .. } = inst.fields else {
            return false;
        };
        let count = match name.strip_prefix("buffer_load_format_") {
            Some("x") => 1,
            Some("xy") => 2,
            Some("xyz") => 3,
            Some("xyzw") => 4,
            _ => return false,
        };
        (0..count).all(|k| inst.write(Reg::V(reg + k)).is_some_and(|v| self.read_only_as_halves(v)))
    }

    /// The table places every access through which moves halves. One the program reaches
    /// otherwise too is left out (a format load of numbers beside one of halves, a raw or
    /// scalar load, a descriptor chosen by control flow), and so is every place of a table the
    /// program also picks from at run time.
    fn places_read_as_halves(&self) -> BTreeSet<(u8, u32)> {
        let (mut halves, mut other) = (BTreeSet::new(), BTreeSet::new());
        let mut picked = HashSet::new();
        for d in self.x.res.descriptors.iter().filter(|d| d.role != Role::Sampler) {
            let inst = self.x.p.blocks.get(d.site.0).and_then(|b| b.insts.get(d.site.1));
            let half = matches!(d.source, Source::Loaded { .. }) && inst.is_some_and(|i| self.accesses_halves(i));
            for leaf in d.source.leaves() {
                let (Source::Loaded { load, .. } | Source::Fetched { load, .. }) = leaf else {
                    continue;
                };
                let Some(a) = self.scalar.get(load) else {
                    continue;
                };
                if a.dynamic.is_some() || matches!(leaf, Source::Fetched { .. }) {
                    if let Some(rp) = self.x.native.layout.get(a.param)
                        && rp.root == RootType::Table
                    {
                        picked.insert(rp.slot);
                    }
                } else if let Some(place) = self.table_place(leaf) {
                    if half { &mut halves } else { &mut other }.insert(place);
                }
            }
        }
        halves.retain(|p| !other.contains(p) && !picked.contains(&p.0));
        halves
    }

    /// `count` channels of d16 data to store, a dword each, from `vals`, which holds two per
    /// dword, the low half first. As they are where the access moves `halves`. Reached another
    /// way: taken as f16, widened for the 32-bit float store; through a view of an integer
    /// format (`integer`: whether it is one, and whether signed) a 16-bit integer, zero- or
    /// sign-extended (VIctory 4243a96a: the face network keeps its halves in UINT views; its
    /// output was noise). shortcut: that is known of the views a program picks from the heap;
    /// and the handle stays a float one, whose bits the drivers pass.
    pub(super) fn halves_to_store(&mut self, vals: &[V], count: u32, halves: bool, integer: Option<(V, V)>) -> Vec<V> {
        let c = self.cur;
        let (k16, low) = (self.s.m.i32(16), self.s.m.i32(0xFFFF));
        let mut wide = Vec::new();
        for k in 0..count {
            let mut x = vals[(k / 2) as usize];
            if k % 2 == 1 {
                x = self.s.m.bin(c, Bin::LShr, x, k16);
            }
            if halves {
                wide.push(self.s.m.bin(c, Bin::And, x, low));
                continue;
            }
            let f32t = self.s.t.f32;
            let f = self.s.op(c, "legacyF16ToF32", Attr::ReadNone, f32t, 131, &[x]);
            let mut w = self.as_int(f);
            if let Some((int, signed)) = integer {
                let zero_ext = self.s.m.bin(c, Bin::And, x, low);
                let up = self.s.m.bin(c, Bin::Shl, x, k16);
                let sign_ext = self.s.m.bin(c, Bin::AShr, up, k16);
                let n = self.s.m.select(c, signed, sign_ext, zero_ext);
                w = self.s.m.select(c, int, n, w);
            }
            wide.push(w);
        }
        wide
    }

    /// The `count` channels of a typed load's result `r` as d16 data: two per dword, the low
    /// half first, an odd last high half 0. As [`Self::halves_to_store`]: the 16 bits as they
    /// are where the access moves `halves`; else f16, or an `integer` view's low 16 bits.
    pub(super) fn loaded_halves(&mut self, r: V, count: u32, halves: bool, integer: Option<(V, V)>) -> Vec<V> {
        let c = self.cur;
        let i32t = self.s.t.i32;
        let low = self.s.m.i32(0xFFFF);
        let mut xs = Vec::new();
        for ch in 0..count {
            let f = self.s.m.extract(c, r, ch);
            xs.push(if halves {
                self.s.m.bin(c, Bin::And, f, low)
            } else {
                let h = self.s.op(c, "legacyF32ToF16", Attr::ReadNone, i32t, 130, &[f]);
                match integer {
                    Some((int, _)) => {
                        let bits = self.as_int(f);
                        let n = self.s.m.bin(c, Bin::And, bits, low);
                        self.s.m.select(c, int, n, h)
                    }
                    None => h,
                }
            });
        }
        self.pack_halves(&xs)
    }

    /// Channels of buffer format `format`, as [`Self::format_load`] gives
    /// them, as d16 data: 16 bits each, two per dword, low half first (an
    /// odd last high half 0). Integer formats keep their low 16 bits; the
    /// others become f16.
    pub(super) fn d16_channels(&mut self, format: u8, channels: Vec<V>) -> Result<Vec<V>, Why> {
        let (_, numeric) = buffer_format(format).ok_or("a buffer format")?;
        let c = self.cur;
        let mut halves = Vec::new();
        for x in channels {
            halves.push(if matches!(numeric, Numeric::Uint | Numeric::Sint) {
                let m = self.s.m.i32(0xFFFF);
                self.s.m.bin(c, Bin::And, x, m)
            } else {
                let (f, i32t) = (self.as_float(x), self.s.t.i32);
                self.s
                    .op(c, "legacyF32ToF16", Attr::ReadNone, i32t, 130, &[f])
            });
        }
        Ok(self.pack_halves(&halves))
    }

    /// Values of 16 bits, two per dword, low half first (an odd last high half 0).
    fn pack_halves(&mut self, halves: &[V]) -> Vec<V> {
        let c = self.cur;
        let mut out = Vec::new();
        for pair in halves.chunks(2) {
            out.push(match *pair {
                [lo, hi] => {
                    let k16 = self.s.m.i32(16);
                    let hi = self.s.m.bin(c, Bin::Shl, hi, k16);
                    self.s.m.bin(c, Bin::Or, lo, hi)
                }
                [lo] => lo,
                _ => unreachable!("chunks of one or two"),
            });
        }
        out
    }

    /// The component type of the handle made early for the typed access `inst` through the
    /// descriptor at `first` of the load at `load` ([`component`]).
    pub(super) fn typed_component(&self, load: Site, first: u8, inst: &Inst) -> u32 {
        component(self.half_place(&Source::Loaded { load, first }, inst).is_some())
    }
}
