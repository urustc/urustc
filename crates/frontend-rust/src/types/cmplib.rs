//! The library comparison traits as stated traits (PA26): `PartialEq`,
//! `Eq`, `PartialOrd` and `Ord` of `cmp`, which PA6 publishes on demand
//! ([`crate::names::library::CMP_ITEMS`]).
//!
//! Each is a trait declaration as the operator traits are
//! ([`super::libtraits`]), stated without syntax:
//!
//! - `PartialEq<Rhs: ?Sized = Self>`: `fn eq(&self, other: &Rhs) ->
//!   bool` and the provided `ne`;
//! - `Eq: PartialEq<Self>`;
//! - `PartialOrd<Rhs: ?Sized = Self>: PartialEq<Rhs>`: `fn
//!   partial_cmp(&self, other: &Rhs) -> Option<Ordering>` and the
//!   provided `lt`, `le`, `gt` and `ge`;
//! - `Ord: Eq + PartialOrd<Self>`: `fn cmp(&self, other: &Self) ->
//!   Ordering` and the provided `min`, `max` (`fn(self, other: Self) ->
//!   Self`) and `clamp` (`fn(self, min: Self, max: Self) -> Self`).
//!
//! A trait is typed from the start when a path or a method name names it
//! (or a trait that has it as a supertrait); otherwise an overloaded
//! comparison types it at its first use ([`Cx::ensure_cmp_typed`]), as
//! the reference's types view interns its records there (probes
//! `/tmp/l152/p/t1.rs`, `o2.rs`). `partial_cmp`'s and `cmp`'s results
//! name the library's `Option` and `Ordering`, typed after the traits
//! ([`Cx::declare_cmp_results`]).
//!
//! The library's own implementations are rules
//! ([`super::body::Body::cmp_rule`]): the primitives, `!`, raw and
//! function pointers and `str` compare with themselves (a float has no
//! `Eq` or `Ord`); `&A` equals `&B` or `&mut B` when `A: PartialEq<B>`
//! (orders only the same mutability); an array or slice of `A` equals an
//! array or slice of `B` when `A: PartialEq<B>` (orders only itself); a
//! deriving aggregate compares with itself when its type arguments do.
//! Tuples, `()`, `Option` and `Result` have equality alone (the
//! reference's library).

use super::generics::ParamDecl;
use super::traits::{TraitDecl, TraitPred, TraitRef};
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam};
use crate::names::NONE;
use crate::names::library::{
    CMP_EQ, CMP_ORD, CMP_PARTIAL_EQ, CMP_PARTIAL_ORD, LibTrait, LibTraitKind, cmp_methods,
};

/// The comparison traits `bits` name with their supertraits.
pub(super) fn with_supers(bits: u8) -> u8 {
    let mut out = bits;
    if out & CMP_ORD != 0 {
        out |= CMP_EQ | CMP_PARTIAL_ORD;
    }
    if out & (CMP_EQ | CMP_PARTIAL_ORD) != 0 {
        out |= CMP_PARTIAL_EQ;
    }
    out
}

