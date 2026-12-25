//! Open goals that repeat while their own candidates are evaluated.
//!
//! An implementation whose condition is its trait again over a type its
//! header leaves open (`impl<'a, A> Neg for &'a Buffer<A> where &'a A:
//! Neg` for `&_: Neg`) asks the same question at every level, once per
//! such implementation: the search doubles with each level up to the
//! depth limit. Like rustc's, which compares the goals of its stack with
//! their variables renumbered, evaluation leaves a nested open goal that
//! repeats an active one undecided. (A closed goal's repetition is an
//! inductive cycle, [`Body::active`].)
//!
//! The active open goals' shapes lie in one arena, pushed and popped with
//! the evaluation: a goal's cost is its own size and a comparison with
//! the active goals of its trait.

use super::TResult;
use super::body::Body;
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::traits::TraitRef;
use super::ty::{Subst, TyId, TyKind, Types};
use crate::names::FxMap;
use crate::short::Short;

/// The active nested open goals, outermost first.
#[derive(Default)]
pub(super) struct OpenGoals {
    /// Each goal's trait and where its shape starts in `shapes`.
    goals: Vec<(u32, u32)>,
    /// Shapes, a head before its children: its count of children where
    /// that varies, its tag and what tells it from another of the tag; a
    /// variable's kind and its number by first occurrence.
    shapes: Vec<u32>,
    /// The numbers of the shape being written.
    numbers: FxMap<u32, u32>,
}

impl OpenGoals {
    /// Drops the innermost goal.
    pub(super) fn pop(&mut self) {
        if let Some((_, start)) = self.goals.pop() {
            self.shapes.truncate(start as usize);
        }
    }
}

impl Body<'_, '_> {
    /// Makes the open goal of trait `def` over `targs` active, to be
    /// dropped with [`OpenGoals::pop`]; `false` (and nothing to drop) if
    /// it repeats an active one.
    pub(super) fn enter_open_goal(&mut self, def: u32, targs: &[T]) -> bool {
        let start = self.open_goals.shapes.len();
        self.open_goals.numbers.clear();
        for &t in targs {
            self.push_shape(t);
        }
        let goals = &self.open_goals;
        let shape = &goals.shapes[start..];
        let ends = goals.goals.iter().skip(1).map(|g| g.1 as usize);
        let mut active = goals.goals.iter().zip(ends.chain([start]));
        let repeats =
            active.any(|(&(d, from), to)| d == def && goals.shapes[from as usize..to] == *shape);
        match repeats {
            true => self.open_goals.shapes.truncate(start),
            false => self.open_goals.goals.push((def, start as u32)),
        }
        !repeats
    }

