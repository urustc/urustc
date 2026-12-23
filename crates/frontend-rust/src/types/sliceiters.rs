//! The library slice iterators (PA26): `slice::Iter<'a, T>` and
//! `slice::IterMut<'a, T>` with their impls, stated without syntax once
//! PA6 publishes them ([`crate::names::Crate::ensure_for_loop`]).
//!
//! The reference's declarations (probes `student.tests/pa26/l153/slice`):
//!
//! - `struct Iter<'a, T> { value: &'a [T] }` (the field private to the
//!   library; not `Copy`), `IterMut` over `&'a mut [T]`;
//! - `impl<'a, T> IntoIterator for &'a [T]` and `impl<'a, T, const N:
//!   usize> IntoIterator for &'a [T; N]`, each `type Item = &'a T; type
//!   IntoIter = Iter<'a, T>; fn into_iter(self) -> Iter<'a, T>`;
//! - `impl<'a, T> Iterator for Iter<'a, T> { type Item = &'a T; fn
//!   next(&mut self) -> Option<&'a T> }`;
//! - `impl<T> [T] { fn iter(&self) -> Iter<'_, T> }`;
//! - the same four for `IterMut` over `&'a mut`.
//!
//! The impls are indexed with the source impls as the other library
//! impls ([`super::itertraits`]); `iter` and `iter_mut` are the slice's
//! inherent members beside `len` ([`Cx::reach_slice_members`]). Each
//! method's instances are library procedures ([`super::CmpBody`]).

use super::adt::{Adt, Field, Repr};
use super::generics::ParamDecl;
use super::library::LIBRARY_PRIVATE;
use super::traits::{ImplDecl, TraitRef};
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam};
use crate::names::NONE;
use crate::names::library::LibTrait;
use crate::syntax::Shape;

/// The slice impl kinds, in [`crate::names::library::Library::slice_impls`]
/// order (four for `Iter`, then four for `IterMut`).
const INTO_ARRAY: usize = 1;
const NEXT: usize = 2;

