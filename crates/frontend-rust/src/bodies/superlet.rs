//! `super let` storage (PA16, rustc's `resolve_local`): the name is
//! lexical, but the binding's storage follows the enclosing expression's
//! temporary scope, as a temporary borrowed in the block's place would.
//!
//! A `super let` opens no temporaries' scope of its own, and its bindings
//! have no storage on the stack (the reference's views have no `dead`
//! statement for them). In an extending block (PA15 marks the statement
//! extended) they are the enclosing `let`'s extended storage
//! ([`super::extended`]): they live as long as its bindings and end after
//! them. Otherwise they end with the innermost enclosing temporaries'
//! scope (a statement, a block tail, a branch, a condition operand or a
//! let chain's success branch), on an exit from it and on a let chain's
//! failure edge: a [`super::TempEnd`] of the local, whose live loan the
//! borrow check reports at the next point (PA16 `super-let/escape`).

use super::build::Builder;
use super::{EXT_LOCAL, EndKind, Place};
use crate::names::{NONE, walk};
use crate::syntax::{Kind, LetStmt, NodeId};
use crate::types::Fact;
use crate::types::ty::TyId;

/// The place an owning-temporary entry destroys: a temporary, or a
/// `super let` local with [`EXT_LOCAL`].
pub(super) fn owned_place(entry: u32) -> Place {
    super::ExtLink::root(entry)
}

impl Builder<'_> {
    /// A `super let` statement: its bindings' definitions are marked with
    /// whether their storage is extended, then it binds as a `let` does.
    pub(super) fn super_let(&mut self, node: NodeId, stmt: LetStmt) {
        let extended = self.extended_stmt(node);
        let mut pending = vec![stmt.pat];
        let mut children = Vec::new();
        while let Some(pat) = pending.pop() {
            if let Kind::Binding { .. } = self.ast.node(pat).kind
                && let Some(def) = self.facts(pat).iter().find_map(|&(_, fact)| match fact {
                    Fact::Binding(def) => Some(def),
                    _ => None,
                })
            {
                self.super_defs.insert(def, extended);
            }
            children.clear();
            walk::children(self.ast, pat, &mut children);
            pending.extend_from_slice(&children);
        }
        self.let_start(node, stmt);
    }

    /// Whether PA15 marks `super let` statement `node` extended: its
    /// storage is the enclosing `let`'s extended storage.
    pub(super) fn extended_stmt(&self, node: NodeId) -> bool {
        let key = crate::names::node_key(self.file, node.index());
        self.extended.is_some_and(|e| e.contains_key(&key))
    }

    /// Holds new `super let` local `local` of definition `def` off the
    /// storage stack: an extended one is its `let`'s extended storage,
    /// another ends with its enclosing temporaries' scope. Without such a
    /// scope (a constant's extending initializer) it lives to the body's
    /// end. With destruction, an owning one that is not extended is
    /// destroyed among the enclosing scope's owning temporaries, in
    /// evaluation order (PA17 `counters/super-let`: after the `let`'s
    /// binding).
    pub(super) fn hold_super(&mut self, local: u32, def: u32, ty: TyId) {
        if self.super_defs.get(&def) == Some(&true) {
            self.extend(local | EXT_LOCAL);
            return;
        }
        if !self.owned_scopes.is_empty() {
            let open = self.owned_scopes.len() as u32;
            let depth = self.scope_depth();
            self.super_ends.push((open, local, depth));
        }
        if !self.owned_scopes.is_empty() && self.needs_drop(ty) {
            self.own(local | EXT_LOCAL, true);
        }
    }

    /// Ends the `super let` locals of the temporaries' scope that just
    /// closed: each one's storage ends before the next point.
    pub(super) fn end_supers(&mut self) {
        let open = self.owned_scopes.len() as u32;
        while let Some(&(at, local, _)) = self.super_ends.last()
            && at > open
        {
            self.super_ends.pop();
            if self.live() {
                self.out.temp_ends.push(super::TempEnd {
                    body: self.out.bodies.len() as u32 - 1,
                    at: self.out.stmts.len() as u32,
                    block: self.cursor,
                    kind: EndKind::Local(local),
                    source: NONE,
                });
            }
        }
    }
}
