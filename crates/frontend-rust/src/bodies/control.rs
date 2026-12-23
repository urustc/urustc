//! Control constructs of a body: `if`, short circuits, loops, labeled
//! blocks and transfers.
//!
//! A construct allocates its blocks on entry, in a fixed order: `if` and
//! `&&`/`||` the true path, the false path and the join; `loop` the header
//! and the exit; `while` the header, the exit and the body; a labeled
//! block its exit. A construct whose paths carry a value creates its merge
//! local before anything else; producing paths store it and the join
//! reads it.
//!
//! Scopes of temporaries: a condition (an `if` or `while` condition, or
//! the left operand of `&&`/`||`) ends its locals before the branch; a
//! branch (an `if` arm or the right operand) ends them after storing the
//! merged value. Both end at the construct's node. Breaks and continues
//! use type checking's recorded target and end the storage they leave; a
//! return ends all of it after its value.

use super::build::{Builder, Frame, Task};
use super::extended::Floors;
use super::{Place, Rvalue, Term};
use crate::names::NONE;
use crate::syntax::{BinOp, Kind, NodeId};
use crate::types::Fact;
use crate::types::ty::{self, TyKind};

/// The true path, the false path and the join of a branch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arms {
    pub then: u32,
    pub els: u32,
    pub join: u32,
}

