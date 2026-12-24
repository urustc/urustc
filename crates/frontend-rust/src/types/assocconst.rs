//! Associated constants: trait declarations (required or with a default
//! value), trait impl overrides and inherent constants.
//!
//! An associated constant is a member of its owner like a member
//! function ([`super::traits::Traits::member_of`],
//! [`super::traits::Traits::impl_member`], the inherent impls'
//! members): its parameters are its owner's (a trait's `Self` and
//! parameters, an impl's parameters) and its early lifetimes are its
//! owner's, so a use instantiates its declared type over the use's
//! arguments as a call instantiates a signature. The name tables are
//! separate ([`super::traits::Traits::const_named`]): method calls never
//! see constants.
//!
//! A declaration's type is lowered in its owner's frame, well formed and,
//! with a value, sized (rustc's `check_associated_item`); its lifetime
//! requirements hold under its owner's assumptions. An impl's constant
//! must be a member of its trait and its type, normalized, equal to the
//! trait's declared type under the impl's application up to lifetimes,
//! and a subtype of it under the impl's assumptions (rustc's
//! `compare_const_impl`).

use super::declregions::{RNode, free};
use super::discr::{Dep, Solved, Value};
use super::elab::{Lower, Mode};
use super::ty::{self, List, Region, TyId, TyKind};
use super::variance::Variance;
use super::{Cx, LifetimeParam, TResult, TypeError, UNSUPPORTED};
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};

const VISIBILITY: &str = "trait constants require inherited visibility";
const MISSING: &str = "implementation is missing a required associated constant";
const NOT_MEMBER: &str = "implementation constant is not a member of the trait";
const TYPE_LIFETIME: &str = "associated constant type has an unsatisfied lifetime requirement: required lifetime does not outlive its target";
const IMPL_LIFETIME: &str = "implementation constant type does not satisfy trait: required lifetime does not outlive its target";
const ITEM_TYPE: &str = "constant and static types must be well-formed and sized";
const UNRESOLVED: &str =
    "trait obligation requires an unambiguous matching assumption or implementation";
const SYMBOLIC: &str = "concrete dispatch cannot use a symbolic assumption";
const RETAINS_PARAM: &str = "constant value retains an unresolved const parameter";
const ALIAS_CYCLE: &str = "cycle in closed constant aliases";
pub(super) const USE_CYCLE: &str = "cycle in associated constant dependencies";
const TOO_MANY: &str = "generic instantiation exceeds its instance limit";

/// The most associated constant instances the resolution creates.
const MAX_INSTANCES: usize = 100_000;

/// The associated constants' typed uses, resolved once every body and
/// initializer is typed: a closed use (in a body whose owner has no
/// parameters) reads its selected constant, or the instance of a generic
/// one under the selected arguments; an instance's own uses resolve in
/// its arguments, transitively, each instance once.
#[derive(Default)]
pub struct ConstEnv {
    /// Each instance: the selected constant and its closed arguments.
    pub insts: Vec<(u32, List)>,
    inst_of: FxMap<(u32, List), u32>,
    /// Per (instance or [`NONE`], use node key), the value it reads.
    use_dep: FxMap<(u32, u64), Dep>,
    /// Per body owner, its associated constant uses' node keys.
    uses_in: FxMap<u32, Vec<u64>>,
    /// Every use in typing order: its key, body owner, file and body root.
    uses: Vec<(u64, u32, u32, u32)>,
    /// Before the final resolution, the uses resolved so far and the
    /// instances whose template initializer is not yet checked.
    early_uses: usize,
    early_insts: Vec<u32>,
    /// The pattern uses: pseudo constant `defs.len() + i` is use
    /// `pattern_keys[i]`, selected even in a generic body.
    pub(super) pattern_keys: Vec<u64>,
    /// The generic pattern use each instance serves (its selections are
    /// that pattern's, `rigid-pattern-context`).
    pattern_origin: FxMap<u32, u64>,
    /// Per use key, the region-erased goal its first selection searched
    /// (the reference's search shape key, an argument list the constants
    /// view numbers: [`crate::constants::argids`]).
    pub(super) shapes: FxMap<u64, List>,
}

impl ConstEnv {
    /// The value use `key` reads in instance `env` ([`NONE`] for a
    /// closed body's).
    pub(super) fn dep_of(&self, env: u32, key: u64) -> Option<Dep> {
        self.use_dep.get(&(env, key)).copied()
    }

    /// The number of uses typed so far.
    pub(super) fn use_count(&self) -> usize {
        self.uses.len()
    }

    /// Use `at`'s node key and body owner (typing order).
    pub(super) fn use_at(&self, at: usize) -> (u64, u32) {
        let (key, owner, _, _) = self.uses[at];
        (key, owner)
    }

    /// The use keys in the body of `owner`, in typing order.
    pub(super) fn uses_of(&self, owner: u32) -> &[u64] {
        self.uses_in.get(&owner).map_or(&[], |v| v.as_slice())
    }

    /// Every typed use's key and body `(file, root)`, in typing order.
    pub(super) fn typed_uses(&self) -> impl Iterator<Item = (u64, (u32, u32))> + '_ {
        self.uses
            .iter()
            .map(|&(key, _, file, root)| (key, (file, root)))
    }

    /// Records a typed use at `key` in the body of `owner` rooted at
    /// `(file, root)`.
    pub(super) fn record(&mut self, key: u64, owner: u32, file: u32, root: u32) {
        self.uses_in.entry(owner).or_default().push(key);
        self.uses.push((key, owner, file, root));
    }
}

/// Where an associated constant is declared.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConstOwner {
    /// A trait's declaration: the trait's declaration index.
    Trait(u32),
    /// A trait impl's constant: the impl's index.
    Impl(u32),
    /// An inherent impl's constant: the impl's `Self` definition.
    Inherent(u32),
}

