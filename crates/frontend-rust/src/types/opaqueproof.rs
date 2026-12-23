//! A defining body's retained proofs of its opaque results' quantified
//! bounds (PA21 `polymorphic-outputs`): `fn f() -> impl for<'a> V<'a>
//! { 7u8 }` proves `u8: for<'a> V<'a>` once the body is typed.
//!
//! The proof's body and source are the body's root; each quantified
//! bound is a scope (its binder: `regions` own lifetimes, depth 1) whose
//! first block, with aliases, opens one fresh `quantified-proof` region
//! per own lifetime at the `impl` type; each of its parts (a trait bound
//! and each equality, or a built-in bound) is a source (the `impl` type)
//! with two blocks: the candidate's lifetimes (fresh `quantified-proof`
//! regions in declaration order) and the equalities between the goal's
//! regions and the candidate header's (`Self`'s, then the lifetime
//! arguments'), then the part's nested obligations (none recorded).
//! Enclosing lifetimes print one binder further out. Evidence: reference
//! fixtures `unused-binder`, `quantified`, `independent-slots`,
//! `captured-hidden`, `quantified-captured-bound`.

use super::body::Body;
use super::infer::T;
use super::proofrows::{Block, Proof};
use super::quantified::local_slot;
use super::semantic::{Bound, region_pairs};
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId};
use crate::names::FxMap;
use crate::syntax::NodeId;

/// The regions a quantified part relates and the types it lists.
type PartRows = (Vec<(bool, Region, Region)>, Vec<(TyId, Region)>);

fn block(scope: u32, aliases: bool, source: u32, start: u32) -> Block {
    Block {
        scope,
        aliases,
        source,
        start,
        end: start,
        relations: Vec::new(),
        types: Vec::new(),
    }
}

