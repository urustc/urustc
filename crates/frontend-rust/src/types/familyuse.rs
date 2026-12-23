//! A family application's contract at its uses (PA21).
//!
//! A written family projection (`T::Out<'a, U>`, a constraint's `F<Out<U>
//! = X>`) is well formed when the family's where-clauses and inline
//! parameter bounds hold for its arguments in the writing item's
//! environment: its user-trait clauses are proved like a projection's
//! trait application ("associated type requires an unambiguous
//! implementation" at the projection), its built-in bounds are checked on
//! the arguments, and its outlives clauses are the item's lifetime needs
//! at the projection ("associated type lifetime requirement is not
//! satisfied"), as rustc's well-formedness of an alias registers the
//! GAT's predicates (`predicates_of` the associated item).

use super::declregions::{RNode, components};
use super::elab::{Lower, Mode, NominalUse};
use super::infer::T;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};

impl Cx<'_> {
    /// Whether family projection use `u` of `owner` meets its family's
    /// contract under `env` (its region needs recorded at the current
    /// site).
    pub(super) fn family_use_holds(
        &mut self,
        owner: u32,
        env: &[TraitRef],
        file: u32,
        node: NodeId,
        u: &NominalUse,
    ) -> TResult<bool> {
        let Some(f) = self.out.traits.families.get(&u.member).cloned() else {
            return Ok(true);
        };
        let skip = f.parent_params as usize;
        let params: Vec<super::generics::ParamDecl> =
            self.params_of(u.member).get(skip..).unwrap_or(&[]).to_vec();
        for (i, p) in params.iter().enumerate() {
            if p.is_const() {
                continue;
            }
            let Some(&arg) = u.targs.get(skip + i) else {
                continue;
            };
            let bits = self
                .out
                .records
                .param_bounds
                .get(&p.def)
                .copied()
                .unwrap_or(0)
                & super::adt::IMPL_BUILTINS;
            let sized = if self.out.types.is_sized(p.term) {
                super::generics::SIZED_BOUND
            } else {
                0
            };
            if bits | sized != 0 && !self.meets_builtin_of(owner, arg, bits | sized) {
                return Ok(false);
            }
        }
        let b = u.binders;
        for p in f.trefs(&self.out.traits.preds) {
            let goal = self.instantiate_pred(p, &u.targs, Some(&u.regions));
            let regions = self.instantiate_regions(p.args, Some(&u.regions));
            // Under function pointer binders, a clause naming a binder's
            // region is not checked; the rest is the owner's.
            if b > 0
                && (goal
                    .iter()
                    .any(|&t| super::declproof::escapes_deep(&self.out.types, t, b))
                    || regions
                        .iter()
                        .any(|r| r.as_bound().is_some_and(|(d, _)| d < b)))
            {
                continue;
            }
            let goal: Vec<TyId> = goal
                .into_iter()
                .map(|t| {
                    if b > 0 {
                        super::declproof::shift_out(&mut self.out.types, t, b)
                    } else {
                        t
                    }
                })
                .collect();
            let regions: Vec<Region> = regions
                .into_iter()
                .map(|r| super::declregions::free(r, b).unwrap_or(r))
                .collect();
            if !self.proves(env, p.def, &goal, &regions, 0, file, node)? {
                return Ok(false);
            }
        }
        self.family_use_outlives(u);
        Ok(true)
    }

    /// Records the outlives clauses of the families each written type
    /// `(root, at)` applies (lowered in lifetime frame `frame`) as
    /// lifetime needs at `at` (a constraint's value, an associated type's
    /// bound: rustc's well-formedness of the bound's term). They are the
    /// clause's own, not deferred as a use's in a signature is.
    pub(super) fn value_family_needs(
        &mut self,
        file: u32,
        values: &[(NodeId, NodeId)],
        frame: &[(u32, u32)],
    ) {
        let site = self.proofs.site;
        let first = self.proofs.needs.as_ref().map_or(0, Vec::len);
        for &(root, at) in values {
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(frame.to_vec());
            lower.nominal = Some(Vec::new());
            if self.lower(&mut lower, root).is_err() {
                continue;
            }
            self.proofs.site = (file, at.index(), super::assoc::LIFETIME);
            for u in lower.nominal.take().unwrap_or_default() {
                if u.projection != NONE {
                    self.family_use_outlives(&u);
                }
            }
        }
        for n in self.proofs.needs.iter_mut().flat_map(|n| &mut n[first..]) {
            n.deferred = false;
        }
        self.proofs.site = site;
    }

    /// Records family use `u`'s outlives clauses as lifetime needs at the
    /// current site (while recording).
    pub(super) fn family_use_outlives(&mut self, u: &NominalUse) {
        let Some(f) = self.out.traits.families.get(&u.member) else {
            return;
        };
        if self.proofs.needs.is_none() || f.outlives.is_empty() {
            return;
        }
        let outlives = f.outlives.clone();
        let mut pairs = Vec::new();
        match u.binders {
            0 => self.predicate_pairs(&outlives, &u.regions, &u.targs, 0, &mut pairs),
            _ => self.binder_family_pairs(&outlives, u, &mut pairs),
        }
        for (long, short) in pairs {
            self.need_family(long, short);
        }
    }

    /// Interns each outlives where-clause type subject of family
    /// declaration `def` instantiated with application arguments
    /// `targs`, as a function signature lowers the application in the
    /// semantic view (the reference's instance at the application: `type
    /// Out<T> where for<'a> (u8, T): 'static` gives `(u8, T_f)` right
    /// after `Self::Out<T_f>`, PA21 `independent-composite`; without the
    /// binder too, `/tmp/l132/E/p/ic2.rs`). A parameter subject is its
    /// argument; a subject naming regions is not instantiated here.
    pub(super) fn family_subject_instances(&mut self, def: u32, targs: super::ty::List) {
        let (file, _, item) = self.item_of(def);
        let wheres: Vec<u32> = self.k.files[file as usize]
            .ast
            .list(item.where_clause)
            .to_vec();
        for raw in wheres {
            let Kind::Where { subject, .. } = self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(raw))
                .kind
            else {
                continue;
            };
            let Some(&t) = self
                .out
                .semantic
                .outlives_at
                .get(&crate::names::node_key(file, subject.index()))
            else {
                continue;
            };
            let types = &self.out.types;
            if matches!(types.kind(t), super::ty::TyKind::Param { .. })
                || types.has_regions(t)
                || self.out.semantic.family_subjects.contains_key(&(t, targs))
            {
                continue;
            }
            let items: Vec<TyId> = types.list(targs).to_vec();
            let instance = self.out.types.subst(
                t,
                super::ty::Subst {
                    regions: None,
                    types: &items,
                },
            );
            self.out
                .semantic
                .family_subjects
                .insert((t, targs), instance);
        }
    }

    /// The outlives pairs of family contract `preds` at use `u` under its
    /// function pointer binders (the reference): a binder's region is a
    /// placeholder that only itself and `'static` outlive, and outlives
    /// nothing else (`for<'a> fn(T::Out<'a, 'b>)` of `'a: 'b` fails,
    /// `T::Out<'a, 'a>` holds); a type clause naming a binder's region,
    /// in its type or as its bound, is dropped (`Self: 'a`, `&'a T: 'b`).
    fn binder_family_pairs(
        &mut self,
        preds: &[super::Predicate],
        u: &NominalUse,
        out: &mut Vec<(RNode, RNode)>,
    ) {
        let b = u.binders;
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => u.regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        // The owner's region, or a binder's placeholder (`true`).
        let place = |r: Region| match r.as_bound() {
            _ if super::quantified::is_local(r) => (r, false),
            Some((d, i)) if d < b => (Region::bound(super::quantified::QDEPTH + 1 + d, i), true),
            Some((d, i)) => (Region::bound(d - b, i), false),
            None => (r, false),
        };
        for p in preds {
            let (bound, escaping) = place(region(p.bound));
            match p.subject {
                super::Subject::Region(r) => {
                    out.push((RNode::Region(place(region(r)).0), RNode::Region(bound)))
                }
                super::Subject::Type(t) if !escaping => {
                    let s = super::ty::Subst {
                        regions: Some(&u.regions),
                        types: &u.targs,
                    };
                    let t = self.out.types.subst(t, s);
                    if !super::declproof::escapes_deep(&self.out.types, t, b) {
                        components(&self.out.types, t, b, RNode::Region(bound), out);
                    }
                }
                super::Subject::Type(_) => {}
            }
        }
    }

    /// Checks the family applications `owner`'s bounds write in their
    /// associated constraints (`T: F<Out<U> = X>`) under `env`, the
    /// owner's lifetimes `lifetimes`: each is a written projection, its
    /// arguments' projections and its family's contract holding at the
    /// constraint.
    pub(super) fn family_constraints_hold(
        &mut self,
        owner: u32,
        file: u32,
        item: &crate::syntax::Item,
    ) -> TResult<()> {
        let ast = &self.k.files[file as usize].ast;
        let mut bounds: Vec<(Option<TyId>, NodeId, NodeId)> = Vec::new();
        for &raw in ast.list(item.where_clause) {
            let Kind::Where {
                has_binder: false,
                subject,
                bounds: list,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            for &b in ast.list(list) {
                bounds.push((None, subject, NodeId::from_index(b)));
            }
        }
        for (term, b) in self.param_bound_nodes_of(file, item) {
            bounds.push((Some(term), b, b));
        }
        let mut scope: Option<(Vec<_>, Vec<TraitRef>)> = None;
        for (term, subject, bound) in bounds {
            let ast = &self.k.files[file as usize].ast;
            let Kind::Bound {
                value,
                has_binder: false,
                ..
            } = ast.node(bound).kind
            else {
                continue;
            };
            let constraints: Vec<NodeId> = self
                .path_args(file, value)
                .into_iter()
                .filter(|&a| match self.k.files[file as usize].ast.node(a).kind {
                    Kind::Constraint { target, .. } => {
                        self.constraint_member(file, target).is_some_and(|(_, s)| {
                            matches!(
                                self.k.files[file as usize].ast.node(s).kind,
                                Kind::Applied { .. }
                            )
                        })
                    }
                    _ => false,
                })
                .collect();
            if constraints.is_empty() {
                continue;
            }
            let Some(trait_def) = self.user_trait_of(file, bound) else {
                continue;
            };
            if scope.is_none() {
                let lifetimes = self.family_scope_lifetimes(owner, file, item);
                scope = Some((lifetimes, self.assumptions(owner)));
            }
            let (lifetimes, env) = scope.take().unwrap_or_default();
            let checked = self.family_constraint_uses(
                (owner, file),
                (term, subject, value, trait_def),
                &constraints,
                &lifetimes,
                &env,
            );
            scope = Some((lifetimes, env));
            checked?;
        }
        Ok(())
    }

    /// The lifetime frame `owner`'s bounds are lowered in: a function's
    /// binder, a trait's or impl's frame, else its declared lifetimes.
    pub(super) fn family_scope_lifetimes(
        &self,
        owner: u32,
        file: u32,
        item: &crate::syntax::Item,
    ) -> Vec<(u32, u32)> {
        if self.is_function(owner) {
            return self
                .out
                .generics_of(owner)
                .0
                .iter()
                .enumerate()
                .map(|(i, p)| (p.def, i as u32))
                .collect();
        }
        let self_def = match self.out.traits.of_def.get(&owner) {
            Some(&t) => self.out.traits.decls[t as usize].self_def,
            None => owner,
        };
        match self.impl_frames.get(&self_def) {
            Some(frame) => frame.lifetimes.clone(),
            None => self.declared_lifetimes(file, item),
        }
    }

    /// [`Cx::family_constraints_hold`] of bound path `value` (of trait
    /// `trait_def`, on `term` or the where subject `subject`) whose
    /// `constraints` apply families.
    fn family_constraint_uses(
        &mut self,
        (owner, file): (u32, u32),
        (term, subject, value, trait_def): (Option<TyId>, NodeId, NodeId, u32),
        constraints: &[NodeId],
        lifetimes: &[(u32, u32)],
        env: &[TraitRef],
    ) -> TResult<()> {
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        let subject = match term {
            Some(t) => Ok(T::canon(t)),
            None => self.lower(&mut lower, subject),
        };
        let Ok(tref) = subject.and_then(|s| self.trait_ref(&mut lower, value, trait_def, s)) else {
            return Ok(());
        };
        for &c in constraints {
            let Kind::Constraint { target, .. } = self.k.files[file as usize].ast.node(c).kind
            else {
                continue;
            };
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                continue;
            };
            lower.nominal = Some(Vec::new());
            let Ok(family) = self.constraint_family(&mut lower, target, decl, app) else {
                continue;
            };
            let mut uses = lower.nominal.take().unwrap_or_default();
            uses.retain(|u| u.projection != NONE);
            uses.push(NominalUse {
                def: family.def,
                targs: self.out.types.list(family.targs).to_vec(),
                regions: self
                    .out
                    .types
                    .list(family.args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect(),
                binders: 0,
                projection: c.index(),
                member: decl,
                node: NONE,
            });
            let site = std::mem::replace(
                &mut self.proofs.site,
                (file, c.index(), super::assoc::LIFETIME),
            );
            let mark = self.out.types.mark();
            let mut held = Ok(true);
            for u in &uses {
                held = self.projection_use_holds(owner, env, file, c, u);
                if !matches!(held, Ok(true)) {
                    break;
                }
            }
            self.out.types.rollback(mark);
            self.proofs.site = site;
            if !held? {
                return Err(self.error(file, c, super::declproof::PROJECTION_IMPL));
            }
        }
        Ok(())
    }

    /// The semantic view's proof of a built-in where-clause's projected
    /// subject `t` (`where T::Out<'a>: Copy`), before the signature: `t`
    /// with each item lifetime it names a fresh region, numbered on from
    /// `fresh` across the item's clauses (probes `/tmp/l129/w/v*.rs`,
    /// `w*.rs`; PA21 `required/method-where-not-use`).
    pub(super) fn intern_where_subject_proof(
        &mut self,
        t: TyId,
        lifetimes: &[(u32, u32)],
        fresh: &mut u32,
    ) {
        if !self.semantics || !self.out.types.has_projections(t) {
            return;
        }
        let count = lifetimes.iter().map(|&(_, i)| i + 1).max().unwrap_or(0);
        let named = self.named_lifetimes(t, count);
        let map: Vec<Region> = (0..count)
            .map(|i| match named[i as usize] {
                true => {
                    *fresh += 1;
                    Region::var(*fresh)
                }
                false => Region::bound(0, i),
            })
            .collect();
        self.subst_normalizing(
            t,
            super::ty::Subst {
                regions: Some(&map),
                types: &[],
            },
        );
    }

    /// The semantic view's well-formedness of the family declarations'
    /// written result bounds, after every signature: each bounded
    /// family's application at fresh lifetimes (`region:1..` for its own,
    /// the trait's kept), then each equality's projection and value
    /// there (PA21 `unused-families/result-lifetime`, `required/
    /// unseeded-cycle`; probes `/tmp/l129/w/t*.rs`).
    pub(super) fn intern_family_result_wf(&mut self) {
        if !self.semantics || self.out.traits.families.is_empty() {
            return;
        }
        // An imported family's provider checked it (version 27).
        let decls: Vec<u32> = self
            .out
            .traits
            .decls
            .iter()
            .flat_map(|d| d.assoc.iter().copied())
            .filter(|&d| !self.k.imported.contains(d))
            .collect();
        for def in decls {
            let Some(f) = self.out.traits.families.get(&def) else {
                continue;
            };
            let (parent, own) = (f.parent_regions, f.regions);
            let written = matches!(self.item_of(def).2.kind, crate::syntax::ItemKind::TypeAlias { bounds, .. } if bounds != crate::syntax::ListId::EMPTY);
            if own == 0 || !written {
                continue;
            }
            let Some(results) = self.out.assoc.results.get(&def).cloned() else {
                continue;
            };
            let map: Vec<Region> = (0..parent)
                .map(|i| Region::bound(0, i))
                .chain((1..=own).map(Region::var))
                .collect();
            let s = super::ty::Subst {
                regions: Some(&map),
                types: &[],
            };
            let mut subjects = Vec::with_capacity(results.len());
            for r in &results {
                if subjects.contains(&r.subject) {
                    continue;
                }
                subjects.push(r.subject);
                self.out.types.subst(r.subject, s);
                if let super::assoc_view::ResultKind::Equal(value) = r.bound {
                    self.out.types.subst(value, s);
                }
            }
        }
    }

    /// The semantic view's well-formedness of the impl family definitions no
    /// member's signature named ([`Cx::named_definition_wf`]), in definition
    /// order after every impl's conformance.
    pub(super) fn intern_family_definition_wf(&mut self) {
        if !self.semantics || self.out.traits.families.is_empty() {
            return;
        }
        for def in 0..self.k.defs.len() as u32 {
            if self.out.traits.impl_assoc.contains_key(&def) {
                self.definition_wf(def);
            }
        }
    }

    /// The semantic view's well-formedness of impl `imp`'s family
    /// definitions a trait member's signature `parts` applies to types with
    /// lifetimes, before that member's conformance (PA21 `forwarding/method-nested`).
    pub(super) fn named_definition_wf(&mut self, imp: u32, parts: Vec<TyId>) {
        if !self.semantics || self.out.traits.families.is_empty() {
            return;
        }
        let named = self.projections_in(parts);
        for (decl, own) in self.out.traits.impls[imp as usize].assoc.clone() {
            let types = &self.out.types;
            if named.keys().any(|&p| match types.kind(p) {
                TyKind::Projection { def, targs, .. } if def == decl => {
                    let own = types.list(targs).iter().skip(1);
                    own.copied().any(|t| types.has_regions(t))
                }
                _ => false,
            }) {
                self.definition_wf(own);
            }
        }
    }

    /// Impl family definition `def` at fresh lifetimes (the impl's, then
    /// its own, `region:1..`) when it is a family's application naming its
    /// own lifetimes (PA21 `forwarding/forward`,
    /// `student.tests/pa21/trait-lifetimes.txt`).
    fn definition_wf(&mut self, def: u32) {
        let (Some(f), Some(&defined)) = (
            self.out.traits.families.get(&def),
            self.out.traits.assoc_ty.get(&def),
        ) else {
            return;
        };
        let types = &self.out.types;
        let TyKind::Projection { args, .. } = types.kind(defined) else {
            return;
        };
        let own = f.parent_regions..f.frame_regions();
        let names_own = types
            .list(args)
            .iter()
            .any(|&r| matches!(Region::from_raw(r).as_bound(), Some((0, k)) if own.contains(&k)));
        if !names_own {
            return;
        }
        let map: Vec<Region> = (1..=f.frame_regions()).map(Region::var).collect();
        self.subst_normalizing(
            defined,
            super::ty::Subst {
                regions: Some(&map),
                types: &[],
            },
        );
    }

    /// `ty` under `s` as the reference instantiates a definition before
    /// normalizing it: its projection-free parts first (in order), then
    /// its projections and the types containing them.
    pub(super) fn subst_normalizing(&mut self, ty: TyId, s: super::ty::Subst<'_>) -> TyId {
        use super::ty::TyKind;
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !self.out.types.has_projections(t) {
                self.out.types.subst(t, s);
                continue;
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().rev())
                }
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::Pattern { base: elem, .. } => stack.push(elem),
                TyKind::ArrayN { elem, len } => stack.extend([len, elem]),
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                _ => {}
            }
        }
        self.out.types.subst(ty, s)
    }
}
