//! Constant evaluation over BodyIR: the values of constant and static
//! initializers and of promoted temporaries.
//!
//! A value is the list of its nonzero scalars and pointer relocations at
//! byte offsets ([`Write`]). A place is storage with identity (a
//! relocation [`super::data::Target`]: a static, a text, a promoted
//! object), a temporary's value or a machine local's slot, at a byte
//! offset; a slice or `str` place also carries its length. Reading a
//! place slices its storage's value (a static's value is evaluated first,
//! so reads through references see initializers, while borrowing a static
//! only names it); a dereference reads the reference and follows its
//! relocation; a borrow of a temporary promotes its value to a fresh
//! object. Integer, `bool` and float arithmetic, comparisons and casts
//! follow Rust's semantics; a NaN computed by float arithmetic or a
//! width-changing cast is the canonical positive quiet NaN, while
//! negation only flips the sign. On the machine, integer arithmetic is
//! checked: an overflow, a zero divisor, an out-of-range shift or an
//! out-of-bounds index is a [`Stop::Fault`] with the reference's message;
//! a promoted value's arithmetic wraps (its code checks it:
//! `promotion-overflow`).
//!
//! An initializer runs on the constant machine ([`super::machine`]); a
//! promoted temporary is evaluated over its operand graph with an
//! explicit stack, each value and projection once. A value whose
//! constant or static is not evaluated yet stops with [`Stop::Need`] so
//! the caller evaluates it first and resumes.

use super::consttable::Table;
use super::data::{Permit, Target, Write};
use super::func::Frame;
use super::machine::Slot;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{Place, ProjKind, Role, Rvalue};
use crate::configuration::Platform;
use crate::literal::{FloatTy, softfloat};
use crate::names::{FxMap, NONE};
use crate::syntax::{BinOp, LitId, LitValue};
use crate::types::CastKind;
use crate::types::compactlayout::Carrier;
use crate::types::layout::NULL_CARRIER;
use crate::types::ty::{self, List, TyId, TyKind};

pub(super) use super::constvalue::Value;

/// The length of a place that is not a slice or `str`.
pub(super) const NO_LEN: u64 = u64::MAX;

const F32: TyId = 17;

/// A place during evaluation.
#[derive(Clone, Copy, Debug)]
pub(super) struct CPlace {
    pub base: Base,
    pub offset: u64,
    pub len: u64,
    /// What the pointer the place is behind may write.
    pub permit: Permit,
    /// Whether the place is reached through a raw pointer's dereference,
    /// and that pointer's alignment ([`super::constplace`]).
    pub raw: Raw,
}

/// How a place is reached through a raw pointer's dereference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Raw {
    /// Not through a raw pointer (or through a reference after one).
    No,
    /// Through a pointer aligned for its pointee.
    Aligned,
    /// Through a misaligned pointer to a typed field of its pointee's
    /// type (a packed field's): an access is the pointer's fault.
    Unaligned,
    /// Through a misaligned pointer to other bytes.
    UnalignedBytes,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Base {
    Target(u32),
    Temp(u32),
    /// A local's slot ([`super::machine`]).
    Local(u32),
    /// An address without provenance (a raw pointer cast from an
    /// integer): the place's offset is the address.
    Address,
}

/// Why an evaluation stopped.
pub(super) enum Stop {
    /// A construct outside the evaluator.
    Unsupported,
    /// The evaluator's step budget was exhausted.
    Budget,
    /// The value of constant or static `def` is not evaluated yet.
    Need(u32),
    /// An evaluation error: an overflow, an out-of-bounds index, a limit.
    Fault(&'static str),
    /// A read only a static's own evaluation outside inline constants
    /// may do, with the fault a constant's reports: of a static with
    /// interior mutability, or of a `static mut`'s initial value
    /// ([`super::machine`] decides and runs the statement again).
    StaticOnly(&'static str),
}

pub(super) const WALK_LIMIT: &str = "constant execution step limit exceeded";

pub(super) const OVERFLOW: &str = "constant integer arithmetic overflows or divides by zero";
const NEGATION: &str = "constant negation overflows";
pub(super) const SHIFT: &str = "constant shift amount is out of range";
/// `MIN % -1` (`MIN / -1` is an overflow).
const REMAINDER: &str = "constant signed division overflows";
const OUT_OF_BOUNDS: &str = "constant index is out of bounds";
const TEXT_PATTERN: &str = "constant text pattern execution is not implemented";
const MUTABLE_STATIC: &str = "constant execution cannot read mutable static storage";
/// A constant's read of a static with interior mutability.
const INTERIOR: &str = "constant execution cannot read interior-mutable static storage";
/// A read of a pointer to storage whose frame or block has ended.
pub(super) const EXPIRED: &str = "constant pointer refers to expired storage";
const UNINIT_READ: &str = "constant union scalar read uses uninitialized bytes";
const INVALID_BOOL: &str = "constant union scalar read has invalid bool representation";
const INVALID_CHAR: &str = "constant union scalar read has invalid char representation";
/// A read of a pointer's bytes as a number, or of part of a pointer (a
/// union field over a reference).
pub(super) const POINTER_BYTES: &str =
    "constant scalar read cannot turn symbolic pointer bytes into a number";
const PROVENANCE_WORD: &str = "symbolic pointer read requires one complete provenance word";

pub(super) type EResult<V> = Result<V, Stop>;

/// Cached single-store `Role::Merge` summary for one body, built lazily
/// once per body and shared across every promoted evaluation of that body.
pub struct BodyMerges {
    pub body: usize,
    pub frame: Frame,
    pub map: FxMap<u32, u32>,
}

/// One body's evaluated values and places, and in the machine its local
/// slots.
pub(super) struct Eval {
    pub frame: Frame,
    pub vals: Table<Value>,
    pub places: Table<CPlace>,
    /// Whether locals are slots: a promoted value reads none.
    pub machine: bool,
    pub locals: Table<Slot>,
    /// The locals a mutable borrow moved into an object, and the object:
    /// the local's storage from then on ([`super::machine`]).
    pub homes: FxMap<u32, u32>,
    /// The temporaries a destruction needs storage for, and the object
    /// ([`super::constdrops`]).
    pub temporaries: FxMap<u32, u32>,
    /// The activation's serial number: its locals' storage objects are
    /// recorded under it ([`super::data::Data::local_objects`]).
    pub serial: u32,
}

impl Eval {
    /// Base `b`, a mutably borrowed local's being its object.
    pub(super) fn base(&self, b: Base) -> Base {
        match b {
            Base::Local(l) => self.homes.get(&l).map_or(b, |&t| Base::Target(t)),
            Base::Temp(v) => self.temporaries.get(&v).map_or(b, |&t| Base::Target(t)),
            _ => b,
        }
    }
}

/// The tables of a finished activation, emptied for the next one.
#[derive(Default)]
pub(super) struct Tables {
    vals: Table<Value>,
    places: Table<CPlace>,
    locals: Table<Slot>,
}

impl Lower<'_> {
    pub(super) fn begin_eval(&mut self, frame: Frame) -> Eval {
        let Tables {
            vals,
            places,
            locals,
        } = self.data.spare.pop().unwrap_or_default();
        Eval {
            frame,
            vals,
            places,
            machine: false,
            locals,
            homes: FxMap::default(),
            temporaries: FxMap::default(),
            serial: 0,
        }
    }

    pub(super) fn end_eval(&mut self, e: Eval) {
        let mut spare = Tables {
            vals: e.vals,
            places: e.places,
            locals: e.locals,
        };
        spare.vals.clear();
        spare.places.clear();
        spare.locals.clear();
        self.data.spare.push(spare);
    }
}

/// A node of a promoted value's operand graph.
#[derive(Clone, Copy)]
enum Node {
    Value(u32),
    Proj(u32),
}

impl Lower<'_> {
    /// The value of promoted temporary `v` of the current body, borrowed
    /// at `node`, or `None` for one whose evaluation fails: the body's own
    /// computation of it panics first. A value outside the evaluator is
    /// refused, since the address of the body's temporary would not
    /// outlive the body.
    pub(super) fn promoted_value(
        &mut self,
        frame: Frame,
        (v, node): (u32, u32),
    ) -> LResult<Option<Value>> {
        let mut e = self.begin_eval(frame);
        let value = loop {
            match self.walk(&mut e, v) {
                Ok(value) => break Some(value),
                Err(Stop::Unsupported) => return Err(self.error(frame, node, UNSUPPORTED)),
                Err(Stop::Budget) => return Err(self.error(frame, node, WALK_LIMIT)),
                Err(Stop::Fault(_) | Stop::StaticOnly(_)) => break None,
                Err(Stop::Need(def)) => self.evaluate(def)?,
            }
        };
        self.end_eval(e);
        Ok(value)
    }