impl super::Cx<'_> {
    /// The instances of trait impl `at`'s quantified supertraits over its
    /// `Self` (PA21 `inherited-universal`: `impl All for u8` with `trait
    /// All: for<'a> Read<'a>` lists `u8: for<'a> Read<'a>`, after the
    /// bodies' instances; reference probes `/tmp/l130/D/probes/x{1,2}`).
    pub(super) fn impl_super_instances(&mut self, at: u32) {
        let tref = self.out.traits.impls[at as usize].tref;
        let Some(&t) = self.out.traits.of_def.get(&tref.def) else {
            return;
        };
        let self_term = self.out.traits.decls[t as usize].self_term;
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(tref.def)
            .iter()
            .map(|p| p.tref)
            .collect();
        // A where-clause's on a projection of `Self` too, then each one's
        // over its subject's normal form (PA21 `result-header-result`:
        // `<u16 as Family>::Item: for<'a> A<'a>`, its equality, then
        // `u8: for<'a> A<'a>`; reference probes in student.tests/pa21/semantic).
        let mut normal: Vec<(u32, TyId, TraitRef)> = Vec::new();
        for p in preds {
            let types = &self.out.types;
            let on_self = |t: TyId| {
                t == self_term
                    || matches!(types.kind(t), super::ty::TyKind::Projection { targs, .. } if types.list(targs).first() == Some(&self_term))
            };
            if !types.list(p.targs).first().is_some_and(|&t| on_self(t))
                || !super::quantified::ref_has_local(types, &p)
            {
                continue;
            }
            // Its equality's row follows (PA21 `result-inherited-result`:
            // `<u8 as A<'^0>>::Out == &'^0 u8` for `impl Mid for u8`).
            if self.out.traits.is_equality(p.def) {
                let (count, subject, value) = self.quantified_equality_instance(p, &args, &regions);
                self.out
                    .super_instances
                    .push((count, subject, Bound::Equal(value)));
                continue;
            }
            let count = types
                .list(p.args)
                .iter()
                .filter_map(|&a| local_slot(Region::from_raw(a), 0))
                .max()
                .map_or(0, |m| m + 1);
            let goal = self.instantiate_pred(p, &args, Some(&regions));
            let raws: Vec<u32> = self
                .instantiate_regions(p.args, Some(&regions))
                .iter()
                .map(|r| r.raw())
                .collect();
            let r = TraitRef {
                def: p.def,
                args: self.out.types.intern_list(&raws),
                targs: self.out.types.intern_list(&goal),
            };
            self.out
                .super_instances
                .push((count, goal[0], Bound::Trait(r)));
            if self.out.types.list(p.targs).first() != Some(&self_term) {
                normal.push((count, goal[0], r));
            }
        }
        for (count, subject, r) in normal {
            let t = self.out.normalize_with(subject, Some(at));
            if t != subject {
                let mut items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                items[0] = t;
                let r = TraitRef {
                    targs: self.out.types.intern_list(&items),
                    ..r
                };
                self.out.super_instances.push((count, t, Bound::Trait(r)));
            }
        }
    }

    /// Quantified equality template `p` (environment form) under an
    /// impl's trait arguments `args` and lifetimes `regions`, canonical:
    /// its own lifetime count, projection and value.
    pub(super) fn quantified_equality_instance(
        &mut self,
        p: TraitRef,
        args: &[TyId],
        regions: &[Region],
    ) -> (u32, TyId, TyId) {
        let count = super::quantified::local_count(&self.out.types, &p);
        let s = Subst {
            regions: Some(regions),
            types: args,
        };
        let mut items: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        let value = items.pop().unwrap_or(super::ty::TyId::MAX);
        let inputs: Vec<TyId> = items
            .into_iter()
            .map(|t| self.out.types.subst(t, s))
            .collect();
        let raws: Vec<u32> = self
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&a| match Region::from_raw(a).as_bound() {
                Some((0, j)) => regions.get(j as usize).map_or(a, |r| r.raw()),
                _ => a,
            })
            .collect();
        let raws = self.out.types.intern_list(&raws);
        let owner = self.assoc_of_trait(p.def);
        let subject = self.canonical_projection(p.def, owner, raws, &inputs);
        let value = self.out.types.subst(value, s);
        let value = super::declproof::map_outer::<true, true>(
            &mut self.out.types,
            value,
            0,
            &super::quantified::canonical_region,
            &mut FxMap::default(),
        );
        (count, subject, value)
    }

    /// The semantic view's types of a quantified equality requirement
    /// of an impl (template `p` under `args` and `regions`): its canonical
    /// projection and value, then both opened at the impl's first
    /// regions and with every own region `'static`, as
    /// [`Cx::result_instances`] interns an item bound's.
    pub(super) fn quantified_requirement_types(
        &mut self,
        p: TraitRef,
        args: &[TyId],
        regions: &[Region],
    ) {
        let (count, subject, value) = self.quantified_equality_instance(p, args, regions);
        let opened: Vec<Region> = (1..=count).map(Region::var).collect();
        let statics = vec![Region::STATIC; count as usize];
        for regions in [&opened, &statics] {
            let s = Subst {
                regions: Some(regions),
                types: &[],
            };
            self.out.types.subst(subject, s);
            self.out.types.subst(value, s);
        }
    }

    /// The quantifier rows of an impl's definition `defined` meeting its
    /// declaration `decl`'s quantified trait bounds (semantic views): the
    /// bound (environment form) over the definition (PA21 `result-result-method`:
    /// `type Item = u8;` for `type Item: for<'a> A<'a>` lists `u8:
    /// for<'a> A<'a>`).
    /// A quantified equality's is its canonical projection and value
    /// under the impl's trait arguments `args` (`result-declared-result`:
    /// `<<u16 as Family>::Item as A<'^0>>::Out == &'^0 u8`).
    /// The impl's types and definition sit under the binder: their
    /// regions one binder further out (PA21 `result-captured-owner`:
    /// `&'^1_0 u8: for<'a> A<'a>` for `type Item = &'x u8`). Each
    /// proof follows ([`Cx::quantified_member_proof`]).
    pub(super) fn result_instances(
        &mut self,
        decl: u32,
        defined: TyId,
        (args, regions): (&[TyId], &[Region]),
    ) {
        let preds: Vec<super::traits::TraitPred> = self.out.traits.preds_of(decl).to_vec();
        for p in preds {
            let key = crate::names::node_key(p.file, p.node);
            let Some(&count) = self.out.traits.quantified.get(&key) else {
                continue;
            };
            if !self.out.traits.is_equality(p.tref.def) {
                let defined = self.out.types.shift(defined, 1);
                self.out
                    .quantified_instances
                    .push((count, defined, Bound::Trait(p.tref)));
                continue;
            }
            if let Some(&(subject, Bound::Equal(value))) = self.out.quantified_canon.get(&key) {
                let (subject, value) =
                    self.canonical_impl_instance((subject, value), args, regions);
                self.out
                    .quantified_instances
                    .push((count, subject, Bound::Equal(value)));
            }
        }
    }

    /// Canonical quantified equality `(subject, value)` of a trait (its
    /// own lifetimes `bound:0:i`, the trait's one binder further out)
    /// under an impl's trait arguments `args` and lifetimes `regions`
    /// (item form): those one binder further out too, in one walk (PA21
    /// `result-captured-owner`; probes /tmp/l134/F6/p/v1, v3:
    /// `impl<'q, 'x> Family<'x> for (&'q u16, &'x u8)`, `impl
    /// Family<'static> for u8`).
    fn canonical_impl_instance(
        &mut self,
        (subject, value): (TyId, TyId),
        args: &[TyId],
        regions: &[Region],
    ) -> (TyId, TyId) {
        let s = Subst {
            regions: Some(regions),
            types: args,
        };
        (
            self.out.types.subst_below(subject, s, 1),
            self.out.types.subst_below(value, s, 1),
        )
    }

    /// The semantic view's proof of a quantified equality member bound
    /// (key `key`, `count` own lifetimes) at the conformance of an impl
    /// with `lifetimes` lifetimes, its trait arguments `args`: its
    /// canonical instance under the impl's aliases `'1..'k`, own
    /// lifetimes canonical (a quantifier row), then opened at `'k+1..`,
    /// then with every region `'static`, projection before value
    /// (reference probes `/tmp/l130/D/probes/rv{8,11}` without impl
    /// lifetimes; PA21 `result-captured-owner`:
    /// `<<&'1 u8 as Family<'1>>::Item as A<'^0>>::Out == (&'^0 u8, &'1
    /// u8)`, then `A<'2>` and `(&'2 u8, &'1 u8)`; probes /tmp/l134/F6/p/
    /// i1, i3, i4). The opened projection, if any.
    pub(super) fn quantified_conformance(
        &mut self,
        key: u64,
        count: u32,
        (args, regions): (&[TyId], &[Region]),
        lifetimes: u32,
    ) -> Option<TyId> {
        let &(subject, Bound::Equal(value)) = self.out.quantified_canon.get(&key)? else {
            return None;
        };
        let (subject, value) = self.canonical_impl_instance((subject, value), args, regions);
        let mut opened = None;
        for form in 0..3u32 {
            let map = |r: Region, depth: u32| match r.as_bound() {
                Some((d, i)) if d == depth => match form {
                    0 => r,
                    1 => Region::var(lifetimes + 1 + i),
                    _ => Region::STATIC,
                },
                Some((d, i)) if d == depth + 1 => match form {
                    2 => Region::STATIC,
                    _ => Region::var(i + 1),
                },
                _ => r,
            };
            let mut memo = FxMap::default();
            let at = super::declproof::map_outer::<true, true>(
                &mut self.out.types,
                subject,
                0,
                &map,
                &mut memo,
            );
            let v = super::declproof::map_outer::<true, true>(
                &mut self.out.types,
                value,
                0,
                &map,
                &mut memo,
            );
            match form {
                0 => self
                    .out
                    .quantified_instances
                    .push((count, at, Bound::Equal(v))),
                1 => opened = Some(at),
                _ => {}
            }
        }
        opened
    }

    /// The quantifier rows of signature type `ty`'s projections over an
    /// associated type (`<<T as Family>::Item as A<'x>>::Out`): the
    /// quantified result bounds of that associated type over it, its
    /// equalities under its arguments (reference probes `/tmp/l130/D/
    /// probes/rd{1..4}`: none when the signature names no such
    /// projection).
    pub(super) fn signature_result_instances(&mut self, ty: TyId) {
        use super::ty::TyKind;
        let mut stack = vec![ty];
        let mut found: Vec<(TyId, u32, super::ty::List)> = Vec::new();
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_projections(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection { targs, .. } => {
                    if let Some(&s) = types.list(targs).first()
                        && let TyKind::Projection {
                            def, targs: inner, ..
                        } = types.kind(s)
                        && !found.iter().any(|f| f.0 == s)
                    {
                        found.push((s, def, inner));
                    }
                    stack.extend(types.list(targs).iter().rev());
                }
                TyKind::Function { params, result, .. } => {
                    stack.push(result);
                    stack.extend(types.list(params).iter().rev());
                }
                TyKind::Tuple(l) | TyKind::Adt { targs: l, .. } => {
                    stack.extend(types.list(l).iter().rev())
                }
                TyKind::FnItem { sig, .. } => stack.push(sig),
                TyKind::Array { elem: x, .. }
                | TyKind::ArrayN { elem: x, .. }
                | TyKind::Slice(x)
                | TyKind::Pointer { pointee: x, .. }
                | TyKind::Reference { referent: x, .. } => stack.push(x),
                _ => {}
            }
        }
        for (subject, def, inner) in found {
            let preds: Vec<super::traits::TraitPred> = self.out.traits.preds_of(def).to_vec();
            for p in preds {
                let key = crate::names::node_key(p.file, p.node);
                let Some(&count) = self.out.traits.quantified.get(&key) else {
                    self.elaborated_result_instances(subject, p.tref);
                    continue;
                };
                // A subject naming regions lists its rows under the
                // signature probe's placeholders (PA21
                // `result-captured-owner`, [`Cx::quantified_self_instance`]).
                if self.out.types.has_regions(subject) {
                    continue;
                }
                if !self.out.traits.is_equality(p.tref.def) {
                    self.out
                        .quantified_instances
                        .push((count, subject, Bound::Trait(p.tref)));
                } else if let Some(&(projection, Bound::Equal(value))) =
                    self.out.quantified_canon.get(&key)
                {
                    let args: Vec<TyId> = self.out.types.list(inner).to_vec();
                    let s = Subst {
                        regions: None,
                        types: &args,
                    };
                    let (projection, value) = (
                        self.out.types.subst(projection, s),
                        self.out.types.subst(value, s),
                    );
                    self.out
                        .quantified_instances
                        .push((count, projection, Bound::Equal(value)));
                }
            }
        }
    }

    /// The quantifier rows a result bound `bound` of a signature's
    /// projection `subject` implies through its trait's quantified
    /// supertraits: each over `subject`, an equality canonical (PA21
    /// `result-inherited-result`: `type Item: Mid` with `trait Mid:
    /// for<'a> A<'a, Out = &'a u8>` lists `<T as Family>::Item: for<'a>
    /// A<'a>` and `<<T as Family>::Item as A<'^0>>::Out == &'^0 u8`).
    fn elaborated_result_instances(&mut self, subject: TyId, bound: TraitRef) {
        if self.out.traits.is_equality(bound.def)
            || !self.out.traits.of_def.contains_key(&bound.def)
        {
            return;
        }
        let mut targs: Vec<TyId> = self.out.types.list(bound.targs).to_vec();
        if targs.is_empty() {
            return;
        }
        targs[0] = subject;
        let r = TraitRef {
            def: bound.def,
            args: bound.args,
            targs: self.out.types.intern_list(&targs),
        };
        // Transitively (`type Item: Top` with `trait Top: Mid`).
        for s in self.close_supers(vec![r]).into_iter().skip(1) {
            if !super::quantified::ref_has_local(&self.out.types, &s) {
                continue;
            }
            if self.out.traits.is_equality(s.def) {
                let (count, projection, value) = self.quantified_equality_instance(s, &[], &[]);
                self.out
                    .quantified_instances
                    .push((count, projection, Bound::Equal(value)));
                continue;
            }
            let count = super::quantified::local_count(&self.out.types, &s);
            self.out
                .quantified_instances
                .push((count, subject, Bound::Trait(s)));
        }
    }

    /// Elaborates each quantified trait bound of an opaque declaration
    /// (semantic views): its supertraits, their equalities and built-in
    /// bounds, with `Self` the canonical application, become quantifier
    /// rows after its own; where-clauses on associated types intern
    /// only. They follow the constructors' types (reference probes
    /// `/tmp/l130/D/probes/s{1..12}`: `trait All<'a>: Base + 'a` lists
    /// `for<'a> opaque: Base`, then `for<'a> opaque: 'a`).
    pub(super) fn elaborate_opaque_bounds(&mut self) {
        for id in 0..self.out.opaques.decls.len() {
            let d = &self.out.opaques.decls[id];
            let (owner, source) = (d.owner, d.source);
            // An unquantified bound's elaboration only interns (PA21
            // `inherited-equality`: `impl Derived` with `trait Derived:
            // Get<Item = u8>` interns `<opaque as Get>::Item` then).
            let rows: Vec<(u32, TyId, Bound, bool)> = d
                .bounds
                .iter()
                .zip(&d.foralls)
                .enumerate()
                .filter(|(_, (b, _))| matches!(b.1, Bound::Trait(_)))
                .map(|(i, (b, f))| (i as u32, b.0, b.1, f.is_some()))
                .collect();
            let mut out = Vec::new();
            for (at, subject, bound, listed) in rows {
                let mut preds = vec![super::semantic::Pred {
                    owner,
                    source,
                    subject,
                    bound,
                }];
                self.elaborate(&mut preds);
                for p in preds.into_iter().skip(1).filter(|p| {
                    listed && (p.subject == subject || matches!(p.bound, Bound::Equal(_)))
                }) {
                    out.push((at, p.subject, p.bound));
                }
            }
            self.out.opaques.decls[id].elaborated = out;
        }
    }
}

