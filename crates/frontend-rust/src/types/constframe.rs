//! The typer's constant machine: `const fn` calls, statement blocks,
//! locals, assignments and loops on the constant evaluator
//! ([`super::discr`]), for the values typing needs before lowering (repeat
//! counts, array lengths, const arguments) and the constants view.
//!
//! Lowering runs the same initializers on the BodyIR machine
//! ([`crate::lower`]'s `machine`); this one walks the typed syntax with the
//! same bounds and fault positions:
//!
//! - A call of a typed `const fn` item with a body pushes a frame binding
//!   its parameters to the argument values and its generic parameters to
//!   their arguments, as a machine environment over the caller's
//!   ([`super::consttype`]: a frame's parameters, projections and
//!   associated constants resolve through it), then evaluates the body
//!   block. A callee whose body is not typed yet (an early evaluation
//!   before the main body loop reaches it) is typed first and the
//!   evaluation resumed.
//! - A block with statements runs them in order in a scope of its own; one
//!   outside any call is a body of its own (an initializer's or a repeat
//!   count's statement block).
//! - A fault (overflow, a zero divisor, a shift or index out of range, a
//!   limit) is reported at the root of the innermost body executing it:
//!   the callee's body block, or a statement block outside any call.
//! - At most [`MAX_FRAMES`] activations (the evaluation's own included)
//!   and [`MAX_STEPS`] steps: each evaluated expression, statement and
//!   loop iteration is one, and copying or materializing `n` cells of
//!   storage costs `n / 2` more (the reference's charge: a copy of a
//!   1,000-element array costs 500 steps whatever its element type).
//! - A local holds its value; its products are copied into storage of
//!   its own when bound, so a field or element store writes that storage
//!   in place (borrow checking keeps shared references from observing
//!   it). An assignment of a product of the same shape writes the
//!   local's storage in place too; another product or a reference stored
//!   into a slot is an escape.
//! - Storage is bounded: one evaluation's machine holds at most
//!   [`MAX_CELLS`] arena cells (the reference's bound on materialized
//!   storage: a store into `[0u8; 1 << 22]` exceeds it). A loop iteration
//!   with no escape releases the cells it allocated, and a finished root
//!   keeps only its value's cells ([`Eval::settle`]), so retained storage
//!   is the live values, not the steps' copies.
//! - Locals are a shadow stack with a slot per binding definition, so a
//!   read is a map lookup and a scope's exit restores the shadowed slots.

use std::cell::RefCell;

use super::Fact;
use super::consttype::{EnvMark, Envs, MTy};
use super::discr::{Arena, EResult, Eval, NOT_CONSTANT, Stop, Value};
use super::ty::{self, TyId, TyKind};
use crate::lints::longeval;
use crate::literal::IntTy;
use crate::names::{DefKind, FxMap, NONE, node_key, walk};
use crate::syntax::{BinOp, BlockFlavor, ItemKind, Kind, ListId, NodeId, OptSpan, Shape};

/// The most activations one evaluation may hold (the BodyIR machine's,
/// the reference's).
pub(super) const MAX_FRAMES: usize = 1024;
/// The most steps one evaluation of a course unit may take: a hosted one's
/// takes the turns its lint allows ([`crate::lints::longeval`]).
pub(super) const MAX_STEPS: u64 = 8_000_000;
/// The most arena cells one evaluation's machine may hold.
pub(super) const MAX_CELLS: usize = 4_000_000;
pub(super) const FRAMES: &str = "constant execution frame limit exceeded";
pub(super) const STEPS: &str = "constant execution step limit exceeded";
pub(super) const STORAGE: &str = "constant execution storage limit exceeded";
/// An evaluation needs the body the main loop is typing: reported at the
/// outermost argument that body evaluates ([`super::Cx::anon_value`];
/// c1, c5, d6).
pub(super) const ARG_CYCLE: &str = "cycle in const argument declaration dependencies";
/// An evaluation needs a body an early evaluation is typing: reported at
/// the crate root's start (c2, d1-d5, d8).
pub(super) const BODY_CYCLE: &str = "cycle in const function body declaration dependencies";
/// A read of a `static mut` (a projection of one too) on the machine,
/// at its body's root; the evaluator reports the static's initializer.
pub(super) const EXEC_MUTABLE_STATIC: &str =
    "constant execution cannot read mutable static storage";
/// The nesting of a const argument's value rebuilt from its term, and of
/// a product the machine copies.
const TERM_DEPTH: u32 = 256;
/// A read of storage without a value, an index into some and a raw
/// address of some.
pub(super) const UNINITIALIZED: &str = "local may be uninitialized at this read";
pub(super) const INDEXED: &str = "indexed array may be uninitialized or moved";
pub(super) const BORROWED: &str = "borrowed place may be uninitialized or moved";

/// A control transfer under way: `break` and `continue` with their label,
/// `return`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Flow {
    Break(OptSpan, Value),
    Continue(OptSpan),
    Return(Value),
}

/// One body's activation: a call's callee, or the evaluated expression.
struct Frame {
    file: u32,
    root: NodeId,
    /// A call's environment: its callee's type and const arguments
    /// ([`super::consttype`]), or [`NONE`].
    env: u32,
    /// The environments to release when it leaves.
    envs: EnvMark,
    call: bool,
    /// A call's generic constant reads' scalar values by use: one
    /// environment gives one value ([`Eval::generic_const`]).
    consts: FxMap<u64, Value>,
}

/// One bound local: its definition, value, the slot it shadows and its
/// binding's serial (a pointer to it names the serial,
/// [`super::constmem`]).
struct Local {
    def: u32,
    value: Value,
    shadows: u32,
    serial: u32,
}

/// The machine's state during one evaluation.
#[derive(Default)]
pub(super) struct Machine {
    locals: Vec<Local>,
    /// The bindings made so far: the next local's serial.
    serials: u32,
    /// The innermost local of each binding definition.
    slots: FxMap<u32, u32>,
    frames: Vec<Frame>,
    /// The frames that are calls (all but the evaluation's own).
    calls: usize,
    steps: u64,
    /// The loop turns and calls it has made, and up to how many the lint
    /// allowed them once asked.
    turns: u64,
    allowance: u64,
    /// Whether a fault was placed at its body's root (outer bodies keep
    /// its position).
    pub(super) placed: bool,
    /// The arena's length when the evaluation began: the cells above it
    /// are the evaluation's. Those below hold the values of the crate's
    /// other constants, which its storage bound does not count.
    base: u32,
    /// The stores that put new storage or a reference into a slot that
    /// outlives the innermost loop iteration, which a region's release
    /// would leave dangling.
    escapes: u32,
    /// The innermost loop iteration's first cell and first local: a slot
    /// at or above them ends with the iteration.
    inner_cells: u32,
    inner_locals: u32,
    /// Whether each called function is a declared intrinsic
    /// ([`super::constintrinsic`]), memoized.
    pub(super) intrinsics: FxMap<u32, bool>,
    /// The constant patterns and ranges typing has not settled yet
    /// ([`super::constmatch`]), built on first demand.
    pub(super) unsettled: Option<FxMap<u64, u32>>,
    /// The calls' and layouts' type environments.
    pub(super) envs: Envs,
    /// The constant layouts of types outside any environment
    /// ([`super::constlayout`]), memoized; those under environments
    /// below `layout_floor`, for one layout walk.
    pub(super) layouts: FxMap<TyId, super::constlayout::Lay>,
    pub(super) scoped_layouts: FxMap<(TyId, u32), super::constlayout::Lay>,
    pub(super) layout_floor: u32,
}

