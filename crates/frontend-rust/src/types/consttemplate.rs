//! The typer's constant machine on imported `const fn` bodies: a client
//! constant that calls a provider's `const fn` (`const COUNT: usize =
//! base::lane_count();`, `[0; base::convert::<3>(5) as usize]`) runs
//! the function's published BodyIR template, decoded at import
//! ([`super::imported`]), not its provider's source.
//!
//! A template runs as a call's activation ([`Eval::in_frame`]) under an
//! environment of its type and const arguments ([`super::consttype`]):
//! its locals are unnamed locals of the machine's shadow stack and its
//! values slots of the activation, its statements run in block order and
//! its terminators select the next block, as the lowering machine runs a
//! body ([`crate::lower`]'s `machine`). Its places are the machine's
//! storage ([`super::constmem`]), as a source body's are: a mutable
//! borrow or raw pointer names the storage, a store through it is a store
//! there, a union's field reads its bytes. It calls constructors,
//! declared intrinsics ([`super::constintrinsic`]; one the machine does
//! not know runs its fallback body), other templates and the crate's own
//! `const fn`s, and a trait's member by its impl. A form outside these (a
//! `const` destructor to run, [`super::constdestroy`]; a slice's pointer
//! arithmetic) stops the evaluation with [`IMPORTED_BODY`], as does a
//! function without a template.
//!
//! A fault in a template (an overflow, an index out of bounds, the step
//! limit) is the reference's: at the template's provider body, `crate
//! NAME[DIS] body N site 0` ([`crate::bodies::Template::origin`]); the
//! frame limit at the calling template's.

use super::TypeError;
use super::constframe::Slot;
use super::constmem;
use super::consttype::{EnvMark, MTy};
use super::discr::{Dep, EResult, Eval, Stop, Value, float_value};
use super::ty::{self, List, TyId, TyKind};
use super::{CastKind, Scalar};
use crate::bodies::{IMPORTED_FILE, Place, ProjKind, Role, Rvalue, StmtKind, Template, Term};
use crate::literal::IntTy;
use crate::metadata::IMPORTED_BODY;
use crate::names::{DefKind, NONE};
use crate::syntax::{NodeId, UnOp};

/// What a template's place is: storage of the machine, a cell a shared
/// reference reaches, or a value without storage.
#[derive(Clone, Copy)]
enum At {
    Storage(constmem::Place),
    Cell(u32),
    Value(Value),
}

/// One template activation: its first local on the shadow stack, its
/// value slots, and the client call site its operations' errors are made
/// at.
struct Activation<'t> {
    t: &'t Template,
    env: u32,
    base: u32,
    values: Vec<Option<Value>>,
    site: (u32, NodeId),
    /// The locals moved out whole, once a value owes a destruction.
    moved: Vec<u32>,
}

impl Eval<'_, '_> {
    /// The stop of an evaluation that needs imported `def`'s body, which
    /// no demand decoded: the solve resumes once it is
    /// ([`super::Cx::demand_const_body`]). One without a body its provider
    /// published is outside the evaluator.
    pub(super) fn undecoded(&self, (file, node): (u32, NodeId), def: u32) -> Stop {
        if self.cx.demandable(def) {
            self.cx.anon.missing_import.set(Some(def));
        }
        self.error(file, node, IMPORTED_BODY)
    }

    /// Whether `def` is an imported `const fn` with a decoded template.
    pub(super) fn has_template(&self, def: u32) -> bool {
        self.cx.out.template_of.contains_key(&def) && self.cx.k.imported.is_const_fn(def)
    }

    /// A call at `node` of imported `const fn` `def` with type arguments
    /// `targs` (under the innermost frame's environment) on evaluated
    /// arguments `values`: its template's activation.
    pub(super) fn template_call(
        &self,
        (file, node): (u32, NodeId),
        def: u32,
        targs: List,
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        let value = self.template_call_from(None, (file, node), def, (targs, values), depth)?;
        match self.takes_owned(file, &[value]) {
            true => Err(self.error(file, node, super::discr::NOT_CONSTANT)),
            false => Ok(value),
        }
    }

