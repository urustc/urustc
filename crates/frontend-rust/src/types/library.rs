//! Published library members (the on-demand declarations, used by trait
//! selection's method calls): items name resolution publishes without
//! syntax, whose declarations the typer states directly.
//!
//! The slice `len` is `impl<T> [T] { pub const fn len(&self) -> usize }`.
//! Its owner is an inherent impl whose `Self` template is `[T]`; name
//! resolution publishes the owner, `len` and `T` at the first member
//! named `len`, and the typer states them only when a method probe or
//! type-relative path reaches a slice ([`Cx::reach_slice_members`]): the
//! semantic view then lists `T` as the owner's parameter 0 and prints the
//! stated types before the probing body's. `len`'s only lifetime is its
//! elided, late-bound receiver lifetime. A dot call meets it among a
//! slice step's inherent candidates (an array receiver's unsized step
//! included) and a type-relative path `<[T]>::len` among the prefix's
//! inherent members; mono demands its instances like any generic item's
//! and lowering emits each as the receiver's metadata read.
//!
//! `Option` is `enum Option<T> { None, Some(T) }` and `Result` is `enum
//! Result<T, E> { Ok(T), Err(E) }`, each deriving `Clone` and `Copy` (where
//! every parameter has it, as the library declares; the reference's have no
//! comparison traits). Name resolution publishes each with its parameters and
//! each variant's value and type definitions; once a path names one, the
//! typer states its aggregate record, parameters, variants, fields and
//! constructor types in the tables a sourced enum fills from syntax, so
//! layout, patterns, coverage, constructors and cleanup treat it as any enum.
//! Its records have no file or node: the syntax readers it reaches name it by
//! definition. `Option<&T>` (a thin reference payload) is a null pointer
//! carrier (`layout::NULL_CARRIER`).
//!
//! The primitive constants (`u8::MAX`, `char::MIN`, `f32::MAX`) are
//! closed constants of their primitive type with a known value: a
//! type-relative path selects one by its prefix type before any trait
//! member (the library's inherent `impl u8`), constant evaluation reads
//! the value, and body construction reads it as any constant's. Every
//! primitive but `bool` and `str` has a `MAX`; `char` and the floats have
//! a `MIN` (an integer's is the reference's "missing value resolution").
//! `f16`'s and `f128`'s need their type's feature at the path
//! ([`Cx::allows_float`]).

use super::adt::{Adt, CLONE, CMP_TRAITS, COPY, EQ, Field, PARTIAL_EQ, Repr};
use super::discr::Value;
use super::drops::SelfInfo;
use super::generics::{ParamDecl, SIZED_BOUND};
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam, TResult};
use crate::configuration::Platform;
use crate::literal::IntTy;
use crate::names::{NONE, PUBLIC};
use crate::syntax::Shape;

/// `enum Option<T> { None, Some(T) }`.
const OPTION: &[(Shape, &[u32])] = &[(Shape::Unit, &[]), (Shape::Tuple, &[0])];
/// `enum Result<T, E> { Ok(T), Err(E) }`.
const RESULT: &[(Shape, &[u32])] = &[(Shape::Tuple, &[0]), (Shape::Tuple, &[1])];
/// `#[repr(i8)] enum Ordering { Less = -1, Equal = 0, Greater = 1 }`.
const ORDERING: &[(Shape, &[u32])] = &[(Shape::Unit, &[]), (Shape::Unit, &[]), (Shape::Unit, &[])];
/// `#[repr(u8)] enum atomic::Ordering { Relaxed, Release, Acquire,
/// AcqRel, SeqCst }`.
const ATOMIC_ORDERING: &[(Shape, &[u32])] = &[(Shape::Unit, &[] as &[u32]); 5];

/// The access of a library-private field: within no crate module.
pub const LIBRARY_PRIVATE: u32 = PUBLIC - 1;