impl Cx<'_> {
    /// The comparison trait bit of typed library trait `def`.
    pub(super) fn cmp_bit(&self, def: u32) -> Option<u8> {
        match self.out.library_traits.get(&def)?.kind {
            LibTraitKind::Cmp(bit) => Some(bit),
            _ => None,
        }
    }

    /// The typed comparison trait `bit`, if it is typed.
    pub(super) fn typed_cmp(&self, bit: u8) -> Option<LibTrait> {
        let t = self.k.library.cmp_trait(bit)?;
        self.out.library_traits.contains_key(&t.def).then_some(t)
    }

    /// Registers comparison trait `t` as a trait declaration with its
    /// methods.
    pub(super) fn find_cmp_trait(&mut self, t: LibTrait) {
        let LibTraitKind::Cmp(bit) = t.kind else {
            return;
        };
        self.out.library_traits.insert(t.def, t);
        let members: Vec<u32> = (0..cmp_methods(bit).len() as u32)
            .map(|i| t.method + i)
            .collect();
        let traits = &mut self.out.traits;
        let at = traits.decls.len() as u32;
        traits.of_def.insert(t.def, at);
        traits.of_self.insert(t.self_def, at);
        traits.decls.push(TraitDecl {
            def: t.def,
            self_def: t.self_def,
            self_term: NONE,
            members: members.clone(),
            assoc: Vec::new(),
            consts: Vec::new(),
            lifetimes: 0,
            checked: true,
            auto: false,
            lang: None,
        });
        for m in members {
            let name = self.k.defs[m as usize].name.0;
            traits.member_of.insert(m, at);
            traits.member_named.entry((t.def, name)).or_insert(m);
            traits.members_by_name.entry(name).or_default().push(m);
        }
    }

    /// States comparison trait `t`'s parameters (`Self`, then `Rhs`
    /// defaulting to `Self`), supertraits and method signatures (but
    /// `partial_cmp`'s and `cmp`'s, [`Cx::declare_cmp_results`]).
    pub(super) fn declare_cmp_trait(&mut self, t: LibTrait, own: ParamDecl) {
        let LibTraitKind::Cmp(bit) = t.kind else {
            return;
        };
        let first = self.out.params.len() as u32;
        let self_term = own.term;
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        let mut terms = vec![self_term];
        if t.rhs != NONE {
            let term = self.out.types.param(t.rhs, 1, false);
            self.out.param_terms.insert(t.rhs, term);
            self.out.params.push(ParamDecl {
                def: t.rhs,
                term,
                ty: NONE,
                node: NONE,
                default: 0,
            });
            self.out.param_defaults.push(self_term);
            terms.push(term);
        }
        let end = self.out.params.len() as u32;
        self.out.generics.entry(t.def).or_default().params = (first, end);
        self.out.traits.selfs.insert(
            t.self_def,
            super::drops::SelfInfo {
                template: self_term,
                count: 0,
            },
        );
        let targs = self.out.types.intern_list(&terms);
        // The supertraits: `Eq: PartialEq<Self>`, `PartialOrd<Rhs>:
        // PartialEq<Rhs>`, `Ord: Eq + PartialOrd<Self>`.
        let pair = self.out.types.intern_list(&[self_term, self_term]);
        let supers: Vec<(u8, List)> = match bit {
            CMP_EQ => vec![(CMP_PARTIAL_EQ, pair)],
            CMP_PARTIAL_ORD => vec![(CMP_PARTIAL_EQ, targs)],
            CMP_ORD => vec![
                (CMP_EQ, self.out.types.intern_list(&[self_term])),
                (CMP_PARTIAL_ORD, pair),
            ],
            _ => Vec::new(),
        };
        let start = self.out.traits.preds.len() as u32;
        for (sup, targs) in supers {
            let Some(s) = self.k.library.cmp_trait(sup) else {
                continue;
            };
            self.out.traits.push_pred(TraitPred {
                tref: TraitRef {
                    def: s.def,
                    args: List::EMPTY,
                    targs,
                },
                file: NONE,
                node: NONE,
            });
        }
        let stop = self.out.traits.preds.len() as u32;
        if stop > start {
            self.out.traits.supers.insert(t.def, (start, stop));
            self.out.traits.pred_range.insert(t.def, (start, stop));
        }
        let rhs = *terms.last().expect("Self");
        for (i, name) in cmp_methods(bit).iter().enumerate() {
            let method = t.method + i as u32;
            let (binders, params, result) = match *name {
                "min" | "max" => (0, vec![self_term, self_term], self_term),
                "clamp" => (0, vec![self_term, self_term, self_term], self_term),
                // Their results are typed after `Option` and `Ordering`.
                "partial_cmp" | "cmp" => (2, Vec::new(), NONE),
                _ => (2, Vec::new(), ty::BOOL),
            };
            let params = match binders {
                2 => vec![self.shared(self_term, 0), self.shared(rhs, 1)],
                _ => params,
            };
            if result != NONE {
                self.out.def_ty[method as usize] =
                    self.method_item(method, targs, binders, &params, result);
            }
            let at = self.out.params.len() as u32;
            for p in first..end {
                let decl = self.out.params[p as usize];
                let default = self.out.param_defaults[p as usize];
                self.out.params.push(decl);
                self.out.param_defaults.push(default);
            }
            let lifetime = self.out.lifetimes.len() as u32;
            for _ in 0..binders {
                self.out.lifetimes.push(LifetimeParam {
                    def: NONE,
                    early: false,
                });
            }
            let g = self.out.generics.entry(method).or_default();
            g.params = (at, at + (end - first));
            g.lifetimes = (lifetime, lifetime + binders);
        }
    }

    /// `&'b Self`-shaped reference to `referent` with bound region
    /// `index` of the method's binder.
    fn shared(&mut self, referent: TyId, index: u32) -> TyId {
        self.out.types.intern(TyKind::Reference {
            mutable: false,
            region: Region::bound(0, index),
            referent,
        })
    }

    /// Method `method`'s function item over its trait's `targs`.
    fn method_item(
        &mut self,
        method: u32,
        targs: List,
        binders: u32,
        params: &[TyId],
        result: TyId,
    ) -> TyId {
        let types = &mut self.out.types;
        let params = types.intern_list(params);
        let sig = types.intern(TyKind::Function {
            binders: binders as u16,
            is_unsafe: false,
            c_abi: super::ty::Conv::Rust,
            params,
            result,
        });
        types.intern(TyKind::FnItem {
            def: method,
            sig,
            args: List::EMPTY,
            targs,
        })
    }

    /// States `partial_cmp`'s and `cmp`'s signatures once `Option` and
    /// `Ordering` are typed ([`Cx::declare_library_adts`]).
    pub(super) fn declare_cmp_results(&mut self) {
        let lib = &self.k.library;
        let (option, ordering) = (lib.option_enum, lib.ordering_enum);
        if ordering == NONE || self.out.def_ty[ordering as usize] == NONE {
            return;
        }
        let ordering_ty = self.out.def_ty[ordering as usize];
        for bit in [CMP_PARTIAL_ORD, CMP_ORD] {
            let Some(t) = self.typed_cmp(bit) else {
                continue;
            };
            if self.out.def_ty[t.method as usize] != NONE {
                continue;
            }
            let result = match bit {
                CMP_ORD => ordering_ty,
                _ if option != NONE && self.out.def_ty[option as usize] != NONE => {
                    let targs = self.out.types.intern_list(&[ordering_ty]);
                    self.out.types.intern(TyKind::Adt {
                        def: option,
                        args: List::EMPTY,
                        targs,
                    })
                }
                _ => continue,
            };
            let self_term = self.out.param_terms[&t.self_def];
            let rhs = match t.rhs {
                NONE => self_term,
                r => self.out.param_terms[&r],
            };
            let terms: Vec<TyId> = if t.rhs == NONE {
                vec![self_term]
            } else {
                vec![self_term, rhs]
            };
            let targs = self.out.types.intern_list(&terms);
            let params = [self.shared(self_term, 0), self.shared(rhs, 1)];
            self.out.def_ty[t.method as usize] =
                self.method_item(t.method, targs, 2, &params, result);
        }
    }

    /// Types comparison trait `bit` (and its supertraits) at its first
    /// use when no path named it: an overloaded comparison's (the
    /// reference interns its records there).
    pub(super) fn ensure_cmp_typed(&mut self, bit: u8) -> Option<LibTrait> {
        if let Some(t) = self.typed_cmp(bit) {
            return Some(t);
        }
        let t = self.k.library.cmp_trait(bit)?;
        if bit != CMP_PARTIAL_EQ {
            self.ensure_cmp_typed(CMP_PARTIAL_EQ)?;
        }
        if bit == CMP_ORD {
            self.ensure_cmp_typed(CMP_EQ)?;
            self.ensure_cmp_typed(CMP_PARTIAL_ORD)?;
        }
        self.find_cmp_trait(t);
        let own = self.library_self(t);
        let at = self.out.traits.of_def[&t.def] as usize;
        self.out.traits.decls[at].self_term = own.term;
        self.declare_cmp_trait(t, own);
        if bit & (CMP_PARTIAL_ORD | CMP_ORD) != 0 {
            let lib = &self.k.library;
            let (ordering, option) = (lib.ordering_enum, lib.option_enum);
            self.declare_late_enum(ordering).ok()?;
            if bit == CMP_PARTIAL_ORD {
                self.declare_late_enum(option).ok()?;
            }
        }
        self.declare_cmp_results();
        Some(t)
    }

    /// The prelude's typed comparison traits (PA26), in scope in every
    /// module with the implicit prelude (not under `no_implicit_prelude`,
    /// fixture `no-prelude-dot`) whatever its own names shadow (rustc's
    /// prelude traits: fixture `comparison/shadow-dot`).
    pub(super) fn prelude_traits(&self, module: u32) -> super::solve::ScopeSet {
        let mut set = super::solve::ScopeSet::default();
        // A `no_core` crate's source prelude (PA32, `#[prelude_import]`):
        // the traits its module binds, in binding order (core's `x.clone()`
        // without an import).
        // A whole-graph guest's is its own crate's (PA35: std's
        // `prelude::rust_2024` names `ToOwned`, core's does not).
        let k = self.k;
        let source_prelude = if module == NONE {
            NONE
        } else {
            k.source_prelude_of(module)
        };
        if module != NONE && source_prelude != NONE && k.extern_prelude_enabled(module) {
            let mut at = k
                .scope_bindings
                .get(source_prelude as usize)
                .map_or(NONE, |&(first, _)| first);
            while at != NONE {
                let b = &k.bindings[at as usize];
                if b.ns == crate::names::Ns::Type && self.is_user_trait(b.def) {
                    set.add(b.def);
                }
                at = k.binding_next[at as usize];
            }
            return set;
        }
        if module == NONE || !self.k.prelude_enabled(module) {
            return set;
        }
        for bit in [CMP_PARTIAL_EQ, CMP_EQ, CMP_PARTIAL_ORD, CMP_ORD] {
            if let Some(t) = self.typed_cmp(bit) {
                set.add(t.def);
            }
        }
        // `Clone` and the iteration traits (typed whenever published).
        if let Some(t) = self.k.library.clone_lib_trait()
            && self.out.library_traits.contains_key(&t.def)
        {
            set.add(t.def);
        }
        for which in [
            crate::names::library::ITER_ITERATOR,
            crate::names::library::ITER_INTO,
        ] {
            if let Some(t) = self.k.library.iter_trait(which)
                && self.out.library_traits.contains_key(&t.def)
            {
                set.add(t.def);
            }
        }
        set
    }

    /// Rejects source impl `at` of a comparison trait for references
    /// (`impl PartialEq for &S`) that the library's reference impl
    /// (`impl<A: ?Sized + PartialEq<B>, B: ?Sized> PartialEq<&B> for &A`,
    /// its ordering's of one mutability) also covers: some impl of the
    /// trait for the referents may match, its headers unifying and its
    /// where-clauses not disjoint (rustc's coherence, the referents'
    /// impl before or after this one: fixtures `reference-comparison/
    /// coherence-*`), or the referent derives the trait.
    pub(super) fn check_reference_overlap(&mut self, at: u32) -> super::TResult<()> {
        let (self_def, tref) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref)
        };
        let Some(bit) = self.cmp_bit(tref.def) else {
            return Ok(());
        };
        let targs = self.out.types.list(tref.targs).to_vec();
        let mut inner = Vec::with_capacity(targs.len());
        let mut mutability = Vec::with_capacity(targs.len());
        for &t in &targs {
            let TyKind::Reference {
                mutable, referent, ..
            } = self.out.types.kind(t)
            else {
                return Ok(());
            };
            inner.push(referent);
            mutability.push(mutable);
        }
        if bit & (CMP_PARTIAL_ORD | CMP_ORD) != 0 && mutability.windows(2).any(|w| w[0] != w[1]) {
            return Ok(());
        }
        let flag = match bit {
            CMP_PARTIAL_EQ => super::adt::PARTIAL_EQ,
            CMP_EQ => super::adt::EQ,
            CMP_PARTIAL_ORD => super::adt::PARTIAL_ORD,
            _ => super::adt::ORD,
        };
        let derives = match self.out.types.kind(inner[0]) {
            TyKind::Adt { def, .. } => self
                .out
                .records
                .of_def
                .get(&def)
                .is_some_and(|&a| self.out.records.adts[a as usize].derives & flag != 0),
            _ => false,
        };
        // Only an impl of the referent's head (or a blanket one) can match.
        let others = match super::traits::head_key(&self.out.types, inner[0]) {
            Some(_) => self
                .out
                .traits
                .candidates(&self.out.types, tref.def, inner[0]),
            None => crate::short::Short::of(
                self.out
                    .traits
                    .by_trait
                    .get(&tref.def)
                    .map_or(&[][..], Vec::as_slice),
                0,
            ),
        };
        let covered = derives
            || others
                .iter()
                .any(|&other| other != at && self.header_may_match(self_def, &inner, other));
        if covered {
            let (file, node, _) = self.item_of(self_def);
            return Err(self.error(file, node, REFERENCE_OVERLAP));
        }
        Ok(())
    }

    /// Whether impl `other`'s header may match `inputs` (types of impl
    /// `self_def`'s parameters): they unify, both impls' parameters
    /// bindable, and neither a where-clause nor a sizedness is disjoint
    /// under the unification.
    fn header_may_match(&mut self, self_def: u32, inputs: &[TyId], other: u32) -> bool {
        let (other_def, other_targs) = {
            let o = &self.out.traits.impls[other as usize];
            (o.self_def, o.tref.targs)
        };
        let mine: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let theirs: Vec<u32> = self.params_of(other_def).iter().map(|p| p.def).collect();
        let bindable = |d: u32| mine.contains(&d) || theirs.contains(&d);
        let mut subst = crate::names::FxMap::default();
        // The comparison's scratch types are not the crate's.
        let mark = self.out.types.mark();
        let b: Vec<TyId> = self.out.types.list(other_targs).to_vec();
        let pair = [self_def, other_def];
        // An implicitly sized parameter bound to an unsized type is
        // disjoint too (`coherence-unsized-opposing`).
        let unified = self.unify_headers(inputs, &b, &mut subst, &bindable)
            && !self.where_disjoint(pair, &subst)
            && self.sized_disjoint(pair, &subst).is_none();
        self.out.types.rollback(mark);
        unified
    }

    /// The supertrait applications of comparison trait application `r`.
    pub(super) fn cmp_supers(&mut self, r: TraitRef) -> Vec<TraitRef> {
        let Some(bit) = self.cmp_bit(r.def) else {
            return Vec::new();
        };
        let targs = self.out.types.list(r.targs).to_vec();
        let Some(&self_ty) = targs.first() else {
            return Vec::new();
        };
        let rhs = targs.get(1).copied().unwrap_or(self_ty);
        let wanted: Vec<(u8, Vec<TyId>)> = match bit {
            CMP_EQ => vec![(CMP_PARTIAL_EQ, vec![self_ty, self_ty])],
            CMP_PARTIAL_ORD => vec![(CMP_PARTIAL_EQ, vec![self_ty, rhs])],
            CMP_ORD => vec![
                (CMP_EQ, vec![self_ty]),
                (CMP_PARTIAL_ORD, vec![self_ty, self_ty]),
            ],
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        for (b, list) in wanted {
            if let Some(s) = self.k.library.cmp_trait(b) {
                let targs = self.out.types.intern_list(&list);
                out.push(TraitRef {
                    def: s.def,
                    args: List::EMPTY,
                    targs,
                });
            }
        }
        out
    }
}

