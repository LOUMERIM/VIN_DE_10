//! What a list's steps come to, found once, by the thread that closes the
//! list (`VICTORY_LIST_PLAN=1`, off by default).
//!
//! The submitting thread went over all the steps of a submission once for
//! each question it has: what to ask the write watch about, which refreshes
//! lie under flights' writes, what is brought up to date in front, the steps
//! themselves (some 20,000 refreshes a frame, each a look in a table, of
//! ~4,500 copies), what shaders write. All of that is of one list at a time and does not
//! change once the list is closed: here it is folded per copy, and the
//! submitting thread only joins the lists' plans.
//!
//! The steps stay as they are. [`Act`]s are what is left of them to do in
//! order: a refresh takes up those of the same copy behind it, as far as no
//! step in between writes title memory or gives the copy to shaders, which
//! is what `Batch::add` made of them one by one.

use std::sync::Arc;

use super::*;
use crate::shadow::Shadow;

pub(super) fn on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_LIST_PLAN") {
        return on;
    }
    // Read here: whether lists are planned when they are closed.
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_LIST_PLAN"))
}

/// Whether lists are planned at their close at all ([`on`] may come and go
/// while the title runs, for lists closed before).
fn made() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        #[cfg(feature = "diagnostics")]
        if crate::ab::pick("VICTORY_LIST_PLAN").is_some() {
            return true;
        }
        crate::switch::on("VICTORY_LIST_PLAN")
    })
}

/// No range yet: the least address and the most.
const NONE: (usize, usize) = (usize::MAX, 0);

fn widen(range: &mut (usize, usize), from: usize, to: usize) {
    *range = (range.0.min(from), range.1.max(to));
}

/// A host copy that a list's steps touch.
pub(super) struct Copy {
    pub(super) shadow: Arc<Shadow>,
    /// The refreshes before the list's first write of it by shaders
    /// (from, to; from above to: none).
    pub(super) front: (usize, usize),
    /// All its refreshes, likewise.
    pub(super) all: (usize, usize),
    /// What the list's shaders write of it: address and bytes, each once.
    pub(super) written: Vec<(usize, usize)>,
}

/// A step to do: a refresh of `copies[.0]` from, to; or a step by its place.
#[derive(Debug, PartialEq, Clone, Copy)]
pub(super) enum Act {
    Refresh(u32, usize, usize),
    Step(u32),
}

/// See the module's text.
pub(super) struct Plan {
    /// In the order of their first touch.
    pub(super) copies: Vec<Copy>,
    pub(super) acts: Vec<Act>,
    /// The textures brought up to date, in order.
    pub(super) textures: Vec<Arc<crate::texture::Staging>>,
    /// Its bottom-of-pipe writes: address, what, bytes.
    pub(super) writes: Vec<(usize, crate::queue::Written, usize)>,
    /// The steps that are neither refreshes nor declarations.
    pub(super) reads: Vec<u32>,
    /// The steps it was made of.
    pub(super) steps: usize,
    /// The refreshes among them, and their bytes (for the frame line).
    #[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
    pub(super) refreshes: (u64, u64),
    /// A buffer copy or a run of ours on the CPU is among them.
    pub(super) writes_title: bool,
    /// What was done for it ahead ([`super::early`]).
    pub(super) early: super::early::Mark,
}

/// A step as [`fold`] sees it: the copy by a number of its own.
#[derive(Clone, Copy)]
enum Seen {
    Refresh(u32, usize, usize),
    /// Given to shaders.
    Write(u32),
    /// Title memory may be written.
    Title,
    Other,
}

