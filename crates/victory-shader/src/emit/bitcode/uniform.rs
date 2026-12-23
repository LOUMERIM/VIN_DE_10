//! Which values of a module may differ between the lanes of a wave ("diverge"), for programs that run
//! two console waves of 32 lanes in one host wave of 64 (`shader::Pairs`): what each half answers
//! for itself (its first lane's value, say) is the plain value where every lane of the host's wave
//! holds the same ([`Module::pin`]), and a heap index is non-uniform only where it may differ.
//!
//! A value diverges when it is a lane's own (its thread number, an input, a private array, what an
//! atomic returned), when one of its operands diverges, or when it is a join (phi) where lanes that
//! went different ways at a branch on a diverging condition meet again with different values:
//! every join from such a branch up to its nearest post-dominator, and so every value a loop
//! carries when its lanes may leave it at different turns. Wave operations that give every lane
//! the same (the first lane's value, a reduction, a ballot) and the group's number do not diverge.

use super::{Module, Op, Term, TypeDef, V, successors};

/// What a call's result is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The same in every lane, whatever its operands.
    Same,
    /// A lane's own.
    Own,
    /// The same where its operands are.
    Operands,
    /// `waveReadLaneAt`: the same where the lane read is.
    LaneAt,
}

fn kind(name: &str) -> Kind {
    let Some(op) = name.strip_prefix("dx.op.") else {
        return Kind::Own;
    };
    match op.split('.').next().unwrap_or(op) {
        "waveReadLaneFirst" | "waveActiveOp" | "waveActiveBit" | "waveAnyTrue" | "waveAllTrue"
        | "waveActiveAllEqual" | "waveActiveBallot" | "waveAllOp" | "waveGetLaneCount" | "groupId" => Kind::Same,
        "waveReadLaneAt" => Kind::LaneAt,
        "unary" | "unaryBits" | "binary" | "binaryWithCarryOrBorrow" | "binaryWithTwoOuts" | "tertiary"
        | "quaternary" | "dot2" | "dot3" | "dot4" | "dot4AddPacked" | "isSpecialFloat" | "legacyF32ToF16"
        | "legacyF16ToF32" | "makeDouble" | "splitDouble" | "createHandle" | "createHandleFromHeap"
        | "createHandleFromBinding" | "annotateHandle" | "cbufferLoad" | "cbufferLoadLegacy" | "bufferLoad"
        | "rawBufferLoad" | "textureLoad" | "getDimensions" | "sample" | "sampleLevel" | "sampleGrad"
        | "sampleBias" | "sampleCmp" | "sampleCmpLevelZero" | "sampleCmpLevel" | "textureGather"
        | "textureGatherCmp" | "calculateLOD" => Kind::Operands,
        _ => Kind::Own,
    }
}

impl Module {
    /// Marks `v`, what a half's lanes answer for `of` (one of them's `of`), as `of` itself where
    /// every lane of the host's wave holds the same `of` ([`Module::settle_halves`]).
    pub fn pin(&mut self, v: V, of: V) {
        if let V::Inst(i) = v {
            self.pins.push((i, of));
        }
    }

    /// Takes the answers of [`Module::pin`] whose value cannot differ between the lanes for that
    /// value (a select of it either way, which the clean-up folds), and the non-uniform mark off
    /// every heap handle whose index cannot. Returns (answers taken, handles left non-uniform).
    pub fn settle_halves(&mut self) -> (usize, usize) {
        let pins = std::mem::take(&mut self.pins);
        let div = self.divergent(&pins);
        let same = |v: V| !matches!(v, V::Inst(d) if div[d as usize]);
        let (yes, no) = (self.bool(true), self.bool(false));
        let mut taken = 0;
        for &(i, of) in &pins {
            if same(of) {
                self.insts[i as usize].op = Op::Select(yes, of, of);
                taken += 1;
            }
        }
        let mut left = 0;
        let heap = self.func_ids.get("dx.op.createHandleFromHeap").copied();
        for inst in &mut self.insts {
            let Op::Call(f, args) = &mut inst.op else { continue };
            if Some(*f) != heap || args[3] != yes {
                continue;
            }
            if same(args[1]) {
                args[3] = no;
            } else {
                left += 1;
            }
        }
        (taken, left)
    }

