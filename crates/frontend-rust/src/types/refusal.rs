//! An implementation's requirement that a type still open refuses (PA24).
//!
//! `opt(Choice(value(false, tag(1)), value(42u8, tag(2)))).parse(i)` selects
//! `impl<A: Parser<I>, B: Parser<I, Output = A::Output>> Parser<I> for
//! Choice<A, B>` while `tag`'s arguments are open: the outputs differ
//! whatever those are, but which words say so depends on what the rest of
//! the body tells of them. The requirement's use is noted then and reported
//! once inference stops, before any later goal's failure. A body without
//! such a requirement pays nothing.

use super::body::Body;
use super::infer::{CLOSURE, NORMALIZED, Projection, T, View};
use super::leftover::Left;
use super::solve::UNPROVED;
use crate::names::NONE;
use crate::syntax::NodeId;

/// The first use of the body a requirement of whose implementation an open
/// type refused.
#[derive(Clone, Copy)]
pub(super) struct Refusal {
    node: NodeId,
    /// Whether what the implementation takes from its other requirements is
    /// known all the same: it states the associated type that differs, or a
    /// closure's body gave one of the types compared after the requirements
    /// had met.
    settled: bool,
}

impl Body<'_, '_> {
    /// Whether requirement `p` of an implementation, whose associated type
    /// is `t` and not its value, waits for the body to say what its open
    /// subject is.
    #[cold]
    pub(super) fn refuses_open(&mut self, p: &Projection, t: T) -> bool {
        if !p.condition || self.inf.probing() || !self.has_vars(p.targs[0]) {
            return false;
        }
        let node = self.bound_site(p);
        // (An opaque type's bound on its hidden type is the body's result.)
        if self.opaque_nodes.contains_key(&node.index()) {
            return false;
        }
        if self.refusal.is_none() {
            let types = &self.cx.out.types;
            let stated =
                p.value != NONE && !types.has_params(p.value) && !types.has_projections(p.value);
            let settled = stated || self.closure_gives([p.var, t]);
            self.refusal = Some(Refusal { node, settled });
        }
        true
    }

    /// Whether a closure's body gave one of `types` or a part of it.
    fn closure_gives(&mut self, types: [T; 2]) -> bool {
        let mut stack = types.to_vec();
        while let Some(mut t) = stack.pop() {
            while let Some((value, by)) = self.inf.decided_step(t) {
                if by != NONE && by != NORMALIZED && by & CLOSURE != 0 {
                    return true;
                }
                t = value;
            }
            let (View::Adt(_, children) | View::Tuple(children)) = self.view(t) else {
                continue;
            };
            let types = &self.cx.out.types;
            let count = self.inf.child_count(children, types);
            stack.extend((0..count).map(|at| self.inf.child(children, types, at)));
        }
        false
    }

    /// The error of a [`Refusal`]: of the use's own equalities or signature,
    /// else of what a member called on the use's value leaves unresolved,
    /// else of the use's bound.
    #[cold]
    pub(super) fn refused_open(&mut self, refusal: Refusal) -> super::TypeError {
        let Refusal { node, settled } = refusal;
        let own = match settled {
            true => self.unvalidated_use(node.index(), None),
            false => self.unmet_parent(node, true),
        };
        if let Some(error) = own {
            return error;
        }
        let open = match settled {
            true => (self.first_unresolved()).filter(|(_, left)| *left == Left::Projection),
            false => {
                let members: Vec<NodeId> = self.open_opaque_picks.iter().map(|m| m.1).collect();
                (members.into_iter())
                    .find(|&member| self.names_projections(member))
                    .map(|member| (member, Left::Projection))
            }
        };
        match open {
            Some((member, left)) => self.unresolved(member, left),
            None => self.error(node, UNPROVED),
        }
    }
}
