//! Raw places on the constant machine: the checks a place formed by
//! dereferencing a raw pointer meets, as the reference makes them.
//!
//! A raw pointer's dereference ([`Lower::raw_place`]) is a place in its
//! relocation's object, or (a pointer without one: an integer cast) a
//! place at an address without provenance ([`Base::Address`]). The place
//! records whether the pointer is aligned for its pointee ([`Raw`]):
//! rustc checks an access against the dereferenced pointer, whatever
//! field or element it reads.
//!
//! - A field or array element of a raw place
//!   ([`Lower::check_raw_address`]) needs provenance, live storage and
//!   an address in its object (its end included), even at offset zero.
//!   A slice element ([`Lower::check_raw_element`]) only when it moves
//!   the address: then the whole element is in the object.
//! - An access (a read, a store, a discriminant read) needs provenance,
//!   live storage, its bytes in the object and the aligned pointer
//!   ([`Lower::check_raw_access`]). A misaligned pointer to a typed field
//!   of its pointee's type (a packed field's) is the pointer's fault,
//!   other bytes the byte access's. A store checks its storage's
//!   permission (a static's, a shared reference's) first, after
//!   liveness ([`super::machine`]).
//! - A reference to a raw place ([`Lower::check_raw_reference`]) needs
//!   provenance (or, zero-sized, a nonzero aligned address), an
//!   inhabited referent, live storage, its
//!   referent's bytes in the object (a slice's being its range) and
//!   their own alignment: through a pointer misaligned for other bytes,
//!   a misaligned referent is the byte access's fault. Through a pointer
//!   misaligned for a typed field, an aligned referent (a field of the
//!   pointee) is the pointer's read fault.
//! - A reference value read or dereferenced
//!   ([`Lower::check_reference_value`]), or a finished constant's, is
//!   not null, has provenance
//!   unless zero-sized, and its referent's bytes (a slice's range, or a
//!   struct's to the end of its unsized tail) lie aligned in its object.
//!   Liveness is not checked there: a copy of a dangling reference is
//!   accepted.
//!
//! Each fault is the reference's message at the body's root. The checks
//! cost a map lookup and a layout read per raw projection or access; the
//! typed walk runs only for a misaligned pointer.

use super::Lower;
use super::consteval::{Base, CPlace, EResult, EXPIRED, Raw, Stop};
use super::data::{FRAGMENT, Permit, Target, Write, meta_table};
use crate::types::ty::{TyId, TyKind};

pub(super) const NO_PROVENANCE: &str = "constant pointer has no allocation provenance";
const NULL_REFERENCE: &str = "constant reference is null";
const DANGLING: &str = "constant reference is dangling without allocation provenance";
pub(super) const ADDRESS_BOUNDS: &str = "constant byte address is outside allocation bounds";
const UNALIGNED: &str = "constant reference is unaligned";
pub(super) const UNINHABITED: &str = "constant reference requires inhabited storage";
const SLICE_BOUNDS: &str = "constant raw slice element is outside backing bounds";
const RANGE_BOUNDS: &str = "constant range is out of bounds";
const BYTES_UNALIGNED: &str = "constant raw byte access is unaligned";
/// The two faults of a slice of other elements than its storage's.
const SEQUENCE_BOUNDS: &str = "constant byte sequence exceeds its original allocation";
const SEQUENCE_UNALIGNED: &str = "constant byte sequence is unaligned";
const SHARED_UNALIGNED: &str = "constant raw shared reference is unaligned";
const MUTABLE_UNALIGNED: &str = "constant raw mutable reference is unaligned";

