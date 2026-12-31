//! I/O raising (decision 0003): what a program's input registers, its
//! interpolation and its exports mean.
//!
//! Pixel shaders get the VGPRs `SPI_PS_INPUT_ADDR` enables, in a fixed
//! order (barycentrics, then position, front face...). `v_interp_p1` and
//! `v_interp_p2` (and their f16 forms) evaluate an attribute from a pair of
//! barycentrics; `v_interp_mov` reads one vertex's value. After the 32-bit
//! export patch ([`NativeProgram::patched_code`]) exports carry plain
//! 32-bit values: `mrt<n>` is render target n, `mrtz` depth, stencil and
//! sample mask, `null` nothing. A lane whose EXEC bit is clear at the
//! export that ends the program (`done`) is discarded: that export's guard
//! after structurisation.
//!
//! Vertex shaders that run as the hardware VS get the vertex id in v0, the
//! primitive id in v2 and the instance id in v3; the fetch shader loads
//! channel k of each attribute into its VGPR + k. `exp pos0` is the
//! position, `exp param<n>` the output with parameter n.
//!
//! Attributes and outputs are named by their row: a register of the
//! container's signature part.
//!
//! Compute programs get the thread id in the group in v0-v2 and the group
//! id in the SGPRs after the user data, as `COMPUTE_PGM_RSRC2` enables them.
//!
//! Mesh programs run as one NGG stage. The program computes its thread
//! index from the wave index (s3 bits 24-27) and the lane (`v_mbcnt`), and
//! its group id from v5 of the first lane (`v_readfirstlane`: the group
//! times the group size). Lane n exports vertex n (`exp pos`, `exp param`)
//! and primitive n (`exp prim`: 9-bit vertex indices at bits 0, 10, 20,
//! each with an edge flag above it, bit 31 culls); `param` entries with
//! bit 7 are per-primitive outputs. One lane sends the output counts
//! (`s_sendmsg` GS_ALLOC_REQ, m0 = vertices | primitives << 12).

use crate::ShaderError;
use crate::gfx10::{Dpp, Fields, Operand};
use crate::ir::{Exit, Inst, Program, Reg, Value, operand_reads};
use crate::native::{HwStage, NativeProgram, PsInput, StageIo, Usage};
use crate::resource::Site;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    VertexId,
    PrimitiveId,
    InstanceId,
    /// A vertex attribute the fetch shader loads.
    Attribute {
        row: u8,
        channel: u8,
    },
    /// `index` 0 is i, 1 is j (2 the pull model's w).
    Barycentric {
        kind: Barycentric,
        index: u8,
    },
    /// Pixel position channel (0-3: x, y, z, w).
    Position(u8),
    FrontFace,
    /// Sample id and other bits.
    Ancillary,
    SampleCoverage,
    FixedPosition,
    LineStipple,
    /// Compute: thread-group id component (an SGPR).
    GroupId(u8),
    /// Compute: thread id within the group, component (a VGPR).
    ThreadIdInGroup(u8),
    /// Compute: the thread-group info SGPR (wave index and count).
    GroupInfo,
    /// Mesh: v5, the group id times the group size (read as uniform).
    MeshGroup,
    /// Mesh: s3, the wave's index in the group in bits 24-27.
    MergedWaveInfo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Barycentric {
    PerspectiveSample,
    PerspectiveCenter,
    PerspectiveCentroid,
    PerspectivePullModel,
    LinearSample,
    LinearCenter,
    LinearCentroid,
}

/// The pixel input VGPRs in hardware order: one entry per
/// `SPI_PS_INPUT_ADDR` bit.
const PS_VGPRS: [(u8, Option<Barycentric>); 16] = [
    (2, Some(Barycentric::PerspectiveSample)),
    (2, Some(Barycentric::PerspectiveCenter)),
    (2, Some(Barycentric::PerspectiveCentroid)),
    (3, Some(Barycentric::PerspectivePullModel)),
    (2, Some(Barycentric::LinearSample)),
    (2, Some(Barycentric::LinearCenter)),
    (2, Some(Barycentric::LinearCentroid)),
    (1, None), // line stipple
    (1, None), // position x
    (1, None), // y
    (1, None), // z
    (1, None), // w
    (1, None), // front face
    (1, None), // ancillary
    (1, None), // sample coverage
    (1, None), // fixed-point position
];

fn ps_system(bit: usize) -> Input {
    match bit {
        7 => Input::LineStipple,
        8..=11 => Input::Position(bit as u8 - 8),
        12 => Input::FrontFace,
        13 => Input::Ancillary,
        14 => Input::SampleCoverage,
        _ => Input::FixedPosition,
    }
}