    /// Evaluates `root` and the values and projections it is built from,
    /// inputs first.
    fn walk(&mut self, e: &mut Eval, root: u32) -> EResult<Value> {
        let mut stack = vec![(Node::Value(root), false)];
        let mut inputs = Vec::new();
        let mut steps = 0usize;
        while let Some((node, expanded)) = stack.pop() {
            steps += 1;
            if steps > 1 << 20 {
                return Err(Stop::Budget);
            }
            let done = |e: &Eval, n: Node| match n {
                Node::Value(v) => e.vals.contains(v),
                Node::Proj(p) => e.places.contains(p),
            };
            if done(e, node) {
                continue;
            }
            if !expanded {
                stack.push((node, true));
                inputs.clear();
                self.node_inputs(e.frame, node, &mut inputs);
                stack.extend(inputs.iter().filter(|&&n| !done(e, n)).map(|&n| (n, false)));
                continue;
            }
            match node {
                Node::Value(v) => {
                    let value = self.ev_value(e, v)?;
                    e.vals.insert(v, value);
                }
                Node::Proj(p) => {
                    let place = self.ev_project(e, p)?;
                    e.places.insert(p, place);
                }
            }
        }
        Ok(Value::clone(&e.vals[root]))
    }

    /// The values and projections `node` is computed from.
    fn node_inputs(&mut self, frame: Frame, node: Node, out: &mut Vec<Node>) {
        let place_input = |this: &mut Self, place: Place, out: &mut Vec<Node>| match place {
            Place::Temporary(t) => out.push(Node::Value(t)),
            Place::Projection(p) => out.push(Node::Proj(p)),
            Place::Local(l) => {
                if let Some(v) = this.merge_value(frame, l) {
                    out.push(Node::Value(v));
                }
            }
            Place::Static(_) => {}
        };
        match node {
            Node::Proj(p) => {
                let proj = self.b.projections[frame.projections + p as usize];
                place_input(self, proj.base, out);
                for value in proj.kind.operands() {
                    out.push(Node::Value(value));
                }
            }
            Node::Value(v) => match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Aggregate { args, .. } => {
                    out.extend(self.arg_list(args).iter().map(|&o| Node::Value(o)));
                }
                Rvalue::Call { callee, args, .. } => {
                    out.extend(self.arg_list(args).iter().map(|&o| Node::Value(o)));
                    out.push(Node::Value(callee));
                }
                Rvalue::Repeat(o)
                | Rvalue::Constrain(o)
                | Rvalue::Unary { operand: o, .. }
                | Rvalue::Cast { value: o, .. } => out.push(Node::Value(o)),
                Rvalue::Binary { left, right, .. } => {
                    out.push(Node::Value(left));
                    out.push(Node::Value(right));
                }
                Rvalue::Read(place) | Rvalue::Borrow(place) => place_input(self, place, out),
                _ => {}
            },
        }
    }

    /// Whether `frame`'s arena bases and metadata match body `body`.
    fn frame_matches_body(&self, body: usize, frame: Frame) -> bool {
        let Some(record) = self.b.bodies.get(body) else {
            return false;
        };
        let [locals, values, _, blocks, projections] = self.b.ranges(body);
        record.source.0 == frame.file
            && record.result == frame.result
            && locals.start == frame.locals
            && values.start == frame.values
            && blocks.start == frame.blocks
            && projections.start == frame.projections
    }

    /// The body index owning `frame`, verifying all frame bases explicitly.
    fn body_of_frame(&self, frame: Frame) -> Option<usize> {
        if self.frame_matches_body(self.f.body, frame) {
            return Some(self.f.body);
        }
        (0..self.b.bodies.len()).find(|&at| self.frame_matches_body(at, frame))
    }

    /// The single stored value of `Role::Merge` local `local` across the
    /// body's reachable blocks, when that local has exactly one whole store
    /// and no partial stores or mutable borrows: promoted single-completion
    /// control flow (`&(1 + loop { break 1 })`, `&('a: { break 'a 1 })`,
    /// `&(if c { 1 } else { return &0 })`). Cached lazily once per body on
    /// `self.f.merges`.
    fn merge_value(&mut self, frame: Frame, local: u32) -> Option<u32> {
        if self.b.locals[frame.locals + local as usize].role != Role::Merge {
            return None;
        }
        if let Some(cached) = &self.f.merges
            && cached.frame == frame
            && self.frame_matches_body(cached.body, frame)
        {
            return cached.map.get(&local).copied();
        }
        let body = self.body_of_frame(frame)?;
        let blocks = &self.b.blocks[self.b.ranges(body)[3].clone()];
        let (map, _scanned) = if body == self.f.body && !self.f.order.is_empty() {
            collect_merges_in(self.b, &self.typed.types, frame, blocks, &self.f.order)
        } else {
            let (mut visited, mut stack, mut order) = (Vec::new(), Vec::new(), Vec::new());
            crate::bodies::reverse_postorder(blocks, &[0], &mut visited, &mut stack, &mut order);
            collect_merges_in(self.b, &self.typed.types, frame, blocks, &order)
        };
        let result = map.get(&local).copied();
        self.f.merges = Some(BodyMerges { body, frame, map });
        result
    }

    /// Pointer value `inner` of type `from` retyped as `to` at value `v`,
    /// with the metadata an unsizing retyping adds or an upcast replaces:
    /// the array's length, or the object's vtable; `None` when it keeps
    /// its own.
    fn ev_metadata(
        &mut self,
        e: &Eval,
        v: u32,
        (from, to): (TyId, TyId),
        inner: &[Write],
    ) -> EResult<Option<Vec<Write>>> {
        let word = self.word_size();
        let meta = inner.iter().find(|w| w.offset == word);
        let meta = meta.map_or(NO_LEN, Write::meta);
        if let Some(table) = self.ev_table(e, v, to, meta)? {
            let mut out = inner.to_vec();
            out.retain(|w| w.offset < word);
            out.push(Write::reloc(word, table, 0, self.platform));
            return Ok(Some(out));
        }
        Ok(self.unsized_len(from, to)?.map(|len| {
            let mut out = inner.to_vec();
            push_len(&mut out, len, self.platform);
            out
        }))
    }

    /// The value of a promoted call of a `#[rustc_promotable]` `const
    /// fn`: its body (its instance's, for an imported or generic one)
    /// run by the machine over the evaluated arguments.
    fn promoted_call(
        &mut self,
        e: &Eval,
        (callee, item): (u32, TyId),
        args: u32,
    ) -> EResult<Value> {
        let body = self.sym_body(e.frame.values + callee as usize, item);
        if body == NONE {
            return Err(Stop::Unsupported);
        }
        let args = self
            .arg_list(args)
            .iter()
            .map(|o| e.vals.get(*o).cloned().ok_or(Stop::Unsupported));
        let args = args.collect::<EResult<Vec<_>>>()?;
        let mut run = self.start_call(body as usize, args);
        self.run_body(&mut run).map_err(|halt| halt.stop)
    }

    /// The function item or constructor a constant's call calls, and its
    /// type: the callee's type names it, whether the callee is the item's
    /// path, a value that holds it (`let f = W; f(5)`) or a reference to
    /// one.
    pub(super) fn callee_item(&self, frame: Frame, callee: u32) -> Option<(u32, TyId)> {
        let types = &self.typed.types;
        let ty = types.called_item(self.b.values[frame.values + callee as usize].ty);
        match types.kind(ty) {
            TyKind::FnItem { def, .. } => Some((def, ty)),
            _ => None,
        }
    }

    /// The operand values of an argument list.
    pub(super) fn arg_list(&self, args: u32) -> &[u32] {
        let count = self.b.args[args as usize] as usize;
        &self.b.args[args as usize + 1..args as usize + 1 + count]
    }

    /// Value `v` of `e`'s body from its evaluated inputs.
    pub(super) fn ev_value(&mut self, e: &Eval, v: u32) -> EResult<Value> {
        let value = self.b.values[e.frame.values + v as usize];
        let get = |o: u32| e.vals.get(o).cloned().ok_or(Stop::Unsupported);
        let ty_of = |o: u32| self.b.values[e.frame.values + o as usize].ty;
        let out = match value.rvalue {
            Rvalue::Unit | Rvalue::Function(_) => return Ok(Value::default()),
            Rvalue::Scalar(at) => {
                return Ok(self.scalar_write(self.b.scalars[at as usize], value.ty));
            }
            Rvalue::Aggregate { variant, args } => {
                let parts = self.arg_list(args).iter().map(|&o| get(o));
                let parts = parts.collect::<EResult<Vec<_>>>()?;
                let mut out = self.ev_aggregate(value.ty, variant, &parts)?;
                // A union's bytes past its one field, and the field's
                // padding, are uninitialized.
                let adts = &self.typed.adts;
                if variant != NONE
                    && adts.adts[adts.variants[variant as usize].adt as usize].is_union
                    && let &[field] = self.arg_list(args)
                {
                    let field = ty_of(field);
                    self.push_padding(field, &mut out)?;
                    let layouts = &self.typed.layouts;
                    let (used, size) = (layouts.get(field).size, layouts.get(value.ty).size);
                    if used < size {
                        out.push(Write::uninit(used, size - used));
                    }
                    self.forge_view();
                }
                out
            }
            Rvalue::Call { callee, args, .. } => {
                let Some((def, item)) = self.callee_item(e.frame, callee) else {
                    return Err(Stop::Unsupported);
                };
                // The published slice length (a `const fn`) is its
                // receiver's metadata word.
                if def == self.k.library.slice_len {
                    let &[receiver] = self.arg_list(args) else {
                        return Err(Stop::Unsupported);
                    };
                    let len = get(receiver)?
                        .iter()
                        .find(|w| w.offset == self.word_size())
                        .map_or(0, |w| w.bits);
                    return Ok(self.word_value(len as u64));
                }
                // A promotable `const fn`'s call runs its body.
                if !self.is_ctor(def) && self.typed.is_promotable(self.k, def) {
                    return self.promoted_call(e, (callee, item), args);
                }
                if !self.is_ctor(def) {
                    return Err(Stop::Unsupported);
                }
                let adts = &self.typed.adts;
                let variant = adts.variant_in(value.ty, adts.variant_of[&def]);
                let parts = self.arg_list(args).iter().map(|&o| get(o));
                let parts = parts.collect::<EResult<Vec<_>>>()?;
                self.ev_aggregate(value.ty, variant, &parts)?
            }
            Rvalue::Repeat(o) => self
                .repeat_writes(value.ty, &get(o)?)
                .ok_or(Stop::Unsupported)?,
            Rvalue::Constant(def) => {
                self.forged_by(def);
                return self.data.values.get(&def).cloned().ok_or(Stop::Need(def));
            }
            // A closed inherent constant read by an initializer no
            // instance walked (core's `Assume::SAFETY`, `..Self::NOTHING`,
            // published for its clients' typers).
            Rvalue::Assoc { def, args }
                if args == List::EMPTY && !self.typed.traits.member_of.contains_key(&def) =>
            {
                self.forged_by(def);
                return self.data.values.get(&def).cloned().ok_or(Stop::Need(def));
            }
            Rvalue::Constrain(o) => {
                let inner = get(o)?;
                match self.ev_metadata(e, v, (ty_of(o), value.ty), &inner)? {
                    Some(out) => out,
                    None => return Ok(inner),
                }
            }
            Rvalue::Unary {
                negate,
                literal,
                operand,
            } => {
                return self.ev_unary(
                    ty_of(operand),
                    negate,
                    e.machine && !literal,
                    &get(operand)?,
                );
            }
            Rvalue::Binary { op, left, right } => {
                let (l, r) = (get(left)?, get(right)?);
                return self.ev_binary(op, (ty_of(left), value.ty), &l, &r, e.machine);
            }
            Rvalue::Cast { kind, value: o } => {
                let from = (e.frame.values + o as usize, ty_of(o));
                let out = self.ev_cast(kind, from, value.ty, &get(o)?)?;
                return Ok(match kind {
                    // An unsizing raw pointer conversion.
                    CastKind::PointerToPointer => self
                        .ev_metadata(e, v, (from.1, value.ty), &out)?
                        .map_or(out, Value::new),
                    _ => out,
                });
            }
            Rvalue::Read(place) => {
                let p = self.ev_place(e, place)?;
                let size = self.typed.layouts.get(value.ty).size;
                // A read through a raw pointer.
                if p.raw != Raw::No {
                    self.check_raw_access(p, size, false)?;
                    self.forge_view();
                }
                let read = self.ev_read(e, p, size)?;
                let read = self.view_read(p, value.ty, size, read);
                self.check_scalar(value.ty, &read)?;
                if e.machine
                    && let TyKind::Reference { referent, .. } = self.typed.types.kind(value.ty)
                    && !(matches!(place, Place::Local(_)) && self.has_struct_tail(referent))
                {
                    self.check_reference_value(value.ty, &read)?;
                }
                return Ok(read);
            }
            Rvalue::Borrow(place) => {
                let p = self.ev_place(e, place)?;
                let place_ty = self.place_type(e.frame, place);
                // A reference to a raw place.
                if p.raw != Raw::No
                    && let TyKind::Reference { mutable, .. } = self.typed.types.kind(value.ty)
                {
                    self.check_raw_reference(p, place_ty, mutable)?;
                    match mutable {
                        true => self.forge_mutable(p, place_ty),
                        false => self.forge_view(),
                    }
                }
                // An object reference's vtable joins its address.
                match self.ev_table(e, v, value.ty, p.len)? {
                    Some(table) => {
                        let mut out = self.ev_address(e, p, value.ty, place_ty)?;
                        out.push(Write::reloc(self.word_size(), table, 0, self.platform));
                        out
                    }
                    None => self.ev_borrow(e, p, value.ty, place_ty)?,
                }
            }
            Rvalue::Text(lit) => self.ev_text(e.frame.file, lit, value.ty)?,
            // Pattern tests and an empty match's validation.
            Rvalue::IsVariant { variant, place } => {
                let p = self.ev_place(e, place)?;
                let t = self.place_type(e.frame, place);
                if p.raw != Raw::No {
                    self.check_raw_access(p, self.typed.layouts.get(t).size, false)?;
                }
                let holds = self.ev_is_variant(e, variant, p, t)?;
                return Ok(Value::scalar(u128::from(holds), 1));
            }
            Rvalue::Len(place) => match self.ev_place(e, place)?.len {
                NO_LEN => return Err(Stop::Unsupported),
                len => return Ok(self.word_value(len)),
            },
            Rvalue::Validate(_) => Vec::new(),
            Rvalue::TextEq { .. } => return Err(Stop::Fault(TEXT_PATTERN)),
            Rvalue::Reify(item) => {
                let at = e.frame.values + item as usize;
                match self.data_item_sym(at, ty_of(item)) {
                    // A whole graph's tracked procedure is named through
                    // its reification shim (std's `EMPTY_PANIC`).
                    Some(sym) => match self.reified_shim(sym, ty_of(item)) {
                        Some(shim) => vec![Write::reloc(
                            0,
                            self.target(Target::Function(shim)),
                            0,
                            self.platform,
                        )],
                        None => vec![Write::reloc(
                            0,
                            self.function_target(sym)?,
                            0,
                            self.platform,
                        )],
                    },
                    None => return Err(Stop::Unsupported),
                }
            }
            _ => return Err(Stop::Unsupported),
        };
        Ok(Value::new(out))
    }

    /// An aggregate's writes (a packed field's relocation may sit at an
    /// unaligned offset: the entry stores it).
    fn ev_aggregate(&self, t: TyId, variant: u32, parts: &[Value]) -> EResult<Vec<Write>> {
        let slices: Vec<&[Write]> = parts.iter().map(|p| &p[..]).collect();
        self.aggregate_writes(t, variant, &slices)
            .ok_or(Stop::Unsupported)
    }

    /// A target procedure: one with a body, a constructor, or one
    /// declared by its symbol (a foreign function, or an imported one).
    fn function_target(&mut self, def: u32) -> EResult<u32> {
        if crate::lowered::is_instance(def)
            || crate::lowered::is_closure(def)
            || crate::lowered::is_intrinsic(def)
        {
            return Ok(self.target(Target::Function(def)));
        }
        let body = self
            .body_of
            .get(def as usize)
            .is_some_and(|&at| at != crate::names::NONE);
        let declared = self.k.foreign.contains_key(&def) || self.k.imported.contains(def);
        if !body && !declared && !self.is_ctor(def) {
            return Err(Stop::Unsupported);
        }
        Ok(self.target(Target::Function(def)))
    }

    /// The place `place` of `e`'s body.
    pub(super) fn ev_place(&mut self, e: &Eval, place: Place) -> EResult<CPlace> {
        let base = match place {
            Place::Static(def) => Base::Target(self.target(Target::Static(def))),
            Place::Temporary(t) => Base::Temp(t),
            Place::Projection(p) => return self.ev_formed(e, p),
            Place::Local(l) if e.machine => e.base(Base::Local(l)),
            Place::Local(l) => match self.merge_value(e.frame, l) {
                Some(v) => Base::Temp(v),
                None => return Err(Stop::Unsupported),
            },
        };
        Ok(CPlace {
            base,
            offset: 0,
            len: NO_LEN,
            permit: Permit::ANY,
            raw: Raw::No,
        })
    }

    /// Projection `p` of `e`'s body as its statement formed it; a guard
    /// view's dereference, which has none, is formed now.
    pub(super) fn ev_formed(&mut self, e: &Eval, p: u32) -> EResult<CPlace> {
        if let Some(&place) = e.places.get(p) {
            return Ok(place);
        }
        if self.b.is_view_deref(e.frame.locals, e.frame.projections, p) {
            return self.ev_project(e, p);
        }
        Err(Stop::Unsupported)
    }

    /// Projection `p` of `e`'s body from its evaluated base.
    pub(super) fn ev_project(&mut self, e: &Eval, p: u32) -> EResult<CPlace> {
        let proj = self.b.projections[e.frame.projections + p as usize];
        let base = self.ev_place(e, proj.base)?;
        let base_ty = self.place_type(e.frame, proj.base);
        let layouts = &self.typed.layouts;
        // The element size and length of an array or slice base.
        let sequence = |base: CPlace| match self.typed.types.kind(base_ty) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => Ok((
                layouts.get(elem).size,
                u64::from(len_lo) | u64::from(len_hi) << 32,
            )),
            TyKind::Slice(elem) if base.len != NO_LEN => Ok((layouts.get(elem).size, base.len)),
            _ => Err(Stop::Unsupported),
        };
        let element = |base: CPlace, index: u64| -> EResult<CPlace> {
            let (stride, len) = sequence(base)?;
            if index >= len {
                return Err(Stop::Fault(OUT_OF_BOUNDS));
            }
            let offset = base.offset + index * stride;
            if base.raw != Raw::No {
                match self.typed.types.kind(base_ty) {
                    TyKind::Slice(_) => self.check_raw_element(base, offset, stride)?,
                    _ => self.check_raw_address(base, offset)?,
                }
            }
            Ok(CPlace {
                offset,
                len: NO_LEN,
                ..base
            })
        };
        match proj.kind {
            ProjKind::Deref { .. } => {
                // A guard view holds its place's address alone.
                let view = matches!(proj.base, Place::Local(l)
                    if self.b.locals[e.frame.locals + l as usize].role == Role::View);
                let wide = self.is_wide(base_ty) && !view;
                let word = self.word_size();
                let size = if wide { 2 * word } else { word };
                if base.raw != Raw::No {
                    self.check_raw_access(base, size, false)?;
                }
                let r = self.ev_read(e, base, size)?;
                let len = if wide {
                    r.iter().find(|w| w.offset == word).map_or(0, Write::meta)
                } else {
                    NO_LEN
                };
                // A raw pointer's place records its alignment, or is an
                // address without provenance; a reference read is
                // checked as a reference value.
                let (raw_pointee, referent) = match self.typed.types.kind(base_ty) {
                    TyKind::Pointer { pointee, .. } if e.machine && !view => (Some(pointee), None),
                    TyKind::Reference { referent, .. }
                        if e.machine && !view && self.has_struct_tail(referent) =>
                    {
                        (Some(referent), None)
                    }
                    TyKind::Reference { referent, .. } if e.machine && !view => {
                        self.check_reference_value(base_ty, &r)?;
                        (None, Some(referent))
                    }
                    _ => (None, None),
                };
                let Some(pointer) = r.iter().find(|w| w.offset == 0 && w.target().is_some()) else {
                    // A pointer of fragments.
                    if r.iter().any(|w| w.bytes == super::data::FRAGMENT) {
                        return Err(Stop::Fault(PROVENANCE_WORD));
                    }
                    // A checked reference without provenance (to a
                    // zero-sized referent) is a place at its address.
                    if let Some(referent) = referent {
                        return self
                            .raw_place(&r, referent, len)
                            .map(|p| CPlace { raw: Raw::No, ..p })
                            .ok_or(Stop::Unsupported);
                    }
                    return raw_pointee
                        .and_then(|pointee| self.raw_place(&r, pointee, len))
                        .ok_or(Stop::Unsupported);
                };
                if let Some(pointee) = raw_pointee {
                    return self.raw_place(&r, pointee, len).ok_or(Stop::Unsupported);
                }
                let (target, addend) = pointer.target().unwrap_or_default();
                Ok(CPlace {
                    base: Base::Target(target),
                    offset: addend,
                    len,
                    permit: pointer.permit(),
                    raw: Raw::No,
                })
            }
            // An unsized tail field keeps its struct's length.
            ProjKind::Field(ordinal) => {
                self.forge_field(base_ty, proj.ty);
                let at = self.field_place(base_ty, ordinal, proj.ty, base.len);
                let offset = base.offset + at.ok_or(Stop::Unsupported)?;
                if base.raw != Raw::No {
                    self.check_raw_address(base, offset)?;
                }
                Ok(CPlace {
                    offset,
                    len: if self.typed.types.is_sized(proj.ty) {
                        NO_LEN
                    } else {
                        base.len
                    },
                    ..base
                })
            }
            // A rest binding's subarray of an array (`[_, r @ ..]`): its
            // elements from `index`, possibly none (`rest-views`).
            ProjKind::Element(index) if self.subarray_of(base_ty, proj.ty) => {
                let (stride, len) = sequence(base)?;
                let count = array_len(self, proj.ty).unwrap_or(0);
                if u64::from(index) + count > len {
                    return Err(Stop::Fault(OUT_OF_BOUNDS));
                }
                let offset = base.offset + u64::from(index) * stride;
                if base.raw != Raw::No {
                    self.check_raw_address(base, offset)?;
                }
                Ok(CPlace {
                    offset,
                    len: NO_LEN,
                    ..base
                })
            }
            ProjKind::Element(index) => element(base, u64::from(index)),
            ProjKind::Index(value) => {
                let index = e.vals.get(value).ok_or(Stop::Unsupported)?;
                element(base, bits_of(index) as u64)
            }
            // `Index` is no `const` trait.
            ProjKind::Range { .. } => Err(Stop::Unsupported),
            // Selected after a length test.
            ProjKind::FromEnd { offset, .. } => {
                let (_, len) = sequence(base)?;
                let index = len
                    .checked_sub(u64::from(offset))
                    .ok_or(Stop::Fault(OUT_OF_BOUNDS))?;
                element(base, index)
            }
            ProjKind::Subslice { prefix, suffix } => {
                let (stride, len) = sequence(base)?;
                let (prefix, suffix) = (u64::from(prefix), u64::from(suffix));
                let rest = len
                    .checked_sub(prefix + suffix)
                    .ok_or(Stop::Fault(OUT_OF_BOUNDS))?;
                let slice = matches!(self.typed.types.kind(proj.ty), TyKind::Slice(_));
                let offset = base.offset + prefix * stride;
                if base.raw != Raw::No {
                    self.check_raw_address(base, offset)?;
                }
                Ok(CPlace {
                    offset,
                    len: if slice { rest } else { NO_LEN },
                    ..base
                })
            }
        }
    }

    /// Whether `t` is a subarray of array `base`: an array of its
    /// elements (an element itself cannot be one).
    fn subarray_of(&self, base: TyId, t: TyId) -> bool {
        let types = &self.typed.types;
        match (types.kind(base), types.kind(t)) {
            (TyKind::Array { elem, .. }, TyKind::Array { elem: sub, .. }) => elem == sub,
            _ => false,
        }
    }

    /// The `size` bytes of value at place `p`.
    pub(super) fn ev_read(&mut self, e: &Eval, p: CPlace, size: u64) -> EResult<Value> {
        let mut in_order = false;
        let whole = match e.base(p.base) {
            Base::Temp(t) => e.vals.get(t).cloned().ok_or(Stop::Unsupported)?,
            Base::Target(t) if self.expired(t) => return Err(Stop::Fault(EXPIRED)),
            Base::Target(t) => {
                match &self.data.targets[t as usize] {
                    &Target::Static(def) => self.forged_by(def),
                    // A loop over a text's bytes reads them one by one.
                    Target::Text(bytes) => {
                        let at = |offset: u64| offset.min(bytes.len() as u64) as usize;
                        let read = at(p.offset)..at(p.offset.saturating_add(size));
                        return Ok(Value::new(byte_writes(&bytes[read])));
                    }
                    _ => {}
                }
                // An object a reference writes keeps its writes sorted.
                in_order = self.data.writable.contains_key(&t);
                self.target_value(t)?
            }
            Base::Local(l) => return self.read_local(e, l, p.offset, size),
            // An address has no bytes to read.
            Base::Address => return Err(Stop::Fault(super::constplace::NO_PROVENANCE)),
        };
        if p.offset == 0 && whole.iter().all(|w| w.offset + w.width() <= size) {
            return Ok(whole);
        }
        let read = match in_order {
            true => super::image::part(&whole, p.offset, size),
            false => whole.part(p.offset, size),
        };
        read.ok_or(Stop::Fault(POINTER_BYTES))
    }

    /// Rejects a scalar read of uninitialized bytes or of a pointer's
    /// bytes, or of a `bool` or `char` with an invalid representation:
    /// only a union's field read (directly or through a reference) can
    /// hold one, or a raw transfer's bytes; and a pointer read of
    /// pointer fragments.
    pub(super) fn check_scalar(&self, t: TyId, read: &[Write]) -> EResult<()> {
        // A pointer read of fragments (bytes of different pointers, or a
        // pointer's and an integer's).
        if matches!(
            self.typed.types.kind(t),
            TyKind::Pointer { .. } | TyKind::Reference { .. } | TyKind::Function { .. }
        ) && read.iter().any(|w| w.bytes == super::data::FRAGMENT)
        {
            return Err(Stop::Fault(PROVENANCE_WORD));
        }
        if read.is_empty()
            || !(t == ty::BOOL
                || t == ty::CHAR
                || self.int_shape(t).is_some()
                || float_bytes(t).is_some())
        {
            return Ok(());
        }
        if read.iter().any(|w| w.pointer_bytes().is_some()) {
            return Err(Stop::Fault(POINTER_BYTES));
        }
        let bits = super::image::scalar_bits(read).ok_or(Stop::Fault(UNINIT_READ))?;
        if t == ty::BOOL && bits > 1 {
            return Err(Stop::Fault(INVALID_BOOL));
        }
        if t == ty::CHAR && u32::try_from(bits).ok().and_then(char::from_u32).is_none() {
            return Err(Stop::Fault(INVALID_CHAR));
        }
        Ok(())
    }

    /// The value held by target `t`.
    fn target_value(&self, t: u32) -> EResult<Value> {
        match &self.data.targets[t as usize] {
            // A foreign static is external storage without a value.
            Target::Static(def)
                if self.k.foreign.contains_key(def) || self.k.imported.foreign_static(*def) =>
            {
                Err(Stop::Fault(crate::types::foreign::FOREIGN_VALUE))
            }
            // Constant execution never reads a mutable static: its value
            // is the program's (rustc's "constant accesses mutable global
            // memory"). A static's own run reads its initial value, as
            // rustc's does (`static-mutable-snapshot`).
            Target::Static(def) if !self.data.allow_static_only && self.static_mutable(*def) => {
                Err(Stop::StaticOnly(MUTABLE_STATIC))
            }
            Target::Static(def) if !self.data.allow_static_only && self.static_interior(*def) => {
                Err(Stop::StaticOnly(INTERIOR))
            }
            Target::Static(def) => self.data.values.get(def).cloned().ok_or(Stop::Need(*def)),
            Target::Object(value, _) => Ok(Value::clone(value)),
            Target::Text(bytes) => Ok(Value::new(byte_writes(bytes))),
            Target::Function(_) | Target::Table(..) => Err(Stop::Unsupported),
        }
    }

    /// A reference of type `t` to place `p` of type `place_ty`: its
    /// address ([`Self::ev_address`]), then the length of a wide reference.
    fn ev_borrow(&mut self, e: &Eval, p: CPlace, t: TyId, place_ty: TyId) -> EResult<Vec<Write>> {
        let mut out = self.ev_address(e, p, t, place_ty)?;
        if self.is_wide(t) {
            push_len(&mut out, self.borrow_len(p, place_ty)?, self.platform);
        }
        Ok(out)
    }

    /// The address a borrow of type `t` of place `p` of type `place_ty`
    /// holds: a relocation to its storage (a temporary is promoted to a
    /// fresh object), or the bits of an address.
    pub(super) fn ev_address(
        &mut self,
        e: &Eval,
        p: CPlace,
        t: TyId,
        place_ty: TyId,
    ) -> EResult<Vec<Write>> {
        let shared = matches!(
            self.typed.types.kind(t),
            TyKind::Reference { mutable: false, .. }
        );
        let (target, addend) = match e.base(p.base) {
            Base::Target(target) => (target, p.offset),
            Base::Local(l) => (self.borrow_local(e, l, t)?, p.offset),
            // An address keeps its bits.
            Base::Address if p.offset == 0 => return Ok(Vec::new()),
            Base::Address => {
                return Ok(vec![Write {
                    offset: 0,
                    bytes: self.word_align() as u8,
                    bits: u128::from(p.offset),
                }]);
            }
            Base::Temp(temp) => {
                let temp_ty = self.b.values[e.frame.values + temp as usize].ty;
                let size = self.typed.layouts.get(temp_ty).size;
                let whole = CPlace {
                    offset: 0,
                    len: NO_LEN,
                    ..p
                };
                let value = self.ev_read(e, whole, size)?;
                // The object of a mutable borrow, or of a shared one of
                // storage with an `UnsafeCell`, is storage its reference
                // writes.
                if self.mutable_pointer(t) || shared && self.holds_cell(place_ty, p.len) {
                    let mut writes = value.to_vec();
                    writes.sort_unstable_by_key(|w| w.offset);
                    let target = self.target(Target::Object(Value::new(writes), temp_ty));
                    self.make_writable(target);
                    (target, p.offset)
                } else {
                    (self.target(Target::Object(value, temp_ty)), p.offset)
                }
            }
        };
        let permit = match shared {
            true => self.shared_permit(p, place_ty),
            false => p.permit,
        };
        Ok(vec![
            Write::reloc(0, target, addend, self.platform).permitted(permit),
        ])
    }

    /// The length a wide borrow of place `p` of type `place_ty` records:
    /// an unsizing borrow's array's, behind its struct tails, else the
    /// place's.
    fn borrow_len(&self, p: CPlace, place_ty: TyId) -> EResult<u64> {
        let tail = self.typed.adts.sized_tail(&self.typed.types, place_ty);
        match array_len(self, tail).unwrap_or(p.len) {
            NO_LEN => Err(Stop::Unsupported),
            len => Ok(len),
        }
    }

    /// A text literal of type `t`: a relocation to its bytes, then the
    /// length of a `str`.
    fn ev_text(&mut self, file: u32, lit: u32, t: TyId) -> EResult<Vec<Write>> {
        // An imported template's literal is a text value (version 24).
        if file >= crate::bodies::IMPORTED_FILE {
            let bytes: Box<[u8]> = self.typed.patterns.text(lit).into();
            let len = bytes.len() as u64;
            let mut out = vec![Write::reloc(
                0,
                self.target(Target::Text(bytes)),
                0,
                self.platform,
            )];
            if self.is_wide(t) {
                push_len(&mut out, len, self.platform);
            }
            return Ok(out);
        }
        let source = &self.k.files[file as usize];
        let (text, nul) = match *source.ast.literal(LitId(lit)) {
            LitValue::Str(text) | LitValue::ByteStr(text) => (text, false),
            // A C string's bytes include its terminator.
            LitValue::CStr(text) => (text, true),
            _ => return Err(Stop::Unsupported),
        };
        let mut bytes = source.ast.text(&source.text, text).to_vec();
        if nul {
            bytes.push(0);
        }
        let bytes: Box<[u8]> = bytes.into();
        let len = bytes.len() as u64;
        let mut out = vec![Write::reloc(
            0,
            self.target(Target::Text(bytes)),
            0,
            self.platform,
        )];
        if self.is_wide(t) {
            push_len(&mut out, len, self.platform);
        }
        Ok(out)
    }

    /// An integer or `bool` type's width in bytes and signedness.
    pub(super) fn int_shape(&self, t: TyId) -> Option<(u32, bool)> {
        // Type checking's primitive type IDs: `i8`..`isize` are 5..=10.
        let signed = (5..=10).contains(&t);
        let unsigned = (ty::U8..=ty::USIZE).contains(&t) || t == ty::BOOL || t == ty::CHAR;
        (signed || unsigned).then(|| (self.typed.layouts.get(t).size as u32, signed))
    }

    /// A negation (`checked` on the machine, but for a literal's:
    /// `-128i8`) or a `!`.
    pub(super) fn ev_unary(
        &self,
        t: TyId,
        negate: bool,
        checked: bool,
        x: &[Write],
    ) -> EResult<Value> {
        let x = bits_of(x);
        // Negating a float flips its sign bit, a NaN's payload kept.
        if let Some(bytes) = float_bytes(t) {
            if !negate {
                return Err(Stop::Unsupported);
            }
            return Ok(Value::scalar(x ^ 1u128 << (8 * bytes - 1), bytes));
        }
        let (bytes, signed) = self.int_shape(t).ok_or(Stop::Unsupported)?;
        let out = match (negate, t == ty::BOOL) {
            (true, _) => {
                let min = 1u128 << (8 * bytes - 1);
                if checked && (!signed && x != 0 || signed && x == min) {
                    return Err(Stop::Fault(NEGATION));
                }
                x.wrapping_neg()
            }
            (false, true) => x ^ 1,
            (false, false) => !x,
        };
        Ok(Value::scalar(out & mask(bytes), bytes))
    }

    /// A binary operation on operands of type `t` with a `result`: the
    /// machine's arithmetic is checked, a promoted value's wraps (its
    /// overflow check is the code's).
    pub(super) fn ev_binary(
        &self,
        op: BinOp,
        (t, result): (TyId, TyId),
        l: &[Write],
        r: &[Write],
        checked: bool,
    ) -> EResult<Value> {
        use BinOp::*;
        let (x, y) = (bits_of(l), bits_of(r));
        let result_bytes = self.typed.layouts.get(result).size as u32;
        if let Some(bytes) = float_bytes(t) {
            return float_binary(op, bytes, x, y, result_bytes).ok_or(Stop::Unsupported);
        }
        let (bytes, signed) = self.int_shape(t).ok_or(Stop::Unsupported)?;
        let (sx, sy) = (sign_extend(x, bytes), sign_extend(y, bytes));
        let width = 8 * bytes;
        let out = match op {
            Add if !checked => x.wrapping_add(y),
            Sub if !checked => x.wrapping_sub(y),
            Mul if !checked => x.wrapping_mul(y),
            Div | Rem if !checked && y == 0 => return Err(Stop::Unsupported),
            Div if !checked && signed => sx.wrapping_div(sy) as u128,
            Rem if !checked && signed => sx.wrapping_rem(sy) as u128,
            Div if !checked => x / y,
            Rem if !checked => x % y,
            Shl | Shr if !checked && y >= u128::from(width) => return Err(Stop::Unsupported),
            // Checked arithmetic: an overflow or a zero divisor faults.
            Add | Sub | Mul | Div | Rem if signed => {
                let (min, max) = (i128::MIN >> (128 - width), i128::MAX >> (128 - width));
                let out = match op {
                    Add => sx.checked_add(sy),
                    Sub => sx.checked_sub(sy),
                    Mul => sx.checked_mul(sy),
                    Rem if sx == min && sy == -1 => return Err(Stop::Fault(REMAINDER)),
                    _ if sy == 0 || sx == min && sy == -1 => None,
                    Div => sx.checked_div(sy),
                    _ => sx.checked_rem(sy),
                };
                match out {
                    Some(v) if (min..=max).contains(&v) => v as u128,
                    _ => return Err(Stop::Fault(OVERFLOW)),
                }
            }
            Add | Sub | Mul | Div | Rem => {
                let out = match op {
                    Add => x.checked_add(y),
                    Sub => x.checked_sub(y),
                    Mul => x.checked_mul(y),
                    Div => x.checked_div(y),
                    _ => x.checked_rem(y),
                };
                match out {
                    Some(v) if v <= mask(bytes) => v,
                    _ => return Err(Stop::Fault(OVERFLOW)),
                }
            }
            BitAnd => x & y,
            BitOr => x | y,
            BitXor => x ^ y,
            Shl | Shr if y >= u128::from(width) => return Err(Stop::Fault(SHIFT)),
            Shl => x << y,
            Shr if signed => (sx >> y) as u128,
            Shr => x >> y,
            Eq | Ne | Lt | Le | Gt | Ge => {
                let holds = match op {
                    Eq => x == y,
                    Ne => x != y,
                    Lt if signed => sx < sy,
                    Le if signed => sx <= sy,
                    Gt if signed => sx > sy,
                    Ge if signed => sx >= sy,
                    Lt => x < y,
                    Le => x <= y,
                    Gt => x > y,
                    _ => x >= y,
                };
                return Ok(Value::scalar(u128::from(holds), result_bytes));
            }
            _ => return Err(Stop::Unsupported),
        };
        Ok(Value::scalar(out & mask(bytes), bytes))
    }

    /// A cast of operand `x`, the value `(at, from)` (its index in the
    /// crate's values and its type), to `to`.
    pub(super) fn ev_cast(
        &mut self,
        kind: CastKind,
        (at, from): (usize, TyId),
        to: TyId,
        x: &Value,
    ) -> EResult<Value> {
        let bits = bits_of(x);
        let to_bytes = self.typed.layouts.get(to).size as u32;
        let int = |s: &Self, t: TyId| s.int_shape(t).ok_or(Stop::Unsupported);
        let out = match kind {
            CastKind::IntegerToInteger
            | CastKind::BoolToInteger
            | CastKind::CharToInteger
            | CastKind::U8ToChar => {
                let (bytes, signed) = int(self, from)?;
                let wide = if signed {
                    sign_extend(bits, bytes) as u128
                } else {
                    bits
                };
                wide & mask(to_bytes)
            }
            // A `bool` or `char` keeps its bits.
            CastKind::Identity => bits,
            CastKind::IntegerToFloat if let Some(float) = wide_float(to_bytes) => {
                let (bytes, signed) = int(self, from)?;
                let v = sign_extend(bits, bytes);
                match signed && v < 0 {
                    true => softfloat::from_int(v.unsigned_abs(), true, float),
                    false => softfloat::from_int(bits & mask(bytes), false, float),
                }
            }
            CastKind::FloatToInteger
                if let Some(float) = wide_float(self.typed.layouts.get(from).size as u32) =>
            {
                let (bytes, signed) = int(self, to)?;
                let width = 8 * bytes;
                match softfloat::to_int(bits, float) {
                    None => 0,
                    Some((m, false)) if signed => m.min((1 << (width - 1)) - 1),
                    Some((m, true)) if signed => {
                        let m = m.min(1 << (width - 1));
                        m.wrapping_neg() & mask(bytes)
                    }
                    Some((_, true)) => 0,
                    Some((m, false)) => m.min(mask(bytes)),
                }
            }
            CastKind::IntegerToFloat => {
                let (bytes, signed) = int(self, from)?;
                let (f, d) = if signed {
                    let v = sign_extend(bits, bytes);
                    (v as f32, v as f64)
                } else {
                    (bits as f32, bits as f64)
                };
                float_bits(to_bytes, f, d)
            }
            CastKind::FloatToInteger => {
                let (bytes, signed) = int(self, to)?;
                let d = if from == F32 {
                    f64::from(f32::from_bits(bits as u32))
                } else {
                    f64::from_bits(bits as u64)
                };
                let width = 8 * bytes;
                if signed {
                    let (lo, hi) = (i128::MIN >> (128 - width), i128::MAX >> (128 - width));
                    ((d as i128).clamp(lo, hi) as u128) & mask(bytes)
                } else {
                    (d as u128).min(mask(bytes))
                }
            }
            CastKind::FloatToFloat => {
                let from_bytes = self.typed.layouts.get(from).size as u32;
                let float = |bytes| match bytes {
                    2 => FloatTy::F16,
                    4 => FloatTy::F32,
                    8 => FloatTy::F64,
                    _ => FloatTy::F128,
                };
                match (from_bytes, to_bytes) {
                    (a, b) if a != b && (wide_float(a).is_some() || wide_float(b).is_some()) => {
                        softfloat::convert(bits, float(a), float(b))
                    }
                    (4, 8) => {
                        let f = f32::from_bits(bits as u32);
                        float_bits(8, f, f64::from(f))
                    }
                    (8, 4) => {
                        let d = f64::from_bits(bits as u64);
                        float_bits(4, d as f32, d)
                    }
                    _ => bits,
                }
            }
            CastKind::FunctionPointer => match self.data_item_sym(at, from) {
                Some(sym) => {
                    return Ok(Value::one(Write::reloc(
                        0,
                        self.function_target(sym)?,
                        0,
                        self.platform,
                    )));
                }
                None => return Ok(x.clone()),
            },
            // A fieldless enum's discriminant: its tag's (or its one
            // variant's), as the runtime cast reads it ([`Lower::enum_cast`]).
            CastKind::EnumToInteger => self.ev_discriminant(from, x)? & mask(to_bytes),
            // A function item's address (`g as *const u8`), not its
            // zero-sized value.
            CastKind::PointerToPointer
                if matches!(self.typed.types.kind(from), TyKind::FnItem { .. }) =>
            {
                let sym = self.data_item_sym(at, from).ok_or(Stop::Unsupported)?;
                return Ok(Value::one(Write::reloc(
                    0,
                    self.function_target(sym)?,
                    0,
                    self.platform,
                )));
            }
            // The same address (an unsizing one adds the length below);
            // a reference cast is its operand's coercion and is never a
            // cast value.
            CastKind::PointerToPointer | CastKind::Coercion => return Ok(x.clone()),
            // An address's bits: a pointer constant keeps them.
            CastKind::IntegerToPointer => {
                let (bytes, signed) = int(self, from)?;
                let wide = if signed {
                    sign_extend(bits, bytes) as u128
                } else {
                    bits
                };
                wide & mask(8)
            }
            // The address alone.
            CastKind::PointerToThin => {
                let address = x.iter().filter(|w| w.offset < self.word_size()).copied();
                return Ok(Value::new(address.collect()));
            }
            // The const checker rejects exposing an address; a constant
            // struct unsizing is outside the evaluator.
            CastKind::PointerToInteger | CastKind::Unsize => return Err(Stop::Unsupported),
        };
        Ok(Value::scalar(out, to_bytes))
    }
}

