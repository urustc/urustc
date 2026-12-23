//! The library iteration traits as stated traits (PA26): `Iterator` and
//! `IntoIterator` of `iter`, which PA6 publishes whole at the first
//! demand ([`crate::names::Crate::ensure_iter`]).
//!
//! Each is a trait declaration as the operator traits are
//! ([`super::libtraits`]), stated without syntax (the reference's types
//! view, probes `student.tests/pa26/l152/iter`):
//!
//! - `Iterator`: `type Item;` and `fn next(&mut self) ->
//!   Option<Self::Item>`;
//! - `IntoIterator`: `type Item;`, `type IntoIter: Iterator<Item =
//!   Self::Item>;` and `fn into_iter(self) -> Self::IntoIter`.
//!
//! A source impl of one is checked, selected and normalized as any trait
//! impl (PA19, PA20).

use super::generics::{ParamDecl, SIZED_BOUND};
use super::traits::{TraitDecl, TraitPred, TraitRef};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam};
use crate::names::NONE;
use crate::names::library::{ITER_INTO, ITER_ITERATOR, LibTrait, LibTraitKind, RANGE_INTS};

impl Cx<'_> {
    /// Registers iteration trait `t` as a trait declaration with its
    /// method and associated types (called in definition order).
    pub(super) fn find_iter_trait(&mut self, t: LibTrait) {
        let LibTraitKind::Iter(which) = t.kind else {
            return;
        };
        self.out.library_traits.insert(t.def, t);
        let assoc: Vec<u32> = match which {
            ITER_INTO => vec![t.output, t.output + 1],
            _ => vec![t.output],
        };
        let traits = &mut self.out.traits;
        let at = traits.decls.len() as u32;
        traits.of_def.insert(t.def, at);
        traits.of_self.insert(t.self_def, at);
        traits.decls.push(TraitDecl {
            def: t.def,
            self_def: t.self_def,
            self_term: NONE,
            members: vec![t.method],
            assoc: assoc.clone(),
            consts: Vec::new(),
            lifetimes: 0,
            checked: true,
            auto: false,
            lang: None,
        });
        let name = self.k.defs[t.method as usize].name.0;
        traits.member_of.insert(t.method, at);
        traits.member_named.entry((t.def, name)).or_insert(t.method);
        traits
            .members_by_name
            .entry(name)
            .or_default()
            .push(t.method);
        for a in assoc {
            let name = self.k.defs[a as usize].name.0;
            traits.assoc_of.insert(a, at);
            traits.assoc_named.entry((t.def, name)).or_insert(a);
        }
    }

    /// States iteration trait `t`'s `Self` parameter, associated types
    /// (sized; `IntoIter: Iterator<Item = Self::Item>`) and method
    /// signature.
    pub(super) fn declare_iter_trait(&mut self, t: LibTrait, own: ParamDecl) {
        let LibTraitKind::Iter(which) = t.kind else {
            return;
        };
        let first = self.out.params.len() as u32;
        let self_term = own.term;
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        let end = first + 1;
        self.out.generics.entry(t.def).or_default().params = (first, end);
        self.out.traits.selfs.insert(
            t.self_def,
            super::drops::SelfInfo {
                template: self_term,
                count: 0,
            },
        );
        let targs = self.out.types.intern_list(&[self_term]);
        let item = self.iter_projection(t.output, t.def, targs);
        self.out.def_ty[t.output as usize] = item;
        self.out.records.assoc_bits.insert(t.output, SIZED_BOUND);
        let result = match which {
            ITER_INTO => {
                let alias = t.output + 1;
                let into_iter = self.iter_projection(alias, t.def, targs);
                self.out.def_ty[alias as usize] = into_iter;
                self.out.records.assoc_bits.insert(alias, SIZED_BOUND);
                // `type IntoIter: Iterator<Item = Self::Item>`: the bound,
                // then its equality, whose projection the reference
                // interns (`<Self::IntoIter as Iterator>::Item`).
                if let Some(iterator) = self.k.library.iter_trait(ITER_ITERATOR) {
                    let subject = self.out.types.intern_list(&[into_iter]);
                    if self.semantics {
                        self.iter_projection(iterator.output, iterator.def, subject);
                    }
                    let equality = self.out.types.intern_list(&[into_iter, item]);
                    let start = self.out.traits.preds.len() as u32;
                    for (def, targs) in [(iterator.def, subject), (iterator.output, equality)] {
                        self.out.traits.push_pred(TraitPred {
                            tref: TraitRef {
                                def,
                                args: List::EMPTY,
                                targs,
                            },
                            file: NONE,
                            node: NONE,
                        });
                    }
                    let stop = self.out.traits.preds.len() as u32;
                    self.out.traits.pred_range.insert(alias, (start, stop));
                }
                into_iter
            }
            _ => {
                let option = self.k.library.option_enum;
                let targs = self.out.types.intern_list(&[item]);
                self.out.types.intern(TyKind::Adt {
                    def: option,
                    args: List::EMPTY,
                    targs,
                })
            }
        };
        let (binders, param) = match which {
            ITER_ITERATOR => {
                let receiver = self.out.types.intern(TyKind::Reference {
                    mutable: true,
                    region: Region::bound(0, 0),
                    referent: self_term,
                });
                (1u16, receiver)
            }
            _ => (0, self_term),
        };
        let types = &mut self.out.types;
        let params = types.intern_list(&[param]);
        let sig = types.intern(TyKind::Function {
            binders,
            is_unsafe: false,
            c_abi: super::ty::Conv::Rust,
            params,
            result,
        });
        self.out.def_ty[t.method as usize] = types.intern(TyKind::FnItem {
            def: t.method,
            sig,
            args: List::EMPTY,
            targs,
        });
        // The method's parameters are its trait's; its receiver lifetime
        // is late-bound.
        let at = self.out.params.len() as u32;
        let p = self.out.params[first as usize];
        self.out.params.push(p);
        self.out.param_defaults.push(NONE);
        let g = self.out.generics.entry(t.method).or_default();
        g.params = (at, at + 1);
        if binders == 1 {
            let lifetime = self.out.lifetimes.len() as u32;
            self.out.lifetimes.push(LifetimeParam {
                def: NONE,
                early: false,
            });
            self.out.generics.entry(t.method).or_default().lifetimes = (lifetime, lifetime + 1);
        }
    }

    /// The formal projection of associated type `def` of trait `owner`
    /// over `targs`.
    fn iter_projection(&mut self, def: u32, owner: u32, targs: List) -> TyId {
        self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args: List::EMPTY,
            targs,
        })
    }
}

