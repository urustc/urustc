//! Enum discriminants.
//!
//! Explicit discriminants are typed like constant initializers against
//! the enum's discriminant type ([`super::body`]); this module evaluates
//! them once every body is checked, reading the typed facts (literal
//! scalars, operator operand types and selected casts) rather than
//! inferring again. An implicit discriminant is its predecessor's plus
//! one.
//!
//! Dependencies follow rustc's constant evaluation. A discriminant or
//! constant initializer is scanned once: a non-constant call anywhere in
//! it, even in an unselected branch, is an error, and the named constants
//! and directly cast unit variants anywhere in it (rustc's required
//! constants, which `V as T` becomes) are its static dependencies, solved
//! in source order before it is evaluated. Statics are dependencies only
//! where evaluation reads them, and casting an enum value that is not a
//! variant path needs every discriminant of that enum (its layout).
//! Dependencies are solved depth first on an explicit path, so forward
//! references work, a dependency still on the path is a cycle, and each
//! expression is evaluated once; an evaluation that stops at a dynamic
//! dependency resumes from its memoized subexpressions.

use std::cell::RefCell;

use super::ty::{self, TyId, TyKind};
use super::{CastKind, Cx, Fact, Scalar, TResult, TypeError, UNSUPPORTED};
use crate::configuration::Platform;
use crate::literal::{FloatTy, IntTy, softfloat};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key, walk};
use crate::syntax::{BinOp, BlockFlavor, ItemKind, Kind, NodeId, OptSpan, Shape, UnOp};

pub(super) const OVERFLOW: &str = "constant integer arithmetic overflows or divides by zero";
pub(super) const DIVISION: &str = "constant signed division overflows";
pub(super) const SHIFT: &str = "constant shift amount is out of range";
/// The reference's message for `-x` of a signed minimum, the constant
/// machine's too.
pub(super) const NEGATION: &str = "constant negation overflows";
/// A panic of the evaluated code itself.
const PANICKED: &str = "constant evaluation panicked";

/// The error of a constant whose evaluation panics, saying `message`.
pub fn panicked(message: Option<&str>) -> &'static str {
    match message {
        Some(message) => format!("{PANICKED}: {message}").leak(),
        None => PANICKED,
    }
}
pub(super) const CALL: &str = "non-const calls are not allowed in constant initializers";
/// An imported constant whose value its provider did not publish.
const NO_INITIALIZER: &str = "selected constant has no initializer";
pub(super) const CYCLE: &str = "cycle in enum discriminant or constant dependencies";
const DUPLICATE: &str = "duplicate enum discriminant";
const IMPLICIT: &str = "implicit enum discriminant overflows its representation";
pub(super) const NOT_CONSTANT: &str = "value is not a supported constant";
pub(super) const MUT_REFERENCE: &str =
    "mutable constant references require constant memory semantics";
/// A read of a `static mut`, reported at the static's initializer (the
/// reference's position).
pub(super) const MUTABLE_STATIC: &str = "constant evaluation cannot read mutable static storage";
/// A projection of a `static mut`, reported at its path.
pub(super) const MUTABLE_PROJECTION: &str =
    "constant references cannot access mutable static storage";

/// An inline constant whose value needs itself
/// (`inline-specialized/cycle`): outside an instance, and in one.
pub const INLINE_CYCLE: &str = "cycle in inline constant values";
pub const INSTANCE_CYCLE: &str = "cycle in anonymous constant instance values";

/// The evaluation errors that are the program's: an initializer's or
/// inline constant's failure with another message is left to the
/// demand that reads it.
pub(super) const FAULTS: [&str; 19] = [
    INLINE_CYCLE,
    INSTANCE_CYCLE,
    OVERFLOW,
    DIVISION,
    SHIFT,
    NEGATION,
    super::constval::OUT_OF_BOUNDS,
    MUTABLE_STATIC,
    MUTABLE_PROJECTION,
    super::constframe::FRAMES,
    super::constframe::STEPS,
    super::constframe::STORAGE,
    super::constframe::EXEC_MUTABLE_STATIC,
    super::constframe::UNINITIALIZED,
    super::constframe::INDEXED,
    super::constframe::BORROWED,
    super::constmatch::UNINITIALIZED_PATTERN,
    super::constmem::SHARED_UNALIGNED,
    super::constmem::MUTABLE_UNALIGNED,
];

/// Whether typing error `message` leaves a value to the constant
/// machine: one outside the typer's evaluator ([`NOT_CONSTANT`]), or an
/// imported constant without a published value ([`NO_INITIALIZER`],
/// which lowering's machine evaluates from its template: core's
/// `Duration::MAX` and `NonZero::<u8>::MAX` in runtime bodies).
pub(super) fn is_machine_value(message: &str) -> bool {
    matches!(message, NOT_CONSTANT | NO_INITIALIZER)
}

/// The deepest expression nesting the evaluator walks.
const DEPTH: u32 = 4096;
/// The deepest nesting the constant machine walks, across its calls
/// (each frame continues its caller's nesting; the compiler thread's
/// stack holds it, [`crate::main`]).
const MACHINE_DEPTH: u32 = 1 << 16;

/// A constant value. Products live in the [`Arena`], shared by every
/// value naming them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    /// Two's-complement bits masked to the type's width.
    Int(u128, IntTy),
    /// An `f16`, `f32` or `f64` value, exact in the host's `f64`.
    Float(f64, FloatTy),
    /// An `f128` value's bits, computed by [`crate::literal::softfloat`]
    /// (no host type holds it exactly).
    Quad(u128),
    Bool(bool),
    Char(u32),
    /// A fieldless variant: a unit variant or unit struct.
    Variant(u32),
    Unit,
    /// Storage of the machine that holds no value: a local declared
    /// without one, or one moved away ([`Eval::vacate`]).
    Vacant,
    /// A tuple's or array's elements: `len` arena values from `first`.
    Tuple(u32, u32),
    Array(u32, u32),
    /// `[value; count]`: one arena value and its length.
    Repeat(u32, u64),
    /// A variant with fields: the variant's field values from `first`.
    Adt(u32, u32),
    /// A shared reference to an arena value.
    Ref(u32),
    /// A string's bytes `start..start + len` of [`Arena::bytes`].
    Str(u32, u32),
    /// A function value, opaque: it is stored and moved, never computed
    /// with (callable constants). It holds the function item's or
    /// closure's type, which the constants view prints.
    Fn(TyId),
    /// A raw pointer, opaque: stored and moved, never computed with or
    /// compared (the const checker rejects both); the constant machine
    /// computes its address and metadata (pointer constants).
    Ptr,
    /// A thin raw pointer made from an integer: opaque like
    /// [`Value::Ptr`] here, but a constant of it is a pattern by its
    /// address (pointer patterns).
    Address(u64),
    /// A pointer into the machine's storage: a mutable borrow, or a raw
    /// pointer to a local, an element of one or a temporary
    /// ([`super::constmem`]).
    Mut(super::constmem::Pointer),
    /// A union: its variant, the ordinal of the field holding its bytes
    /// ([`NONE`]: no byte is initialized) and that field's value's arena
    /// index.
    Union(u32, u32, u32),
}

/// The values products and references hold.
#[derive(Default)]
pub struct Arena {
    pub values: Vec<Value>,
    pub bytes: Vec<u8>,
    /// Per referent a borrow of a place with storage identity created,
    /// that storage and the selections from it (the constants view's
    /// projections). Another referent is its own allocation.
    pub places: FxMap<u32, Origin>,
    /// The referents that are byte string literals' arrays.
    pub byte_strings: FxMap<u32, ()>,
    /// Each inline constant's value outside an instance, by node key.
    pub inline: FxMap<u64, Value>,
    /// The referent of each borrow an inline constant's evaluation made,
    /// by the borrow's node key: its promoted storage.
    pub inline_borrows: FxMap<u64, u32>,
    /// The inline constant evaluations under way.
    pub inline_depth: u32,
    /// The inline constants being evaluated, by node key: one met again
    /// before its value is a cycle.
    pub inline_active: Vec<u64>,
    /// Each borrowed rvalue's value on its own, by the operand's node key,
    /// once the constant machine borrowed it outside any instance (`None`:
    /// not constant on its own): the promoted value its allocations hold
    /// ([`Eval::promoted_operand`]).
    pub promoted: FxMap<u64, Option<Value>>,
    /// Each referent reinterpreted between `str` and `[u8]`, by its slot:
    /// the other view's referent, built once (`Eval::pointer_transmute`).
    pub reinterpreted: FxMap<u32, u32>,
    /// Thin element pointers into immutable slices, arrays or referents,
    /// created by casting `&[T]` / `&[T; N]` / `&str` to an element pointer
    /// or offsetting a shared pointer (`Eval::ptr_offset`).
    pub(super) slice_ptrs: FxMap<u32, SlicePtr>,
}

/// How a [`SlicePtr`] interprets its `origin` allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PtrView {
    /// Pointer to the whole value stored in `origin` (`&A as *const [u8; 2]`).
    Single,
    /// Pointer into elements of `origin` (`Array`, `Repeat`, or `Str`).
    Elements,
}

/// A thin pointer into an immutable arena allocation (`Array`, `Repeat`,
/// `Str`, or a single cell), separating allocation identity, signed byte
/// displacement, element stride and view.
#[derive(Clone, Copy, Debug)]
pub(super) struct SlicePtr {
    pub origin: u32,
    pub byte_offset: i64,
    pub alloc_bytes: u64,
    pub elem_size: u64,
    pub origin_ty: TyId,
    pub origin_env: u32,
    pub view: PtrView,
}

/// The storage a borrowed place selects from: a static's, or the
/// referent of a reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Root {
    Static(u32),
    Referent(u32),
}

/// A borrowed place with storage identity: its root and the field or
/// element positions selected from it, outermost first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub root: Root,
    pub path: Vec<u64>,
}

/// A value the evaluation depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Dep {
    Variant(u32),
    Def(u32),
    /// Every discriminant of an enum, which reading an enum value's tag
    /// needs (rustc's layout of the enum).
    Enum(u32),
    /// An anonymous constant: a const argument's expression `(file,
    /// node)`.
    Anon(u32, u32),
    /// A generic associated constant's instance
    /// ([`super::assocconst::ConstEnv::insts`]).
    Inst(u32),
}

/// A dependency on the evaluation path: its static dependencies in
/// source order, the next one to visit, and, once a dynamic dependency
/// stopped its evaluation, the values of its completed subexpressions.
struct Visit {
    dep: Dep,
    deps: Vec<Dep>,
    next: usize,
    memo: Option<RefCell<FxMap<u32, Value>>>,
    /// Whether its expression runs on the constant machine
    /// ([`Cx::needs_machine`]).
    machine: bool,
}

pub(super) enum Stop {
    Need(Dep),
    Fail(TypeError),
    /// A `break`, `continue` or `return` under way in the constant
    /// machine ([`super::constframe`]).
    Flow(super::constframe::Flow),
}

impl From<TypeError> for Stop {
    fn from(error: TypeError) -> Stop {
        Stop::Fail(error)
    }
}

pub(super) type EResult<V> = Result<V, Stop>;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Open,
    Done(Value),
}

