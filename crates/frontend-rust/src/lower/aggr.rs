//! Aggregate lowering: object slots, projections, transfers and the
//! private aggregate calling convention.
//!
//! A positive-sized tuple, array, struct or enum value lives in an
//! `obj<SIZExALIGN>` slot: constructors, calls and by-value reads each
//! produce fresh storage, and a store transfers the value's slot to its
//! destination with `copyobj`. A projection is formed at its `project`
//! statement: a field at a nonzero offset indexes its base's address, an
//! element checks its index against the canonical length before indexing
//! by `index * stride`. Addresses are materialized lazily, so a field at
//! offset zero of a slot is the slot itself. Each address carries the
//! alignment it is known to have (packed fields lower it), and a transfer
//! claims only the smaller of its addresses' alignments. Zero-sized values
//! have no storage; a zero-sized local whose address is needed gets a
//! slot of its alignment on first use.

use super::direct::FIRST_PARAM_SLOT;
use super::func::Frame;
use super::{LResult, Lower, Native, UNSUPPORTED};
use crate::bodies::{Place, ProjKind};
use crate::lowered::{BinOp, Inst, MEMMOVE, Operand, Pred, SYM_MEMORY, Ty};
use crate::names::NONE;
use crate::types::layout::{GENERIC, NULL_CARRIER};
use crate::types::ty::{self, TyId, TyKind};

/// The least size of an object that is copied by a call of the library.
const LIBRARY_COPY: u64 = 512;

/// How values of a type are represented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repr {
    Zero,
    Scalar(Ty),
    /// An object; `abi` is the scalar that passes one: a field-less enum
    /// with an integer representation, a pointer niche's pointer, and in
    /// a whole graph any small aggregate ([`super::compact`]).
    Obj {
        size: u64,
        align: u32,
        abi: Option<Ty>,
    },
}

impl Repr {
    /// The physical parameter or result type: a pointer for objects
    /// passed by address.
    pub fn abi(self) -> Option<Ty> {
        match self {
            Repr::Zero => None,
            Repr::Scalar(ty) => Some(ty),
            Repr::Obj { abi, .. } => Some(abi.unwrap_or(Ty::Ptr)),
        }
    }

    /// Whether an aggregate result travels through a hidden first pointer.
    pub fn out_pointer(self) -> bool {
        matches!(self, Repr::Obj { abi: None, .. })
    }
}

/// A place's address: a slot, a computed pointer, or a zero-sized local
/// that has no slot yet.
#[derive(Clone, Copy, Debug)]
pub enum Addr {
    None,
    Slot(u32),
    Ptr(Operand),
    /// A zero-sized local; its slot is allocated when an address is needed.
    Local(u32),
    /// The referent of the pointer held in a slot, loaded again at each
    /// use (guard views).
    Deref(u32),
    /// Read-only data global `@rg.data.N` (a static).
    Global(u32),
    /// A zero-sized array or slice element, an index into
    /// [`super::func::Scratch::elements`]: its address is formed only when
    /// one is needed (a borrow), as the reference does; a read or write of
    /// the element forms none (`integration/bounds-zst`).
    Element(u32),
    /// A zero-sized field at a nonzero offset that the body never
    /// borrows, an index into [`super::func::Scratch::fields`] (its base
    /// and offset): a read of it forms no address, as the reference's
    /// (`let (n, marker) = t;` with `marker: ()`,
    /// `projection-casts/tuple-input`); a borrowed one's is formed at
    /// its projection (a captured zero-sized closure called through the
    /// environment, `match-captures/native-order`).
    Field(u32),
}

/// An address and the alignment it is known to have.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub addr: Addr,
    pub align: u32,
}

/// The alignment of `offset` bytes past an address aligned to `align`.
pub(super) fn align_at(align: u32, offset: u64) -> u32 {
    if offset == 0 {
        align
    } else {
        align.min(1u32 << offset.trailing_zeros().min(31))
    }
}

