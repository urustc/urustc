//! Trait goals that repeat through one another when not all their traits
//! are auto traits, decided in the order rustc's fulfillment does
//! (`markers/proof-scope/`).
//!
//! A cycle of auto trait goals holds, and one through an ordinary trait's
//! goal is an error, but which cycles rustc meets depends on what it asked
//! before: `struct Root(Checked<Node>, Link<Node>)`, whose `Checked<T>` asks
//! an ordinary trait of `T` and `Link<T>` the marker itself, is `Send` one
//! way round and not the other. Fulfillment keeps every goal once, in the
//! order they were met, with the goals that asked for it:
//! - A goal of a global type is first evaluated: its conditions depth
//!   first, a goal evaluated before holding again. Only one that meets no
//!   cycle through an ordinary trait's goal holds so, and asks nothing more.
//! - Any other goal asks the conditions of its implementation.
//! - Last, each goal in order follows those that asked for it, not entering
//!   one twice. Meeting a goal on the way is a cycle, an error when an
//!   ordinary trait's goal lies between.
//!
//! The solvers prove their goals depth first and come here only when one
//! failed for a cycle through an ordinary trait's goal.

use super::provisional::Provisional;
use super::traits::TraitRef;
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;
use std::hash::Hash;

/// The goal that a type is well formed, which asks what its aggregates'
/// declarations do.
const FORMED: u32 = NONE;
/// The goal that a type is sized. Its own conditions close no cycle.
const SIZED: u32 = NONE - 1;

/// The conditions evaluations ask at most in one search; past them a goal
/// asks its own as if evaluated in vain.
const EVALUATIONS: u32 = 1 << 20;

/// What a search asks of the goals `G` it meets.
trait Goals<G> {
    /// The conditions of `goal`'s one implementation, in the order they are
    /// asked; none if nothing implements it.
    fn conditions(&mut self, goal: G) -> TResult<Option<Vec<G>>>;

    /// How `goal` takes part in the search.
    fn part(&self, goal: G) -> Part;
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Part {
    /// Whether a cycle of such goals holds.
    coinductive: bool,
    /// Whether the goal is evaluated before its conditions are asked.
    evaluated: bool,
}

struct Goal<G> {
    goal: G,
    part: Part,
    /// Its conditions, a range of [`Search::edges`], once asked.
    conditions: Option<(u32, u32)>,
    /// Whether evaluating it found that it holds.
    holds: bool,
    /// Its place in the evaluation that is asking it, counted from 1.
    place: u32,
}

/// A goal an evaluation found to hold, or not to, for a cycle through an
/// ordinary trait's.
const HELD: u32 = 0;
const REFUSED: u32 = 1;

/// A goal being evaluated.
struct Level {
    goal: u32,
    next: u32,
    end: u32,
    /// The entries of [`Search::leaning`] before it.
    mark: usize,
    /// Whether the conditions asked so far hold.
    holds: bool,
    /// The lowest place a cycle of its conditions reached.
    lowest: usize,
    /// How many of the goals up to this one are not coinductive.
    ordinary: u32,
}

/// A goal fulfillment keeps, with those that asked for it.
struct Kept {
    goal: u32,
    depth: u32,
    askers: Vec<u32>,
}

struct Search<'s, G, S> {
    source: &'s mut S,
    goals: Vec<Goal<G>>,
    of: FxMap<G, u32>,
    edges: Vec<u32>,
    /// The goals an evaluation settled if one it is asking holds, each with
    /// what it found ([`HELD`] or [`REFUSED`]).
    leaning: Provisional,
    evaluations: u32,
}