impl super::body::Body<'_, '_> {
    /// The library's implementations deciding goal `targs` of
    /// `trait_def`: the primitives' operators, then the comparisons.
    pub(super) fn library_outcome(
        &mut self,
        trait_def: u32,
        targs: &[super::infer::T],
        depth: u32,
    ) -> super::TResult<Option<super::solve::Outcome>> {
        if let Some(outcome) = self.primitive_outcome(trait_def, targs) {
            return Ok(Some(outcome));
        }
        if self.cx.k.library.is_clone_trait(trait_def) {
            return self.clone_rule(trait_def, targs, depth);
        }
        self.cmp_rule(trait_def, targs, depth)
    }

    /// The library's comparison implementations for typed comparison
    /// trait `trait_def` over `targs` (`Self` first), if one decides the
    /// goal: a primitive (no float `Eq` or `Ord`), `!`, raw or function
    /// pointer compares with itself; references, arrays and slices as
    /// their components (nested goals at `depth + 1`); a deriving
    /// aggregate as its type arguments, a tuple's equality as its
    /// elements. Otherwise the impls decide.
    pub(super) fn cmp_rule(
        &mut self,
        trait_def: u32,
        targs: &[super::infer::T],
        depth: u32,
    ) -> super::TResult<Option<super::solve::Outcome>> {
        use super::infer::View;
        use super::solve::Outcome;
        let Some(bit) = self.cx.cmp_bit(trait_def) else {
            return Ok(None);
        };
        let Some(&self_ty) = targs.first() else {
            return Ok(None);
        };
        let rhs = targs
            .get(1)
            .copied()
            .filter(|_| matches!(bit, CMP_PARTIAL_EQ | CMP_PARTIAL_ORD));
        let orders = bit & (CMP_PARTIAL_ORD | CMP_ORD) != 0;
        let outcome = match self.view(self_ty) {
            View::Prim => {
                let Some(c) = self.complete(self_ty) else {
                    return Ok(None);
                };
                if bit & (CMP_EQ | CMP_ORD) != 0 && ty::as_float(c).is_some() {
                    return Ok(None);
                }
                return self.same_rhs(trait_def, self_ty, rhs);
            }
            View::Never | View::Pointer(..) | View::Function { .. } => {
                return self.same_rhs(trait_def, self_ty, rhs);
            }
            // A numeric variable is a primitive of its kind (no float
            // `Eq` or `Ord`), comparing with itself: `|a, b| a == b`
            // called with `(1, 1)` (the integer fallback then decides it).
            View::Var(var) if self.inf.var_kind(var) != super::infer::VarKind::General => {
                if bit & (CMP_EQ | CMP_ORD) != 0
                    && self.inf.var_kind(var) == super::infer::VarKind::Float
                {
                    return Ok(None);
                }
                return self.same_rhs(trait_def, self_ty, rhs);
            }
            View::Reference(mutable, _, a) => match rhs.map(|r| self.view(r)) {
                None => self.nested_cmp(trait_def, &[a], depth)?,
                Some(View::Reference(m, _, b)) if !orders || m == mutable => {
                    self.nested_cmp(trait_def, &[a, b], depth)?
                }
                Some(View::Var(_)) => Outcome::Ambiguous,
                // `&[A] == [B; N]` (and `&mut [A]`).
                Some(View::Array(b, _) | View::ArrayN(b, _))
                    if !orders && matches!(self.view(a), View::Slice(_)) =>
                {
                    let View::Slice(a) = self.view(a) else {
                        unreachable!("a slice referent");
                    };
                    self.nested_cmp(trait_def, &[a, b], depth)?
                }
                Some(_) => return Ok(None),
            },
            View::Array(a, _) | View::ArrayN(a, _) | View::Slice(a) => {
                let slice = matches!(self.view(self_ty), View::Slice(_));
                match rhs {
                    None => self.nested_cmp(trait_def, &[a], depth)?,
                    Some(r) if orders => match self.same_type(self_ty, r) {
                        true => {
                            let _ = self.inf.unify(self_ty, r, &self.cx.out.types);
                            self.nested_cmp(trait_def, &[a, a], depth)?
                        }
                        false => return Ok(None),
                    },
                    Some(r) => match self.view(r) {
                        View::Var(_) => Outcome::Ambiguous,
                        View::Slice(b) => self.nested_cmp(trait_def, &[a, b], depth)?,
                        View::Array(b, _) | View::ArrayN(b, _) if slice => {
                            self.nested_cmp(trait_def, &[a, b], depth)?
                        }
                        // Arrays of one length: an inferred length becomes
                        // the other's (`inferred-array-length`).
                        View::Array(b, _) | View::ArrayN(b, _) => {
                            let same = match self.view(self_ty) {
                                View::Array(_, n) => {
                                    self.inf.shape(super::infer::Shape::Array(b, n))
                                }
                                View::ArrayN(_, n) => {
                                    self.inf.shape(super::infer::Shape::ArrayN(b, n))
                                }
                                _ => return Ok(None),
                            };
                            if !self.same_type(same, r) {
                                return Ok(None);
                            }
                            let _ = self.inf.unify(same, r, &self.cx.out.types);
                            self.nested_cmp(trait_def, &[a, b], depth)?
                        }
                        // `[A; N] == &[B]` (and `&mut [B]`).
                        View::Reference(_, _, inner) if !slice => match self.view(inner) {
                            View::Slice(b) => self.nested_cmp(trait_def, &[a, b], depth)?,
                            _ => return Ok(None),
                        },
                        _ => return Ok(None),
                    },
                }
            }
            View::Adt(_, children) | View::Tuple(children) => {
                let derives = match self.view(self_ty) {
                    View::Adt(def, _) => self.cx.derives_cmp(def, bit),
                    _ => !orders,
                };
                if !derives {
                    return Ok(None);
                }
                // An unknown `Rhs` waits (the reference: `O::Less.eq(&x)`
                // decides nothing, fixture `ordering-impls/wrong-rhs`); a
                // known one is `Self`, which it then is. Proving the
                // goal with `Rhs` open let a later coercion pick any
                // type (`S(1).eq(&-1i8)` was accepted once a goal pass
                // ran before the argument's coercion).
                if let Some(r) = rhs {
                    if let View::Var(var) = self.view(r)
                        && self.inf.var_kind(var) == super::infer::VarKind::General
                    {
                        return Ok(Some(Outcome::Ambiguous));
                    }
                    if !self.same_type(self_ty, r) {
                        return Ok(None);
                    }
                    if self.has_vars(r)
                        && !self.goal_candidates(trait_def, Some(self_ty)).is_empty()
                    {
                        return Ok(Some(Outcome::Ambiguous));
                    }
                    let _ = self.inf.unify(self_ty, r, &self.cx.out.types);
                }
                let count = self.inf.child_count(children, &self.cx.out.types);
                let mut outcome = Outcome::Proved;
                for at in 0..count {
                    let c = self.inf.child(children, &self.cx.out.types, at);
                    let args: Vec<super::infer::T> =
                        if rhs.is_some() { vec![c, c] } else { vec![c] };
                    outcome = worse(
                        outcome,
                        self.select_goal(trait_def, &args, depth + 1, None)?,
                    );
                }
                outcome
            }
            _ => return Ok(None),
        };
        // A rule that fails leaves the goal to the source impls (`impl
        // PartialEq for &S` with no `S: PartialEq`, fixture
        // `reference-comparison/user-reference-impl`); coherence keeps
        // them from both holding.
        Ok((outcome != Outcome::Failed).then_some(outcome))
    }

