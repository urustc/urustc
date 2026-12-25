//! Associated types (the first slice): a trait's required associated type
//! declarations, an impl's definitions, the projections that name them
//! (`<T as Trait<..>>::Item`, `Self::Item`), and their normalization.
//!
//! A declaration's type is its identity projection over the trait's
//! parameters (`<Self as Trait<P..>>::Item`), as the reference's `def`
//! record prints it. An impl's definition is a template over the impl's
//! parameters and frame lifetimes, elaborated with the impl's `Self`.
//!
//! Normalization replaces a projection whose application selects an impl
//! with that impl's definition. A declaration-level (canonical) type is
//! normalized by matching impl headers against its complete arguments
//! ([`super::Typed::normalize`]); a projection over a parameter stays
//! rigid. In a body, each projection an instantiation meets is a fresh
//! variable ([`super::infer::Infer::projections`]) that the goal passes
//! settle once its `Self` is known ([`super::projnorm`]):
//! by a matching assumption (rigid) or by the unique impl whose header
//! matches (its definition, with the impl's arguments unified in).
//!
//! Not yet covered: associated type bounds and defaults, generic
//! associated types, `T::Item` shorthand on a bounded parameter,
//! associated equality bounds (`Trait<Item = U>`), supertrait members,
//! and the semantic view's projection records.

use super::declregions::{Need, RNode};
use super::elab::{Lower, Mode};
use super::infer::{Projection, T, VarKind};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, TypeError, UNSUPPORTED};
use crate::names::{FxMap, FxSet, NONE};
use crate::short::Short;

use crate::syntax::{ItemKind, Kind, NodeId};

/// An impl of at most this many definitions finds one by a scan.
const FEW: usize = 16;
const DEFAULT: &str = "associated type defaults are not supported by the stable profile";
const VISIBILITY: &str = "associated types require inherited visibility";
const MISSING: &str = "implementation is missing a required associated type";
const NOT_MEMBER: &str = "implementation type is not a member of the trait";
pub(super) const NO_SUCH: &str = "no associated type in the parameter's declared bounds";
pub(super) const SHORTHAND: &str =
    "shorthand associated types require a bounded parameter or trait Self";
pub(super) const MEMBER_ARGS: &str =
    "associated type arguments require advanced generic relationships";
pub(super) const AMBIGUOUS: &str = "ambiguous shorthand associated type";
pub(super) const OVERFLOW: &str = "overflow evaluating an associated type";
pub(super) const AMBIGUOUS_EQUALITY: &str = "ambiguous associated type equality assumptions";
const DEFINITION_BOUNDS: &str =
    "associated type definitions require a type and cannot declare bounds";
pub(super) const BOUNDS: &str = "associated type definition does not satisfy its declared bounds";
const UNCONSTRAINED_LIFETIME: &str =
    "associated type uses an impl lifetime not constrained by Self or the trait arguments";
pub(super) const ILL_FORMED: &str = "associated type definition must be well-formed";
pub const LIFETIME: &str = "associated type lifetime requirement is not satisfied: required lifetime does not outlive its target";

/// The definitions one normalization may substitute in a chain (rustc's
/// default `recursion_limit`).
pub(super) const PROJECTION_DEPTH: u32 = 128;