/// An attribute channel of the input signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attribute {
    pub usage: Usage,
    pub row: u8,
    pub channel: u8,
    /// The upper f16 half of the channel (packed fp16 inputs).
    pub high: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Interp {
    /// This site's result (`v_interp_p2*`) is the attribute interpolated
    /// with `barycentric`; `first` are the `v_interp_p1*` halves it
    /// completes (one per path where the compiler shares a first half).
    Interpolated {
        attribute: Attribute,
        barycentric: Barycentric,
        first: Vec<Site>,
    },
    /// One vertex's value (`v_interp_mov_f32`), as encoded: 0 for P10,
    /// 1 for P20, 2 for P0 (the provoking vertex).
    Vertex { attribute: Attribute, vertex: u8 },
    /// A half of an interpolation whose i or j is computed rather than
    /// loaded: each half evaluates as the hardware does, from the
    /// attribute's vertex values (`v_interp_p1*`: P0 + i P10, with P10 =
    /// P1 - P0; `v_interp_p2*`: its old dst + j P20, with P20 = P2 - P0).
    Weighted { attribute: Attribute },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Color(u8),
    /// Depth, stencil, sample mask (channels as `DB_SHADER_CONTROL` enables).
    Depth,
    Null,
    Position(u8),
    Param {
        usage: Usage,
        row: u8,
    },
    /// `param0` of a vertex shader without outputs: the hardware wants one
    /// parameter export regardless.
    Unread,
    /// The primitive export of a merged or mesh stage.
    Primitive,
    /// A mesh program's per-primitive output (a row of `PSG1`).
    PrimitiveParam {
        usage: Usage,
        row: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub site: Site,
    pub target: Target,
    /// Per channel, as the instruction enables them.
    pub values: [Option<Value>; 4],
    /// Two f16 values per dword.
    pub compressed: bool,
    /// The program's last export (for pixels: kills the lanes not in EXEC).
    pub done: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Io {
    /// Input values the hardware loads, with their meaning; other VGPRs
    /// read before written hold undefined values.
    pub inputs: Vec<(Value, Input)>,
    pub interps: Vec<(Site, Interp)>,
    pub exports: Vec<Export>,
    /// Compute: how many SGPRs the hardware initializes
    /// ([`ComputeIo::initialized_sgprs`](crate::native::ComputeIo::initialized_sgprs)).
    pub initialized_sgprs: Option<u8>,
}

/// Raises the I/O of `p`, built from `native`'s patched code. Fails for
/// stages whose stage data is not read and on constructs not covered yet.
pub fn raise(p: &Program, native: &NativeProgram) -> Result<Io, ShaderError> {
    let unsupported = |offset, what| ShaderError::Unsupported { offset, what };
    let (loaded, ps_inputs, params) = match (&native.io, native.stage) {
        (
            StageIo::Ps {
                inputs, input_addr, ..
            },
            HwStage::Ps,
        ) => {
            // A pixel shader exports no parameters; `[]` never reaches `Unread`.
            let loaded = ps_vgprs(*input_addr)
                .into_iter()
                .map(|(r, i)| (Reg::V(r), i))
                .collect();
            (loaded, &inputs[..], &[][..])
        }
        (StageIo::Vs { inputs, outputs }, HwStage::Vs) => {
            let mut loaded = vec![
                (Reg::V(0), Input::VertexId),
                (Reg::V(2), Input::PrimitiveId),
                (Reg::V(3), Input::InstanceId),
            ];
            for i in inputs {
                for channel in (0..4).filter(|c| i.mask >> c & 1 != 0) {
                    let input = Input::Attribute {
                        row: i.row,
                        channel,
                    };
                    loaded.push((Reg::V(i.vgpr + channel), input));
                }
            }
            (loaded, &[][..], &outputs[..])
        }
        // Compute: thread ids in v0-v2, group ids and the group info in the
        // SGPRs after the user data.
        (StageIo::Cs(cs), HwStage::Cs) => {
            let (ids, info) = cs.system_sgprs();
            let mut loaded: Vec<(Reg, Input)> = (0..cs.thread_id_vgprs())
                .map(|c| (Reg::V(c), Input::ThreadIdInGroup(c)))
                .collect();
            for (c, s) in ids.into_iter().enumerate() {
                if let Some(s) = s {
                    loaded.push((Reg::S(s), Input::GroupId(c as u8)));
                }
            }
            loaded.extend(info.map(|s| (Reg::S(s), Input::GroupInfo)));
            (loaded, &[][..], &[][..])
        }
        (StageIo::Ms(ms), HwStage::Ms) => {
            // The group input, and the phis that may carry it past a join.
            let mut group: Vec<Value> = p
                .inputs
                .iter()
                .filter(|i| i.0 == Reg::V(5))
                .map(|i| i.1)
                .collect();
            // No lane is active over the EXEC-zero edge of s_cbranch_execz or
            // _execnz, the same case as a partial-EXEC write below.
            let no_lanes = |q: usize, b: usize| match (
                p.blocks[q].insts.last().map(Inst::name),
                p.blocks[q].exit,
            ) {
                (Some("s_cbranch_execz"), Exit::Branch { taken, not_taken }) => {
                    taken == b && not_taken != b
                }
                (Some("s_cbranch_execnz"), Exit::Branch { taken, not_taken }) => {
                    not_taken == b && taken != b
                }
                _ => false,
            };
            while let Some(v) = p
                .blocks
                .iter()
                .enumerate()
                .flat_map(|(b, k)| k.phis.iter().map(move |f| (b, f)))
                .find_map(|(b, f)| {
                    let mut args = f.args.iter().zip(&p.blocks[b].preds);
                    let carried = args.any(|(a, &q)| group.contains(a) && !no_lanes(q, b));
                    (carried && !group.contains(&f.value)).then_some(f.value)
                })
            {
                group.push(v);
            }
            // The group input holds the same value in every lane only as the
            // first lane reads it. A write to v5 reads its old value too, which
            // only lanes outside EXEC keep.
            // shortcut: writes that may keep the old v5 in active lanes
            // (v_fmac_f32's accumulator, a 16-bit half or d16 load,
            // v_writelane_b32, v_movreld_b32, DPP that skips lanes) and
            // partial-EXEC writes pass; check those too if a mesh program
            // writes v5 that way.
            let per_lane = p.blocks.iter().flat_map(|b| &b.insts).find(|i| {
                i.read(Reg::V(5)).is_some_and(|v| group.contains(&v))
                    && i.name() != "v_readfirstlane_b32"
                    && (i.write(Reg::V(5)).is_none() || operand_reads(p, i).contains(&Reg::V(5)))
            });
            if let Some(i) = per_lane {
                return Err(unsupported(
                    i.machine.offset,
                    "the mesh group input read per lane",
                ));
            }
            let loaded = vec![
                (Reg::V(5), Input::MeshGroup),
                (Reg::S(3), Input::MergedWaveInfo),
            ];
            (loaded, &[][..], &ms.outputs[..])
        }
        _ => return Err(unsupported(0, "I/O of this stage")),
    };
    let inputs: Vec<(Value, Input)> = p
        .inputs
        .iter()
        .filter_map(|&(reg, v)| loaded.iter().find(|l| l.0 == reg).map(|l| (v, l.1)))
        .collect();
    let input_of = |v: Value| inputs.iter().find(|i| i.0 == v).map(|i| i.1);
    let attribute = |inst: &Inst, attr: &Operand| match *attr {
        Operand::Attr { index, chan, high } => ps_inputs
            .iter()
            .find(|i: &&PsInput| i.attr == index)
            .map(|i| Attribute {
                usage: i.usage,
                row: i.row,
                channel: chan,
                high,
            })
            .ok_or(unsupported(
                inst.machine.offset,
                "an interpolated attribute the stage data does not list",
            )),
        _ => Err(unsupported(inst.machine.offset, "an interpolation operand")),
    };
    // A VGPR value's barycentric kind and index, if it is one as loaded.
    let barycentric = |v: Option<Value>| match v.and_then(input_of) {
        Some(Input::Barycentric { kind, index }) => Some((kind, index)),
        _ => None,
    };

    let mut io = Io {
        inputs: inputs.clone(),
        initialized_sgprs: match &native.io {
            StageIo::Cs(cs) => Some(cs.initialized_sgprs()),
            _ => None,
        },
        ..Io::default()
    };
    let defs: std::collections::HashMap<Value, Site> = p
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(b, block)| {
            block
                .insts
                .iter()
                .enumerate()
                .flat_map(move |(i, inst)| inst.writes.iter().map(move |w| (w.1, (b, i))))
        })
        .collect();
    let phis: std::collections::HashMap<Value, (usize, usize)> = p
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(b, block)| {
            block
                .phis
                .iter()
                .enumerate()
                .map(move |(i, phi)| (phi.value, (b, i)))
        })
        .collect();
    let halves = Halves {
        p,
        defs: &defs,
        phis: &phis,
    };
    let mut first_halves = Vec::new();
    for (b, block) in p.blocks.iter().enumerate() {
        for (i, inst) in block.insts.iter().enumerate() {
            let site = (b, i);
            let at = inst.machine.offset;
            let name = inst.name();
            match &inst.fields {
                Fields::Vintrp { dst, src, attr } => {
                    let attribute = attribute(inst, attr)?;
                    match (name, *src) {
                        ("v_interp_mov_f32", Operand::Const(vertex)) => {
                            io.interps
                                .push((site, Interp::Vertex { attribute, vertex }));
                        }
                        ("v_interp_p1_f32", _) => first_halves.push((site, attribute)),
                        ("v_interp_p2_f32", Operand::Vector { reg, .. }) => {
                            let Operand::Vector { reg: d, .. } = *dst else {
                                return Err(unsupported(at, "an interpolation operand"));
                            };
                            // The first half's result is this one's old dst.
                            let interp = halves
                                .pair(
                                    attr,
                                    inst.read(Reg::V(d)),
                                    inst.read(Reg::V(reg)),
                                    &barycentric,
                                )
                                .map_err(|what| unsupported(at, what))?;
                            push_pair(&mut io, site, interp, attribute);
                        }
                        _ => return Err(unsupported(at, "an interpolation form")),
                    }
                }
                Fields::Valu(v) if name.starts_with("v_interp_") => match name {
                    "v_interp_p1ll_f16" => {
                        first_halves.push((site, attribute(inst, &v.src[0])?));
                    }
                    "v_interp_p2_f16" => {
                        let attribute = attribute(inst, &v.src[0])?;
                        let read = |k: usize| match v.src.get(k) {
                            Some(&Operand::Vector { reg, .. }) => inst.read(Reg::V(reg)),
                            _ => None,
                        };
                        let interp = halves
                            .pair(&v.src[0], read(2), read(1), &barycentric)
                            .map_err(|what| unsupported(at, what))?;
                        push_pair(&mut io, site, interp, attribute);
                    }
                    _ => return Err(unsupported(at, "an interpolation form")),
                },
                Fields::Exp {
                    target,
                    src,
                    compr,
                    done,
                    ..
                } => {
                    let target = match *target {
                        t @ 0..=7 => Target::Color(t),
                        8 => Target::Depth,
                        9 => Target::Null,
                        t @ 12..=16 => Target::Position(t - 12),
                        20 => Target::Primitive,
                        32 if params.is_empty() => Target::Unread,
                        t @ 32..=63 => {
                            // Bit 7: a mesh program's per-primitive output.
                            let o = params.iter().find(|o| o.param & 0x7F == t - 32).ok_or(
                                unsupported(at, "a parameter export the stage data does not list"),
                            )?;
                            let (usage, row) = (o.usage, o.row);
                            if o.param & 0x80 != 0 {
                                Target::PrimitiveParam { usage, row }
                            } else {
                                Target::Param { usage, row }
                            }
                        }
                        _ => return Err(unsupported(at, "an export target")),
                    };
                    let values = src.map(|s| match s {
                        Some(Operand::Vector { reg, .. }) => inst.read(Reg::V(reg)),
                        _ => None,
                    });
                    io.exports.push(Export {
                        site,
                        target,
                        values,
                        compressed: *compr,
                        done: *done,
                    });
                }
                _ => {}
            }
        }
    }
    if first_halves.is_empty() {
        return Ok(io);
    }
    // A loaded i/j pair normally becomes one host interpolation: its first
    // half need not be evaluated. A first half also read as data (or used
    // without a second half) must keep P0 + i * P10. Follow phi uses too,
    // without forcing ordinary pairs to read per-vertex attributes.
    let folded: std::collections::HashSet<_> = io
        .interps
        .iter()
        .filter_map(|(s, i)| matches!(i, Interp::Interpolated { .. }).then_some(*s))
        .collect();
    let partial = Partial::new(p, &folded, &defs, &phis);
    for (site, attribute) in first_halves {
        if !io.interps.iter().any(|(s, _)| *s == site) && partial.read(site) {
            io.interps.push((site, Interp::Weighted { attribute }));
        }
    }
    Ok(io)
}