impl Lower<'_> {
    /// The discriminant of fieldless enum value `x` of type `from`,
    /// extended from the discriminant type.
    fn ev_discriminant(&self, from: TyId, x: &[Write]) -> EResult<u128> {
        let at = u64::from(self.typed.layouts.get(from).tag_offset);
        let tag = x.iter().filter(|w| w.offset == at);
        let tag: Vec<Write> = tag.map(|w| Write { offset: 0, ..*w }).collect();
        self.tag_discriminant(from, &tag)
    }

    /// The discriminant, extended from its type, of an enum of type `t`
    /// whose tag (or niche) holds `tag`; its one variant's when it has no
    /// tag. The runtime reading is [`Lower::discr_at`].
    fn tag_discriminant(&self, t: TyId, tag: &[Write]) -> EResult<u128> {
        let adts = &self.typed.adts;
        let adt = adts.of_ty(&self.typed.types, t).ok_or(Stop::Unsupported)?;
        let int = adts.discr_ty(adt);
        let first = adts.adts[adt as usize].first;
        let layout = *self.typed.layouts.get(t);
        let discr = if layout.flags & NULL_CARRIER != 0 {
            let carrier = self.typed.layouts.carrier(t).ok_or(Stop::Unsupported)?;
            adts.discrs[(first + self.carried_variant(layout.tag, tag, carrier)) as usize]
        } else if layout.tag != NONE {
            let bytes = self.typed.layouts.get(layout.tag).size as u32;
            let raw = bits_of(tag) & mask(bytes);
            if ty::as_int(layout.tag).is_some_and(crate::literal::IntTy::is_signed) {
                sign_extend(raw, bytes) as u128
            } else {
                raw
            }
        } else {
            adts.discrs[first as usize]
        };
        let bytes = int.bits(self.platform) / 8;
        Ok(if int.is_signed() {
            sign_extend(discr & mask(bytes), bytes) as u128
        } else {
            discr & mask(bytes)
        })
    }

    /// The index of the variant a niche-encoded enum holds whose niche,
    /// of type `niche`, is `tag`: an address (whole or in part) is the
    /// payload's, and the unwritten null is zero.
    pub(super) fn carried_variant(&self, niche: TyId, tag: &[Write], carrier: Carrier) -> u32 {
        let address = |w: &Write| w.bytes == 0 || w.bytes == super::data::FRAGMENT;
        if tag.iter().any(address) {
            return carrier.payload;
        }
        let bits = bits_of(tag) & mask(self.typed.layouts.get(niche).size as u32);
        carrier.variant(bits)
    }

    /// `discriminant_value::<T>(p)` (a constant `mem::discriminant`): the
    /// discriminant of the enum of type `t` at `p`, of `bytes` bytes; a
    /// non-enum's is 0.
    pub(super) fn ev_discriminant_value(
        &mut self,
        e: &Eval,
        (t, p): (TyId, CPlace),
        bytes: u32,
    ) -> EResult<Value> {
        let adts = &self.typed.adts;
        let is_enum = adts
            .of_ty(&self.typed.types, t)
            .is_some_and(|a| adts.adts[a as usize].is_enum);
        if !is_enum {
            return Ok(Value::scalar(0, bytes));
        }
        let layout = *self.typed.layouts.get(t);
        let tag = match layout.tag {
            NONE => Value::default(),
            tag => {
                let at = CPlace {
                    offset: p.offset + u64::from(layout.tag_offset),
                    ..p
                };
                self.ev_read(e, at, self.typed.layouts.get(tag).size)?
            }
        };
        let discr = self.tag_discriminant(t, &tag)?;
        Ok(Value::scalar(discr & mask(bytes), bytes))
    }

    /// The length an unsizing conversion of thin reference or raw
    /// pointer type `from` to wide `to` adds: that of the array its
    /// pointee's struct tails hold.
    fn unsized_len(&self, from: TyId, to: TyId) -> EResult<Option<u64>> {
        if !self.is_wide(to) || self.is_wide(from) {
            return Ok(None);
        }
        let (TyKind::Reference { referent, .. }
        | TyKind::Pointer {
            pointee: referent, ..
        }) = self.typed.types.kind(from)
        else {
            return Err(Stop::Unsupported);
        };
        let tail = self.typed.adts.sized_tail(&self.typed.types, referent);
        array_len(self, tail).map(Some).ok_or(Stop::Unsupported)
    }
}

