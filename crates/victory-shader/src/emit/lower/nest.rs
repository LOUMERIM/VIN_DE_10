//! One budget of iterations for loops inside loops (`VICTORY_NEST_LIMIT`, on unless `=0`).
//!
//! [`LOOP_LIMIT`](super::LOOP_LIMIT) bounds each loop by itself, per entry into it: a loop of
//! 4,096 iterations around another of 4,096 is seventeen million a lane, and a program with
//! nine such pairs one after the other a hundred and fifty. That is not a bound a card can meet
//! in the two seconds Windows gives it. It is what the title's depth pyramid made with the
//! CPU's occlusion ran into (2026-12-27, RX 580): it walks windows of the occlusion image whose
//! corners come from `1 / width` and `1 / height` of two small buffers the CPU writes, and with
//! zeros there every window is endless. The card was lost four times of four with that program
//! as the first unfinished work.
//!
//! So a lane counts, over the whole program, the iterations of every loop it ran, and a loop
//! that holds another is left once the lane has spent the budget; the innermost loops keep the
//! limit they had and gain nothing inside (their count is added where they are left). A program
//! without a loop inside a loop is translated as before, word for word.

use std::collections::{HashMap, HashSet};

use super::{Bin, Lower, Tag, V, pred};

/// Whether loops inside loops share a budget (`VICTORY_NEST_LIMIT`, on unless `=0`). Part of
/// the key of cached translations of the programs it can change ([`may_nest`]).
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_NEST_LIMIT").is_none_or(|v| v != "0"))
}

/// Whether console code in `bytes` (a shader container) has two branches that go back, which a
/// loop inside a loop needs: the cheap test the shader cache keys on. Data that looks like such
/// a branch makes it say yes for nothing, which costs one translation.
pub fn may_nest(bytes: &[u8]) -> bool {
    let back = |w: &[u8]| {
        // SOPP: s_branch (2) and s_cbranch_scc0 to _execnz (4 to 9), a negative offset.
        let word = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
        matches!(word >> 16, 0xBF82 | 0xBF84..=0xBF89) && word & 0x8000 != 0
    };
    bytes.chunks_exact(4).filter(|w| back(w)).nth(1).is_some()
}

/// The loops of a program that has one inside another; all empty for any other.
#[derive(Default)]
pub(super) struct Nest {
    /// Headers of loops that hold another loop.
    outer: HashSet<usize>,
    /// The innermost loops: the blocks of each, by header.
    inner: HashMap<usize, HashSet<usize>>,
    /// The iterations a lane has run when it is in an IR block (those of an innermost loop it
    /// is in not yet among them).
    spent: HashMap<usize, V>,
    /// The same with one more for the back edge (latch, header) of an outer loop.
    back: HashMap<(usize, usize), V>,
    /// Joins of `spent`, with their IR block.
    joins: Vec<(V, usize)>,
}

impl Nest {
    /// The loops among `blocks` (the predecessors reached, by block), whose order is `rpo`.
    pub(super) fn of(preds: &[Vec<usize>], rpo: &[usize]) -> Nest {
        let mut bodies: HashMap<usize, HashSet<usize>> = HashMap::new();
        for (header, from) in preds.iter().enumerate() {
            for &latch in from.iter().filter(|&&q| rpo[header] <= rpo[q]) {
                let body = bodies.entry(header).or_insert_with(|| HashSet::from([header]));
                let mut work = vec![latch];
                while let Some(b) = work.pop() {
                    if body.insert(b) {
                        work.extend(&preds[b]);
                    }
                }
            }
        }
        let holds = |h: usize| bodies[&h].iter().any(|b| *b != h && bodies.contains_key(b));
        let outer: HashSet<usize> = bodies.keys().copied().filter(|&h| holds(h)).collect();
        if outer.is_empty() {
            return Nest::default();
        }
        bodies.retain(|h, _| !outer.contains(h));
        Nest { outer, inner: bodies, ..Nest::default() }
    }

    /// The innermost loop `b` is in.
    fn inside(&self, b: usize) -> Option<usize> {
        self.inner.iter().find(|(_, body)| body.contains(&b)).map(|(&h, _)| h)
    }
}