/// The two dwords of EXEC an instruction runs under.
type Mask = (Option<Value>, Option<Value>);

fn mask(inst: &Inst) -> Mask {
    let word = |i| inst.read(Reg::S(crate::ir::EXEC + i));
    (word(0), word(1))
}

/// Where the results of first halves go besides the second halves that
/// complete them.
///
/// Every write to a VGPR also reads its old value, for the lanes that skip
/// the write. Compilers reuse a first half's register as soon as its second
/// half is done, so that read alone says nothing: with it counted, reusing
/// the register made the whole attribute row constant, and on a host without
/// barycentrics (Polaris) one value per triangle (the facets of the cell's
/// curtain: its normal and tangent).
struct Partial<'a> {
    p: &'a Program,
    defs: &'a std::collections::HashMap<Value, Site>,
    phis: &'a std::collections::HashMap<Value, (usize, usize)>,
    /// Who reads a value, and as which register.
    uses: std::collections::HashMap<Value, Vec<(Site, Reg)>>,
    /// The phis a value goes into: the block, the phi and the edge.
    joins: std::collections::HashMap<Value, Vec<(usize, Value, usize)>>,
    /// The answers of [`Self::word_within`].
    known: std::cell::RefCell<std::collections::HashMap<(Value, Value), bool>>,
}

/// Lanes that hold a first half's result: none outside any mask of `born`,
/// and none inside a mask of `over` (those a later write ran under).
#[derive(Clone, PartialEq)]
struct Held {
    born: Vec<Mask>,
    over: Vec<Mask>,
}

impl Held {
    /// Whether every lane `other` may mean is one this may mean.
    fn covers(&self, other: &Self) -> bool {
        self.born.iter().all(|m| other.born.contains(m)) && self.over.iter().all(|m| other.over.contains(m))
    }
}

impl<'a> Partial<'a> {
    /// The states and masks one question looks at before it is answered
    /// with yes, the answer that is right for any program.
    const PATIENCE: usize = 2048;