/// The acts `steps` come to.
fn fold(steps: impl Iterator<Item = Seen>) -> Vec<Act> {
    let mut acts: Vec<Act> = Vec::new();
    // Per copy: the act that takes up its next refresh, and under which
    // count of title writes it was made.
    let mut open: Vec<(usize, u32)> = Vec::new();
    let mut titles = 1u32;
    for (i, step) in steps.enumerate() {
        match step {
            Seen::Refresh(copy, from, to) => {
                let n = copy as usize;
                if open.len() <= n {
                    open.resize(n + 1, (0, 0));
                }
                if open[n].1 == titles
                    && let Some(Act::Refresh(_, a, b)) = acts.get_mut(open[n].0)
                {
                    (*a, *b) = ((*a).min(from), (*b).max(to));
                    continue;
                }
                open[n] = (acts.len(), titles);
                acts.push(Act::Refresh(copy, from, to));
                continue;
            }
            Seen::Write(copy) => {
                if let Some(o) = open.get_mut(copy as usize) {
                    o.1 = 0;
                }
            }
            Seen::Title => titles += 1,
            Seen::Other => {}
        }
        acts.push(Act::Step(i as u32));
    }
    acts
}

impl Plan {
    fn of(steps: &[Step], writes: &[(usize, crate::queue::Written, usize)]) -> Plan {
        let mut at: ByCopy<u32> = ByCopy::default();
        let mut copies: Vec<Copy> = Vec::new();
        let mut textures = Vec::new();
        let (mut refreshes, mut writes_title) = ((0, 0), false);
        let mut last = u32::MAX;
        let mut number = |copies: &mut Vec<Copy>, shadow: &Arc<Shadow>| {
            // (Most come several times on end.)
            if copies.get(last as usize).is_some_and(|c| Arc::ptr_eq(&c.shadow, shadow)) {
                return last;
            }
            last = *at.entry(Arc::as_ptr(shadow) as usize).or_insert_with(|| {
                copies.push(Copy { shadow: shadow.clone(), front: NONE, all: NONE, written: Vec::new() });
                copies.len() as u32 - 1
            });
            last
        };
        let mut seen: Vec<Seen> = Vec::with_capacity(steps.len());
        for step in steps {
            seen.push(match step {
                Step::Refresh(shadow, from, len) => {
                    refreshes = (refreshes.0 + 1, refreshes.1 + *len as u64);
                    let n = number(&mut copies, shadow);
                    let copy = &mut copies[n as usize];
                    widen(&mut copy.all, *from, *from + *len);
                    if copy.written.is_empty() {
                        widen(&mut copy.front, *from, *from + *len);
                    }
                    Seen::Refresh(n, *from, *from + *len)
                }
                Step::GpuWrite(shadow, from, len) => {
                    let n = number(&mut copies, shadow);
                    let copy = &mut copies[n as usize];
                    if !copy.written.contains(&(*from, *len)) {
                        copy.written.push((*from, *len));
                    }
                    Seen::Write(n)
                }
                Step::Texture(upload) => {
                    textures.push(upload.staging.clone());
                    Seen::Other
                }
                Step::Copy(..) | Step::Run(_) => {
                    writes_title = true;
                    Seen::Title
                }
                Step::Placed(_) => Seen::Title,
                Step::Fill(..) | Step::Host(..) => Seen::Other,
            });
        }
        let others = steps.iter().enumerate().filter(|(_, s)| !matches!(s, Step::Refresh(..) | Step::GpuWrite(..)));
        Plan {
            reads: others.map(|(i, _)| i as u32).collect(),
            copies,
            acts: fold(seen.into_iter()),
            textures,
            writes: writes.to_vec(),
            steps: steps.len(),
            refreshes,
            writes_title,
            early: Default::default(),
        }
    }
}

impl HostList {
    /// The list is closed: its plan is made, if lists have one.
    pub(super) fn make_plan(&self) {
        if made() {
            let mut deferred = self.deferred();
            deferred.plan = Some(Arc::new(Plan::of(&deferred.copies, &deferred.writes)));
        }
    }

    /// Its plan if it was made at its close, of the steps it has.
    pub(super) fn plan_made(&self) -> Option<Arc<Plan>> {
        let deferred = self.deferred();
        deferred.plan.as_ref().filter(|p| p.steps == deferred.copies.len()).cloned()
    }

