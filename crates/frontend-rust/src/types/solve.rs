//! Trait obligations (PA19): a body's assumptions and the selection of an
//! assumption or implementation for each goal.
//!
//! A goal is a complete trait application `Self: Trait<args>` over a
//! body's inference types. Selection uses the body's own assumptions
//! first (its predicates, its owner's, a trait member's `Self` predicate,
//! closed under supertraits), otherwise the impls of the trait. Each
//! candidate is tried inside an inference probe ([`super::infer::Infer`])
//! that is rolled back, so a failed candidate publishes nothing; a unique
//! viable candidate is then applied for real and its own conditions
//! become new goals. An unknown `Self` is never guessed: the goal waits
//! until other equations determine it. Goals that stay ambiguous once
//! inference stops are errors.
//!
//! The assumptions are [`super::paramenv`]'s; an auto trait goal that no
//! impl decides is proved structurally by [`super::autoproof`].

use super::TResult;
use super::adt::IMPL_BUILTINS;
use super::body::Body;
use super::infer::{CALLABLE, T, View};
use super::leftover::Partial;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{FxMap, NONE};
use crate::short::Short;
use crate::syntax::NodeId;

/// The trait of a quantified where-clause goal that names no trait (an
/// outlives or built-in bound): the semantic view proves it under its
/// binder (PA21, [`Body::quantified_extra_goal`]).
pub const QUANTIFIED_GOAL: u32 = NONE - 1;

pub const UNPROVED: &str =
    "trait obligation requires an unambiguous matching assumption or implementation";
/// An overloaded index's `Output` over an undecided integer literal.
const OPEN_INPUTS: &str = "projection inputs require completed inference";
/// An impl a written projection settled through whose requirements fail
/// (PA20 `inferred-parents`).
pub const PARENT: &str = "selected projection parent requirements are not satisfied";
/// A failed goal whose inferred argument an assumption gives as a
/// projection the argument does not normalize to.
pub const NEEDS_NORMALIZATION: &str = "associated type projection requires normalization";
/// A trait search past [`DEPTH`] or [`MAX_WORK`].
pub(super) const EXHAUSTED: &str = "trait implementation candidate work budget exhausted";
/// How deep below its goal an impl condition may nest (rustc's default
/// `recursion_limit`): a longer chain proves nothing.
pub(super) const DEPTH: u32 = 127;
/// The most candidate evaluations of one selection query (a depth-0
/// [`Body::select_goal`] with its nested impl conditions).
pub const MAX_WORK: u64 = 1_000_000;

/// A pending trait goal of a body.
#[derive(Clone, Debug)]
pub struct Goal {
    pub def: u32,
    /// `Self` first, then the trait's type and const arguments.
    pub targs: Box<[T]>,
    pub node: NodeId,
    /// The semantic view's lifetime arguments of the trait, as
    /// [`Region::raw`] words, when the use's are known (an early item's).
    pub regions: Option<List>,
    /// The order in which the body pushed the goal ([`Body::push_goal`]):
    /// marks of "the goals added since" survive the compaction of proved
    /// goals ([`Body::goals_since`]).
    pub serial: u32,
    /// 0 for a use's own requirement, else the commit whose impl
    /// condition the goal is (its conditions share it; only a use's own
    /// goals record their implementation, PA19).
    pub group: u32,
    /// The region count of the binder of a quantified predicate's goal
    /// (the semantic view proves it under the binder, PA21), else 0.
    pub binder: u32,
    /// Whether the goal is a quantified supertrait's, elaborated from a
    /// written bound (its instance is listed, [`Body::condition_instance`]).
    pub elaborated: bool,
}

impl Goal {
    /// Whether the goal is a use's own requirement rather than an impl's
    /// condition.
    pub fn top(&self) -> bool {
        self.group == 0
    }
}

/// Where a committed selection publishes its conditions.
#[derive(Clone, Copy, Debug)]
pub struct Commit {
    pub node: NodeId,
    pub top: bool,
    pub regions: Option<List>,
    /// [`Goal::binder`].
    pub binder: u32,
    /// [`Goal::elaborated`].
    pub elaborated: bool,
    /// [`Goal::serial`], for a pending goal.
    pub serial: u32,
}

/// The conditions of one commit that a pass selects in a row: the
/// semantic view records their region equalities and outlives last
/// condition first (`impl-selection-recursive-siblings`), while their
/// regions and types are created in order.
#[derive(Default)]
struct Siblings {
    group: u32,
    /// Where each condition's records begin in [`Body::regions`].
    starts: Vec<usize>,
}

impl Siblings {
    /// Starts the records of a goal of commit `group` (0: a use's own),
    /// reversing the finished run of another commit's conditions.
    fn enter(&mut self, group: u32, regions: &mut Vec<super::RegionRecord>) {
        if group != 0 && group == self.group {
            self.starts.push(regions.len());
            return;
        }
        if self.starts.len() > 1 {
            let tail: Vec<super::RegionRecord> = regions.drain(self.starts[0]..).collect();
            let base = self.starts[0];
            let mut ends: Vec<usize> = self.starts[1..].iter().map(|s| s - base).collect();
            ends.push(tail.len());
            let mut segments: Vec<&[super::RegionRecord]> = Vec::new();
            let mut from = 0;
            for end in ends {
                segments.push(&tail[from..end]);
                from = end;
            }
            // Variables keep their creation order (their group prints first).
            for seg in &segments {
                regions.extend(seg.iter().filter(|r| r.rank() == 0).cloned());
            }
            for seg in segments.iter().rev() {
                regions.extend(seg.iter().filter(|r| r.rank() != 0).cloned());
            }
        }
        self.group = group;
        self.starts.clear();
        if group != 0 {
            self.starts.push(regions.len());
        }
    }
}

/// The result of selecting a goal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Proved,
    Ambiguous,
    Failed,
}

impl Outcome {
    pub(super) fn and(self, other: Outcome) -> Outcome {
        match (self, other) {
            (Outcome::Failed, _) | (_, Outcome::Failed) => Outcome::Failed,
            (Outcome::Ambiguous, _) | (_, Outcome::Ambiguous) => Outcome::Ambiguous,
            _ => Outcome::Proved,
        }
    }
}

impl Body<'_, '_> {
    /// Pushes the goals of the predicates `preds` (templates over an
    /// item's parameters) under the arguments `targs`.
    pub fn push_goals(&mut self, node: NodeId, preds: &[TraitRef], targs: &[T]) {
        self.push_goals_as(node, preds, targs, true, None);
    }

    /// [`Body::push_goals`] of a use whose lifetime arguments are
    /// `regions` (over the item's lifetimes; the semantic view's).
    pub fn push_goals_at(
        &mut self,
        node: NodeId,
        preds: &[TraitRef],
        targs: &[T],
        regions: &[Region],
    ) {
        self.push_goals_as(node, preds, targs, true, Some(regions));
    }

    /// Settles the goal-subject projections held for the goal pass
    /// ([`super::semantic::Pending::held`]) that are arguments of the
    /// goal it reaches (`targs`), in creation order: the reference
    /// normalizes a goal's projections as it selects the goal
    /// (`independent-assumptions/dispatch-run`: `U: B<<T as A>::Out>`'s
    /// impl before `U: B<u8>`'s; `loop103/m3`: after `T: A<'a>`'s).
    fn settle_held(&mut self, targs: &[T], selected: bool) -> TResult<()> {
        let mut due: Vec<u32> = Vec::new();
        let mut pointers: Vec<(T, Vec<u32>)> = Vec::new();
        for t in targs {
            if let Some(ats) = self.sem.held.remove(t) {
                let (under, plain): (Vec<u32>, Vec<u32>) = ats
                    .into_iter()
                    .partition(|at| self.sem.pointer_held.contains_key(at));
                due.extend(plain);
                match (under.is_empty(), selected) {
                    (true, _) => {}
                    (false, true) => pointers.push((*t, under)),
                    (false, false) => {
                        self.sem.held.insert(*t, under);
                    }
                }
            }
        }
        if due.is_empty() && pointers.is_empty() {
            return Ok(());
        }
        due.sort_unstable();
        due.dedup();
        self.sem.goal_pass = true;
        let mut result = Ok(());
        for at in due {
            if let Err(e) = self.settle_projection(at, true) {
                result = Err(e);
                break;
            }
        }
        // Then its arguments' projections under fn pointers, one proof
        // per argument.
        for (t, ats) in pointers {
            if result.is_ok() {
                result = self.pointer_goal_proof(t, ats);
            }
        }
        self.sem.goal_pass = false;
        result
    }

    /// Marks the projections from `first` on, those of the where-clauses
    /// of a use at `node`, for the semantic view's proofs at the use: an
    /// argument of a trait goal from `own` on is a goal subject; another
    /// (an associated equality's, and its inputs' inner ones) is proved
    /// at the node as an annotation site's ([`Projection::equality`];
    /// `canonical-queries/caller-equality`: the equality's inner `<u8 as
    /// A<'1>>::Out`, its own, then the goals' and the subject's).
    pub(super) fn goal_subjects(&mut self, node: NodeId, first: usize, own: usize) {
        if !self.cx.semantics || first == self.inf.projections.len() {
            return;
        }
        let goals = &self.goals[own.min(self.goals.len())..];
        let mut nested: Vec<usize> = Vec::new();
        for (at, p) in self.inf.projections.iter_mut().enumerate().skip(first) {
            p.goal_at = node.index();
            if !goals.iter().any(|g| g.targs.contains(&p.var)) {
                p.equality = true;
                if p.pointers > 0 {
                    nested.push(at);
                }
            }
        }
        // One under a fn pointer of a goal's argument is proved with that
        // goal ([`Body::pointer_goal_proof`]).
        if !nested.is_empty() {
            let targs: Vec<T> = self.goals[own.min(self.goals.len())..]
                .iter()
                .flat_map(|g| g.targs.iter().copied())
                .collect();
            self.hold_pointer_subjects(&nested, &targs);
        }
    }

    /// Pushes the goals of a use at `node` of a member of trait
    /// `trait_def` under the trait's arguments `targs` (`Self` first) and
    /// the semantic view's trait lifetimes `regions`: `Self: Trait`, and
    /// in that view the trait's own predicates around it
    /// ([`Cx::member_trait_preds`]).
    pub fn push_member_goal(
        &mut self,
        node: NodeId,
        trait_def: u32,
        targs: Vec<T>,
        regions: Option<List>,
    ) {
        let preds = match self.cx.semantics {
            true => self.cx.member_trait_preds(trait_def),
            false => None,
        };
        let Some(preds) = preds else {
            self.push_goal(Goal {
                def: trait_def,
                targs: targs.into(),
                node,
                regions,
                serial: 0,
                group: 0,
                binder: 0,
                elaborated: false,
            });
            return;
        };
        let rs: Option<Vec<Region>> = regions.map(|l| {
            self.cx
                .out
                .types
                .list(l)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect()
        });
        // Its where-clauses' projected subjects map their impls'
        // lifetimes to the goal's (`header-projections/captured-result-
        // default`: `<u8 as A<'1>>::Out: Need` relates `'1`, not
        // `'static`, to `impl<'a> Need for &'a u8`).
        let mark = self.inf.projections.len();
        self.push_goals_as(node, &preds, &targs, true, rs.as_deref());
        for p in &mut self.inf.projections[mark..] {
            p.mapped = true;
        }
    }

    /// The semantic view's use predicates among `preds` alpha-equivalent
    /// to an earlier one (`for<'unused, 'a> T: A<'a>` after `for<'a> T:
    /// A<'a>`), which push no goal (rustc's elaboration dedups them by
    /// their anonymized form; PA21 `alternative-unused-slot`); `None`
    /// when no two quantified ones share a trait.
    fn alpha_duplicates(&mut self, preds: &[TraitRef]) -> Option<Vec<bool>> {
        if !self.cx.semantics || preds.len() < 2 {
            return None;
        }
        let mut defs: FxMap<u32, u32> = FxMap::default();
        for p in preds
            .iter()
            .filter(|p| super::quantified::ref_has_local(&self.cx.out.types, p))
        {
            *defs.entry(p.def).or_default() += 1;
        }
        if defs.values().all(|&n| n < 2) {
            return None;
        }
        let mut normals: Vec<TraitRef> = Vec::new();
        let mut out = vec![false; preds.len()];
        for (at, p) in preds.iter().enumerate() {
            if defs.get(&p.def).is_some_and(|&n| n > 1)
                && super::quantified::ref_has_local(&self.cx.out.types, p)
            {
                let normal = self.cx.alpha_normal(*p);
                out[at] = normals.contains(&normal);
                normals.push(normal);
            }
        }
        Some(out)
    }

