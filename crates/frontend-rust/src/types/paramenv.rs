//! A body's parameter environment: the trait assumptions of a body owned
//! by an item (its predicates, its owner's, a trait member's `Self:
//! Trait<..>`), closed under supertraits and the result contracts of
//! their associated types, and the predicates a use of an item must
//! satisfy. [`super::solve`] selects goals against them.

use super::Cx;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use crate::names::{DefKind, FxHasher, FxMap, NONE};
use std::hash::{BuildHasher, BuildHasherDefault};

/// Generation counters guarding [`EnvCache`]: any structural change to trait
/// predicates, impls or members invalidates cached environments.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct EnvEpoch {
    withdrawn: u32,
    all_indexed: bool,
    preds: usize,
    pred_ranges: usize,
    supers: usize,
    where_supers: usize,
    impls: usize,
    by_trait: usize,
    assoc_of: usize,
    assoc_ty: usize,
    families: usize,
    members: usize,
}

/// The environments made, and reusable scratch buffers for supertrait closure.
#[derive(Default)]
pub(super) struct EnvCache {
    epoch: EnvEpoch,
    /// The environments' applications, one after another.
    arena: Vec<TraitRef>,
    entries: FxMap<Of, Entry>,
    /// The entries in the order they were made: a rollback of the type
    /// table ends the ones that name a list it dropped.
    made: Vec<Made>,
    seen: FxMap<TraitRef, ()>,
    targs: Vec<TyId>,
    regions: Vec<Region>,
    supers: Vec<TraitRef>,
    items: Vec<TyId>,
    subst: Vec<TyId>,
    raw_args: Vec<u32>,
    /// Cached reachability of imported crates from the compiling crate's
    /// named, prelude, and macro-referenced dependencies.
    linked_crates: Option<Vec<bool>>,
}

/// What an environment is of.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Of {
    /// An owner.
    Owner(u32),
    /// The assumptions with this hash, closed under their results'
    /// contracts: an impl's members that state no bounds have the impl's.
    Closure(u64),
}

impl Of {
    fn closure(direct: &[TraitRef]) -> Self {
        Self::Closure(BuildHasherDefault::<FxHasher>::default().hash_one(direct))
    }
}

/// An environment's place in the arena: the assumptions it was made from,
/// then what their results' contracts add, once known.
#[derive(Clone, Copy)]
struct Entry {
    start: u32,
    direct: u32,
    full: Option<u32>,
}

/// An entry made, the one it replaced and the arena before it, and the
/// extent of the type table's lists that it and those before it name.
struct Made {
    of: Of,
    before: Option<Entry>,
    arena: u32,
    lists: u32,
}

impl EnvCache {
    fn direct(&self, entry: Entry) -> &[TraitRef] {
        &self.arena[entry.start as usize..][..entry.direct as usize]
    }

    fn full(&self, entry: Entry) -> Option<&[TraitRef]> {
        Some(&self.arena[entry.start as usize..][..entry.full? as usize])
    }

    /// Adds `refs` to the arena as an environment made from its first
    /// `direct`.
    fn keep(&mut self, of: Of, refs: &[TraitRef], direct: usize, full: bool) {
        let entry = Entry {
            start: self.arena.len() as u32,
            direct: direct as u32,
            full: full.then_some(refs.len() as u32),
        };
        let lists = refs.iter().map(|r| r.args.0.max(r.targs.0) + 1).max();
        self.record(of, entry, lists.unwrap_or_default());
        self.arena.extend_from_slice(refs);
    }

    /// Records that `of` has `entry`, whose lists end below `lists`.
    fn record(&mut self, of: Of, entry: Entry, lists: u32) {
        let before = self.entries.insert(of, entry);
        self.made.push(Made {
            of,
            before,
            arena: self.arena.len() as u32,
            lists: self.made.last().map_or(0, |m| m.lists).max(lists),
        });
    }

    /// Forgets the environments made since one named a list at or past
    /// `extent`.
    fn forget(&mut self, extent: u32) {
        while let Some(last) = self.made.pop_if(|m| m.lists > extent) {
            self.arena.truncate(last.arena as usize);
            match last.before {
                Some(entry) => self.entries.insert(last.of, entry),
                None => self.entries.remove(&last.of),
            };
        }
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.made.clear();
        self.arena.clear();
    }
}

impl Cx<'_> {
    /// Whether imported crate `c` is linked into the compiling crate (named
    /// by source, active implicit prelude, macro `$crate`, or reachable
    /// dependency of a linked crate): rustc does not load unused `--extern`
    /// crates or their trait impls.
    pub(super) fn imported_crate_linked(&mut self, c: u32) -> bool {
        let linked = self.env_cache.linked_crates.get_or_insert_with(|| {
            let imported = &self.k.imported;
            let crates = &imported.graph.crates;
            let mut linked = vec![false; crates.len()];
            for idx in imported.named() {
                if let Some(slot) = linked.get_mut(idx as usize) {
                    *slot = true;
                }
            }
            for &(_, idx, entry) in &imported.graph.externs {
                if entry == crate::metadata::Entry::Unless
                    && let Some(slot) = linked.get_mut(idx as usize)
                {
                    *slot = true;
                }
            }
            for &idx in imported.dollar_imports.values() {
                if let Some(slot) = linked.get_mut(idx as usize) {
                    *slot = true;
                }
            }
            for idx in (0..crates.len()).rev() {
                if !linked[idx] || crates[idx].hosts_macros() {
                    continue;
                }
                let krate = &crates[idx];
                if krate.is_source_core()
                    || krate.provides()
                    || krate.disambiguator == "hosted"
                    || krate.link.uses.is_empty()
                {
                    for &dep in &krate.deps {
                        if let Some(slot) = linked.get_mut(dep as usize) {
                            *slot = true;
                        }
                    }
                } else {
                    for &at in &krate.link.uses {
                        if let Some(&dep) = krate.deps.get(at as usize)
                            && let Some(slot) = linked.get_mut(dep as usize)
                        {
                            *slot = true;
                        }
                    }
                }
            }
            linked
        });
        linked.get(c as usize).copied().unwrap_or(false)
    }
}

/// The equalities of an environment by the projection each one decides: a
/// trait such as ndarray's `Dimension`, whose supertraits and associated
/// types name each other, assumes thousands, too many to search for each
/// type they name.
struct Decisions {
    /// The value by associated type and its lifetime and type arguments,
    /// the first equality's.
    values: FxMap<(u32, List, List), TyId>,
    /// The associated types some equality is about.
    members: FxMap<u32, ()>,
    /// Whether a type names a decided projection, for the types asked.
    named: FxMap<TyId, bool>,
}