impl Cx<'_> {
    /// Checks a trait's associated type declaration `def` and gives it its
    /// identity projection as its type.
    pub(super) fn trait_assoc_decl(&mut self, def: u32) -> TResult<()> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::TypeAlias { ty, .. } = item.kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        if item.vis.get().is_some() {
            return Err(self.error(file, node, VISIBILITY));
        }
        if ty.is_some() {
            return Err(self.error(file, node, DEFAULT));
        }
        let at = self.out.traits.assoc_of[&def];
        let (trait_def, lifetimes) = {
            let t = &self.out.traits.decls[at as usize];
            (t.def, t.lifetimes)
        };
        // A generic associated type is a family: its own parameters
        // follow the trait's.
        let (regions, terms) = if Self::is_family_item(&item) {
            let self_def = self.out.traits.decls[at as usize].self_def;
            if !self.impl_frames.contains_key(&self_def) {
                self.trait_header(at as usize);
            }
            let parent = self.impl_frames[&self_def].lifetimes.clone();
            // Its identity is interned before its contract lowers
            // (`independent-composite`: `<Self as Q>::Out<T>` before
            // the where-clause's `(u8, T)`).
            self.declare_family_params(def, trait_def)?;
            let own_regions = self.out.types.family_counts(def).0 as u32;
            let regions: Vec<u32> = (0..parent.len() as u32 + own_regions)
                .map(|i| Region::bound(0, i).raw())
                .collect();
            let terms: Vec<TyId> = self.params_of(def).iter().map(|p| p.term).collect();
            let identity = self.family_projection(def, trait_def, &regions, &terms);
            self.declare_family(def, trait_def, (&parent, parent.len() as u32))?;
            let f = &self.out.traits.families[&def];
            let (own_regions, own_params) = (f.regions, f.params);
            self.out.types.set_family(def, own_regions, own_params);
            self.out.def_ty[def as usize] = identity;
            return Ok(());
        } else {
            let terms: Vec<u32> = self.params_of(trait_def).iter().map(|p| p.term).collect();
            (
                (0..lifetimes)
                    .map(|i| Region::bound(0, i).raw())
                    .collect::<Vec<u32>>(),
                terms,
            )
        };
        self.out.def_ty[def as usize] = self.family_projection(def, trait_def, &regions, &terms);
        Ok(())
    }

    /// The projection of declaration `def` of `trait_def` over `regions`
    /// and `terms`.
    fn family_projection(
        &mut self,
        def: u32,
        trait_def: u32,
        regions: &[u32],
        terms: &[TyId],
    ) -> TyId {
        let targs = self.out.types.intern_list(terms);
        let args = self.out.types.intern_list(regions);
        self.out.types.intern(TyKind::Projection {
            def,
            owner: trait_def,
            args,
            targs,
        })
    }

    /// Lowers trait associated type declaration `def`'s bounds once every
    /// declaration has its formal projection (the semantic view's type
    /// order).
    pub(super) fn trait_assoc_bounds(&mut self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let ItemKind::TypeAlias { bounds, .. } = item.kind else {
            return Ok(());
        };
        let ty = self.out.def_ty[def as usize];
        let trait_def = self.out.traits.decls[self.out.traits.assoc_of[&def] as usize].def;
        // Its user-trait bounds are its predicates, one range.
        self.open_preds();
        let done = self.assoc_decl_bounds(def, trait_def, file, bounds, ty);
        let (start, end) = self.close_preds();
        match done {
            Ok(()) if end > start => {
                self.out.traits.pred_range.insert(def, (start, end));
            }
            Ok(()) => {}
            Err(_) => self.drop_preds((start, end)),
        }
        done
    }

    /// Lowers the written bounds of associated type declaration `def` of
    /// trait `trait_def` on its formal projection `proj`: user-trait
    /// bounds are predicates of `def` ([`super::traits::Traits::preds_of`]),
    /// built-in ones its capability bits ([`super::adt::Adts::assoc_bits`]).
    /// The result contract lists the built-in Copy/Clone bounds, then
    /// Sized unless relaxed, then the others in written order.
    fn assoc_decl_bounds(
        &mut self,
        def: u32,
        trait_def: u32,
        file: u32,
        bounds: crate::syntax::ListId,
        proj: TyId,
    ) -> TResult<()> {
        use super::assoc_view::{ResultBound, ResultKind};
        use super::semantic::{Bound, Pred};
        let self_def = self.out.traits.decls[self.out.traits.of_def[&trait_def] as usize].self_def;
        // A family's bounds also name its own lifetimes.
        let lifetimes = match self.out.traits.families.get(&def) {
            Some(f) => f.frame.clone(),
            None => self
                .impl_frames
                .get(&self_def)
                .map(|f| f.lifetimes.clone())
                .unwrap_or_default(),
        };
        let nodes: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
        let (mut builtins, mut rest, mut preds) = (Vec::new(), Vec::new(), Vec::new());
        let mut bits = super::generics::SIZED_BOUND;
        for raw in nodes {
            let bound = NodeId::from_index(raw);
            let Kind::Bound {
                maybe,
                value,
                has_binder,
                ..
            } = self.k.files[file as usize].ast.node(bound).kind
            else {
                return Err(self.error(file, bound, UNSUPPORTED));
            };
            if maybe {
                let sized = match self.builtin_bound(file, bound)? {
                    Some(builtin) => builtin == super::generics::Builtin::Sized,
                    // A source core's names its `sized` language trait
                    // (the pinned `type Target: ?Sized`).
                    None => {
                        self.k.no_core
                            && self
                                .reference(file, value, crate::names::Ns::Type)
                                .is_some_and(|d| {
                                    self.item_lang(d) == Some(super::traits::Lang::Sized)
                                })
                    }
                };
                if !sized {
                    return Err(self.error(file, bound, UNSUPPORTED));
                }
                bits &= !super::generics::SIZED_BOUND;
                continue;
            }
            if self.is_lifetime(file, value) && !has_binder {
                let mut scratch = Vec::new();
                let region = {
                    let mut lower = Lower::new(file, Mode::Signature, None, &mut scratch);
                    lower.declare(lifetimes.clone());
                    self.region(&mut lower, value, Some(value))?
                };
                rest.push(ResultBound {
                    subject: proj,
                    bound: ResultKind::Pred(Bound::Outlives(region)),
                });
                preds.push(Pred {
                    owner: def,
                    source: (file, raw),
                    subject: proj,
                    bound: Bound::Outlives(region),
                });
                self.out
                    .traits
                    .assoc_outlives
                    .entry(def)
                    .or_default()
                    .push(region);
                continue;
            }
            // A source core's `type Pointee: PointeeSized` replaces the
            // default `Sized` (the sized hierarchy; core's
            // `BuiltinDeref`).
            if let super::traits::Sizing::Trait(d) = self.sizing_bound(file, bound)
                && self.out.traits.lang_of(d) == Some(super::traits::Lang::Unsized)
            {
                bits &= !super::generics::SIZED_BOUND;
            }
            match self.builtin_bound(file, bound)? {
                Some(super::generics::Builtin::Copy) => {
                    bits |= super::adt::COPY | super::adt::CLONE;
                    builtins.push(Bound::Copy);
                }
                Some(super::generics::Builtin::Clone) => {
                    bits |= super::adt::CLONE;
                    builtins.push(Bound::Clone);
                }
                Some(super::generics::Builtin::Sized) => {}
                None if let Some(user) = self.user_trait_of(file, bound) => {
                    *self.out.records.assoc_supers.entry(def).or_default() |= self
                        .builtin_implied(user)
                        & (super::adt::COPY | super::adt::CLONE | super::generics::SIZED_BOUND);
                    let at = self
                        .push_trait_bound_on(file, &lifetimes, T::canon(proj), bound)?
                        .expect("a user trait bound");
                    let tref = self.out.traits.preds[at as usize].tref;
                    if let Some(&(canonical, _)) = self
                        .out
                        .quantified_canon
                        .get(&crate::names::node_key(file, raw))
                        && canonical != proj
                    {
                        self.out.assoc.quantified_subjects.insert(proj, canonical);
                    }
                    rest.push(ResultBound {
                        subject: proj,
                        bound: ResultKind::Pred(Bound::Trait(tref)),
                    });
                    preds.push(Pred {
                        owner: def,
                        source: (file, raw),
                        subject: proj,
                        bound: Bound::Trait(tref),
                    });
                    if self.semantics {
                        // Its equalities follow it
                        // (`aliased-result-subject`).
                        for eq in self.bound_equalities(def, file, raw) {
                            if let Bound::Equal(value) = eq.bound {
                                rest.push(ResultBound {
                                    subject: eq.subject,
                                    bound: ResultKind::Equal(value),
                                });
                            }
                            preds.push(eq);
                        }
                    }
                }
                // A callable bound is collected with the crate's others
                // ([`Cx::collect_callable_bounds`]).
                None if self.callable_trait_of(file, bound).is_some() => {}
                None => return Err(self.error(file, bound, UNSUPPORTED)),
            }
        }
        self.out.records.assoc_bits.insert(def, bits);
        if self.semantics {
            let sized = (bits & super::generics::SIZED_BOUND != 0).then_some(Bound::Sized);
            let results: Vec<ResultBound> = builtins
                .into_iter()
                .chain(sized)
                .map(|b| ResultBound {
                    subject: proj,
                    bound: ResultKind::Pred(b),
                })
                .chain(rest)
                .collect();
            self.out.assoc.results.insert(def, results);
            self.out.semantic.preds.extend(preds);
        }
        Ok(())
    }

    /// Checks and elaborates an impl's associated type definition `def`
    /// once: its target over the impl's parameters, with the impl's
    /// `Self` and lifetimes in scope.
    pub(super) fn impl_assoc_def(&mut self, def: u32) -> TResult<TyId> {
        if self.out.def_ty[def as usize] != NONE {
            return Ok(self.out.def_ty[def as usize]);
        }
        if self.semantics {
            self.ready.elaborated_log.push(def);
        }
        let (file, node, item) = self.item_of(def);
        let ItemKind::TypeAlias { bounds, ty } = item.kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        if item.vis.get().is_some() {
            return Err(self.error(file, node, VISIBILITY));
        }
        // A definition's bounds (`type Out: Copy = u16;`) are rustc's
        // "bounds on associated types in impls have no effect" error.
        if bounds != crate::syntax::ListId::EMPTY {
            return Err(self.error(file, node, DEFINITION_BOUNDS));
        }
        let Some(target) = ty else {
            return Err(TypeError::new(
                file,
                self.span(file, node).hi,
                super::elab::NO_DEFINITION,
            ));
        };
        let at = self.out.traits.impl_assoc[&def];
        let self_def = self.out.traits.impls[at as usize].self_def;
        let Some(mut frame) = self.impl_frames.get(&self_def).cloned() else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        // A family definition declares its parameters after the impl's
        // and matches its declaration's generics.
        if Self::is_family_item(&item) {
            frame.lifetimes =
                self.declare_family(def, self_def, (&frame.lifetimes, frame.count))?;
        }
        if let Some(decl) = self.declaration_of(def) {
            self.check_family_signature(decl, def)?;
        }
        // The semantic view lowers a definition's own clauses naming a
        // projection before its value (`projected-storage/cases/
        // semantics/contract-input`), any other's with its contract
        // ([`Cx::declare_family`]).
        if self.semantics && self.projected_clause(file, &item) {
            self.late_header_predicates(def, &frame.lifetimes);
        }
        // The impl's lifetimes are declared: an elided one has nothing to
        // be inferred from (rustc's E0637/E0106 in an impl item).
        let mut nodes = Vec::new();
        self.ready.definitions_open.insert(def, ());
        let lowered = {
            let mut lower = Lower::new(file, Mode::Alias, None, &mut nodes);
            lower.nominal = Some(Vec::new());
            lower.declare(frame.lifetimes.clone());
            // The semantic view normalizes a definition as an alias's, its
            // nodes probed as it lowers (`callable-result-introduces-
            // binder`: `<&'a u8 as B<'b>>::Out` is `(&'a u8, &'b u8)`); an
            // early evaluation's normalizes it on demand (`nested-
            // projected-subject`: `<u32 as Identity>::Out` is `u8`).
            if self.semantics && self.anon.depth == 0 {
                lower.firsts = Some(super::elab::Firsts::new(Some(at), true));
                let mut probe = super::sigprobe::SigProbe::new(def, None);
                probe.per_node = true;
                lower.probe = Some(probe);
            }
            self.lower(&mut lower, target).map(|t| {
                (
                    t,
                    lower.nominal.take().unwrap_or_default(),
                    lower.firsts.take(),
                )
            })
        };
        self.ready.definitions_open.remove(&def);
        let (t, uses, firsts) = lowered?;
        let ty = t.as_canon().expect("declaration types are canonical");
        if !self.constrained_regions(ty, at, false) {
            // An equality of the impl's may constrain the lifetime, once
            // its bounds are lowered.
            let (file, _, item) = self.item_of(self_def);
            if !self.has_bounds(file, &item) {
                return Err(self.error(file, node, UNCONSTRAINED_LIFETIME));
            }
            self.open_definitions.push((at, def));
        }
        if !self.out.types.is_well_formed(ty) {
            return Err(self.error(file, node, ILL_FORMED));
        }
        // A family definition's uses hold under its own contract too.
        let owner = match self.out.traits.families.contains_key(&def) {
            true => def,
            false => self_def,
        };
        for u in &uses {
            self.nominal_obligation(owner, file, node, u)?;
        }
        self.out.def_ty[def as usize] = ty;
        match firsts {
            Some(firsts) => {
                self.record_nodes_in(file, &nodes, super::elab::Norms::Firsts(&firsts));
                if self.out.types.has_projections(ty) {
                    let result = self.firsts_normal(&firsts, ty);
                    self.retain_normal(def, ty, result);
                    self.out.def_ty[def as usize] = result;
                }
            }
            None => {
                self.record_nodes(file, &nodes);
                self.retain_definition(def, ty);
            }
        }
        // The semantic view lists a definition an early evaluation
        // normalizes in its normal form (`nested-projected-subject`).
        if self.semantics
            && self.anon.depth > 0
            && let Some(&(d, _, result)) = self.out.assoc.defs.last()
            && d == def
        {
            self.out.def_ty[def as usize] = result;
        }
        let ty = if self.semantics {
            self.out.def_ty[def as usize]
        } else {
            ty
        };
        self.out.traits.assoc_ty.insert(def, ty);
        Ok(ty)
    }

    /// Whether definition `ty` of impl `at` names only lifetimes of the
    /// impl (free of its function pointer binders) that its trait
    /// application names, its `Self` or trait arguments, and else
    /// equalities among its predicates constrain (rustc's E0207 for
    /// lifetimes an associated type uses).
    fn constrained_regions(&mut self, ty: TyId, at: u32, equalities: bool) -> bool {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        let mut used = Vec::new();
        free_regions_at(&self.out.types, ty, 0, &mut used);
        // A family's own lifetimes, past the impl's, are its parameters.
        let impl_regions = self.impl_frames[&self_def].lifetimes.len() as u32;
        used.retain(|&r| r < impl_regions);
        if used.is_empty() {
            return true;
        }
        let mut known = super::traitimpls::Constrained::default();
        self.constrain_header(tref, &mut known);
        if equalities {
            for &t in self.out.types.list(tref.targs) {
                self.params_in(t, &mut known.params);
            }
            let equalities = self.impl_equalities(at);
            self.constrain_by_equalities(&mut known, &equalities);
        }
        used.iter().all(|r| known.regions.contains(r))
    }

    /// Rejects a definition of impl `at` with a lifetime that not even the
    /// impl's predicates constrain, now that they are known.
    pub(super) fn check_definition_lifetimes(&mut self, at: u32) -> TResult<()> {
        let mut open = std::mem::take(&mut self.open_definitions);
        for def in open.extract_if(.., |d| d.0 == at).map(|d| d.1) {
            let ty = self.out.traits.assoc_ty[&def];
            if !self.constrained_regions(ty, at, true) {
                let (file, node, _) = self.item_of(def);
                return Err(self.error(file, node, UNCONSTRAINED_LIFETIME));
            }
        }
        self.open_definitions = open;
        Ok(())
    }

    /// Rejects impl `at`'s associated type definitions whose normalization
    /// overflows once every impl is indexed: a cycle through definitions
    /// or one that grows its own input (rustc's E0275 at the impl's
    /// well-formedness check, used or not).
    pub(super) fn check_assoc_overflow(&mut self, at: u32) -> TResult<()> {
        let assoc = self.out.traits.impls[at as usize].assoc.clone();
        for (_, own) in assoc {
            let Some(&ty) = self.out.traits.assoc_ty.get(&own) else {
                continue;
            };
            let before = std::mem::replace(&mut self.out.normalize_overflow, false);
            self.out.normalize_with(ty, Some(at));
            let overflow = self.out.normalize_overflow;
            self.out.normalize_overflow |= before;
            if overflow {
                let (file, node, _) = self.item_of(own);
                return Err(self.error(file, node, OVERFLOW));
            }
        }
        Ok(())
    }

    /// The trait that declares associated type `decl`.
    pub(super) fn assoc_of_trait(&self, decl: u32) -> u32 {
        self.out.traits.decls[self.out.traits.assoc_of[&decl] as usize].def
    }

    /// Whether `trait_def` and its supertraits (syntactically, each
    /// once) declare more than one associated type named by
    /// `name_node`: `Self::Out` is then ambiguous (rustc's E0221).
    pub(super) fn assoc_ambiguous(&self, trait_def: u32, file: u32, name_node: NodeId) -> bool {
        let mut seen: super::FxMap<u32, ()> = Default::default();
        let mut found: Option<u32> = None;
        let mut stack = vec![trait_def];
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            if let Some(d) = self.assoc_named(t, file, name_node) {
                match found {
                    Some(f) if f != d => return true,
                    _ => found = Some(d),
                }
            }
            stack.extend(self.self_supertraits(t).iter().copied());
        }
        false
    }

    /// The associated type named by `name_node` that a supertrait of
    /// trait `trait_def` declares (the first in a walk of the supertrait
    /// graph by definition).
    pub(super) fn inherited_assoc(
        &self,
        trait_def: u32,
        file: u32,
        name_node: NodeId,
    ) -> Option<u32> {
        let mut seen: super::FxMap<u32, ()> = Default::default();
        let supers = |cx: &Self, t: u32| cx.self_supertraits(t);
        let mut stack: Vec<u32> = supers(self, trait_def).to_vec();
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            if let Some(d) = self.assoc_named(t, file, name_node) {
                return Some(d);
            }
            stack.extend(supers(self, t).iter().copied());
        }
        None
    }

    /// Adds trait `at`'s where-clauses on its own associated types'
    /// formal projections (`where Self::Out: Copy`) to those results'
    /// contracts, in written order: built-in bounds to their capability
    /// bits, every bound to the semantic view's result bounds. `preds`
    /// is the trait's predicate range.
    pub(super) fn trait_result_wheres(&mut self, at: usize, preds: (u32, u32)) -> TResult<()> {
        use super::assoc_view::{ResultBound, ResultKind};
        use super::semantic::Bound;
        let (def, self_def) = {
            let t = &self.out.traits.decls[at];
            // A trait without its own still records its where-clauses'
            // supertrait projections (`inherited-forward`).
            if t.assoc.is_empty() && !self.semantics {
                return Ok(());
            }
            (t.def, t.self_def)
        };
        let (file, _, item) = self.item_of(def);
        let lifetimes = self
            .impl_frames
            .get(&self_def)
            .map(|f| f.lifetimes.clone())
            .unwrap_or_default();
        let wheres: Vec<u32> = self.k.files[file as usize]
            .ast
            .list(item.where_clause)
            .to_vec();
        for raw in wheres {
            // A quantified one counts too (`result-header-result`: rustc's
            // item bounds collect the trait's where-clauses on
            // `Self::Item`). Lowered outside its binder: one naming its own
            // regions does not lower, and gives nothing here; one whose
            // binder is vacuous (`for<'q> Self::Item: Copy`, `for<'z>
            // Self::Item: 'static`) holds outright (rustc and the reference
            // accept `T::Item` as Copy and `'static` under `T: Family`;
            // LowIR rejected both). Trait selection's view has none.
            let Kind::Where {
                has_binder,
                subject,
                bounds,
                ..
            } = self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(raw))
                .kind
            else {
                continue;
            };
            if self.is_lifetime(file, subject) || has_binder && !self.quantifiers {
                continue;
            }
            let mut nodes = Vec::new();
            let lowered = {
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.clone());
                self.lower(&mut lower, subject)
            };
            let Some(t) = lowered.ok().and_then(|t| t.as_canon()) else {
                continue;
            };
            let TyKind::Projection { def: decl, .. } = self.out.types.kind(t) else {
                continue;
            };
            // Its subject's syntax is a declaration type (an alias use:
            // `header-projections/result-alias`; a supertrait's
            // projection, `inherited-forward`).
            if self.out.def_ty.get(decl as usize) != Some(&t) {
                if self.semantics {
                    self.record_nodes(file, &nodes);
                }
                continue;
            }
            if self.semantics {
                self.record_nodes(file, &nodes);
            }
            let written: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            let mut results = Vec::new();
            for b in written {
                let bound = NodeId::from_index(b);
                let Kind::Bound {
                    maybe: false,
                    value,
                    ..
                } = self.k.files[file as usize].ast.node(bound).kind
                else {
                    continue;
                };
                let kind = if self.is_lifetime(file, value) {
                    let mut scratch = Vec::new();
                    let mut lower = Lower::new(file, Mode::Signature, None, &mut scratch);
                    lower.declare(lifetimes.clone());
                    match self.region(&mut lower, value, Some(value)) {
                        Ok(r) => {
                            self.out
                                .traits
                                .assoc_where_outlives
                                .entry(decl)
                                .or_default()
                                .push(r);
                            Bound::Outlives(r)
                        }
                        Err(_) => continue,
                    }
                } else {
                    match self.builtin_bound(file, bound)? {
                        Some(super::generics::Builtin::Copy) => {
                            *self
                                .out
                                .records
                                .assoc_bits
                                .entry(decl)
                                .or_insert(super::generics::SIZED_BOUND) |=
                                super::adt::COPY | super::adt::CLONE;
                            Bound::Copy
                        }
                        Some(super::generics::Builtin::Clone) => {
                            *self
                                .out
                                .records
                                .assoc_bits
                                .entry(decl)
                                .or_insert(super::generics::SIZED_BOUND) |= super::adt::CLONE;
                            Bound::Clone
                        }
                        Some(super::generics::Builtin::Sized) => Bound::Sized,
                        None => {
                            let found = (preds.0..preds.1)
                                .map(|i| self.out.traits.preds[i as usize])
                                .find(|p| p.file == file && p.node == b);
                            match found {
                                Some(p) => {
                                    let supers = self.builtin_implied(p.tref.def)
                                        & (super::adt::COPY
                                            | super::adt::CLONE
                                            | super::generics::SIZED_BOUND);
                                    *self.out.records.assoc_supers.entry(decl).or_default() |=
                                        supers;
                                    Bound::Trait(p.tref)
                                }
                                None => continue,
                            }
                        }
                    }
                };
                results.push(ResultBound {
                    subject: t,
                    bound: ResultKind::Pred(kind),
                });
                if self.semantics && matches!(kind, Bound::Trait(_)) {
                    for eq in self.bound_equalities(def, file, b) {
                        if let Bound::Equal(value) = eq.bound {
                            results.push(ResultBound {
                                subject: eq.subject,
                                bound: ResultKind::Equal(value),
                            });
                        }
                    }
                }
            }
            if self.semantics {
                self.out
                    .assoc
                    .results
                    .entry(decl)
                    .or_default()
                    .extend(results);
            }
        }
        Ok(())
    }

    /// Rejects impl `at`'s associated type definitions that do not meet
    /// their declarations' result bounds under the impl's assumptions:
    /// built-in Copy/Clone/Sized, then the trait bounds (rustc's
    /// `compare_impl_ty`/`check_type_bounds` at the definition).
    pub(super) fn check_assoc_bounds(&mut self, at: u32) -> TResult<()> {
        let (self_def, tref, assoc) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref, i.assoc.clone())
        };
        if assoc.is_empty() {
            return Ok(());
        }
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let mut env: Option<Vec<TraitRef>> = None;
        let (ifile, inode, _) = self.item_of(self_def);
        // Families are checked against their declared contracts under
        // their own; the others below under the impl's.
        let (families, assoc): (Vec<_>, Vec<_>) = assoc.into_iter().partition(|(decl, own)| {
            self.out.traits.families.contains_key(decl)
                || self.out.traits.families.contains_key(own)
        });
        for &(decl, own) in &families {
            self.check_family_contract(at, decl, own)?;
        }
        let mut needs = self.assoc_region_needs(&assoc, &regions, (ifile, inode.index()));
        // Its clauses on composite subjects (`I::Item: Clone`) are
        // assumptions of its definitions.
        self.impl_assumptions(self_def, true)?;
        self.impl_conformance(at);
        // The bounds' goals, instantiated in member order; proved together
        // afterwards ([`Cx::prove_member_goals`]).
        let mut goals: Vec<MemberGoal> = Vec::new();
        // The semantic view's equalities under an impl's lifetimes that
        // name one (`<L<'a> as Iter>::Item`, never `<S as Iter>::Item` for
        // `Item = u8`).
        let mut views: Vec<(u32, TraitRef)> = Vec::new();
        for (decl, own) in assoc {
            // With what its bounds' supertraits imply (rustc proves the
            // elaborated item bounds: `type Assoc: Partial` with `trait
            // Partial: Copy` needs a `Copy` definition, which an impl of
            // `Partial` for the projection does not give;
            // `issue-43784-associated-type`).
            let bits = self
                .out
                .records
                .assoc_bits
                .get(&decl)
                .copied()
                .unwrap_or(super::generics::SIZED_BOUND)
                | self
                    .out
                    .records
                    .assoc_supers
                    .get(&decl)
                    .copied()
                    .unwrap_or(0);
            let preds: Vec<TraitRef> = self
                .out
                .traits
                .preds_of(decl)
                .iter()
                .map(|p| p.tref)
                .collect();
            let Some(&defined) = self.out.traits.assoc_ty.get(&own) else {
                continue;
            };
            let (file, node, _) = self.item_of(own);
            self.out.records.enter_body(self_def);
            let judge = |cx: &mut Self| match cx.definition_formed(self_def, defined) {
                false => Some(ILL_FORMED),
                true => (!cx.meets_builtin_in(self_def, defined, bits)).then_some(BOUNDS),
            };
            let mut failed = judge(self);
            if failed.is_some() && self.out.types.has_projections(defined) {
                self.assume_sized_wheres(self_def);
                self.assume_environment(self_def);
                failed = judge(self);
            }
            self.out.records.enter_body(NONE);
            if let Some(message) = failed {
                // An earlier member's failing bound is reported first.
                self.prove_member_goals(
                    &goals,
                    (self_def, env.as_deref().unwrap_or_default()),
                    &mut needs,
                    (&args, &regions),
                )?;
                return Err(self.error(file, node, message));
            }
            if preds.is_empty() {
                continue;
            }
            // Its quantified bounds' canonical instances, then their
            // proofs ([`Cx::quantified_member_proof`]; an impl and trait
            // with lifetimes have both at the impl's conformance).
            if self.semantics && !self.conforms_with_lifetimes(at) {
                self.result_instances(decl, defined, (&args, &regions));
                let mut counter = self.out.traits.impls[at as usize].lifetimes;
                let own_projection = self.out.def_ty[decl as usize];
                let all: Vec<super::traits::TraitPred> = self.out.traits.preds_of(decl).to_vec();
                for p in all {
                    if self.out.types.list(p.tref.targs).first() == Some(&own_projection) {
                        self.quantified_member_proof(
                            at,
                            (p.file, p.node, p.tref),
                            defined,
                            &mut counter,
                        );
                    }
                }
            }
            if env.is_none() {
                env = Some(self.direct_assumptions(self_def));
            }
            // The proofs' lifetime requirements are the impl's.
            self.proofs.site = (ifile, inode.index(), super::declregions::ARGUMENT_LIFETIME);
            // A bound on the declaration's own projection is proved of
            // its definition (`member-recursive`: `u8: A`, no `<u8 as
            // A>::Out`), keeping the impl's lifetimes: the projection's
            // canonical normal form erases them (`member-indirect-*`).
            let own_projection = self.out.def_ty[decl as usize];
            for p in preds {
                let pr = self.instantiate_regions(p.args, Some(&regions));
                // A quantified goal's environment form is its proof's
                // scratch (no `(&'^0 u8, &'static u8)` listed for `impl
                // Family<'static> for u8`; semantic/captured-static.rs).
                if super::quantified::ref_has_local(&self.out.types, &p) {
                    goals.push(MemberGoal {
                        def: p.def,
                        goal: Vec::new(),
                        regions: pr,
                        file,
                        node,
                        template: Some((p, own_projection, defined)),
                    });
                    continue;
                }
                let mut goal = self.instantiate_pred_except(p, &args, &regions, own_projection);
                let stated = goal[0] == NONE;
                if stated {
                    goal[0] = defined;
                }
                if stated && self.ready.bound_extents.contains_key(&own) {
                    let mut named = Vec::new();
                    for &t in &goal {
                        super::semantic::regions_of(&self.out.types, t, &mut named);
                    }
                    if !named.is_empty() {
                        let raws: Vec<u32> = pr.iter().map(|r| r.raw()).collect();
                        views.push((
                            own,
                            TraitRef {
                                def: p.def,
                                args: self.out.types.intern_list(&raws),
                                targs: self.out.types.intern_list(&goal),
                            },
                        ));
                    }
                }
                let supers = match stated {
                    true => self.member_super_goals(p.def, &goal, &pr, (file, node)),
                    false => Vec::new(),
                };
                goals.push(MemberGoal {
                    def: p.def,
                    goal,
                    regions: pr,
                    file,
                    node,
                    template: None,
                });
                goals.extend(supers);
            }
        }
        let env = env.unwrap_or_default();
        self.prove_member_goals(&goals, (self_def, &env), &mut needs, (&args, &regions))?;
        for (own, view) in views {
            self.definition_equalities(own, &[view], &env);
        }
        self.check_needs(self_def, &needs)
    }

    /// The goals of the supertraits of a definition's bound `trait_def`
    /// over `goal` (and lifetime arguments `regions`), transitively: rustc
    /// proves the elaborated item bounds, so an impl of the bound's trait
    /// for the projection itself meets none of them
    /// (`issue-43784-associated-type`).
    fn member_super_goals(
        &mut self,
        trait_def: u32,
        goal: &[TyId],
        regions: &[Region],
        (file, node): (u32, NodeId),
    ) -> Vec<MemberGoal> {
        let mut out: Vec<MemberGoal> = Vec::new();
        let mut work = vec![(trait_def, goal.to_vec(), regions.to_vec())];
        while let Some((def, goal, regions)) = work.pop() {
            let supers: Vec<TraitRef> = self.out.traits.supers_of(def).map(|p| p.tref).collect();
            for sp in supers {
                if super::quantified::ref_has_local(&self.out.types, &sp) {
                    continue;
                }
                let s = Subst {
                    regions: Some(&regions),
                    types: &goal,
                };
                let items: Vec<TyId> = self.out.types.list(sp.targs).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.out.types.subst(t, s))
                    .collect();
                let pr = self.instantiate_regions(sp.args, Some(&regions));
                if out.iter().any(|g| g.def == sp.def && g.goal == items) {
                    continue;
                }
                work.push((sp.def, items.clone(), pr.clone()));
                out.push(MemberGoal {
                    def: sp.def,
                    goal: items,
                    regions: pr,
                    file,
                    node,
                    template: None,
                });
            }
        }
        out
    }

    /// Proves an impl's member bound `goals` ([`Cx::check_assoc_bounds`])
    /// under its listed assumptions `env` closed under their result
    /// contracts, once: a result bound of theirs is preferred to an impl,
    /// as rustc prefers an alias bound (`impl<X: 'static> B for X` must
    /// not prove `T::Out: B` for `type Out: B`; `a7`: nor `B<'a>` for
    /// `type Out: B<'static>`). The closure and each proof are rolled
    /// back (`x8`: no `<T as A>::Out` for `impl<T: A> P for W<T> { type
    /// Value = T; }`). Its callable bounds' outputs decide the parameters
    /// of a selected impl that only they name. The proofs' lifetime
    /// requirements join `needs`.
    fn prove_member_goals(
        &mut self,
        goals: &[MemberGoal],
        (self_def, env): (u32, &[TraitRef]),
        needs: &mut Vec<Need>,
        (args, regions): (&[TyId], &[Region]),
    ) -> TResult<()> {
        if goals.is_empty() {
            return Ok(());
        }
        let outer = self.out.types.mark();
        let closed = self.close_results(env.to_vec());
        let callables = self.callable_env(self_def);
        let callables = std::mem::replace(&mut self.out.use_callables, callables);
        let mut failed = None;
        for g in goals {
            let mark = self.out.types.mark();
            let goal = match g.template {
                Some((p, own, defined)) => {
                    let mut goal = self.instantiate_pred_except(p, args, regions, own);
                    if goal[0] == NONE {
                        goal[0] = defined;
                    }
                    goal
                }
                None => g.goal.clone(),
            };
            let saved = self.proofs.needs.replace(std::mem::take(needs));
            let held = self.proves(&closed, g.def, &goal, &g.regions, 0, g.file, g.node);
            *needs = std::mem::replace(&mut self.proofs.needs, saved).unwrap_or_default();
            self.out.types.rollback(mark);
            match held {
                Ok(true) => {}
                Ok(false) => failed = Some(Ok(g)),
                Err(e) => failed = Some(Err(e)),
            }
            if failed.is_some() {
                break;
            }
        }
        self.out.use_callables = callables;
        self.out.types.rollback(outer);
        match failed {
            None => Ok(()),
            Some(Ok(g)) => Err(self.error(g.file, g.node, BOUNDS)),
            Some(Err(e)) => Err(e),
        }
    }

    /// The semantic view's types of impl `at`'s definition `own` of
    /// declaration `decl` meeting its bounds, in order: an equality on the
    /// declaration's projection instantiated first (`member-formed`),
    /// then each bound's equality projection and built-in bound subjects,
    /// over the projection for an equality or built-in bound
    /// (`direct-member-binding`, `member-nested-copy`). A trait with
    /// lifetimes has its equalities' alone (`equations/lifetime-result`;
    /// `canonical-queries/recursive-lifetimes` has no `<u8 as
    /// A<'^0>>::Out` for `type Out: A<'a> + Copy`).
    pub(super) fn member_bound_views(&mut self, at: u32, decl: u32, own: u32) {
        let tref = self.out.traits.impls[at as usize].tref;
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(decl)
            .iter()
            .map(|p| p.tref)
            .collect();
        let Some(&defined) = self.out.traits.assoc_ty.get(&own) else {
            return;
        };
        let own_projection = self.out.def_ty[decl as usize];
        let equalities_only = self.trait_lifetimes(tref.def) > 0;
        for p in preds {
            if equalities_only && !self.out.traits.is_equality(p.def) {
                continue;
            }
            // A quantified one's instance is canonical ([`Cx::result_instances`]);
            // under an impl's or its trait's lifetimes it has no view
            // ([`Cx::quantified_member_proof`]).
            let quantified = super::quantified::ref_has_local(&self.out.types, &p);
            if quantified && (equalities_only || self.out.traits.impls[at as usize].lifetimes > 0) {
                continue;
            }
            if self.out.traits.is_equality(p.def)
                && self.out.types.list(p.targs).first() == Some(&own_projection)
                && !quantified
            {
                if !equalities_only && !self.equals_projection(p, &args) {
                    continue;
                }
                self.intern_equality_instance(p, &args, Some(&regions));
            }
            let mut subjects = self.instantiate_pred_except(p, &args, &regions, own_projection);
            let pr = self.instantiate_regions(p.args, Some(&regions));
            if subjects[0] == NONE {
                subjects[0] =
                    match self.out.traits.is_equality(p.def) || self.has_bound_subjects(p.def) {
                        true => self.out.types.subst(
                            own_projection,
                            Subst {
                                regions: Some(&regions),
                                types: &args,
                            },
                        ),
                        false => defined,
                    };
            }
            self.keep_equality_projection(p.def, &subjects, &pr);
            self.intern_bound_subjects(p.def, &subjects, &pr);
        }
    }

    /// Whether the value of equality template `p` is a projection under
    /// `args` (`Item = Self::Item`; not `u8` or `(Self::Item,)`).
    fn equals_projection(&self, p: TraitRef, args: &[TyId]) -> bool {
        let types = &self.out.types;
        let value = types.list(p.targs).last().map(|&t| types.kind(t));
        let value = match value {
            Some(TyKind::Param { index, .. }) => args.get(index as usize).map(|&t| types.kind(t)),
            other => other,
        };
        matches!(value, Some(TyKind::Projection { .. }))
    }

    /// The number of lifetime parameters of trait `def` (0 for an unknown
    /// trait).
    pub(super) fn trait_lifetimes(&self, def: u32) -> u32 {
        self.out
            .traits
            .of_def
            .get(&def)
            .map_or(0, |&t| self.out.traits.decls[t as usize].lifetimes)
    }

    /// Predicate `p`'s arguments under `args` and `regions`, its subject
    /// [`NONE`] when it is `own` (the declaration's projection).
    fn instantiate_pred_except(
        &mut self,
        p: TraitRef,
        args: &[TyId],
        regions: &[Region],
        own: TyId,
    ) -> Vec<TyId> {
        let items: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        let s = Subst {
            regions: Some(regions),
            types: args,
        };
        items
            .into_iter()
            .enumerate()
            .map(|(at, t)| {
                if at == 0 && t == own {
                    NONE
                } else {
                    self.out.types.subst(t, s)
                }
            })
            .collect()
    }

    /// Interns equality template `p` under `args` (and `regions`) as the
    /// semantic view instantiates one: its inputs, its projection, then
    /// its value (`equations/header-formed`).
    /// The projection, if any.
    pub(super) fn intern_equality_instance(
        &mut self,
        p: TraitRef,
        args: &[TyId],
        regions: Option<&[Region]>,
    ) -> Option<TyId> {
        let mut items: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        let value = items.pop()?;
        let s = Subst {
            regions,
            types: args,
        };
        let inputs: Vec<TyId> = items
            .into_iter()
            .map(|t| self.out.types.subst(t, s))
            .collect();
        let raws: Vec<u32> = self
            .instantiate_regions(p.args, regions)
            .iter()
            .map(|r| r.raw())
            .collect();
        let owner = self.assoc_of_trait(p.def);
        let (args, targs) = (
            self.out.types.intern_list(&raws),
            self.out.types.intern_list(&inputs),
        );
        let projection = self.out.types.intern(TyKind::Projection {
            def: p.def,
            owner,
            args,
            targs,
        });
        self.out.types.subst(value, s);
        Some(projection)
    }

    /// The semantic view keeps an equality goal's projection (the
    /// reference interns it proving the goal, `direct-member-binding`,
    /// `direct-header-binding`), whatever the proof rolls back.
    pub(super) fn keep_equality_projection(&mut self, def: u32, goal: &[TyId], regions: &[Region]) {
        if self.semantics && self.out.traits.is_equality(def) {
            // A quantified one's own lifetimes are canonical.
            let raws: Vec<u32> = regions
                .iter()
                .map(|&r| {
                    super::quantified::local_slot(r, 0)
                        .map_or(r, |i| Region::bound(0, i))
                        .raw()
                })
                .collect();
            let r = TraitRef {
                def,
                args: self.out.types.intern_list(&raws),
                targs: self.out.types.intern_list(goal),
            };
            self.equality_parts(r);
        }
    }

    /// The lifetime requirements of impl `assoc`'s definitions (by their
    /// declarations), reported at `site`: each definition is well formed
    /// and outlives its declaration's outlives bounds (written on the
    /// declaration or a trait where-clause on its projection) under the
    /// impl's trait lifetime arguments `regions`.
    fn assoc_region_needs(
        &mut self,
        assoc: &[(u32, u32)],
        regions: &[Region],
        site: (u32, u32),
    ) -> Vec<Need> {
        let mut pairs = Vec::new();
        for &(decl, own) in assoc {
            let Some(&defined) = self.out.traits.assoc_ty.get(&own) else {
                continue;
            };
            self.wf_pairs(defined, 0, &mut pairs);
            let traits = &self.out.traits;
            let bounds: Vec<Region> = [&traits.assoc_outlives, &traits.assoc_where_outlives]
                .iter()
                .flat_map(|m| m.get(&decl).map_or(&[][..], Vec::as_slice))
                .copied()
                .collect();
            for r in bounds {
                let r = match r.as_bound() {
                    Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
                    _ => r,
                };
                super::declregions::components(
                    &self.out.types,
                    defined,
                    0,
                    RNode::Region(r),
                    &mut pairs,
                );
            }
        }
        pairs
            .into_iter()
            .map(|(long, short)| Need {
                long,
                short,
                file: site.0,
                node: site.1,
                message: LIFETIME,
                deferred: false,
            })
            .collect()
    }

    /// Maps each of trait `trait_def`'s associated types to impl `at`'s
    /// definition of its name: a missing one, or a definition the trait
    /// does not declare, is an error.
    pub(super) fn map_assoc(&mut self, at: u32, trait_def: u32, lazy: bool) -> TResult<()> {
        let t = self.out.traits.of_def[&trait_def];
        let declared = self.out.traits.decls[t as usize].assoc.clone();
        let defined = self.out.traits.impls[at as usize].assoc_defined.clone();
        let mut mapped = Vec::with_capacity(declared.len());
        // The first definition of each name, for an impl of many.
        let mut named = FxMap::default();
        if defined.len() > FEW {
            for &own in &defined {
                let name = self.k.defs[own as usize].name;
                named.entry(name).or_insert(own);
            }
        }
        for &d in &declared {
            let name = self.k.defs[d as usize].name;
            let own = match defined.len() > FEW {
                true => named.get(&name),
                false => (defined.iter()).find(|&&own| self.k.defs[own as usize].name == name),
            };
            match own {
                Some(&own) => mapped.push((d, own)),
                // A negative impl defines nothing; a specializing impl's
                // may be its ancestor's.
                None if self.out.traits.negative.contains_key(&at) => {}
                None if self.defer_missing(at, d, super::specialize::Item::Assoc, MISSING) => {}
                None => {
                    // The definitions before the missing one elaborate
                    // first (their errors come first).
                    for &(_, own) in &mapped {
                        self.impl_assoc_def(own)?;
                    }
                    return Err(self.missing_error(at, MISSING));
                }
            }
        }
        // The mapping is visible while the definitions elaborate: one
        // whose const argument normalizes another's projection elaborates
        // that one on demand (`definition-readiness`). Readiness leaves a
        // definition under elaboration (whose const argument made the
        // trait ready) to finish.
        self.out.traits.impls[at as usize].assoc = mapped.clone();
        if lazy {
            return Ok(());
        }
        for &(_, own) in &mapped {
            if !self.ready.definitions_open.contains_key(&own) {
                self.impl_assoc_def(own)?;
            }
        }
        self.assoc_bound_traits(trait_def, &mapped)?;
        let used: FxSet<u32> = match defined.len() > FEW {
            true => mapped.iter().map(|m| m.1).collect(),
            false => FxSet::default(),
        };
        let extra = defined.iter().find(|&own| match defined.len() > FEW {
            true => !used.contains(own),
            false => !mapped.iter().any(|m| m.1 == *own),
        });
        if let Some(&extra) = extra {
            let (file, node, _) = self.item_of(extra);
            return Err(self.error(file, node, NOT_MEMBER));
        }
        Ok(())
    }

    /// Readies the traits of trait impl definitions' declared bounds
    /// (`mapped`: declaration, definition) for an early evaluation
    /// ([`Cx::map_assoc`]); a definition not elaborated is skipped.
    pub(super) fn assoc_bound_traits(
        &mut self,
        trait_def: u32,
        mapped: &[(u32, u32)],
    ) -> TResult<()> {
        // An early evaluation proves the definitions' declared bounds
        // (`type Out: P`), readying their traits before the impl is
        // validated (`dependent-outputs/projected-member-result-bound`):
        // the impls whose `Self` may have the definition's head (a goal's
        // relevant impls), and only when that declares no impl header —
        // one may need an impl still being declared, which rustc accepts
        // (the bound is proved once the impls are indexed).
        if self.anon.depth > 0 && !self.ready.indexed {
            let mut named: Vec<(u32, Option<u64>)> = Vec::new();
            for &(decl, own) in mapped {
                if self.out.def_ty[own as usize] == NONE {
                    continue;
                }
                let head = self
                    .out
                    .traits
                    .assoc_ty
                    .get(&own)
                    .and_then(|&t| super::traits::head_key(&self.out.types, t));
                let mut name = |t: u32| {
                    if t != trait_def && !named.contains(&(t, head)) {
                        named.push((t, head));
                    }
                };
                // Another crate's declaration has its bounds as predicates
                // (`impl<T> Deref for W<T>` at the length `[1, 2].len()`).
                if self.k.defs[decl as usize].file == NONE {
                    let traits = &self.out.traits;
                    let bounds = traits.preds_of(decl).iter().map(|p| p.tref.def);
                    bounds.filter(|&t| !traits.is_equality(t)).for_each(name);
                    continue;
                }
                let (file, _, item) = self.item_of(decl);
                let ItemKind::TypeAlias { bounds, .. } = item.kind else {
                    continue;
                };
                for &b in self.k.files[file as usize].ast.list(bounds) {
                    let bound = crate::syntax::NodeId::from_index(b);
                    if let Some(t) = self.user_trait_of(file, bound) {
                        name(t);
                    }
                }
            }
            for (d, head) in named {
                if self.headers_declared(d) {
                    self.ready_trait_for(d, head)?;
                }
            }
        }
        Ok(())
    }

    /// A projection type of associated type `def` of trait `owner` over
    /// region arguments `args` and type arguments `targs` (`Self` first):
    /// canonical in a declaration, a fresh variable the body normalizes
    /// in a body annotation.
    pub(super) fn projection_type(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        def: u32,
        owner: u32,
        args: List,
        targs: Vec<T>,
    ) -> TResult<T> {
        // A family's own arguments follow the trait application's,
        // written on the member segment.
        let (args, targs) = match self.member_args.take() {
            Some(segment) => self.family_application(lower, segment, (def, owner), args, targs)?,
            None => (args, targs),
        };
        Ok(self.projection_type_at(lower, node, def, owner, args, targs))
    }

    fn projection_type_at(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        def: u32,
        owner: u32,
        args: List,
        targs: Vec<T>,
    ) -> T {
        // A closed application must hold where it is written (a body
        // annotation's too: `inductive-associated-cycle`).
        if targs.iter().all(|t| t.as_canon().is_some()) {
            let binders = lower.use_binders();
            if let Some(pending) = &mut lower.nominal {
                pending.push(super::elab::NominalUse {
                    def: owner,
                    targs: targs.iter().map(|t| t.0).collect(),
                    regions: self
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect(),
                    binders,
                    projection: node.index(),
                    member: def,
                    node: NONE,
                });
            }
        }
        if lower.mode != Mode::Body && targs.iter().all(|t| t.as_canon().is_some()) {
            let items: Vec<u32> = targs.iter().map(|t| t.0).collect();
            if lower.held.is_some() {
                self.probe_normal_first(lower, (def, owner, args), &items);
            }
            let targs = self.out.types.intern_list(&items);
            let ty = self.out.types.intern(TyKind::Projection {
                def,
                owner,
                args,
                targs,
            });
            if self.semantics
                && lower.probe.as_ref().is_some_and(|p| !p.per_node)
                && self.out.traits.families.contains_key(&def)
            {
                self.family_subject_instances(def, targs);
            }
            return T::canon(ty);
        }
        // The semantic view retains a closed body annotation's original
        // projection and its normal form; one over body regions is
        // normalized by the body, in a proof at its node.
        let mut site = None;
        if self.semantics && targs.iter().all(|t| t.as_canon().is_some()) {
            let items: Vec<u32> = targs.iter().map(|t| t.0).collect();
            let list = self.out.types.intern_list(&items);
            let original = self.out.types.intern(TyKind::Projection {
                def,
                owner,
                args,
                targs: list,
            });
            if let Some(t) = self.as_written(lower, original) {
                return t;
            }
            lower.projected = true;
            let annotation = lower.annotation && lower.pointer_binders() == 0;
            match super::prepass::is_site(&self.out.types, original, annotation) {
                // The annotation pass proved it ([`Body::settle_annotation_sites`]).
                true => match self
                    .annotation_regions
                    .settled
                    .get(&super::node_key(lower.file, node.index()))
                {
                    Some(&(result, _)) => return T::canon(result),
                    None => site = Some(original),
                },
                false => {
                    // (The typing reuses the pass's quantified query.)
                    let key = super::node_key(lower.file, node.index());
                    if let Some(&(n, _)) = self.annotation_regions.settled.get(&key) {
                        return T::canon(n);
                    }
                    let result = self.normalize_in(original, None);
                    self.out
                        .assoc
                        .nodes
                        .push(((lower.file, node.index()), original, result));
                    // A rigid one over the function's parameters is a
                    // query ([`Cx::annotation_query`]).
                    if lower.pointer_binders() == 0
                        && lower.mode == Mode::Body
                        && result == original
                        && self.out.types.has_params(original)
                    {
                        lower.queried.push((node.index(), original));
                        self.annotation_query(lower, node, &[original]);
                        if let Some(n) = self.quantified_query(lower, node, original) {
                            self.out.assoc.nodes.last_mut().expect("its row").2 = n;
                            (self.annotation_regions.settled).insert(key, (n, crate::names::NONE));
                            return T::canon(n);
                        }
                    }
                }
            }
        }
        let infer = lower
            .infer
            .as_mut()
            .expect("local arguments come from a body");
        if let Some(original) = site {
            lower
                .sites
                .push((node.index(), original, infer.projections.len() as u32));
        }
        let (pointers, binders) = (lower.pointer_binders(), lower.use_binders());
        let infer = lower
            .infer
            .as_mut()
            .expect("local arguments come from a body");
        let placed = infer.placement(args, &targs, binders, &self.out.types);
        let var = infer.new_var(VarKind::General);
        infer.push_projection(Projection {
            var,
            def,
            owner,
            args,
            targs,
            done: false,
            depth: 0,
            node: node.index(),
            site: NONE,
            bound: NONE,
            use_at: NONE,
            brought: NONE,
            origin: NONE,
            mapped: false,
            goal_at: NONE,
            equality: false,
            condition: false,
            given: false,
            quantified: false,
            equated: false,
            value: NONE,
            binder: 0,
            pointers,
            scope: 0,
            placed,
        });
        var
    }

    /// Records, as uses written at `node`, the trait applications of the
    /// projections in `ty` (an alias use's target, inner ones first): a
    /// declaration or annotation writing it must prove them
    /// (`alias-unproved-bound`).
    pub(super) fn projection_uses_at(&mut self, lower: &mut Lower<'_>, node: NodeId, ty: TyId) {
        let binders = lower.use_binders();
        let Some(pending) = &mut lower.nominal else {
            return;
        };
        let types = &self.out.types;
        let mut found: Vec<super::elab::NominalUse> = Vec::new();
        // A projection under the target's own function pointers is
        // under their binders too (`type F = for<'b> fn(<X as
        // A<'b>>::Out)` at `let _y: F = g`).
        let mut stack = vec![(ty, false, binders)];
        while let Some((t, done, binders)) = stack.pop() {
            if !types.has_projections(t) {
                continue;
            }
            let kind = types.kind(t);
            if done {
                if let TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                } = kind
                {
                    found.push(super::elab::NominalUse {
                        def: owner,
                        targs: types.list(targs).to_vec(),
                        regions: types
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect(),
                        binders,
                        projection: node.index(),
                        member: def,
                        node: NONE,
                    });
                }
                continue;
            }
            stack.push((t, true, binders));
            match kind {
                TyKind::Adt { targs: l, .. }
                | TyKind::Tuple(l)
                | TyKind::Projection { targs: l, .. } => {
                    stack.extend(types.list(l).iter().rev().map(|&x| (x, false, binders)));
                }
                TyKind::Function { params, result, .. } => {
                    stack.push((result, false, binders + 1));
                    stack.extend(
                        types
                            .list(params)
                            .iter()
                            .rev()
                            .map(|&x| (x, false, binders + 1)),
                    );
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e)
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. } => stack.push((e, false, binders)),
                TyKind::Dynamic { shape, targs, .. } => {
                    let inner = binders + types.object_level(types.list(shape));
                    let items = types.list(targs).iter().rev();
                    stack.extend(items.map(|&x| (x, false, inner)));
                }
                _ => {}
            }
        }
        pending.extend(found);
    }

    /// `ty` with every projection that selects an impl of a trait
    /// implementing it replaced by that definition, inside impl `imp`
    /// whose own application normalizes to its definitions.
    pub(super) fn normalize_in(&mut self, ty: TyId, imp: Option<u32>) -> TyId {
        self.ready_projections(ty);
        self.map_selected(ty);
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        self.with_records(|out| out.normalize_with(ty, imp))
    }

    /// Runs `f` on the typed crate with the aggregate records typing
    /// owns: a selection among several matching headers reads completed
    /// storage tails ([`Typed::sized_args_hold`], `tail-overlap`:
    /// `<S<[u8]> as K>::O` beside `impl<T> K for T`), and the typed
    /// crate receives the records only once typing ends.
    pub(super) fn with_records<R>(&mut self, f: impl FnOnce(&mut super::Typed) -> R) -> R {
        self.out.swap_records();
        let out = f(&mut self.out);
        self.out.swap_records();
        out
    }

    /// [`Self::normalize_in`] under the assumptions `env` of the item
    /// whose types these are: an assumption of a projection's trait over
    /// its arguments keeps it rigid, and an impl decides it otherwise,
    /// a blanket impl over a parameter `Self` included (rustc prefers
    /// param-env candidates to impl candidates).
    pub(super) fn normalize_assuming(&mut self, ty: TyId, env: &[TraitRef]) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        self.ready_projections(ty);
        let nx = Norm {
            imp: None,
            env: Some(env),
            regions: false,
            binders: 0,
        };
        self.with_records(|out| out.normalize_at(ty, nx, &mut Work::new(), 0))
    }

    /// [`Self::normalize_assuming`] keeping the regions of the goals in
    /// the definitions they select ([`Typed::region_definition`]): a
    /// function body's signature (reads its lifetimes).
    pub(super) fn normalize_keeping(&mut self, ty: TyId, env: &[TraitRef]) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        self.ready_projections(ty);
        let nx = Norm {
            imp: None,
            env: Some(env),
            regions: true,
            binders: 0,
        };
        // While a proof records lifetime needs, a closure's output is its
        // signature's, its regions free ([`super::Typed::closure_outputs`]):
        // `x.iter().map(|y| y)` for `impl Iterator<Item = &'a u32>`, as
        // `chain`'s argument, or `collect::<V<Part<'_>>>()` of a closure
        // returning `Part<'_>`.
        let outer = self.out.closure_outputs;
        self.out.closure_outputs |= self.proofs.needs.is_some() || self.out.marks_values;
        let normal = self.with_records(|out| out.normalize_at(ty, nx, &mut Work::new(), 0));
        self.out.closure_outputs = outer;
        normal
    }

    /// Binds the parameters of impl `self_def` (definitions `params`)
    /// left unbound in `out` that its callable bounds' outputs name, in a
    /// use's region proof: erased as its selection bound them, or keeping
    /// regions ([`Typed::kept_callables`]).
    pub(super) fn bind_from_callables(
        &mut self,
        env: &[TraitRef],
        (self_def, params): (u32, &[u32]),
        out: &mut [TyId],
        keep: Option<&[Option<Region>]>,
    ) {
        if !self.out.marks_values || !self.out.impl_callables.contains_key(&self_def) {
            return;
        }
        let nx = Norm {
            imp: None,
            env: Some(env),
            regions: keep.is_some(),
            binders: 0,
        };
        self.with_records(|typed| match keep {
            Some(regions) => {
                typed.kept_callables(self_def, params, (out, regions), &mut |typed, t| {
                    Some(typed.normalize_at(t, nx, &mut Work::new(), 0))
                })
            }
            None => {
                typed.bind_callable_outputs(self_def, params, out, (nx, &mut Work::new(), 0));
            }
        });
    }

    /// Whether assumptions `env` hold another equality of associated
    /// type `def` over the inputs of equality `env[at]` with another
    /// value: the projection it decides is ambiguous wherever a use
    /// demands it (rustc E0284; the reference: `T: A<Out = u8>, T: A<Out
    /// = u16>` for `<T as A>::Out`). Values differing in lifetimes
    /// conflict too (`&'a u8`, `&'b u8`); ones naming projections
    /// compare in normal form (`<U as C>::Out` for `U: C<Out = u8>` is
    /// `u8`).
    pub(super) fn conflicting_equality(&mut self, env: &[TraitRef], at: usize) -> bool {
        let a = env[at];
        let n = self.out.types.list(a.targs).len();
        if n == 0 {
            return false;
        }
        let value = self.out.types.list(a.targs)[n - 1];
        for &b in env[at + 1..].iter().filter(|b| b.def == a.def) {
            let (x, y) = (self.out.types.list(a.targs), self.out.types.list(b.targs));
            if y.len() != n
                || y[n - 1] == value
                || !x[..n - 1]
                    .iter()
                    .zip(y)
                    .all(|(&p, &q)| same_erased(&self.out.types, p, q))
            {
                continue;
            }
            // A quantified one compares instantiated at the other's
            // application: renamed binders are one equality
            // (`alternative-reordered-slots`).
            let other = match super::quantified::ref_has_local(&self.out.types, &b) {
                true => {
                    let goal: Vec<TyId> = self.out.types.list(a.targs).to_vec();
                    let regions: Vec<Region> = self
                        .out
                        .types
                        .list(a.args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let b = self.instantiate_quantified(b, &goal[..n - 1], &regions);
                    self.out.types.list(b.targs)[n - 1]
                }
                false => y[n - 1],
            };
            if other == value {
                continue;
            }
            let types = &self.out.types;
            if !types.has_projections(value) && !types.has_projections(other) {
                return true;
            }
            if self.normalize_assuming(value, env) != self.normalize_assuming(other, env) {
                return true;
            }
        }
        false
    }
}