    /// [`Eval::template_call`] from the template of origin `caller`, if
    /// any: a fault made at the client site `(file, node)` is moved to
    /// the template it arose in.
    fn template_call_from(
        &self,
        caller: Option<(u32, u32)>,
        (file, node): (u32, NodeId),
        def: u32,
        (targs, values): (List, &[Value]),
        depth: u32,
    ) -> EResult<Value> {
        let Some(&at) = self.cx.out.template_of.get(&def) else {
            return Err(self.undecoded((file, node), def));
        };
        let t = &self.cx.out.imported_templates[at as usize];
        let envs = self.env_mark();
        let env = self.push_env(targs, self.frame_env());
        self.call_template(caller, t, (file, node), (env, envs), values, depth)
    }

    /// A call of template `t` under environment `env` (those above `envs`
    /// are its own), its faults placed ([`Self::template_call_from`]).
    fn call_template(
        &self,
        caller: Option<(u32, u32)>,
        t: &Template,
        (file, node): (u32, NodeId),
        env: (u32, EnvMark),
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        let site = self.cx.error(file, node, "");
        match self.activate(t, (file, node), env, values, depth) {
            Err(Stop::Fail(e))
                if (e.file, e.offset) == (site.file, site.offset)
                    && super::constframe::is_limit_or_fault(e.message) =>
            {
                // The frame limit is met entering the callee: the caller's.
                let origin = match e.message == super::constframe::FRAMES {
                    true => caller,
                    false => Some(t.origin),
                };
                Err(Stop::Fail(match origin {
                    Some((c, body)) => TypeError::new(IMPORTED_FILE + c, body, e.message),
                    None => e,
                }))
            }
            other => other,
        }
    }

    /// Template `t`'s activation on `values` under environment `env`.
    pub(super) fn activate(
        &self,
        t: &Template,
        site: (u32, NodeId),
        env: (u32, EnvMark),
        values: &[Value],
        depth: u32,
    ) -> EResult<Value> {
        self.in_frame(site, env, || {
            let base = (self.machine.borrow_mut()).push_unnamed(t.locals.len());
            let mut a = Activation {
                t,
                env: env.0,
                base,
                values: vec![None; t.values.len()],
                site,
                moved: Vec::new(),
            };
            for (at, local) in (base..).zip(&t.locals) {
                if let Role::Parameter(i) = local.role
                    && let Some(&value) = values.get(i as usize)
                {
                    let value = self.owned(site.0, site.1, value)?;
                    self.write(Slot::Local(at), value);
                }
            }
            self.run_template(&mut a, depth)
        })
    }

    /// Runs activation `a` from its first block to its return.
    fn run_template(&self, a: &mut Activation, depth: u32) -> EResult<Value> {
        let mut block = 0;
        loop {
            self.step()?;
            let Some(b) = a.t.blocks.get(block as usize) else {
                return Err(self.unsupported(a));
            };
            for s in &a.t.stmts[b.first as usize..b.end as usize] {
                self.template_stmt(a, s.kind, depth)?;
            }
            let next = match b.term {
                Term::Jump(next)
                | Term::FalseEdge { real: next, .. }
                | Term::Unwind { next, .. }
                | Term::Cleanup { next, .. } => next,
                Term::Branch { cond, then, els } => match self.slot(a, cond)? {
                    Value::Bool(true) => then,
                    Value::Bool(false) => els,
                    _ => return Err(self.unsupported(a)),
                },
                Term::Return(v) => return self.slot(a, v),
                Term::Open
                | Term::Unreachable
                | Term::Resume
                | Term::Suspend { .. }
                | Term::Cancelled => return Err(self.unsupported(a)),
            };
            if next <= block {
                self.turn(a.site.0, a.site.1)?;
            }
            block = next;
        }
    }

