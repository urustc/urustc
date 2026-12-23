//! The `?` operator (PA32, [`crate::types::tryop`]): `Try::branch(x)`,
//! the node's method call with its operand by value; its `Continue`
//! payload is the node's value, its `Break` payload flows into
//! `from_residual`'s input and that call's result (`Self`, the return
//! type) into the body's return type. Inside a `try` block the `Break`
//! payload flows into `residual_into_try_type`'s input instead and the
//! `?` exits the block ([`Walk::try_block`]).

use super::{Completed, Frame, Place, Val, Walk};
use crate::regions::relate::Variance;
use crate::syntax::NodeId;
use crate::types::ty::TyKind;
use crate::types::{Fact, STEP_RESIDUAL, step_key};

impl Walk<'_, '_> {
    /// `try { stmts; tail }` at `node` (PA32): the statements, then
    /// `Try::from_output(tail)`, the try node's call with the tail by
    /// value (the inner block's value, as BodyIR builds it), inside a
    /// frame of the try node that its `?`s exit; its value is the node's
    /// type with fresh regions, which the call's result and each exit's
    /// reach.
    pub(super) fn try_block(
        &mut self,
        node: NodeId,
        block: NodeId,
        target: Option<super::RTy>,
    ) -> Val {
        let crate::syntax::Kind::Block { stmts, tail, .. } = self.ast.node(block).kind else {
            unreachable!("PA9 typed the try block");
        };
        let ty = match crate::regions::node_type(self.rx.typed, self.file, node) {
            Some(t) => self.fresh_type(t),
            None => super::UNIT,
        };
        self.frames.push(Frame {
            node: node.index(),
            target: Some(ty),
            values: Vec::new(),
            broke: false,
            done: Completed::default(),
            leaves: None,
        });
        let start = self.reachable;
        for &raw in self.ast.list(stmts) {
            self.stmt(NodeId::from_index(raw));
        }
        // `from_output(())` relates no region.
        let v = match tail {
            Some(tail) => self.method_call(node, tail, &[]),
            None if start && !self.reachable => Val {
                ty: super::NEVER,
                place: Place::Local,
            },
            None => Val {
                ty,
                place: Place::Local,
            },
        };
        if let Some(n) = self.note(block)
            && n.value == crate::names::NONE
        {
            n.value = v.ty;
        }
        let frame = self.frames.pop().expect("the try frame");
        if v.ty != super::NEVER {
            self.rx.relate(v.ty, ty, Variance::Co, node.index());
        }
        if frame.broke {
            self.reachable = true;
        }
        self.coerced(
            node,
            Val {
                ty,
                place: Place::Local,
            },
            target,
        )
    }

    pub(super) fn try_op(&mut self, node: NodeId, operand: NodeId) -> Val {
        self.operand_self = node.index();
        let flow = self.method_call(node, operand, &[]);
        self.promotes_calls = false;
        let local = |ty| Val {
            ty,
            place: Place::Local,
        };
        let Some(protocol) = self.rx.typed.try_protocol else {
            return local(self.node_type(node));
        };
        let output = self
            .payload_type(flow.ty, protocol.cont)
            .unwrap_or_else(|| self.node_type(node));
        let residual = self.payload_type(flow.ty, protocol.brk);
        let callee = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Residual { callee, .. } => Some(callee),
            _ => None,
        });
        // Inside a `try` block: `residual_into_try_type(residual)`, a
        // `fn(R) -> <R as Residual<O>>::TryType` whose result is the
        // block's type, then an exit of its frame.
        let block = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Control(target) => Some(target),
            _ => None,
        });
        if let Some(at) = block.and_then(|t| self.frames.iter().rposition(|f| f.node == t)) {
            let exit = self.frames[at].target.unwrap_or(crate::names::NONE);
            self.record_try(node, flow.ty, exit);
            if let (Some(residual), Some(callee)) = (residual, callee)
                && let Some((items, result)) = self.exit_call(node, callee)
                && let Some(&formal) = items.first()
            {
                self.rx.relate(residual, formal, Variance::Co, node.index());
                if let Some(result) = result
                    && exit != crate::names::NONE
                {
                    self.rx.relate(result, exit, Variance::Co, node.index());
                }
            }
            if self.reachable {
                self.frames[at].broke = true;
            }
            let reachable = self.reachable;
            self.frames[at].done.add(Place::Local, reachable);
            return local(output);
        }
        if let (Some(residual), Some(callee)) = (residual, callee)
            && let Some((items, _)) = self.exit_call(node, callee)
        {
            // `from_residual(residual)`: `fn(R) -> Self` over fresh
            // copies of its `Self` and `R`.
            if let [this, formal] = items[..] {
                self.rx.relate(residual, formal, Variance::Co, node.index());
                if let Some(ret) = self.ret {
                    self.rx.relate(this, ret, Variance::Co, node.index());
                }
                self.record_try(node, flow.ty, this);
                return local(output);
            }
        }
        self.record_try(node, flow.ty, crate::names::NONE);
        local(output)
    }

    /// The type arguments of a use of `?`'s exit call `callee` at `node`,
    /// with fresh regions its predicates hold of (`From<&'a u8>` for
    /// `&'a u8` alone), and its result where the use normalized it.
    fn exit_call(
        &mut self,
        node: NodeId,
        callee: crate::types::ty::TyId,
    ) -> Option<(Vec<super::RTy>, Option<super::RTy>)> {
        let TyKind::FnItem { def, targs, .. } = self.rx.typed.types.kind(callee) else {
            return None;
        };
        // The call's records are keyed apart from `branch`'s.
        self.use_step = step_key(0, 0, STEP_RESIDUAL);
        let item = self.method_item(node, def, targs);
        let found = match self.rx.rt.kind(item) {
            TyKind::FnItem { targs, .. } => {
                let sig = self.use_sig(node, &[], targs);
                let result = sig.and_then(|sig| match self.rx.rt.kind(sig) {
                    TyKind::Function { result, .. } => Some(result),
                    _ => None,
                });
                Some((self.rx.rt.list(targs).to_vec(), result))
            }
            _ => None,
        };
        self.use_step = 0;
        found
    }

    /// The region types of a `?`'s calls for the loan check
    /// ([`crate::regions::facts::Recorder::try_results`]): its node's
    /// value is the output, not either call's result.
    fn record_try(
        &mut self,
        node: NodeId,
        flow: crate::regions::rty::RTy,
        returned: crate::regions::rty::RTy,
    ) {
        if let Some(rec) = self.rx.rec.as_mut() {
            rec.try_results.insert(node.index(), (flow, returned));
        }
    }

    /// The region type of the single field of `variant` in region type
    /// `flow`, an instance of its enum whose field is a bare type
    /// parameter (core's `ControlFlow`).
    fn payload_type(
        &self,
        flow: crate::regions::rty::RTy,
        variant: u32,
    ) -> Option<crate::regions::rty::RTy> {
        let TyKind::Adt { targs, .. } = self.rx.rt.kind(flow) else {
            return None;
        };
        let adts = &self.rx.typed.adts;
        let field = adts.fields[adts.variants[variant as usize].first as usize].ty;
        let TyKind::Param { index, .. } = self.rx.typed.types.kind(field) else {
            return None;
        };
        self.rx.rt.list(targs).get(index as usize).copied()
    }
}
