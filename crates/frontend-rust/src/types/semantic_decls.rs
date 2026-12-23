//! The `--emit-semantics` view's declaration records (PA19): once every
//! signature is checked, [`Cx::collect_semantics`] gathers the semantic
//! owners, their declared parameters and predicates (elaborated with
//! their supertraits and item bounds), and the validated impls. Body
//! typing's records are [`super::semantic`]'s.

use super::semantic::{
    Arg, Bound, Impl, Member, Owner, OwnerKind, Param, PathKind, Pred, region_pairs,
};
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::{GenericKind, ItemKind, Kind, ListId, NodeId};

impl Cx<'_> {
    /// Gathers the declaration records once every signature is checked.
    pub fn collect_semantics(&mut self) -> TResult<()> {
        let mut bound_at: FxMap<u64, TraitRef> = FxMap::default();
        for p in &self.out.traits.preds {
            bound_at.entry(node_key(p.file, p.node)).or_insert(p.tref);
        }
        self.out.semantic.bound_at = bound_at;
        self.collect_owners();
        self.collect_params();
        let k = self.k;
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            let owner_item = match d.kind {
                DefKind::Function => self.out.def_ty[def as usize] != NONE,
                DefKind::Struct | DefKind::Enum | DefKind::Trait | DefKind::TraitAlias => true,
                // An alias's written bounds (PA20 `shorthand/alias-use`),
                // and a family declaration's contract (PA21).
                DefKind::Alias => {
                    !self.out.traits.assoc_of.contains_key(&def)
                        || self.out.traits.families.contains_key(&def)
                }
                DefKind::SelfType => self.semantic_owner(def).is_some(),
                _ => false,
            };
            // A trait's `Self` records nothing beyond its trait's.
            if owner_item && !(d.kind == DefKind::SelfType && self.out.traits.of_self(def)) {
                self.collect_preds(def)?;
            }
        }
        self.elaborate_declarations();
        // A signature lowered twice (its types interned before its
        // bounds', [`Cx::intern_signature_types`]) lists its paths once
        // (the view's order, so equal rows are adjacent).
        let paths = &mut self.out.semantic.paths;
        paths.sort_by_key(|p| (matches!(p.kind, PathKind::Trait { .. }), p.source));
        paths.dedup();
        for at in self.impl_listing() {
            let imp = self.out.traits.impls[at].clone();
            let subject = self.out.traits.selfs[&imp.self_def].template;
            self.out.semantic.impls.push(Impl {
                self_def: imp.self_def,
                subject,
                tref: imp.tref,
            });
            for &(declared, own) in &imp.members {
                let (selected, default) = if own == NONE {
                    (declared, true)
                } else {
                    (own, false)
                };
                self.out
                    .semantic
                    .impl_methods
                    .push((imp.self_def, declared, selected, default));
            }
        }
        Ok(())
    }

    /// The semantic view's impl validation order: definition order, each
    /// impl after the impls an early evaluation in its header made ready,
    /// nested headers' included, in the order they became ready (PA20
    /// `header-readiness`, `generic-bound-forward`: `impl B for X<{<S<u8>
    /// as A>::C}>` after `impl<T: P> A for S<T>` and `impl P for u8`);
    /// impls an evaluation elsewhere made ready keep their place
    /// ([`Readiness::order_under`]).
    fn impl_listing(&self) -> Vec<usize> {
        let count = self.out.traits.impls.len();
        let mut deps: FxMap<u32, Vec<u32>> = FxMap::default();
        for &at in &self.ready.order {
            if let Some(&header) = self.ready.order_under.get(&at) {
                deps.entry(header).or_default().push(at);
            }
        }
        let mut listed = vec![false; count];
        let mut order: Vec<usize> = Vec::with_capacity(count);
        for at in 0..count as u32 {
            for &d in deps.get(&at).map_or(&[][..], Vec::as_slice) {
                if !listed[d as usize] {
                    listed[d as usize] = true;
                    order.push(d as usize);
                }
            }
            if !listed[at as usize] {
                listed[at as usize] = true;
                order.push(at as usize);
            }
        }
        order
    }

    /// The owner index of an impl or trait `Self` definition.
    fn semantic_owner(&self, self_def: u32) -> Option<usize> {
        self.out.semantic.owner_of.get(&self_def).copied()
    }

    fn collect_owners(&mut self) {
        let mut owners: Vec<Owner> = Vec::new();
        let unsafe_of = |cx: &Self, def: u32| {
            // A library item stated without syntax is safe (PA26).
            if cx.k.defs[def as usize].file == NONE {
                return false;
            }
            let (_, _, item) = cx.item_of(def);
            matches!(
                item.kind,
                ItemKind::Trait {
                    is_unsafe: true,
                    ..
                } | ItemKind::Impl {
                    is_unsafe: true,
                    ..
                }
            )
        };
        // A builtin auto trait has no source and owns nothing (PA23).
        for t in self.out.traits.decls.iter().filter(|t| t.self_def != NONE) {
            owners.push(Owner {
                kind: OwnerKind::Trait,
                self_def: t.self_def,
                self_ty: t.self_term,
                trait_def: t.def,
                is_unsafe: unsafe_of(self, t.def),
                is_auto: t.auto,
            });
        }
        for imp in &self.out.traits.impls {
            let Some(info) = self.out.traits.selfs.get(&imp.self_def) else {
                continue;
            };
            owners.push(Owner {
                kind: OwnerKind::TraitImpl,
                self_def: imp.self_def,
                self_ty: info.template,
                trait_def: NONE,
                is_unsafe: unsafe_of(self, imp.self_def),
                is_auto: false,
            });
        }
        for &self_def in &self.drops.impls {
            let Some(info) = self.drops.selfs.get(&self_def) else {
                continue;
            };
            owners.push(Owner {
                kind: OwnerKind::TraitImpl,
                self_def,
                self_ty: info.template,
                trait_def: NONE,
                is_unsafe: unsafe_of(self, self_def),
                is_auto: false,
            });
        }
        for &self_def in &self.out.inherent.impls {
            let Some(info) = self.out.inherent.selfs.get(&self_def) else {
                continue;
            };
            owners.push(Owner {
                kind: OwnerKind::Inherent,
                self_def,
                self_ty: info.template,
                trait_def: NONE,
                is_unsafe: false,
                is_auto: false,
            });
        }
        owners.sort_by_key(|o| o.self_def);
        let mut member_owner: Vec<(u32, u32)> = Vec::new();
        for (&m, &t) in &self.out.traits.member_of {
            member_owner.push((m, self.out.traits.decls[t as usize].self_def));
        }
        for (&m, &i) in &self.out.traits.impl_member {
            member_owner.push((m, self.out.traits.impls[i as usize].self_def));
        }
        // Associated type declarations and definitions (PA20).
        for (&m, &t) in &self.out.traits.assoc_of {
            member_owner.push((m, self.out.traits.decls[t as usize].self_def));
        }
        for (&m, &i) in &self.out.traits.impl_assoc {
            member_owner.push((m, self.out.traits.impls[i as usize].self_def));
        }
        for (&m, &s) in self
            .drops
            .members
            .iter()
            .chain(self.out.inherent.members.iter())
            .chain(self.out.inherent.types.iter())
        {
            member_owner.push((m, s));
        }
        member_owner.sort_unstable();
        let mut owner_of: FxMap<u32, usize> = FxMap::default();
        for (at, o) in owners.iter().enumerate() {
            owner_of.entry(o.self_def).or_insert(at);
        }
        let mut members = Vec::new();
        for (def, self_def) in member_owner {
            let Some(&owner) = owner_of.get(&self_def) else {
                continue;
            };
            let receiver = self.member_receiver(def, owners[owner].self_ty);
            members.push(Member {
                def,
                owner: owner as u32,
                receiver,
            });
            let owner_def = match owners[owner].kind {
                OwnerKind::Trait => owners[owner].trait_def,
                _ => self_def,
            };
            self.out.semantic.member_owner.insert(def, owner_def);
        }
        self.out.semantic.owners = owners;
        self.out.semantic.owner_of = owner_of;
        self.out.semantic.members = members;
    }

    /// A member's receiver type (its first parameter's) and the number of
    /// references around its owner's `Self` (`self_ty`): a value `self`
    /// of a reference `Self` has none (`explicit-self-reference-value`).
    fn member_receiver(&self, def: u32, self_ty: TyId) -> Option<(TyId, u32)> {
        if !self.has_receiver(def) {
            return None;
        }
        let ty = self.out.def_ty[def as usize];
        let TyKind::FnItem { sig, .. } = self.out.types.kind(ty) else {
            return None;
        };
        let TyKind::Function { params, .. } = self.out.types.kind(sig) else {
            return None;
        };
        let &first = self.out.types.list(params).first()?;
        let types = &self.out.types;
        let mut depth = 0;
        let mut at = first;
        while !region_pairs(types, at, self_ty, &mut Vec::new())
            && let TyKind::Reference { referent, .. } = types.kind(at)
        {
            depth += 1;
            at = referent;
        }
        Some((first, depth))
    }

    /// The parameter records and the `Self` and parameter definitions'
    /// types, by owner in definition order.
    fn collect_params(&mut self) {
        let k = self.k;
        let mut defs: Vec<(u32, TyId)> = Vec::new();
        for o in &self.out.semantic.owners {
            defs.push((o.self_def, o.self_ty));
        }
        let mut params: Vec<Param> = Vec::new();
        for def in k.own_defs() {
            let d = &k.defs[def as usize];
            if d.file == NONE {
                continue;
            }
            let trait_decl = self
                .out
                .traits
                .of_def
                .get(&def)
                .map(|&t| self.out.traits.decls[t as usize].clone());
            let is_owner = match d.kind {
                DefKind::Function => self.out.def_ty[def as usize] != NONE,
                DefKind::Struct
                | DefKind::Enum
                | DefKind::Alias
                | DefKind::Trait
                | DefKind::TraitAlias => true,
                DefKind::SelfType => {
                    self.semantic_owner(def).is_some() && !self.out.traits.of_self(def)
                }
                _ => false,
            };
            if !is_owner {
                continue;
            }
            let (file, _, item) = self.item_of(def);
            let ast = &self.k.files[file as usize].ast;
            let configured = &self.k.files[file as usize].configured;
            let inherited = self.inherited_params(def);
            let own: Vec<super::generics::ParamDecl> = self.params_of(def)[inherited..].to_vec();
            if let Some(t) = &trait_decl {
                // The trait's `Self`, owned by its own definition.
                let self_param = own.first().copied();
                if let Some(p) = self_param {
                    params.push(Param {
                        owner: t.self_def,
                        binding: t.self_def,
                        arg: Arg::Type(p.term),
                        default: NONE,
                    });
                }
            }
            let own: Vec<_> = if trait_decl.is_some() {
                own[1..].to_vec()
            } else {
                own
            };
            // `own[i]`'s default is at `first + i`; many parameters are
            // found through an index (a scan per parameter was quadratic:
            // `loop110/scale110.py whereenv`).
            let first = self
                .out
                .generics
                .get(&def)
                .map_or(0, |g| g.params.0 as usize)
                + inherited
                + usize::from(trait_decl.is_some());
            let index: FxMap<u32, usize> = match own.len() > 16 {
                true => own.iter().enumerate().map(|(i, p)| (p.def, i)).collect(),
                false => FxMap::default(),
            };
            // A family's lifetimes follow its parent's in one frame, and
            // it records them without its own type parameters (PA21).
            let family = self.out.traits.families.get(&def).map(|f| f.parent_regions);
            let mut lifetime_index = family.unwrap_or(0);
            let function = d.kind == DefKind::Function;
            for &raw in ast.list(item.generics) {
                let Some(node) =
                    crate::names::walk::active(ast, configured, NodeId::from_index(raw))
                else {
                    continue;
                };
                let Kind::Generic(id) = ast.node(node).kind else {
                    continue;
                };
                let Some(&pdef) = self.def_at.get(&node_key(file, node.index())) else {
                    continue;
                };
                if ast.generic(id).kind == GenericKind::Lifetime {
                    // Only an owner with type or const parameters (a
                    // trait has `Self`) records its lifetimes.
                    if !function && (!own.is_empty() || trait_decl.is_some() || family.is_some()) {
                        params.push(Param {
                            owner: def,
                            binding: pdef,
                            arg: Arg::Region(Region::bound(0, lifetime_index)),
                            default: NONE,
                        });
                    }
                    lifetime_index += 1;
                    continue;
                }
                let found = match index.is_empty() {
                    true => own.iter().position(|p| p.def == pdef),
                    false => index.get(&pdef).copied(),
                };
                let Some(at) = found else {
                    continue;
                };
                let p = &own[at];
                let default = self
                    .out
                    .param_defaults
                    .get(first + at)
                    .copied()
                    .unwrap_or(NONE);
                params.push(Param {
                    owner: def,
                    binding: pdef,
                    arg: Arg::Type(p.term),
                    default,
                });
                defs.push((pdef, if p.is_const() { p.ty } else { p.term }));
            }
        }
        self.library_param_records(&mut params, &mut defs);
        defs.sort_unstable();
        defs.dedup_by_key(|d| d.0);
        self.out.semantic.params = params;
        self.out.semantic.defs = defs;
    }

    /// Elaborates the associated type declarations' bound records (their
    /// supertraits and equalities, PA20 `diamond-equality`,
    /// `member-nested-equality-1`), in declaration order.
    fn elaborate_declarations(&mut self) {
        let mut by_decl: FxMap<u32, Vec<Pred>> = FxMap::default();
        for p in &self.out.semantic.preds {
            if self.out.traits.assoc_of.contains_key(&p.owner) {
                by_decl.entry(p.owner).or_default().push(*p);
            }
        }
        if by_decl.is_empty() {
            return;
        }
        let decls: Vec<u32> = self
            .out
            .traits
            .decls
            .iter()
            .flat_map(|d| d.assoc.iter().copied())
            .collect();
        for decl in decls {
            let Some(mut rows) = by_decl.remove(&decl) else {
                continue;
            };
            let written = rows.len();
            self.elaborate(&mut rows);
            self.out.semantic.preds.extend_from_slice(&rows[written..]);
        }
    }

    /// The number of parameters member `def` inherits from its owner.
    fn inherited_params(&self, def: u32) -> usize {
        if let Some(f) = self.out.traits.families.get(&def) {
            return f.parent_params as usize;
        }
        match self.out.semantic.member_owner.get(&def) {
            Some(&owner) if self.k.defs[def as usize].kind == DefKind::Function => {
                self.params_of(owner).len()
            }
            _ => 0,
        }
    }

    /// The lifetimes a predicate of `def`, whose written generics are
    /// `generics` of `file`, may name, by index: a function's are its
    /// binder's, a family's its frame's (PA21).
    fn pred_lifetimes(&self, def: u32, file: u32, generics: ListId) -> Vec<u32> {
        if self.k.defs[def as usize].kind == DefKind::Function {
            return self.out.generics_of(def).0.iter().map(|p| p.def).collect();
        }
        if let Some(f) = self.out.traits.families.get(&def) {
            let mut slots = vec![NONE; f.frame_regions() as usize];
            for &(d, i) in &f.frame {
                if let Some(slot) = slots.get_mut(i as usize) {
                    *slot = d;
                }
            }
            return slots;
        }
        let ast = &self.k.files[file as usize].ast;
        let configured = &self.k.files[file as usize].configured;
        ast.list(generics)
            .iter()
            .filter_map(|&raw| crate::names::walk::active(ast, configured, NodeId::from_index(raw)))
            .filter(|&n| matches!(ast.node(n).kind, Kind::Generic(id) if ast.generic(id).kind == GenericKind::Lifetime))
            .filter_map(|n| self.def_at.get(&node_key(file, n.index())).copied())
            .collect()
    }

    /// The predicates `def` declares, then their supertrait elaboration.
    fn collect_preds(&mut self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let ast = &self.k.files[file as usize].ast;
        let configured = &self.k.files[file as usize].configured;
        let lifetimes = self.pred_lifetimes(def, file, item.generics);
        let mut written: Vec<(u32, TyId, NodeId)> = Vec::new();
        for &raw in ast.list(item.generics) {
            let Some(node) = crate::names::walk::active(ast, configured, NodeId::from_index(raw))
            else {
                continue;
            };
            let Kind::Generic(id) = ast.node(node).kind else {
                continue;
            };
            let Some(&pdef) = self.def_at.get(&node_key(file, node.index())) else {
                continue;
            };
            let Some(&term) = self.out.param_terms.get(&pdef) else {
                continue;
            };
            for &bound in ast.list(ast.generic(id).bounds) {
                written.push((bound, term, NodeId::from_index(bound)));
            }
        }
        let self_term = self
            .out
            .traits
            .of_def
            .get(&def)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        if let (ItemKind::Trait { bounds, .. }, Some(term)) = (item.kind, self_term) {
            for &bound in ast.list(bounds) {
                written.push((bound, term, NodeId::from_index(bound)));
            }
        }
        // The binder lifetimes of each quantified where-clause bound.
        let mut binder_of: FxMap<u32, Vec<u32>> = FxMap::default();
        for &raw in ast.list(item.where_clause) {
            // A binder's clauses are listed as quantified (PA21).
            let Kind::Where {
                subject,
                bounds,
                has_binder,
                binders,
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if has_binder {
                let count = ast.list(binders).len() as u32;
                let own = self.binder_lifetimes(file, binders);
                for &b in ast.list(bounds) {
                    self.out
                        .traits
                        .quantified
                        .entry(node_key(file, b))
                        .or_insert(count);
                    binder_of.insert(b, own.clone());
                }
            }
            if self.is_lifetime(file, subject) {
                continue;
            }
            let composite = self
                .out
                .semantic
                .subject_at
                .get(&node_key(file, subject.index()))
                .copied();
            let t = match self.where_subject(file, subject, self_term).or(composite) {
                Some(t) => Some(t),
                None => self.projection_subject(file, subject, &lifetimes),
            };
            let Some(t) = t else {
                // A composite subject's user-trait bounds carry it; its
                // lifetime bounds name the lowered subject.
                let outlives = self
                    .out
                    .semantic
                    .outlives_at
                    .get(&node_key(file, subject.index()))
                    .copied();
                for &bound in ast.list(bounds) {
                    if let Some(tref) = self.pred_at(file, bound)
                        && let Some(&t) = self.out.types.list(tref.targs).first()
                    {
                        written.push((bound, t, NodeId::from_index(bound)));
                    } else if let Some(t) = outlives
                        && self.lifetime_bound(file, NodeId::from_index(bound))
                    {
                        written.push((bound, t, NodeId::from_index(bound)));
                    }
                }
                continue;
            };
            for &bound in ast.list(bounds) {
                written.push((bound, t, NodeId::from_index(bound)));
            }
        }
        let mut preds: Vec<Pred> = Vec::new();
        // A trait's equalities follow its `Self: Trait`; others' follow
        // their bound (PA20 `diamond-equality`, `two-results-same`).
        let mut trait_eqs: Vec<Pred> = Vec::new();
        for (raw, subject, node) in written {
            let source = (file, raw);
            // A callable bound's rows (PA21, [`super::callview`]).
            if let Some(rows) = self.callable_pred_rows(def, source) {
                preds.extend(rows);
                continue;
            }
            let bound = match ast.node(node).kind {
                Kind::Bound {
                    value,
                    maybe: false,
                    ..
                } if self.is_lifetime(file, value) => {
                    let text = &self.k.files[file as usize].text[self.span(file, value).range()];
                    let region = if text == "'static" {
                        Region::STATIC
                    } else {
                        let d = self.reference(file, value, Ns::Lifetime);
                        match d.and_then(|d| lifetimes.iter().position(|&l| l == d)) {
                            Some(at) => Region::bound(0, at as u32),
                            // A where-clause binder's own lifetime (PA21
                            // `outlives-implies-static`: `for<'a> T: 'a`).
                            None => match d
                                .and_then(|d| binder_of.get(&raw)?.iter().position(|&l| l == d))
                            {
                                Some(at) => Region::bound(super::quantified::QDEPTH, at as u32),
                                None => continue,
                            },
                        }
                    };
                    Bound::Outlives(region)
                }
                Kind::Bound { maybe: false, .. } => match self.builtin_bound(file, node) {
                    Ok(Some(super::generics::Builtin::Copy)) => Bound::Copy,
                    Ok(Some(super::generics::Builtin::Clone)) => Bound::Clone,
                    Ok(Some(super::generics::Builtin::Sized)) => Bound::Sized,
                    _ => match self.pred_at(file, raw) {
                        Some(tref) => Bound::Trait(tref),
                        None => continue,
                    },
                },
                _ => {
                    if self.is_lifetime(file, node) {
                        let text = &self.k.files[file as usize].text[self.span(file, node).range()];
                        let region = if text == "'static" {
                            Region::STATIC
                        } else {
                            match self
                                .reference(file, node, Ns::Lifetime)
                                .and_then(|d| lifetimes.iter().position(|&l| l == d))
                            {
                                Some(at) => Region::bound(0, at as u32),
                                None => continue,
                            }
                        };
                        Bound::Outlives(region)
                    } else {
                        continue;
                    }
                }
            };
            preds.push(Pred {
                owner: def,
                source,
                subject,
                bound,
            });
            if matches!(bound, Bound::Trait(_)) {
                let mut eqs = self.bound_equalities(def, file, raw);
                self.constraint_bound_preds(def, file, node, &mut eqs, 0);
                match self_term {
                    Some(_) => trait_eqs.extend(eqs),
                    None => preds.extend(eqs),
                }
            }
        }
        if let Some(&t) = self.out.traits.of_def.get(&def) {
            self.order_trait_preds(def, &mut preds);
            let decl = &self.out.traits.decls[t as usize];
            let sd = &self.k.defs[decl.self_def as usize];
            let terms: Vec<u32> = self.params_of(def).iter().map(|p| p.term).collect();
            let regions: Vec<u32> = (0..decl.lifetimes)
                .map(|i| Region::bound(0, i).raw())
                .collect();
            let tref = TraitRef {
                def,
                args: self.out.types.intern_list(&regions),
                targs: self.out.types.intern_list(&terms),
            };
            preds.push(Pred {
                owner: def,
                source: (sd.file, sd.node),
                subject: decl.self_term,
                bound: Bound::Trait(tref),
            });
        }
        preds.extend(trait_eqs);
        if !self.assoc_wheres.normal.is_empty() {
            for p in &mut preds {
                *p = self.normal_pred(def, *p);
            }
        }
        // An alias's written bounds are listed as written
        // (`header-projections/result-alias`).
        if self.k.defs[def as usize].kind != DefKind::Alias {
            self.elaborate_rows(def, (file, self.k.defs[def as usize].node), &mut preds);
        }
        if let ItemKind::Trait { bounds, .. } = item.kind {
            self.note_trait_rows(def, (file, ast.list(bounds)), &preds);
        }
        // A family's contract precedes its result bounds (recorded with
        // its declaration; PA21 `required/forward-declared`).
        if self.out.traits.families.contains_key(&def) {
            self.out
                .semantic
                .family_rows
                .insert(def, preds.len() as u32);
        }
        // Only a family's rows are searched (a scan per owner is quadratic).
        let rows = &mut self.out.semantic.preds;
        let family = self.out.traits.families.contains_key(&def);
        match family
            .then(|| rows.iter().position(|p| p.owner == def))
            .flatten()
        {
            Some(at) => {
                rows.splice(at..at, preds);
            }
            None => rows.extend(preds),
        }
        Ok(())
    }

    /// A where-clause's projection subject (`Self::Out`, `T::Out`,
    /// `<T as A>::Out`), lowered under the owner's lifetimes: all its
    /// bounds are listed with their own sources (PA20
    /// `header-explicit-outlives`, `inherited-forward`).
    fn projection_subject(
        &mut self,
        file: u32,
        subject: NodeId,
        lifetimes: &[u32],
    ) -> Option<TyId> {
        let shaped = match self.k.files[file as usize].ast.node(subject).kind {
            Kind::Qualified { .. } => true,
            Kind::Path { segments, .. } => {
                self.k.files[file as usize].ast.list(segments).len() >= 2
            }
            _ => false,
        };
        if !shaped {
            return None;
        }
        let declared: Vec<(u32, u32)> = lifetimes
            .iter()
            .enumerate()
            .map(|(at, &d)| (d, at as u32))
            .collect();
        let mut nodes = Vec::new();
        let mut lower =
            super::elab::Lower::new(file, super::elab::Mode::Signature, None, &mut nodes);
        lower.declare(declared);
        let t = self.lower(&mut lower, subject).ok()?.as_canon()?;
        matches!(self.out.types.kind(t), TyKind::Projection { .. }).then_some(t)
    }

    /// The lowered subject of a where-clause: a parameter or `Self`.
    /// Whether where-clause bound `node` is a lifetime.
    fn lifetime_bound(&self, file: u32, node: NodeId) -> bool {
        match self.k.files[file as usize].ast.node(node).kind {
            Kind::Bound {
                value,
                maybe: false,
                ..
            } => self.is_lifetime(file, value),
            _ => self.is_lifetime(file, node),
        }
    }

    fn where_subject(&self, file: u32, subject: NodeId, self_term: Option<TyId>) -> Option<TyId> {
        let def = self.reference(file, subject, Ns::Type)?;
        match self.k.defs[def as usize].kind {
            DefKind::SelfType => self_term.or_else(|| {
                self.out
                    .traits
                    .selfs
                    .get(&def)
                    .or_else(|| self.out.inherent.selfs.get(&def))
                    .or_else(|| self.drops.selfs.get(&def))
                    .map(|s| s.template)
            }),
            _ => self.out.param_terms.get(&def).copied(),
        }
    }

    /// The trait application recorded for bound node `(file, node)`.
    /// The equality rows of the associated equalities the trait bound
    /// at `node` writes (`A<Out = X>`), for owner `def` (PA20).
    pub(super) fn bound_equalities(&mut self, def: u32, file: u32, node: u32) -> Vec<Pred> {
        let Some(eqs) = self
            .out
            .semantic
            .constraint_eqs
            .get(&node_key(file, node))
            .cloned()
        else {
            return Vec::new();
        };
        eqs.into_iter()
            .map(|(at, r)| {
                let (subject, value) = self.equality_parts(r);
                Pred {
                    owner: def,
                    source: (file, at),
                    subject,
                    bound: Bound::Equal(value),
                }
            })
            .collect()
    }

    /// The rows of the associated bounds bound `bound` writes (`I:
    /// It<Item: IntoIt<IntoIter = U>>`), in written order: each nested
    /// bound on its projection, then its own equalities and nested
    /// bounds (PA20 `flatten-shape`, `where-bounded-premise`).
    fn constraint_bound_preds(
        &mut self,
        def: u32,
        file: u32,
        bound: NodeId,
        out: &mut Vec<Pred>,
        depth: u32,
    ) {
        let Kind::Bound { value, .. } = self.k.files[file as usize].ast.node(bound).kind else {
            return;
        };
        if depth > 8 {
            return;
        }
        for arg in self.path_args(file, value) {
            let Kind::Constraint { bounds, .. } = self.k.files[file as usize].ast.node(arg).kind
            else {
                continue;
            };
            for &nested in self.k.files[file as usize].ast.list(bounds) {
                let Some(tref) = self.pred_at(file, nested) else {
                    continue;
                };
                let subject = self.out.types.list(tref.targs)[0];
                out.push(Pred {
                    owner: def,
                    source: (file, nested),
                    subject,
                    bound: Bound::Trait(tref),
                });
                out.extend(self.bound_equalities(def, file, nested));
                self.constraint_bound_preds(def, file, NodeId::from_index(nested), out, depth + 1);
            }
        }
    }

    pub(super) fn pred_at(&self, file: u32, node: u32) -> Option<TraitRef> {
        self.out
            .semantic
            .bound_at
            .get(&node_key(file, node))
            .copied()
    }

    /// Appends each trait predicate's supertraits, once.
    /// The region of an outlives supertrait bound (`trait A<'a>: 'a`) of
    /// trait application `r`: `'static`, or `r`'s argument for the
    /// trait's lifetime.
    pub(super) fn super_outlives(&self, file: u32, bound: NodeId, r: TraitRef) -> Option<Region> {
        let ast = &self.k.files[file as usize].ast;
        let value = match ast.node(bound).kind {
            Kind::Bound {
                value,
                maybe: false,
                ..
            } if self.is_lifetime(file, value) => value,
            _ if self.is_lifetime(file, bound) => bound,
            _ => return None,
        };
        if &self.k.files[file as usize].text[self.span(file, value).range()] == "'static" {
            return Some(Region::STATIC);
        }
        let def = self.reference(file, value, Ns::Lifetime)?;
        let (_, _, item) = self.item_of(r.def);
        let lifetimes = ast
            .list(item.generics)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .filter(|&n| matches!(ast.node(n).kind, Kind::Generic(id) if ast.generic(id).kind == GenericKind::Lifetime));
        let at = lifetimes
            .map(|n| self.def_at.get(&node_key(file, n.index())).copied())
            .position(|d| d == Some(def))?;
        self.out
            .types
            .list(r.args)
            .get(at)
            .map(|&raw| Region::from_raw(raw))
    }
}