    /// `folded`: the second halves evaluated with their first ones, whose
    /// reads do not count.
    fn new(
        p: &'a Program,
        folded: &std::collections::HashSet<Site>,
        defs: &'a std::collections::HashMap<Value, Site>,
        phis: &'a std::collections::HashMap<Value, (usize, usize)>,
    ) -> Self {
        let mut uses: std::collections::HashMap<_, Vec<_>> = std::collections::HashMap::new();
        let mut joins: std::collections::HashMap<_, Vec<_>> = std::collections::HashMap::new();
        for (b, block) in p.blocks.iter().enumerate() {
            for phi in &block.phis {
                for (edge, &arg) in phi.args.iter().enumerate() {
                    joins.entry(arg).or_default().push((b, phi.value, edge));
                }
            }
            for (i, inst) in block.insts.iter().enumerate() {
                if folded.contains(&(b, i)) {
                    continue;
                }
                for &(reg, v) in &inst.reads {
                    uses.entry(v).or_default().push(((b, i), reg));
                }
            }
        }
        Self {
            p,
            defs,
            phis,
            uses,
            joins,
            known: Default::default(),
        }
    }

    /// Whether anything may read what the first half at `site` wrote.
    fn read(&self, site: Site) -> bool {
        let first = &self.p.blocks[site.0].insts[site.1];
        let held = Held {
            born: vec![mask(first)],
            over: Vec::new(),
        };
        let mut open: Vec<(Value, Held)> = first.writes.iter().map(|w| (w.1, held.clone())).collect();
        let mut seen: std::collections::HashMap<Value, Vec<Held>> = std::collections::HashMap::new();
        let mut patience = Self::PATIENCE;
        while let Some((v, held)) = open.pop() {
            let known = seen.entry(v).or_default();
            if known.iter().any(|k| k.covers(&held)) {
                continue;
            }
            known.push(held.clone());
            if patience == 0 {
                return true;
            }
            patience -= 1;
            for &((b, i), reg) in self.uses.get(&v).into_iter().flatten() {
                let inst = &self.p.blocks[b].insts[i];
                let lanes = mask(inst);
                let operand = crate::ir::operand_reads(self.p, inst).contains(&reg);
                if operand && across_lanes(inst) {
                    // It may read a lane that is off.
                    return true;
                }
                if held.over.iter().any(|&m| self.within(lanes, m)) {
                    // These lanes hold a later value; a write in them leaves
                    // the others as they are.
                    if let Some(next) = inst.write(reg) {
                        open.push((next, held.clone()));
                    }
                    continue;
                }
                if operand || !overwrites(inst) {
                    return true;
                }
                if held.born.iter().any(|&m| self.within(m, lanes)) {
                    continue;
                }
                let Some(next) = inst.write(reg) else {
                    return true;
                };
                let mut held = held.clone();
                if lanes.0.is_some() {
                    held.over.push(lanes);
                    held.over.extend(self.completed(lanes, &held.over));
                }
                open.push((next, held));
            }
            for &(b, phi, edge) in self.joins.get(&v).into_iter().flatten() {
                open.push((phi, self.along(&held, b, edge)));
            }
        }
        false
    }

    /// The mask that `lanes` completes, the other side of an if: it is that
    /// mask without the lanes of one in `over`.
    fn completed(&self, lanes: Mask, over: &[Mask]) -> Option<Mask> {
        let (low, high) = (self.rest(lanes.0?)?, lanes.1.map(|v| self.rest(v)));
        let (whole, taken) = match high {
            Some(high) => {
                let high = high?;
                ((Some(low.0), Some(high.0)), (Some(low.1), Some(high.1)))
            }
            None => ((Some(low.0), None), (Some(low.1), None)),
        };
        over.iter().any(|&m| self.within(taken, m)).then_some(whole)
    }

    /// The dwords `a` and `b` of a mask made as the lanes of `a` not in `b`
    /// (or in one of the two only, which with `b` are at least those of `a`).
    fn rest(&self, mut v: Value) -> Option<(Value, Value)> {
        for _ in 0..8 {
            let &(block, i) = self.defs.get(&v)?;
            let inst = &self.p.blocks[block].insts[i];
            let &(Reg::S(to), _) = inst.writes.iter().find(|w| w.1 == v)? else {
                return None;
            };
            let Fields::Sop { dst, src, .. } = &inst.fields else {
                return None;
            };
            let name = inst.name();
            let saves = name.contains("saveexec");
            let word = match *dst {
                Some(Operand::Scalar { code, .. }) if !saves => to - code,
                _ => to.checked_sub(crate::ir::EXEC)?,
            };
            let operand = |n: usize| match src.get(n)? {
                &Operand::Scalar { code, .. } => inst.read(Reg::S(code + word)),
                _ => None,
            };
            let exec = inst.read(Reg::S(crate::ir::EXEC + word));
            match name.trim_end_matches("_b64").trim_end_matches("_b32") {
                "s_mov" => v = operand(0)?,
                "s_andn2" | "s_xor" => return Some((operand(0)?, operand(1)?)),
                "s_andn2_saveexec" | "s_xor_saveexec" => return Some((operand(0)?, exec?)),
                "s_andn1_saveexec" => return Some((exec?, operand(0)?)),
                _ => return None,
            }
        }
        None
    }

    /// `held` past an edge into block `b`: by this way a mask that joins
    /// others there is the one that came along it, so it bounds the lanes as
    /// that one did. An edge back starts another run of the loop, in which
    /// the names made inside it are other masks.
    fn along(&self, held: &Held, b: usize, edge: usize) -> Held {
        let block = &self.p.blocks[b];
        let from = block.preds[edge];
        let mut next = held.clone();
        if from >= b {
            let inside = self.inside(b, from);
            let made = |v: Value| {
                let at = self.defs.get(&v).or_else(|| self.phis.get(&v));
                at.is_some_and(|at| inside.contains(&at.0))
            };
            let stays = |m: &Mask| !m.0.is_some_and(made) && !m.1.is_some_and(made);
            next.born.retain(stays);
            next.over.retain(stays);
        }
        let wide = held.born.iter().chain(&held.over).any(|m| m.1.is_some());
        for low in &block.phis {
            let Reg::S(s) = low.reg else { continue };
            let high = if wide {
                let high = block.phis.iter().find(|p| s & 1 == 0 && p.reg == Reg::S(s + 1));
                let Some(high) = high else { continue };
                Some(high)
            } else {
                None
            };
            let came = (Some(low.args[edge]), high.map(|p| p.args[edge]));
            let here = (Some(low.value), high.map(|p| p.value));
            if held.over.iter().any(|&m| self.within(came, m)) && !next.over.contains(&here) {
                next.over.push(here);
            }
            if held.born.iter().any(|&m| self.within(m, came)) && !next.born.contains(&here) {
                next.born.push(here);
            }
        }
        next
    }

