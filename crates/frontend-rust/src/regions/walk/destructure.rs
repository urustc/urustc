//! Destructuring assignments ([`crate::types::destructure`]): rustc's
//! `let` of fresh bindings, then one assignment per leaf. The right
//! operand flows into the assignee's type with fresh regions (the
//! bindings' types, which BodyIR's temporary has); then, left to right,
//! each leaf's component flows into the leaf's place, at the right
//! operand (the reference's position: `(*r, _) = (x, 0)` for `x: &'b
//! u32` into `*r: &'a u32` fails there). A deferred binding takes its
//! component's type, as its first plain assignment takes the value's.

use super::{Place, RTy, UNIT, Val, Walk};
use crate::names::NONE;
use crate::regions::relate::Variance;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::destructure::{AssigneeKind, assignees};
use crate::types::select::FieldSel;
use crate::types::ty::TyKind;

impl Walk<'_, '_> {
    /// A destructuring assignment of `right` to assignee `left`.
    pub(super) fn destructure(&mut self, left: NodeId, right: NodeId) -> Val {
        let entries = assignees(self.ast, self.configured, left);
        let target = match crate::regions::node_type(self.rx.typed, self.file, left) {
            Some(t) => self.fresh_type(t),
            None => UNIT,
        };
        self.expr(right, Some(target));
        let mut types: Vec<RTy> = Vec::with_capacity(entries.len());
        for e in &entries {
            let ty = match e.parent {
                NONE => target,
                parent if let AssigneeKind::Constructor { .. } = entries[parent as usize].kind => {
                    let input = types[parent as usize];
                    let args = self.adt_region_args(input);
                    let field = self
                        .facts(e.outer)
                        .iter()
                        .find_map(|&(_, fact)| match fact {
                            Fact::Field(field) => Some(field),
                            _ => None,
                        });
                    match field {
                        Some(field) => {
                            let constructor = entries[parent as usize].node;
                            self.part(constructor, input, FieldSel::Nominal(field), &args)
                        }
                        None => UNIT,
                    }
                }
                parent => match self.rx.rt.kind(types[parent as usize]) {
                    TyKind::Tuple(items) => self
                        .rx
                        .rt
                        .list(items)
                        .get(e.at as usize)
                        .copied()
                        .unwrap_or(UNIT),
                    TyKind::Array { elem, .. } => elem,
                    _ => UNIT,
                },
            };
            types.push(ty);
            if e.kind != AssigneeKind::Place {
                continue;
            }
            if let Some(def) = self.take_deferred(e.outer) {
                self.locals.insert(def, ty);
                self.eval(e.outer, None);
                continue;
            }
            let place = self.eval(e.outer, None);
            if ty != UNIT {
                self.rx.relate(ty, place.ty, Variance::Co, right.index());
            }
        }
        Val {
            ty: UNIT,
            place: Place::Local,
        }
    }
}
