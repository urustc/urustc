//! Imported traits and trait impls (metadata version 10): a source core's
//! trait is stated as a library trait is ([`super::libtraits`]), without
//! syntax: its `Self` and parameters, supertraits and member functions; each
//! of its impls in the graph follows it, indexed for selection with the
//! library's stated impls ([`Cx::check_trait_impls`]). A function's or impl's
//! trait predicates are recorded with no source node.
//!
//! A trait is declared once; its impls in the graph are stated by their
//! `Self` heads ([`Cx::state_impls`]: one scan of the graph's impl heads,
//! at the first trait), so a client's goal of an imported trait sees the
//! provider's impls that may answer it, negative ones included. The
//! provider proved them: nothing is re-checked.

use super::imported::bad_import;
use super::traits::{ImplDecl, TraitDecl, TraitPred, TraitRef};
use super::ty::List;
use super::{Cx, TResult};
use crate::metadata::{Decl, DeclKind, ParamRecord, PredRecord};
use crate::names::NONE;

impl Cx<'_> {
    /// Declares imported trait `def` (crate `c`), its members and every
    /// impl of it in the graph.
    pub(super) fn declare_imported_trait(&mut self, c: u32, def: u32) -> TResult<()> {
        if self.out.traits.of_def.contains_key(&def) {
            return Ok(());
        }
        let Some((
            _,
            Decl::Trait {
                self_ordinal,
                auto,
                is_const,
                deny_explicit,
                lifetimes,
                params,
                mut supers,
                wheres,
                outlives,
                members: flagged,
                assoc,
                consts,
                inherent,
                verdict,
                ..
            },
        )) = self.k.imported.decl(def)
        else {
            return Err(bad_import());
        };
        let imported = &self.k.imported;
        let self_def = imported.def_of(c, self_ordinal);
        // A member its provider could not transport is not one.
        let artifact = imported.artifact(c);
        let members: Vec<u32> = flagged
            .iter()
            .filter(|&&(m, _)| artifact.head(m).kind != DeclKind::Opaque)
            .map(|&(m, _)| imported.def_of(c, m))
            .collect();
        let assoc: Vec<u32> = assoc.iter().map(|&a| imported.def_of(c, a)).collect();
        // Its constants (version 24), as a sourced trait's.
        let consts: Vec<u32> = consts
            .iter()
            .filter(|&&m| artifact.head(m).kind != DeclKind::Opaque)
            .map(|&m| imported.def_of(c, m))
            .collect();
        // Its dyn compatibility and the members its objects lack, as the
        // provider decided them (version 11).
        self.import_verdict(
            def,
            verdict.map(|((krate, item), code)| (imported.def_in(c, krate, item), code)),
        );
        for &(m, flags) in &flagged {
            self.out
                .traits
                .imported_flags
                .insert(self.k.imported.def_of(c, m), flags);
            if flags & crate::metadata::MEMBER_OPTOUT != 0 {
                self.out
                    .object_optouts
                    .insert(self.k.imported.def_of(c, m), ());
            }
            // Its const policy (version 13).
            if flags & crate::metadata::MEMBER_NONCONST != 0 {
                self.out
                    .traits
                    .nonconst_members
                    .insert(self.k.imported.def_of(c, m), ());
            }
        }
        if is_const {
            self.out.traits.const_items.insert(def, ());
        }
        if deny_explicit {
            self.out.traits.deny_explicit.insert(def, ());
        }
        // Its objects' inherent members (`impl dyn Trait`) are keyed by
        // the trait, as a sourced object impl's are.
        let stated = self.members_to_state(def, c, &inherent);
        self.out.decoding.members.extend(stated);
        // Its language role the solver knows (`destruct` and
        // `pointee_trait`: every type).
        let lang = self
            .out
            .decoding
            .langs
            .iter()
            .find(|l| l.0 == def)
            .map(|l| l.1);
        let traits = &mut self.out.traits;
        if let Some(l) = lang {
            traits.state_lang(l, def);
        }
        let at = traits.decls.len() as u32;
        traits.of_def.insert(def, at);
        traits.of_self.insert(self_def, at);
        traits.decls.push(TraitDecl {
            def,
            self_def,
            self_term: NONE,
            members: members.clone(),
            assoc: assoc.clone(),
            consts: consts.clone(),
            lifetimes,
            checked: true,
            auto,
            lang,
        });
        // `Self` is its first parameter.
        let terms = self.import_params(c, def, &params)?;
        self.param_bits(c, &params);
        let self_term = self
            .out
            .types
            .list(terms)
            .first()
            .copied()
            .ok_or_else(bad_import)?;
        self.out.traits.decls[at as usize].self_term = self_term;
        self.out.traits.selfs.insert(
            self_def,
            super::drops::SelfInfo {
                template: self_term,
                count: lifetimes,
            },
        );
        self.import_defaults(c, def, &params)?;
        for &m in &members {
            let name = self.k.defs[m as usize].name.0;
            let traits = &mut self.out.traits;
            traits.member_of.insert(m, at);
            traits.member_named.entry((def, name)).or_insert(m);
            traits.members_by_name.entry(name).or_default().push(m);
        }
        for &m in &consts {
            let name = self.k.defs[m as usize].name.0;
            let traits = &mut self.out.traits;
            traits.member_of.insert(m, at);
            traits.const_named.entry((def, name)).or_insert(m);
            traits.consts_by_name.entry(name).or_default().push(m);
        }
        // Its associated types (version 12), each its identity projection
        // `<Self as Trait<..>>::Item` with its built-in result bounds, as
        // a library trait's are stated.
        let mut bounded = Vec::new();
        let mut contracts = Vec::new();
        for &a in &assoc {
            let Some((
                _,
                Decl::AssocType {
                    bits,
                    supers,
                    preds,
                    outlives,
                    family,
                    ..
                },
            )) = self.k.imported.decl(a)
            else {
                return Err(bad_import());
            };
            // A generic associated type's own lifetimes and parameters
            // follow its trait's (version 27).
            let regions = family.as_ref().map_or(0, |f| f.regions);
            let identity_args: Vec<u32> = (0..lifetimes + regions)
                .map(|i| super::ty::Region::bound(0, i).raw())
                .collect();
            let identity_args = self.out.types.intern_list(&identity_args);
            let mut targs = terms;
            if let Some(family) = family {
                let parent = (def, lifetimes, self.out.types.list(terms).len() as u32);
                if let Some(own) =
                    self.import_family(c, a, parent, (regions, family.params.as_slice()))?
                {
                    targs = own;
                }
                if !family.preds.is_empty() || !family.outlives.is_empty() {
                    contracts.push((a, family));
                }
            }
            let name = self.k.defs[a as usize].name.0;
            let traits = &mut self.out.traits;
            traits.assoc_of.insert(a, at);
            traits.assoc_named.entry((def, name)).or_insert(a);
            if !outlives.is_empty() {
                traits.assoc_outlives.insert(
                    a,
                    outlives
                        .iter()
                        .map(|&r| super::ty::Region::from_raw(r))
                        .collect(),
                );
            }
            self.out.def_ty[a as usize] = self.out.types.intern(super::ty::TyKind::Projection {
                def: a,
                owner: def,
                args: identity_args,
                targs,
            });
            self.out.records.assoc_bits.insert(a, bits);
            if supers != 0 {
                self.out.records.assoc_supers.insert(a, supers);
            }
            if !preds.is_empty() {
                bounded.push((a, preds));
            }
        }
        // Its predicates, the supertraits first, as a source trait's: an
        // application or impl of it must meet them all. (An alias holds by
        // its own, version 24, `super::traitalias`.)
        let count = supers.len() as u32;
        supers.extend(wheres);
        let (start, end) = self.import_preds(c, &supers)?;
        self.out.traits.supers.insert(def, (start, start + count));
        let alias = self.k.defs[def as usize].kind == crate::names::DefKind::TraitAlias;
        if start != end || alias {
            self.out.traits.pred_range.insert(def, (start, end));
        }
        if !outlives.is_empty() {
            self.import_trait_outlives(c, def, outlives)?;
        }
        // Its associated types' user-trait bounds, once it is declared.
        for (a, preds) in bounded {
            let range = self.import_preds(c, &preds)?;
            self.out.traits.pred_range.insert(a, range);
        }
        // The generic ones' contracts, which a client's impl must meet
        // (version 41; alloc's `AsyncFnMut for Box<F>`).
        for (a, family) in contracts {
            let preds = self.import_preds(c, &family.preds)?;
            let (from, to) = self.import_outlives(c, family.outlives)?;
            let outlives = self.out.predicates[from as usize..to as usize].to_vec();
            if let Some(f) = self.out.traits.families.get_mut(&a) {
                (f.preds, f.outlives) = (preds, outlives);
            }
        }
        // A provided method waits until something names it: `Iterator` has
        // 70 whose types are 30 adapters with all their impls. The crate
        // does by a name it writes (a call, a path, an impl's own method)
        // or by a comparison operator, a decoded body, an instance or an
        // object's table by its definition.
        let compared = [super::opcall::LANG_EQ, super::opcall::LANG_ORD];
        let written = |m: u32| {
            let k = self.k;
            !k.imported.artifact(c).provides()
                || (k.member_names).contains_key(&k.defs[m as usize].name.0)
                || (compared.iter())
                    .any(|&lang| self.out.traits.source_defs.get(&(lang as u32)) == Some(&def))
        };
        let waits = |m: u32| {
            let flags = self.out.traits.imported_flags.get(&m).copied();
            flags.unwrap_or(0) & crate::metadata::MEMBER_PROVIDED != 0 && !written(m)
        };
        let stated: Vec<u32> = (members.iter().copied().filter(|&m| !waits(m)))
            .chain(consts)
            .collect();
        for m in stated {
            self.declare_import(m)?;
        }
        // Its impls are stated with the session's ([`Cx::state_impls`]):
        // it is a head too, its objects' principal.
        self.out.decoding.stated_traits.push(def);
        self.out.decoding.stated_heads.push(def);
        Ok(())
    }

    /// States the impls that wait: a declared trait's whose `Self` has no
    /// nominal head (a parameter, a primitive, a reference, a tuple: any
    /// client may ask them) or a stated one, and a stated head's of the
    /// declared traits. An impl whose `Self` is a nominal type the client
    /// has not reached answers no goal it can pose (a type exists in the
    /// client once its declaration is stated), so a client pays for the
    /// impls of the types it reaches, not for every impl of the traits it
    /// names. An impl whose provider says so waits for another type of its
    /// header too.
    pub(super) fn state_impls(&mut self) -> TResult<()> {
        use crate::metadata::section;
        let mut batch: Vec<(u32, u32)> = Vec::new();
        loop {
            let decoding = &mut self.out.decoding;
            if let Some(t) = decoding.stated_traits.pop() {
                for (head, imp, waits) in self.impls_by(section::IMPLS_BY_TRAIT, t) {
                    if head == NONE || self.head_stated(head) {
                        self.state_or_wait(imp, waits, &mut batch);
                    }
                }
            } else if let Some(h) = decoding.stated_heads.pop() {
                batch.extend(decoding.waiting.remove(&h).into_iter().flatten());
                for (t, imp, waits) in self.impls_by(section::IMPLS_BY_HEAD, h) {
                    if self.out.traits.of_def.contains_key(&t) {
                        self.state_or_wait(imp, waits, &mut batch);
                    }
                }
            } else {
                return Ok(());
            }
            for (c, ordinal) in batch.drain(..) {
                self.declare_imported_impl(c, ordinal)?;
            }
            // Each specializing impl's parent (version 15), once its
            // batch is declared: a parent's `Self` is its child's head or
            // a parameter, so it is stated with it or already.
            while let Some((child, parent)) = self.out.decoding.spec_parents.pop() {
                let (c, ordinal) = self.k.imported.origin(parent).ok_or_else(bad_import)?;
                self.declare_imported_impl(c, ordinal)?;
                let (Some(&child), Some(&parent)) = (
                    self.out.traits.impl_of.get(&child),
                    self.out.traits.impl_of.get(&parent),
                ) else {
                    return Err(bad_import());
                };
                self.out.traits.spec_parent.insert(child, parent);
            }
        }
    }

    /// Puts impl `imp` in `batch`, unless the type it waits for (or
    /// [`NONE`]) is not stated.
    fn state_or_wait(&mut self, imp: (u32, u32), waits: u32, batch: &mut Vec<(u32, u32)>) {
        match waits == NONE || self.head_stated(waits) {
            true => batch.push(imp),
            false => (self.out.decoding.waiting.entry(waits).or_default()).push(imp),
        }
    }

    /// The source core's `Drop` trait, or [`NONE`]: its role, read once.
    fn drop_role(&mut self) -> u32 {
        if let Some(role) = self.out.decoding.drop_role {
            return role;
        }
        let role = self
            .k
            .imported
            .source_role(crate::metadata::LANG_ROLE, "drop");
        let role = role.unwrap_or(NONE);
        self.out.decoding.drop_role = Some(role);
        role
    }

    /// Whether head `def` is stated: a reserved nominal type, or a
    /// declared trait (its objects' principal).
    fn head_stated(&self, def: u32) -> bool {
        self.out.def_ty[def as usize] != NONE || self.out.traits.of_def.contains_key(&def)
    }

    /// Declares the impl whose `Self` is crate `c`'s declaration
    /// `ordinal`: its parameters, application, predicates and members.
    fn declare_imported_impl(&mut self, c: u32, ordinal: u32) -> TResult<()> {
        let imported = &self.k.imported;
        let self_def = imported.def_of(c, ordinal);
        if self.out.traits.impl_of.contains_key(&self_def) {
            return Ok(());
        }
        let Decl::Impl {
            tref,
            negative,
            reserved,
            is_const,
            lifetimes,
            params,
            preds,
            outlives,
            blind,
            members,
            assoc,
            consts,
            parent,
        } = imported.artifact(c).decl(ordinal)
        else {
            return Err(bad_import());
        };
        let trait_def = imported.def_in(c, tref.krate, tref.ordinal);
        if !blind.is_empty() {
            self.out.decoding.blind.insert(self_def, blind);
        }
        // A declaration of its trait, of the trait's crate.
        let of_trait = tref.krate;
        if let Some((krate, parent)) = parent {
            let parent = imported.def_in(c, krate, parent);
            self.out.decoding.spec_parents.push((self_def, parent));
        }
        let members: Vec<(u32, u32)> = members
            .iter()
            .map(|&(t, i)| {
                (
                    imported.def_in(c, of_trait, t),
                    if i == u32::MAX {
                        NONE
                    } else {
                        imported.def_of(c, i)
                    },
                )
            })
            .collect();
        // A providing core's member functions are declared when an
        // instance selects them ([`Typed::resolve_member`]): a client
        // states the members it calls, not every member of the impls it
        // states. A destructor is declared here: its aggregate's record
        // names it.
        let lazy = imported.artifact(c).provides() && self.drop_role() != trait_def;
        self.import_params(c, self_def, &params)?;
        self.param_bits(c, &params);
        let targs = self.import_types(c, &tref.targs)?;
        let self_ty = self.out.types.list(targs)[0];
        let at = self.out.traits.impls.len() as u32;
        self.out.traits.impls.push(ImplDecl {
            self_def,
            tref: TraitRef {
                def: trait_def,
                args: self.out.types.intern_list(&tref.args),
                targs,
            },
            members,
            // (Only the checks of a source impl read these.)
            defined: Vec::new(),
            assoc_defined: Vec::with_capacity(assoc.len()),
            assoc: Vec::with_capacity(assoc.len()),
            consts_defined: Vec::new(),
            consts: Vec::new(),
            lifetimes,
        });
        self.out.traits.impl_of.insert(self_def, at);
        // Its associated constants' definitions (version 24), `u32::MAX`
        // its trait's default; one its provider could not transport stops
        // the client only when read ([`crate::monomorphization`]).
        for (decl, own) in consts {
            let imported = &self.k.imported;
            let (decl, own) = (
                imported.def_in(c, of_trait, decl),
                if own == u32::MAX {
                    NONE
                } else {
                    imported.def_of(c, own)
                },
            );
            let traits = &mut self.out.traits;
            traits.impls[at as usize].consts.push((decl, own));
            if own != NONE {
                traits.impl_member.insert(own, at);
                traits.impls[at as usize].consts_defined.push(own);
                if !matches!(imported.decl(own), Some((_, Decl::Opaque { .. }))) {
                    self.declare_import(own)?;
                }
            }
        }
        if negative {
            self.out.traits.negative.insert(at, ());
        }
        if reserved {
            self.out.traits.reserved.insert(at, ());
        }
        if is_const {
            self.out.traits.const_items.insert(self_def, ());
        }
        self.out.traits.selfs.insert(
            self_def,
            super::drops::SelfInfo {
                template: self_ty,
                count: lifetimes,
            },
        );
        let range = self.import_preds(c, &preds)?;
        self.out.traits.pred_range.insert(self_def, range);
        if !outlives.is_empty() {
            let range = self.import_outlives(c, outlives)?;
            self.out.generics.entry(self_def).or_default().predicates = range;
        }
        // Its associated types' definitions (version 12), as a stated
        // library impl's.
        for (decl, own, ty, own_params) in assoc {
            let imported = &self.k.imported;
            let (decl, own) = (imported.def_in(c, of_trait, decl), imported.def_of(c, own));
            // A family's definition is over the impl's lifetimes, then the
            // family's own (version 27).
            if let Some(regions) = self.out.traits.families.get(&decl).map(|f| f.regions) {
                let parent = (self_def, lifetimes, params.len() as u32);
                self.import_family(c, own, parent, (regions, &own_params))?;
            }
            let ty = self.import_type(c, ty)?;
            self.out.def_ty[own as usize] = ty;
            let traits = &mut self.out.traits;
            traits.assoc_ty.insert(own, ty);
            traits.impl_assoc.insert(own, at);
            traits.impls[at as usize].assoc_defined.push(own);
            traits.impls[at as usize].assoc.push((decl, own));
        }
        for member in 0..self.out.traits.impls[at as usize].members.len() {
            let (declared, i) = self.out.traits.impls[at as usize].members[member];
            if i != NONE {
                self.out.traits.impl_member.insert(i, at);
                // A use of the trait's opaque result asks the impl for its
                // own before any instance does (version 41).
                let refines = self.out.defines_opaque(declared);
                if !lazy || refines {
                    self.declare_import(i)?;
                }
                if refines {
                    let tref = self.out.traits.impls[at as usize].tref;
                    self.record_trait_results(declared, i, tref);
                }
            }
        }
        // Indexed with the library's stated impls ([`Cx::check_trait_impls`]:
        // its `Self` has no source file).
        Ok(())
    }

    /// Records the outlives predicates of trait `def`'s header, those of
    /// `Self` ([`super::traits::Traits::self_outlives`]) and of its
    /// associated types (`where Self::Out: 'a`) as a source trait's.
    fn import_trait_outlives(
        &mut self,
        c: u32,
        def: u32,
        outlives: Vec<(crate::metadata::nominal::OutlivesSubject, u32)>,
    ) -> TResult<()> {
        let (from, to) = self.import_outlives(c, outlives)?;
        self.out.generics.entry(def).or_default().predicates = (from, to);
        let decl = &self.out.traits.decls[self.out.traits.of_def[&def] as usize];
        let (self_term, assoc) = (decl.self_term, decl.assoc.clone());
        for at in from..to {
            let super::Predicate { subject, bound } = self.out.predicates[at as usize];
            let super::Subject::Type(subject) = subject else {
                continue;
            };
            if subject == self_term {
                self.out
                    .traits
                    .self_outlives
                    .entry(def)
                    .or_default()
                    .push(bound);
            } else if let Some(&a) =
                (assoc.iter()).find(|&&a| self.out.def_ty[a as usize] == subject)
            {
                (self.out.traits.assoc_where_outlives.entry(a).or_default()).push(bound);
            }
        }
        Ok(())
    }

    /// Records generic associated type declaration or definition `def`
    /// of crate `c` (version 27): its trait or impl with its lifetime and
    /// parameter counts, its own lifetime count, and all its parameters
    /// when it declares some, whose terms are returned. An impl's
    /// definition has no contract: its provider proved it.
    fn import_family(
        &mut self,
        c: u32,
        def: u32,
        (parent, parent_regions, parent_params): (u32, u32, u32),
        (regions, params): (u32, &[ParamRecord]),
    ) -> TResult<Option<List>> {
        let own = (params.len() as u32).saturating_sub(parent_params);
        self.out.types.set_family(def, regions, own);
        let terms = match params {
            [] => {
                // An application's arguments follow its parent's.
                let params = self.out.generics.get(&parent).map(|g| g.params);
                self.out.generics.entry(def).or_default().params = params.unwrap_or_default();
                None
            }
            params => {
                let terms = self.import_params(c, def, params)?;
                self.param_bits(c, params);
                Some(terms)
            }
        };
        let family = super::family::Family {
            parent_regions,
            parent_params,
            regions,
            params: own,
            ..Default::default()
        };
        self.out.traits.families.insert(def, family);
        Ok(terms)
    }

    /// Records crate `c`'s predicates as a contiguous range of
    /// [`super::traits::Traits::preds`], their traits declared first.
    pub(super) fn import_preds(&mut self, c: u32, preds: &[PredRecord]) -> TResult<(u32, u32)> {
        let trefs = self.import_trefs(c, preds)?;
        let first = self.out.traits.preds.len() as u32;
        for (tref, constness) in trefs {
            let at = self.out.traits.push_pred(TraitPred {
                tref,
                file: NONE,
                node: NONE,
            });
            // Its bound's constness (`[const]`, `const`).
            if constness != crate::syntax::BOUND_PLAIN {
                self.out.traits.imported_constness.insert(at, constness);
            }
        }
        Ok((first, self.out.traits.preds.len() as u32))
    }

    /// The trait applications and equalities that records `preds` of crate
    /// `c` state, each with its bound's constness, their traits declared.
    pub(super) fn import_trefs(
        &mut self,
        c: u32,
        preds: &[PredRecord],
    ) -> TResult<Vec<(TraitRef, u8)>> {
        let mut trefs = Vec::with_capacity(preds.len());
        for p in preds {
            let def = self.k.imported.def_in(c, p.krate, p.ordinal);
            let (tc, _) = self.k.imported.origin(def).ok_or_else(bad_import)?;
            // An equality's associated type is declared with its trait.
            let owner = match self.k.imported.kind(def) {
                Some(DeclKind::AssocType) => match self.k.imported.decl(def) {
                    Some((_, Decl::AssocType { owner, .. })) => self.k.imported.def_of(tc, owner),
                    _ => def,
                },
                _ => def,
            };
            self.declare_imported_trait(tc, owner)?;
            let targs = self.import_types(c, &p.targs)?;
            let args = self.out.types.intern_list(&p.args);
            trefs.push((TraitRef { def, args, targs }, p.constness));
        }
        Ok(trefs)
    }

    /// Records imported parameters' built-in bounds.
    pub(super) fn param_bits(&mut self, c: u32, params: &[ParamRecord]) {
        for p in params.iter().filter(|p| p.bits != 0) {
            let pdef = self.k.imported.def_of(c, p.ordinal);
            *self.out.records.param_bounds.entry(pdef).or_default() |= p.bits;
        }
    }

    /// The trait whose member function or constant `def` is, if any, as
    /// its provider's member table says.
    pub(super) fn member_trait(&self, def: u32) -> Option<u32> {
        let imported = &self.k.imported;
        let (c, ordinal) = imported.origin(def)?;
        let artifact = imported.artifact(c);
        if ordinal == crate::metadata::ROOT || artifact.source.is_none() {
            return None;
        }
        match artifact.member_owner(ordinal)? {
            crate::metadata::index::MemberOwner::Trait(t) => Some(imported.def_of(c, t)),
            crate::metadata::index::MemberOwner::Inherent(..) => None,
        }
    }

    /// Whether imported ADT `def` implements its source core's
    /// `LegacyReceiver`: a method may take its `Self` behind it.
    pub(super) fn imported_receiver(&self, def: u32) -> bool {
        let legacy = (self.k.imported).source_role(crate::metadata::LANG_ROLE, "legacy_receiver");
        legacy.is_some_and(|legacy| {
            (self
                .impls_by(crate::metadata::section::IMPLS_BY_HEAD, def)
                .iter())
            .any(|&(of, ..)| of == legacy)
        })
    }

    /// The graph's trait impls of imported trait or `Self` head `key`
    /// (`table` says which: [`section::IMPLS_BY_TRAIT`] or
    /// [`section::IMPLS_BY_HEAD`]), in graph and declaration order: each
    /// one's other definition (its head, [`NONE`] for a `Self` without a
    /// nominal one, or its trait), its crate and ordinal, and the
    /// definition it waits for ([`NONE`] without one). Its providers wrote
    /// the tables: a client reads the impls it states.
    fn impls_by(&self, table: usize, key: u32) -> Vec<(u32, (u32, u32), u32)> {
        let imported = &self.k.imported;
        let Some((target, ordinal)) = imported.origin(key) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        let sources = (imported.graph.crates.iter().enumerate())
            .filter(|&(c, a)| a.source.is_some() && imported.is_linked(c as u32));
        for (c, artifact) in sources {
            let c = c as u32;
            let Some(krate) = imported.crate_in(c, target) else {
                continue;
            };
            for row in artifact.impls_by(table, krate, ordinal) {
                let other = match row.other.0 {
                    crate::metadata::index::NO_HEAD => NONE,
                    krate => imported.def_in(c, krate, row.other.1),
                };
                let waits =
                    (row.waits).map_or(NONE, |(krate, named)| imported.def_in(c, krate, named));
                all.push((other, (c, row.ordinal), waits));
            }
        }
        all
    }
}
