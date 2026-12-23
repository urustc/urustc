//! What a pointer on the constant machine may write.
//!
//! A pointer derived from a shared reference may write exactly the bytes
//! of the reference's referent that lie in an `UnsafeCell`. rustc tracks
//! only whether the referent holds a cell at all; the course's contract
//! protects the bytes around the cells too (`hosted-interior-writes`).
//!
//! A relocation carries its [`Permit`]. The two frequent ones need no
//! record: a pointer that no shared reference is behind, and one behind a
//! shared reference to storage without a cell. A shared reference to
//! storage with cells is a view ([`View`]: the referent's type, offset and
//! metadata, and the permit of the pointer it was made from), recorded
//! once and numbered. A write through it is checked against the view's
//! type and then against each outer view, so a cast, an offset or a
//! reborrow at another type never widens what it may write
//! ([`Lower::check_permit`]). A reborrow of storage without cells may
//! write nothing.
//!
//! A union's or a multi-variant enum's bytes are all a cell's when one of
//! its fields holds a cell: which field is active is not known. Padding
//! beside a cell is protected.
//!
//! A borrow of storage with cells costs a lookup of its view, and a write
//! through one a walk down the referent's type to the bytes written, an
//! array's elements by arithmetic.

use super::Lower;
use super::consteval::{CPlace, EResult, NO_LEN, Stop};
use super::data::Permit;
use crate::names::{FxMap, NONE};
use crate::types::ty::{TyId, TyKind};

/// A write through a pointer of a view, outside its cells.
const OUTSIDE_CELL: &str = "constant shared-derived write is outside its UnsafeCell storage";

/// A shared reference to storage with an `UnsafeCell`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct View {
    /// The referent's type, its offset in its object, and its length or
    /// vtable target when it is unsized.
    ty: TyId,
    at: u64,
    meta: u64,
    /// What the pointer it was made from may write.
    outer: Permit,
}

/// The views recorded, each once.
#[derive(Default)]
pub(super) struct Views {
    list: Vec<View>,
    ids: FxMap<View, u32>,
}

