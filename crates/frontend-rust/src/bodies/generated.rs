//! Generated bodies ([`crate::types::generated`]): async blocks and
//! functions, `gen` blocks and `#[coroutine]` closures.
//!
//! A generated body's local 0 is its environment by value, whoever
//! resumes it: the body owns its captures, so its exits destroy what is
//! left of them. Local 1 is the input of the activation that entered it:
//! a poll's context, or a coroutine's first resume value. A suspension
//! ends a block ([`Term::Suspend`]); the block the next activation
//! continues at reads that activation's input ([`Rvalue::Resumed`]), and
//! with destruction the block a cancelled body continues at leaves every
//! scope as a `return` does. A body returns and yields its own values:
//! lowering gives its resumer the variant of `Poll`, `Option` or
//! `CoroutineState` that holds one.
//!
//! An `async fn`'s own body only moves its parameters into its future.
//! The future's body first moves each one into a local and binds its
//! pattern, in order (rustc's `let` statements of the desugared body), so
//! they end in reverse order after the body's own storage, whatever the
//! body uses. So does a future of an async closure
//! ([`crate::types::asyncclosure`]), whose last field holds the closure
//! it captures through.

use super::build::Builder;
use super::extended::Floors;
use super::{BodyKind, Place, ProjKind, Role, Rvalue, Term};
use crate::names::NONE;
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::types::ty::{self, TyKind};
use crate::types::{Fact, FnRecord};

/// The generated body being built.
#[derive(Clone, Copy, Debug)]
pub(super) struct Own {
    /// Its root: an async or `gen` block's own statements, where any
    /// other such block is a value.
    root: NodeId,
    /// The local of an async body's context.
    context: u32,
}

