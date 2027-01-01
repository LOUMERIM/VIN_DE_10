//! Typed buffer accesses that move 16-bit halves as they are (`lower/halves.rs`), on the host
//! GPU and WARP. The cases are those of fxceless/victory-fork#927 (tippythetaidum), with the
//! float path beside them.

use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R16_UINT, DXGI_FORMAT_R16G16B16A16_UINT};

use super::host::{Dispatch, Host, Root, Stride, View};
use super::{HostShader, lower, validator};
use crate::native::{ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource};
use crate::{io, ir, resource, structure};

const S_ENDPGM: u32 = 0xBF81_0000;
const LOAD_X: u32 = 0x00;
const LOAD_D16_X: u32 = 0x80;
const LOAD_D16_XYZW: u32 = 0x83;
const STORE_D16_XYZW: u32 = 0x87;
/// `v_cvt_f32_f16 v2, v1`.
const HALF_V2_V1: u32 = vop1(0x0B, 2, 257);

/// MUBUF `op vdata, vaddr, s[srsrc:srsrc+3], 0 idxen`.
const fn mubuf(op: u32, vdata: u8, vaddr: u8, srsrc: u8) -> [u32; 2] {
    [0x38 << 26 | op << 18 | 1 << 13, 0x80 << 24 | (srsrc as u32 >> 2) << 16 | (vdata as u32) << 8 | vaddr as u32]
}

const fn vop1(op: u32, vdst: u32, src0: u32) -> u32 {
    0x7E00_0000 | vdst << 17 | op << 9 | src0
}

/// `v_add_f32 vdst, v<src0>, v<src1>`.
const fn add(vdst: u32, src0: u32, src1: u32) -> u32 {
    0x03 << 25 | vdst << 17 | src1 << 9 | 256 | src0
}

/// `s_load_dwordx4 s[dst:dst+3], s[4:5], offset`, or with the offset in `soffset`.
const fn descriptor(dst: u32, offset: u32, soffset: u32) -> [u32; 2] {
    [0x3D << 26 | 0x02 << 18 | dst << 6 | 2, soffset << 25 | offset]
}
const NULL: u32 = 125;

/// `s_mov_b32 s5, 0x80` (the high half of the table's address), the descriptors at byte 0 and
/// `second` of the table in s8 and s12, then `body`.
fn program(second: u32, body: &[&[u32]]) -> Vec<u32> {
    let mut words = vec![0xBE80_0000 | 5 << 16 | 0x03 << 8 | 0x80];
    words.extend(descriptor(8, 0, NULL));
    words.extend(descriptor(12, second, NULL));
    body.iter().for_each(|b| words.extend(*b));
    words.push(S_ENDPGM);
    words
}

/// The program, its table's entries as (kind, first dword, stride), on `threads` threads.
fn shader(words: &[u32], entries: &[(ResourceType, u32, u32)], threads: u32) -> HostShader {
    let param = |root, sgprs, user_data, slot| RootParam {
        root,
        table_offset_dwords: 0,
        sgprs,
        base_register: 0,
        user_data,
        slot,
    };
    let used = |&(kind, table_offset_dwords, stride): &(ResourceType, u32, u32)| UsedResource {
        kind,
        root: RootType::Table,
        table_offset_dwords,
        lower_bound: table_offset_dwords / 8,
        stride,
        dwords: 4,
        user_data: 4,
        slot: 1,
    };
    let native = NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 8,
        layout: vec![param(RootType::Constants, 4, 0, 0), param(RootType::Table, 1, 4, 1)],
        used: entries.iter().map(used).collect(),
        io: StageIo::Cs(ComputeIo { rsrc2: 5 << 1, threads: [threads, 1, 1] }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    };
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, &native).expect("io::raise");
    let l = lower::lower(&lower::Parts {
        native: &native,
        p: &p,
        st: &st,
        io: &io,
        res: &res,
        inputs: Vec::new(),
        outputs: Vec::new(),
        prims: Vec::new(),
        mesh_stride: 0,
        mesh_as_compute: false,
    })
    .expect("lower");
    let shader = HostShader {
        stage: HwStage::Cs,
        dxil: l.dxil,
        user_data: l.user_data,
        samplers: l.samplers,
        static_samplers: Vec::new(),
        root_cbvs: l.root_cbvs,
        root_srvs: l.root_srvs,
        root_uavs: l.root_uavs,
        root_indexed_views: res.root_indexed_views,
        half_views: l.half_views,
    };
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        v.validate(&mut shader.dxil.clone()).expect("DXIL validation failed");
    }
    shader
}