/// The solved dependencies, shared by the discriminants and the constant
/// patterns ([`super::constpat`]) so each constant is evaluated once.
#[derive(Default)]
pub struct Solved {
    states: FxMap<Dep, State>,
    /// The solve stack, and the dependencies failed solves left open.
    path: (Vec<Visit>, Vec<Dep>),
    /// The open-list length the current root's solve started at, kept
    /// while a solve stopped at an unchecked body resumes
    /// ([`Cx::resume_root`]).
    mark: usize,
    pub arena: RefCell<Arena>,
}

impl Solved {
    /// The solved value of constant or static `def`, if any.
    pub(super) fn value_of(&self, def: u32) -> Option<Value> {
        match self.states.get(&Dep::Def(def)) {
            Some(&State::Done(value)) => Some(value),
            _ => None,
        }
    }

    /// Drops the open states the failed solves left, so a later demand
    /// evaluates them again (only those: early evaluations reopen after
    /// every stop, `constscale.py earlyargs`).
    pub(super) fn reopen(&mut self) {
        for dep in self.path.1.drain(..) {
            if matches!(self.states.get(&dep), Some(State::Open)) {
                self.states.remove(&dep);
            }
        }
    }
}

pub(super) fn mask(int: IntTy, on: Platform) -> u128 {
    u128::MAX >> (128 - int.bits(on))
}

/// The signed value of `bits` in `int`.
pub(super) fn signed(bits: u128, int: IntTy, on: Platform) -> i128 {
    let shift = 128 - int.bits(on);
    ((bits << shift) as i128) >> shift
}

/// Whether the mathematical value fits `int`.
pub(super) fn fits(value: i128, int: IntTy, on: Platform) -> bool {
    if int.is_signed() {
        signed(value as u128 & mask(int, on), int, on) == value
    } else {
        value >= 0 && (value as u128) <= mask(int, on)
    }
}

