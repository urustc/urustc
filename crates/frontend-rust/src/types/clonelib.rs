//! The library's `Clone` as a stated trait: `trait Clone { fn
//! clone(&self) -> Self; }`, typed once a member named `clone` (a path
//! through the trait, a method or another type-relative name) publishes
//! its member ([`crate::names::Crate::ensure_clone_members`]), and the
//! library's one impl the reference states, `impl<'a, T> Clone for
//! slice::Iter<'a, T>` (no `T: Clone`).
//!
//! A `Clone` bound stays a builtin bound ([`super::adt::CLONE`],
//! layout's derives, the ownership check's copies, unsizing's sizing):
//! no bound is a trait predicate ([`Cx::user_trait_of`]), nothing else
//! implements the trait ([`Cx::check_foreign_impl`]) and no object names
//! it. A goal of the typed trait decides by those builtin rules
//! ([`Body::clone_rule`]); a method call meets the trait as a lexical
//! candidate (a prelude or imported trait) or, for a parameter whose
//! bounds give it `Clone`, as a bound candidate
//! ([`Body::clone_bound_candidate`]). The impl's method has the
//! reference's procedure ([`super::CmpBody::IterClone`]), a `Copy`
//! type's instance of the trait method a copy
//! ([`super::CmpBody::CopyClone`]; the reference dispatches no other
//! `clone`: "concrete dispatch cannot use a symbolic assumption"); any
//! other type's (a deriving aggregate that is not `Copy`) is unresolved
//! at its instance.

use super::body::Body;
use super::generics::ParamDecl;
use super::infer::{T, View};
use super::solve::Outcome;
use super::traits::{ImplDecl, TraitRef};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam, TResult};
use crate::names::NONE;
use crate::names::library::{LibTrait, LibTraitKind};

impl Cx<'_> {
    /// States `Clone`'s `Self` parameter (sized) and `fn clone(&self) ->
    /// Self` (its receiver's lifetime late-bound).
    pub(super) fn declare_clone_trait(&mut self, t: LibTrait, own: ParamDecl) {
        let first = self.out.params.len() as u32;
        let self_term = own.term;
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        self.out.generics.entry(t.def).or_default().params = (first, first + 1);
        self.out.traits.selfs.insert(
            t.self_def,
            super::drops::SelfInfo {
                template: self_term,
                count: 0,
            },
        );
        let targs = self.out.types.intern_list(&[self_term]);
        let receiver = self.out.types.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, 0),
            referent: self_term,
        });
        self.slice_fn_item(t.method, (&[receiver], self_term), 1, targs);
        let at = self.out.params.len() as u32;
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        self.out.generics.entry(t.method).or_default().params = (at, at + 1);
        self.slice_method_lifetimes(t.method, NONE, true);
        self.out.clone_methods[1] = t.method;
    }

    /// States `impl<'a, T> Clone for slice::Iter<'a, T> { fn clone(&self)
    /// -> Iter<'a, T> }` once the trait and the iterator are typed.
    pub(super) fn declare_clone_impl(&mut self) {
        let lib = &self.k.library;
        let (Some(t), self_def, adt) = (lib.clone_lib_trait(), lib.clone_impl, lib.slice_iter)
        else {
            return;
        };
        if self_def == NONE
            || adt == NONE
            || self.out.def_ty[adt as usize] == NONE
            || !self.out.library_traits.contains_key(&t.def)
        {
            return;
        }
        // `Self`, `'a`, `T`, `clone`.
        let (lifetime, method) = (self_def + 1, self_def + 3);
        let (param, decl) = self.slice_param(self_def + 2, 0, false);
        self.slice_generics(self_def, &[decl]);
        let l = self.out.lifetimes.len() as u32;
        self.out.lifetimes.push(LifetimeParam {
            def: lifetime,
            early: true,
        });
        self.out.generics.entry(self_def).or_default().lifetimes = (l, l + 1);
        let types = &mut self.out.types;
        let targs = types.intern_list(&[param]);
        let region_args = types.intern_list(&[Region::bound(0, 0).raw()]);
        let subject = types.intern(TyKind::Adt {
            def: adt,
            args: region_args,
            targs,
        });
        let receiver = types.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, 1),
            referent: subject,
        });
        let self_list = types.intern_list(&[subject]);
        self.slice_fn_item(method, (&[receiver], subject), 2, targs);
        self.slice_method_lifetimes(method, lifetime, true);
        self.slice_generics(method, &[decl]);
        self.out.clone_methods[0] = method;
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
        traits.impls.push(ImplDecl {
            self_def,
            tref: TraitRef {
                def: t.def,
                args: List::EMPTY,
                targs: self_list,
            },
            members: vec![(t.method, method)],
            defined: vec![method],
            assoc_defined: Vec::new(),
            assoc: Vec::new(),
            consts_defined: Vec::new(),
            consts: Vec::new(),
            lifetimes: 1,
        });
    }
}

