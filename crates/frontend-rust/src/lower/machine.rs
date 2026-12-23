//! The constant machine (extends it): an initializer's BodyIR executed as
//! a control-flow graph, with the `const fn` bodies it calls.
//!
//! An activation is one body's evaluation ([`Eval`]: its values, places
//! and local slots) at a block and statement. Statements run in block
//! order; a terminator selects the next block (a branch by its
//! condition's bits, a false edge's real successor) or returns the
//! body's value to the caller's call value. A call of a function item
//! with a body (a `const fn`, or a generic one's instance, whose copied
//! body has its type and const arguments substituted: [`crate::monomorphization`])
//! pushes an activation whose parameter locals hold the argument values;
//! constructor calls and the published slice length stay values
//! ([`Lower::ev_value`]). The activations are an explicit stack, so
//! recursion costs no host stack.
//!
//! A local's slot holds its value. A store to the whole local replaces
//! it; a store to a projected place splices the stored writes into the
//! slot, kept sorted by offset from its first such store, so a field or
//! element store or read costs a binary search plus the writes it moves.
//! A shared borrow of a local is a snapshot object (borrow checking keeps
//! the local unchanged while the reference lives, and the reference
//! inside its frame). A borrow after a store to a local that has a
//! snapshot, like a mutable borrow, moves the local into a writable
//! object, its home: the local's storage until its storage ends, which
//! its reads, stores and borrows then address, as do stores through the
//! reference, from any activation. A home's or a mutably borrowed
//! temporary's writes stay sorted, so a store through the reference
//! splices like a projected local store.
//!
//! A union's bytes past its one field, and a local's before a projected
//! store first writes it (only a union field's can), are uninitialized
//! ([`super::image`]); reading a scalar over them, or a `bool` or `char`
//! with an invalid representation, faults.
//!
//! Evaluation is bounded like the reference's: at most [`MAX_FRAMES`]
//! activations (the initializer's included) and [`MAX_STEPS`] evaluated
//! values (the reference counts its expression steps; a value is one, so
//! a loop costs at most as many steps as there) and as many executed
//! terminators. A fault (a limit, an overflow, an out-of-bounds index)
//! is reported at the root of the body executing it.

use super::constdrops::{Destroyed, Drops, Pending};
use super::consteval::{Base, CPlace, EResult, EXPIRED, Eval, Stop, Value, bits_of};
use super::constvalid::Forged;
use super::data::{Permit, Target, Write};
use super::func::Frame;
use super::{Lower, LowerError};
use crate::bodies::{Place, Role, Rvalue, StmtKind, Term};
use crate::lints::longeval;
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;
use crate::types::layout::NULL_CARRIER;
use crate::types::ty::{TyId, TyKind};

/// The most activations one evaluation may hold (the reference's).
pub(super) const MAX_FRAMES: usize = 1024;
/// The most values one evaluation of a course unit may evaluate, and
/// terminators it may execute (the reference's bound on its steps): a
/// hosted one's makes the turns its lint allows ([`longeval`]).
pub(super) const MAX_STEPS: u64 = 8_000_000;

const FRAMES: &str = "constant execution frame limit exceeded";
const STEPS: &str = "constant execution step limit exceeded";
/// A final value holding some bytes of a pointer.
const PARTIAL: &str = "constant image contains partial or misordered pointer provenance";
/// An assignment to a static's place, whole or projected without a
/// dereference: constant execution writes local storage only (the
/// reference's; rustc's "modifying a static's initial value"). A store
/// through a pointer is [`super::constptr::STATIC_WRITE`]'s.
const LOCAL_WRITE: &str = "constant write requires local storage";

/// A local's storage: its value, and whether its writes are sorted by
/// offset.
#[derive(Clone)]
pub(super) struct Slot {
    value: Value,
    sorted: bool,
}

/// One body's evaluation at a block and statement.
struct Activation {
    e: Eval,
    body: usize,
    /// The current block (body-relative) and its next statement.
    block: usize,
    at: u32,
    /// The construct executing, for a stop outside the machine.
    node: u32,
    /// The caller's call value this activation's result defines.
    dst: u32,
    /// A tracked body's caller location.
    location: Option<Value>,
    drops: Drops,
}

/// Where an evaluation halted: why, the body's file and root, and the
/// construct executing.
pub(super) struct Halt {
    pub stop: Stop,
    pub file: u32,
    pub root: u32,
    pub node: u32,
}

/// What a call value runs: a `const fn` body with its arguments, or a
/// `ptr` function the machine executes.
enum Callee {
    Body(usize, Vec<Value>),
    Ptr(usize),
    /// An imported declared intrinsic, by its function item.
    Intrinsic(crate::types::ty::TyId),
    /// Core's drop glue, by its callee value, on a pointer.
    Glue(u32, Value),
}