impl Cx<'_> {
    /// The owner of associated constant `def`, if it is one.
    pub(super) fn const_owner(&self, def: u32) -> Option<ConstOwner> {
        if self.k.defs[def as usize].kind != DefKind::Const {
            return None;
        }
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            return Some(ConstOwner::Trait(t));
        }
        if let Some(&i) = self.out.traits.impl_member.get(&def) {
            return Some(ConstOwner::Impl(i));
        }
        self.out
            .inherent
            .members
            .get(&def)
            .map(|&s| ConstOwner::Inherent(s))
    }

    /// Whether associated or free constant `def` writes a value.
    pub(super) fn const_has_value(&self, def: u32) -> bool {
        // An imported one's by its record (metadata version 24).
        if self.k.imported.contains(def) {
            return matches!(self.k.imported.decl(def), Some((_, crate::metadata::Decl::Const { value, init, .. })) if value.is_some() || init.is_some());
        }
        let (_, _, item) = self.item_of(def);
        matches!(item.kind, ItemKind::Const { value: Some(_), .. })
    }

    /// The associated constant of trait `trait_def` named `name`.
    pub fn trait_const_named(&self, trait_def: u32, name: &str) -> Option<u32> {
        let id = self.k.names.find(name)?;
        self.out.traits.const_named.get(&(trait_def, id.0)).copied()
    }

    /// The value member (function or associated constant) of trait
    /// `trait_def` named `name`: one value namespace.
    pub fn trait_value_named(&self, trait_def: u32, name: &str) -> Option<u32> {
        self.trait_member_named(trait_def, name)
            .or_else(|| self.trait_const_named(trait_def, name))
    }

    /// The semantic view's normal form of a declared type (an alias's, a
    /// constant's; `imp` the impl whose member it is): the impl's own
    /// projections (`Self::Out`) through its own definitions without
    /// making it ready (its impl keeps its place in the impl order,
    /// `generic-callable-late`), then the rest with impls made ready on
    /// demand. Selected definitions keep the goal's regions (`type P<'b>
    /// = <u8 as A<'b>>::Out` is `&'b u8`), and a selection's fresh
    /// regions follow the goal's own (rustc's canonical query: `'2` for
    /// `&'a u8` after the goal's `'b`; `q3`, `r4`–`r9`).
    pub(super) fn member_normal(&mut self, ty: TyId, imp: Option<u32>, ready: bool) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        let mut regions = Vec::new();
        super::semantic::regions_of(&self.out.types, ty, &mut regions);
        regions.retain(|r| *r != Region::STATIC);
        regions.sort_unstable_by_key(|r| r.raw());
        regions.dedup();
        self.canonical_inputs(ty, &regions);
        let base = self.out.fresh_base.replace(regions.len() as u32);
        let mut ty = match imp {
            Some(i) => self.own_normal(ty, i),
            None => ty,
        };
        if self.out.types.has_projections(ty) {
            let outer = std::mem::replace(&mut self.ready.signature, ready);
            self.ready_projections(ty);
            self.map_selected(ty);
            ty = self.out.normalize_kept(ty, None);
            self.ready.signature = outer;
        }
        self.out.fresh_base = base;
        ty
    }

    /// `ty` with impl `imp`'s own projections normalized through its
    /// definitions; before readiness maps its members, through the
    /// elaborated definitions of their names, the mapping then dropped.
    fn own_normal(&mut self, ty: TyId, imp: u32) -> TyId {
        if !self.out.traits.impls[imp as usize].assoc.is_empty() {
            return self.out.normalize_kept(ty, Some(imp));
        }
        let trait_def = self.out.traits.impls[imp as usize].tref.def;
        let Some(&t) = self.out.traits.of_def.get(&trait_def) else {
            return ty;
        };
        let declared = self.out.traits.decls[t as usize].assoc.clone();
        let defined = &self.out.traits.impls[imp as usize].assoc_defined;
        let mapped: Vec<(u32, u32)> = declared
            .iter()
            .filter_map(|&d| {
                let name = self.k.defs[d as usize].name;
                let own = *defined
                    .iter()
                    .find(|&&own| self.k.defs[own as usize].name == name)?;
                self.out
                    .traits
                    .assoc_ty
                    .contains_key(&own)
                    .then_some((d, own))
            })
            .collect();
        self.out.traits.impls[imp as usize].assoc = mapped;
        let normal = self.out.normalize_kept(ty, Some(imp));
        self.out.traits.impls[imp as usize].assoc = Vec::new();
        normal
    }

    /// Elaborates associated constant `def`'s declared type in its
    /// owner's frame, over its owner's parameters.
    pub(super) fn assoc_const_decl(&mut self, def: u32, owner: ConstOwner) -> TResult<()> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::Const { ty: ty_node, value } = item.kind else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        if !matches!(owner, ConstOwner::Inherent(_)) && item.vis.get().is_some() {
            return Err(self.error(file, node, VISIBILITY));
        }
        // Generic associated constants are outside the profile.
        if item.generics != crate::syntax::ListId::EMPTY
            || item.where_clause != crate::syntax::ListId::EMPTY
        {
            return Err(self.error(file, node, UNSUPPORTED));
        }
        let (self_def, params_owner) = match owner {
            ConstOwner::Trait(t) => {
                let decl = &self.out.traits.decls[t as usize];
                let (self_def, trait_def) = (decl.self_def, decl.def);
                if !self.impl_frames.contains_key(&self_def) {
                    self.trait_header(t as usize);
                }
                (self_def, trait_def)
            }
            ConstOwner::Impl(i) => {
                let self_def = self.out.traits.impls[i as usize].self_def;
                (self_def, self_def)
            }
            ConstOwner::Inherent(s) => (s, s),
        };
        let Some(frame) = self.impl_frames.get(&self_def).cloned() else {
            return Err(self.error(file, node, UNSUPPORTED));
        };
        let prefix = self.params_of(params_owner).to_vec();
        self.declare_params_after(def, &prefix)?;
        let mut nodes = Vec::new();
        let (t, uses, firsts) = {
            let mut lower = Lower::new(file, Mode::Static, None, &mut nodes);
            lower.nominal = Some(Vec::new());
            lower.declare(frame.lifetimes.clone());
            // With no lifetime in scope, an elided one is `'static`
            // (rustc's `StaticIfNoLifetimeInScope`); otherwise it is
            // the deny-by-default `elided_lifetimes_in_associated_constant`.
            if frame.lifetimes.is_empty() {
                lower.elide_static();
            }
            if let (true, ConstOwner::Impl(i)) = (self.semantics, owner) {
                lower.firsts = Some(super::elab::Firsts::new(Some(i), true));
            } else if self.semantics && matches!(owner, ConstOwner::Inherent(_)) {
                lower.firsts = Some(super::elab::Firsts::new(None, true));
            }
            let t = self.lower(&mut lower, ty_node)?;
            (
                t,
                lower.nominal.take().unwrap_or_default(),
                lower.firsts.take(),
            )
        };
        let ty = t.as_canon().expect("declaration types are canonical");
        // A required trait constant's type need not be sized (rustc
        // checks sizedness where there is a value).
        if !self.out.types.is_well_formed(ty) || (value.is_some() && !self.const_type_sized(ty)) {
            return Err(self.error(file, node, ITEM_TYPE));
        }
        // Its early lifetimes and outlives assumptions are its owner's.
        let preds = self.owner_outlives(params_owner);
        let lifetimes: Vec<LifetimeParam> = frame
            .lifetimes
            .iter()
            .map(|&(d, _)| LifetimeParam {
                def: d,
                early: true,
            })
            .collect();
        self.record_generics(def, lifetimes.into_iter(), preds);
        for u in &uses {
            self.nominal_obligation(def, file, node, u)?;
        }
        // The semantic view lists an impl's or inherent constant in its
        // type's normal form (`initializer-result-projection`; `const C:
        // Self::Out` is `u8` in `impl A for S { type Out = u8; .. }`).
        match self.semantics && !matches!(owner, ConstOwner::Trait(_)) {
            true => {
                let firsts = firsts.unwrap_or_default();
                self.record_nodes_in(file, &nodes, super::elab::Norms::Firsts(&firsts));
                self.out.def_ty[def as usize] = self.firsts_normal(&firsts, ty);
            }
            false => {
                self.record_nodes(file, &nodes);
                self.out.def_ty[def as usize] = ty;
            }
        }
        self.set_node_type(file, node, ty);
        self.proofs.const_types.push((def, ty));
        if self.semantics {
            self.out.assoc.consts.push(def);
        }
        Ok(())
    }

    /// Checks that the lifetime requirements of the associated constants'
    /// types hold under their owners' assumptions, the bounds an impl's
    /// header implies among them (rustc's well-formedness of the item
    /// type), once the aggregates' fields say what each application
    /// needs. What a projection outlives waits for the traits' bounds
    /// (`projected-slices`, [`Cx::check_const_lifetimes`]).
    pub(super) fn check_const_wf(&mut self) -> TResult<()> {
        let mut pairs = Vec::new();
        for (def, ty) in std::mem::take(&mut self.proofs.const_types) {
            pairs.clear();
            self.wf_pairs(ty, 0, &mut pairs);
            if pairs.is_empty() {
                continue;
            }
            let mut env = self.region_env(def);
            pairs.retain(|&(long, short)| !env.holds(long, short));
            let projected = |&(long, _): &(RNode, RNode)| {
                matches!(long, RNode::Param(t)
                    if matches!(self.out.types.kind(t), TyKind::Projection { .. }))
            };
            if !pairs.iter().all(projected) {
                let (file, node, _) = self.item_of(def);
                return Err(self.error(file, node, TYPE_LIFETIME));
            }
            if !pairs.is_empty() {
                self.proofs.const_lifetimes.push((def, pairs.clone()));
            }
        }
        Ok(())
    }

    /// Checks the lifetime requirements of associated constants' types on
    /// projections ([`Cx::check_const_wf`]) once every trait's bounds
    /// are known: a declared or inherited bound of the associated type
    /// proves them, or its inputs' lifetimes do.
    pub(super) fn check_const_lifetimes(&mut self) -> TResult<()> {
        for (def, pairs) in std::mem::take(&mut self.proofs.const_lifetimes) {
            let mut implied = Vec::new();
            for p in self.implied_outlives(def) {
                super::declregions::assumed_pairs(
                    &self.out.types,
                    p.subject,
                    p.bound,
                    &mut implied,
                );
            }
            if !self.pairs_hold(def, &implied, &pairs) {
                let (file, node, _) = self.item_of(def);
                return Err(self.error(file, node, TYPE_LIFETIME));
            }
        }
        Ok(())
    }

    /// Whether a use typed since the `from`th has a type naming a
    /// lifetime.
    pub(super) fn reads_lifetime(&self, from: usize) -> bool {
        self.consts.uses[from..].iter().any(|&(key, _, file, _)| {
            let ty = self.out.node_types[file as usize][key as u32 as usize];
            ty != NONE && self.out.types.names_lifetime(ty)
        })
    }

    /// Whether a constant's type is sized, a parameter's by its bounds.
    fn const_type_sized(&self, ty: TyId) -> bool {
        let types = &self.out.types;
        types.is_sized(ty) || self.out.records.sized_assumed(types, ty)
    }

    /// Maps trait impl `at`'s associated constants to its trait's
    /// declarations: each declaration takes the impl's constant of its
    /// name or its default; a required one without either and an impl
    /// constant the trait does not declare are errors.
    pub(super) fn map_consts(&mut self, at: u32, trait_def: u32) -> TResult<()> {
        let t = self.out.traits.of_def[&trait_def];
        let declared = self.out.traits.decls[t as usize].consts.clone();
        let defined = self.out.traits.impls[at as usize].consts_defined.clone();
        if declared.is_empty() && defined.is_empty() {
            return Ok(());
        }
        let mut mapped = Vec::with_capacity(declared.len());
        for &d in &declared {
            let name = self.k.defs[d as usize].name;
            match defined
                .iter()
                .find(|&&own| self.k.defs[own as usize].name == name)
            {
                Some(&own) => mapped.push((d, own)),
                None if self.const_has_value(d) || self.out.traits.negative.contains_key(&at) => {
                    mapped.push((d, NONE))
                }
                // A specializing impl's may be its ancestor's.
                None if self.defer_missing(at, d, super::specialize::Item::Const, MISSING) => {
                    mapped.push((d, NONE))
                }
                None => return Err(self.missing_error(at, MISSING)),
            }
        }
        if let Some(&extra) = defined
            .iter()
            .find(|&&own| !mapped.iter().any(|m| m.1 == own))
        {
            let (file, node, _) = self.item_of(extra);
            return Err(self.error(file, node, NOT_MEMBER));
        }
        self.out.traits.impls[at as usize].consts = mapped;
        Ok(())
    }

    /// Compares trait impl `at`'s constants with their declarations once
    /// every impl is indexed (their types may normalize through impls):
    /// equal types up to lifetimes, and the impl's a subtype of the
    /// declared one under the impl constant's assumptions.
    pub(super) fn check_const_types(&mut self, at: u32) -> TResult<()> {
        let consts = self.out.traits.impls[at as usize].consts.clone();
        for (_, own) in consts {
            if own != NONE {
                self.check_const_type(at, own, true)?;
            }
        }
        Ok(())
    }

    /// Compares trait impl `at`'s constant `own` with its declaration
    /// (once mapped). An early evaluation's selection compares the types
    /// before reading its value; its `lifetimes` wait for the impl check
    /// (variances need every field type).
    pub(super) fn check_const_type(&mut self, at: u32, own: u32, lifetimes: bool) -> TResult<()> {
        let Some(&(decl, _)) = self.out.traits.impls[at as usize]
            .consts
            .iter()
            .find(|m| m.1 == own)
        else {
            return Ok(());
        };
        let tref = self.out.traits.impls[at as usize].tref;
        let declared = self.out.def_ty[decl as usize];
        let have = self.out.def_ty[own as usize];
        if declared == NONE || have == NONE {
            return Ok(());
        }
        let regions: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let types: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let s = super::ty::Subst {
            regions: Some(&regions),
            types: &types,
        };
        let want = self.out.types.subst(declared, s);
        let written = (want, have);
        let projected =
            self.out.types.has_projections(want) || self.out.types.has_projections(have);
        // The definitions keep the goals' regions (the semantic view
        // interns no erased `&'static u8`, `constant/projected-lifetime-type`).
        let saved = self.compared_selection(at, [want, have], projected && !lifetimes, lifetimes);
        let by_head = std::mem::replace(&mut self.ready.by_head, self.semantics && !lifetimes);
        let want = self.normalize_keeping(want, &[]);
        let have = self.normalize_keeping(have, &[]);
        self.ready.by_head = by_head;
        (self.out.fresh_quiet, self.out.fresh_base) = saved;
        let (file, node, _) = self.item_of(own);
        // The erased copies are scratch: the semantic view interns no
        // `&'static` for them (`constant/semantics/lifetimes`).
        let mark = self.out.types.mark();
        let differ = self.out.types.erase_regions(want) != self.out.types.erase_regions(have);
        self.out.types.rollback(mark);
        if differ && !(projected && self.const_types_agree_assuming(at, written)) {
            return Err(self.error(file, node, super::INCOMPATIBLE));
        }
        if !lifetimes {
            return Ok(());
        }
        // The impl's own definitions and assumptions give a projection its
        // lifetimes.
        let mark = self.out.types.mark();
        let mut compared = [have, want];
        if projected {
            compared = [written.1, written.0];
            self.as_impl_defines(own, compared.iter_mut());
        }
        let mut pairs = Vec::new();
        self.sub_pairs(compared[0], compared[1], Variance::Co, &mut pairs);
        let held = pairs.is_empty() || {
            let mut env = self.region_env(own);
            pairs.iter().all(|&(long, short)| env.holds(long, short))
        };
        self.out.types.rollback(mark);
        match held {
            true => Ok(()),
            false => Err(self.error(file, node, IMPL_LIFETIME)),
        }
    }

    /// Whether impl `at`'s constant type and its declaration's (`written`:
    /// the declared type, then the impl's) that differ in their normal
    /// forms without assumptions agree under the impl's own, closed under
    /// their result contracts: rustc compares the two in the impl
    /// constant's parameter environment, where a projection an item bound
    /// states stays rigid (`impl<T: Node> Claims for T { const M: W<<T::Base
    /// as Base>::Family> = ..; }` beside the blanket `impl<T: Node> Base
    /// for T`: `T::Base: Base` is `Node`'s item bound, so the blanket
    /// impl unfolds neither side).
    fn const_types_agree_assuming(&mut self, at: u32, (want, have): (TyId, TyId)) -> bool {
        let self_def = self.out.traits.impls[at as usize].self_def;
        let env = self.direct_assumptions(self_def);
        let mark = self.out.types.mark();
        let closed = self.close_results(env);
        let want = self.normalize_assuming(want, &closed);
        let have = self.normalize_assuming(have, &closed);
        let same = self.out.types.erase_regions(want) == self.out.types.erase_regions(have);
        self.out.types.rollback(mark);
        same
    }

    /// The semantic view of comparing impl `at`'s constant type with its
    /// projected declaration (`compared`: the declared type, then the
    /// impl's): an `early` comparison (an evaluation's selection)
    /// instantiates each projection's inputs under the impl's lifetimes
    /// as fresh regions `'1..'n` ([`Cx::canonical_inputs`]), its
    /// selections continuing them
    /// (`definition-readiness/paid-early-other-first`: `S<'1>`, then
    /// `V<'2, 1>`: a new `S<'1>`: `&'4 u8` for `impl<'b, 'a> A<'a> for
    /// S<'b, 'a>`; `member-lifetimes/projected-debt`: the impl's `<&'1
    /// u8 as P<'2>>::Out`, then `&'3 u8`); the `late` impl check interns
    /// no selection. Returns the fresh-value state to restore.
    fn compared_selection(
        &mut self,
        at: u32,
        compared: [TyId; 2],
        early: bool,
        late: bool,
    ) -> (bool, Option<u32>) {
        let saved = (self.out.fresh_quiet, self.out.fresh_base);
        let count = self.out.traits.impls[at as usize].lifetimes;
        self.out.fresh_quiet |= late;
        if !self.semantics || !early || count == 0 || self.out.fresh_quiet {
            return saved;
        }
        let own: Vec<Region> = (0..count).map(|k| Region::bound(0, k)).collect();
        for t in compared {
            self.canonical_inputs(t, &own);
        }
        self.out.fresh_base = Some(count);
        saved
    }

    /// The semantic view of a canonical query normalizing `ty`, whose
    /// own regions are `regions` (distinct, in order; the early-bound
    /// lifetimes of its item): its projections' inputs under them
    /// numbered `'1..'n`, before its selections' fresh regions
    /// (`member-lifetimes/projected-debt`: an impl constant's `<&'a u8 as
    /// P<'b>>::Out` interns `&'1 u8`, then the selection's `&'3 u8`).
    fn canonical_inputs(&mut self, ty: TyId, regions: &[Region]) {
        if !self.semantics || self.out.fresh_quiet || regions.is_empty() {
            return;
        }
        let mut args: Vec<Region> = Vec::new();
        for (k, r) in regions.iter().enumerate() {
            let Some((0, index)) = r.as_bound() else {
                return;
            };
            let index = index as usize;
            if args.len() <= index {
                args.extend((args.len()..=index).map(|i| Region::bound(0, i as u32)));
            }
            args[index] = Region::var(k as u32 + 1);
        }
        for input in projection_inputs(&self.out.types, ty) {
            self.out.types.substitute(input, &args);
        }
    }

    /// The outlives pairs relating `a` to `b` (equal up to regions) at
    /// variance `v` needs: covariantly `a`'s regions outlive `b`'s.
    fn sub_pairs(&self, a: TyId, b: TyId, v: Variance, out: &mut Vec<(RNode, RNode)>) {
        let types = &self.out.types;
        let mut stack = vec![(a, b, v, 0u32)];
        let region =
            |x: Region, y: Region, v: Variance, depth: u32, out: &mut Vec<(RNode, RNode)>| {
                let (Some(x), Some(y)) = (free(x, depth), free(y, depth)) else {
                    return;
                };
                if x == y {
                    return;
                }
                match v {
                    Variance::Co => out.push((RNode::Region(x), RNode::Region(y))),
                    Variance::Contra => out.push((RNode::Region(y), RNode::Region(x))),
                    Variance::Inv => {
                        out.push((RNode::Region(x), RNode::Region(y)));
                        out.push((RNode::Region(y), RNode::Region(x)));
                    }
                    Variance::Bi => {}
                }
            };
        while let Some((a, b, v, depth)) = stack.pop() {
            if a == b {
                continue;
            }
            match (types.kind(a), types.kind(b)) {
                (
                    TyKind::Reference {
                        region: r,
                        referent: x,
                        mutable,
                    },
                    TyKind::Reference {
                        region: s,
                        referent: y,
                        ..
                    },
                ) => {
                    region(r, s, v, depth, out);
                    stack.push((
                        x,
                        y,
                        if mutable { v.xform(Variance::Inv) } else { v },
                        depth,
                    ));
                }
                (
                    TyKind::Adt {
                        def,
                        args: r,
                        targs: x,
                    },
                    TyKind::Adt {
                        args: s, targs: y, ..
                    },
                ) => {
                    let at = |own: &[Variance], i: usize| {
                        v.xform(own.get(i).copied().unwrap_or(Variance::Inv))
                    };
                    let own = self.out.variances_of(def);
                    for (i, (&p, &q)) in types.list(r).iter().zip(types.list(s)).enumerate() {
                        let (p, q) = (Region::from_raw(p), Region::from_raw(q));
                        region(p, q, at(own, i), depth, out);
                    }
                    let own = self.out.type_variances_of(def);
                    for (i, (&p, &q)) in types.list(x).iter().zip(types.list(y)).enumerate() {
                        stack.push((p, q, at(own, i), depth));
                    }
                }
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    for (&p, &q) in types.list(x).iter().zip(types.list(y)) {
                        stack.push((p, q, v, depth));
                    }
                }
                (
                    TyKind::Array { elem: x, .. }
                    | TyKind::ArrayN { elem: x, .. }
                    | TyKind::Slice(x),
                    TyKind::Array { elem: y, .. }
                    | TyKind::ArrayN { elem: y, .. }
                    | TyKind::Slice(y),
                ) => stack.push((x, y, v, depth)),
                (
                    TyKind::Pointer {
                        pointee: x,
                        mutable,
                    },
                    TyKind::Pointer { pointee: y, .. },
                ) => {
                    stack.push((
                        x,
                        y,
                        if mutable { v.xform(Variance::Inv) } else { v },
                        depth,
                    ));
                }
                (
                    TyKind::Function {
                        params: x,
                        result: r,
                        ..
                    },
                    TyKind::Function {
                        params: y,
                        result: s,
                        ..
                    },
                ) => {
                    for (&p, &q) in types.list(x).iter().zip(types.list(y)) {
                        stack.push((p, q, v.xform(Variance::Contra), depth + 1));
                    }
                    stack.push((r, s, v, depth + 1));
                }
                _ => {}
            }
        }
    }
}