/// A canonical normalization's work: its remaining budget (projection
/// nodes visited) and the types it already normalized.
struct Work {
    budget: u32,
    memo: crate::names::FxMap<TyId, TyId>,
}

impl Work {
    fn new() -> Work {
        Work {
            budget: 100_000,
            memo: crate::names::FxMap::default(),
        }
    }
}

/// What a canonical normalization knows: the impl whose own application
/// selects itself, and the assumptions in scope when they are known.
#[derive(Clone, Copy)]
struct Norm<'e> {
    imp: Option<u32>,
    env: Option<&'e [TraitRef]>,
    /// Whether selected definitions keep the goal's regions.
    regions: bool,
    /// How many function and object binders the goal is under, counted where
    /// an impl's own lifetimes are kept ([`Norm::below`]).
    binders: u32,
}

impl Norm<'_> {
    /// The normalization of what is `levels` binders below.
    fn below(self, levels: u32) -> Self {
        let counted = self.regions && self.imp.is_some();
        Norm {
            binders: self.binders + if counted { levels } else { 0 },
            ..self
        }
    }
}

/// How many function binders deeper goal region arguments `goal` sit
/// than an assumption's `assumed` (the same bound regions shifted), or 0.
fn binder_shift(types: &super::ty::Types, assumed: List, goal: List) -> u32 {
    let pairs = types.list(assumed).iter().zip(types.list(goal));
    for (&a, &g) in pairs {
        if let (Some((d, i)), Some((e, j))) = (
            Region::from_raw(a).as_bound(),
            Region::from_raw(g).as_bound(),
        ) && i == j
            && e > d
        {
            return e - d;
        }
    }
    0
}

