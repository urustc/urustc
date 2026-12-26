//! Mutable storage on the typer's constant machine: mutable borrows and
//! raw pointers to its locals, their fields and elements and
//! temporaries, and unions.
//!
//! The reference's machine has places: `&mut x`, a `&mut self` receiver
//! and `&raw mut x` point to `x`'s storage, a store through the pointer
//! is a store into it, and a pointer cast to another pointee
//! reinterprets the storage's bytes (core's `MaybeUninit::zeroed`:
//! `u.as_mut_ptr()` is `self as *mut _ as *mut T`, then
//! `write_bytes(ptr, 0, 1)`, which stdarch's `SimdElement::ZERO =
//! mem::zeroed()` runs). Here:
//!
//! - A [`Pointer`] names a slot: a local of the shadow stack (with the
//!   binding's serial, so a pointer outliving its local is the fault
//!   "constant pointer refers to expired storage" at its use, rustc's
//!   dangling pointer) or an arena cell (an element of a product, or a
//!   borrowed temporary's own cell). A `&mut` reborrowed as `&T` is a
//!   shared reference to the referent's value then
//!   ([`Eval::shared_snapshot`]): no store happens while it lives.
//! - A pointer's pointee is its storage's type until a cast or
//!   transmute changes it; it then records the storage's type (under an
//!   environment kept for the evaluation, [`super::consttype`]), and a
//!   load or store through it of another type goes through the storage's
//!   byte image ([`super::constlayout`]): a load decodes the accessed
//!   type at offset zero, a store encodes the value over the storage's
//!   image and decodes the storage back.
//! - A union holds the value of one field (its bytes; [`NONE`]: none is
//!   initialized). Reading another field decodes that field from the
//!   held field's image (uninitialized bytes are the fault "constant
//!   union scalar read uses uninitialized bytes"). Storing a field at
//!   least as large as the held one makes it the held field; storing a
//!   smaller one writes its bytes over the held field's image, so the
//!   held field keeps the rest (rustc: `u.a = 0x0102; u.b = 5` leaves
//!   `u.a == 0x0105`). A union decoded from bytes holds its largest field
//!   those bytes are valid for.
//! - A raw borrow of a whole local records the alignment its address
//!   guarantees (the local's type's). A reference to a field path of
//!   such a live pointer's referent whose address (lowered by the path's
//!   offset) is less aligned than its type is the fault "constant raw
//!   shared (mutable) reference is unaligned" (the reference's:
//!   evaluation precedes the packed-reference check). A field's cell
//!   records none: its storage's end is not tracked here. A cast's
//!   pointer misaligned for its pointee or overrunning its storage is
//!   left to the constant machine, whose bounds and byte faults precede.

use super::Fact;
use super::constframe::Slot;
use super::constlayout::Image;
use super::consttype::MTy;
use super::discr::{EResult, Eval, MUT_REFERENCE, NOT_CONSTANT, Stop, Value};
use super::ty::{TyId, TyKind};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::{Kind, NodeId, UnOp};

/// A use of a pointer whose local's scope ended.
pub(super) const EXPIRED: &str = "constant pointer refers to expired storage";
pub(super) const SHARED_UNALIGNED: &str = "constant raw shared reference is unaligned";
pub(super) const MUTABLE_UNALIGNED: &str = "constant raw mutable reference is unaligned";
/// The most bytes a reinterpreted storage may have.
const MAX_IMAGE: u64 = 1 << 16;

/// A pointer into the machine's storage.
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    /// A local's index on the shadow stack, or an arena cell.
    pub(super) at: u32,
    /// The local's binding serial; [`NONE`] for an arena cell.
    pub(super) serial: u32,
    /// The storage's own type once a cast changed the pointee ([`NONE`]:
    /// the pointee is the storage's type), under a kept environment.
    pub(super) ty: TyId,
    pub(super) env: u32,
    /// The alignment its address guarantees, as its log2 plus one (a raw
    /// borrow's of a whole local); 0 when unknown.
    pub(super) align: u8,
    /// Whether the pointer came from reinterpreting an immutable reference
    /// (reads decode from the cell's byte image; writes are rejected).
    pub(super) readonly: bool,
    /// Byte offset inside the reinterpreted storage allocation.
    pub(super) offset: u64,
}

/// Pointers are equal when they name the same storage the same way.
impl PartialEq for Pointer {
    fn eq(&self, other: &Pointer) -> bool {
        (self.at, self.serial, self.ty, self.env, self.offset)
            == (other.at, other.serial, other.ty, other.env, other.offset)
    }
}