impl Builder<'_> {
    /// The control constructs and transfers.
    pub(super) fn control(&mut self, node: NodeId) {
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::If { cond, .. } if self.is_chain(cond) => {
                let merge = self.merge_local(self.ty(node), node);
                let arms = self.arms();
                let depth = self.depth();
                self.push(Task::IfChain {
                    node,
                    depth,
                    merge,
                    arms,
                });
                self.open_chain(node);
                self.chain(cond, arms.then, arms.els, depth);
            }
            Kind::While { cond, .. } if self.is_chain(cond) => {
                // The header, the body, then the exit.
                let [header, inner, exit] = match self.live() {
                    true => [(); 3].map(|()| self.alloc_block()),
                    false => [NONE; 3],
                };
                self.enter(node, header);
                let depth = self.depth();
                let owned = self.owned_floor();
                let floors = self.floors();
                self.frames().push(Frame {
                    node: node.index(),
                    header,
                    exit,
                    merge: NONE,
                    depth,
                    owned,
                    kept: NONE,
                    floors,
                });
                self.push(Task::WhileChain { node, depth, inner });
                self.open_chain(node);
                self.chain(cond, inner, exit, depth);
            }
            Kind::If { cond, .. } => {
                let merge = self.merge_local(self.ty(node), node);
                let arms = self.arms();
                self.push(Task::IfCond {
                    node,
                    depth: self.depth(),
                    merge,
                    arms,
                });
                self.open_owned(Some(cond));
                self.push(Task::Expr(cond));
            }
            Kind::Loop(body) => {
                let merge = self.merge_local(self.ty(node), node);
                let (header, exit) = match self.live() {
                    true => (self.alloc_block(), self.alloc_block()),
                    false => (NONE, NONE),
                };
                self.enter(node, header);
                let depth = self.depth();
                let owned = self.owned_floor();
                let floors = self.floors();
                self.frames().push(Frame {
                    node: node.index(),
                    header,
                    exit,
                    merge,
                    depth,
                    owned,
                    kept: NONE,
                    floors,
                });
                self.push(Task::LoopEnd(node));
                self.push_terminating(body);
            }
            Kind::While { cond, .. } => {
                let [header, exit, inner] = match self.live() {
                    true => [(); 3].map(|()| self.alloc_block()),
                    false => [NONE; 3],
                };
                self.enter(node, header);
                let depth = self.depth();
                let owned = self.owned_floor();
                let floors = self.floors();
                self.frames().push(Frame {
                    node: node.index(),
                    header,
                    exit,
                    merge: NONE,
                    depth,
                    owned,
                    kept: NONE,
                    floors,
                });
                self.push(Task::WhileCond { node, depth, inner });
                self.open_owned(Some(cond));
                self.push(Task::Expr(cond));
            }
            Kind::For { iter, .. } => {
                // The source's temporaries live through the loop and end
                // after the hidden iterator (rustc's `DropTemps` around the
                // desugared `match`).
                self.open_owned(None);
                // The `into_iter` callee, its source, then the call.
                self.push(Task::ForInto(node));
                self.push(Task::Expr(iter));
                self.push(Task::MethodCallee(node));
            }
            Kind::Label { body, .. } => {
                self.push(Task::Adjust(node));
                match ast.node(body).kind {
                    Kind::Block { .. } => self.labeled_block(body),
                    _ => self.push(Task::Expr(body)),
                }
            }
            Kind::Return(value) => {
                self.push(Task::Return(node));
                self.push(match value {
                    Some(value) => Task::Expr(value),
                    None => Task::Unit(node),
                });
            }
            Kind::Break { value, .. } => {
                self.push(Task::Break(node));
                if let Some(value) = value {
                    self.push(Task::Expr(value));
                }
            }
            Kind::Continue(_) => {
                let frame = self.frame(self.target(node));
                self.exit_storage(frame.depth, frame.owned, frame.floors, node);
                self.jump(frame.header, node);
                self.finish(node, NONE);
            }
            kind => unreachable!("type checking reached only profile expressions, not {kind:?}"),
        }
    }

    /// Whether a condition is a let chain: a let operand, or a `&&`
    /// with one among its operands.
    pub(super) fn is_chain(&self, cond: NodeId) -> bool {
        let mut stack = vec![cond];
        while let Some(node) = stack.pop() {
            match self.ast.node(node).kind {
                Kind::LetCondition { .. } => return true,
                Kind::Binary {
                    op: BinOp::And,
                    left,
                    right,
                } => stack.extend([left, right]),
                _ => {}
            }
        }
        false
    }

    /// One operand of a condition chain, continuing to `then` when it
    /// holds and to `els` otherwise. A `&&` builds its left operand into
    /// a block for its right one, allocated first; a boolean operand
    /// fails through a block of its own and a let operand through its
    /// decision's failure block, each ending the chain's bindings.
    pub(super) fn chain(&mut self, node: NodeId, then: u32, els: u32, depth: u32) {
        match self.ast.node(node).kind {
            Kind::Binary {
                op: BinOp::And,
                left,
                right,
            } => {
                let mid = self.block_if_live();
                self.push(Task::ChainRight {
                    node: right,
                    then,
                    els,
                    mid,
                    depth,
                });
                self.push(Task::Chain {
                    node: left,
                    then: mid,
                    els,
                    depth,
                });
            }
            Kind::LetCondition { value, .. } => {
                self.push(Task::ChainLet {
                    node,
                    then,
                    els,
                    depth,
                });
                self.operand_place(value);
            }
            _ => {
                let operand = self.depth();
                self.push(Task::ChainBool {
                    node,
                    then,
                    els,
                    depth,
                    operand,
                });
                self.open_owned(Some(node));
                self.push(Task::Expr(node));
            }
        }
    }

    pub(super) fn chain_bool(
        &mut self,
        node: NodeId,
        (then, els): (u32, u32),
        depth: u32,
        operand: u32,
    ) {
        let cond = self.pop_result();
        self.end_operand(node);
        // A guard's merge locals (a `&&` guard's) stay in the guard's
        // storage, ended with its views on failure and at the arm's end,
        // as the reference's are; an `if` condition's end at the branch.
        let guard = self
            .guards
            .last()
            .is_some_and(|g| NodeId::from_index(g.arm.guard) == node);
        if !guard || self.owning_above(operand) {
            self.close(operand, node);
        }
        let exit = self.block_if_live();
        self.terminate(
            Term::Branch {
                cond,
                then,
                els: exit,
            },
            node,
        );
        self.switch_to(exit, node);
        self.chain_exit(depth, node);
        self.jump(els, node);
    }

    pub(super) fn chain_let_end(&mut self, node: NodeId, then: u32, els: u32, depth: u32) {
        let place = self.pop_place();
        let Kind::LetCondition { pat, .. } = self.ast.node(node).kind else {
            unreachable!("a let operand");
        };
        let root = self
            .typed
            .patterns
            .root(self.file, pat.index())
            .expect("type checking selected the let operand's pattern");
        self.place_input(place, root);
        self.chain_let(root, place, (then, els), depth, node);
    }

    pub(super) fn if_chain_end(&mut self, node: NodeId, depth: u32, merge: u32, arms: Arms) {
        self.switch_to(arms.then, node);
        let Kind::If { then, .. } = self.ast.node(node).kind else {
            unreachable!("an if");
        };
        self.push(Task::IfArm {
            node,
            depth,
            merge,
            arms,
            then: true,
        });
        self.push_branch(then);
    }

    pub(super) fn while_chain_end(&mut self, node: NodeId, depth: u32, inner: u32) {
        self.switch_to(inner, node);
        let Kind::While { body, .. } = self.ast.node(node).kind else {
            unreachable!("a while");
        };
        self.push(Task::WhileChainBody { node, depth });
        self.push_terminating(body);
    }

    /// The end of an iteration: the chain's bindings end before the next
    /// test.
    pub(super) fn while_chain_body(&mut self, node: NodeId, depth: u32) {
        self.pop_result();
        self.close_chain(node, depth, node);
        let frame = self.frames().pop().expect("the while frame");
        self.jump(frame.header, node);
        self.switch_to(frame.exit, node);
        let v = self.unit(node);
        self.finish(node, v);
    }

    /// Three blocks of a branch, allocated only where reachable.
    fn arms(&mut self) -> Arms {
        if !self.live() {
            return Arms {
                then: NONE,
                els: NONE,
                join: NONE,
            };
        }
        Arms {
            then: self.alloc_block(),
            els: self.alloc_block(),
            join: self.alloc_block(),
        }
    }

    /// Jumps to a loop header and makes it current.
    pub(super) fn enter(&mut self, node: NodeId, header: u32) {
        self.jump(header, node);
        self.switch_to(header, node);
    }

    /// Type checking's control target of a break or continue.
    fn target(&self, node: NodeId) -> u32 {
        self.fact(node, |fact| match fact {
            Fact::Control(target) => Some(target),
            _ => None,
        })
    }

    /// The value a join produces: the merge local's, or unit.
    pub(super) fn joined(&mut self, node: NodeId, merge: u32) -> u32 {
        if merge == NONE {
            self.unit(node)
        } else {
            self.value(self.ty(node), Rvalue::Read(Place::Local(merge)), node)
        }
    }

    pub(super) fn if_cond(&mut self, node: NodeId, depth: u32, merge: u32, arms: Arms) {
        let cond = self.pop_result();
        self.end_operand(node);
        self.close(depth, node);
        self.terminate(
            Term::Branch {
                cond,
                then: arms.then,
                els: arms.els,
            },
            node,
        );
        self.switch_to(arms.then, node);
        let Kind::If { then, .. } = self.ast.node(node).kind else {
            unreachable!("an if");
        };
        self.push(Task::IfArm {
            node,
            depth: self.depth(),
            merge,
            arms,
            then: true,
        });
        self.push_branch(then);
    }

    pub(super) fn if_arm(&mut self, node: NodeId, depth: u32, merge: u32, arms: Arms, then: bool) {
        let value = self.pop_result();
        self.leave_arm(node, depth, merge, value, arms.join);
        if then {
            self.switch_to(arms.els, node);
            let Kind::If { els, .. } = self.ast.node(node).kind else {
                unreachable!("an if");
            };
            if let Some(els) = els {
                self.push(Task::IfArm {
                    node,
                    depth: self.depth(),
                    merge,
                    arms,
                    then: false,
                });
                self.push_branch(els);
                return;
            }
            self.jump(arms.join, node);
        }
        self.switch_to(arms.join, node);
        let v = self.joined(node, merge);
        self.finish(node, v);
    }

    /// The end of a producing path: stores the merged value, ends the
    /// branch's storage and jumps to the join.
    pub(super) fn leave_branch(
        &mut self,
        node: NodeId,
        depth: u32,
        merge: u32,
        value: u32,
        join: u32,
    ) {
        if merge != NONE {
            self.store(Place::Local(merge), value, node);
        }
        self.close_chain(node, depth, node);
        self.jump(join, node);
    }

    pub(super) fn loop_end(&mut self, node: NodeId) {
        self.pop_result();
        let frame = self.frames().pop().expect("the loop frame");
        self.jump(frame.header, node);
        self.switch_to(frame.exit, node);
        let v = self.joined(node, frame.merge);
        self.finish(node, v);
    }

    /// A `for` loop once its source is evaluated, the reference's
    /// lowering: the `into_iter` call's value moves into a hidden
    /// mutable iterator local; the header (the loop's target) stores
    /// `Iterator::next(&mut iterator)` into a hidden scrutinee local
    /// and tests `Some`, the body block binding the pattern from its
    /// payload, the other path leaving to the exit. Blocks: the header,
    /// the exit, the payload's, then the end's.
    pub(super) fn for_into(&mut self, node: NodeId) {
        let Kind::For { pat, body, .. } = self.ast.node(node).kind else {
            unreachable!("a for loop");
        };
        let source = self.pop_result();
        let callee = self.pop_result();
        let depth = self.depth();
        let iterator = self.for_call(node, callee, source);
        let local = self.new_local(
            self.call_result(node),
            super::Role::Binding,
            NONE,
            true,
            node,
        );
        if local != NONE {
            self.store(Place::Local(local), iterator, node);
        }
        let (header, exit) = match self.live() {
            true => (self.alloc_block(), self.alloc_block()),
            false => (NONE, NONE),
        };
        self.enter(node, header);
        let inner = self.depth();
        let owned = self.owned_floor();
        let floors = self.floors();
        self.frames().push(Frame {
            node: node.index(),
            header,
            exit,
            merge: NONE,
            depth: inner,
            owned,
            kept: NONE,
            floors,
        });
        // `Iterator::next(&mut iterator)`.
        let (next, ..) = self.method_fact(pat);
        let TyKind::FnItem { def, .. } = self.typed.types.kind(next) else {
            unreachable!("type checking selected `next`");
        };
        let callee = self.value(next, Rvalue::Function(def), pat);
        let signature = self.fact(pat, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let formal = match self.typed.types.kind(signature) {
            TyKind::Function { params, .. } => self.typed.types.list(params)[0],
            _ => unreachable!("a signature"),
        };
        let receiver = self.value(formal, Rvalue::Borrow(Place::Local(local)), pat);
        let option = self.call_result(pat);
        let item = self.for_call(pat, callee, receiver);
        let scrutinee = self.new_local(option, super::Role::Binding, NONE, false, pat);
        if scrutinee != NONE {
            self.store(Place::Local(scrutinee), item, pat);
        }
        let some = self.some_variant(option);
        let test = self.value(
            ty::BOOL,
            Rvalue::IsVariant {
                variant: some,
                place: Place::Local(scrutinee),
            },
            pat,
        );
        let (then, els) = match self.live() {
            true => (self.alloc_block(), self.alloc_block()),
            false => (NONE, NONE),
        };
        self.terminate(
            Term::Branch {
                cond: test,
                then,
                els,
            },
            node,
        );
        self.switch_to(els, node);
        self.end_storage(inner, node);
        self.jump(exit, node);
        self.switch_to(then, node);
        // The payload: `Some`'s field.
        let item_ty = self.ty(pat);
        let payload = Place::Projection(self.push_projection(
            item_ty,
            Place::Local(scrutinee),
            super::ProjKind::Field(0),
            pat,
        ));
        match self.typed.patterns.root(self.file, pat.index()) {
            Some(root) => self.bind_root(root, payload, pat),
            None => {
                let bound = self.bind(pat, item_ty, super::Role::Binding);
                if bound != NONE {
                    let value = self.value(item_ty, Rvalue::Read(payload), pat);
                    self.store(Place::Local(bound), value, pat);
                }
            }
        }
        // The body is a terminating scope: rustc's desugared `Some(pat) =>
        // body` arm.
        self.push(Task::ForBody { node, depth });
        self.push_terminating(body);
    }

    /// The call of trait method `callee` on `arg` recorded at `node`
    /// (a `for` loop's `into_iter` or `next`).
    fn for_call(&mut self, node: NodeId, callee: u32, arg: u32) -> u32 {
        if !self.live() {
            return NONE;
        }
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let at = self.out.args.len() as u32;
        self.out.args.push(1);
        self.out.args.push(arg);
        let rvalue = Rvalue::Call {
            signature,
            callee,
            args: at,
        };
        self.value(self.call_result(node), rvalue, node)
    }

    /// The `Some` variant of library `Option` type `option`.
    fn some_variant(&self, option: ty::TyId) -> u32 {
        let adts = &self.typed.adts;
        let def = match self.typed.types.kind(option) {
            TyKind::Adt { def, .. } => def,
            _ => return NONE,
        };
        adts.of_def
            .get(&def)
            .map_or(NONE, |&a| adts.adts[a as usize].first + 1)
    }

    /// The end of a `for` loop's body: its bindings and scrutinee end,
    /// the header follows; the exit ends the hidden iterator, then the
    /// source's temporaries.
    pub(super) fn for_body(&mut self, node: NodeId, depth: u32) {
        self.pop_result();
        let frame = self.frames().pop().expect("the for frame");
        self.close(frame.depth, node);
        self.jump(frame.header, node);
        self.switch_to(frame.exit, node);
        self.close(depth, node);
        self.end_operand(node);
        let v = self.unit(node);
        self.finish(node, v);
    }

    pub(super) fn while_cond(&mut self, node: NodeId, depth: u32, inner: u32) {
        let cond = self.pop_result();
        self.end_operand(node);
        self.close(depth, node);
        let exit = self.frames().last().expect("the while frame").exit;
        self.terminate(
            Term::Branch {
                cond,
                then: inner,
                els: exit,
            },
            node,
        );
        self.switch_to(inner, node);
        let Kind::While { body, .. } = self.ast.node(node).kind else {
            unreachable!("a while");
        };
        self.push(Task::WhileBody(node));
        self.push_terminating(body);
    }

    pub(super) fn while_body(&mut self, node: NodeId) {
        self.pop_result();
        let frame = self.frames().pop().expect("the while frame");
        self.jump(frame.header, node);
        self.switch_to(frame.exit, node);
        let v = self.unit(node);
        self.finish(node, v);
    }

    fn labeled_block(&mut self, node: NodeId) {
        let Kind::Block { stmts, tail, .. } = self.ast.node(node).kind else {
            unreachable!("a labeled block");
        };
        let merge = self.merge_local(self.ty(node), node);
        let exit = if self.live() {
            self.alloc_block()
        } else {
            NONE
        };
        let depth = self.depth();
        let owned = self.owned_floor();
        // Its `super let` bindings belong to the enclosing scope, and so do
        // its tail's temporaries before edition 2024: a break leaves them
        // pending.
        let kept = match self.drops {
            true => self.open_owned_scopes(),
            false => NONE,
        };
        let floors = self.floors();
        self.frames().push(Frame {
            node: node.index(),
            header: NONE,
            exit,
            merge,
            depth,
            owned,
            kept,
            floors,
        });
        self.push(Task::LabeledEnd { node, depth });
        // Its tail has a block tail's temporary scope.
        self.sequence(node, stmts, tail);
    }

    /// The fallthrough of a labeled block: its own adjustments apply to the
    /// fallthrough value only, so a `!` fallthrough keeps the merged result.
    pub(super) fn labeled_end(&mut self, node: NodeId, depth: u32) {
        let value = self.pop_result();
        let value = self.adjust(node, value);
        let frame = self.frames().pop().expect("the block frame");
        self.leave_branch(node, depth, frame.merge, value, frame.exit);
        self.switch_to(frame.exit, node);
        let v = self.joined(node, frame.merge);
        self.push_result(v);
    }

    pub(super) fn return_end(&mut self, node: NodeId) {
        let value = self.pop_result();
        // The returned value belongs to the caller.
        self.consume(value);
        self.exit_storage(0, 0, Floors::default(), node);
        self.terminate(Term::Return(value), node);
        self.finish(node, NONE);
    }

    pub(super) fn break_end(&mut self, node: NodeId) {
        let Kind::Break { value, .. } = self.ast.node(node).kind else {
            unreachable!("a break");
        };
        let value = match value {
            Some(_) => self.pop_result(),
            None => NONE,
        };
        let frame = self.frame(self.target(node));
        if frame.merge != NONE {
            self.store(Place::Local(frame.merge), value, node);
        }
        let floor = self.transfer_floor(&frame);
        self.interrupting((NONE, frame.merge), |b| {
            b.exit_storage(frame.depth, floor, frame.floors, node)
        });
        self.jump(frame.exit, node);
        self.finish(node, NONE);
    }

    /// `left && right` and `left || right`: the right operand runs only on
    /// the path that needs it; the other path stores the left value.
    pub(super) fn short_start(&mut self, node: NodeId, left: NodeId) {
        let merge = self.merge_local(ty::BOOL, node);
        let arms = self.arms();
        self.push(Task::ShortLeft {
            node,
            depth: self.depth(),
            merge,
            arms,
        });
        // Each operand is a terminating scope, but a leading lazy
        // operator, whose own operands already are (rustc's
        // `terminate_lhs`): `see(&temp())`'s temporary ends before the
        // right operand runs, in every edition.
        let lazy = matches!(
            self.ast.node(left).kind,
            Kind::Binary {
                op: BinOp::And | BinOp::Or,
                ..
            }
        );
        self.push_scoped(left, !lazy);
    }

    pub(super) fn short_left(&mut self, node: NodeId, depth: u32, merge: u32, arms: Arms) {
        let left = self.pop_result();
        self.close(depth, node);
        self.terminate(
            Term::Branch {
                cond: left,
                then: arms.then,
                els: arms.els,
            },
            node,
        );
        let Kind::Binary { op, right, .. } = self.ast.node(node).kind else {
            unreachable!("a short circuit");
        };
        let (short, long) = match op {
            BinOp::And => (arms.els, arms.then),
            _ => (arms.then, arms.els),
        };
        // The short path is built after the right operand (the
        // reference's statement order); it emits no values.
        self.switch_to(long, node);
        self.push(Task::ShortRight {
            node,
            depth: self.depth(),
            merge,
            join: arms.join,
            short,
            left,
        });
        self.push_scoped(right, true);
    }

    pub(super) fn short_right(
        &mut self,
        node: NodeId,
        depth: u32,
        merge: u32,
        join: u32,
        (short, left): (u32, u32),
    ) {
        let right = self.pop_result();
        self.leave_branch(node, depth, merge, right, join);
        self.switch_to(short, node);
        self.store(Place::Local(merge), left, node);
        self.jump(join, node);
        self.switch_to(join, node);
        let v = self.joined(node, merge);
        self.finish(node, v);
    }
}
