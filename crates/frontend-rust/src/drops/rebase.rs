//! Open destructions over types laid out again (PA43).
//!
//! A plan's parts carry byte offsets. A generated body's frame is known
//! only once the plans are made ([`crate::frames`]), and it moves the
//! fields after it in every aggregate that holds one, so the parts of the
//! destructions planned before take the new layouts' offsets.

use super::{Op, Plan, fields_of};
use crate::bodies::{Bodies, Place, StmtKind};
use crate::names::NONE;
use crate::types::Typed;
use crate::types::layout::Layouts;
use crate::types::ty::{TyId, TyKind};

impl Plan {
    /// Moves the parts of the open destructions planned over the layouts
    /// `old` to `typed`'s.
    pub fn rebase(&mut self, typed: &Typed, b: &Bodies, old: &Layouts) {
        let mut stack: Vec<(Op, TyId)> = Vec::new();
        for at in 0..self.bodies.len() {
            let (lo, hi) = self.bodies[at].drops;
            for &(stmt, op) in &self.drops[lo as usize..hi as usize] {
                if let StmtKind::Drop { place, .. } = b.stmts[stmt as usize].kind {
                    let ty = place_ty(b, at, place);
                    if ty != NONE {
                        stack.push((op, ty));
                    }
                }
            }
            while let Some((op, ty)) = stack.pop() {
                self.rebase_op(typed, old, (op, ty), &mut stack);
            }
        }
    }

    /// Moves the parts of `op`, which destroys a value of type `ty`;
    /// pushes their own.
    fn rebase_op(
        &mut self,
        typed: &Typed,
        old: &Layouts,
        (op, ty): (Op, TyId),
        stack: &mut Vec<(Op, TyId)>,
    ) {
        match op {
            Op::Whole { .. } | Op::Interval { .. } | Op::Nothing => {}
            Op::Fields { first, end } => {
                let mut fields = Vec::new();
                fields_of(typed, ty, &mut fields);
                let parts = &mut self.parts[first as usize..end as usize];
                for (part, (_, field, offset)) in parts.iter_mut().zip(fields) {
                    part.offset = offset;
                    stack.push((part.op, field));
                }
            }
            Op::Variants { first, end, .. } => {
                for v in first..end {
                    let part = self.parts[v as usize];
                    if let Op::Fields { first, end } = part.op {
                        self.rebase_variant(typed, (part.offset as u32, ty), (first, end), stack);
                    }
                }
            }
            Op::Elements { first, end } => {
                let TyKind::Array { elem, .. } = typed.types.kind(ty) else {
                    return;
                };
                let stride = typed.layouts.get(elem).size;
                let was = old.get(elem).size.max(1);
                for part in &mut self.parts[first as usize..end as usize] {
                    part.offset = part.offset / was * stride;
                    stack.push((part.op, elem));
                }
            }
            Op::Box { first, .. } => {
                if let TyKind::Adt { targs, .. } = typed.types.kind(ty)
                    && let Some(&pointee) = typed.types.list(targs).first()
                {
                    stack.push((self.parts[first as usize].op, pointee));
                }
            }
        }
    }

    /// Moves the parts `first..end` of variant `v` of enum type `ty`.
    fn rebase_variant(
        &mut self,
        typed: &Typed,
        (v, ty): (u32, TyId),
        (first, end): (u32, u32),
        stack: &mut Vec<(Op, TyId)>,
    ) {
        let adts = &typed.adts;
        let variant = adts.variants[v as usize];
        let start = adts.variants[adts.adts[variant.adt as usize].first as usize].first;
        let fields = (variant.first..variant.first + variant.count)
            .filter(|&f| (typed.layouts.get(adts.fields[f as usize].ty)).needs_drop());
        let parts = &mut self.parts[first as usize..end as usize];
        for (part, f) in parts.iter_mut().zip(fields) {
            part.offset = typed.layouts.offset(ty, f - start);
            stack.push((part.op, adts.fields[f as usize].ty));
        }
    }
}

/// The type of `place` in body `at`, or [`NONE`] for a static, which is
/// only destroyed whole.
fn place_ty(b: &Bodies, at: usize, place: Place) -> TyId {
    let [locals, values, _, _, projections] = b.ranges(at);
    match place {
        Place::Local(l) => b.locals[locals.start + l as usize].ty,
        Place::Temporary(v) => b.values[values.start + v as usize].ty,
        Place::Projection(p) => b.projections[projections.start + p as usize].ty,
        Place::Static(_) => NONE,
    }
}