impl Pointer {
    fn view(self) -> Option<MTy> {
        (self.ty != NONE).then_some(MTy {
            ty: self.ty,
            env: self.env,
        })
    }
}

/// The storage a place expression names: its slot and, through a
/// reinterpreting pointer, the slot's own type.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub slot: Slot,
    pub view: Option<MTy>,
    pub readonly: bool,
    pub offset: u64,
}

impl Place {
    pub(super) fn plain(slot: Slot) -> Place {
        Place {
            slot,
            view: None,
            readonly: false,
            offset: 0,
        }
    }
}

impl Eval<'_, '_> {
    /// The machine storage place expression `node` names: a bound local,
    /// a field or element of one, a union field, or what a pointer to one
    /// points to; `None` for a place outside the machine (a static, a
    /// constant, a shared reference's referent) or an rvalue.
    pub(super) fn place(&self, file: u32, node: NodeId, depth: u32) -> EResult<Option<Place>> {
        if !self.machine.borrow().active() {
            return Ok(None);
        }
        let ast = &self.cx.k.files[file as usize].ast;
        let fail = || Err(self.error(file, node, NOT_CONSTANT));
        match ast.node(node).kind {
            Kind::Group(inner) => self.place(file, inner, depth),
            Kind::Name | Kind::Path { .. } => {
                let Some(def) = self.cx.reference(file, node, Ns::Value) else {
                    return Ok(None);
                };
                if !matches!(
                    self.cx.k.defs[def as usize].kind,
                    DefKind::Local | DefKind::Parameter
                ) {
                    return Ok(None);
                }
                match self.local_slot(def) {
                    Some(at) => Ok(Some(Place::plain(Slot::Local(at)))),
                    None => fail(),
                }
            }
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => match self.expr(file, operand, depth)? {
                Value::Mut(p) => self.pointee(file, node, p).map(Some),
                _ => Ok(None),
            },
            Kind::Field { value, .. } => {
                let Some(Fact::Field(field)) = self.fact(file, node, 3) else {
                    return fail();
                };
                let Some(base) = self.based_place(file, node, value, depth)? else {
                    return Ok(None);
                };
                self.field_place(file, node, value, base, field).map(Some)
            }
            Kind::Index { value, index } => {
                let Some(base) = self.based_place(file, node, value, depth)? else {
                    return Ok(None);
                };
                self.element_place(file, node, base.slot, index, depth)
                    .map(Some)
            }
            _ => Ok(None),
        }
    }

    /// The place a field or index expression at `node` selects from: its
    /// base below the pointers the node dereferences automatically.
    fn based_place(
        &self,
        file: u32,
        node: NodeId,
        value: NodeId,
        depth: u32,
    ) -> EResult<Option<Place>> {
        let base = match self.place(file, value, depth)? {
            Some(base) => base,
            // A pointer value (a call's result) dereferenced.
            None if matches!(self.fact(file, node, 6), Some(Fact::AutoDeref(_))) => {
                match self.expr(file, value, depth)? {
                    Value::Mut(p) => {
                        let place = self.pointee(file, node, p)?;
                        return self.deref_steps(file, node, place, 1).map(Some);
                    }
                    _ => return Ok(None),
                }
            }
            None => return Ok(None),
        };
        self.deref_steps(file, node, base, 0).map(Some)
    }

    /// `base` after the automatic dereferences of `node` past the first
    /// `done`.
    fn deref_steps(&self, file: u32, node: NodeId, mut base: Place, done: u32) -> EResult<Place> {
        let count = match self.fact(file, node, 6) {
            Some(Fact::AutoDeref(count)) => count,
            _ => 0,
        };
        for _ in done..count {
            match self.plain_read(file, node, base)? {
                Value::Mut(p) => base = self.pointee(file, node, p)?,
                _ => return Err(self.error(file, node, NOT_CONSTANT)),
            }
        }
        Ok(base)
    }

