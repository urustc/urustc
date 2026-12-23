//! Calls of a value whose type has its own callable impl (PA32): core's
//! `array::try_map` passes `&mut Drain` to `try_from_fn` as its
//! generator, whose call is `const impl FnMut<(usize,)> for &mut
//! Drain<..>`'s `call_mut`.
//!
//! A callable bound's call borrows its callee (the body's callable
//! receiver): a mutable borrow calls `FnMut::call_mut`, a shared one
//! `Fn::call`, a moved callee `FnOnce::call_once`, each selected on the
//! borrowed type with the call's arguments as one tuple (the rust-call
//! convention). The lowering passes the callee value, then that tuple.

use super::{Frame, UNRESOLVED_MEMBER, Walk};
use crate::bodies::Rvalue;
use crate::lower::LResult;
use crate::names::NONE;
use crate::types::traits::Lang;
use crate::types::ty::TyKind;

impl Walk<'_> {
    /// The impl member that call `call` of callee value `v` (both crate
    /// value indices) selects, recorded for the lowering, and the body
    /// to walk first.
    pub(super) fn impl_call(&mut self, call: usize, v: usize) -> LResult<Option<Frame>> {
        let Rvalue::Call { signature, .. } = self.b.values[call].rvalue else {
            return Ok(None);
        };
        let value = self.b.values[v];
        let (subject, (lang, name)) = match (value.rvalue, self.typed.types.kind(value.ty)) {
            (
                Rvalue::Borrow(_),
                TyKind::Reference {
                    referent,
                    mutable: true,
                    ..
                },
            ) => (referent, (Lang::FnMut, "call_mut")),
            (Rvalue::Borrow(_), TyKind::Reference { referent, .. }) => {
                (referent, (Lang::Fn, "call"))
            }
            (Rvalue::Borrow(_), _) => return Ok(None),
            _ => (value.ty, (Lang::FnOnce, "call_once")),
        };
        let TyKind::Function { params, .. } = self.typed.types.kind(signature) else {
            return Ok(None);
        };
        let traits = &self.typed.traits;
        let member = (traits.lang_trait(lang).zip(self.k.names.find(name)))
            .and_then(|(t, name)| traits.member_named.get(&(t, name.0)).copied());
        let Some(member) = member else {
            return Ok(None);
        };
        let params = self.typed.types.list(params).to_vec();
        let tuple = self.typed.types.tuple(&params);
        let tuple = self.typed.types.erase_regions(tuple);
        let subject = self.typed.types.erase_regions(subject);
        let (target, frame) = self.member_target(member, &[subject, tuple])?;
        if target == NONE {
            return Err(self.def_error(member, UNRESOLVED_MEMBER));
        }
        self.out.impl_calls.insert(v as u32, (target, tuple));
        Ok(frame)
    }
}