/// The length of array type `t`.
fn array_len(l: &Lower<'_>, t: TyId) -> Option<u64> {
    match l.typed.types.kind(t) {
        TyKind::Array { len_lo, len_hi, .. } => Some(u64::from(len_lo) | u64::from(len_hi) << 32),
        _ => None,
    }
}

/// Appends a wide reference's length, its second word.
pub(super) fn push_len(out: &mut Vec<Write>, len: u64, on: Platform) {
    if len != 0 {
        out.push(Write {
            offset: on.word(),
            bytes: on.word() as u8,
            bits: u128::from(len),
        });
    }
}

/// Text bytes as one-byte writes.
pub(super) fn byte_writes(bytes: &[u8]) -> Vec<Write> {
    bytes
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b != 0)
        .map(|(at, &b)| Write {
            offset: at as u64,
            bytes: 1,
            bits: u128::from(b),
        })
        .collect()
}

/// A float type's width in bytes.
pub(super) fn float_bytes(t: TyId) -> Option<u32> {
    match ty::as_float(t)? {
        FloatTy::F16 => Some(2),
        FloatTy::F32 => Some(4),
        FloatTy::F64 => Some(8),
        FloatTy::F128 => Some(16),
    }
}

/// The wide float type (`f16`, `f128`) of `bytes`-byte operands, whose
/// arithmetic is [`crate::literal::softfloat`]'s.
fn wide_float(bytes: u32) -> Option<FloatTy> {
    match bytes {
        2 => Some(FloatTy::F16),
        16 => Some(FloatTy::F128),
        _ => None,
    }
}

