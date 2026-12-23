//! Destructuring assignments ([`crate::types::destructure`]): the right
//! operand's place (a temporary unless it is a place), then each leaf's
//! component read from it, left to right, then for each leaf its place,
//! the destruction of its old value and the store, left to right (rustc's
//! block of a `let` of fresh bindings, then one assignment per leaf). Every
//! store is the assignment's (the reference reports an immutable local's
//! reassignment or a loan conflict at it). The right operand's temporaries
//! end before the stores, with the components no leaf takes, and those it
//! extends after them.

use super::build::{Builder, Task};
use super::{Place, Rvalue, StmtKind};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::destructure::{AssigneeKind, assignees};

impl Builder<'_> {
    /// Starts destructuring assignment `node` of `right` to `left`.
    pub(super) fn destructure_start(&mut self, node: NodeId, left: NodeId, right: NodeId) {
        let entries = assignees(self.ast, self.configured, left);
        self.push(Task::DestructureEnd {
            node,
            depth: self.depth(),
        });
        for e in entries.iter().rev() {
            if e.kind == AssigneeKind::Place {
                self.push(Task::DestructureStore {
                    node,
                    leaf: e.outer,
                });
                // A projected leaf's place is formed after the values.
                if !self.is_local_place(e.outer) {
                    self.push(Task::DestructurePlace(e.outer));
                }
            }
        }
        self.push(Task::DestructureRead { node, left });
        self.open_let(true);
        self.temp_scopes.push(self.temp_borrows.len());
        self.open_owned(None);
        // A place whose only adjustments are region equalities is read in
        // place, as a rooted `let`'s initializer is.
        if self.equality_place(right).is_some() {
            self.place(right);
        } else {
            self.operand_place(right);
        }
    }

    /// Reads each leaf's component of the right operand's place, leaving
    /// the first leaf's value on top, and ends the operand's temporaries.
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
        let evaluated = self.owned.len();
        let mut places: Vec<Place> = Vec::with_capacity(entries.len());
        let mut values: Vec<u32> = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            let at = match e.parent {
                _ if !held[i] => place,
                NONE => place,
                parent => {
                    let base = places[parent as usize];
                    let parent = &entries[parent as usize];
                    let input = self.ty(parent.outer);
                    let known = (&self.typed.types, &self.typed.adts);
                    let part = e.part(parent, input, known, |init| {
                        Some(self.fact(init, |fact| match fact {
                            Fact::Field(field) => Some(field),
                            _ => None,
                        }))
                    });
                    let kind = self.field_kind(input, part.expect("a part of a typed assignee"));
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
        self.join_extended();
        self.end_owned_before(node, evaluated);
        self.tail_temps_end(NONE);
    }

    /// Forms the place of leaf `leaf`, whose value, on top, is by now the
    /// store's operand: it is destroyed first if the place's index fails.
    pub(super) fn destructure_place(&mut self, leaf: NodeId) {
        let value = self.pop_result();
        self.push_result(value);
        self.owned_last(value);
        self.place(leaf);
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
        let replaces = value != NONE && self.needs_drop(self.value_ty(value));
        if replaces {
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: true,
                },
                node,
            );
        }
        self.store(place, value, node);
        // What the old value's destructor leaves by unwinding is not the
        // next leaf's store.
        if replaces {
            self.cleanup_point(self.depth(), self.owned_floor(), NONE, node);
        }
    }

    /// Ends destructuring assignment `node`, begun at storage depth `depth`:
    /// what its right operand extended, then its unit value.
    pub(super) fn destructure_end(&mut self, node: NodeId, depth: u32) {
        self.close(depth, node);
        self.close_let();
        let v = self.unit(node);
        self.finish(node, v);
    }
}