    /// The goal of a type that compares only with itself: `rhs` (if any)
    /// must be `self_ty`; a numeric variable becomes it, an unknown one
    /// waits while an impl could take it.
    fn same_rhs(
        &mut self,
        trait_def: u32,
        self_ty: super::infer::T,
        rhs: Option<super::infer::T>,
    ) -> super::TResult<Option<super::solve::Outcome>> {
        use super::infer::{VarKind, View};
        use super::solve::Outcome;
        let Some(r) = rhs else {
            return Ok(Some(Outcome::Proved));
        };
        if let View::Var(var) = self.view(r)
            && self.inf.var_kind(var) == VarKind::General
            && !self.goal_candidates(trait_def, Some(self_ty)).is_empty()
        {
            return Ok(Some(Outcome::Ambiguous));
        }
        if !self.same_type(self_ty, r) {
            return Ok(None);
        }
        let _ = self.inf.unify(self_ty, r, &self.cx.out.types);
        Ok(Some(Outcome::Proved))
    }

    /// Whether `a` and `b` unify (probed, not kept).
    fn same_type(&mut self, a: super::infer::T, b: super::infer::T) -> bool {
        self.inf.probe();
        let ok = self.inf.unify(a, b, &self.cx.out.types).is_ok();
        self.inf.rollback();
        ok
    }