/// A wide float operation or comparison (`f16`, `f128`): exact, rounded
/// once; no remainder.
fn wide_binary(op: BinOp, float: FloatTy, x: u128, y: u128, result: u32) -> Option<Value> {
    use crate::literal::softfloat::{self as soft, Op};
    use BinOp::*;
    use std::cmp::Ordering::{Equal, Greater, Less};
    let order = soft::compare(x, y, float);
    let holds = match op {
        Eq => Some(order == Some(Equal)),
        Ne => Some(order != Some(Equal)),
        Lt => Some(order == Some(Less)),
        Le => Some(matches!(order, Some(Less | Equal))),
        Gt => Some(order == Some(Greater)),
        Ge => Some(matches!(order, Some(Greater | Equal))),
        _ => None,
    };
    if let Some(holds) = holds {
        return Some(Value::scalar(u128::from(holds), result));
    }
    let op = match op {
        Add => Op::Add,
        Sub => Op::Sub,
        Mul => Op::Mul,
        Div => Op::Div,
        _ => return None,
    };
    let bytes = if float == FloatTy::F16 { 2 } else { 16 };
    Some(Value::scalar(soft::binary(op, x, y, float), bytes))
}

/// The bits of a computed float of `bytes` bytes: a NaN is canonical.
fn float_bits(bytes: u32, f: f32, d: f64) -> u128 {
    if bytes == 4 {
        u128::from(if f.is_nan() { 0x7fc0_0000 } else { f.to_bits() })
    } else {
        u128::from(if d.is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            d.to_bits()
        })
    }
}

