//! The C calling convention's boundary.
//!
//! A C-ABI signature (an `extern "C"` definition, a declaration in an
//! `unsafe extern "C"` block, or an `extern "C" fn` pointer type) passes
//! a scalar as itself, a zero-sized value (`()`, `!`, an empty struct or
//! array) as nothing, and a scalar-like object as its scalar: a
//! null-carrying option, a fieldless enum with an integer or `C`
//! representation (its tag), a transparent wrapper of a scalar. Any other
//! sized value (a struct, union or enum of any representation, packed or
//! not, a tuple, array, closure or wide pointer) travels whole, as an
//! `obj<SIZExALIGN>` parameter or result.
//! A parameter of a struct declared
//! `#[rustc_pass_indirectly_in_non_rustic_abis]` (the core's x86-64
//! `va_list`, which C declares an array), or of a transparent wrapper of
//! one, is the address of a copy instead ([`Lower::passed_as`]).
//! One of at most 16 bytes states its eightbytes' x86-64 psABI classes by
//! rustc's `classify` over the checked layout: struct fields, union
//! members and every enum variant overlay at their offsets, INTEGER
//! dominates SSE, an eightbyte no member reaches is `none`, and a
//! misaligned nonempty member (a packed field) makes the object `memory`.
//! A type C cannot name is rustc's lint, not an error. A signature outside
//! the convention (a vector of another size, a type without a size) is
//! reported where lowering first needs it: at a call or a reification and,
//! for the exported definitions before any body, at the first function
//! body's root ([`Lower::check_exported_c`], as the reference does).
//!
//! Each type is classified once ([`Lower::c_repr`]'s memo, and the
//! nested aggregates' field checks by aggregate): a call site re-reads
//! it, and an aggregate's check is linear in its fields. Only an object
//! of at most 16 bytes walks its leaves, and a zero-sized member none.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, Native};
use crate::configuration::Platform;
use crate::lowered::{Classes, Element, ObjAbi, Ty};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

pub const PROFILE_STRUCT: &str = "C aggregate ABI profile requires a repr(C) scalar-field struct";
const MICROSOFT_CONVENTION: &str =
    "functions of the Microsoft x64 calling convention are not supported by the backend";
/// A SIMD vector of another size or alignment at a C boundary.
pub const SIMD_BOUNDARY: &str =
    "C SIMD boundary requires a naturally aligned 128-, 256- or 512-bit vector";

/// What an aggregate's members are, for the conventions that ask it.
#[derive(Clone, Copy)]
enum Members {
    Nothing,
    /// So many of one kind.
    Alike(Member, u64),
    Mixed,
}

/// A scalar or vector among an aggregate's members: a float or a vector, or
/// an integer or pointer of so many bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Element(Element),
    Integer(u64),
}

impl Members {
    /// These and `next`, which follow them or are `overlaid`.
    fn with(self, next: Members, overlaid: bool) -> Members {
        match (self, next) {
            (all, Members::Nothing) => all,
            (Members::Nothing, next) => next,
            (Members::Alike(element, count), Members::Alike(other, more)) if element == other => {
                let count = match overlaid {
                    true => count.max(more),
                    false => count.saturating_add(more),
                };
                Members::Alike(element, count)
            }
            _ => Members::Mixed,
        }
    }
}

/// A classified boundary type: its representation (an object passed as
/// a scalar has `abi`) and, for a whole object, its classes.
pub(super) type CRepr = Result<(Repr, Classes), &'static str>;

