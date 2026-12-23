//! Generated bodies (PA43, [`crate::types::generated`]) in the region walk.
//!
//! An async or `gen` block is a closure value whose body is walked in the
//! enclosing body's graph as a closure's is; an `async fn`'s body is the
//! function's, its written result the target. `x.await` is the call
//! `IntoFuture::into_future(x)`, then in the loop the call
//! `Future::poll(Pin { pointer: &mut future }, context)`, whose `Ready`
//! payload is the value; a generated body walked in this graph gives its
//! resumer the regions its own signature has.

use super::{Place, Val, Walk};
use crate::names::NONE;
use crate::regions::relate::Variance;
use crate::regions::rty::RTy;
use crate::syntax::{ListId, NodeId};
use crate::types::generated::Exchange;
use crate::types::ty::{self, List, TyKind};
use crate::types::{Fact, STEP_AWAIT, step_key};

/// What the innermost generated body's `yield`s give and take.
#[derive(Clone, Copy)]
pub(super) struct Yields {
    item: RTy,
    resume: RTy,
}

impl Walk<'_, '_> {
    /// The yielded type of generated body `id`, whose calls' signature is
    /// `calls`, with the regions its resumers get. It is the enclosing
    /// body's, as the signature is: what the body requires of it reaches
    /// that body's borrows.
    pub(super) fn generated_values(&mut self, id: u32, calls: RTy) -> Option<RTy> {
        let typed = self.rx.typed;
        let shape = typed.types.closures[id as usize];
        let node = typed.closures.recs[id as usize].node;
        if let TyKind::Function { params, result, .. } = self.rx.rt.kind(calls) {
            self.rx
                .state_value(id, Exchange::Completed, &[result], node);
            let inputs = self.rx.rt.list(params).to_vec();
            self.rx.state_value(id, Exchange::Resumed, &inputs, node);
        }
        shape.generated?;
        if shape.yields == NONE {
            return Some(ty::UNIT);
        }
        let item = self.closure_sig_type(shape.yields, false);
        self.rx.state_value(id, Exchange::Yielded, &[item], node);
        Some(item)
    }

    /// Enters generated body `id`, which yields `item`
    /// ([`Self::generated_values`]) and whose opened inputs are `inputs`;
    /// the outer body's `yield`s, restored after it.
    pub(super) fn enter_generated(
        &mut self,
        id: u32,
        item: Option<RTy>,
        inputs: &[RTy],
    ) -> Option<Yields> {
        let generated = self.rx.typed.types.closures[id as usize].generated;
        let own = generated.map(|_| Yields {
            item: item.unwrap_or(ty::UNIT),
            resume: inputs.first().copied().unwrap_or(ty::UNIT),
        });
        std::mem::replace(&mut self.yields, own)
    }

    /// Walks the statements of generated block `node` as its own body,
    /// which gives `result`. Its node's facts outside the body are those
    /// of the generated value, so the body's are kept apart
    /// ([`crate::regions::facts::BodyFacts::own_blocks`]).
    pub(super) fn own_block(
        &mut self,
        node: NodeId,
        stmts: ListId,
        tail: Option<NodeId>,
        result: RTy,
    ) {
        let key = node.index();
        let value = (self.rx.rec.as_mut()).and_then(|rec| rec.take_node(key));
        self.block(node, stmts, tail, Some(result), (false, None));
        if let Some(rec) = self.rx.rec.as_mut() {
            if let Some(own) = rec.take_node(key) {
                rec.own_blocks.insert(key, own);
            }
            if let Some(value) = value {
                rec.set_node(key, value);
            }
        }
    }

    /// `yield value`: the value flows into the body's yielded type.
    pub(super) fn yield_expr(&mut self, value: Option<NodeId>) -> Val {
        let own = self.yields;
        if let Some(value) = value {
            self.expr(value, own.map(|y| y.item));
        }
        Val {
            ty: own.map_or(ty::UNIT, |y| y.resume),
            place: Place::Local,
        }
    }

    /// `operand.await` at `node`.
    pub(super) fn await_op(&mut self, node: NodeId, operand: NodeId) -> Val {
        self.operand_self = node.index();
        let future = self.method_call(node, operand, &[]).ty;
        let local = |ty| Val {
            ty,
            place: Place::Local,
        };
        let typed = self.rx.typed;
        let poll = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Poll { callee, signature } => Some((callee, signature)),
            _ => None,
        });
        let Some((callee, signature)) = poll else {
            return local(self.node_type(node));
        };
        let (TyKind::FnItem { def, targs, .. }, TyKind::Function { params, .. }) =
            (typed.types.kind(callee), typed.types.kind(signature))
        else {
            return local(self.node_type(node));
        };
        let TyKind::Adt { def: pin, .. } = typed.types.kind(typed.types.list(params)[0]) else {
            return local(self.node_type(node));
        };
        // The poll's records are keyed apart from the conversion's.
        self.use_step = step_key(0, 0, STEP_AWAIT);
        let item = self.method_item(node, def, targs);
        // Each poll borrows the hidden local anew.
        let held = local(future);
        let reference = self.autoref(node, (NONE, None), held, (true, false)).ty;
        let types = &mut self.rx.rt.t;
        let targs = types.intern_list(&[reference]);
        let pinned = types.intern(TyKind::Adt {
            def: pin,
            args: List::EMPTY,
            targs,
        });
        self.sig_node = node.index();
        let receiver = Some((node, local(pinned), false));
        let (polled, _) = self.call_with(node, item, &[], false, receiver, None);
        self.use_step = 0;
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.await_results.insert(node.index(), (future, polled));
        }
        let output = match self.rx.rt.kind(polled) {
            TyKind::Adt { targs, .. } => self.rx.rt.list(targs).first().copied(),
            _ => None,
        };
        let Some(output) = output else {
            return local(self.node_type(node));
        };
        // A body this graph walked gives its value's own regions.
        if let Some(value) = self.walked_value(future) {
            self.rx.relate(value, output, Variance::Co, node.index());
        }
        local(output)
    }
}
