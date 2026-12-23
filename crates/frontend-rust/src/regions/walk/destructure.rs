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

impl Walk<'_, '_> {
    /// A destructuring assignment of `right` to assignee `left`.
    pub(super) fn destructure(&mut self, left: NodeId, right: NodeId) -> Val {
        let entries = assignees(self.ast, self.configured, left);
        let target = match crate::regions::node_type(self.rx.typed, self.file, left) {
            Some(t) => self.fresh_type(t),
            None => UNIT,
        };
        let saved = std::mem::replace(&mut self.static_scope, false);
        self.extending = true;
        self.expr(right, Some(target));
        self.static_scope = saved;
        let mut types: Vec<RTy> = Vec::with_capacity(entries.len());
        for e in &entries {
            let ty = match e.parent {
                NONE => target,
                parent => {
                    let input = types[parent as usize];
                    let parent = &entries[parent as usize];
                    let typed = self.rx.typed;
                    let part =
                        crate::regions::node_type(typed, self.file, parent.outer).and_then(|t| {
                            e.part(parent, t, (&typed.types, &typed.adts), |init| {
                                (self.facts(init).iter()).find_map(|&(_, fact)| match fact {
                                    Fact::Field(field) => Some(field),
                                    _ => None,
                                })
                            })
                        });
                    match part {
                        Some(part) => {
                            let args = self.adt_region_args(input);
                            self.part(parent.node, input, part, &args)
                        }
                        None => UNIT,
                    }
                }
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
