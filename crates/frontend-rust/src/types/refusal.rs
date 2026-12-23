//! An implementation's requirement that a type still open refuses.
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
use super::ty::{TyId, TyKind};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

/// The first use of the body a requirement of whose implementation an open
/// type refused.
#[derive(Clone, Copy)]
pub(super) struct Refusal {
    node: NodeId,
    /// The open type the requirement is about.
    subject: T,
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
            let subject = p.targs[0];
            self.refusal = Some(Refusal {
                node,
                subject,
                settled,
            });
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

    /// The bound of the function used at `node` that no type `part` may
    /// become meets: its trait, the aggregate that holds `part` and is to
    /// implement it, and the parameter that stands for the aggregate.
    fn refused_bound(&mut self, node: NodeId, part: T) -> Option<(u32, u32, TyId)> {
        let View::FnItem(def, _, targs) = self.used_item(node.index())? else {
            return None;
        };
        let owner = self.cx.pred_owner(def);
        for p in self.cx.call_preds(owner) {
            if self.cx.out.traits.is_equality(p.def) {
                continue;
            }
            let term = self.cx.out.types.list(p.targs)[0];
            let mut params = self.cx.params_of(def).iter();
            let Some(at) = params.position(|p| p.term == term) else {
                continue;
            };
            let subject = (self.inf).child(targs, &self.cx.out.types, at);
            if let View::Adt(aggregate, _) = self.view(subject)
                && self.holds_part(subject, part)
            {
                return Some((p.def, aggregate, term));
            }
        }
        None
    }

    /// Whether `part` is a part of type `t`.
    fn holds_part(&mut self, t: T, part: T) -> bool {
        let part = self.inf.shallow(part);
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            if self.inf.shallow(t) == part {
                return true;
            }
            if let View::Adt(_, children) | View::Tuple(children) = self.view(t) {
                let types = &self.cx.out.types;
                let count = self.inf.child_count(children, types);
                stack.extend((0..count).map(|at| self.inf.child(children, types, at)));
            }
        }
        false
    }

    /// The argument of the call at or around `node` that alone gives the
    /// called function's parameter `term` its type.
    fn giving_argument(&mut self, node: NodeId, term: TyId) -> Option<NodeId> {
        let View::FnItem(def, ..) = self.used_item(node.index())? else {
            return None;
        };
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[def as usize]);
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return None;
        };
        let formals = types.list(params);
        let mut giving =
            (0..formals.len()).filter(|&at| super::names_param(types, formals[at], term));
        let (at, None) = (giving.next()?, giving.next()) else {
            return None;
        };
        let args = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).args,
            Kind::GenericMethodCall { args, .. } => args,
            _ => self.ast.nodes().iter().find_map(|n| match n.kind {
                Kind::Call { callee, args } if callee == node => Some(args),
                _ => None,
            })?,
        };
        // (A method's receiver is no argument of the list.)
        let args = self.ast.list(args);
        let at = (at + args.len()).checked_sub(formals.len())?;
        args.get(at).map(|&arg| NodeId::from_index(arg))
    }

    /// The error of a [`Refusal`]: of the use's bound, at the argument that
    /// is to meet it, when an aggregate there holds the open type; else of
    /// the use's own equalities or signature, else of what a member called
    /// on the use's value leaves unresolved, else of the use's own trait.
    #[cold]
    pub(super) fn refused_open(&mut self, refusal: Refusal) -> super::TypeError {
        let Refusal {
            node,
            subject,
            settled,
        } = refusal;
        if !settled && let Some((bound, aggregate, term)) = self.refused_bound(node, subject) {
            let at = self.giving_argument(node, term).unwrap_or(node);
            let name = |def: u32| self.cx.k.name(self.cx.k.defs[def as usize].name);
            let (bound, aggregate) = (name(bound), name(aggregate));
            let message = format!("cannot satisfy the `{bound}` trait bound for `{aggregate}`");
            return self.error(at, super::callsource::leak(message));
        }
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