impl Body<'_, '_> {
    /// The message of opaque bound goal `def` failing at the opaque type
    /// `node` ([`Body::owe_opaque_bounds`]): a quantified bound's is the
    /// reference's own (`fn f() -> impl for<'a> V<'a> { 7u8 }` without
    /// `u8: V<'a>`; rustc E0277 `for<'a> u8: V<'a>`).
    pub(super) fn opaque_bound_message(&self, node: NodeId, def: u32) -> &'static str {
        let decls = &self.cx.out.opaques.decls;
        let quantified = decls
            .iter()
            .filter(|d| d.source == (self.file, node.index()))
            .any(|d| {
                let (mut quantified, mut plain) = (false, false);
                for (at, _) in d.refs.iter().enumerate().filter(|(_, r)| r.def == def) {
                    match d
                        .quantified
                        .iter()
                        .any(|&(_, from, to)| (from as usize..to as usize).contains(&at))
                    {
                        true => quantified = true,
                        false => plain = true,
                    }
                }
                quantified && !plain
            });
        match quantified {
            true => super::declproof::QUANTIFIED_BODY,
            false => super::declproof::NOMINAL_BODY,
        }
    }

    /// The semantic views' check that each opened opaque declaration's
    /// quantified bounds hold of its hidden type (their retained proof,
    /// [`Body::quantified_opaque_proofs`], records rows only; LowIR proves
    /// them as goals): the declaration prover over scratch types, the
    /// binder's regions `'static`, under the body's assumptions. A
    /// failure is the reference's "quantified body requirement" at the
    /// opaque type (`impl for<'a> Get<'a, Item = &'a i32>` for `7u8`
    /// whose `Item` is `&'a u8`; an impl whose condition fails).
    pub(super) fn quantified_hidden_holds(&mut self, vars: &[(u32, T)]) -> super::TResult<()> {
        if !self.cx.semantics || self.inf.probing() {
            return Ok(());
        }
        for &(id, v) in vars {
            let decl = &self.cx.out.opaques.decls[id as usize];
            if decl.quantified.is_empty() {
                continue;
            }
            let (source, app, groups, refs) = (
                decl.source,
                decl.app,
                decl.quantified.clone(),
                decl.refs.clone(),
            );
            let Some(hidden) = self.complete(v) else {
                continue;
            };
            if matches!(
                self.cx.out.types.kind(hidden),
                super::ty::TyKind::Opaque { .. }
            ) {
                continue;
            }
            let env = self.env();
            let node = NodeId::from_index(source.1);
            let mark = self.cx.out.types.mark();
            let mut held = Ok(true);
            for r in groups
                .iter()
                .flat_map(|&(_, from, to)| refs[from as usize..to as usize].iter())
            {
                let open = |x: Region, depth: u32| match local_slot(x, depth) {
                    Some(_) => Region::STATIC,
                    None => x,
                };
                let mut memo = FxMap::default();
                let items: Vec<TyId> = self.cx.out.types.list(r.targs).to_vec();
                let goal: Vec<TyId> = items
                    .into_iter()
                    .map(|t| match t == app {
                        true => hidden,
                        false => super::declproof::map_outer::<true, true>(
                            &mut self.cx.out.types,
                            t,
                            0,
                            &open,
                            &mut memo,
                        ),
                    })
                    .collect();
                let regions: Vec<Region> = self
                    .cx
                    .out
                    .types
                    .list(r.args)
                    .iter()
                    .map(|&a| open(Region::from_raw(a), 0))
                    .collect();
                held = self
                    .cx
                    .proves(&env, r.def, &goal, &regions, 0, self.file, node);
                if !matches!(held, Ok(true)) {
                    break;
                }
            }
            self.cx.out.types.rollback(mark);
            if !held? {
                return Err(self.error(node, super::declproof::QUANTIFIED_BODY));
            }
        }
        Ok(())
    }

    /// Retains the proof of each opened opaque declaration's quantified
    /// bounds on its hidden variable (semantic views only).
    pub(super) fn quantified_opaque_proofs(&mut self, vars: &[(u32, T)]) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        for &(id, v) in vars {
            let decl = &self.cx.out.opaques.decls[id as usize];
            if decl.quantified.is_empty() {
                continue;
            }
            let (source, app) = (decl.source, decl.app);
            let (groups, refs, builtins) = (
                decl.quantified.clone(),
                decl.refs.clone(),
                self.quantified_builtins(id),
            );
            let Some(hidden) = self.complete(v) else {
                continue;
            };
            let node = NodeId::from_index(source.1);
            if matches!(
                self.cx.out.types.kind(hidden),
                super::ty::TyKind::Opaque { .. }
            ) {
                self.hidden_opaque_proofs(node, hidden, &groups, &refs);
                continue;
            }
            let start = self.cx.next_region;
            let root = (self.file, self.root.index());
            let mut proof = Proof {
                body: root,
                source: root,
                sources: Vec::new(),
                scopes: Vec::new(),
                owned: None,
                blocks: vec![block(0, false, 0, start)],
            };
            for (g, &(count, from, to)) in groups.iter().enumerate() {
                proof.scopes.push((0, count, 1));
                let scope = proof.scopes.len() as u32;
                let mut opening = block(
                    scope,
                    true,
                    proof.sources.len() as u32 + 1,
                    self.cx.next_region,
                );
                let aliases: Vec<Region> = (0..count)
                    .map(|_| self.fresh_region(node, "quantified-proof"))
                    .collect();
                opening.end = self.cx.next_region;
                proof.blocks.push(opening);
                let parts: Vec<Option<TraitRef>> = match from == to {
                    true => vec![None],
                    false => refs[from as usize..to as usize]
                        .iter()
                        .map(|&r| Some(r))
                        .collect(),
                };
                for part in parts {
                    proof.sources.push(source);
                    let at = proof.sources.len() as u32;
                    let mut b = block(scope, false, at, self.cx.next_region);
                    match part {
                        Some(r) => {
                            (b.relations, b.types) =
                                self.quantified_part(node, r, (app, hidden), &aliases);
                            // Its row names the hidden type (a trait row
                            // prints no `Self`).
                            if !self.cx.out.traits.is_equality(r.def) {
                                self.cx.out.quantified_instances.push((
                                    count,
                                    hidden,
                                    Bound::Trait(r),
                                ));
                                self.aliased_bound_instance(count, hidden, r);
                            }
                        }
                        None => {
                            if let Some(&b) = builtins.get(g) {
                                self.cx.out.quantified_instances.push((count, hidden, b));
                            }
                        }
                    }
                    b.end = self.cx.next_region;
                    proof.blocks.push(b);
                    proof
                        .blocks
                        .push(block(scope, false, at, self.cx.next_region));
                }
            }
            let end = self.cx.next_region;
            proof.blocks[0].end = end;
            if end > start {
                proof.owned = Some((start, end));
            }
            self.cx.out.proofs.push(proof);
        }
    }

    /// The proofs of quantified bounds `groups` (over `refs`) on hidden
    /// opaque type `hidden`, each trait part by the hidden type's own
    /// bound of its trait as a quantified goal at the `impl` type `node`
    /// (PA21 `universal-forward`: `fn g() -> impl for<'b> Read<'b> { f()
    /// }` opens `'1`, instantiates `f`'s bound as `'2`, `1 = 2`, `1 =
    /// bound:0:0`).
    fn hidden_opaque_proofs(
        &mut self,
        node: NodeId,
        hidden: TyId,
        groups: &[(u32, u32, u32)],
        refs: &[TraitRef],
    ) {
        let mut published = self.cx.out.opaque_refs(hidden);
        published = self.cx.close_supers(published);
        for &(count, from, to) in groups {
            for &r in &refs[from as usize..to as usize] {
                if self.cx.out.traits.is_equality(r.def) {
                    continue;
                }
                self.cx
                    .out
                    .quantified_instances
                    .push((count, hidden, Bound::Trait(r)));
                let Some(&own) = published.iter().find(|p| p.def == r.def) else {
                    continue;
                };
                let n = self
                    .cx
                    .out
                    .types
                    .list(own.args)
                    .iter()
                    .filter_map(|&a| local_slot(Region::from_raw(a), 0))
                    .max()
                    .map_or(0, |m| m + 1);
                let commit = super::solve::Commit {
                    node,
                    top: true,
                    regions: Some(r.args),
                    binder: count,
                    elaborated: false,
                    serial: 0,
                };
                self.counted_goal_proof(commit, &[T::canon(hidden)], (own, n));
            }
        }
    }

    /// Declaration `id`'s built-in bound per quantified bound (`Copy`
    /// for one without trait references), by group.
    fn quantified_builtins(&self, id: u32) -> Vec<Bound> {
        let decl = &self.cx.out.opaques.decls[id as usize];
        let mut out = Vec::new();
        let mut rows = decl
            .bounds
            .iter()
            .zip(&decl.foralls)
            .filter(|(_, f)| f.is_some())
            .map(|(b, _)| b.1)
            .peekable();
        for &(_, from, to) in &decl.quantified {
            match from == to {
                true => out.push(rows.next().unwrap_or(Bound::Sized)),
                false => {
                    for _ in from..to {
                        rows.next();
                    }
                    out.push(Bound::Sized);
                }
            }
        }
        out
    }

    /// The relations proving trait part `r` (environment form, `Self` the
    /// application `app`) of a quantified bound on `hidden` with its own
    /// regions `aliases`: the candidate impl's lifetimes fresh at `node`,
    /// then each goal region equal to the header's.
    /// A defining body's instance of its opaque's quantified trait bound
    /// `r` on `hidden` under the body's universal aliases, after the
    /// declared one, when `r` names the item's lifetimes (reference
    /// probes `/tmp/l130/D/probes/qc{1..5}`: `for<'a> All<'a, 'b>` is
    /// `All<'^0, '1>` too; `All<'a, 'static>` only declared).
    fn aliased_bound_instance(&mut self, count: u32, hidden: TyId, r: TraitRef) {
        let n = self.aliases.len() as u32;
        if n == 0 {
            return;
        }
        let aliases = self.aliases.clone();
        let outer = |x: Region, depth: u32| match x.as_bound() {
            Some((d, k)) if d == depth && k < n => aliases[k as usize],
            _ => x,
        };
        let types = &mut self.cx.out.types;
        let raw: Vec<u32> = types.list(r.args).to_vec();
        let args: Vec<u32> = raw
            .iter()
            .map(|&a| outer(Region::from_raw(a), 0).raw())
            .collect();
        let mut memo = FxMap::default();
        let items: Vec<TyId> = types.list(r.targs).to_vec();
        let targs: Vec<TyId> = items
            .iter()
            .map(|&t| super::declproof::map_outer::<true, true>(types, t, 0, &outer, &mut memo))
            .collect();
        if args == raw && targs == items {
            return;
        }
        let tref = TraitRef {
            def: r.def,
            args: types.intern_list(&args),
            targs: types.intern_list(&targs),
        };
        self.cx
            .out
            .quantified_instances
            .push((count, hidden, Bound::Trait(tref)));
    }

    fn quantified_part(
        &mut self,
        node: NodeId,
        r: TraitRef,
        (app, hidden): (TyId, TyId),
        aliases: &[Region],
    ) -> PartRows {
        if self.cx.out.traits.is_equality(r.def) {
            return self.quantified_equality_part(node, r, (app, hidden), aliases);
        }
        let open = |x: Region, depth: u32| match local_slot(x, depth) {
            Some(i) => aliases.get(i as usize).copied().unwrap_or(Region::STATIC),
            None => x,
        };
        let mut memo = FxMap::default();
        let items: Vec<TyId> = self.cx.out.types.list(r.targs).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| match t == app {
                true => hidden,
                false => super::declproof::map_outer::<true, true>(
                    &mut self.cx.out.types,
                    t,
                    0,
                    &open,
                    &mut memo,
                ),
            })
            .collect();
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(r.args)
            .iter()
            .map(|&a| open(Region::from_raw(a), 0))
            .collect();
        let targs: Vec<T> = items.iter().map(|&t| T::canon(t)).collect();
        let mut found = None;
        for imp in self.goal_candidates(r.def, targs.first().copied()) {
            self.inf.probe();
            let vars = self.match_impl(imp, &targs);
            if let Some(vars) = vars {
                found = Some((imp, vars));
                break;
            }
            self.inf.rollback();
        }
        let Some((imp, vars)) = found else {
            return (Vec::new(), Vec::new());
        };
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        let fresh: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let header: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, g) in header.into_iter().zip(items) {
            let t = self.cx.out.types.subst(
                t,
                Subst {
                    regions: Some(&fresh),
                    types: &[],
                },
            );
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
            if let Some(i) = self.complete(inst) {
                region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        self.inf.rollback();
        pairs.extend(
            regions
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&fresh))),
        );
        // Enclosing lifetimes sit one binder further out.
        let outer = |x: Region| match x.as_bound() {
            Some((d, i)) if d < super::quantified::QDEPTH => Region::bound(d + 1, i),
            _ => x,
        };
        (
            pairs
                .into_iter()
                .map(|(g, i)| (false, outer(g), outer(i)))
                .collect(),
            Vec::new(),
        )
    }

    /// The relations proving equality part `r` (environment form, `Self`
    /// the application `app`) of a quantified bound on `hidden` with its
    /// own regions `aliases`, as a use's quantified equality
    /// ([`Body::equality_pairs`]: the opened value, the opened projection,
    /// both `'static`, the impl's lifetimes fresh at `node`, its value
    /// against the opened one, then the header's), then its instance row
    /// on `hidden` (PA21 `associated-binder`: `impl for<'a> Get<'a, Item
    /// = &'a u8>` for `7u8` relates `'3 = '1`, `'1 = '3` and lists
    /// `<u8 as Get<'^0>>::Item == &'^0 u8`).
    fn quantified_equality_part(
        &mut self,
        node: NodeId,
        r: TraitRef,
        (app, hidden): (TyId, TyId),
        aliases: &[Region],
    ) -> PartRows {
        let Some(&decl) = self.cx.out.traits.assoc_of.get(&r.def) else {
            return (Vec::new(), Vec::new());
        };
        let owner = self.cx.out.traits.decls[decl as usize].def;
        let count = aliases.len() as u32;
        let types = &mut self.cx.out.types;
        let items: Vec<TyId> = types.list(r.targs).to_vec();
        let Some((&value, inputs)) = items.split_last() else {
            return (Vec::new(), Vec::new());
        };
        // Its row first, own lifetimes bound by the quantifier (probe
        // `/tmp/l134/F2/p/c3.rs`: `<u8 as Get<'^0>>::A` before `<u8 as
        // Get<'1>>::A`).
        let bound = |x: Region, depth: u32| match local_slot(x, depth) {
            Some(i) => Region::bound(depth, i),
            None => x,
        };
        let row = self.equality_on(r, (app, hidden), owner, &bound);
        self.cx
            .out
            .quantified_instances
            .push((count, row.0, Bound::Equal(row.1)));
        let open = |x: Region, depth: u32| match local_slot(x, depth) {
            Some(i) => aliases.get(i as usize).copied().unwrap_or(Region::STATIC),
            None => x,
        };
        let types = &mut self.cx.out.types;
        let mut memo = FxMap::default();
        let goal: Vec<TyId> = inputs
            .iter()
            .map(|&t| match t == app {
                true => hidden,
                false => super::declproof::map_outer::<true, true>(types, t, 0, &open, &mut memo),
            })
            .collect();
        let args: Vec<u32> = types
            .list(r.args)
            .iter()
            .map(|&a| open(Region::from_raw(a), 0).raw())
            .collect();
        let args = types.intern_list(&args);
        let targs = types.intern_list(&goal);
        let projection = types.intern(super::ty::TyKind::Projection {
            def: r.def,
            owner,
            args,
            targs,
        });
        let v = super::declproof::map_outer::<true, true>(types, value, 0, &open, &mut memo);
        types.static_regions(projection);
        types.static_regions(v);
        let pairs = self
            .equality_pairs(
                node,
                (r.def, owner, args),
                &goal,
                (v, (crate::names::NONE, &[])),
            )
            .map(|(kept, _)| kept)
            .unwrap_or_default();
        // The family's where-clause debts on the opened application.
        let debts = self.family_type_debts(projection);
        // Enclosing lifetimes sit one binder further out.
        let outer = |x: Region| match x.as_bound() {
            Some((d, i)) if d < super::quantified::QDEPTH => Region::bound(d + 1, i),
            _ => x,
        };
        let relations = pairs
            .into_iter()
            .map(|(g, i)| (false, outer(g), outer(i)))
            .collect();
        (
            relations,
            debts.into_iter().map(|(t, r)| (t, outer(r))).collect(),
        )
    }

    /// Equality `r` (`Self` the application `app` read as `hidden`) with
    /// its regions mapped by `map`: its projection, then its value.
    fn equality_on(
        &mut self,
        r: TraitRef,
        (app, hidden): (TyId, TyId),
        owner: u32,
        map: &impl Fn(Region, u32) -> Region,
    ) -> (TyId, TyId) {
        let types = &mut self.cx.out.types;
        let items: Vec<TyId> = types.list(r.targs).to_vec();
        let (&value, inputs) = items.split_last().expect("an equality's value");
        let mut memo = FxMap::default();
        let rows: Vec<TyId> = inputs
            .iter()
            .map(|&t| match t == app {
                true => hidden,
                false => super::declproof::map_outer::<true, true>(types, t, 0, map, &mut memo),
            })
            .collect();
        let raws: Vec<u32> = types
            .list(r.args)
            .iter()
            .map(|&a| map(Region::from_raw(a), 0).raw())
            .collect();
        let (raws, rows) = (types.intern_list(&raws), types.intern_list(&rows));
        let subject = types.intern(super::ty::TyKind::Projection {
            def: r.def,
            owner,
            args: raws,
            targs: rows,
        });
        let value = super::declproof::map_outer::<true, true>(types, value, 0, map, &mut memo);
        (subject, value)
    }

    /// The semantic view's normal form of projection `p` on opaque
    /// `opaque` by its quantified equality bound `refs[k]` (`refs` the
    /// application's bounds): each part of that quantified bound (its
    /// trait bound, then its equalities) is instantiated in the use's
    /// open proof ([`Body::opaque_part_instance`], `quantified-proof`
    /// regions, each goal region equal to the instance's), then again as
    /// the proof closes ([`Body::opaque_commits`]). The value is the
    /// equality's under the goal's regions. Reference probes
    /// `/tmp/l134/F2/p/{a2,b1,b2}.rs`: `f().get(&a)` for `fn f() -> impl
    /// for<'a> Get<'a, Item = &'a u8>` relates `'1 = '4`, `'1 = '5`
    /// interning `<opaque as Get<'5>>::Item`, `&'5 u8`, then `'1 = '1`,
    /// `'1 = '6`, `'1 = '7`; its result is `&'1 u8`.
    pub(super) fn quantified_opaque_value(
        &mut self,
        p: &super::infer::Projection,
        opaque: TyId,
        refs: &[TraitRef],
        k: usize,
    ) -> Option<T> {
        let a = refs[k];
        if !self.cx.semantics
            || self.inf.probing()
            || p.brought == super::NONE
            || !super::quantified::ref_has_local(&self.cx.out.types, &a)
        {
            return None;
        }
        let super::ty::TyKind::Opaque { id, .. } = self.cx.out.types.kind(opaque) else {
            return None;
        };
        let decl = &self.cx.out.opaques.decls[id as usize];
        let &(count, from, to) = decl
            .quantified
            .iter()
            .find(|g| (g.1 as usize..g.2 as usize).contains(&k))?;
        let goal: Vec<TyId> = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let parts: Vec<TraitRef> = refs[from as usize..to as usize].to_vec();
        let node = NodeId::from_index(p.brought);
        if self.proving() {
            let opened: Vec<Region> = regions.iter().map(|&r| self.opened(r)).collect();
            for &part in &parts {
                for (g, i) in
                    self.opaque_part_instance(node, part, count, &opened, "quantified-proof")
                {
                    self.proof_relation(false, g, i);
                }
            }
        }
        self.sem
            .opaque_commits
            .push((node, parts, count, regions.clone()));
        let inst = self.cx.instantiate_quantified(a, &goal, &regions);
        Some(T::canon(self.cx.out.types.list(inst.targs)[goal.len()]))
    }

    /// An instance at `node` of part `part` of a quantified opaque bound
    /// with `count` binder regions, each a fresh region of `origin`: an
    /// equality interns its projection, then its value; returns each goal
    /// region of `goal` equal to the instance's at the part's binder
    /// positions.
    fn opaque_part_instance(
        &mut self,
        node: NodeId,
        part: TraitRef,
        count: u32,
        goal: &[Region],
        origin: &'static str,
    ) -> Vec<(Region, Region)> {
        let inst: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, origin))
            .collect();
        let open = |x: Region, depth: u32| match local_slot(x, depth) {
            Some(i) => inst.get(i as usize).copied().unwrap_or(x),
            None => x,
        };
        if let Some(&decl) = self.cx.out.traits.assoc_of.get(&part.def) {
            let owner = self.cx.out.traits.decls[decl as usize].def;
            let types = &mut self.cx.out.types;
            let items: Vec<TyId> = types.list(part.targs).to_vec();
            if let Some((&value, inputs)) = items.split_last() {
                let mut memo = FxMap::default();
                let inputs: Vec<TyId> = inputs
                    .iter()
                    .map(|&t| {
                        super::declproof::map_outer::<true, true>(types, t, 0, &open, &mut memo)
                    })
                    .collect();
                let args: Vec<u32> = types
                    .list(part.args)
                    .iter()
                    .map(|&r| open(Region::from_raw(r), 0).raw())
                    .collect();
                let (args, targs) = (types.intern_list(&args), types.intern_list(&inputs));
                types.intern(super::ty::TyKind::Projection {
                    def: part.def,
                    owner,
                    args,
                    targs,
                });
                super::declproof::map_outer::<true, true>(types, value, 0, &open, &mut memo);
            }
        }
        let raws: Vec<u32> = self.cx.out.types.list(part.args).to_vec();
        let mut rows = Vec::new();
        for (&raw, &g) in raws.iter().zip(goal) {
            if let Some(i) = local_slot(Region::from_raw(raw), 0) {
                rows.push((g, inst[i as usize]));
            }
        }
        rows
    }

    /// The instances [`Body::quantified_opaque_value`] left for after its
    /// use's proof: each goal region equal to itself, in region order,
    /// then each part's instance with `inference` regions, its goal
    /// relations region equalities. A goal naming the callee's late-bound
    /// lifetimes waits for its call's late family application (`late`:
    /// the call and its late-bound regions, [`Body::flush_late_families`],
    /// whose rows relate the goal's regions to themselves; PA21
    /// `gat-result`: `x.get()` relates `'1 = '1`, then `'1 = '7`).
    pub(super) fn opaque_commits(&mut self, late: Option<(NodeId, &[Region])>) {
        let body = (self.file, self.root.index());
        let mut k = 0;
        while k < self.sem.opaque_commits.len() {
            let (node, _, _, regions) = &self.sem.opaque_commits[k];
            let bound = regions
                .iter()
                .any(|r| r.as_bound().is_some_and(|b| b.0 == 0));
            let due = match late {
                None => !bound,
                Some((at, _)) => *node == at,
            };
            if !due {
                k += 1;
                continue;
            }
            let (node, parts, count, regions) = self.sem.opaque_commits.remove(k);
            let regions: Vec<Region> = match late {
                Some((_, vars)) => regions
                    .iter()
                    .map(|&r| Region::from_raw(super::familywf::late_region(r.raw(), vars)))
                    .collect(),
                None => regions,
            };
            let mut own: Vec<Region> = regions
                .iter()
                .copied()
                .filter(|r| r.as_var().is_some() && late.is_none())
                .collect();
            own.sort_by_key(|r| r.as_var());
            own.dedup();
            for r in own {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: r.raw(),
                    right: r.raw(),
                });
            }
            for part in parts {
                for (g, i) in self.opaque_part_instance(node, part, count, &regions, "inference") {
                    if g.as_bound().is_none() {
                        self.push_region(super::RegionRecord::Equal {
                            body,
                            left: g.raw(),
                            right: i.raw(),
                        });
                    }
                }
            }
        }
    }

    /// The semantic view of a committed goal met by quantified bound `r`
    /// of its opaque `Self` (environment form): the bound is instantiated
    /// twice at the goal's node, a fresh `inference` region per own
    /// lifetime each time (the second as the body ends); each goal
    /// lifetime argument equals the first instance's, which equals the
    /// second's (PA21 `universal-call`: `f().read(&a)` relates `'1 =
    /// '6`, `'6 = '7`; `independent-slots`).
    pub(super) fn opaque_assumption_regions(
        &mut self,
        commit: super::solve::Commit,
        (opaque, targs): (TyId, &[T]),
        r: TraitRef,
    ) {
        // Its binder's region count: its declaration's, own regions in
        // its type arguments included (PA21 `nested-callable`: `for<'a>
        // Read<fn(&'a u8)>` has one).
        let declared = match self.cx.out.types.kind(opaque) {
            super::ty::TyKind::Opaque { id, .. } => {
                let d = &self.cx.out.opaques.decls[id as usize];
                d.quantified
                    .iter()
                    .find(|g| {
                        d.refs[g.1 as usize..g.2 as usize]
                            .iter()
                            .any(|x| x.def == r.def)
                    })
                    .map(|g| g.0)
            }
            _ => None,
        };
        // A quantified goal is proved under its binder by the bound's
        // instance, its type arguments related too.
        if self.goal_proof_due(commit.binder) {
            let count = declared.unwrap_or_else(|| {
                self.cx
                    .out
                    .types
                    .list(r.args)
                    .iter()
                    .filter_map(|&a| local_slot(Region::from_raw(a), 0))
                    .max()
                    .map_or(0, |m| m + 1)
            });
            self.cx
                .out
                .quantified_instances
                .push((count, opaque, Bound::Trait(r)));
            let mut goal = targs.to_vec();
            goal[0] = T::canon(opaque);
            self.counted_goal_proof(commit, &goal, (r, count));
            return;
        }
        // Its instance over the use's application (PA21
        // `quantified-result`: `T::make().read(&x)` lists `opaque<T>:
        // for<'a> Read<'a>`).
        if let Some(count) = declared {
            self.cx
                .out
                .quantified_instances
                .push((count, opaque, Bound::Trait(r)));
        }
        self.quantified_use_regions(commit, r, declared);
    }

    /// The semantic view of a committed goal met by quantified assumption
    /// `r` (environment form) on a projection `Self`, a result bound
    /// closed into the environment: its instance over the projection,
    /// then [`Body::quantified_use_regions`] (PA21 `result-result-method`:
    /// `<<T as Family>::Item as A<'x>>::read` for `type Item: for<'a>
    /// A<'a>` lists `<T as Family>::Item: for<'a> A<'a>`; a where-clause
    /// lists none).
    pub(super) fn alias_assumption_regions(
        &mut self,
        commit: super::solve::Commit,
        r: TraitRef,
    ) -> bool {
        let types = &self.cx.out.types;
        let Some(&subject) = types.list(r.targs).first() else {
            return false;
        };
        if !super::quantified::ref_has_local(types, &r) {
            return false;
        }
        let alias = matches!(types.kind(subject), super::ty::TyKind::Projection { .. });
        if alias {
            let count = types
                .list(r.args)
                .iter()
                .filter_map(|&a| local_slot(Region::from_raw(a), 0))
                .max()
                .map_or(0, |m| m + 1);
            self.cx
                .out
                .quantified_instances
                .push((count, subject, Bound::Trait(r)));
        }
        if let Some(goal) = commit.regions {
            let raws: Vec<u32> = self.cx.out.types.list(r.args).to_vec();
            let goal: Vec<Region> = self
                .cx
                .out
                .types
                .list(goal)
                .iter()
                .map(|&g| Region::from_raw(g))
                .collect();
            // A quantified goal (an impl condition `F: for<'r> Tr<'r>`)
            // is met without instances (PA21 `assumed-universal`).
            if goal.iter().any(|&g| super::quantified::is_local(g)) {
                return false;
            }
            match alias {
                true => self.sem.alias_instances.push((commit.node, raws, goal)),
                false => self.sem.clause_instances.push((commit.node, raws, goal)),
            }
            return !alias;
        }
        false
    }

    /// The instances of the quantified result bounds goals met
    /// ([`Body::alias_assumption_regions`]) as typing ends: each goal's
    /// first instance (a fresh `inference` region per own lifetime, each
    /// goal lifetime argument equal to it), then each one's second, equal
    /// to the first (reference probe `/tmp/l130/D/probes/v4`: two calls
    /// make `'6`, `'7`, then `'8`, `'9`).
    /// A quantified where-clause's are made likewise, after them, but
    /// each goal equals its first instance after the universal aliases
    /// equal their lifetimes (reference probes `/tmp/l130/D/probes/v{1,5,6}`:
    /// `'6 = '8`, `'7 = '9`, `'1 = 'a`, then `'1 = '6`, `'1 = '7`).
    pub(super) fn alias_instances(&mut self) {
        for clause in [false, true] {
            let pending = match clause {
                false => std::mem::take(&mut self.sem.alias_instances),
                true => std::mem::take(&mut self.sem.clause_instances),
            };
            let mut made = Vec::with_capacity(pending.len());
            for (node, raws, goal) in pending {
                let (instance, rows) = self.first_instance(node, &raws, &goal, None);
                match clause {
                    false => self.push_equalities(&rows),
                    true => self.sem.clause_rows.extend(rows),
                }
                made.push(instance);
            }
            self.reinstance(made);
        }
    }

    /// The goal equalities of the quantified where-clauses' instances
    /// ([`Body::alias_instances`]).
    pub(super) fn clause_rows(&mut self) {
        let rows = std::mem::take(&mut self.sem.clause_rows);
        self.push_equalities(&rows);
    }

    fn push_equalities(&mut self, rows: &[(Region, Region)]) {
        let body = (self.file, self.root.index());
        for &(left, right) in rows {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: left.raw(),
                right: right.raw(),
            });
        }
    }

    /// The first instance at `node` of a quantified bound with lifetime
    /// arguments `raws` met by a goal with lifetime arguments `goal`: a
    /// fresh `inference` region per own lifetime, each goal argument at
    /// an own lifetime equal to it. Returns the node, each such position's
    /// own lifetime, and the instance. With the binder's lifetime count
    /// `binder` (an opaque's bound) the instance is one region per binder
    /// lifetime in binder order, named or not (reference probes
    /// `/tmp/l134/F2/p/e{4,7,8}.rs`: `for<'a> G2` makes `'3`, `'4`;
    /// `for<'a, 'c> G2<'c, 'a>` relates `'1 = '6`, `'2 = '5`).
    #[allow(clippy::type_complexity)]
    fn first_instance(
        &mut self,
        node: NodeId,
        raws: &[u32],
        goal: &[Region],
        binder: Option<u32>,
    ) -> ((NodeId, Vec<usize>, Vec<Region>), Vec<(Region, Region)>) {
        let mut own: Vec<u32> = Vec::new();
        for &raw in raws {
            if let Some(i) = local_slot(Region::from_raw(raw), 0)
                && !own.contains(&i)
            {
                own.push(i);
            }
        }
        if let Some(count) = binder {
            let count = own.iter().map(|&i| i + 1).max().unwrap_or(0).max(count);
            own = (0..count).collect();
        }
        let first: Vec<Region> = own
            .iter()
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let mut positions = Vec::new();
        let mut rows = Vec::new();
        for (&raw, &g) in raws.iter().zip(goal) {
            if let Some(i) = local_slot(Region::from_raw(raw), 0)
                && let Some(k) = own.iter().position(|&j| j == i)
            {
                positions.push(k);
                rows.push((g, first[k]));
            }
        }
        ((node, positions, first), rows)
    }

    /// A committed goal's instances of quantified bound `r`: a fresh
    /// `inference` region per own lifetime at the goal's node each time
    /// (the second as the body ends); each goal lifetime argument equals
    /// the first instance's, which equals the second's.
    pub(super) fn quantified_use_regions(
        &mut self,
        commit: super::solve::Commit,
        r: TraitRef,
        binder: Option<u32>,
    ) {
        let raws: Vec<u32> = self.cx.out.types.list(r.args).to_vec();
        let named = raws
            .iter()
            .any(|&raw| local_slot(Region::from_raw(raw), 0).is_some());
        if !named && binder.is_none_or(|c| c == 0) {
            return;
        }
        let goal: Vec<Region> = match commit.regions {
            Some(goal) => self
                .cx
                .out
                .types
                .list(goal)
                .iter()
                .map(|&g| Region::from_raw(g))
                .collect(),
            None if !named => Vec::new(),
            None => return,
        };
        let (made, rows) = self.first_instance(commit.node, &raws, &goal, binder);
        self.push_equalities(&rows);
        self.sem.opaque_instances.push(made);
    }

    /// The second instances of the goals quantified opaque bounds met
    /// ([`Body::opaque_assumption_regions`]), as the body ends (reference
    /// probes `/tmp/l130/D/probes/u{1,2}`: `'13` after both calls; one
    /// equality per goal position).
    pub(super) fn opaque_reinstances(&mut self) {
        let made = std::mem::take(&mut self.sem.opaque_instances);
        self.reinstance(made);
    }

    /// The second instance of each first one `made`, equal to it.
    fn reinstance(&mut self, made: Vec<(NodeId, Vec<usize>, Vec<Region>)>) {
        let body = (self.file, self.root.index());
        for (node, positions, first) in made {
            let second: Vec<Region> = first
                .iter()
                .map(|_| self.fresh_region(node, "inference"))
                .collect();
            for k in positions {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: first[k].raw(),
                    right: second[k].raw(),
                });
            }
        }
    }
}