    fn template_stmt(&self, a: &mut Activation, kind: StmtKind, depth: u32) -> EResult<()> {
        let (file, node) = a.site;
        match kind {
            StmtKind::Value(v) => {
                self.step()?;
                let value = self.template_value(a, v, depth)?;
                a.values[v as usize] = Some(value);
                if self.owes.get()
                    && let Rvalue::Read(Place::Local(l)) = a.t.values[v as usize].rvalue
                {
                    a.moved.push(l);
                }
            }
            StmtKind::Store { place, value } => {
                let value = self.slot(a, value)?;
                a.moved.retain(|&l| place != Place::Local(l));
                let At::Storage(at) = self.template_place(a, place, true)? else {
                    return Err(self.unsupported(a));
                };
                self.store_place(file, node, at, self.place_ty(a, place), value)?;
            }
            // Its storage begins: a pointer to an earlier iteration's is
            // to expired storage. (A parameter's holds its argument.)
            StmtKind::Live(l) => {
                if !matches!(a.t.locals[l as usize].role, Role::Parameter(_)) {
                    self.machine.borrow_mut().renew(a.base + l);
                }
            }
            // A guard's view of its binding's place.
            StmtKind::BindView(at) => {
                let view = a.t.view_binds[at as usize];
                let place = self.template_place(a, view.place, false)?;
                let value = self.shared_borrow(a, place, self.place_ty(a, view.place))?;
                self.write(Slot::Local(a.base + view.view), value);
            }
            // A place is read when a value reads it.
            StmtKind::Drop { place, .. } => {
                if self.owes.get()
                    && !matches!(place, Place::Local(l) if a.moved.contains(&l))
                    && self.owes_destruction(&[self.template_read(a, place)?])
                {
                    return Err(self.unsupported(a));
                }
            }
            StmtKind::Project(_)
            | StmtKind::Select { .. }
            | StmtKind::Dead(_)
            | StmtKind::EndStorage { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. } => {}
        }
        Ok(())
    }

    /// Value `v` of activation `a`, computed from its inputs.
    fn template_value(&self, a: &Activation, v: u32, depth: u32) -> EResult<Value> {
        let (file, node) = a.site;
        let value = a.t.values[v as usize];
        Ok(match value.rvalue {
            Rvalue::Unit | Rvalue::Validate(_) => Value::Unit,
            Rvalue::Constrain(o) | Rvalue::Reify(o) => self.slot(a, o)?,
            Rvalue::Scalar(at) => match a.t.scalars[at as usize] {
                Scalar::Integer(bits) => {
                    let ty = self.template_ty(a, value.ty)?;
                    let int = ty::as_int(ty).unwrap_or(IntTy::I32);
                    Value::Int(bits.get(), int)
                }
                Scalar::Float(float, bits) => float_value(bits.get(), float),
                Scalar::Bool(b) => Value::Bool(b),
                Scalar::Char(c) => Value::Char(c as u32),
            },
            Rvalue::Read(place) => {
                let at = self.template_place(a, place, false)?;
                let read = self.load_at(a, at, self.place_ty(a, place))?;
                // The value is its storage's no longer.
                match at {
                    At::Storage(_) => self.owned(file, node, read)?,
                    _ => read,
                }
            }
            Rvalue::Borrow(place) => self.template_borrow(a, value.ty, place)?,
            Rvalue::IsVariant { variant, place } => match self.template_read(a, place)? {
                Value::Variant(v) | Value::Adt(v, _) => Value::Bool(v == variant),
                _ => return Err(self.unsupported(a)),
            },
            Rvalue::Len(place) => match self.template_read(a, place)? {
                Value::Array(_, len) | Value::Str(_, len) => {
                    Value::Int(u128::from(len), IntTy::Usize)
                }
                Value::Repeat(_, count) => Value::Int(u128::from(count), IntTy::Usize),
                _ => return Err(self.unsupported(a)),
            },
            Rvalue::Text(text) => {
                let data = self.cx.out.patterns.text(text);
                match self.pointee_ty(self.under(a, value.ty)) {
                    Some(m) if m.ty == ty::STR => self.text_value(data, false),
                    Some(m) if self.is_array(m) => self.text_value(data, true),
                    _ => (self.cstr_value(data)).ok_or_else(|| self.unsupported(a))?,
                }
            }
            Rvalue::TextEq { place, text } => match self.template_read(a, place)? {
                Value::Str(start, len) => {
                    let arena = self.arena.borrow();
                    let held = &arena.bytes[start as usize..(start + len) as usize];
                    Value::Bool(held == self.cx.out.patterns.text(text))
                }
                _ => return Err(self.unsupported(a)),
            },
            Rvalue::Constant(def) => self.template_constant(a, def)?,
            Rvalue::Assoc { def, args } => self.selected_const(a.site, (def, args), depth)?,
            Rvalue::Function(_) => Value::Fn(value.ty),
            Rvalue::Unary {
                negate,
                literal,
                operand,
            } => {
                let op = if negate { UnOp::Negate } else { UnOp::Not };
                self.unary_value(file, node, op, self.slot(a, operand)?, literal)?
            }
            Rvalue::Binary { op, left, right } => {
                let (l, r) = (self.slot(a, left)?, self.slot(a, right)?);
                self.combine(file, node, op, l, r)?
            }
            Rvalue::Cast { kind, value: o } => self.template_cast(a, (kind, value.ty), o)?,
            Rvalue::Aggregate {
                variant: NONE,
                args,
            } => self.template_elements(a, value.ty, args)?,
            Rvalue::Aggregate { variant, args } => {
                self.template_variant(a, value.ty, variant, args)?
            }
            Rvalue::Repeat(o) => {
                let element = self.slot(a, o)?;
                let len = self.template_len(a, value.ty)?;
                Value::Repeat(self.push(element), len)
            }
            Rvalue::Call { callee, args, .. } => {
                self.template_inner_call(a, callee, args, depth)?
            }
            Rvalue::Asm(_) | Rvalue::Resumed => return Err(self.unsupported(a)),
        })
    }