impl<G: Copy + Eq + Hash, S: Goals<G>> Search<'_, G, S> {
    fn enter(&mut self, goal: G) -> u32 {
        let next = self.goals.len() as u32;
        let at = *self.of.entry(goal).or_insert(next);
        if at == next {
            self.goals.push(Goal {
                goal,
                part: self.source.part(goal),
                conditions: None,
                holds: false,
                place: 0,
            });
        }
        at
    }

    /// The conditions of goal `at`, a range of [`Search::edges`].
    fn conditions(&mut self, at: u32) -> TResult<Option<(u32, u32)>> {
        if let Some(known) = self.goals[at as usize].conditions {
            return Ok(Some(known));
        }
        let Some(found) = self.source.conditions(self.goals[at as usize].goal)? else {
            return Ok(None);
        };
        let first = self.edges.len() as u32;
        for goal in found {
            let condition = self.enter(goal);
            self.edges.push(condition);
        }
        let known = (first, self.edges.len() as u32);
        self.goals[at as usize].conditions = Some(known);
        Ok(Some(known))
    }

    /// Whether goal `root` holds with no goal asked before it but those
    /// evaluated so. As rustc does, it asks every condition whatever the
    /// others gave, and forgets the goals that lean on another once one is
    /// refused or the other settled: both decide what later evaluations find.
    fn evaluates(&mut self, root: u32) -> TResult<bool> {
        let mut levels: Vec<Level> = Vec::new();
        let mut entered = self.evaluate(&mut levels, root)?;
        while entered {
            let own = levels.len() - 1;
            let level = &mut levels[own];
            if level.next == level.end {
                let level = levels.pop().expect("the last level");
                self.goals[level.goal as usize].place = 0;
                if !level.holds {
                    self.leaning.discard(0);
                }
                if level.lowest >= own {
                    self.goals[level.goal as usize].holds |= level.holds;
                    self.leaning.discard(level.mark);
                } else {
                    let found = if level.holds { HELD } else { REFUSED };
                    (self.leaning).keep(level.mark, (found, level.goal), level.lowest);
                }
                let Some(asker) = levels.last_mut() else {
                    return Ok(level.holds);
                };
                asker.lowest = asker.lowest.min(level.lowest);
                asker.holds &= level.holds;
                continue;
            }
            let condition = self.edges[level.next as usize];
            level.next += 1;
            let goal = &self.goals[condition as usize];
            if goal.holds {
                continue;
            }
            let leans = |found| self.leaning.leans_on((found, condition), 0);
            if let Some(lowest) = leans(HELD) {
                level.lowest = level.lowest.min(lowest);
            } else if let Some(lowest) = leans(REFUSED) {
                level.lowest = level.lowest.min(lowest);
                level.holds = false;
            } else if goal.place > 0 {
                let place = goal.place as usize;
                level.lowest = level.lowest.min(place - 1);
                let before = place.checked_sub(2).map_or(0, |b| levels[b].ordinary);
                let level = &mut levels[own];
                level.holds &= level.ordinary == before;
            } else {
                entered = self.evaluate(&mut levels, condition)?;
            }
        }
        for level in levels {
            self.goals[level.goal as usize].place = 0;
        }
        self.leaning.discard(0);
        Ok(false)
    }

    /// Begins to evaluate goal `at`, unless nothing implements it or the
    /// search went too far.
    fn evaluate(&mut self, levels: &mut Vec<Level>, at: u32) -> TResult<bool> {
        self.evaluations += 1;
        if self.evaluations > EVALUATIONS || levels.len() > super::autoproof::AUTO_DEPTH as usize {
            return Ok(false);
        }
        let Some((next, end)) = self.conditions(at)? else {
            return Ok(false);
        };
        let ordinary = u32::from(!self.goals[at as usize].part.coinductive);
        self.goals[at as usize].place = levels.len() as u32 + 1;
        levels.push(Level {
            goal: at,
            next,
            end,
            mark: self.leaning.mark(0),
            holds: true,
            lowest: usize::MAX,
            ordinary: ordinary + levels.last().map_or(0, |l| l.ordinary),
        });
        Ok(true)
    }

    /// Whether the goals `roots`, asked in order, hold.
    fn fulfills(&mut self, roots: &[G]) -> TResult<bool> {
        let mut kept: Vec<Kept> = Vec::new();
        // Per goal, its index among the kept ones.
        let mut index: Vec<u32> = Vec::new();
        for &root in roots {
            let goal = self.enter(root);
            index.resize(self.goals.len(), NONE);
            if index[goal as usize] == NONE {
                index[goal as usize] = kept.len() as u32;
                kept.push(Kept {
                    goal,
                    depth: 0,
                    askers: Vec::new(),
                });
            }
        }
        let mut at = 0;
        while at < kept.len() {
            let Kept { goal, depth, .. } = kept[at];
            let asker = at as u32;
            at += 1;
            if self.goals[goal as usize].part.evaluated && self.evaluates(goal)? {
                continue;
            }
            let Some((first, end)) = self.conditions(goal)? else {
                return Ok(false);
            };
            if first < end && depth > super::autoproof::AUTO_DEPTH
                || kept.len() > super::autoproof::AUTO_COMPONENTS
            {
                return Ok(false);
            }
            index.resize(self.goals.len(), NONE);
            for edge in first..end {
                let goal = self.edges[edge as usize];
                let known = index[goal as usize];
                if known == NONE {
                    index[goal as usize] = kept.len() as u32;
                    kept.push(Kept {
                        goal,
                        depth: depth + 1,
                        askers: vec![asker],
                    });
                } else if kept[known as usize].askers.last() != Some(&asker) {
                    kept[known as usize].askers.push(asker);
                }
            }
        }
        Ok(self.cycles_hold(&kept))
    }

    /// Whether every cycle met from each of `kept` in turn, along those that
    /// asked for it, holds.
    fn cycles_hold(&self, kept: &[Kept]) -> bool {
        let ordinary = |at: u32| {
            let goal = &self.goals[kept[at as usize].goal as usize];
            u32::from(!goal.part.coinductive)
        };
        // Per goal, its place on the path counted from 1, or `NONE` once
        // left.
        let mut places = vec![0; kept.len()];
        // The path: each goal, the next to follow of those that asked for
        // it, and how many goals up to it are not coinductive.
        let mut path: Vec<(u32, usize, u32)> = Vec::new();
        for start in 0..kept.len() as u32 {
            if places[start as usize] == NONE {
                continue;
            }
            places[start as usize] = 1;
            path.push((start, 0, ordinary(start)));
            while let Some(&mut (at, ref mut next, count)) = path.last_mut() {
                let Some(&asker) = kept[at as usize].askers.get(*next) else {
                    places[at as usize] = NONE;
                    path.pop();
                    continue;
                };
                *next += 1;
                match places[asker as usize] {
                    NONE => {}
                    0 => {
                        places[asker as usize] = path.len() as u32 + 1;
                        path.push((asker, 0, count + ordinary(asker)));
                    }
                    place => {
                        let before = (place as usize).checked_sub(2);
                        if count != before.map_or(0, |b| path[b].2) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
}

/// The declaration prover as the source of a search's conditions, under
/// assumptions `env`, reporting at `at`.
struct Prover<'p, 'c> {
    cx: &'p mut Cx<'c>,
    env: &'p [TraitRef],
    at: (u32, NodeId),
}

impl Goals<TraitRef> for Prover<'_, '_> {
    fn conditions(&mut self, goal: TraitRef) -> TResult<Option<Vec<TraitRef>>> {
        match goal.def {
            SIZED => Ok(Some(Vec::new())),
            FORMED => Ok(Some(self.cx.formed_conditions(goal))),
            _ => self.cx.goal_conditions(self.env, goal, self.at),
        }
    }

    fn part(&self, goal: TraitRef) -> Part {
        let targs = self.cx.out.types.list(goal.targs);
        Part {
            coinductive: goal.def == SIZED
                || goal.def != FORMED && self.cx.out.traits.is_auto(goal.def),
            evaluated: goal.def < SIZED && targs.iter().all(|&t| self.cx.evaluated(t)),
        }
    }
}

impl Cx<'_> {
    /// Whether goal `trait_def` of `targs` and `regions` holds as rustc's
    /// fulfillment orders the goals of a use that requires it: that its type
    /// is well formed and sized, then the goal itself.
    pub(super) fn fulfills(
        &mut self,
        env: &[TraitRef],
        (trait_def, targs, regions): (u32, &[TyId], &[Region]),
        at: (u32, NodeId),
    ) -> TResult<bool> {
        let goal = self.goal_of(trait_def, targs, regions);
        let Some(&subject) = self.out.types.list(goal.targs).first() else {
            return Ok(false);
        };
        let roots = [
            self.type_goal(FORMED, subject),
            self.type_goal(SIZED, subject),
            goal,
        ];
        let recorded = self.proofs.needs.as_ref().map_or(0, Vec::len);
        let mut source = Prover { cx: self, env, at };
        let held = Search {
            source: &mut source,
            goals: Vec::new(),
            of: FxMap::default(),
            edges: Vec::new(),
            leaning: Provisional::default(),
            evaluations: 0,
        }
        .fulfills(&roots);
        if let (Some(needs), Ok(false)) = (&mut self.proofs.needs, &held) {
            needs.truncate(recorded);
        }
        held
    }

    /// Goal `def` of type `ty` alone.
    fn type_goal(&mut self, def: u32, ty: TyId) -> TraitRef {
        TraitRef {
            def,
            args: List::EMPTY,
            targs: self.out.types.intern_list(&[ty]),
        }
    }

    /// The conditions of `goal`'s implementation under `env`, the prover's
    /// own steps below it recorded instead of taken.
    fn goal_conditions(
        &mut self,
        env: &[TraitRef],
        goal: TraitRef,
        (file, node): (u32, NodeId),
    ) -> TResult<Option<Vec<TraitRef>>> {
        let targs = self.out.types.list(goal.targs).to_vec();
        let regions: Vec<Region> = (self.out.types.list(goal.args).iter())
            .map(|&r| Region::from_raw(r))
            .collect();
        self.proofs.step = Some(Vec::new());
        let held = self.proves(env, goal.def, &targs, &regions, 0, file, node);
        let found = self.proofs.step.take().unwrap_or_default();
        Ok(held?.then_some(found))
    }

    /// What the well-formedness of `goal`'s type asks: an aggregate's sized
    /// parameters, its declaration's traits, then its arguments'.
    fn formed_conditions(&mut self, goal: TraitRef) -> Vec<TraitRef> {
        let types = &self.out.types;
        let Some(&ty) = types.list(goal.targs).first() else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let parts: Vec<TyId> = match types.kind(ty) {
            TyKind::Adt { def, args, targs } => {
                let targs = types.list(targs).to_vec();
                let regions: Vec<Region> = (types.list(args).iter())
                    .map(|&r| Region::from_raw(r))
                    .collect();
                self.sized_conditions(def, &targs, &mut found);
                let preds: Vec<TraitRef> = (self.out.traits.preds_of(def).iter())
                    .map(|p| p.tref)
                    .filter(|p| !self.out.traits.is_equality(p.def))
                    .collect();
                for p in preds {
                    let items = self.instantiate_pred(p, &targs, Some(&regions));
                    let args: Vec<u32> = (self.instantiate_regions(p.args, Some(&regions)).iter())
                        .map(|r| r.raw())
                        .collect();
                    found.push(TraitRef {
                        def: p.def,
                        args: self.out.types.intern_list(&args),
                        targs: self.out.types.intern_list(&items),
                    });
                }
                targs
            }
            TyKind::Tuple(list) => types.list(list).to_vec(),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                vec![elem]
            }
            TyKind::Pointer { pointee: t, .. } | TyKind::Reference { referent: t, .. } => vec![t],
            _ => Vec::new(),
        };
        for part in parts {
            found.push(self.type_goal(FORMED, part));
        }
        found
    }

    /// Adds to `found` that the types item `def`'s sized parameters take
    /// among `targs` are sized.
    fn sized_conditions(&mut self, def: u32, targs: &[TyId], found: &mut Vec<TraitRef>) {
        let terms: Vec<TyId> = self.params_of(def).iter().map(|p| p.term).collect();
        for (term, &t) in terms.into_iter().zip(targs) {
            if matches!(self.out.types.kind(term), TyKind::Param { .. })
                && self.out.types.is_sized(term)
            {
                found.push(self.type_goal(SIZED, t));
            }
        }
    }

    /// While a goal's conditions are recorded, those that impl `self_def`'s
    /// parameters, given `out`, are sized.
    pub(super) fn record_sized(&mut self, self_def: u32, out: &[TyId]) {
        if let Some(mut found) = self.proofs.step.take() {
            self.sized_conditions(self_def, out, &mut found);
            self.proofs.step = Some(found);
        }
    }

    /// While a goal's conditions are recorded, records goal `trait_def` of
    /// `targs` and `regions`; whether it did.
    pub(super) fn records(&mut self, trait_def: u32, targs: &[TyId], regions: &[Region]) -> bool {
        if self.proofs.step.is_none() {
            return false;
        }
        let goal = self.goal_of(trait_def, targs, regions);
        self.proofs.step.iter_mut().for_each(|s| s.push(goal));
        true
    }

    /// Goal `trait_def` of `targs` and `regions` as a search keeps it: up to
    /// regions unless the proof records what it requires of them.
    fn goal_of(&mut self, trait_def: u32, targs: &[TyId], regions: &[Region]) -> TraitRef {
        let args: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let types = &mut self.out.types;
        let targs = match self.proofs.needs {
            Some(_) => types.intern_list(targs),
            None => {
                let mut memo = FxMap::default();
                let erased: Vec<TyId> = (targs.iter())
                    .map(|&t| match self.proofs.use_site {
                        true => super::declproof::erase_deep(types, t, &mut memo),
                        false => super::declproof::erase_outer(types, t, 0, &mut memo),
                    })
                    .collect();
                types.intern_list(&erased)
            }
        };
        TraitRef {
            def: trait_def,
            args: types.intern_list(&args),
            targs,
        }
    }

    /// Whether [`Cx::fulfills`] is to decide a goal of `targs` whose depth
    /// first proof `held` or not: it failed for a cycle through an ordinary
    /// trait's goal, or held by passing over one as only an evaluation does,
    /// which a goal naming a parameter or a lifetime has none of.
    pub(super) fn asks_fulfillment(&self, held: bool, targs: &[TyId]) -> bool {
        let search = &self.proofs.provisional;
        match held {
            true => search.crossed && !targs.iter().all(|&t| self.evaluated(t)),
            false => search.mixed,
        }
    }

    /// Whether rustc evaluates a goal of `ty` before it asks its conditions:
    /// it names no parameter, and no lifetime, which an evaluation leaves
    /// open.
    pub(super) fn evaluated(&self, ty: TyId) -> bool {
        let types = &self.out.types;
        !types.has_params(ty) && !types.names_lifetime(ty) && !types.has_projections(ty)
    }

    /// The fields of a normalized type as [`Cx::records`] takes them.
    pub(super) fn records_parts(&mut self, trait_def: u32, parts: &[TyId]) -> bool {
        parts.iter().all(|&t| self.records(trait_def, &[t], &[])) && self.proofs.step.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Goals, Part, Provisional, Search, TResult};
    use crate::names::FxMap;

    /// `L<T>`'s implementation asks the marker of `T`, `C<T>`'s an ordinary
    /// trait and `B<T>`'s that and the marker; a blanket implementation of
    /// the ordinary trait asks the marker.
    #[derive(Clone, Copy)]
    enum Field {
        L(u32),
        C(u32),
        B(u32),
    }
    use Field::{B, C, L};

    /// The aggregates by index, with their fields.
    struct Program<'p> {
        types: &'p [&'p [Field]],
        evaluated: bool,
    }

    /// What a goal is asked of.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    enum Ask {
        Sized(u32),
        Ordinary(u32),
        Marker(u32),
        Field(u32, u8),
    }

    impl Goals<Ask> for Program<'_> {
        fn conditions(&mut self, goal: Ask) -> TResult<Option<Vec<Ask>>> {
            let field = |f: &Field| match *f {
                L(t) => Ask::Field(t, 0),
                C(t) => Ask::Field(t, 1),
                B(t) => Ask::Field(t, 2),
            };
            Ok(Some(match goal {
                Ask::Sized(_) => Vec::new(),
                Ask::Ordinary(t) => vec![Ask::Sized(t), Ask::Marker(t)],
                Ask::Marker(t) => self.types[t as usize].iter().map(field).collect(),
                Ask::Field(t, 0) => vec![Ask::Sized(t), Ask::Marker(t)],
                Ask::Field(t, 1) => vec![Ask::Sized(t), Ask::Ordinary(t)],
                Ask::Field(t, _) => vec![Ask::Sized(t), Ask::Ordinary(t), Ask::Marker(t)],
            }))
        }

        fn part(&self, goal: Ask) -> Part {
            Part {
                coinductive: !matches!(goal, Ask::Ordinary(_)),
                evaluated: self.evaluated && !matches!(goal, Ask::Sized(_)),
            }
        }
    }

    fn holds(types: &[&[Field]], evaluated: bool) -> bool {
        let mut source = Program { types, evaluated };
        let mut search = Search {
            source: &mut source,
            goals: Vec::new(),
            of: FxMap::default(),
            edges: Vec::new(),
            leaning: Provisional::default(),
            evaluations: 0,
        };
        let roots = [Ask::Sized(0), Ask::Marker(0)];
        search.fulfills(&roots).expect("no error")
    }

    #[test]
    fn a_marker_cycle_holds() {
        assert!(holds(&[&[L(1)], &[L(0)]], true));
        assert!(holds(&[&[L(1)], &[L(0)]], false));
    }

    #[test]
    fn a_cycle_through_an_ordinary_trait_does_not() {
        assert!(!holds(&[&[C(1)], &[L(0)]], true));
        assert!(!holds(&[&[C(1), L(1)], &[L(0), C(0)]], true));
    }

    #[test]
    fn the_order_decides() {
        assert!(holds(&[&[C(1), L(1)], &[L(0)]], true));
        assert!(holds(&[&[B(1)], &[L(0)]], true));
        assert!(holds(&[&[L(0), B(0)]], true));
        assert!(!holds(&[&[B(0), L(0)]], true));
    }
}