    /// The blocks a run of the loop closed by the edge `from` -> `b` may go
    /// through: those that lead to `from` other than by way of `b`.
    fn inside(&self, b: usize, from: usize) -> std::collections::HashSet<usize> {
        let mut inside = std::collections::HashSet::from([b]);
        let mut open = vec![from];
        while let Some(at) = open.pop() {
            if inside.insert(at) {
                open.extend(&self.p.blocks[at].preds);
            }
        }
        inside
    }

    /// Whether every lane of `a` is one of `b`: the same mask, or made from
    /// it by taking lanes out.
    fn within(&self, a: Mask, b: Mask) -> bool {
        let word = |a: Option<Value>, b: Option<Value>| match (a, b) {
            (Some(a), Some(b)) => {
                let mut path = Path {
                    goal: b,
                    at: std::collections::HashMap::new(),
                    left: Self::PATIENCE,
                };
                self.word_within(a, &mut path).is_some()
            }
            (None, None) => true,
            _ => false,
        };
        a.0.is_some() && word(a.0, b.0) && word(a.1, b.1)
    }

    /// [`Self::within`] of one dword: `None` for no; for yes, the depth of the
    /// shallowest value on the way here that the answer takes for granted (a
    /// value that comes back to itself through a loop adds nothing), or
    /// `usize::MAX` for one that stands on its own and is remembered.
    fn word_within(&self, a: Value, path: &mut Path) -> Option<usize> {
        if a == path.goal {
            return Some(usize::MAX);
        }
        if let Some(&depth) = path.at.get(&a) {
            return Some(depth);
        }
        let key = (a, path.goal);
        if let Some(&known) = self.known.borrow().get(&key) {
            return known.then_some(usize::MAX);
        }
        if path.left == 0 {
            return None;
        }
        path.left -= 1;
        let depth = path.at.len();
        path.at.insert(a, depth);
        let found = if let Some(&(block, i)) = self.phis.get(&a) {
            let args = &self.p.blocks[block].phis[i].args;
            args.iter().try_fold(usize::MAX, |low, &v| {
                self.word_within(v, path).map(|d| d.min(low))
            })
        } else {
            self.made_within(a, path)
        };
        path.at.remove(&a);
        // What rests on this value alone rests on nothing now.
        let found = found.map(|d| if d >= depth { usize::MAX } else { d });
        // A no for want of patience says nothing about the value.
        if found == Some(usize::MAX) || (found.is_none() && path.left > 0) {
            self.known.borrow_mut().insert(key, found.is_some());
        }
        found
    }

    /// [`Self::word_within`] of a value an instruction makes.
    fn made_within(&self, a: Value, path: &mut Path) -> Option<usize> {
        let &(block, i) = self.defs.get(&a)?;
        let inst = &self.p.blocks[block].insts[i];
        let &(Reg::S(to), _) = inst.writes.iter().find(|w| w.1 == a)? else {
            return None;
        };
        let name = inst.name();
        if name.starts_with("v_cmpx") {
            // It clears lanes of EXEC.
            return self.word_within(inst.read(Reg::S(to))?, path);
        }
        let Fields::Sop { dst, src, .. } = &inst.fields else {
            return None;
        };
        let first = match *dst {
            Some(Operand::Scalar { code, .. }) => code,
            _ => crate::ir::EXEC,
        };
        let saves = name.contains("saveexec");
        let into_exec = saves && to >= crate::ir::EXEC;
        let word = to.checked_sub(if into_exec { crate::ir::EXEC } else { first })?;
        let exec = |path: &mut Path| {
            self.word_within(inst.read(Reg::S(crate::ir::EXEC + word))?, path)
        };
        if saves && !into_exec {
            // EXEC as it was.
            return exec(path);
        }
        let operand = |n: usize, path: &mut Path| match src.get(n)? {
            &Operand::Scalar { code, .. } => self.word_within(inst.read(Reg::S(code + word))?, path),
            // No lanes.
            Operand::Const(128) => Some(usize::MAX),
            _ => None,
        };
        match name.trim_end_matches("_b64").trim_end_matches("_b32") {
            "s_mov" | "s_andn2" | "s_andn2_saveexec" => operand(0, path),
            "s_and" => operand(0, path).or_else(|| operand(1, path)),
            "s_and_saveexec" => operand(0, path).or_else(|| exec(path)),
            "s_andn1_saveexec" => exec(path),
            "s_or" | "s_xor" | "s_cselect" => {
                let a = operand(0, path)?;
                Some(a.min(operand(1, path)?))
            }
            _ => None,
        }
    }
}

/// The way of one question to [`Partial::word_within`]: the mask asked about,
/// the values on the way with their depths, and how many more to look at.
struct Path {
    goal: Value,
    at: std::collections::HashMap<Value, usize>,
    left: usize,
}

/// Whether `inst` reads VGPRs of lanes other than its own, which may be off.
/// A swap inside the quad (a derivative) does not count: between a lane with
/// the later value and one without it, the hardware takes a leftover as well.
fn across_lanes(inst: &Inst) -> bool {
    let name = inst.name();
    match &inst.fields {
        Fields::Valu(v) => {
            let far = match v.dpp {
                Some(Dpp::Row { ctrl, fi, .. }) => fi && ctrl > 0xFF,
                Some(Dpp::Lanes { fi, .. }) => fi,
                None => false,
            };
            far || name == "v_readlane_b32" || name.starts_with("v_permlane")
        }
        // `ds_swizzle` gives zero for a lane that is off.
        _ => false,
    }
}

/// Whether `inst` leaves nothing of a VGPR's old value in the lanes it runs
/// in: a known 32-bit result that neither accumulates nor keeps bits. Others
/// count as readers of the old value.
fn overwrites(inst: &Inst) -> bool {
    let name = inst.name();
    match &inst.fields {
        Fields::Valu(v) => {
            let whole = ["_f32", "_i32", "_u32", "_b32", "_u24", "_i24"]
                .iter()
                .any(|s| name.ends_with(s))
                || ["v_cvt_f32_", "v_cvt_off_f32_", "v_cvt_pk", "v_pack_", "v_interp_p1ll_"]
                    .iter()
                    .any(|s| name.starts_with(s));
            let keeps = ["v_cvt_f16_", "v_cvt_i16_", "v_cvt_u16_", "v_cvt_norm_"]
                .iter()
                .any(|s| name.starts_with(s))
                || ["mac", "dot", "movrel", "writelane", "swap", "interp_p2"]
                    .iter()
                    .any(|s| name.contains(s));
            v.dpp.is_none() && v.sdwa.is_none_or(|s| s.dst_sel == 6) && whole && !keeps
        }
        Fields::Vintrp { .. } => name != "v_interp_p2_f32",
        Fields::Buffer { .. } => name.contains("_load_") && !name.contains("d16"),
        Fields::Image { d16, tfe, lwe, .. } => {
            !d16 && !tfe && !lwe && (name.contains("_load") || name.contains("_sample"))
        }
        Fields::Ds { .. } => name == "ds_swizzle_b32" || name == "ds_read_b32",
        _ => false,
    }
}