/// The bits of primitive type `ty`'s `MAX` (or, `min`, `MIN`), in the
/// type's width: an integer's two's complement, a `char`'s scalar value,
/// a float's IEEE 754 encoding (the largest finite magnitude).
pub fn max_bits(ty: TyId, min: bool, on: Platform) -> Option<u128> {
    use crate::literal::FloatTy;
    if let Some(int) = ty::as_int(ty) {
        let width = int.bits(on) - u32::from(int.is_signed());
        let max = u128::MAX >> (128 - width);
        return Some(match (min, int.is_signed()) {
            (false, _) => max,
            (true, false) => 0,
            (true, true) => (max + 1) & (u128::MAX >> (128 - int.bits(on))),
        });
    }
    if ty == ty::CHAR {
        return Some(if min {
            0
        } else {
            u128::from(u32::from(char::MAX))
        });
    }
    // The sign bit, and the largest finite magnitude: an exponent one
    // below all ones over an all-ones significand.
    let (sign, max) = match ty::as_float(ty)? {
        FloatTy::F16 => (1 << 15, 0x7bff),
        FloatTy::F32 => (1 << 31, 0x7f7f_ffff),
        FloatTy::F64 => (1 << 63, 0x7fef_ffff_ffff_ffff),
        FloatTy::F128 => (1 << 127, (0x7ffe_u128 << 112) | ((1 << 112) - 1)),
    };
    Some(if min { sign | max } else { max })
}

/// The byte width of primitive constant type `ty`'s value.
pub fn const_bytes(ty: TyId, on: Platform) -> u32 {
    use crate::literal::FloatTy;
    match (ty::as_int(ty), ty::as_float(ty)) {
        (Some(int), _) => int.bits(on) / 8,
        (_, Some(FloatTy::F16)) => 2,
        (_, Some(FloatTy::F32)) => 4,
        (_, Some(FloatTy::F64)) => 8,
        (_, Some(FloatTy::F128)) => 16,
        _ => 4,
    }
}