    /// Operand `o` cast by `kind` to type `ty`: a pointer into the
    /// machine's storage keeps pointing there, recording its storage's
    /// type for another pointee.
    fn template_cast(
        &self,
        a: &Activation,
        (kind, ty): (CastKind, TyId),
        o: u32,
    ) -> EResult<Value> {
        let (file, node) = a.site;
        let value = self.slot(a, o)?;
        match (kind, value) {
            (CastKind::PointerToPointer | CastKind::PointerToThin, Value::Mut(p)) => {
                let from = self.pointee_ty(self.under(a, a.t.values[o as usize].ty));
                let to = self.pointee_ty(self.under(a, ty));
                match (from, to) {
                    (Some(from), Some(to)) => Ok(Value::Mut(self.retarget(p, from, to))),
                    _ => Err(self.unsupported(a)),
                }
            }
            // A reference's raw pointer to the type it refers to is its
            // referent's (`ptr::metadata(self)` of a slice), and casting a
            // slice, array or `str` pointer to its element pointer yields a
            // `SlicePtr` (`slice::as_ptr`, `slice::split_at`).
            (CastKind::PointerToPointer | CastKind::PointerToThin, Value::Ref(at)) => {
                let from = self.under(a, a.t.values[o as usize].ty);
                let to = self.under(a, ty);
                match self.cast_ref_ptr(from, to, at) {
                    Ok(Some(kept)) => Ok(kept),
                    Err(super::constlayout::LErr::Stop(Stop::Need(dep))) => Err(Stop::Need(dep)),
                    Ok(None) | Err(_) => {
                        let target = self.resolve(to);
                        let target = target.ok_or_else(|| self.unsupported(a))?.ty;
                        self.cast(file, node, kind, value, target)
                    }
                }
            }
            // An array's reference is its slice's, a function item its
            // pointer.
            (
                CastKind::Unsize | CastKind::Coercion | CastKind::FunctionPointer,
                Value::Ref(_) | Value::Mut(_) | Value::Fn(_),
            )
            // An array is its own.
            | (CastKind::Identity, Value::Array(..) | Value::Repeat(..) | Value::Str(..)) => {
                Ok(value)
            }
            _ => {
                let target = self.resolve(self.under(a, ty));
                let target = target.ok_or_else(|| self.unsupported(a))?.ty;
                self.cast(file, node, kind, value, target)
            }
        }
    }

    /// The values of argument list `args`.
    fn template_args(&self, a: &Activation, args: u32) -> EResult<Vec<Value>> {
        arg_list(a.t, args)
            .iter()
            .map(|&o| self.slot(a, o))
            .collect()
    }

    /// `ty` as activation `a` reads it.
    fn under(&self, a: &Activation, ty: TyId) -> MTy {
        match self.cx.out.types.has_params(ty) {
            true => MTy { ty, env: a.env },
            false => MTy::closed(ty),
        }
    }

    /// The type of `place` in activation `a`.
    fn place_ty(&self, a: &Activation, place: Place) -> MTy {
        self.under(
            a,
            match place {
                Place::Local(l) => a.t.locals[l as usize].ty,
                Place::Temporary(v) => a.t.values[v as usize].ty,
                Place::Static(def) => self.cx.out.def_ty[def as usize],
                Place::Projection(p) => a.t.projections[p as usize].ty,
            },
        )
    }