    /// Its plan, made now if there is none.
    fn plan(&self) -> Arc<Plan> {
        self.plan_made().unwrap_or_else(|| {
            let deferred = self.deferred();
            Arc::new(Plan::of(&deferred.copies, &deferred.writes))
        })
    }
}

/// The plans of `runs`, with [`on`].
pub(super) fn of(runs: &[&HostList]) -> Option<Vec<Arc<Plan>>> {
    on().then(|| runs.iter().map(|list| list.plan()).collect())
}

/// Per copy of `plans` the span of all its refreshes.
fn spans<'a>(plans: impl Iterator<Item = &'a Plan>, wanted: impl Fn(&Shadow) -> bool) -> Vec<(&'a Arc<Shadow>, usize, usize)> {
    let mut at: ByCopy<Option<usize>> = ByCopy::default();
    let mut spans: Vec<(&Arc<Shadow>, usize, usize)> = Vec::new();
    for copy in plans.flat_map(|p| &p.copies) {
        let (from, to) = copy.all;
        if from >= to {
            continue;
        }
        let place = at.entry(Arc::as_ptr(&copy.shadow) as usize).or_insert_with(|| {
            wanted(&copy.shadow).then(|| {
                spans.push((&copy.shadow, from, to));
                spans.len() - 1
            })
        });
        if let Some(i) = *place {
            let s = &mut spans[i];
            (s.1, s.2) = (s.1.min(from), s.2.max(to));
        }
    }
    spans
}

/// Per copy of a submission's plans the span of all its refreshes, made once
/// for the three that want it: [`asks`], [`under`] and, with [`front_all`],
/// [`front`] each went through all the lists' copies with a table of its own
/// (~6 ms a frame of the submitting thread, run prof62-k).
/// `VICTORY_PLAN_UNION=1`, off by default.
pub(super) struct Union(Vec<(Arc<Shadow>, usize, usize)>);

impl Union {
    pub(super) fn of(plans: &[Arc<Plan>]) -> Option<Union> {
        if !crate::asked!("VICTORY_PLAN_UNION") {
            return None;
        }
        let most: usize = plans.iter().map(|p| p.copies.len()).max().unwrap_or(0);
        let mut at: ByCopy<u32> = ByCopy::with_capacity_and_hasher(2 * most, Default::default());
        let mut spans: Vec<(&Arc<Shadow>, usize, usize)> = Vec::with_capacity(2 * most);
        for copy in plans.iter().flat_map(|p| &p.copies) {
            let (from, to) = copy.all;
            if from >= to {
                continue;
            }
            match at.entry(Arc::as_ptr(&copy.shadow) as usize) {
                std::collections::hash_map::Entry::Occupied(at) => {
                    let s = &mut spans[*at.get() as usize];
                    (s.1, s.2) = (s.1.min(from), s.2.max(to));
                }
                std::collections::hash_map::Entry::Vacant(new) => {
                    new.insert(spans.len() as u32);
                    spans.push((&copy.shadow, from, to));
                }
            }
        }
        Some(Union(spans.into_iter().map(|(s, from, to)| (s.clone(), from, to)).collect()))
    }

    pub(super) fn asks(&self) -> Vec<(usize, usize)> {
        self.0.iter().filter(|s| s.0.asked_ahead()).map(|s| (s.1, s.2)).collect()
    }

    pub(super) fn under(&self) -> Vec<(Arc<Shadow>, usize, usize)> {
        self.0.iter().filter(|s| s.0.writes_pending()).cloned().collect()
    }

    /// [`front`]'s, if that is all of them.
    pub(super) fn front(self) -> Option<Vec<(Arc<Shadow>, usize, usize)>> {
        front_all().then_some(self.0)
    }
}

/// What a submission of `plans` asks the write watch about: per copy, the
/// span of its refreshes.
pub(super) fn asks<'a>(plans: impl Iterator<Item = &'a Plan>) -> Vec<(usize, usize)> {
    spans(plans, Shadow::asked_ahead).into_iter().map(|(_, from, to)| (from, to)).collect()
}