/// What `shader` leaves in the second view, on each device there is: from a buffer of `data` in
/// `format` of `size` bytes.
fn run(shader: &HostShader, data: &[u32], (format, size): (DXGI_FORMAT, u32), to: View) -> Vec<(&'static str, Vec<u32>)> {
    let _one = super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = Vec::new();
    for (label, warp) in [("hardware", false), ("warp", true)] {
        let Ok(host) = Host::new(warp) else {
            eprintln!("no SM 6.6 {label} device; skipped");
            continue;
        };
        let (root, pso) = host.compute_pipeline(shader).unwrap_or_else(|e| panic!("{label}: {e}"));
        let mut ud = vec![0u32; shader.user_data_dwords().max(1) as usize];
        for u in &shader.user_data {
            assert_eq!((u.root, u.slot), (RootType::Table, 1));
            ud[u.index as usize] = 0;
        }
        let dispatch = Dispatch {
            roots: vec![(0, Root::Constants(ud))],
            views: &[View::Buffer { data, stride: Stride::Format(format, size) }, to],
            samplers: &[],
            groups: [1, 1, 1],
        };
        let mut out = host.dispatch(&root, &pso, &dispatch).unwrap_or_else(|e| panic!("{label}: {e}"));
        all.push((label, out.remove(0)));
    }
    assert!(!all.is_empty(), "no SM 6.6 device available");
    all
}

/// Four halves a thread moved from the table's first view to its second, both of them unsigned
/// as the title's are, come out as they went in: numbers, both zeros, subnormals, infinities,
/// not-a-numbers and plain integers. By way of floats they do not (the face network's output
/// was zeros): that this test sees it is checked first.
#[test]
fn halves_go_through_a_table_as_they_are_and_name_their_views() {
    const THREADS: u32 = 32;
    let words = program(0x20, &[&mubuf(LOAD_D16_XYZW, 1, 0, 8), &mubuf(STORE_D16_XYZW, 1, 0, 12)]);
    let entries = [(ResourceType::Srv, 0, 4), (ResourceType::Uav, 8, 4)];
    const SPECIAL: [u16; 16] = [
        0x0000, 0x0001, 0x03ff, 0x0400, 0x3c00, 0x7bff, 0x7c00, 0x7c01, 0x7e00, 0x7fff, 0x8000, 0x8001, 0xbc00, 0xfc00,
        0xfc01, 0xffff,
    ];
    let half = |i: usize| *SPECIAL.get(i).unwrap_or(&(i as u16).wrapping_mul(0x0203).wrapping_add(0x7b00));
    let data: Vec<u32> = (0..2 * THREADS as usize).map(|i| u32::from(half(2 * i)) | u32::from(half(2 * i + 1)) << 16).collect();
    let format = (DXGI_FORMAT_R16G16B16A16_UINT, 8);

    lower::halves::TEST_OFF.set(true);
    let before = shader(&words, &entries, THREADS);
    lower::halves::TEST_OFF.set(false);
    assert!(before.half_views.is_empty());
    for (label, out) in run(&before, &data, format, View::HalfUintUav(THREADS)) {
        let kept = out.iter().zip(&data).filter(|(a, b)| a == b).count();
        eprintln!("{label}: by way of floats {kept} of {} pairs came through", data.len());
        assert!(kept < data.len() / 4, "{label}: the float path moves them too");
    }

    let shader = shader(&words, &entries, THREADS);
    assert_eq!(shader.half_views, [(1, 0), (1, 8)]);
    for (label, out) in run(&shader, &data, format, View::HalfUintUav(THREADS)) {
        assert_eq!(out, data, "{label}: the halves stored are the halves loaded");
    }
}

/// The places named are the descriptors the program loads, not the start of the range their
/// used-resource entry describes; one picked at run time (the load's offset in an SGPR) names
/// nothing, nor does any other place of that table.
#[test]
fn half_places_are_the_descriptors_the_program_loads() {
    let entries = [(ResourceType::Srv, 0, 4), (ResourceType::Uav, 16, 4)];
    let moves = [mubuf(LOAD_D16_XYZW, 1, 0, 16), mubuf(STORE_D16_XYZW, 1, 0, 12)].concat();
    let fixed = program(0x40, &[&descriptor(16, 0x20, NULL), &moves]);
    assert_eq!(shader(&fixed, &entries, 32).half_views, [(1, 8), (1, 16)]);
    // v_readfirstlane_b32 s20, v0
    let picked = program(0x40, &[&[vop1(0x02, 20, 256)], &descriptor(16, 0, 20), &moves]);
    assert!(shader(&picked, &entries, 32).half_views.is_empty());
}