impl Cx<'_> {
    /// Evaluates every enum's discriminants, in declaration order.
    pub fn discriminants(&mut self) -> TResult<Solved> {
        let mut solved = Solved::default();
        for adt in 0..self.out.records.adts.len() {
            let a = self.out.records.adts[adt];
            // An imported enum's discriminants are its provider's.
            let imported = matches!(self.out.types.kind(a.ty), TyKind::Adt { def, .. } if self.k.imported.contains(def));
            if !a.is_enum || imported {
                continue;
            }
            // A generic enum's discriminant names no parameter (rustc's
            // anonymous constants; `discriminants/enclosing-*`).
            for v in a.first..a.first + a.count {
                let node = self.out.records.variants[v as usize].discr_node;
                if node != NONE
                    && let Some(at) = self.first_param_use_at(a.file, NodeId::from_index(node))
                {
                    return Err(self.error(a.file, at, super::generics::CONST_GENERIC));
                }
            }
            for v in a.first..a.first + a.count {
                self.demand_root(&mut solved, Dep::Variant(v))?;
            }
            let states = &solved.states;
            let mut seen: FxMap<u128, ()> = FxMap::default();
            for v in a.first..a.first + a.count {
                let Some(State::Done(Value::Int(bits, _))) = states.get(&Dep::Variant(v)) else {
                    unreachable!("a solved discriminant");
                };
                self.out.records.discrs[v as usize] = *bits;
                if seen.insert(*bits, ()).is_some() {
                    return Err(self.variant_error(v, DUPLICATE));
                }
            }
        }
        Ok(solved)
    }

    /// The value of the constant `def`, evaluated on first demand.
    pub fn constant(&mut self, solved: &mut Solved, def: u32) -> TResult<Value> {
        if let Some(value) = self.primitive_value(def) {
            return Ok(value);
        }
        // A pattern's associated constant use.
        if def as usize >= self.k.defs.len() {
            let dep = self.pattern_dep(def)?;
            return self.demand_root(solved, dep);
        }
        self.demand_root(solved, Dep::Def(def))
    }

    /// [`Cx::solve_root`] of a crate whose bodies are typed: a stop at an
    /// imported body no one decoded resumes once it is.
    pub(super) fn demand_root(&mut self, solved: &mut Solved, root: Dep) -> TResult<Value> {
        self.anon.missing_import.set(None);
        let mut result = self.solve_root(solved, root);
        while result.is_err()
            && let Some(def) = self.anon.missing_import.take()
        {
            self.demand_const_body(def)?;
            result = self.resume_root(solved, root);
        }
        result
    }

    /// The value of `root`, evaluated with its dependencies on demand.
    pub(super) fn solve_root(&self, solved: &mut Solved, root: Dep) -> TResult<Value> {
        let Solved {
            states,
            path,
            mark,
            arena,
        } = solved;
        *mark = path.1.len();
        self.solve(states, path, arena, root)?;
        match states.get(&root) {
            Some(State::Done(value)) => Ok(*value),
            _ => unreachable!("a solved constant"),
        }
    }

    /// Continues the solve of `root` that stopped at a dependency whose
    /// body was unchecked, once that body is checked: its path and open
    /// states are kept, so each early dependency costs one stop, not a
    /// rescan of the root and its solved dependencies (a const argument
    /// reading n unchecked constants is linear, projection).
    pub(super) fn resume_root(&self, solved: &mut Solved, root: Dep) -> TResult<Value> {
        let Solved {
            states,
            path,
            mark,
            arena,
        } = solved;
        self.solve_path(states, &mut path.0, &mut path.1, arena, *mark)?;
        match states.get(&root) {
            Some(State::Done(value)) => Ok(*value),
            _ => unreachable!("a solved constant"),
        }
    }

    /// Keeps the integer value of each constant item a body names as a
    /// division operand or an index (promotes a division by a known
    /// divisor and an in-bounds constant index). A constant that fails
    /// has no value; the failure is not reported here, and its open
    /// states are dropped so a later demand evaluates it again.
    pub fn operand_values(&mut self, solved: &mut Solved) {
        for def in std::mem::take(&mut self.operand_consts) {
            if self.out.operand_ints.contains_key(&def) {
                continue;
            }
            match self.constant(solved, def) {
                Ok(Value::Int(bits, int)) => {
                    let value = if int.is_signed() {
                        Some(signed(bits, int, self.platform()))
                    } else {
                        i128::try_from(bits).ok()
                    };
                    if let Some(value) = value {
                        self.out.operand_ints.insert(def, value);
                    }
                }
                Ok(_) => {}
                Err(_) => solved.reopen(),
            }
        }
    }

    /// Evaluates every closed free constant and static initializer, used
    /// or not, in definition order (the reference evaluates them while
    /// typing, in every view). A fault the evaluator finds is the
    /// program's error; a value outside the evaluator (statements, a
    /// `const fn` call) or another failure is left to the demand that
    /// reads it and to the constant machine, which lowering runs on the
    /// same initializers. Each initializer is solved once ([`Solved`]),
    /// so the pass is linear in the initializers.
    pub(super) fn evaluate_initializers(&mut self, solved: &mut Solved) -> TResult<()> {
        for def in self.k.own_defs() {
            let d = &self.k.defs[def as usize];
            if !matches!(d.kind, DefKind::Const | DefKind::Static)
                || d.file == NONE
                || self.const_owner(def).is_some()
            {
                continue;
            }
            if let Err(error) = self.demand_root(solved, Dep::Def(def)) {
                solved.reopen();
                if FAULTS.contains(&error.message) {
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    /// The value of expression `node` outside any instance, solving the
    /// constants it reads on demand; `None` when the evaluator cannot
    /// compute it (the constants view's operands). Each solved
    /// dependency restarts the evaluation, at most once per dependency.
    pub(super) fn evaluate_node(
        &self,
        solved: &mut Solved,
        file: u32,
        node: NodeId,
        run: bool,
    ) -> Option<Value> {
        let machine = run && self.needs_machine(file, node);
        self.evaluate_on(solved, file, node, (run, machine)).ok()
    }

    /// [`Cx::evaluate_node`], on the constant machine or not: the error
    /// that stopped it otherwise (a dependency's own, once).
    pub(super) fn evaluate_on(
        &self,
        solved: &mut Solved,
        file: u32,
        node: NodeId,
        (run, machine): (bool, bool),
    ) -> TResult<Value> {
        loop {
            let result = {
                let Solved { states, arena, .. } = &*solved;
                let lookup = |dep: Dep| match states.get(&dep) {
                    Some(State::Done(value)) => Ok(*value),
                    _ => Err(Stop::Need(dep)),
                };
                let eval = Eval {
                    cx: self,
                    lookup: &lookup,
                    memo: None,
                    arena,
                    env: NONE,
                    run,
                    static_run: false,
                    machine: super::constframe::Machine::on(arena),
                    owes: Default::default(),
                };
                eval.root(file, node, machine)
            };
            match result {
                Ok(value) => return Ok(value),
                Err(Stop::Need(dep)) if !solved.states.contains_key(&dep) => {
                    if let Err(error) = self.solve_root(solved, dep) {
                        solved.reopen();
                        return Err(error);
                    }
                }
                Err(Stop::Fail(error)) => return Err(error),
                Err(_) => return Err(self.error(file, node, NOT_CONSTANT)),
            }
        }
    }

    fn variant_error(&self, v: u32, message: &'static str) -> TypeError {
        let file = self.out.records.adts[self.out.records.variants[v as usize].adt as usize].file;
        let node = NodeId::from_index(self.out.records.variants[v as usize].node);
        self.error(file, node, message)
    }

    fn solve(
        &self,
        states: &mut FxMap<Dep, State>,
        (path, open): &mut (Vec<Visit>, Vec<Dep>),
        arena: &RefCell<Arena>,
        root: Dep,
    ) -> TResult<()> {
        if states.contains_key(&root) {
            return Ok(());
        }
        if let Some(value) = self.imported_static(arena, root)? {
            states.insert(root, State::Done(value));
            return Ok(());
        }
        path.clear();
        // A completed solve leaves none of its states open.
        let mark = open.len();
        states.insert(root, State::Open);
        open.push(root);
        path.push(self.visit(root)?);
        self.solve_path(states, path, open, arena, mark)
    }

    /// Runs the solve stack `path` to completion; `mark` is the open-list
    /// length its root started at. A dependency whose body is unchecked
    /// stops it with its path intact ([`Cx::resume_root`]).
    fn solve_path(
        &self,
        states: &mut FxMap<Dep, State>,
        path: &mut Vec<Visit>,
        open: &mut Vec<Dep>,
        arena: &RefCell<Arena>,
        mark: usize,
    ) -> TResult<()> {
        while let Some(top) = path.last_mut() {
            let listed = top.next < top.deps.len();
            let need = if let Some(&dep) = top.deps.get(top.next) {
                top.next += 1;
                dep
            } else {
                let dep = top.dep;
                match self.evaluate(states, arena, dep, top.memo.as_ref(), top.machine) {
                    Ok(value) => {
                        states.insert(dep, State::Done(value));
                        path.pop();
                        continue;
                    }
                    // A dynamic dependency: evaluation resumes once it is
                    // solved, from the memoized subexpressions.
                    Err(Stop::Need(need)) => {
                        top.memo.get_or_insert_with(Default::default);
                        need
                    }
                    Err(Stop::Fail(error)) => return Err(error),
                    Err(Stop::Flow(_)) => return Err(self.dep_error(dep, NOT_CONSTANT)),
                }
            };
            match states.get(&need) {
                Some(State::Done(_)) => {}
                Some(State::Open) => {
                    let top = path.last().map(|v| v.dep);
                    return Err(self.cycle_error(top, need));
                }
                // Before every body is checked (the const arguments), a
                // dependency whose body is unchecked stops the solve.
                None if let Some(def) = self.unchecked_body(need) => {
                    self.anon.missing.set(Some(def));
                    // A resumed solve demands it again.
                    if listed && let Some(top) = path.last_mut() {
                        top.next -= 1;
                    }
                    return Err(self.dep_error(need, NOT_CONSTANT));
                }
                None => {
                    if let Some(value) = self.imported_static(arena, need)? {
                        states.insert(need, State::Done(value));
                        continue;
                    }
                    states.insert(need, State::Open);
                    open.push(need);
                    path.push(self.visit(need)?);
                }
            }
        }
        open.truncate(mark);
        Ok(())
    }

    /// The value of `dep` when it is an imported static, which has no
    /// initializer to visit: its provider's. A read of one without a
    /// value faults at the read ([`Eval::path`]). An imported constant's,
    /// or its instance's (metadata version 24), is its provider's value,
    /// else its template's: the constant machine's.
    fn imported_static(&self, arena: &RefCell<Arena>, dep: Dep) -> TResult<Option<Value>> {
        let def = match dep {
            Dep::Def(def) => def,
            Dep::Inst(i) => self.consts.insts[i as usize].0,
            _ => return Ok(None),
        };
        if !self.k.imported.contains(def) {
            return Ok(None);
        }
        let value = match (dep, self.k.defs[def as usize].kind) {
            (Dep::Def(_), DefKind::Static) => {
                self.imported_static_value(&mut arena.borrow_mut(), def)
            }
            (Dep::Def(_), _) => self
                .imported_value(def)
                .or_else(|| self.imported_const_leaves(&mut arena.borrow_mut(), def)),
            _ => None,
        };
        // An imported constant without a value its typer reads (a source
        // library's unevaluated scalar inherent constant) has no
        // initializer here (the reference's message).
        let unvalued = matches!(
            self.k.imported.decl(def),
            Some((
                _,
                crate::metadata::Decl::Const {
                    value: None,
                    leaves: None,
                    ..
                }
            ))
        );
        match value {
            None if self.has_imported_value(def) => Ok(None),
            // Its initializer's template is evaluated here.
            None if unvalued && self.has_template(def) => Ok(None),
            Some(value) => Ok(Some(value)),
            None if unvalued => Err(TypeError::new(0, 0, NO_INITIALIZER)),
            None => Err(TypeError::new(0, 0, NOT_CONSTANT)),
        }
    }

    /// The imported constant `dep` is, or is an instance of.
    fn imported_const(&self, dep: Dep) -> Option<u32> {
        let def = match dep {
            Dep::Def(def) => def,
            Dep::Inst(i) => self.consts.insts[i as usize].0,
            _ => return None,
        };
        self.k.imported.contains(def).then_some(def)
    }

    /// Scans a dependency's expression once: rejects non-constant calls
    /// and lists its static dependencies.
    fn visit(&self, dep: Dep) -> TResult<Visit> {
        let mut deps = Vec::new();
        let mut machine = self.imported_const(dep).is_some();
        match dep {
            // An imported constant's template.
            _ if machine => {}
            Dep::Variant(v) => {
                let variant = self.out.records.variants[v as usize];
                let a = self.out.records.adts[variant.adt as usize];
                if variant.discr_node != NONE {
                    let node = NodeId::from_index(variant.discr_node);
                    self.scan(a.file, node, &mut deps)?;
                    machine = self.needs_machine(a.file, node);
                } else if v != a.first {
                    deps.push(Dep::Variant(v - 1));
                }
            }
            Dep::Def(def) => {
                let (file, node, item) = self.item_of(def);
                match initializer(&item.kind) {
                    Some(value) => {
                        self.scan(file, value, &mut deps)?;
                        machine = self.needs_machine(file, value);
                    }
                    None => return Err(self.error(file, node, NOT_CONSTANT)),
                }
            }
            Dep::Enum(adt) => {
                let a = self.out.records.adts[adt as usize];
                deps.extend((a.first..a.first + a.count).map(Dep::Variant));
            }
            Dep::Anon(file, node) => {
                self.scan(file, NodeId::from_index(node), &mut deps)?;
                machine = self.needs_machine(file, NodeId::from_index(node));
            }
            Dep::Inst(i) => {
                let def = self.consts.insts[i as usize].0;
                let (file, node, item) = self.item_of(def);
                match initializer(&item.kind) {
                    Some(value) => {
                        self.scan_in(file, value, &mut deps, i)?;
                        machine = self.needs_machine(file, value);
                    }
                    None => return Err(self.error(file, node, NOT_CONSTANT)),
                }
            }
        }
        Ok(Visit {
            dep,
            deps,
            next: 0,
            memo: None,
            machine,
        })
    }

    /// The static dependencies of a constant's or static's initializer or
    /// of an enum's discriminants (checks their bodies ahead).
    pub(super) fn body_deps(&self, def: u32) -> TResult<Vec<Dep>> {
        let mut deps = Vec::new();
        match self.k.defs[def as usize].kind {
            DefKind::Const | DefKind::Static => {
                let (file, _, item) = self.item_of(def);
                if let Some(value) = initializer(&item.kind) {
                    self.scan(file, value, &mut deps)?;
                }
            }
            DefKind::Enum => {
                if let Some(&adt) = self.out.records.of_def.get(&def) {
                    let a = self.out.records.adts[adt as usize];
                    for v in a.first..a.first + a.count {
                        let node = self.out.records.variants[v as usize].discr_node;
                        if node != NONE {
                            self.scan(a.file, NodeId::from_index(node), &mut deps)?;
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(deps)
    }

    /// Rejects any call other than a constructor's or a `const fn`'s in
    /// the typed constant initializer at `root` (rustc's const checking
    /// of every constant item); its body's facts start at `facts_from`.
    /// A `const fn` (a user one, or the library's `len`) is evaluated
    /// by constant evaluation and operator typing where a value is
    /// demanded.
    pub(super) fn scan_calls(&self, file: u32, root: NodeId, facts_from: usize) -> TResult<()> {
        self.scan_with(file, root, &mut Vec::new(), NONE, Some(facts_from))
    }

    /// Rejects any call other than a constructor's in the expression at
    /// `root`, then appends its named constants and directly cast unit
    /// variants in source order (unselected branches included).
    pub(super) fn scan(&self, file: u32, root: NodeId, deps: &mut Vec<Dep>) -> TResult<()> {
        self.scan_in(file, root, deps, NONE)
    }

    /// [`Cx::scan`] in instance `env`'s arguments ([`NONE`] outside one):
    /// an associated constant's use reads its resolved value.
    fn scan_in(&self, file: u32, root: NodeId, deps: &mut Vec<Dep>, env: u32) -> TResult<()> {
        self.scan_with(file, root, deps, env, None)
    }

    /// [`Cx::scan_in`]; with `typed` (the first of the typed body's
    /// facts), a call whose typed callee is a `const fn` is allowed.
    fn scan_with(
        &self,
        file: u32,
        root: NodeId,
        deps: &mut Vec<Dep>,
        env: u32,
        typed: Option<usize>,
    ) -> TResult<()> {
        let ast = &self.k.files[file as usize].ast;
        // The typed body's method callees by node key, indexed once.
        let mut methods: Vec<(u64, TyId)> = Vec::new();
        if let Some(from) = typed {
            for &(key, fact) in &self.out.facts[from..] {
                if let Fact::Method { callee, .. } = fact {
                    methods.push((key, callee));
                }
            }
            methods.sort_unstable_by_key(|m| m.0);
        }
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            children.clear();
            if let Kind::Block { .. } = ast.node(node).kind {
                let source = &self.k.files[file as usize];
                (self.out).reached_statements(source, file, node, &mut children);
                stack.extend(children.iter().rev());
                continue;
            }
            walk::children(ast, node, &mut children);
            match ast.node(node).kind {
                // No call runs one of whose operands diverges.
                Kind::Call { .. }
                | Kind::MethodCall(_)
                | Kind::GenericMethodCall { .. }
                | Kind::Binary { .. }
                | Kind::Unary { .. }
                | Kind::Index { .. }
                    if (children.iter()).any(|&operand| self.out.diverges(file, operand)) => {}
                Kind::For { iter, .. } if self.out.diverges(file, iter) => {}
                Kind::Call { callee, .. } => {
                    // A typed `const fn` callee is allowed in every scan: a
                    // value the typer cannot compute is the constant
                    // machine's, a typed one's is an error there.
                    let callee_ty = self.out.node_types[file as usize][callee.index() as usize];
                    let callee_ty = self.out.types.called_item(callee_ty);
                    if callee_ty != NONE && self.runtime_only_callee(callee_ty) {
                        return Err(self.error(file, root, super::constfn::RUNTIME_ONLY));
                    }
                    self.const_stable_call(file, node, callee_ty)?;
                    if let Some(message) =
                        super::constcall::bound_error(self.k, &self.out, NONE, callee_ty, true)
                    {
                        return Err(self.error(file, node, message));
                    }
                    match (callee_ty != NONE)
                        .then(|| self.const_trait_call(file, node, callee_ty))
                        .flatten()
                    {
                        Some(result) => result?,
                        None if !self.ctor_callee(file, callee)
                            && !(callee_ty != NONE
                                && (self.const_callee(callee_ty) || self.ctor_item(callee_ty))) =>
                        {
                            return Err(self.error(file, root, CALL));
                        }
                        None => {}
                    }
                }
                Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => {
                    let method = self.scanned_method(file, node, typed, &methods);
                    if method.is_some_and(|callee| self.runtime_only_callee(callee)) {
                        return Err(self.error(file, root, super::constfn::RUNTIME_ONLY));
                    }
                    self.const_stable_call(file, node, method.unwrap_or(NONE))?;
                    if let Some(message) = method.and_then(|callee| {
                        super::constcall::bound_error(self.k, &self.out, NONE, callee, true)
                    }) {
                        return Err(self.error(file, node, message));
                    }
                    match method.and_then(|callee| self.const_trait_call(file, node, callee)) {
                        Some(result) => result?,
                        None if !method.is_some_and(|callee| self.const_callee(callee)) => {
                            return Err(self.error(file, root, CALL));
                        }
                        None => {}
                    }
                }
                // An overloaded operator or index is its method's call;
                // a `for` loop calls `IntoIterator::into_iter`.
                Kind::For { .. } => return Err(self.error(file, root, CALL)),
                // Its member of a const impl is allowed, as a call's (core's
                // `type_id::<Self>() == type_id::<()>()` through `const
                // impl PartialEq for TypeId`).
                Kind::Binary { .. }
                | Kind::Unary { .. }
                | Kind::Index { .. }
                | Kind::Range { .. } => {
                    let method = self.scanned_method(file, node, typed, &methods);
                    // An array's constant subslice is a call of its `Index`.
                    if let Kind::Index { index, .. } = ast.node(node).kind
                        && method.is_none()
                        && matches!(ast.node(index).kind, Kind::Range { .. })
                    {
                        return Err(self.error(file, root, CALL));
                    }
                    match method.and_then(|callee| self.const_trait_call(file, node, callee)) {
                        Some(result) => result?,
                        None if method.is_some_and(|callee| !self.const_callee(callee)) => {
                            return Err(self.error(file, root, CALL));
                        }
                        None => {}
                    }
                }
                Kind::Cast { value, .. } => {
                    if let Some(v) = self.cast_variant(file, value) {
                        deps.push(Dep::Variant(v));
                        // The variant path itself is not read.
                        stack.extend(children.iter().rev().filter(|&&c| c != value));
                        continue;
                    }
                }
                Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => {
                    if let Some(dep) = self.read_dep(file, node, env) {
                        deps.push(dep);
                    }
                }
                // A nested item is its own (core's `RawWaker::NOOP`
                // initializer block declares `const VTABLE`, whose
                // closures and calls its own check reads), as rustc's
                // const checking of each body.
                Kind::Item(_) => continue,
                // So is a (non-const) closure's body: the constant holds
                // the closure, which it never calls (std's `const
                // FUNCTIONS: &OsFunctions = &OsFunctions { format_os_error:
                // |code, fmt| fmt.write_str(&error_string(code)), .. }`).
                Kind::Closure { .. } => continue,
                // So is a repeat count: an anonymous constant the typer
                // evaluated (`[false; LINTS.len()]`).
                Kind::Repeat { value, .. } => {
                    stack.push(value);
                    continue;
                }
                // Configuration may have disabled it (zmij's `static
                // STATIC_DATA` initializes an aarch64 field by a
                // `transmute` call; the language profile audit scans
                // statics too).
                Kind::Attributed { .. } => {
                    let configured = &self.k.files[file as usize].configured;
                    stack.extend(walk::active(ast, configured, node));
                    continue;
                }
                _ => {}
            }
            stack.extend(children.iter().rev());
        }
        Ok(())
    }

    /// The method callee of node `node` a scan sees: the typed body's
    /// (`methods`), else an early evaluation's indexed facts (`const
    /// STAGES: usize = u8::BITS.ilog2() as usize` read by a signature).
    fn scanned_method(
        &self,
        file: u32,
        node: NodeId,
        typed: Option<usize>,
        methods: &[(u64, TyId)],
    ) -> Option<TyId> {
        // The facts are indexed during early evaluations and sorted once
        // typing ends: the constant phases' scans read the typed callee
        // then too (core's `uN::BITS = Self::MAX.count_ones()` read by a
        // `const fn`'s `Self::BITS`).
        if typed.is_none() && (self.anon.early.is_some() || self.anon.facts_sorted) {
            return self
                .facts_at(file, node)
                .iter()
                .find_map(|&(_, fact)| match fact {
                    Fact::Method { callee, .. } => Some(callee),
                    _ => None,
                });
        }
        let key = node_key(file, node.index());
        methods
            .binary_search_by_key(&key, |m| m.0)
            .ok()
            .map(|at| methods[at].1)
    }

    /// The constant a path in instance `env`'s expression reads: an
    /// associated use's resolved value, else a closed constant itself.
    fn read_dep(&self, file: u32, node: NodeId, env: u32) -> Option<Dep> {
        if let Some(dep) = self.consts.dep_of(env, node_key(file, node.index())) {
            return Some(dep);
        }
        let def = self.reference(file, node, Ns::Value)?;
        // A primitive or imported constant's value is known: no
        // dependency.
        if self.primitive_const(def).is_some() || self.k.imported.contains(def) {
            return None;
        }
        (self.k.defs[def as usize].kind == DefKind::Const && self.closed_const(def))
            .then_some(Dep::Def(def))
    }

    /// Whether a call's callee is a constructor: a constructor path, or a
    /// group, statement-free block or `if` whose every result is one.
    /// Whether a typed callee `ty` is a `const fn`: a user function
    /// declared `const` (an imported one by its declaration), or the
    /// library's slice `len`.
    fn const_callee(&self, ty: TyId) -> bool {
        let TyKind::FnItem { def, .. } = self.out.types.kind(ty) else {
            return false;
        };
        // An imported function is const as its provider declared it, or
        // comptime.
        if let Some((
            _,
            crate::metadata::Decl::Function {
                is_const, comptime, ..
            },
        )) = self.k.imported.decl(def)
        {
            return is_const || comptime;
        }
        // The library's members: its slice `len` is const; its operator
        // traits' methods are not (`primitive-add/const-call`).
        if self.is_library_member(def) || self.k.defs[def as usize].file == NONE {
            return self.k.library_const_fn(def);
        }
        if self.k.defs[def as usize].kind != DefKind::Function {
            return false;
        }
        let (_, _, item) = self.item_of(def);
        // A comptime function's calls were typed ([`Cx::is_comptime`]).
        matches!(item.kind, ItemKind::Function(sig) if sig.is_const)
            || self.comptime.get(&def) == Some(&true)
    }

    /// Whether a typed callee `ty` is a constructor's item: a value that
    /// holds one (`let f = W; f(5)`) is called as its path is.
    fn ctor_item(&self, ty: TyId) -> bool {
        matches!(self.out.types.kind(ty), TyKind::FnItem { def, .. }
            if matches!(self.k.defs[def as usize].kind, DefKind::Constructor | DefKind::Variant))
    }

    /// A constant initializer's call at `node` of trait member `callee`
    /// (`const_trait_impl`): allowed, or its error at the call (a member
    /// of a trait that is not const is the initializer's non-const call);
    /// `None` for any other callee.
    fn const_trait_call(&self, file: u32, node: NodeId, callee: TyId) -> Option<TResult<()>> {
        use super::constcall::{ConstCall, NONCONST_METHOD, UNPROVEN, classify};
        if let Err(error) = self.const_stable_call(file, node, callee) {
            return Some(Err(error));
        }
        Some(match classify(self.k, &self.out, NONE, callee)? {
            ConstCall::Allowed => Ok(()),
            ConstCall::NotConst => return None,
            ConstCall::NonConstMethod => Err(self.error(file, node, NONCONST_METHOD)),
            ConstCall::Unproven => {
                let message = self.on_const_message(NONE, callee).unwrap_or(UNPROVEN);
                Err(self.error(file, node, message))
            }
        })
    }

    /// Whether a typed callee `ty` is a runtime-only intrinsic's item.
    fn runtime_only_callee(&self, ty: TyId) -> bool {
        matches!(self.out.types.kind(ty), TyKind::FnItem { def, .. } if self.k.runtime_only_intrinsic(def))
    }

    pub(super) fn ctor_callee(&self, file: u32, callee: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![callee];
        while let Some(node) = stack.pop() {
            match ast.node(node).kind {
                Kind::Group(inner) => stack.push(inner),
                Kind::Block {
                    stmts,
                    tail: Some(tail),
                    ..
                } if ast.list(stmts).is_empty() => stack.push(tail),
                Kind::If {
                    then,
                    els: Some(els),
                    ..
                } => stack.extend([then, els]),
                _ => {
                    let ctor = self.reference(file, node, Ns::Value).is_some_and(|def| {
                        matches!(
                            self.k.defs[def as usize].kind,
                            DefKind::Constructor | DefKind::Variant
                        )
                    });
                    if !ctor {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// The unit variants a `const fn` body casts directly (`F::B as
    /// isize`, through groups), taken or not, up to a block's first
    /// diverging statement (rustc's MIR has none of the code after it,
    /// `after-return-cast`): its nested items and closures are their own.
    pub(super) fn body_cast_variants(&self, file: u32, body: NodeId) -> Vec<u32> {
        let ast = &self.k.files[file as usize].ast;
        let mut out = Vec::new();
        let mut stack = vec![body];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            children.clear();
            match ast.node(node).kind {
                Kind::Item(_) | Kind::Closure { .. } => continue,
                Kind::Cast { value, .. } => out.extend(self.cast_variant(file, value)),
                Kind::Block { .. } => {
                    let source = &self.k.files[file as usize];
                    (self.out).reached_statements(source, file, node, &mut children);
                    stack.extend(children.iter().rev());
                    continue;
                }
                _ => {}
            }
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev());
        }
        out
    }

    /// The unit variant a cast operand names directly (parentheses
    /// aside), which rustc casts through its discriminant constant.
    fn cast_variant(&self, file: u32, mut operand: NodeId) -> Option<u32> {
        let ast = &self.k.files[file as usize].ast;
        while let Kind::Group(inner) = ast.node(operand).kind {
            operand = inner;
        }
        if !matches!(ast.node(operand).kind, Kind::Name | Kind::Path { .. }) {
            return None;
        }
        let def = self.reference(file, operand, Ns::Value)?;
        if !matches!(
            self.k.defs[def as usize].kind,
            DefKind::Variant | DefKind::Constructor
        ) {
            return None;
        }
        let v = *self.out.records.variant_of.get(&def)?;
        let variant = self.out.records.variants[v as usize];
        (self.out.records.adts[variant.adt as usize].is_enum
            && variant.shape == crate::syntax::Shape::Unit)
            .then_some(v)
    }

    /// The cycle `need` closes when dependency `top` reads it: an
    /// associated constant's at the use that reads it, others at `need`
    /// ([`Cx::dep_error`]).
    fn cycle_error(&self, top: Option<Dep>, need: Dep) -> TypeError {
        let associated = match need {
            Dep::Def(def) => self.const_owner(def).is_some(),
            Dep::Inst(_) => true,
            _ => false,
        };
        if associated
            && let Some(top) = top
            && let Some((file, node)) = self.use_reading(top, need)
        {
            return self.error(file, node, super::assocconst::USE_CYCLE);
        }
        self.dep_error(need, CYCLE)
    }

    /// The first associated constant use in `top`'s expression (in
    /// [`Cx::scan_in`]'s order) that reads `need`.
    fn use_reading(&self, top: Dep, need: Dep) -> Option<(u32, NodeId)> {
        let (file, root, env) = match top {
            Dep::Def(def) => {
                let (file, _, item) = self.item_of(def);
                (file, initializer(&item.kind)?, NONE)
            }
            Dep::Inst(i) => {
                let (file, _, item) = self.item_of(self.consts.insts[i as usize].0);
                (file, initializer(&item.kind)?, i)
            }
            Dep::Anon(file, node) => (file, NodeId::from_index(node), NONE),
            Dep::Variant(v) => {
                let variant = self.out.records.variants[v as usize];
                if variant.discr_node == NONE {
                    return None;
                }
                (
                    self.out.records.adts[variant.adt as usize].file,
                    NodeId::from_index(variant.discr_node),
                    NONE,
                )
            }
            Dep::Enum(_) => return None,
        };
        let ast = &self.k.files[file as usize].ast;
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            // A path read as a closed constant names it (its declaration
            // may have been elaborated since the scan).
            if matches!(
                ast.node(node).kind,
                Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
            ) && match self.consts.dep_of(env, node_key(file, node.index())) {
                Some(dep) => dep == need,
                None => {
                    matches!(need, Dep::Def(def) if self.reference(file, node, Ns::Value) == Some(def))
                }
            } {
                return Some((file, node));
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev());
        }
        None
    }

    pub(super) fn dep_error(&self, dep: Dep, message: &'static str) -> TypeError {
        match dep {
            Dep::Variant(v) => self.variant_error(v, message),
            // An imported definition has no source here.
            Dep::Def(def) if self.k.defs[def as usize].file == NONE => {
                TypeError::new(0, 0, message)
            }
            // At the initializer that closes the cycle.
            Dep::Def(def) => {
                let (file, node, item) = self.item_of(def);
                self.error(file, initializer(&item.kind).unwrap_or(node), message)
            }
            Dep::Enum(adt) => {
                let a = self.out.records.adts[adt as usize];
                self.error(a.file, NodeId::from_index(a.node), message)
            }
            Dep::Anon(file, node) => self.error(file, NodeId::from_index(node), message),
            Dep::Inst(i) => self.dep_error(Dep::Def(self.consts.insts[i as usize].0), message),
        }
    }

    /// The value of one dependency whose static dependencies are solved;
    /// a static it reads or an enum whose tag it reads may be pending.
    fn evaluate(
        &self,
        states: &FxMap<Dep, State>,
        arena: &RefCell<Arena>,
        dep: Dep,
        memo: Option<&RefCell<FxMap<u32, Value>>>,
        machine: bool,
    ) -> EResult<Value> {
        let lookup = |dep: Dep| match states.get(&dep) {
            Some(State::Done(value)) => Ok(*value),
            _ => Err(Stop::Need(dep)),
        };
        let env = match dep {
            Dep::Inst(i) => i,
            _ => NONE,
        };
        let static_run =
            matches!(dep, Dep::Def(def) if self.k.defs[def as usize].kind == DefKind::Static);
        let eval = Eval {
            cx: self,
            lookup: &lookup,
            memo,
            arena,
            env,
            run: true,
            static_run,
            machine: super::constframe::Machine::on(arena),
            owes: Default::default(),
        };
        if let Some(def) = self.imported_const(dep) {
            return eval.imported_root(def);
        }
        match dep {
            Dep::Variant(v) => {
                let variant = self.out.records.variants[v as usize];
                let adt = variant.adt;
                let int = self.out.records.discr_ty(adt);
                let file = self.out.records.adts[adt as usize].file;
                if variant.discr_node != NONE {
                    return eval.root(file, NodeId::from_index(variant.discr_node), machine);
                }
                let first = self.out.records.adts[adt as usize].first;
                if v == first {
                    let start = self.library_first_discriminant(adt).unwrap_or(0);
                    return Ok(Value::Int(start as u128 & mask(int, self.platform()), int));
                }
                let Value::Int(bits, _) = lookup(Dep::Variant(v - 1))? else {
                    unreachable!("an integer discriminant");
                };
                let next = if int.is_signed() {
                    signed(bits, int, self.platform())
                        .checked_add(1)
                        .filter(|&n| fits(n, int, self.platform()))
                } else {
                    bits.checked_add(1)
                        .filter(|&n| n <= mask(int, self.platform()))
                        .map(|n| n as i128)
                };
                match next {
                    Some(n) => Ok(Value::Int(n as u128 & mask(int, self.platform()), int)),
                    None => Err(self.variant_error(v, IMPLICIT).into()),
                }
            }
            Dep::Def(def) => {
                let (file, node, item) = self.item_of(def);
                match initializer(&item.kind) {
                    Some(value) => eval.root(file, value, machine),
                    None => Err(self.error(file, node, NOT_CONSTANT).into()),
                }
            }
            Dep::Enum(_) => Ok(Value::Unit),
            Dep::Anon(file, node) => eval.root(file, NodeId::from_index(node), machine),
            Dep::Inst(i) => {
                let def = self.consts.insts[i as usize].0;
                let (file, node, item) = self.item_of(def);
                match initializer(&item.kind) {
                    Some(value) => eval.root(file, value, machine),
                    None => Err(self.error(file, node, NOT_CONSTANT).into()),
                }
            }
        }
    }

    /// The facts of a node.
    pub(super) fn facts_at(&self, file: u32, node: NodeId) -> &[(u64, Fact)] {
        let key = node_key(file, node.index());
        let facts = &self.out.facts;
        if let Some(early) = &self.anon.early {
            return early
                .index
                .get(&key)
                .map_or(&[], |&(lo, hi)| &facts[lo as usize..hi as usize]);
        }
        super::facts::facts_near(facts, &self.fact_hint, key)
    }
}

impl Cx<'_> {
    /// Whether static `def` is a `static mut`, local or imported.
    pub(super) fn is_mutable_static(&self, def: u32) -> bool {
        self.mutable_static_value(def).is_some()
            || self.out.imported_mut_statics.binary_search(&def).is_ok()
    }

    /// The file and initializer of static `def` when it is a `static mut`.
    pub(super) fn mutable_static_value(&self, def: u32) -> Option<(u32, NodeId)> {
        if self.k.defs[def as usize].file == NONE || !self.is_item_def(def) {
            return None;
        }
        match self.item_of(def) {
            (
                file,
                _,
                crate::syntax::Item {
                    kind:
                        ItemKind::Static {
                            mutable: true,
                            value: Some(value),
                            ..
                        },
                    ..
                },
            ) => Some((file, value)),
            _ => None,
        }
    }
}

impl Eval<'_, '_> {
    /// Fails when place `base` (parentheses aside), which a projection
    /// selects from, names a `static mut`: the reference rejects the
    /// projection at the path.
    pub(super) fn check_mutable_base(&self, file: u32, mut base: NodeId) -> EResult<()> {
        let ast = &self.cx.k.files[file as usize].ast;
        while let Kind::Group(inner) = ast.node(base).kind {
            base = inner;
        }
        if matches!(ast.node(base).kind, Kind::Name | Kind::Path { .. })
            && let Some(def) = self.cx.reference(file, base, Ns::Value)
            && self.cx.k.defs[def as usize].kind == DefKind::Static
            && self.cx.mutable_static_value(def).is_some()
        {
            if self.machine.borrow().active() {
                return Err(self.error(file, base, self.machine_mutable_read()));
            }
            return Err(self.error(file, base, MUTABLE_PROJECTION));
        }
        Ok(())
    }

    /// The stop of a `static mut` read on the machine: a fault, except in
    /// a static's own run outside inline constants, which reads the
    /// static's initial value (rustc's, the reference's machine tier;
    /// `static-mutable-snapshot` through a `const fn`). That value is left
    /// to lowering's machine, which allows the read ([`crate::lower`]'s
    /// `Stop::StaticOnly`).
    fn machine_mutable_read(&self) -> &'static str {
        match self.static_run && self.arena.borrow().inline_active.is_empty() {
            true => NOT_CONSTANT,
            false => super::constframe::EXEC_MUTABLE_STATIC,
        }
    }
}

/// The initializer of a constant or immutable static.
pub(super) fn initializer(kind: &ItemKind) -> Option<NodeId> {
    match *kind {
        ItemKind::Const { value, .. }
        | ItemKind::Static {
            mutable: false,
            value,
            ..
        } => value,
        _ => None,
    }
}

pub(super) struct Eval<'e, 'a> {
    pub cx: &'e Cx<'a>,
    lookup: &'e dyn Fn(Dep) -> EResult<Value>,
    /// The completed subexpressions of a resumed evaluation.
    memo: Option<&'e RefCell<FxMap<u32, Value>>>,
    pub arena: &'e RefCell<Arena>,
    /// The associated constant instance whose initializer this is, or
    /// [`NONE`].
    pub(super) env: u32,
    /// Whether the constant machine runs calls and statements (not for
    /// a borrow operand the constants view evaluates on its own: rustc
    /// promotes neither).
    pub(super) run: bool,
    /// Whether this is a static's initializer, whose machine may read a
    /// `static mut` ([`Eval::machine_mutable_read`]).
    static_run: bool,
    pub(super) machine: RefCell<super::constframe::Machine>,
    /// Whether a template made a value with a `const` destructor
    /// ([`super::constdestroy`]).
    pub(super) owes: std::cell::Cell<bool>,
}

impl Eval<'_, '_> {
    /// Enters inline constant `node`'s evaluation: one under way already
    /// is a cycle, reported at the body holding it.
    fn enter_inline(&self, file: u32, node: NodeId, cycle: &'static str) -> EResult<()> {
        let key = node_key(file, node.index());
        if self.arena.borrow().inline_active.contains(&key) {
            let sites = &self.cx.out.inline_sites;
            let at = sites
                .binary_search_by_key(&(file, node.index()), |s| (s.file, s.node))
                .map_or(node, |i| NodeId::from_index(sites[i].parent));
            return Err(self.error(file, at, cycle));
        }
        self.arena.borrow_mut().inline_active.push(key);
        Ok(())
    }

    /// The value of dependency `dep`, or the need of it.
    pub(super) fn dep_value(&self, dep: Dep) -> EResult<Value> {
        (self.lookup)(dep)
    }

    pub fn error(&self, file: u32, node: NodeId, message: &'static str) -> Stop {
        Stop::Fail(self.cx.error(file, node, message))
    }

    /// The error of a call at `node` that starts a panic with `args`: its
    /// message is the text behind its argument's references, or the one
    /// that `core` made its `fmt::Arguments` of, which `made` gives (their
    /// value keeps only the text's address).
    #[cold]
    #[inline(never)]
    pub(super) fn panicked(
        &self,
        (file, node): (u32, NodeId),
        args: &[Value],
        made: impl FnOnce() -> Option<Value>,
    ) -> Stop {
        let behind = |mut value: Value| {
            while let Value::Ref(at) = value {
                value = self.get(at);
            }
            value
        };
        let mut message = args.first().copied().map(behind);
        if let Some(Value::Adt(..)) = message {
            message = made().map(behind);
        }
        let message = match message {
            Some(Value::Str(start, len)) => {
                let bytes = &self.arena.borrow().bytes;
                let text = &bytes[start as usize..(start + len) as usize];
                Some(String::from_utf8_lossy(text).into_owned())
            }
            _ => None,
        };
        self.error(file, node, panicked(message.as_deref()))
    }

    pub fn fact(&self, file: u32, node: NodeId, rank: u8) -> Option<Fact> {
        self.cx
            .facts_at(file, node)
            .iter()
            .map(|&(_, fact)| fact)
            .find(|fact| fact.rank() == rank)
    }

    pub fn node_ty(&self, file: u32, node: NodeId) -> TyId {
        self.cx.out.node_types[file as usize][node.index() as usize]
    }

    /// The value of length term `len` in the instance's arguments.
    pub fn env_len(&self, len: TyId) -> Option<u64> {
        if let Some(len) = self.frame_len(len) {
            return len;
        }
        let types = &self.cx.out.types;
        let term = match types.kind(len) {
            TyKind::ConstParam { index, .. } if self.env != NONE => {
                let args = self.cx.consts.insts[self.env as usize].1;
                *types.list(args).get(index as usize)?
            }
            _ => len,
        };
        types
            .as_value(term)
            .and_then(|(_, bits)| u64::try_from(bits).ok())
    }

    pub fn expr(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        // An executing body's values depend on its locals: no memo.
        if self.machine.borrow().active() {
            self.step()?;
            let value = self.compute(file, node, depth)?;
            return self.deref_coerced(file, node, value);
        }
        let Some(memo) = self.memo else {
            let value = self.compute(file, node, depth)?;
            return self.deref_coerced(file, node, value);
        };
        if let Some(&value) = memo.borrow().get(&node.index()) {
            return Ok(value);
        }
        let value = self.compute(file, node, depth)?;
        let value = self.deref_coerced(file, node, value)?;
        memo.borrow_mut().insert(node.index(), value);
        Ok(value)
    }

    /// The value of borrow operand `operand` on its own, when the constant
    /// machine borrows an rvalue outside any instance: every evaluation of
    /// the borrow refers to an allocation of its own holding this one
    /// value, the promoted constant's (the reference's identities: `(f(),
    /// f())` of `const fn f() -> &'static [u32; 2] { &[4, 5] }` points to
    /// two allocations whose contents is the promotion's value). It is
    /// evaluated once, as the constants view evaluates a promoted operand:
    /// without calls, statements or locals. `None`: a place, or not
    /// constant on its own.
    pub(super) fn promoted_operand(&self, file: u32, operand: NodeId) -> EResult<Option<Value>> {
        if !self.machine.borrow().active() || self.env != NONE || self.in_generic_call() {
            return Ok(None);
        }
        let ast = &self.cx.k.files[file as usize].ast;
        let mut inner = operand;
        while let Kind::Group(group) = ast.node(inner).kind {
            inner = group;
        }
        if matches!(
            ast.node(inner).kind,
            Kind::Field { .. }
                | Kind::Index { .. }
                | Kind::Unary {
                    op: UnOp::Deref,
                    ..
                }
                | Kind::Name
                | Kind::Path { .. }
                | Kind::Qualified { .. }
        ) {
            return Ok(None);
        }
        let key = node_key(file, operand.index());
        if let Some(&value) = self.arena.borrow().promoted.get(&key) {
            return Ok(value);
        }
        let alone = Eval {
            cx: self.cx,
            lookup: self.lookup,
            memo: None,
            arena: self.arena,
            env: NONE,
            run: false,
            static_run: self.static_run,
            machine: super::constframe::Machine::on(self.arena),
            owes: Default::default(),
        };
        let value = match alone.expr(file, operand, 0) {
            Ok(value) => Some(value),
            Err(Stop::Need(dep)) => return Err(Stop::Need(dep)),
            Err(_) => None,
        };
        self.arena.borrow_mut().promoted.insert(key, value);
        Ok(value)
    }

    /// `value` after `node`'s deref coercion, if any: `&*^k value` is the
    /// reference that `value`'s first `k - 1` dereferences reach (a
    /// reborrow alone is the value itself).
    fn deref_coerced(&self, file: u32, node: NodeId, mut value: Value) -> EResult<Value> {
        let Some(Fact::Reborrow { derefs, borrow, .. }) = self.fact(file, node, 5) else {
            return Ok(value);
        };
        for _ in 1..derefs {
            value = self.load_plain(file, node, value)?;
        }
        // A pointer into the machine's storage reborrowed as a shared
        // reference reads its referent's value ([`super::constmem`]).
        if let (Value::Mut(_), TyKind::Reference { mutable: false, .. }) =
            (value, self.cx.out.types.kind(borrow))
        {
            return self.shared_snapshot(file, node, value);
        }
        Ok(value)
    }

    fn compute(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        if depth > DEPTH && (depth > MACHINE_DEPTH || !self.machine.borrow().active()) {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        let ast = &self.cx.k.files[file as usize].ast;
        let depth = depth + 1;
        match ast.node(node).kind {
            Kind::Literal(lit) => match self.fact(file, node, 2) {
                Some(Fact::Scalar(scalar)) => Ok(self.scalar(file, node, scalar)),
                _ => self.text_literal(file, node, lit),
            },
            Kind::Tuple(items) => self.elements(file, items, depth, false),
            Kind::Array(items) => self.elements(file, items, depth, true),
            Kind::Repeat { value, .. } => self.repeat(file, node, value, depth),
            Kind::Call { callee, args } => self.construct(file, node, callee, args, depth),
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => {
                self.method_call(file, node, depth)
            }
            Kind::Struct { fields, base, .. } => self.record(file, node, fields, base, depth),
            Kind::Range {
                start,
                end,
                inclusive,
            } => self.range(file, node, (start, end, inclusive), depth),
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } => {
                let v = self.place_expr(file, node, depth)?;
                self.taken(file, node, v)
            }
            Kind::Unary {
                op: UnOp::Borrow,
                operand,
            } => {
                // A reference to a raw pointer's referent is aligned
                // ([`super::constmem`]).
                self.check_raw_reference(file, node, operand, false, depth)?;
                let at = self.borrowed_operand(file, operand, depth)?;
                let mut arena = self.arena.borrow_mut();
                if arena.inline_depth > 0 {
                    arena
                        .inline_borrows
                        .insert(node_key(file, node.index()), at);
                }
                Ok(Value::Ref(at))
            }
            // A constant holds no mutable memory (fixture
            // `references/reject-mut-scalar`); an executing body's
            // storage does.
            Kind::Unary {
                op: UnOp::BorrowMut,
                operand,
            } => {
                self.check_raw_reference(file, node, operand, true, depth)?;
                self.borrow_mut(file, node, operand, depth)
            }
            // A raw address of the machine's storage points to it
            // ([`super::constmem`]). Another is an opaque pointer here;
            // the constant machine forms it (`&raw const *Self::R`). A
            // place this evaluator reads is checked (`&raw const X[3]` is
            // out of bounds at its index); one it cannot read is the
            // machine's.
            Kind::Unary {
                op: UnOp::RawConst | UnOp::RawMut,
                operand,
            } if let Some(pointer) = self.raw_borrow(file, operand, depth)? => Ok(pointer),
            Kind::Unary {
                op: UnOp::RawConst | UnOp::RawMut,
                operand,
            } => match self.place_expr(file, operand, depth) {
                Err(Stop::Fail(error))
                    if matches!(
                        error.message,
                        NOT_CONSTANT
                            | NO_INITIALIZER
                            | MUTABLE_STATIC
                            | MUTABLE_PROJECTION
                            | super::constframe::EXEC_MUTABLE_STATIC
                    ) =>
                {
                    Ok(Value::Ptr)
                }
                other => other.map(|_| Value::Ptr),
            },
            Kind::Group(inner) => self.expr(file, inner, depth),
            Kind::OffsetOf { .. } => self.offset_of(file, node),
            // A closure is an opaque function value (the view prints
            // it); calling it is not constant.
            Kind::Closure { .. } => Ok(Value::Fn(self.node_ty(file, node))),
            Kind::Attributed { .. } => {
                let configured = &self.cx.k.files[file as usize].configured;
                match walk::active(ast, configured, node) {
                    Some(owned) => self.expr(file, owned, depth),
                    None => Err(self.error(file, node, NOT_CONSTANT)),
                }
            }
            // An inline constant outside an instance is evaluated once:
            // its value and its promoted storage are shared (the constants
            // view).
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } if self.env == NONE && !self.in_generic_call() => {
                let key = node_key(file, node.index());
                if let Some(&value) = self.arena.borrow().inline.get(&key) {
                    return Ok(value);
                }
                self.enter_inline(file, node, INLINE_CYCLE)?;
                self.arena.borrow_mut().inline_depth += 1;
                let value = self.place_inline(file, node, self.block(file, node, depth));
                let mut arena = self.arena.borrow_mut();
                arena.inline_depth -= 1;
                arena.inline_active.pop();
                let value = value?;
                arena.inline.insert(key, value);
                Ok(value)
            }
            // An instance's is evaluated in its call.
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } => {
                self.enter_inline(file, node, INSTANCE_CYCLE)?;
                let value = self.place_inline(file, node, self.block(file, node, depth));
                self.arena.borrow_mut().inline_active.pop();
                value
            }
            Kind::Block { .. } | Kind::Expansion { .. } => self.block(file, node, depth),
            Kind::If { cond, then, els } if super::constmatch::has_let(ast, cond) => {
                self.if_let(file, cond, then, els, depth)
            }
            Kind::Match { scrutinee, arms } => self.match_value(file, node, scrutinee, arms, depth),
            Kind::If { cond, then, els } => {
                let Value::Bool(c) = self.expr(file, cond, depth)? else {
                    return Err(self.error(file, cond, NOT_CONSTANT));
                };
                match (c, els) {
                    (true, _) => self.expr(file, then, depth),
                    (false, Some(els)) => self.expr(file, els, depth),
                    (false, None) => Ok(Value::Unit),
                }
            }
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => {
                let v = self.path(file, node, depth)?;
                self.taken(file, node, v)
            }
            Kind::Unary { op, operand } => self.unary(file, node, op, operand, depth),
            Kind::Binary { op, left, right } if op.assigns() => {
                self.assign(file, node, op, left, right, depth)
            }
            Kind::Binary { op, left, right } => self.binary(file, node, op, left, right, depth),
            Kind::While { cond, body } => {
                self.run_loop((file, node), OptSpan::NONE, Some(cond), body, depth)
            }
            Kind::Loop(body) => self.run_loop((file, node), OptSpan::NONE, None, body, depth),
            Kind::Label { label, body } => match ast.node(body).kind {
                Kind::While { cond, body } => {
                    self.run_loop((file, node), OptSpan::some(label), Some(cond), body, depth)
                }
                Kind::Loop(body) => {
                    self.run_loop((file, node), OptSpan::some(label), None, body, depth)
                }
                _ => self.labeled_block(file, OptSpan::some(label), body, depth),
            },
            Kind::Break { .. } | Kind::Continue(_) | Kind::Return(_) => {
                self.transfer(file, node, depth)
            }
            Kind::Cast { value, .. } => {
                let v = self.expr(file, value, depth)?;
                if let Value::Variant(variant) = v
                    && self.cx.cast_variant(file, value).is_none()
                {
                    // Reading the tag of an enum value needs its layout.
                    let adt = self.cx.out.records.variants[variant as usize].adt;
                    (self.lookup)(Dep::Enum(adt))?;
                }
                match self.fact(file, node, 3) {
                    // A pointer into the machine's storage keeps pointing
                    // there, recording its storage's type for another
                    // pointee.
                    Some(Fact::Cast {
                        kind: CastKind::PointerToPointer | CastKind::PointerToThin,
                        target,
                        ..
                    }) if let Value::Mut(p) = v => {
                        let from = self.pointee_ty(self.here(self.node_ty(file, value)));
                        let to = self.pointee_ty(self.here(target));
                        match (from, to) {
                            (Some(from), Some(to)) => Ok(Value::Mut(self.retarget(p, from, to))),
                            _ => Err(self.error(file, node, NOT_CONSTANT)),
                        }
                    }
                    Some(Fact::Cast {
                        kind: CastKind::PointerToPointer | CastKind::PointerToThin,
                        target,
                        ..
                    }) if let Value::Ref(at) = v => {
                        let from = self.here(self.node_ty(file, value));
                        let to = self.here(target);
                        match self.cast_ref_ptr(from, to, at) {
                            Ok(Some(kept)) => Ok(kept),
                            Err(super::constlayout::LErr::Stop(Stop::Need(dep))) => {
                                Err(Stop::Need(dep))
                            }
                            Ok(None) | Err(_) => {
                                self.cast(file, node, CastKind::PointerToThin, v, target)
                            }
                        }
                    }
                    Some(Fact::Cast { kind, target, .. }) => self.cast(file, node, kind, v, target),
                    _ => Err(self.error(file, node, NOT_CONSTANT)),
                }
            }
            _ => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    /// A statement-free block's value: its tail's, or unit.
    fn block(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        let ast = &self.cx.k.files[file as usize].ast;
        let (Kind::Block { stmts, tail, .. } | Kind::Expansion { items: stmts, tail }) =
            ast.node(node).kind
        else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        if !ast.list(stmts).is_empty() {
            return self.run_block(file, node, stmts, tail, depth);
        }
        match tail {
            Some(tail) => self.expr(file, tail, depth),
            None => Ok(Value::Unit),
        }
    }

    fn scalar(&self, file: u32, node: NodeId, scalar: Scalar) -> Value {
        match scalar {
            Scalar::Integer(bits) => {
                let int = ty::as_int(self.node_ty(file, node)).unwrap_or(IntTy::I32);
                Value::Int(bits.get(), int)
            }
            Scalar::Float(float, bits) => float_value(bits.get(), float),
            Scalar::Bool(b) => Value::Bool(b),
            Scalar::Char(c) => Value::Char(c as u32),
        }
    }

    /// The value of constant item `def` (a dependency of the evaluation).
    pub(super) fn constant_value(&self, def: u32) -> EResult<Value> {
        // A pattern's associated constant use, as [`Cx::constant`]
        // reads it.
        if def as usize >= self.cx.k.defs.len() {
            return (self.lookup)(self.cx.pattern_dep(def)?);
        }
        (self.lookup)(Dep::Def(def))
    }

    /// The discriminant of variant `v` (a dependency of the evaluation).
    pub(super) fn variant_discr(&self, v: u32) -> EResult<Value> {
        (self.lookup)(Dep::Variant(v))
    }

    pub(super) fn path(&self, file: u32, node: NodeId, depth: u32) -> EResult<Value> {
        // An associated constant reads its selected value; a called
        // body's uses are closed, a generic call's are selected under
        // its arguments ([`super::consttype`]).
        let env = if self.in_call() { NONE } else { self.env };
        if let Some(dep) = self.cx.consts.dep_of(env, node_key(file, node.index())) {
            return (self.lookup)(dep);
        }
        if let Some(value) = self.generic_const(file, node, depth) {
            return value;
        }
        let Some(def) = self.cx.reference(file, node, Ns::Value) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        match self.cx.k.defs[def as usize].kind {
            DefKind::Local | DefKind::Parameter => return self.local(file, node, def),
            DefKind::Generic if let Some(value) = self.frame_const(file, node, def) => {
                return value;
            }
            _ => {}
        }
        if let Some(value) = self.cx.primitive_value(def) {
            return Ok(value);
        }
        match self.cx.k.defs[def as usize].kind {
            // A foreign static has no value: its read faults, in an
            // executed body with the machine's message.
            DefKind::Static
                if self.cx.k.foreign.contains_key(&def)
                    || self.cx.k.imported.foreign_static(def) =>
            {
                let message = match self.machine.borrow().active() {
                    true => super::foreign::EXEC_FOREIGN_VALUE,
                    false => super::foreign::FOREIGN_VALUE,
                };
                Err(self.error(file, node, message))
            }
            // An imported `static mut`, or a static without an exported
            // value, faults at the read.
            DefKind::Static
                if self.cx.k.imported.contains(def) && !self.cx.has_imported_value(def) =>
            {
                let message = if !self.cx.is_mutable_static(def) {
                    NOT_CONSTANT
                } else if self.machine.borrow().active() {
                    super::constframe::EXEC_MUTABLE_STATIC
                } else {
                    MUTABLE_STATIC
                };
                Err(self.error(file, node, message))
            }
            // The machine faults at its body; the evaluator reports the
            // static.
            DefKind::Static
                if self.cx.mutable_static_value(def).is_some()
                    && self.machine.borrow().active() =>
            {
                Err(self.error(file, node, self.machine_mutable_read()))
            }
            DefKind::Static if let Some((file, value)) = self.cx.mutable_static_value(def) => {
                Err(self.error(file, value, MUTABLE_STATIC))
            }
            DefKind::Const | DefKind::Static => (self.lookup)(Dep::Def(def)),
            // A const parameter of an instance's owner is its argument.
            DefKind::Generic if self.env != NONE => match self.cx.env_value(self.env, def) {
                Some(value) => Ok(value),
                None => Err(self.error(file, node, NOT_CONSTANT)),
            },
            DefKind::Variant | DefKind::Constructor | DefKind::Struct => {
                match self.cx.out.records.variant_of.get(&def) {
                    Some(&v) if self.cx.out.records.variants[v as usize].shape == Shape::Unit => {
                        self.construct_owned(file, node, v)?;
                        Ok(Value::Variant(v))
                    }
                    _ => Err(self.error(file, node, NOT_CONSTANT)),
                }
            }
            DefKind::Function => Ok(Value::Fn(self.node_ty(file, node))),
            _ => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    fn unary(
        &self,
        file: u32,
        node: NodeId,
        op: UnOp,
        operand: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        let v = self.expr(file, operand, depth)?;
        let literal = matches!(
            self.fact(file, node, 3),
            Some(Fact::Unary { literal: true, .. })
        );
        self.unary_value(file, node, op, v, literal)
    }

    /// Unary `op` of value `v` at `node`; a negated literal wraps.
    pub(super) fn unary_value(
        &self,
        file: u32,
        node: NodeId,
        op: UnOp,
        v: Value,
        literal: bool,
    ) -> EResult<Value> {
        Ok(match (op, v) {
            (UnOp::Negate, Value::Int(bits, int)) => {
                if literal || !int.is_signed() {
                    Value::Int(bits.wrapping_neg() & mask(int, self.cx.platform()), int)
                } else {
                    let n = signed(bits, int, self.cx.platform());
                    match n
                        .checked_neg()
                        .filter(|&n| fits(n, int, self.cx.platform()))
                    {
                        Some(n) => Value::Int(n as u128 & mask(int, self.cx.platform()), int),
                        None => return Err(self.error(file, node, NEGATION)),
                    }
                }
            }
            (UnOp::Negate, Value::Float(x, f)) => Value::Float(-x, f),
            (UnOp::Negate, Value::Quad(bits)) => Value::Quad(bits ^ 1 << 127),
            (UnOp::Not, Value::Int(bits, int)) => {
                Value::Int(!bits & mask(int, self.cx.platform()), int)
            }
            (UnOp::Not, Value::Bool(b)) => Value::Bool(!b),
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        })
    }

    fn binary(
        &self,
        file: u32,
        node: NodeId,
        op: BinOp,
        left: NodeId,
        right: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        let l = self.expr(file, left, depth)?;
        if let (BinOp::And | BinOp::Or, Value::Bool(b)) = (op, l) {
            if b == (op == BinOp::Or) {
                return Ok(Value::Bool(b));
            }
            return self.expr(file, right, depth);
        }
        let r = self.expr(file, right, depth)?;
        self.combine(file, node, op, l, r)
    }

    /// `l op r` of evaluated operands (a compound assignment's too).
    pub(super) fn combine(
        &self,
        file: u32,
        node: NodeId,
        op: BinOp,
        l: Value,
        r: Value,
    ) -> EResult<Value> {
        let fail = |message| Err(self.error(file, node, message));
        // The const checker's rule, met here first in an associated
        // constant.
        let pointer = |v| matches!(v, Value::Ptr | Value::Address(_) | Value::Mut(_));
        if pointer(l) || pointer(r) {
            return fail(super::constdrop::POINTER_COMPARE);
        }
        Ok(match (l, r) {
            (Value::Int(a, int), Value::Int(b, rint)) => {
                if matches!(op, BinOp::Shl | BinOp::Shr) {
                    let amount = if rint.is_signed() {
                        signed(b, rint, self.cx.platform())
                    } else {
                        b as i128
                    };
                    if amount < 0 || amount >= i128::from(int.bits(self.cx.platform())) {
                        return fail(SHIFT);
                    }
                    let bits = match op {
                        BinOp::Shl => a << amount,
                        _ if int.is_signed() => {
                            (signed(a, int, self.cx.platform()) >> amount) as u128
                        }
                        _ => a >> amount,
                    };
                    return Ok(Value::Int(bits & mask(int, self.cx.platform()), int));
                }
                if let Some(cmp) = compare(op) {
                    let ord = if int.is_signed() {
                        signed(a, int, self.cx.platform()).cmp(&signed(b, int, self.cx.platform()))
                    } else {
                        a.cmp(&b)
                    };
                    return Ok(Value::Bool(cmp(ord)));
                }
                match op {
                    BinOp::BitAnd => Value::Int(a & b, int),
                    BinOp::BitOr => Value::Int(a | b, int),
                    BinOp::BitXor => Value::Int(a ^ b, int),
                    _ => match int_arith(op, a, b, int, self.cx.platform()) {
                        Ok(bits) => Value::Int(bits, int),
                        Err(message) => return fail(message),
                    },
                }
            }
            (Value::Float(a, f), Value::Float(b, _)) => {
                if let Some(cmp) = compare(op) {
                    return Ok(Value::Bool(float_holds(op, a.partial_cmp(&b), cmp)));
                }
                let x = match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Rem => a % b,
                    _ => return fail(NOT_CONSTANT),
                };
                Value::Float(round_float(x, f), f)
            }
            (Value::Quad(a), Value::Quad(b)) => match quad_binary(op, a, b) {
                Some(value) => value,
                None => return fail(NOT_CONSTANT),
            },
            (Value::Bool(a), Value::Bool(b)) => match op {
                BinOp::BitAnd => Value::Bool(a & b),
                BinOp::BitOr => Value::Bool(a | b),
                BinOp::BitXor => Value::Bool(a ^ b),
                _ => match compare(op) {
                    Some(cmp) => Value::Bool(cmp(a.cmp(&b))),
                    None => return fail(NOT_CONSTANT),
                },
            },
            (Value::Char(a), Value::Char(b)) => match compare(op) {
                Some(cmp) => Value::Bool(cmp(a.cmp(&b))),
                None => return fail(NOT_CONSTANT),
            },
            _ => return fail(NOT_CONSTANT),
        })
    }

    pub(super) fn cast(
        &self,
        file: u32,
        node: NodeId,
        kind: CastKind,
        v: Value,
        target: TyId,
    ) -> EResult<Value> {
        let to_int = |int: IntTy, value: i128| {
            Value::Int(value as u128 & mask(int, self.cx.platform()), int)
        };
        Ok(match (kind, v) {
            (CastKind::IntegerToInteger | CastKind::EnumToInteger, _) => {
                let (bits, from) = match v {
                    Value::Int(bits, from) => (bits, from),
                    Value::Variant(variant) => {
                        let adt = self.cx.out.records.variants[variant as usize].adt;
                        match (self.lookup)(Dep::Variant(variant))? {
                            Value::Int(bits, _) => (bits, self.cx.out.records.discr_ty(adt)),
                            _ => unreachable!("an integer discriminant"),
                        }
                    }
                    _ => return Err(self.error(file, node, NOT_CONSTANT)),
                };
                let int = ty::as_int(target).expect("an integer cast target");
                let value = if from.is_signed() {
                    signed(bits, from, self.cx.platform())
                } else {
                    bits as i128
                };
                to_int(int, value)
            }
            (CastKind::BoolToInteger, Value::Bool(b)) => to_int(
                ty::as_int(target).expect("an integer target"),
                i128::from(b),
            ),
            (CastKind::CharToInteger, Value::Char(c)) => to_int(
                ty::as_int(target).expect("an integer target"),
                i128::from(c),
            ),
            (CastKind::U8ToChar, Value::Int(bits, _)) => Value::Char(bits as u32),
            (
                CastKind::Identity,
                v @ (Value::Bool(_)
                | Value::Char(_)
                | Value::Array(..)
                | Value::Repeat(..)
                | Value::Str(..)),
            ) => v,
            (CastKind::IntegerToFloat, Value::Int(bits, from))
                if ty::as_float(target) == Some(FloatTy::F128) =>
            {
                let (magnitude, neg) = match from.is_signed() {
                    true => (
                        signed(bits, from, self.cx.platform()).unsigned_abs(),
                        signed(bits, from, self.cx.platform()) < 0,
                    ),
                    false => (bits, false),
                };
                Value::Quad(softfloat::from_int(magnitude, neg, FloatTy::F128))
            }
            (CastKind::IntegerToFloat, Value::Int(bits, from)) => {
                let float = ty::as_float(target).expect("a float target");
                let x = if from.is_signed() {
                    let n = signed(bits, from, self.cx.platform());
                    if float == FloatTy::F32 {
                        f64::from(n as f32)
                    } else {
                        n as f64
                    }
                } else if float == FloatTy::F32 {
                    f64::from(bits as f32)
                } else {
                    bits as f64
                };
                Value::Float(round_float(x, float), float)
            }
            (CastKind::FloatToFloat, Value::Float(x, _))
                if ty::as_float(target) != Some(FloatTy::F128) =>
            {
                let float = ty::as_float(target).expect("a float target");
                Value::Float(round_float(x, float), float)
            }
            // To or from an `f128`: one rounding of the exact value.
            (CastKind::FloatToFloat, Value::Float(..) | Value::Quad(_)) => {
                let (bits, from) = match v {
                    Value::Quad(bits) => (bits, FloatTy::F128),
                    Value::Float(x, _) => (u128::from(x.to_bits()), FloatTy::F64),
                    _ => unreachable!("a float value"),
                };
                let float = ty::as_float(target).expect("a float target");
                float_value(softfloat::convert(bits, from, float), float)
            }
            (CastKind::FloatToInteger, Value::Float(x, _)) => {
                let int = ty::as_int(target).expect("an integer target");
                Value::Int(float_to_int(x, int, self.cx.platform()), int)
            }
            (CastKind::FloatToInteger, Value::Quad(bits)) => {
                let int = ty::as_int(target).expect("an integer target");
                Value::Int(quad_to_int(bits, int, self.cx.platform()), int)
            }
            // A raw pointer from an address keeps it across thin casts;
            // one from a reference, a function or another raw pointer is
            // opaque here (pointer constants: `const P: *const u8 = 8 as
            // *const u8` in an impl).
            (CastKind::IntegerToPointer, Value::Int(bits, from)) => {
                Value::Address(match from.is_signed() {
                    true => signed(bits, from, self.cx.platform()) as u64,
                    false => bits as u64,
                })
            }
            (CastKind::PointerToPointer | CastKind::PointerToThin, Value::Address(at)) => {
                Value::Address(at)
            }
            (
                CastKind::PointerToPointer | CastKind::PointerToThin,
                Value::Ref(_) | Value::Fn(_) | Value::Ptr,
            ) => Value::Ptr,
            // The const checker's rule, met here first in an associated
            // constant.
            (
                CastKind::PointerToInteger,
                Value::Ref(_) | Value::Fn(_) | Value::Ptr | Value::Address(_) | Value::Mut(_),
            ) => {
                return Err(self.error(file, node, super::constdrop::POINTER_INTEGER));
            }
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        })
    }
}

/// The evaluator's exact value of float bits `bits` of type `float` (an
/// `f16`'s in the host's `f64`, an `f128`'s as its bits).
pub(super) fn float_value(bits: u128, float: FloatTy) -> Value {
    use crate::literal::softfloat::convert;
    Value::Float(
        match float {
            FloatTy::F32 => f64::from(f32::from_bits(bits as u32)),
            FloatTy::F64 => f64::from_bits(bits as u64),
            FloatTy::F16 => f64::from_bits(convert(bits, float, FloatTy::F64) as u64),
            FloatTy::F128 => return Value::Quad(bits),
        },
        float,
    )
}

/// `a op b` of `f128` bits: an exact operation rounded once, or a
/// comparison; `None` for another operator (the remainder).
fn quad_binary(op: BinOp, a: u128, b: u128) -> Option<Value> {
    use crate::literal::softfloat::Op;
    if let Some(cmp) = compare(op) {
        let order = softfloat::compare(a, b, FloatTy::F128);
        return Some(Value::Bool(float_holds(op, order, cmp)));
    }
    let op = match op {
        BinOp::Add => Op::Add,
        BinOp::Sub => Op::Sub,
        BinOp::Mul => Op::Mul,
        BinOp::Div => Op::Div,
        _ => return None,
    };
    Some(Value::Quad(softfloat::binary(op, a, b, FloatTy::F128)))
}

/// Whether float comparison `op`, whose operands compare as `order`
/// (`None`: a NaN), holds: only `!=` holds of a NaN.
fn float_holds(
    op: BinOp,
    order: Option<std::cmp::Ordering>,
    cmp: fn(std::cmp::Ordering) -> bool,
) -> bool {
    order.map_or(op == BinOp::Ne, cmp)
}

/// `f128` bits `bits` as integer type `int`, as Rust's `as`: truncated
/// toward zero, saturated, a NaN zero.
fn quad_to_int(bits: u128, int: IntTy, on: Platform) -> u128 {
    let Some((m, neg)) = softfloat::to_int(bits, FloatTy::F128) else {
        return 0;
    };
    let width = int.bits(on);
    let bits = match (int.is_signed(), neg) {
        (true, false) => m.min((1 << (width - 1)) - 1),
        (true, true) => m.min(1 << (width - 1)).wrapping_neg(),
        (false, true) => 0,
        (false, false) => m.min(u128::MAX >> (128 - width)),
    };
    bits & mask(int, on)
}

/// Rounds a computed value to the float type's precision (an `f16`'s
/// exactly: one rounding of an `f64` result is the correct one).
fn round_float(x: f64, float: FloatTy) -> f64 {
    use crate::literal::softfloat::convert;
    match float {
        FloatTy::F32 => f64::from(x as f32),
        FloatTy::F16 => {
            let half = convert(u128::from(x.to_bits()), FloatTy::F64, FloatTy::F16);
            f64::from_bits(convert(half, FloatTy::F16, FloatTy::F64) as u64)
        }
        FloatTy::F64 | FloatTy::F128 => x,
    }
}

/// Rust's saturating float-to-integer cast; NaN is zero.
fn float_to_int(x: f64, int: IntTy, on: Platform) -> u128 {
    let bits = match int {
        IntTy::I8 => x as i8 as u128,
        IntTy::I16 => x as i16 as u128,
        IntTy::I32 => x as i32 as u128,
        IntTy::I64 | IntTy::Isize => x as i64 as u128,
        IntTy::I128 => x as i128 as u128,
        IntTy::U8 => u128::from(x as u8),
        IntTy::U16 => u128::from(x as u16),
        IntTy::U32 => u128::from(x as u32),
        IntTy::U64 | IntTy::Usize => u128::from(x as u64),
        IntTy::U128 => x as u128,
    };
    bits & mask(int, on)
}

fn compare(op: BinOp) -> Option<fn(std::cmp::Ordering) -> bool> {
    use std::cmp::Ordering;
    Some(match op {
        BinOp::Eq => |o| o == Ordering::Equal,
        BinOp::Ne => |o| o != Ordering::Equal,
        BinOp::Lt => |o| o == Ordering::Less,
        BinOp::Le => |o| o != Ordering::Greater,
        BinOp::Gt => |o| o == Ordering::Greater,
        BinOp::Ge => |o| o != Ordering::Less,
        _ => return None,
    })
}

/// Checked integer arithmetic at the type's width.
pub(super) fn int_arith(
    op: BinOp,
    a: u128,
    b: u128,
    int: IntTy,
    on: Platform,
) -> Result<u128, &'static str> {
    if matches!(op, BinOp::Div | BinOp::Rem) && b == 0 {
        return Err(OVERFLOW);
    }
    if int.is_signed() {
        let (x, y) = (signed(a, int, on), signed(b, int, on));
        // `MIN % -1` has its own diagnostic; `MIN / -1` overflows
        // (fixtures pa12 `enum-division-overflow`, pa13
        // `scalar-constants/reject-reject-14`).
        if op == BinOp::Rem && y == -1 && x == signed(1 << (int.bits(on) - 1), int, on) {
            return Err(DIVISION);
        }
        let n = match op {
            BinOp::Add => x.checked_add(y),
            BinOp::Sub => x.checked_sub(y),
            BinOp::Mul => x.checked_mul(y),
            BinOp::Div => x.checked_div(y),
            BinOp::Rem => x.checked_rem(y),
            _ => return Err(NOT_CONSTANT),
        };
        match n.filter(|&n| fits(n, int, on)) {
            Some(n) => Ok(n as u128 & mask(int, on)),
            None => Err(OVERFLOW),
        }
    } else {
        let n = match op {
            BinOp::Add => a.checked_add(b),
            BinOp::Sub => a.checked_sub(b),
            BinOp::Mul => a.checked_mul(b),
            BinOp::Div => a.checked_div(b),
            BinOp::Rem => a.checked_rem(b),
            _ => return Err(NOT_CONSTANT),
        };
        match n.filter(|&n| n <= mask(int, on)) {
            Some(n) => Ok(n),
            None => Err(OVERFLOW),
        }
    }
}

impl Origin {
    /// The place one field or element position further in.
    pub fn select(mut self, at: u64) -> Origin {
        self.path.push(at);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{BinOp, FloatTy, IntTy, Platform, Value, float_value, quad_binary};
    use crate::literal::softfloat::from_int;

    const ONE: u128 = 0x3fff_u128 << 112;
    const NAN: u128 = 0x7fff_8000_u128 << 96;

    #[test]
    fn quad_values_are_exact() {
        // 1 + 2^-100 > 1 holds in f128 (f64 would round it away).
        let tiny = 0x3f9b_u128 << 112;
        let Some(Value::Quad(sum)) = quad_binary(BinOp::Add, ONE, tiny) else {
            panic!("a sum");
        };
        assert_eq!(quad_binary(BinOp::Gt, sum, ONE), Some(Value::Bool(true)));
        // NaN: only `!=` holds; no remainder.
        assert_eq!(quad_binary(BinOp::Ne, NAN, NAN), Some(Value::Bool(true)));
        assert_eq!(quad_binary(BinOp::Eq, NAN, NAN), Some(Value::Bool(false)));
        assert_eq!(quad_binary(BinOp::Rem, ONE, ONE), None);
        assert_eq!(float_value(ONE, FloatTy::F128), Value::Quad(ONE));
    }

    #[test]
    fn quad_casts_saturate() {
        let quad_to_int = |bits, int| super::quad_to_int(bits, int, Platform::default());
        let big = from_int(1 << 100, false, FloatTy::F128);
        assert_eq!(quad_to_int(big, IntTy::U8), 255);
        assert_eq!(quad_to_int(big | 1 << 127, IntTy::I16), 0x8000);
        assert_eq!(quad_to_int(big | 1 << 127, IntTy::U32), 0);
        assert_eq!(quad_to_int(NAN, IntTy::I64), 0);
        assert_eq!(quad_to_int(big, IntTy::U128), 1 << 100);
        let minus_seven = from_int(7, true, FloatTy::F128);
        assert_eq!(quad_to_int(minus_seven, IntTy::I8), 0xf9);
    }
}