/// A float operation or comparison of `bytes`-byte operands.
pub(super) fn float_binary(op: BinOp, bytes: u32, x: u128, y: u128, result: u32) -> Option<Value> {
    use BinOp::*;
    if let Some(float) = wide_float(bytes) {
        return wide_binary(op, float, x, y, result);
    }
    let (a, b) = if bytes == 4 {
        (
            f64::from(f32::from_bits(x as u32)),
            f64::from(f32::from_bits(y as u32)),
        )
    } else {
        (f64::from_bits(x as u64), f64::from_bits(y as u64))
    };
    let holds = match op {
        Eq => Some(a == b),
        Ne => Some(a != b),
        Lt => Some(a < b),
        Le => Some(a <= b),
        Gt => Some(a > b),
        Ge => Some(a >= b),
        _ => None,
    };
    if let Some(holds) = holds {
        return Some(Value::scalar(u128::from(holds), result));
    }
    let out = if bytes == 4 {
        let (a, b) = (f32::from_bits(x as u32), f32::from_bits(y as u32));
        let f = match op {
            Add => a + b,
            Sub => a - b,
            Mul => a * b,
            Div => a / b,
            Rem => a % b,
            _ => return None,
        };
        float_bits(4, f, 0.0)
    } else {
        let d = match op {
            Add => a + b,
            Sub => a - b,
            Mul => a * b,
            Div => a / b,
            Rem => a % b,
            _ => return None,
        };
        float_bits(8, 0.0, d)
    };
    Some(Value::scalar(out, bytes))
}