    /// Per instruction: whether its value may differ between the active lanes of a wave. An
    /// instruction in `pinned` counts as the value it is marked with.
    pub(super) fn divergent(&self, pinned: &[(u32, V)]) -> Vec<bool> {
        let n = self.insts.len();
        let nb = self.blocks.len();
        let reached = self.reached();
        let see: std::collections::HashMap<u32, V> = pinned.iter().copied().collect();
        // where each instruction is, and who reads it
        let mut users: Vec<Vec<u32>> = vec![Vec::new(); n];
        let mut conds: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); nb];
        let operands = |op: &Op| -> Vec<V> {
            match op {
                Op::Bin(_, a, b) | Op::Cmp(_, a, b) | Op::Store(a, b) | Op::AtomicRmw(_, a, b) => vec![*a, *b],
                Op::Cast(_, a) | Op::Extract(a, _) | Op::Load(a) => vec![*a],
                Op::Select(a, b, c) | Op::CmpXchg(a, b, c) => vec![*a, *b, *c],
                Op::Call(_, args) => args.clone(),
                Op::Phi(inc) => inc.iter().map(|&(v, _)| v).collect(),
                Op::Gep(_, p, idx) => std::iter::once(*p).chain(idx.iter().copied()).collect(),
            }
        };
        for (b, blk) in self.blocks.iter().enumerate().filter(|(b, _)| reached[*b]) {
            for &i in blk.phis.iter().chain(&blk.body) {
                let read = see.get(&i).map_or_else(|| operands(&self.insts[i as usize].op), |&of| vec![of]);
                for v in read {
                    if let V::Inst(d) = v {
                        users[d as usize].push(i);
                    }
                }
            }
            if let Some(Term::CondBr(V::Inst(c), t, f)) = blk.term
                && t != f
            {
                conds[c as usize].push(b);
            }
            for &s in successors(blk.term).iter() {
                preds[s].push(b);
            }
        }
        let ipdom = self.post_dominators(&reached, &preds);
        let is_div = |i: u32, div: &[bool]| -> bool {
            let any = |vs: &[V]| vs.iter().any(|v| matches!(v, V::Inst(d) if div[*d as usize]));
            if let Some(of) = see.get(&i) {
                return any(&[*of]);
            }
            match &self.insts[i as usize].op {
                Op::Call(f, args) => match kind(&self.funcs[*f as usize].name) {
                    Kind::Same => false,
                    Kind::Own => true,
                    Kind::Operands => any(args),
                    Kind::LaneAt => any(&args[2..3]),
                },
                Op::Load(p) => {
                    let shared = matches!(self.types[self.type_of(*p).0 as usize], TypeDef::Ptr(_, 3));
                    let table = matches!(p, V::Global(g) if self.globals[*g as usize].init.is_some())
                        || matches!(p, V::Inst(g) if matches!(&self.insts[*g as usize].op,
                            Op::Gep(_, V::Global(t), _) if self.globals[*t as usize].init.is_some()));
                    !(shared || table) || any(&[*p])
                }
                Op::AtomicRmw(..) | Op::CmpXchg(..) => true,
                op => any(&operands(op)),
            }
        };
        let mut div = vec![false; n];
        let mut work: Vec<u32> = Vec::new();
        for blk in self.blocks.iter().enumerate().filter(|(b, _)| reached[*b]).map(|(_, b)| b) {
            for &i in blk.phis.iter().chain(&blk.body) {
                if is_div(i, &div) {
                    div[i as usize] = true;
                    work.push(i);
                }
            }
        }
        let mut branched = vec![false; nb];
        while let Some(i) = work.pop() {
            for &u in &users[i as usize] {
                if !div[u as usize] && is_div(u, &div) {
                    div[u as usize] = true;
                    work.push(u);
                }
            }
            for &b in &conds[i as usize] {
                if std::mem::replace(&mut branched[b], true) {
                    continue;
                }
                // The joins of the lanes that went different ways: every block reached from the
                // branch before its post-dominator, and that one.
                let stop = ipdom[b];
                let mut seen = vec![false; nb];
                let mut stack: Vec<usize> = successors(self.blocks[b].term).iter().copied().collect();
                let mut region = Vec::new();
                while let Some(x) = stack.pop() {
                    if seen[x] {
                        continue;
                    }
                    seen[x] = true;
                    region.push(x);
                    if Some(x) == stop {
                        continue;
                    }
                    stack.extend(successors(self.blocks[x].term).iter().copied());
                }
                for x in region {
                    for &p in &self.blocks[x].phis {
                        let Op::Phi(inc) = &self.insts[p as usize].op else { continue };
                        let first = inc.first().map(|&(v, _)| v);
                        if !div[p as usize] && inc.iter().any(|&(v, _)| Some(v) != first) {
                            div[p as usize] = true;
                            work.push(p);
                        }
                    }
                }
            }
        }
        div
    }

    /// Per block: its nearest post-dominator (`None`: the exit, or no way out).
    fn post_dominators(&self, reached: &[bool], preds: &[Vec<usize>]) -> Vec<Option<usize>> {
        let nb = self.blocks.len();
        // The reverse graph from a virtual exit (index nb) joined to every block without successors.
        let exit = nb;
        let rsucc = |x: usize| -> Vec<usize> {
            if x == exit {
                (0..nb).filter(|&b| reached[b] && successors(self.blocks[b].term).is_empty()).collect()
            } else {
                preds[x].clone()
            }
        };
        let rpred = |x: usize| -> Vec<usize> {
            if x == exit {
                return Vec::new();
            }
            let s: Vec<usize> = successors(self.blocks[x].term).iter().copied().collect();
            if s.is_empty() { vec![exit] } else { s }
        };
        // reverse postorder of the reverse graph
        let mut seen = vec![false; nb + 1];
        let mut post = Vec::new();
        let mut stack = vec![(exit, 0usize)];
        seen[exit] = true;
        let mut kids: Vec<Option<Vec<usize>>> = vec![None; nb + 1];
        while let Some(top) = stack.last_mut() {
            let (x, k) = *top;
            top.1 += 1;
            let list = kids[x].get_or_insert_with(|| rsucc(x));
            match list.get(k) {
                Some(&s) if !seen[s] => {
                    seen[s] = true;
                    stack.push((s, 0));
                }
                Some(_) => {}
                None => {
                    post.push(x);
                    stack.pop();
                }
            }
        }
        post.reverse();
        let mut number = vec![usize::MAX; nb + 1];
        for (k, &x) in post.iter().enumerate() {
            number[x] = k;
        }
        let mut idom = vec![usize::MAX; nb + 1];
        idom[exit] = exit;
        let mut changed = true;
        while changed {
            changed = false;
            for &x in &post[1..] {
                let mut new = usize::MAX;
                for p in rpred(x) {
                    if idom[p] == usize::MAX {
                        continue;
                    }
                    if new == usize::MAX {
                        new = p;
                        continue;
                    }
                    let (mut a, mut b) = (p, new);
                    while a != b {
                        while number[a] > number[b] {
                            a = idom[a];
                        }
                        while number[b] > number[a] {
                            b = idom[b];
                        }
                    }
                    new = a;
                }
                if new != usize::MAX && idom[x] != new {
                    idom[x] = new;
                    changed = true;
                }
            }
        }
        (0..nb).map(|b| match idom[b] {
            d if d == usize::MAX || d == exit => None,
            d => Some(d),
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Attr, Bin, Module, Op, Term, V, pred};

    struct Kit {
        m: Module,
        lane: V,
        group: V,
        load: V,
        first: V,
    }

    fn kit() -> Kit {
        let mut m = Module::default();
        let i32t = m.int(32);
        let void = m.void();
        let fty = m.func_ty(i32t, vec![i32t, i32t]);
        m.ptr(fty);
        let lane = m.function("dx.op.threadIdInGroup.i32", fty, Some(Attr::ReadNone), false);
        let group = m.function("dx.op.groupId.i32", fty, Some(Attr::ReadNone), false);
        let load = m.function("dx.op.rawBufferLoad.i32", fty, Some(Attr::ReadOnly), false);
        let first = m.function("dx.op.waveReadLaneFirst.i32", fty, Some(Attr::NoUnwind), false);
        let main_ty = m.func_ty(void, vec![]);
        m.ptr(main_ty);
        m.function("main", main_ty, None, true);
        Kit { m, lane, group, load, first }
    }

    impl Kit {
        fn call(&mut self, b: usize, f: V, x: V) -> V {
            let k = self.m.i32(0);
            self.m.call(b, f, vec![k, x])
        }
        /// A load at `at` as a half's lanes answer it: here the wave's first lane's, marked.
        fn pinned_load(&mut self, b: usize, at: V) -> V {
            let (load, first) = (self.load, self.first);
            let x = self.call(b, load, at);
            let y = self.call(b, first, x);
            self.m.pin(y, x);
            y
        }
        /// Whether the marked answer became the value itself.
        fn kept(&self, pin: V) -> bool {
            let V::Inst(i) = pin else { unreachable!() };
            matches!(self.m.insts[i as usize].op, Op::Select(..))
        }
    }

    #[test]
    fn a_load_at_the_same_address_in_every_lane_is_every_halfs_answer() {
        let mut k = kit();
        let b = k.m.new_block();
        let (group, lane) = (k.group, k.lane);
        let zero = k.m.i32(0);
        let g = k.call(b, group, zero);
        let same = k.pinned_load(b, g);
        // (a pinned value feeds another load's address)
        let chained = k.pinned_load(b, same);
        let t = k.call(b, lane, zero);
        let own = k.pinned_load(b, t);
        k.m.terminate(b, Term::Ret);
        assert_eq!(k.m.settle_halves().0, 2);
        assert!(k.kept(same) && k.kept(chained));
        assert!(!k.kept(own), "a lane's own address");
        k.m.write();
    }

    /// Lanes that went different ways at a branch on their own condition meet with different
    /// values: the join diverges, a value before the branch does not.
    #[test]
    fn a_join_after_a_lanes_own_branch_diverges() {
        let mut k = kit();
        let (entry, t, f, join) = (k.m.new_block(), k.m.new_block(), k.m.new_block(), k.m.new_block());
        let (lane, group) = (k.lane, k.group);
        let zero = k.m.i32(0);
        let tid = k.call(entry, lane, zero);
        let g = k.call(entry, group, zero);
        let four = k.m.i32(4);
        let c = k.m.cmp(entry, pred::IULT, tid, four);
        k.m.terminate(entry, Term::CondBr(c, t, f));
        let one = k.m.i32(1);
        let x1 = k.m.bin(t, Bin::Add, g, one);
        k.m.terminate(t, Term::Br(join));
        let x2 = k.m.bin(f, Bin::Add, g, four);
        k.m.terminate(f, Term::Br(join));
        let i32t = k.m.int(32);
        let x = k.m.phi(join, i32t);
        k.m.set_phi(x, vec![(x1, t), (x2, f)]);
        let joined = k.pinned_load(join, x);
        let before = k.pinned_load(join, g);
        k.m.terminate(join, Term::Ret);
        assert_eq!(k.m.settle_halves().0, 1);
        assert!(!k.kept(joined));
        assert!(k.kept(before));
        k.m.write();
    }

    /// A loop whose exit is the same for every lane keeps its counter the same in every lane;
    /// one that lanes leave at different turns does not, inside it or after it.
    #[test]
    fn a_loop_counter_diverges_only_when_lanes_leave_at_different_turns() {
        for own_exit in [false, true] {
            let mut k = kit();
            let (entry, head, body, out) = (k.m.new_block(), k.m.new_block(), k.m.new_block(), k.m.new_block());
            let (lane, group) = (k.lane, k.group);
            let zero = k.m.i32(0);
            let tid = k.call(entry, lane, zero);
            let g = k.call(entry, group, zero);
            let n = if own_exit { tid } else { g };
            k.m.terminate(entry, Term::Br(head));
            let i32t = k.m.int(32);
            let i = k.m.phi(head, i32t);
            let inside = k.pinned_load(head, i);
            let one = k.m.i32(1);
            let next = k.m.bin(head, Bin::Add, i, one);
            let more = k.m.cmp(head, pred::IULT, next, n);
            k.m.terminate(head, Term::CondBr(more, body, out));
            k.m.terminate(body, Term::Br(head));
            k.m.set_phi(i, vec![(zero, entry), (next, body)]);
            let after = k.pinned_load(out, next);
            k.m.terminate(out, Term::Ret);
            k.m.settle_halves();
            assert_eq!(k.kept(inside), !own_exit, "the counter inside, exit by the lane: {own_exit}");
            assert_eq!(k.kept(after), !own_exit, "the count after, exit by the lane: {own_exit}");
            k.m.write();
        }
    }

    /// Shared memory read at the same address is the same in every lane; a private array is not.
    #[test]
    fn shared_memory_follows_its_address_and_private_memory_is_each_lanes_own() {
        let mut k = kit();
        let b = k.m.new_block();
        let i32t = k.m.int(32);
        let arr = k.m.array(4, i32t);
        let shared = k.m.global("lds", arr, 3);
        let private = k.m.global("own", arr, 0);
        let zero = k.m.i32(0);
        let one = k.m.i32(1);
        let p = k.m.element(b, shared, one);
        let s = k.m.load(b, p);
        let q = k.m.element(b, private, one);
        let o = k.m.load(b, q);
        let _ = zero;
        let from_shared = k.pinned_load(b, s);
        let from_private = k.pinned_load(b, o);
        k.m.terminate(b, Term::Ret);
        assert_eq!(k.m.settle_halves().0, 1);
        assert!(k.kept(from_shared) && !k.kept(from_private));
    }
}
