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