impl Lower<'_> {
    /// The representation of `t`, every object by its address but those a
    /// scalar stands for in the taught convention ([`Lower::repr`] adds a
    /// whole graph's), or `None` outside the profile. A type no instance
    /// decided, or a generated body's whose frame none planned, has no
    /// size to give.
    pub(super) fn plain_repr(&self, t: TyId) -> Option<Repr> {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        if !layout.is_sized()
            || layout.flags & GENERIC != 0
            || types.generated(t).is_some() && layouts.frame(types, t).is_none()
        {
            return None;
        }
        match self.native_of(t) {
            Native::Scalar(ty) => return Some(Repr::Scalar(ty)),
            Native::Zero => return Some(Repr::Zero),
            Native::Other => {}
        }
        if layout.size == 0 {
            return Some(Repr::Zero);
        }
        match self.typed.types.kind(t) {
            TyKind::Tuple(_) | TyKind::Array { .. } => {}
            TyKind::Adt { .. } => {}
            // A wide float (`f16`, `f128`): a bit object.
            TyKind::Prim(_) if super::wide_float_ty(t).is_some() => {}
            // A closure's environment.
            TyKind::Closure { .. } => {}
            // A slice or `str` reference (or raw pointer): the
            // pointer/length object (thin ones are scalars above).
            TyKind::Reference { .. } | TyKind::Pointer { .. } => {}
            _ => return None,
        }
        // A pointer niche at offset zero passes as that pointer.
        if layout.flags & NULL_CARRIER != 0 {
            let pointer = layout.size == self.word_size()
                && layout.tag_offset == 0
                && super::native(&self.typed.types, layout.tag) == Native::Scalar(Ty::Ptr);
            return Some(Repr::Obj {
                size: layout.size,
                align: layout.align,
                abi: pointer.then_some(Ty::Ptr),
            });
        }
        let adts = &self.typed.adts;
        // Under the source model a transparent aggregate over a non-null
        // scalar (a reference, `NonNull`, `NonZero`) passes as that
        // scalar, as the reference passes it (core's `fmt::rt::Argument`
        // calls a `fn(&T)` as a `fn(NonNull<()>)`; a wrapper of `u8`,
        // `bool` or a raw pointer stays an object,
        // `derived-sizing-transport`).
        if self.typed.layouts.source
            && self
                .typed
                .layouts
                .niches
                .get(&t)
                .is_some_and(|n| n.kind == crate::types::niche::NicheKind::NonZero)
            && let Some(field) = self.transparent_field(t)
            && let Some(Repr::Scalar(abi) | Repr::Obj { abi: Some(abi), .. }) =
                self.plain_repr(field)
            && self.typed.layouts.get(field).size == layout.size
        {
            return Some(Repr::Obj {
                size: layout.size,
                align: layout.align,
                abi: Some(abi),
            });
        }
        let abi = adts.of_ty(&self.typed.types, t).and_then(|adt| {
            let a = &adts.adts[adt as usize];
            let fieldless =
                (a.first..a.first + a.count).all(|v| adts.variants[v as usize].count == 0);
            // An explicit integer representation passes the tag itself;
            // a default-representation enum is an object like any other
            // (`tag-i8`/`tag-fieldless`, `large-tags` and
            // `unit-variants`).
            (a.is_enum && a.repr.int.is_some() && layout.tag != NONE && fieldless)
                .then(|| super::native(&self.typed.types, layout.tag))
                .and_then(|native| match native {
                    Native::Scalar(ty) => Some(ty),
                    _ => None,
                })
        });
        Some(Repr::Obj {
            size: layout.size,
            align: layout.align,
            abi,
        })
    }

    /// The non-trivial field type of transparent struct or union `t`.
    pub(super) fn transparent_field(&self, t: TyId) -> Option<TyId> {
        let adts = &self.typed.adts;
        let a = &adts.adts[adts.of_ty(&self.typed.types, t)? as usize];
        if !a.repr.transparent || a.is_enum {
            return None;
        }
        let mut fields = adts.variant_fields(a.first).iter().filter(|f| {
            let l = self.typed.layouts.get(f.ty);
            l.size != 0 || l.align > 1
        });
        let field = fields.next()?;
        fields.next().is_none().then_some(field.ty)
    }

    pub(super) fn repr_at(&self, frame: Frame, t: TyId, node: u32) -> LResult<Repr> {
        self.repr(t)
            .ok_or_else(|| self.error(frame, node, UNSUPPORTED))
    }

    pub(super) fn slot_addr(&mut self, slot: u32) -> Operand {
        if let Some(param) = self.slot_param(slot) {
            return param;
        }
        let dst = self.temp();
        self.emit(Inst::SlotAddr { dst, slot });
        Operand::Temp(dst)
    }

    /// Slot `slot` as an end of a `copyobj`: in an object build the slot
    /// itself, whose address a copy does not take.
    pub(super) fn copy_slot(&mut self, slot: u32) -> Operand {
        match self.rich_lowering() && slot < FIRST_PARAM_SLOT {
            true => Operand::Slot(slot),
            false => self.slot_addr(slot),
        }
    }

    /// The address `at` as an end of a `copyobj` ([`Lower::copy_slot`]).
    pub(super) fn copy_end(&mut self, frame: Frame, at: At) -> Operand {
        match at.addr {
            Addr::Slot(slot) => self.copy_slot(slot),
            Addr::Global(data) if self.rich_lowering() => Operand::Data(data),
            _ => self.ptr(frame, at),
        }
    }

    /// The pointer operand of an address, materializing a slot's address
    /// and a zero-sized local's slot.
    pub(super) fn ptr(&mut self, frame: Frame, at: At) -> Operand {
        match at.addr {
            Addr::Slot(slot) => self.slot_addr(slot),
            Addr::Ptr(p) => p,
            Addr::Local(local) => {
                let slot = self.local_slot(frame, local);
                self.slot_addr(slot)
            }
            Addr::None => {
                let slot = self.obj_slot(u64::from(at.align), at.align);
                self.slot_addr(slot)
            }
            Addr::Deref(slot) => self.load(Ty::Ptr, slot),
            Addr::Global(data) => {
                let dst = self.temp();
                self.emit(Inst::DataAddr { dst, data });
                Operand::Temp(dst)
            }
            Addr::Element(at) => {
                let (base, index) = self.f.elements[at as usize];
                let offset = self.bin(BinOp::Mul, self.word, index, Operand::Int(0));
                let base = self.ptr(frame, base);
                let dst = self.temp();
                self.emit(Inst::Index { dst, base, offset });
                Operand::Temp(dst)
            }
            Addr::Field(at) => {
                let (base, offset) = self.f.fields[at as usize];
                let base = self.ptr(frame, base);
                let dst = self.temp();
                let offset = self.p.int(u128::from(offset));
                self.emit(Inst::Index { dst, base, offset });
                Operand::Temp(dst)
            }
        }
    }

    /// The slot of a zero-sized local, allocated on first use.
    fn local_slot(&mut self, frame: Frame, local: u32) -> u32 {
        let slot = self.f.local_slots[local as usize];
        if slot != NONE {
            return slot;
        }
        let ty = self.b.locals[frame.locals + local as usize].ty;
        let align = self.typed.layouts.get(ty).align;
        let slot = self.obj_slot(u64::from(align), align);
        self.f.local_slots[local as usize] = slot;
        slot
    }

    /// The address of a place.
    pub(super) fn place_at(&mut self, frame: Frame, place: Place, node: u32) -> LResult<At> {
        let (addr, ty) = match place {
            Place::Local(local) => {
                let ty = self.b.locals[frame.locals + local as usize].ty;
                let slot = self.f.local_slots[local as usize];
                (
                    if slot == NONE {
                        Addr::Local(local)
                    } else {
                        Addr::Slot(slot)
                    },
                    ty,
                )
            }
            Place::Temporary(v) => {
                let ty = self.b.values[frame.values + v as usize].ty;
                let slot = self.f.val_slots[v as usize];
                (
                    if slot == NONE {
                        Addr::None
                    } else {
                        Addr::Slot(slot)
                    },
                    ty,
                )
            }
            // A guard view's dereference has no `project` statement: it
            // is formed at each use (it loads nothing until then).
            Place::Projection(p) if self.b.is_view_deref(frame.locals, frame.projections, p) => {
                self.project(frame, p, node)?;
                return Ok(self.f.proj_addrs[p as usize]);
            }
            Place::Projection(p) => return Ok(self.f.proj_addrs[p as usize]),
            // A static is addressed in place.
            Place::Static(def) => {
                let ty = self.static_ty(def);
                if ty == NONE {
                    return Err(self.error(frame, node, UNSUPPORTED));
                }
                // A foreign static takes its linker name here.
                if self.k.foreign.contains_key(&def) {
                    self.link_foreign_static(def)
                        .map_err(|message| self.error(frame, node, message))?;
                }
                (Addr::Global(self.def_global(def)?), ty)
            }
        };
        Ok(At {
            addr,
            align: self.typed.layouts.get(ty).align,
        })
    }

    /// Whether the next projection is the range index of `id`.
    fn range_base(&self, frame: Frame, id: u32) -> bool {
        let next = self.b.projections.get(frame.projections + id as usize + 1);
        next.is_some_and(|p| {
            matches!(p.kind, ProjKind::Range { .. }) && p.base == Place::Projection(id)
        })
    }

    /// Projection `id`'s subslice of the array at `base` with element
    /// type and length `array`, less `cuts` (prefix, suffix) elements:
    /// the address at the prefix's offset, its length the array's less
    /// both cuts (an array's constant range index).
    fn array_subslice(
        &mut self,
        frame: Frame,
        id: u32,
        base: At,
        (elem, len): (TyId, u64),
        (prefix, suffix): (u32, u32),
    ) -> At {
        let size = self.typed.layouts.get(elem).size;
        let len = self.p.int(u128::from(len));
        let cut = self.p.int(u128::from(prefix) + u128::from(suffix));
        let rest = self.bin(BinOp::Sub, self.word, len, cut);
        self.f.proj_meta[id as usize] = super::wide::Meta::Len(rest);
        let base = self.loaded(frame, base);
        let offset = u64::from(prefix) * size;
        let align = align_at(base.align, offset);
        if offset == 0 {
            return At { align, ..base };
        }
        let p = self.ptr(frame, base);
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst,
            base: p,
            offset,
        });
        At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align,
        }
    }

    /// Forms projection `id` of the current body.
    pub(super) fn project(&mut self, frame: Frame, id: u32, node: u32) -> LResult<()> {
        let proj = self.b.projections[frame.projections + id as usize];
        let base_ty = self.place_ty(frame, proj.base);
        let promoted = match proj.base {
            Place::Temporary(t) => self.promoted_base(frame, (t, node))?,
            _ => None,
        };
        let base = match promoted {
            Some(at) => at,
            None => self.place_at(frame, proj.base, node)?,
        };
        let at = match proj.kind {
            ProjKind::Deref { .. } => {
                let layout = self.typed.layouts.get(proj.ty);
                // A slice referent aligns as its element (the reference's
                // `copyobj 16x8` of `s[i]`; core's `[MaybeUninit<Part>]`).
                let align = match self.typed.types.kind(proj.ty) {
                    TyKind::Slice(elem) => self.typed.layouts.get(elem).align,
                    _ => layout.align,
                };
                let view = match proj.base {
                    Place::Local(l) => {
                        self.b.locals[frame.locals + l as usize].role == crate::bodies::Role::View
                    }
                    _ => false,
                };
                // A wide reference's length is loaded after its pointer
                // (a guard view's pointer is loaded once here); a guard
                // view's own dereference is the viewed reference. alloc's
                // `Box` holds its pointer first (`Unique`'s `NonNull`,
                // wide for an unsized pointee).
                let boxed = self.box_pointee(base_ty);
                if boxed.is_some() && self.typed.layouts.offset(base_ty, 0) != 0 {
                    return Err(self.error(frame, node, UNSUPPORTED));
                }
                let wide = (self.is_wide(base_ty)
                    || boxed.is_some_and(|t| !self.typed.types.is_thin(t)))
                    && !view;
                let base = if wide { self.loaded(frame, base) } else { base };
                let at = match base.addr {
                    // A guard view of a zero-sized place has no address;
                    // a reference to one is still a pointer.
                    _ if layout.size == 0 && view => At {
                        addr: Addr::None,
                        align,
                    },
                    // A guard view's pointer is loaded at each use.
                    Addr::Slot(slot) if view => At {
                        addr: Addr::Deref(slot),
                        align,
                    },
                    // A reference is loaded when its referent is
                    // projected; a read reference temporary, or a range
                    // index's borrow of its base, is the pointer itself,
                    // another (a call's result) is first stored in a
                    // pointer slot of its own.
                    Addr::None
                        if let Place::Temporary(t) = proj.base
                            && let Some(operand) = self.f.vals[t as usize]
                            && (self.reached_directly(frame, id, t)
                                || self.range_base(frame, id)) =>
                    {
                        At {
                            addr: Addr::Ptr(operand),
                            align,
                        }
                    }
                    Addr::None
                        if let Place::Temporary(t) = proj.base
                            && let Some(operand) = self.f.vals[t as usize] =>
                    {
                        let mut slot = self.f.val_slots[t as usize];
                        if slot == NONE {
                            slot = self.slot(Ty::Ptr);
                            self.f.val_slots[t as usize] = slot;
                        }
                        self.emit(Inst::Store {
                            ty: Ty::Ptr,
                            value: operand,
                            slot,
                        });
                        At {
                            addr: Addr::Ptr(self.load(Ty::Ptr, slot)),
                            align,
                        }
                    }
                    Addr::Slot(slot) => At {
                        addr: Addr::Ptr(self.load(Ty::Ptr, slot)),
                        align,
                    },
                    _ => {
                        let p = self.load_at(frame, Ty::Ptr, base);
                        At {
                            addr: Addr::Ptr(p),
                            align,
                        }
                    }
                };
                if wide {
                    self.deref_len(frame, id, base, proj.ty);
                }
                at
            }
            ProjKind::Element(_) | ProjKind::FromEnd { .. } | ProjKind::Subslice { .. }
                if matches!(self.typed.types.kind(base_ty), TyKind::Slice(_)) =>
            {
                let base = self.loaded(frame, base);
                self.slice_select(frame, (id, proj.kind, proj.base), base, node)?
            }
            // An array's constant range index: the subslice at the
            // prefix's offset, its length the array's less both cuts.
            ProjKind::Subslice { prefix, suffix }
                if let TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                } = self.typed.types.kind(base_ty) =>
            {
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                self.array_subslice(frame, id, base, (elem, len), (prefix, suffix))
            }
            ProjKind::FromEnd { .. } | ProjKind::Subslice { .. } => {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            ProjKind::Field(ordinal) => {
                let offset = self.typed.layouts.offset(base_ty, ordinal);
                let align = align_at(base.align, offset);
                // The unsized tail field of an unsized struct place has
                // the place's length (struct unsizing).
                if let Place::Projection(p) = proj.base
                    && !self.typed.layouts.get(proj.ty).is_sized()
                {
                    self.f.proj_meta[id as usize] = self.f.proj_meta[p as usize];
                }
                // A field of a referent loads the pointer once here.
                let base = self.loaded(frame, base);
                // An object-tailed field aligns by its vtable.
                if let super::wide::Meta::Len(table) = self.f.proj_meta[id as usize]
                    && let Some(at) =
                        self.object_field(frame, base, (base_ty, ordinal, proj.ty), table)
                {
                    at
                } else if offset == 0 {
                    At { align, ..base }
                } else if self.typed.layouts.get(proj.ty).size == 0
                    && self.typed.layouts.get(proj.ty).is_sized()
                    && !self.f.borrowed_projs[id as usize]
                {
                    self.f.fields.push((base, offset));
                    At {
                        addr: Addr::Field(self.f.fields.len() as u32 - 1),
                        align,
                    }
                } else {
                    let p = self.ptr(frame, base);
                    let dst = self.temp();
                    let offset = self.p.int(u128::from(offset));
                    self.emit(Inst::Index {
                        dst,
                        base: p,
                        offset,
                    });
                    At {
                        addr: Addr::Ptr(Operand::Temp(dst)),
                        align,
                    }
                }
            }
            ProjKind::Element(index) => {
                let TyKind::Array { elem, .. } = self.typed.types.kind(base_ty) else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                let base = self.loaded(frame, base);
                let stride = self.typed.layouts.get(elem).size;
                let offset = u64::from(index) * stride;
                let align = align_at(base.align, offset);
                if offset == 0 || self.typed.layouts.get(proj.ty).size == 0 {
                    At { align, ..base }
                } else {
                    let p = self.ptr(frame, base);
                    let dst = self.temp();
                    let offset = self.p.int(u128::from(offset));
                    self.emit(Inst::Index {
                        dst,
                        base: p,
                        offset,
                    });
                    At {
                        addr: Addr::Ptr(Operand::Temp(dst)),
                        align,
                    }
                }
            }
            ProjKind::Range { start, end } => {
                let base = self.loaded(frame, base);
                let bounds = (start, end);
                self.range_select(frame, (id, bounds, proj.base), base, node)?
            }
            ProjKind::Index(value) => {
                let base = self.loaded(frame, base);
                let index = self.operand(frame, value, node)?;
                // An array's bound is its length; a slice's is loaded
                // from its reference.
                let bound = match self.typed.types.kind(base_ty) {
                    TyKind::Array { len_lo, len_hi, .. } => {
                        let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                        self.p.int(u128::from(len))
                    }
                    TyKind::Slice(_) => self.place_len(frame, proj.base, node)?,
                    _ => return Err(self.error(frame, node, UNSUPPORTED)),
                };
                let out = self.cmp(Pred::Uge, self.word, index, bound);
                self.guard(out, super::runtime::Check::Bounds(index, bound));
                let elem = self.typed.layouts.get(proj.ty);
                // A zero-sized element sits at its array's or slice's own
                // address (every element of `[Z; 2]` has one address),
                // formed at its projection if the body borrows it or a
                // part of it and otherwise when needed.
                if elem.size == 0 {
                    self.f.elements.push((base, index));
                    let at = At {
                        addr: Addr::Element(self.f.elements.len() as u32 - 1),
                        align: elem.align,
                    };
                    if self.f.borrowed_projs[id as usize] {
                        At {
                            addr: Addr::Ptr(self.ptr(frame, at)),
                            ..at
                        }
                    } else {
                        at
                    }
                } else {
                    let offset = self.scaled(index, elem.size);
                    // An empty array behind a pointer is indexed in a fresh
                    // aligned slot (`operands/nominal-array-index-panic`).
                    let array = self.typed.layouts.get(base_ty);
                    let is_array = matches!(self.typed.types.kind(base_ty), TyKind::Array { .. });
                    let base = match base.addr {
                        Addr::Ptr(_) if is_array && array.size == 0 => At {
                            addr: Addr::None,
                            align: array.align,
                        },
                        _ => base,
                    };
                    let p = self.ptr(frame, base);
                    At {
                        addr: Addr::Ptr(self.inside(p, offset)),
                        align: base.align.min(elem.align),
                    }
                }
            }
        };
        self.f.proj_addrs[id as usize] = at;
        Ok(())
    }

    /// `at` with a referent's pointer loaded.
    fn loaded(&mut self, frame: Frame, at: At) -> At {
        match at.addr {
            Addr::Deref(_) => At {
                addr: Addr::Ptr(self.ptr(frame, at)),
                align: at.align,
            },
            _ => at,
        }
    }

    pub(super) fn place_type(&self, frame: Frame, place: Place) -> TyId {
        self.place_ty(frame, place)
    }

    pub(super) fn place_ty(&self, frame: Frame, place: Place) -> TyId {
        match place {
            Place::Local(local) => self.b.locals[frame.locals + local as usize].ty,
            Place::Temporary(v) => self.b.values[frame.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[frame.projections + p as usize].ty,
            Place::Static(def) => self.static_ty(def),
        }
    }

    /// `copyobj` of a value of `t` between two addresses.
    pub(super) fn transfer(
        &mut self,
        t: TyId,
        src: Operand,
        src_align: u32,
        dst: Operand,
        dst_align: u32,
    ) {
        let layout = self.typed.layouts.get(t);
        let align = layout.align.min(src_align).min(dst_align);
        let obj = self.p.objs.len() as u32;
        self.p.objs.push((layout.size, align));
        self.emit(Inst::CopyObj { obj, src, dst });
    }

    /// Reads the value of `t` at `at`: a scalar load, or a snapshot into
    /// slot `home`, or a fresh one. Returns the operand or the slot.
    pub(super) fn read_into(
        &mut self,
        frame: Frame,
        t: TyId,
        at: At,
        home: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        Ok(match self.repr_at(frame, t, node)? {
            Repr::Zero => (None, NONE),
            Repr::Scalar(ty) => (Some(self.load_at(frame, ty, at)), NONE),
            // The caller's object holds what it returns.
            Repr::Obj { .. } if home != NONE && matches!(at.addr, Addr::Slot(s) if s == home) => {
                (None, home)
            }
            Repr::Obj { size, align, .. } => {
                let fresh = match home {
                    NONE => self.obj_slot(size, align),
                    home => home,
                };
                // Where the slot only takes the object on to another place,
                // the optimizer moves it there directly. The two places can
                // overlap, so it needs this function.
                if size >= LIBRARY_COPY && !matches!(at.addr, Addr::Slot(_)) {
                    self.demand_memory(SYM_MEMORY + MEMMOVE as u32);
                }
                let src = self.copy_end(frame, at);
                let dst = self.copy_slot(fresh);
                self.transfer(t, src, at.align, dst, align);
                (None, fresh)
            }
        })
    }

    pub(super) fn load_at(&mut self, frame: Frame, ty: Ty, at: At) -> Operand {
        match at.addr {
            Addr::Slot(slot) => self.load(ty, slot),
            Addr::Global(data) => {
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty,
                    ptr: Operand::Data(data),
                });
                Operand::Temp(dst)
            }
            _ => {
                let ptr = self.ptr(frame, at);
                let dst = self.temp();
                self.emit(Inst::LoadPtr { dst, ty, ptr });
                Operand::Temp(dst)
            }
        }
    }

    pub(super) fn store_scalar_at(&mut self, frame: Frame, ty: Ty, value: Operand, at: At) {
        match at.addr {
            Addr::Slot(slot) => self.emit(Inst::Store { ty, value, slot }),
            // A mutable static's global is stored as it is loaded.
            Addr::Global(data) => self.emit(Inst::StorePtr {
                ty,
                value,
                ptr: Operand::Data(data),
            }),
            _ => {
                let ptr = self.ptr(frame, at);
                self.emit(Inst::StorePtr { ty, value, ptr });
            }
        }
    }

    /// Stores body value `value` of type `t` at `at`. An object's
    /// destination pointer is computed before its source address unless
    /// the destination is a slot.
    pub(super) fn store_value(
        &mut self,
        frame: Frame,
        t: TyId,
        value: u32,
        at: At,
        node: u32,
    ) -> LResult<()> {
        match self.repr_at(frame, t, node)? {
            Repr::Zero => {}
            Repr::Scalar(ty) => {
                let operand = self.operand(frame, value, node)?;
                self.store_scalar_at(frame, ty, operand, at);
            }
            Repr::Obj { .. } if let Some(value) = self.in_register(value) => {
                self.store_held(frame, t, value, at);
            }
            Repr::Obj { .. } if self.late(value) => self.store_late(frame, t, value, at, node)?,
            Repr::Obj { align, .. } => {
                let slot = self.f.val_slots[value as usize];
                if slot == NONE {
                    return Err(self.error(frame, node, UNSUPPORTED));
                }
                // It was made there ([`super::direct`]).
                if let Addr::Slot(home) = at.addr
                    && home == slot
                {
                    return Ok(());
                }
                // A slot or static destination is addressed after the
                // source (the reference: `X = P(3, 4)` for `static mut X`).
                let dst_first = !matches!(at.addr, Addr::Slot(_) | Addr::Global(_));
                let dst = if dst_first {
                    Some(self.ptr(frame, at))
                } else {
                    None
                };
                let src = self.copy_slot(slot);
                let dst = match dst {
                    Some(dst) => dst,
                    None => self.copy_end(frame, at),
                };
                self.transfer(t, src, align, dst, at.align);
            }
        }
        Ok(())
    }

    /// The address of byte `offset` of slot `slot` aligned to `align`.
    pub(super) fn slot_field(&mut self, slot: u32, align: u32, offset: u64) -> At {
        if offset == 0 {
            return At {
                addr: Addr::Slot(slot),
                align,
            };
        }
        let base = self.slot_addr(slot);
        let dst = self.temp();
        let off = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst,
            base,
            offset: off,
        });
        At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align: align_at(align, offset),
        }
    }

    /// Constructs a value of `t` in a fresh slot: the tag of `variant`
    /// first, then each operand at its field offset in declaration order.
    pub(super) fn construct(
        &mut self,
        frame: Frame,
        t: TyId,
        variant: u32,
        operands: &[u32],
        node: u32,
    ) -> LResult<u32> {
        let Repr::Obj { size, align, .. } = self.repr_at(frame, t, node)? else {
            return Ok(NONE);
        };
        let slot = self.obj_slot(size, align);
        self.construct_in(frame, (t, variant), operands, slot, node)
    }

    /// Constructs a value of `t` in slot `slot`, as [`Lower::construct`].
    pub(super) fn construct_in(
        &mut self,
        frame: Frame,
        (t, variant): (TyId, u32),
        operands: &[u32],
        slot: u32,
        node: u32,
    ) -> LResult<u32> {
        let align = self.typed.layouts.get(t).align;
        let at = At {
            addr: Addr::Slot(slot),
            align,
        };
        self.construct_at(frame, (t, variant), operands, at, node)?;
        self.fresh_state(t, slot, align);
        Ok(slot)
    }

    /// Constructs a value of `t` at `to`, which no operand reads.
    pub(super) fn construct_at(
        &mut self,
        frame: Frame,
        (t, variant): (TyId, u32),
        operands: &[u32],
        to: At,
        node: u32,
    ) -> LResult<()> {
        let layout = *self.typed.layouts.get(t);
        let mut first = 0;
        // Where the payload of an enum whose other variant is null is a
        // pointer ([`super::facts`]).
        let mut pointer = NONE;
        if variant != NONE {
            let adts = &self.typed.adts;
            let v = adts.variants[variant as usize];
            first = v.first - adts.variants[adts.adts[v.adt as usize].first as usize].first;
            if layout.flags & NULL_CARRIER != 0 {
                // A variant but the payload's is its niche value; the
                // payload's field holds the niche.
                let carrier = self.typed.layouts.carrier(t);
                if let Some(value) = carrier.and_then(|c| c.value(adts.variant_index(variant))) {
                    let Native::Scalar(tag) = super::native(&self.typed.types, layout.tag) else {
                        return Err(self.error(frame, node, UNSUPPORTED));
                    };
                    let value = self.niche_operand(tag, value);
                    let at = self.offset_at(frame, to, u64::from(layout.tag_offset));
                    self.store_scalar_at(frame, tag, value, at);
                } else if self.rich_lowering()
                    && carrier.is_some_and(|c| !c.is_sole() && c.start == 0)
                {
                    pointer = layout.tag_offset;
                }
            } else if layout.tag != NONE {
                let Native::Scalar(tag) = super::native(&self.typed.types, layout.tag) else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                let bits =
                    adts.discrs[variant as usize] & (u128::MAX >> (128 - tag.bits(self.platform)));
                let value = self.p.int(bits);
                let at = self.offset_at(frame, to, u64::from(layout.tag_offset));
                self.store_scalar_at(frame, tag, value, at);
            }
        }
        let stride = match self.typed.types.kind(t) {
            TyKind::Array { elem, .. } => Some(self.typed.layouts.get(elem).size),
            _ => None,
        };
        for (at, &operand) in operands.iter().enumerate() {
            let ft = self.b.values[frame.values + operand as usize].ty;
            let offset = match stride {
                Some(stride) => stride * at as u64,
                None => self.typed.layouts.offset(t, first + at as u32),
            };
            if self.typed.layouts.get(ft).size == 0 {
                // A zero-sized field's address is formed; nothing is stored.
                self.offset_at(frame, to, offset);
                continue;
            }
            let dst_needed = self.repr_at(frame, ft, node)?;
            if let Repr::Scalar(ty) = dst_needed {
                // A scalar operand is ready before its destination.
                let mut value = self.operand(frame, operand, node)?;
                if ty == Ty::Ptr && offset == u64::from(pointer) && self.points(ft, 0) {
                    value = self.not_null(value);
                }
                let dst = self.offset_at(frame, to, offset);
                self.store_scalar_at(frame, ty, value, dst);
            } else {
                let dst = self.offset_at(frame, to, offset);
                self.store_value(frame, ft, operand, dst, node)?;
                if pointer != NONE
                    && let Some(within) = u64::from(pointer).checked_sub(offset)
                    && within < self.typed.layouts.get(ft).size
                    && self.points(ft, within)
                {
                    let base = self.ptr(frame, to);
                    let at = self.offset_ptr(base, u64::from(pointer));
                    let value = self.load_ptr(Ty::Ptr, at);
                    let value = self.not_null(value);
                    self.emit(Inst::StorePtr {
                        ty: Ty::Ptr,
                        value,
                        ptr: at,
                    });
                }
            }
        }
        Ok(())
    }

    /// An array whose every element is `value`: no storage at length zero,
    /// one transfer at length one, else a counted loop.
    pub(super) fn repeat(
        &mut self,
        frame: Frame,
        t: TyId,
        value: u32,
        home: u32,
        node: u32,
    ) -> LResult<u32> {
        let TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } = self.typed.types.kind(t)
        else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let len = u64::from(len_lo) | u64::from(len_hi) << 32;
        let stride = self.typed.layouts.get(elem).size;
        if len == 0 || stride == 0 {
            return Ok(NONE);
        }
        if len == 1 {
            return self.construct(frame, t, NONE, &[value], node);
        }
        let Repr::Obj { size, align, .. } = self.repr_at(frame, t, node)? else {
            return Ok(NONE);
        };
        let slot = match home {
            NONE => self.obj_slot(size, align),
            home => home,
        };
        let counter = self.slot(self.word);
        self.emit(Inst::Store {
            ty: self.word,
            value: Operand::Int(0),
            slot: counter,
        });
        let (header, body, exit) = (self.label(), self.label(), self.label());
        self.terminate(crate::lowered::Term::Jump(header));
        self.start(header);
        let c = self.load(self.word, counter);
        let bound = self.p.int(u128::from(len));
        let more = self.cmp(Pred::Ult, self.word, c, bound);
        self.terminate(crate::lowered::Term::Branch {
            cond: more,
            then: body,
            els: exit,
        });
        self.start(body);
        let step = self.p.int(u128::from(stride));
        let offset = self.bin(BinOp::Mul, self.word, c, step);
        let base = self.slot_addr(slot);
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        let at = At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align: align_at(align, stride),
        };
        self.store_value(frame, elem, value, at, node)?;
        let next = self.bin(BinOp::Add, self.word, c, Operand::Int(1));
        self.emit(Inst::Store {
            ty: self.word,
            value: next,
            slot: counter,
        });
        self.terminate(crate::lowered::Term::Jump(header));
        self.start(exit);
        Ok(slot)
    }

    /// Whether the enum at `place` is `variant`: its tag, read at the
    /// layout's tag offset, compared with the variant's discriminant bits.
    pub(super) fn is_variant(
        &mut self,
        frame: Frame,
        variant: u32,
        place: Place,
        node: u32,
    ) -> LResult<Operand> {
        let t = self.place_ty(frame, place);
        if let Some(only) = self.sole_variant(t) {
            return Ok(Operand::Int(u32::from(only == variant)));
        }
        let layout = *self.typed.layouts.get(t);
        let Native::Scalar(tag) = super::native(&self.typed.types, layout.tag) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let at = self.place_at(frame, place, node)?;
        let at = self.offset_at(frame, at, u64::from(layout.tag_offset));
        let raw = self.load_at(frame, tag, at);
        Ok(self.variant_test(t, variant, tag, raw))
    }

    /// The one variant values of enum type `t` have, when nothing tells
    /// it from the others.
    pub(super) fn sole_variant(&self, t: TyId) -> Option<u32> {
        let carrier = (self.typed.layouts.carrier(t)).filter(|c| c.is_sole())?;
        let adts = &self.typed.adts;
        let adt = adts.of_ty(&self.typed.types, t)?;
        Some(adts.adts[adt as usize].first + carrier.payload)
    }

    /// Whether tag `raw` (of LowIR type `tag`) of enum type `t` is
    /// `variant`'s: a niche-encoded enum's variant is its value, the
    /// payload's any value but the others', and any other enum's variant
    /// its discriminant's bits.
    pub(super) fn variant_test(&mut self, t: TyId, variant: u32, tag: Ty, raw: Operand) -> Operand {
        if let Some(only) = self.sole_variant(t) {
            return Operand::Int(u32::from(only == variant));
        }
        if self.typed.layouts.get(t).flags & NULL_CARRIER != 0
            && let Some(carrier) = self.typed.layouts.carrier(t)
        {
            let index = self.typed.adts.variant_index(variant);
            let (pred, value) = match carrier.value(index) {
                Some(value) => (Pred::Eq, value),
                None if carrier.others == 1 => (Pred::Ne, carrier.start),
                None => {
                    let at = self.niche_index(tag, raw, carrier.start);
                    let others = self.p.int(u128::from(carrier.others));
                    return self.cmp(Pred::Uge, tag, at, others);
                }
            };
            let value = self.niche_operand(tag, value);
            return self.cmp(pred, tag, raw, value);
        }
        let bits = self.typed.adts.discrs[variant as usize]
            & (u128::MAX >> (128 - tag.bits(self.platform)));
        let expected = self.p.int(bits);
        self.cmp(Pred::Eq, tag, raw, expected)
    }

    /// How far niche `raw` of integer type `tag` is past value `start`,
    /// wrapping: less than the count of an enum's niche values for them
    /// alone.
    pub(super) fn niche_index(&mut self, tag: Ty, raw: Operand, start: u128) -> Operand {
        if start == 0 {
            return raw;
        }
        let start = self.p.int(start);
        self.bin(BinOp::Sub, tag, raw, start)
    }

    /// Niche value `value` as an operand of LowIR type `tag` (a pointer's
    /// zero is null).
    pub(super) fn niche_operand(&mut self, tag: Ty, value: u128) -> Operand {
        match (tag, value) {
            (Ty::Ptr, 0) => Operand::Null,
            _ => self.p.int(value),
        }
    }

    /// The address `offset` bytes past `at`.
    pub(super) fn offset_at(&mut self, frame: Frame, at: At, offset: u64) -> At {
        if offset == 0 {
            return at;
        }
        let base = self.ptr(frame, at);
        let dst = self.temp();
        let off = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst,
            base,
            offset: off,
        });
        At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            align: align_at(at.align, offset),
        }
    }

    /// An eligible enum's discriminant cast to the integer type `to`: the
    /// tag read and extended to the discriminant type, or the single
    /// variant's fixed value.
    pub(super) fn enum_cast(
        &mut self,
        frame: Frame,
        to_ty: TyId,
        value: u32,
        node: u32,
    ) -> LResult<Operand> {
        let source = self.b.values[frame.values + value as usize].ty;
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, source) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let int = adts.discr_ty(adt);
        let discr_t = ty::int_ty(int);
        let Native::Scalar(discr) = self.native_of(discr_t) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let Native::Scalar(to) = self.native_of(to_ty) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let layout = *self.typed.layouts.get(source);
        let first = adts.adts[adt as usize].first;
        if layout.flags & NULL_CARRIER != 0 {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let x = if layout.tag != NONE {
            let Native::Scalar(tag) = self.native_of(layout.tag) else {
                return Err(self.error(frame, node, UNSUPPORTED));
            };
            let slot = self.f.val_slots[value as usize];
            let raw = self.load(tag, slot);
            let signed = ty::as_int(layout.tag).is_some_and(crate::literal::IntTy::is_signed);
            self.resize(tag, signed, discr, raw)
        } else {
            self.p.int(adts.discrs[first as usize])
        };
        Ok(self.resize(discr, int.is_signed(), to, x))
    }
}
