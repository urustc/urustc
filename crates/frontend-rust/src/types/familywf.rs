//! The semantic views' well-formedness rows of a body's family
//! applications (PA21): a rigid family projection in the body's
//! signature owes its family's outlives contract where the body meets it
//! (each parameter at its parameter node, the result at the body).
//!
//! The reference opens each of the application's lifetimes the body
//! does not own (a function lifetime) by a fresh `inference` region at
//! the site equal to it, relates each body region it names to itself,
//! keeps `'static`, and records the contract's predicates under them,
//! the last written first (probes `/tmp/l130/E/probes/y*.rs`, `z*.rs`:
//! `type Out<'a, T> where T: 'a, Self: 'a` owes `Self: '1`, then `T:
//! '1`). A tuple's later element is met first (the reference's walk is a
//! stack). Only the semantic views record them.

use super::RegionRecord;
use super::body::Body;
use super::infer::{T, View};
use super::ty::{Region, Subst, TyId, TyKind};
use super::{Predicate, Subject, TResult};
use crate::names::NONE;
use crate::syntax::NodeId;

impl Body<'_, '_> {
    /// Records the contract rows of the rigid family applications `ty`
    /// (a body signature type) names, at `node`.
    pub(super) fn family_wf_rows(&mut self, node: NodeId, ty: TyId) {
        if !self.cx.semantics
            || self.cx.out.traits.families.is_empty()
            || !self.cx.out.types.has_projections(ty)
        {
            return;
        }
        let mut found: Vec<TyId> = Vec::new();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.cx.out.types;
            match types.kind(t) {
                TyKind::Projection { def, .. } => {
                    if self.cx.out.traits.families.contains_key(&def) {
                        found.push(t);
                    }
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().copied())
                }
                _ => {}
            }
        }
        for t in found {
            self.family_application_rows(node, t);
        }
    }

    /// A lexical method call's signature item `t` under the call's
    /// late-bound regions `vars`. The reference instantiates them before
    /// it normalizes: a family application pending under the signature's
    /// binder is normalized at call `node` once that projection settles
    /// ([`Body::flush_late_families`]).
    pub(super) fn late_child(&mut self, node: NodeId, t: T, vars: &[Region]) -> T {
        let Some(at) = self.inf.pending_projection_at(t) else {
            return self
                .inf
                .instantiate_bound(&mut self.cx.out.types, t, vars, 0);
        };
        let p = &self.inf.projections[at];
        if p.binder != 1 || !self.cx.out.traits.families.contains_key(&p.def) || self.inf.probing()
        {
            return self
                .inf
                .instantiate_bound(&mut self.cx.out.types, t, vars, 0);
        }
        let var = self.inf.new_var(super::infer::VarKind::General);
        self.sem
            .late_families
            .push((at as u32, node, vars.to_vec(), var));
        var
    }

    /// Normalizes the late family applications of pending projection `at`
    /// (all with `at` [`NONE`]), with their contract rows at their calls
    /// (`gat-values/lending`: `<S as L>::Out<'1>`, then `&'1 u8`; `1 =
    /// 1`, then `S: '1`; `captured-lending`: after the binder's proof).
    pub(super) fn flush_late_families(&mut self, at: u32) -> TResult<()> {
        let mut k = 0;
        while k < self.sem.late_families.len() {
            if at != NONE && self.sem.late_families[k].0 != at {
                k += 1;
                continue;
            }
            let (from, node, vars, var) = self.sem.late_families.remove(k);
            let p = &self.inf.projections[from as usize];
            let (def, owner, args, targs, under) = (p.def, p.owner, p.args, p.targs.clone(), p.var);
            // The binder's normal form first (`captured-lending`: `&'b0 u8`,
            // then `<S<u8> as L>::Out<'1>`).
            let _ = self.complete(under);
            let normal = match targs
                .into_iter()
                .map(|x| self.complete(x))
                .collect::<Option<Vec<TyId>>>()
            {
                Some(targs) => {
                    let types = &mut self.cx.out.types;
                    let raws: Vec<u32> = types
                        .list(args)
                        .iter()
                        .map(|&r| late_region(r, &vars))
                        .collect();
                    let args = types.intern_list(&raws);
                    let targs = types.intern_list(&targs);
                    let app = types.intern(TyKind::Projection {
                        def,
                        owner,
                        args,
                        targs,
                    });
                    let normal = self.cx.out.normalize_kept(app, None);
                    self.family_application_rows(node, app);
                    if !self.sem.opaque_commits.is_empty() {
                        self.opaque_commits(Some((node, &vars)));
                    }
                    T::canon(normal)
                }
                None => self.inf.projections[from as usize].var,
            };
            if self.inf.unify(var, normal, &self.cx.out.types).is_err() {
                return Err(self.error(node, super::INCOMPATIBLE));
            }
        }
        Ok(())
    }

    /// Interns the applications of the projections normalized while their
    /// arguments were open that the arguments have closed by now, before a
    /// call's result is interned ([`Body::open_applications`];
    /// `gat-values/const-family`: `<S as F>::Out<3>` before `[u8; 3]` at
    /// `S::make([3u8, 7, 11])`).
    pub(super) fn closed_applications(&mut self) {
        let mut k = 0;
        while k < self.sem.open_apps.len() {
            let p = &self.inf.projections[self.sem.open_apps[k] as usize];
            let (def, owner, args, targs) = (p.def, p.owner, p.args, p.targs.clone());
            match targs.iter().all(|&t| !self.has_vars(t)) {
                true => {
                    self.sem.open_apps.remove(k);
                    let items: Option<Vec<TyId>> = targs.iter().map(|&t| self.resolve(t)).collect();
                    if let Some(items) = items {
                        let targs = self.cx.out.types.intern_list(&items);
                        self.cx.out.types.intern(TyKind::Projection {
                            def,
                            owner,
                            args,
                            targs,
                        });
                    }
                }
                false => k += 1,
            }
        }
    }

    /// The semantic view's proofs at path call `node` of the family
    /// applications its callee's declared signature `declared` leaves
    /// rigid over its late-bound lifetimes, as the call instantiated them
    /// (`inst`), its result's only (a tuple's later element first): per
    /// application a proof at the call whose binder scope has no regions,
    /// each body region of the application equal to itself and the
    /// family's outlives contract under it as its type debts, then the
    /// body's rows of the application at the call (PA21 `dropck/gat-
    /// values/owned-drop`: `T::make(&mut v)` proves `<T as F>::Out<'2>`,
    /// `2 = 2`; probes `/tmp/l132/B/p/r5.rs`, `r9.rs`, `s1.rs`, `s4.rs`,
    /// `s7.rs`). A lexical method call or a `Self` the path normalized
    /// proves none (`q7.rs`, `r1.rs`), nor a callee whose `Self` is
    /// inferred (`r3.rs`).
    pub(super) fn call_family_proofs(&mut self, node: NodeId, declared: T, inst: T) {
        if !self.cx.semantics || self.inf.probing() || self.cx.out.traits.families.is_empty() {
            return;
        }
        let Some(i) = inst.as_canon() else {
            return;
        };
        let TyKind::Function { result: ir, .. } = self.cx.out.types.kind(i) else {
            return;
        };
        if self.inf.binders(declared, &self.cx.out.types) == 0 {
            return;
        }
        let View::Function { result: dr, .. } = self.view(declared) else {
            return;
        };
        let mut found: Vec<TyId> = Vec::new();
        let mut stack = vec![(dr, ir)];
        while let Some((a, b)) = stack.pop() {
            let a = self.inf.shallow(a);
            let types = &self.cx.out.types;
            if let Some(c) = a.as_canon()
                && let TyKind::Projection { def, .. } = types.kind(c)
            {
                if self.cx.out.traits.families.contains_key(&def)
                    && super::declproof::escapes_deep(types, c, 1)
                    && matches!(types.kind(b), TyKind::Projection { .. })
                {
                    found.push(b);
                }
                continue;
            }
            match (self.view(a), self.cx.out.types.kind(b)) {
                (View::Reference(_, _, x), TyKind::Reference { referent: y, .. }) => {
                    stack.push((x, y))
                }
                (View::Tuple(ch), TyKind::Tuple(ys))
                | (View::Adt(_, ch), TyKind::Adt { targs: ys, .. }) => {
                    let types = &self.cx.out.types;
                    for (k, &y) in types.list(ys).iter().enumerate() {
                        stack.push((self.inf.child(ch, types, k), y));
                    }
                }
                _ => {}
            }
        }
        for app in found {
            self.call_family_proof(node, app);
        }
    }

    /// The semantic view's opening of trait member path call signature
    /// `sig` by its expectation `expect`: where the expectation's
    /// applications of the families its declared result applies give
    /// each late-bound lifetime a region (at the same family argument),
    /// each input then the result opens with those regions, then takes
    /// the body's universal aliases, and the call creates no
    /// `call-argument` region (PA21 `forwarding/method`: `F::get(*self)`
    /// expected as `<F as Lending>::Ref<'a>` interns `for<'a> fn(&'a F)
    /// -> ..`, `&'a F`, then `fn(&'3 F) -> <F as Lending>::Ref<'3>`; probes `/tmp/l132/B/p/
    /// p4.rs`, `q5.rs`, `q9.rs`, `s5.rs`, `s6.rs`). A result naming them
    /// outside a family keeps its call regions (`p3.rs`, `q2.rs`).
    pub(super) fn expected_late(&mut self, sig: T, expect: super::body::Expect) -> Option<T> {
        let super::body::Expect::Has(e) = expect else {
            return None;
        };
        if !self.cx.semantics || self.inf.probing() || self.cx.out.traits.families.is_empty() {
            return None;
        }
        let e = self.inf.shallow(e).as_canon()?;
        let binders = self.inf.binders(sig, &self.cx.out.types) as usize;
        if binders == 0 || !self.cx.out.types.has_projections(e) {
            return None;
        }
        let View::Function {
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.view(sig)
        else {
            return None;
        };
        let result = self.inf.shallow(result).as_canon()?;
        let count = self.inf.child_count(params, &self.cx.out.types);
        let mut items = Vec::with_capacity(count);
        for k in 0..count {
            let c = self.inf.child(params, &self.cx.out.types, k);
            items.push(self.inf.shallow(c).as_canon()?);
        }
        let mut vars: Vec<Option<Region>> = vec![None; binders];
        expected_regions(
            &self.cx.out.types,
            &self.cx.out.traits.families,
            (result, e),
            &mut vars,
        );
        let vars: Vec<Region> = vars.into_iter().collect::<Option<Vec<Region>>>()?;
        if self.aliases.is_empty() && vars.iter().any(|r| r.as_bound().is_some()) {
            return None;
        }
        // Its late-bound form first (as [`Body::call`]'s).
        let _ = self.complete(sig);
        let aliases = std::mem::take(&mut self.aliases);
        let types = &mut self.cx.out.types;
        let mut open = |p: TyId| {
            let opened = types.open_binder(p, &vars);
            match aliases.is_empty() {
                true => opened,
                false => types.substitute(opened, &aliases),
            }
        };
        let items: Vec<TyId> = items.into_iter().map(&mut open).collect();
        let result = open(result);
        let opened = self
            .cx
            .out
            .types
            .function_abi(0, &items, result, is_unsafe, c_abi);
        self.aliases = aliases;
        Some(T::canon(opened))
    }

    /// The semantic view's rows of a coercion at `node` of `from` into
    /// expectation `to` that names the body's lifetimes in a family
    /// application, under the universal aliases: each side's family rows
    /// under the aliases, the source's first (PA21 `forwarding/method`:
    /// `F::get(*self)` returned as `Self::Ref<'a>` relates `<F as
    /// Lending>::Ref<'3>` twice at the body, `3 = 3` and `F: '3` each;
    /// probes `/tmp/l132/B/p/p4.rs`, `q9.rs`, `s5.rs`, `s6.rs`).
    pub(super) fn alias_coercion_rows(&mut self, node: NodeId, from: T, to: T) {
        if !self.cx.semantics
            || self.inf.probing()
            || self.aliases.is_empty()
            || self.cx.out.traits.families.is_empty()
        {
            return;
        }
        let (Some(f), Some(t)) = (
            self.inf.shallow(from).as_canon(),
            self.inf.shallow(to).as_canon(),
        ) else {
            return;
        };
        if !names_universal_family(&self.cx.out.types, &self.cx.out.traits.families, t) {
            return;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let f = self.cx.out.types.substitute(f, &aliases);
        let t = self.cx.out.types.substitute(t, &aliases);
        self.aliases = aliases;
        self.family_wf_rows(node, f);
        self.family_wf_rows(node, t);
    }

    /// [`Body::call_family_proofs`]' proof of application `app` at `node`.
    fn call_family_proof(&mut self, node: NodeId, app: TyId) {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.cx.out.types.kind(app)
        else {
            return;
        };
        let Some(outlives) = self
            .cx
            .out
            .traits
            .families
            .get(&def)
            .map(|f| f.outlives.clone())
        else {
            return;
        };
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let mut own: Vec<Region> = Vec::new();
        if let Some(&first) = items.first() {
            super::semantic::regions_of(&self.cx.out.types, first, &mut own);
        }
        own.extend_from_slice(&given);
        for &t in items.iter().skip(1) {
            super::semantic::regions_of(&self.cx.out.types, t, &mut own);
        }
        own.retain(|r| r.as_var().is_some());
        own.sort_by_key(|r| r.as_var());
        own.dedup();
        let key = (def, args.0, 0, items.clone());
        self.open_proof(node.index());
        for &r in &own {
            self.proof_relation(false, r, r);
        }
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => given.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for Predicate { subject, bound } in outlives.into_iter().rev() {
            match subject {
                Subject::Region(r) => self.proof_relation(true, region(r), region(bound)),
                Subject::Type(s) => {
                    let s = self.cx.out.types.subst(
                        s,
                        Subst {
                            regions: Some(&given),
                            types: &items,
                        },
                    );
                    self.proof_type(s, region(bound));
                }
            }
        }
        self.close_proof(Some(key));
        self.family_application_rows(node, app);
    }

    /// The type-outlives debts family application `app` owes by its
    /// family's `Self: 'a`-form where-clauses (`(type, shorter)`, the
    /// clause's own lifetimes the application's). Reference probe
    /// `/tmp/l134/F2/p/d2.rs`: `impl for<'a> Get<V<'a> = &'a u8>` on
    /// `7u8` owes `u8: '1` in the equality part's block.
    pub(super) fn family_type_debts(&mut self, app: TyId) -> Vec<(TyId, Region)> {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.cx.out.types.kind(app)
        else {
            return Vec::new();
        };
        let Some(outlives) = self
            .cx
            .out
            .traits
            .families
            .get(&def)
            .map(|f| f.outlives.clone())
        else {
            return Vec::new();
        };
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => given.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        let mut debts = Vec::new();
        for Predicate { subject, bound } in outlives.into_iter().rev() {
            if let Subject::Type(s) = subject {
                let s = self.cx.out.types.subst(
                    s,
                    Subst {
                        regions: Some(&given),
                        types: &items,
                    },
                );
                debts.push((s, region(bound)));
            }
        }
        debts
    }

    /// The rows of family application `ty` at `node` (see the module
    /// documentation).
    fn family_application_rows(&mut self, node: NodeId, ty: TyId) {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.cx.out.types.kind(ty)
        else {
            return;
        };
        let Some(outlives) = self
            .cx
            .out
            .traits
            .families
            .get(&def)
            .map(|f| f.outlives.clone())
        else {
            return;
        };
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        // The application's regions, `Self`'s first, then its lifetime
        // arguments, then its other types'; body regions in order first.
        // A function pointer's own regions are none of them
        // (`forwarding/method-nested`: `for<'b> fn(&'b u8, &'a u8)`).
        let mut own: Vec<Region> = Vec::with_capacity(given.len());
        if let Some(&first) = items.first() {
            super::sigprobe::free_regions_of(&self.cx.out.types, first, &mut own);
        }
        own.extend_from_slice(&given);
        for &t in items.iter().skip(1) {
            super::sigprobe::free_regions_of(&self.cx.out.types, t, &mut own);
        }
        own.sort_by_key(|r| r.as_var().unwrap_or(u32::MAX));
        let body = (self.file, self.root.index());
        // The signature's proof under the universal aliases opened them
        // already ([`Body::signature_proofs`]; probe `y2`).
        let proved = self
            .sem
            .sig_opened
            .iter()
            .find(|s| s.0 == node.index() && s.1 == ty)
            .map(|s| s.2.clone());
        let mut opened: Vec<(Region, Region)> = proved.clone().unwrap_or_default();
        for r in own.into_iter().filter(|_| proved.is_none()) {
            if r == Region::STATIC || opened.iter().any(|&(u, _)| u == r) {
                continue;
            }
            let f = match r.as_bound() {
                Some(_) => self.fresh_region(node, "inference"),
                None => r,
            };
            self.push_region(RegionRecord::Equal {
                body,
                left: f.raw(),
                right: r.raw(),
            });
            opened.push((r, f));
        }
        let open = |r: Region| opened.iter().find(|&&(u, _)| u == r).map_or(r, |&(_, f)| f);
        let frame: Vec<Region> = given.iter().map(|&r| open(r)).collect();
        let region = |r: Region| match r.as_bound() {
            Some((0, k)) => frame.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        for Predicate { subject, bound } in outlives.into_iter().rev() {
            match subject {
                Subject::Region(r) => self.push_region(RegionRecord::RegionOutlives {
                    body,
                    source: (self.file, node.index()),
                    longer: region(r).raw(),
                    shorter: region(bound).raw(),
                }),
                Subject::Type(s) => {
                    let s = self.cx.out.types.subst(
                        s,
                        Subst {
                            regions: Some(&frame),
                            types: &items,
                        },
                    );
                    let s = self.cx.out.types.map_free(
                        s,
                        &opened.iter().map(|p| p.0).collect::<Vec<_>>(),
                        &opened.iter().map(|p| p.1).collect::<Vec<_>>(),
                    );
                    self.sem.outlives.push((node, T::canon(s), region(bound)));
                }
            }
        }
    }
}

/// Raw region `r` with the binder's lifetimes the call's `vars`.
pub(super) fn late_region(r: u32, vars: &[Region]) -> u32 {
    match Region::from_raw(r).as_bound() {
        Some((0, k)) => vars
            .get(k as usize)
            .copied()
            .unwrap_or(Region::STATIC)
            .raw(),
        _ => r,
    }
}

/// Each late-bound lifetime (`bound(0, k)` of a signature's binder) that
/// declared result `d` names as a family argument, given the region the
/// expectation `e` has there ([`Body::expected_late`]).
fn expected_regions(
    types: &super::ty::Types,
    families: &crate::names::FxMap<u32, super::family::Family>,
    (d, e): (TyId, TyId),
    vars: &mut [Option<Region>],
) {
    let mut stack = vec![(d, e)];
    while let Some((d, e)) = stack.pop() {
        match (types.kind(d), types.kind(e)) {
            (
                TyKind::Projection {
                    def, args, targs, ..
                },
                TyKind::Projection {
                    def: f,
                    args: ea,
                    targs: et,
                    ..
                },
            ) if def == f => {
                if families.contains_key(&def) {
                    for (&a, &b) in types.list(args).iter().zip(types.list(ea)) {
                        if let Some((0, k)) = Region::from_raw(a).as_bound()
                            && let Some(slot) = vars.get_mut(k as usize)
                        {
                            slot.get_or_insert(Region::from_raw(b));
                        }
                    }
                }
                stack.extend(
                    types
                        .list(targs)
                        .iter()
                        .copied()
                        .zip(types.list(et).iter().copied()),
                );
            }
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. })
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
            | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. }) => {
                stack.push((x, y))
            }
            (TyKind::Tuple(xs), TyKind::Tuple(ys))
            | (TyKind::Adt { targs: xs, .. }, TyKind::Adt { targs: ys, .. }) => {
                stack.extend(
                    types
                        .list(xs)
                        .iter()
                        .copied()
                        .zip(types.list(ys).iter().copied()),
                );
            }
            _ => {}
        }
    }
}

/// Whether `ty` applies a family to one of the body's lifetimes
/// (`bound(0, k)` outside any function binder).
fn names_universal_family(
    types: &super::ty::Types,
    families: &crate::names::FxMap<u32, super::family::Family>,
    ty: TyId,
) -> bool {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Projection {
                def, args, targs, ..
            } => {
                if families.contains_key(&def)
                    && types
                        .list(args)
                        .iter()
                        .any(|&r| matches!(Region::from_raw(r).as_bound(), Some((0, _))))
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().copied())
            }
            _ => {}
        }
    }
    false
}
