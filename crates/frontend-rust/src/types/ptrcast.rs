//! Pointer casts: the `as` conversions whose operand or target is a
//! reference, raw pointer, function item or function pointer, and the
//! metadata rules for raw pointers to unsized storage.
//!
//! A pointee's metadata kind ([`Meta`]) is its completed storage tail's
//! ([`super::tails`]): thin when sized, a length for a slice or `str`
//! tail (directly or as a struct's or tuple's last field, a projected
//! one normalized), and the open tail's own kind for a `?Sized`
//! parameter or an open projection. A raw pointer casts to a thin
//! pointer from any kind, and to a wide one only from the same kind
//! (rustc's `check_ptr_ptr_cast`); only thin pointers cast to integers
//! and from them. A raw pointer cast whose pointees unsize (an array to
//! a slice, directly or as a struct's final field under rustc's struct
//! `Unsize` rule, [`super::unsize`]) is that coercion: it builds the
//! metadata, cannot strengthen mutability, and needs equal elements.
//! A reference casts to a raw pointer by coercion (the same referent,
//! or an unsizing one) or to its array's element pointer (rustc's
//! `check_ref_cast`).
//!
//! A rejected cast is reported at the cast, as the reference does: a raw
//! pointer cast to no pointer or integer, and any value but a pointer or
//! integer cast to one, reports "operation requires a scalar type" (a
//! `bool` or `char` at the target type); an enum, and a struct cast to
//! an integer, that only a field-less enum could be cast; everything else
//! no scalar cast.

use super::adt::Adts;
use super::body::{Body, CAST};
use super::refcast::NOT_SCALAR as OPERATION;
use super::tails::Tail;
use super::ty::{self, TyId, TyKind, Types};
use super::{CastKind, INCOMPATIBLE};

pub const INVENT: &str = "pointer cast cannot invent or change metadata";
pub const INT_WIDE: &str = "integer cast requires a thin pointer target";
pub const WIDE_INT: &str = "pointer-to-integer cast requires a thin pointer";
pub const FN_WIDE: &str = "function cast requires a thin pointer target";
pub const ENUM_CAST: &str = "only eligible field-less enums can be cast to integers";

/// The metadata a raw pointer to a type carries (rustc's
/// `pointer_kind`), read from its storage tail ([`super::tails`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meta {
    Thin,
    /// A slice's element count or a `str`'s byte count.
    Length,
    /// An object's vtable.
    Vtable,
    /// The caller's: a `?Sized` parameter's or an open projection's own
    /// metadata.
    Open(TyId),
}

/// The operand's cast class.
#[derive(Clone, Copy)]
enum Src {
    Int,
    /// A float, `bool` or `char`.
    Scalar,
    /// An enum, and whether it is an eligible field-less one.
    Enum(bool),
    Struct,
    Raw(bool, TyId),
    Ref(bool, TyId),
    /// A function pointer or item.
    Function,
    Other,
}

fn src_class(types: &Types, adts: &Adts, ty: TyId) -> Src {
    if ty::as_int(ty).is_some() {
        return Src::Int;
    }
    if ty::as_float(ty).is_some() || ty == ty::BOOL || ty == ty::CHAR {
        return Src::Scalar;
    }
    match types.kind(ty) {
        TyKind::Adt { .. } => match adts.of_ty(types, ty) {
            Some(adt) if adts.adts[adt as usize].is_enum => Src::Enum(adts.is_castable(adt)),
            _ => Src::Struct,
        },
        TyKind::Pointer { mutable, pointee } => Src::Raw(mutable, pointee),
        TyKind::Reference {
            mutable, referent, ..
        } => Src::Ref(mutable, referent),
        TyKind::Function { .. } | TyKind::FnItem { .. } => Src::Function,
        _ => Src::Other,
    }
}

fn scalar(ty: TyId) -> bool {
    ty::as_int(ty).is_some() || ty::as_float(ty).is_some() || ty == ty::BOOL || ty == ty::CHAR
}

impl Body<'_, '_> {
    /// The metadata kind of pointee `ty` in this body, whose clauses may
    /// size an open tail (`where T: Sized` on a method of a `T: ?Sized`
    /// trait).
    fn meta(&mut self, mut ty: TyId) -> Meta {
        loop {
            match self.cx.storage_tail(ty) {
                Tail::Sized => return Meta::Thin,
                Tail::Slice(_) | Tail::Str => return Meta::Length,
                Tail::Object(_) => return Meta::Vtable,
                Tail::Open(t) => {
                    // An impl may decide a projection that names parameters
                    // (`<S<T> as Tr>::Out`) where the clauses leave it to.
                    if self.cx.out.types.has_projections(t) {
                        let env = self.env();
                        ty = self.cx.normalize_assuming(t, &env);
                        if ty != t {
                            continue;
                        }
                    }
                    return match self.sized_by_clause(t) {
                        true => Meta::Thin,
                        false => Meta::Open(t),
                    };
                }
            }
        }
    }