impl Cx<'_> {
    /// The published `MAX` (or, `min`, `MIN`) constant of primitive type
    /// `ty`, if it has one.
    pub fn primitive_max_of(&self, ty: TyId, min: bool) -> Option<u32> {
        let index = ty.checked_sub(ty::prim(0))?;
        self.k.primitive_max(index as usize, min)
    }

    /// The type of published primitive constant `def`, if it is one.
    pub fn primitive_const(&self, def: u32) -> Option<TyId> {
        let (index, _) = self.k.primitive_const_index(def)?;
        Some(ty::prim(index as u32))
    }

    /// The value of published primitive constant `def`, if it is one.
    pub(super) fn primitive_value(&self, def: u32) -> Option<Value> {
        // An imported constant's value is its provider's.
        if self.k.imported.contains(def) {
            return self.imported_value(def);
        }
        let (index, min) = self.k.primitive_const_index(def)?;
        let ty = ty::prim(index as u32);
        let bits = max_bits(ty, min, self.platform())?;
        Some(match (ty::as_int(ty), ty::as_float(ty)) {
            (Some(int), _) => Value::Int(bits, int),
            (_, Some(float)) => super::discr::float_value(bits, float),
            _ => Value::Char(bits as u32),
        })
    }

    /// Declares the published primitive constants' types.
    pub fn declare_library(&mut self) {
        // A primitive constant is a closed constant of its primitive type.
        let lib = &self.k.library;
        for (i, (&max, &min)) in lib.primitive_max.iter().zip(&lib.primitive_min).enumerate() {
            for def in [max, min] {
                if def != NONE {
                    self.out.def_ty[def as usize] = ty::prim(i as u32);
                }
            }
        }
    }

    /// The published slice members named `name` (`(member, owner)`),
    /// stated on the first probe that reaches a slice: the reference
    /// declares the slice `len` only then (a `len` of `u8`, a user struct
    /// or an opaque receiver states nothing, `const-capture`).
    pub fn reach_slice_members(&mut self, name: &str) -> Option<(u32, u32)> {
        let member = self.slice_members(name)?;
        if self.out.def_ty[member.0 as usize] == NONE {
            self.declare_slice_len();
        }
        Some(member)
    }

    /// States `impl<T> [T] { fn len(&self) -> usize }`: its parameter,
    /// item type and inherent tables. The semantic view prints its types
    /// before the probing body's ([`LibraryTypes`]).
    fn declare_slice_len(&mut self) {
        let lib = &self.k.library;
        let (owner, len, param) = (lib.slice_len_owner, lib.slice_len, lib.slice_len_param);
        let types = &mut self.out.types;
        let start = types.len() as u32;
        let t = types.param(param, 0, true);
        let slice = types.intern(TyKind::Slice(t));
        let receiver = types.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, 0),
            referent: slice,
        });
        let params = types.intern_list(&[receiver]);
        let sig = types.intern(TyKind::Function {
            binders: 1,
            is_unsafe: false,
            c_abi: super::ty::Conv::Rust,
            params,
            result: ty::USIZE,
        });
        // Its own item type carries its identity arguments.
        let targs = types.intern_list(&[t]);
        self.out.def_ty[len as usize] = types.intern(TyKind::FnItem {
            def: len,
            sig,
            args: List::EMPTY,
            targs,
        });
        let end = types.len() as u32;
        let lib_types = &mut self.out.library_types;
        if self.semantics && lib_types.body != NONE && lib_types.body < start {
            lib_types.moved = Some((lib_types.body, start, end));
        }
        lib_types.slice = Some((owner, param, t, slice));
        let at = self.out.params.len() as u32;
        self.out.params.push(ParamDecl {
            def: param,
            term: t,
            ty: NONE,
            node: NONE,
            default: NONE,
        });
        // Every parameter has a default slot: without it every later
        // parameter read its successor's (ninth `.len()` with a defaulted
        // parameter panicked).
        self.out.param_defaults.push(NONE);
        let lifetime = self.out.lifetimes.len() as u32;
        self.out.lifetimes.push(LifetimeParam {
            def: NONE,
            early: false,
        });
        self.out.generics.entry(owner).or_default().params = (at, at + 1);
        let g = self.out.generics.entry(len).or_default();
        g.params = (at, at + 1);
        g.lifetimes = (lifetime, lifetime + 1);
        self.out.inherent.members.insert(len, owner);
        self.out.inherent.of_impl.insert(owner, vec![len]);
        self.out.inherent.selfs.insert(
            owner,
            SelfInfo {
                template: slice,
                count: 1,
            },
        );
        self.out
            .inherent
            .needs
            .insert(owner, vec![(t, SIZED_BOUND)]);
    }

    /// Declares the published library aggregates a path names (`Option`,
    /// `Result`, the comparison and atomic `Ordering`s): their records, parameters, variants, fields and
    /// constructor types. A sourced aggregate's identity is reserved
    /// first, so the library's records follow the crate's.
    pub fn declare_library_adts(&mut self) -> TResult<()> {
        let lib = &self.k.library;
        let ordering = Repr {
            int: Some(IntTy::I8),
            ..Repr::default()
        };
        // The reference's order: `Option`, `Result`, `ManuallyDrop`,
        // `AtomicU32`, the atomic `Ordering`, the comparison `Ordering`,
        // `Range`; the slice iterators come with their impls
        // ([`Cx::declare_iter_impls`]).
        let enums = [
            (lib.option_enum, lib.option_used, OPTION, Repr::default()),
            (lib.result_enum, lib.result_used, RESULT, Repr::default()),
        ];
        let orderings = [
            // A `u8` tag (the reference's `store u8 2` for `Acquire`).
            (
                lib.atomic_ordering,
                lib.atomic_used,
                ATOMIC_ORDERING,
                Repr {
                    int: Some(IntTy::U8),
                    ..Repr::default()
                },
            ),
            (lib.ordering_enum, lib.ordering_used, ORDERING, ordering),
        ];
        let manually_drop = lib.manually_drop != NONE && lib.manually_drop_used;
        for (def, used, variants, repr) in enums {
            if def != NONE && used {
                self.declare_library_enum(def, variants, repr)?;
            }
        }
        if manually_drop {
            self.declare_manually_drop()?;
        }
        self.declare_atomic_u32()?;
        for (def, used, variants, repr) in orderings {
            if def != NONE && used {
                self.declare_library_enum(def, variants, repr)?;
            }
        }
        let lib = &self.k.library;
        if lib.range != NONE && lib.range_used {
            self.declare_range();
        }
        Ok(())
    }

    /// Declares `struct Range<T> { pub start: T, pub end: T }`, a
    /// half-open range expression's type. It derives `Clone` but not
    /// `Copy` (the reference's `integer-ranges/copy-range`) and no
    /// comparison (its `r == s` is the trait obligation).
    fn declare_range(&mut self) {
        let def = self.k.library.range;
        let param = def + 1;
        let term = self.out.types.param(param, 0, true);
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let first = self.out.records.variants.len() as u32;
        self.out.records.adts.push(Adt {
            ty,
            is_enum: false,
            is_union: false,
            first,
            count: 1,
            repr: Repr::default(),
            derives: CLONE,
            file: NONE,
            node: NONE,
            module: 0,
            castable: false,
            non_exhaustive: false,
            drop: NONE,
        });
        let p = self.out.params.len() as u32;
        self.out.params.push(ParamDecl {
            def: param,
            term,
            ty: NONE,
            node: NONE,
            default: NONE,
        });
        self.out.param_defaults.push(NONE);
        self.out.param_terms.insert(param, term);
        self.out.generics.entry(def).or_default().params = (p, p + 1);
        self.push_variant(at, def, NONE, Shape::Record, NONE, NONE);
        for name in ["start", "end"] {
            let field = Field {
                ty: term,
                access: PUBLIC,
            };
            self.out.records.push_named_field(first, name, field);
        }
    }

    /// Declares `#[repr(transparent)] struct ManuallyDrop<T: ?Sized> {
    /// value: T }` (deriving `Clone` and `Copy`), whose constructor is
    /// `new` (its value argument sized as every argument is): a
    /// function item `fn(T) -> ManuallyDrop<T>` built as a tuple
    /// constructor's (the reference's `@rg.<new>.iN` takes the field and
    /// returns the aggregate). The field is private to the library, and
    /// its value is never destroyed ([`super::layout`] clears the
    /// aggregate's destruction flag).
    fn declare_manually_drop(&mut self) -> TResult<()> {
        let lib = &self.k.library;
        let (def, ctor) = (lib.manually_drop, lib.manually_drop_new);
        let param = def + 1;
        let term = self.out.types.param(param, 0, false);
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let first = self.out.records.variants.len() as u32;
        self.out.records.adts.push(Adt {
            ty,
            is_enum: false,
            is_union: false,
            first,
            count: 1,
            repr: Repr {
                transparent: true,
                ..Repr::default()
            },
            derives: CLONE | COPY | PARTIAL_EQ | EQ,
            file: NONE,
            node: NONE,
            module: 0,
            castable: false,
            non_exhaustive: false,
            drop: NONE,
        });
        let p = self.out.params.len() as u32;
        self.out.params.push(ParamDecl {
            def: param,
            term,
            ty: NONE,
            node: NONE,
            default: NONE,
        });
        self.out.param_defaults.push(NONE);
        self.out.param_terms.insert(param, term);
        self.out.generics.entry(def).or_default().params = (p, p + 1);
        self.push_variant(at, def, ctor, Shape::Record, NONE, NONE);
        let field = Field {
            ty: term,
            access: LIBRARY_PRIVATE,
        };
        self.out.records.push_named_field(first, "value", field);
        // Its tail is the parameter, as a user `struct M<T: ?Sized>`'s
        // (`fn k(_: ManuallyDrop<[u8]>)` is an unsized parameter).
        self.out
            .types
            .mark_unsized(ty, super::ty::LastField::Param(0));
        self.constructor_type(ctor)
    }

    /// Declares published library enum `def` (`Option` or `Ordering`) when
    /// no path named it, at an overloaded ordering's first use in a body
    /// (its provided `lt` calls `partial_cmp`, which returns
    /// `Option<Ordering>`; a builtin comparison's types stay as they were,
    /// type checking's `'a' < 'b'`).
    pub(super) fn declare_late_enum(&mut self, def: u32) -> TResult<()> {
        if def == NONE || self.out.def_ty[def as usize] != NONE {
            return Ok(());
        }
        let lib = &self.k.library;
        let (variants, repr) = match def {
            d if d == lib.option_enum => (OPTION, Repr::default()),
            d if d == lib.ordering_enum => (
                ORDERING,
                Repr {
                    int: Some(IntTy::I8),
                    ..Repr::default()
                },
            ),
            _ => return Ok(()),
        };
        self.declare_library_enum(def, variants, repr)
    }

    /// The first discriminant of library enum `adt` when it is not 0:
    /// `Ordering::Less` is -1 (its successors count up from it).
    pub(super) fn library_first_discriminant(&self, adt: u32) -> Option<i128> {
        let a = &self.out.records.adts[adt as usize];
        if a.file != NONE {
            return None;
        }
        let TyKind::Adt { def, .. } = self.out.types.kind(a.ty) else {
            return None;
        };
        (def == self.k.library.ordering_enum).then_some(-1)
    }

    /// Declares library enum `def` with `variants` (each a shape and its
    /// fields' parameter indices) and representation `repr`. Name
    /// resolution's order: the enum, its type parameters, then each
    /// variant's value and type definitions.
    fn declare_library_enum(
        &mut self,
        def: u32,
        variants: &[(Shape, &[u32])],
        repr: Repr,
    ) -> TResult<()> {
        let count = variants
            .iter()
            .flat_map(|v| v.1)
            .max()
            .map_or(0, |&i| i + 1);
        let terms: Vec<_> = (0..count)
            .map(|i| self.out.types.param(def + 1 + i, i, true))
            .collect();
        let ty = self.out.types.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs: List::EMPTY,
        });
        self.out.def_ty[def as usize] = ty;
        let at = self.out.records.adts.len() as u32;
        self.out.records.of_def.insert(def, at);
        let first = self.out.records.variants.len() as u32;
        self.out.records.adts.push(Adt {
            ty,
            is_enum: true,
            is_union: false,
            first,
            count: variants.len() as u32,
            repr,
            // `Ordering` alone derives the orderings (`Some(1u8) < None`
            // is the reference's trait obligation error); equality holds
            // for each when it does for its arguments.
            derives: match def == self.k.library.ordering_enum {
                true => CLONE | COPY | CMP_TRAITS,
                false => CLONE | COPY | PARTIAL_EQ | EQ,
            },
            file: NONE,
            node: NONE,
            module: 0,
            // A field-less enum's values cast (`Ordering::Less as i8`).
            castable: variants.iter().all(|v| v.0 == Shape::Unit),
            non_exhaustive: false,
            drop: NONE,
        });
        let p = self.out.params.len() as u32;
        for (i, &term) in terms.iter().enumerate() {
            let param = def + 1 + i as u32;
            self.out.params.push(ParamDecl {
                def: param,
                term,
                ty: NONE,
                node: NONE,
                default: NONE,
            });
            self.out.param_defaults.push(NONE);
            self.out.param_terms.insert(param, term);
        }
        self.out.generics.entry(def).or_default().params = (p, p + count);
        let mut ctors = Vec::with_capacity(variants.len());
        for (i, &(shape, fields)) in variants.iter().enumerate() {
            let value = def + 1 + count + 2 * i as u32;
            self.push_variant(at, value + 1, value, shape, NONE, NONE);
            let field = self.out.records.fields.len() as u32;
            for &index in fields {
                self.out.records.fields.push(Field {
                    ty: terms[index as usize],
                    access: PUBLIC,
                });
                self.out.records.field_names.push(NONE);
            }
            let variant = &mut self.out.records.variants[(first + i as u32) as usize];
            variant.first = field;
            variant.count = fields.len() as u32;
            ctors.push(value);
        }
        for ctor in ctors {
            self.constructor_type(ctor)?;
        }
        Ok(())
    }

    /// Whether `def` is a published library member without syntax.
    pub fn is_library_member(&self, def: u32) -> bool {
        def != NONE
            && (def == self.k.library.slice_len
                || def == self.k.library.ord_cmp()
                || self.atomic_method(def).is_some())
    }

    /// The published inherent members named `name` of a slice
    /// (`(member, owner)`), stated or not.
    fn slice_members(&self, name: &str) -> Option<(u32, u32)> {
        let lib = &self.k.library;
        let methods = &self.out.slice_methods;
        match name {
            "len" => (lib.slice_len != NONE).then_some((lib.slice_len, lib.slice_len_owner)),
            // The slice iterators', stated with their impls.
            "iter" if methods[3] != NONE => Some((methods[3], lib.slice_impls[3])),
            "iter_mut" if methods[7] != NONE => Some((methods[7], lib.slice_impls[7])),
            _ => None,
        }
    }

    /// The semantic view's parameter record and definition types of the
    /// stated slice `len`'s owner (`Self` is `[T]`) and parameter `T`.
    pub(super) fn library_param_records(
        &self,
        params: &mut Vec<super::semantic::Param>,
        defs: &mut Vec<(u32, TyId)>,
    ) {
        self.fn_param_records(params, defs);
        if let Some((owner, param, t, slice)) = self.out.library_types.slice {
            params.push(super::semantic::Param {
                owner,
                binding: param,
                arg: super::semantic::Arg::Type(t),
                default: NONE,
            });
            defs.extend([(owner, slice), (param, t)]);
        }
    }
}