enum Flow {
    Next,
    /// A `const fn` body to run with these arguments, defining this
    /// call value.
    Call(usize, Vec<Value>, u32),
    Return(Value),
}

/// Executed values and terminators, and the loop turns and calls among
/// them, with how many of those are allowed so far ([`longeval`]), of the
/// evaluation of body `body`.
struct Budget {
    values: u64,
    terms: u64,
    turns: u64,
    allowance: u64,
    body: usize,
}

impl Budget {
    fn new(body: usize) -> Budget {
        Budget {
            values: 0,
            terms: 0,
            turns: 0,
            allowance: longeval::TURNS,
            body,
        }
    }
}

/// An initializer's evaluation: its activations and the steps it has
/// taken. A run stopped for an unevaluated constant or static waits at the
/// statement that reads it and resumes there once it has its value, so a
/// run costs its steps once however many dependencies it waits for.
pub(super) struct Run {
    stack: Vec<Activation>,
    budget: Budget,
    /// The initializer's body, and the first target its run may create.
    body: usize,
    pub(super) first_target: u32,
    /// What it has made of other bytes so far.
    pub(super) forged: Forged,
    /// The first of [`super::data::Data::made_writable`] its run makes.
    first_writable: u32,
    /// Whether the initializer is a constant's (not a static's).
    constant: bool,
}

impl Run {
    /// The initializer's body.
    pub(super) fn body(&self) -> usize {
        self.body
    }
}