/// Whether where-clause template type `t` (over an impl's type
/// parameters, `known` by ordinal, and its lifetimes `bound(0, k)`) is
/// assumption type `a` but for regions, appending each impl lifetime's
/// index paired with the assumption's region. Interns nothing.
pub(super) fn template_pairs(
    types: &super::ty::Types,
    t: TyId,
    a: TyId,
    known: &[TyId],
    out: &mut Vec<(u32, Region)>,
) -> bool {
    let mut stack = vec![(t, a)];
    let lifetimes = |r: Region, s: Region, out: &mut Vec<(u32, Region)>| {
        if let Some((0, k)) = r.as_bound() {
            out.push((k, s));
        }
    };
    while let Some((t, a)) = stack.pop() {
        match (types.kind(t), types.kind(a)) {
            (TyKind::Param { index, .. }, _) => match known.get(index as usize) {
                Some(&k) if same_erased(types, k, a) => {}
                _ => return false,
            },
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: x,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: y,
                },
            ) if m == n => {
                lifetimes(r, s, out);
                stack.push((x, y));
            }
            (
                TyKind::Adt {
                    def: d,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: e,
                    args: s,
                    targs: y,
                },
            ) if d == e && types.list(x).len() == types.list(y).len() => {
                for (&p, &q) in types.list(r).iter().zip(types.list(s)) {
                    lifetimes(Region::from_raw(p), Region::from_raw(q), out);
                }
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&p, &q)| (p, q)),
                );
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&p, &q)| (p, q)),
                );
            }
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) if m == n => stack.push((x, y)),
            (TyKind::Slice(x), TyKind::Slice(y)) => stack.push((x, y)),
            _ if same_erased(types, t, a) => {}
            _ => return false,
        }
    }
    true
}