/// The copies of `plans` that shaders may be writing, with the spans of their
/// refreshes ([`stale_under_flights`]).
pub(super) fn under<'a>(plans: impl Iterator<Item = &'a Plan>) -> Vec<(Arc<Shadow>, usize, usize)> {
    spans(plans, Shadow::writes_pending).into_iter().map(|(s, from, to)| (s.clone(), from, to)).collect()
}

/// Whether all refreshes of a submission are done in front of its steps
/// (`VICTORY_FRONT_ALL=1`, off by default), those of a copy its shaders were
/// given before too, which stayed where they stood in the list: one of them
/// is the title's big heap, which the skinning writes, and every submission
/// ended with another look at all of it (17 flushes a frame, 6.7 ms on the
/// submitting thread, timeline tl26-k). They take the title's bytes as they
/// are before the shaders write either way; a step that writes title memory
/// has them asked for again.
fn front_all() -> bool {
    crate::asked!("VICTORY_FRONT_ALL")
}

/// [`super::front_spans`] of the submission, whose parts begin at `parts`.
pub(super) fn front(plans: &[Arc<Plan>], parts: &[usize]) -> Vec<(Arc<Shadow>, usize, usize)> {
    if front_all() {
        return spans(plans.iter().map(|p| &**p), |_| true).into_iter().map(|(s, from, to)| (s.clone(), from, to)).collect();
    }
    let mut at: ByCopy<usize> = ByCopy::default();
    let mut spans: Vec<(&Arc<Shadow>, usize, usize)> = Vec::new();
    let mut given: Vec<u32> = Vec::new();
    let mut part = 1;
    for (n, plan) in plans.iter().enumerate() {
        if parts.contains(&n) {
            part += 1;
        }
        for copy in &plan.copies {
            let i = *at.entry(Arc::as_ptr(&copy.shadow) as usize).or_insert_with(|| {
                spans.push((&copy.shadow, NONE.0, NONE.1));
                given.push(0);
                spans.len() - 1
            });
            // What the list refreshes before it writes the copy counts unless
            // an earlier list of this part gave the copy to shaders.
            if given[i] != part && copy.front.0 < copy.front.1 {
                let s = &mut spans[i];
                (s.1, s.2) = (s.1.min(copy.front.0), s.2.max(copy.front.1));
            }
            if !copy.written.is_empty() {
                given[i] = part;
            }
        }
    }
    spans.into_iter().filter(|s| s.1 < s.2).map(|(s, from, to)| (s.clone(), from, to)).collect()
}

