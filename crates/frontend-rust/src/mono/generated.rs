//! Generated bodies' instances (PA43): the state machines of async
//! blocks and functions, `gen` blocks and `#[coroutine]` closures.
//!
//! No call names a generated body: its protocol's member does (`Future`'s
//! `poll`, `Iterator`'s `next`, `Coroutine`'s `resume`), selected where
//! `Self` is the body's type, directly or in an object's table. That use
//! demands the body's instance, as does the value's construction, so the
//! frame of every constructed body is known whether or not anything
//! resumes it ([`crate::frames`]). Each body is lowered only as instances,
//! one per erased type.

use super::{Frame, Mono, Walk};
use crate::bodies::Bodies;
use crate::lower::LResult;
use crate::types::Typed;
use crate::types::ty::{TyId, TyKind};

impl Walk<'_> {
    /// The generated body type that trait member `def` of function item
    /// `item` resumes, if it is the member its protocol is resumed by.
    pub(super) fn resumed_body(&self, def: u32, item: TyId) -> Option<TyId> {
        let types = &self.typed.types;
        let TyKind::FnItem { targs, .. } = types.kind(item) else {
            return None;
        };
        let &subject = types.list(targs).first()?;
        let protocol = self.typed.suspension.resumes(types.generated(subject)?)?;
        (protocol.member == def).then_some(subject)
    }

    /// The instance of generated body type `ty`, demanded by value `v`
    /// (one per type: [`Walk::closure_instance`]'s unsplit key).
    pub(super) fn generated_instance(
        &mut self,
        v: Option<usize>,
        ty: TyId,
    ) -> LResult<(u32, Option<Frame>)> {
        let TyKind::Closure { id, .. } = self.typed.types.kind(ty) else {
            unreachable!("a generated body's type");
        };
        self.closure_instance(v, id, ty, false)
    }
}

impl Mono {
    /// Takes `typed`'s layouts, laid out again since the walk, for the
    /// strides of the slices its drop glue calls destroy.
    pub fn rebase(&mut self, typed: &Typed, b: &Bodies) {
        for (&v, (_, stride)) in &mut self.slice_glue {
            let TyKind::FnItem { targs, .. } = typed.types.kind(b.values[v as usize].ty) else {
                continue;
            };
            if let Some(&t) = typed.types.list(targs).first()
                && let TyKind::Slice(elem) =
                    typed.types.kind(typed.types.find_erased(t).unwrap_or(t))
            {
                *stride = typed.layouts.get(elem).size;
            }
        }
    }
}