/// Where a region of the machine's storage began: the arena's length,
/// the escapes counted and the arena's side tables' total size (each only
/// grows; an entry names a cell).
#[derive(Clone, Copy)]
struct Region {
    cells: u32,
    escapes: u32,
    side: usize,
}

impl Machine {
    /// The machine of an evaluation that begins now on `arena`.
    pub(super) fn on(arena: &RefCell<Arena>) -> RefCell<Machine> {
        RefCell::new(Machine {
            base: arena.borrow().values.len() as u32,
            ..Machine::default()
        })
    }

    /// Whether a body is executing: values depend on the locals, so the
    /// evaluation's memo is not used.
    pub(super) fn active(&self) -> bool {
        !self.frames.is_empty()
    }

    fn push_local(&mut self, def: u32, value: Value) {
        let at = self.locals.len() as u32;
        let shadows = self.slots.insert(def, at).unwrap_or(NONE);
        let serial = self.serials;
        self.serials = self.serials.wrapping_add(1) % NONE;
        self.locals.push(Local {
            def,
            value,
            shadows,
            serial,
        });
    }

    /// Binds `count` locals of a template, which no definition names,
    /// uninitialized: the first one's index.
    pub(super) fn push_unnamed(&mut self, count: usize) -> u32 {
        let first = self.locals.len() as u32;
        for _ in 0..count {
            self.locals.push(Local {
                def: NONE,
                value: Value::Unit,
                shadows: NONE,
                serial: 0,
            });
        }
        (first..first + count as u32).for_each(|at| self.renew(at));
        first
    }

    /// Gives local `at` new uninitialized storage: a pointer to its old
    /// one refers to expired storage.
    pub(super) fn renew(&mut self, at: u32) {
        let local = &mut self.locals[at as usize];
        (local.value, local.serial) = (Value::Unit, self.serials);
        self.serials = self.serials.wrapping_add(1) % NONE;
    }

    fn truncate(&mut self, len: usize) {
        while self.locals.len() > len {
            let local = self.locals.pop().expect("a bound local");
            if local.shadows == NONE {
                self.slots.remove(&local.def);
            } else {
                self.slots.insert(local.def, local.shadows);
            }
        }
    }
}

/// Where an assignment stores: a local's value or a product's element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Slot {
    Local(u32),
    Arena(u32),
}

impl Eval<'_, '_> {
    /// Counts one step; past the limit, a fault at the innermost body.
    pub(super) fn step(&self) -> EResult<()> {
        self.charge_steps(1)
    }

    /// Counts `n` steps; past the limit, a fault at the innermost body.
    fn charge_steps(&self, n: u64) -> EResult<()> {
        let mut machine = self.machine.borrow_mut();
        machine.steps += n;
        if machine.steps <= MAX_STEPS || self.cx.k.hosted {
            return Ok(());
        }
        drop(machine);
        self.limit(STEPS)
    }

    /// Counts one turn of the loop at `node` or one call there
    /// ([`crate::lints::longeval`]).
    pub(super) fn turn(&self, file: u32, node: NodeId) -> EResult<()> {
        let mut machine = self.machine.borrow_mut();
        machine.turns += 1;
        if machine.turns < machine.allowance.max(longeval::TURNS) || !self.cx.k.hosted {
            return Ok(());
        }
        let root = machine.frames.first().map(|frame| (frame.file, frame.root));
        let (k, state) = (self.cx.k, self.cx.expansion);
        match longeval::allowance(k, state, root, (file, node), machine.turns) {
            Ok(allowance) => {
                machine.allowance = allowance;
                Ok(())
            }
            Err(message) => {
                machine.placed = true;
                Err(self.error(file, node, message))
            }
        }
    }

    /// Counts the steps of copying or materializing `cells` cells, then
    /// checks that `more` further cells fit the storage bound.
    pub(super) fn charge_cells(&self, cells: u64, more: u64) -> EResult<()> {
        self.charge_steps(cells.div_ceil(2))?;
        let base = self.machine.borrow().base;
        let held = self.arena.borrow().values.len() as u64 - u64::from(base);
        if held + more <= MAX_CELLS as u64 {
            return Ok(());
        }
        self.limit(STORAGE)
    }

    /// A limit's fault at the innermost body's root.
    fn limit(&self, message: &'static str) -> EResult<()> {
        let mut machine = self.machine.borrow_mut();
        let Some(frame) = machine.frames.last() else {
            return Ok(());
        };
        let (file, root) = (frame.file, frame.root);
        machine.placed = true;
        drop(machine);
        Err(self.error(file, root, message))
    }

    /// The value of evaluation root `node`; with `machine`, the whole
    /// expression runs on the machine as a body of its own.
    pub(super) fn root(&self, file: u32, node: NodeId, machine: bool) -> EResult<Value> {
        if !machine {
            return self.expr(file, node, 0);
        }
        let region = self.region();
        let base = {
            let mut machine = self.machine.borrow_mut();
            let envs = machine.envs.mark();
            machine.frames.push(Frame {
                file,
                root: node,
                env: NONE,
                envs,
                call: false,
                consts: FxMap::default(),
            });
            machine.locals.len()
        };
        let result = match self.expr(file, node, 0) {
            Err(Stop::Flow(_)) => Err(self.error(file, node, NOT_CONSTANT)),
            other => other,
        };
        // A pointer into the machine's storage outlives it (rustc: a
        // dangling or mutable pointer in a final value).
        let result = match self.leave(base, result) {
            Ok(value) if self.holds_pointer(value, region.cells) => {
                Err(self.error(file, node, super::discr::MUT_REFERENCE))
            }
            other => other,
        };
        self.finish(region, result)
    }

    /// `run`'s value as the root of an evaluation, which keeps only the
    /// cells of that value.
    pub(super) fn whole(&self, run: impl FnOnce() -> EResult<Value>) -> EResult<Value> {
        let region = self.region();
        let result = run();
        self.finish(region, result)
    }

    /// `result` of an evaluation that began at `region`, whose other cells
    /// are released.
    fn finish(&self, region: Region, result: EResult<Value>) -> EResult<Value> {
        match result {
            Ok(value) => Ok(self.settle(region, value)),
            Err(stop) => {
                // A failed or restarted evaluation keeps no value.
                self.release(region);
                Err(stop)
            }
        }
    }

    /// Whether a called body is executing.
    pub(super) fn in_call(&self) -> bool {
        self.machine.borrow().calls > 0
    }

    /// Whether a call's frame with const arguments is executing (an
    /// inline constant there is its instance's).
    pub(super) fn in_generic_call(&self) -> bool {
        let machine = self.machine.borrow();
        machine
            .frames
            .iter()
            .rev()
            .find(|f| f.call)
            .is_some_and(|f| machine.envs.is_generic(f.env))
    }