impl Builder<'_> {
    /// Whether `node` is the block whose own body is being built.
    pub(super) fn is_own_block(&self, node: NodeId) -> bool {
        self.generated.is_some_and(|g| g.root == node)
    }

    /// Builds the body of closure `id`, a generated one.
    pub(super) fn generated_body(&mut self, id: u32) {
        let typed = self.typed;
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        let (TyKind::Function { params, .. }, TyKind::Function { result, .. }) =
            (typed.types.kind(shape.call), typed.types.kind(shape.sig))
        else {
            return;
        };
        let root = NodeId::from_index(rec.body);
        let signature = BodyKind::Function {
            signature: shape.call,
        };
        self.begin(rec.file, root, signature, rec.def, result);
        if let Some(last) = self.out.bodies.last_mut() {
            last.closure = id;
        }
        let call = typed.types.list(params);
        let env = self.new_local(call[0], Role::Parameter(0), NONE, false, root);
        let input = call.get(1).map(|&ty| (ty, Role::Parameter(1)));
        let inputs = match self.ast.node(NodeId::from_index(rec.node)).kind {
            Kind::Closure { params, .. } => self.ast.list(params),
            _ => &[],
        };
        let written = inputs.first().filter(|_| !shape.is_call_future()).copied();
        let mut context = NONE;
        if let Some((ty, role)) = input {
            let pat = written.map(|raw| match self.ast.node(NodeId::from_index(raw)).kind {
                Kind::Parameter { pat, .. } => pat,
                _ => unreachable!("closure parameters"),
            });
            match pat.map(|pat| (pat, typed.patterns.root(rec.file, pat.index()))) {
                Some((pat, Some(r))) => {
                    let local = self.new_local(ty, role, NONE, false, pat);
                    self.bind_root(r, Place::Local(local), pat);
                }
                Some((pat, None)) => {
                    self.bind(pat, ty, role);
                }
                None => context = self.new_local(ty, role, NONE, true, root),
            }
        }
        let fields = typed.types.list(shape.fields);
        let mut own = root;
        if rec.of_fn {
            let (_, _, item) = self.item(rec.def);
            let ItemKind::Function(sig) = item.kind else {
                unreachable!("a function item");
            };
            self.held_params(self.ast.list(sig.params), env, fields);
        } else if shape.is_call_future() {
            let (&held, _) = fields.split_last().expect("the closure it holds");
            self.held_params(inputs, env, fields);
            let kind = ProjKind::Field(inputs.len() as u32);
            let held = self.push_projection(held, Place::Local(env), kind, root);
            let held = Place::Projection(held);
            self.upvars = Some(self.capture_places(shape.maker, held, root));
            // An async block that is the whole body is a value.
            own = NodeId::from_index(rec.node);
        } else {
            self.upvars = Some(self.capture_places(id, Place::Local(env), root));
        }
        self.generated = Some(Own { root: own, context });
        self.fn_body = Some(root);
        self.run(root);
        self.generated = None;
        self.upvars = None;
    }

    /// Moves the parameters `params` of an `async fn` or an async closure,
    /// the fields `fields` of its future's environment `env`, into locals
    /// their patterns bind.
    fn held_params(&mut self, params: &[u32], env: u32, fields: &[ty::TyId]) {
        let ast = self.ast;
        for (index, &raw) in params.iter().enumerate() {
            let param = NodeId::from_index(raw);
            let Kind::Parameter { pat, .. } = ast.node(param).kind else {
                unreachable!("signatures have only typed parameters");
            };
            let pat = crate::types::drops::receiver_binding(ast, param).unwrap_or(pat);
            let ty = fields[index];
            let kind = ProjKind::Field(index as u32);
            let field = self.push_projection(ty, Place::Local(env), kind, pat);
            let value = self.value(ty, Rvalue::Read(Place::Projection(field)), pat);
            let root = self.typed.patterns.root(self.file, pat.index());
            let local = match root {
                None if !self.is_wildcard(pat) => self.bind(pat, ty, Role::Binding),
                _ => self.new_local(ty, Role::Binding, NONE, false, pat),
            };
            self.store(Place::Local(local), value, pat);
            if let Some(root) = root {
                self.bind_root(root, Place::Local(local), pat);
            }
        }
    }

    /// The own body of `async fn` `f` whose future's body is closure
    /// `id`: the future, every parameter moved into it.
    pub(super) fn async_function(&mut self, f: &FnRecord, id: u32) {
        let typed = self.typed;
        let (file, root) = f.body;
        let root = NodeId::from_index(root);
        let TyKind::Function { params, .. } = typed.types.kind(f.body_signature) else {
            unreachable!("a function signature");
        };
        let future = typed.types.closures[id as usize].ty;
        let signature = BodyKind::Function {
            signature: f.body_signature,
        };
        self.begin(file, root, signature, f.def, future);
        let params = typed.types.list(params);
        let locals: Vec<u32> = (params.iter().enumerate())
            .map(|(index, &ty)| {
                self.new_local(ty, Role::Parameter(index as u32), NONE, false, root)
            })
            .collect();
        let values: Vec<u32> = (params.iter().zip(&locals))
            .map(|(&ty, &local)| self.value(ty, Rvalue::Read(Place::Local(local)), root))
            .collect();
        let v = self.made(future, NONE, &values, root);
        self.consume(v);
        self.body_end(v, root);
        self.finish_chains();
    }

    /// The body of async closure `id`, a call: the future `future` of its
    /// inputs and of the closure, which it borrows as its receiver does,
    /// copies or moves.
    pub(super) fn future_call(&mut self, id: u32, future: u32) {
        let typed = self.typed;
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        let made = typed.types.closures[future as usize];
        let TyKind::Function { params, .. } = typed.types.kind(shape.call) else {
            return;
        };
        let root = NodeId::from_index(rec.body);
        let signature = BodyKind::Function {
            signature: shape.call,
        };
        self.begin(rec.file, root, signature, rec.def, made.ty);
        if let Some(last) = self.out.bodies.last_mut() {
            last.closure = id;
        }
        let params = typed.types.list(params);
        let locals: Vec<u32> = (params.iter().enumerate())
            .map(|(index, &ty)| {
                self.new_local(ty, Role::Parameter(index as u32), NONE, false, root)
            })
            .collect();
        let fields = typed.types.list(made.fields);
        let (&held, inputs) = fields.split_last().expect("the closure it holds");
        let mut values: Vec<u32> = (inputs.iter().zip(&locals[1..]))
            .map(|(&ty, &local)| self.value(ty, Rvalue::Read(Place::Local(local)), root))
            .collect();
        let receiver = Place::Local(locals[0]);
        let place = match held == params[0] {
            true => receiver,
            false => Place::Projection(self.project(params[0], receiver, root)),
        };
        values.push(self.value(held, Rvalue::Read(place), root));
        let v = self.made(made.ty, NONE, &values, root);
        self.consume(v);
        self.body_end(v, root);
        self.finish_chains();
    }

    /// Ends the current block with a suspension at `node` that gives
    /// `value`; the next activation continues here.
    fn suspend(&mut self, value: u32, node: NodeId) {
        if !self.live() {
            return;
        }
        self.consume(value);
        let next = self.alloc_block();
        let cancel = match self.drops {
            true => self.alloc_block(),
            false => NONE,
        };
        self.terminate(
            Term::Suspend {
                value,
                next,
                cancel,
            },
            node,
        );
        if cancel != NONE {
            self.switch_to(cancel, node);
            self.exit_storage(0, 0, Floors::default(), node);
            self.terminate(Term::Cancelled, node);
        }
        self.switch_to(next, node);
    }

    /// `yield value` at `node`, once its value is evaluated: the value of
    /// the expression is the next activation's input.
    pub(super) fn yield_end(&mut self, node: NodeId) {
        let value = self.pop_result();
        self.suspend(value, node);
        let input = self.ty(node);
        let v = match input {
            ty::UNIT => self.unit(node),
            _ => self.value(input, Rvalue::Resumed, node),
        };
        self.finish(node, v);
    }

    /// `operand.await` at `node`, once its `into_future` callee and
    /// operand are evaluated: the future is polled in a local of its own
    /// until it is ready, the body suspending after each pending poll.
    pub(super) fn await_end(&mut self, node: NodeId) {
        let operand = self.pop_result();
        let callee = self.pop_result();
        let typed = self.typed;
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let depth = self.depth();
        let ty = self.call_result(node);
        let future = self.call_value(ty, signature, callee, operand, node);
        let local = self.new_local(ty, Role::Binding, NONE, true, node);
        if local != NONE {
            self.store(Place::Local(local), future, node);
        }
        let header = match self.live() {
            true => self.alloc_block(),
            false => NONE,
        };
        self.enter(node, header);
        // `Future::poll(Pin { pointer: &mut future }, &mut *context)`.
        let (poll, signature) = self.fact(node, |fact| match fact {
            Fact::Poll { callee, signature } => Some((callee, signature)),
            _ => None,
        });
        let TyKind::Function { params, result, .. } = typed.types.kind(signature) else {
            unreachable!("a signature");
        };
        let &[pin, context] = typed.types.list(params) else {
            unreachable!("type checking reached `poll`");
        };
        let (TyKind::FnItem { def, .. }, TyKind::Adt { targs, .. }) =
            (typed.types.kind(poll), typed.types.kind(pin))
        else {
            unreachable!("type checking reached `poll`");
        };
        let callee = self.value(poll, Rvalue::Function(def), node);
        let pointer = typed.types.list(targs)[0];
        let pointer = self.value(pointer, Rvalue::Borrow(Place::Local(local)), node);
        let variant = typed
            .adts
            .template_of_ty(&typed.types, pin)
            .map_or(NONE, |a| typed.adts.adts[a as usize].first);
        let receiver = self.made(pin, variant, &[pointer], node);
        let own = self.generated.expect("a generated body").context;
        let held = Place::Local(own);
        let input = self.project(self.place_ty_or(held, context), held, node);
        let input = self.value(context, Rvalue::Borrow(Place::Projection(input)), node);
        let polled = self.call_values(result, signature, callee, &[receiver, input], node);
        let place = Place::Temporary(polled);
        let known = typed
            .suspension
            .future
            .expect("type checking reached the await");
        let test = Rvalue::IsVariant {
            variant: known.ready,
            place,
        };
        let cond = self.value(ty::BOOL, test, node);
        let (then, els) = match self.live() {
            true => (self.alloc_block(), self.alloc_block()),
            false => (NONE, NONE),
        };
        self.terminate(Term::Branch { cond, then, els }, node);
        self.switch_to(els, node);
        self.consume(polled);
        self.suspend(NONE, node);
        let next = self.value(self.place_ty_or(held, context), Rvalue::Resumed, node);
        self.store(held, next, node);
        self.jump(header, node);
        self.switch_to(then, node);
        let output = self.payload(result, known.ready, self.ty(node), place, node);
        self.consume(polled);
        self.interrupting((output, NONE), |b| b.close(depth, node));
        self.finish(node, output);
    }

    /// The type of `place`, or `ty` where no path reaches this point.
    fn place_ty_or(&self, place: Place, ty: ty::TyId) -> ty::TyId {
        match self.live() {
            true => self.place_ty(place),
            false => ty,
        }
    }

    /// The value of aggregate type `ty`'s `variant` of `fields`.
    pub(super) fn made(&mut self, ty: ty::TyId, variant: u32, fields: &[u32], node: NodeId) -> u32 {
        if !self.live() {
            return NONE;
        }
        let args = self.out.args.len() as u32;
        self.out.args.push(fields.len() as u32);
        self.out.args.extend_from_slice(fields);
        self.value(ty, Rvalue::Aggregate { variant, args }, node)
    }

    /// The call of `callee` on `inputs`.
    pub(super) fn call_values(
        &mut self,
        ty: ty::TyId,
        signature: ty::TyId,
        callee: u32,
        inputs: &[u32],
        node: NodeId,
    ) -> u32 {
        if !self.live() {
            return NONE;
        }
        let args = self.out.args.len() as u32;
        self.out.args.push(inputs.len() as u32);
        self.out.args.extend_from_slice(inputs);
        let rvalue = Rvalue::Call {
            signature,
            callee,
            args,
        };
        self.value(ty, rvalue, node)
    }
}