impl Lower<'_> {
    /// A fresh run of body `at` (an initializer).
    pub(super) fn start_run(&mut self, at: usize) -> Run {
        let constant = matches!(
            self.b.bodies[at].kind,
            crate::bodies::BodyKind::Initializer(crate::types::InitKind::Const)
        );
        Run {
            stack: vec![self.activation(at, Vec::new(), NONE)],
            budget: Budget::new(at),
            body: at,
            first_target: self.data.targets.len() as u32,
            forged: Forged::default(),
            first_writable: self.data.made_writable.len() as u32,
            constant,
        }
    }

    /// A fresh run of function body `at` with argument values `args`: a
    /// promoted call of a `#[rustc_promotable]` `const fn`.
    pub(super) fn start_call(&mut self, at: usize, args: Vec<Value>) -> Run {
        Run {
            stack: vec![self.activation(at, args, NONE)],
            budget: Budget::new(at),
            body: at,
            first_target: self.data.targets.len() as u32,
            forged: Forged::default(),
            first_writable: self.data.made_writable.len() as u32,
            constant: true,
        }
    }

    /// The fault of final value `value` of `run`: an image holding part
    /// of a pointer, or one reaching, through the objects its run
    /// created, a snapshot of a local whose frame has ended (a dangling
    /// pointer; objects named before the run were checked as their
    /// constants completed, or are promoted values, which borrow no
    /// local). Linear in the run's new objects' writes. A value made of
    /// other bytes is then checked whole ([`super::constvalid`]).
    fn final_fault(&self, run: &Run, value: &[Write]) -> Option<&'static str> {
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut stack: Vec<&[Write]> = vec![value];
        let mut expired = false;
        while let Some(writes) = stack.pop() {
            for w in writes {
                if w.bytes == super::data::FRAGMENT {
                    return Some(PARTIAL);
                }
                let Some((t, _)) = w.target() else {
                    continue;
                };
                if t < run.first_target || seen.insert(t, ()).is_some() {
                    continue;
                }
                expired |= self.data.expiring.contains_key(&t);
                if let Target::Object(inner, _) = &self.data.targets[t as usize] {
                    stack.push(inner);
                }
            }
        }
        if expired {
            return Some(EXPIRED);
        }
        let result = self.b.bodies[run.body].result;
        match self.check_reference_value(result, value) {
            Err(Stop::Fault(fault)) => Some(fault),
            _ => None,
        }
    }

    /// The error for a final value of `run` that holds part of a pointer
    /// or reaches expired storage (the reference's, at the initializer's
    /// root). Once per constant, kept out of the machine's inlined step
    /// loop.
    #[inline(never)]
    pub(super) fn check_final(&self, run: &Run, value: &[Write]) -> Result<(), LowerError> {
        let Some(message) = self.final_fault(run, value) else {
            return Ok(());
        };
        let (file, root) = self.b.bodies[run.body].source;
        Err(self.node_error(file, root, message))
    }

    /// Makes object `t` writable through a mutable pointer.
    pub(super) fn make_writable(&mut self, t: u32) {
        self.data.writable.insert(t, ());
        self.data.made_writable.push(t);
    }

    /// Freezes the writable objects completed run `run` made: its
    /// constant's or static's memory. Runs nest (one waiting for a
    /// constant resumes once that constant completes), so these are the
    /// log's entries since the run began, each frozen once.
    pub(super) fn freeze(&mut self, run: &Run) {
        let first = run.first_writable as usize;
        if first >= self.data.made_writable.len() {
            return;
        }
        for t in self.data.made_writable.drain(first..) {
            if self.data.writable.remove(&t).is_some() {
                self.data.frozen.insert(t, ());
            }
        }
    }

    /// Runs `run` to the value its initializer returns; a [`Stop::Need`]
    /// halt leaves it resumable.
    pub(super) fn run_body(&mut self, run: &mut Run) -> Result<Value, Halt> {
        let Run {
            stack,
            budget,
            constant,
            ..
        } = run;
        loop {
            let flow = self.advance(stack.last_mut().expect("an active body"), budget);
            // An allowance holds for one statement.
            self.data.allow_static_only = false;
            let flow = match flow {
                Ok(flow) => flow,
                // A static's evaluation makes static-only reads outside
                // inline constants: the statement runs again, allowed. A
                // constant context's faults (a constant's evaluation, or
                // an inline constant's).
                Err(Stop::StaticOnly(_)) if !*constant && !self.in_inline_const(stack) => {
                    self.data.allow_static_only = true;
                    continue;
                }
                Err(stop) => {
                    let stop = match stop {
                        Stop::StaticOnly(message) => Stop::Fault(message),
                        stop => stop,
                    };
                    return Err(self.stopped(stack, stop));
                }
            };
            match flow {
                Flow::Next => {}
                Flow::Call(body, args, dst) => {
                    if stack.len() >= MAX_FRAMES {
                        let root = self.b.bodies[body].source.1;
                        return Err(self.halt(body, root, Stop::Fault(FRAMES)));
                    }
                    let top = stack.last().expect("a caller");
                    let at = (self.b.bodies[top.body].source.0, top.node);
                    if let Err(stop) = self.turn(budget, at) {
                        return Err(self.halt(top.body, top.node, stop));
                    }
                    let location = match self.body_tracks(body) {
                        true => Some(self.machine_location(stack.last().expect("a caller"))?),
                        false => None,
                    };
                    stack.push(Activation {
                        location,
                        ..self.activation(body, args, dst)
                    });
                }
                Flow::Return(value) => {
                    let done = stack.pop().expect("an active body");
                    self.end_storage(done.e.serial);
                    self.end_eval(done.e);
                    match stack.last_mut() {
                        // (A destructor's result defines no value.)
                        Some(_) if done.dst == NONE => {}
                        Some(caller) => {
                            caller.e.vals.insert(done.dst, value);
                        }
                        None => return Ok(value),
                    }
                }
            }
        }
    }

    /// An error for a stop of the innermost activation. One in an imported
    /// body is its caller's: the call in the innermost body of this crate.
    #[cold]
    fn stopped(&self, stack: &[Activation], stop: Stop) -> Halt {
        let local = |a: &&Activation| a.e.frame.file < crate::bodies::IMPORTED_FILE;
        let top = stack.last().expect("an active body");
        match stack.iter().rfind(local) {
            Some(a) if a.body != top.body => Halt {
                stop,
                file: a.e.frame.file,
                root: a.node,
                node: a.node,
            },
            _ => self.halt(top.body, top.node, stop),
        }
    }

    /// An error for a stop at `node` of body `at`: a fault is reported at
    /// the body's root.
    pub(super) fn halt(&self, at: usize, node: u32, stop: Stop) -> Halt {
        let (file, root) = self.b.bodies[at].source;
        Halt {
            stop,
            file,
            root,
            node,
        }
    }

    /// An error at node `node` of file `file`.
    pub(super) fn node_error(&self, file: u32, node: u32, message: &'static str) -> LowerError {
        // An imported template's nodes are its provider's: the error
        // names the body ([`crate::bodies::IMPORTED_FILE`]).
        let Some(source) = self.k.files.get(file as usize) else {
            return LowerError::new(file, 0, message);
        };
        LowerError::new(
            file,
            source.ast.node(NodeId::from_index(node)).span.lo,
            message,
        )
    }

    /// A fresh activation of body `at`, its parameters holding `args`.
    fn activation(&mut self, at: usize, args: Vec<Value>, dst: u32) -> Activation {
        let record = self.b.bodies[at];
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        let frame = Frame {
            file: record.source.0,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            result: record.result,
        };
        let mut e = self.begin_eval(frame);
        e.machine = true;
        self.data.activations += 1;
        e.serial = self.data.activations;
        for (l, local) in self.b.locals[locals].iter().enumerate() {
            if let Role::Parameter(i) = local.role
                && let Some(value) = args.get(i as usize)
            {
                let slot = Slot {
                    value: Value::clone(value),
                    sorted: false,
                };
                e.locals.insert(l as u32, slot);
            }
        }
        Activation {
            e,
            body: at,
            block: 0,
            at: self.b.blocks[blocks.start].first,
            node: record.source.1,
            dst,
            location: None,
            drops: self.const_drops(at),
        }
    }

    /// The caller location a call or `caller_location` of activation
    /// `top` at its current node passes: its own, or its site's.
    fn machine_location(&mut self, top: &Activation) -> Result<Value, Halt> {
        if let Some(location) = &top.location {
            return Ok(Value::clone(location));
        }
        match self.location_pointer(top.e.frame.file, top.node) {
            Ok(writes) => Ok(Value::new(writes)),
            Err(message) => Err(self.halt(top.body, top.node, Stop::Fault(message))),
        }
    }

    /// Executes the activation's next statement or its block's
    /// terminator.
    fn advance(&mut self, top: &mut Activation, budget: &mut Budget) -> EResult<Flow> {
        if let Some(next) = top.drops.queue.pop() {
            return self.destroy(top, next, budget);
        }
        let block = self.b.blocks[top.e.frame.blocks + top.block];
        if top.at >= block.end {
            budget.terms += 1;
            self.check_steps(budget.terms)?;
            top.node = block.source;
            let from = top.block;
            let flow = self.follow(top, block.term)?;
            if matches!(flow, Flow::Next) && top.block <= from {
                let file = self.b.bodies[top.body].source.0;
                let target = self.b.blocks[top.e.frame.blocks + top.block].source;
                self.turn(budget, (file, target))?;
            }
            return Ok(flow);
        }
        let stmt = self.b.stmts[top.at as usize];
        let (at, values) = (top.at, budget.values);
        top.at += 1;
        top.node = stmt.source;
        let flow = match stmt.kind {
            StmtKind::Drop { place, .. } => {
                let state = (&mut top.e, &mut top.drops);
                self.const_drop(state, (top.body, at), place)
                    .map(|()| Flow::Next)
            }
            kind => self.statement(top, kind, budget),
        };
        // A statement that needs an unevaluated constant runs again when
        // the run resumes (or, making a static-only read, once allowed).
        if let Err(Stop::Need(_) | Stop::StaticOnly(_)) = flow {
            top.at = at;
            budget.values = values;
        } else if !top.drops.flags.is_empty() {
            self.const_flags(&mut top.drops, top.body, at);
        }
        flow
    }

    fn check_steps(&self, steps: u64) -> EResult<()> {
        match steps > MAX_STEPS && !self.k.hosted {
            true => Err(Stop::Fault(STEPS)),
            false => Ok(()),
        }
    }

    /// Counts one loop turn or call, at construct `at` ([`longeval`]).
    fn turn(&self, budget: &mut Budget, at: (u32, u32)) -> EResult<()> {
        budget.turns += 1;
        if budget.turns < budget.allowance || !self.k.hosted {
            return Ok(());
        }
        let (file, root) = self.b.bodies[budget.body].source;
        let root = Some((file, NodeId::from_index(root)));
        let at = (at.0, NodeId::from_index(at.1));
        if let Some(sites) = self.sites {
            let turns = budget.turns;
            budget.allowance = longeval::allowance(self.k, sites.expansion, root, at, turns)
                .map_err(Stop::Fault)?;
        }
        Ok(())
    }

    /// Runs entry `next` of the activation's destructions.
    fn destroy(
        &mut self,
        top: &mut Activation,
        next: Pending,
        budget: &mut Budget,
    ) -> EResult<Flow> {
        budget.terms += 1;
        self.check_steps(budget.terms)?;
        let left = top.drops.queue.len();
        match self.const_destroy((&top.e, &mut top.drops.queue), next) {
            Ok(Destroyed::Done) => Ok(Flow::Next),
            Ok(Destroyed::Call(body, this)) => Ok(Flow::Call(body, vec![this], NONE)),
            Err(stop) => {
                // (It runs again when the run resumes.)
                top.drops.queue.truncate(left);
                top.drops.queue.push(next);
                Err(stop)
            }
        }
    }

    /// Executes statement `kind` of the activation.
    fn statement(
        &mut self,
        top: &mut Activation,
        kind: StmtKind,
        budget: &mut Budget,
    ) -> EResult<Flow> {
        match kind {
            StmtKind::Value(id) => {
                budget.values += 1;
                self.check_steps(budget.values)?;
                if !top.e.temporaries.is_empty() {
                    top.e.temporaries.remove(&id);
                }
                match self.const_call(&top.e, id)? {
                    Some(Callee::Glue(callee, pointer)) => {
                        self.const_glue_call(&mut top.drops, callee, &pointer)?;
                        top.e.vals.insert(id, Value::default());
                        return Ok(Flow::Next);
                    }
                    Some(Callee::Body(body, args)) => return Ok(Flow::Call(body, args, id)),
                    Some(Callee::Ptr(k)) => {
                        let value = self.ev_ptr_call(&top.e, id, k)?;
                        top.e.vals.insert(id, value);
                        return Ok(Flow::Next);
                    }
                    Some(Callee::Intrinsic(item)) if self.is_caller_location(item) => {
                        let value = self.machine_location(top).map_err(|halt| halt.stop)?;
                        top.e.vals.insert(id, value);
                        return Ok(Flow::Next);
                    }
                    Some(Callee::Intrinsic(item)) => {
                        let value = self.ev_source_intrinsic(&top.e, id, item)?;
                        top.e.vals.insert(id, value);
                        return Ok(Flow::Next);
                    }
                    None => {}
                }
                let value = self.b.values[top.e.frame.values + id as usize];
                if let Rvalue::Borrow(place) = value.rvalue
                    && (self.homes_borrow(top.e.frame, value.ty, place)
                        || self.outdated_snapshot(&top.e, place))
                {
                    self.home(&mut top.e, place)?;
                }
                let value = self.ev_value(&top.e, id)?;
                top.e.vals.insert(id, value);
            }
            StmtKind::Project(p) => {
                let place = self.ev_project(&top.e, p)?;
                top.e.places.insert(p, place);
            }
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(top.e.frame.projections, proj, steps, &mut chain);
                for p in chain {
                    let place = self.ev_project(&top.e, p)?;
                    top.e.places.insert(p, place);
                }
            }
            StmtKind::Store { place, value } => self.ev_store(&mut top.e, place, value)?,
            StmtKind::Dead(l) => self.end_local(&mut top.e, l),
            // A block's end: its locals from `last` back to `first` along
            // their storage links, each as its `Dead`.
            StmtKind::EndStorage { first, last } => {
                let mut l = last;
                while l != NONE {
                    self.end_local(&mut top.e, l);
                    if l == first {
                        break;
                    }
                    l = self.b.locals[top.e.frame.locals + l as usize].parent;
                }
            }
            StmtKind::Live(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_) => {}
            StmtKind::Drop { .. } => unreachable!("a destruction is the caller's"),
            // A guard's view holds the address of its binding's place (a
            // local's is a snapshot: a guard cannot change it).
            StmtKind::BindView(at) => {
                let view = self.b.view_binds[at as usize];
                let p = self.ev_place(&top.e, view.place)?;
                let place_ty = self.place_type(top.e.frame, view.place);
                let address = self.ev_address(&top.e, p, crate::types::ty::UNIT, place_ty)?;
                let slot = Slot {
                    value: Value::new(address),
                    sorted: true,
                };
                top.e.locals.insert(view.view, slot);
            }
        }
        Ok(Flow::Next)
    }

    /// Follows terminator `term`.
    fn follow(&self, top: &mut Activation, term: Term) -> EResult<Flow> {
        let next = match term {
            Term::Jump(next)
            | Term::FalseEdge { real: next, .. }
            | Term::Unwind { next, .. }
            | Term::Cleanup { next, .. } => next,
            Term::Branch { cond, then, els } => {
                let cond = top.e.vals.get(cond).ok_or(Stop::Unsupported)?;
                if bits_of(cond) != 0 { then } else { els }
            }
            Term::Return(value) => {
                let value = top.e.vals.get(value).ok_or(Stop::Unsupported)?;
                return Ok(Flow::Return(Value::clone(value)));
            }
            Term::Unreachable
            | Term::Open
            | Term::Resume
            | Term::Suspend { .. }
            | Term::Cancelled => return Err(Stop::Unsupported),
        };
        top.block = next as usize;
        top.at = self.b.blocks[top.e.frame.blocks + top.block].first;
        Ok(Flow::Next)
    }

    /// The body and argument values of call value `id` when it calls a
    /// function item with a body, or the `ptr` function it calls; a
    /// constructor's or the slice length's call is a value.
    fn const_call(&self, e: &Eval, id: u32) -> EResult<Option<Callee>> {
        let Rvalue::Call { callee, args, .. } = self.b.values[e.frame.values + id as usize].rvalue
        else {
            return Ok(None);
        };
        let at = e.frame.values + callee as usize;
        let Some((def, item)) = self.callee_item(e.frame, callee) else {
            return Ok(None);
        };
        if def == self.k.library.slice_len || self.is_ctor(def) {
            return Ok(None);
        }
        if let Some(k) = self.k.ptr_fn_index(def) {
            return Ok(Some(Callee::Ptr(k)));
        }
        if self.k.imported.starts_panic(def) {
            return Err(self.panic_fault(e, args));
        }
        if def == self.typed.drop_glue
            && self.mono.drop_glue.contains_key(&(at as u32))
            && let Some(pointer) = self.arg_list(args).first().and_then(|o| e.vals.get(*o))
        {
            return Ok(Some(Callee::Glue(at as u32, Value::clone(pointer))));
        }
        let body = self.sym_body(at, item);
        // `const_eval_select` runs its compile-time function; a
        // fallback body it is written with has no instance (mono
        // demands the runtime function instead).
        if body == NONE && super::evalselect::is_eval_select(self.k, self.typed, def) {
            let (body, args) = self.eval_select_const(e, args)?;
            return Ok(Some(Callee::Body(body, args)));
        }
        // A declared intrinsic, imported or the crate's own.
        if body == NONE && super::declared_intrinsic(self.k, def)
            || super::declintrinsic::is_overflow_checks(self.k, self.typed, def)
            || super::declintrinsic::is_guaranteed_cmp(self.k, self.typed, def)
        {
            return Ok(Some(Callee::Intrinsic(item)));
        }
        if body == NONE && self.k.imported.contains(def) {
            return Err(Stop::Fault(crate::metadata::IMPORTED_BODY));
        }
        if body == NONE {
            return Ok(None);
        }
        let args = self.arg_list(args).iter();
        let args = args.map(|o| e.vals.get(*o).cloned().ok_or(Stop::Unsupported));
        Ok(Some(Callee::Body(
            body as usize,
            args.collect::<EResult<_>>()?,
        )))
    }

    /// The body function item value `at` (of type `ty`) runs: its
    /// instance's or its own, else [`NONE`].
    pub(super) fn sym_body(&self, at: usize, ty: TyId) -> u32 {
        match self.item_sym(at, ty) {
            Some(sym) => self.symbol_body(sym),
            None => NONE,
        }
    }

    /// Stores value `value` at `place`: a local (or its home), or a place
    /// projected from one or from a writable object.
    fn ev_store(&mut self, e: &mut Eval, place: Place, value: u32) -> EResult<()> {
        let mut stored = e.vals.get(value).cloned().ok_or(Stop::Unsupported)?;
        let mut size = self
            .typed
            .layouts
            .get(self.b.values[e.frame.values + value as usize].ty)
            .size;
        let p = match place {
            Place::Local(l) if !e.homes.contains_key(&l) => {
                let slot = Slot {
                    value: stored,
                    sorted: false,
                };
                e.locals.insert(l, slot);
                return Ok(());
            }
            Place::Local(l) => {
                size = self
                    .typed
                    .layouts
                    .get(self.b.locals[e.frame.locals + l as usize].ty)
                    .size;
                CPlace {
                    base: Base::Local(l),
                    offset: 0,
                    len: u64::MAX,
                    permit: Permit::ANY,
                    raw: super::consteval::Raw::No,
                }
            }
            // A static's place, whole or projected with no dereference,
            // once formed (`S = v` after `let v = S` was left
            // unevaluated, now that a static's run reads a `static mut`).
            Place::Projection(p) => {
                let formed = self.ev_formed(e, p)?;
                if self.static_rooted(e.frame, p) {
                    return Err(Stop::Fault(LOCAL_WRITE));
                }
                formed
            }
            Place::Static(_) => return Err(Stop::Fault(LOCAL_WRITE)),
            Place::Temporary(_) => return Err(Stop::Unsupported),
        };
        let writes = match e.base(p.base) {
            Base::Local(l) => {
                let local_size = self
                    .typed
                    .layouts
                    .get(self.b.locals[e.frame.locals + l as usize].ty)
                    .size;
                let slot = e.locals.get_or_insert_with(l, || Slot {
                    value: Value::new(uninitialized(local_size)),
                    sorted: true,
                });
                let writes = slot.value.writes_mut();
                if !slot.sorted {
                    writes.sort_unstable_by_key(|w| w.offset);
                    slot.sorted = true;
                }
                writes
            }
            Base::Target(t) => {
                // A store checks the storage's permission, then a raw
                // place's bounds and alignment (a misaligned store to a
                // static or through a shared reference is the
                // permission's fault).
                if self.expired(t) {
                    return Err(Stop::Fault(EXPIRED));
                }
                self.check_store(t, p.permit, (p.offset, size))?;
                if p.raw != super::consteval::Raw::No {
                    self.check_raw_access(p, size, true)?;
                    let ty = self.b.values[e.frame.values + value as usize].ty;
                    stored = self.forge_store((t, p.offset), ty, stored)?;
                }
                match &mut self.data.targets[t as usize] {
                    Target::Object(value, _) => value.writes_mut(),
                    _ => return Err(Stop::Unsupported),
                }
            }
            // An address without provenance faults.
            Base::Address => {
                self.check_raw_access(p, size, true)?;
                return Err(Stop::Unsupported);
            }
            _ => return Err(Stop::Unsupported),
        };
        super::image::splice(writes, p.offset, size, &stored).ok_or(Stop::Unsupported)
    }

    /// Whether projection `p` selects from a static's place with no
    /// dereference ([`LOCAL_WRITE`] for a store; a store through a pointer
    /// checks its target's permission).
    fn static_rooted(&self, frame: Frame, mut p: u32) -> bool {
        loop {
            let proj = self.b.projections[frame.projections + p as usize];
            if matches!(proj.kind, crate::bodies::ProjKind::Deref { .. }) {
                return false;
            }
            match proj.base {
                Place::Projection(base) => p = base,
                Place::Static(_) => return true,
                Place::Local(_) | Place::Temporary(_) => return false,
            }
        }
    }

    /// The local, temporary or static `place` selects from, unless through
    /// a dereference.
    fn selected_root(&self, frame: super::func::Frame, mut place: Place) -> Option<Place> {
        while let Place::Projection(p) = place {
            let proj = self.b.projections[frame.projections + p as usize];
            if matches!(proj.kind, crate::bodies::ProjKind::Deref { .. }) {
                return None;
            }
            place = proj.base;
        }
        Some(place)
    }

    /// Whether the local `place` selects from changed since its latest
    /// snapshot. Another snapshot at each turn of `while i < a.len() { a[i]
    /// = i; i += 1; }` would hold a copy of the whole array.
    fn outdated_snapshot(&self, e: &Eval, place: Place) -> bool {
        let Some(Place::Local(l)) = self.selected_root(e.frame, place) else {
            return false;
        };
        let snapshots = self.data.local_objects.get(&(e.serial, l));
        let Some(&latest) = snapshots.and_then(|objects| objects.last()) else {
            return false;
        };
        match (&self.data.targets[latest as usize], e.locals.get(l)) {
            (Target::Object(held, _), Some(slot)) => !held.is(&slot.value),
            _ => false,
        }
    }

    /// Moves the local `place` selects from, unless through a
    /// dereference, into its home, once.
    pub(super) fn home(&mut self, e: &mut Eval, place: Place) -> EResult<()> {
        let l = match self.selected_root(e.frame, place) {
            Some(Place::Local(l)) => l,
            Some(Place::Temporary(v)) => return self.temporary_home(e, v),
            _ => return Ok(()),
        };
        if e.homes.contains_key(&l) {
            return Ok(());
        }
        let local_ty = self.b.locals[e.frame.locals + l as usize].ty;
        let mut writes = match e.locals.remove(l) {
            Some(slot) => slot.value.into_writes(),
            None => uninitialized(self.typed.layouts.get(local_ty).size),
        };
        writes.sort_unstable_by_key(|w| w.offset);
        let target = self.target(Target::Object(Value::new(writes), local_ty));
        self.data.expiring.insert(target, ());
        self.make_writable(target);
        self.record_object(e, l, target);
        e.homes.insert(l, target);
        Ok(())
    }

    /// Whether a borrow of type `t` of `place` moves its local into a
    /// home: a mutable borrow's, a raw pointer's (writes through a
    /// `*const` cast to `*mut` reach the local) or a shared borrow of
    /// interior-mutable storage.
    fn homes_borrow(&self, frame: super::func::Frame, t: TyId, place: Place) -> bool {
        match self.typed.types.kind(t) {
            TyKind::Reference { mutable: true, .. } | TyKind::Pointer { .. } => true,
            TyKind::Reference { mutable: false, .. } => self
                .typed
                .layouts
                .get(self.place_type(frame, place))
                .interior_mutable(),
            _ => false,
        }
    }

    /// Records object `target` as storage of local `l` of `e`'s
    /// activation: the local's first object is the allocation the others
    /// share, and all expire with the local's storage.
    fn record_object(&mut self, e: &Eval, l: u32, target: u32) {
        let objects = self.data.local_objects.entry((e.serial, l)).or_default();
        match objects.first() {
            Some(&first) => {
                self.data.origin.insert(target, first);
            }
            // The running activations' locals with objects, innermost
            // last: a finished activation's are the log's tail.
            None => self.data.object_log.push((e.serial, l)),
        }
        objects.push(target);
    }

    /// Ends local `l`'s storage in `e`'s activation: its home ends, as do
    /// its snapshots (a later live range is fresh storage).
    fn end_local(&mut self, e: &mut Eval, l: u32) {
        e.homes.remove(&l);
        // (Only an activation with objects has the log's tail.)
        if self
            .data
            .object_log
            .last()
            .is_some_and(|&(s, _)| s == e.serial)
            && let Some(objects) = self.data.local_objects.remove(&(e.serial, l))
        {
            self.data.dead.extend(objects.into_iter().map(|t| (t, ())));
        }
    }

    /// Ends the storage of the locals of finished activation `serial`:
    /// its entries at the log's tail (a local whose storage ended before
    /// has none left).
    fn end_storage(&mut self, serial: u32) {
        while let Some(&(s, l)) = self.data.object_log.last()
            && s == serial
        {
            self.data.object_log.pop();
            if let Some(objects) = self.data.local_objects.remove(&(s, l)) {
                self.data.dead.extend(objects.into_iter().map(|t| (t, ())));
            }
        }
    }

    /// The innermost inline constant (`const { .. }`, the body itself
    /// included) holding node `node` of the body rooted at `root`: its
    /// own evaluation for the reference, so a constant context and the
    /// root a fault there is reported at. A walk down the nodes whose
    /// spans hold `node`'s, on the rare paths only.
    pub(super) fn inline_const_root(&self, file: u32, root: u32, node: u32) -> Option<u32> {
        use crate::syntax::{BlockFlavor, Kind};
        // An imported template has no syntax here.
        let ast = &self.k.files.get(file as usize)?.ast;
        let span = ast.node(NodeId::from_index(node)).span;
        let inline = |n: NodeId| {
            matches!(
                ast.node(n).kind,
                Kind::Block {
                    flavor: BlockFlavor::Const,
                    ..
                }
            )
        };
        let mut at = NodeId::from_index(root);
        let mut found = inline(at).then_some(root);
        let mut children = Vec::new();
        while at.index() != node {
            children.clear();
            crate::names::walk::children(ast, at, &mut children);
            let holds = |&&c: &&NodeId| {
                let s = ast.node(c).span;
                s.lo <= span.lo && span.hi <= s.hi
            };
            let Some(&next) = children.iter().find(holds) else {
                break;
            };
            if inline(next) {
                found = Some(next.index());
            }
            at = next;
        }
        found
    }

    /// Whether an activation of `stack` executes inside an inline
    /// constant of its body (a constant context).
    fn in_inline_const(&self, stack: &[Activation]) -> bool {
        stack.iter().any(|a| {
            let (file, root) = self.b.bodies[a.body].source;
            self.inline_const_root(file, root, a.node).is_some()
        })
    }

    /// Whether `t` is a mutable reference or pointer.
    pub(super) fn mutable_pointer(&self, t: TyId) -> bool {
        matches!(
            self.typed.types.kind(t),
            TyKind::Reference { mutable: true, .. } | TyKind::Pointer { mutable: true, .. }
        )
    }

    /// The `size` bytes at `offset` of local `l`'s slot (zero before its
    /// first store).
    pub(super) fn read_local(&self, e: &Eval, l: u32, offset: u64, size: u64) -> EResult<Value> {
        let Some(slot) = e.locals.get(l) else {
            return Ok(Value::default());
        };
        let local_ty = self.b.locals[e.frame.locals + l as usize].ty;
        if offset == 0 && size >= self.typed.layouts.get(local_ty).size {
            return Ok(Value::clone(&slot.value));
        }
        let read = match slot.sorted {
            true => super::image::part(&slot.value, offset, size),
            false => slot.value.part(offset, size),
        };
        read.ok_or(Stop::Fault(super::consteval::POINTER_BYTES))
    }

    /// A shared reference's snapshot of local `l`: a fresh object, or
    /// the latest one while the local holds the same value (a mutable
    /// borrow addresses the local's home).
    pub(super) fn borrow_local(&mut self, e: &Eval, l: u32, t: TyId) -> EResult<u32> {
        if self.mutable_pointer(t) {
            return Err(Stop::Unsupported);
        }
        let local_ty = self.b.locals[e.frame.locals + l as usize].ty;
        let value = self.read_local(e, l, 0, u64::MAX)?;
        // The local's latest snapshot while its value is unchanged.
        let latest = self
            .data
            .local_objects
            .get(&(e.serial, l))
            .and_then(|objects| objects.last());
        if let Some(&t) = latest
            && let Target::Object(held, _) = &self.data.targets[t as usize]
            && held.is(&value)
        {
            return Ok(t);
        }
        let target = self.target(Target::Object(value, local_ty));
        self.data.expiring.insert(target, ());
        self.record_object(e, l, target);
        Ok(target)
    }

    /// Whether the enum at place `p` of type `t` holds `variant`: its tag
    /// (a niche-encoded enum's niche) read.
    pub(super) fn ev_is_variant(
        &mut self,
        e: &Eval,
        variant: u32,
        p: CPlace,
        t: TyId,
    ) -> EResult<bool> {
        let layout = *self.typed.layouts.get(t);
        if layout.tag == NONE {
            return Err(Stop::Unsupported);
        }
        let size = self.typed.layouts.get(layout.tag).size;
        let at = CPlace {
            offset: p.offset + u64::from(layout.tag_offset),
            ..p
        };
        let tag = self.ev_read(e, at, size)?;
        let adts = &self.typed.adts;
        let mask = u128::MAX >> (128 - 8 * size.clamp(1, 16));
        if layout.flags & NULL_CARRIER != 0 {
            let Some(carrier) = self.typed.layouts.carrier(t) else {
                return Err(Stop::Unsupported);
            };
            let held = self.carried_variant(layout.tag, &tag, carrier);
            return Ok(held == adts.variant_index(variant));
        }
        Ok(bits_of(&tag) == adts.discrs[variant as usize] & mask)
    }
}

/// A value of `size` uninitialized bytes.
fn uninitialized(size: u64) -> Vec<Write> {
    if size == 0 {
        Vec::new()
    } else {
        vec![Write::uninit(0, size)]
    }
}