    /// The nested goal `args` of comparison trait `trait_def`.
    fn nested_cmp(
        &mut self,
        trait_def: u32,
        args: &[super::infer::T],
        depth: u32,
    ) -> super::TResult<super::solve::Outcome> {
        self.select_goal(trait_def, args, depth + 1, None)
    }
}

/// The weaker of two outcomes.
fn worse(a: super::solve::Outcome, b: super::solve::Outcome) -> super::solve::Outcome {
    use super::solve::Outcome;
    match (a, b) {
        (Outcome::Failed, _) | (_, Outcome::Failed) => Outcome::Failed,
        (Outcome::Ambiguous, _) | (_, Outcome::Ambiguous) => Outcome::Ambiguous,
        _ => Outcome::Proved,
    }
}

impl Cx<'_> {
    /// Whether aggregate `def` derives the comparison trait `bit`.
    fn derives_cmp(&self, def: u32, bit: u8) -> bool {
        let flag = match bit {
            CMP_PARTIAL_EQ => super::adt::PARTIAL_EQ,
            CMP_EQ => super::adt::EQ,
            CMP_PARTIAL_ORD => super::adt::PARTIAL_ORD,
            _ => super::adt::ORD,
        };
        let records = &self.out.records;
        records
            .of_def
            .get(&def)
            .is_some_and(|&a| records.adts[a as usize].derives & flag != 0)
    }

    /// The library's comparison implementations as the declaration
    /// prover proves them ([`super::declproof`]; what a use's selection
    /// requires of regions, [`super::useneeds`]), as [`super::body::Body::
    /// cmp_rule`] selects them: a primitive, `!`, pointer or function
    /// pointer compares with itself; `&A` with `&B` as `A` with `B` (the
    /// orders: one mutability), `&[A]` with `[B; N]`; arrays and slices
    /// element-wise, the orders over one type (its regions equal); a
    /// deriving aggregate or (equality alone) a tuple with itself (its
    /// regions equal) as its type arguments. `None` leaves the goal to the impls (a failing rule
    /// too, as the typer's).
    pub(super) fn cmp_library_proves(
        &mut self,
        env: &[TraitRef],
        trait_def: u32,
        raw: &[TyId],
        regions: &[Region],
        depth: u32,
        (file, node): (u32, crate::syntax::NodeId),
    ) -> super::TResult<Option<bool>> {
        let Some(bit) = self.cmp_bit(trait_def) else {
            return Ok(None);
        };
        let Some(&s) = raw.first() else {
            return Ok(None);
        };
        let rhs = raw
            .get(1)
            .copied()
            .filter(|_| matches!(bit, CMP_PARTIAL_EQ | CMP_PARTIAL_ORD));
        let orders = bit & (CMP_PARTIAL_ORD | CMP_ORD) != 0;
        let types = &self.out.types;
        let elem = |t: TyId| match types.kind(t) {
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => Some((elem, false)),
            TyKind::Slice(elem) => Some((elem, true)),
            _ => None,
        };
        let slice_ref = |t: TyId| match types.kind(t) {
            TyKind::Reference { referent, .. } => match types.kind(referent) {
                TyKind::Slice(elem) => Some(elem),
                _ => None,
            },
            _ => None,
        };
        // The nested goal, or the same-type condition and then it.
        let (same, nested): (bool, Vec<TyId>) = match types.kind(s) {
            TyKind::Prim(_) | TyKind::Never | TyKind::Pointer { .. } | TyKind::Function { .. } => {
                if bit & (CMP_EQ | CMP_ORD) != 0 && ty::as_float(s).is_some() {
                    return Ok(None);
                }
                (true, Vec::new())
            }
            TyKind::Reference {
                mutable,
                referent: a,
                ..
            } => match rhs.map(|r| (types.kind(r), elem(r))) {
                None => (false, vec![a]),
                Some((
                    TyKind::Reference {
                        mutable: m,
                        referent: b,
                        ..
                    },
                    _,
                )) if !orders || m == mutable => (false, vec![a, b]),
                Some((_, Some((b, false))))
                    if !orders && matches!(types.kind(a), TyKind::Slice(_)) =>
                {
                    let TyKind::Slice(a) = types.kind(a) else {
                        return Ok(None);
                    };
                    (false, vec![a, b])
                }
                _ => return Ok(None),
            },
            TyKind::Array { .. } | TyKind::ArrayN { .. } | TyKind::Slice(_) => {
                let Some((a, slice)) = elem(s) else {
                    return Ok(None);
                };
                match rhs {
                    None => (false, vec![a]),
                    Some(_) if orders => (true, vec![a, a]),
                    Some(r) => match (elem(r), slice_ref(r)) {
                        (Some((b, _)), _) => (false, vec![a, b]),
                        (None, Some(b)) if !slice => (false, vec![a, b]),
                        _ => return Ok(None),
                    },
                }
            }
            TyKind::Adt { targs: list, .. } | TyKind::Tuple(list) => {
                let derives = match types.kind(s) {
                    TyKind::Adt { def, .. } => self.derives_cmp(def, bit),
                    _ => !orders,
                };
                if !derives {
                    return Ok(None);
                }
                let items: Vec<TyId> = types.list(list).to_vec();
                for c in items {
                    let args: Vec<TyId> = if rhs.is_some() { vec![c, c] } else { vec![c] };
                    if !self.proves(env, trait_def, &args, regions, depth + 1, file, node)? {
                        return Ok(None);
                    }
                }
                (true, Vec::new())
            }
            _ => return Ok(None),
        };
        if same && let Some(r) = rhs {
            let (a, b) = (
                self.out.types.erase_regions(s),
                self.out.types.erase_regions(r),
            );
            if a != b {
                return Ok(None);
            }
            if self.proofs.needs.is_some() {
                // Required at the operator (the reference's invariant
                // `[&mut &'a u8; 1] < [&mut &'b u8; 1]` there).
                let site = self.proofs.site;
                self.proofs.site.2 = super::declregions::SAME_TYPE;
                self.relate(s, r, &[], &mut [], None);
                self.proofs.site = site;
            }
        }
        if !nested.is_empty() {
            let args = match rhs {
                Some(_) => nested,
                None => nested[..1].to_vec(),
            };
            if !self.proves(env, trait_def, &args, regions, depth + 1, file, node)? {
                return Ok(None);
            }
        }
        Ok(Some(true))
    }
}