impl Lower<'_> {
    /// The IR blocks reached that lead to `b`.
    fn reached(&self, b: usize) -> Vec<usize> {
        let preds = &self.x.p.blocks[b].preds;
        preds.iter().copied().filter(|&q| self.block[q].is_some()).collect()
    }

    /// Finds the program's loops inside loops; before the first block is lowered.
    pub(super) fn find_nest(&mut self) {
        if on() && !self.counters.is_empty() {
            let reached = |b: usize| if self.block[b].is_some() { self.reached(b) } else { Vec::new() };
            let preds: Vec<_> = (0..self.x.p.blocks.len()).map(reached).collect();
            self.nest = Nest::of(&preds, &self.rpo);
        }
    }

    /// What a lane has spent when it goes from IR block `from` to `to`, in DXIL block `at`: the
    /// count of an innermost loop it leaves by that edge is added.
    fn spent_across(&mut self, from: usize, to: usize, at: usize) -> V {
        let spent = self.nest.spent[&from];
        match self.nest.inside(from) {
            Some(h) if !self.nest.inner[&h].contains(&to) => {
                let count = self.counters[&h].0;
                let sum = self.s.m.bin(at, Bin::Add, spent, count);
                self.s.m.tag(sum, Tag::Counter);
                sum
            }
            _ => spent,
        }
    }

    /// At the start of IR block `b`: what a lane has spent when it gets there.
    pub(super) fn nest_enter(&mut self, b: usize) {
        if self.nest.outer.is_empty() {
            return;
        }
        let inside = self.nest.inside(b);
        let spent = match self.reached(b)[..] {
            [] => self.s.m.i32(0),
            // Nothing is added inside an innermost loop.
            _ if inside.is_some_and(|h| h != b) => self.nest.spent[&inside.expect("inside")],
            [q] => self.spent_across(q, b, self.cur),
            _ => {
                let join = self.s.m.phi(self.cur, self.s.t.i32);
                self.s.m.tag(join, Tag::Counter);
                self.nest.joins.push((join, b));
                join
            }
        };
        self.nest.spent.insert(b, spent);
    }

    /// `test` (whether the loop of `header` goes on, for `p` below; whether it stops, for `p`
    /// at or above), and with it whether the lane is within the budget, for a loop that holds
    /// another; taken in the current block for the back edge of `latch`.
    pub(super) fn nest_limit(&mut self, latch: usize, header: usize, test: V, p: u8) -> V {
        if !self.nest.outer.contains(&header) {
            return test;
        }
        let (c, from) = (self.cur, self.cur_ir);
        let next = match self.nest.back.get(&(latch, header)) {
            Some(&next) => next,
            None => {
                let to = if latch == from { header } else { latch };
                let spent = self.spent_across(from, to, c);
                let one = self.s.m.i32(1);
                let next = self.s.m.bin(c, Bin::Add, spent, one);
                self.s.m.tag(next, Tag::Counter);
                self.nest.back.insert((latch, header), next);
                next
            }
        };
        let budget = self.s.m.i32(self.nest_budget());
        let within = self.s.m.cmp(c, p, next, budget);
        self.s.m.tag(within, Tag::Counter);
        let both = self.s.m.bin(c, if p == pred::IULT { Bin::And } else { Bin::Or }, test, within);
        self.s.m.tag(both, Tag::Counter);
        both
    }

    /// The iterations a lane may run in all before the loops that hold others are left: 16,384
    /// in a compute program, 4,096 in a pixel's, 8,192 in a vertex or mesh one. (Every pixel of
    /// 1280x720 at its budget is under a tenth of a second of the RX 580; a pixel that walks a
    /// tile's lights and the samples of each one's shadow comes to some hundreds.)
    // shortcut: a genuine nest of more is cut short too, as a genuine loop past its limit is.
    fn nest_budget(&self) -> u32 {
        let times = if self.s.pixel || self.s.mesh.is_some() || self.s.threads.is_none() { 32 } else { 4 };
        self.iteration_limit().saturating_mul(times)
    }

    /// Fills the joins, once every block is lowered.
    pub(super) fn fill_nest(&mut self) {
        for (join, b) in std::mem::take(&mut self.nest.joins) {
            let mut incoming = Vec::new();
            for q in self.reached(b) {
                let Some(tail) = self.tail[q] else { continue };
                let at = self.edges.get(&(q, b)).copied().unwrap_or(tail);
                let spent = match self.nest.back.get(&(q, b)) {
                    Some(&next) => next,
                    None => self.spent_across(q, b, at),
                };
                incoming.push((spent, at));
            }
            self.s.m.set_phi(join, incoming);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Nest, may_nest};

    /// 0 → 1 (outer) → 2 (inner, its own latch) → 3 → 1 or 4, and 4 → 5 (a loop alone) → 6.
    #[test]
    fn a_loop_that_holds_another_is_told_from_one_alone() {
        let preds = vec![vec![], vec![0, 3], vec![1, 2], vec![2], vec![3], vec![4, 5], vec![5]];
        let rpo: Vec<usize> = (0..7).collect();
        let nest = Nest::of(&preds, &rpo);
        assert_eq!(nest.outer.iter().copied().collect::<Vec<_>>(), [1]);
        assert_eq!(nest.inside(2), Some(2));
        assert_eq!(nest.inside(3), None, "after the inner loop, still in the outer");
        assert_eq!(nest.inside(5), Some(5));
        // The same without the outer's back edge: nothing to share, nothing changes.
        let preds = vec![vec![], vec![0], vec![1, 2], vec![2], vec![3], vec![4, 5], vec![5]];
        let nest = Nest::of(&preds, &rpo);
        assert!(nest.outer.is_empty() && nest.inner.is_empty());
    }

    #[test]
    fn code_with_two_branches_back_may_nest() {
        let code = |words: &[u32]| words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
        assert!(may_nest(&code(&[0xBF89_FFFA, 0x7E00_0206, 0xBF82_FFF0])));
        assert!(!may_nest(&code(&[0xBF89_FFFA, 0x7E00_0206, 0xBF82_0010])), "one goes on");
        assert!(!may_nest(&code(&[0xBF8A_FFFF, 0xBF8C_FFFF, 0xBF89_FFFA])), "a barrier and a wait");
    }
}
