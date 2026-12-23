//! The `?` operator ([`crate::types::tryop`]): rustc's `match
//! Try::branch(x) { Continue(v) => v, Break(r) => return
//! FromResidual::from_residual(r) }`. The `branch` call's value is the
//! scrutinee temporary, tested for `Continue`. The `Break` path moves the
//! residual out, calls `from_residual` and returns its value (every open
//! local and temporary ending, as a `return`'s); the `Continue` path moves
//! the output out as the node's value. Each path moves the only field of
//! its variant, so the temporary has nothing left to destroy.

use super::build::{Builder, Frame, Task};
use super::extended::Floors;
use super::{Place, ProjKind, Rvalue, Term};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};
use crate::types::Fact;
use crate::types::ty::{self, TyId, TyKind};

impl Builder<'_> {
    /// `operand?` once its `branch` callee and operand are evaluated.
    pub(super) fn try_end(&mut self, node: NodeId) {
        let operand = self.pop_result();
        let callee = self.pop_result();
        let protocol = self
            .typed
            .try_protocol
            .expect("type checking reached the `?` protocol");
        let (residual_callee, residual_signature) = self.fact(node, |fact| match fact {
            Fact::Residual { callee, signature } => Some((callee, signature)),
            _ => None,
        });
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let flow_ty = self.call_result(node);
        let flow = self.call_value(flow_ty, signature, callee, operand, node);
        let place = Place::Temporary(flow);
        // The `Continue` test, its path first (the reference's blocks).
        let test = self.value(
            ty::BOOL,
            Rvalue::IsVariant {
                variant: protocol.cont,
                place,
            },
            node,
        );
        let (cont, brk) = match self.live() {
            true => (self.alloc_block(), self.alloc_block()),
            false => (NONE, NONE),
        };
        self.terminate(
            Term::Branch {
                cond: test,
                then: cont,
                els: brk,
            },
            node,
        );
        // `Break(r) => return FromResidual::from_residual(r)`.
        self.switch_to(brk, node);
        let TyKind::Function { params, result, .. } = self.typed.types.kind(residual_signature)
        else {
            unreachable!("a signature");
        };
        let residual_ty = self.typed.types.list(params)[0];
        let residual = self.payload(flow_ty, protocol.brk, residual_ty, place, node);
        let TyKind::FnItem { def, .. } = self.typed.types.kind(residual_callee) else {
            unreachable!("type checking selected `from_residual`");
        };
        let from = self.value(residual_callee, Rvalue::Function(def), node);
        let returned = self.call_value(result, residual_signature, from, residual, node);
        self.consume(flow);
        // Inside a `try` block: `break 'block into_try_type(residual)`.
        let block = self.facts(node).iter().find_map(|&(_, fact)| match fact {
            Fact::Control(target) => Some(target),
            _ => None,
        });
        if let Some(target) = block {
            let frame = self.frame(target);
            if frame.merge != NONE {
                self.store(Place::Local(frame.merge), returned, node);
            }
            self.exit_storage(frame.depth, frame.owned, frame.floors, node);
            self.jump(frame.exit, node);
        } else {
            self.consume(returned);
            self.exit_storage(0, 0, Floors::default(), node);
            self.terminate(Term::Return(returned), node);
        }
        // `Continue(v) => v`.
        self.switch_to(cont, node);
        let output = self.payload(flow_ty, protocol.cont, self.ty(node), place, node);
        self.consume(flow);
        self.finish(node, output);
    }

    /// `try { stmts; tail }` ([`crate::types::tryop`]): a labeled block's
    /// frame for its `?`s' breaks (the `try` node's merge local and
    /// exit), around the inner block whose tail is
    /// `Try::from_output(tail)` (`()` without one): the callee, the tail,
    /// the call, inside the tail's temporaries' scope.
    pub(super) fn try_block(&mut self, node: NodeId, block: NodeId) {
        let Kind::Block { stmts, tail, .. } = self.ast.node(block).kind else {
            unreachable!("type checking reached the try block");
        };
        let merge = self.merge_local(self.ty(node), node);
        let exit = if self.live() {
            self.alloc_block()
        } else {
            NONE
        };
        let depth = self.depth();
        let owned = self.owned_floor();
        let floors = self.floors();
        self.frames().push(Frame {
            node: node.index(),
            header: NONE,
            exit,
            merge,
            depth,
            owned,
            kept: NONE,
            floors,
        });
        self.push(Task::TryBlockEnd { node, depth });
        self.push(Task::BlockEnd { node: block, depth });
        self.push(Task::TailEnd(block));
        self.push(Task::TryOutput(node));
        self.push(match tail {
            Some(tail) => Task::Expr(tail),
            None => Task::Unit(block),
        });
        self.push(Task::MethodCallee(node));
        self.push(Task::TailStart(None));
        for &raw in self.ast.list(stmts).iter().rev() {
            self.push(Task::Stmt(NodeId::from_index(raw)));
        }
    }

    /// A `try` block's `from_output(tail)` once its callee and tail are
    /// evaluated.
    pub(super) fn try_output(&mut self, node: NodeId) {
        let tail = self.pop_result();
        let callee = self.pop_result();
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let v = self.call_value(self.call_result(node), signature, callee, tail, node);
        self.push_result(v);
    }

    /// The call of `callee` on the single argument `arg`.
    pub(super) fn call_value(
        &mut self,
        ty: TyId,
        signature: TyId,
        callee: u32,
        arg: u32,
        node: NodeId,
    ) -> u32 {
        if !self.live() {
            return NONE;
        }
        let at = self.out.args.len() as u32;
        self.out.args.push(1);
        self.out.args.push(arg);
        self.value(
            ty,
            Rvalue::Call {
                signature,
                callee,
                args: at,
            },
            node,
        )
    }

    /// The single field of `variant` of enum `flow_ty`'s value at `place`,
    /// moved out as a value of type `ty`.
    pub(super) fn payload(
        &mut self,
        flow_ty: TyId,
        variant: u32,
        ty: TyId,
        place: Place,
        node: NodeId,
    ) -> u32 {
        let adts = &self.typed.adts;
        let first = adts
            .template_of_ty(&self.typed.types, flow_ty)
            .map_or(0, |adt| {
                adts.variants[adts.adts[adt as usize].first as usize].first
            });
        let field = adts.variants[variant as usize].first - first;
        let at = Place::Projection(self.push_projection(ty, place, ProjKind::Field(field), node));
        self.value(ty, Rvalue::Read(at), node)
    }
}