const REFERENCE_OVERLAP: &str =
    "source implementation overlaps the canonical reference comparison implementation";

/// What a library comparison method instance's body is (PA26,
/// [`super::Typed::cmp_body`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpBody {
    /// A provided method of a type with an implementation (or the
    /// library's `min`, `max` and `clamp`): it calls the required method.
    Provided,
    /// A primitive's builtin comparison.
    Primitive,
    /// A reference's: the referents' same method.
    Forward,
    /// The library `Ordering`'s: its discriminants compared as `i8`.
    Discriminant,
    /// An array's or slice's `eq`, `partial_cmp` or `cmp`: its elements'
    /// `ne`, `partial_cmp` or `cmp` in order, then the lengths; `str`'s
    /// as `[u8]`'s (the reference's).
    Sequence,
    /// A deriving aggregate's or a tuple's `eq` (rustc's derived
    /// `PartialEq`): an enum's discriminants first, then each field's
    /// `eq` in order, `false` at the first unequal pair.
    Derived,
    /// The library's `IntoIterator::into_iter` for an iterator: its
    /// input returned.
    Identity,
    /// The library's `Iterator::next` for `&mut I`: `I`'s `next` on the
    /// referent.
    IterForward,
    /// The library's `Iterator::next` for `Range<int>`: `start < end`
    /// yields `Some(start)` and steps `start` (checked).
    RangeNext,
    /// A slice iterator's formation from a slice reference
    /// (`IntoIterator::into_iter` for `&[T]`, `iter`): the wide
    /// reference copied out.
    SliceInto,
    /// A slice iterator's formation from an array reference: its address
    /// and length.
    ArrayInto,
    /// A slice iterator's `next`: the first element's address, the rest
    /// stored back.
    SliceNext,
    /// `slice::Iter`'s `clone`: the iterator copied out.
    IterClone,
    /// `Clone::clone` of a `Copy` type: the referent copied out.
    CopyClone,
    /// Anything else the lowering does not build.
    Other,
}