pub(super) fn mask(bytes: u32) -> u128 {
    u128::MAX >> (128 - 8 * bytes.clamp(1, 16))
}

/// A scalar value's bits (one write, or the bytes a union read cut).
pub(super) fn bits_of(writes: &[Write]) -> u128 {
    match writes {
        [] => 0,
        [w] if w.offset == 0 => w.bits,
        _ => super::image::scalar_bits(writes).unwrap_or(0),
    }
}

fn sign_extend(bits: u128, bytes: u32) -> i128 {
    let shift = 128 - 8 * bytes.clamp(1, 16);
    ((bits << shift) as i128) >> shift
}

/// Scans `order`'s reachable blocks of `frame` once to find every
/// `Role::Merge` local with exactly one whole store and no projected stores
/// or mutable borrows. Returns `(map, scanned_stmts)`.
fn collect_merges_in(
    b: &crate::bodies::Bodies,
    types: &crate::types::ty::Types,
    frame: Frame,
    blocks: &[crate::bodies::Block],
    order: &[u32],
) -> (FxMap<u32, u32>, usize) {
    let root_local = |mut place: Place| -> Option<(u32, bool)> {
        let mut projected = false;
        while let Place::Projection(p) = place {
            projected = true;
            place = b.projections[frame.projections + p as usize].base;
        }
        match place {
            Place::Local(l) if b.locals[frame.locals + l as usize].role == Role::Merge => {
                Some((l, projected))
            }
            _ => None,
        }
    };
    let mut found: FxMap<u32, u32> = FxMap::default();
    let mut scanned = 0usize;
    for &block in order {
        let blk = blocks[block as usize];
        for stmt in &b.stmts[blk.first as usize..blk.end as usize] {
            scanned += 1;
            match stmt.kind {
                crate::bodies::StmtKind::Store { place, value } => {
                    let Some((l, projected)) = root_local(place) else {
                        continue;
                    };
                    if projected {
                        found.insert(l, NONE);
                    } else {
                        found
                            .entry(l)
                            .and_modify(|prev| *prev = NONE)
                            .or_insert(value);
                    }
                }
                crate::bodies::StmtKind::Value(v) => {
                    let rec = b.values[frame.values + v as usize];
                    if let Rvalue::Borrow(place) = rec.rvalue
                        && matches!(
                            types.kind(rec.ty),
                            TyKind::Reference { mutable: true, .. }
                                | TyKind::Pointer { mutable: true, .. }
                        )
                        && let Some((l, _)) = root_local(place)
                    {
                        found.insert(l, NONE);
                    }
                }
                _ => {}
            }
        }
    }
    found.retain(|_, v| *v != NONE);
    (found, scanned)
}

