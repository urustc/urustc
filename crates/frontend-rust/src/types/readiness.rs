//! Readiness of trait impls for early evaluation (PA20).
//!
//! A const argument, or a constant initializer it reads, is evaluated
//! while headers and signatures are lowered (PA18), before
//! [`Cx::check_trait_impls`] indexes the impls. A trait goal such an
//! evaluation selects makes its trait ready first: every impl of the
//! trait its `Self` head may select has its header declared, its
//! predicates lowered, its constants mapped and its index entries, in
//! definition order (a header whose written `Self` names another
//! aggregate waits for a goal of that head). The later impl
//! check reuses them and checks the rest (members, overlap, constant
//! types) in the usual order, so an unused invalid impl still reports
//! there.
//!
//! An impl header whose lowering re-enters itself through such a demand
//! is a cycle (`inherent-headers/cyclic-header`).
//!
//! Nominal readiness: an early evaluation declares every aggregate but
//! elaborates only the field and constructor types its expressions read
//! (a field, a literal, a constructor or a pattern), each aggregate once
//! (`value-readiness`); the others keep their place after every item
//! type. Re-entering an aggregate's fields while they are elaborated is
//! a cycle at the aggregate (`v3-actual-referent-cycle`). A value it
//! reads (a constant, or an elaborated aggregate's concrete field) has
//! its by-value storage elaborated too ([`Cx::ready_storage`]), so a
//! field type that reads a value holding its own aggregate is that cycle
//! (rustc's layout cycle).

