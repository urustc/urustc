//! The reference's diagnostics of a trait goal a source negative impl of
//! a reference refutes (PA31 `unwind-marker-transport/reject-unique`;
//! probes `/tmp/l174/neg2`, any crate, std or `no_core`).
//!
//! A non-auto trait's goal on a reference that a negative impl meets is
//! a conditional negative implementation. An auto trait's goal is walked
//! as its structural proof is, components in order: the first one a
//! negative impl meets decides. A reference's is conditional when a
//! nominal type with type arguments was visited before it or is in its
//! referent (`W<&mut u8>`, `(W<u8>, &mut u8)`, `&mut W<u8>`), else the
//! negative impl refutes positive evidence when its referent names a
//! nominal type (`&mut Shared`, `&mut [Shared]`, `&mut fn(Shared)`);
//! otherwise, or at another negative impl, the goal is simply unproved
//! (`&mut u8`, `*const Shared` under `impl<T> !A for *const T`,
//! `(&mut u8, &mut Shared)`). Library markers (std's `UnwindSafe`) are
//! not source impls: their goals are unproved.
//!
//! The reference reports such a goal as its call's arguments decide it,
//! before the call's later operands (`two(need(&v), true)`); other
//! unproved goals wait for the body's end.

use super::body::Body;
use super::infer::T;
use super::ty::{Subst, TyId, TyKind};
use crate::names::FxMap;

pub const NEGATIVE_EVIDENCE: &str = "negative implementation cannot become positive trait evidence";
pub const SCOPED_DEBT: &str = "conditional negative implementation requires scoped debt payment";

/// Components an auto trait walk visits before it gives up.
const WALK_BUDGET: u32 = 4096;

impl Body<'_, '_> {
    /// The reference's message for the goal of `trait_def` on complete
    /// `self_ty` when a negative impl of a reference refutes it.
    pub(super) fn negative_evidence(
        &mut self,
        trait_def: u32,
        self_ty: TyId,
    ) -> Option<&'static str> {
        if !self.negative_references(trait_def) {
            return None;
        }
        if !self.cx.out.traits.is_auto(trait_def) {
            return (self.negative_match(trait_def, self_ty) == Some(true)).then_some(SCOPED_DEBT);
        }
        let mut stack = vec![self_ty];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut conditional = false;
        let mut budget = WALK_BUDGET;
        while let Some(t) = stack.pop() {
            budget = budget.checked_sub(1)?;
            if seen.insert(t, ()).is_some() {
                continue;
            }
            match self.negative_match(trait_def, t) {
                Some(true) => {
                    let TyKind::Reference { referent, .. } = self.cx.out.types.kind(t) else {
                        return None;
                    };
                    let (nominal, generic) = self.names_nominal(referent);
                    return match () {
                        _ if conditional || generic => Some(SCOPED_DEBT),
                        _ if nominal => Some(NEGATIVE_EVIDENCE),
                        _ => None,
                    };
                }
                Some(false) => return None,
                None => {}
            }
            // A component a positive impl may name is its own goal.
            if super::traits::head_key(&self.cx.out.types, t)
                .is_some_and(|key| self.cx.out.traits.may_have_head(trait_def, key))
            {
                continue;
            }
            let at = stack.len();
            match self.cx.out.types.kind(t) {
                TyKind::Tuple(items) => stack.extend(self.cx.out.types.list(items).iter().copied()),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Adt { def, targs, .. } => {
                    let args: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
                    conditional |= !args.is_empty();
                    let Some(&a) = self.cx.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let a = self.cx.out.records.adts[a as usize];
                    for v in a.first..a.first + a.count {
                        let fields: Vec<TyId> = self
                            .cx
                            .out
                            .records
                            .variant_fields(v)
                            .iter()
                            .map(|f| f.ty)
                            .collect();
                        for f in fields {
                            let f = self.cx.out.types.subst(
                                f,
                                Subst {
                                    regions: None,
                                    types: &args,
                                },
                            );
                            stack.push(f);
                        }
                    }
                }
                _ => {}
            }
            // Components in order: the first is on top.
            stack[at..].reverse();
        }
        None
    }

    /// Whether `trait_def` has a negative impl of a reference.
    fn negative_references(&self, trait_def: u32) -> bool {
        let heads = &self.cx.out.traits.negative_head;
        [0u64, 1].iter().any(|&m| {
            heads
                .get(&(trait_def, 7 | m << 8))
                .is_some_and(|v| !v.is_empty())
        })
    }

    /// Whether a negative impl of `trait_def` meets `t`: `Some(true)` for
    /// a reference's, `Some(false)` for another's.
    fn negative_match(&mut self, trait_def: u32, t: TyId) -> Option<bool> {
        let key = super::traits::head_key(&self.cx.out.types, t)?;
        let impls = self
            .cx
            .out
            .traits
            .negative_head
            .get(&(trait_def, key))?
            .clone();
        let reference = matches!(self.cx.out.types.kind(t), TyKind::Reference { .. });
        for imp in impls {
            self.inf.probe();
            let hit = self.match_impl(imp, &[T::canon(t)]).is_some();
            self.inf.rollback();
            if hit {
                return Some(reference);
            }
        }
        None
    }

    /// Whether `t` names a nominal type, and one with type arguments.
    fn names_nominal(&self, t: TyId) -> (bool, bool) {
        let types = &self.cx.out.types;
        let (mut nominal, mut budget) = (false, WALK_BUDGET);
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
            match types.kind(t) {
                TyKind::Tuple(items) => stack.extend(types.list(items).iter().copied()),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().copied());
                    stack.push(result);
                }
                TyKind::Adt { targs, .. } => {
                    if !types.list(targs).is_empty() {
                        return (true, true);
                    }
                    nominal = true;
                }
                _ => {}
            }
        }
        (nominal, false)
    }

    /// [`Body::negative_evidence`] of failed goal `goal`.
    pub(super) fn negative_goal_message(
        &mut self,
        goal: &super::solve::Goal,
    ) -> Option<&'static str> {
        if self.cx.out.traits.negative.is_empty() || !self.negative_references(goal.def) {
            return None;
        }
        let c = self.complete(*goal.targs.first()?)?;
        self.negative_evidence(goal.def, c)
    }

    /// The reference's eager report of a call's own goals its arguments
    /// decided ([`Body::negative_evidence`]), from serial `mark` on.
    /// (The semantic view checks a body the first pass accepted.)
    pub(super) fn call_negative_evidence(&mut self, mark: u32) -> super::TResult<()> {
        if self.cx.out.traits.negative.is_empty() || self.cx.semantics {
            return Ok(());
        }
        for at in self.goals_since(mark)..self.goals.len() {
            let goal = &self.goals[at];
            if !goal.top() || !self.negative_references(goal.def) {
                continue;
            }
            let (def, node, subject) = (goal.def, goal.node, goal.targs[0]);
            if let Some(c) = self.complete(subject)
                && let Some(message) = self.negative_evidence(def, c)
            {
                return Err(self.error(node, message));
            }
        }
        Ok(())
    }
}
