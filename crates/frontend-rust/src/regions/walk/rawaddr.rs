//! A raw address operator's value (PA22): `&raw const place` or `&raw
//! mut place` is a raw pointer to the place's type, embedded lifetimes
//! included (`&raw const x` for `x: &'a u8` is a `*const &'a u8`). The
//! pointer keeps no loan, so the operator has no borrow region: the
//! place is only accessed where the address is formed
//! ([`crate::loans`]). An extending one still extends the temporary that
//! owns its place (rustc's `record_rvalue_scope_if_borrow_expr`:
//! `let p = &raw const *Box::new(1);`).

use super::{NEVER, Place, Val, Walk};
use crate::syntax::NodeId;
use crate::types::ty::TyKind;

impl Walk<'_, '_> {
    /// `operand`'s raw address at `node`; `ext` in an extending context.
    pub(super) fn raw_borrow(
        &mut self,
        node: NodeId,
        operand: NodeId,
        mutable: bool,
        ext: bool,
    ) -> Val {
        self.extending = ext;
        self.ext_place = ext;
        let v = self.eval(operand, None);
        if v.ty == NEVER {
            self.reachable = false;
        }
        if let Some(n) = self.note(node) {
            n.or_extended(ext);
        }
        let ty = self.rx.rt.t.intern(TyKind::Pointer {
            mutable,
            pointee: v.ty,
        });
        Val {
            ty,
            place: Place::Local,
        }
    }
}