    pub(super) fn push_goals_as(
        &mut self,
        node: NodeId,
        preds: &[TraitRef],
        targs: &[T],
        top: bool,
        regions: Option<&[Region]>,
    ) {
        let early = regions.is_some();
        let group = if top { 0 } else { self.inf.goal_serial + 1 };
        // An impl's alpha-equivalent conditions are each proved (probe
        // `/tmp/l131/G/p/a14`); a use's own push one goal.
        let mut seen = if top {
            self.alpha_duplicates(preds)
        } else {
            None
        };
        for (at, p) in preds.iter().enumerate() {
            if seen.as_mut().is_some_and(|s| s[at]) {
                continue;
            }
            if self.cx.out.traits.is_equality(p.def)
                && self.defer_quantified_equality(node, p, (targs, regions), top)
            {
                continue;
            }
            let mut items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            // An early item's lifetimes first (the semantic view's).
            if let Some(rs) = regions {
                let s = Subst {
                    regions: Some(rs),
                    types: &[],
                };
                if self.cx.semantics && self.cx.out.traits.is_equality(p.def) {
                    items = self.equality_under(p, items, rs, targs);
                } else {
                    items = items
                        .into_iter()
                        .map(|t| self.cx.out.types.subst(t, s))
                        .collect();
                }
            }
            // A quantified goal's types naming its binder's regions stay
            // local structures: its proof interns them opened
            // ([`Body::opened_goal_types`]).
            let lazy = self.cx.semantics
                && !early
                && self.cx.out.traits.quantified_refs.contains_key(p)
                && items
                    .iter()
                    .any(|&t| super::quantified::has_local(&self.cx.out.types, t));
            let outer = (self.inf.lazy_aggregates, self.inf.lazy_shapes);
            let first = self.inf.projections.len();
            self.inf.lazy_aggregates |= lazy;
            self.inf.lazy_shapes |= lazy;
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.goal_item(p, t, targs, top))
                .collect();
            (self.inf.lazy_aggregates, self.inf.lazy_shapes) = outer;
            for p in &mut self.inf.projections[first..] {
                p.origin = node.index();
                p.condition = !top;
            }
            // An associated equality: its projection normalizes to the
            // value (PA20).
            if self.cx.out.traits.is_equality(p.def) {
                // Over the early item's lifetimes (the semantic view's
                // site proof relates them, `loop103/e1`).
                let args = match regions {
                    Some(rs) if self.cx.semantics && p.args != List::EMPTY => {
                        let raws: Vec<u32> = self
                            .cx
                            .instantiate_regions(p.args, Some(rs))
                            .iter()
                            .map(|r| r.raw())
                            .collect();
                        self.cx.out.types.intern_list(&raws)
                    }
                    _ => p.args,
                };
                let quantified = super::quantified::ref_has_local(&self.cx.out.types, p);
                let value = self
                    .cx
                    .out
                    .types
                    .list(p.targs)
                    .last()
                    .copied()
                    .unwrap_or(NONE);
                if !self.inf.probing()
                    && self.cx.out.types.has_params(value)
                    && let Some(closed) = targs
                        .iter()
                        .map(|t| t.as_canon())
                        .collect::<Option<Vec<TyId>>>()
                {
                    self.inf
                        .equality_args
                        .insert(self.inf.projections.len() as u32, closed);
                }
                let at = self.inf.projections.len();
                self.push_equality(p.def, args, &goal, node, (quantified, value));
                self.inf.projections[at].condition = !top;
                continue;
            }
            let regions = match regions {
                Some(rs) => {
                    let raws: Vec<u32> = self
                        .cx
                        .instantiate_regions(p.args, Some(rs))
                        .iter()
                        .map(|r| r.raw())
                        .collect();
                    Some(self.cx.out.types.intern_list(&raws))
                }
                // Without lifetime arguments a bound's lifetimes are its
                // closed ones (`T: A<'static>`), which the semantic view
                // equates with the proof's (`impl-selection-static-application`).
                // A quantified goal's own regions are its binder's.
                None if self.cx.semantics
                    && p.args != List::EMPTY
                    && self.cx.out.types.list(p.args).iter().all(|&r| {
                        let r = Region::from_raw(r);
                        r.as_bound().is_none() || super::quantified::is_local(r)
                    }) =>
                {
                    Some(p.args)
                }
                None => None,
            };
            // An elaborated quantified supertrait (`trait B: for<'a>
            // A<'a>`) is quantified over its own regions too.
            let (binder, elaborated) = match self.cx.semantics {
                true => match self.cx.out.traits.quantified_refs.get(p) {
                    Some(&n) => (n, false),
                    None if early => (0, false),
                    None => {
                        let n = super::quantified::local_count(&self.cx.out.types, p);
                        (n, n > 0)
                    }
                },
                false => (0, false),
            };
            if binder > 0 {
                self.note_goal_template(node, p, early, targs);
                self.note_quantified_subjects(first, &goal);
            }
            self.push_goal(Goal {
                def: p.def,
                targs: goal.into(),
                node,
                regions,
                serial: 0,
                group,
                binder,
                elaborated,
            });
        }
    }

    /// The semantic view's argument templates of associated equality
    /// `p` of a use over early lifetimes `rs`: its projection is interned
    /// under them (its inputs, then the projection), then its value; with
    /// closed type arguments `targs` its application too, structurally
    /// (`loop103/e4`: `<T as A<'2>>::Out`, `(&'2 u8, &'3 u8)`, then `<&'1
    /// u8 as A<'2>>::Out`; `canonical-queries/caller-equality`: `<<u8 as
    /// A<'1>>::Out as A<'1>>::Out` over the unnormalized inner one).
    fn equality_under(
        &mut self,
        p: &TraitRef,
        items: Vec<TyId>,
        rs: &[Region],
        targs: &[T],
    ) -> Vec<TyId> {
        let projection = self.cx.intern_equality_instance(*p, &[], Some(rs));
        let s = Subst {
            regions: Some(rs),
            types: &[],
        };
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| self.cx.out.types.subst(t, s))
            .collect();
        if let Some(projection) = projection
            && let Some(closed) = targs
                .iter()
                .map(|t| t.as_canon())
                .collect::<Option<Vec<TyId>>>()
        {
            self.cx.out.types.subst(
                projection,
                Subst {
                    regions: None,
                    types: &closed,
                },
            );
        }
        items
    }

    /// Moves the trait goal a member path's resolution pushed at `node`
    /// (in `goals[mark..own]`) after the member's own goals
    /// (`goals[own..]`): the reference proves a trait member's own
    /// predicates before its trait's (`written-self/method-call`).
    /// The moved goals take fresh serials, keeping serials increasing
    /// along the list ([`Body::goals_since`]).
    pub fn member_goal_last(&mut self, node: NodeId, mark: usize, own: usize) {
        let mark = mark.min(own);
        if let Some(first) = (mark..own).find(|&i| self.goals[i].node == node) {
            self.goals[first..].rotate_left(own - first);
            let moved = self.goals.len() - (own - first);
            for goal in &mut self.goals[moved..] {
                goal.serial = self.inf.goal_serial;
                self.inf.goal_serial += 1;
            }
        }
    }

    /// Selects every pending goal that can progress, until none does.
    /// A failed goal is an error; ambiguous ones stay pending.
    pub fn process_goals(&mut self) -> TResult<()> {
        // A where-clause pick fixes its trait's arguments to the
        // assumption's (rustc's `WhereClausePick`), checked here.
        self.sem.pins_settled = 0;
        self.sem.pin_nodes.clear();
        let pinned = std::mem::take(&mut self.pinned);
        self.unify_pins(pinned)?;
        let lazy = std::mem::take(&mut self.sem.lazy_pins);
        self.unify_pins(lazy)?;
        self.progress_goals()
    }

    /// Unifies each where-clause pick's trait arguments with its
    /// assumption's types (a quantified one's own, regions never deciding
    /// unification): a failure is the pick's.
    pub(super) fn unify_pins(&mut self, pins: Vec<(NodeId, Vec<T>, u32)>) -> TResult<()> {
        for (node, targs, assume) in pins {
            let items = self.env()[assume as usize].targs;
            if !self.take_pin(node, &targs, items) {
                return Err(self.error(node, UNPROVED));
            }
        }
        Ok(())
    }

    /// Whether pending trait goals, where-clause picks or projections may
    /// still decide an unknown type.
    pub(super) fn has_pending_work(&self) -> bool {
        !self.goals.is_empty()
            || !self.pinned.is_empty()
            || !self.sem.lazy_pins.is_empty()
            || self.inf.has_projection_work()
    }

    /// Progresses what may decide an unknown structural base (a field,
    /// index or dereference operand): the pending goals, which settle the
    /// projections they decide, or else only the pending projections (a
    /// generic aggregate's projection field `w.v.0`, PA20; the goal pass
    /// was skipped with no goal, leaving "type annotations needed").
    pub(super) fn progress_pending(&mut self) -> TResult<()> {
        if !self.goals.is_empty() || !self.pinned.is_empty() || !self.sem.lazy_pins.is_empty() {
            return self.process_goals();
        }
        self.normalize_projections().map(|_| ())
    }

    /// Requires associated equality `<goal[..n] as Tr>::D == goal[n]` of
    /// declaration `decl`: a projection of the inputs whose variable is
    /// the value, settled as projections are (the value as written,
    /// [`super::infer::Projection::value`]).
    pub fn push_equality(
        &mut self,
        decl: u32,
        args: List,
        goal: &[T],
        node: NodeId,
        (quantified, written): (bool, TyId),
    ) {
        let Some((&value, inputs)) = goal.split_last() else {
            return;
        };
        let owner = self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&decl] as usize].def;
        let var = self.inf.new_var(super::infer::VarKind::General);
        self.inf.push_projection(super::infer::Projection {
            var,
            def: decl,
            owner,
            args,
            targs: inputs.to_vec(),
            done: false,
            depth: 0,
            node: NONE,
            site: NONE,
            // A normal form other than the value fails at the use
            // (`assoc-bounds/eqcall`).
            bound: node.index(),
            use_at: NONE,
            brought: NONE,
            origin: NONE,
            mapped: false,
            goal_at: NONE,
            equality: true,
            condition: false,
            given: false,
            quantified,
            equated: true,
            value: written,
            binder: 0,
            pointers: 0,
            scope: 0,
        });
        let _ = self.inf.unify(var, value, &self.cx.out.types);
    }

    /// Gives the projections of a use's signature (those from `first` on)
    /// that its equalities state their values (`T::Item` is `u16` in `fn
    /// g<T: It<Item = u16>>(t: T) -> T::Item`, whatever `T`'s is).
    pub(super) fn equate_results(&mut self, first: usize) {
        let own = &self.inf.projections[first..];
        if own.len() < 2 || !own.iter().any(|p| p.equality) || self.inf.probing() {
            return;
        }
        let mut stated = crate::names::FxMap::default();
        for equality in [true, false] {
            for at in first..self.inf.projections.len() {
                let p = &self.inf.projections[at];
                if p.equality != equality {
                    continue;
                }
                let (var, def, args, targs) = (p.var, p.def, p.args, p.targs.clone());
                let targs: Vec<T> = targs.into_iter().map(|t| self.inf.shallow(t)).collect();
                let key = (def, args, targs);
                if equality {
                    stated.entry(key).or_insert(var);
                } else if let Some(&value) = stated.get(&key) {
                    self.inf.projections[at].equated = true;
                    let _ = self.inf.unify(var, value, &self.cx.out.types);
                }
            }
        }
    }

    /// Pushes a pending goal, numbering it.
    pub fn push_goal(&mut self, mut goal: Goal) {
        goal.serial = self.inf.goal_serial;
        self.inf.goal_serial += 1;
        self.goals.push(goal);
    }

    /// The index of the first pending goal pushed at or after serial
    /// `mark`: goals are appended and compacted in order, so those form
    /// a suffix, found in time proportional to its length.
    pub fn goals_since(&self, mark: u32) -> usize {
        let mut start = self.goals.len();
        while start > 0 && self.goals[start - 1].serial >= mark {
            start -= 1;
        }
        start
    }

    /// Progresses the pending goals that can decide open type `target`
    /// (rustc's `resolve_vars_with_obligations`, before an argument's
    /// coercion and in `check_expr_tuple` and `check_expr_array`): those
    /// pushed since its earliest open variable was created (or put in an
    /// older variable's value, [`super::infer::Infer::born`]) or since the
    /// innermost call or statement began ([`Body::arg_mark`]), and then
    /// those sharing a variable with an included goal, until no older
    /// goal does. A goal outside names none of those variables, so a body
    /// of unrelated ambiguous goals and generic calls stays linear (a pass
    /// over every pending goal per argument was quadratic).
    pub fn progress_goals_for(&mut self, target: T) -> TResult<()> {
        let mut stack = vec![target];
        let Some(born) = self.open_birth(&mut stack) else {
            return Ok(());
        };
        self.progress_goals_window(born.min(self.arg_mark), stack)
    }

    /// Whether argument target `target` is a reference whose referent is
    /// open with goals pending: they decide it before the coercion (`&&P`
    /// for `N<u8>: C<P>` dereferences; a tuple, array or aggregate target,
    /// or a bare variable, does not). [`Body::referent_error`] says where
    /// a mismatch with it is reported.
    pub(super) fn open_reference_target(&mut self, target: T) -> bool {
        if self.goals.is_empty() {
            return false;
        }
        match self.view(target) {
            View::Reference(_, _, referent) => {
                self.has_vars(referent) && !(self.cx.semantics && self.open_numbers(referent))
            }
            _ => false,
        }
    }

    /// Whether coercing `t`, a reference to a reference, to `target`
    /// meets an open referent variable that would take the extra layer:
    /// the pending goals decide it first (`premise-inputs/method`:
    /// `a.get().e(&o)` for `X::Item: E<Y::Item>` takes `R = Y::Item`).
    pub(super) fn open_referent(&mut self, t: T, target: T) -> bool {
        let (View::Reference(_, _, x), View::Reference(_, _, y)) =
            (self.view(t), self.view(target))
        else {
            return false;
        };
        matches!(self.view(x), View::Reference(..))
            && matches!(self.view(y), View::Var(var) if self.inf.var_kind(var) == super::infer::VarKind::General)
    }

    /// Whether coercion source `from` is an aggregate with an open
    /// argument where known target `to`, of the same definition, has an
    /// unsized one: the pending goals decide it first, so a
    /// `CoerceUnsized` source keeps its own pointee (alloc's
    /// `NonNull::from(&inner)` for `NonNull<ArcInner<[u8]>>` selects
    /// `From<&T>` with `T = ArcInner<[u8; 1]>`, then unsizes; unifying
    /// first would take the slice). Other open sources unify first (PA24
    /// `method-value-wrong-result`: `Option<U>` for `Option<B::Item>`
    /// fails at the call). So is a reference to an open referent coerced
    /// to an object's (std's `builder.field("fd", self.0.as_inner())`:
    /// `Socket`'s one `AsInner<FileDesc>` decides `&?I` before it unsizes
    /// to `&dyn Debug`), or to a slice (`ends(&[a, b].glue())`, whose
    /// implementation gives an array,
    /// `borrowed-pending-projection-elements`).
    pub(super) fn open_unsizing_source(&mut self, from: T, to: T) -> bool {
        if self.has_vars(to) {
            return false;
        }
        if let (View::Reference(_, _, x), View::Reference(_, _, y)) =
            (self.view(from), self.view(to))
        {
            let unsized_ = y.as_canon().is_some_and(|c| {
                matches!(
                    self.cx.out.types.kind(c),
                    super::ty::TyKind::Dynamic { .. } | super::ty::TyKind::Slice(_)
                )
            });
            return unsized_
                && matches!(self.view(x), View::Var(var) if self.inf.var_kind(var) == super::infer::VarKind::General);
        }
        let (View::Adt(a, fa), View::Adt(b, ta)) = (self.view(from), self.view(to)) else {
            return false;
        };
        let types = &self.cx.out.types;
        let n = self.inf.child_count(fa, types);
        if a != b || n != self.inf.child_count(ta, types) {
            return false;
        }
        (0..n).any(|at| {
            let types = &self.cx.out.types;
            let (x, y) = (self.inf.child(fa, types, at), self.inf.child(ta, types, at));
            matches!(self.view(x), View::Var(_)) && self.unsized_tail(y)
        })
    }

    /// [`Body::progress_goals_for`] for a coercion's unknown source
    /// (rustc's coercion resolves its source with obligations), when the
    /// innermost call or statement created it: the goals from its birth
    /// on. An older value's goals were tried as its statement ended;
    /// retrying them at each of its coercions was quadratic (8000 `let
    /// c: _ = v;` beside pending goals took 30 s; rustc retries only the
    /// obligations stalled on a changed variable).
    pub(super) fn progress_source_goals(&mut self, source: T) -> TResult<()> {
        let mut stack = vec![source];
        // A borrowed projection is what its own arguments decide.
        if let View::Reference(_, _, referent) = self.view(source)
            && let Some(at) = self.inf.pending_projection_at(referent)
        {
            stack.extend_from_slice(&self.inf.projections[at].targs);
        }
        match self.open_birth(&mut stack) {
            Some(born) if born >= self.arg_mark => self.progress_goals_window(born, stack),
            _ => Ok(()),
        }
    }

    /// Progresses the goals that can decide `formal`, an open argument of
    /// `method`'s trait, before the argument is checked, unless an
    /// assumption of the trait may decide it: the body assumes the trait,
    /// or picked a member of it through an opaque type's own bound (but
    /// for one a coercion needs, [`Body::coercion_input`]).
    pub(super) fn trait_input(&mut self, method: u32, formal: T) -> TResult<()> {
        let Some(def) = self.cx.out.traits.trait_of_member(method).map(|t| t.def) else {
            return Ok(());
        };
        if !std::mem::replace(&mut self.env_traits, true) {
            let env = self.env();
            (self.bound_traits).extend(env.iter().map(|a| (a.def, ())));
        }
        match self.bound_traits.contains_key(&def) {
            true => Ok(()),
            false => self.progress_goals_for(formal),
        }
    }

    /// Progresses the goals pushed from serial `mark` on and the older
    /// ones sharing a variable with them ([`Body::progress_goals_for`]).
    pub(super) fn progress_goals_window(
        &mut self,
        mut mark: u32,
        mut stack: Vec<T>,
    ) -> TResult<()> {
        let mut start = self.goals.len();
        loop {
            // Goals are appended and compacted in order: those from `mark`
            // on are a suffix, extended here by its newly included part.
            let mut from = start;
            while from > 0 && self.goals[from - 1].serial >= mark {
                from -= 1;
            }
            if from == start {
                break;
            }
            for at in from..start {
                stack.extend_from_slice(&self.goals[at].targs);
            }
            if let Some(b) = self.open_birth(&mut stack) {
                mark = mark.min(b);
            }
            start = from;
        }
        if start < self.goals.len() {
            self.progress_goals_from(start)?;
        }
        Ok(())
    }

    /// The earliest creation serial of the open variables in the types on
    /// `stack` (drained), if any.
    fn open_birth(&mut self, stack: &mut Vec<T>) -> Option<u32> {
        let mut born: Option<u32> = None;
        let mut budget = 100_000u32;
        while let Some(t) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                stack.clear();
                return Some(0);
            }
            let t = self.inf.shallow(t);
            if t.as_canon().is_some() {
                continue;
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Var(var) => {
                    let b = self.inf.born(var);
                    born = Some(born.map_or(b, |x| x.min(b)));
                }
                View::Tuple(c) | View::Adt(_, c) => {
                    for at in 0..self.inf.child_count(c, types) {
                        stack.push(self.inf.child(c, types, at));
                    }
                }
                View::FnItem(_, sig, c) => {
                    stack.push(sig);
                    for at in 0..self.inf.child_count(c, types) {
                        stack.push(self.inf.child(c, types, at));
                    }
                }
                View::Function { params, result, .. } => {
                    stack.push(result);
                    for at in 0..self.inf.child_count(params, types) {
                        stack.push(self.inf.child(params, types, at));
                    }
                }
                View::Array(e, _)
                | View::Slice(e)
                | View::Pointer(_, e)
                | View::Reference(_, _, e)
                | View::Pattern(e, _) => stack.push(e),
                View::ArrayN(e, n) => stack.extend([e, n]),
                View::Rigid => stack.extend(self.inf.rigid_targs(t, types)),
                View::Never | View::Prim | View::Len(_) | View::Closure(_) => {}
            }
        }
        born
    }

    /// A call argument's target with what the pending trait goals
    /// determine (rustc's `resolve_vars_with_obligations` before the
    /// argument's coercion; where-clause picks wait for the call), over
    /// the goals [`Body::progress_goals_for`] visits: a pass over every
    /// pending goal per argument was quadratic in a body of ambiguous
    /// numeric goals (10000 `A::f(7); h(k);` took 30.7 s).
    pub fn argument_target(&mut self, target: T) -> TResult<()> {
        if !self.goals.is_empty() {
            self.progress_goals_for(target)?;
        }
        if self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        Ok(())
    }

    /// Selects the pending goals until none progresses. A pass visits
    /// them in order (goals a selection adds included) and compacts the
    /// pending ones in place: proved goals leave no shifted tail, so a
    /// pass is linear in the goals.
    pub(super) fn progress_goals(&mut self) -> TResult<()> {
        self.progress_goals_from(0)
    }

    /// [`Body::progress_goals`] of the goals from index `start` on (those
    /// a `let` initializer added, [`Body::let_stmt`]): each goal is
    /// visited by one initializer's pass, so a body of such lets stays
    /// linear in its goals.
    pub(super) fn progress_goals_from(&mut self, start: usize) -> TResult<()> {
        loop {
            let mut progress = false;
            // `goals[write..read]` are proved.
            let (mut read, mut write) = (start, start);
            // The goals kept from before the scanned mark stay scanned.
            let scanned = self.sem.unassumed;
            let mut kept = scanned.min(start);
            // The semantic view's record order of sibling conditions.
            let mut run = Siblings::default();
            let semantic = self.cx.semantics;
            while read < self.goals.len() {
                if semantic && let Err(e) = self.enter_conditions(read) {
                    self.end_run(&mut run);
                    self.goals.drain(write..read);
                    self.sem.unassumed = 0;
                    return Err(e);
                }
                // Its held subjects settle as the pass reaches it.
                if semantic
                    && !self.sem.held.is_empty()
                    && !self.inf.probing()
                    && self.goals[read]
                        .targs
                        .iter()
                        .any(|t| self.sem.held.contains_key(t))
                {
                    let targs = self.goals[read].targs.clone();
                    // A goal left pending proves its pointer projections
                    // when it is selected.
                    let pending = self.unknown_self(read);
                    if let Err(e) = self.settle_held(&targs, !pending) {
                        self.end_run(&mut run);
                        self.goals.drain(write..read);
                        self.sem.unassumed = 0;
                        return Err(e);
                    }
                }
                // A goal whose `Self` is still unknown stays pending
                // without being copied or selected (`select_goal`'s first
                // outcome): passes over many such goals allocate nothing.
                let subject = semantic && self.subject_proof_ready(read);
                if !subject && self.unknown_self(read) {
                    self.goals.swap(write, read);
                    read += 1;
                    write += 1;
                    kept += usize::from(read - 1 < scanned);
                    continue;
                }
                let goal = self.goals[read].clone();
                read += 1;
                if self.is_hint(&goal) && !goal.targs.iter().any(|&t| self.has_vars(t)) {
                    continue;
                }
                // Its trait's arguments take their projections' normal
                // forms before it decides any (`method-inputs/
                // wrong-reject`).
                if self.inf.has_projection_work() && self.takes_pending(&goal) {
                    self.normalize_projections()?;
                }
                if semantic {
                    run.enter(goal.group, &mut self.regions);
                }
                let commit = Commit {
                    node: goal.node,
                    top: goal.top(),
                    regions: goal.regions,
                    binder: goal.binder,
                    elaborated: goal.elaborated,
                    serial: goal.serial,
                };
                // A use's quantified equality is proved by its own proof.
                self.sem.proofs.visiting = if semantic { goal.group } else { 0 };
                if !self.cx.leaks.found.is_empty() {
                    self.cx.leaks.found.clear();
                }
                self.autos.group = goal.group;
                self.autos.fresh = !self.autos.fresh_goals.is_empty()
                    && self.autos.fresh_goals.contains_key(&goal.serial);
                // A callable goal binds pending projections at its node
                // (`callable-result-heads/method-value-wrong-result`: the
                // fn item's `<A as Iterator>::Item` as `and_then`'s `U`).
                let outer = match self.cx.k.callable_kind(goal.def) {
                    Some(_) => self.enter_site(goal.node),
                    None => self.inf.site,
                };
                let closure_waits = self.cx.closure_owed.waits;
                let mut outputs = Vec::new();
                // (A use's own callable goal equates its result, but a
                // quantified one's or a function's.)
                if !goal.top()
                    || self.cx.k.callable_kind(goal.def).is_none()
                    || self.inf.binders(goal.targs[1], &self.cx.out.types) > 0
                {
                    self.inf.deciding = goal.node.index() + 1;
                } else if let (
                    View::FnItem(..) | View::Function { .. },
                    View::Function { result, .. },
                ) = (self.view(goal.targs[0]), self.view(goal.targs[1]))
                {
                    self.unbound_vars(result, &mut outputs);
                }
                let selected = match semantic && self.sem.equality_goals.contains_key(&goal.serial)
                {
                    true => self
                        .quantified_equality_proof(&goal)
                        .map(|()| Outcome::Proved),
                    false if subject => {
                        self.open_subject_proof(&goal);
                        let selected = self.select_goal(goal.def, &goal.targs, 0, Some(commit));
                        self.end_subject_proof();
                        selected
                    }
                    false => self.select_goal(goal.def, &goal.targs, 0, Some(commit)),
                };
                self.inf.site = outer;
                self.inf.deciding = 0;
                for var in outputs {
                    self.inf.decide_var(var, goal.node.index() | CALLABLE);
                }
                self.sem.proofs.visiting = 0;
                self.autos.group = 0;
                self.autos.fresh = false;
                if !self.cx.leaks.found.is_empty() {
                    match selected {
                        Ok(Outcome::Proved) => self.defer_leak(&goal),
                        _ => self.cx.leaks.found.clear(),
                    }
                }
                if self.cx.closure_owed.waits != closure_waits
                    && matches!(selected, Ok(Outcome::Proved))
                {
                    self.defer_closure_goal(&goal);
                }
                let selected = match selected {
                    Ok(Outcome::Failed)
                        if self.fails_open_hidden(&goal)
                            || self.refused_open_opaque(&goal)
                            || self.sem.hold_failed && self.hold_failure(&goal) =>
                    {
                        Ok(Outcome::Ambiguous)
                    }
                    selected => selected,
                };
                match selected {
                    Ok(Outcome::Proved) => {
                        progress = true;
                        if semantic && !self.sem.goal_pairs.is_empty() {
                            self.flush_goal_pairs(&goal.targs);
                        }
                    }
                    Ok(Outcome::Ambiguous) => {
                        self.goals.swap(write, read - 1);
                        write += 1;
                        kept += usize::from(read - 1 < scanned);
                    }
                    Ok(Outcome::Failed) if self.defer_callable(&goal) || self.is_hint(&goal) => {}
                    Ok(Outcome::Failed) | Err(_) => {
                        if semantic {
                            self.end_run(&mut run);
                        }
                        self.goals.drain(write..read - 1);
                        self.sem.unassumed = 0;
                        if let Some(error) = self.waiting_failure(write) {
                            return Err(error);
                        }
                        return Err(match selected {
                            Err(e) => e,
                            _ => self.reported_failure(&goal),
                        });
                    }
                }
            }
            if semantic {
                self.end_run(&mut run);
            }
            self.goals.truncate(write);
            self.sem.unassumed = kept;
            // Projections whose `Self` the pass decided (PA20).
            if self.inf.has_projection_work() && self.normalize_projections()? {
                progress = true;
            }
            // And opaque applications whose arguments it decided (PA21).
            if self.inf.has_opaques() && self.settle_opaques()? {
                progress = true;
            }
            // Trait results the pass completed are proved again (PA21).
            self.reprove_results();
            if !progress {
                self.late_keys();
                return Ok(());
            }
        }
    }

    /// The error of a call's own pending projection result the pass
    /// decided and no assumption or impl header meets, which the
    /// reference reports before a failed goal of the same pass
    /// (`projection-casts/unpaid`: `f(Unpaid)` deciding a closure's
    /// `read(n)`, `<?n as Read>::Output`, and `?n: Read`; also a later
    /// statement's call before an earlier call's goal). A function item
    /// value's signature projection waits for its goal (`let r = read;
    /// app(t, r)` reports `T: Read`). `goal` is the failed goal.
    pub(super) fn failed_projection(&mut self, goal: &Goal) -> Option<super::TypeError> {
        if self.inf.probing() {
            return None;
        }
        // And a bound's associated equality (`R: Try<Output = B>` for an
        // `R` without `Try`: `flatten-helper-outputs/unsatisfied-output-bound`).
        let equalities = self.inf.projections.iter().any(|p| p.equality && !p.done);
        if self.result_projections.is_empty() && !equalities {
            return None;
        }
        if let Err(e) = self.normalize_projections() {
            return Some(e);
        }
        let mut results = std::mem::take(&mut self.result_projections);
        if equalities {
            let len = self.inf.projections.len() as u32;
            results.extend((0..len).filter(|&at| self.inf.projections[at as usize].equality));
        }
        results.sort_unstable();
        results.dedup();
        let mut failed = None;
        for &at in &results {
            if let Some(error) = self.sem.refused_projections.get(&at) {
                failed = Some(error.clone());
                break;
            }
            let Some(p) = self.inf.projections.get(at as usize) else {
                continue;
            };
            let sites = [
                p.node,
                p.site,
                p.brought,
                if p.equality { p.bound } else { NONE },
            ];
            let Some(site) = sites.into_iter().find(|&n| n != NONE) else {
                continue;
            };
            // (A quantified equality's bound fails as its trait's, and so
            // does an aggregate's.)
            let (equality, bound) = (p.equality, p.bound);
            if p.done || p.quantified || equality && bound != NONE && self.builds_aggregate(bound) {
                continue;
            }
            let p = &self.inf.projections[at as usize];
            // (Another bound of the use, written before the equality's.)
            if p.equality && goal.top() && p.bound == goal.node.index() && p.owner != goal.def {
                continue;
            }
            let p = p.clone();
            // An equality over another projection waits for its bound's
            // own goal while nothing gave its value
            // (`equality-arguments/other-projection`).
            if p.equality
                && p.targs.iter().any(|&t| self.inf.is_own_projection_var(t))
                && matches!(self.view(p.var), View::Var(_))
            {
                continue;
            }
            if !p.targs.iter().any(|&t| self.has_vars(t))
                && !self.projection_candidate(&p)
                && (p.equality || !self.own_member(&p, NodeId::from_index(site)))
            {
                let message = self.refused(&p);
                failed = Some(self.error(NodeId::from_index(site), message));
                break;
            }
        }
        results.retain(|&at| {
            !self
                .inf
                .projections
                .get(at as usize)
                .is_some_and(|p| p.equality)
        });
        self.result_projections = results;
        failed
    }

    /// The error of failed goal `goal`.
    pub(super) fn failed_goal(&mut self, goal: &Goal) -> super::TypeError {
        if let Some(error) = self.failed_unsizing(goal) {
            return error;
        }
        let mut error = self.goal_failure(goal);
        // A fn item argument's own goal fails at its call
        // ([`Body::site_item_argument`]).
        if !self.goal_sites.is_empty()
            && let Some(&call) = self.goal_sites.get(&goal.node.index())
        {
            error.offset = self.ast.node(call).span.lo;
        }
        if error.message == UNPROVED && self.fails_family(goal.node) {
            error.message = super::declproof::PROJECTION_VALIDATED;
        }
        error
    }

    /// Whether the use at `node`, a goal of which failed, brings an
    /// application of a family whose parent no longer holds: its
    /// signature is not well formed (PA21 `borrowed-results/missing-bound`:
    /// `fn get(&self) -> Self::Item<'_>` of `impl<H: Header> Lookup for
    /// Directory<'_, H>`).
    fn fails_family(&mut self, node: NodeId) -> bool {
        if self.inf.probing() {
            return false;
        }
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let counts = self.cx.out.types.family_counts(p.def);
            if p.brought != node.index() || counts == (0, 0) {
                continue;
            }
            let own = counts.1;
            let (owner, parent) = (p.owner, p.targs[..p.targs.len() - own].to_vec());
            self.inf.probe();
            let outcome = self.select_goal(owner, &parent, 0, None);
            self.inf.rollback();
            if matches!(outcome, Ok(Outcome::Failed)) {
                return true;
            }
        }
        false
    }

    /// Whether an argument of `goal`'s trait is a projection to normalize,
    /// or an input (or its referent) of a callable goal's signature is.
    fn takes_pending(&mut self, goal: &Goal) -> bool {
        let Some((_, args)) = goal.targs.split_first() else {
            return false;
        };
        let callable = self.cx.k.callable_kind(goal.def).is_some()
            || (self.cx.out.traits.lang_of(goal.def))
                .is_some_and(|lang| lang.callable_kind().is_some());
        // (A source callable trait's argument is the inputs' tuple.)
        let inputs = args.first().map(|&t| self.view(t));
        let (true, Some(View::Function { params, .. } | View::Tuple(params))) = (callable, inputs)
        else {
            return (args.iter()).any(|&t| self.inf.pending_projection_at(t).is_some());
        };
        (0..self.inf.child_count(params, &self.cx.out.types)).any(|at| {
            let mut input = self.inf.child(params, &self.cx.out.types, at);
            while let View::Reference(_, _, inner) = self.view(input) {
                input = inner;
            }
            self.inf.pending_projection_at(input).is_some()
        })
    }

    pub(super) fn goal_failure(&mut self, goal: &Goal) -> super::TypeError {
        match () {
            _ if self.opaque_nodes.contains_key(&goal.node.index()) => {
                self.error(goal.node, self.opaque_bound_message(goal.node, goal.def))
            }
            _ if self.parent_nodes.contains_key(&goal.node.index())
                || self.equality_parent(goal) =>
            {
                self.error(goal.node, PARENT)
            }
            _ if self.open_index(goal.node, &goal.targs) => self.error(goal.node, OPEN_INPUTS),
            _ if goal.top() && self.owes_output(goal.node, goal.def) => {
                self.error(goal.node, super::declproof::PROJECTION_VALIDATED)
            }
            _ if self.projected_assumption(goal) => self.error(goal.node, NEEDS_NORMALIZATION),
            _ if let Some(message) = self.callable_failure(goal.def, &goal.targs) => {
                let node = match message == super::INCOMPATIBLE
                    && self.is_returned_call(goal.node.index())
                {
                    true => self.root,
                    false => goal.node,
                };
                self.error(node, message)
            }
            _ if let Some(message) = self.negative_goal_message(goal) => {
                self.error(goal.node, message)
            }
            _ if let Some(error) = self.unproved_local() => error,
            _ => match self.written_message(goal) {
                Some(message) => self.error(goal.node, message),
                None => match self.argument_failure(goal.node, goal.def, &goal.targs) {
                    Some(error) => error,
                    None => self.unproved(goal.node, goal.def, &goal.targs),
                },
            },
        }
    }

    /// Whether failed goal `goal` is a use's own requirement whose
    /// associated equality settled through an impl at the use (`S:
    /// Source` of `S: Source<Item = T>` for `FilterMap<Counter, C>`): the
    /// impl's header met it, so its where-clauses failed, which the
    /// reference reports as the selected projection's parent
    /// requirements at the use (`premise-results/output-not-option`).
    fn equality_parent(&mut self, goal: &Goal) -> bool {
        if self.equality_parents.is_empty() {
            return false;
        }
        // A condition fails as its use's own goal (`F: FnMut(u8) ->
        // Option<B>` of `S: Source` for `|a| a`).
        let root = match goal.top() {
            true => goal.targs.first().map(|&t| (goal.def, t)),
            false => self.condition_roots.get(&goal.group).copied(),
        };
        let Some((def, subject)) = root else {
            return false;
        };
        // (A trait with arguments fails as itself, or as its equality:
        // [`Body::unvalidated_use`].)
        if goal.targs.len() > 1 && goal.top() {
            return false;
        }
        let node = goal.node.index();
        let subject = self.resolve(subject);
        let found = (self.equality_parents.iter())
            .filter(|settled| settled.1)
            .map(|&(at, _)| &self.inf.projections[at as usize])
            .filter(|p| p.bound == node && p.owner == def)
            .map(|p| p.targs[0])
            .collect::<Vec<T>>();
        found
            .into_iter()
            .any(|t| subject.is_some() && self.resolve(t) == subject)
    }

    /// Records the use's own goal under which a committed selection of
    /// `trait_def` for `targs` pushes its conditions (the next group):
    /// its own for a use's goal (`top`), else its goal's root. Only once
    /// an equality settled through an impl: a body without one records
    /// nothing.
    fn note_condition_root(&mut self, top: bool, trait_def: u32, targs: &[T], none: bool) {
        let root = match top {
            _ if none || self.equality_parents.is_empty() => None,
            true => targs.first().map(|&t| (trait_def, t)),
            false => self.condition_roots.get(&self.autos.group).copied(),
        };
        if let Some(root) = root {
            self.condition_roots.insert(self.inf.goal_serial + 1, root);
        }
    }

    /// Records proved goal `goal`, whose structural proof met the
    /// unsettled opaque applications of [`Leaks::found`], to be proved
    /// again once their defining bodies are ([`Cx::check_leaking`]),
    /// failing with the error it would fail with here.
    ///
    /// [`Leaks::found`]: super::autotraits::Leaks
    fn defer_leak(&mut self, goal: &Goal) {
        let owners = std::mem::take(&mut self.cx.leaks.found);
        let Some(targs) = goal
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let key = (self.def, goal.def, targs.clone().into_boxed_slice());
        if self.cx.leaks.keys.insert(key, ()).is_some() {
            return;
        }
        let error = self.failed_goal(goal);
        let (body, def, file, node) = (self.def, goal.def, self.file, goal.node);
        self.cx.leaks.records.push(super::autotraits::Leak {
            body,
            owners,
            def,
            targs,
            file,
            node,
            error,
        });
    }

    /// Records proved goal `goal`, whose structural proof met a closure
    /// whose environment capture analysis has not stated yet, to be
    /// proved again once it has ([`super::capture::Owed`]), failing with
    /// the error it would fail with here.
    fn defer_closure_goal(&mut self, goal: &Goal) {
        let Some(targs) = goal
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let error = self.failed_goal(goal);
        self.cx
            .closure_owed
            .defer_goal(self.def, goal.def, targs, self.file, goal.node, error);
    }

    /// Ends a pass's run of sibling conditions and their shared proof.
    fn end_run(&mut self, run: &mut Siblings) {
        run.enter(0, &mut self.regions);
        self.flush_shared_proof();
        self.sem.proofs.entered = 0;
    }

    /// Whether failed goal `goal` settled an inference argument where an
    /// assumption of its trait for the same `Self` has a projection
    /// (`U: B<<T as A>::Out> + B<u8>` and `U::m()` returning `u16`): the
    /// reference reports the projection that candidate would have to
    /// normalize, not the obligation (`independent-caller`); a goal
    /// written with the concrete argument stays unproved
    /// (`different-scope-missing`), as one written with a projection does
    /// (`equality-arguments/other-projection`).
    fn projected_assumption(&mut self, goal: &Goal) -> bool {
        if !goal.targs.iter().skip(1).any(|&t| self.inf.is_var(t)) {
            return false;
        }
        let env = self.env();
        env.iter().any(|a| {
            if a.def != goal.def {
                return false;
            }
            let items = self.cx.out.types.list(a.targs).to_vec();
            if items.len() != goal.targs.len() {
                return false;
            }
            let projected = items.iter().zip(&goal.targs).skip(1).any(|(&ty, &t)| {
                self.inf.is_var(t)
                    && !self.inf.is_own_projection_var(t)
                    && matches!(self.cx.out.types.kind(ty), TyKind::Projection { .. })
            });
            if !projected {
                return false;
            }
            self.inf.probe();
            let subject = self
                .inf
                .unify(T::canon(items[0]), goal.targs[0], &self.cx.out.types)
                .is_ok();
            self.inf.rollback();
            subject
        })
    }

    /// Whether pending goal `at` has a general inference variable as its
    /// `Self`, which [`Body::select_goal`] leaves ambiguous at once (after
    /// creating the aliased assumptions, as it does first).
    fn unknown_self(&mut self, at: usize) -> bool {
        let self_ty = self.goals[at].targs[0];
        let unknown = matches!(self.view(self_ty), View::Var(var)
            if self.inf.var_kind(var) == super::infer::VarKind::General
                || self.inf.is_guessed(var) && self.is_hint(&self.goals[at]));
        if unknown && !self.aliases.is_empty() && self.aliased_env.is_none() {
            self.aliased_env();
        }
        // A `let`'s pre-generalization progress leaves a use's goal on a
        // known `Self` (`mk::<u8>(4, &x)`, `<u8 as A>::f(..)`) or on one a
        // bare variable formal took (`mk(4u8, &x)` for `t: T`) to the
        // body's end, as the reference does (`loop116/p*`, `r2`, `s9`; an
        // open `Self` that `t: &T` or `t: (T,)` decides commits before,
        // `r1`, `r5`, `s5`).
        let hold = self.sem.hold_bare && self.goals[at].top();
        // So is one whose `Self` is known but for projections under its
        // fn pointers (`callable-executed-identity`).
        let pointer = |this: &Self| {
            this.sem
                .held
                .get(&self_ty)
                .is_some_and(|ats| ats.iter().any(|at| this.sem.pointer_held.contains_key(at)))
        };
        unknown
            || hold
                && (self_ty.as_canon().is_some()
                    || pointer(self)
                    || self.inf.reaches_var(self_ty, &self.sem.bare_vars))
    }

    /// Reports the first goal still pending once inference stops.
    /// A goal committed to an impl that left its arguments incomplete
    /// (`impl<T> A<T> for u8` for `u8: A<_>`) is reported once inference
    /// stops too, before an unresolved type.
    pub fn finish_goals(&mut self) -> TResult<()> {
        self.process_goals()?;
        // A quantified extra goal whose subject stayed open proves nothing.
        let mut goals = std::mem::take(&mut self.goals);
        goals.retain(|g| g.def != QUANTIFIED_GOAL && !self.is_hint(g));
        self.goals = goals;
        self.sem.proofs.subjects.clear();
        if let Some(refusal) = self.refusal {
            return Err(self.refused_open(refusal));
        }
        if (!self.goals.is_empty() || !self.open_opaque_picks.is_empty())
            && let Some((node, left)) = self.first_unresolved()
        {
            return Err(match self.open_unsizing() {
                true => self.error(self.root, super::ANNOTATIONS_NEEDED),
                false => self.unresolved(node, left),
            });
        }
        if !self.goals.is_empty() {
            return Err(self.error(self.root, super::ANNOTATIONS_NEEDED));
        }
        if !self.inf.projections.is_empty() {
            self.finish_projections()?;
        }
        // The built-in bounds of the impls written projections selected
        // (`impl<T: Copy> Q<u16> for W<T>` with `T = &mut u8`).
        for (node, t, traits) in std::mem::take(&mut self.member_needs) {
            if let Some(ty) = self.complete(t)
                && !self.cx.out.records.implements_aliased(
                    &self.cx.out.types,
                    ty,
                    traits,
                    &self.aliases,
                )
            {
                // A comparison trait's failure is the trait obligation
                // (`W::<f32>::K` of `impl<T: Ord> W<T>`, the reference's).
                let copy = traits & (super::adt::COPY | super::adt::CLONE);
                let message = match traits & super::adt::COPY {
                    _ if copy == 0
                        || self.cx.out.records.implements_aliased(
                            &self.cx.out.types,
                            ty,
                            copy,
                            &self.aliases,
                        ) =>
                    {
                        UNPROVED
                    }
                    0 => super::assume::ARGUMENT_CLONE,
                    _ => super::assume::ARGUMENT_COPY,
                };
                return Err(self.error(node, message));
            }
        }
        for (node, imp, vars) in std::mem::take(&mut self.parent_picks) {
            let self_def = self.cx.out.traits.impls[imp as usize].self_def;
            if self.builtin_conditions(self_def, &vars) == Outcome::Failed {
                return Err(self.error(node, PARENT));
            }
        }
        for (node, self_def, vars) in std::mem::take(&mut self.open_picks) {
            if self.builtin_conditions(self_def, &vars) == Outcome::Failed {
                let traits = &self.cx.out.traits;
                let owner = traits.impls[traits.impl_of[&self_def] as usize].tref.def;
                let message = self.open_pick_message(node, owner);
                return Err(self.error(node, message));
            }
        }
        for Partial { node, own, targs } in std::mem::take(&mut self.partial) {
            // (A hidden type still open is the body's.)
            if self.opaque_nodes.contains_key(&node.index()) && self.has_vars(targs[0]) {
                continue;
            }
            if targs.into_iter().any(|t| self.has_vars(t)) {
                return Err(match self.open_unsizing() {
                    true => self.error(self.root, super::ANNOTATIONS_NEEDED),
                    false => {
                        let message = own.map(|own| self.open_pick_message(node, own.1));
                        self.error(node, message.unwrap_or(UNPROVED))
                    }
                });
            }
        }
        Ok(())
    }

    /// The body's assumptions, computed once.
    pub fn env(&mut self) -> std::rc::Rc<Vec<TraitRef>> {
        if let Some(env) = &self.env {
            return env.clone();
        }
        let direct = self.cx.direct_assumptions(self.def);
        self.cx.env_direct.insert(self.def, direct.len());
        let env = std::rc::Rc::new(self.cx.close_results(direct));
        self.env = Some(env.clone());
        env
    }

    /// The entries of the body's environment `env` a goal of `trait_def`
    /// over `targs` unifies with. rustc's where-clauses (the leading
    /// written assumptions and their supertraits) win over an alias's
    /// item bounds: core's `try_collect` infers `try_process`'s `U` from
    /// its `Self::Item: Try<Residual: Residual<B>>`, not `Try`'s `type
    /// Residual: Residual<Self::Output>` (`loop177/whereclause/`).
    pub(super) fn env_matches(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        targs: &[T],
    ) -> Vec<usize> {
        let mut matched: Vec<usize> = Vec::new();
        for (i, a) in env.iter().enumerate() {
            if a.def != trait_def {
                continue;
            }
            self.inf.probe();
            let ok = self.unify_list(a.targs, targs) && self.list_binders(a.targs, targs);
            self.inf.rollback();
            if ok {
                matched.push(i);
            }
        }
        let direct = self
            .cx
            .env_direct
            .get(&self.def)
            .copied()
            .unwrap_or(env.len());
        if matched.first().is_some_and(|&i| i < direct) {
            matched.retain(|&i| i < direct);
        }
        matched
    }

    /// The impls of `trait_def` a goal of `Self` `s` may select, in
    /// definition order: those of its head (and its first argument's)
    /// once known, a local structure's too (`W(S1).h()` among 2000
    /// impls `H for W<Si>`), else all.
    pub(super) fn goal_candidates(
        &mut self,
        trait_def: u32,
        s: Option<T>,
    ) -> crate::short::Short<u32, 8> {
        let mut impls = self.head_candidates(trait_def, s);
        self.visible_impls(&mut impls);
        impls
    }

    /// [`Body::goal_candidates`] before [`Body::visible_impls`].
    fn head_candidates(&mut self, trait_def: u32, s: Option<T>) -> crate::short::Short<u32, 8> {
        if let Some(s) = s {
            let s = self.inf.shallow(s);
            if let Some(c) = s.as_canon() {
                return self
                    .cx
                    .out
                    .traits
                    .candidates(&self.cx.out.types, trait_def, c);
            }
            if let Some(key) = self.view_head(s) {
                let sub = self.view_first_child(s).and_then(|c| self.view_head(c));
                return self.cx.out.traits.candidates_by(trait_def, key, sub);
            }
        }
        crate::short::Short::of(
            self.cx
                .out
                .traits
                .by_trait
                .get(&trait_def)
                .map_or(&[][..], Vec::as_slice),
            0,
        )
    }

    /// Keeps the impls a body of its whole-graph crate sees: its own
    /// crate's and the earlier crates', its `--extern` dependencies.
    /// rustc checks each crate against its dependencies alone (PA35:
    /// serde_json's `impl PartialEq<Value> for u32` must not make core's
    /// `v == (ErrorKind::X as _)` ambiguous). The last crate sees all.
    fn visible_impls(&mut self, impls: &mut crate::short::Short<u32, 8>) {
        let k = self.cx.k;
        if k.guests.is_empty() {
            return;
        }
        let krate = k.crate_of_file(self.file);
        if krate as usize == k.guests.len() {
            return;
        }
        impls.retain(|&imp| self.cx.impl_crate(imp) <= krate);
    }

    /// [`super::traits::head_key`] of an inference type; `None` while
    /// unknown.
    pub(super) fn view_head(&mut self, t: T) -> Option<u64> {
        let t = self.inf.shallow(t);
        if let Some(c) = t.as_canon() {
            return super::traits::head_key(&self.cx.out.types, c);
        }
        let view = self.view(t);
        let types = &self.cx.out.types;
        Some(match view {
            View::Never => 1,
            View::Tuple(items) => 3 | (self.inf.child_count(items, types) as u64) << 8,
            View::Array(..) | View::ArrayN(..) => 4,
            View::Slice(_) => 5,
            View::Pointer(mutable, _) => 6 | u64::from(mutable) << 8,
            View::Reference(mutable, ..) => 7 | u64::from(mutable) << 8,
            View::Function { params, .. } => 8 | (self.inf.child_count(params, types) as u64) << 8,
            View::FnItem(def, ..) => 9 | u64::from(def) << 8,
            View::Adt(def, _) => 10 | u64::from(def) << 8,
            View::Len(_) => 11,
            View::Closure(id) => 12 | u64::from(id) << 8,
            View::Pattern(_, pat) => 14 | u64::from(pat) << 8,
            View::Var(_) | View::Rigid | View::Prim => return None,
        })
    }

    /// [`super::traits::first_child`] of a local structure.
    fn view_first_child(&mut self, t: T) -> Option<T> {
        let view = self.view(t);
        let types = &self.cx.out.types;
        match view {
            View::Adt(_, items) | View::Tuple(items) => {
                (self.inf.child_count(items, types) > 0).then(|| self.inf.child(items, types, 0))
            }
            View::Reference(_, _, inner)
            | View::Pointer(_, inner)
            | View::Slice(inner)
            | View::Array(inner, _)
            | View::ArrayN(inner, _)
            | View::Pattern(inner, _) => Some(inner),
            _ => None,
        }
    }

    /// Whether opaque application `opaque` publishes a bound of
    /// `trait_def` that goal arguments `targs` meet, which binds them;
    /// ambiguous (`Some(None)`) when they do not tell two apart.
    fn opaque_bound(
        &mut self,
        trait_def: u32,
        opaque: TyId,
        targs: &[T],
    ) -> Option<Option<TraitRef>> {
        let mut refs = self.cx.out.opaque_refs_for(opaque, Some(trait_def));
        // A bound's supertraits are published too (`impl All` with
        // `trait All: for<'a> Read<'a>` proves `Read<'x>`), closed only
        // when no bound names the trait itself.
        if !refs.iter().any(|r| r.def == trait_def) {
            refs = self.cx.close_supers(refs);
        }
        let mut met: Option<(List, TraitRef)> = None;
        for r in refs.into_iter().filter(|r| r.def == trait_def) {
            let own = self.normal_arguments(r.targs);
            self.inf.probe();
            let ok = self.unify_list(own, targs);
            self.inf.rollback();
            match met {
                _ if !ok => {}
                None => met = Some((own, r)),
                Some((first, _)) => {
                    let types = &self.cx.out.types;
                    let mut pairs = types.list(first).iter().zip(types.list(own));
                    if !pairs.all(|(&x, &y)| super::assoc::same_erased(types, x, y)) {
                        return Some(None);
                    }
                }
            }
        }
        let (own, bound) = met?;
        self.unify_list(own, targs);
        Some(Some(bound))
    }

    /// The type the one bound of `trait_def` that an opaque `subject`
    /// publishes gives the trait's argument `at`, if a value may coerce
    /// to it (`words().read(&[1u8])` for `impl Read<&'static [u8]>`).
    pub(super) fn coercion_input(&mut self, trait_def: u32, subject: T, at: usize) -> Option<TyId> {
        let opaque = self.interned_opaque(subject).as_canon()?;
        if !matches!(self.cx.out.types.kind(opaque), TyKind::Opaque { .. }) {
            return None;
        }
        let refs = self.cx.out.opaque_refs_for(opaque, Some(trait_def));
        let mut inputs = (refs.iter().filter(|r| r.def == trait_def))
            .map(|r| self.cx.out.types.list(r.targs)[at]);
        let first = inputs.next()?;
        let sole = inputs.all(|t| t == first);
        let coerces = matches!(
            self.cx.out.types.kind(first),
            TyKind::Reference { .. }
                | TyKind::Pointer { .. }
                | TyKind::Function { .. }
                | TyKind::Adt { .. }
        );
        (sole && coerces).then_some(first)
    }

    /// A bound's type arguments `targs` with the projections an opaque
    /// type's own arguments made of them normalized, their lifetimes kept
    /// (PA21 `projected-inputs/explicit`: `impl Parser<I, I::Slice, E>` for
    /// `I = &u8`): an inferred argument they give reaches PA15.
    fn normal_arguments(&mut self, targs: List) -> List {
        let types = &self.cx.out.types;
        if !types.list(targs).iter().any(|&t| types.has_projections(t)) {
            return targs;
        }
        let env = self.env();
        let mut items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        for t in &mut items {
            *t = self.cx.normalize_keeping(*t, &env);
        }
        self.cx.out.types.intern_list(&items)
    }

    /// A `no_core` crate's builtin language traits: `sized` holds for the
    /// sized types (PA25), `meta_sized`, `pointee_sized`, `destruct` and
    /// `pointee_trait` and `discriminant_kind` for any, `tuple_trait` for
    /// the tuples and `fn_ptr_trait` for the function pointers (PA32).
    fn lang_outcome(&mut self, trait_def: u32, self_ty: T) -> Option<Outcome> {
        use super::traits::Lang;
        Some(match self.cx.out.traits.lang_of(trait_def)? {
            Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind => {
                Outcome::Proved
            }
            Lang::Sized => match self_ty.as_canon() {
                Some(c) if self.cx.out.types.is_sized(c) => Outcome::Proved,
                Some(_) => Outcome::Failed,
                None if matches!(self.view(self_ty), View::Var(_)) => Outcome::Ambiguous,
                None => Outcome::Proved,
            },
            Lang::Tuple => match self.view(self_ty) {
                View::Tuple(_) => Outcome::Proved,
                View::Var(_) => Outcome::Ambiguous,
                _ => Outcome::Failed,
            },
            Lang::FnPtr => match self.view(self_ty) {
                View::Function { .. } => Outcome::Proved,
                View::Var(_) => Outcome::Ambiguous,
                _ => Outcome::Failed,
            },
            _ => return None,
        })
    }

    /// A source core's `Copy` and `Clone` of the types rustc implements
    /// them for itself (`copy_clone_conditions`): a tuple or pattern type
    /// when its elements or base do, a function item or pointer always
    /// (PA32 core: `unsafe impl<A: CloneFromCell> CloneFromCell for
    /// (A,)` owes `(A,): Clone`), a closure when its environment's fields
    /// do (its client's `F: Clone` bounds). Other types are their impls'.
    fn builtin_copy_clone(
        &mut self,
        trait_def: u32,
        self_ty: T,
        depth: u32,
    ) -> TResult<Option<Outcome>> {
        use super::traits::Lang;
        if !matches!(
            self.cx.out.traits.lang_of(trait_def),
            Some(Lang::Copy | Lang::Clone | Lang::TrivialClone)
        ) {
            return Ok(None);
        }
        let parts: Vec<T> = match self.view(self_ty) {
            View::Tuple(items) => {
                let types = &self.cx.out.types;
                (0..self.inf.child_count(items, types))
                    .map(|at| self.inf.child(items, types, at))
                    .collect()
            }
            View::Pattern(base, _) => vec![base],
            View::Function { .. } | View::FnItem(..) => Vec::new(),
            // A closure's environment fields, once capture analysis
            // states them; until then it holds for now (a wait,
            // [`super::capture::Owed`]).
            View::Closure(id) => {
                let types = &self.cx.out.types;
                if !types.closures[id as usize].copy_fields {
                    self.cx.closure_owed.waits += 1;
                    return Ok(Some(Outcome::Proved));
                }
                let Some(TyKind::Closure { id, targs, .. }) =
                    self.complete(self_ty).map(|c| self.cx.out.types.kind(c))
                else {
                    return Ok(Some(Outcome::Ambiguous));
                };
                let fields = self.cx.out.types.closure_fields(id, targs);
                self.cx
                    .out
                    .types
                    .list(fields)
                    .iter()
                    .map(|&f| T::canon(f))
                    .collect()
            }
            _ => return Ok(None),
        };
        let mut outcome = Outcome::Proved;
        for t in parts {
            match self.select_goal(trait_def, &[t], depth + 1, None)? {
                Outcome::Proved => {}
                Outcome::Failed => return Ok(Some(Outcome::Failed)),
                other => outcome = other,
            }
        }
        Ok(Some(outcome))
    }

    /// What selection makes of trait `trait_def` over `targs`, asked for
    /// the use at `node`, where an exhausted search is reported.
    pub fn query_goal(&mut self, node: NodeId, trait_def: u32, targs: &[T]) -> TResult<Outcome> {
        let selected = self.select_goal(trait_def, targs, 0, None);
        selected.map_err(|e| match e.message == EXHAUSTED {
            true => self.error(node, EXHAUSTED),
            false => e,
        })
    }

    pub fn select_goal(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
        commit: Option<Commit>,
    ) -> TResult<Outcome> {
        if trait_def == QUANTIFIED_GOAL {
            return Ok(self.quantified_extra_goal(targs[0], commit));
        }
        if let Some(kind) = self.cx.k.callable_kind(trait_def) {
            let outcome = self.select_callable_at(kind, targs[0], targs[1], commit.map(|c| c.node));
            if let (Some(c), Outcome::Proved) = (commit, outcome) {
                self.callable_commit_proofs(c.node.index());
            }
            return Ok(outcome);
        }
        let head = targs
            .first()
            .and_then(|t| t.as_canon())
            .and_then(|t| super::traits::head_key(&self.cx.out.types, t));
        let mark = self.cx.ready.declared_log.len();
        self.cx.ready_trait_for(trait_def, head)?;
        if !self.aliases.is_empty() && self.aliased_env.is_none() {
            self.aliased_env();
        }
        // Each query has its own budget: a body's goals and method probes
        // grow with the body, not with one selection's search.
        if depth == 0 {
            self.trait_work = 0;
            self.search_site = commit.map_or(self.root, |c| c.node);
        }
        self.trait_work += 1;
        if self.trait_work > MAX_WORK || depth > DEPTH {
            // A chain of auto trait goals that differ in their regions is
            // its commits' to judge ([`Body::committed_auto_cycle`]).
            if depth > DEPTH && self.cx.out.traits.is_auto(trait_def) {
                return Ok(Outcome::Ambiguous);
            }
            return Err(self.error(self.search_site, EXHAUSTED));
        }
        if self.equality_overflow {
            let node = commit.map_or(self.root, |c| c.node);
            return Err(self.error(node, super::assoc::OVERFLOW));
        }
        let self_ty = targs[0];
        // A numeric variable selects among the impls it can be (rustc
        // infers it from a single one); any other is ambiguous.
        if let View::Var(var) = self.view(self_ty)
            && self.inf.var_kind(var) == super::infer::VarKind::General
        {
            return Ok(Outcome::Ambiguous);
        }
        // An opaque `Self` meets its published bounds first (PA21); a
        // generalized one interns here.
        if let Some(c) = self.interned_opaque(self_ty).as_canon()
            && matches!(self.cx.out.types.kind(c), TyKind::Opaque { .. })
        {
            // The semantic view interns the goal's `Self` with its
            // regions erased first (reference probes: `f(&x).v()` for
            // `fn f(x: &u8) -> impl V` interns `opaque<'static>`).
            if self.cx.semantics {
                self.cx.out.types.erase_regions(c);
            }
            if let Some(met) = self.opaque_bound(trait_def, c, targs) {
                let Some(r) = met else {
                    return Ok(Outcome::Ambiguous);
                };
                if let Some(commit) = commit
                    && self.cx.semantics
                {
                    self.opaque_assumption_regions(commit, (c, targs), r);
                }
                if self.refusal.is_some() {
                    self.note_opaque_pick(commit, targs[0]);
                }
                return Ok(Outcome::Proved);
            }
        } else if self.open_opaque_bound(trait_def, targs) {
            self.note_opaque_pick(commit, targs[0]);
            return Ok(Outcome::Proved);
        }
        if let Some(outcome) = self.assumption_candidate(trait_def, targs, commit) {
            return Ok(outcome);
        }
        // The library's operator and comparison implementations (PA26).
        if let Some(outcome) = self.library_outcome(trait_def, targs, depth)? {
            return Ok(outcome);
        }
        if let Some(outcome) = self
            .generated_outcome(trait_def, targs)
            .or_else(|| self.lang_outcome(trait_def, self_ty))
            .or_else(|| self.unsize_outcome(trait_def, targs))
        {
            return Ok(outcome);
        }
        // A source core's function items, pointers and closures (PA32).
        if let Some(outcome) =
            self.source_callable_outcome(trait_def, targs, commit.map(|c| c.node))
        {
            return Ok(outcome);
        }
        let at = (commit.map(|c| c.node), depth);
        if let Some(outcome) = self.async_callable_outcome(trait_def, targs, at)? {
            return Ok(outcome);
        }
        if let Some(outcome) = self.builtin_copy_clone(trait_def, self_ty, depth)? {
            return Ok(outcome);
        }
        // An object meets its own traits (PA23).
        if let Some(outcome) = self.object_candidate(trait_def, targs, commit) {
            return Ok(outcome);
        }
        // An alias holds by its bounds (nothing implements it).
        if self.cx.is_trait_alias(trait_def) {
            return self.select_alias(trait_def, targs, depth, commit);
        }
        // A known `Self` meets only the impls of its head and the blanket
        // ones (in definition order, as the full list would visit them).
        let impls = self.goal_candidates(trait_def, targs.first().copied());
        if self.open_between(&impls, targs) {
            return Ok(Outcome::Ambiguous);
        }
        // An auto trait's type without an implementation of its own meets
        // it through its components (PA20 `custom-auto-source`); a numeric
        // variable is a primitive's.
        if self.cx.out.traits.is_auto(trait_def)
            && (matches!(self.view(self_ty), View::Var(_))
                || !self.relevant_impl(trait_def, self_ty)?)
        {
            return self.auto_components(trait_def, self_ty, depth);
        }
        // A complete goal that recurs while its candidates are evaluated
        // (`impl<T: A> A for T` for `u8: A`) is an inductive cycle: no
        // proof (`impl-selection-cyclic-goal-is-not-proof`).
        // Its key is the fully resolved goal: an impl condition
        // instantiated as a local shape over bound variables (`Flat<?v>`
        // with `?v = u8`) is the same goal (seventh audit
        // `review104/eqcycle_body_mutual`: mutual impls through
        // equalities recursed to the depth limit at every level).
        // (A quantified goal's local types are interned opened by its
        // proof, not here: [`Body::opened_goal_types`].)
        let opened = commit.is_some_and(|c| c.binder > 0)
            && self.cx.semantics
            && targs.iter().any(|t| t.as_canon().is_none());
        let key: Option<Vec<TyId>> = match opened {
            true => None,
            false => targs.iter().map(|&t| self.complete(t)).collect(),
        };
        let fresh = std::mem::take(&mut self.autos.fresh);
        if commit.is_some()
            && let Some(outcome) =
                self.committed_auto_cycle(trait_def, targs, (key.as_deref(), opened), fresh)
        {
            return Ok(outcome);
        }
        // A fresh condition repeats no active goal, and none repeats it.
        let key = key.map(|k| (trait_def, if fresh { Vec::new() } else { k }));
        let mut entered = None;
        if let Some(k) = &key {
            if let Some(outcome) = self.repeated_goal(k, commit) {
                return Ok(outcome);
            }
            entered = Some(self.enter_goal(k));
        }
        let open = key.is_none() && depth > 0;
        if open && !self.enter_open_goal(trait_def, targs) {
            return Ok(Outcome::Ambiguous);
        }
        let mut viable: Vec<(u32, Outcome)> = Vec::new();
        for imp in impls {
            self.inf.probe();
            let mark = self.inf.projections.len();
            let outcome = match self.match_impl(imp, targs) {
                Some(_) if !self.header_projections_hold(mark) => Outcome::Failed,
                Some(vars) => self.impl_conditions(imp, &vars, depth + 1)?,
                None => Outcome::Failed,
            };
            self.inf.rollback();
            if outcome != Outcome::Failed {
                viable.push((imp, outcome));
            }
        }
        if let Some(entered) = entered {
            self.leave_goal(entered, matches!(viable[..], [(_, Outcome::Proved)]));
        }
        if open {
            self.open_goals.pop();
        }
        // Several: an impl whose sized parameter takes a type whose
        // completed storage tail is unsized does not apply, its sized bit
        // or the projected-tail set not yet showing it (PA22
        // `tail-overlap`: `[u8; <Q as K>::N]` written before `struct Q {
        // t: [u8] }`'s fields complete, beside `impl<T> K for T`).
        if viable.len() > 1 {
            let mut kept = Vec::with_capacity(viable.len());
            for (imp, outcome) in viable {
                if self.sized_tails_hold(imp, targs) {
                    kept.push((imp, outcome));
                }
            }
            viable = kept;
        }
        // Several: one another proved one specializes does not apply
        // (rustc's winnowing; [`super::specialize`]).
        if viable.len() > 1 && !self.cx.out.traits.spec_parent.is_empty() {
            let proved: Vec<u32> = viable
                .iter()
                .filter(|v| v.1 == Outcome::Proved)
                .map(|v| v.0)
                .collect();
            let traits = &self.cx.out.traits;
            viable.retain(|&(imp, _)| {
                !proved
                    .iter()
                    .any(|&b| b != imp && traits.specializes(b, imp))
            });
        }
        match viable.as_slice() {
            [] if self.alias_bound_holds(trait_def, targs, depth)? => Ok(Outcome::Proved),
            [] => Ok(Outcome::Failed),
            &[(imp, outcome)] => {
                if depth == 0 {
                    self.sem.selected = imp;
                }
                let vars = self
                    .match_impl(imp, targs)
                    .expect("the probed impl matches");
                match commit {
                    Some(commit) => {
                        let level = self.condition_nesting(commit.node, trait_def, self_ty)?;
                        self.autos.level = level;
                        self.commit_impl(commit, (trait_def, targs), imp, vars, mark, fresh);
                        Ok(Outcome::Proved)
                    }
                    None => Ok(outcome),
                }
            }
            _ => Ok(Outcome::Ambiguous),
        }
    }

    /// The body's assumption candidate for goal `trait_def` over `targs`
    /// (rustc's where-clause candidate, preferred to every impl): `None`
    /// when no assumption matches, ambiguous when matching ones differ,
    /// else proved, its arguments unified with the goal's and, for a
    /// `commit`, its semantic records made.
    fn assumption_candidate(
        &mut self,
        trait_def: u32,
        targs: &[T],
        commit: Option<Commit>,
    ) -> Option<Outcome> {
        let env = self.env();
        let matched = self.env_matches(&env, trait_def, targs);
        let &first = matched.first()?;
        let same = matched.iter().all(|&i| {
            let types = &self.cx.out.types;
            types.list(env[i].targs) == types.list(env[first].targs)
        });
        if !same {
            return Some(Outcome::Ambiguous);
        }
        // The semantic view's goal takes the assumption under the
        // universal aliases (`trait-binder-infer-outer`).
        match self.aliases.is_empty() {
            true => {
                self.unify_list(env[first].targs, targs);
            }
            false => {
                let aliased = self.aliased_env();
                for (&a, &b) in aliased[first].1.iter().zip(targs) {
                    let _ = self.inf.unify(T::canon(a), b, &self.cx.out.types);
                }
            }
        }
        if let Some(c) = commit {
            // A quantified where-clause's instances are recorded once
            // ([`Body::alias_assumption_regions`]), not again as a hit.
            let mut clause = false;
            if self.cx.semantics {
                self.elaborated_selection(trait_def, targs, env[first]);
                self.assumed_self_proof(c, trait_def, targs);
                clause = self.alias_assumption_regions(c, env[first]);
            }
            if (!c.top || c.elaborated) && self.goal_proof_due(c.binder) {
                self.condition_instance(c.binder, trait_def, targs, c.regions);
            }
            match self.goal_proof_due(c.binder) {
                true => self.assumption_goal_proof(c, targs, env[first]),
                false if clause => {}
                // What an assumption meets was related where the type was
                // lowered ([`Body::use_equalities`]).
                false if c.top && self.sem.written_wf => {}
                false if self.note_quantified_hit(c.node, c.regions, targs, first) => {}
                false => self.assumption_regions(c.regions.unwrap_or(List::EMPTY), targs, first),
            }
        }
        Some(Outcome::Proved)
    }

    /// Applies impl `imp`, the one viable candidate for goal `trait_def`
    /// over `targs` matched with `vars`, for real at `commit`: its
    /// semantic proof and records, then its own conditions as new goals.
    /// `mark` is the declared-header log length when the selection began;
    /// `fresh` whether the goal is a fresh auto trait condition.
    /// Records that the conditions of the impl the goal being selected
    /// commits (the next group) lie one commit below that goal's: a
    /// chain past the recursion limit overflows (rustc's E0275; PA45
    /// audit `traits/inductive-overflow/simultaneous`: `impl<T: A> B for
    /// T` and `impl<T: B> A for T` for an integer variable committed
    /// conditions forever, no complete goal repeating).
    /// An auto trait's own ancestor check reports a complete chain first
    /// ([`super::autoproof::AUTO_DEPTH`]; PA23 `cycle-swap`).
    fn condition_nesting(&mut self, node: NodeId, trait_def: u32, self_ty: T) -> TResult<u32> {
        let parent = self.autos.group;
        let level = self.autos.nesting.get(&parent).copied().unwrap_or(0) + 1;
        let limit = match self.cx.out.traits.is_auto(trait_def) {
            true => super::autoproof::AUTO_DEPTH + 2,
            false => super::assoc::PROJECTION_DEPTH,
        };
        if level > limit {
            // Conditions on a number of no type yet only repeat.
            let message = match self.view(self_ty) {
                View::Var(_) => UNPROVED,
                _ => EXHAUSTED,
            };
            return Err(self.error(node, message));
        }
        Ok(level)
    }

    fn commit_impl(
        &mut self,
        commit: Commit,
        (trait_def, targs): (u32, &[T]),
        imp: u32,
        vars: Vec<T>,
        mark: usize,
        fresh: bool,
    ) {
        let Commit {
            node,
            top,
            regions,
            binder,
            elaborated,
            serial,
        } = commit;
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        // A selection that declared its impl's header on
        // demand proves it quantified (PA20 loop 111,
        // `interleaved-trait-lookup`: `impl P for
        // X<{<u16 as Q<'static>>::C}>` before `impl<'a>
        // Q<'a> for u16`; a second such use, or an impl
        // declared before, is an inference).
        let quantified = self.cx.ready.declared_log[mark..].contains(&self_def);
        // One whose subject proof opened its proof proves in
        // it ([`super::subjectproof`]).
        let pre = binder > 0
            && self.cx.semantics
            && !self.inf.probing()
            && std::mem::take(&mut self.sem.proofs.preopened);
        let proving = pre || self.goal_proof_due(binder);
        // A value goal's instance is listed too, and its
        // implementation is no use (`nominal-bound`); an
        // elaborated supertrait's too (`supertrait-bound`).
        let value = proving && self.sem.value_wf;
        if proving && !pre && (!top || value || elaborated) {
            self.condition_instance(binder, trait_def, targs, regions);
        }
        if proving && !pre {
            self.open_goal_proof(node.index(), binder, value);
        }
        let impl_regions = match self.cx.semantics {
            true => self.impl_commit(node, imp, targs, regions, &vars, quantified),
            false => Vec::new(),
        };
        if top && self.cx.semantics && !value {
            let used = (node, self_def, vars.clone(), impl_regions.clone());
            match self.sem.pick_traits.get(&node.index()) == Some(&trait_def) {
                true => self.sem.pick_uses.push(used),
                false => self.sem.uses.push(used),
            }
            self.goal_equalities(trait_def, targs);
        }
        let mut preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        preds.extend(self.cx.impl_callables(self_def));
        let given = (!impl_regions.is_empty()).then_some(&impl_regions[..]);
        let (conditions, first) = (self.goals.len(), self.inf.projections.len());
        self.note_condition_root(top, trait_def, targs, preds.is_empty());
        if self.cx.out.traits.is_auto(trait_def)
            && let Some(k) = targs
                .iter()
                .map(|&t| self.complete(t))
                .collect::<Option<Vec<TyId>>>()
        {
            let group = self.inf.goal_serial + 1;
            self.autos.commits.insert(
                group,
                (self.autos.group, trait_def, k.into_boxed_slice(), fresh),
            );
        }
        if !preds.is_empty() {
            let level = std::mem::take(&mut self.autos.level);
            self.autos.nesting.insert(self.inf.goal_serial + 1, level);
        }
        self.push_goals_as(node, &preds, &vars, false, given);
        self.note_fresh_conditions(imp, &preds, conditions);
        self.hold_condition_pointers(node, first, conditions);
        self.builtin_goals(node, self_def, &vars);
        if proving {
            self.prove_conditions(conditions);
            self.close_goal_proof();
        }
        if targs.iter().any(|&t| self.has_vars(t)) || top && self.holds_open_closure(targs[0]) {
            self.partial.push(Partial {
                node,
                own: top.then_some((serial, trait_def)),
                targs: targs.to_vec(),
            });
        }
    }

    /// Selects the conditions of a quantified goal's impl pushed from
    /// `mark` on inside its proof (rustc evaluates them in the binder's
    /// scope): their relations precede the binder's openings (PA21
    /// `universal-inherent/assumed-through-capture`: `u16: Aux<'4>` by
    /// the caller's `u16: Aux<'x>`). A condition not proved now stays
    /// pending.
    fn prove_conditions(&mut self, mark: usize) {
        if let Some(g) = &mut self.sem.proofs.goal {
            g.conditions = true;
        }
        let mut at = mark;
        while at < self.goals.len() {
            let goal = self.goals[at].clone();
            let commit = Commit {
                node: goal.node,
                top: false,
                regions: goal.regions,
                binder: goal.binder,
                elaborated: false,
                serial: goal.serial,
            };
            // Each condition is selected in its commit's group, as
            // `progress_goals_from` selects it, so a cycle through its
            // ancestors closes ([`Body::auto_ancestor`]).
            let outer = std::mem::replace(&mut self.autos.group, goal.group);
            let selected = self.select_goal(goal.def, &goal.targs, 0, Some(commit));
            self.autos.group = outer;
            match selected {
                Ok(Outcome::Proved) => {
                    self.goals.remove(at);
                    if !self.sem.goal_pairs.is_empty() {
                        self.flush_goal_pairs(&goal.targs);
                    }
                }
                _ => at += 1,
            }
        }
    }

    /// The semantic view of a use's goal of trait `trait_def` over
    /// `targs` committed to an impl: each equality among the trait's
    /// predicates (its where-clauses' and their supertraits',
    /// [`Cx::member_trait_preds`]) is instantiated, its projection kept,
    /// as an impl's requirements intern theirs
    /// (`equations/header-nested-equality-1`: `use_it::<u8>()` with
    /// `trait A where Self::Out: B`, `trait B: C<Out = u8>` interns
    /// `<<u8 as A>::Out as C>::Out`; none for a where-clause without an
    /// equality). A trait with lifetimes is left as before.
    fn goal_equalities(&mut self, trait_def: u32, targs: &[T]) {
        if self.cx.trait_lifetimes(trait_def) > 0 {
            return;
        }
        let Some(preds) = self.cx.member_trait_preds(trait_def) else {
            return;
        };
        if !preds.iter().any(|p| self.cx.out.traits.is_equality(p.def)) {
            return;
        }
        let Some(args) = targs
            .iter()
            .map(|&t| self.inf.shallow(t).as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        // Once per application while nothing interned is rolled back (N
        // uses of a trait with N equalities were N² instantiations).
        self.settle_equality_uses();
        if self
            .sem
            .equality_uses
            .insert((trait_def, args.clone()), ())
            .is_some()
        {
            return;
        }
        for &p in preds.iter() {
            // A quantified one's form is canonical (PA21: no `<u8 as
            // A<'^4096>>::Out` proving `u8: Mid` for `trait Mid: for<'a>
            // A<'a, Out = &'a u8>`).
            if self.cx.out.traits.is_equality(p.def)
                && super::quantified::ref_has_local(&self.cx.out.types, &p)
            {
                self.cx.quantified_equality_instance(p, &args, &[]);
            } else if self.cx.out.traits.is_equality(p.def) {
                self.cx.intern_equality_instance(p, &args, None);
            }
        }
    }

    /// Unifies an assumption's canonical arguments with goal arguments.
    /// Whether rigid projection `targs[0]` meets `trait_def` over `targs`
    /// by an item bound of its associated type or a where-clause of its
    /// trait on that type, its trait application holding in turn
    /// (rustc's alias-bound candidate; [`Cx::alias_bound_proves`] for
    /// declarations). The body's assumptions hold those two levels deep
    /// ([`Cx::close_results`]); this proves longer chains, after every
    /// other candidate failed (thirteenth audit: `let _x: Option<<<<<<T
    /// as A<'a>>::Out as A<'a>>::Out as A<'a>>::Out as A<'a>>::Out as
    /// A<'a>>::Out>` for `type Out: A<'a>`). Outside a probe the matched
    /// bound's arguments are unified with `targs`.
    pub(super) fn alias_bound_holds(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
    ) -> TResult<bool> {
        let Some(s) = targs.first().and_then(|&t| self.inf.shallow(t).as_canon()) else {
            return Ok(false);
        };
        let TyKind::Projection {
            def,
            owner,
            args,
            targs: inner,
        } = self.cx.out.types.kind(s)
        else {
            return Ok(false);
        };
        let (bounds, applied) = self.cx.out.used_alias_bounds(s, trait_def);
        if bounds.is_empty() {
            return Ok(false);
        }
        let items: Vec<TyId> = self.cx.out.types.list(inner).to_vec();
        let parent: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let generation = self.cx.out.types.rollbacks();
        if self.alias_proved.0 != generation {
            self.alias_proved = (generation, FxMap::default());
        }
        let key: (u32, Box<[TyId]>) = (owner, items.as_slice().into());
        let known = self.alias_proved.1.contains_key(&key);
        for b in bounds {
            let instance = match applied {
                true => self.cx.out.types.list(b.targs).to_vec(),
                false => self.cx.instantiate_pred(b, &items, Some(&parent)),
            };
            if instance.len() != targs.len() {
                continue;
            }
            self.inf.probe();
            let fits = instance
                .iter()
                .zip(targs)
                .all(|(&a, &b)| self.inf.unify(T::canon(a), b, &self.cx.out.types).is_ok());
            self.inf.rollback();
            if !fits {
                continue;
            }
            // The parent's `Self` is the projection's own, strictly smaller:
            // a chain recurses once per level at the same depth. Its goal
            // is canonical and its proof probed, so a proved one holds
            // for the body's other uses.
            if !known {
                // The parent goal is the trait part (a generic associated
                // type's own arguments follow it, `<P as Pt>::S<u8>`).
                let (_, own) = self.cx.out.types.family_counts(def);
                let parts = items.len().saturating_sub(own);
                let inner: Vec<T> = items[..parts].iter().map(|&t| T::canon(t)).collect();
                self.inf.probe();
                let parent_holds = self.select_goal(owner, &inner, depth, None);
                self.inf.rollback();
                if parent_holds? != Outcome::Proved {
                    continue;
                }
                if self.cx.out.types.rollbacks() == generation {
                    self.alias_proved.1.insert(key, ());
                }
            }
            if !self.inf.probing() {
                for (&a, &b) in instance.iter().zip(targs) {
                    let _ = self.inf.unify(T::canon(a), b, &self.cx.out.types);
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn unify_list(&mut self, list: super::ty::List, targs: &[T]) -> bool {
        let items: Vec<TyId> = self.cx.out.types.list(list).to_vec();
        if items.len() != targs.len() {
            return false;
        }
        items
            .iter()
            .zip(targs)
            .all(|(&a, &b)| self.inf.unify(T::canon(a), b, &self.cx.out.types).is_ok())
    }

    /// Instantiates impl `imp` over fresh variables and unifies its trait
    /// application with `targs`; its arguments on success.
    pub fn match_impl(&mut self, imp: u32, targs: &[T]) -> Option<Vec<T>> {
        self.match_impl_under(imp, targs, None)
    }

    /// [`Body::match_impl`] with the impl's lifetimes instantiated as
    /// `regions` (else kept as its bound regions, which unification
    /// ignores): a goal variable the header binds takes them (PA20
    /// `partial-unique-reference-header`, [`Body::open_header_regions`]).
    pub fn match_impl_under(
        &mut self,
        imp: u32,
        targs: &[T],
        regions: Option<&[super::ty::Region]>,
    ) -> Option<Vec<T>> {
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let n = self.cx.params_of(self_def).len();
        let vars: Vec<T> = (0..n)
            .map(|_| self.inf.new_var(super::infer::VarKind::General))
            .collect();
        if self.cx.out.types.list(tref.targs).len() != targs.len() {
            return None;
        }
        let mut owns = Short::<(T, TyId), 8>::new((T::canon(0), 0));
        let first = self.inf.projections.len();
        for (at, &goal) in targs.iter().enumerate() {
            let t = self.cx.out.types.list(tref.targs)[at];
            let t = match regions {
                Some(regions) => self.cx.out.types.subst(
                    t,
                    super::ty::Subst {
                        regions: Some(regions),
                        types: &[],
                    },
                ),
                None => t,
            };
            let own = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
            if self.inf.unify(own, goal, &self.cx.out.types).is_err() {
                return None;
            }
            owns.push((own, t));
        }
        self.inf.give_from(first);
        // An impl parameter never names a region the goal binds; an open
        // goal meets the header template's binders, a settled
        // projection's normal form included (rustc normalizes the
        // obligation first: `for<'a> fn(&'a u8) -> <u8 as A<'a>>::Out`
        // under `type Out = &'static u8` is no `for<'a> fn(&'a u8) -> &'a
        // u8`, `nested-callable-input-wrong-result`).
        for (&(own, template), &goal) in owns.iter().zip(targs) {
            let held = match self.inf.shallow(goal).as_canon() {
                Some(g) => self.same_binders(g, own, 0, &mut 4096),
                // The semantic view's normal forms erase an impl's
                // lifetimes: only lowir's keep the binders to compare, and
                // the semantic view's pointer proofs' (`(for<'a> fn(&'a
                // u8, fn(u8) -> <T as A<'a>>::Out) -> u8): Accept` meets
                // no impl for `fn(u8) -> &'static u8`).
                None if (!self.cx.semantics || !self.sem.pointer_normal.is_empty())
                    && self.cx.out.types.has_regions(template) =>
                {
                    self.same_binders(template, goal, 0, &mut 4096)
                }
                None => true,
            };
            if !held {
                return None;
            }
        }
        Some(vars)
    }

    /// Whether goal arguments `targs` have the binder identities of
    /// canonical arguments `list` (after unifying them).
    fn list_binders(&mut self, list: super::ty::List, targs: &[T]) -> bool {
        let items: Vec<TyId> = self.cx.out.types.list(list).to_vec();
        let mut budget = 4096;
        items
            .into_iter()
            .zip(targs)
            .all(|(a, &t)| self.same_binders(a, t, 0, &mut budget))
    }

    /// Whether `t` has canonical `a`'s binder identities at `depth`
    /// function binders: a region a function pointer of `a` binds is the
    /// same bound region in `t`, a free one stays free, and no inference
    /// variable stands for a part naming a bound region (unification
    /// ignores regions; rustc's higher-ranked equality does not).
    fn same_binders(&mut self, a: TyId, t: T, depth: u32, budget: &mut u32) -> bool {
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        if self.inf.is_var(t) {
            let bound = self.inf.shallow(t);
            if bound != t && depth > 0 {
                let state = match self.cx.semantics {
                    true => self
                        .inf
                        .projection_state(t)
                        .filter(|&(at, done)| done && self.sem.pointer_normal.contains_key(&at)),
                    false => self.inf.projection_state(t),
                };
                match state {
                    Some((_, true)) => return self.same_binders(a, bound, depth, budget),
                    // A pending projection meets by its normal form, when
                    // it has one (an impl condition's, in a probe).
                    Some((at, false)) => {
                        let p = self.inf.projections[at as usize].clone();
                        return match self.normalize_one(&p) {
                            Some(n) => self.same_binders(a, n, depth, budget),
                            None => true,
                        };
                    }
                    None => return !super::declproof::escapes(&self.cx.out.types, a, depth),
                }
            }
        }
        let t = self.inf.shallow(t);
        if let Some(b) = t.as_canon() {
            return same_binders_canon(&self.cx.out.types, a, b, depth, budget);
        }
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        match (
            self.cx.out.types.kind(a),
            self.inf.view(t, &self.cx.out.types),
        ) {
            (
                TyKind::Reference {
                    region, referent, ..
                },
                View::Reference(_, r, inner_t),
            ) => {
                (inner(region) == inner(r) && (!inner(region) || region == r))
                    && self.same_binders(referent, inner_t, depth, budget)
            }
            (
                TyKind::Function { params, result, .. },
                View::Function {
                    params: c,
                    result: res,
                    ..
                },
            ) => {
                let items: Vec<TyId> = self.cx.out.types.list(params).to_vec();
                for (at, p) in items.into_iter().enumerate() {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    if !self.same_binders(p, child, depth + 1, budget) {
                        return false;
                    }
                }
                self.same_binders(result, res, depth + 1, budget)
            }
            (TyKind::Tuple(items), View::Tuple(c))
            | (TyKind::Adt { targs: items, .. }, View::Adt(_, c)) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                for (at, p) in items.into_iter().enumerate() {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    if !self.same_binders(p, child, depth, budget) {
                        return false;
                    }
                }
                true
            }
            (TyKind::Array { elem, .. }, View::Array(e, _))
            | (TyKind::ArrayN { elem, .. }, View::ArrayN(e, _))
            | (TyKind::Slice(elem), View::Slice(e))
            | (TyKind::Pointer { pointee: elem, .. }, View::Pointer(_, e)) => {
                self.same_binders(elem, e, depth, budget)
            }
            (TyKind::Dynamic { args, targs, .. }, View::Rigid) => {
                let types = &self.cx.out.types;
                let (Some((shape, parts)), Some((own, _))) =
                    (self.inf.object_targs(t, types), self.inf.object_regions(t))
                else {
                    return true;
                };
                let Some(level) = object_levels(types, a, shape) else {
                    return false;
                };
                let depth = depth + level;
                let regions = types.list(args).iter().zip(types.list(own));
                let items: Vec<TyId> = types.list(targs).to_vec();
                same_bound(regions, depth)
                    && (items.into_iter().zip(parts))
                        .all(|(item, part)| self.same_binders(item, part, depth, budget))
            }
            _ => true,
        }
    }

    /// Evaluates impl `imp`'s conditions under its arguments `vars`.
    pub(super) fn impl_conditions(&mut self, imp: u32, vars: &[T], depth: u32) -> TResult<Outcome> {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let mut preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        preds.extend(self.cx.impl_callables(self_def));
        let outcome = self.conditions_hold(imp, preds, vars, depth)?;
        if outcome == Outcome::Failed {
            return Ok(outcome);
        }
        Ok(outcome.and(self.builtin_conditions(self_def, vars)))
    }

    /// Evaluates impl `imp`'s callable bounds alone under `vars`.
    pub(super) fn impl_callable_conditions(&mut self, imp: u32, vars: &[T]) -> TResult<Outcome> {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let preds = self.cx.impl_callables(self_def);
        self.conditions_hold(imp, preds, vars, 1)
    }

    fn conditions_hold(
        &mut self,
        imp: u32,
        preds: Vec<TraitRef>,
        vars: &[T],
        depth: u32,
    ) -> TResult<Outcome> {
        let unbound = |this: &mut Self| {
            let vars = vars.iter();
            vars.filter(|&&v| matches!(this.view(v), View::Var(_)))
                .count()
        };
        let mut open = preds;
        loop {
            let before = unbound(self);
            for p in std::mem::take(&mut open) {
                match self.condition_holds(imp, p, vars, depth)? {
                    Outcome::Failed => return Ok(Outcome::Failed),
                    Outcome::Proved => {}
                    Outcome::Ambiguous => open.push(p),
                }
            }
            if open.is_empty() {
                return Ok(Outcome::Proved);
            }
            // An equality may have bound what an open condition names
            // (`V: Mirror<Image = L>, L: Mirror<Image = U>, U: IsU32`).
            if before == 0 || unbound(self) == before {
                return Ok(Outcome::Ambiguous);
            }
        }
    }

    /// Evaluates condition `p` of impl `imp` under `vars`.
    fn condition_holds(
        &mut self,
        imp: u32,
        p: TraitRef,
        vars: &[T],
        depth: u32,
    ) -> TResult<Outcome> {
        let count = self.cx.out.traits.impls[imp as usize].lifetimes;
        let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
        let pending = self.inf.projections.len();
        let goal: Vec<T> = items
            .into_iter()
            .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
            .collect();
        if self.cx.out.traits.is_equality(p.def) {
            // An opaque type's bounds decide nothing while its arguments
            // are open (`Load(sample(&value))` over `impl Read<Item =
            // &?T>`, PA21 `item-borrows`): the committed goal's do.
            if self.open_opaque(goal[0]) {
                return Ok(Outcome::Ambiguous);
            }
            let outcome = self.equality_outcome(&p, &goal);
            if outcome != Outcome::Proved || self.inf.projections.len() == pending {
                return Ok(outcome);
            }
            // The projections its value and definition name were met by
            // their variables: their normal forms decide (`B: It<Item =
            // A::Item>`). The semantic view lists no type for that.
            return Ok(match self.scratch_projections_meet(pending) {
                true => outcome,
                false => Outcome::Failed,
            });
        }
        let fresh = self.cx.out.traits.is_auto(p.def)
            && super::autotraits::names_impl_lifetime(&self.cx.out.types, p, count);
        self.autos.fresh = fresh;
        let outcome = self.select_goal(p.def, &goal, depth, None)?;
        if outcome != Outcome::Ambiguous {
            // (A closure's own input met `F: FnMut(I::Item)`'s variable.)
            let met = outcome == Outcome::Failed
                || self.inf.projections.len() == pending
                || self.cx.k.callable_kind(p.def).is_none()
                || self.scratch_projections_meet(pending);
            return Ok(if met { outcome } else { Outcome::Failed });
        }
        // Its projections wait to be normalized: closed ones decide it.
        // The semantic view lists no type for that.
        let mark = self.cx.semantics.then(|| self.cx.out.types.mark());
        let outcome = match self.closed_condition(p, vars) {
            Some(goal) => {
                self.autos.fresh = fresh;
                self.select_goal(p.def, &goal, depth, None)
            }
            None => Ok(outcome),
        };
        if let Some(mark) = mark {
            self.cx.out.types.rollback_grown(mark);
        }
        outcome
    }

    /// [`Body::projections_meet`]; the semantic view lists no type for it.
    fn scratch_projections_meet(&mut self, first: usize) -> bool {
        let mark = self.cx.semantics.then(|| self.cx.out.types.mark());
        let met = self.projections_meet(first);
        if let Some(mark) = mark {
            self.cx.out.types.rollback_grown(mark);
        }
        met
    }

    /// Whether the projections evaluated from `first` on, with those their
    /// normal forms name, meet the values unification gave them.
    fn projections_meet(&mut self, first: usize) -> bool {
        let mut at = first;
        while at < self.inf.projections.len() {
            if self.settle_projection(at as u32, false).is_err() {
                return false;
            }
            at += 1;
        }
        true
    }

    /// Condition `p`'s arguments under `vars` with its projections
    /// normalized, when it names any and they all normalize.
    fn closed_condition(&mut self, p: TraitRef, vars: &[T]) -> Option<Vec<T>> {
        let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
        if !items.iter().any(|&t| self.cx.out.types.has_projections(t)) {
            return None;
        }
        let closed: Vec<TyId> = vars
            .iter()
            .map(|&v| self.complete(v))
            .collect::<Option<_>>()?;
        let mut goal = Vec::with_capacity(items.len());
        for t in items {
            let subst = Subst {
                regions: None,
                types: &closed,
            };
            let t = self.cx.out.types.subst(t, subst);
            let t = self.cx.out.normalize(t);
            if self.cx.out.types.has_projections(t) {
                return None;
            }
            goal.push(T::canon(t));
        }
        Some(goal)
    }

    /// Binds the variables `vars` of impl `imp`'s parameters that its
    /// header left unbound and one of its associated equalities fixes
    /// (`impl<I, U> It for Flat<I> where I: It<Item = U>` selected for
    /// `Flat<V>`: `U` is `<V as It>::Item`'s normal form), as rustc's
    /// projection confirmation registers the impl's projection
    /// obligations; `depth` counts the definitions already substituted
    /// (a cyclic equality stops at the limit), and an equality whose
    /// inputs are still open stays pending, a mismatch reported at
    /// `bound` (the selecting projection's site).
    pub(super) fn bind_impl_equalities(
        &mut self,
        imp: u32,
        vars: &[T],
        (depth, bound): (u32, u32),
    ) {
        if !vars.iter().any(|&v| matches!(self.view(v), View::Var(_))) {
            return;
        }
        // A chain of equalities as deep as the limit is a cycle or grows
        // (seventh audit `review104/eqcycle_body_*`: each selection
        // repeated the whole chain, unbounded in time).
        if depth + 1 >= super::assoc::PROJECTION_DEPTH {
            self.equality_overflow = true;
            return;
        }
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        self.bind_impl_callables(self_def, vars, depth);
        let traits = &self.cx.out.traits;
        let preds: Vec<TraitRef> = traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .filter(|p| traits.is_equality(p.def))
            .collect();
        for p in preds {
            let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            let first = self.inf.projections.len();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            // A disagreement is the implementation's condition's.
            for q in &mut self.inf.projections[first..] {
                q.condition = true;
            }
            let Some((&value, inputs)) = goal.split_last() else {
                continue;
            };
            if !self.has_vars(value) {
                continue;
            }
            let owner = self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&p.def] as usize].def;
            let q = super::infer::Projection {
                var: value,
                def: p.def,
                owner,
                args: p.args,
                targs: inputs.to_vec(),
                done: false,
                depth: depth + 1,
                node: NONE,
                site: NONE,
                bound: NONE,
                use_at: NONE,
                brought: NONE,
                origin: NONE,
                mapped: false,
                goal_at: NONE,
                equality: false,
                condition: true,
                given: false,
                quantified: false,
                equated: false,
                value: NONE,
                binder: 0,
                pointers: 0,
                scope: 0,
            };
            // An equality whose projection is already being bound up the
            // stack (`impl<I, U> It for Flat<I> where Flat<I>: It<Item =
            // U>`) is a cycle: it binds nothing.
            let key: Option<Vec<TyId>> = q.targs.iter().map(|&t| self.complete(t)).collect();
            let key = key.map(|k| (p.def, k));
            if let Some(k) = &key {
                let generation = self.cx.out.types.rollbacks();
                if self.inf.equality_generation != generation {
                    self.inf.equality_normals.clear();
                    self.inf.equality_max = 0;
                    self.inf.equality_generation = generation;
                }
                if let Some(&t) = self.inf.equality_normals.get(k) {
                    let _ = self.inf.unify(T::canon(t), value, &self.cx.out.types);
                    continue;
                }
                if self.active.contains(k) {
                    continue;
                }
                self.active.push(k.clone());
            }
            let normal = self.normalize_one(&q);
            if let Some(k) = key {
                self.active.pop();
                // A normal form naming regions may carry a proof site's
                // fresh ones: not reused.
                if let Some(c) = normal.and_then(|t| self.complete(t))
                    && !self.cx.out.types.has_regions(c)
                    && self.inf.equality_generation == self.cx.out.types.rollbacks()
                {
                    let most = k.1.iter().fold(c, |m, &t| m.max(t));
                    self.inf.equality_max = self.inf.equality_max.max(most);
                    self.inf.equality_normals.insert(k, c);
                }
            }
            match normal {
                Some(t) => {
                    let _ = self.inf.unify(t, value, &self.cx.out.types);
                }
                // Its inputs still open (a caller's variable, an impl
                // parameter a later equality binds): it waits as a pending
                // projection, as rustc's nested projection obligation
                // (seventh audit `review104/eqbind_*`: `<Flat<T> as
                // It>::Item` instantiated before `T` is known left `U`
                // free, then an integer default or any argument).
                None if q.targs.iter().any(|&t| self.has_vars(t)) => {
                    let mut q = q;
                    q.bound = bound;
                    self.inf.push_projection(q);
                }
                None => {}
            }
        }
    }

    /// Whether an impl's associated equality `<inputs as Tr>::Out ==
    /// value` (`goal` = inputs ++ [value]) holds in the current probe:
    /// its projection's normal form, once its `Self` decides it, unifies
    /// with the value (`impl<I, U> Super for Wrap<I> where I: Source<Out
    /// = U>` selected for `Wrap<I>`, `U` the rigid `I::Out`).
    pub(super) fn equality_outcome(&mut self, pred: &TraitRef, goal: &[T]) -> Outcome {
        let (decl, args) = (pred.def, pred.args);
        let Some((&value, inputs)) = goal.split_last() else {
            return Outcome::Proved;
        };
        let owner = self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&decl] as usize].def;
        let p = super::infer::Projection {
            var: value,
            def: decl,
            owner,
            args,
            targs: inputs.to_vec(),
            done: false,
            depth: 0,
            node: NONE,
            site: NONE,
            bound: NONE,
            use_at: NONE,
            brought: NONE,
            origin: NONE,
            mapped: false,
            goal_at: NONE,
            equality: false,
            condition: false,
            given: false,
            quantified: false,
            equated: false,
            // Its value as written meets the definition in binder
            // structure ([`super::eqshape`]).
            value: self
                .cx
                .out
                .types
                .list(pred.targs)
                .last()
                .copied()
                .unwrap_or(NONE),
            binder: 0,
            pointers: 0,
            scope: 0,
        };
        let outer = self.projection_pick.take();
        let normal = self.normalize_one(&p);
        let pick = std::mem::replace(&mut self.projection_pick, outer);
        match normal {
            Some(t)
                if self.inf.unify(t, value, &self.cx.out.types).is_ok()
                    && self.equality_binders((&p, NONE), pick.map(|pick| pick.0)) =>
            {
                Outcome::Proved
            }
            Some(_) => Outcome::Failed,
            None => Outcome::Ambiguous,
        }
    }

    /// Whether impl `imp` matched to `targs` gives each of its sized type
    /// parameters with a complete argument a type whose completed storage
    /// tail is not unsized ([`Cx::tail_unsized_ready`]).
    fn sized_tails_hold(&mut self, imp: u32, targs: &[T]) -> bool {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let params: Vec<(u32, bool)> = self
            .cx
            .params_of(self_def)
            .iter()
            .map(|p| (p.def, p.is_const()))
            .collect();
        self.inf.probe();
        let args: Vec<Option<TyId>> = match self.match_impl(imp, targs) {
            Some(vars) => vars.iter().map(|&v| self.complete(v)).collect(),
            None => Vec::new(),
        };
        self.inf.rollback();
        for ((pdef, is_const), arg) in params.into_iter().zip(args) {
            if is_const
                || !super::tails::sized_param(&self.cx.out.types, &self.cx.out.records, pdef)
            {
                continue;
            }
            if let Some(ty) = arg
                && self.cx.tail_unsized_ready(ty)
            {
                return false;
            }
        }
        true
    }

    /// The built-in bounds of an impl's type parameters under `vars`: a
    /// complete argument must have them; an incomplete one may.
    pub(super) fn builtin_conditions(&mut self, self_def: u32, vars: &[T]) -> Outcome {
        let params: Vec<(u32, TyId)> = self
            .cx
            .params_of(self_def)
            .iter()
            .map(|p| (p.def, p.term))
            .collect();
        let mut outcome = Outcome::Proved;
        for (at, (pdef, term)) in params.into_iter().enumerate() {
            if !matches!(self.cx.out.types.kind(term), TyKind::Param { .. }) {
                continue;
            }
            let flag = self
                .cx
                .out
                .records
                .param_bounds
                .get(&pdef)
                .copied()
                .unwrap_or(0);
            // A complete argument of a sized parameter whose completed
            // storage tail is unsized fails it (PA22 `tail-overlap`: the
            // blanket `impl<T> B for T` never applies to `S<u8>` whose
            // tail `<u8 as A>::Out` is `[u8]`).
            let sized = !self.cx.out.types.is_unsized_param(pdef)
                || flag & (super::generics::SIZED_BOUND | super::adt::COPY | super::adt::CLONE)
                    != 0;
            if sized
                && let Some(ty) = self.complete(vars[at])
                && (self.cx.tail_unsized(ty) || self.relaxed_param(ty))
            {
                return Outcome::Failed;
            }
            // Copy, Clone and the comparison traits (`impl<T: Ord>`).
            let traits = flag & IMPL_BUILTINS;
            if traits == 0 {
                continue;
            }
            match self.complete(vars[at]) {
                Some(ty) => {
                    if !self.cx.out.records.implements_aliased(
                        &self.cx.out.types,
                        ty,
                        traits,
                        &self.aliases,
                    ) {
                        // A closure environment capture analysis has not
                        // stated yet holds for now (a wait).
                        if traits & !(super::adt::COPY | super::adt::CLONE) == 0
                            && self.cx.out.types.unstated_closure(ty)
                        {
                            self.cx.closure_owed.waits += 1;
                            continue;
                        }
                        return Outcome::Failed;
                    }
                }
                None if self.lacks_whatever_numeric(vars[at], traits) => {
                    return Outcome::Failed;
                }
                None => outcome = Outcome::Ambiguous,
            }
        }
        outcome.and(self.composite_conditions(self_def, vars))
    }

    /// Whether `ty` is a type parameter relaxed by `?Sized` that no
    /// assumption sizes: an impl's sized parameter never takes it (rustc
    /// cannot prove `T: Sized`; std's `From<&T> for OsString` calls
    /// `s.spec_to_os_string()` on `&T`, which the blanket
    /// `impl<T: AsRef<OsStr>> SpecToOsString for T` gives `&T`, not `T`).
    /// A method's `where T: Sized` under `impl<T: PointeeSized>` sizes it
    /// (core's `NonNull::sub` reads `T::IS_ZST`), as does a source core's
    /// `Sized` assumption of the body's environment.
    pub(super) fn relaxed_param(&mut self, ty: TyId) -> bool {
        let types = &self.cx.out.types;
        let TyKind::Param { def, .. } = types.kind(ty) else {
            return false;
        };
        let sizing = super::generics::SIZED_BOUND | super::adt::COPY | super::adt::CLONE;
        let flag = self
            .cx
            .out
            .records
            .param_bounds
            .get(&def)
            .copied()
            .unwrap_or(0);
        if !types.is_unsized_param(def)
            || flag & sizing != 0
            || self.cx.out.records.sizing_assumed(types, ty)
        {
            return false;
        }
        // A where clause of the body's owner sizes it (`where T: Sized`).
        let sized = self.cx.sized_params(self.def);
        if self.cx.out.types.sized_given(ty, &sized) {
            return false;
        }
        let env = self.env();
        !env.iter().any(|a| {
            self.cx.out.traits.lang_of(a.def) == Some(super::traits::Lang::Sized)
                && self.cx.out.types.list(a.targs).first() == Some(&ty)
        })
    }

    /// The built-in where-clauses of impl `self_def` on composite subjects
    /// (`where T::Out: Copy`, [`Cx::impl_wheres`]) under its arguments
    /// `vars`, each judged in normal form under the body's assumptions
    /// once complete. The semantic view keeps none of the types they
    /// intern.
    fn composite_conditions(&mut self, self_def: u32, vars: &[T]) -> Outcome {
        let wheres = self.cx.impl_wheres(self_def);
        if wheres.is_empty() {
            return Outcome::Proved;
        }
        let env = self.env();
        let generation = self.cx.out.types.rollbacks();
        let mark = self.cx.out.types.mark();
        let args: Vec<TyId> = vars
            .iter()
            .map(|&v| self.complete(v).unwrap_or(NONE))
            .collect();
        let mut outcome = Outcome::Proved;
        let mut late = Vec::new();
        for (subject, flag) in wheres {
            let traits = flag & IMPL_BUILTINS;
            let types = &self.cx.out.types;
            if traits == 0 {
                continue;
            }
            if (0..args.len())
                .any(|i| args[i] == NONE && super::adt::mentions_param(types, subject, i as u32))
            {
                outcome = Outcome::Ambiguous;
                continue;
            }
            let ty = self.cx.out.types.subst(
                subject,
                super::ty::Subst {
                    regions: None,
                    types: &args,
                },
            );
            let ty = self.cx.normalize_assuming(ty, &env);
            // A projection over a closure whose impl's output only the
            // closure's signature fixes (`<FilterMap<Counter, C> as
            // Source>::Item` of `impl<B, I, F: FnMut(I::Item) ->
            // Option<B>>`): the body's inference holds that signature.
            if projects_closure(&self.cx.out.types, ty) {
                late.push((subject, traits));
                continue;
            }
            if !self.cx.out.records.implements_aliased(
                &self.cx.out.types,
                ty,
                traits,
                &self.aliases,
            ) {
                // A closure environment capture analysis has not stated
                // yet holds for now (a wait), as a parameter's does
                // ([`Body::builtin_conditions`]): `FlatMap`'s `U::IntoIter:
                // Clone` for a closure returning `Map<_, closure>`.
                if traits & !(super::adt::COPY | super::adt::CLONE) == 0
                    && self.cx.out.types.unstated_closure(ty)
                {
                    self.cx.closure_owed.waits += 1;
                    continue;
                }
                outcome = Outcome::Failed;
                break;
            }
        }
        if self.cx.semantics {
            self.cx.out.types.rollback_grown(mark);
            self.keep_equality_normals(generation, mark);
        }
        if outcome == Outcome::Failed {
            return outcome;
        }
        for (subject, traits) in late {
            outcome = outcome.and(self.closure_condition(subject, traits, vars));
            if outcome == Outcome::Failed {
                break;
            }
        }
        outcome
    }

    /// [`Body::composite_conditions`]'s where-clause `subject: traits`
    /// whose normal form a closure's signature decides, normalized in the
    /// body's inference under `vars` (rustc normalizes the impl's nested
    /// obligation with the closure's pending signature: PA24
    /// `l146/equality-parents/q2`, `Wrap<I> where I::Item: Copy` of
    /// `Wrap<FilterMap<Counter, C>>`). Undecided while the normal form is
    /// incomplete.
    fn closure_condition(&mut self, subject: TyId, traits: u8, vars: &[T]) -> Outcome {
        let mark = self.inf.projections.len();
        let v = self.inf.instantiate(&mut self.cx.out.types, subject, vars);
        self.normalize_in_probe(mark);
        match self.complete(v) {
            Some(ty) if !projects_closure(&self.cx.out.types, ty) => {
                match self.cx.out.records.implements_aliased(
                    &self.cx.out.types,
                    ty,
                    traits,
                    &self.aliases,
                ) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                }
            }
            _ => Outcome::Ambiguous,
        }
    }

    /// After the semantic view's scratch rollback to `mark`, taken at
    /// rollback `generation`: when that rollback was the only one and the
    /// equality-normal memo names only types interned before `mark`, the
    /// memo stays valid at the new generation (seventh audit
    /// `review104/gen/eqbindscale.py chaincomp`: a chain of N impls with a
    /// composite where-clause cleared it at every level, cubic in N).
    fn keep_equality_normals(&mut self, generation: u32, mark: super::ty::Mark) {
        let now = self.cx.out.types.rollbacks();
        if now == generation.wrapping_add(1)
            && self.inf.equality_generation == generation
            && (self.inf.equality_max as usize) < mark.types()
        {
            self.inf.equality_generation = now;
        }
    }

    /// The built-in bounds of impl `self_def`, committed at `node`, on
    /// arguments `vars` still open: checked once inference stops
    /// (`S(W(x)).show()` for `impl<T: Copy> Show for S<T>` and an `x`
    /// decided later).
    fn builtin_goals(&mut self, node: NodeId, self_def: u32, vars: &[T]) {
        if self.inf.probing() || !vars.iter().any(|&v| self.has_vars(v)) {
            return;
        }
        let params = self.cx.params_of(self_def);
        let bounds = &self.cx.out.records.param_bounds;
        let bounded = params
            .iter()
            .any(|p| bounds.get(&p.def).is_some_and(|b| b & IMPL_BUILTINS != 0));
        if bounded || self.cx.out.records.fn_bounds.contains_key(&self_def) {
            self.open_picks.push((node, self_def, vars.to_vec()));
        }
    }

    /// Whether `t`, open only in its numeric literals, lacks one of the
    /// built-in traits `traits` whatever integer type they take (`N<_>` of
    /// `N(7)` where `N` is never `Copy`): the first type tried that has
    /// them ends the search.
    fn lacks_whatever_numeric(&mut self, t: T, traits: u8) -> bool {
        if matches!(self.view(t), View::Var(_)) {
            return false;
        }
        let mut vars = Vec::new();
        self.unbound_vars(t, &mut vars);
        for &v in &vars {
            if self.inf.var_kind(v) == super::infer::VarKind::General {
                return false;
            }
        }
        let mark = self.cx.out.types.mark();
        let lacks = super::ty::INTEGERS
            .clone()
            .all(|int| self.lacks_with(t, &vars, int, traits));
        if self.cx.semantics {
            self.cx.out.types.rollback_grown(mark);
        }
        lacks
    }

    /// Whether `t` lacks one of `traits` once its integer variables among
    /// the numeric ones `vars` are `int`.
    fn lacks_with(&mut self, t: T, vars: &[u32], int: TyId, traits: u8) -> bool {
        let woken = (self.inf.woken.len(), self.inf.opaque_woken.len());
        self.inf.probe();
        for &v in vars {
            if self.inf.var_kind(v) == super::infer::VarKind::Int {
                let var = self.inf.var_t(v);
                let _ = self.inf.unify(var, T::canon(int), &self.cx.out.types);
            }
            self.inf.default_numeric_var(v);
        }
        let ty = self.complete(t);
        self.inf.rollback();
        self.inf.woken.truncate(woken.0);
        self.inf.opaque_woken.truncate(woken.1);
        ty.is_some_and(|ty| {
            let types = &self.cx.out.types;
            !types.unstated_closure(ty)
                && !(self.cx.out.records).implements_aliased(types, ty, traits, &self.aliases)
        })
    }

    /// `t` as a canonical type when it has no unbound variable.
    pub fn complete(&mut self, t: T) -> Option<TyId> {
        let t = self.inf.shallow(t);
        if let Some(ty) = t.as_canon() {
            return Some(ty);
        }
        if self.has_vars(t) {
            return None;
        }
        // A local structure without variables interns as resolution does.
        self.inf.resolve(t, &mut self.cx.out.types)
    }

    /// Whether `t` contains an unbound variable.
    pub fn has_vars(&mut self, t: T) -> bool {
        self.vars_of(t, None)
    }

    /// Pushes `t`'s unbound variables to `out` (a projection's stalls).
    pub fn unbound_vars(&mut self, t: T, out: &mut Vec<u32>) {
        self.vars_of(t, Some(out));
    }

    /// Whether `t` contains an unbound variable, stopping at the first
    /// unless `out` collects them.
    fn vars_of(&mut self, t: T, mut out: Option<&mut Vec<u32>>) -> bool {
        let mut found = false;
        let mut stack = Short::<T, 16>::of(&[t], t);
        let mut budget = 100_000u32;
        while let Some(t) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                return true;
            }
            let t = self.inf.shallow(t);
            if t.as_canon().is_some() {
                continue;
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Var(var) => match out.as_deref_mut() {
                    Some(out) => {
                        out.push(var);
                        found = true;
                    }
                    None => return true,
                },
                View::Tuple(c) | View::Adt(_, c) => {
                    for at in 0..self.inf.child_count(c, types) {
                        stack.push(self.inf.child(c, types, at));
                    }
                }
                View::FnItem(_, sig, c) => {
                    stack.push(sig);
                    for at in 0..self.inf.child_count(c, types) {
                        stack.push(self.inf.child(c, types, at));
                    }
                }
                View::Function { params, result, .. } => {
                    stack.push(result);
                    for at in 0..self.inf.child_count(params, types) {
                        stack.push(self.inf.child(params, types, at));
                    }
                }
                View::Array(e, _)
                | View::Slice(e)
                | View::Pointer(_, e)
                | View::Reference(_, _, e)
                | View::Pattern(e, _) => stack.push(e),
                View::ArrayN(e, n) => stack.extend([e, n]),
                View::Rigid => stack.extend(self.inf.rigid_targs(t, types)),
                View::Never | View::Prim | View::Len(_) | View::Closure(_) => {}
            }
        }
        found
    }
}