/// Whether `a` and `b` are the same type up to regions, without interning
/// the erased types (the semantic view's type order). Uses an iterative
/// worklist with lazy pair deduplication so shared type DAGs take linear
/// work in the number of distinct pairs rather than exponential recursion.
pub(super) fn same_erased(types: &super::ty::Types, a: TyId, b: TyId) -> bool {
    if a == b || !(types.has_regions(a) || types.has_regions(b)) {
        return a == b;
    }
    let mut stack: Short<(TyId, TyId), 16> = Short::of(&[(a, b)], (a, b));
    let mut seen: Option<FxSet<(TyId, TyId)>> = None;
    let mut steps = 0usize;
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        if !(types.has_regions(x) || types.has_regions(y)) {
            return false;
        }
        steps += 1;
        if steps > 16 {
            let set = seen.get_or_insert_with(FxSet::default);
            if !set.insert((x, y)) {
                continue;
            }
        }
        if !same_erased_step(types, x, y, &mut stack) {
            return false;
        }
    }
    true
}

/// Bounded variant of [`same_erased`] sharing `work`/`limit` and `seen`
/// scratch across a larger header-unification query. Returns `Err(())` if
/// `*work` exceeds `limit`.
pub(super) fn same_erased_bounded(
    types: &super::ty::Types,
    a: TyId,
    b: TyId,
    work: &mut usize,
    limit: usize,
    seen: &mut FxMap<(TyId, TyId), ()>,
) -> Result<bool, ()> {
    if a == b || !(types.has_regions(a) || types.has_regions(b)) {
        return Ok(a == b);
    }
    let mut stack: Short<(TyId, TyId), 16> = Short::of(&[(a, b)], (a, b));
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        if !(types.has_regions(x) || types.has_regions(y)) {
            return Ok(false);
        }
        if seen.contains_key(&(x, y)) {
            continue;
        }
        *work += 1;
        if *work > limit {
            return Err(());
        }
        seen.insert((x, y), ());
        if !same_erased_step(types, x, y, &mut stack) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Checks one pair `(a, b)` of [`same_erased`] / [`same_erased_bounded`]
/// and pushes child pairs onto `stack`.
fn same_erased_step(
    types: &super::ty::Types,
    a: TyId,
    b: TyId,
    stack: &mut Short<(TyId, TyId), 16>,
) -> bool {
    let push_lists = |x: List, y: List, stack: &mut Short<(TyId, TyId), 16>| {
        let (x, y) = (types.list(x), types.list(y));
        if x.len() != y.len() {
            return false;
        }
        for (&p, &q) in x.iter().zip(y) {
            stack.push((p, q));
        }
        true
    };
    match (types.kind(a), types.kind(b)) {
        (TyKind::Tuple(x), TyKind::Tuple(y)) => push_lists(x, y, stack),
        (
            TyKind::Array {
                elem: e,
                len_lo: l,
                len_hi: h,
            },
            TyKind::Array {
                elem: f,
                len_lo: m,
                len_hi: i,
            },
        ) => {
            if l != m || h != i {
                return false;
            }
            stack.push((e, f));
            true
        }
        (TyKind::ArrayN { elem: e, len: l }, TyKind::ArrayN { elem: f, len: m }) => {
            stack.push((e, f));
            stack.push((l, m));
            true
        }
        (TyKind::Slice(e), TyKind::Slice(f)) => {
            stack.push((e, f));
            true
        }
        // An object's regions (its own lifetime arguments and bound) are
        // erased too, so is its binder's region count.
        (
            TyKind::Dynamic {
                shape: s, targs: x, ..
            },
            TyKind::Dynamic {
                shape: t, targs: y, ..
            },
        ) => types.same_erased_shape(s, t) && push_lists(x, y, stack),
        (
            TyKind::Pointer {
                mutable: m,
                pointee: p,
            },
            TyKind::Pointer {
                mutable: n,
                pointee: q,
            },
        )
        | (
            TyKind::Reference {
                mutable: m,
                referent: p,
                ..
            },
            TyKind::Reference {
                mutable: n,
                referent: q,
                ..
            },
        ) => {
            if m != n {
                return false;
            }
            stack.push((p, q));
            true
        }
        (
            TyKind::Function {
                binders: h,
                is_unsafe: u,
                c_abi: c,
                params: p,
                result: r,
            },
            TyKind::Function {
                binders: k,
                is_unsafe: v,
                c_abi: d,
                params: q,
                result: t,
            },
        ) => {
            if (u, c) != (v, d) || (h != k && types.keeps_binders()) {
                return false;
            }
            stack.push((r, t));
            push_lists(p, q, stack)
        }
        (
            TyKind::FnItem {
                def: d, targs: x, ..
            },
            TyKind::FnItem {
                def: e, targs: y, ..
            },
        )
        | (
            TyKind::Adt {
                def: d, targs: x, ..
            },
            TyKind::Adt {
                def: e, targs: y, ..
            },
        )
        | (
            TyKind::Projection {
                def: d, targs: x, ..
            },
            TyKind::Projection {
                def: e, targs: y, ..
            },
        ) => d == e && push_lists(x, y, stack),
        // The rest are their interned identities.
        _ => false,
    }
}

impl super::Typed {
    /// `ty` with every projection over a complete application that one
    /// impl's header matches replaced by that impl's definition.
    pub fn normalize(&mut self, ty: TyId) -> TyId {
        self.normalize_with(ty, None)
    }

    /// [`Self::normalize`], where impl `imp`'s own application (by
    /// identity) selects `imp` (its header is not yet indexed).
    pub fn normalize_with(&mut self, ty: TyId, imp: Option<u32>) -> TyId {
        if !self.types.has_projections(ty) {
            return ty;
        }
        self.normalize_at(
            ty,
            Norm {
                imp,
                env: None,
                regions: false,
                binders: 0,
            },
            &mut Work::new(),
            0,
        )
    }

    /// [`Self::normalize_with`] keeping the goals' regions in the
    /// definitions they select (a declaration's normal form).
    pub fn normalize_kept(&mut self, ty: TyId, imp: Option<u32>) -> TyId {
        self.normalize_regions(ty, (imp, None))
    }

    /// [`Self::normalize_kept`] under the assumptions `env`.
    pub fn normalize_kept_under(&mut self, ty: TyId, imp: Option<u32>, env: &[TraitRef]) -> TyId {
        self.normalize_regions(ty, (imp, Some(env)))
    }

    fn normalize_regions(
        &mut self,
        ty: TyId,
        (imp, env): (Option<u32>, Option<&[TraitRef]>),
    ) -> TyId {
        if !self.types.has_projections(ty) {
            return ty;
        }
        let nx = Norm {
            imp,
            env,
            regions: true,
            binders: 0,
        };
        self.normalize_at(ty, nx, &mut Work::new(), 0)
    }

    fn normalize_list(&mut self, list: List, nx: Norm<'_>, w: &mut Work, depth: u32) -> List {
        let mut items = super::ty::Items::of(self.types.list(list));
        for at in 0..items.as_slice().len() {
            let t = items.as_slice()[at];
            items.as_mut_slice()[at] = self.normalize_at(t, nx, w, depth);
        }
        self.types.intern_list(items.as_slice())
    }

    /// `depth` counts the definitions substituted on the way to `ty`: past
    /// [`PROJECTION_DEPTH`] (or the work budget) the projection stays and
    /// [`Self::normalize_overflow`] is set, as rustc's recursion limit
    /// stops a cyclic or ever-growing definition (E0275).
    ///
    /// A type is normalized once per call ([`Work::memo`]): a definition
    /// naming one projection twice (`type Out = (<S1 as Tr>::Out, <S1 as
    /// Tr>::Out)`, each level doubling) otherwise took work exponential
    /// in its levels, and the budget made 16 levels an overflow rustc
    /// accepts. A result that overflowed is not kept.
    fn normalize_at(&mut self, ty: TyId, nx: Norm<'_>, w: &mut Work, depth: u32) -> TyId {
        if !self.types.has_projections(ty) {
            return ty;
        }
        // A value under more binders names the impl's lifetimes otherwise.
        let shared = nx.binders == 0;
        if shared && let Some(&done) = w.memo.get(&ty) {
            return done;
        }
        if w.budget == 0 {
            self.normalize_overflow = true;
            return ty;
        }
        w.budget -= 1;
        let before = std::mem::replace(&mut self.normalize_overflow, false);
        let out = self.normalize_kind(ty, nx, w, depth);
        if shared && !self.normalize_overflow {
            w.memo.insert(ty, out);
        }
        self.normalize_overflow |= before;
        out
    }

    /// One step of [`Self::normalize_at`] on `ty`'s outer kind.
    fn normalize_kind(&mut self, ty: TyId, nx: Norm<'_>, w: &mut Work, depth: u32) -> TyId {
        let kind = match self.types.kind(ty) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let targs = self.normalize_list(targs, nx, w, depth);
                let kept = args == List::EMPTY && self.keeps_value((def, owner), targs, nx);
                if kept && let Some(value) = self.types.known_value(def, targs) {
                    return value;
                }
                if depth >= PROJECTION_DEPTH {
                    self.normalize_overflow = true;
                    return self.types.intern(TyKind::Projection {
                        def,
                        owner,
                        args,
                        targs,
                    });
                }
                return match self.select_projection(def, owner, (args, targs), nx, (w, depth)) {
                    Some(t) => {
                        let value = self.normalize_at(t, nx, w, depth + 1);
                        if kept && !self.normalize_overflow && self.types.is_steady(value) {
                            self.types.set_known_value(def, targs, value);
                        }
                        value
                    }
                    None => self.types.intern(TyKind::Projection {
                        def,
                        owner,
                        args,
                        targs,
                    }),
                };
            }
            TyKind::Opaque { id, args, targs } => TyKind::Opaque {
                id,
                args,
                targs: self.normalize_list(targs, nx, w, depth),
            },
            // A normalized closure application states its normalized
            // environment, which its layout reads (native-order).
            TyKind::Closure { id, args, targs } => {
                let targs = self.normalize_list(targs, nx, w, depth);
                let fields = self.types.closure_fields(id, targs);
                let fields = self.normalize_list(fields, nx, w, depth);
                self.types.state_closure_env(id, targs, fields);
                TyKind::Closure { id, args, targs }
            }
            TyKind::Tuple(items) => {
                let items = self.normalize_list(items, nx, w, depth);
                TyKind::Tuple(items)
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.normalize_at(elem, nx, w, depth),
                len_lo,
                len_hi,
            },
            TyKind::ArrayN { elem, len } => {
                let elem = self.normalize_at(elem, nx, w, depth);
                let len = self.normalize_at(len, nx, w, depth);
                return self.types.array_of(elem, len);
            }
            TyKind::Slice(elem) => TyKind::Slice(self.normalize_at(elem, nx, w, depth)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.normalize_at(base, nx, w, depth),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.normalize_at(pointee, nx, w, depth),
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.normalize_at(referent, nx, w, depth),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: self.normalize_list(params, nx.below(1), w, depth),
                result: self.normalize_at(result, nx.below(1), w, depth),
            },
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => TyKind::FnItem {
                def,
                sig: self.normalize_at(sig, nx, w, depth),
                args,
                targs: self.normalize_list(targs, nx, w, depth),
            },
            TyKind::Adt { def, args, targs } => TyKind::Adt {
                def,
                args,
                targs: self.normalize_list(targs, nx, w, depth),
            },
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let levels = self.types.object_level(self.types.list(shape));
                TyKind::Dynamic {
                    shape,
                    args,
                    targs: self.normalize_list(targs, nx.below(levels), w, depth),
                    region,
                }
            }
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::ConstValue { .. } => return ty,
        };
        self.types.intern(kind)
    }

    /// Whether associated type `def` of trait `owner` over `targs` has one
    /// value in the crate or in its bodies ([`super::settled`]): its
    /// application is settled, or steady where regions are erased, and no
    /// assumption could decide it.
    fn keeps_value(&self, (def, owner): (u32, u32), targs: List, nx: Norm<'_>) -> bool {
        let assumed =
            |a: &TraitRef| (a.def == def || a.def == owner) && self.types.is_closed_assumption(a);
        self.keeps_answers()
            && (self.types.list(targs).iter())
                .all(|&t| self.types.is_settled(t) || !nx.regions && self.types.is_steady(t))
            && !(nx.regions && self.types.settled.instances)
            && nx.imp.is_none()
            && !nx.env.is_some_and(|env| env.iter().any(assumed))
    }

    /// Whether selection's answers are kept: the crate's impls and predicates
    /// are indexed, nothing is recording selections or wanted traits, and no
    /// unassumed probe is active.
    pub(super) fn keeps_answers(&self) -> bool {
        self.types.settled.kept
            && self.selections.is_none()
            && self.wanted.is_none()
            && self.wanted_traits.is_none()
            && !self.unassumed
    }

    /// Normalizes the projection field types of the records' fields from
    /// `from` in place, regions of substituted definitions erased:
    /// layouts, cleanup and lowering read a projection field as its
    /// definition. The normalization reads the records themselves (a
    /// built-in `DiscriminantKind` projection its enum's discriminant
    /// type). A closure's output is its result (`last:
    /// Option<F::Output>`). Returns the normalized types that changed.
    pub fn normalize_fields(&mut self, from: usize) -> Vec<TyId> {
        let outer = std::mem::replace(&mut self.concrete_outputs, true);
        let mut changed = Vec::new();
        for at in from..self.adts.fields.len() {
            let ty = self.adts.fields[at].ty;
            if self.types.has_projections(ty) {
                let n = self.normalize(ty);
                if n != ty {
                    changed.push(n);
                }
                self.adts.fields[at].ty = n;
            }
        }
        self.concrete_outputs = outer;
        changed
    }

    /// Creates the records' aggregate instance records
    /// ([`super::adt::Adts::instantiate`]) with their projection fields
    /// normalized, then the records each changed field holds by value,
    /// until no new record's field changes. A normalized field's types
    /// behind references wait for a later pass: rescanning every type
    /// the normalization interned grew `type Out = &'static W<X<(T,)>>`
    /// one instance per round until the record limit (11 s, rejected
    /// where rustc accepts).
    pub fn instantiate_own_records(&mut self) -> TResult<()> {
        if self.adts.scanned >= self.types.len() {
            return Ok(());
        }
        let mut from = self.adts.fields.len();
        let scan = self.adts.scanned;
        self.adts.instantiate(&mut self.types)?;
        loop {
            let changed = self.normalize_fields(from);
            if changed.is_empty() {
                super::tails::settle_instance_sizes(&mut self.types, &self.adts, scan);
                return Ok(());
            }
            from = self.adts.fields.len();
            self.adts.instantiate_storage(&mut self.types, &changed)?;
        }
    }

    /// The built-in `Pointee` metadata of `targs`' `S`, or the one of the
    /// parameter its tail ends in; `None` for `S` itself (rigid).
    fn metadata_projection(
        &mut self,
        def: u32,
        owner: u32,
        (args, targs): (List, List),
    ) -> Option<TyId> {
        let subject = *self.types.list(targs).first()?;
        match super::pointee::metadata(&mut self.types, &self.adts, subject) {
            super::pointee::Metadata::Known(value) => Some(value),
            super::pointee::Metadata::Rigid(t) if t == subject => None,
            super::pointee::Metadata::Rigid(t) => {
                let targs = self.types.intern_list(&[t]);
                Some(self.types.intern(TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                }))
            }
        }
    }

    /// `<S as DiscriminantKind>::Discriminant` of `targs`' `S`.
    fn discriminant_projection(&self, targs: List) -> Option<TyId> {
        let subject = *self.types.list(targs).first()?;
        super::pointee::discriminant(&self.types, &self.adts, subject)
    }

    /// The types of `list`, each with its regions erased, in order.
    fn erased_list(&mut self, list: List) -> Short<TyId, 16> {
        let mut items = Short::<TyId, 16>::of(self.types.list(list), NONE);
        for t in items.iter_mut() {
            *t = self.types.erase_regions(*t);
        }
        items
    }

    /// The definition of associated type `def` of trait `owner` that the
    /// impl matching `targs` gives, its parameters substituted (regions
    /// erased); `None` when no single impl header matches, or the match
    /// rests on a parameter (a rigid projection).
    fn select_projection(
        &mut self,
        def: u32,
        owner: u32,
        (args, targs): (List, List),
        nx: Norm<'_>,
        (w, depth): (&mut Work, u32),
    ) -> Option<TyId> {
        // An assumed equality over these arguments gives its value.
        if let Some(value) = self.assumed_projection_value(def, (args, targs), nx) {
            return Some(value);
        }
        if let Some(decided) = self.application_output(def, owner, targs) {
            return decided;
        }
        if super::pointee::is_pointee(&self.traits, owner) {
            return self.metadata_projection(def, owner, (args, targs));
        }
        if super::pointee::is_discriminant_kind(&self.traits, owner) {
            return self.discriminant_projection(targs);
        }
        // A source core's built-in callable output.
        if let Some(output) =
            super::callsource::builtin_output(&mut self.types, &self.traits, owner, targs)
        {
            return Some(output);
        }
        if self.concrete_outputs {
            let normal = &mut |this: &mut Self, t| this.normalize_at(t, nx, w, depth + 1);
            if let Some(output) = self.callable_result(owner, targs, normal) {
                return Some(output);
            }
        }
        // A closure's where its regions are marked, and a generated
        // body's.
        if let Some(value) = self.marked_output(owner, targs) {
            return Some(value);
        }
        if let Some(value) = self.generated_projection(def, owner, targs) {
            return Some(value);
        }
        let normal = &mut |this: &mut Self, t| this.normalize_at(t, nx, w, depth + 1);
        if let Some(value) = self.async_call_projection(def, owner, targs, normal) {
            return Some(value);
        }
        // A library operator trait's `Output` for a primitive `Self` is
        // the library's implementation's.
        if let Some(t) = self.library_traits.get(&owner).copied()
            && let Some(&s) = self.types.list(targs).first()
            && matches!(self.types.kind(s), TyKind::Prim(_))
        {
            let rhs = self.types.list(targs).get(1).copied();
            if let Some(output) = super::libtraits::primitive_op_output(&self.types, t.kind, s, rhs)
            {
                return Some(output);
            }
        }
        // An opaque `Self` normalizes through its published equalities
        // alone; an object `Self` through its equalities.
        let normal = &mut |this: &mut Self, t| this.normalize_at(t, nx, w, depth + 1);
        if let Some(value) = self.self_equality_value((def, owner), (args, targs), normal) {
            return value;
        }
        // A family's own arguments follow the trait application; the
        // impl is selected by the application and its definition takes
        // both.
        let (ra, ta) = self.types.family_split(def, args, targs);
        let (fam_r, fam_t): (Vec<u32>, Vec<TyId>) = (
            self.types.list(args)[ra..].to_vec(),
            self.types.list(targs)[ta..].to_vec(),
        );
        let (args, targs) = match fam_r.is_empty() && fam_t.is_empty() {
            true => (args, targs),
            false => {
                let (r, t) = (
                    self.types.list(args)[..ra].to_vec(),
                    self.types.list(targs)[..ta].to_vec(),
                );
                (self.types.intern_list(&r), self.types.intern_list(&t))
            }
        };
        let family = (&fam_r[..], &fam_t[..]);
        // A declaration probe that keeps its erased goal erases a family's
        // own type arguments first, whatever decides it
        // (`forwarding/method-nested`: the trait's own `<Self as
        // Lending>::Ref<'1, for<'b> fn(&'b u8, &'1 u8)>` interns
        // `fn(&'static u8, &'static u8)`).
        if self.open_candidates
            && self.semantic_values
            && !self.fresh_quiet
            && self
                .types
                .list(targs)
                .first()
                .is_some_and(|&s| !matches!(self.types.kind(s), TyKind::Projection { .. }))
        {
            for &t in family.1 {
                self.types.erase_regions(t);
            }
        }
        // An assumption of the trait over these arguments decides first:
        // the projection stays rigid. A global one does not shadow the
        // impls (rustc: `where S<u8>: Tr` still normalizes).
        if let Some(env) = nx.env
            && env.iter().any(|a| {
                a.def == owner && !self.types.is_global(a.args, a.targs) && {
                    let (x, y) = (self.types.list(a.targs), self.types.list(targs));
                    x.len() == y.len()
                        && x.iter()
                            .zip(y)
                            .all(|(&p, &q)| same_erased(&self.types, p, q))
                }
            })
        {
            return None;
        }
        let goal = Short::<TyId, 16>::of(self.types.list(targs), NONE);
        // A type alias's goal over a projection its parameters left rigid
        // selects nothing (`type F<T> = <(<W<T> as A>::Out,) as A>::Out`
        // stays rigid under `impl<X: Copy> A for W<X>` and `impl<Y> A for
        // (Y,)`).
        if self.unassumed && goal.iter().any(|&t| self.types.has_projections(t)) {
            return None;
        }
        // A declaration probe's goal naming type parameters opens every
        // candidate of its head before matching, and keeps its erased
        // form unless its `Self` is a projection (projection: `<W<T> as
        // A<'b>>::Out` opens `W<&'2 u8>` and keeps `W<(&'static u8,
        // T)>`, `g1`, `h2`; a concrete goal opens only its match, `c1`,
        // and keeps its erased form, `h1`).
        let probe = self.open_candidates && self.semantic_values && !self.fresh_quiet;
        let open = probe && goal.iter().any(|&t| self.types.has_params(t));
        let keep = probe
            && goal
                .first()
                .is_some_and(|&s| !matches!(self.types.kind(s), TyKind::Projection { .. }));
        // The semantic view keeps no erased goal when no impl matches
        // (`member-nested-lifetime`: no `<T as A>::Out` for a nested rigid
        // projection's `Self`).
        let mark = (self.semantic_values && !keep).then(|| self.types.mark());
        let erased = self.erased_list(targs);
        if let Some(own) = nx.imp {
            let tref = self.traits.impls[own as usize].tref;
            let mine = self.erased_list(tref.targs);
            if tref.def == owner
                && (mine[..] == erased[..] || self.own_header(tref.targs, &goal, nx, (w, depth)))
            {
                let self_def = self.traits.impls[own as usize].self_def;
                let mut terms: Vec<TyId> =
                    self.params_of(self_def).iter().map(|p| p.term).collect();
                if nx.regions {
                    let own_term = &mut |_: &mut Self, _| None;
                    let matched = (&terms[..], Some(nx.binders), family);
                    return self.region_definition(own, def, args, &goal, matched, own_term);
                }
                terms.extend_from_slice(family.1);
                return self.assoc_definition(own, def, &terms, family.0);
            }
        }
        let self_ty = *goal.first()?;
        if open && let Some(key) = super::traits::head_key(&self.types, self_ty) {
            for candidate in self.region_headers(owner, key) {
                self.open_header(candidate);
            }
        }
        let impls = self.traits.candidates(&self.types, owner, self_ty);
        let mut found: Vec<(u32, Vec<TyId>)> = Vec::new();
        for candidate in impls {
            let (self_def, tref) = {
                let i = &self.traits.impls[candidate as usize];
                (i.self_def, i.tref)
            };
            let mut params = Short::<u32, 16>::new(NONE);
            params.extend(self.params_of(self_def).iter().map(|p| p.def));
            let mut out = Short::<TyId, 16>::new(NONE);
            out.extend(std::iter::repeat_n(NONE, params.len()));
            let templates = Short::<TyId, 16>::of(self.types.list(tref.targs), NONE);
            let mut deferred = Vec::new();
            if templates.len() != goal.len()
                || !templates.iter().zip(erased.iter()).all(|(&tpl, &g)| {
                    super::traits::match_deferring(
                        &mut self.types,
                        tpl,
                        g,
                        &params,
                        &mut out,
                        &mut deferred,
                    )
                })
            {
                continue;
            }
            if out.contains(&NONE) {
                self.bind_equalities_at(self_def, &params, &mut out, nx, (w, depth + 1));
            }
            // A header projection over the impl's parameters is its normal
            // form under the arguments the rest of the header bound: a
            // rigid alias of the goal's application, or its definition
            // (`projected-lifetime-headers`: `impl<'de, A: Seq<'de>>
            // Convert<'de, A::Error> for D<A>` applies to `<D<A> as
            // Convert<'de, A::Error>>` and to `<D<S> as Convert<'static,
            // u16>>`, not to `<D<S> as Convert<'static, u8>>`).
            if !deferred.is_empty()
                && (out.contains(&NONE) || !self.deferred_normal(&deferred, &out, nx, (w, depth)))
            {
                continue;
            }
            // A parameter `Self` matched by a blanket impl is the
            // parameter's assumption's to decide (rigid) unless the
            // assumptions are known (and none applied above).
            if nx.env.is_none() && super::traits::head_key(&self.types, self_ty).is_none() {
                if let Some(mark) = mark {
                    self.types.rollback(mark);
                }
                return None;
            }
            found.push((candidate, out.to_vec()));
        }
        if found.is_empty() {
            if let Some(mark) = mark {
                self.types.rollback(mark);
            }
            return None;
        }
        // Several headers: the unique one whose where-clauses may hold
        // (`rigid-candidate-headers`) and whose sized parameters take no
        // unsized tail (`tail-overlap`: `<str as K>::O` beside `impl<T> K
        // for T`), as [`Typed::pick_candidate`] selects.
        if found.len() > 1 {
            found.retain(|(imp, out)| {
                let self_def = self.traits.impls[*imp as usize].self_def;
                !out.contains(&NONE)
                    && self.sized_args_hold(self_def, out)
                    && match nx.env {
                        Some(env) => self.where_may_hold_under(*imp, out, env),
                        None => self.where_may_hold(*imp, out),
                    }
            });
            // One another specializes does not apply
            // ([`super::specialize`]).
            self.traits.drop_specialized(&mut found, |f| f.0);
            if found.len() > 1 && self.traits.spec_parent.is_empty() {
                let at = self.unsettled_definer(&found, def)?;
                found.swap(0, at);
                found.truncate(1);
            }
            if found.len() != 1 {
                return None;
            }
        }
        let (candidate, out) = found.pop()?;
        if out.contains(&NONE) {
            return None;
        }
        if self.unassumed && !self.where_closed(candidate, &out) {
            return None;
        }
        if let Some(sel) = &mut self.selections {
            sel.push(candidate);
        }
        if nx.regions {
            // An equality's projection's normal form, `None` on overflow
            // ([`Typed::kept_equalities`]).
            let mut normal = |typed: &mut Self, projection: TyId| {
                let outer = std::mem::replace(&mut typed.normalize_overflow, false);
                let normal = typed.normalize_at(projection, nx, &mut *w, depth + 1);
                let overflow = typed.normalize_overflow;
                typed.normalize_overflow |= outer;
                (!overflow).then_some(normal)
            };
            return self.region_definition(
                candidate,
                def,
                args,
                &goal,
                (&out, None, family),
                &mut normal,
            );
        }
        let mut out = out;
        out.extend_from_slice(family.1);
        self.assoc_definition(candidate, def, &out, family.0)
    }

    /// Whether the header types `header` of the impl whose member is read
    /// name `goal` in their normal form: an alias's omitted argument is a
    /// projection there (`impl<'a, T> Scale for View<'a, T>` of `Slice<S,
    /// T = <S as Raw>::Elem>`, `aliased-views`).
    fn own_header(
        &mut self,
        header: List,
        goal: &[TyId],
        nx: Norm<'_>,
        (w, depth): (&mut Work, u32),
    ) -> bool {
        let header = Short::<TyId, 16>::of(self.types.list(header), NONE);
        if header.len() != goal.len() || !header.iter().any(|&t| self.types.has_projections(t)) {
            return false;
        }
        let nx = Norm { imp: None, ..nx };
        header.iter().zip(goal).all(|(&template, &actual)| {
            let normal = match self.types.has_projections(template) {
                true => self.normalize_at(template, nx, &mut *w, depth + 1),
                false => template,
            };
            same_erased(&self.types, normal, actual)
        })
    }

    /// Whether each header projection a match set aside
    /// ([`super::traits::match_deferring`]) normalizes, under the impl's
    /// arguments `out` and `nx`'s environment, to its erased counterpart
    /// in the goal (rustc's normalized impl header).
    fn deferred_normal(
        &mut self,
        deferred: &[(TyId, TyId)],
        out: &[TyId],
        nx: Norm<'_>,
        (w, depth): (&mut Work, u32),
    ) -> bool {
        for &(template, actual) in deferred {
            let t = self.types.subst(
                template,
                Subst {
                    regions: None,
                    types: out,
                },
            );
            let outer = std::mem::replace(&mut self.normalize_overflow, false);
            let normal = self.normalize_at(t, nx, &mut *w, depth + 1);
            let overflow = std::mem::replace(&mut self.normalize_overflow, outer);
            if overflow || !same_erased(&self.types, normal, actual) {
                return false;
            }
        }
        true
    }

    /// The value an assumed equality over the arguments `(args, targs)`
    /// gives projection `def` under `nx`'s environment: instantiated at
    /// the goal when quantified, and shifted under the goal's function
    /// pointer binders when regions are kept.
    fn assumed_projection_value(
        &mut self,
        def: u32,
        (args, targs): (List, List),
        nx: Norm<'_>,
    ) -> Option<TyId> {
        let env = nx.env?;
        let n = self.types.list(targs).len();
        for a in env.iter().filter(|a| a.def == def) {
            let (x, y) = (self.types.list(a.targs), self.types.list(targs));
            if x.len() == n + 1
                && x[..n]
                    .iter()
                    .zip(y)
                    .all(|(&p, &q)| same_erased(&self.types, p, q))
            {
                let mut value = x[n];
                // A quantified one is instantiated at the goal.
                let quantified = super::quantified::ref_has_local(&self.types, a);
                if !quantified && self.traits.quantified_refs.get(a) == Some(&0) {
                    self.fresh_empty_assumption(a, args, targs);
                }
                if quantified {
                    self.fresh_assumption(a, env, targs);
                    let goal: Vec<TyId> = self.types.list(targs).to_vec();
                    let regions: Vec<Region> = self
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let inst =
                        super::quantified::instantiate_in(&mut self.types, *a, &goal, &regions);
                    value = self.types.list(inst.targs)[n];
                }
                // Kept regions: a goal under function pointer binders
                // takes the value shifted under them
                // (`equal-results-distinct-subjects`: `fn(T::Out)`).
                let shift = match nx.regions && !quantified {
                    true => binder_shift(&self.types, a.args, args),
                    false => 0,
                };
                return Some(match shift {
                    // The view lists what an assumption gives.
                    0 => {
                        if !self.types.quiet {
                            self.types.reveal_parts(value);
                        }
                        value
                    }
                    k => self.types.shift(value, k),
                });
            }
        }
        None
    }

    /// The value an opaque or object `Self` of projection `def` of trait
    /// `owner` gives through its own published equalities, `Some(None)`
    /// when an opaque one whose bounds name the trait has none (the
    /// projection stays rigid); `None` for any other `Self`, which impl
    /// selection decides. An object's equality has its arguments `normal`:
    /// `dyn B<X>` with `trait B<X: Own>: A<X::In>` is an `A<u16>` where `X:
    /// Own<In = u16>`.
    fn self_equality_value(
        &mut self,
        (def, owner): (u32, u32),
        (args, targs): (List, List),
        normal: &mut dyn FnMut(&mut Self, TyId) -> TyId,
    ) -> Option<Option<TyId>> {
        // An opaque `Self` normalizes through its published equalities;
        // without one the projection stays rigid. A trait they do not
        // name is an impl's ([`super::body::Body::normalize_one`]).
        if let Some(&s) = self.types.list(targs).first()
            && matches!(self.types.kind(s), TyKind::Opaque { .. })
        {
            let n = self.types.list(targs).len();
            let refs = self.opaque_refs(s);
            for a in refs.iter().filter(|a| a.def == def) {
                let (x, y) = (self.types.list(a.targs), self.types.list(targs));
                if x.len() == n + 1
                    && x[..n]
                        .iter()
                        .zip(y)
                        .all(|(&p, &q)| same_erased(&self.types, p, q))
                {
                    // A quantified one is instantiated at the goal
                    // (`gat-result`: `<opaque as Get>::V<'1>` is `&'1
                    // u8`).
                    if super::quantified::ref_has_local(&self.types, a) {
                        let goal: Vec<TyId> = y.to_vec();
                        let regions: Vec<Region> = self
                            .types
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        let inst =
                            super::quantified::instantiate_in(&mut self.types, *a, &goal, &regions);
                        return Some(Some(self.types.list(inst.targs)[n]));
                    }
                    return Some(Some(x[n]));
                }
            }
            return self.opaque_bounds_name(s, owner).then_some(None);
        }
        // An object `Self` through its equalities.
        if let Some(&s) = self.types.list(targs).first()
            && matches!(self.types.kind(s), TyKind::Dynamic { .. })
        {
            let n = self.types.list(targs).len();
            // A quantified object's binder is instantiated by the
            // projection's lifetimes (`quantified-result-escape`) and
            // type arguments (`<dyn Fn(&str) -> &str as FnOnce<(&'1
            // str,)>>::Output` is `&'1 str`).
            let quantified = self.types.dyn_quantifies(s);
            let refs = self.object_refs_in(s, quantified);
            for a in refs.iter().filter(|a| a.def == def) {
                let mut a = *a;
                let items = self.types.list(a.targs);
                if items.iter().any(|&t| self.types.has_projections(t)) {
                    let mut items = items.to_vec();
                    for t in items.iter_mut().skip(1) {
                        *t = normal(self, *t);
                    }
                    a.targs = self.types.intern_list(&items);
                }
                let (x, y) = (self.types.list(a.targs), self.types.list(targs));
                if x.len() == n + 1
                    && x[..n]
                        .iter()
                        .zip(y)
                        .all(|(&p, &q)| same_erased(&self.types, p, q))
                {
                    if quantified && super::quantified::ref_has_local(&self.types, &a) {
                        let goal: Vec<TyId> = y.to_vec();
                        let regions: Vec<Region> = self
                            .types
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        let inst =
                            super::quantified::instantiate_in(&mut self.types, a, &goal, &regions);
                        return Some(self.types.list(inst.targs).last().copied());
                    }
                    return Some(Some(x[n]));
                }
            }
        }
        None
    }

    /// Binds the parameters of impl `self_def` (definitions `params`)
    /// left unbound in `out` that its associated equalities fix
    /// ([`Typed::equality_bindings`]): each value template matched
    /// against its projection's concrete normal form.
    pub fn bind_equalities(&mut self, self_def: u32, params: &[u32], out: &mut [TyId]) {
        let nx = Norm {
            imp: None,
            env: None,
            regions: false,
            binders: 0,
        };
        self.bind_equalities_at(self_def, params, out, nx, (&mut Work::new(), 1));
    }

    /// [`Self::bind_equalities`] under normalization `nx`, `depth`
    /// definitions deep. A cyclic or growing equality (`where
    /// Flat<Flat<I>>: It<Item = U>`) overflows: it binds nothing and the
    /// overflow propagates, as does a projection that stays closed and
    /// unnormalized (binding the overflowed projection restarted the
    /// chain one level deeper until the work budget, 25 s and 2.4 GB for
    /// three such equalities, and overflowed the semantic view's stack).
    fn bind_equalities_at(
        &mut self,
        self_def: u32,
        params: &[u32],
        out: &mut [TyId],
        nx: Norm<'_>,
        (w, depth): (&mut Work, u32),
    ) {
        loop {
            let pending = self.equality_bindings(self_def, out);
            let before = out.iter().filter(|&&t| t == NONE).count();
            for (value, projection) in pending {
                let outer = std::mem::replace(&mut self.normalize_overflow, false);
                let normal = self.normalize_at(projection, nx, w, depth);
                let overflow = self.normalize_overflow;
                self.normalize_overflow |= outer;
                if overflow {
                    return;
                }
                // A generic closure's output under its arguments may name
                // their projections (core's `StepBy::spec_fold`:
                // `from_fn(nth(..))` yields `Option<<I as Iterator>::Item>`).
                let called = self.closure_output(normal, &mut |this: &mut Self, t| {
                    this.normalize_at(t, nx, w, depth)
                });
                let normal = match called {
                    Some(output) => self.normalize_at(output, nx, w, depth),
                    None => normal,
                };
                if self.types.has_projections(normal) && !self.types.has_params(normal) {
                    continue;
                }
                let normal = self.types.erase_regions(normal);
                let mut bound = out.to_vec();
                if binds(&mut self.types, (value, normal), params, &mut bound) {
                    out.copy_from_slice(&bound);
                }
            }
            self.bind_callable_outputs(self_def, params, out, (nx, w, depth));
            if out.iter().filter(|&&t| t == NONE).count() == before {
                return;
            }
        }
    }

    /// Binds the output parameters impl `self_def`'s callable bounds fix
    /// once their subjects are bound (`impl<B, F: FnMut(u8) -> B>` with
    /// `F` a function item: `B` is its result), as an equality's value
    /// is bound ([`Self::bind_equalities_at`]).
    fn bind_callable_outputs(
        &mut self,
        self_def: u32,
        params: &[u32],
        out: &mut [TyId],
        (nx, w, depth): (Norm<'_>, &mut Work, u32),
    ) {
        let Some(bounds) = self.impl_callables.get(&self_def).cloned() else {
            return;
        };
        for c in bounds {
            let TyKind::Function { result, .. } = self.types.kind(c.sig) else {
                continue;
            };
            if !self.types.has_params(result) {
                continue;
            }
            let TyKind::Param { index, .. } = self.types.kind(c.subject) else {
                continue;
            };
            let Some(&subject) = out.get(index as usize).filter(|&&t| t != NONE) else {
                continue;
            };
            let Some(actual) = self.signature_given(c.kind, subject, false) else {
                continue;
            };
            let TyKind::Function { result: actual, .. } = self.types.kind(actual) else {
                continue;
            };
            // A generic closure's result under its arguments may name
            // their projections (core's `StepBy::spec_fold`:
            // `from_fn(nth(..))` returns `Option<<I as Iterator>::Item>`).
            let actual = self.normalize_at(actual, nx, w, depth);
            let mut bound = out.to_vec();
            if binds(&mut self.types, (result, actual), params, &mut bound) {
                out.copy_from_slice(&bound);
            }
        }
    }

    /// The signature callable `subject` gives a bound of kind `kind`: a
    /// function's, an in-scope bound's, a callable object's, a closure's
    /// under its application's type arguments (`premise-results/
    /// filter-map-struct`: `B` of `impl<B, I, F: FnMut(I::Item) ->
    /// Option<B>> Source for FilterMap<I, F>` at `|a| Make::make(a)`), its
    /// regions marked when `marked` ([`Self::marked_signature`]), and
    /// through a reference its referent's (`M(&c)` of `impl<B, F: Fn(u8)
    /// -> B> T for M<F>`).
    pub(super) fn signature_given(
        &mut self,
        mut kind: u8,
        mut subject: TyId,
        marked: bool,
    ) -> Option<TyId> {
        while let TyKind::Reference {
            mutable, referent, ..
        } = self.types.kind(subject)
        {
            kind = kind.min(u8::from(mutable));
            subject = referent;
        }
        match self.types.kind(subject) {
            TyKind::FnItem { sig, .. } => Some(sig),
            TyKind::Function { .. } => Some(subject),
            TyKind::Param { .. } => (self.use_callables.iter())
                .find(|e| e.kind <= kind && e.subject == subject)
                .map(|e| e.sig),
            TyKind::Dynamic { .. } => {
                let object = super::objcoerce::open_object(&mut self.types, subject)?;
                let sig = *object.trait_targs().first()?;
                matches!(self.types.kind(sig), TyKind::Function { .. }).then_some(sig)
            }
            TyKind::Closure { .. } if marked => self.marked_signature(subject),
            TyKind::Closure { id, targs, .. } => {
                let shape = *self.types.closures.get(id as usize)?;
                if shape.sig == NONE || targs == shape.identity {
                    return (shape.sig != NONE).then_some(shape.sig);
                }
                let args = self.types.list(targs).to_vec();
                let s = super::ty::Subst {
                    regions: None,
                    types: &args,
                };
                Some(self.types.subst(shape.sig, s))
            }
            TyKind::Opaque { .. } => self.opaque_signature(kind, subject),
            _ => None,
        }
    }

    /// The signature of the first callable bound of opaque type `subject`
    /// of a kind at least as strong as `kind`, under its arguments: its
    /// own, else a supertrait of one (`impl Map<I>` for `trait Map<I>:
    /// Fn(I) -> I`), whose closure its selection made.
    pub(super) fn opaque_signature(&mut self, kind: u8, subject: TyId) -> Option<TyId> {
        let first = self.types.fn_traits;
        if first == NONE {
            return None;
        }
        let refs = self.opaque_refs(subject);
        let given = |types: &super::ty::Types, r: &TraitRef| {
            let callable = (0..=kind).any(|k| r.def == first + 3 * u32::from(k));
            match *types.list(r.targs) {
                [of, sig] if callable && of == subject => Some(sig),
                _ => None,
            }
        };
        if let Some(sig) = refs.iter().find_map(|r| given(&self.types, r)) {
            return Some(sig);
        }
        refs.iter().find_map(|r| {
            let closure = self.object_closures.get(&r.def)?.clone();
            let args = self.types.list(r.args);
            let regions: Vec<Region> = args.iter().map(|&raw| Region::from_raw(raw)).collect();
            let targs = self.types.list(r.targs).to_vec();
            let apps = self.closure_apps_of(&closure, &regions, &targs, 0);
            apps.iter().find_map(|a| given(&self.types, a))
        })
    }

    /// Impl `imp`'s definition of associated type `def` under the impl
    /// arguments `args`, its regions erased.
    /// Impl `imp`'s elaborated definition `own`; an unelaborated one a
    /// declaration probe wants ([`Typed::wanted`]).
    pub(super) fn defined_template(&mut self, imp: u32, own: u32) -> Option<TyId> {
        let found = self.traits.assoc_ty.get(&own).copied();
        if found.is_none()
            && let Some(w) = &mut self.wanted
            && !w.contains(&(imp, own))
        {
            w.push((imp, own));
        }
        found
    }

    /// A family's own lifetimes are its own arguments `family`
    /// (`mutation`: `Out<'a> = &'a mut u8` at `Out<'b0>` is `&'b0 mut
    /// u8`).
    fn assoc_definition(
        &mut self,
        imp: u32,
        def: u32,
        args: &[TyId],
        family: &[u32],
    ) -> Option<TyId> {
        // A specializing impl's omitted type is its nearest defining
        // ancestor's, under that impl's arguments ([`super::specialize`]).
        if self.traits.spec_parent.contains_key(&imp)
            && !self.traits.impls[imp as usize]
                .assoc
                .iter()
                .any(|m| m.0 == def)
        {
            let n = self
                .params_of(self.traits.impls[imp as usize].self_def)
                .len()
                .min(args.len());
            let goal = self.impl_goal(imp, &args[..n]);
            let goal: Vec<TyId> = goal
                .into_iter()
                .map(|t| self.types.erase_regions(t))
                .collect();
            let (anc, mut out) =
                self.inherited_impl(imp, def, super::specialize::Item::Assoc, &goal)?;
            out.extend_from_slice(&args[n..]);
            return self.assoc_definition(anc, def, &out, family);
        }
        let own = self.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == def)?
            .1;
        let template = self.defined_template(imp, own)?;
        let own_regions: Vec<Region> = family.iter().map(|&r| Region::from_raw(r)).collect();
        self.fresh_value(imp, template, args, &own_regions);
        let template = match family.is_empty() {
            true => self.types.erase_regions(template),
            false => {
                let mut regions =
                    vec![Region::STATIC; self.traits.impls[imp as usize].lifetimes as usize];
                regions.extend(family.iter().map(|&r| Region::from_raw(r)));
                self.types.subst(
                    template,
                    Subst {
                        regions: Some(&regions),
                        types: &[],
                    },
                )
            }
        };
        let s = Subst {
            regions: None,
            types: args,
        };
        Some(self.types.subst(template, s))
    }
}