    /// Whether pointee `ty`'s storage tail is an object.
    fn object_pointee(&self, ty: TyId) -> bool {
        let types = &self.cx.out.types;
        let mut t = ty;
        for _ in 0..64 {
            match types.kind(t) {
                TyKind::Dynamic { .. } => return true,
                TyKind::Adt { def, targs, .. } if !types.is_sized(t) => {
                    match self.cx.out.records.tail_param(types, def) {
                        Some(at) if (at as usize) < types.list(targs).len() => {
                            t = types.list(targs)[at as usize]
                        }
                        _ => return false,
                    }
                }
                _ => return false,
            }
        }
        false
    }

    /// The cast kind of `source as target`, or its rejection.
    pub(super) fn classify_cast(
        &mut self,
        source: TyId,
        target: TyId,
    ) -> Result<CastKind, &'static str> {
        let assumed = match (
            self.cx.out.types.kind(source),
            self.cx.out.types.kind(target),
        ) {
            (
                TyKind::Reference { referent: p, .. } | TyKind::Pointer { pointee: p, .. },
                TyKind::Pointer { pointee: q, .. },
            ) => self.unsize_assumed(p, q),
            _ => false,
        };
        let types = &self.cx.out.types;
        let int = ty::as_int(target).is_some();
        let pointer = match types.kind(target) {
            TyKind::Pointer { mutable, pointee } => Some((mutable, pointee)),
            _ => None,
        };
        // The typer unified a function item's signature with a function
        // pointer target ([`super::body::Body::cast`]).
        match (types.kind(source), types.kind(target)) {
            (TyKind::FnItem { .. } | TyKind::Closure { .. }, TyKind::Function { .. }) => {
                return Ok(CastKind::FunctionPointer);
            }
            // The typer selected and proved a reference or function pointer
            // cast as its operand's coercion ([`super::refcast`]).
            (TyKind::Reference { .. }, TyKind::Reference { .. })
            | (TyKind::Function { .. }, TyKind::Function { .. }) => return Ok(CastKind::Coercion),
            // So is an array's cast to its own type.
            (
                TyKind::Array { .. } | TyKind::ArrayN { .. },
                TyKind::Array { .. } | TyKind::ArrayN { .. },
            ) => return Ok(CastKind::Identity),
            // So is a struct's unsizing ([`Body::struct_cast`]).
            (TyKind::Adt { def: a, .. }, TyKind::Adt { def: b, .. })
                if a == b && !super::assoc::same_erased(types, source, target) =>
            {
                if self
                    .cx
                    .demand_lang_trait(super::traits::Lang::CoerceUnsized, "coerce_unsized")
                    .is_some()
                {
                    return Ok(CastKind::Coercion);
                }
            }
            // A pointer to another pointee whose tail is an object: the
            // typer's unsizing or upcasting coercion ([`Body::object_cast`]).
            (
                TyKind::Reference { referent: p, .. } | TyKind::Pointer { pointee: p, .. },
                TyKind::Pointer { pointee: q, .. },
            ) if !super::assoc::same_erased(types, p, q) && (assumed || self.object_pointee(q)) => {
                return Ok(CastKind::Coercion);
            }
            _ => {}
        }
        // Another type as itself is the coercion that changes nothing.
        let types = &self.cx.out.types;
        let class = src_class(types, &self.cx.out.records, source);
        if matches!(class, Src::Enum(_) | Src::Struct | Src::Other)
            && super::assoc::same_erased(types, source, target)
        {
            return Ok(CastKind::Coercion);
        }
        match class {
            Src::Enum(_) | Src::Struct | Src::Scalar | Src::Other if pointer.is_some() => {
                Err(OPERATION)
            }
            Src::Enum(true) if int => Ok(CastKind::EnumToInteger),
            Src::Enum(_) => Err(ENUM_CAST),
            Src::Struct if int => Err(ENUM_CAST),
            Src::Int if let Some((_, pointee)) = pointer => match self.meta(pointee) {
                Meta::Thin => Ok(CastKind::IntegerToPointer),
                _ => Err(INT_WIDE),
            },
            Src::Int | Src::Scalar if scalar(target) => {
                super::foreign::cast_kind(source, target).ok_or(CAST)
            }
            Src::Int | Src::Scalar | Src::Struct | Src::Other => Err(CAST),
            Src::Function if int => Ok(CastKind::PointerToInteger),
            Src::Function => match pointer {
                Some((_, pointee)) if self.meta(pointee) == Meta::Thin => {
                    Ok(CastKind::PointerToPointer)
                }
                Some(_) => Err(FN_WIDE),
                None => Err(CAST),
            },
            Src::Raw(_, pointee) if int => match self.meta(pointee) {
                Meta::Thin => Ok(CastKind::PointerToInteger),
                _ => Err(WIDE_INT),
            },
            Src::Raw(m1, p) => match pointer {
                Some((m2, q)) => self.raw_to_raw((m1, p), (m2, q)),
                None => Err(OPERATION),
            },
            Src::Ref(m1, r) => match pointer {
                Some((m2, q)) => self.reference_to_raw((m1, r), (m2, q)),
                None => Err(CAST),
            },
        }
    }

    /// Whether thin pointee `a` unsizes to `b` (an array to a slice,
    /// directly or as a struct's final field: its tail parameter, or its
    /// instantiated actual last field, [`Body::struct_tails`]): `None`
    /// when the pair is not unsizing-shaped, else whether the elements and
    /// the struct's other arguments agree.
    fn cast_unsizing(&mut self, mut a: TyId, mut b: TyId) -> Option<bool> {
        let mut agree = true;
        loop {
            let types = &self.cx.out.types;
            match (types.kind(a), types.kind(b)) {
                (TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }, TyKind::Slice(e)) => {
                    return Some(agree && super::assoc::same_erased(types, elem, e));
                }
                (
                    TyKind::Adt {
                        def,
                        args: ra,
                        targs: x,
                    },
                    TyKind::Adt {
                        def: d,
                        args: rb,
                        targs: y,
                    },
                ) if def == d && x != y => {
                    let Some(at) = self.cx.out.records.tail_param(types, def) else {
                        (a, b) = self.struct_tails(def, (ra, x), (rb, y))?;
                        continue;
                    };
                    let at = at as usize;
                    let (x, y) = (types.list(x), types.list(y));
                    if x.len() != y.len() || at >= x.len() {
                        return None;
                    }
                    let others = x.iter().zip(y).enumerate().filter(|&(i, _)| i != at);
                    agree &= others
                        .into_iter()
                        .all(|(_, (&p, &q))| super::assoc::same_erased(types, p, q));
                    (a, b) = (x[at], y[at]);
                }
                _ => return None,
            }
        }
    }

    fn raw_to_raw(
        &mut self,
        (m1, p): (bool, TyId),
        (m2, q): (bool, TyId),
    ) -> Result<CastKind, &'static str> {
        // The unsizing coercion the cast is first.
        if self.cx.out.types.is_sized(p)
            && let Some(agree) = self.cast_unsizing(p, q)
        {
            return match (!m1 && m2, agree) {
                (true, _) => Err(super::foreign::RAW_STRENGTHEN),
                (false, true) => Ok(CastKind::PointerToPointer),
                (false, false) => Err(INCOMPATIBLE),
            };
        }
        match (self.meta(p), self.meta(q)) {
            (Meta::Thin, Meta::Thin) => Ok(CastKind::PointerToPointer),
            (_, Meta::Thin) => Ok(CastKind::PointerToThin),
            (from, to) if from == to => Ok(CastKind::PointerToPointer),
            _ => Err(INVENT),
        }
    }

    fn reference_to_raw(
        &mut self,
        (m1, r): (bool, TyId),
        (m2, q): (bool, TyId),
    ) -> Result<CastKind, &'static str> {
        if !m1 && m2 {
            return Err(super::foreign::RAW_STRENGTHEN);
        }
        let types = &self.cx.out.types;
        if super::assoc::same_erased(types, r, q) {
            return Ok(CastKind::PointerToPointer);
        }
        if types.is_sized(r)
            && let Some(agree) = self.cast_unsizing(r, q)
        {
            return if agree {
                Ok(CastKind::PointerToPointer)
            } else {
                Err(INCOMPATIBLE)
            };
        }
        let types = &self.cx.out.types;
        match types.kind(r) {
            // An array's element pointer (rustc's array-pointer cast).
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. }
                if super::assoc::same_erased(types, elem, q) =>
            {
                Ok(CastKind::PointerToPointer)
            }
            _ => Err(INCOMPATIBLE),
        }
    }
}

impl Body<'_, '_> {
    /// The error `message` of rejected cast `node` of a `source`.
    pub(super) fn cast_error(
        &self,
        node: crate::syntax::NodeId,
        source: TyId,
        message: &'static str,
    ) -> super::TypeError {
        match self.ast.node(node).kind {
            crate::syntax::Kind::Cast { ty, .. }
                if message == OPERATION && matches!(source, ty::BOOL | ty::CHAR) =>
            {
                self.error(ty, message)
            }
            _ => self.error(node, message),
        }
    }
}