/// The levels between object type `object` and its arguments
/// ([`super::ty::Types::object_level`]), `None` when an object of `shape`
/// has them at another.
fn object_levels(types: &super::ty::Types, object: TyId, shape: super::ty::List) -> Option<u32> {
    let TyKind::Dynamic { shape: own, .. } = types.kind(object) else {
        return None;
    };
    let level = types.object_level(types.list(own));
    (types.object_level(types.list(shape)) == level).then_some(level)
}

/// Whether each pair of region arguments is one region that a binder
/// within `depth` levels binds, or two that none does.
fn same_bound<'a>(mut pairs: impl Iterator<Item = (&'a u32, &'a u32)>, depth: u32) -> bool {
    let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
    pairs.all(|(&x, &y)| {
        let (x, y) = (Region::from_raw(x), Region::from_raw(y));
        inner(x) == inner(y) && (!inner(x) || x == y)
    })
}

/// Whether canonical `b` has canonical `a`'s binder identities at
/// `depth` binders of function pointers and objects (free regions may
/// differ).
fn same_binders_canon(
    types: &super::ty::Types,
    a: TyId,
    b: TyId,
    depth: u32,
    budget: &mut u32,
) -> bool {
    let mut stack = Short::<_, 16>::of(&[(a, b, depth)], (a, b, depth));
    while let Some((a, b, depth)) = stack.pop() {
        if (a == b && depth == 0) || (!types.has_regions(a) && !types.has_regions(b)) {
            continue;
        }
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        let same = |x: Region, y: Region| inner(x) == inner(y) && (!inner(x) || x == y);
        match (types.kind(a), types.kind(b)) {
            (
                TyKind::Reference {
                    region, referent, ..
                },
                TyKind::Reference {
                    region: r,
                    referent: t,
                    ..
                },
            ) => {
                if !same(region, r) {
                    return false;
                }
                stack.push((referent, t, depth));
            }
            (
                TyKind::Function { params, result, .. },
                TyKind::Function {
                    params: p,
                    result: r,
                    ..
                },
            ) => {
                stack.extend(
                    types
                        .list(params)
                        .iter()
                        .zip(types.list(p))
                        .map(|(&x, &y)| (x, y, depth + 1)),
                );
                stack.push((result, r, depth + 1));
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (
                TyKind::Adt { args, targs, .. },
                TyKind::Adt {
                    args: a2,
                    targs: t2,
                    ..
                },
            ) => {
                if !same_bound(types.list(args).iter().zip(types.list(a2)), depth) {
                    return false;
                }
                stack.extend(
                    types
                        .list(targs)
                        .iter()
                        .zip(types.list(t2))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            (TyKind::Array { elem, .. }, TyKind::Array { elem: e, .. })
            | (TyKind::ArrayN { elem, .. }, TyKind::ArrayN { elem: e, .. })
            | (TyKind::Slice(elem), TyKind::Slice(e))
            | (TyKind::Pointer { pointee: elem, .. }, TyKind::Pointer { pointee: e, .. }) => {
                stack.push((elem, e, depth))
            }
            (
                TyKind::Dynamic { args, targs, .. },
                TyKind::Dynamic {
                    shape,
                    args: a2,
                    targs: t2,
                    ..
                },
            ) => {
                let Some(level) = object_levels(types, a, shape) else {
                    return false;
                };
                let depth = depth + level;
                if !same_bound(types.list(args).iter().zip(types.list(a2)), depth) {
                    return false;
                }
                stack.extend(
                    types
                        .list(targs)
                        .iter()
                        .zip(types.list(t2))
                        .map(|(&x, &y)| (x, y, depth)),
                );
            }
            _ => {}
        }
    }
    true
}

/// Memo of the traits visible from each scope.
pub type ScopeTraits = FxMap<u32, std::rc::Rc<ScopeSet>>;

/// The traits visible from a scope, in the order they become visible
/// (its own after its parents'), with each one's position.
#[derive(Default)]
pub struct ScopeSet {
    pub list: Vec<u32>,
    pub pos: FxMap<u32, u32>,
}

impl ScopeSet {
    /// Adds `t` unless present.
    pub fn add(&mut self, t: u32) {
        if let std::collections::hash_map::Entry::Vacant(e) = self.pos.entry(t) {
            e.insert(self.list.len() as u32);
            self.list.push(t);
        }
    }
}

/// Whether `ty` holds a projection whose arguments name a closure type.
fn projects_closure(types: &super::ty::Types, ty: TyId) -> bool {
    if !types.has_projections(ty) {
        return false;
    }
    let mut stack = Short::<_, 16>::of(&[(ty, false)], (ty, false));
    while let Some((t, under)) = stack.pop() {
        match types.kind(t) {
            TyKind::Closure { .. } if under => return true,
            TyKind::Projection { targs, .. } => {
                stack.extend(types.list(targs).iter().map(|&a| (a, true)))
            }
            TyKind::Adt { targs, .. } => {
                stack.extend(types.list(targs).iter().map(|&a| (a, under)))
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&a| (a, under))),
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Array { elem: e, .. }
            | TyKind::ArrayN { elem: e, .. }
            | TyKind::Slice(e) => stack.push((e, under)),
            _ => {}
        }
    }
    false
}
