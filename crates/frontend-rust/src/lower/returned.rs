//! The places calls return (`f().x`, `*f() += 1`, `&mut *f()`).
//!
//! The referent of a reference in memory is reached by loading it. That of
//! a call's result is reached through a pointer slot of its own, which the
//! result is stored in and loaded from once, before anything else is
//! evaluated. The slot is left out where the referent is only borrowed
//! again and that is the reference itself:
//!
//! * as the receiver of an overloaded compound assignment (`*f() += g()`,
//!   `v[i] += g()`): the address is kept across the right-hand side as the
//!   call gave it;
//! * by a second reborrow, where a coercion reborrows `&mut *f()`: the first
//!   one's operand serves. A function's result that is itself the borrow
//!   of an overloaded index (`&mut v[i]`) has a slot for each, as in the
//!   reference (`index-mut/lifetime.rs`).
//!
//! Objects made without the course's listings have no such slots at all.

use super::Lower;
use super::func::Frame;
use crate::bodies::{IMPORTED_FILE, Place, ProjKind, Rvalue, StmtKind, Term};
use crate::syntax::{BinOp, Kind, NodeId};
use crate::types::ty::TyKind;

impl Lower<'_> {
    /// Whether the operand of temporary `t`, a pointer, is the address of
    /// its referent, projection `id`, which the current statement forms.
    pub(super) fn reached_directly(&self, frame: Frame, id: u32, t: u32) -> bool {
        self.rich_lowering() || self.read_value(frame, t) || self.assigned_to(frame, id)
    }

    /// Whether value `v` is a read, through region-only retypings, or the
    /// borrow of the referent of a reference, which is that reference
    /// (`g(&mut *r)`; `student.tests/pa17/reborrowed-values`).
    fn read_value(&self, frame: Frame, mut v: u32) -> bool {
        loop {
            match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Constrain(inner) => v = inner,
                Rvalue::Read(_) => return true,
                Rvalue::Borrow(Place::Projection(p)) => {
                    let proj = self.b.projections[frame.projections + p as usize];
                    return matches!(proj.kind, ProjKind::Deref { .. })
                        && matches!(
                            self.typed.types.kind(self.place_ty(frame, proj.base)),
                            TyKind::Reference { .. }
                        )
                        && !self.element_returned(frame, proj.base);
                }
                _ => return false,
            }
        }
    }

    /// The syntax of the current body's statement `at`, if it has any here.
    fn syntax(&self, frame: Frame, at: u32) -> Option<Kind> {
        if frame.file >= IMPORTED_FILE {
            return None;
        }
        let node = self.b.stmts.get(at as usize)?.source;
        let ast = &self.k.files[frame.file as usize].ast;
        Some(ast.node(NodeId::from_index(node)).kind)
    }

    /// Whether the statement after the current one borrows projection `id`
    /// as a compound assignment's receiver.
    fn assigned_to(&self, frame: Frame, id: u32) -> bool {
        let at = self.f.at + 1;
        let Some(StmtKind::Value(v)) = self.b.stmts.get(at as usize).map(|s| s.kind) else {
            return false;
        };
        let borrow = self.b.values[frame.values + v as usize].rvalue;
        matches!(borrow, Rvalue::Borrow(Place::Projection(p)) if p == id)
            && matches!(self.syntax(frame, at), Some(Kind::Binary { op, .. }) if assigns(op))
    }

    /// Whether the current statement and the next reborrow, as the body's
    /// result, the borrow just made of the referent of `base`, an
    /// overloaded index's result.
    fn element_returned(&self, frame: Frame, base: Place) -> bool {
        let Place::Temporary(call) = base else {
            return false;
        };
        let Term::Return(mut v) = self.b.blocks[frame.blocks + self.f.block as usize].term else {
            return false;
        };
        // The call, its referent, the borrow, this statement.
        let at = self.f.at;
        let made = at.checked_sub(3).map(|at| self.b.stmts[at as usize].kind);
        if !matches!(made, Some(StmtKind::Value(made)) if made == call)
            || !matches!(self.syntax(frame, at - 3), Some(Kind::Index { .. }))
        {
            return false;
        }
        while let Rvalue::Constrain(inner) = self.b.values[frame.values + v as usize].rvalue {
            v = inner;
        }
        let next = self.b.stmts.get(at as usize + 1).map(|s| s.kind);
        matches!(next, Some(StmtKind::Value(next)) if next == v)
    }
}

/// Whether `op` is a compound assignment.
fn assigns(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::AddAssign
            | BinOp::SubAssign
            | BinOp::MulAssign
            | BinOp::DivAssign
            | BinOp::RemAssign
            | BinOp::BitXorAssign
            | BinOp::BitAndAssign
            | BinOp::BitOrAssign
            | BinOp::ShlAssign
            | BinOp::ShrAssign
    )
}