impl Lower<'_> {
    /// How C-ABI parameter or result type `t` travels.
    pub(super) fn c_repr(&mut self, t: TyId) -> CRepr {
        if let Some(&known) = self.c_reprs.get(&t) {
            return known;
        }
        let found = self.classify(t);
        self.c_reprs.insert(t, found);
        found
    }

    /// The boundary of signature member `t`: the C convention's when
    /// `c`, an error at `node` outside its profile.
    pub(super) fn sig_repr(
        &mut self,
        frame: Frame,
        t: TyId,
        node: u32,
        c: bool,
    ) -> LResult<(Repr, Classes)> {
        if !c {
            return Ok((self.repr_at(frame, t, node)?, Classes::UNSTATED));
        }
        self.c_repr(t)
            .map_err(|message| self.error(frame, node, message))
    }

    /// [`Lower::sig_repr`] of a parameter, which may be passed by address.
    #[inline]
    pub(super) fn sig_param(
        &mut self,
        frame: Frame,
        t: TyId,
        node: u32,
        c: bool,
    ) -> LResult<(Repr, Classes)> {
        let found = self.sig_repr(frame, t, node, c)?;
        Ok(if c { self.passed_as(t, found) } else { found })
    }

    /// How a parameter of type `t` travels whose value travels as `found`:
    /// by the address of a copy when it is a struct that asks for that, or
    /// a transparent wrapper of one.
    pub(super) fn passed_as(&self, mut t: TyId, found: (Repr, Classes)) -> (Repr, Classes) {
        let Repr::Obj { size, align, .. } = found.0 else {
            return found;
        };
        let adts = &self.typed.adts;
        while let Some(adt) = adts.of_ty(&self.typed.types, t) {
            if adts.adts[adt as usize].repr.indirect {
                let abi = None;
                return (Repr::Obj { size, align, abi }, Classes::INDIRECT);
            }
            let Some(field) = self.transparent_field(t) else {
                break;
            };
            t = field;
        }
        found
    }

    /// Checks C signature `sig`'s parameters, then its result.
    pub(super) fn c_signature(&mut self, sig: TyId) -> Result<(), &'static str> {
        let sig = self.typed.settled_signature(sig);
        let TyKind::Function {
            params,
            result,
            c_abi,
            ..
        } = self.typed.types.kind(sig)
        else {
            return Ok(());
        };
        if c_abi.is_microsoft(self.platform) {
            return Err(MICROSOFT_CONVENTION);
        }
        for &param in self.typed.types.list(params) {
            self.c_repr(param)?;
        }
        self.c_repr(result).map(drop)
    }

    /// A whole object's boundary.
    pub(super) fn obj_abi((repr, classes): (Repr, Classes)) -> Option<ObjAbi> {
        match repr {
            Repr::Obj {
                size,
                align,
                abi: None,
            } if classes != Classes::INDIRECT => Some(ObjAbi {
                size,
                align,
                classes,
            }),
            _ => None,
        }
    }

    /// The exported C definitions' signatures, in definition order,
    /// before any body is lowered: an error is the first function body's.
    pub(super) fn check_exported_c(&mut self, exported: &[u32]) -> LResult<()> {
        for &def in exported {
            let Some(item) = self.typed.def_type(def) else {
                continue;
            };
            let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
                continue;
            };
            if !matches!(self.typed.types.kind(sig), TyKind::Function { c_abi, .. } if c_abi.is_c())
            {
                continue;
            }
            if let Err(message) = self.c_signature(sig) {
                return Err(self.first_body_error(message));
            }
        }
        Ok(())
    }

    fn classify(&mut self, t: TyId) -> CRepr {
        let adt = self.typed.adts.of_ty(&self.typed.types, t);
        let Some(repr) = self.plain_repr(t) else {
            return Err(PROFILE_STRUCT);
        };
        match repr {
            // Nothing of a zero-sized value crosses (rustc ignores it on
            // x86-64 SysV; the reference drops `#[repr(C)] struct X;`).
            Repr::Zero | Repr::Scalar(_) | Repr::Obj { abi: Some(_), .. } => {
                Ok((repr, Classes::UNSTATED))
            }
            Repr::Obj {
                size,
                align,
                abi: None,
            } => {
                if let Some(ty) = adt.and_then(|adt| self.c_scalar(t, adt)) {
                    return Ok((
                        Repr::Obj {
                            size,
                            align,
                            abi: Some(ty),
                        },
                        Classes::UNSTATED,
                    ));
                }
                self.c_vectors(t)?;
                match self.platform {
                    Platform::X86_64Linux => {}
                    Platform::AArch64Linux => return Ok((repr, self.c_shape(t, size))),
                    Platform::Wasm32Wasi => return Ok(self.c_unit(t, (size, align))),
                }
                if size > 16 {
                    return Ok((repr, self.c_wide_vector(t, size)));
                }
                let mut eightbytes = [0u8; 2];
                if self.c_class(t, 0, &mut eightbytes).is_err() {
                    return Ok((repr, Classes::MEMORY));
                }
                // An upper half without its vector's first eightbyte is
                // SSE (rustc's post-merger cleanup for two eightbytes).
                if eightbytes[0] != Classes::SSE && eightbytes[1] == Classes::SSEUP {
                    eightbytes[1] = Classes::SSE;
                }
                if eightbytes[0] == Classes::SSEUP {
                    eightbytes[0] = Classes::SSE;
                }
                let used = &eightbytes[..size.div_ceil(8) as usize];
                Ok((repr, Classes::of(used)))
            }
        }
    }

    /// The shape of object `t` of `size` bytes, by which AArch64's
    /// convention tells a homogeneous aggregate of one to four floats or
    /// vectors: those take a vector register each. Any other object is
    /// mixed, whatever its members are.
    fn c_shape(&self, t: TyId, size: u64) -> Classes {
        match self.c_members(t) {
            Members::Alike(Member::Element(element), count @ 1..=4)
                if element.size() * count == size =>
            {
                Classes::shape(element, count as u8)
            }
            _ => Classes::shape(Element::Mixed, 0),
        }
    }

    /// The boundary of object `t` by WebAssembly's convention: the one
    /// scalar that its members are, when that is as large as the object, or
    /// else its address.
    fn c_unit(&self, t: TyId, (size, align): (u64, u32)) -> (Repr, Classes) {
        let scalar = |ty| {
            let abi = Some(ty);
            (Repr::Obj { size, align, abi }, Classes::UNSTATED)
        };
        let whole = |shape| {
            let abi = None;
            (Repr::Obj { size, align, abi }, shape)
        };
        match self.c_members(t) {
            Members::Alike(Member::Integer(bytes), 1) if bytes == size => scalar(match size {
                1 => Ty::U8,
                2 => Ty::U16,
                4 => Ty::U32,
                8 => Ty::I64,
                _ => Ty::I128,
            }),
            Members::Alike(Member::Element(element), 1) if element.size() == size => {
                match element {
                    Element::F32 => scalar(Ty::F32),
                    Element::F64 => scalar(Ty::F64),
                    element => whole(Classes::shape(element, 1)),
                }
            }
            _ => whole(Classes::shape(Element::Mixed, 0)),
        }
    }

    /// What the members of a checked type `t` are, as rustc's
    /// `homogeneous_aggregate` merges them: a union's overlay, a struct's
    /// follow each other, and an enum with a tag is mixed.
    fn c_members(&self, t: TyId) -> Members {
        let layout = *self.typed.layouts.get(t);
        if layout.size == 0 {
            return Members::Nothing;
        }
        let one = |element| Members::Alike(Member::Element(element), 1);
        match self.native_of(t) {
            Native::Scalar(Ty::F32) => return one(Element::F32),
            Native::Scalar(Ty::F64) => return one(Element::F64),
            Native::Scalar(_) => return Members::Alike(Member::Integer(layout.size), 1),
            Native::Zero => return Members::Nothing,
            Native::Other => {}
        }
        let adts = &self.typed.adts;
        match self.typed.types.kind(t) {
            TyKind::Pattern { base, .. } => self.c_members(base),
            TyKind::Prim(_) if layout.size == 16 => one(Element::F128),
            TyKind::Prim(_) if layout.size == 2 => one(Element::F16),
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => match self.c_members(elem) {
                Members::Alike(element, count) => {
                    let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                    Members::Alike(element, count.saturating_mul(len))
                }
                found => found,
            },
            TyKind::Adt { .. } => {
                let Some(adt) = adts.of_ty(&self.typed.types, t) else {
                    return Members::Mixed;
                };
                let a = &adts.adts[adt as usize];
                if a.repr.simd {
                    return match layout.size {
                        16 => one(Element::V128),
                        _ => Members::Mixed,
                    };
                }
                if layout.tag != NONE || a.is_enum && a.count > 1 {
                    // The tag alone, or a value that is one with the tag.
                    let bytes = (layout.tag != NONE).then(|| self.typed.layouts.get(layout.tag));
                    return match bytes.is_some_and(|tag| tag.size == layout.size) {
                        true => Members::Alike(Member::Integer(layout.size), 1),
                        false => Members::Mixed,
                    };
                }
                let fields = (a.first..a.first + a.count).flat_map(|v| adts.variant_fields(v));
                let fields = fields.map(|field| self.c_members(field.ty));
                fields.fold(Members::Nothing, |all, next| all.with(next, a.is_union))
            }
            TyKind::Tuple(_) | TyKind::Closure { .. } => {
                let parts = self.typed.types.product(t).iter();
                parts
                    .map(|&part| self.c_members(part))
                    .fold(Members::Nothing, |all, next| all.with(next, false))
            }
            _ => Members::Mixed,
        }
    }

    /// The scalar a scalar-like aggregate `t` passes: a fieldless
    /// C-represented enum's tag, a transparent wrapper's scalar.
    fn c_scalar(&self, t: TyId, adt: u32) -> Option<Ty> {
        let adts = &self.typed.adts;
        let a = &adts.adts[adt as usize];
        let layout = self.typed.layouts.get(t);
        if a.is_enum {
            let fieldless =
                (a.first..a.first + a.count).all(|v| adts.variants[v as usize].count == 0);
            if !a.repr.c || !fieldless || layout.tag == NONE {
                return None;
            }
            return match self.native_of(layout.tag) {
                Native::Scalar(ty) => Some(ty),
                _ => None,
            };
        }
        if a.is_union || !a.repr.transparent {
            return None;
        }
        let field = adts
            .variant_fields(a.first)
            .iter()
            .find(|f| self.typed.layouts.get(f.ty).size != 0)?;
        match self.plain_repr(field.ty)? {
            Repr::Scalar(ty) | Repr::Obj { abi: Some(ty), .. } => Some(ty),
            Repr::Obj { abi: None, .. } => {
                self.c_scalar(field.ty, adts.of_ty(&self.typed.types, field.ty)?)
            }
            Repr::Zero => None,
        }
    }

    /// Checks the vectors in the fields of aggregate `adt` (every
    /// variant's), memoized by aggregate.
    fn c_fields(&mut self, adt: u32) -> Result<(), &'static str> {
        if let Some(&known) = self.c_checked.get(&adt) {
            return known;
        }
        let adts = &self.typed.adts;
        let a = &adts.adts[adt as usize];
        let fields: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        let found = fields
            .into_iter()
            .try_for_each(|field| self.c_vectors(field));
        self.c_checked.insert(adt, found);
        found
    }

    /// Checks the SIMD vectors in `t`, at any depth ([`Lower::c_vector`]).
    fn c_vectors(&mut self, mut t: TyId) -> Result<(), &'static str> {
        while let TyKind::Array { elem, .. } = self.typed.types.kind(t) {
            t = elem;
        }
        if self.native_of(t) != Native::Other {
            return Ok(());
        }
        match self.typed.adts.of_ty(&self.typed.types, t) {
            Some(adt) => {
                self.c_vector(t, adt)?;
                self.c_fields(adt)
            }
            None => {
                let parts = self.typed.types.product(t).to_vec();
                parts.into_iter().try_for_each(|part| self.c_vectors(part))
            }
        }
    }

    /// The classes of an object `t` of `size` bytes past 16: one 256- or
    /// 512-bit vector register when its eightbytes classify as a vector's
    /// (SSE, then SSEUP), else unstated (memory), as rustc's
    /// `classify_arg` merges them.
    fn c_wide_vector(&self, t: TyId, size: u64) -> Classes {
        let wide = match size {
            32 => Classes::SSE256,
            64 => Classes::SSE512,
            _ => return Classes::UNSTATED,
        };
        let mut eightbytes = [0u8; 8];
        let n = (size / 8) as usize;
        let vector = self.c_class(t, 0, &mut eightbytes[..n]).is_ok()
            && eightbytes[0] == Classes::SSE
            && eightbytes[1..n].iter().all(|&c| c == Classes::SSEUP);
        if vector { wide } else { Classes::UNSTATED }
    }

    /// Whether aggregate `t` (record `adt`) is a SIMD vector, which
    /// crosses a C boundary only as a naturally aligned 128-, 256- or
    /// 512-bit vector (as the reference checks it at any depth).
    fn c_vector(&self, t: TyId, adt: u32) -> Result<bool, &'static str> {
        if !self.typed.adts.adts[adt as usize].repr.simd {
            return Ok(false);
        }
        let layout = self.typed.layouts.get(t);
        match layout.size {
            16 | 32 | 64 if u64::from(layout.align) == layout.size => Ok(true),
            _ => Err(SIMD_BOUNDARY),
        }
    }

    /// rustc's x86-64 `classify` of a checked type `t` at `offset` in an
    /// object of `eightbytes`: merges its scalars' and SIMD vectors'
    /// classes into them (INTEGER dominates SSE, SSE dominates SSEUP). Struct fields, union members
    /// and every enum variant's fields (after the tag) overlay at their
    /// offsets. A nonempty member at an offset its alignment does not
    /// divide (a packed field) puts the whole object in memory (`Err`).
    fn c_class(&self, t: TyId, offset: u64, eightbytes: &mut [u8]) -> Result<(), ()> {
        let layout = *self.typed.layouts.get(t);
        if layout.size == 0 {
            return Ok(());
        }
        if !offset.is_multiple_of(u64::from(layout.align.max(1))) {
            return Err(());
        }
        let scalar = match self.native_of(t) {
            Native::Scalar(ty) => Some(ty),
            Native::Zero => return Ok(()),
            Native::Other => match self.typed.types.kind(t) {
                TyKind::Pattern { base, .. } => return self.c_class(base, offset, eightbytes),
                TyKind::Prim(_) if layout.size == 2 => Some(Ty::F32),
                TyKind::Prim(_)
                | TyKind::Tuple(_)
                | TyKind::Closure { .. }
                | TyKind::Array { .. }
                | TyKind::Adt { .. } => None,
                // A wide pointer's two words.
                _ => Some(Ty::I64),
            },
        };
        // (An `f128` takes a vector register, an `f16` the low part of one.)
        let vector = match self.typed.types.kind(t) {
            TyKind::Prim(_) => scalar.is_none(),
            _ => (self.typed.adts.of_ty(&self.typed.types, t))
                .is_some_and(|adt| self.typed.adts.adts[adt as usize].repr.simd),
        };
        if scalar.is_some() || vector {
            // rustc's `classify`: a vector's first eightbyte is SSE, the
            // rest its upper half (SSEUP); INTEGER dominates.
            let mut class = match scalar {
                Some(_) if !vector => match scalar {
                    Some(Ty::F32 | Ty::F64) => Classes::SSE,
                    _ => Classes::INTEGER,
                },
                _ => Classes::SSE,
            };
            let end = (offset + layout.size).div_ceil(8);
            for at in offset / 8..end.min(eightbytes.len() as u64) {
                let slot = &mut eightbytes[at as usize];
                *slot = match *slot {
                    0 => class,
                    Classes::INTEGER => Classes::INTEGER,
                    Classes::SSE if class == Classes::SSEUP => Classes::SSE,
                    _ => class,
                };
                if vector && class == Classes::SSE {
                    class = Classes::SSEUP;
                }
            }
            return Ok(());
        }
        let adts = &self.typed.adts;
        match self.typed.types.kind(t) {
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let size = self.typed.layouts.get(elem).size;
                let len = u64::from(len_lo) | u64::from(len_hi) << 32;
                for at in 0..len {
                    self.c_class(elem, offset + at * size, eightbytes)?;
                }
            }
            TyKind::Adt { .. } => {
                let Some(adt) = adts.of_ty(&self.typed.types, t) else {
                    return Ok(());
                };
                if layout.tag != NONE {
                    self.c_class(
                        layout.tag,
                        offset + u64::from(layout.tag_offset),
                        eightbytes,
                    )?;
                }
                let a = &adts.adts[adt as usize];
                let mut at = 0;
                for variant in a.first..a.first + a.count {
                    for field in adts.variant_fields(variant) {
                        let field_offset = offset + self.typed.layouts.offset(t, at);
                        self.c_class(field.ty, field_offset, eightbytes)?;
                        at += 1;
                    }
                }
            }
            _ => {
                for (at, &part) in (0u32..).zip(self.typed.types.product(t)) {
                    let part_offset = offset + self.typed.layouts.offset(t, at);
                    self.c_class(part, part_offset, eightbytes)?;
                }
            }
        }
        Ok(())
    }
}