/// A format load of whole dwords whose result is only read as a half float moves 16-bit
/// integers: the head program reads the face network's output so. Read as a whole float, or
/// beside such a load of the same view, it stays a float load; and so does a d16 load there.
#[test]
fn a_format_load_read_as_halves_loads_the_integer() {
    const SAVE_EXEC: u32 = 0xBE90_037E; // s_mov_b32 s16, exec_lo
    const ONLY_LANE_0: u32 = 0x7DA4_0080; // v_cmpx_eq_u32 exec_lo, 0, v0
    const SKIP_3: u32 = 0xBF88_0003; // s_cbranch_execz over the next 3 words
    const RESTORE_EXEC: u32 = 0xBEFE_0310; // s_mov_b32 exec_lo, s16
    let entries = [(ResourceType::Srv, 0, 4), (ResourceType::Uav, 8, 0)];
    // `body` leaves v2, stored raw: buffer_store_dword v2, s[12:15], 0.
    let store = [0xE070_0000u32, 0x8003_0200];
    let of = |body: &[&[u32]]| shader(&program(0x20, &[body, &[&store[..]]].concat()), &entries, 1);
    let (load, load_v3, d16) = (mubuf(LOAD_X, 1, 0, 8), mubuf(LOAD_X, 3, 0, 8), mubuf(LOAD_D16_X, 1, 0, 8));

    let straight = of(&[&load, &[HALF_V2_V1]]);
    assert_eq!(straight.half_views, [(1, 0)]);
    assert!(of(&[&load, &[add(2, 1, 1)]]).half_views.is_empty());
    assert!(of(&[&load, &load_v3, &[HALF_V2_V1, add(2, 3, 2)]]).half_views.is_empty());
    assert_eq!(of(&[&d16, &[HALF_V2_V1]]).half_views, [(1, 0)]);
    assert!(of(&[&d16, &load_v3, &[HALF_V2_V1, add(2, 3, 2)]]).half_views.is_empty());
    // Behind a branch, as the head program has it: the value goes on through a phi, and a later
    // write of v1 under EXEC reads it only to keep it in the lanes it leaves alone.
    let branched = of(&[
        &[vop1(0x01, 2, 128), SAVE_EXEC, ONLY_LANE_0, SKIP_3],
        &load,
        &[HALF_V2_V1, RESTORE_EXEC, SAVE_EXEC, ONLY_LANE_0, vop1(0x01, 1, 128), RESTORE_EXEC],
    ]);
    assert_eq!(branched.half_views, [(1, 0)]);

    // Element 0 of an R16_UINT buffer holds the half 1.0.
    for shader in [&straight, &branched] {
        for (label, out) in run(shader, &[0x3c00, 0], (DXGI_FORMAT_R16_UINT, 2), View::RawUav(1)) {
            assert_eq!(out[0], 1.0f32.to_bits(), "{label}");
        }
    }
}

/// The test the cache keys on says yes to a d16 access, and to a format load beside something
/// that reads a half; not to a raw store, nor to either of those two alone.
#[test]
fn code_that_may_move_halves_is_told() {
    let may = |words: &[u32]| {
        lower::halves::code_may_move_halves(&words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>())
    };
    for op in [LOAD_D16_X, LOAD_D16_XYZW, STORE_D16_XYZW] {
        assert!(may(&mubuf(op, 1, 0, 8)), "{op:#x}");
    }
    assert!(may(&[&mubuf(LOAD_X, 1, 0, 8)[..], &[HALF_V2_V1]].concat()));
    assert!(!may(&mubuf(LOAD_X, 1, 0, 8)));
    assert!(!may(&[0xE070_0000, 0x8003_0200, S_ENDPGM, HALF_V2_V1]));
}

/// The title's own programs (`VICTORY_TEST_SHADER_BOOK`: a `known-shaders.bin`): how many the
/// test above takes and how long it is at it, and which of their views those named in
/// `VICTORY_TEST_SHADER_LIST` (a file, a hash and a name a line) move halves through. Every one
/// that names a view must be among those taken: another is served its earlier translation.
#[test]
#[ignore = "reads the title's programs from the cache folder"]
fn the_books_programs_that_move_halves() {
    let book = std::fs::read(std::env::var("VICTORY_TEST_SHADER_BOOK").unwrap()).unwrap();
    let list = std::env::var("VICTORY_TEST_SHADER_LIST").map(|p| std::fs::read_to_string(p).unwrap()).unwrap_or_default();
    let mut all = Vec::new();
    let mut at = 0;
    while let Some(head) = book.get(at..at + 37) {
        let size = u32::from_le_bytes(head[33..37].try_into().unwrap()) as usize;
        let hash: String = head[1..9].iter().map(|b| format!("{b:02x}")).collect();
        all.push((hash, &book[at + 37..at + 37 + size]));
        at += 37 + size;
    }
    let start = std::time::Instant::now();
    let taken: Vec<bool> = all.iter().map(|(_, c)| super::may_move_halves(c)).collect();
    let n = taken.iter().filter(|t| **t).count();
    eprintln!("{n} of {} taken, {} ms on one thread", all.len(), start.elapsed().as_millis());
    let mut missed = 0;
    for ((hash, container), taken) in all.iter().zip(taken) {
        let Some(name) = list.lines().find(|l| l.starts_with(hash.as_str())) else {
            continue;
        };
        match super::translate(container) {
            Ok(t) => {
                missed += usize::from(!taken && !t.half_views.is_empty());
                eprintln!("{name}: taken {taken}, views {:?}", t.half_views);
            }
            Err(e) => eprintln!("{name}: taken {taken}, {e:?}"),
        }
    }
    assert_eq!(missed, 0);
}