impl super::Typed {
    /// The comparison trait bit and method index of comparison method
    /// `def`, and its trait.
    pub fn cmp_method_of(&self, def: u32) -> Option<(u8, usize, LibTrait)> {
        let &at = self.traits.member_of.get(&def)?;
        let trait_def = self.traits.decls[at as usize].def;
        let t = *self.library_traits.get(&trait_def)?;
        let LibTraitKind::Cmp(bit) = t.kind else {
            return None;
        };
        Some((bit, (def - t.method) as usize, t))
    }

    /// The method `index` of typed comparison trait `bit`.
    fn cmp_method_def(&self, bit: u8) -> Option<LibTrait> {
        self.library_traits
            .values()
            .find(|t| t.kind == LibTraitKind::Cmp(bit))
            .copied()
    }

    /// Comparison method `method`'s item over trait arguments `args`.
    fn cmp_item(&mut self, method: u32, args: &[TyId]) -> Option<TyId> {
        let template = self.def_type(method)?;
        let s = ty::Subst {
            regions: None,
            types: args,
        };
        let item = self.types.subst(template, s);
        Some(self.types.erase_regions(item))
    }

    /// The integer index ([`crate::names::library::RANGE_INTS`]) of the
    /// stated `impl Iterator for Range<int>` whose `next` is `def`.
    pub fn range_next_index(&self, def: u32) -> Option<usize> {
        let base = self.range_impls;
        let len = 3 * crate::names::library::RANGE_INTS.len() as u32;
        if base == NONE || def == NONE || def < base || def - base >= len {
            return None;
        }
        ((def - base) % 3 == 2).then_some(((def - base) / 3) as usize)
    }

    /// The index of slice iterator method `def` in
    /// [`super::Typed::slice_methods`].
    pub fn slice_method_index(&self, def: u32) -> Option<usize> {
        if def == NONE {
            return None;
        }
        self.slice_methods.iter().position(|&m| m == def)
    }

    /// Whether concrete `t`'s `PartialEq` is derived: an aggregate
    /// deriving it (not the library's `ordering`, whose comparisons are
    /// its discriminant's) or a tuple (the library's element-wise impls).
    fn derives_equality(&self, t: TyId, ordering: u32) -> bool {
        match self.types.kind(t) {
            TyKind::Tuple(_) => true,
            TyKind::Adt { def, .. } => self.adts.of_def.get(&def).is_some_and(|&a| {
                let derives = self.adts.adts[a as usize].derives;
                derives & super::adt::PARTIAL_EQ != 0 && def != ordering
            }),
            _ => false,
        }
    }

    /// The field types a derived `eq` of concrete `t` compares, in
    /// order ([`CmpBody::Derived`]): a tuple's elements, an aggregate's
    /// fields variant by variant (its instance record's, laid out
    /// before), regions erased.
    pub fn equality_fields(&mut self, t: TyId) -> Vec<TyId> {
        let fields: Vec<TyId> = match self.types.kind(t) {
            TyKind::Tuple(items) => self.types.list(items).to_vec(),
            _ => match self.adts.of_ty(&self.types, t) {
                Some(a) => {
                    let a = self.adts.adts[a as usize];
                    (a.first..a.first + a.count)
                        .flat_map(|v| self.adts.variant_fields(v).iter().map(|f| f.ty))
                        .collect()
                }
                None => Vec::new(),
            },
        };
        fields
            .into_iter()
            .map(|f| self.types.erase_regions(f))
            .collect()
    }

    /// What comparison method instance `item`'s body is.
    /// `ordering` is the library `Ordering`'s definition.
    pub fn cmp_body(&mut self, item: TyId, ordering: u32) -> CmpBody {
        let TyKind::FnItem { def, targs, .. } = self.types.kind(item) else {
            return CmpBody::Other;
        };
        if def != NONE && def == self.iter_methods[0] {
            return CmpBody::Identity;
        }
        if def != NONE && def == self.iter_methods[1] {
            return CmpBody::IterForward;
        }
        if self.range_next_index(def).is_some() {
            return CmpBody::RangeNext;
        }
        if def != NONE && def == self.clone_methods[0] {
            return CmpBody::IterClone;
        }
        if def != NONE && def == self.clone_methods[1] {
            return CmpBody::CopyClone;
        }
        if let Some(k) = self.slice_method_index(def) {
            return match k % 4 {
                1 => CmpBody::ArrayInto,
                2 => CmpBody::SliceNext,
                _ => CmpBody::SliceInto,
            };
        }
        let Some((bit, index, t)) = self.cmp_method_of(def) else {
            return CmpBody::Other;
        };
        let args = self.types.list(targs).to_vec();
        let n = if t.rhs == NONE { 1 } else { 2 };
        if args.len() < n {
            return CmpBody::Other;
        }
        let helper = bit == CMP_ORD && index > 0;
        if helper || self.select_concrete(t.def, &args[..n]).is_some() {
            return CmpBody::Provided;
        }
        // A reference compared with a non-reference is `&[A] == [B; N]`.
        let forward = n == 1 || matches!(self.types.kind(args[1]), TyKind::Reference { .. });
        let derived = bit == CMP_PARTIAL_EQ && self.derives_equality(args[0], ordering);
        match self.types.kind(args[0]) {
            _ if derived && index == 0 => CmpBody::Derived,
            _ if derived => CmpBody::Provided,
            // `str` compares as `[u8]` (the reference's library).
            TyKind::Prim(_) if args[0] == ty::STR && index == 0 => CmpBody::Sequence,
            TyKind::Prim(_) if args[0] == ty::STR => CmpBody::Provided,
            TyKind::Prim(_) => CmpBody::Primitive,
            TyKind::Reference { .. } if forward => CmpBody::Forward,
            TyKind::Reference { .. } if index == 0 => CmpBody::Sequence,
            TyKind::Reference { .. } => CmpBody::Provided,
            TyKind::Adt { def, .. } if def == ordering => CmpBody::Discriminant,
            TyKind::Array { .. } | TyKind::Slice(_) if index == 0 => CmpBody::Sequence,
            TyKind::Array { .. } | TyKind::Slice(_) => CmpBody::Provided,
            _ => CmpBody::Other,
        }
    }