    /// The innermost call's environment, or [`NONE`] outside any call.
    pub(super) fn frame_env(&self) -> u32 {
        let machine = self.machine.borrow();
        machine
            .frames
            .iter()
            .rev()
            .find(|f| f.call)
            .map_or(NONE, |f| f.env)
    }

    /// Generic constant use `key`'s value in the innermost call, if read
    /// before.
    pub(super) fn remembered_const(&self, key: u64) -> Option<Value> {
        let machine = self.machine.borrow();
        machine
            .frames
            .iter()
            .rev()
            .find(|f| f.call)?
            .consts
            .get(&key)
            .copied()
    }

    /// Remembers generic constant use `key`'s value in the innermost call
    /// when it is a scalar (a product's storage may be a loop
    /// iteration's, released when it ends).
    pub(super) fn remember_const(&self, key: u64, value: Value) {
        use Value::{Adt, Array, Mut, Ref, Repeat, Str, Tuple, Union};
        if matches!(
            value,
            Tuple(..) | Array(..) | Repeat(..) | Adt(..) | Ref(_) | Str(..) | Union(..) | Mut(_)
        ) {
            return;
        }
        let mut machine = self.machine.borrow_mut();
        if let Some(frame) = machine.frames.iter_mut().rev().find(|f| f.call) {
            frame.consts.insert(key, value);
        }
    }