impl Decisions {
    fn new<'a>(types: &mut Types, equalities: impl Iterator<Item = &'a TraitRef>) -> Self {
        let mut out = Self {
            values: FxMap::default(),
            members: FxMap::default(),
            named: FxMap::default(),
        };
        let mut inputs = Vec::new();
        for e in equalities {
            out.add(types, e, &mut inputs);
        }
        out
    }

    /// Adds equality `e` (`inputs` is scratch).
    fn add(&mut self, types: &mut Types, e: &TraitRef, inputs: &mut Vec<TyId>) {
        let Some((&value, own)) = types.list(e.targs).split_last() else {
            return;
        };
        inputs.clear();
        inputs.extend_from_slice(own);
        let own = types.intern_list(inputs);
        self.values.entry((e.def, e.args, own)).or_insert(value);
        self.members.insert(e.def, ());
    }

    /// The value of projection `ty`, if it is one an equality decides.
    fn value(&self, types: &Types, ty: TyId) -> Option<TyId> {
        match types.kind(ty) {
            TyKind::Projection {
                def, args, targs, ..
            } => self.values.get(&(def, args, targs)).copied(),
            _ => None,
        }
    }

    /// Whether `ty` names a decided projection.
    fn names(&mut self, types: &Types, ty: TyId) -> bool {
        if !types.has_projections(ty) {
            return false;
        }
        if let Some(&named) = self.named.get(&ty) {
            return named;
        }
        let mut stack = vec![ty];
        let mut named = false;
        while let Some(t) = stack.pop() {
            if !types.has_projections(t) {
                continue;
            }
            if self.value(types, t).is_some() {
                named = true;
                break;
            }
            types.parts(t, &mut stack);
        }
        self.named.insert(ty, named);
        named
    }
}

