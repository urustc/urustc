//! The trait arguments of a call that a bound gives.
//!
//! A method picked by a where clause has the clause's trait arguments
//! (rustc's `WhereClausePick`), and a path's obligation takes them from the
//! one assumption it meets before any argument is checked
//! (`check_argument_types`). So `runner.apply(|x| x + 1)` for `A:
//! Apply<fn(u8) -> u8>` coerces the closure to the bound's type, and a
//! closure that captures differs from it itself (PA24
//! `bound-inputs/capture`).
//!
//! The course's rule for what a mismatch blames ([`Body::bound_input`]):
//! an input to which a value may be coerced, a reference or pointer, is as
//! a written one, and so is any that an associated type's bound gives; an
//! argument of another type than a parameter's bound names leaves the call's
//! obligation unmet (PA19 `trait-bounds/trait-call-wrong-type`), as does
//! one of a quantified bound whose input is still an associated type (PA21
//! `projected-supertrait-inputs/missing`), or an associated type's bound
//! where the method's result is an associated type of the trait, which the
//! course then finds unproved (PA20 `pending-joins/wrong-rhs`).

use super::body::Body;
use super::infer::{T, View};
use super::quantified::ref_has_local;
use super::traits::TraitRef;
use super::ty::{TyId, TyKind, Types};
use super::{TResult, solve::Goal};

/// Where an open trait argument is named.
enum Named {
    /// By where-clause pick `pinned[.0]`.
    Pick(usize),
    /// By a pending goal.
    Goal(Goal),
}

/// What an assumption's input is to an argument.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    /// The type it must have, as a written one.
    Written,
    /// A type parts of it coerce to, the whole failing at the call.
    Parts,
    /// One it is only compared with.
    Compared,
}

impl Body<'_, '_> {
    /// Gives the open arguments of `member`'s trait (a trait's method and
    /// its instantiated callee) the types its one assumption has there,
    /// where an argument's check depends on them. `formal` is the input
    /// the next argument is checked against.
    pub(super) fn bound_inputs(&mut self, member: Option<(u32, T)>, formal: T) -> TResult<()> {
        let Some((method, callee)) = member else {
            return Ok(());
        };
        if formal.as_canon().is_some()
            || self.pinned.is_empty() && self.goals.is_empty()
            || self.env().is_empty()
        {
            return Ok(());
        }
        let View::FnItem(_, _, targs) = self.view(callee) else {
            return Ok(());
        };
        for at in 1..self.cx.trait_param_count(method) {
            let param = self.inf.child(targs, &self.cx.out.types, at);
            if let View::Var(var) = self.view(param)
                && self.open(param)
            {
                self.bound_input(method, (var, param), at)?;
            }
        }
        Ok(())
    }

    /// Gives open trait argument `param` (variable `var`), the `at`th of
    /// `method`'s trait, what the one assumption of its trait has there.
    fn bound_input(&mut self, method: u32, (var, param): (u32, T), at: usize) -> TResult<()> {
        let Some((named, assumed)) = self.sole_assumption(param, at) else {
            return Ok(());
        };
        let input = self.assumed_input(method, &assumed, at);
        if input == Input::Compared {
            return Ok(());
        }
        match named {
            Named::Pick(at) => {
                let (node, targs, _) = self.pinned[at].clone();
                self.take_pin(node, &targs, assumed.targs);
            }
            Named::Goal(goal) => {
                if self.implemented_input(&goal, &assumed) {
                    return Ok(());
                }
                self.argument_target(param)?;
            }
        }
        if input == Input::Written {
            self.inf.own_type(var);
        }
        Ok(())
    }

    /// The one assumption that a pick, or the newest goal of the call whose
    /// subject is known, meets with open variable `param` as its `at`th
    /// argument.
    fn sole_assumption(&mut self, param: T, at: usize) -> Option<(Named, TraitRef)> {
        let var = self.inf.shallow(param);
        let env = self.env();
        for pick in 0..self.pinned.len() {
            let (_, targs, assume) = &self.pinned[pick];
            let (targ, assume) = (targs.get(at).copied(), *assume as usize);
            if targ.is_some_and(|t| self.inf.shallow(t) == var) {
                return Some((Named::Pick(pick), env[assume]));
            }
        }
        for k in (0..self.goals.len()).rev() {
            let goal = &self.goals[k];
            if goal.serial < self.arg_mark {
                break;
            }
            let targ = goal.targs.get(at).copied();
            if targ.is_none_or(|t| self.inf.shallow(t) != var) {
                continue;
            }
            let goal = goal.clone();
            if matches!(self.view(goal.targs[0]), View::Var(_)) {
                continue;
            }
            let [only] = self.env_matches(&env, goal.def, &goal.targs)[..] else {
                return None;
            };
            return Some((Named::Goal(goal), env[only]));
        }
        None
    }

    /// Whether an implementation's header has what `assumed` gives `goal`
    /// too: which of them the goal meets waits for the argument (PA20
    /// `premise-precedence/operand-mismatch`).
    fn implemented_input(&mut self, goal: &Goal, assumed: &TraitRef) -> bool {
        let candidates = self.goal_candidates(goal.def, Some(goal.targs[0]));
        self.inf.probe();
        self.unify_list(assumed.targs, &goal.targs);
        let met = candidates
            .into_iter()
            .any(|imp| self.match_impl(imp, &goal.targs).is_some());
        self.inf.rollback();
        met
    }

    /// Whether function `def` declares an associated type as its result.
    fn returns_alias(&self, def: u32) -> bool {
        let types = &self.cx.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(self.cx.out.def_ty[def as usize]) else {
            return false;
        };
        matches!(types.kind(sig), TyKind::Function { result, .. }
            if matches!(types.kind(result), TyKind::Projection { .. }))
    }

    /// What the `at`th trait argument of assumption `a` is to an argument
    /// of a call of `method` that takes it.
    fn assumed_input(&self, method: u32, a: &TraitRef, at: usize) -> Input {
        let types = &self.cx.out.types;
        let targs = types.list(a.targs);
        let (subject, input) = (targs[0], targs[at]);
        let quantified = ref_has_local(types, a);
        let alias = |t: TyId| matches!(types.kind(t), TyKind::Projection { .. });
        let written = match types.kind(input) {
            TyKind::Reference { .. } | TyKind::Pointer { .. } | TyKind::Function { .. } => {
                !quantified || !alias(subject) && !types.has_projections(input)
            }
            _ if quantified => false,
            _ if alias(subject) => !self.returns_alias(method),
            _ => alias(input),
        };
        match written {
            true => Input::Written,
            false if !quantified && has_pointer(types, input) => Input::Parts,
            false => Input::Compared,
        }
    }
}

/// Whether a reference or pointer is a part of values of type `ty`, by
/// its structure.
fn has_pointer(types: &Types, ty: TyId) -> bool {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Reference { .. } | TyKind::Pointer { .. } | TyKind::Function { .. } => {
                return true;
            }
            TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => {
                stack.extend_from_slice(types.list(list));
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            _ => {}
        }
    }
    false
}