impl Cx<'_> {
    /// Whether a constant `def` without a resolved use is read as itself:
    /// a free constant or a non-generic associated one.
    pub(super) fn closed_const(&self, def: u32) -> bool {
        self.const_owner(def).is_none() || self.params_of(def).is_empty()
    }

    /// The value of const parameter `def` in instance `inst`'s arguments.
    pub(super) fn env_value(&self, inst: u32, def: u32) -> Option<Value> {
        let &term = self.out.param_terms.get(&def)?;
        let TyKind::ConstParam { index, .. } = self.out.types.kind(term) else {
            return None;
        };
        let args = self.consts.insts[inst as usize].1;
        let &arg = self.out.types.list(args).get(index as usize)?;
        let (t, bits) = self.out.types.as_value(arg)?;
        Some(match t {
            ty::BOOL => Value::Bool(bits != 0),
            ty::CHAR => Value::Char(bits as u32),
            t => Value::Int(bits, ty::as_int(t)?),
        })
    }

    /// The closed associated constant uses of the crate's bodies and
    /// patterns, in first-use order, each once: its key, the selected
    /// constant with its arguments, and its instance ([`NONE`] for a
    /// constant without arguments) (the constants view).
    pub(super) fn used_instances(&self) -> Vec<(u64, u32, List, u32)> {
        let mut seen: FxMap<u64, ()> = FxMap::default();
        let mut out = Vec::new();
        let keys = self
            .consts
            .uses
            .iter()
            .map(|u| u.0)
            .chain(self.consts.pattern_keys.iter().copied());
        for key in keys {
            let (def, args, inst) = match self.consts.use_dep.get(&(NONE, key)) {
                Some(&Dep::Def(def)) => (def, List::EMPTY, NONE),
                Some(&Dep::Inst(i)) => {
                    let (def, args) = self.consts.insts[i as usize];
                    (def, args, i)
                }
                _ => continue,
            };
            if seen.insert(key, ()).is_none() {
                out.push((key, def, args, inst));
            }
        }
        out
    }

    /// Resolves the associated constant uses once every body is typed:
    /// the closed ones, then each instance's in its arguments; rejects a
    /// cycle of closed constant aliases.
    pub(super) fn resolve_const_uses(&mut self) -> TResult<()> {
        if self.consts.uses.is_empty() {
            return Ok(());
        }
        for at in 0..self.consts.uses.len() {
            self.closed_use(at)?;
        }
        // A pattern's value is selected over the body's own parameters.
        for at in 0..self.consts.pattern_keys.len() {
            let key = self.consts.pattern_keys[at];
            if self.consts.use_dep.contains_key(&(NONE, key)) {
                continue;
            }
            let (def, args) = self.out.const_uses[&key];
            let generic = self
                .out
                .types
                .list(args)
                .iter()
                .any(|&t| self.out.types.has_params(t));
            let dep = match self.select_dep(def, args, key) {
                Err(error) if generic && error.message == UNRESOLVED => {
                    return Err(self.key_error(key, SYMBOLIC));
                }
                dep => dep?,
            };
            if generic && let Dep::Inst(i) = dep {
                self.consts.pattern_origin.entry(i).or_insert(key);
            }
            self.consts.use_dep.insert((NONE, key), dep);
        }
        let mut next = 0;
        while next < self.consts.insts.len() {
            self.instance_uses(next as u32)?;
            next += 1;
        }
        self.check_alias_cycles()?;
        if self.semantics {
            self.collect_dispatches();
        }
        Ok(())
    }

    /// The completed value dispatches (the trait view): the selections a
    /// constant context demands (a const argument's, a free constant's or
    /// static's initializer's, a discriminant's or a pattern's use) and,
    /// transitively, the uses of each selected initializer in its
    /// arguments. Executable uses wait for specialization; an inherent
    /// constant whose initializer reads no associated constant is
    /// evaluated from its template without one.
    fn collect_dispatches(&mut self) {
        let root = self.k.root_def;
        let mut work: Vec<(u64, u32)> = Vec::new();
        for &(key, owner, _, _) in self.consts.uses.iter().rev() {
            let context = owner == root
                || match self.k.defs[owner as usize].kind {
                    DefKind::Const | DefKind::Static => self.const_owner(owner).is_none(),
                    DefKind::Enum => true,
                    _ => false,
                };
            if context {
                work.push((key, NONE));
            }
        }
        work.extend(self.consts.pattern_keys.iter().map(|&key| (key, NONE)));
        // The pattern uses with universal aliases, and their bodies.
        let mut aliased: FxMap<u64, (u32, u32)> = FxMap::default();
        if !self.use_aliases.is_empty() {
            let patterns: FxMap<u64, ()> = self
                .consts
                .pattern_keys
                .iter()
                .map(|&key| (key, ()))
                .collect();
            for &(key, _, file, root) in &self.consts.uses {
                if patterns.contains_key(&key) && self.use_aliases.contains_key(&key) {
                    aliased.insert(key, (file, root));
                }
            }
        }
        let mut seen: FxMap<(u64, u32), ()> = FxMap::default();
        let mut walked: FxMap<(u32, u32), ()> = FxMap::default();
        let mut rows: Vec<super::assoc_view::Dispatch> = Vec::new();
        while let Some((key, env)) = work.pop() {
            if seen.insert((key, env), ()).is_some() {
                continue;
            }
            let Some(dep) = self.consts.dep_of(env, key) else {
                continue;
            };
            let (selected, sargs, inst) = match dep {
                Dep::Def(s) => (s, List::EMPTY, NONE),
                Dep::Inst(i) => (
                    self.consts.insts[i as usize].0,
                    self.consts.insts[i as usize].1,
                    i,
                ),
                _ => continue,
            };
            let (def, targs) = self.out.const_uses[&key];
            // An inherent constant is its own selection: its use is a
            // dispatch only where an instance environment is built (it
            // reads associated constants, or it is read in one).
            let row = match self.const_owner(def) {
                Some(ConstOwner::Inherent(_)) => {
                    !self.params_of(def).is_empty()
                        && (env != NONE || self.consts.uses_in.contains_key(&selected))
                }
                _ => true,
            };
            if row {
                let actual: Vec<TyId> = match env {
                    NONE => Vec::new(),
                    i => self
                        .out
                        .types
                        .list(self.consts.insts[i as usize].1)
                        .to_vec(),
                };
                let items: Vec<TyId> = self.out.types.list(targs).to_vec();
                // A demanded use keeps its lifetimes (its trait's, then
                // its types'); an instance's uses are erased.
                let regions = match env {
                    NONE => self
                        .out
                        .const_regions
                        .get(&key)
                        .copied()
                        .unwrap_or(List::EMPTY),
                    _ => List::EMPTY,
                };
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| match env {
                        NONE => t,
                        _ => {
                            let t = self.out.types.subst(
                                t,
                                ty::Subst {
                                    regions: None,
                                    types: &actual,
                                },
                            );
                            self.out.types.erase_regions(t)
                        }
                    })
                    .collect();
                // A pattern's use in a body with universal aliases is
                // selected again once every body is typed, over the
                // body's lifetimes (`pattern/trait-lifetime-proven`).
                let place = aliased.get(&key).copied().filter(|_| env == NONE);
                let aliases = place.and_then(|_| self.use_aliases.get(&key).cloned());
                let items: Vec<TyId> = match &aliases {
                    Some(aliases) => {
                        let universal: Vec<Region> = (0..aliases.len() as u32)
                            .map(|k| Region::bound(0, k))
                            .collect();
                        items
                            .into_iter()
                            .map(|t| self.out.types.map_vars(t, aliases, &universal))
                            .collect()
                    }
                    None => items,
                };
                let args = self.out.types.intern_list(&items);
                let chosen = aliases
                    .zip(place)
                    .and_then(|(aliases, place)| {
                        self.reselect_pattern(place, def, (regions, &items), aliases.len() as u32)
                    })
                    .unwrap_or_else(|| {
                        self.selected_arguments((def, regions, args), selected, sargs)
                    });
                rows.push((def, (regions, args), selected, chosen));
            }
            if walked.insert((selected, inst), ()).is_none() {
                let keys = self
                    .consts
                    .uses_in
                    .get(&selected)
                    .map_or(&[][..], Vec::as_slice);
                work.extend(keys.iter().rev().map(|&k| (k, inst)));
            }
        }
        let types = &self.out.types;
        rows.sort_by(|a, b| {
            (a.0, types.list(a.1.1), types.list(a.1.0)).cmp(&(
                b.0,
                types.list(b.1.1),
                types.list(b.1.0),
            ))
        });
        rows.dedup_by_key(|r| (r.0, r.1));
        self.out.assoc.dispatches = rows;
    }

    /// The semantic view's selection, after every body is typed, of trait
    /// constant `def` for a pattern use in the body rooted at `(file,
    /// root)` at lifetimes `regions` and types `items` over the body's
    /// `count` lifetimes: fresh `inference`
    /// regions at the body's root for those lifetimes (each equal to
    /// it), the goal's types under them, then the selected impl's
    /// lifetimes, its header equal to the goal (goal first) and its
    /// region outlives predicates. Returns the selected impl constant's
    /// arguments, `None` for another selection.
    fn reselect_pattern(
        &mut self,
        (file, root): (u32, u32),
        def: u32,
        (regions, items): (List, &[TyId]),
        count: u32,
    ) -> Option<(List, List)> {
        let &t = self.out.traits.member_of.get(&def)?;
        let erased: Vec<TyId> = items
            .iter()
            .map(|&t| self.out.types.erase_regions(t))
            .collect();
        let erased = self.out.types.intern_list(&erased);
        let (imp, out) = self.with_records(|out| out.const_impl(t, erased))?;
        let (self_def, tref) = {
            let i = &self.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let own = self.out.traits.impls[imp as usize]
            .consts
            .iter()
            .find(|m| m.0 == def)?
            .1;
        if own == NONE {
            return None;
        }
        let lifetimes = self.impl_lifetime_count(self_def);
        let body = crate::names::node_key(file, root);
        let next = *self.body_regions.get(&body)?;
        self.body_regions.insert(body, next + count + lifetimes);
        let site = (file, root);
        let var = |id: u32| super::RegionRecord::Var {
            id,
            body: site,
            source: site,
            origin: "inference",
        };
        let fresh: Vec<Region> = (next..next + count).map(Region::var).collect();
        let vars: Vec<Region> = (next + count..next + count + lifetimes)
            .map(Region::var)
            .collect();
        for id in next..next + count + lifetimes {
            self.out.regions.push(var(id));
        }
        let equal = |left: Region, right: Region| super::RegionRecord::Equal {
            body: site,
            left: left.raw(),
            right: right.raw(),
        };
        for (k, &r) in fresh.iter().enumerate() {
            self.out.regions.push(equal(r, Region::bound(0, k as u32)));
        }
        let goal: Vec<TyId> = items
            .iter()
            .map(|&t| self.out.types.substitute(t, &fresh))
            .collect();
        let templates: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        for (template, &g) in templates.into_iter().zip(&goal) {
            let s = ty::Subst {
                regions: Some(&vars),
                types: &out,
            };
            let header = self.out.types.subst(template, s);
            super::semantic::region_pairs(&self.out.types, g, header, &mut pairs);
        }
        let given: Vec<Region> = self
            .out
            .types
            .list(regions)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let header_args: Vec<Region> = self
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let bind = |r: Region| match r.as_bound() {
            Some((0, k)) => vars.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        pairs.extend(given.iter().copied().zip(header_args.into_iter().map(bind)));
        for (g, i) in pairs {
            if g != i && g.as_bound().is_none() && i.as_bound().is_none() {
                self.out.regions.push(equal(g, i));
            }
        }
        for p in self.owner_outlives(self_def) {
            if let super::Subject::Region(r) = p.subject {
                self.out.regions.push(super::RegionRecord::RegionOutlives {
                    body: site,
                    source: site,
                    longer: bind(r).raw(),
                    shorter: bind(p.bound).raw(),
                });
            }
        }
        let bound = self.out.header_regions(imp, lifetimes, &given, &goal);
        let raws: Vec<u32> = bound.iter().map(|r| r.raw()).collect();
        Some((
            self.out.types.intern_list(&raws),
            self.out.types.intern_list(&out),
        ))
    }

    /// The arguments of the constant `selected` (with type arguments
    /// `sargs`) that a dispatch of declaration `def` at lifetimes
    /// `regions` and types `args` selects: the declaration's own when it
    /// is selected (a default), else its impl's lifetimes as the impl
    /// header binds them to the goal, then `sargs`.
    fn selected_arguments(
        &mut self,
        (def, regions, args): (u32, List, List),
        selected: u32,
        sargs: List,
    ) -> (List, List) {
        if selected == def {
            return (regions, args);
        }
        let Some(&imp) = self.out.traits.impl_member.get(&selected) else {
            return (List::EMPTY, sargs);
        };
        let self_def = self.out.traits.impls[imp as usize].self_def;
        let count = self.impl_lifetime_count(self_def);
        if count == 0 {
            return (List::EMPTY, sargs);
        }
        let given: Vec<ty::Region> = self
            .out
            .types
            .list(regions)
            .iter()
            .map(|&r| ty::Region::from_raw(r))
            .collect();
        let goal: Vec<TyId> = self.out.types.list(args).to_vec();
        let bound = self
            .out
            .header_regions_as(imp, count, (&given, &goal), self.semantics);
        let raws: Vec<u32> = bound.iter().map(|r| r.raw()).collect();
        (self.out.types.intern_list(&raws), sargs)
    }

    /// The value pattern use `id` (a pseudo constant past the
    /// definitions) reads: its selected dependency. An instance over the
    /// body's parameters supplies a value only when its initializer does
    /// not use its owner's parameters.
    pub(super) fn pattern_dep(&self, id: u32) -> TResult<Dep> {
        let key = self.consts.pattern_keys[id as usize - self.k.defs.len()];
        let Some(dep) = self.consts.dep_of(NONE, key) else {
            return Err(self.key_error(key, UNRESOLVED));
        };
        if let Dep::Inst(i) = dep
            && let Some((file, node)) = self.retained_param(i)
        {
            return Err(self.error(file, node, RETAINS_PARAM));
        }
        Ok(dep)
    }

    /// The first use of an owner parameter in instance `i`'s initializer
    /// or, in use order, in the instances it reads, when its arguments
    /// are the body's parameters (a static scan: an untaken branch
    /// counts, `unused-branch`).
    fn retained_param(&self, i: u32) -> Option<(u32, NodeId)> {
        let mut work = vec![i];
        let mut seen: FxMap<u32, ()> = FxMap::default();
        while let Some(i) = work.pop() {
            if seen.insert(i, ()).is_some() {
                continue;
            }
            let (selected, args) = self.consts.insts[i as usize];
            // (An imported initializer is its provider's: checked there.)
            if !self
                .out
                .types
                .list(args)
                .iter()
                .any(|&t| self.out.types.has_params(t))
                || self.k.imported.contains(selected)
            {
                continue;
            }
            let (file, _, item) = self.item_of(selected);
            if let ItemKind::Const {
                value: Some(value), ..
            } = item.kind
                && let Some(node) = self.value_param_use(file, value)
            {
                return Some((file, node));
            }
            let keys = self
                .consts
                .uses_in
                .get(&selected)
                .map_or(&[][..], Vec::as_slice);
            for &key in keys.iter().rev() {
                if let Some(Dep::Inst(j)) = self.consts.dep_of(i, key) {
                    work.push(j);
                }
            }
        }
        None
    }

    /// Resolves, for an early evaluation (readiness: a const argument
    /// reads a selected value before every body is typed), the closed
    /// uses recorded since the last call and the uses of each instance
    /// whose template initializer is checked by now. The final
    /// resolution repeats them to the same values.
    pub(super) fn resolve_early_uses(&mut self) -> TResult<()> {
        while self.consts.early_uses < self.consts.uses.len() {
            let at = self.consts.early_uses;
            self.consts.early_uses += 1;
            self.closed_use(at)?;
        }
        let mut at = 0;
        while at < self.consts.early_insts.len() {
            let i = self.consts.early_insts[at];
            let selected = self.consts.insts[i as usize].0;
            if !self.anon.checked.contains_key(&selected) {
                at += 1;
                continue;
            }
            self.consts.early_insts.swap_remove(at);
            self.instance_uses(i)?;
        }
        Ok(())
    }

    /// Resolves use `at` (in typing order) when its body is closed.
    fn closed_use(&mut self, at: usize) -> TResult<()> {
        let (key, owner, _, _) = self.consts.uses[at];
        if !self.params_of(owner).is_empty() {
            return Ok(());
        }
        let (def, args) = self.out.const_uses[&key];
        if self
            .out
            .types
            .list(args)
            .iter()
            .any(|&t| self.out.types.has_params(t))
        {
            return Ok(());
        }
        let dep = self.select_dep(def, args, key)?;
        if self.semantics && !self.consts.use_dep.contains_key(&(NONE, key)) {
            self.evaluated_header(at, def, args);
        }
        self.consts.use_dep.insert((NONE, key), dep);
        Ok(())
    }

    /// The semantic view of evaluating trait constant use `at` (of `def`
    /// at `args`) in a constant context: its selection instantiates the
    /// impl's header with fresh regions continuing the body's numbering
    /// (no records: `member-lifetimes/equal-reference-early` interns
    /// `S<'2>` before the selected initializer is typed).
    fn evaluated_header(&mut self, at: usize, def: u32, args: List) {
        let (_, owner, file, root) = self.consts.uses[at];
        let context = owner == self.k.root_def
            || match self.k.defs[owner as usize].kind {
                DefKind::Const | DefKind::Static => self.const_owner(owner).is_none(),
                DefKind::Enum => true,
                _ => false,
            };
        let Some(&t) = self.out.traits.member_of.get(&def).filter(|_| context) else {
            return;
        };
        let items: Vec<TyId> = self.out.types.list(args).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| self.out.types.erase_regions(t))
            .collect();
        let erased = self.out.types.intern_list(&items);
        let Some((imp, out)) = self.with_records(|out| out.const_impl(t, erased)) else {
            return;
        };
        let (self_def, tref) = {
            let i = &self.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.impl_lifetime_count(self_def);
        let body = crate::names::node_key(file, root);
        let Some(&next) = self.body_regions.get(&body).filter(|_| count > 0) else {
            return;
        };
        self.body_regions.insert(body, next + count);
        let regions: Vec<ty::Region> = (next..next + count).map(ty::Region::var).collect();
        let templates: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        for template in templates {
            let s = ty::Subst {
                regions: Some(&regions),
                types: &out,
            };
            self.out.types.subst(template, s);
        }
    }

    /// Resolves the uses of instance `i`'s template under its arguments.
    fn instance_uses(&mut self, i: u32) -> TResult<()> {
        let (selected, sargs) = self.consts.insts[i as usize];
        let actual: Vec<TyId> = self.out.types.list(sargs).to_vec();
        let keys = self
            .consts
            .uses_in
            .get(&selected)
            .cloned()
            .unwrap_or_default();
        for key in keys {
            let (def, targs) = self.out.const_uses[&key];
            let items: Vec<TyId> = self.out.types.list(targs).to_vec();
            let s = ty::Subst {
                regions: None,
                types: &actual,
            };
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| self.out.types.subst(t, s))
                .collect();
            let args = self.out.types.intern_list(&items);
            // A generic pattern's instance cannot select over its
            // symbolic arguments: the pattern's error.
            let origin = self.consts.pattern_origin.get(&i).copied();
            let dep = match self.select_dep(def, args, key) {
                Err(error)
                    if error.message == UNRESOLVED
                        && let Some(pattern) = origin =>
                {
                    return Err(self.key_error(pattern, SYMBOLIC));
                }
                dep => dep?,
            };
            if let (Some(pattern), Dep::Inst(j)) = (origin, dep) {
                self.consts.pattern_origin.entry(j).or_insert(pattern);
            }
            self.consts.use_dep.insert((i, key), dep);
        }
        Ok(())
    }

    /// The value use `key` of `def` over closed `args` reads: the
    /// selected constant, or its instance.
    fn select_dep(&mut self, def: u32, args: List, key: u64) -> TResult<Dep> {
        let items: Vec<TyId> = self.out.types.list(args).to_vec();
        // An instance's arguments can name closed projections (a trait
        // default's `<Self::Out as K>::C` for `Self = u8`): selection
        // reads their normal forms.
        let items: Vec<TyId> = items
            .into_iter()
            .map(
                |t| match self.out.types.has_projections(t) && !self.out.types.has_params(t) {
                    true => self.normalize_in(t, None),
                    false => self.out.types.erase_regions(t),
                },
            )
            .collect();
        let args = self.out.types.intern_list(&items);
        self.consts.shapes.entry(key).or_insert(args);
        // An early evaluation readies the impls the use selects: a trait
        // default's use through its supertrait assumption selected none
        // while typed (zmij's `FloatTraits` default reads
        // `Self::MANTISSA_DIGITS` of `Float` at `Self = f64`).
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            let trait_def = self.out.traits.decls[t as usize].def;
            let head = items
                .first()
                .and_then(|&t| super::traits::head_key(&self.out.types, t));
            self.ready_trait_for(trait_def, head)?;
        }
        // Several matching impls are told apart by the completed storage
        // tails of their sized parameters' arguments (`tail-overlap`).
        let Some((selected, sargs)) = self.with_records(|out| out.select_const(def, args)) else {
            return Err(self.key_error(key, UNRESOLVED));
        };
        if sargs == List::EMPTY {
            return Ok(Dep::Def(selected));
        }
        if let Some(&i) = self.consts.inst_of.get(&(selected, sargs)) {
            return Ok(Dep::Inst(i));
        }
        if self.consts.insts.len() >= MAX_INSTANCES {
            return Err(self.key_error(key, TOO_MANY));
        }
        let i = self.consts.insts.len() as u32;
        self.consts.insts.push((selected, sargs));
        self.consts.inst_of.insert((selected, sargs), i);
        // An instance an early evaluation selects (the first one's before
        // its fact index exists) resolves its uses once its template is
        // checked.
        if self.anon.early.is_some() || self.anon.depth > 0 {
            self.consts.early_insts.push(i);
        }
        Ok(Dep::Inst(i))
    }

    /// An error at the node of key `key`.
    fn key_error(&self, key: u64, message: &'static str) -> TypeError {
        let (file, node) = ((key >> 32) as u32, key as u32);
        self.error(file, NodeId::from_index(node), message)
    }

    /// The closed associated constant a closed constant's initializer
    /// aliases (a path to it, parentheses aside), if any.
    fn alias_of(&self, def: u32) -> Option<u32> {
        if self.k.imported.contains(def) {
            return None;
        }
        let (file, _, item) = self.item_of(def);
        let ItemKind::Const {
            value: Some(mut at),
            ..
        } = item.kind
        else {
            return None;
        };
        let ast = &self.k.files[file as usize].ast;
        while let Kind::Group(inner) = ast.node(at).kind {
            at = inner;
        }
        if !matches!(
            ast.node(at).kind,
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
        ) {
            return None;
        }
        let key = crate::names::node_key(file, at.index());
        match self.consts.use_dep.get(&(NONE, key)) {
            Some(&Dep::Def(target)) if self.const_owner(target).is_some() => Some(target),
            _ => None,
        }
    }

    /// Rejects a cycle of closed associated constants each of whose
    /// initializer names the next (used or not), at the initializer of
    /// the first in definition order.
    fn check_alias_cycles(&mut self) -> TResult<()> {
        let mut done: FxMap<u32, ()> = FxMap::default();
        for def in self.k.own_defs() {
            if done.contains_key(&def)
                || self.const_owner(def).is_none()
                || !self.params_of(def).is_empty()
                || self.k.imported.contains(def)
            {
                continue;
            }
            let mut path: Vec<u32> = vec![def];
            let mut at = def;
            while let Some(next) = self.alias_of(at) {
                if path.contains(&next) {
                    let (file, node, item) = self.item_of(def);
                    let init = match item.kind {
                        ItemKind::Const { value: Some(v), .. } => v,
                        _ => node,
                    };
                    return Err(self.error(file, init, ALIAS_CYCLE));
                }
                if done.contains_key(&next) {
                    break;
                }
                path.push(next);
                at = next;
            }
            for d in path {
                done.insert(d, ());
            }
        }
        Ok(())
    }

    /// Evaluates the associated constants the non-generic function
    /// bodies use, in typing order: a failing evaluation is the use's
    /// error (a dependency cycle at the using body); one the evaluator
    /// does not support waits for the constant machine.
    pub(super) fn evaluate_const_uses(&mut self, solved: &mut Solved) -> TResult<()> {
        let uses = std::mem::take(&mut self.consts.uses);
        for &(key, owner, file, root) in &uses {
            if self.k.defs[owner as usize].kind != DefKind::Function
                || !self.params_of(owner).is_empty()
            {
                continue;
            }
            let Some(&dep) = self.consts.use_dep.get(&(NONE, key)) else {
                continue;
            };
            if let Err(error) = self.demand_root(solved, dep) {
                solved.reopen();
                // A value outside the typer's evaluator (statements, a
                // `const fn` call) or an imported constant without a
                // published value is the constant machine's: lowering
                // evaluates the instance it reads.
                if super::discr::is_machine_value(error.message) {
                    continue;
                }
                if error.message == super::discr::CYCLE || error.message == USE_CYCLE {
                    return Err(self.error(file, NodeId::from_index(root), USE_CYCLE));
                }
                return Err(error);
            }
        }
        self.consts.uses = uses;
        Ok(())
    }
}

/// The inputs of `ty`'s projections with regions, outer first, each
/// projection's in order (a projection input is the inner projection's).
fn projection_inputs(types: &ty::Types, ty: TyId) -> Vec<TyId> {
    let mut inputs = Vec::new();
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Projection { targs, .. } => {
                let items = types.list(targs);
                inputs.extend(
                    items
                        .iter()
                        .copied()
                        .filter(|&i| types.has_regions(i) && !types.has_projections(i)),
                );
                stack.extend(items.iter().rev().copied());
            }
            TyKind::Adt { targs: items, .. } | TyKind::Tuple(items) => {
                stack.extend(types.list(items).iter().rev().copied())
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Function { params, result, .. } => {
                stack.push(result);
                stack.extend(types.list(params).iter().rev().copied());
            }
            _ => {}
        }
    }
    inputs
}
