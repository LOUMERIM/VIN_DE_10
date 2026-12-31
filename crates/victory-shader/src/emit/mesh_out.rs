//! What a mesh program run as compute writes: its groups' vertices,
//! triangles and per-primitive outputs, in buffers laid out as
//! [`crate::emit::MeshLayout`] says.

use super::*;

impl Lower<'_> {
    /// Mesh run as compute: stores `vals` (consecutive dwords) for vertex or
    /// primitive `slot` of this group in mesh output UAV `out`, at dword
    /// `dword` of its record. See [`crate::emit::MeshLayout`] for the layout.
    fn mesh_out_store_at(&mut self, out: u8, slot: V, dword: u32, vals: &[V]) {
        let mesh = self.s.mesh.expect("mesh");
        let (per_group, record) = match out {
            MESH_VERTICES => (mesh.max_vertices, super::super::mesh_vs::vertex_dwords(&self.s.outputs)),
            MESH_INDICES => (mesh.max_primitives, 3),
            _ => (mesh.max_primitives, 4 * self.s.prims.len() as u32),
        };
        self.mesh_out_store_from(out, slot, per_group * record, (dword, record), vals);
    }

    /// [`Self::mesh_out_store_at`] of columns `col..` of output element `id`.
    pub(super) fn mesh_element_store(&mut self, out: u8, slot: V, id: usize, col: u8, vals: &[V]) {
        if out != MESH_VERTICES {
            return self.mesh_out_store_at(out, slot, id as u32 * 4 + u32::from(col), vals);
        }
        let n = self.s.mesh.expect("mesh").max_vertices;
        let whole = n * super::super::mesh_vs::vertex_dwords(&self.s.outputs);
        let (first, pitch) = super::super::mesh_vs::element_place(&self.s.outputs, id, n);
        self.mesh_out_store_from(out, slot, whole, (first + u32::from(col), pitch), vals);
    }

    /// Stores `vals` in mesh output UAV `out`, of which a group has `group`
    /// dwords: `slot` times the second of `place` on from the first of it.
    fn mesh_out_store_from(&mut self, out: u8, slot: V, group: u32, place: (u32, u32), vals: &[V]) {
        let c = self.cur;
        let g = self.mesh_group_id();
        let n = self.s.m.i32(group * 4);
        let first = self.s.m.bin(c, Bin::Mul, g, n);
        let pitch = self.s.m.i32(place.1 * 4);
        let mine = self.s.m.bin(c, Bin::Mul, slot, pitch);
        let base = self.s.m.bin(c, Bin::Add, first, mine);
        let within = self.s.m.i32(place.0 * 4);
        let off = self.s.m.bin(c, Bin::Add, base, within);
        let h = self.s.mesh_out_handle(out);
        let iu = self.s.m.undef(self.s.t.i32);
        let mut args = vec![h, off, iu];
        args.extend(vals);
        args.resize(3 + 4, iu);
        args.push(self.s.m.i8((1u8 << vals.len()) - 1));
        args.push(self.s.m.i32(4));
        let void = self.s.t.void;
        self.s
            .op(c, "rawBufferStore.i32", Attr::NoUnwind, void, 140, &args);
    }

    pub(super) fn mesh_out_store(&mut self, out: u8, slot: V, vals: &[V]) {
        self.mesh_out_store_at(out, slot, 0, vals);
    }

    /// Mesh run as compute: the group's number (its id in x).
    pub(super) fn mesh_group_id(&mut self) -> V {
        let Val::I32(g) = self.compute_id("groupId.i32", 94, 0) else {
            unreachable!()
        };
        g
    }
}