    /// The value at `place` when no reinterpretation applies.
    fn plain_read(&self, file: u32, node: NodeId, place: Place) -> EResult<Value> {
        match place.view {
            None => Ok(self.read(place.slot)),
            Some(_) => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    /// Field `field` of the aggregate, tuple or union at `base` (the base
    /// expression `value`'s storage).
    fn field_place(
        &self,
        file: u32,
        node: NodeId,
        value: NodeId,
        base: Place,
        field: u32,
    ) -> EResult<Place> {
        let fail = || Err(self.error(file, node, NOT_CONSTANT));
        match self.plain_read(file, node, base)? {
            Value::Tuple(first, len) if field < len => Ok(Place::plain(Slot::Arena(first + field))),
            Value::Adt(variant, first) => {
                let v = self.cx.out.records.variants[variant as usize];
                if !(v.first..v.first + v.count).contains(&field) {
                    return fail();
                }
                Ok(Place::plain(Slot::Arena(first + field - v.first)))
            }
            Value::Union(variant, held, at) => {
                let union = self.based_ty(file, node, value);
                self.union_place(file, node, (base.slot, union), (variant, held, at), field)
            }
            _ => fail(),
        }
    }

    /// Union field `field` (absolute) of the union of type `union` at
    /// `slot` holding field ordinal `held`'s value at cell `at`: the held
    /// field's cell, that cell viewed as the held field for a smaller
    /// field, or the field made the held one (its value decoded from the
    /// held field's bytes, or a placeholder a store replaces).
    pub(super) fn union_place(
        &self,
        file: u32,
        node: NodeId,
        (slot, union): (Slot, MTy),
        (variant, held, at): (u32, u32, u32),
        field: u32,
    ) -> EResult<Place> {
        let first = self.cx.out.records.variants[variant as usize].first;
        let ordinal = field - first;
        if held == ordinal {
            return Ok(Place::plain(Slot::Arena(at)));
        }
        let mark = self.env_mark();
        let result = self.union_step(file, node, union, (variant, held, at), field);
        self.env_release(mark);
        let (view, value) = result?;
        if let Some(view) = view {
            return Ok(Place {
                slot: Slot::Arena(at),
                view: Some(view),
                readonly: false,
                offset: 0,
            });
        }
        let cell = self.push(value);
        self.escape(slot);
        self.write(slot, Value::Union(variant, ordinal, cell));
        Ok(Place::plain(Slot::Arena(cell)))
    }

    /// For [`Self::union_place`]: the held field's kept type when `field`
    /// is smaller, else `field`'s value decoded from the held bytes.
    fn union_step(
        &self,
        file: u32,
        node: NodeId,
        union: MTy,
        (variant, held, at): (u32, u32, u32),
        field: u32,
    ) -> EResult<(Option<MTy>, Value)> {
        let first = self.cx.out.records.variants[variant as usize].first;
        let target = self.field_ty(file, node, union, field)?;
        if held == NONE {
            return Ok((None, Value::Unit));
        }
        let source = self.field_ty(file, node, union, first + held)?;
        let size = |m: MTy| {
            self.layout(m, 0)
                .map(|lay| lay.size)
                .map_err(|e| self.layout_error(file, node, e, false))
        };
        if size(target)? < size(source)? {
            return Ok((Some(self.kept(source)), Value::Unit));
        }
        match self.reinterpret_read(file, node, Value::Union(variant, held, at), union, target) {
            Ok(value) => Ok((None, value)),
            Err(Stop::Fail(_)) => Ok((None, Value::Unit)),
            Err(stop) => Err(stop),
        }
    }

    /// Union field `field`'s value of union value `(variant, held, at)`
    /// of type `union` (the field read `node`).
    pub(super) fn union_read(
        &self,
        file: u32,
        node: NodeId,
        union: MTy,
        (variant, held, at): (u32, u32, u32),
        field: u32,
    ) -> EResult<Value> {
        let first = self.cx.out.records.variants[variant as usize].first;
        if held == field - first {
            return Ok(self.get(at));
        }
        let mark = self.env_mark();
        let result = self.field_ty(file, node, union, field).and_then(|target| {
            self.reinterpret_read(file, node, Value::Union(variant, held, at), union, target)
        });
        self.env_release(mark);
        result
    }

    /// The type of field `field` (absolute) of aggregate type `adt`,
    /// under an environment of its arguments the caller releases.
    pub(super) fn field_ty(&self, file: u32, node: NodeId, adt: MTy, field: u32) -> EResult<MTy> {
        let types = &self.cx.out.types;
        let resolved = self
            .resolve(adt)
            .ok_or_else(|| self.error(file, node, NOT_CONSTANT))?;
        let TyKind::Adt { targs, .. } = types.kind(resolved.ty) else {
            return Err(self.error(file, node, NOT_CONSTANT));
        };
        let env = self.push_env(targs, resolved.env);
        Ok(MTy {
            ty: self.cx.out.records.fields[field as usize].ty,
            env,
        })
    }

    /// The type a field or index expression at `node` selects from: base
    /// expression `value`'s, below its automatic dereferences.
    pub(super) fn based_ty(&self, file: u32, node: NodeId, value: NodeId) -> MTy {
        let types = &self.cx.out.types;
        let mut t = self.node_ty(file, value);
        if let Some(Fact::AutoDeref(count)) = self.fact(file, node, 6) {
            for _ in 0..count {
                t = match types.kind(t) {
                    TyKind::Reference {
                        referent: inner, ..
                    }
                    | TyKind::Pointer { pointee: inner, .. } => inner,
                    _ => break,
                };
            }
        }
        self.here(t)
    }

    /// Element `index` of the array at `slot` (a repeat's element store
    /// splits it, in new storage).
    fn element_place(
        &self,
        file: u32,
        node: NodeId,
        slot: Slot,
        index: NodeId,
        depth: u32,
    ) -> EResult<Place> {
        let Value::Int(at, _) = self.expr(file, index, depth)? else {
            return Err(self.error(file, index, NOT_CONSTANT));
        };
        let (first, len) = match self.read(slot) {
            Value::Array(first, len) => (first, u64::from(len)),
            Value::Repeat(_, count) if at >= u128::from(count) => (0, count),
            Value::Repeat(element, count) => {
                let first = self.split_repeat(file, node, element, count)?;
                self.escape(slot);
                self.write(slot, Value::Array(first, count as u32));
                (first, count)
            }
            _ => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        if at >= u128::from(len) {
            return Err(self.error(file, node, super::constval::OUT_OF_BOUNDS));
        }
        Ok(Place::plain(Slot::Arena(first + at as u32)))
    }

    /// The place pointer `p` points to (a use at `node`).
    pub(super) fn pointee(&self, file: u32, node: NodeId, p: Pointer) -> EResult<Place> {
        let slot = match p.serial {
            NONE => Slot::Arena(p.at),
            serial => {
                if self.local_serial(p.at) != Some(serial) {
                    return Err(self.error(file, node, EXPIRED));
                }
                Slot::Local(p.at)
            }
        };
        Ok(Place {
            slot,
            view: p.view(),
            readonly: p.readonly,
            offset: p.offset,
        })
    }

    /// A pointer to `place`.
    pub(super) fn pointer_to(&self, place: Place) -> Pointer {
        let (at, serial) = match place.slot {
            Slot::Local(at) => (at, self.local_serial(at).unwrap_or(NONE)),
            Slot::Arena(at) => (at, NONE),
        };
        let (ty, env) = place.view.map_or((NONE, NONE), |m| (m.ty, m.env));
        Pointer {
            at,
            serial,
            ty,
            env,
            align: 0,
            readonly: place.readonly,
            offset: place.offset,
        }
    }

    /// `&mut operand`: a pointer to its storage, or to a temporary's cell
    /// holding its value.
    pub(super) fn borrow_mut(
        &self,
        file: u32,
        node: NodeId,
        operand: NodeId,
        depth: u32,
    ) -> EResult<Value> {
        if !self.machine.borrow().active() {
            // A constant holds no mutable memory (fixture
            // `references/reject-mut-scalar`).
            return Err(self.error(file, node, MUT_REFERENCE));
        }
        if let Some(place) = self.place(file, operand, depth)? {
            return Ok(Value::Mut(self.pointer_to(place)));
        }
        let value = self.expr(file, operand, depth)?;
        Ok(Value::Mut(self.temporary(file, operand, value)?))
    }

    /// A pointer to a new cell holding a copy of `value`.
    pub(super) fn temporary(&self, file: u32, node: NodeId, value: Value) -> EResult<Pointer> {
        let value = self.owned(file, node, value)?;
        let at = self.push(value);
        Ok(Pointer {
            at,
            serial: NONE,
            ty: NONE,
            env: NONE,
            align: 0,
            readonly: false,
            offset: 0,
        })
    }

    /// `&raw const operand` or `&raw mut operand` of a machine place, or
    /// `None` for another place.
    pub(super) fn raw_borrow(
        &self,
        file: u32,
        operand: NodeId,
        depth: u32,
    ) -> EResult<Option<Value>> {
        let Some(place) = self.place(file, operand, depth)? else {
            return Ok(None);
        };
        if matches!(self.read(place.slot), Value::Vacant) {
            return Err(self.error(file, operand, super::constframe::BORROWED));
        }
        // Only a whole local's pointer records its alignment: its serial
        // tells whether the storage is live (a field's cell does not).
        let align = match place.slot {
            Slot::Local(_) => self
                .place_align(file, operand, depth)
                .map_or(0, |a| a.trailing_zeros() as u8 + 1),
            Slot::Arena(_) => 0,
        };
        Ok(Some(Value::Mut(Pointer {
            align,
            ..self.pointer_to(place)
        })))
    }

    /// Faults unless a reference (`mutable` or shared, at `node`) to
    /// place `operand`, a field path of a raw pointer's referent, has an
    /// address aligned for its type, when the pointer's is known.
    pub(super) fn check_raw_reference(
        &self,
        file: u32,
        node: NodeId,
        operand: NodeId,
        mutable: bool,
        depth: u32,
    ) -> EResult<()> {
        if !self.raw_referent(file, operand) {
            return Ok(());
        }
        let Some(align) = self.place_align(file, operand, depth) else {
            return Ok(());
        };
        let saved = self.cx.anon.missing_fields.get();
        let need = self.layout(self.here(self.node_ty(file, operand)), 0);
        self.cx.anon.missing_fields.set(saved);
        match need {
            Ok(lay) if lay.align > align => Err(self.error(
                file,
                node,
                if mutable {
                    MUTABLE_UNALIGNED
                } else {
                    SHARED_UNALIGNED
                },
            )),
            _ => Ok(()),
        }
    }

    /// Whether place `node` is a field path of a raw pointer's referent
    /// (`*p`, `(*p).f`).
    fn raw_referent(&self, file: u32, mut node: NodeId) -> bool {
        let ast = &self.cx.k.files[file as usize].ast;
        loop {
            match ast.node(node).kind {
                Kind::Group(inner) | Kind::Field { value: inner, .. } => node = inner,
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    let pointer = self.node_ty(file, operand);
                    return matches!(self.cx.out.types.kind(pointer), TyKind::Pointer { .. });
                }
                _ => return false,
            }
        }
    }

    /// The alignment the address of place `node` guarantees, when it is
    /// a field path of a local (its type's alignment) or of the referent
    /// of a local raw pointer that records one, lowered by the path's
    /// offset; `None` otherwise. Layout failures leave no trace.
    fn place_align(&self, file: u32, node: NodeId, depth: u32) -> Option<u64> {
        let saved = self.cx.anon.missing_fields.get();
        let align = self.place_align_in(file, node, depth);
        self.cx.anon.missing_fields.set(saved);
        align
    }

    fn place_align_in(&self, file: u32, node: NodeId, depth: u32) -> Option<u64> {
        let ast = &self.cx.k.files[file as usize].ast;
        let mut steps = Vec::new();
        let mut at = node;
        let base = loop {
            match ast.node(at).kind {
                Kind::Group(inner) => at = inner,
                Kind::Field { value, .. } => {
                    if let Some(Fact::AutoDeref(1..)) = self.fact(file, at, 6) {
                        return None;
                    }
                    let Some(Fact::Field(field)) = self.fact(file, at, 3) else {
                        return None;
                    };
                    steps.push((at, value, field));
                    at = value;
                }
                Kind::Name | Kind::Path { .. } => {
                    let def = self.cx.reference(file, at, Ns::Value)?;
                    if !matches!(
                        self.cx.k.defs[def as usize].kind,
                        DefKind::Local | DefKind::Parameter
                    ) {
                        return None;
                    }
                    break self
                        .layout(self.here(self.node_ty(file, at)), 0)
                        .ok()?
                        .align;
                }
                // A local raw pointer's referent (reading the local has
                // no effect to repeat).
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    let pointer = self.node_ty(file, operand);
                    if !matches!(self.cx.out.types.kind(pointer), TyKind::Pointer { .. })
                        || !matches!(ast.node(operand).kind, Kind::Name | Kind::Path { .. })
                    {
                        return None;
                    }
                    let place = self.place(file, operand, depth).ok()??;
                    // An expired pointer's fault comes first (the
                    // dereference's own).
                    match place.view.is_none().then(|| self.read(place.slot)) {
                        Some(Value::Mut(p))
                            if p.align > 0
                                && p.serial != NONE
                                && self.pointee(file, at, p).is_ok() =>
                        {
                            // A cast's pointer misaligned for its pointee,
                            // or whose pointee overruns the storage, is
                            // the constant machine's (bounds first, then
                            // its byte or field fault).
                            let align = 1 << (p.align - 1);
                            match p.view() {
                                Some(storage) if !self.pointee_fits(pointer, storage, align) => {
                                    return None;
                                }
                                _ => break align,
                            }
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
        };
        let mut offset = 0u64;
        for &(step, value, field) in steps.iter().rev() {
            let mark = self.env_mark();
            let step = self.step_offset(file, step, value, field);
            self.env_release(mark);
            offset = offset.checked_add(step?)?;
        }
        Some(match offset {
            0 => base,
            _ => base.min(1 << offset.trailing_zeros()),
        })
    }

    /// Whether the pointee of raw pointer type `pointer` is aligned at
    /// an address of alignment `align` and fits in `storage`.
    fn pointee_fits(&self, pointer: TyId, storage: MTy, align: u64) -> bool {
        let Some(pointee) = self.pointee_ty(self.here(pointer)) else {
            return false;
        };
        match (self.layout(pointee, 0), self.layout(storage, 0)) {
            (Ok(lay), Ok(own)) => lay.align <= align && lay.size <= own.size,
            _ => false,
        }
    }

    /// The offset of field `field` (absolute for an aggregate, an index
    /// for a tuple) that field expression `step` selects from `value`.
    fn step_offset(&self, file: u32, step: NodeId, value: NodeId, field: u32) -> Option<u64> {
        let m = self.based_ty(file, step, value);
        let resolved = self.resolve(m)?;
        let ordinal = match self.cx.out.types.kind(resolved.ty) {
            TyKind::Tuple(_) => field,
            TyKind::Adt { def, .. } => {
                let a = self.adt_index(def).ok()?;
                let adt = self.cx.out.records.adts[a as usize];
                if adt.is_enum {
                    return None;
                }
                field.checked_sub(self.cx.out.records.variants[adt.first as usize].first)?
            }
            _ => return None,
        };
        self.field_offset(m, 0, ordinal).ok()
    }

    /// A mutably autoref'd method receiver: its place after `derefs`
    /// dereferences (a temporary's for an rvalue).
    pub(super) fn mut_receiver(
        &self,
        file: u32,
        receiver: NodeId,
        derefs: u8,
        depth: u32,
    ) -> EResult<Value> {
        let mut place = match self.place(file, receiver, depth)? {
            Some(place) => place,
            None => {
                let mut value = self.expr(file, receiver, depth)?;
                if derefs == 0 {
                    return Ok(Value::Mut(self.temporary(file, receiver, value)?));
                }
                for _ in 1..derefs {
                    value = self.load_plain(file, receiver, value)?;
                }
                match value {
                    Value::Mut(p) => return Ok(Value::Mut(p)),
                    _ => return Err(self.error(file, receiver, NOT_CONSTANT)),
                }
            }
        };
        for _ in 0..derefs {
            match self.plain_read(file, receiver, place)? {
                Value::Mut(p) => place = self.pointee(file, receiver, p)?,
                _ => return Err(self.error(file, receiver, NOT_CONSTANT)),
            }
        }
        Ok(Value::Mut(self.pointer_to(place)))
    }

    /// The referent of pointer or reference `value` read without
    /// reinterpretation.
    pub(super) fn load_plain(&self, file: u32, node: NodeId, value: Value) -> EResult<Value> {
        match value {
            Value::Ref(at) => match self.slice_ptr_cell(at) {
                Some(cell) => Ok(self.get(cell)),
                None => Err(self.error(file, node, super::constval::OUT_OF_BOUNDS)),
            },
            Value::Mut(p) => {
                let place = self.pointee(file, node, p)?;
                self.plain_read(file, node, place)
            }
            Value::Vacant => self.vacant_at(file, node, super::constframe::UNINITIALIZED),
            _ => Err(self.error(file, node, NOT_CONSTANT)),
        }
    }

    /// `*value` read as `access` (the dereference's type).
    pub(super) fn load(&self, file: u32, node: NodeId, p: Pointer, access: MTy) -> EResult<Value> {
        let place = self.pointee(file, node, p)?;
        self.load_place(file, node, place, access)
    }

    /// The value at `place` read as `access`.
    pub(super) fn load_place(
        &self,
        file: u32,
        node: NodeId,
        place: Place,
        access: MTy,
    ) -> EResult<Value> {
        let value = self.read(place.slot);
        match place.view {
            Some(storage) if place.offset != 0 || !self.same_ty(storage, access, 0) => {
                self.reinterpret_read_at(file, node, value, storage, access, place.offset)
            }
            _ => Ok(value),
        }
    }

    /// Stores `value` of type `access` into `place`.
    pub(super) fn store_place(
        &self,
        file: u32,
        node: NodeId,
        place: Place,
        access: MTy,
        value: Value,
    ) -> EResult<()> {
        if place.readonly {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        let value = match place.view {
            Some(storage) if !self.same_ty(storage, access, 0) => {
                let old = self.read(place.slot);
                self.reinterpret_write(file, node, old, storage, (access, value))?
            }
            _ => value,
        };
        self.store(file, node, place.slot, value, 0)
    }

    /// A shared reborrow of `&mut` value `value` (`&*p` as `&T`, a
    /// coercion to a shared reference): a reference to its referent's
    /// current value.
    pub(super) fn shared_snapshot(&self, file: u32, node: NodeId, value: Value) -> EResult<Value> {
        let referent = self.load_plain(file, node, value)?;
        Ok(Value::Ref(self.push(referent)))
    }

    /// Pointer `p` cast or transmuted from pointee `from` to pointee `to`:
    /// it records its storage's type when the pointee changes.
    pub(super) fn retarget(&self, p: Pointer, from: MTy, to: MTy) -> Pointer {
        if p.ty != NONE || self.same_ty(from, to, 0) {
            return p;
        }
        let storage = self.kept(from);
        Pointer {
            ty: storage.ty,
            env: storage.env,
            ..p
        }
    }

    /// The pointee type of pointer or reference type `m`, if it is one.
    pub(super) fn pointee_ty(&self, m: MTy) -> Option<MTy> {
        let m = self.resolve(m)?;
        match self.cx.out.types.kind(m.ty) {
            TyKind::Reference { referent: ty, .. } | TyKind::Pointer { pointee: ty, .. } => {
                Some(MTy { ty, env: m.env })
            }
            _ => None,
        }
    }

    /// `m` under an environment that outlives the frames.
    pub(super) fn kept(&self, m: MTy) -> MTy {
        if !self.cx.out.types.has_params(m.ty) {
            return MTy::closed(m.ty);
        }
        MTy {
            ty: m.ty,
            env: self.machine.borrow_mut().envs.keep(m.env),
        }
    }

    /// `value` of type `storage` read as `access` from its byte image at offset 0.
    pub(super) fn reinterpret_read(
        &self,
        file: u32,
        node: NodeId,
        value: Value,
        storage: MTy,
        access: MTy,
    ) -> EResult<Value> {
        self.reinterpret_read_at(file, node, value, storage, access, 0)
    }

    /// `value` of type `storage` read as `access` from its byte image at `offset`.
    fn reinterpret_read_at(
        &self,
        file: u32,
        node: NodeId,
        value: Value,
        storage: MTy,
        access: MTy,
        offset: u64,
    ) -> EResult<Value> {
        let image = self.storage_image_at(file, node, value, storage, access, offset)?;
        self.decode(access, &image, offset, 0)
            .map_err(|e| self.layout_error(file, node, e, false))
    }

    /// `old` of type `storage` with `value` of type `access` stored over
    /// its bytes from offset zero: the storage's new value.
    fn reinterpret_write(
        &self,
        file: u32,
        node: NodeId,
        old: Value,
        storage: MTy,
        (access, value): (MTy, Value),
    ) -> EResult<Value> {
        let mut image = self.storage_image(file, node, old, storage, access)?;
        let layout = |e| self.layout_error(file, node, e, false);
        self.encode(value, access, &mut image, 0, 0)
            .map_err(layout)?;
        self.decode(storage, &image, 0, 0).map_err(layout)
    }

    /// The byte image of `value` of type `storage`, which an access of
    /// type `access` at offset zero must fit.
    fn storage_image(
        &self,
        file: u32,
        node: NodeId,
        value: Value,
        storage: MTy,
        access: MTy,
    ) -> EResult<Image> {
        self.storage_image_at(file, node, value, storage, access, 0)
    }

    /// Encodes `value` of type `storage` (including unsized slice or `str`
    /// storage) into a byte image when `offset..offset + needed` fits within
    /// `storage` and [`MAX_IMAGE`], propagating layout/discriminant
    /// dependencies (`LErr::Need`).
    pub(super) fn slice_storage_image(
        &self,
        value: Value,
        storage: MTy,
        offset: u64,
        needed: u64,
    ) -> Result<Image, super::constlayout::LErr> {
        let resolved = self.resolve(storage).ok_or(NOT_CONSTANT)?;
        let size = match self.cx.out.types.kind(resolved.ty) {
            TyKind::Slice(elem) => {
                let stride = self
                    .layout(
                        MTy {
                            ty: elem,
                            env: resolved.env,
                        },
                        0,
                    )?
                    .size;
                let count = match value {
                    Value::Array(_, len) | Value::Str(_, len) => u64::from(len),
                    Value::Repeat(_, count) => count,
                    _ => return Err(NOT_CONSTANT.into()),
                };
                count.checked_mul(stride).ok_or(NOT_CONSTANT)?
            }
            _ if resolved.ty == super::ty::STR => match value {
                Value::Str(_, len) | Value::Array(_, len) => u64::from(len),
                Value::Repeat(_, count) => count,
                _ => return Err(NOT_CONSTANT.into()),
            },
            _ => self.layout(storage, 0)?.size,
        };
        if offset.checked_add(needed).is_none_or(|end| end > size) || size > MAX_IMAGE {
            return Err(NOT_CONSTANT.into());
        }
        let mut image = Image::new(size, self.cx.platform());
        self.encode(value, storage, &mut image, 0, 0)?;
        Ok(image)
    }

    /// The byte image of `value` of type `storage` (including unsized slice
    /// or `str` storage), which an access of type `access` at `offset` must fit.
    fn storage_image_at(
        &self,
        file: u32,
        node: NodeId,
        value: Value,
        storage: MTy,
        access: MTy,
        offset: u64,
    ) -> EResult<Image> {
        let layout = |e| self.layout_error(file, node, e, false);
        let needed = self.layout(access, 0).map_err(layout)?.size;
        self.slice_storage_image(value, storage, offset, needed)
            .map_err(layout)
    }

    /// `write_bytes::<access>(dst, byte, count)`: `count` values of
    /// `access` from `dst`, each of `byte`s.
    pub(super) fn write_bytes(
        &self,
        file: u32,
        node: NodeId,
        (dst, access): (Value, MTy),
        byte: u8,
        count: u64,
    ) -> EResult<Value> {
        let Value::Mut(p) = dst else {
            return Err(self.error(file, node, super::constintrinsic::NOT_IMPLEMENTED));
        };
        let place = self.pointee(file, node, p)?;
        if place.readonly {
            return Err(self.error(file, node, NOT_CONSTANT));
        }
        if count == 0 {
            return Ok(Value::Unit);
        }
        let layout = |e| self.layout_error(file, node, e, false);
        let size = self.layout(access, 0).map_err(layout)?.size;
        let total = size
            .checked_mul(count)
            .filter(|&n| n <= MAX_IMAGE)
            .ok_or_else(|| self.error(file, node, NOT_CONSTANT))?;
        let value = match place.view {
            Some(storage) => {
                let mut image =
                    self.storage_image(file, node, self.read(place.slot), storage, storage)?;
                if image.len() < total {
                    return Err(self.error(file, node, NOT_CONSTANT));
                }
                image.fill(0, total, byte);
                self.decode(storage, &image, 0, 0).map_err(layout)?
            }
            None if count == 1 => {
                let mut image = Image::new(size, self.cx.platform());
                image.fill(0, size, byte);
                self.decode(access, &image, 0, 0).map_err(layout)?
            }
            None => return Err(self.error(file, node, NOT_CONSTANT)),
        };
        self.store(file, node, place.slot, value, 0)?;
        Ok(Value::Unit)
    }
}

impl Eval<'_, '_> {
    /// Whether `value` holds a pointer into the machine's storage, in
    /// itself or in the cells at or above `mark` it reaches (those an
    /// evaluation made; each visited once).
    pub(super) fn holds_pointer(&self, value: Value, mark: u32) -> bool {
        let mut seen = crate::names::FxMap::default();
        let mut stack = vec![value];
        while let Some(value) = stack.pop() {
            let (first, len) = match value {
                Value::Mut(p) if !p.readonly => return true,
                Value::Mut(_) => continue,
                Value::Tuple(first, len) | Value::Array(first, len) => (first, len),
                Value::Adt(variant, first) => {
                    (first, self.cx.out.records.variants[variant as usize].count)
                }
                Value::Repeat(at, _) | Value::Ref(at) | Value::Union(_, _, at) if at != NONE => {
                    (at, 1)
                }
                _ => continue,
            };
            if first < mark || seen.insert(first, ()).is_some() {
                continue;
            }
            stack.extend((first..first + len).map(|at| self.get(at)));
        }
        false
    }
}
