//! Static values in crate metadata. A value travels as its scalar leaves
//! in declaration order (array elements in index order, record and tuple
//! fields in declaration order), each its type's size in little-endian
//! bytes, without padding. A provider packs them from its lowered image;
//! a client's lowering lays them out again with its own layouts
//! ([`leaves`]), and its typer reads them by type alone
//! ([`crate::types::imported`]), before any layout is computed.
//!
//! A static's value may hold shared references to sized values in
//! statics (version 32, `pub static FIELD: &u8 = &HIDDEN[1].values[2];`):
//! each is a pointer leaf, its target static's identity (`u32` crate and
//! ordinal), its byte addend (`u64`, which a client's lowering
//! relocates by) and its referent's path in the target's value (a `u32`
//! count, then each step's field or element index, which a client's
//! typer selects by), all little-endian. The provider publishes the
//! target static too.

use crate::configuration::Platform;
use crate::literal::FloatTy;
use crate::types::Typed;
use crate::types::ty::{self, TyId, TyKind};

/// A pointer leaf's target identity, addend and path, and the bytes after it.
type PointerLeaf<'a> = ((u32, u32), u64, Vec<u32>, &'a [u8]);

/// The largest packed value a provider exports: a larger static's value
/// stays with its storage (a client's constants cannot read it).
pub const VALUE_CAP: u64 = 1 << 20;

/// The size of scalar `ty` (an integer, `bool`, `char`, `f32` or
/// `f64`), if it is one.
pub fn scalar_size(ty: TyId, on: Platform) -> Option<u32> {
    match ty {
        ty::BOOL => Some(1),
        ty::CHAR => Some(4),
        ty::F64 => Some(8),
        t if t == ty::float_ty(FloatTy::F32) => Some(4),
        t => ty::as_int(t).map(|int| int.bits(on) / 8),
    }
}

/// The packed size of a pointer leaf's identity, addend and path count.
pub const POINTER_LEAF: usize = 20;

/// A pointer leaf's target identity, addend and path, and the bytes
/// after it.
pub fn read_pointer(bytes: &[u8]) -> Option<PointerLeaf<'_>> {
    let (head, mut rest) = bytes.split_at_checked(POINTER_LEAF)?;
    let word = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let addend = u64::from(word(8)) | u64::from(word(12)) << 32;
    let mut path = Vec::with_capacity(word(16).min(64) as usize);
    for _ in 0..word(16) {
        let (step, tail) = rest.split_at_checked(4)?;
        path.push(u32::from_le_bytes([step[0], step[1], step[2], step[3]]));
        rest = tail;
    }
    Some(((word(0), word(4)), addend, path, rest))
}

/// The packed pointer leaf to `(krate, ordinal)` at `addend` along
/// `path`.
pub fn write_pointer((krate, ordinal): (u32, u32), addend: u64, path: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(POINTER_LEAF + 4 * path.len());
    for word in [
        krate,
        ordinal,
        addend as u32,
        (addend >> 32) as u32,
        path.len() as u32,
    ] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for step in path {
        out.extend_from_slice(&step.to_le_bytes());
    }
    out
}

/// The field and element indices that select a `referent` value at
/// byte `addend` of a `ty` value, outermost first.
pub fn path_of(typed: &Typed, mut ty: TyId, referent: TyId, mut addend: u64) -> Option<Vec<u32>> {
    let mut path = Vec::new();
    while ty != referent || addend != 0 {
        let size = |t: TyId| typed.layouts.get(t).size;
        let (step, next, offset) = match typed.types.kind(ty) {
            TyKind::Array { elem, .. } => {
                let stride = size(elem);
                let at = addend.checked_div(stride).unwrap_or(0);
                (u32::try_from(at).ok()?, elem, at * stride)
            }
            kind => {
                let fields: Vec<TyId> = match kind {
                    TyKind::Tuple(items) => typed.types.list(items).to_vec(),
                    TyKind::Adt { def, .. } => {
                        let adt = typed.adts.adts[*typed.adts.of_def.get(&def)? as usize];
                        (typed.adts.variant_fields(adt.first).iter())
                            .map(|f| f.ty)
                            .collect()
                    }
                    _ => return None,
                };
                let i = (0..fields.len() as u32).rev().find(|&i| {
                    let at = typed.layouts.offset(ty, i);
                    at <= addend && addend < at + size(fields[i as usize]).max(1)
                })?;
                (i, fields[i as usize], typed.layouts.offset(ty, i))
            }
        };
        path.push(step);
        ty = next;
        addend -= offset;
        if path.len() > 64 {
            return None;
        }
    }
    Some(path)
}