#[cfg(test)]
mod tests {
    use super::{collect_merges_in, float_binary, float_bits};
    use crate::bodies::{
        Block, Bodies, Local, Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind, Term,
        Value,
    };
    use crate::lower::func::Frame;
    use crate::names::NONE;
    use crate::syntax::BinOp;
    use crate::types::ty::{self, Region, TyKind, Types};

    #[test]
    fn computed_nans_are_canonical() {
        let nan = f32::from_bits(0xffc0_0001);
        assert_eq!(float_bits(4, nan, 0.0), 0x7fc0_0000);
        assert_eq!(float_bits(8, 0.0, f64::NAN), 0x7ff8_0000_0000_0000);
        // 0.0 / 0.0 in f32.
        let quotient = float_binary(BinOp::Div, 4, 0, 0, 4).expect("divides");
        assert_eq!(quotient[0].bits, 0x7fc0_0000);
    }

    #[test]
    fn collect_merges_handles_single_two_projected_and_mut_borrow() {
        let mut types = Types::new();
        let mut_ref_u32 = types.intern(TyKind::Reference {
            region: Region::STATIC,
            mutable: true,
            referent: ty::U32,
        });
        let mut b = Bodies::default();
        // 4 merge locals:
        // l0: single whole store v0 (eligible)
        // l1: two whole stores v0, v1 (disqualified)
        // l2: projected store l2.0 = v0 (disqualified)
        // l3: single whole store v0 + escaped &mut l3 (disqualified)
        for _ in 0..4 {
            b.locals.push(Local {
                ty: ty::U32,
                def: NONE,
                role: Role::Merge,
                parent: NONE,
                source: 0,
                mutable: false,
            });
        }
        b.values.push(Value {
            ty: ty::U32,
            rvalue: Rvalue::Unit,
        });
        b.values.push(Value {
            ty: ty::U32,
            rvalue: Rvalue::Unit,
        });
        b.values.push(Value {
            ty: mut_ref_u32,
            rvalue: Rvalue::Borrow(Place::Local(3)),
        });
        b.projections.push(Projection {
            base: Place::Local(2),
            kind: ProjKind::Field(0),
            ty: ty::U32,
        });
        b.stmts.extend([
            Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Local(0),
                    value: 0,
                },
            },
            Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Local(1),
                    value: 0,
                },
            },
            Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Local(1),
                    value: 1,
                },
            },
            Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Projection(0),
                    value: 0,
                },
            },
            Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Local(3),
                    value: 0,
                },
            },
            Stmt {
                source: 0,
                kind: StmtKind::Value(2),
            },
        ]);
        let blocks = [Block {
            first: 0,
            end: b.stmts.len() as u32,
            term: Term::Return(0),
            source: 0,
        }];
        let frame = Frame {
            file: 0,
            locals: 0,
            values: 0,
            blocks: 0,
            projections: 0,
            result: ty::U32,
        };
        let (map, scanned) = collect_merges_in(&b, &types, frame, &blocks, &[0]);
        assert_eq!(scanned, b.stmts.len());
        assert_eq!(map.get(&0), Some(&0));
        assert_eq!(map.get(&1), None);
        assert_eq!(map.get(&2), None);
        assert_eq!(map.get(&3), None);
    }

    #[test]
    fn collect_merges_single_pass_over_many_independent_merges() {
        let types = Types::new();
        let mut b = Bodies::default();
        let count = 256u32;
        for i in 0..count {
            b.locals.push(Local {
                ty: ty::U32,
                def: NONE,
                role: Role::Merge,
                parent: NONE,
                source: 0,
                mutable: false,
            });
            b.values.push(Value {
                ty: ty::U32,
                rvalue: Rvalue::Unit,
            });
            b.stmts.push(Stmt {
                source: 0,
                kind: StmtKind::Store {
                    place: Place::Local(i),
                    value: i,
                },
            });
        }
        let blocks = [Block {
            first: 0,
            end: b.stmts.len() as u32,
            term: Term::Return(0),
            source: 0,
        }];
        let frame = Frame {
            file: 0,
            locals: 0,
            values: 0,
            blocks: 0,
            projections: 0,
            result: ty::U32,
        };
        let (map, scanned) = collect_merges_in(&b, &types, frame, &blocks, &[0]);
        assert_eq!(scanned, count as usize);
        assert_eq!(map.len(), count as usize);
        for i in 0..count {
            assert_eq!(map.get(&i), Some(&i));
        }
    }
}