impl Cx<'_> {
    /// The number of lifetimes of the impl with `Self` definition
    /// `self_def`: a source impl's frame's, a library trait impl's stated
    /// count (PA26: `IntoIterator for &'a [T]`'s `'a`, which a selection
    /// through it binds afresh at each use).
    pub(super) fn impl_lifetime_count(&self, self_def: u32) -> u32 {
        if let Some(f) = self.impl_frames.get(&self_def) {
            return f.count;
        }
        // A library impl's and an imported one's are stated (PA31).
        match self.out.traits.impl_of.get(&self_def) {
            Some(&at)
                if self.out.traits.library_impls.contains_key(&at)
                    || self.k.imported.contains(self_def) =>
            {
                self.out.traits.impls[at as usize].lifetimes
            }
            _ => 0,
        }
    }

    /// Whether trait impl `at` is one of the library's (no source).
    pub(super) fn is_library_impl(&self, at: u32) -> bool {
        let self_def = self.out.traits.impls[at as usize].self_def;
        self.k.defs[self_def as usize].file == NONE
    }

    /// States the library's iteration impls once their traits are typed,
    /// after the source impls (the definition order):
    ///
    /// - `impl<I: Iterator> IntoIterator for I { type Item = I::Item;
    ///   type IntoIter = I; fn into_iter(self) -> I }`;
    /// - `impl<'a, I: Iterator + ?Sized> Iterator for &'a mut I { type
    ///   Item = I::Item; fn next(&mut self) -> Option<I::Item> }`.
    ///
    /// Each is indexed with the source impls ([`Cx::index_library_impl`]).
    pub(super) fn declare_iter_impls(&mut self) {
        let lib = &self.k.library;
        let (Some(iterator), Some(into)) =
            (lib.iter_trait(ITER_ITERATOR), lib.iter_trait(ITER_INTO))
        else {
            return self.declare_slice_iters();
        };
        if !self.out.library_traits.contains_key(&iterator.def)
            || !self.out.library_traits.contains_key(&into.def)
        {
            return self.declare_slice_iters();
        }
        self.declare_blanket_iter_impls(iterator, into);
        self.declare_range_impls(iterator);
        // The slice iterators' aggregates come with their impls, after the
        // intrinsics (PA28 audit `audit170/fw2`: `AtomicU32::load` is
        // `t38` beside a `for` loop over `&mut a`).
        self.declare_slice_iters();
        self.declare_slice_impls(iterator, into);
    }

    /// States the library's twelve `impl Iterator for Range<int> { type
    /// Item = int; fn next(&mut self) -> Option<int> }` (PA26: the
    /// reference's concrete impls, one per integer type, no `Step`), once
    /// a declared `Range` has them published.
    fn declare_range_impls(&mut self, iterator: LibTrait) {
        let lib = &self.k.library;
        let (range, base) = (lib.range, lib.range_impls);
        if base == NONE || range == NONE || self.out.def_ty[range as usize] == NONE {
            return;
        }
        let option = self.k.library.option_enum;
        self.out.range_impls = base;
        for (k, &int) in RANGE_INTS.iter().enumerate() {
            let self_def = base + 3 * k as u32;
            let (item_def, method) = (self_def + 1, self_def + 2);
            let it = super::ty::int_ty(int);
            let types = &mut self.out.types;
            let targs = types.intern_list(&[it]);
            let subject = types.intern(TyKind::Adt {
                def: range,
                args: List::EMPTY,
                targs,
            });
            let self_list = types.intern_list(&[subject]);
            let receiver = types.intern(TyKind::Reference {
                mutable: true,
                region: Region::bound(0, 0),
                referent: subject,
            });
            let result = types.intern(TyKind::Adt {
                def: option,
                args: List::EMPTY,
                targs,
            });
            let params = types.intern_list(&[receiver]);
            let sig = types.intern(TyKind::Function {
                binders: 1,
                is_unsafe: false,
                c_abi: super::ty::Conv::Rust,
                params,
                result,
            });
            self.out.def_ty[method as usize] = types.intern(TyKind::FnItem {
                def: method,
                sig,
                args: List::EMPTY,
                targs: List::EMPTY,
            });
            self.out.def_ty[item_def as usize] = it;
            let start = self.out.traits.preds.len() as u32;
            let traits = &mut self.out.traits;
            traits.pred_range.insert(self_def, (start, start));
            traits.assoc_ty.insert(item_def, it);
            traits.selfs.insert(
                self_def,
                super::drops::SelfInfo {
                    template: subject,
                    count: 0,
                },
            );
            self.out.generics.entry(self_def).or_default();
            // `next`'s receiver lifetime is late-bound.
            let lifetime = self.out.lifetimes.len() as u32;
            self.out.lifetimes.push(LifetimeParam {
                def: NONE,
                early: false,
            });
            self.out.generics.entry(method).or_default().lifetimes = (lifetime, lifetime + 1);
            let at = self.out.traits.impls.len() as u32;
            let traits = &mut self.out.traits;
            traits.impl_of.insert(self_def, at);
            traits.library_impls.insert(at, ());
            traits.impl_member.insert(method, at);
            traits.impl_assoc.insert(item_def, at);
            traits.impls.push(super::traits::ImplDecl {
                self_def,
                tref: TraitRef {
                    def: iterator.def,
                    args: List::EMPTY,
                    targs: self_list,
                },
                members: vec![(iterator.method, method)],
                defined: vec![method],
                assoc_defined: vec![item_def],
                assoc: vec![(iterator.output, item_def)],
                consts_defined: Vec::new(),
                consts: Vec::new(),
                lifetimes: 0,
            });
        }
    }

    /// The blanket `IntoIterator` impl and `&mut I`'s `Iterator` impl.
    fn declare_blanket_iter_impls(&mut self, iterator: LibTrait, into: LibTrait) {
        for which in [ITER_INTO, ITER_ITERATOR] {
            let self_def = self.k.library.iter_impl(which);
            let (t, param, lifetime) = match which {
                ITER_INTO => (into, self_def + 1, NONE),
                _ => (iterator, self_def + 1, self_def + 2),
            };
            let first_member = self_def + 2 + u32::from(lifetime != NONE);
            // `I`: sized for `IntoIterator`'s impl, `?Sized` behind the
            // reference.
            let first = self.out.params.len() as u32;
            let term = self.out.types.param(param, 0, which == ITER_INTO);
            self.out.param_terms.insert(param, term);
            let decl = ParamDecl {
                def: param,
                term,
                ty: NONE,
                node: NONE,
                default: NONE,
            };
            self.out.params.push(decl);
            self.out.param_defaults.push(NONE);
            let g = self.out.generics.entry(self_def).or_default();
            g.params = (first, first + 1);
            let lifetimes = u32::from(lifetime != NONE);
            if lifetimes == 1 {
                let at = self.out.lifetimes.len() as u32;
                self.out.lifetimes.push(LifetimeParam {
                    def: lifetime,
                    early: true,
                });
                self.out.generics.entry(self_def).or_default().lifetimes = (at, at + 1);
            }
            let subject = match which {
                ITER_INTO => term,
                _ => self.out.types.intern(TyKind::Reference {
                    mutable: true,
                    region: Region::bound(0, 0),
                    referent: term,
                }),
            };
            let targs = self.out.types.intern_list(&[subject]);
            let tref = TraitRef {
                def: t.def,
                args: List::EMPTY,
                targs,
            };
            // `I: Iterator`.
            let start = self.out.traits.preds.len() as u32;
            let bound = self.out.types.intern_list(&[term]);
            self.out.traits.push_pred(TraitPred {
                tref: TraitRef {
                    def: iterator.def,
                    args: List::EMPTY,
                    targs: bound,
                },
                file: NONE,
                node: NONE,
            });
            self.out
                .traits
                .pred_range
                .insert(self_def, (start, start + 1));
            self.out.traits.selfs.insert(
                self_def,
                super::drops::SelfInfo {
                    template: subject,
                    count: lifetimes,
                },
            );
            // The associated types: `Item` is `I::Item`, `IntoIter` is
            // `I`.
            let item = self.iter_projection(iterator.output, iterator.def, bound);
            let (assoc_defined, assoc, method): (Vec<u32>, Vec<(u32, u32)>, u32) = match which {
                ITER_INTO => (
                    vec![first_member, first_member + 1],
                    vec![
                        (into.output, first_member),
                        (into.output + 1, first_member + 1),
                    ],
                    first_member + 2,
                ),
                _ => (
                    vec![first_member],
                    vec![(iterator.output, first_member)],
                    first_member + 1,
                ),
            };
            let values = [item, term];
            for (i, &own) in assoc_defined.iter().enumerate() {
                self.out.def_ty[own as usize] = values[i];
                self.out.traits.assoc_ty.insert(own, values[i]);
            }
            // The method: `fn(I) -> I` or `fn(&mut &'a mut I) ->
            // Option<I::Item>`.
            // `next`'s binder counts the impl's `'a` first (a source impl
            // method's indices, [`Cx::signature_with`]).
            let (binders, param_ty, result) = match which {
                ITER_INTO => (0u16, term, term),
                _ => {
                    let receiver = self.out.types.intern(TyKind::Reference {
                        mutable: true,
                        region: Region::bound(0, 1),
                        referent: subject,
                    });
                    let option = self.k.library.option_enum;
                    let item_list = self.out.types.intern_list(&[item]);
                    let result = self.out.types.intern(TyKind::Adt {
                        def: option,
                        args: List::EMPTY,
                        targs: item_list,
                    });
                    (2, receiver, result)
                }
            };
            let types = &mut self.out.types;
            let params = types.intern_list(&[param_ty]);
            let sig = types.intern(TyKind::Function {
                binders,
                is_unsafe: false,
                c_abi: super::ty::Conv::Rust,
                params,
                result,
            });
            let own_targs = types.intern_list(&[term]);
            self.out.def_ty[method as usize] = types.intern(TyKind::FnItem {
                def: method,
                sig,
                args: List::EMPTY,
                targs: own_targs,
            });
            let at = self.out.params.len() as u32;
            self.out.params.push(decl);
            self.out.param_defaults.push(NONE);
            let g = self.out.generics.entry(method).or_default();
            g.params = (at, at + 1);
            // Its lifetimes: the impl's `'a` (early), then the receiver's.
            if binders == 2 {
                let first = self.out.lifetimes.len() as u32;
                self.out.lifetimes.push(LifetimeParam {
                    def: lifetime,
                    early: true,
                });
                self.out.lifetimes.push(LifetimeParam {
                    def: NONE,
                    early: false,
                });
                self.out.generics.entry(method).or_default().lifetimes = (first, first + 2);
                self.library_early_view(method, 2, &[param_ty], result);
            }
            self.out.iter_methods[usize::from(which == ITER_ITERATOR)] = method;
            let at = self.out.traits.impls.len() as u32;
            let traits = &mut self.out.traits;
            traits.impl_of.insert(self_def, at);
            traits.library_impls.insert(at, ());
            traits.impl_member.insert(method, at);
            for &own in &assoc_defined {
                traits.impl_assoc.insert(own, at);
            }
            traits.impls.push(super::traits::ImplDecl {
                self_def,
                tref,
                members: vec![(t.method, method)],
                defined: vec![method],
                assoc_defined,
                assoc,
                consts_defined: Vec::new(),
                consts: Vec::new(),
                lifetimes,
            });
        }
    }
}

impl super::body::Body<'_, '_> {
    /// `<Range<X> as Iterator>::Item` while `X` is an inference variable:
    /// `X` (PA26). rustc's one `impl<A: Step> Iterator for Range<A>`
    /// gives the item before `A` is known (`for x in 1..4 { n += x }`
    /// for `n: u8` selects `u8`); the reference's concrete impls (one per
    /// integer type) then select by `X` once inference fixes it.
    pub(super) fn range_item(
        &mut self,
        assoc: u32,
        self_ty: super::infer::T,
    ) -> Option<super::infer::T> {
        use super::infer::View;
        let lib = &self.cx.k.library;
        let range = lib.range;
        if range == NONE
            || lib
                .iter_trait(ITER_ITERATOR)
                .is_none_or(|t| t.output != assoc)
        {
            return None;
        }
        let View::Adt(def, children) = self.view(self_ty) else {
            return None;
        };
        if def != range {
            return None;
        }
        let item = self.inf.child(children, &self.cx.out.types, 0);
        matches!(self.view(item), View::Var(_)).then_some(item)
    }
}