    /// The value at `at`, read as `ty`.
    fn load_at(&self, a: &Activation, at: At, ty: MTy) -> EResult<Value> {
        match at {
            At::Storage(place) => self.load_place(a.site.0, a.site.1, place, ty),
            At::Cell(at) => Ok(self.get(at)),
            At::Value(value) => Ok(value),
        }
    }

    /// The value at `place`, sharing its storage.
    fn template_read(&self, a: &Activation, place: Place) -> EResult<Value> {
        let at = self.template_place(a, place, false)?;
        self.load_at(a, at, self.place_ty(a, place))
    }

    /// A borrow of `place` as `ty`: a shared reference to its value now
    /// (nothing stores while it lives), or a pointer to its storage.
    fn template_borrow(&self, a: &Activation, ty: TyId, place: Place) -> EResult<Value> {
        let kind = self.cx.out.types.kind(ty);
        let shared = matches!(kind, TyKind::Reference { mutable: false, .. });
        let at = self.template_place(a, place, !shared)?;
        if shared {
            return self.shared_borrow(a, at, self.place_ty(a, place));
        }
        Ok(match at {
            At::Storage(place) => Value::Mut(self.pointer_to(place)),
            // A raw pointer to a shared referent never stores.
            At::Cell(at) if matches!(kind, TyKind::Pointer { .. }) => Value::Ref(at),
            At::Value(value) => Value::Mut(self.temporary(a.site.0, a.site.1, value)?),
            At::Cell(_) => return Err(self.unsupported(a)),
        })
    }

    fn shared_borrow(&self, a: &Activation, at: At, ty: MTy) -> EResult<Value> {
        Ok(Value::Ref(match at {
            At::Cell(at) => at,
            _ => self.push(self.load_at(a, at, ty)?),
        }))
    }

    /// What `place` of activation `a` is; `stored` when it is stored to
    /// or its address taken for a store.
    fn template_place(&self, a: &Activation, place: Place, stored: bool) -> EResult<At> {
        let (file, node) = a.site;
        let proj = match place {
            Place::Local(l) => {
                return Ok(At::Storage(constmem::Place::plain(Slot::Local(a.base + l))));
            }
            Place::Temporary(v) => return Ok(At::Value(self.slot(a, v)?)),
            Place::Static(def) => return Ok(At::Value(self.dep_value(Dep::Def(def))?)),
            Place::Projection(p) => a.t.projections[p as usize],
        };
        let base_ty = self.place_ty(a, proj.base);
        if let ProjKind::Deref { .. } = proj.kind {
            let base = self.template_place(a, proj.base, false)?;
            return match self.load_at(a, base, base_ty)? {
                Value::Ref(at) => match self.slice_ptr_cell(at) {
                    Some(cell) => Ok(At::Cell(cell)),
                    None => Err(self.error(file, node, super::constval::OUT_OF_BOUNDS)),
                },
                Value::Mut(p) => Ok(At::Storage(self.pointee(file, node, p)?)),
                _ => Err(self.unsupported(a)),
            };
        }
        let base = self.template_place(a, proj.base, stored)?;
        let value = self.load_at(a, base, base_ty)?;
        // A part of storage read as its own type is storage.
        let slot = match base {
            At::Storage(place) if place.view.is_none() => Some(place.slot),
            _ => None,
        };
        let part = |at: u32| match slot {
            Some(_) => At::Storage(constmem::Place::plain(Slot::Arena(at))),
            None => At::Cell(at),
        };
        match (proj.kind, value) {
            (ProjKind::Field(at), Value::Tuple(first, len)) if at < len => Ok(part(first + at)),
            // Its ordinal counts the fields of every variant.
            (ProjKind::Field(at), Value::Adt(variant, first)) => {
                let v = self.cx.out.records.variants[variant as usize];
                let field = self.adt_field(variant, at);
                match (v.first..v.first + v.count).contains(&field) {
                    true => Ok(part(first + field - v.first)),
                    false => Err(self.unsupported(a)),
                }
            }
            (ProjKind::Field(at), Value::Union(variant, held, cell)) => {
                let field = self.adt_field(variant, at);
                let union = (variant, held, cell);
                match slot {
                    Some(slot) => self
                        .union_place(file, node, (slot, base_ty), union, field)
                        .map(At::Storage),
                    None => self
                        .union_read(file, node, base_ty, union, field)
                        .map(At::Value),
                }
            }
            (ProjKind::Index(o), _) => match self.slot(a, o)? {
                Value::Int(at, _) => self.template_element(a, (slot, value), at, stored),
                _ => Err(self.unsupported(a)),
            },
            (ProjKind::Element(at), _) => {
                self.template_element(a, (slot, value), u128::from(at), stored)
            }
            (ProjKind::FromEnd { offset, .. }, Value::Array(_, len) | Value::Str(_, len))
                if offset <= len =>
            {
                self.template_element(a, (slot, value), u128::from(len - offset), stored)
            }
            (ProjKind::FromEnd { offset, .. }, Value::Repeat(_, count))
                if u64::from(offset) <= count =>
            {
                self.template_element(
                    a,
                    (slot, value),
                    u128::from(count - u64::from(offset)),
                    stored,
                )
            }
            // The parts of a subslice are its array's, string's or repeat's.
            (ProjKind::Subslice { prefix, suffix }, Value::Array(first, len))
                if !stored && prefix + suffix <= len =>
            {
                Ok(At::Value(Value::Array(
                    first + prefix,
                    len - prefix - suffix,
                )))
            }
            (ProjKind::Subslice { prefix, suffix }, Value::Str(start, len))
                if !stored && prefix + suffix <= len =>
            {
                Ok(At::Value(Value::Str(start + prefix, len - prefix - suffix)))
            }
            (ProjKind::Subslice { prefix, suffix }, Value::Repeat(elem, count))
                if !stored && u64::from(prefix) + u64::from(suffix) <= count =>
            {
                Ok(At::Value(Value::Repeat(
                    elem,
                    count - u64::from(prefix) - u64::from(suffix),
                )))
            }
            _ => Err(self.unsupported(a)),
        }
    }