/// Calls `leaf(offset, size)` for each scalar leaf of a `ty` value at
/// offset `base`, in declaration order; false (stopping early) when the
/// type holds anything but scalars, arrays, tuples and plain structs
/// (a reference's or pointer's target has no value here).
pub fn leaves(typed: &Typed, ty: TyId, base: u64, leaf: &mut impl FnMut(u64, u32)) -> bool {
    walk(typed, ty, base, false, &mut |offset, size, _| {
        leaf(offset, size)
    })
}

/// [`leaves`] with pointer leaves: `leaf(offset, 0, referent)` for each
/// shared reference to a sized value (version 32); a scalar's third
/// argument is its type.
pub fn pointer_leaves(
    typed: &Typed,
    ty: TyId,
    base: u64,
    leaf: &mut impl FnMut(u64, u32, TyId),
) -> bool {
    walk(typed, ty, base, true, leaf)
}

/// Whether type kind `kind` is a pointer leaf's: a shared reference to
/// a value that is not a slice, `str` or trait object (whose pointers
/// are wide; a provider refuses a wide one by its layout).
pub fn is_pointer_leaf(types: &crate::types::ty::Types, kind: TyKind) -> bool {
    match kind {
        TyKind::Reference {
            mutable: false,
            referent,
            ..
        } => {
            referent != ty::STR
                && !matches!(
                    types.kind(referent),
                    TyKind::Slice(_) | TyKind::Dynamic { .. }
                )
        }
        _ => false,
    }
}

fn walk(
    typed: &Typed,
    ty: TyId,
    base: u64,
    pointers: bool,
    leaf: &mut impl FnMut(u64, u32, TyId),
) -> bool {
    if let Some(size) = scalar_size(ty, typed.types.platform) {
        leaf(base, size, ty);
        return true;
    }
    let kind = typed.types.kind(ty);
    if pointers && is_pointer_leaf(&typed.types, kind) {
        let TyKind::Reference { referent, .. } = kind else {
            return false;
        };
        if typed.layouts.get(ty).size != 8 {
            return false;
        }
        leaf(base, 0, referent);
        return true;
    }
    match kind {
        TyKind::Tuple(items) => {
            let items = typed.types.list(items).to_vec();
            (items.iter().enumerate()).all(|(i, &item)| {
                walk(
                    typed,
                    item,
                    base + typed.layouts.offset(ty, i as u32),
                    pointers,
                    leaf,
                )
            })
        }
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => {
            let len = u64::from(len_lo) | u64::from(len_hi) << 32;
            let stride = typed.layouts.get(elem).size;
            // Zero-sized elements have no leaves: one stands for all.
            if stride == 0 {
                return len == 0 || walk(typed, elem, base, pointers, leaf);
            }
            (0..len).all(|i| walk(typed, elem, base + i * stride, pointers, leaf))
        }
        TyKind::Adt { def, .. } => {
            let Some(&at) = typed.adts.of_def.get(&def) else {
                return false;
            };
            let adt = typed.adts.adts[at as usize];
            if adt.is_enum || adt.is_union {
                return false;
            }
            let fields = typed.adts.variant_fields(adt.first).to_vec();
            (fields.iter().enumerate()).all(|(i, f)| {
                let at = base + typed.layouts.offset(ty, i as u32);
                walk(typed, f.ty, at, pointers, leaf)
            })
        }
        _ => false,
    }
}

/// The packed leaves of a `ty` value whose lowered image is `image`, if
/// the type holds a plain value within [`VALUE_CAP`].
/// A pointer leaf's packed bytes: the leaf at `offset` to a `referent`
/// value, or `None`.
pub type PointerAt<'p> = &'p mut dyn FnMut(u64, TyId) -> Option<Vec<u8>>;

pub fn pack(typed: &Typed, ty: TyId, image: &[u8], pointer: PointerAt<'_>) -> Option<Vec<u8>> {
    if image.len() as u64 > VALUE_CAP {
        return None;
    }
    let mut packed = Vec::with_capacity(image.len());
    let mut fits = true;
    let plain = pointer_leaves(typed, ty, 0, &mut |offset, size, referent| {
        if size == 0 {
            match pointer(offset, referent) {
                Some(bytes) => packed.extend_from_slice(&bytes),
                None => fits = false,
            }
            return;
        }
        match image.get(offset as usize..(offset + u64::from(size)) as usize) {
            Some(bytes) => packed.extend_from_slice(bytes),
            None => fits = false,
        }
    });
    (plain && fits).then_some(packed)
}