impl Cx<'_> {
    /// Declares the published slice iterators' aggregates.
    pub(super) fn declare_slice_iters(&mut self) {
        let lib = &self.k.library;
        for (def, mutable) in [(lib.slice_iter, false), (lib.slice_iter_mut, true)] {
            if def != NONE {
                self.declare_slice_iter(def, mutable);
            }
        }
    }

    /// `struct Iter<'a, T> { value: &'a [T] }` (or `IterMut`'s `&'a mut
    /// [T]`): its lifetime and type parameters, one record variant and
    /// its library-private field. Variance and the inferred `T: 'a` follow
    /// from the field ([`super::variance`]).
    fn declare_slice_iter(&mut self, def: u32, mutable: bool) {
        let (lifetime, param) = (def + 1, def + 2);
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
            // `Iter` is `Clone` whatever its element (not `Copy`);
            // `IterMut` neither.
            derives: if mutable {
                0
            } else {
                super::adt::CLONE | super::adt::FREE_ARGS
            },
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
        let l = self.out.lifetimes.len() as u32;
        self.out.lifetimes.push(LifetimeParam {
            def: lifetime,
            early: true,
        });
        let g = self.out.generics.entry(def).or_default();
        g.params = (p, p + 1);
        g.lifetimes = (l, l + 1);
        self.push_variant(at, def, NONE, Shape::Record, NONE, NONE);
        let types = &mut self.out.types;
        let slice = types.intern(TyKind::Slice(term));
        let field_ty = types.intern(TyKind::Reference {
            mutable,
            region: Region::bound(0, 0),
            referent: slice,
        });
        let field = Field {
            ty: field_ty,
            access: LIBRARY_PRIVATE,
        };
        self.out.records.push_named_field(first, "value", field);
    }

    /// States the eight slice iterator impls once the iteration traits
    /// and the iterators are typed.
    pub(super) fn declare_slice_impls(&mut self, iterator: LibTrait, into: LibTrait) {
        let lib = &self.k.library;
        let (iters, impls) = ([lib.slice_iter, lib.slice_iter_mut], lib.slice_impls);
        if impls[0] == NONE
            || iters
                .iter()
                .any(|&d| d == NONE || self.out.def_ty[d as usize] == NONE)
        {
            return;
        }
        for (k, &self_def) in impls.iter().enumerate() {
            let mutable = k >= 4;
            if k == 4 {
                self.declare_ptr_read();
            }
            let adt = iters[usize::from(mutable)];
            self.out.slice_methods[k] = match k % 4 {
                3 => self.declare_slice_inherent(self_def, adt, mutable),
                kind => self.declare_slice_impl(self_def, (kind, mutable), adt, (iterator, into)),
            };
        }
    }

    /// `unsafe fn read<T>(src: *const T) -> T` of `core::ptr`, published
    /// with `IterMut` (its `next` reads through it): its item type.
    fn declare_ptr_read(&mut self) {
        let read = self.k.library.ptr_read;
        if read == NONE {
            return;
        }
        let param = read + 1;
        let (t, decl) = self.slice_param(param, 0, false);
        self.slice_generics(read, &[decl]);
        let types = &mut self.out.types;
        let pointer = types.intern(TyKind::Pointer {
            mutable: false,
            pointee: t,
        });
        let params = types.intern_list(&[pointer]);
        let sig = types.intern(TyKind::Function {
            binders: 0,
            is_unsafe: true,
            c_abi: super::ty::Conv::Rust,
            params,
            result: t,
        });
        let targs = types.intern_list(&[t]);
        self.out.def_ty[read as usize] = types.intern(TyKind::FnItem {
            def: read,
            sig,
            args: List::EMPTY,
            targs,
        });
    }

    /// The semantic view of library impl method `def`'s signature
    /// `fn(params) -> result` with `binders` lifetimes, its impl's early
    /// lifetimes outside ([`Cx::intern_early_view`]), after its item.
    pub(super) fn library_early_view(
        &mut self,
        def: u32,
        binders: u32,
        params: &[TyId],
        result: TyId,
    ) {
        let callable = super::foreign::Callable {
            c_abi: super::ty::Conv::Rust,
            is_unsafe: false,
        };
        self.intern_early_view(def, &[], binders, params, result, callable);
    }

    /// A type parameter `T` (ordinal `index`) of library item `owner`:
    /// its term, pushed to the parameter table.
    pub(super) fn slice_param(&mut self, def: u32, index: u32, konst: bool) -> (TyId, ParamDecl) {
        let term = match konst {
            true => self.out.types.intern(TyKind::ConstParam {
                def,
                index,
                ty: ty::USIZE,
            }),
            false => self.out.types.param(def, index, true),
        };
        self.out.param_terms.insert(def, term);
        let decl = ParamDecl {
            def,
            term,
            ty: if konst { ty::USIZE } else { NONE },
            node: NONE,
            default: NONE,
        };
        (term, decl)
    }

    /// Records parameter declarations `decls` as `owner`'s.
    pub(super) fn slice_generics(&mut self, owner: u32, decls: &[ParamDecl]) {
        let first = self.out.params.len() as u32;
        for &decl in decls {
            self.out.params.push(decl);
            self.out.param_defaults.push(NONE);
        }
        self.out.generics.entry(owner).or_default().params = (first, first + decls.len() as u32);
    }

    /// Method `def`'s lifetimes: its impl's lifetime `impl_lifetime`
    /// first, early bound (unless [`NONE`]), then a late-bound one (its
    /// elided receiver's) when `late`, as a source impl method's
    /// ([`Cx::signature_with`]: the signature's binder indices count the
    /// impl's lifetimes first). Each use instantiates the impl's lifetime
    /// afresh (PA15).
    pub(super) fn slice_method_lifetimes(&mut self, def: u32, impl_lifetime: u32, late: bool) {
        let first = self.out.lifetimes.len() as u32;
        if impl_lifetime != NONE {
            self.out.lifetimes.push(LifetimeParam {
                def: impl_lifetime,
                early: true,
            });
        }
        if late {
            self.out.lifetimes.push(LifetimeParam {
                def: NONE,
                early: false,
            });
        }
        self.out.generics.entry(def).or_default().lifetimes =
            (first, self.out.lifetimes.len() as u32);
    }

    /// `fn(params) -> result` with `binders` late-bound lifetimes, as
    /// method `def`'s item type over `targs`.
    pub(super) fn slice_fn_item(
        &mut self,
        def: u32,
        (params, result): (&[TyId], TyId),
        binders: u16,
        targs: List,
    ) {
        let types = &mut self.out.types;
        let params = types.intern_list(params);
        let sig = types.intern(TyKind::Function {
            binders,
            is_unsafe: false,
            c_abi: super::ty::Conv::Rust,
            params,
            result,
        });
        self.out.def_ty[def as usize] = types.intern(TyKind::FnItem {
            def,
            sig,
            args: List::EMPTY,
            targs,
        });
    }

    /// One trait impl of the slice iterators: `IntoIterator` for `&'a
    /// [T]` or `&'a [T; N]`, or `Iterator` for the iterator (`kind`),
    /// over `IterMut` when `mutable`. Returns its method.
    fn declare_slice_impl(
        &mut self,
        self_def: u32,
        (kind, mutable): (usize, bool),
        adt: u32,
        (iterator, into): (LibTrait, LibTrait),
    ) -> u32 {
        // `Self`, `T`, `'a`, then `N` for an array.
        let (t, decl) = self.slice_param(self_def + 1, 0, false);
        let lifetime = self_def + 2;
        let mut decls = vec![decl];
        let mut targs_items = vec![t];
        let mut next_def = self_def + 3;
        let mut len = NONE;
        if kind == INTO_ARRAY {
            let (n, decl) = self.slice_param(self_def + 3, 1, true);
            decls.push(decl);
            targs_items.push(n);
            len = n;
            next_def += 1;
        }
        self.slice_generics(self_def, &decls);
        let l = self.out.lifetimes.len() as u32;
        self.out.lifetimes.push(LifetimeParam {
            def: lifetime,
            early: true,
        });
        self.out.generics.entry(self_def).or_default().lifetimes = (l, l + 1);
        let a = Region::bound(0, 0);
        let types = &mut self.out.types;
        let targs = types.intern_list(&targs_items);
        // The reference's unit: `T`, `[T]`, `&'a T`, the iterator, then
        // the target (probes `student.tests/pa26/l157`).
        let slice = types.intern(TyKind::Slice(t));
        let item = types.intern(TyKind::Reference {
            mutable,
            region: a,
            referent: t,
        });
        let iter_targs = types.intern_list(&[t]);
        let region_args = types.intern_list(&[a.raw()]);
        let iter_ty = types.intern(TyKind::Adt {
            def: adt,
            args: region_args,
            targs: iter_targs,
        });
        let subject = match kind {
            NEXT => iter_ty,
            _ => {
                let referent = match kind {
                    INTO_ARRAY => types.array_of(t, len),
                    _ => slice,
                };
                types.intern(TyKind::Reference {
                    mutable,
                    region: a,
                    referent,
                })
            }
        };
        let self_list = types.intern_list(&[subject]);
        let (tr, assoc_defined, values, method) = match kind {
            NEXT => (iterator, vec![next_def], vec![item], next_def + 1),
            _ => (
                into,
                vec![next_def, next_def + 1],
                vec![item, iter_ty],
                next_def + 2,
            ),
        };
        let assoc: Vec<(u32, u32)> = assoc_defined
            .iter()
            .enumerate()
            .map(|(i, &own)| (tr.output + i as u32, own))
            .collect();
        for (i, &own) in assoc_defined.iter().enumerate() {
            self.out.def_ty[own as usize] = values[i];
            self.out.traits.assoc_ty.insert(own, values[i]);
        }
        match kind {
            NEXT => {
                let types = &mut self.out.types;
                let receiver = types.intern(TyKind::Reference {
                    mutable: true,
                    region: Region::bound(0, 1),
                    referent: subject,
                });
                let item_list = types.intern_list(&[item]);
                let option = types.intern(TyKind::Adt {
                    def: self.k.library.option_enum,
                    args: List::EMPTY,
                    targs: item_list,
                });
                self.slice_fn_item(method, (&[receiver], option), 2, targs);
                self.slice_method_lifetimes(method, lifetime, true);
                self.library_early_view(method, 2, &[receiver], option);
            }
            _ => {
                self.slice_fn_item(method, (&[subject], iter_ty), 1, targs);
                self.slice_method_lifetimes(method, lifetime, false);
                self.library_early_view(method, 1, &[subject], iter_ty);
            }
        }
        self.slice_generics(method, &decls);
        let start = self.out.traits.preds.len() as u32;
        let traits = &mut self.out.traits;
        traits.pred_range.insert(self_def, (start, start));
        traits.selfs.insert(
            self_def,
            super::drops::SelfInfo {
                template: subject,
                count: 1,
            },
        );
        let at = traits.impls.len() as u32;
        traits.impl_of.insert(self_def, at);
        traits.library_impls.insert(at, ());
        traits.impl_member.insert(method, at);
        for &own in &assoc_defined {
            traits.impl_assoc.insert(own, at);
        }
        traits.impls.push(ImplDecl {
            self_def,
            tref: TraitRef {
                def: tr.def,
                args: List::EMPTY,
                targs: self_list,
            },
            members: vec![(tr.method, method)],
            defined: vec![method],
            assoc_defined,
            assoc,
            consts_defined: Vec::new(),
            consts: Vec::new(),
            lifetimes: 1,
        });
        method
    }

    /// `impl<T> [T] { fn iter(&self) -> Iter<'_, T> }` (or `iter_mut`
    /// over `&mut`): an inherent impl of the slice, as `len`'s. Returns
    /// its method.
    fn declare_slice_inherent(&mut self, owner: u32, adt: u32, mutable: bool) -> u32 {
        let method = owner + 2;
        let (t, decl) = self.slice_param(owner + 1, 0, false);
        self.slice_generics(owner, &[decl]);
        let r = Region::bound(0, 0);
        let types = &mut self.out.types;
        // The reference's unit: `T`, `[T]`, `&'a T`, the iterator, then
        // the receiver.
        let slice = types.intern(TyKind::Slice(t));
        types.intern(TyKind::Reference {
            mutable,
            region: r,
            referent: t,
        });
        let targs = types.intern_list(&[t]);
        let region_args = types.intern_list(&[r.raw()]);
        let result = types.intern(TyKind::Adt {
            def: adt,
            args: region_args,
            targs,
        });
        let receiver = types.intern(TyKind::Reference {
            mutable,
            region: r,
            referent: slice,
        });
        self.slice_fn_item(method, (&[receiver], result), 1, targs);
        self.slice_generics(method, &[decl]);
        self.slice_method_lifetimes(method, NONE, true);
        self.out.inherent.members.insert(method, owner);
        self.out.inherent.of_impl.insert(owner, vec![method]);
        self.out.inherent.selfs.insert(
            owner,
            super::drops::SelfInfo {
                template: slice,
                count: 1,
            },
        );
        self.out
            .inherent
            .needs
            .insert(owner, vec![(t, super::generics::SIZED_BOUND)]);
        method
    }
}