    /// The value of a local or parameter `def`, if bound.
    pub(super) fn local(&self, file: u32, node: NodeId, def: u32) -> EResult<Value> {
        let machine = self.machine.borrow();
        match machine.slots.get(&def) {
            Some(&at) => Ok(machine.locals[at as usize].value),
            None => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    /// The fault `message` of place `node`'s use, whose storage holds no
    /// value: at the called body's root, or in the evaluation's own body
    /// at the use.
    pub(super) fn vacant<T>(&self, file: u32, node: NodeId, message: &'static str) -> EResult<T> {
        let machine = self.machine.borrow();
        let (file, node) = match machine.frames.last() {
            Some(frame) if frame.call => (frame.file, frame.root),
            _ => (file, node),
        };
        drop(machine);
        self.vacant_at(file, node, message)
    }

    /// [`Self::vacant`], at `node` in every body.
    pub(super) fn vacant_at<T>(
        &self,
        file: u32,
        node: NodeId,
        message: &'static str,
    ) -> EResult<T> {
        self.machine.borrow_mut().placed = true;
        Err(self.error(file, node, message))
    }

    /// The slot of bound local or parameter `def`.
    pub(super) fn local_slot(&self, def: u32) -> Option<u32> {
        self.machine.borrow().slots.get(&def).copied()
    }

    /// The binding serial of the local at slot `at`, while bound.
    pub(super) fn local_serial(&self, at: u32) -> Option<u32> {
        self.machine
            .borrow()
            .locals
            .get(at as usize)
            .map(|local| local.serial)
    }

    /// The value of const parameter `def` in the innermost call, if one
    /// is executing.
    pub(super) fn frame_const(&self, file: u32, node: NodeId, def: u32) -> Option<EResult<Value>> {
        let term = self.frame_term(def)?;
        Some(match self.term_value(term, 0) {
            Some(value) => Ok(value),
            None => Err(self.error(file, node, NOT_CONSTANT)),
        })
    }

    /// The argument term of const parameter `def` in the innermost call.
    fn frame_term(&self, def: u32) -> Option<TyId> {
        let env = self.frame_env();
        let &param = self.cx.out.param_terms.get(&def)?;
        if env == NONE || !matches!(self.cx.out.types.kind(param), TyKind::ConstParam { .. }) {
            return None;
        }
        self.const_term(MTy { ty: param, env })
    }

    /// The value of a length term in the innermost call's arguments.
    pub(super) fn frame_len(&self, len: TyId) -> Option<Option<u64>> {
        if !self.in_call() {
            return None;
        }
        let types = &self.cx.out.types;
        let term = match types.kind(len) {
            TyKind::ConstParam { .. } => self.const_term(self.here(len)),
            _ => Some(len),
        };
        Some(
            term.and_then(|term| types.as_value(term))
                .and_then(|(_, bits)| u64::try_from(bits).ok()),
        )
    }

    /// The value a closed const argument term holds: a scalar's bits, or
    /// an interned aggregate's fields ([`super::ty::Types::const_aggregate`]).
    pub(super) fn term_value(&self, term: TyId, depth: u32) -> Option<Value> {
        let (ty, bits) = self.cx.out.types.as_value(term)?;
        self.bits_value(ty, bits, depth)
    }

    fn bits_value(&self, t: TyId, bits: u128, depth: u32) -> Option<Value> {
        if depth > TERM_DEPTH {
            return None;
        }
        match t {
            ty::BOOL => return Some(Value::Bool(bits != 0)),
            ty::CHAR => return Some(Value::Char(bits as u32)),
            _ => {}
        }
        if let Some(int) = ty::as_int(t) {
            return Some(Value::Int(bits, int));
        }
        let types = &self.cx.out.types;
        let (variant, fields) = types.aggregate(u32::try_from(bits).ok()?);
        let fields: Vec<u128> = fields.to_vec();
        let field_tys: Vec<TyId> = match types.kind(t) {
            TyKind::Tuple(list) => types.list(list).to_vec(),
            TyKind::Array { elem, .. } => vec![elem; fields.len()],
            // A generic aggregate's field types need its arguments.
            TyKind::Adt { args, targs, .. }
                if args == ty::List::EMPTY && targs == ty::List::EMPTY =>
            {
                let v = self.cx.out.records.variants[variant as usize];
                if v.shape == Shape::Unit {
                    return Some(Value::Variant(variant));
                }
                (0..v.count)
                    .map(|i| self.cx.out.records.fields[(v.first + i) as usize].ty)
                    .collect()
            }
            _ => return None,
        };
        if field_tys.len() != fields.len() {
            return None;
        }
        let mut values = Vec::with_capacity(fields.len());
        for (&fty, &fbits) in field_tys.iter().zip(&fields) {
            values.push(self.bits_value(fty, fbits, depth + 1)?);
        }
        let first = self.arena.borrow().values.len() as u32;
        self.arena.borrow_mut().values.extend_from_slice(&values);
        let len = values.len() as u32;
        Some(match types.kind(t) {
            TyKind::Tuple(_) if len == 0 => Value::Tuple(self.push(Value::Unit), 0),
            TyKind::Tuple(_) => Value::Tuple(first, len),
            TyKind::Array { .. } => Value::Array(first, len),
            _ => Value::Adt(variant, first),
        })
    }

    /// A call of a typed `const fn` item: its value, or `None` when the
    /// callee is not one this machine runs.
    pub(super) fn call(
        &self,
        file: u32,
        node: NodeId,
        callee: NodeId,
        args: &[NodeId],
        depth: u32,
    ) -> EResult<Value> {
        self.call_item(file, node, self.node_ty(file, callee), None, args, depth)
    }

    /// A method call of a typed `const fn` (`u8::BITS.ilog2()` in a
    /// constant a signature reads): its receiver adjusted as typed (by
    /// value, or a shared or mutable autoref after dereferences), then
    /// its arguments.
    pub(super) fn method_call(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        let Some(Fact::Method {
            callee,
            derefs,
            borrow,
            ..
        }) = self.fact(file, node, 3)
        else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        let (receiver, raw_args) = match ast.node(node).kind {
            Kind::MethodCall(id) => {
                let call = *ast.method(id);
                (call.receiver, call.args)
            }
            Kind::GenericMethodCall { receiver, args, .. } => (receiver, args),
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        if borrow > 2 {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let args = self.active(file, raw_args);
        self.call_item(
            file,
            node,
            callee,
            Some((receiver, derefs, borrow)),
            &args,
            depth,
        )
    }

    /// The value of method receiver `receiver` after `derefs`
    /// dereferences and no (0), a shared (1) or a mutable (2) autoref; an
    /// adjusted receiver is a place, which nothing moves out of.
    fn receiver_value(
        &self,
        file: u32,
        (receiver, derefs, borrow): (NodeId, u8, u8),
        depth: u32,
    ) -> EResult<Value> {
        if borrow == 2 {
            return self.mut_receiver(file, receiver, derefs, depth);
        }
        match (derefs, borrow) {
            (0, 0) => return self.expr(file, receiver, depth),
            (0, _) => return Ok(Value::Ref(self.borrowed_operand(file, receiver, depth)?)),
            _ => {}
        }
        let mut value = self.place_expr(file, receiver, depth)?;
        for _ in 1..derefs {
            value = self.load_plain(file, receiver, value)?;
        }
        // A reborrow of a shared reference is that reference.
        if borrow == 1 && matches!(value, Value::Ref(_)) {
            return Ok(value);
        }
        value = self.load_plain(file, receiver, value)?;
        Ok(match borrow {
            1 => Value::Ref(self.push(value)),
            _ => value,
        })
    }

    /// A call of `const fn` item type `fn_ty` on `receiver` (a method
    /// call's) and `args`.
    pub(super) fn call_item(
        &self,
        file: u32,
        node: NodeId,
        fn_ty: TyId,
        receiver: Option<(NodeId, u8, u8)>,
        args: &[NodeId],
        depth: u32,
    ) -> EResult<Value> {
        let cx = self.cx;
        let types = &cx.out.types;
        let fail = || Err(self.error(file, node, NOT_CONSTANT));
        if !self.run {
            return fail();
        }
        let TyKind::FnItem { def, targs, .. } = types.kind(fn_ty) else {
            return fail();
        };
        if receiver.is_none()
            && let Some(result) = self.call_intrinsic(file, node, def, targs, args, depth)
        {
            return result;
        }
        if def == cx.k.library.slice_len {
            let operand = match (receiver, args) {
                (Some(receiver), []) => self.receiver_value(file, receiver, depth)?,
                (None, [arg]) => self.expr(file, *arg, depth)?,
                _ => return fail(),
            };
            return self.slice_len(file, node, operand);
        }
        // An imported `const fn` runs its template.
        let callee = match self.has_template(def) {
            true => None,
            false => match self.const_body(file, node, def) {
                // Its arguments' faults precede the call's.
                Err(stop) if cx.anon.missing.get().is_none() => {
                    if let Some(receiver) = receiver {
                        self.receiver_value(file, receiver, depth)?;
                    }
                    for &arg in args {
                        self.expr(file, arg, depth)?;
                    }
                    return Err(stop);
                }
                body => Some(body?),
            },
        };
        let mut values = Vec::with_capacity(args.len() + 1);
        if let Some(receiver) = receiver {
            values.push(self.receiver_value(file, receiver, depth)?);
        }
        for &arg in args {
            values.push(self.expr(file, arg, depth)?);
        }
        if cx.k.imported.starts_panic(def) {
            let ast = &cx.k.files[file as usize].ast;
            let made = || match ast.node(*args.first()?).kind {
                Kind::Call { args, .. } => match ast.list(args) {
                    &[text] => self.expr(file, NodeId::from_index(text), depth).ok(),
                    _ => None,
                },
                _ => None,
            };
            return Err(self.panicked((file, node), &values, made));
        }
        self.step()?;
        self.turn(file, node)?;
        match callee {
            Some(callee) => self.enter_body(callee, targs, &values, depth),
            None => self.template_call((file, node), def, targs, &values, depth),
        }
    }

    /// The typed body of `const fn` item `def` called at `node`: its
    /// file, parameters and body, or the error the call is.
    pub(super) fn const_body(
        &self,
        file: u32,
        node: NodeId,
        def: u32,
    ) -> EResult<(u32, ListId, NodeId)> {
        let cx = self.cx;
        let fail = || Err(self.error(file, node, NOT_CONSTANT));
        if cx.k.imported.contains(def) {
            return Err(self.undecoded((file, node), def));
        }
        if cx.is_library_member(def)
            || cx.k.defs[def as usize].kind != DefKind::Function
            || !cx.is_item_def(def)
        {
            return fail();
        }
        let (body_file, _, item) = cx.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return fail();
        };
        let (true, Some(body)) = (sig.is_const, sig.body) else {
            return fail();
        };
        if !cx.body_typed(def) {
            if cx.leaks.active.contains_key(&def) {
                return Err(Stop::Fail(match cx.leaks.early.contains_key(&def) {
                    true => super::TypeError::new(0, 0, BODY_CYCLE),
                    false => cx.error(file, node, ARG_CYCLE),
                }));
            }
            // An early evaluation (a signature's array length, a repeat
            // count before the main loop reaches the callee) checks the
            // body, then resumes ([`super::Cx::early_value`]).
            cx.anon.missing.set(Some(def));
            return fail();
        }
        // Its body is const-checked before its first run.
        if !cx.anon.const_checked.borrow().contains_key(&def) {
            super::constfn::check_on_entry(
                (cx.k, &cx.out, cx.expansion),
                cx.anon.early.as_ref().map(|e| &e.index),
                (body_file, def, body),
            )
            .map_err(Stop::Fail)?;
            cx.anon.const_checked.borrow_mut().insert(def, ());
        }
        // Its body's direct variant casts are its dependencies, even in
        // an untaken branch (rustc builds their discriminants into its
        // MIR; `enum-dependency-readiness/skipped-cycle`).
        let mut memo = cx.anon.cast_deps.borrow_mut();
        let casts = memo
            .entry(def)
            .or_insert_with(|| cx.body_cast_variants(body_file, body));
        for &v in casts.iter() {
            self.variant_discr(v)?;
        }
        drop(memo);
        Ok((body_file, sig.params, body))
    }

    /// Activates body `(file, params, body)` of a `const fn` with type
    /// arguments `targs` on argument values `values`.
    fn enter_body(
        &self,
        (body_file, params, body): (u32, ListId, NodeId),
        targs: ty::List,
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        // The callee's type and const arguments, under the caller's
        // environment ([`super::consttype`]).
        let envs = self.env_mark();
        let env = self.push_env(targs, self.frame_env());
        self.run_body((body_file, params, body), (env, envs), values, depth)
    }

    /// [`Self::enter_body`] under environment `env` (those above `envs`
    /// are the activation's).
    pub(super) fn run_body(
        &self,
        (body_file, params, body): (u32, ListId, NodeId),
        env: (u32, EnvMark),
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        if self.takes_owned(body_file, values) {
            return Err(self.error(body_file, body, NOT_CONSTANT));
        }
        self.in_frame((body_file, body), env, || {
            self.bind_params(body_file, params, values)
                .and_then(|()| self.expr(body_file, body, depth + 1))
        })
    }

    /// A call at `node` of function value `callee` (a `const fn` item's
    /// type) on evaluated arguments `values`: `const_eval_select`'s
    /// compile-time function ([`super::constintrinsic`]).
    pub(super) fn call_value(
        &self,
        file: u32,
        node: NodeId,
        callee: TyId,
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        let TyKind::FnItem { def, targs, .. } = self.cx.out.types.kind(callee) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        if self.declared_intrinsic(def) {
            return Err(self.error(file, node, super::constintrinsic::NOT_IMPLEMENTED));
        }
        if self.has_template(def) {
            self.step()?;
            self.turn(file, node)?;
            return self.template_call((file, node), def, targs, values, depth);
        }
        let body = self.const_body(file, node, def)?;
        self.step()?;
        self.turn(file, node)?;
        self.enter_body(body, targs, values, depth)
    }

    /// Runs `run` as a call's activation of body `root` under environment
    /// `env` (those above `envs` are its own): its `return` is its value.
    pub(super) fn in_frame(
        &self,
        (file, root): (u32, NodeId),
        (env, envs): (u32, EnvMark),
        run: impl FnOnce() -> EResult<Value>,
    ) -> EResult<Value> {
        if self.machine.borrow().calls + 1 >= MAX_FRAMES {
            // The evaluation's own activation is the first.
            let mut machine = self.machine.borrow_mut();
            machine.placed = true;
            machine.envs.release(envs);
            drop(machine);
            return Err(self.error(file, root, FRAMES));
        }
        let base = {
            let mut machine = self.machine.borrow_mut();
            machine.calls += 1;
            machine.frames.push(Frame {
                file,
                root,
                env,
                envs,
                call: true,
                consts: FxMap::default(),
            });
            machine.locals.len()
        };
        let result = match run() {
            Err(Stop::Flow(Flow::Return(value))) => Ok(value),
            Err(Stop::Flow(_)) => Err(self.error(file, root, NOT_CONSTANT)),
            other => other,
        };
        self.leave(base, result)
    }

    /// `result` of inline constant `node` on the machine: a fault raised
    /// in it (not in an inner body) is placed at the inline constant, a
    /// body of its own (the reference's: raw memory lowering and a
    /// static's `static mut` read inside one k7, k13).
    pub(super) fn place_inline(
        &self,
        file: u32,
        node: NodeId,
        result: EResult<Value>,
    ) -> EResult<Value> {
        let mut machine = self.machine.borrow_mut();
        match result {
            Err(Stop::Fail(error))
                if machine.active() && !machine.placed && is_fault(error.message) =>
            {
                machine.placed = true;
                drop(machine);
                Err(self.error(file, node, error.message))
            }
            other => other,
        }
    }

    /// Pops the innermost frame and its locals; a fault raised in it is
    /// placed at its root.
    fn leave(&self, base: usize, result: EResult<Value>) -> EResult<Value> {
        let mut machine = self.machine.borrow_mut();
        machine.truncate(base);
        let frame = machine.frames.pop().expect("an executing frame");
        machine.envs.release(frame.envs);
        machine.calls -= usize::from(frame.call);
        match result {
            Err(Stop::Fail(error)) if !machine.placed && is_fault(error.message) => {
                machine.placed = true;
                drop(machine);
                Err(self.error(frame.file, frame.root, error.message))
            }
            other => other,
        }
    }

    /// `<[T]>::len(slice)` of an evaluated array reference.
    pub(super) fn slice_len(&self, file: u32, node: NodeId, operand: Value) -> EResult<Value> {
        let Value::Ref(at) = operand else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        match self.get(at) {
            Value::Array(_, len) | Value::Str(_, len) => {
                Ok(Value::Int(u128::from(len), IntTy::Usize))
            }
            Value::Repeat(_, count) => Ok(Value::Int(u128::from(count), IntTy::Usize)),
            _ => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    fn bind_params(&self, file: u32, params: ListId, values: &[Value]) -> EResult<()> {
        let source = &self.cx.k.files[file as usize];
        let ast = &source.ast;
        let params: Vec<NodeId> = ast
            .list(params)
            .iter()
            .filter_map(|&raw| walk::active(ast, &source.configured, NodeId::from_index(raw)))
            .collect();
        if params.len() != values.len() {
            return Err(self.error(
                file,
                params.first().copied().unwrap_or(NodeId::from_index(0)),
                NOT_CONSTANT,
            ));
        }
        for (&param, &value) in params.iter().zip(values) {
            // A shorthand reference receiver binds its `self` (`&self`).
            let pat = match ast.node(param).kind {
                _ if let Some(binding) = super::drops::receiver_binding(ast, param) => binding,
                Kind::Parameter { pat, .. } => pat,
                Kind::Receiver { .. } => param,
                _ => return Err(self.error(file, param, NOT_CONSTANT)),
            };
            self.bind(file, (pat, None), Some(value))?;
        }
        Ok(())
    }

    /// The current scope's mark: the locals bound so far (a pattern's
    /// bindings need a running frame).
    pub(super) fn scope_mark(&self, file: u32, node: NodeId) -> EResult<usize> {
        let machine = self.machine.borrow();
        if !machine.active() {
            drop(machine);
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        Ok(machine.locals.len())
    }

    /// Ends the scope begun at `mark`, restoring the shadowed locals.
    pub(super) fn end_scope(&self, mark: usize) {
        self.machine.borrow_mut().truncate(mark);
    }

    /// Binds local `def` (pattern `node`) to a copy of `value`.
    pub(super) fn bind_local(
        &self,
        file: u32,
        node: NodeId,
        def: u32,
        value: Value,
    ) -> EResult<()> {
        let value = self.owned(file, node, value)?;
        self.machine.borrow_mut().push_local(def, value);
        Ok(())
    }

    /// Binds pattern `pat` to `value` (`None`: declared, not
    /// initialized).
    /// Binds `let` or parameter pattern `pat` to `value`, initializer
    /// `init`'s.
    fn bind(
        &self,
        file: u32,
        (pat, init): (NodeId, Option<NodeId>),
        value: Option<Value>,
    ) -> EResult<()> {
        let ast = &self.cx.k.files[file as usize].ast;
        match ast.node(pat).kind {
            Kind::Binding {
                by_ref: false,
                sub: None,
                ..
            }
            | Kind::Receiver { .. } => {
                let Some(&def) = self.cx.def_at.get(&node_key(file, pat.index())) else {
                    return Err(self.error(file, pat, NOT_CONSTANT));
                };
                let value = match value {
                    Some(value) => self.owned(file, pat, value)?,
                    None => Value::Vacant,
                };
                self.machine.borrow_mut().push_local(def, value);
                Ok(())
            }
            Kind::Wildcard => Ok(()),
            Kind::Group(inner) => self.bind(file, (inner, init), value),
            // A destructuring pattern binds through its selection (it
            // is irrefutable).
            _ => match value {
                Some(value) if self.bind_match(file, (pat, init.unwrap_or(pat)), value)? => Ok(()),
                _ => Err(self.error(file, pat, NOT_CONSTANT)),
            },
        }
    }

    /// `value` with its products copied into storage of its own (a
    /// reference's referent stays shared), its cells charged; a product
    /// nested too deeply to copy is not constant here (sharing it would
    /// let a store reach another value's storage).
    pub(super) fn owned(&self, file: u32, node: NodeId, value: Value) -> EResult<Value> {
        let before = self.arena.borrow().values.len();
        let Some(value) = self.own(value, 0) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        let copied = self.arena.borrow().values.len() - before;
        if copied > 0 {
            self.charge_cells(copied as u64, 0)?;
        }
        Ok(value)
    }

    fn own(&self, value: Value, depth: u32) -> Option<Value> {
        if let Value::Union(variant, held, at) = value {
            if held == NONE || depth > TERM_DEPTH {
                return (held == NONE).then_some(value);
            }
            let owned = self.own(self.get(at), depth + 1)?;
            return Some(Value::Union(variant, held, self.push(owned)));
        }
        let (first, len) = match value {
            Value::Tuple(first, len) if len > 0 => (first, len),
            Value::Array(first, len) => (first, len),
            Value::Repeat(at, _) => (at, 1),
            Value::Adt(variant, first) => {
                (first, self.cx.out.records.variants[variant as usize].count)
            }
            other => return Some(other),
        };
        if depth > TERM_DEPTH {
            return None;
        }
        let mut owned = Vec::with_capacity(len as usize);
        for i in 0..len {
            owned.push(self.own(self.get(first + i), depth + 1)?);
        }
        let mut arena = self.arena.borrow_mut();
        let at = arena.values.len() as u32;
        arena.values.extend_from_slice(&owned);
        Some(match value {
            Value::Tuple(_, len) => Value::Tuple(at, len),
            Value::Array(_, len) => Value::Array(at, len),
            Value::Repeat(_, count) => Value::Repeat(at, count),
            Value::Adt(variant, _) => Value::Adt(variant, at),
            other => other,
        })
    }

    /// Stores `value` into `slot`: a product of the slot's own shape
    /// element by element into the slot's storage; another product (into
    /// new storage) or a reference as an escape.
    pub(super) fn store(
        &self,
        file: u32,
        node: NodeId,
        slot: Slot,
        value: Value,
        depth: u32,
    ) -> EResult<()> {
        let range = |first: u32, len: u32| Some((first, len));
        let same = match (self.read(slot), value) {
            (Value::Tuple(old, n), Value::Tuple(new, m)) if n == m && n > 0 => {
                range(old, n).zip(range(new, n))
            }
            (Value::Array(old, n), Value::Array(new, m)) if n == m => {
                range(old, n).zip(range(new, n))
            }
            (Value::Repeat(old, c), Value::Repeat(new, d)) if c == d => {
                range(old, 1).zip(range(new, 1))
            }
            (Value::Adt(v, old), Value::Adt(w, new)) if v == w => {
                let count = self.cx.out.records.variants[v as usize].count;
                range(old, count).zip(range(new, count))
            }
            _ => None,
        };
        if let Some(((old, len), (new, _))) = same
            && depth <= TERM_DEPTH
        {
            // `new == old` is the slot's own storage.
            if new != old {
                self.charge_steps(u64::from(len).div_ceil(2))?;
                for i in 0..len {
                    self.store(
                        file,
                        node,
                        Slot::Arena(old + i),
                        self.get(new + i),
                        depth + 1,
                    )?;
                }
            }
            return Ok(());
        }
        let value = match value {
            Value::Tuple(..)
            | Value::Array(..)
            | Value::Repeat(..)
            | Value::Adt(..)
            | Value::Ref(_)
            | Value::Union(..)
            | Value::Mut(_) => {
                let value = self.owned(file, node, value)?;
                self.escape(slot);
                value
            }
            other => other,
        };
        self.write(slot, value);
        Ok(())
    }

    /// Counts a store of new storage or a reference into `slot` as an
    /// escape when the slot outlives the innermost loop iteration.
    pub(super) fn escape(&self, slot: Slot) {
        let mut machine = self.machine.borrow_mut();
        let outlives = match slot {
            Slot::Local(at) => at < machine.inner_locals,
            Slot::Arena(at) => at < machine.inner_cells,
        };
        machine.escapes += u32::from(outlives);
    }

    /// A block with statements: each in order, then its tail, in a scope
    /// of its own.
    pub(super) fn run_block(
        &self,
        file: u32,
        node: NodeId,
        stmts: ListId,
        tail: Option<NodeId>,
        depth: u32,
    ) -> EResult<Value> {
        let base = {
            let machine = self.machine.borrow();
            if !machine.active() {
                drop(machine);
                return Err(self.error(file, node, NOT_CONSTANT));
            }
            machine.locals.len()
        };
        let mut result = self.statements(file, stmts, depth);
        if result.is_ok() {
            result = match tail {
                Some(tail) => self.expr(file, tail, depth).map(Some),
                None => Ok(None),
            };
        }
        self.machine.borrow_mut().truncate(base);
        result.map(|v| v.unwrap_or(Value::Unit))
    }

    /// Runs statements `stmts` (an expansion's spliced statements in the
    /// enclosing scope).
    fn statements(&self, file: u32, stmts: ListId, depth: u32) -> EResult<Option<Value>> {
        let source = &self.cx.k.files[file as usize];
        let ast = &source.ast;
        for &raw in ast.list(stmts) {
            let Some(stmt) = walk::active(ast, &source.configured, NodeId::from_index(raw)) else {
                continue;
            };
            // The parser attaches a statement's attributes to its
            // expression: configuration removed the statement, as the
            // typer reads it.
            if let Kind::Statement { expr, .. } = ast.node(stmt).kind
                && walk::active(ast, &source.configured, expr).is_none()
            {
                continue;
            }
            self.step()?;
            match ast.node(stmt).kind {
                Kind::EmptyStatement | Kind::Item(_) => {}
                Kind::Statement { expr, .. } => {
                    self.expr(file, expr, depth)?;
                }
                Kind::Let(id) => {
                    let l = ast.let_stmt(id);
                    let (pat, init) = (l.pat, l.init);
                    if let Some(els) = l.els {
                        // `let PAT = init else { diverge };` binds in the
                        // block's scope.
                        let Some(init) = init else {
                            return Err(self.error(file, stmt, NOT_CONSTANT));
                        };
                        let value = self.matched(file, (pat, init), depth)?;
                        if !self.bind_match(file, (pat, init), value)? {
                            self.expr(file, els, depth)?;
                            return Err(self.error(file, els, NOT_CONSTANT));
                        }
                        continue;
                    }
                    let binds = matches!(ast.node(pat).kind, Kind::Binding { by_ref: false, .. });
                    let value = match init {
                        Some(init) if binds => Some(self.expr(file, init, depth)?),
                        // A pattern takes what it binds alone.
                        Some(init) => Some(self.matched(file, (pat, init), depth)?),
                        None => None,
                    };
                    self.bind(file, (pat, init), value)?;
                }
                Kind::Expansion { items, tail } => {
                    self.statements(file, items, depth)?;
                    if let Some(tail) = tail {
                        self.expr(file, tail, depth)?;
                    }
                }
                _ => {
                    self.expr(file, stmt, depth)?;
                }
            }
        }
        Ok(None)
    }

    /// `left = right` or `left op= right` on the machine's storage
    /// ([`super::constmem`]'s places).
    pub(super) fn assign(
        &self,
        file: u32,
        node: NodeId,
        op: BinOp,
        left: NodeId,
        right: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        if !self.machine.borrow().active() {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let ast = &self.cx.k.files[file as usize].ast;
        if op == BinOp::Assign && matches!(ast.node(left).kind, Kind::Wildcard) {
            self.scrutinee(file, right, depth)?;
            return Ok(Value::Unit);
        }
        let r = self.expr(file, right, depth)?;
        let Some(place) = self.place(file, left, depth)? else {
            return Err(self.error(file, left, NOT_CONSTANT));
        };
        let access = self.here(self.node_ty(file, left));
        match op.compound_base() {
            None => self.store_place(file, node, place, access, r)?,
            Some(base) => {
                let old = self.load_place(file, node, place, access)?;
                if matches!(old, Value::Vacant) {
                    return self.vacant_at(file, left, UNINITIALIZED);
                }
                let value = self.combine(file, node, base, old, r)?;
                self.store_place(file, node, place, access, value)?;
            }
        }
        Ok(Value::Unit)
    }

    pub(super) fn read(&self, slot: Slot) -> Value {
        match slot {
            Slot::Local(at) => self.machine.borrow().locals[at as usize].value,
            Slot::Arena(at) => self.get(at),
        }
    }

    pub(super) fn write(&self, slot: Slot, value: Value) {
        match slot {
            Slot::Local(at) => self.machine.borrow_mut().locals[at as usize].value = value,
            Slot::Arena(at) => self.arena.borrow_mut().values[at as usize] = value,
        }
    }

    /// The first of `count` new cells copying repeat element `element`
    /// (an element store into a repeat), charged.
    pub(super) fn split_repeat(
        &self,
        file: u32,
        node: NodeId,
        element: u32,
        count: u64,
    ) -> EResult<u32> {
        self.charge_cells(count, count)?;
        self.split(file, node, element, count)
    }

    /// The first of `count` new cells each holding a copy of repeat
    /// element `element` (a product's copies precede them, charged).
    fn split(&self, file: u32, node: NodeId, element: u32, count: u64) -> EResult<u32> {
        let value = self.get(element);
        if !matches!(
            value,
            Value::Tuple(..)
                | Value::Array(..)
                | Value::Repeat(..)
                | Value::Adt(..)
                | Value::Union(..)
        ) {
            let mut arena = self.arena.borrow_mut();
            let first = arena.values.len() as u32;
            arena
                .values
                .extend(std::iter::repeat_n(value, count as usize));
            return Ok(first);
        }
        let before = self.arena.borrow().values.len();
        let mut elements = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let Some(element) = self.own(value, 0) else {
                return Err(self.error(file, node, NOT_CONSTANT));
            };
            elements.push(element);
        }
        let nested = self.arena.borrow().values.len() - before;
        let first = {
            let mut arena = self.arena.borrow_mut();
            let first = arena.values.len() as u32;
            arena.values.extend_from_slice(&elements);
            first
        };
        self.charge_cells(nested as u64, 0)?;
        Ok(first)
    }

    /// Loop `node`: `while cond { body }` or `loop { body }` (`cond`
    /// absent), with label `label`.
    pub(super) fn run_loop(
        &self,
        (file, node): (u32, NodeId),
        label: OptSpan,
        cond: Option<NodeId>,
        body: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        let outer = {
            let machine = self.machine.borrow();
            if !machine.active() {
                drop(machine);
                return Err(self.error(file, body, NOT_CONSTANT));
            }
            (machine.inner_cells, machine.inner_locals)
        };
        let result = self.iterate((file, node), label, cond, body, depth);
        let mut machine = self.machine.borrow_mut();
        (machine.inner_cells, machine.inner_locals) = outer;
        result
    }

    fn iterate(
        &self,
        (file, node): (u32, NodeId),
        label: OptSpan,
        cond: Option<NodeId>,
        body: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        loop {
            // An iteration that ends normally keeps no value: unless a
            // store escaped, its storage is released.
            let region = self.region();
            {
                let mut machine = self.machine.borrow_mut();
                machine.inner_cells = region.cells;
                machine.inner_locals = machine.locals.len() as u32;
            }
            self.step()?;
            // A `while let` binds its pattern for the iteration.
            let mark = self.machine.borrow().locals.len();
            if let Some(cond) = cond
                && !self
                    .condition(file, cond, depth)
                    .inspect_err(|_| self.end_scope(mark))?
            {
                self.end_scope(mark);
                return Ok(Value::Unit);
            }
            let outcome = self.expr(file, body, depth);
            self.end_scope(mark);
            match outcome {
                Ok(_) => {}
                Err(Stop::Flow(Flow::Break(target, value)))
                    if self.targets(file, target, label) =>
                {
                    return Ok(value);
                }
                Err(Stop::Flow(Flow::Continue(target))) if self.targets(file, target, label) => {}
                Err(stop) => return Err(stop),
            }
            self.release(region);
            self.turn(file, node)?;
        }
    }

    /// The region of storage beginning now.
    fn region(&self) -> Region {
        let arena = self.arena.borrow();
        Region {
            cells: arena.values.len() as u32,
            escapes: self.machine.borrow().escapes,
            side: side_size(&arena),
        }
    }

    /// Releases the cells region `region` allocated, unless a store or
    /// a side table may name one.
    fn release(&self, region: Region) {
        let mut arena = self.arena.borrow_mut();
        if self.machine.borrow().escapes == region.escapes && side_size(&arena) == region.side {
            arena.values.truncate(region.cells as usize);
        }
    }

    /// Root value `value` of an evaluation that began at `region`, its
    /// storage moved down over the evaluation's released cells: a product
    /// in the region is copied once (a shared one stays shared), a cell
    /// below it stays. A reference into the region, or a side-table
    /// entry the evaluation made, keeps every cell.
    fn settle(&self, region: Region, value: Value) -> Value {
        if (self.arena.borrow().values.len() as u32) == region.cells
            || side_size(&self.arena.borrow()) != region.side
        {
            return value;
        }
        let mut moved = Moved {
            cells: Vec::new(),
            at: FxMap::default(),
        };
        match self.relocate(value, region.cells, &mut moved, 0) {
            Some(value) => {
                let mut arena = self.arena.borrow_mut();
                arena.values.truncate(region.cells as usize);
                arena.values.extend_from_slice(&moved.cells);
                value
            }
            None => value,
        }
    }

    /// `value` with its storage at or above `mark` copied into `moved`
    /// (whose cells will start at `mark`); `None` when it cannot move.
    fn relocate(&self, value: Value, mark: u32, moved: &mut Moved, depth: u32) -> Option<Value> {
        let (first, len) = match value {
            // A unit tuple's identity is its cell.
            Value::Tuple(first, 0) => (first, 1),
            Value::Tuple(first, len) | Value::Array(first, len) => (first, len),
            Value::Repeat(at, _) | Value::Union(_, _, at) if at != NONE => (at, 1),
            Value::Adt(variant, first) => {
                (first, self.cx.out.records.variants[variant as usize].count)
            }
            Value::Ref(at) if at >= mark => return None,
            Value::Mut(_) => return None,
            other => return Some(other),
        };
        if first < mark {
            return Some(value);
        }
        if len == 0 || depth > TERM_DEPTH {
            return None;
        }
        let to = match moved.at.get(&first) {
            Some(&(to, n)) if n == len => to,
            Some(_) => return None,
            None => {
                let at = moved.cells.len();
                let to = mark + at as u32;
                moved.cells.resize(at + len as usize, Value::Unit);
                moved.at.insert(first, (to, len));
                for i in 0..len {
                    moved.cells[at + i as usize] =
                        self.relocate(self.get(first + i), mark, moved, depth + 1)?;
                }
                to
            }
        };
        Some(match value {
            Value::Tuple(_, len) => Value::Tuple(to, len),
            Value::Array(_, len) => Value::Array(to, len),
            Value::Repeat(_, count) => Value::Repeat(to, count),
            Value::Adt(variant, _) => Value::Adt(variant, to),
            Value::Union(variant, held, _) => Value::Union(variant, held, to),
            other => other,
        })
    }

    /// A labeled block: its value, or the value a `break` to its label
    /// carries.
    pub(super) fn labeled_block(
        &self,
        file: u32,
        label: OptSpan,
        body: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        match self.expr(file, body, depth) {
            Err(Stop::Flow(Flow::Break(target, value)))
                if target.get().is_some() && self.targets(file, target, label) =>
            {
                Ok(value)
            }
            other => other,
        }
    }

    /// `break`, `continue` and `return`.
    pub(super) fn transfer(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        if !self.machine.borrow().active() {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let ast = &self.cx.k.files[file as usize].ast;
        let value = |value: Option<NodeId>| match value {
            Some(value) => self.expr(file, value, depth),
            None => Ok(Value::Unit),
        };
        let flow = match ast.node(node).kind {
            Kind::Break { label, value: v } => Flow::Break(label, value(v)?),
            Kind::Continue(label) => Flow::Continue(label),
            Kind::Return(v) => Flow::Return(value(v)?),
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        Err(Stop::Flow(flow))
    }

    /// Whether a transfer to `target` (unlabeled: the innermost loop)
    /// ends the construct labeled `label`.
    fn targets(&self, file: u32, target: OptSpan, label: OptSpan) -> bool {
        let Some(target) = target.get() else {
            return true;
        };
        let Some(label) = label.get() else {
            return false;
        };
        let text = &self.cx.k.files[file as usize].text;
        text[target.range()] == text[label.range()]
    }
}

/// A root value's relocated cells, and where each moved product went.
struct Moved {
    cells: Vec<Value>,
    /// Per moved product's first cell, its new first cell and length.
    at: FxMap<u32, (u32, u32)>,
}

/// The arena's side tables' total size.
fn side_size(arena: &Arena) -> usize {
    arena.places.len()
        + arena.byte_strings.len()
        + arena.inline.len()
        + arena.inline_borrows.len()
        + arena.promoted.len()
        + arena.reinterpreted.len()
        + arena.slice_ptrs.len()
}

/// Whether `message` is a fault or one of the machine's limits.
pub(super) fn is_limit_or_fault(message: &str) -> bool {
    is_fault(message) || matches!(message, FRAMES | STEPS | STORAGE)
}

/// Whether `message` is a fault the machine places at its body's root.
fn is_fault(message: &str) -> bool {
    super::constintrinsic::is_fault(message)
        || matches!(
            message,
            super::discr::OVERFLOW
                | super::discr::DIVISION
                | super::discr::SHIFT
                | super::discr::NEGATION
                | super::constval::OUT_OF_BOUNDS
                | EXEC_MUTABLE_STATIC
                | BORROWED
                | INDEXED
                | super::constpat::TEXT_PATTERN
                | super::foreign::EXEC_FOREIGN_VALUE
        )
}

impl super::Cx<'_> {
    /// Whether evaluating expression `root` needs the machine: it holds,
    /// taken or not, a call other than a constructor's, a statement, a
    /// loop, a transfer, an assignment, a `match`, an `if let` or an inline
    /// constant (nested items and closures are bodies of their own, and an
    /// inline constant's contents its own). The reference then runs the
    /// whole expression on its machine: a fault outside any call is at the
    /// root, a `static mut` read is the machine's (`f() + 3/Z` faults at
    /// the initializer, `3/Z` alone at the division `w_*`: `match 3/Z { _
    /// => 5 }` at the initializer; raw memory lowering: `[3/Z, const { 1
    /// }][0]` at the initializer, and a static's `[unsafe { S }, const { 3
    /// }]` reads the `static mut` on the machine).
    pub(super) fn needs_machine(&self, file: u32, root: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            match ast.node(node).kind {
                Kind::Call { callee, .. } if !self.ctor_callee(file, callee) => return true,
                Kind::MethodCall(_)
                | Kind::GenericMethodCall { .. }
                | Kind::While { .. }
                | Kind::Loop(_)
                | Kind::Label { .. }
                | Kind::Break { .. }
                | Kind::Continue(_)
                | Kind::Return(_)
                | Kind::Match { .. } => return true,
                Kind::If { cond, .. } if super::constmatch::has_let(ast, cond) => return true,
                Kind::Binary { op, .. } if op.assigns() => return true,
                Kind::Block {
                    flavor: BlockFlavor::Const,
                    ..
                } => return true,
                Kind::Closure { .. } | Kind::Item(_) if node != root => continue,
                Kind::Block { stmts, .. } | Kind::Expansion { items: stmts, .. }
                    if !ast.list(stmts).is_empty() =>
                {
                    return true;
                }
                _ => {}
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend_from_slice(&children);
        }
        false
    }

    /// Whether function `def`'s body is typed: every body once the main
    /// loop is done, else those it checked (or an opaque proof or an
    /// early evaluation did, and finished).
    pub(super) fn body_typed(&self, def: u32) -> bool {
        self.anon.early.is_none()
            || def < self.leaks.next
            || (self.leaks.early.contains_key(&def) && !self.leaks.active.contains_key(&def))
    }
}
