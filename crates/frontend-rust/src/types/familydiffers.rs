//! The use whose family application is not the one expected (PA24).
//!
//! `M::Value<bool>` of a parameter `M` has no implementation to tell it
//! from `M::Value<u8>`: a use's result settles as such when its body ends,
//! once inference decided the use's arguments. Where the value then does
//! not meet the type expected, the use is what differs, not where its value
//! went. Only a failure reads this.

use super::body::Body;
use super::infer::{T, View};
use super::ty::{TyId, TyKind};
use crate::names::Ns;
use crate::syntax::{Kind, LetStmt, NodeId, UnOp};

impl Body<'_, '_> {
    /// The use whose result `node`'s value of type `from` is, when `to` is
    /// another application of the same family of a parameter and inference
    /// decided the use's (`let s = M::generate(|| true); s`). A closure the
    /// use takes for the argument that differs is what does where it is
    /// typed after the expected type ([`Body::given_closure`]).
    pub(super) fn family_use(&mut self, node: NodeId, from: T, to: T) -> Option<NodeId> {
        let (mut from, mut to) = (from, to);
        while let (View::Reference(_, _, a), View::Reference(_, _, b)) =
            (self.view(from), self.view(to))
        {
            (from, to) = (a, b);
        }
        let (a, b) = (self.resolve(from)?, self.resolve(to)?);
        let types = &self.cx.out.types;
        let (family, given, expected) = match (types.kind(a), types.kind(b)) {
            (
                TyKind::Projection { def, targs, .. },
                TyKind::Projection {
                    def: other,
                    targs: others,
                    ..
                },
            ) if def == other && types.family_counts(def).1 > 0 => {
                (def, types.list(targs).to_vec(), types.list(others).to_vec())
            }
            _ => return None,
        };
        let differs = given.iter().zip(&expected).position(|(a, b)| a != b)?;
        // The first one held is what the body reports.
        if self.unmet_equality.is_some() {
            return Some(node);
        }
        let (call, stored) = self.giving_call(node);
        let callee = match self.ast.node(call).kind {
            Kind::Call { callee, .. } => callee,
            _ => return None,
        };
        let View::FnItem(def, ..) = self.used_item(callee.index())? else {
            return None;
        };
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[def as usize]);
        let formals = match types.kind(sig) {
            TyKind::Function { result, .. } => match types.kind(result) {
                TyKind::Projection { def, targs, .. } if def == family => types.list(targs),
                _ => return None,
            },
            _ => return None,
        };
        if !(formals.iter()).any(|&formal| self.infers_argument(callee, def, formal)) {
            return None;
        }
        let formal = formals[differs];
        let closure = match stored {
            true => None,
            false => self.given_closure(call, (def, sig), formal),
        };
        Some(closure.unwrap_or(call))
    }

    /// Whether `formal`, declared by function `def`, names a parameter of
    /// its own that path `callee` leaves to inference.
    fn infers_argument(&self, callee: NodeId, def: u32, formal: TyId) -> bool {
        let written: Vec<NodeId> = (self.member_segment_args(callee).into_iter())
            .filter(|&arg| !self.cx.is_lifetime(self.file, arg))
            .collect();
        let own = &self.cx.params_of(def)[self.cx.trait_param_count(def)..];
        own.iter().enumerate().any(|(at, p)| {
            let arg = written.get(at).map(|&arg| self.ast.node(arg).kind);
            super::names_param(&self.cx.out.types, formal, p.term)
                && matches!(arg, None | Some(Kind::InferType))
        })
    }

    /// The expression that gives the value of `node`, through groups,
    /// blocks, borrows and the locals it was stored in, and whether it went
    /// through one of those.
    fn giving_call(&self, mut node: NodeId) -> (NodeId, bool) {
        // A local's `let` is parsed before what names it: one pass back.
        let mut before = self.ast.lets();
        let mut stored = false;
        loop {
            node = match self.ast.node(node).kind {
                Kind::Group(inner)
                | Kind::Unary {
                    op: UnOp::Borrow | UnOp::BorrowMut,
                    operand: inner,
                }
                | Kind::Block {
                    tail: Some(inner), ..
                } => inner,
                Kind::Name => match self.stored_value(node, &mut before) {
                    Some(init) => {
                        stored = true;
                        init
                    }
                    None => return (node, stored),
                },
                _ => return (node, stored),
            };
        }
    }

    /// The initializer of the local that name `node` is, where that gives
    /// its type; `before` keeps the `let`s before its own.
    fn stored_value(&self, node: NodeId, before: &mut &[LetStmt]) -> Option<NodeId> {
        let def = self.cx.reference(self.file, node, Ns::Value)?;
        let at = before.iter().rposition(|stmt| {
            let key = crate::names::node_key(self.file, self.ungrouped(stmt.pat).index());
            self.cx.def_at.get(&key) == Some(&def)
        })?;
        let stmt = before[at];
        *before = &before[..at];
        stmt.init.filter(|_| stmt.ty.is_none())
    }

    /// The value of the closure that decides `formal`, which the result of
    /// `call` to function `def` of type `sig` names: one whose bound's
    /// inputs name a parameter that an argument before it gives (`a: A, f: F`
    /// with `F: FnOnce(A) -> T`, not `F: FnOnce(u8) -> T`) is typed once the
    /// type expected of the call decided its result, unless it writes that.
    fn given_closure(&self, call: NodeId, (def, sig): (u32, TyId), formal: TyId) -> Option<NodeId> {
        let Kind::Call { args, .. } = self.ast.node(call).kind else {
            return None;
        };
        let types = &self.cx.out.types;
        let list = |t: TyId| match types.kind(t) {
            TyKind::Function { params, result, .. } => Some((types.list(params), result)),
            _ => None,
        };
        let formals = list(sig)?.0;
        let bounds = self.cx.callables.get(&def)?;
        let own = &self.cx.params_of(def)[self.cx.trait_param_count(def)..];
        let names = |t: TyId, p: TyId| super::names_param(types, t, p);
        for (at, (&arg, &subject)) in self.ast.list(args).iter().zip(formals).enumerate() {
            let given = |p: TyId| !names(formal, p) && formals[..at].iter().any(|&t| names(t, p));
            let arg = self.ungrouped(NodeId::from_index(arg));
            let Kind::Closure {
                ret: None, body, ..
            } = self.ast.node(arg).kind
            else {
                continue;
            };
            let later = bounds.iter().filter(|c| c.subject == subject).any(|c| {
                list(c.sig).is_some_and(|(inputs, result)| {
                    names(formal, result)
                        && (own.iter().map(|p| p.term))
                            .any(|p| given(p) && inputs.iter().any(|&t| names(t, p)))
                })
            });
            if later {
                return Some(body);
            }
        }
        None
    }
}