    /// The absolute number of field ordinal `at` (over all variants) of
    /// `variant`'s aggregate.
    fn adt_field(&self, variant: u32, at: u32) -> u32 {
        let adts = &self.cx.out.records;
        let adt = adts.adts[adts.variants[variant as usize].adt as usize];
        adts.variants[adt.first as usize].first + at
    }

    /// Element `at` of array `value`, in storage `slot` if any (a store
    /// into a repeat splits it, in new storage).
    fn template_element(
        &self,
        a: &Activation,
        (slot, value): (Option<Slot>, Value),
        at: u128,
        stored: bool,
    ) -> EResult<At> {
        let (file, node) = a.site;
        if let Value::Str(start, len) = value {
            if stored {
                return Err(self.unsupported(a));
            }
            if at >= u128::from(len) {
                return Err(self.error(file, node, super::constval::OUT_OF_BOUNDS));
            }
            let b = self.arena.borrow().bytes[(u64::from(start) + at as u64) as usize];
            return Ok(At::Value(Value::Int(u128::from(b), IntTy::U8)));
        }
        let len = match value {
            Value::Array(_, len) => u64::from(len),
            Value::Repeat(_, count) => count,
            _ => return Err(self.unsupported(a)),
        };
        if at >= u128::from(len) {
            return Err(self.error(file, node, super::constval::OUT_OF_BOUNDS));
        }
        let first = match (value, slot) {
            (Value::Repeat(element, count), Some(slot)) if stored => {
                let first = self.split_repeat(file, node, element, count)?;
                self.escape(slot);
                self.write(slot, Value::Array(first, count as u32));
                first
            }
            (Value::Repeat(element, _), _) => return Ok(At::Cell(element)),
            (Value::Array(first, _), _) => first,
            _ => return Err(self.unsupported(a)),
        };
        let at = first + at as u32;
        Ok(match slot {
            Some(_) => At::Storage(constmem::Place::plain(Slot::Arena(at))),
            None => At::Cell(at),
        })
    }

