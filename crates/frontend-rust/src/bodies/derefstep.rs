//! A dot call's overloaded receiver steps
//! ([`crate::types::Fact::DerefStep`]): before its own dereferences and
//! autoref, the receiver's place is borrowed for each step's `deref`
//! (`deref_mut`) call, whose reference is held in a temporary and
//! dereferenced as the next place (rustc's `Adjust::Deref(Some(
//! overloaded))`, MIR's `*Deref::deref(&place)`).

use super::build::Builder;
use super::{Place, Rvalue};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::ty::{TyId, TyKind};

impl Builder<'_> {
    /// Whether method call `node` has overloaded receiver steps.
    pub(super) fn stepped(&self, node: NodeId) -> bool {
        self.facts(node)
            .iter()
            .any(|(_, f)| matches!(f, Fact::DerefStep { .. }))
    }

    /// Method call `node`'s receiver steps from the receiver's `place`, of
    /// type `ty`: the last step's referent place and type.
    pub(super) fn receiver_steps(
        &mut self,
        node: NodeId,
        mut place: Place,
        mut ty: TyId,
    ) -> (Place, TyId) {
        for &(_, fact) in self.facts(node) {
            let Fact::DerefStep {
                callee,
                signature,
                derefs,
            } = fact
            else {
                continue;
            };
            let (reference, result) = self.step_call(node, (callee, signature, derefs), place, ty);
            let p = self.project(result, reference, node);
            place = if p == NONE {
                reference
            } else {
                Place::Projection(p)
            };
            ty = match self.typed.types.kind(result) {
                TyKind::Reference { referent, .. } => referent,
                _ => result,
            };
        }
        (place, ty)
    }

    /// Node `node`'s reference coercion's steps from the coerced value's
    /// `place`, of reference type `ty`: the last step's reference place
    /// and type.
    pub(super) fn coercion_steps(
        &mut self,
        node: NodeId,
        mut place: Place,
        mut ty: TyId,
    ) -> (Place, TyId) {
        for &(_, fact) in self.facts(node) {
            let Fact::CoerceStep {
                callee,
                signature,
                derefs,
            } = fact
            else {
                continue;
            };
            (place, ty) = self.step_call(node, (callee, signature, derefs), place, ty);
        }
        (place, ty)
    }

    /// One step's call: `place` (of type `ty`) dereferenced `derefs`
    /// times, borrowed as `callee`'s first formal and passed to it; the
    /// temporary holding its reference and the reference's type.
    fn step_call(
        &mut self,
        node: NodeId,
        (callee, signature, derefs): (TyId, TyId, u8),
        mut place: Place,
        mut ty: TyId,
    ) -> (Place, TyId) {
        for _ in 0..derefs {
            let p = self.project(ty, place, node);
            place = if p == NONE {
                place
            } else {
                Place::Projection(p)
            };
            if let TyKind::Reference { referent, .. } = self.typed.types.kind(ty) {
                ty = referent;
            }
        }
        let TyKind::Function { params, result, .. } = self.typed.types.kind(signature) else {
            unreachable!("a step's signature");
        };
        let formal = self.typed.types.list(params)[0];
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            unreachable!("type checking selected a `deref` item");
        };
        let f = self.value(callee, Rvalue::Function(def), node);
        let borrow = self.value(formal, Rvalue::Borrow(place), node);
        let reference = self.call_value(result, signature, f, borrow, node);
        (Place::Temporary(reference), result)
    }
}