impl Lower<'_> {
    /// The place raw pointer value `pointer` (of pointee `pointee`)
    /// addresses, with slice length `len`: in its relocation's object,
    /// or at its address; `None` for a pointer of other bytes.
    pub(super) fn raw_place(&self, pointer: &[Write], pointee: TyId, len: u64) -> Option<CPlace> {
        if let Some(w) = pointer
            .iter()
            .find(|w| w.offset == 0 && w.target().is_some())
        {
            let (target, addend) = w.target().unwrap_or_default();
            return Some(CPlace {
                base: Base::Target(target),
                offset: addend,
                len,
                permit: w.permit(),
                raw: self.raw_alignment((target, addend), pointee, len),
            });
        }
        // An address: the integer in the pointer's first word.
        let mut address = 0u64;
        let word = self.word_size();
        for w in pointer.iter().filter(|w| w.offset < word) {
            if w.is_uninit() || w.bytes == FRAGMENT || w.offset + w.width() > word {
                return None;
            }
            address |= (w.bits as u64) << (8 * w.offset);
        }
        Some(CPlace {
            base: Base::Address,
            offset: address,
            len,
            permit: Permit::ANY,
            raw: Raw::Aligned,
        })
    }

    /// Whether a pointer at `addend` in object `target` is aligned for
    /// `pointee` (of metadata `meta`); if not, whether it addresses a typed
    /// field of that type.
    fn raw_alignment(&self, (target, addend): (u32, u64), pointee: TyId, meta: u64) -> Raw {
        let need = self
            .referent_shape(pointee, meta)
            .map_or(1, |(_, align)| align);
        if need <= 1 || self.address_align(target, addend) >= need {
            return Raw::Aligned;
        }
        match self.object_ty(target) {
            Some(t) if self.typed_view(t, addend, (pointee, 0)) => Raw::Unaligned,
            _ => Raw::UnalignedBytes,
        }
    }

    /// Whether `want` (or, a slice, an array of at least `len` of its
    /// elements) is laid out at `offset` of type `t`, through struct, tuple
    /// and array fields.
    pub(super) fn typed_view(&self, t: TyId, offset: u64, (want, len): (TyId, u64)) -> bool {
        match self.typed.types.kind(want) {
            TyKind::Slice(elem) => self.typed_elements(t, offset, (elem, len), false),
            _ => self.typed_elements(t, offset, (want, 1), true),
        }
    }

    /// Whether an array of at least `len` values of type `want`, or (if
    /// `one`) a value, is laid out at `offset` of type `t`.
    pub(super) fn typed_elements(
        &self,
        t: TyId,
        mut offset: u64,
        (want, len): (TyId, u64),
        one: bool,
    ) -> bool {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let erased = |t: TyId| types.find_erased(t).unwrap_or(t);
        let (mut t, want) = (erased(t), erased(want));
        loop {
            if one && offset == 0 && t == want {
                return true;
            }
            if let TyKind::Array { elem, .. } = types.kind(t) {
                let (stride, size) = (layouts.get(elem).size, layouts.get(t).size);
                if stride == 0 {
                    return offset == 0 && elem == want;
                }
                if offset.is_multiple_of(stride)
                    && elem == want
                    && len <= size.saturating_sub(offset) / stride
                {
                    return true;
                }
                (t, offset) = (elem, offset % stride);
                continue;
            }
            let fields = self.product_fields(t).unwrap_or_default();
            let holding = (0..).zip(fields).find(|&(i, field)| {
                let (at, size) = (layouts.offset(t, i), layouts.get(field).size);
                size > 0 && at <= offset && offset < at + size
            });
            let Some((i, field)) = holding else {
                return false;
            };
            offset -= layouts.offset(t, i);
            t = field;
        }
    }

    /// The type of object `target`'s storage.
    pub(super) fn object_ty(&self, target: u32) -> Option<TyId> {
        match &self.data.targets[target as usize] {
            Target::Object(_, t) => Some(*t),
            Target::Static(def) => Some(self.static_ty(*def)),
            _ => None,
        }
    }

    /// The type whose table vtable target `meta` is.
    pub(super) fn table_type(&self, meta: u64) -> Option<TyId> {
        match self.data.targets.get(meta_table(meta)? as usize)? {
            &Target::Table(source, _) => Some(self.mono.tables[source as usize].concrete),
            _ => None,
        }
    }

    /// The size and alignment of a referent of type `t` with length or
    /// vtable target `meta`, a struct's unsized tail after its sized
    /// prefix; `None` when the metadata does not say.
    pub(super) fn referent_shape(&self, t: TyId, meta: u64) -> Option<(u64, u64)> {
        let layouts = &self.typed.layouts;
        let layout = layouts.get(t);
        if layout.is_sized() {
            return Some((layout.size, u64::from(layout.align)));
        }
        let (layers, tail) = self.tail_layers(t);
        let (mut size, mut align) = match self.typed.types.kind(tail) {
            TyKind::Slice(elem) => {
                let elem = layouts.get(elem);
                (elem.size.checked_mul(meta)?, u64::from(elem.align))
            }
            TyKind::Dynamic { .. } => {
                let concrete = layouts.get(self.table_type(meta)?);
                (concrete.size, u64::from(concrete.align))
            }
            _ if tail == crate::types::ty::STR => (meta, 1),
            _ => return None,
        };
        for l in layers.iter().rev() {
            align = packed_align(align, l.packed).max(u64::from(l.align));
            size = l
                .offset
                .checked_add(size)?
                .checked_next_multiple_of(align)?;
        }
        Some((size, align))
    }

    /// The offset of field `ordinal`, of type `field`, of a struct, tuple
    /// or closure environment of type `t` with metadata `meta`: an object
    /// tail's follows the fields before it at the alignment its vtable
    /// states ([`Lower::object_field`] at compile time).
    pub(super) fn field_place(&self, t: TyId, ordinal: u32, field: TyId, meta: u64) -> Option<u64> {
        if self.typed.types.is_sized(field) || self.meta_ty(field) != crate::lowered::Ty::Ptr {
            return Some(self.typed.layouts.offset(t, ordinal));
        }
        let (_, align) = self.referent_shape(field, meta)?;
        let adts = &self.typed.adts;
        let packed =
            (adts.of_ty(&self.typed.types, t)).map_or(0, |a| adts.adts[a as usize].repr.packed);
        self.fields_end(t, ordinal)?
            .checked_next_multiple_of(packed_align(align, packed))
    }

    /// The field types of a tuple, a closure environment, a struct or an
    /// enum of one variant; `None` for another type.
    pub(super) fn product_fields(&self, t: TyId) -> Option<Vec<TyId>> {
        let (types, adts) = (&self.typed.types, &self.typed.adts);
        let erased = |t: TyId| types.find_erased(t).unwrap_or(t);
        match types.kind(t) {
            TyKind::Tuple(_) | TyKind::Closure { .. } => {
                Some(types.product(t).iter().map(|&f| erased(f)).collect())
            }
            TyKind::Adt { .. } => {
                let a = &adts.adts[adts.of_ty(types, t)? as usize];
                let single = !a.is_union && (!a.is_enum || a.count == 1);
                let fields = single.then(|| adts.variant_fields(a.first))?;
                Some(fields.iter().map(|f| erased(f.ty)).collect())
            }
            _ => None,
        }
    }

    /// Whether `t` is a struct with an unsized tail. A reference to one is
    /// checked where it is read from other storage than a local, or in
    /// the finished constant, not where it is formed or copied (rustc and
    /// the reference: `raw-shared-reference/packet-published`); its
    /// dereference is a raw place, whose accesses are checked.
    pub(super) fn has_struct_tail(&self, t: TyId) -> bool {
        !self.typed.layouts.get(t).is_sized()
            && matches!(self.typed.types.kind(t), TyKind::Adt { .. })
    }

    /// Faults unless a field or array element at `offset` of raw place
    /// `base`'s object is an address in it.
    pub(super) fn check_raw_address(&self, base: CPlace, offset: u64) -> EResult<()> {
        match base.base {
            Base::Address => Err(Stop::Fault(NO_PROVENANCE)),
            Base::Target(t) => {
                if self.expired(t) {
                    return Err(Stop::Fault(EXPIRED));
                }
                if offset > self.object_shape(t)?.0 {
                    return Err(Stop::Fault(ADDRESS_BOUNDS));
                }
                Ok(())
            }
            Base::Local(_) | Base::Temp(_) => Ok(()),
        }
    }

    /// Faults unless the element of `stride` bytes at `offset` of raw
    /// slice place `base` lies in its object, when it moves the address.
    pub(super) fn check_raw_element(&self, base: CPlace, offset: u64, stride: u64) -> EResult<()> {
        if offset == base.offset {
            return Ok(());
        }
        match base.base {
            Base::Address => Err(Stop::Fault(NO_PROVENANCE)),
            Base::Target(t) => {
                if self.expired(t) {
                    return Err(Stop::Fault(EXPIRED));
                }
                if offset.saturating_add(stride) > self.object_shape(t)?.0 {
                    return Err(Stop::Fault(SLICE_BOUNDS));
                }
                Ok(())
            }
            Base::Local(_) | Base::Temp(_) => Ok(()),
        }
    }

    /// Faults unless raw place `p` may be read (or written, its
    /// permission checked before) as `size` bytes: its storage is live,
    /// holds them, and the dereferenced pointer is aligned.
    pub(super) fn check_raw_access(&self, p: CPlace, size: u64, write: bool) -> EResult<()> {
        let t = match p.base {
            Base::Address => return Err(Stop::Fault(NO_PROVENANCE)),
            Base::Target(t) => t,
            Base::Local(_) | Base::Temp(_) => return Ok(()),
        };
        if self.expired(t) {
            return Err(Stop::Fault(EXPIRED));
        }
        let object = self.object_shape(t)?.0;
        if p.offset.checked_add(size).is_none_or(|end| end > object) {
            return Err(Stop::Fault(super::constptr::ACCESS_BOUNDS));
        }
        match p.raw {
            Raw::Unaligned if write => Err(Stop::Fault(super::constptr::WRITE_UNALIGNED)),
            Raw::Unaligned => Err(Stop::Fault(super::constptr::READ_UNALIGNED)),
            Raw::UnalignedBytes => Err(Stop::Fault(BYTES_UNALIGNED)),
            Raw::No | Raw::Aligned => Ok(()),
        }
    }

    /// Faults unless a reference (`mutable` or shared) to raw place `p`
    /// of type `t` is valid: see the module documentation.
    pub(super) fn check_raw_reference(&self, p: CPlace, t: TyId, mutable: bool) -> EResult<()> {
        // A struct with an unsized tail is checked as a reference value.
        let shape = match self.has_struct_tail(t) {
            true => None,
            false => self.referent_shape(t, p.len),
        };
        let target = match p.base {
            Base::Address if let Some((0, align)) = shape => {
                return match p.offset {
                    0 => Err(Stop::Fault(NULL_REFERENCE)),
                    at if at % align.max(1) != 0 => Err(Stop::Fault(UNALIGNED)),
                    _ => self.check_inhabited(t, p.len),
                };
            }
            Base::Address => return Err(Stop::Fault(NO_PROVENANCE)),
            Base::Target(t) => t,
            Base::Local(_) | Base::Temp(_) => return Ok(()),
        };
        if self.expired(target) {
            return Err(Stop::Fault(EXPIRED));
        }
        let Some((size, align)) = shape else {
            return Ok(());
        };
        let object = self.object_shape(target)?.0;
        if p.offset.checked_add(size).is_none_or(|end| end > object) {
            return Err(Stop::Fault(match p.len {
                u64::MAX => super::constptr::ACCESS_BOUNDS,
                _ if self.is_byte_sequence(target, p.offset, t) => SEQUENCE_BOUNDS,
                _ => RANGE_BOUNDS,
            }));
        }
        // A misaligned referent is the reference's fault, or, through a
        // pointer misaligned for other bytes, the byte access's. An
        // aligned referent through a pointer misaligned for a typed field
        // (a packed field's) is the pointer's read.
        if align > 1 && self.address_align(target, p.offset) < align {
            return Err(Stop::Fault(match p.raw {
                _ if self.is_byte_sequence(target, p.offset, t) => SEQUENCE_UNALIGNED,
                Raw::UnalignedBytes => BYTES_UNALIGNED,
                _ if mutable => MUTABLE_UNALIGNED,
                _ => SHARED_UNALIGNED,
            }));
        }
        match p.raw {
            Raw::Unaligned => Err(Stop::Fault(super::constptr::READ_UNALIGNED)),
            _ => self.check_inhabited(t, p.len),
        }
    }

    /// Whether `t` is a slice whose elements are not those object `target`
    /// has at `offset`: a view of its bytes.
    fn is_byte_sequence(&self, target: u32, offset: u64, t: TyId) -> bool {
        let TyKind::Slice(elem) = self.typed.types.kind(t) else {
            return false;
        };
        let Some(storage) = self.object_ty(target) else {
            return self.typed.layouts.get(elem).size != 1;
        };
        // (The end of an array is one of its elements'.)
        let size = self.typed.layouts.get(storage).size.max(1);
        !self.typed_view(storage, offset % size, (elem, 0))
    }

    /// Faults if no value of type `t`, a slice of `len` elements, exists
    /// for a reference to have one.
    pub(super) fn check_inhabited(&self, t: TyId, len: u64) -> EResult<()> {
        let layouts = &self.typed.layouts;
        let inhabited = match self.typed.types.kind(t) {
            TyKind::Slice(elem) => len == 0 || layouts.get(elem).is_inhabited(),
            _ => !layouts.get(t).is_sized() || layouts.get(t).is_inhabited(),
        };
        match inhabited {
            true => Ok(()),
            false => Err(Stop::Fault(UNINHABITED)),
        }
    }

    /// Faults unless reference value `value` of type `t` is valid: see
    /// the module documentation.
    pub(super) fn check_reference_value(&self, t: TyId, value: &[Write]) -> EResult<()> {
        let TyKind::Reference {
            referent, mutable, ..
        } = self.typed.types.kind(t)
        else {
            return Ok(());
        };
        let word = self.word_size();
        let len = || {
            value
                .iter()
                .find(|w| w.offset == word)
                .map_or(0, Write::meta)
        };
        let Some(w) = value.iter().find(|w| w.offset == 0 && w.target().is_some()) else {
            // An address (zero bytes are no write).
            let shape = self.referent_shape(referent, len());
            let address = self.raw_place(value, referent, 0).map(|p| p.offset);
            let wide = !self.typed.layouts.get(referent).is_sized();
            return match address {
                Some(1..) if shape.is_some_and(|(size, _)| size == 0) => Ok(()),
                Some(_) if wide => Err(Stop::Fault(NO_PROVENANCE)),
                Some(0) => Err(Stop::Fault(NULL_REFERENCE)),
                Some(_) => Err(Stop::Fault(DANGLING)),
                None => Ok(()),
            };
        };
        let (target, addend) = w.target().unwrap_or_default();
        // A sized referent's size is its layout's (the common case).
        let layout = self.typed.layouts.get(referent);
        let (size, need, wide) = match layout.is_sized() {
            true => (layout.size, u64::from(layout.align), false),
            false => match self.referent_shape(referent, len()) {
                Some((size, need)) => (size, need, true),
                None => return Ok(()),
            },
        };
        let Ok((object, align)) = self.object_shape(target) else {
            return Ok(());
        };
        let unaligned = need > 1 && super::constptr::lowered(align, addend) < need;
        if unaligned && wide {
            return Err(Stop::Fault(match mutable {
                _ if self.is_byte_sequence(target, addend, referent) => SEQUENCE_UNALIGNED,
                true => MUTABLE_UNALIGNED,
                false => SHARED_UNALIGNED,
            }));
        }
        if addend.checked_add(size).is_none_or(|end| end > object) {
            return Err(Stop::Fault(match wide {
                true if self.is_byte_sequence(target, addend, referent) => SEQUENCE_BOUNDS,
                true => RANGE_BOUNDS,
                false => super::constptr::ACCESS_BOUNDS,
            }));
        }
        if unaligned {
            return Err(Stop::Fault(BYTES_UNALIGNED));
        }
        Ok(())
    }
}

/// The alignment a struct packed to `packed` (0: not packed) gives a field
/// of alignment `align`.
fn packed_align(align: u64, packed: u32) -> u64 {
    match packed {
        0 => align,
        packed => align.min(u64::from(packed)),
    }
}