/// [`super::declared_writes`] of the submission.
pub(super) fn declared<'a>(plans: impl Iterator<Item = &'a Plan>) -> Vec<Declared> {
    let mut back: Vec<Declared> = Vec::new();
    let mut places: ByCopy<usize> = ByCopy::default();
    let mut seen = std::collections::HashSet::<(usize, usize, usize), std::hash::BuildHasherDefault<AddressHash>>::default();
    for copy in plans.flat_map(|p| &p.copies).filter(|c| !c.written.is_empty()) {
        let key = Arc::as_ptr(&copy.shadow) as usize;
        let i = *places.entry(key).or_insert_with(|| {
            back.push((copy.shadow.clone(), Vec::new()));
            back.len() - 1
        });
        back[i].1.extend(copy.written.iter().filter(|w| seen.insert((key, w.0, w.1))).map(|w| (w.0, w.0 + w.1)));
    }
    back
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refresh_takes_up_those_of_its_copy_up_to_a_title_write_or_its_shaders() {
        use Seen::{Other, Refresh, Title, Write};
        let acts = fold(
            [
                Refresh(0, 10, 20),
                Refresh(1, 0, 5),
                Refresh(0, 5, 12),
                Other,
                Refresh(1, 7, 9),
                Write(0),
                Refresh(0, 30, 40),
                Refresh(1, 9, 11),
                Title,
                Refresh(0, 1, 2),
                Refresh(1, 1, 2),
                Refresh(0, 2, 3),
            ]
            .into_iter(),
        );
        assert_eq!(
            acts,
            [
                Act::Refresh(0, 5, 20),
                Act::Refresh(1, 0, 11),
                Act::Step(3),
                Act::Step(5),
                Act::Refresh(0, 30, 40),
                Act::Step(8),
                Act::Refresh(0, 1, 3),
                Act::Refresh(1, 1, 2),
            ]
        );
    }

    /// Random submissions: the plans of the lists joined say what the steps
    /// of all the lists, gone over one by one, say.
    #[test]
    fn the_plans_of_the_lists_joined_say_what_the_steps_say() {
        let mut seed = 0x9e37_79b9_u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let shadows: Vec<Arc<Shadow>> = (0..6).map(|i| Shadow::unbacked(0x10_0000 * (i + 1), std::ptr::null_mut(), 0x1_0000, false)).collect();
        for _ in 0..200 {
            let lists: Vec<Vec<Step>> = (0..1 + next(5))
                .map(|_| {
                    (0..next(30))
                        .map(|_| {
                            let shadow = shadows[next(6)].clone();
                            let (from, len) = (shadow.span().0 as usize + next(64) * 16, 16 + next(32) * 16);
                            match next(6) {
                                0 => Step::GpuWrite(shadow, from, len),
                                1 => Step::Fill(0, from, len, None),
                                _ => Step::Refresh(shadow, from, len),
                            }
                        })
                        .collect()
                })
                .collect();
            let parts: Vec<usize> = (1..lists.len()).filter(|_| next(3) == 0).collect();
            let plans: Vec<Arc<Plan>> = lists.iter().map(|l| Arc::new(Plan::of(l, &[]))).collect();
            let key = |s: &Arc<Shadow>| Arc::as_ptr(s) as usize;
            let mut touches = Vec::new();
            for (n, list) in lists.iter().enumerate() {
                if parts.contains(&n) {
                    touches.push(Touch::Part);
                }
                for step in list {
                    match step {
                        Step::Refresh(s, at, len) => touches.push(Touch::Refresh(key(s), *at, *at + *len)),
                        Step::GpuWrite(s, ..) => touches.push(Touch::Write(key(s))),
                        _ => {}
                    }
                }
            }
            let got: Vec<(usize, usize, usize)> = front(&plans, &parts).iter().map(|(s, a, b)| (key(s), *a, *b)).collect();
            assert_eq!(got, front_spans(touches.into_iter()));
            // What shaders write, per copy in order, each range once.
            let mut want: Vec<(usize, Vec<(usize, usize)>)> = Vec::new();
            for step in lists.iter().flatten() {
                if let Step::GpuWrite(s, at, len) = step {
                    let i = want.iter().position(|w| w.0 == key(s)).unwrap_or_else(|| {
                        want.push((key(s), Vec::new()));
                        want.len() - 1
                    });
                    if !want[i].1.contains(&(*at, *at + *len)) {
                        want[i].1.push((*at, *at + *len));
                    }
                }
            }
            want.sort_unstable();
            let mut got: Vec<(usize, Vec<(usize, usize)>)> = declared(plans.iter().map(|p| &**p)).iter().map(|(s, r)| (key(s), r.clone())).collect();
            got.sort_unstable();
            assert_eq!(got, want);
            // Every refresh lies in an act of its copy, and nothing else is
            // left out.
            for (list, plan) in lists.iter().zip(&plans) {
                let steps: Vec<u32> = plan.acts.iter().filter_map(|a| if let Act::Step(i) = a { Some(*i) } else { None }).collect();
                let others: Vec<u32> =
                    list.iter().enumerate().filter(|(_, s)| !matches!(s, Step::Refresh(..))).map(|(i, _)| i as u32).collect();
                assert_eq!(steps, others);
            }
        }
    }
}