    /// Appends the shape of `t`.
    fn push_shape(&mut self, t: T) {
        let types = &self.cx.out.types;
        let out = &mut self.open_goals;
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            if let Some(c) = t.as_canon() {
                out.shapes.extend([0, c]);
                continue;
            }
            let view = self.inf.view(t, types);
            if let View::Tuple(c)
            | View::Adt(_, c)
            | View::FnItem(_, _, c)
            | View::Function { params: c, .. } = view
            {
                let count = self.inf.child_count(c, types);
                out.shapes.push(count as u32);
                stack.extend((0..count).map(|at| self.inf.child(c, types, at)));
            }
            match view {
                View::Var(var) => {
                    let kind = match self.inf.var_kind(var) {
                        VarKind::General => 1,
                        VarKind::Int => 2,
                        VarKind::Float => 3,
                    };
                    let next = out.numbers.len() as u32;
                    let number = *out.numbers.entry(var).or_insert(next);
                    out.shapes.extend([kind, number]);
                }
                View::Tuple(_) => out.shapes.push(4),
                View::Adt(def, _) => out.shapes.extend([5, def]),
                View::FnItem(def, ..) => out.shapes.extend([6, def]),
                View::Function {
                    is_unsafe,
                    c_abi,
                    result,
                    ..
                } => {
                    out.shapes.extend([7, u32::from(is_unsafe), c_abi as u32]);
                    stack.push(result);
                }
                View::Array(e, len) => {
                    out.shapes.extend([8, len as u32, (len >> 32) as u32]);
                    stack.push(e);
                }
                View::ArrayN(e, n) => {
                    out.shapes.push(9);
                    stack.extend([n, e]);
                }
                View::Slice(e) => {
                    out.shapes.push(10);
                    stack.push(e);
                }
                View::Pointer(mutable, e) => {
                    out.shapes.extend([11, u32::from(mutable)]);
                    stack.push(e);
                }
                View::Reference(mutable, _, e) => {
                    out.shapes.extend([12, u32::from(mutable)]);
                    stack.push(e);
                }
                View::Pattern(e, pattern) => {
                    out.shapes.extend([13, pattern]);
                    stack.push(e);
                }
                View::Len(n) => out.shapes.extend([14, n as u32, (n >> 32) as u32]),
                // A local object or opaque application is only itself.
                View::Rigid | View::Never | View::Prim | View::Closure(_) => {
                    out.shapes.extend([15, t.0]);
                }
            }
        }
    }

    /// Condition `p`'s arguments under `vars` with its projections
    /// normalized under `env`, when it names any and every projection that
    /// remains is a rigid one `env` assumes (e.g. `pin-project-lite`'s
    /// `PinnedFieldsOf<__Origin<'_, Ordered<F>, Vec<F::Output>>>: Unpin`,
    /// which normalizes the outer projection while keeping rigid
    /// `F::Output`).
    pub(super) fn closed_condition(
        &mut self,
        p: TraitRef,
        vars: &[T],
        env: &[TraitRef],
    ) -> Option<Vec<T>> {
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
            let before = std::mem::replace(&mut self.cx.out.normalize_overflow, false);
            let t = self.cx.normalize_assuming(t, env);
            let overflow = std::mem::replace(&mut self.cx.out.normalize_overflow, before);
            if overflow || projects_closure(&self.cx.out.types, t) {
                return None;
            }
            if self.cx.out.types.has_projections(t) && !self.rigid_projections(t, env) {
                return None;
            }
            goal.push(T::canon(t));
        }
        Some(goal)
    }

    /// Whether every projection reachable in `ty` is a rigid projection
    /// whose trait application is assumed in `env` (or by an opaque's
    /// bounds): each distinct `TyId` is visited once.
    fn rigid_projections(&mut self, ty: TyId, env: &[TraitRef]) -> bool {
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.cx.out.types;
            if !types.has_projections(t) || seen.insert(t, ()).is_some() {
                continue;
            }
            if let TyKind::Projection { owner, targs, .. } = types.kind(t) {
                let items = types.list(targs);
                let assumed = env.iter().any(|a| {
                    a.def == owner && {
                        let given = types.list(a.targs);
                        given.len() == items.len()
                            && given
                                .iter()
                                .zip(items)
                                .all(|(&x, &y)| super::assoc::same_erased(types, x, y))
                    }
                });
                let first = items.first().copied();
                if !assumed && !first.is_some_and(|s| self.cx.out.opaque_bounds_name(s, owner)) {
                    return false;
                }
            }
            self.cx.out.types.parts(t, &mut stack);
        }
        true
    }

    /// Re-evaluates condition `def` over `goal` after settling the pending
    /// projections pushed since `pending` in a scratch probe: handles
    /// conditions with open inference variables whose projection already
    /// normalizes through a known head (`impl<R: DerefMut> TryRng for R
    /// where R::Target: TryRng` on `Vec<{integer}>`, where `Target`
    /// normalizes to `[{integer}]` and fails `TryRng`).
    pub(super) fn open_condition(
        &mut self,
        def: u32,
        goal: &[T],
        pending: usize,
        depth: u32,
        fresh: bool,
    ) -> TResult<Outcome> {
        let saved_overflow = self.equality_overflow;
        self.inf.probe();
        let met = self.projections_meet(pending);
        let overflowed = self.equality_overflow && !saved_overflow;
        self.equality_overflow = saved_overflow;
        let outcome = if overflowed {
            Ok(Outcome::Ambiguous)
        } else if !met {
            Ok(Outcome::Failed)
        } else if (pending..self.inf.projections.len()).any(|i| self.inf.projections[i].done) {
            self.autos.fresh = fresh;
            self.select_goal(def, goal, depth, None)
        } else {
            Ok(Outcome::Ambiguous)
        };
        self.inf.rollback();
        outcome
    }

    /// Whether `t` is an open variable whose equivalence class contains any
    /// pending GAT projection whose declared item bounds may decide goals
    /// over `t`.
    pub(super) fn has_pending_family_projection(&mut self, t: T) -> bool {
        let mut ats: Short<usize, 4> = Short::new(0);
        self.inf.pending_projections_of(t, &mut ats);
        ats.iter().any(|&at| {
            let def = self.inf.projections[at].def;
            self.cx.out.types.family_counts(def).1 > 0
        })
    }

    /// Whether a non-`Self` argument of `targs` is still an unnormalized
    /// pending projection whose inputs have open variables, and the matching
    /// assumption's argument `env_targs` at that slot is not a rigid
    /// projection of the same family (which [`Body::rigid_family_inputs`]
    /// uses to infer family arguments). Inspects every pending projection in
    /// the argument's equivalence class via the per-class index.
    pub(super) fn awaits_pending_projection_arg(
        &mut self,
        env_targs: super::ty::List,
        targs: &[T],
    ) -> bool {
        if targs.len() < 2 {
            return false;
        }
        let mut ats: Short<usize, 4> = Short::new(0);
        for (k, &arg) in targs.iter().enumerate().skip(1) {
            if !matches!(self.view(arg), View::Var(_)) {
                continue;
            }
            self.inf.pending_projections_of(arg, &mut ats);
            if ats.is_empty() {
                continue;
            }
            for &at in ats.iter() {
                let n = self.inf.projections[at].targs.len();
                let open = (0..n).any(|j| {
                    let t = self.inf.projections[at].targs[j];
                    self.has_vars(t)
                });
                if !open {
                    continue;
                }
                let pdef = self.inf.projections[at].def;
                let same_family = self
                    .cx
                    .out
                    .types
                    .list(env_targs)
                    .get(k)
                    .copied()
                    .is_some_and(|a| {
                        matches!(self.cx.out.types.kind(a), TyKind::Projection { def, .. }
                            if def == pdef && self.cx.out.types.family_counts(def).1 > 0)
                    });
                if !same_family {
                    return true;
                }
            }
        }
        false
    }

    /// Evaluates whether a pending rigid GAT projection in `targs[0]`'s
    /// equivalence class satisfies `trait_def` over `targs` via a unique
    /// applicable witness: examines every pending family projection in the
    /// class (independent of discovery order), probes bound arguments,
    /// parent trait obligation, and item-specific where-clauses / built-in
    /// bounds together in one rollback scope, stays [`Outcome::Ambiguous`]
    /// while any obligation remains unresolved or multiple witnesses apply,
    /// and verifies the final commit.
    pub(super) fn pending_alias_bound_outcome(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
    ) -> TResult<Outcome> {
        let mut ats: Short<usize, 4> = Short::new(0);
        self.inf.pending_projections_of(targs[0], &mut ats);
        if ats.is_empty() {
            return Ok(Outcome::Ambiguous);
        }
        let mut witness: Option<(Vec<T>, Vec<TyId>, Outcome)> = None;
        for &at in ats.iter() {
            let (def, owner, p_targs) = {
                let p = &self.inf.projections[at];
                (p.def, p.owner, p.targs.clone())
            };
            let (_, own) = self.cx.out.types.family_counts(def);
            if own == 0 {
                continue;
            }
            let parts = p_targs.len().saturating_sub(own);
            if parts == 0 {
                continue;
            }
            let parent_targs: Vec<T> = p_targs[..parts]
                .iter()
                .map(|&t| self.inf.shallow(t))
                .collect();
            let Some(first_parent) = parent_targs.first().and_then(|t| t.as_canon()) else {
                continue;
            };
            if !matches!(
                self.cx.out.types.kind(first_parent),
                TyKind::Param { .. } | TyKind::Projection { .. }
            ) || parent_targs.iter().any(|t| t.as_canon().is_none())
            {
                continue;
            }
            let Some(&t_idx) = self.cx.out.traits.of_def.get(&owner) else {
                continue;
            };
            let self_term = self.cx.out.traits.decls[t_idx as usize].self_term;
            let mut bounds: Vec<TraitRef> = Vec::new();
            let mut item_preds: Vec<TraitRef> = Vec::new();
            for pred in self.cx.out.traits.preds_of(def) {
                let r = pred.tref;
                let on_self_assoc = self.cx.out.types.list(r.targs).first().is_some_and(|&x| {
                    matches!(
                        self.cx.out.types.kind(x),
                        TyKind::Projection { def: d, targs: of, .. }
                            if d == def
                                && self.cx.out.types.list(of).first() == Some(&self_term)
                    )
                });
                if on_self_assoc {
                    bounds.push(r);
                } else {
                    item_preds.push(r);
                }
            }
            if bounds.is_empty() {
                continue;
            }
            self.cx.out.close_applied(&mut bounds);
            for b in bounds {
                if b.def != trait_def {
                    continue;
                }
                let items: Vec<TyId> = self.cx.out.types.list(b.targs).to_vec();
                if items.len() != targs.len() {
                    continue;
                }
                // Probe arguments, parent trait, and item-specific where-clauses
                // and built-in bounds together in one rollback scope.
                self.inf.probe();
                let outcome = self.probe_pending_alias_witness(
                    (def, owner),
                    &parent_targs,
                    &p_targs,
                    &items,
                    &item_preds,
                    targs,
                    depth,
                );
                self.inf.rollback();
                let outcome = outcome?;
                if outcome == Outcome::Failed {
                    continue;
                }
                if witness.is_some() {
                    return Ok(Outcome::Ambiguous);
                }
                witness = Some((p_targs.clone(), items, outcome));
            }
        }
        let Some((p_targs, items, Outcome::Proved)) = witness else {
            return Ok(Outcome::Ambiguous);
        };
        if !self.inf.probing() {
            self.inf.probe();
            let ok = items[1..].iter().zip(&targs[1..]).all(|(&tpl, &goal)| {
                let inst = self.inf.instantiate(&mut self.cx.out.types, tpl, &p_targs);
                self.inf.unify(inst, goal, &self.cx.out.types).is_ok()
            });
            self.inf.rollback();
            if !ok {
                return Ok(Outcome::Ambiguous);
            }
            for (&tpl, &goal) in items[1..].iter().zip(&targs[1..]) {
                let inst = self.inf.instantiate(&mut self.cx.out.types, tpl, &p_targs);
                if self.inf.unify(inst, goal, &self.cx.out.types).is_err() {
                    return Ok(Outcome::Ambiguous);
                }
            }
        }
        Ok(Outcome::Proved)
    }

    /// Probes one candidate `(def, owner)` witness inside an already-open
    /// probe: unifies the bound's non-`Self` arguments, checks the parent
    /// trait goal, checks every item-specific trait predicate of `def`, and
    /// checks `def`'s built-in parameter/composite bounds.
    #[allow(clippy::too_many_arguments)]
    fn probe_pending_alias_witness(
        &mut self,
        (def, owner): (u32, u32),
        parent_targs: &[T],
        p_targs: &[T],
        items: &[TyId],
        item_preds: &[TraitRef],
        targs: &[T],
        depth: u32,
    ) -> TResult<Outcome> {
        for (&tpl, &goal) in items[1..].iter().zip(&targs[1..]) {
            let inst = self.inf.instantiate(&mut self.cx.out.types, tpl, p_targs);
            if self.inf.unify(inst, goal, &self.cx.out.types).is_err() {
                return Ok(Outcome::Failed);
            }
        }
        let mut combined = self.select_goal(owner, parent_targs, depth + 1, None)?;
        if combined == Outcome::Failed {
            return Ok(Outcome::Failed);
        }
        for &pred in item_preds {
            if self.cx.out.traits.is_equality(pred.def) {
                let eq_items: Vec<TyId> = self.cx.out.types.list(pred.targs).to_vec();
                let Some((&val, inputs)) = eq_items.split_last() else {
                    continue;
                };
                let inst_val = self.inf.instantiate(&mut self.cx.out.types, val, p_targs);
                let mut proj_targs = Vec::with_capacity(inputs.len());
                for &in_ty in inputs {
                    proj_targs.push(self.inf.instantiate(&mut self.cx.out.types, in_ty, p_targs));
                }
                let Some(&assoc_owner_idx) = self.cx.out.traits.assoc_of.get(&pred.def) else {
                    combined = combined.and(Outcome::Ambiguous);
                    continue;
                };
                let assoc_owner = self.cx.out.traits.decls[assoc_owner_idx as usize].def;
                let pending = self.inf.projections.len();
                let var = self.inf.new_var(super::infer::VarKind::General);
                self.inf.push_projection(super::infer::Projection {
                    var,
                    def: pred.def,
                    owner: assoc_owner,
                    args: pred.args,
                    targs: proj_targs,
                    node: crate::names::NONE,
                    site: crate::names::NONE,
                    origin: crate::names::NONE,
                    brought: crate::names::NONE,
                    bound: crate::names::NONE,
                    use_at: crate::names::NONE,
                    goal_at: crate::names::NONE,
                    equality: true,
                    condition: true,
                    given: false,
                    quantified: false,
                    equated: false,
                    value: crate::names::NONE,
                    binder: 0,
                    pointers: 0,
                    scope: 0,
                    placed: 0,
                    depth: 0,
                    done: false,
                    mapped: false,
                });
                if self.inf.unify(var, inst_val, &self.cx.out.types).is_err()
                    || !self.projections_meet(pending)
                {
                    return Ok(Outcome::Failed);
                }
                if !self.inf.projections[pending].done {
                    combined = combined.and(Outcome::Ambiguous);
                }
                continue;
            }
            let pred_items: Vec<TyId> = self.cx.out.types.list(pred.targs).to_vec();
            let goal: Vec<T> = pred_items
                .into_iter()
                .map(|ty| self.inf.instantiate(&mut self.cx.out.types, ty, p_targs))
                .collect();
            let out = self.select_goal(pred.def, &goal, depth + 1, None)?;
            combined = combined.and(out);
            if combined == Outcome::Failed {
                return Ok(Outcome::Failed);
            }
        }
        let builtins = self.builtin_conditions(def, p_targs);
        Ok(combined.and(builtins))
    }

    /// Whether coercion source `from` is an aggregate with an open
    /// argument where known target `to`, of the same definition, has an
    /// unsized or `CoerceUnsized`-coercible one: pending goals decide it
    /// first, so a `CoerceUnsized` source keeps its own pointee (alloc's
    /// `NonNull::from(&inner)` for `NonNull<ArcInner<[u8]>>`, or
    /// `tokio-util`'s `Pin::from(boxed)` for `Pin<Box<dyn Future>>`).
    pub(super) fn open_unsizing_source(&mut self, from: T, to: T) -> bool {
        if self.has_vars(to) || !self.has_vars(from) {
            return false;
        }
        self.open_unsizing_at(from, to, 0)
    }

    fn open_unsizing_at(&mut self, from: T, to: T, depth: u8) -> bool {
        if depth >= 16 || !self.has_vars(from) {
            return false;
        }
        if let (View::Reference(_, _, x), View::Reference(..)) = (self.view(from), self.view(to)) {
            return matches!(self.view(x), View::Var(var) if self.inf.var_kind(var) == super::infer::VarKind::General);
        }
        let (View::Adt(a, fa), View::Adt(b, ta)) = (self.view(from), self.view(to)) else {
            return false;
        };
        let types = &self.cx.out.types;
        let n = self.inf.child_count(fa, types);
        if a != b || n == 0 || n != self.inf.child_count(ta, types) {
            return false;
        }
        // Check direct unsized tails and whether any argument can possibly
        // require `CoerceUnsized` before demanding `CoerceUnsized` metadata.
        let mut needs_coercible = false;
        for at in 0..n {
            let types = &self.cx.out.types;
            let (x, y) = (self.inf.child(fa, types, at), self.inf.child(ta, types, at));
            if matches!(self.view(x), View::Var(_)) {
                if self.unsized_tail(y) {
                    return true;
                }
                if !needs_coercible && self.has_unsized_target(y, depth + 1) {
                    needs_coercible = true;
                }
            } else if !needs_coercible && self.could_open_unsize(x, y, depth + 1) {
                needs_coercible = true;
            }
        }
        if !needs_coercible || !self.adt_coerces_unsized(to) {
            return false;
        }
        (0..n).any(|at| {
            let types = &self.cx.out.types;
            let (x, y) = (self.inf.child(fa, types, at), self.inf.child(ta, types, at));
            if matches!(self.view(x), View::Var(_)) {
                self.coercible_unsized_target(y, depth + 1)
            } else {
                self.open_unsizing_at(x, y, depth + 1)
            }
        })
    }

    /// Pure structural check (no trait demand) for whether `y` can reach an
    /// unsized tail through reference, pointer or ADT wrappers.
    fn has_unsized_target(&mut self, y: T, depth: u8) -> bool {
        if depth >= 16 {
            return false;
        }
        if self.unsized_tail(y) {
            return true;
        }
        match self.view(y) {
            View::Reference(_, _, inner) | View::Pointer(_, inner) => {
                self.has_unsized_target(inner, depth + 1)
            }
            View::Adt(_, children) => {
                let n = self.inf.child_count(children, &self.cx.out.types);
                (0..n).any(|at| {
                    let child = self.inf.child(children, &self.cx.out.types, at);
                    self.has_unsized_target(child, depth + 1)
                })
            }
            _ => false,
        }
    }

    /// Pure structural check (no trait demand) for whether recursive
    /// [`Self::open_unsizing_at`] could succeed on `(from, to)`.
    fn could_open_unsize(&mut self, from: T, to: T, depth: u8) -> bool {
        if depth >= 16 || !self.has_vars(from) {
            return false;
        }
        if let (View::Reference(_, _, x), View::Reference(..)) = (self.view(from), self.view(to)) {
            return matches!(self.view(x), View::Var(var) if self.inf.var_kind(var) == super::infer::VarKind::General);
        }
        let (View::Adt(a, fa), View::Adt(b, ta)) = (self.view(from), self.view(to)) else {
            return false;
        };
        let types = &self.cx.out.types;
        let n = self.inf.child_count(fa, types);
        if a != b || n == 0 || n != self.inf.child_count(ta, types) {
            return false;
        }
        (0..n).any(|at| {
            let types = &self.cx.out.types;
            let (x, y) = (self.inf.child(fa, types, at), self.inf.child(ta, types, at));
            if matches!(self.view(x), View::Var(_)) {
                self.has_unsized_target(y, depth + 1)
            } else {
                self.could_open_unsize(x, y, depth + 1)
            }
        })
    }

    /// Whether known ADT type `ty` implements `CoerceUnsized` (for example
    /// `Pin`, `Box`, `Arc`, `Rc`, `NonNull`, `UnsafeCell`).
    fn adt_coerces_unsized(&mut self, ty: T) -> bool {
        let Some(cu) = self
            .cx
            .demand_lang_trait(super::traits::Lang::CoerceUnsized, "coerce_unsized")
        else {
            return false;
        };
        let Some(canon) = self.resolve(ty) else {
            return false;
        };
        !self
            .cx
            .out
            .traits
            .candidates(&self.cx.out.types, cu, canon)
            .is_empty()
    }

    /// Whether concrete target `y` is unsized or a pointer/`CoerceUnsized`
    /// wrapper around an unsized target (`Box<dyn Future>`, `&dyn Future`,
    /// `Arc<[u8]>`).
    fn coercible_unsized_target(&mut self, y: T, depth: u8) -> bool {
        if depth >= 16 {
            return false;
        }
        if self.unsized_tail(y) {
            return true;
        }
        match self.view(y) {
            View::Reference(_, _, inner) | View::Pointer(_, inner) => {
                self.coercible_unsized_target(inner, depth + 1)
            }
            View::Adt(_, children) if self.adt_coerces_unsized(y) => {
                let n = self.inf.child_count(children, &self.cx.out.types);
                (0..n).any(|at| {
                    let child = self.inf.child(children, &self.cx.out.types, at);
                    self.coercible_unsized_target(child, depth + 1)
                })
            }
            _ => false,
        }
    }
}

/// Whether `ty` holds a projection whose arguments name a closure type.
pub(super) fn projects_closure(types: &Types, ty: TyId) -> bool {
    if !types.has_projections(ty) {
        return false;
    }
    let mut seen: FxMap<(TyId, bool), ()> = FxMap::default();
    let mut stack = Short::<_, 16>::of(&[(ty, false)], (ty, false));
    while let Some((t, under)) = stack.pop() {
        if seen.insert((t, under), ()).is_some() {
            continue;
        }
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