impl Lower<'_> {
    /// What a shared reference to place `p` of type `ty` may write.
    pub(super) fn shared_permit(&mut self, p: CPlace, ty: TyId) -> Permit {
        if p.permit.writes_nothing() {
            return p.permit;
        }
        if !self.holds_cell(ty, p.len) {
            return match p.permit {
                Permit::ANY => Permit::NONE,
                _ => Permit::OUTSIDE,
            };
        }
        // A view made again inside itself adds nothing.
        let mut outer = p.permit;
        while let Some(view) = outer.view() {
            let view = self.data.views.list[view];
            if (view.ty, view.at, view.meta) == (ty, p.offset, p.len) {
                return p.permit;
            }
            outer = view.outer;
        }
        // Nor does one that this one is a part of, so the views of a walk
        // over a slice (`rest`) do not chain.
        let mut outer = p.permit;
        while let Some(view) = outer.view() {
            let view = self.data.views.list[view];
            if !self.is_part(view, p, ty) {
                break;
            }
            outer = view.outer;
        }
        let view = View {
            ty,
            at: p.offset,
            meta: p.len,
            outer,
        };
        let views = &mut self.data.views;
        let next = views.list.len();
        let id = *views.ids.entry(view).or_insert(next as u32) as usize;
        if id == next {
            views.list.push(view);
        }
        Permit::of_view(id)
    }

    /// Whether place `p` of type `ty` is in `view` and its cells are the
    /// view's: both are cells throughout, or the view's type has a `ty`
    /// there.
    fn is_part(&self, view: View, p: CPlace, ty: TyId) -> bool {
        let Some(at) = p.offset.checked_sub(view.at) else {
            return false;
        };
        let Some((size, _)) = self.referent_shape(ty, p.len) else {
            return false;
        };
        let end = at.saturating_add(size);
        if self.cell_bytes((ty, p.len), 0, size) == size {
            return self.cell_bytes((view.ty, view.meta), at, end) == size;
        }
        let types = &self.typed.types;
        let TyKind::Slice(elem) = types.kind(view.ty) else {
            return self.typed_view(view.ty, at, (ty, p.len));
        };
        let stride = self.typed.layouts.get(elem).size;
        if stride == 0 || end > view.meta.saturating_mul(stride) {
            return false;
        }
        match types.kind(ty) {
            TyKind::Slice(part) if types.find_erased(part) == types.find_erased(elem) => {
                at.is_multiple_of(stride)
            }
            _ => self.typed_view(elem, at % stride, (ty, p.len)),
        }
    }

    /// Faults unless a pointer of `permit` may write the `size` bytes at
    /// `offset` of its object.
    pub(super) fn check_permit(&self, permit: Permit, offset: u64, size: u64) -> EResult<()> {
        if permit == Permit::NONE {
            return Err(Stop::Fault(super::constptr::SHARED_WRITE));
        }
        if permit == Permit::OUTSIDE {
            return Err(Stop::Fault(OUTSIDE_CELL));
        }
        let mut permit = permit;
        while let Some(view) = permit.view() {
            let view = self.data.views.list[view];
            let end = offset.saturating_add(size);
            if size > 0
                && (offset < view.at
                    || self.cell_bytes((view.ty, view.meta), offset - view.at, end - view.at)
                        != size)
            {
                return Err(Stop::Fault(OUTSIDE_CELL));
            }
            permit = view.outer;
        }
        Ok(())
    }

    /// Whether a referent of type `t` with length or vtable `meta` holds
    /// an `UnsafeCell` by value.
    pub(super) fn holds_cell(&self, t: TyId, meta: u64) -> bool {
        let layout = self.typed.layouts.get(t);
        if layout.is_sized() {
            return layout.interior_mutable();
        }
        match self.typed.types.kind(t) {
            TyKind::Slice(elem) => meta > 0 && self.typed.layouts.get(elem).interior_mutable(),
            // (An object without a known vtable may hold one.)
            TyKind::Dynamic { .. } => self
                .table_type(meta)
                .is_none_or(|concrete| self.holds_cell(concrete, NO_LEN)),
            _ if self.is_cell(t) => true,
            _ => (self.product_fields(t).unwrap_or_default())
                .iter()
                .any(|&field| self.holds_cell(field, meta)),
        }
    }

    /// Whether `t` is `UnsafeCell` (or the course library's `AtomicU32`).
    fn is_cell(&self, t: TyId) -> bool {
        matches!(self.typed.types.kind(t), TyKind::Adt { def, .. }
            if def != NONE
                && (def == self.typed.adts.unsafe_cell || def == self.k.library.atomic_u32))
    }

    /// How many of bytes `[from, to)` of a value of type `t` (with length
    /// or vtable `meta`) lie in an `UnsafeCell`.
    fn cell_bytes(&self, (t, meta): (TyId, u64), from: u64, to: u64) -> u64 {
        let (types, layouts) = (&self.typed.types, &self.typed.layouts);
        let layout = layouts.get(t);
        let size = match layout.is_sized() {
            true if !layout.interior_mutable() => return 0,
            true => layout.size,
            false => match self.referent_shape(t, meta) {
                Some((size, _)) => size,
                None => return 0,
            },
        };
        let to = to.min(size);
        if from >= to {
            return 0;
        }
        if self.is_cell(t) {
            return to - from;
        }
        match types.kind(t) {
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => {
                let stride = layouts.get(elem).size;
                let part = |from, to| self.cell_bytes((elem, NO_LEN), from, to);
                // The whole elements, and the parts of those at the ends.
                let (first, last) = (from.div_ceil(stride), to / stride);
                let (head, tail) = (from % stride, to % stride);
                if first > last {
                    return part(head, tail);
                }
                let head = if head > 0 { part(head, stride) } else { 0 };
                let whole = match last - first {
                    0 => 0,
                    n => n * part(0, stride),
                };
                head + whole + part(0, tail)
            }
            TyKind::Dynamic { .. } => match self.table_type(meta) {
                Some(concrete) => self.cell_bytes((concrete, NO_LEN), from, to),
                None => to - from,
            },
            _ if t == crate::types::ty::STR => 0,
            _ => {
                // (An interior-mutable union or enum.)
                let Some(fields) = self.product_fields(t) else {
                    return to - from;
                };
                let parts = fields.iter().enumerate().map(|(i, &field)| {
                    let at = self.field_place(t, i as u32, field, meta);
                    let at = at.unwrap_or(u64::MAX);
                    match at < to {
                        true => self.cell_bytes((field, meta), from.saturating_sub(at), to - at),
                        false => 0,
                    }
                });
                parts.sum()
            }
        }
    }
}