impl Cx<'_> {
    fn env_epoch(&self) -> EnvEpoch {
        let tr = &self.out.traits;
        EnvEpoch {
            withdrawn: tr.withdrawn,
            all_indexed: tr.all_indexed,
            preds: tr.preds.len(),
            pred_ranges: tr.pred_range.len(),
            supers: tr.supers.len(),
            where_supers: tr.where_supers.len(),
            impls: tr.impls.len(),
            by_trait: tr.by_trait.len(),
            assoc_of: tr.assoc_of.len(),
            assoc_ty: tr.assoc_ty.len(),
            families: tr.families.len() + self.family_params.len(),
            members: tr.member_of.len()
                + tr.impl_member.len()
                + tr.impl_assoc.len()
                + self.out.inherent.members.len()
                + self.drops.members.len(),
        }
    }

    /// The current epoch, the environments that no longer hold forgotten.
    fn sync_env_cache(&mut self) -> EnvEpoch {
        let epoch = self.env_epoch();
        let rolled = self.out.types.take_rolled_lists();
        if self.env_cache.epoch != epoch {
            self.env_cache.clear();
            self.env_cache.epoch = epoch;
        } else if let Some(extent) = rolled {
            self.env_cache.forget(extent);
        }
        epoch
    }

    /// The trait assumptions of a body owned by `def`: its predicates,
    /// its owner's, a trait member's `Self: Trait<..>`, closed under
    /// supertraits (each application once).
    pub fn assumptions(&mut self, def: u32) -> Vec<TraitRef> {
        if self.semantics {
            let out = self.direct_assumptions(def);
            return self.close_results(out);
        }
        self.sync_env_cache();
        let of = Of::Owner(def);
        let known = self.env_cache.entries.get(&of).copied();
        if let Some(full) = known.and_then(|e| self.env_cache.full(e)) {
            return full.to_vec();
        }
        let direct = self.direct_assumptions(def);
        let closure = Of::closure(&direct);
        let full = self.close_results(direct);
        if let Some(&entry) = self.env_cache.entries.get(&closure)
            && self.env_cache.full(entry) == Some(&full)
        {
            self.env_cache.record(of, entry, 0);
        }
        full
    }

    /// [`Cx::assumptions`] before the result contracts of their
    /// applications' associated types ([`Cx::close_results`]).
    pub fn direct_assumptions(&mut self, def: u32) -> Vec<TraitRef> {
        if self.semantics {
            return self.compute_direct_assumptions(def);
        }
        let epoch = self.sync_env_cache();
        let of = Of::Owner(def);
        if let Some(&entry) = self.env_cache.entries.get(&of) {
            return self.env_cache.direct(entry).to_vec();
        }
        let out = self.compute_direct_assumptions(def);
        if self.sync_env_cache() == epoch {
            self.env_cache.keep(of, &out, out.len(), false);
        }
        out
    }

    /// [`Cx::assumptions`] of `def` as its clauses write them, not
    /// normalized, if that makes a difference.
    pub(super) fn unnormalized_assumptions(&mut self, def: u32) -> Option<Vec<TraitRef>> {
        let out = self.written_assumptions(def);
        let types = &self.out.types;
        let projected = |r: &TraitRef| {
            types
                .list(r.targs)
                .iter()
                .any(|&t| types.has_projections(t))
        };
        if !out.iter().any(projected) {
            return None;
        }
        let out = self.close_supers(out);
        let normal = self.normal_assumptions(out.clone(), 0);
        (normal != out).then(|| self.close_results(out))
    }

    fn compute_direct_assumptions(&mut self, def: u32) -> Vec<TraitRef> {
        let out = self.written_assumptions(def);
        if out.is_empty() {
            return out;
        }
        let out = self.normal_assumptions(out, 0);
        // `T: A<Out = u32>` with `trait A: B<<Self as A>::Out>` assumes
        // `T: B<u32>`; the semantic view prints the written form.
        let equalities = self.decided(&out);
        let written = out.len();
        let mut out = self.close_supers_deciding(out, &equalities);
        // `T: A` with `trait A: B<Out = u32>` decides `F: C<T::Out>`.
        if let Some(equalities) = self.decide_results(&mut out, written) {
            self.decide_written(&mut out, written, &equalities);
        }
        // `T: B<K>` with `trait B<X: Own>: A<X::In>` assumes `T: A<u32>` for
        // `<K as Own>::In = u32`; the semantic view prints the written form.
        match self.semantics || out.len() == written {
            true => out,
            false => self.normal_assumptions(out, written),
        }
    }

    /// The associated equalities among `out`, which decide the projections
    /// of the others; none in the semantic view, which prints those.
    fn decided(&self, out: &[TraitRef]) -> Vec<TraitRef> {
        let traits = &self.out.traits;
        let equalities = out.iter().filter(|r| traits.is_equality(r.def));
        match self.semantics {
            true => Vec::new(),
            false => equalities.copied().collect(),
        }
    }

    /// Whether `ty` names a projection one of `equalities` gives a value.
    pub(super) fn names_decided(&self, ty: TyId, equalities: &[TraitRef]) -> bool {
        let types = &self.out.types;
        if !types.has_projections(ty) {
            return false;
        }
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !types.has_projections(t) {
                continue;
            }
            if let TyKind::Projection {
                def, args, targs, ..
            } = types.kind(t)
                && equalities.iter().any(|e| {
                    (e.def, e.args) == (def, args)
                        && types.list(e.targs).split_last().map(|l| l.1) == Some(types.list(targs))
                })
            {
                return true;
            }
            types.parts(t, &mut stack);
        }
        false
    }

    /// Whether callable signature `sig` names a projection that `env`'s
    /// equalities or an impl ([`Cx::names_selected`]) decides. The semantic
    /// view keeps an impl's as written.
    pub(super) fn sig_decided(&self, sig: TyId, env: &[TraitRef]) -> bool {
        let types = &self.out.types;
        if !types.has_projections(sig) {
            return false;
        }
        if self.names_decided(sig, env) {
            return true;
        }
        !self.semantics && self.names_selected(sig, env)
    }

    /// Whether `ty` names a projection that an impl decides under `env`'s
    /// written assumptions: one on a type that is neither a parameter nor
    /// itself an alias (`<Borrow<&'v mut T> as Raw>::Elem`), whatever else
    /// either names, or one on those (`<T as Wrap>::Full`) whose trait has
    /// a blanket impl and no assumption about the type. An assumption that
    /// only a supertrait gives is met when the type is normalized.
    fn names_selected(&self, ty: TyId, env: &[TraitRef]) -> bool {
        let (types, traits) = (&self.out.types, &self.out.traits);
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !types.has_projections(t) {
                continue;
            }
            if let TyKind::Projection { owner, targs, .. } = types.kind(t)
                && let Some(&on) = types.list(targs).first()
            {
                let alias = matches!(
                    types.kind(on),
                    TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
                );
                let of = |r: &TraitRef| r.def == owner && types.list(r.targs).first() == Some(&on);
                if !alias || traits.has_blanket(owner) && !env.iter().any(of) {
                    return true;
                }
            }
            types.parts(t, &mut stack);
        }
        false
    }

    /// `out` with each projection of its applications from `first` on that
    /// names no type parameter or that an equality of `out` decides (`I:
    /// Int<T = J>` makes `<I as Int>::T:
    /// NonZero` assume `J: NonZero`) in a trait application normalized, as
    /// rustc normalizes the parameter environment (`where <Known as
    /// Family>::Of<'a>: Marker` assumes `u32: Marker` for `type Of<'x> =
    /// u32`: rustc and the reference accept `need::<u32>()` there,
    /// `certified-premises/substituted-normalizable` without `impl Marker
    /// for u32`); equal results are one assumption.
    ///
    /// A trait argument naming parameters normalizes the projections that
    /// impls decide too, as does an equality's (its value excepted): an impl
    /// member's `F: FnMut(B, Self::Item) -> R` assumes `F: FnMut<(B,
    /// usize)>` with `Output = R` for `Self::Item = usize` (core's
    /// `IndexRange::try_rfold`; [`Cx::names_selected`]).
    fn normal_assumptions(&mut self, out: Vec<TraitRef>, first: usize) -> Vec<TraitRef> {
        // An equality's value keeps its written form.
        let inputs = |types: &Types, traits: &super::traits::Traits, r: &TraitRef| {
            let n = types.list(r.targs).len();
            n - usize::from(traits.is_equality(r.def) && n > 0)
        };
        // Those of supertraits are decided ([`Cx::decide_results`]).
        let equalities = match first {
            0 => self.decided(&out),
            _ => Vec::new(),
        };
        let closed = |cx: &Self, t: TyId, env: &[TraitRef]| {
            let types = &cx.out.types;
            types.has_projections(t)
                && (!types.has_params(t)
                    || cx.names_selected(t, env)
                    || !equalities.is_empty() && cx.names_decided(t, &equalities))
        };
        let types = &self.out.types;
        if !out[first..].iter().any(|r| {
            types.list(r.targs)[..inputs(types, &self.out.traits, r)]
                .iter()
                .any(|&t| closed(self, t, &out))
        }) {
            return out;
        }
        let mut normal: Vec<TraitRef> = Vec::with_capacity(out.len());
        let mut seen: FxMap<TraitRef, ()> = FxMap::default();
        // A projection naming parameters selects its impl under the
        // written assumptions and their supertraits (rustc normalizes the
        // environment under its elaboration: core's `iterator!`
        // `rposition` keeps `<Iter<'a, T> as Iterator>::Item` rigid under
        // `Self: DoubleEndedIterator`), and under what associated types
        // declare: with `B: Node` and `trait Node { type Up: Base; }`, no
        // blanket impl decides `<B::Up as Base>::Family`.
        let env = match first {
            0 => self.close_supers(out.clone()),
            _ => out.clone(),
        };
        let env = self.close_results(env);
        for (at, mut r) in out.into_iter().enumerate() {
            let n = match at < first {
                true => 0,
                false => inputs(&self.out.types, &self.out.traits, &r),
            };
            let mut items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let mut changed = false;
            for t in &mut items[..n] {
                if closed(self, *t, &env) {
                    let env = if self.out.types.has_params(*t) {
                        &env[..]
                    } else {
                        &[]
                    };
                    let normal = self.normalize_keeping(*t, env);
                    changed |= normal != *t;
                    *t = normal;
                }
            }
            if changed {
                r.targs = self.out.types.intern_list(&items);
            }
            if seen.insert(r, ()).is_none() {
                normal.push(r);
            }
        }
        normal
    }

    /// [`Cx::direct_assumptions`] before their supertraits: the trait
    /// applications `def` and its owners write (a trait member's `Self:
    /// Trait` first), nothing interned for them.
    pub fn written_assumptions(&mut self, def: u32) -> Vec<TraitRef> {
        let mut out: Vec<TraitRef> = Vec::new();
        let mut owners = [NONE; 6];
        let mut n_owners = 1usize;
        owners[0] = def;
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            let trait_def = self.out.traits.decls[t as usize].def;
            owners[n_owners] = trait_def;
            n_owners += 1;
            let terms: Vec<u32> = self.params_of(trait_def).iter().map(|p| p.term).collect();
            let targs = self.out.types.intern_list(&terms);
            // `Self: A<'a, ..>` names the trait's lifetimes, the first
            // of the member's binder.
            let count = self.out.traits.decls[t as usize].lifetimes;
            let args = if count == 0 {
                List::EMPTY
            } else {
                let regions: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
                self.out.types.intern_list(&regions)
            };
            out.push(TraitRef {
                def: trait_def,
                args,
                targs,
            });
        }
        if let Some(&i) = self.out.traits.impl_member.get(&def) {
            owners[n_owners] = self.out.traits.impls[i as usize].self_def;
            n_owners += 1;
        }
        // A family has its own contract and its owner's: an impl's
        // definition (`type Out<T: B> = W<T>` with `struct W<T: B>`)
        // and a trait's declaration (`type P<X> where X: Size, X::Pl:
        // Mk`).
        let mut family = Vec::new();
        if let Some(f) = self.out.traits.families.get(&def) {
            let traits = &self.out.traits;
            let of_impl = |&i: &u32| traits.impls[i as usize].self_def;
            let of_trait = |&t: &u32| traits.decls[t as usize].def;
            let owner = (traits.impl_assoc.get(&def).map(of_impl))
                .or_else(|| traits.assoc_of.get(&def).map(of_trait));
            if let Some(owner) = owner {
                family = f.trefs(&traits.preds);
                owners[n_owners] = owner;
                n_owners += 1;
            }
        }
        if let Some(&s) = self.out.inherent.members.get(&def) {
            owners[n_owners] = s;
            n_owners += 1;
        }
        if let Some(&s) = self.drops.members.get(&def) {
            owners[n_owners] = s;
            n_owners += 1;
        }
        let mut total = out.len() + family.len();
        for &owner in &owners[..n_owners] {
            total += self.out.traits.preds_of(owner).len();
        }
        if total == 0 {
            return out;
        }
        out.reserve(total.saturating_sub(out.len()));
        if total <= 1 {
            for &owner in &owners[..n_owners] {
                for p in self.out.traits.preds_of(owner) {
                    out.push(p.tref);
                }
            }
            out.extend(family);
            return out;
        }
        if total <= 8 {
            for &owner in &owners[..n_owners] {
                for p in self.out.traits.preds_of(owner) {
                    if !out.contains(&p.tref) {
                        out.push(p.tref);
                    }
                }
            }
            for r in family {
                if !out.contains(&r) {
                    out.push(r);
                }
            }
            return out;
        }
        let mut seen: FxMap<TraitRef, ()> = out.iter().map(|&r| (r, ())).collect();
        for &owner in &owners[..n_owners] {
            for p in self.out.traits.preds_of(owner) {
                if seen.insert(p.tref, ()).is_none() {
                    out.push(p.tref);
                }
            }
        }
        out.extend(family.into_iter().filter(|&r| seen.insert(r, ()).is_none()));
        out
    }

    /// `out` with the result contracts of its applications' associated
    /// types: each declaration's trait bounds and its trait's
    /// where-clauses on `Self`'s projections, instantiated (rustc's
    /// item bounds and `SelfAndAssociatedTypeBounds`), two levels deep
    /// (a result's own results), closed under supertraits.
    pub fn close_results(&mut self, out: Vec<TraitRef>) -> Vec<TraitRef> {
        if self.semantics || out.is_empty() {
            return self.close_results_to(out, 2);
        }
        let epoch = self.sync_env_cache();
        let of = Of::closure(&out);
        if let Some(&entry) = self.env_cache.entries.get(&of)
            && self.env_cache.direct(entry) == out
            && let Some(full) = self.env_cache.full(entry)
        {
            return full.to_vec();
        }
        let direct = out.len();
        let full = self.close_results_to(out, 2);
        if self.sync_env_cache() == epoch {
            self.env_cache.keep(of, &full, direct, true);
        }
        full
    }

    /// [`Cx::close_results`] `levels` deep (1: the applications' own
    /// results only).
    pub fn close_results_to(&mut self, out: Vec<TraitRef>, levels: u32) -> Vec<TraitRef> {
        if !self.semantics {
            return self.closed_results(out, levels);
        }
        let quiet = std::mem::replace(&mut self.out.types.quiet, true);
        let out = self.closed_results(out, levels);
        self.out.types.quiet = quiet;
        out
    }

    fn closed_results(&mut self, mut out: Vec<TraitRef>, levels: u32) -> Vec<TraitRef> {
        if out.is_empty() || self.out.traits.assoc_of.is_empty() {
            return out;
        }
        // Each entry's level: in the semantic view a written one an
        // earlier entry implies is that entry's result
        // (`canonical-queries/caller-equality`: `T: A<'a>` makes the
        // written `<T as A<'a>>::Out: A<'a>` a first result, whose own
        // result is not elaborated again, so no `<<<T as A<'a>>::Out as
        // A<'a>>::Out as A<'a>>::Out` is interned). That is an interning
        // rule: other modes keep the written entry's own two levels, the
        // assumptions a depth-3 use through it needs (`fn f<T: A>()
        // where T::Out: A` naming `<<<T as A>::Out as A>::Out as
        // A>::Out: A`, rustc and the stage before accept).
        let bump = self.semantics;
        let mut seen: FxMap<TraitRef, usize> =
            out.iter().enumerate().map(|(i, &r)| (r, i)).collect();
        let mut depth: Vec<u32> = vec![0; out.len()];
        let mut at = 0;
        let before = out.len();
        let mut decisions: Option<Decisions> = None;
        let mut inputs = Vec::new();
        while at < out.len() {
            let (r, level) = (out[at], depth[at]);
            at += 1;
            if level >= levels {
                continue;
            }
            let Some(&t) = self.out.traits.of_def.get(&r.def) else {
                continue;
            };
            let decl = &self.out.traits.decls[t as usize];
            if decl.assoc.is_empty() {
                continue;
            }
            let self_term = decl.self_term;
            let assoc = decl.assoc.clone();
            let mut implied: Vec<TraitRef> = Vec::new();
            for &d in &assoc {
                // A family's result bounds hold for each of its
                // applications, never as the application's assumptions
                // (rustc elaborates no item bounds of a generic
                // associated type into the environment).
                if self.family_params.contains_key(&d) || self.out.traits.families.contains_key(&d)
                {
                    continue;
                }
                if self.semantics {
                    self.member_equalities(d);
                }
                implied.extend(self.out.traits.preds_of(d).iter().map(|p| p.tref));
            }
            for p in self.out.traits.preds_of(r.def) {
                let subject = self.out.types.list(p.tref.targs).first().copied();
                if let Some(TyKind::Projection { targs, .. }) =
                    subject.map(|s| self.out.types.kind(s))
                    && self.out.types.list(targs).first() == Some(&self_term)
                {
                    implied.push(p.tref);
                }
            }
            // Before the trait's checks record them, its quantified ones
            // (`result-header-result`).
            if self.semantics
                && self.quantifiers
                && !self.out.traits.pred_range.contains_key(&r.def)
            {
                implied.extend(self.quantified_assoc_refs(r.def).iter().map(|x| x.1));
            }
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            for s in implied {
                let goal = self.instantiate_pred(s, &targs, Some(&regions));
                // An associated type that an equality decides is its value,
                // which has its own bounds: `D: DimMax<Ix0, Output = D>`
                // assumes nothing of `<D as DimMax<Ix0>>::Output`. (The
                // semantic view lists what the declaration states.)
                if !self.semantics
                    && let Some(&own) = goal.first()
                    && let decisions = decisions.get_or_insert_with(|| {
                        let traits = &self.out.traits;
                        let known = out.iter().filter(|r| traits.is_equality(r.def));
                        Decisions::new(&mut self.out.types, known)
                    })
                    && (decisions.value(&self.out.types, own)).is_some_and(|value| value != own)
                {
                    continue;
                }
                let args: Vec<u32> = self
                    .instantiate_regions(s.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .collect();
                let new = TraitRef {
                    def: s.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&goal),
                };
                match seen.get(&new) {
                    None => {
                        seen.insert(new, out.len());
                        out.push(new);
                        depth.push(level + 1);
                        if let Some(decisions) = &mut decisions
                            && self.out.traits.is_equality(new.def)
                        {
                            decisions.add(&mut self.out.types, &new, &mut inputs);
                        }
                    }
                    Some(&j) if bump && j >= at && depth[j] <= level => depth[j] = level + 1,
                    Some(_) => {}
                }
            }
        }
        if out.len() == before {
            return out;
        }
        self.decide_results(&mut out, before);
        // The result contracts' equalities decide their supertrait
        // applications' arguments ([`Cx::close_supers_deciding`]).
        let eqs: Vec<TraitRef> = out[before..]
            .iter()
            .copied()
            .filter(|r| self.out.traits.is_equality(r.def))
            .collect();
        let mut out = self.close_supers_deciding(out, &eqs);
        // A result's supertraits give equalities too (`type Item: Entry`
        // with `trait Entry: Receiver<Input = Self>`), which decide its
        // other supertraits' arguments.
        if let Some(equalities) = self.decide_results(&mut out, before) {
            self.decide_written(&mut out, before, &equalities);
        }
        out
    }

    /// Normalizes each of the first `written` applications of `out` that an
    /// associated type's own bound decides, as rustc normalizes the
    /// environment under its item bounds: `F: Call<<Self::K as J>::I>` with
    /// `type K: J<I = A>` is `F: Call<A>`. One that is about another type
    /// then, `<Self::K as J>::I: Clone`, is added with its supertraits
    /// beside the written one.
    fn decide_written(&mut self, out: &mut Vec<TraitRef>, written: usize, equalities: &[TraitRef]) {
        let mut normal = Vec::new();
        let mut decisions = Decisions::new(&mut self.out.types, equalities.iter());
        for (at, r) in out[..written].iter().enumerate() {
            let items = self.out.types.list(r.targs);
            let inputs = items.len() - usize::from(self.out.traits.is_equality(r.def));
            if (items[..inputs].iter()).any(|&t| decisions.names(&self.out.types, t)) {
                normal.push((at, inputs));
            }
        }
        if normal.is_empty() {
            return;
        }
        let env = out.clone();
        let mut added = Vec::with_capacity(normal.len());
        for (at, inputs) in normal {
            let written = out[at];
            let mut r = written;
            let mut items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let subject = items.first().copied();
            for t in &mut items[..inputs] {
                *t = self.normalize_keeping(*t, &env);
            }
            r.targs = self.out.types.intern_list(&items);
            if let Some(&n) = self.out.traits.quantified_refs.get(&written) {
                self.out.traits.quantified_refs.entry(r).or_insert(n);
            }
            match items.first().copied() == subject {
                true => out[at] = r,
                false => added.push(r),
            }
        }
        let mut seen: FxMap<TraitRef, ()> = out.iter().map(|&r| (r, ())).collect();
        for r in self.close_supers(added) {
            if seen.insert(r, ()).is_none() {
                out.push(r);
            }
        }
    }

    /// Normalizes the arguments, but for its `Self`, of each supertrait or
    /// result contract of `out` from `first` on that name a projection an
    /// equality of `out` decides: `T: S<I = u8>` with `trait S { type I;
    /// type F: Fn(Self::I); }` assumes `T::F: Fn(u8)` (rustc normalizes
    /// the item bounds it selects). Returns the equalities from `first`
    /// on, if any.
    fn decide_results(&mut self, out: &mut [TraitRef], first: usize) -> Option<Vec<TraitRef>> {
        let equalities = self.decided(out);
        if equalities.is_empty() {
            return None;
        }
        let mut decisions = Decisions::new(&mut self.out.types, equalities.iter());
        let mut env: Option<Vec<TraitRef>> = None;
        let mut normals: FxMap<TyId, TyId> = FxMap::default();
        for at in first..out.len() {
            let r = out[at];
            let items = self.out.types.list(r.targs);
            if !(items.iter().skip(1)).any(|&t| decisions.names(&self.out.types, t)) {
                continue;
            }
            let mut items: Vec<TyId> = items.to_vec();
            let inputs = items.len() - usize::from(self.out.traits.is_equality(r.def));
            let mut changed = false;
            for t in items[..inputs].iter_mut().skip(1) {
                if decisions.names(&self.out.types, *t) {
                    let normal = match normals.get(t) {
                        Some(&normal) => normal,
                        None => {
                            let env = env.get_or_insert_with(|| out.to_vec());
                            let normal = self.normalize_keeping(*t, env);
                            normals.insert(*t, normal);
                            normal
                        }
                    };
                    changed |= normal != *t;
                    *t = normal;
                }
            }
            if changed {
                out[at].targs = self.out.types.intern_list(&items);
                if let Some(&n) = self.out.traits.quantified_refs.get(&r) {
                    self.out.traits.quantified_refs.entry(out[at]).or_insert(n);
                }
            }
        }
        // (Those before `first` are the written ones, in order.)
        let traits = &self.out.traits;
        let given = out[..first].iter().filter(|r| traits.is_equality(r.def));
        let closed = equalities[given.count()..].to_vec();
        (!closed.is_empty()).then_some(closed)
    }

    /// The semantic view's equality subjects of associated type `decl`'s
    /// bounds closed under supertraits, over its trait's `Self`, interned
    /// at their first use (`equations/diamond-equality`: `<<Self as
    /// A>::Out as C>::Out` for `type Out: B` with `trait Left: C<Out =
    /// u8>`, before the using signature's types).
    fn member_equalities(&mut self, decl: u32) {
        if self.member_equalities_done.insert(decl, ()).is_some() {
            return;
        }
        let own: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(decl)
            .iter()
            .map(|p| p.tref)
            .collect();
        if own.is_empty() {
            return;
        }
        let count = own.len();
        let quiet = std::mem::replace(&mut self.out.types.quiet, false);
        let closed = self.close_supers(own);
        for r in closed.into_iter().skip(count) {
            if self.out.traits.is_equality(r.def) {
                self.equality_parts(r);
            }
        }
        self.out.types.quiet = quiet;
    }

    /// Interns the equalities that the declaration of each projection in
    /// the written types `roots` gives it, the types normal and in order:
    /// `<U::Y as C>::Z`, then `(u8, U)`, for `U::Y` with `trait A { type
    /// Y: C<Z = (u8, Self)>; }` (`listing-rows/written.txt`).
    pub(super) fn written_equalities<'t>(&mut self, roots: impl Iterator<Item = &'t TyId>) {
        let types = &self.out.types;
        let mut stack: Vec<TyId> = roots
            .copied()
            .filter(|&t| types.has_projections(t))
            .collect();
        stack.reverse();
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut families = FxMap::default();
        while let Some(t) = stack.pop() {
            if !self.out.types.has_projections(t) || seen.insert(t, ()).is_some() {
                continue;
            }
            self.projection_equalities(t, &mut families);
            let from = stack.len();
            self.out.types.parts(t, &mut stack);
            stack[from..].reverse();
        }
    }

    /// [`Cx::written_equalities`] of rigid projection `ty`: each one's
    /// projection, then its value; a value that is a member of the same
    /// application comes first (`type II: It<Item = Self::Item>`). A
    /// quantified one of a trait with lifetimes has no view
    /// ([`Cx::member_bound_views`]), nor has, in bound checking's, one
    /// that decides an argument of a supertrait
    /// ([`Cx::close_supers_deciding`]). A family's application has none
    /// (`U::G<T>`), nor has a member of one ([`Cx::names_family`]).
    pub(super) fn projection_equalities(&mut self, ty: TyId, families: &mut FxMap<TyId, bool>) {
        let TyKind::Projection {
            def, args, targs, ..
        } = self.out.types.kind(ty)
        else {
            return;
        };
        if self.names_family(ty, families) {
            return;
        }
        let own = self.out.def_ty[def as usize];
        let bounds: Vec<TraitRef> = (self.out.traits.preds_of(def).iter())
            .map(|p| p.tref)
            .filter(|r| self.out.types.list(r.targs).first() == Some(&own))
            .collect();
        if bounds.is_empty() {
            return;
        }
        let targs: Vec<TyId> = self.out.types.list(targs).to_vec();
        let regions = self.instantiate_regions(args, None);
        let closed = self.close_supers(bounds);
        // The projections the supertraits' arguments name.
        let mut inputs: crate::names::FxSet<(u32, List, List)> = Default::default();
        if self.generic_semantics {
            let named = (closed.iter())
                .filter(|s| !self.out.traits.is_equality(s.def))
                .flat_map(|s| self.out.types.list(s.targs).iter().skip(1).copied())
                .collect();
            for t in self.projections_in(named).into_keys() {
                if let TyKind::Projection {
                    def, args, targs, ..
                } = self.out.types.kind(t)
                {
                    inputs.insert((def, args, targs));
                }
            }
        }
        for &r in &closed {
            if !self.out.traits.is_equality(r.def) {
                continue;
            }
            if super::quantified::ref_has_local(&self.out.types, &r) {
                if regions.is_empty() {
                    self.quantified_equality_instance(r, &targs, &regions);
                }
                continue;
            }
            let (&value, given) = self.out.types.list(r.targs).split_last().expect("a value");
            if !inputs.is_empty() {
                let given = given.to_vec();
                let given = self.out.types.intern_list(&given);
                if inputs.contains(&(r.def, r.args, given)) {
                    continue;
                }
            }
            if application(&self.out.types, value) == application(&self.out.types, own) {
                let s = Subst {
                    regions: Some(&regions),
                    types: &targs,
                };
                self.out.types.subst(value, s);
            }
            self.intern_equality_instance(r, &targs, Some(&regions));
        }
    }

    /// Whether projection `ty` is a family's application, or its `Self`
    /// is one that is (`<U::G<T> as II>::J`). `known` has the projections
    /// asked before, so that a chain of them is walked once.
    fn names_family(&self, ty: TyId, known: &mut FxMap<TyId, bool>) -> bool {
        let types = &self.out.types;
        let mut chain = Vec::new();
        let mut at = ty;
        let family = loop {
            if let Some(&family) = known.get(&at) {
                break family;
            }
            let TyKind::Projection { def, targs, .. } = types.kind(at) else {
                break false;
            };
            chain.push(at);
            if types.family_counts(def) != (0, 0) {
                break true;
            }
            match types.list(targs).first() {
                Some(&own) => at = own,
                None => break false,
            }
        };
        known.extend(chain.into_iter().map(|t| (t, family)));
        family
    }

    /// `out` closed under supertraits, each application once.
    pub fn close_supers(&mut self, out: Vec<TraitRef>) -> Vec<TraitRef> {
        self.close_supers_deciding(out, &[])
    }

    /// [`Cx::close_supers`] with each supertrait argument that is a
    /// projection one of `eqs` decides replaced by its value, the
    /// projection not interned: the reference normalizes an item bound's
    /// elaboration, not a written bound's (`result-supertrait- equality`:
    /// `type Output: Product<Residual = Self>` with `trait Product:
    /// Convert<Self::Residual>` gives `<R as Family<O>>::Output:
    /// Convert<R>`, no `<<R as Family<O>>::Output as Product>::Residual`;
    /// a written `T: Product<Residual = u8>` gives no `T: Convert<u8>`).
    fn close_supers_deciding(&mut self, mut out: Vec<TraitRef>, eqs: &[TraitRef]) -> Vec<TraitRef> {
        if out.is_empty() {
            return out;
        }
        let mut seen = std::mem::take(&mut self.env_cache.seen);
        let mut targs = std::mem::take(&mut self.env_cache.targs);
        let mut regions = std::mem::take(&mut self.env_cache.regions);
        let mut supers = std::mem::take(&mut self.env_cache.supers);
        let mut items = std::mem::take(&mut self.env_cache.items);
        let mut subst = std::mem::take(&mut self.env_cache.subst);
        let mut raw_args = std::mem::take(&mut self.env_cache.raw_args);
        let decisions = (!eqs.is_empty()).then(|| Decisions::new(&mut self.out.types, eqs.iter()));
        seen.clear();
        for &r in &out {
            seen.insert(r, ());
        }
        let mut at = 0;
        while at < out.len() {
            let r = out[at];
            at += 1;
            supers.clear();
            if !self.semantics && self.out.traits.supers.contains_key(&r.def) {
                supers.extend(self.out.traits.supers_of(r.def).map(|p| p.tref));
            } else {
                supers.extend(self.header_supertraits(r.def));
            }
            if supers.is_empty() {
                continue;
            }
            targs.clear();
            targs.extend_from_slice(self.out.types.list(r.targs));
            // The supertrait's lifetimes are the application's (`T: B<'a>`
            // with `trait B<'b>: A<'b>` gives `T: A<'a>`).
            regions.clear();
            regions.extend(
                self.out
                    .types
                    .list(r.args)
                    .iter()
                    .map(|&x| Region::from_raw(x)),
            );
            for &s in &supers {
                items.clear();
                items.extend_from_slice(self.out.types.list(s.targs));
                subst.clear();
                let sub = Subst {
                    regions: Some(&regions),
                    types: &targs,
                };
                for &t in &items {
                    match self.decided_argument(t, sub, decisions.as_ref()) {
                        Some(v) => subst.push(v),
                        None => subst.push(self.out.types.subst(t, sub)),
                    }
                }
                let args = if s.args == List::EMPTY {
                    List::EMPTY
                } else {
                    raw_args.clear();
                    for r in self.instantiate_regions(s.args, Some(&regions)) {
                        raw_args.push(r.raw());
                    }
                    self.out.types.intern_list(&raw_args)
                };
                let new = TraitRef {
                    def: s.def,
                    args,
                    targs: self.out.types.intern_list(&subst),
                };
                if seen.insert(new, ()).is_none() {
                    // A quantified bound's supertrait is quantified over its
                    // binder (bound checking: `F: for<'a> B<(&'a u8,)>` with
                    // `trait B<A>: C<A>` lists no instance of its `C` goal),
                    // unlike a supertrait quantified by its own
                    // (`supertrait-bound`).
                    if let Some(&n) = self.out.traits.quantified_refs.get(&r)
                        && !super::quantified::ref_has_local(&self.out.types, &s)
                    {
                        self.out.traits.quantified_refs.entry(new).or_insert(n);
                    }
                    if self.out.traits.assoc_of.contains_key(&new.def)
                        && self.unmapped_value(new, false)
                    {
                        self.out.traits.unmapped_equated.insert(new.def, ());
                    }
                    out.push(new);
                }
            }
        }
        self.env_cache.seen = seen;
        self.env_cache.targs = targs;
        self.env_cache.regions = regions;
        self.env_cache.supers = supers;
        self.env_cache.items = items;
        self.env_cache.subst = subst;
        self.env_cache.raw_args = raw_args;
        out
    }

    /// The value `decisions` give template projection `t` under `sub`
    /// (its lifetime and type arguments substituted, nothing interned).
    fn decided_argument(
        &mut self,
        t: TyId,
        sub: Subst<'_>,
        decisions: Option<&Decisions>,
    ) -> Option<TyId> {
        let decisions = decisions?;
        let TyKind::Projection {
            def, args, targs, ..
        } = self.out.types.kind(t)
        else {
            return None;
        };
        if !decisions.members.contains_key(&def) {
            return None;
        }
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|x| self.out.types.subst(x, sub))
            .collect();
        let raws: Vec<u32> = self
            .instantiate_regions(args, sub.regions)
            .iter()
            .map(|r| r.raw())
            .collect();
        // (A list no equality has is not interned.)
        let types = &self.out.types;
        let key = (def, types.find_list(&raws)?, types.find_list(&items)?);
        decisions.values.get(&key).copied()
    }

    /// [`Cx::use_preds`] of a function's, constructor's or variant's use,
    /// then in the semantic view each trait goal's quantified
    /// where-clause equalities on its `Self`'s associated types, which
    /// the reference proves at the use, unlike their bounds
    /// (`result-header-result`: `f::<u16>` for `fn f<T: Family>` with
    /// `trait Family where for<'a> Self::Item: A<'a, Out = &'a u8>`
    /// proves `for<'a> <<u16 as Family>::Item as A<'a>>::Out == &'a u8`;
    /// reference probes in).
    pub fn call_preds(&mut self, def: u32) -> Vec<TraitRef> {
        let mut out = self.use_preds(def);
        if !self.semantics || !self.quantifiers {
            return out;
        }
        for at in 0..out.len() {
            let r = out[at];
            let refs = self.quantified_assoc_refs(r.def);
            if refs.is_empty() {
                continue;
            }
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&x| Region::from_raw(x))
                .collect();
            for &(_, s) in refs.iter() {
                if !self.out.traits.is_equality(s.def) {
                    continue;
                }
                let goal = self.instantiate_pred(s, &targs, Some(&regions));
                let args: Vec<u32> = self
                    .instantiate_regions(s.args, Some(&regions))
                    .iter()
                    .map(|r| r.raw())
                    .collect();
                let new = TraitRef {
                    def: s.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&goal),
                };
                if !out.contains(&new) {
                    out.push(new);
                }
            }
        }
        out
    }

    /// The item whose predicates a use of value `def` must satisfy: a
    /// constructor's or variant's aggregate, else `def`.
    pub fn pred_owner(&self, def: u32) -> u32 {
        let Some(&v) = self.out.records.variant_of.get(&def) else {
            return def;
        };
        let adt = self.out.records.variants[v as usize].adt;
        match self.out.types.kind(self.out.records.adts[adt as usize].ty) {
            TyKind::Adt { def, .. } => def,
            _ => def,
        }
    }

    /// Whether a use of item `def` has trait predicates to prove
    /// ([`Cx::use_preds`]).
    pub fn has_use_preds(&self, def: u32) -> bool {
        let traits = &self.out.traits;
        let owner = match (
            traits.impl_member.get(&def),
            self.out.inherent.members.get(&def),
        ) {
            (Some(&i), _) => Some(traits.impls[i as usize].self_def),
            (_, s) => s.copied(),
        };
        !traits.preds_of(def).is_empty() || owner.is_some_and(|o| !traits.preds_of(o).is_empty())
    }

    /// Whether a use of item `def` proves outlives bounds its signature's
    /// types promise: those declared on an associated type of its
    /// parameters it names (`<(T,) as A<'a>>::Out` for `type Out: 'a`) or,
    /// in bound checking's view, an opaque type's.
    pub fn obliging_signature(&self, def: u32) -> bool {
        let declared = self.out.def_ty[def as usize];
        if declared == NONE {
            return false;
        }
        let item = *self.out.assoc.declared_fns.get(&def).unwrap_or(&declared);
        let (types, traits) = (&self.out.types, &self.out.traits);
        let TyKind::FnItem { sig, .. } = types.kind(item) else {
            return false;
        };
        if self.generic_semantics && types.has_opaques(sig) {
            return true;
        }
        let bounded = |member: u32| {
            [&traits.assoc_outlives, &traits.assoc_where_outlives]
                .iter()
                .any(|of| of.get(&member).is_some_and(|bounds| !bounds.is_empty()))
        };
        types.has_projections(sig)
            && self.projections_in(vec![sig]).keys().any(|&t| {
                types.has_params(t)
                    && matches!(types.kind(t), TyKind::Projection { def, .. } if bounded(def))
            })
    }

    /// The trait predicates and built-in parameter bounds a use of item
    /// `def` must satisfy, as `(trait, argument templates)` over `def`'s
    /// parameters.
    /// The semantic view proves (and records) each supertrait of a
    /// function's or an impl's too.
    pub fn use_preds(&mut self, def: u32) -> Vec<TraitRef> {
        self.early_adt_bounds(def);
        let mut out: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(def)
            .iter()
            .map(|p| p.tref)
            .collect();
        // A member's call also needs its owner's conditions.
        let owner = match (
            self.out.traits.impl_member.get(&def),
            self.out.inherent.members.get(&def),
        ) {
            (Some(&i), _) => self.out.traits.impls[i as usize].self_def,
            (_, Some(&s)) => s,
            _ => NONE,
        };
        if owner != NONE {
            out.extend(self.out.traits.preds_of(owner).iter().map(|p| p.tref));
        }
        if self.semantics && !out.is_empty() {
            // An aggregate's predicates equal in their normal form are
            // one goal (`U: B<<T as A>::Out> + B<u8>`, `nominal-run`).
            // One over a projection is proved per written predicate, its
            // subject normalized for each.
            let mut seen: FxMap<TraitRef, ()> = FxMap::default();
            let types = &self.out.types;
            out.retain(|&r| {
                seen.insert(r, ()).is_none()
                    || types
                        .list(r.targs)
                        .iter()
                        .any(|&t| types.has_projections(t))
            });
            // An aggregate's use proves its own (export `634f79eb`: `T:
            // Flags` for `trait Flags: Base` proves `u8: Flags` alone).
            if !matches!(
                self.k.defs[def as usize].kind,
                DefKind::Struct | DefKind::Enum | DefKind::Constructor | DefKind::Variant
            ) {
                out = self.close_supers(out);
            }
        }
        out
    }

    /// The goals a use of a member of trait `trait_def` proves for its
    /// trait in the semantic view (rustc's parent `predicates_of`,
    /// `result-user-trait`, `diamond-supertrait`): the trait's written
    /// user-trait predicates in source order (parameter bounds,
    /// supertraits, where-clauses), then `Self: Trait`, then their
    /// supertrait closure, as its `predicate owner=` records list them.
    /// `None` when the trait writes none (the single member goal).
    /// Templates over the trait's parameters, memoized per trait.
    pub fn member_trait_preds(&mut self, trait_def: u32) -> Option<std::rc::Rc<[TraitRef]>> {
        if let Some(found) = self.member_preds.get(&trait_def) {
            return found.clone();
        }
        self.early_trait_preds(trait_def);
        let mut written: Vec<super::traits::TraitPred> =
            self.out.traits.preds_of(trait_def).to_vec();
        let found = match written.is_empty() {
            true => None,
            false => {
                // Equalities follow their bound's trait predicate.
                written.sort_by_key(|p| (self.out.traits.is_equality(p.tref.def), p.file, p.node));
                let traits = &self.out.traits;
                let lifetimes = traits
                    .of_def
                    .get(&trait_def)
                    .map_or(0, |&t| traits.decls[t as usize].lifetimes);
                let regions: Vec<u32> = (0..lifetimes).map(|i| Region::bound(0, i).raw()).collect();
                let terms: Vec<TyId> = self.params_of(trait_def).iter().map(|p| p.term).collect();
                let identity = TraitRef {
                    def: trait_def,
                    args: self.out.types.intern_list(&regions),
                    targs: self.out.types.intern_list(&terms),
                };
                let mut out: Vec<TraitRef> = written.iter().map(|p| p.tref).collect();
                out.push(identity);
                Some(self.close_supers(out).into())
            }
        };
        // Before the traits are checked (an early evaluation's use) its
        // predicates are unknown: not a final answer.
        if self.out.traits.pred_range.contains_key(&trait_def) {
            self.member_preds.insert(trait_def, found.clone());
        }
        found
    }
}

/// The trait application projection `t` is a member of.
fn application(types: &Types, t: TyId) -> Option<(u32, List, List)> {
    match types.kind(t) {
        TyKind::Projection {
            owner, args, targs, ..
        } => Some((owner, args, targs)),
        _ => None,
    }
}