/// Pushes the index of each impl lifetime (`bound(0, k)` outside the
/// function pointer binders) `ty` names, a type that sits under `depth`
/// function binders (a function signature's parameter).
pub(super) fn free_regions_at(types: &super::ty::Types, ty: TyId, depth: u32, out: &mut Vec<u32>) {
    named_regions(types, ty, (depth, true), out);
}

/// [`free_regions_at`] outside the projections of `ty`, which constrain
/// nothing that they name.
pub(super) fn constraining_regions(
    types: &super::ty::Types,
    ty: TyId,
    depth: u32,
    out: &mut Vec<u32>,
) {
    named_regions(types, ty, (depth, false), out);
}

/// [`free_regions_at`], those in projections with `projected`.
fn named_regions(
    types: &super::ty::Types,
    ty: TyId,
    (depth, projected): (u32, bool),
    out: &mut Vec<u32>,
) {
    let push = |r: Region, depth: u32, out: &mut Vec<u32>| {
        if let Some((d, k)) = r.as_bound()
            && d == depth
            && !out.contains(&k)
        {
            out.push(k);
        }
    };
    let mut stack = vec![(ty, depth)];
    while let Some((ty, depth)) = stack.pop() {
        match types.kind(ty) {
            TyKind::Reference {
                region, referent, ..
            } => {
                push(region, depth, out);
                stack.push((referent, depth));
            }
            TyKind::Projection { .. } if !projected => {}
            TyKind::Adt { args, targs, .. } | TyKind::Projection { args, targs, .. } => {
                for &raw in types.list(args) {
                    push(Region::from_raw(raw), depth, out);
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push((elem, depth)),
            TyKind::ArrayN { elem, len } => stack.extend([(elem, depth), (len, depth)]),
            TyKind::Pointer { pointee, .. } => stack.push((pointee, depth)),
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                push(region, depth, out);
                let inner = depth + types.object_level(types.list(shape));
                for &raw in types.list(args) {
                    push(Region::from_raw(raw), inner, out);
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
            }
            _ => {}
        }
    }
}

/// A member bound's goal at an impl's check ([`Cx::check_assoc_bounds`]):
/// its trait, instantiated arguments and lifetime arguments, and the
/// member definition's file and node.
struct MemberGoal {
    def: u32,
    goal: Vec<TyId>,
    regions: Vec<Region>,
    file: u32,
    node: NodeId,
    /// A quantified bound's template, its declaration's projection and
    /// the definition: its goal is instantiated in its proof's scratch.
    template: Option<(TraitRef, TyId, TyId)>,
}

/// Binds the parameters `params` of an impl in `out` to what a clause's
/// `value` has for them in the type `actual` it is. A projection of theirs
/// in `value` binds nothing and refutes nothing: the clause is proved with
/// the impl's others, once it can be normalized (`B` of `F: FnMut(I::Item)
/// -> Result<B, I::Error>`).
fn binds(
    types: &mut Types,
    (value, actual): (TyId, TyId),
    params: &[u32],
    out: &mut [TyId],
) -> bool {
    let mut later = Vec::new();
    super::traits::match_deferring(types, value, actual, params, out, &mut later)
}