/// The pixel input VGPRs that `addr` enables, with their meaning.
fn ps_vgprs(addr: u32) -> Vec<(u8, Input)> {
    let mut out = Vec::new();
    let mut next = 0u8;
    for (bit, &(count, kind)) in PS_VGPRS.iter().enumerate() {
        if addr >> bit & 1 == 0 {
            continue;
        }
        for index in 0..count {
            let input = match kind {
                Some(kind) => Input::Barycentric { kind, index },
                None => ps_system(bit),
            };
            out.push((next + index, input));
        }
        next += count;
    }
    out
}

/// An interpolation before its attribute is known: `barycentric` none
/// when i or j is computed.
struct Pair {
    barycentric: Option<Barycentric>,
    first: Vec<Site>,
}

impl Pair {
    fn with(self, attribute: Attribute) -> Interp {
        match self.barycentric {
            Some(barycentric) => Interp::Interpolated {
                attribute,
                barycentric,
                first: self.first,
            },
            None => Interp::Weighted { attribute },
        }
    }
}

/// Records interpolation `pair` at `site`, and its first halves too when
/// they evaluate on their own (computed barycentrics).
fn push_pair(io: &mut Io, site: Site, pair: Pair, attribute: Attribute) {
    if pair.barycentric.is_none() {
        for &f in &pair.first {
            if !io.interps.iter().any(|(s, _)| *s == f) {
                io.interps.push((f, Interp::Weighted { attribute }));
            }
        }
    }
    io.interps.push((site, pair.with(attribute)));
}

/// Finds the first halves of interpolations.
struct Halves<'a> {
    p: &'a Program,
    defs: &'a std::collections::HashMap<Value, Site>,
    phis: &'a std::collections::HashMap<Value, (usize, usize)>,
}