    /// The value of variant `variant` (a struct's, or a union's one
    /// field) with the operands `args`.
    fn template_variant(
        &self,
        a: &Activation,
        ty: TyId,
        variant: u32,
        args: u32,
    ) -> EResult<Value> {
        let values = self.template_args(a, args)?;
        let adts = &self.cx.out.records;
        let v = adts.variants[variant as usize];
        if !adts.adts[v.adt as usize].is_union {
            self.template_owned(variant);
            return Ok(self.variant_value(variant, &values));
        }
        // Its operand has the field's type (a field of the same type
        // holds the same bytes).
        let (&[value], &[o]) = (values.as_slice(), arg_list(a.t, args)) else {
            return Err(self.unsupported(a));
        };
        let operand = self.under(a, a.t.values[o as usize].ty);
        let mark = self.env_mark();
        let union = self.under(a, ty);
        let mut held = None;
        for ordinal in 0..v.count {
            let field = self.field_ty(a.site.0, a.site.1, union, v.first + ordinal)?;
            if self.same_ty(field, operand, 0) {
                held = Some(ordinal);
                break;
            }
        }
        self.env_release(mark);
        match held {
            Some(ordinal) => Ok(Value::Union(variant, ordinal, self.push(value))),
            None => Err(self.unsupported(a)),
        }
    }

    /// Whether `m` is an array type.
    fn is_array(&self, m: MTy) -> bool {
        self.resolve(m).is_some_and(|m| {
            matches!(
                self.cx.out.types.kind(m.ty),
                TyKind::Array { .. } | TyKind::ArrayN { .. }
            )
        })
    }

    /// A tuple or array of argument list `args`.
    fn template_elements(&self, a: &Activation, ty: TyId, args: u32) -> EResult<Value> {
        let values = self.template_args(a, args)?;
        let array = self.is_array(self.under(a, ty));
        if values.is_empty() && !array {
            return Ok(Value::Tuple(self.push(Value::Unit), 0));
        }
        let first = self.push_all(&values);
        let len = values.len() as u32;
        Ok(match array {
            true => Value::Array(first, len),
            false => Value::Tuple(first, len),
        })
    }

    /// A call in activation `a` of function value `callee`.
    fn template_inner_call(
        &self,
        a: &Activation,
        callee: u32,
        args: u32,
        depth: u32,
    ) -> EResult<Value> {
        let (file, node) = a.site;
        let types = &self.cx.out.types;
        let item = match a.t.values[callee as usize].rvalue {
            Rvalue::Function(_) => a.t.values[callee as usize].ty,
            // A function value of another activation names its own
            // arguments.
            _ => match self.slot(a, callee)? {
                Value::Fn(ty) if !types.has_params(ty) => ty,
                _ => return Err(self.unsupported(a)),
            },
        };
        let TyKind::FnItem { def, targs, .. } = types.kind(item) else {
            return Err(self.unsupported(a));
        };
        let values = self.template_args(a, args)?;
        if matches!(
            self.cx.k.defs[def as usize].kind,
            DefKind::Constructor | DefKind::Variant
        ) && let Some(&variant) = self.cx.out.records.variant_of.get(&def)
        {
            self.template_owned(variant);
            return Ok(self.variant_value(variant, &values));
        }
        if def == self.cx.k.library.slice_len
            && let &[slice] = values.as_slice()
        {
            return self.slice_len(file, node, slice);
        }
        // A provider's `const_eval_select` runs its compile-time
        // function on the tuple's elements.
        let (def, targs, values) = match (self.imported_eval_select(def), values.as_slice()) {
            (false, _) => (def, targs, values),
            (true, &[tuple, Value::Fn(in_const), _]) => {
                match (types.kind(in_const), self.select_elements(tuple)) {
                    (TyKind::FnItem { def, targs, .. }, Some(elements)) => (def, targs, elements),
                    _ => return Err(self.unsupported(a)),
                }
            }
            (true, _) => return Err(self.unsupported(a)),
        };
        let caller = Some(a.t.origin);
        if self.declared_intrinsic(def) {
            let native = self.intrinsic_value(a.site, def, targs, &values, depth);
            // One the machine does not know runs its fallback body.
            return match native {
                Err(Stop::Fail(e))
                    if e.message == super::constintrinsic::NOT_IMPLEMENTED
                        && self.has_template(def) =>
                {
                    self.template_call_from(caller, a.site, def, (targs, &values), depth + 1)
                }
                other => other,
            };
        }
        if self.cx.k.imported.starts_panic(def) {
            let made = || {
                let &arg = arg_list(a.t, args).first()?;
                match a.t.values[arg as usize].rvalue {
                    Rvalue::Call { args, .. } => match arg_list(a.t, args) {
                        &[text] => self.slot(a, text).ok(),
                        _ => None,
                    },
                    _ => None,
                }
            };
            return Err(self.panicked((file, node), &values, made));
        }
        if self.owes.get() && self.is_drop_glue(def) {
            let referent = match values.first() {
                Some(&pointer) => self.load_plain(file, node, pointer)?,
                None => return Err(self.unsupported(a)),
            };
            if self.owes_destruction(&[referent]) {
                return Err(self.unsupported(a));
            }
        }
        self.step()?;
        self.turn(a.site.0, a.site.1)?;
        let envs = self.env_mark();
        // A trait's member is its impl's (`[const]` bounds).
        let (def, env) = match self.cx.out.traits.member_of.get(&def) {
            Some(&t) => {
                let trait_def = self.cx.out.traits.decls[t as usize].def;
                match self.select_member((trait_def, def), targs) {
                    Some(selected) => selected,
                    None => return Err(self.unsupported(a)),
                }
            }
            None => (def, self.push_env(targs, a.env)),
        };
        if self.has_template(def) {
            let at = self.cx.out.template_of[&def];
            let t = &self.cx.out.imported_templates[at as usize];
            return self.call_template(caller, t, a.site, (env, envs), &values, depth + 1);
        }
        if self.cx.k.imported.contains(def) {
            return Err(self.undecoded(a.site, def));
        }
        let body = self.const_body(file, node, def)?;
        self.run_body(body, (env, envs), &values, depth)
    }