    /// The `Self` type of by-value comparison helper instance `item`
    /// (`Ord::min`, `max` or `clamp`), whose unchosen inputs it drops.
    pub fn cmp_by_value_self(&self, item: TyId) -> Option<TyId> {
        let TyKind::FnItem { def, targs, .. } = self.types.kind(item) else {
            return None;
        };
        match self.cmp_method_of(def)? {
            (CMP_ORD, 1..=3, _) => self.types.list(targs).first().copied(),
            _ => None,
        }
    }

    /// The procedures comparison method instance `item`'s body calls, in
    /// order (each a trait method item mono resolves): a provided `ne`
    /// calls `eq`; `lt`, `le`, `gt` and `ge` call `partial_cmp`; `min`
    /// and `max` call `cmp`; `clamp` calls `le`, `lt` and `gt` (the
    /// library's `assert!(min <= max)`, `self < min`, `self > max`). A
    /// reference's method calls its referents' same method.
    pub fn cmp_callees(&mut self, item: TyId, ordering: u32) -> Vec<TyId> {
        let TyKind::FnItem { def, targs, .. } = self.types.kind(item) else {
            return Vec::new();
        };
        // `&mut I`'s `next` calls `I`'s.
        if def != NONE && def == self.iter_methods[1] {
            let args = self.types.list(targs).to_vec();
            let next = self
                .library_traits
                .values()
                .find(|t| t.kind == LibTraitKind::Iter(crate::names::library::ITER_ITERATOR))
                .map(|t| t.method);
            return next
                .and_then(|m| self.cmp_item(m, &args))
                .into_iter()
                .collect();
        }
        let Some((bit, index, t)) = self.cmp_method_of(def) else {
            return Vec::new();
        };
        let args = self.types.list(targs).to_vec();
        let n = if t.rhs == NONE { 1 } else { 2 };
        let mut out = Vec::new();
        match self.cmp_body(item, ordering) {
            CmpBody::Provided => {
                let wanted: Vec<(u8, usize, Vec<TyId>)> = match (bit, index) {
                    (CMP_PARTIAL_EQ, 1) => vec![(CMP_PARTIAL_EQ, 0, args[..n].to_vec())],
                    (CMP_PARTIAL_ORD, 1..=4) => vec![(CMP_PARTIAL_ORD, 0, args[..n].to_vec())],
                    (CMP_ORD, 1 | 2) => vec![(CMP_ORD, 0, vec![args[0]])],
                    (CMP_ORD, 3) => {
                        let pair = vec![args[0], args[0]];
                        vec![
                            (CMP_PARTIAL_ORD, 2, pair.clone()),
                            (CMP_PARTIAL_ORD, 1, pair.clone()),
                            (CMP_PARTIAL_ORD, 3, pair),
                        ]
                    }
                    _ => Vec::new(),
                };
                for (b, i, a) in wanted {
                    if let Some(owner) = self.cmp_method_def(b)
                        && let Some(c) = self.cmp_item(owner.method + i as u32, &a)
                    {
                        out.push(c);
                    }
                }
            }
            CmpBody::Sequence => {
                let elems: Vec<TyId> = args[..n]
                    .iter()
                    .map(|&a| sequence_elem(&self.types, a))
                    .collect();
                // `eq` calls the elements' `ne` (the library's loop).
                let method = if bit == CMP_PARTIAL_EQ {
                    t.method + 1
                } else {
                    t.method
                };
                if let Some(c) = self.cmp_item(method, &elems) {
                    out.push(c);
                }
            }
            CmpBody::Derived => {
                for field in self.equality_fields(args[0]) {
                    if let Some(c) = self.cmp_item(t.method, &[field, field]) {
                        out.push(c);
                    }
                }
            }
            CmpBody::Forward => {
                let referent = |types: &super::ty::Types, t: TyId| match types.kind(t) {
                    TyKind::Reference { referent, .. } => referent,
                    _ => t,
                };
                let inner: Vec<TyId> = args[..n]
                    .iter()
                    .map(|&a| referent(&self.types, a))
                    .collect();
                if let Some(c) = self.cmp_item(def, &inner) {
                    out.push(c);
                }
            }
            _ => {}
        }
        out
    }
}

/// The element type of sequence comparison operand `t`: an array's or
/// slice's, or (a right operand) a referenced slice's; `str`'s `u8`.
fn sequence_elem(types: &super::ty::Types, t: TyId) -> TyId {
    let t = match types.kind(t) {
        TyKind::Reference { referent, .. } => referent,
        _ => t,
    };
    match types.kind(t) {
        _ if t == ty::STR => ty::U8,
        TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
        _ => t,
    }
}