impl Halves<'_> {
    /// The interpolation whose second half reads the first half's result
    /// `acc`, the barycentric `j`, and attribute `attr`: every first half
    /// must read the same attribute channel. With j and every first half's
    /// i loaded as one kind's, the pair interpolates with that kind;
    /// otherwise each half evaluates on its own (`Interp::Weighted`).
    fn pair(
        &self,
        attr: &Operand,
        acc: Option<Value>,
        j: Option<Value>,
        barycentric: &impl Fn(Option<Value>) -> Option<(Barycentric, u8)>,
    ) -> Result<Pair, &'static str> {
        let mut first = Vec::new();
        self.sites(
            acc.ok_or("an interpolation without its first half")?,
            &mut Vec::new(),
            &mut first,
        )?;
        let mut kind = match barycentric(j) {
            Some((kind, 1)) => Some(kind),
            _ => None,
        };
        for &(b, i) in &first {
            let inst = &self.p.blocks[b].insts[i];
            let (a, i) = match &inst.fields {
                Fields::Vintrp {
                    src: Operand::Vector { reg, .. },
                    attr,
                    ..
                } if inst.name() == "v_interp_p1_f32" => (*attr, inst.read(Reg::V(*reg))),
                Fields::Valu(v) if inst.name() == "v_interp_p1ll_f16" => match v.src.get(1) {
                    Some(&Operand::Vector { reg, .. }) => (v.src[0], inst.read(Reg::V(reg))),
                    _ => return Err("an interpolation without its first half"),
                },
                _ => return Err("an interpolation without its first half"),
            };
            if a != *attr {
                return Err("interpolation halves of different attributes");
            }
            if kind.is_some_and(|k| barycentric(i) != Some((k, 0))) {
                kind = None;
            }
        }
        Ok(Pair {
            barycentric: kind,
            first,
        })
    }

    /// The instructions `v` comes from, through phis (`seen`: phis on the
    /// way; a loop back to one adds nothing).
    fn sites(
        &self,
        v: Value,
        seen: &mut Vec<Value>,
        out: &mut Vec<Site>,
    ) -> Result<(), &'static str> {
        if let Some(&site) = self.defs.get(&v) {
            if !out.contains(&site) {
                out.push(site);
            }
            return Ok(());
        }
        let &(b, i) = self
            .phis
            .get(&v)
            .ok_or("an interpolation without its first half")?;
        if !seen.contains(&v) {
            seen.push(v);
            for &a in &self.p.blocks[b].phis[i].args {
                self.sites(a, seen, out)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::ExportPatch;

    const S_ENDPGM: u32 = 0xBF81_0000;

    fn program(words: &[u32]) -> Program {
        let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        crate::ir::build(&code, false, 256).unwrap()
    }

    fn pixel(inputs: Vec<PsInput>, input_addr: u32) -> NativeProgram {
        NativeProgram {
            stage: HwStage::Ps,
            wave64: false,
            vgprs: 256,
            layout: vec![],
            used: vec![],
            io: StageIo::Ps {
                inputs,
                input_addr,
                db_shader_control: 0,
                patches: Vec::<ExportPatch>::new(),
            },
            code: vec![],
        }
    }

    const TEXCOORD: PsInput = PsInput {
        usage: Usage::Generic,
        row: 1,
        mask: 3,
        attr: 0,
        flat: false,
        fp16: false,
        pack2: false,
        row2: 1,
    };

    #[test]
    fn interpolation_pairs_and_color_exports() {
        // Blit's pixel shader: TEXCOORD.xy from the perspective-center i/j
        // in v0/v1, then exported unconverted to MRT0.
        let p = program(&[
            0xC808_0000, // v_interp_p1_f32 v2, v0, attr0.x
            0xC809_0001, // v_interp_p2_f32 v2, v1, attr0.x
            0xF800_180F,
            0x0302_0102, // exp mrt0, v2, v1, v2, v3 done vm
            S_ENDPGM,
        ]);
        let io = raise(&p, &pixel(vec![TEXCOORD], 2)).unwrap();
        let input = |reg| p.inputs.iter().find(|i| i.0 == Reg::V(reg)).unwrap().1;
        let center = |index| Input::Barycentric {
            kind: Barycentric::PerspectiveCenter,
            index,
        };
        assert!(io.inputs.contains(&(input(0), center(0))));
        assert!(io.inputs.contains(&(input(1), center(1))));
        // v2 and v3 are read before written but hold nothing.
        assert!(!io.inputs.iter().any(|i| i.0 == input(3)));
        assert_eq!(
            io.interps,
            [(
                (0, 1),
                Interp::Interpolated {
                    attribute: Attribute {
                        usage: Usage::Generic,
                        row: 1,
                        channel: 0,
                        high: false
                    },
                    barycentric: Barycentric::PerspectiveCenter,
                    first: vec![(0, 0)],
                }
            )]
        );
        let [e] = &io.exports[..] else {
            panic!("{:?}", io.exports)
        };
        assert_eq!(
            (e.target, e.done, e.compressed),
            (Target::Color(0), true, false)
        );
        assert_eq!(e.values[0], p.blocks[0].insts[1].write(Reg::V(2)));
    }

    #[test]
    fn unpaired_or_unknown_interpolation_fails() {
        // p2 alone: its old dst is no p1's result.
        let lone = program(&[0xC809_0001, S_ENDPGM]); // v_interp_p2_f32 v2, v1, attr0.x
        assert!(raise(&lone, &pixel(vec![TEXCOORD], 2)).is_err());
        // attr1 is not in the stage data.
        let other = program(&[0xC808_0400, S_ENDPGM]); // v_interp_p1_f32 v2, v0, attr1.x
        assert!(raise(&other, &pixel(vec![TEXCOORD], 2)).is_err());
    }

    #[test]
    fn computed_barycentrics_evaluate_each_half() {
        // i scaled before the first half: both halves stand on their own.
        let p = program(&[
            0x1006_00F0, // v_mul_f32 v3, 0.5, v0
            0xC808_0003, // v_interp_p1_f32 v2, v3, attr0.x
            0xC809_0001, // v_interp_p2_f32 v2, v1, attr0.x
            S_ENDPGM,
        ]);
        let io = raise(&p, &pixel(vec![TEXCOORD], 2)).unwrap();
        let attribute = Attribute {
            usage: Usage::Generic,
            row: 1,
            channel: 0,
            high: false,
        };
        let mut interps = io.interps.clone();
        interps.sort_by_key(|i| i.0);
        assert_eq!(
            interps,
            [
                ((0, 1), Interp::Weighted { attribute }),
                ((0, 2), Interp::Weighted { attribute }),
            ]
        );
    }

    /// Whether the first half of a 16-bit pair (into v3, by way of v2) keeps
    /// its partial value in a program that goes on with `rest`.
    fn first_half_stays(rest: &[u32]) -> bool {
        let mut words = vec![
            0xD742_0002,
            0x0002_0000, // v_interp_p1ll_f16 v2, v0, attr0.x
            0xD75A_0003,
            0x040A_0200, // v_interp_p2_f16 v3, v1, attr0.x, v2
        ];
        words.extend(rest);
        words.extend([0xF800_180F, 0x0202_0303, S_ENDPGM]); // exp mrt0, v3, v3, v2, v2 done vm
        let inputs = vec![PsInput {
            fp16: true,
            ..TEXCOORD
        }];
        let io = raise(&program(&words), &pixel(inputs, 2)).unwrap();
        let pairs = |i: &Interp| matches!(i, Interp::Interpolated { .. });
        assert_eq!(io.interps.iter().filter(|i| pairs(&i.1)).count(), 1);
        io.interps.len() > 1
    }

    #[test]
    fn a_reused_first_half_register_is_no_read_of_it() {
        const NARROW: u32 = 0xBE8C_246A; // s_and_saveexec_b64 s[12:13], vcc
        const RESTORE: u32 = 0xBEFE_040C; // s_mov_b64 exec, s[12:13]
        const ONE: u32 = 0x7E04_02F2; // v_mov_b32 v2, 1.0
        // Written again in the same lanes: nothing of it is left.
        assert!(!first_half_stays(&[ONE]));
        // In fewer lanes, and read in those only.
        assert!(!first_half_stays(&[NARROW, ONE]));
        // In fewer lanes, then read by all: the others still hold it...
        assert!(first_half_stays(&[NARROW, ONE, RESTORE]));
        // ... unless all wrote it first.
        assert!(!first_half_stays(&[NARROW, ONE, RESTORE, ONE]));
        // In fewer lanes still when it is read (the compiler takes discarded
        // pixels out of EXEC for good).
        const NARROWER: u32 = 0xBE8E_246A; // s_and_saveexec_b64 s[14:15], vcc
        assert!(!first_half_stays(&[NARROW, ONE, NARROWER]));
        const SAVE: u32 = 0xBE8C_047E; // s_mov_b64 s[12:13], exec
        const LIVE: u32 = 0x87FE_6A0C; // s_and_b64 exec, s[12:13], vcc
        assert!(!first_half_stays(&[SAVE, LIVE, ONE]));
        assert!(!first_half_stays(&[SAVE, LIVE, ONE, NARROWER]));
        // The mask from before, by way of the saved copy, is wider.
        assert!(first_half_stays(&[SAVE, LIVE, ONE, RESTORE]));
        // A word picked from the source, all of the result written.
        assert!(!first_half_stays(&[0x7E04_0CF9, 0x0005_0601])); // v_cvt_f32_u32 v2, v1 src0_sel:WORD_1
        assert!(first_half_stays(&[0x7E04_0CF9, 0x0005_1401])); // ... dst_sel:WORD_0, the rest kept
        // Both sides of an if write it, each in its lanes; or one only.
        const ELSE: u32 = 0x8AFE_7E0C; // s_andn2_b64 exec, s[12:13], exec
        assert!(!first_half_stays(&[NARROW, ONE, ELSE, ONE, RESTORE]));
        assert!(first_half_stays(&[NARROW, ELSE, ONE, RESTORE]));
        assert!(first_half_stays(&[NARROW, ONE, ELSE, RESTORE]));
        // Of two ways to the read, one leaves it...
        const EQUAL: u32 = 0xBF06_8000; // s_cmp_eq_u32 s0, 0
        assert!(first_half_stays(&[EQUAL, 0xBF85_0001, ONE])); // s_cbranch_scc1 past it
        // ... or none.
        let both = [EQUAL, 0xBF85_0002, ONE, 0xBF82_0001, ONE];
        assert!(!first_half_stays(&both));
        // ... in the lanes of a mask that joins another one there: both ways
        // read with the mask they wrote with.
        let both = [EQUAL, 0xBF85_0003, NARROW, ONE, 0xBF82_0001, ONE];
        assert!(!first_half_stays(&both));
        let one = [EQUAL, 0xBF85_0003, NARROW, ONE, 0xBF82_0001, 0xBF80_0000]; // s_nop on the other
        assert!(first_half_stays(&one));
        // Round a loop: written before its end in the lanes that go on...
        const AGAIN: u32 = 0xBF84_0000; // s_cbranch_scc0
        assert!(!first_half_stays(&[SAVE, ONE, EQUAL, AGAIN | 0xFFFD]));
        // ... and only behind the read at its head in the first run.
        const TAKE: u32 = 0x7E08_0302; // v_mov_b32 v4, v2
        assert!(first_half_stays(&[TAKE, ONE, EQUAL, AGAIN | 0xFFFC]));
        // By a lane that takes it from another one, whichever is on.
        assert!(first_half_stays(&[NARROW, ONE, 0xD760_0002, 0x0001_0102])); // v_readlane_b32 s2, v2, 0
        // Not by the derivative of the later value, though it may take a lane
        // that is off (quad_perm:[1,0,3,2] fi:1; row_shr:1 fi:1 is another matter).
        assert!(!first_half_stays(&[NARROW, ONE, 0x7E06_02FA, 0xFF0C_B102]));
        assert!(first_half_stays(&[NARROW, ONE, 0x7E06_02FA, 0xFF05_1102]));
        // Read as it is, or by what adds to it.
        assert!(first_half_stays(&[]));
        assert!(first_half_stays(&[0x5604_0100])); // v_fmac_f32 v2, v0, v0
        // A 16-bit result keeps its high half.
        assert!(first_half_stays(&[0x7E04_1500])); // v_cvt_f16_f32 v2, v0
    }

    #[test]
    fn first_halves_read_through_a_phi_keep_their_partial_values() {
        let p = program(&[
            0xBF06_8000, // s_cmp_eq_u32 s0, 0
            0xBF85_0002, // s_cbranch_scc1 -> second first half
            0xC808_0000, // v_interp_p1_f32 v2, v0, attr0.x
            0xBF82_0001, // s_branch -> export
            0xC808_0000, // v_interp_p1_f32 v2, v0, attr0.x
            0xF800_180F,
            0x0202_0202, // exp mrt0, v2, v2, v2, v2 done vm
            S_ENDPGM,
        ]);
        let io = raise(&p, &pixel(vec![TEXCOORD], 2)).unwrap();
        assert_eq!(io.interps.len(), 2);
        assert!(
            io.interps
                .iter()
                .all(|(_, i)| matches!(i, Interp::Weighted { .. }))
        );
    }

    #[test]
    fn a_standalone_f16_first_half_is_weighted() {
        let p = program(&[
            0xD742_0002,
            0x0002_0000, // v_interp_p1ll_f16 v2, v0, attr0.x
            0xF800_180F,
            0x0202_0202,
            S_ENDPGM,
        ]);
        let io = raise(
            &p,
            &pixel(
                vec![PsInput {
                    fp16: true,
                    ..TEXCOORD
                }],
                2,
            ),
        )
        .unwrap();
        assert!(matches!(&io.interps[..], [(_, Interp::Weighted { .. })]));
    }

    #[test]
    fn mesh_inputs_and_primitive_export() {
        let mesh = |words: &[u32]| {
            let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            let p = crate::ir::build(&code, true, 256).unwrap();
            let native = NativeProgram {
                stage: HwStage::Ms,
                wave64: true,
                vgprs: 256,
                layout: vec![],
                used: vec![],
                io: StageIo::Ms(crate::native::MeshIo {
                    outputs: vec![],
                    clip_cntl: 0,
                    threads: 128,
                    max_vertices: 128,
                    max_primitives: 128,
                    topology: 2,
                    lds_bytes: 0,
                }),
                code,
            };
            raise(&p, &native)
        };
        let io = mesh(&[
            0x7E04_0505, // v_readfirstlane_b32 s2, v5
            0xF800_0941,
            0x0000_0009, // exp prim, v9, off, off, off done
            S_ENDPGM,
        ])
        .unwrap();
        assert!(io.inputs.iter().any(|i| i.1 == Input::MeshGroup));
        assert_eq!(io.exports[0].target, Target::Primitive);
        // The group input is uniform only as the first lane reads it.
        assert!(mesh(&[0x7E02_0305, S_ENDPGM]).is_err()); // v_mov_b32 v1, v5
        // Also as an operand of a write to v5, or after a join.
        let per_lane: [&[u32]; 5] = [
            &[0x4A0A_0305, S_ENDPGM],              // v_add_nc_u32 v5, v5, v1
            &[0x7E0A_0D05, S_ENDPGM],              // v_cvt_f32_u32 v5, v5
            &[0xDC30_8000, 0x0500_0005, S_ENDPGM], // global_load_dword v5, v5, s[0:1]
            &[0x7E0A_CB01, S_ENDPGM],              // v_swap_b32 v5, v1
            &[
                0xBF06_8001, // s_cmp_eq_u32 s1, 0
                0xBF85_0001, // s_cbranch_scc1 -> 0xc
                0x7E0A_0280, // v_mov_b32 v5, 0
                0x7E02_0305, // 0xc: v_mov_b32 v1, v5
                S_ENDPGM,
            ],
        ];
        let accepted: Vec<_> = per_lane.iter().filter(|w| mesh(w).is_ok()).collect();
        assert!(accepted.is_empty(), "accepted: {accepted:08X?}");
        // Overwriting v5 reads the group input only for lanes outside EXEC:
        // v_mov_b32 v5, 0; v_mov_b32 v1, v5.
        assert!(mesh(&[0x7E0A_0280, 0x7E02_0305, S_ENDPGM]).is_ok());
        // Skipping that write with s_cbranch_execz is the same case: under the
        // same mask, the read sees only the 0.
        let reuse = [
            0x7E04_0505, // v_readfirstlane_b32 s2, v5
            0x7D88_0084, // v_cmp_gt_u32 vcc, 4, v0
            0xBE86_246A, // s_and_saveexec_b64 s[6:7], vcc
            0xBF88_0001, // s_cbranch_execz -> 0x14
            0x7E0A_0280, // v_mov_b32 v5, 0
            0x88FE_067E, // 0x14: s_or_b64 exec, exec, s[6:7]
            0xBE86_246A, // s_and_saveexec_b64 s[6:7], vcc
            0xBF88_0001, // s_cbranch_execz -> 0x24
            0x7E02_0305, // v_mov_b32 v1, v5
            0x88FE_067E, // 0x24: s_or_b64 exec, exec, s[6:7]
            S_ENDPGM,
        ];
        assert_eq!(mesh(&reuse).map(|_| ()), Ok(()));
    }

    #[test]
    fn pixel_vgprs_follow_the_input_address() {
        // Linear center (bit 5), then position x and y (bits 8, 9).
        let v = ps_vgprs(1 << 5 | 1 << 8 | 1 << 9);
        assert_eq!(
            v,
            [
                (
                    0,
                    Input::Barycentric {
                        kind: Barycentric::LinearCenter,
                        index: 0
                    }
                ),
                (
                    1,
                    Input::Barycentric {
                        kind: Barycentric::LinearCenter,
                        index: 1
                    }
                ),
                (2, Input::Position(0)),
                (3, Input::Position(1)),
            ]
        );
    }
}