/// Where the semantic view prints the lazily stated slice `len`'s types:
/// the reference states it before typing the first body whose probe
/// reaches a slice (after the earlier bodies' types, before that body's
/// own), so the view moves the types interned at the probe to that
/// body's start.
pub struct LibraryTypes {
    /// The table's extent when the body being typed started ([`NONE`]
    /// outside bodies).
    pub body: u32,
    /// `(body start, stated start, stated end)` once stated in a body.
    pub moved: Option<(u32, u32, u32)>,
    /// `(crate start, library start, library end)`: the types the
    /// library's declarations interned after the crate's own declarations
    /// had begun, which the reference interns first (probes: `struct S;
    /// ... Option<S>` prints `Option`'s records before `S`).
    pub declared: Option<(u32, u32, u32)>,
    /// The stated `len`'s owner, parameter definition, parameter type and
    /// `Self` template (`[T]`): the view's parameter and definition rows.
    pub slice: Option<(u32, u32, TyId, TyId)>,
}

impl Default for LibraryTypes {
    fn default() -> LibraryTypes {
        LibraryTypes {
            body: NONE,
            moved: None,
            declared: None,
            slice: None,
        }
    }
}

impl LibraryTypes {
    /// The semantic view's print order of type ids `0..len`: the library's
    /// declarations before the crate's, and the stated library types
    /// before the probing body's. Each move prints a later range at an
    /// earlier position; the ranges are disjoint.
    pub fn print_order(&self, len: u32) -> impl Iterator<Item = u32> {
        let mut moves: Vec<(u32, u32, u32)> = [self.declared, self.moved]
            .into_iter()
            .flatten()
            .filter(|&(to, start, end)| to < start && start < end && end <= len)
            .collect();
        moves.sort_unstable();
        let mut order = Vec::with_capacity(len as usize);
        let (mut next, mut ty) = (0, 0);
        while ty < len {
            while let Some(&(to, start, end)) = moves.get(next).filter(|m| m.0 <= ty) {
                debug_assert!(to <= ty);
                order.extend(start..end);
                next += 1;
            }
            match moves
                .iter()
                .find(|&&(_, start, end)| (start..end).contains(&ty))
            {
                Some(&(_, _, end)) => ty = end,
                None => {
                    order.push(ty);
                    ty += 1;
                }
            }
        }
        order.into_iter()
    }
}