    /// Constant `def` in activation `a`: a const parameter's argument, or
    /// the constant's value.
    fn template_constant(&self, a: &Activation, def: u32) -> EResult<Value> {
        if let Some(&param) = self.cx.out.param_terms.get(&def)
            && let TyKind::ConstParam { .. } = self.cx.out.types.kind(param)
        {
            let term = self.const_term(MTy {
                ty: param,
                env: a.env,
            });
            return match term.and_then(|term| self.term_value(term, 0)) {
                Some(value) => Ok(value),
                None => Err(self.unsupported(a)),
            };
        }
        // One its provider did not evaluate runs its initializer.
        match self.dep_value(Dep::Def(def)) {
            Err(Stop::Fail(_)) if self.cx.has_template(def) => {
                self.selected_const(a.site, (def, List::EMPTY), 0)
            }
            other => other,
        }
    }

    /// The length of array type `ty` in activation `a`.
    fn template_len(&self, a: &Activation, ty: TyId) -> EResult<u64> {
        let m = self.resolve(MTy { ty, env: a.env });
        let types = &self.cx.out.types;
        let len = match m.map(|m| (types.kind(m.ty), m.env)) {
            Some((TyKind::Array { len_lo, len_hi, .. }, _)) => {
                Some(u64::from(len_lo) | u64::from(len_hi) << 32)
            }
            Some((TyKind::ArrayN { len, .. }, env)) => self
                .const_term(MTy { ty: len, env })
                .and_then(|term| types.as_value(term))
                .and_then(|(_, bits)| u64::try_from(bits).ok()),
            _ => None,
        };
        len.ok_or_else(|| self.unsupported(a))
    }

    /// Type `ty` of activation `a`, closed: its head resolved under the
    /// activation's arguments.
    fn template_ty(&self, a: &Activation, ty: TyId) -> EResult<TyId> {
        match self.resolve(MTy { ty, env: a.env }) {
            Some(m) if m.env == NONE || !self.cx.out.types.has_params(m.ty) => Ok(m.ty),
            _ => Err(self.unsupported(a)),
        }
    }

    /// The computed value `v` of activation `a`.
    fn slot(&self, a: &Activation, v: u32) -> EResult<Value> {
        match a.values.get(v as usize).copied().flatten() {
            Some(value) => Ok(value),
            None => Err(self.unsupported(a)),
        }
    }

    fn unsupported(&self, a: &Activation) -> Stop {
        let (file, node) = a.site;
        self.error(file, node, IMPORTED_BODY)
    }
}

/// Argument list `args` of template `t`: its count, then its operands.
fn arg_list(t: &Template, args: u32) -> &[u32] {
    let count = t.args[args as usize] as usize;
    &t.args[args as usize + 1..args as usize + 1 + count]
}