impl super::Typed {
    /// Whether the library's builtin `Clone` of a `Copy` type decides
    /// concrete goal `args` of trait `trait_def`: its instance of
    /// `Clone::clone` is then a library procedure copying the referent
    /// ([`super::CmpBody::CopyClone`]; the reference dispatches none).
    pub fn copy_clone(&self, trait_def: u32, args: &[TyId]) -> bool {
        let clone = self
            .library_traits
            .get(&trait_def)
            .is_some_and(|t| t.kind == LibTraitKind::Clone);
        clone
            && args
                .first()
                .is_some_and(|&t| self.adts.is_copy(&self.types, t))
    }
}

impl Body<'_, '_> {
    /// The builtin `Clone` rules deciding goal `targs` of the typed
    /// `Clone` trait `trait_def`, if they decide it: a canonical type as
    /// its builtin facts give it ([`super::adt::Adts::implements`]:
    /// primitives but `str`, shared references, pointers, function
    /// pointers and items, arrays and tuples of Clone types, a deriving
    /// aggregate as its type arguments, `slice::Iter` whatever them, a
    /// parameter as its bounds); a partly inferred one through its
    /// components. A type they fail leaves the goal to the impls.
    pub(super) fn clone_rule(
        &mut self,
        trait_def: u32,
        targs: &[T],
        depth: u32,
    ) -> TResult<Option<Outcome>> {
        if !self.cx.k.library.is_clone_trait(trait_def) {
            return Ok(None);
        }
        let Some(&self_ty) = targs.first() else {
            return Ok(None);
        };
        if let Some(c) = self.inf.shallow(self_ty).as_canon() {
            let holds = self.cx.out.records.implements_aliased(
                &self.cx.out.types,
                c,
                super::adt::CLONE,
                &self.aliases,
            );
            return Ok(holds.then_some(Outcome::Proved));
        }
        let mut parts: Vec<T> = Vec::new();
        match self.view(self_ty) {
            View::Prim
            | View::Never
            | View::Pointer(..)
            | View::Function { .. }
            | View::FnItem(..)
            | View::Reference(false, ..) => {}
            View::Array(elem, _) | View::ArrayN(elem, _) => parts.push(elem),
            View::Tuple(children) => {
                let types = &self.cx.out.types;
                for at in 0..self.inf.child_count(children, types) {
                    parts.push(self.inf.child(children, types, at));
                }
            }
            View::Adt(def, children) => {
                let derives = self
                    .cx
                    .out
                    .records
                    .of_def
                    .get(&def)
                    .map_or(0, |&a| self.cx.out.records.adts[a as usize].derives);
                if derives & super::adt::CLONE == 0 {
                    return Ok(None);
                }
                let types = &self.cx.out.types;
                for at in 0..self.inf.child_count(children, types) {
                    if self.cx.out.records.owed_args(def, at) {
                        parts.push(self.inf.child(children, types, at));
                    }
                }
            }
            _ => return Ok(None),
        }
        let mut outcome = Outcome::Proved;
        for part in parts {
            outcome = outcome.and(self.select_goal(trait_def, &[part], depth + 1, None)?);
        }
        Ok((outcome != Outcome::Failed).then_some(outcome))
    }

    /// `Clone::clone` as the bound candidate of parameter receiver step
    /// `step` whose bounds give it `Clone` (`T: Clone`, `T: Copy`, a
    /// trait with either as a supertrait), whatever traits are in scope
    /// (`no-prelude-generic`), when the trait is typed; not in a source
    /// core, whose `clone` language trait is the bound's.
    pub(super) fn clone_bound_candidate(&self, step: T, name: &str) -> Option<u32> {
        if self
            .cx
            .out
            .traits
            .lang_trait(super::traits::Lang::Clone)
            .is_some()
        {
            return None;
        }
        let lib = &self.cx.k.library;
        let t = lib
            .clone_lib_trait()
            .filter(|t| name == "clone" && self.cx.out.library_traits.contains_key(&t.def))?;
        let s = step.as_canon()?;
        let TyKind::Param { def, .. } = self.cx.out.types.kind(s) else {
            return None;
        };
        (self.cx.out.records.param_bound(def) & (super::adt::CLONE | super::adt::COPY) != 0)
            .then_some(t.method)
    }
}