use super::ty::{Region, Subst, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{FxMap, Ns};
use crate::syntax::ItemKind;

/// A step of [`Cx::ready_initializer`]: walk an initializer node, or
/// lower a readied constant's declared type.
enum InitTask {
    Walk(u32, crate::syntax::NodeId),
    Type(u32),
}

pub const HEADER_CYCLE: &str = "cycle in implementation header dependencies";
const FIELD_CYCLE: &str = "cycle in nominal field dependencies";

/// A partly ready trait's impls not yet ready, by the head of their
/// `Self` type, and those whose `Self` has none (a parameter or a
/// projection), each in definition order.
#[derive(Default)]
struct Pending {
    by_head: FxMap<u64, Vec<u32>>,
    any: Vec<u32>,
    left: usize,
    /// The impls listed (pending or taken): a deferred header declared
    /// later is not listed twice.
    listed: FxMap<u32, ()>,
}

impl Pending {
    fn add(&mut self, types: &super::ty::Types, impls: &[super::traits::ImplDecl], at: u32) {
        let s = types.list(impls[at as usize].tref.targs)[0];
        self.add_head(at, super::traits::head_key(types, s));
    }

    fn add_head(&mut self, at: u32, head: Option<u64>) {
        if self.listed.insert(at, ()).is_some() {
            return;
        }
        match head {
            Some(k) => self.by_head.entry(k).or_default().push(at),
            None => self.any.push(at),
        }
        self.left += 1;
    }

    /// The impls a goal with `Self` head `head` (`None`: any) may select,
    /// in definition order, no longer pending.
    fn take(&mut self, head: Option<u64>) -> Vec<u32> {
        let mut todo = std::mem::take(&mut self.any);
        match head {
            Some(k) => todo.extend(self.by_head.remove(&k).unwrap_or_default()),
            None => todo.extend(self.by_head.drain().flat_map(|(_, v)| v)),
        }
        todo.sort_unstable();
        self.left -= todo.len();
        todo
    }
}

/// The crate's inherent impls (places in `InherentImpls::impls`) by the
/// aggregate their targets name, each list in definition order.
struct InherentOwners {
    of: FxMap<u32, Vec<u32>>,
    /// Those whose target names none itself (an alias, a primitive or an
    /// object), which any lookup may need.
    other: Vec<u32>,
    /// Whether the others are declared.
    other_done: bool,
}

#[derive(Default)]
pub struct Readiness {
    /// Whether the impl check has begun (every impl is indexed there).
    pub indexed: bool,
    /// Whether a semantic signature normalizes (impls are made ready on
    /// demand as for an early evaluation).
    pub signature: bool,
    /// The trait impls by the trait their header names, in definition
    /// order, indexed once on first demand.
    by_trait: Option<FxMap<u32, Vec<u32>>>,
    /// Traits whose impls are ready.
    traits: FxMap<u32, ()>,
    /// Traits some of whose impls are ready (for goals of some `Self`
    /// heads): the others ([`Cx::ready_trait_for`]).
    partial: FxMap<u32, Pending>,
    /// Trait impls made ready early: their predicate range is lowered
    /// and their index entries exist.
    pub impls: FxMap<u32, ()>,
    /// Those impls in the order they became ready (the semantic view
    /// lists them first, [`Cx::collect_semantics`]).
    pub order: Vec<u32>,
    /// The trait impl whose header was being declared (outermost) when
    /// an impl in [`Readiness::order`] became ready: the reference
    /// validates impls in definition order, each after the impls its
    /// header's evaluations made ready, nested headers' included, in the
    /// order they became ready (`header-readiness/trait-after`,
    /// `dependent-outputs/conditional-definition-subject`); an
    /// evaluation elsewhere (a signature's, a field's) moves none
    /// (`loop115/s*`, `v*`).
    pub order_under: FxMap<u32, u32>,
    /// The trait impls (indices) whose headers are being declared,
    /// outermost first.
    header_stack: Vec<u32>,
    /// Impl headers being declared (by their `Self` definition).
    declaring: FxMap<u32, ()>,
    /// The inherent impls by the owner their targets name, indexed on
    /// the first early lookup ([`Cx::ready_inherent`]).
    inherent: Option<InherentOwners>,
    /// The owners whose inherent impls are declared.
    owners: FxMap<u32, ()>,
    /// The aggregate an early inherent member path's prefix names: its
    /// inherent impls are declared once the prefix's arguments are
    /// lowered ([`Cx::alias_prefix`]).
    pub prefix_owner: Option<u32>,
    /// Aggregates whose fields are being elaborated on demand.
    fields_open: FxMap<u32, ()>,
    /// Impl associated type definitions being elaborated.
    pub definitions_open: FxMap<u32, ()>,
    /// Free functions whose signatures are being elaborated on demand.
    functions_open: FxMap<u32, ()>,
    /// Free constants and statics an early read readied, by whether
    /// their initializers were walked ([`Cx::ready_initializer`]).
    initializers: FxMap<u32, bool>,
    /// The reading bodies (by root node key) whose closures were counted
    /// ([`Cx::count_reads`]), and the reads still to come of each unready
    /// constant they read.
    counted: FxMap<u64, ()>,
    reads: FxMap<u32, u32>,
    /// The semantic view's field types of the aggregates elaborated on
    /// demand ([`Cx::intern_fields_reversed`]), for their declaration
    /// goals.
    pub early_fields: FxMap<u32, Option<Vec<super::ty::TyId>>>,
    /// The semantic view's impl member bound views (impl, declaration,
    /// definition), by trait with lifetimes, interned at the trait's
    /// first contract instantiation ([`Cx::member_bound_views`]).
    pub deferred_members: FxMap<u32, Vec<(u32, u32, u32)>>,
    /// The semantic view's table extent before the method contracts of an
    /// impl, by its definitions listed there once checked
    /// ([`Cx::definition_equalities`]).
    pub bound_extents: FxMap<u32, u32>,
    /// The types whose storage an early evaluation elaborated, by
    /// whether it instantiated projection fields ([`Cx::ready_storage`]).
    storage: FxMap<(TyId, bool), ()>,
    /// While a const argument's body is typed, the constant types whose
    /// storage its readied impls elaborate, for after its writeback
    /// ([`Cx::ready_const_storage`]).
    pub storage_deferred: Option<Vec<TyId>>,
    /// While an early body is typed (a const argument's, a dependency's
    /// initializer), the concrete field types whose instantiated storage
    /// its aggregates' first reads elaborate, for after its writeback
    /// ([`Cx::ready_fields`]).
    pub fields_deferred: Option<Vec<TyId>>,
    /// The constant types a dry storage walk readied the projection
    /// traits of ([`Cx::walk_storage`]): each is walked dry once (one walk
    /// per impl listed was quadratic in impls and the type's size).
    storage_dry: FxMap<TyId, ()>,
    /// The types whose declared structure [`Cx::elaborate_storage`]
    /// walked to the end: walking them again elaborates nothing (one walk
    /// per aggregate read was quadratic: an impl constant with N struct
    /// literals sharing a field type, ninth audit).
    structure_done: FxMap<TyId, ()>,
    /// The same for the walks that also descend into type arguments
    /// ([`Cx::ready_const_type`]).
    structure_args_done: FxMap<TyId, ()>,
    /// The trait impl headers declared on demand, in order (the semantic
    /// view's selection that declares its own impl is a quantified proof,
    /// [`super::body::Body::select_goal`]).
    pub declared_log: Vec<u32>,
    /// The trait impls' associated type definitions elaborated, in order
    /// (the semantic view's trait constant type proof that elaborates
    /// its impl's is quantified, [`super::body::Body::const_use_proofs`]).
    pub elaborated_log: Vec<u32>,
    /// Set for the next [`Cx::ready_trait_for`] alone (a trait constant's
    /// type proof, [`super::body::Body::const_use_proofs`]): its impls'
    /// associated type definitions are mapped, not elaborated; the proof
    /// elaborates the one it selects after its impl's header, the others
    /// wait for their definition order or a later demand.
    pub lazy_definitions: bool,
    /// Set while an early evaluation compares an impl constant's type
    /// with its declaration ([`Cx::check_const_type`]): the projections
    /// it normalizes ready only the impls their `Self` heads may select.
    pub by_head: bool,
    /// The impls (to their traits) [`Readiness::lazy_definitions`]
    /// mapped, completed once one of their definitions elaborates
    /// ([`Cx::finish_lazy_impl`]).
    pub lazy_impls: FxMap<u32, u32>,
    /// Set while a type alias's declaration probe normalizes: every
    /// trait [`Cx::ready_projections`] readies maps its impls'
    /// definitions lazily ([`Readiness::lazy_definitions`]); the probe
    /// elaborates the one a selection takes (PA20 loop 126
    /// `unique-concrete-header`: no later `impl A for W<u8>`'s `fn(u8)`
    /// at `type P<T> = (W<T>, <W<T> as A>::Out)`; `l2`).
    pub lazy_probe: bool,
    /// Per trait, the impls a type alias's declaration probe left mapped
    /// lazily ([`Readiness::lazy_probe`]), in readiness order: the next
    /// demand outside a probe elaborates them as readiness would have
    /// ([`Cx::finish_probe_lazy`]; thirteenth audit `review128/b_f3*`: an
    /// unrelated `type F = <u16 as B>::Out` left `impl B for u8`'s
    /// definition unelaborated, so `fn f(x: <u8 as B>::Out)` kept its
    /// projection rigid).
    pub probe_lazy: FxMap<u32, Vec<u32>>,
}

impl Readiness {
    /// Whether every impl of trait `def` is ready.
    pub(super) fn trait_ready(&self, def: u32) -> bool {
        self.traits.contains_key(&def)
    }

    /// Marks aggregate `def`'s fields as being elaborated (`open`) or
    /// done; whether marking newly opened them.
    pub(super) fn open_fields(&mut self, def: u32, open: bool) -> bool {
        if open {
            self.fields_open.insert(def, ()).is_none()
        } else {
            self.fields_open.remove(&def).is_some()
        }
    }
}

impl Cx<'_> {
    /// Declares trait impl `self_def`'s header once; re-entering it while
    /// it is declared is a cycle at the impl.
    pub(super) fn declare_impl_header(&mut self, self_def: u32) -> TResult<()> {
        if self.impl_frames.contains_key(&self_def) {
            return Ok(());
        }
        if self.ready.declaring.insert(self_def, ()).is_some() {
            let (file, node, _) = self.item_of(self_def);
            return Err(self.error(file, node, HEADER_CYCLE));
        }
        let header = self.out.traits.impl_of.get(&self_def).copied();
        if let Some(at) = header {
            self.ready.header_stack.push(at);
        }
        let declared = self.trait_impl_header(self_def);
        if header.is_some() {
            self.ready.header_stack.pop();
        }
        self.ready.declaring.remove(&self_def);
        declared?;
        if self.semantics {
            self.ready.declared_log.push(self_def);
        }
        // Its trait was made ready while its header was declared.
        if let Some(&at) = self.out.traits.impl_of.get(&self_def) {
            let trait_def = self.out.traits.impls[at as usize].tref.def;
            if !self.ready.indexed && self.ready.traits.contains_key(&trait_def) {
                self.ready_impl(at, trait_def)?;
                self.map_assoc(at, trait_def, false)?;
                self.order_ready(at);
            } else if let Some(p) = self.ready.partial.get_mut(&trait_def) {
                p.add(&self.out.types, &self.out.traits.impls, at);
            }
        }
        Ok(())
    }

    /// Declares inherent impl `self_def`'s header once, with the trait
    /// impls' cycle rule.
    pub(super) fn declare_inherent_header(&mut self, self_def: u32) -> TResult<()> {
        if self.impl_frames.contains_key(&self_def) {
            let early = self.anon.depth > 0 && !self.ready.indexed;
            if !early && self.out.inherent.duplicates.remove(&self_def).is_some() {
                let (file, node, _) = self.item_of(self_def);
                return Err(self.error(file, node, super::inherent::DUPLICATE));
            }
            return Ok(());
        }
        if self.ready.declaring.insert(self_def, ()).is_some() {
            let (file, node, _) = self.item_of(self_def);
            return Err(self.error(file, node, HEADER_CYCLE));
        }
        let declared = self.inherent_header(self_def);
        self.ready.declaring.remove(&self_def);
        declared
    }

    /// Whether a member lookup must ready its inherent impls first: an
    /// evaluation before the impls are indexed.
    pub(super) fn early_lookup(&self) -> bool {
        self.anon.depth > 0 && !self.ready.indexed
    }

    /// Declares the inherent impls of `owner` (an aggregate, an object's
    /// principal or a [`super::inherent::primitive_owner`]), and those
    /// whose target does not name an aggregate itself, for a member
    /// lookup of an early evaluation, in definition order.
    pub(super) fn ready_inherent(&mut self, owner: u32) -> TResult<()> {
        if !self.early_lookup() || self.ready.owners.contains_key(&owner) {
            return Ok(());
        }
        if self.ready.inherent.is_none() {
            self.ready.inherent = Some(self.inherent_owners());
        }
        let index = self.ready.inherent.as_ref().expect("indexed above");
        let mut todo = index.of.get(&owner).cloned().unwrap_or_default();
        if !index.other_done {
            todo.extend(&index.other);
            todo.sort_unstable();
        }
        for at in todo {
            let self_def = self.out.inherent.impls[at as usize];
            if self.early_bounds.contains_key(&self_def) {
                continue;
            }
            self.declare_inherent_header(self_def)?;
            // Its predicates decide the lookup and the use.
            let (file, _, item) = self.item_of(self_def);
            let lifetimes = self.declared_lifetimes(file, &item);
            let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
            done?;
            if end > start {
                self.out.traits.pred_range.insert(self_def, (start, end));
            }
            self.early_bounds.insert(self_def, ());
        }
        self.ready.owners.insert(owner, ());
        if let Some(index) = &mut self.ready.inherent {
            index.other_done = true;
        }
        Ok(())
    }

    /// The crate's inherent impls by the owner their targets name.
    fn inherent_owners(&self) -> InherentOwners {
        let mut index = InherentOwners {
            of: FxMap::default(),
            other: Vec::new(),
            other_done: false,
        };
        for (at, &self_def) in self.out.inherent.impls.iter().enumerate() {
            let (file, _, item) = self.item_of(self_def);
            let ItemKind::Impl { ty: target, .. } = item.kind else {
                continue;
            };
            let aggregate = self.reference(file, target, Ns::Type).filter(|&def| {
                matches!(
                    self.k.defs[def as usize].kind,
                    crate::names::DefKind::Struct | crate::names::DefKind::Enum
                )
            });
            match aggregate {
                Some(def) => index.of.entry(def).or_default().push(at as u32),
                None => index.other.push(at as u32),
            }
        }
        index
    }

    /// Makes `trait_def`'s impls ready for a goal an early evaluation
    /// selects.
    pub(super) fn ready_trait(&mut self, trait_def: u32) -> TResult<()> {
        self.ready_trait_for(trait_def, None)
    }

    /// [`Cx::ready_trait`] for a goal whose `Self` type has head `head`:
    /// only the impls whose `Self` may have that head are made ready (the
    /// reference's relevant impls: probing `S::C` readies `impl A for S`,
    /// not `impl D for U`, `lookup-readiness/two-traits-one-compatible`);
    /// the trait is ready once all of them are.
    pub(super) fn ready_trait_for(&mut self, trait_def: u32, head: Option<u64>) -> TResult<()> {
        let lazy = std::mem::take(&mut self.ready.lazy_definitions);
        // A demand outside an alias probe completes what the probe left
        // lazy ([`Readiness::probe_lazy`]); a lazy demand keeps it lazy,
        // as its own readiness would have.
        let early = !self.ready.indexed && (self.anon.depth > 0 || self.ready.signature);
        if early && !self.ready.lazy_probe && self.ready.probe_lazy.contains_key(&trait_def) {
            match lazy {
                true => drop(self.ready.probe_lazy.remove(&trait_def)),
                false => self.finish_probe_lazy(trait_def, head)?,
            }
        }
        if self.ready.indexed
            || (self.anon.depth == 0 && !self.ready.signature)
            || self.ready.traits.contains_key(&trait_def)
        {
            return Ok(());
        }
        if !self.ready.partial.contains_key(&trait_def) {
            let Some(&t) = self.out.traits.of_def.get(&trait_def) else {
                return Ok(());
            };
            let self_def = self.out.traits.decls[t as usize].self_def;
            if self.source_trait(t) && !self.impl_frames.contains_key(&self_def) {
                self.trait_header(t as usize);
            }
            // An impl whose header is under declaration (its own const
            // argument selects another impl of the trait) joins once
            // declared ([`Cx::declare_impl_header`],
            // `same-trait-disjoint-subject`).
            let impls: Vec<u32> = self
                .impls_naming(trait_def)
                .into_iter()
                .filter(|&at| {
                    !self
                        .ready
                        .declaring
                        .contains_key(&self.out.traits.impls[at as usize].self_def)
                })
                .collect();
            // A header whose written `Self` names another aggregate is
            // declared once a goal of its head selects it (the
            // reference's impl headers do not evaluate their const
            // arguments: `impl A for T0<{<T1<1> as A>::C}>` is not
            // demanded while `T1`'s header evaluates `<T2<1> as A>::C`,
            // `same-trait-forward-chain`).
            let mut written = Vec::with_capacity(impls.len());
            for &at in &impls {
                let w = self.written_head(at);
                written.push(w);
                if head.is_none() || w.is_none_or(|w| Some(w) == head) {
                    let self_def = self.out.traits.impls[at as usize].self_def;
                    self.declare_impl_header(self_def)?;
                }
            }
            // A nested demand made the trait (partly) ready meanwhile.
            if self.ready.traits.contains_key(&trait_def) {
                return Ok(());
            }
            if !self.ready.partial.contains_key(&trait_def) {
                let mut pending = Pending::default();
                for (at, w) in impls.into_iter().zip(written) {
                    if self
                        .impl_frames
                        .contains_key(&self.out.traits.impls[at as usize].self_def)
                    {
                        pending.add(&self.out.types, &self.out.traits.impls, at);
                    } else {
                        pending.add_head(at, w);
                    }
                }
                self.ready.partial.insert(trait_def, pending);
            }
        }
        let Some(pending) = self.ready.partial.get_mut(&trait_def) else {
            return Ok(());
        };
        let mut todo = pending.take(head);
        // A deferred impl under declaration rejoins once declared.
        let (declaring, impls) = (&self.ready.declaring, &self.out.traits.impls);
        todo.retain(|&at| {
            let open = declaring.contains_key(&impls[at as usize].self_def);
            if open {
                pending.listed.remove(&at);
            }
            !open
        });
        for &at in &todo {
            let self_def = self.out.traits.impls[at as usize].self_def;
            self.declare_impl_header(self_def)?;
        }
        if self
            .ready
            .partial
            .get(&trait_def)
            .is_some_and(|p| p.left == 0)
        {
            self.ready.partial.remove(&trait_def);
            self.ready.traits.insert(trait_def, ());
        }
        todo.retain(|at| !self.ready.impls.contains_key(at));
        for &at in &todo {
            self.ready_impl(at, trait_def)?;
        }
        // The impls' associated type definitions, once every impl is
        // indexed (a definition's const argument may select one).
        // An impl is validated once its definitions are (the traits their
        // bounds ready come first, `projected-member-result-bound`).
        for &at in &todo {
            self.map_assoc(at, trait_def, lazy)?;
            if lazy {
                self.ready.lazy_impls.insert(at, trait_def);
                if self.ready.lazy_probe {
                    self.ready.probe_lazy.entry(trait_def).or_default().push(at);
                }
                continue;
            }
            self.ready_const_storage(at);
            self.order_ready(at);
        }
        Ok(())
    }

    /// Completes the readiness of trait impl `at` if a trait constant's
    /// type proof mapped it lazily ([`Readiness::lazy_impls`]), once a
    /// normalization elaborated its definition on demand: the definitions'
    /// bounds, its constants' storage, the impl listed (`dependent-
    /// outputs/projected-member-result-bound`: `impl P for usize` for
    /// `type Out: P` before `impl A for u8`; `generic-callable-early`:
    /// `impl P for u8`, which the goal readies first). One never
    /// elaborated early keeps its definition order.
    pub(super) fn finish_lazy_impl(&mut self, at: u32) -> TResult<()> {
        let Some(trait_def) = self.ready.lazy_impls.remove(&at) else {
            return Ok(());
        };
        let mapped = self.out.traits.impls[at as usize].assoc.clone();
        self.assoc_bound_traits(trait_def, &mapped)?;
        self.ready_const_storage(at);
        self.order_ready(at);
        Ok(())
    }

    /// Elaborates the storage of type `ty` an early evaluation reads (a
    /// constant's value, or an elaborated aggregate's field): the fields
    /// of each aggregate it holds by value, transitively, instantiated
    /// (`initializer-finite-early`: `V`'s field `X<3>` elaborates `X`'s
    /// `[u8; N]` and interns `[u8; 3]` before `X`'s constructor). A field
    /// naming a projection stays declared (`storage-unused-projection`:
    /// reading `<u8 as A>::C: W<u8>` interns `W`'s `<T as P>::Out`, not
    /// `<u8 as P>::Out`) unless `project`, which instantiates it and
    /// readies its traits (an impl's constants when the impl is listed,
    /// [`Cx::ready_const_storage`]). An aggregate whose fields read the
    /// value being formed is a field cycle, as rustc's layout cycle (E0391
    /// for `const K: (Option<S>, usize)` with `struct S { a: X<{ K.1 }>
    /// }`). Each type is walked once per mode, recorded once its walk
    /// completes (a re-entered walk meets the open aggregate).
    pub(super) fn ready_storage(&mut self, root: TyId, project: bool) -> TResult<()> {
        self.walk_storage(root, project, false)
    }

    /// [`Cx::ready_storage`]; a `dry` projecting walk readies the traits
    /// of the projection fields from their declared types without
    /// instantiating them (nor recording the walk), as an impl listed
    /// while a const argument is typed does
    /// ([`Readiness::storage_deferred`]).
    fn walk_storage(&mut self, root: TyId, project: bool, dry: bool) -> TResult<()> {
        if self.ready.indexed
            || self.anon.depth == 0
            || self.ready.storage.contains_key(&(root, project))
        {
            return Ok(());
        }
        if dry && self.ready.storage_dry.contains_key(&root) {
            return Ok(());
        }
        let mut stack = vec![root];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        // Bounded work per walk (an instance that grows without end is
        // the field check's error).
        let mut budget = 4096u32;
        while let Some(ty) = stack.pop() {
            if budget == 0
                || seen.insert(ty, ()).is_some()
                || self.ready.storage.contains_key(&(ty, project))
            {
                continue;
            }
            budget -= 1;
            match self.out.types.kind(ty) {
                TyKind::Adt { def, targs, args } => {
                    // The walk itself continues into its fields.
                    self.elaborate_fields(def)?;
                    let types: Vec<TyId> = self.out.types.list(targs).to_vec();
                    let regions: Vec<Region> = self
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    for f in self.field_types(def) {
                        if !project && self.out.types.has_projections(f) {
                            continue;
                        }
                        let regions = (!regions.is_empty()).then_some(&regions[..]);
                        if dry && self.out.types.has_projections(f) {
                            // Its traits only: the instance is scratch.
                            let mark = self.out.types.mark();
                            let field = self.out.types.subst(
                                f,
                                Subst {
                                    regions,
                                    types: &types,
                                },
                            );
                            let owners = self.projection_owners(field);
                            self.out.types.rollback(mark);
                            for owner in owners {
                                let _ = self.ready_trait(owner);
                            }
                            continue;
                        }
                        let field = self.out.types.subst(
                            f,
                            Subst {
                                regions,
                                types: &types,
                            },
                        );
                        if project {
                            self.ready_projections(field);
                        }
                        stack.push(field);
                    }
                }
                TyKind::Tuple(items) => stack.extend_from_slice(self.out.types.list(items)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                _ => {}
            }
        }
        if dry {
            self.ready.storage_dry.insert(root, ());
            return Ok(());
        }
        for ty in seen.into_keys() {
            self.ready.storage.insert((ty, project), ());
        }
        Ok(())
    }

    /// Readies the traits of the projections in the storage of trait
    /// impl `at`'s constants, by their declared types, before an early
    /// evaluation lists it (`v2-nested-projected-field`: `impl A for u8`
    /// with `const C: W<u8>` lists `impl P for u8` first, for `W`'s
    /// field `<T as P>::Out`). A type not lowered yet is left to the
    /// constant's own check.
    fn ready_const_storage(&mut self, at: u32) {
        if self.ready.indexed || self.anon.depth == 0 {
            return;
        }
        let consts = self.out.traits.impls[at as usize].consts.clone();
        for (declared, _) in consts {
            let ty = self.out.def_ty[declared as usize];
            if ty == crate::names::NONE {
                continue;
            }
            if let Some(deferred) = &mut self.ready.storage_deferred {
                deferred.push(ty);
                let _ = self.walk_storage(ty, true, true);
            } else {
                let _ = self.ready_storage(ty, true);
            }
        }
    }

    /// Lists readied impl `at` among those an early evaluation made
    /// ready, validated first; one a declaration's normalization made
    /// ready (a signature's, a constant's type) keeps its definition
    /// order (`loop105/n1`, `n2`, `n5`: `impl A for S`'s `fn c() ->
    /// Self::Out` after `impl P for u8`).
    fn order_ready(&mut self, at: u32) {
        if self.anon.depth > 0 {
            self.ready.order.push(at);
            if let Some(&header) = self.ready.header_stack.first() {
                self.ready.order_under.insert(at, header);
            }
        }
    }

    /// Makes trait impl `at` of `trait_def` ready: its predicates,
    /// constants, settled header and index entries.
    pub(super) fn ready_impl(&mut self, at: u32, trait_def: u32) -> TResult<()> {
        if self.ready.impls.contains_key(&at) {
            return Ok(());
        }
        let self_def = self.out.traits.impls[at as usize].self_def;
        let (file, _, item) = self.item_of(self_def);
        let lifetimes = self.impl_frames[&self_def].lifetimes.clone();
        let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
        done?;
        self.out.traits.pred_range.insert(self_def, (start, end));
        // So are its built-in where-clauses on composite subjects (`where
        // (T, u8): Copy`, `where T::Out: Copy`): its selection requires
        // them.
        self.impl_assumptions(self_def, true)?;
        // The traits its concrete predicates name (`where S: B`) are
        // ready before it, a parameter's (`T: P`) only once a use
        // proves it (the reference's readied order,
        // `impl-other-bound`, `generic-bound-forward`).
        let named: Vec<u32> = (start..end)
            .map(|i| self.out.traits.preds[i as usize].tref)
            .filter(|r| r.def != trait_def && self.out.traits.of_def.contains_key(&r.def))
            .filter(|r| {
                !self
                    .out
                    .types
                    .list(r.targs)
                    .iter()
                    .any(|&t| self.out.types.has_params(t))
            })
            .map(|r| r.def)
            .collect();
        for d in named {
            self.ready_trait(d)?;
        }
        self.map_consts(at, trait_def)?;
        self.settle_header(at, true)?;
        self.index_impl(at, trait_def);
        self.ready.impls.insert(at, ());
        Ok(())
    }
}

impl Cx<'_> {
    /// The head of trait impl `at`'s `Self` type when it is written as a
    /// path to an aggregate or a primitive (known before its header is
    /// declared: PA20 loop 111, `interleaved-trait-lookup`'s `X::<3>::C`
    /// probes `Q` for `X<3>` without declaring `impl Q for u16`, whose
    /// first demand is the later `<u16 as Q<'static>>::C`).
    fn written_head(&self, at: u32) -> Option<u64> {
        let self_def = self.out.traits.impls[at as usize].self_def;
        let (file, _, item) = self.item_of(self_def);
        let ItemKind::Impl { ty: target, .. } = item.kind else {
            return None;
        };
        let def = self.reference(file, target, Ns::Type)?;
        match self.k.defs[def as usize].kind {
            crate::names::DefKind::Struct | crate::names::DefKind::Enum => {
                Some(super::traits::adt_head(def))
            }
            crate::names::DefKind::Primitive => {
                super::traits::head_key(&self.out.types, self.out.def_ty[def as usize])
            }
            _ => None,
        }
    }

    /// Whether readying `trait_def` now declares no impl header (each
    /// impl naming it is declared or under declaration): an opportunistic
    /// readiness ([`Cx::map_assoc`]'s bound traits) must not start an
    /// evaluation that may need an impl still being declared.
    pub(super) fn headers_declared(&mut self, trait_def: u32) -> bool {
        if self.ready.traits.contains_key(&trait_def) || self.ready.partial.contains_key(&trait_def)
        {
            return true;
        }
        self.impls_naming(trait_def).into_iter().all(|at| {
            let s = self.out.traits.impls[at as usize].self_def;
            self.impl_frames.contains_key(&s) || self.ready.declaring.contains_key(&s)
        })
    }

    /// The trait impls whose header names `trait_def`, in definition
    /// order (one scan of every impl serves every trait).
    pub(super) fn impls_naming(&mut self, trait_def: u32) -> Vec<u32> {
        if self.ready.by_trait.is_none() {
            let mut by_trait: FxMap<u32, Vec<u32>> = FxMap::default();
            for at in 0..self.out.traits.impls.len() as u32 {
                let self_def = self.out.traits.impls[at as usize].self_def;
                if self.k.defs[self_def as usize].file == crate::names::NONE {
                    continue;
                }
                let (file, _, item) = self.item_of(self_def);
                if let ItemKind::Impl {
                    trait_path: Some(path),
                    ..
                } = item.kind
                    && let Some(t) = self.reference(file, path, Ns::Type)
                {
                    by_trait.entry(t).or_default().push(at);
                }
            }
            self.ready.by_trait = Some(by_trait);
        }
        self.ready
            .by_trait
            .as_ref()
            .and_then(|m| m.get(&trait_def))
            .cloned()
            .unwrap_or_default()
    }

    /// Elaborates aggregate `def`'s field types on demand, once, and in an
    /// early evaluation its concrete fields' storage
    /// ([`Cx::ready_storage`]).
    ///
    /// In an early body the walk's instantiated types wait for the body's
    /// writeback, as the reference lays the value out when it evaluates
    /// it: its declared field types are elaborated at the read
    /// (`formation-paid-early`: `*<S<'static> as A<'static>>::C.n` with
    /// `V`'s field `X<3>` elaborates `X`'s `[u8; N]` at the field, and
    /// interns `[u8; 3]` after the argument's selection `S<'1>`).
    pub(super) fn ready_fields(&mut self, def: u32) -> TResult<()> {
        if !self.elaborate_fields(def)? || self.ready.indexed || self.anon.depth == 0 {
            return Ok(());
        }
        for f in self.field_types(def) {
            let types = &self.out.types;
            if types.has_params(f) || types.has_projections(f) {
                continue;
            }
            match &mut self.ready.fields_deferred {
                Some(deferred) => {
                    deferred.push(f);
                    self.elaborate_storage(f, false)?;
                }
                None => self.ready_storage(f, false)?,
            }
        }
        Ok(())
    }

    /// Whether an early evaluation meets `ty`, a type with constant
    /// arguments, in a body before the value's declared type formed it
    /// ([`Cx::ready_const_type`]): behind a reference (`C: &'a V<'a>`,
    /// whose `V` has the field `X<3>`) or a projection.
    pub(super) fn unformed(&self, ty: TyId) -> bool {
        let TyKind::Adt { targs, .. } = self.out.types.kind(ty) else {
            return false;
        };
        let constant = |&a: &TyId| matches!(self.out.types.kind(a), TyKind::ConstValue { .. });
        !self.ready.indexed
            && self.anon.depth > 0
            && !self.ready.structure_args_done.contains_key(&ty)
            && self.out.types.list(targs).iter().any(constant)
    }

    /// The semantic view of an early body's use of trait constant
    /// `def`: the aggregates its declared type holds have their declared
    /// fields elaborated before the use instantiates it
    /// (`member-lifetimes/covariant-result`: `V`'s `&'a u8`, then
    /// `V<'static>` for `C: V<'a>` at `A<'static>`).
    pub(super) fn ready_const_type(&mut self, def: u32) -> TResult<()> {
        let ty = self.out.def_ty[def as usize];
        if !self.semantics || self.ready.indexed || self.anon.depth == 0 || ty == crate::names::NONE
        {
            return Ok(());
        }
        match self.out.traits.member_of.contains_key(&def) {
            true => self.elaborate_storage(ty, true),
            false => Ok(()),
        }
    }

    /// The field types of the aggregates `root` holds by value through
    /// its declared (uninstantiated) fields, elaborated in the order
    /// [`Cx::walk_storage`] meets them, without instantiating any. With
    /// `args`, an aggregate's type arguments are walked too: a trait
    /// constant's `Outer { w: W<Inner> }` elaborates `Inner`'s fields at
    /// the use, whose errors the reference reports before the rest of the
    /// early body's (`audit/review117/early_*`).
    fn elaborate_storage(&mut self, root: TyId, args: bool) -> TResult<()> {
        let mut stack = vec![root];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut budget = 4096u32;
        let mut cut = false;
        while let Some(ty) = stack.pop() {
            let done = match args {
                true => &self.ready.structure_args_done,
                false => &self.ready.structure_done,
            };
            if seen.contains_key(&ty)
                || done.contains_key(&ty)
                || self.ready.storage.contains_key(&(ty, false))
            {
                continue;
            }
            if budget == 0 {
                cut = true;
                continue;
            }
            seen.insert(ty, ());
            budget -= 1;
            match self.out.types.kind(ty) {
                TyKind::Adt { def, targs, .. } => {
                    self.elaborate_fields(def)?;
                    for f in self.field_types(def) {
                        if !self.out.types.has_projections(f) {
                            stack.push(f);
                        }
                    }
                    if args {
                        stack.extend_from_slice(self.out.types.list(targs));
                    }
                }
                TyKind::Tuple(items) => stack.extend_from_slice(self.out.types.list(items)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                _ => {}
            }
        }
        // A walk the budget cut may be resumed by a later root.
        if !cut {
            match args {
                true => self.ready.structure_args_done.extend(seen),
                false => self.ready.structure_done.extend(seen),
            }
        }
        Ok(())
    }

    /// Instantiates the storage of the field types an early body's reads
    /// deferred ([`Readiness::fields_deferred`]), after its writeback.
    pub(super) fn ready_deferred_fields(&mut self, deferred: Vec<TyId>) -> TResult<()> {
        for f in deferred {
            self.ready_storage(f, false)?;
        }
        Ok(())
    }

    /// Elaborates aggregate `def`'s field types once; whether this call
    /// did. Re-entering them while they lower is a field cycle.
    pub(super) fn elaborate_fields(&mut self, def: u32) -> TResult<bool> {
        if self.ready.fields_open.contains_key(&def) {
            let d = self.k.defs[def as usize];
            return Err(self.error(
                d.file,
                crate::syntax::NodeId::from_index(d.node),
                FIELD_CYCLE,
            ));
        }
        if !self.pending_fields.contains_key(&def) {
            return Ok(false);
        }
        self.ready.fields_open.insert(def, ());
        if self.semantics {
            let fields = self.intern_fields_reversed(def);
            self.ready.early_fields.insert(def, fields);
        }
        let done = self.adt_fields(def);
        self.ready.fields_open.remove(&def);
        done.map(|()| true)
    }

    /// Elaborates the fields of the aggregate of variant `variant` on
    /// demand.
    pub(super) fn ready_variant(&mut self, variant: u32) -> TResult<()> {
        let adt = self.out.records.variants[variant as usize].adt;
        match self.out.types.kind(self.out.records.adts[adt as usize].ty) {
            super::ty::TyKind::Adt { def, .. } => self.ready_fields(def),
            _ => Ok(()),
        }
    }

    /// The type of constructor or variant `def`, elaborated on demand
    /// with its aggregate's fields.
    pub(super) fn ready_constructor(&mut self, def: u32) -> TResult<()> {
        if self.out.def_ty[def as usize] != crate::names::NONE {
            return Ok(());
        }
        let Some(&variant) = self.out.records.variant_of.get(&def) else {
            return Ok(());
        };
        self.ready_variant(variant)?;
        self.constructor_type(def)
    }

    /// The signature of free function or inherent member `def`,
    /// elaborated on demand when an early evaluation types an initializer
    /// naming it (a constant holding `value` before `value`'s
    /// declaration, `definition-readiness/callable-initializer`). Trait
    /// members keep their owners' order. A re-entered signature is a
    /// cycle through the constant its signature reads (`fn value() ->
    /// X<{ C }>` with `const C: usize = (value, 3).1`; rustc E0391),
    /// reported at the function as the reference does.
    pub(super) fn ready_function(&mut self, def: u32) -> TResult<()> {
        let inherent = self.out.inherent.members.get(&def).copied();
        let free = !self.drops.members.contains_key(&def)
            && inherent.is_none()
            && !self.out.traits.member_of.contains_key(&def)
            && !self.out.traits.impl_member.contains_key(&def);
        if self.out.def_ty[def as usize] != crate::names::NONE || !free && inherent.is_none() {
            return Ok(());
        }
        if self.ready.functions_open.contains_key(&def) {
            let (file, node, _) = self.item_of(def);
            return Err(self.error(file, node, super::elab::CYCLE));
        }
        self.ready.functions_open.insert(def, ());
        let ready = match inherent {
            // An inherent member (PA32 `S.f()`, `u8::BITS.ilog2()` read
            // by a signature), its impl's header first; the main loop
            // then skips it.
            Some(self_def) => self
                .declare_inherent_header(self_def)
                .and_then(|()| self.inherent_member(def)),
            None => self
                .declare_item_params(def)
                .and_then(|()| self.early_fn_bounds(def))
                .and_then(|()| self.function_signature(def)),
        };
        self.ready.functions_open.remove(&def);
        ready
    }

    /// Readies what the initializer of free constant or static `def`
    /// names before an early evaluation that reads it (in the body rooted
    /// at `root`) lowers its declared type: in source order,
    /// constructors' and free functions' types, struct literals' fields,
    /// and an unready named constant the same way followed by its own
    /// declared type (the reference types an initializer before its
    /// item's type, `value-readiness/v3-ordinary-reference-constant`,
    /// `definition-readiness/callable-initializer`). A constant the
    /// reader's closure reads more than once gets its declared type at
    /// its first read and its initializer at its last
    /// ([`Cx::count_reads`]). Iterative; each initializer once.
    pub(super) fn ready_initializer(
        &mut self,
        def: u32,
        file: u32,
        root: crate::syntax::NodeId,
    ) -> TResult<()> {
        self.count_reads(file, root);
        let mut tasks: Vec<InitTask> = Vec::new();
        self.read_initializer(def, &mut tasks)?;
        self.walk_initializer(tasks)
    }

    /// Readies what the initializer of impl constant `def` names the
    /// same way, the free constants it names included, as an early
    /// evaluation checks it: `formation-paid-early`'s `&V { n: &3, pad:
    /// X([0; 3]) }` lists `X`'s constructor before `V<'1>`
    /// (`loop112/storage_s3`); a function a named constant calls reports
    /// its signature's error first (ninth audit, `review113/implinit_r1`).
    pub(super) fn ready_impl_initializer(&mut self, def: u32) -> TResult<()> {
        if self.const_owner(def).is_none() {
            return Ok(());
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Const {
            value: Some(value), ..
        } = item.kind
        else {
            return Ok(());
        };
        self.walk_initializer(vec![InitTask::Walk(file, value)])
    }

    /// [`Cx::ready_initializer`]'s walk of `tasks`.
    fn walk_initializer(&mut self, mut tasks: Vec<InitTask>) -> TResult<()> {
        use crate::names::{DefKind, walk};
        use crate::syntax::Kind;
        let k = self.k;
        let mut children = Vec::new();
        while let Some(task) = tasks.pop() {
            let (file, node) = match task {
                InitTask::Type(c) => {
                    self.ensure_item_type(c)?;
                    continue;
                }
                InitTask::Walk(file, node) => (file, node),
            };
            let ast = &k.files[file as usize].ast;
            children.clear();
            walk::children(ast, node, &mut children);
            match ast.node(node).kind {
                // A literal's aggregate fields, not its path's constructor.
                Kind::Struct { path, .. } => {
                    tasks.extend(
                        children
                            .iter()
                            .rev()
                            .filter(|&&c| c != path)
                            .map(|&c| InitTask::Walk(file, c)),
                    );
                    let literal = self.reference(file, path, Ns::Type);
                    if let Some(&variant) =
                        literal.and_then(|d| self.out.records.variant_of.get(&d))
                    {
                        self.ready_variant(variant)?;
                    }
                    continue;
                }
                Kind::Name | Kind::Path { .. } => {}
                _ => {
                    tasks.extend(children.iter().rev().map(|&c| InitTask::Walk(file, c)));
                    continue;
                }
            }
            tasks.extend(children.iter().rev().map(|&c| InitTask::Walk(file, c)));
            let Some(named) = self.reference(file, node, Ns::Value) else {
                continue;
            };
            match k.defs[named as usize].kind {
                DefKind::Constructor | DefKind::Variant => self.ready_constructor(named)?,
                DefKind::Function if self.out.def_ty[named as usize] == crate::names::NONE => {
                    self.ready_function(named)?
                }
                DefKind::Const | DefKind::Static => self.read_initializer(named, &mut tasks)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// One read of free constant or static `def` by an early evaluation
    /// ([`Cx::ready_initializer`]): with reads to come, its declared type
    /// (once); at its last read, its initializer walk, then its declared
    /// type if still unready.
    fn read_initializer(&mut self, def: u32, tasks: &mut Vec<InitTask>) -> TResult<()> {
        if !self.initializer_unready(def) || self.const_owner(def).is_some() {
            return Ok(());
        }
        let (file, _, item) = self.item_of(def);
        let (ItemKind::Const {
            value: Some(value), ..
        }
        | ItemKind::Static {
            value: Some(value), ..
        }) = item.kind
        else {
            return Ok(());
        };
        let remaining = self.ready.reads.get_mut(&def).map_or(0, |n| {
            *n = n.saturating_sub(1);
            *n
        });
        if remaining > 0 {
            self.ready.initializers.insert(def, false);
            return self.ensure_item_type(def);
        }
        self.ready.initializers.insert(def, true);
        tasks.push(InitTask::Type(def));
        tasks.push(InitTask::Walk(file, value));
        Ok(())
    }

    /// Whether an early read of constant `def` still readies its
    /// initializer: unready, or typed at an earlier of several reads
    /// ([`Cx::ready_initializer`]).
    pub(super) fn initializer_unready(&self, def: u32) -> bool {
        match self.ready.initializers.get(&def) {
            Some(&walked) => !walked,
            None => self.out.def_ty[def as usize] == crate::names::NONE,
        }
    }

    /// Counts, once per reading body rooted at `root`, the reads of the
    /// unready free constants and statics in its closure: the body's
    /// reads and those of each unready constant's initializer it reaches,
    /// each initializer scanned once (`ready.reads`, counted down by
    /// [`Cx::read_initializer`]).
    fn count_reads(&mut self, file: u32, root: crate::syntax::NodeId) {
        use crate::names::{DefKind, walk};
        use crate::syntax::Kind;
        if self
            .ready
            .counted
            .insert(crate::names::node_key(file, root.index()), ())
            .is_some()
        {
            return;
        }
        let k = self.k;
        let mut scanned: FxMap<u32, ()> = FxMap::default();
        let mut stack = vec![(file, root)];
        let mut children = Vec::new();
        while let Some((file, node)) = stack.pop() {
            let ast = &k.files[file as usize].ast;
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev().map(|&c| (file, c)));
            if !matches!(ast.node(node).kind, Kind::Name | Kind::Path { .. }) {
                continue;
            }
            let Some(named) = self.reference(file, node, Ns::Value) else {
                continue;
            };
            if !matches!(
                k.defs[named as usize].kind,
                DefKind::Const | DefKind::Static
            ) || !self.initializer_unready(named)
                || self.const_owner(named).is_some()
            {
                continue;
            }
            *self.ready.reads.entry(named).or_insert(0) += 1;
            if scanned.insert(named, ()).is_some() || self.ready.initializers.contains_key(&named) {
                continue;
            }
            let (file, _, item) = self.item_of(named);
            if let ItemKind::Const {
                value: Some(value), ..
            }
            | ItemKind::Static {
                value: Some(value), ..
            } = item.kind
            {
                stack.push((file, value));
            }
        }
    }

    /// Makes the traits of `ty`'s projections ready for an early
    /// evaluation that normalizes it (a field or constant type naming
    /// `<u8 as P>::Out`, `v2-nested-projected-field`). A failure is the
    /// impl check's to report.
    pub(super) fn ready_projections(&mut self, ty: super::ty::TyId) {
        if self.ready.indexed
            || (self.anon.depth == 0 && !self.ready.signature)
            || !self.out.types.has_projections(ty)
        {
            return;
        }
        let mut heads = Vec::new();
        for owner in self.projection_owners_with(ty, Some(&mut heads)) {
            // An early comparison readies only the impls whose `Self` may
            // have the head every projection of the trait shares
            // ([`Readiness::by_head`]; `loop114/paid2`: comparing `impl A
            // for S0`'s constant readies no `impl A for S1`; a
            // normalization readies them all, `dependent-outputs/
            // nested-projected-subject`).
            let mine: Vec<Option<u64>> =
                heads.iter().filter(|h| h.0 == owner).map(|h| h.1).collect();
            let head = match mine.first() {
                Some(&Some(h)) if self.ready.by_head && mine.iter().all(|&x| x == Some(h)) => {
                    Some(h)
                }
                _ => None,
            };
            if self.ready.lazy_probe {
                self.ready.lazy_definitions = true;
            }
            let _ = self.ready_trait_for(owner, head);
        }
    }

    /// Elaborates, in readiness order, the definitions of the impls of
    /// `trait_def` an alias declaration probe left mapped lazily
    /// ([`Readiness::probe_lazy`]), and completes those impls'
    /// readiness, as readiness outside a probe does
    /// ([`Cx::ready_trait_for`]).
    /// Only those whose `Self` may have head `head` complete, as
    /// readiness readies only those; the others wait for another demand.
    fn finish_probe_lazy(&mut self, trait_def: u32, head: Option<u64>) -> TResult<()> {
        let Some(impls) = self.ready.probe_lazy.remove(&trait_def) else {
            return Ok(());
        };
        let (now, later): (Vec<u32>, Vec<u32>) = match head {
            None => (impls, Vec::new()),
            Some(h) => impls
                .into_iter()
                .partition(|&at| self.written_head(at).is_none_or(|w| w == h)),
        };
        if !later.is_empty() {
            self.ready.probe_lazy.insert(trait_def, later);
        }
        for at in now {
            if !self.ready.lazy_impls.contains_key(&at) {
                continue;
            }
            let mapped = self.out.traits.impls[at as usize].assoc.clone();
            for (_, own) in mapped {
                if !self.ready.definitions_open.contains_key(&own) {
                    self.impl_assoc_def(own)?;
                }
            }
            self.finish_lazy_impl(at)?;
        }
        Ok(())
    }

    /// Maps on demand the definitions of the ready impls an early
    /// normalization of `ty`'s concrete projections may select whose
    /// trait is still mapping its impls in order
    /// (`dependent-outputs/nested-projected-subject`: `impl Identity for
    /// u16 { type Out = <u32 as Identity>::Out; }` normalizes through
    /// the later `impl Identity for u32`).
    pub(super) fn map_selected(&mut self, ty: super::ty::TyId) {
        use super::ty::TyKind;
        if self.ready.indexed
            || (self.anon.depth == 0 && !self.ready.signature)
            || !self.out.types.has_projections(ty)
        {
            return;
        }
        let mut stack = vec![ty];
        let mut todo: Vec<(u32, u32)> = Vec::new();
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_projections(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection { owner, targs, .. } => {
                    let items = types.list(targs);
                    if let Some(&s) = items.first()
                        && super::traits::head_key(types, s).is_some()
                    {
                        for at in self.out.traits.candidates(types, owner, s) {
                            if self.ready.impls.contains_key(&at)
                                && self.out.traits.impls[at as usize].assoc.is_empty()
                            {
                                todo.push((at, owner));
                            }
                        }
                    }
                    stack.extend_from_slice(items);
                }
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Adt { targs, .. } | TyKind::FnItem { targs, .. } => {
                    stack.extend_from_slice(types.list(targs))
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                _ => {}
            }
        }
        for (at, owner) in todo {
            if self.out.traits.impls[at as usize].assoc.is_empty() {
                let _ = self.map_assoc(at, owner, false);
            }
        }
    }

    /// The traits of `ty`'s projections, once each.
    pub(super) fn projection_owners(&self, ty: super::ty::TyId) -> Vec<u32> {
        self.projection_owners_with(ty, None)
    }

    /// [`Cx::projection_owners`], recording each projection's trait and
    /// `Self` head in `heads` when given.
    fn projection_owners_with(
        &self,
        ty: super::ty::TyId,
        mut heads: Option<&mut Vec<(u32, Option<u64>)>>,
    ) -> Vec<u32> {
        use super::ty::TyKind;
        let mut owners = Vec::new();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_projections(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection { owner, targs, .. } => {
                    // A projection on a parameter (or a rigid projection)
                    // is the environment's, readying no impl: an early
                    // evaluation readies the trait when the use
                    // instantiates it (`<u8 as A>::C: Self::Out`,
                    // `definition-readiness/v1-projected-reference`).
                    // A projection on a closed projection is closed
                    // (`<<u8 as A>::Out as B>::C` readies `B`): rigid
                    // only when its `Self` chain ends at a parameter.
                    let mut subject = types.list(targs).first().copied();
                    while let Some(s) = subject
                        && let TyKind::Projection { targs: inner, .. } = types.kind(s)
                    {
                        subject = types.list(inner).first().copied();
                    }
                    let on_param =
                        subject.is_some_and(|s| matches!(types.kind(s), TyKind::Param { .. }));
                    if !on_param {
                        owners.push(owner);
                        if let Some(heads) = heads.as_deref_mut() {
                            let own = types
                                .list(targs)
                                .first()
                                .and_then(|&s| super::traits::head_key(types, s));
                            heads.push((owner, own));
                        }
                    }
                    stack.extend_from_slice(types.list(targs));
                }
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Adt { targs, .. } | TyKind::FnItem { targs, .. } => {
                    stack.extend_from_slice(types.list(targs))
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push(elem)
                }
                TyKind::Pointer { pointee: inner, .. }
                | TyKind::Reference {
                    referent: inner, ..
                } => stack.push(inner),
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                _ => {}
            }
        }
        owners.sort_unstable();
        owners.dedup();
        owners
    }

    /// Settles trait impl `at`'s header when its application names
    /// closed projections (`impl A for <u16 as Identity>::Out`): each
    /// normalizes (in an early evaluation, its traits made ready first)
    /// and the application and `Self` become their normal forms, which
    /// selection matches (rustc normalizes impl headers:
    /// `dependent-outputs`). Whether it is settled; an early
    /// evaluation's unsettled header is an error at its projection.
    pub(super) fn settle_header(&mut self, at: u32, early: bool) -> TResult<bool> {
        let (self_def, tref) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref)
        };
        let targs: Vec<super::ty::TyId> = self.out.types.list(tref.targs).to_vec();
        let types = &self.out.types;
        if !targs.iter().any(|&t| types.has_projections(t)) {
            return Ok(true);
        }
        // A generic header settles once its projections select impls
        // whatever its parameters (core's `impl<T> FromResidual for
        // NeverShortCircuit<T>`, whose default `<Self as Try>::Residual`
        // is `NeverShortCircuitResidual`); a projection its parameters
        // decide stays rigid.
        let generic = targs.iter().any(|&t| types.has_params(t));
        if generic && early {
            return Ok(false);
        }
        if early {
            for &t in &targs {
                for owner in self.projection_owners(t) {
                    self.ready_trait(owner)?;
                }
            }
        }
        let before = std::mem::replace(&mut self.out.normalize_overflow, false);
        let recording = early && self.semantics;
        let outer = recording.then(|| self.out.selections.replace(Vec::new()));
        // A header keeps its lifetimes in the definitions it selects
        // (`<&'a [T; N] as IntoIterator>::IntoIter` is `Iter<'a, T>`); a
        // generic one readies nothing.
        let mut normal: Vec<super::ty::TyId> = Vec::with_capacity(targs.len());
        for &t in &targs {
            if !generic {
                let settled = self.normalize_in(t, None);
                if settled == t || !self.out.types.has_regions(t) {
                    normal.push(settled);
                    continue;
                }
            }
            normal.push(self.with_records(|out| out.normalize_kept(t, None)));
        }
        let overflow = std::mem::replace(&mut self.out.normalize_overflow, before) || before;
        if let Some(outer) = outer {
            let selected = std::mem::replace(&mut self.out.selections, outer).unwrap_or_default();
            self.ready_selected_bounds(&selected)?;
        }
        if normal.iter().any(|&t| self.out.types.has_projections(t)) {
            if !early || generic {
                return Ok(false);
            }
            if overflow {
                self.cyclic_definitions(&targs)?;
            }
            let (file, _, item) = self.item_of(self_def);
            let at = match item.kind {
                ItemKind::Impl { ty, .. } => first_qualified(&self.k.files[file as usize].ast, ty),
                _ => crate::syntax::NodeId::from_index(self.k.defs[self_def as usize].node),
            };
            return Err(self.error(file, at, super::declproof::PROJECTION_IMPL));
        }
        if self.out.def_ty[self_def as usize] == targs[0] {
            self.out.def_ty[self_def as usize] = normal[0];
        }
        if let Some(info) = self.out.traits.selfs.get_mut(&self_def)
            && info.template == targs[0]
        {
            info.template = normal[0];
        }
        let normal = self.out.types.intern_list(&normal);
        if normal != tref.targs {
            self.out.traits.written_headers.insert(at, tref.targs);
        }
        self.out.traits.impls[at as usize].tref.targs = normal;
        Ok(true)
    }
}

impl Cx<'_> {
    /// Readies the traits of the where-clauses of the impls an early
    /// header normalization selected: the use proves them at its
    /// concrete arguments (`dependent-outputs/conditional-definition-
    /// subject`: `<u16 as A>::Out` through `impl<T: P> A for T` readies
    /// `impl P for u16` before the header's impl).
    pub(super) fn ready_selected_bounds(&mut self, selected: &[u32]) -> TResult<()> {
        for &imp in selected {
            let self_def = self.out.traits.impls[imp as usize].self_def;
            let mut named: Vec<u32> = Vec::new();
            for p in self.out.traits.preds_of(self_def) {
                if self.out.traits.of_def.contains_key(&p.tref.def) && !named.contains(&p.tref.def)
                {
                    named.push(p.tref.def);
                }
            }
            for d in named {
                self.ready_trait(d)?;
            }
        }
        Ok(())
    }

    /// Rejects the first impl definition of a trait of `types`'
    /// projections whose normalization does not end (`type Out = <u16
    /// as Identity>::Out`: `cyclic-projection-result`).
    fn cyclic_definitions(&mut self, types: &[super::ty::TyId]) -> TResult<()> {
        let mut owners: Vec<u32> = types
            .iter()
            .flat_map(|&t| self.projection_owners(t))
            .collect();
        owners.sort_unstable();
        owners.dedup();
        for owner in owners {
            let impls = self
                .out
                .traits
                .by_trait
                .get(&owner)
                .cloned()
                .unwrap_or_default();
            for imp in impls {
                let assoc = self.out.traits.impls[imp as usize].assoc.clone();
                for (_, own) in assoc {
                    let Some(&ty) = self.out.traits.assoc_ty.get(&own) else {
                        continue;
                    };
                    let before = std::mem::replace(&mut self.out.normalize_overflow, false);
                    self.out.normalize_with(ty, Some(imp));
                    let overflow = std::mem::replace(&mut self.out.normalize_overflow, before);
                    if overflow {
                        let (file, node, _) = self.item_of(own);
                        return Err(self.error(file, node, super::elab::CYCLE));
                    }
                }
            }
        }
        Ok(())
    }
}

/// The first qualified path in type syntax `ty` (pre-order), or `ty`.
fn first_qualified(ast: &crate::syntax::Ast, ty: crate::syntax::NodeId) -> crate::syntax::NodeId {
    let mut stack = vec![ty];
    let mut kids = Vec::new();
    while let Some(node) = stack.pop() {
        if matches!(ast.node(node).kind, crate::syntax::Kind::Qualified { .. }) {
            return node;
        }
        kids.clear();
        crate::names::walk::children(ast, node, &mut kids);
        stack.extend(kids.iter().rev());
    }
    ty
}
