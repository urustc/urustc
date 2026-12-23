//! Destructuring assignments ([`crate::types::destructure`]): the right
//! operand's place (a temporary unless it is a place), then each leaf's
//! component read from it, left to right, then for each leaf its place,
//! the destruction of its old value and the store, left to right (the
//! reference's order; rustc's `let` of fresh bindings, then one
//! assignment per leaf). Every store is the assignment's (the reference
//! reports an immutable local's reassignment or a loan conflict at it). A
//! component no leaf takes stays in the temporary, destroyed with the
//! statement's temporaries.

use super::build::{Builder, Task};
use super::{Place, ProjKind, Rvalue, StmtKind};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::destructure::{AssigneeKind, assignees};
use crate::types::select::FieldSel;

impl Builder<'_> {
    /// Starts destructuring assignment `node` of `right` to `left`.
    pub(super) fn destructure_start(&mut self, node: NodeId, left: NodeId, right: NodeId) {
        let entries = assignees(self.ast, self.configured, left);
        self.push(Task::DestructureEnd(node));
        for e in entries.iter().rev() {
            if e.kind == AssigneeKind::Place {
                self.push(Task::DestructureStore {
                    node,
                    leaf: e.outer,
                });
                // A projected leaf's place is formed after the values.
                if !self.is_local_place(e.outer) {
                    self.place(e.outer);
                }
            }
        }
        self.push(Task::DestructureRead { node, left });
        // A place whose only adjustments are region equalities is read in
        // place, as a rooted `let`'s initializer is.
        if self.equality_place(right).is_some() {
            self.place(right);
        } else {
            self.operand_place(right);
        }
    }

    /// Reads each leaf's component of the right operand's place, leaving
    /// the first leaf's value on top.
    pub(super) fn destructure_read(&mut self, node: NodeId, left: NodeId) {
        let place = self.pop_place();
        let entries = assignees(self.ast, self.configured, left);
        // Only a component holding a leaf is projected (the reference
        // forms no `_` component's place).
        let mut held = vec![false; entries.len()];
        for (i, e) in entries.iter().enumerate().rev() {
            held[i] |= e.kind == AssigneeKind::Place;
            if held[i] && e.parent != NONE {
                held[e.parent as usize] = true;
            }
        }
        let mut places: Vec<Place> = Vec::with_capacity(entries.len());
        let mut values: Vec<u32> = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            let at = match e.parent {
                _ if !held[i] => place,
                NONE => place,
                parent => {
                    let base = places[parent as usize];
                    let kind = match entries[parent as usize].kind {
                        AssigneeKind::Tuple(_) => ProjKind::Field(e.at),
                        AssigneeKind::Constructor { .. } => {
                            let field = self.fact(e.outer, |fact| match fact {
                                Fact::Field(field) => Some(field),
                                _ => None,
                            });
                            let input = self.ty(entries[parent as usize].outer);
                            self.field_kind(input, FieldSel::Nominal(field))
                        }
                        _ => ProjKind::Element(e.at),
                    };
                    let p = self.push_projection(self.ty(e.outer), base, kind, node);
                    if p == NONE {
                        base
                    } else {
                        Place::Projection(p)
                    }
                }
            };
            places.push(at);
            if e.kind == AssigneeKind::Place {
                values.push(self.value(self.ty(e.outer), Rvalue::Read(at), node));
            }
        }
        for v in values.into_iter().rev() {
            self.push_result(v);
        }
    }

    /// Stores leaf `leaf`'s value (on top, its place below when projected)
    /// after destroying the place's old value.
    pub(super) fn destructure_store(&mut self, node: NodeId, leaf: NodeId) {
        let place = match self.is_local_place(leaf) {
            true => {
                let def = self.fact(leaf, |fact| match fact {
                    Fact::Assign { def, .. } => Some(def),
                    _ => None,
                });
                let value = self.pop_result();
                (self.local_place(def, node), value)
            }
            false => {
                let value = self.pop_result();
                (self.pop_place(), value)
            }
        };
        let (place, value) = place;
        if value != NONE && self.needs_drop(self.value_ty(value)) {
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: true,
                },
                node,
            );
        }
        self.store(place, value, node);
    }

    /// Ends destructuring assignment `node`: its unit value.
    pub(super) fn destructure_end(&mut self, node: NodeId) {
        let v = self.unit(node);
        self.finish(node, v);
    }
}
