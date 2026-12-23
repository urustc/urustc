//! Typed receivers and signature sizes of a source core (PA43, PA44).
//!
//! A method's typed receiver reaches its `Self` through rustc's receiver
//! chain: a reference is read through, and any other step type `R` holds
//! `R: LegacyReceiver` and `R: Deref`, whose `Target` is the next step
//! ([`Cx::check_source_receiver`]). A step without its implementations,
//! or a chain that ends elsewhere, is an error at the parameter.
//!
//! The plain types view lists what the reference interns for it and for
//! the signature's `Sized` requirements, per function in definition
//! order (probes `student.tests/pa43/receivers`, for a signature of `n`
//! lifetimes):
//!
//! - the receiver under fresh regions `region:1..n`, then erased;
//! - per step: the header of each `LegacyReceiver` impl of the step's
//!   head at the next fresh regions, each `Deref` impl's at the next,
//!   the `Target` projection over the declared and the fresh step, and
//!   the `Deref` headers once more at the next;
//! - per parameter and result: each aggregate type argument (the last
//!   sibling's first, outer before inner) under the next `n` regions,
//!   then each erased.

use super::traits::{Lang, TraitRef, head_key};
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{DefKind, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};

pub(super) const CHAIN: &str =
    "receiver requires its actual implementation and Target chain to Self";

/// How many steps a receiver takes before it is no chain to `Self`
/// (rustc's autoderef recursion limit).
const STEPS: u32 = 128;

/// How many goals one receiver's proofs may take; more prove nothing.
const WORK: u32 = 1 << 12;

/// A receiver chain's proofs.
#[derive(Default)]
pub(super) struct Proofs {
    /// The fresh regions used so far.
    next: u32,
    /// The goals being proved: one that needs itself has no proof
    /// (`impl<P: Deref> Deref for P`).
    open: Vec<(u32, TyId)>,
    /// How many goals were met ([`WORK`]).
    work: u32,
}

/// The impl a proof selected: its fresh lifetimes' values and its type
/// arguments.
pub(super) struct Selected {
    imp: u32,
    regions: Vec<Region>,
    terms: Vec<TyId>,
}

impl Cx<'_> {
    /// Function `def`'s receiver chain, and in the plain types view the
    /// signature forms of the module documentation. Other pipelines keep
    /// their type table.
    pub(super) fn check_source_signature(&mut self, def: u32) -> TResult<()> {
        if self.out.def_ty[def as usize] == NONE || !self.proves_receivers() {
            return Ok(());
        }
        if self.typed_receiver(def).is_some() {
            self.demand_lang_trait(Lang::LegacyReceiver, "legacy_receiver");
            self.demand_lang_trait(Lang::Deref, "deref");
        }
        let mark = self.out.types.mark();
        let count = self.out.generics_of(def).0.len() as u32;
        let checked = self.check_source_receiver(def, count);
        if self.types_view
            && let Ok(next) = checked
        {
            self.sized_argument_forms(def, count, next);
        } else {
            self.out.types.rollback(mark);
        }
        checked.map(|_| ())
    }

    /// Whether typed receivers that reach no `Self` by their shape wait
    /// for a proof by the `LegacyReceiver` and `Deref` traits: in a source
    /// core that declares both, and in a crate of the hosted toolchain,
    /// whose core does (`self: Rc<Self>`).
    pub(super) fn proves_receivers(&self) -> bool {
        let declared = |(lang, role)| {
            self.out.traits.lang_trait(lang).is_some()
                || (self
                    .k
                    .imported
                    .source_role(crate::metadata::LANG_ROLE, role))
                .is_some()
        };
        (self.source_core() || self.k.hosted && self.k.imported.has_source_core())
            && [
                (Lang::LegacyReceiver, "legacy_receiver"),
                (Lang::Deref, "deref"),
            ]
            .into_iter()
            .all(declared)
    }

    /// Those two traits, once [`Cx::check_source_signature`] asked for
    /// them.
    fn receiver_traits(&self) -> Option<(u32, u32)> {
        let traits = &self.out.traits;
        let legacy = traits.lang_trait(Lang::LegacyReceiver)?;
        Some((legacy, traits.lang_trait(Lang::Deref)?))
    }

    /// The parameter node and type of method `def`'s typed receiver, and
    /// its `Self` type.
    fn typed_receiver(&self, def: u32) -> Option<(u32, NodeId, TyId, TyId)> {
        let traits = &self.out.traits;
        let own = if let Some(&t) = traits.member_of.get(&def) {
            traits.decls[t as usize].self_term
        } else if let Some(&at) = traits.impl_member.get(&def) {
            traits
                .selfs
                .get(&traits.impls[at as usize].self_def)?
                .template
        } else {
            let self_def = self.out.inherent.members.get(&def)?;
            self.out.inherent.selfs.get(self_def)?.template
        };
        let (file, _, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return None;
        };
        let ast = &self.k.files[file as usize].ast;
        let param = NodeId::from_index(*ast.list(sig.params).first()?);
        let Kind::Parameter { pat, ty: Some(_) } = ast.node(param).kind else {
            return None;
        };
        if !self.is_self_binding(file, pat) {
            return None;
        }
        let first = *self.signature_parts(def)?.0.first()?;
        Some((file, param, first, own))
    }

    /// Whether method `def`'s typed receiver reaches its `Self` through a
    /// type that is no reference.
    fn steps_to_self(&self, def: u32) -> bool {
        let Some((_, _, mut step, own)) = self.typed_receiver(def) else {
            return false;
        };
        while !self.is_own(step, own)
            && let TyKind::Reference { referent, .. } = self.out.types.kind(step)
        {
            step = referent;
        }
        !self.is_own(step, own)
    }

    /// Whether method `def` is the `deref` that takes a receiver type to
    /// its `Target`: of a nominal type that `LegacyReceiver` is
    /// implemented for, by an implementation with lifetimes (`impl<T>
    /// Deref for Pin<&mut T>`).
    fn derefs_receiver(&self, def: u32) -> bool {
        let traits = &self.out.traits;
        let (Some((legacy, deref)), Some(&at)) =
            (self.receiver_traits(), traits.impl_member.get(&def))
        else {
            return false;
        };
        let imp = &traits.impls[at as usize];
        let (tref, lifetimes) = (imp.tref, imp.lifetimes);
        let types = &self.out.types;
        let own = types.list(tref.targs)[0];
        tref.def == deref
            && lifetimes > 0
            && matches!(types.kind(own), TyKind::Adt { .. })
            && head_key(types, own).is_some_and(|key| traits.by_head.contains_key(&(legacy, key)))
    }

    /// Checks method `def`'s typed receiver (its signature has `count`
    /// lifetimes) against the module's receiver chain: the number of
    /// fresh regions its proofs used.
    fn check_source_receiver(&mut self, def: u32, count: u32) -> TResult<u32> {
        let Some((legacy, deref)) = self.receiver_traits() else {
            return Ok(0);
        };
        let Some((file, param, receiver, own)) = self.typed_receiver(def) else {
            return Ok(0);
        };
        let vars: Vec<Region> = (1..=count).map(Region::var).collect();
        let bounds: Vec<Region> = (0..count).map(|i| Region::bound(0, i)).collect();
        // The step under the signature's binder.
        let mut declared = receiver;
        let mut proofs = Proofs::default();
        for _ in 0..STEPS {
            while !self.is_own(declared, own)
                && let TyKind::Reference { referent, .. } = self.out.types.kind(declared)
            {
                declared = referent;
            }
            if self.is_own(declared, own) {
                return Ok(proofs.next);
            }
            let step = self.out.types.subst(
                declared,
                Subst {
                    regions: Some(&vars),
                    types: &[],
                },
            );
            self.out.types.static_regions(step);
            proofs.next = proofs.next.max(count);
            let found = self.prove_receiver(legacy, step, &mut proofs).is_some()
                && self.prove_receiver(deref, step, &mut proofs).is_some();
            let target = match found {
                true => self.receiver_target(deref, (declared, step), &mut proofs)?,
                false => None,
            };
            let Some(target) = target else {
                // The assumptions and implementations that decide a
                // projection are not elaborated yet.
                let types = &self.out.types;
                if types.has_projections(declared) || types.has_projections(own) {
                    self.late_receivers.push((param, def, declared, own));
                    return Ok(proofs.next);
                }
                return Err(self.error(file, param, CHAIN));
            };
            declared = self.out.types.map_vars(target, &vars, &bounds);
        }
        Err(self.error(file, param, CHAIN))
    }

    /// Whether `ty` is the method's `Self` type `own`, up to its
    /// lifetimes.
    fn is_own(&self, ty: TyId, own: TyId) -> bool {
        ty == own || super::assoc::same_erased(&self.out.types, ty, own)
    }

    /// The one impl of `trait_def` that `goal` meets, its where-clauses on
    /// receiver traits proved in turn: each candidate's header is interned
    /// at the fresh regions after `proofs.next`, which the selected one
    /// takes.
    pub(super) fn prove_receiver(
        &mut self,
        trait_def: u32,
        goal: TyId,
        proofs: &mut Proofs,
    ) -> Option<Selected> {
        proofs.work += 1;
        if proofs.work > WORK || proofs.open.contains(&(trait_def, goal)) {
            return None;
        }
        proofs.open.push((trait_def, goal));
        let found = self.select_receiver(trait_def, goal, proofs);
        proofs.open.pop();
        found
    }

    fn select_receiver(
        &mut self,
        trait_def: u32,
        goal: TyId,
        proofs: &mut Proofs,
    ) -> Option<Selected> {
        let next = proofs.next;
        let head = head_key(&self.out.types, goal);
        let mut found = None;
        for at in 0..self.out.traits.impls.len() as u32 {
            let i = &self.out.traits.impls[at as usize];
            let (TraitRef { def, targs, .. }, self_def) = (i.tref, i.self_def);
            if def != trait_def || self.out.traits.negative.contains_key(&at) {
                continue;
            }
            let lifetimes = i.lifetimes;
            let header = self.out.types.list(targs)[0];
            let key = head_key(&self.out.types, header);
            if key.is_some() && key != head {
                continue;
            }
            let fresh: Vec<Region> = (next + 1..=next + lifetimes).map(Region::var).collect();
            let header = self.out.types.subst(
                header,
                Subst {
                    regions: Some(&fresh),
                    types: &[],
                },
            );
            let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let mut bound = Bound {
                params: &params,
                fresh: &fresh,
                regions: vec![Region::STATIC; fresh.len()],
                terms: vec![NONE; params.len()],
            };
            if !bound.matches(&self.out.types, header, goal) {
                continue;
            }
            let (regions, terms) = (bound.regions, bound.terms);
            proofs.next = next + lifetimes;
            let held = self.receiver_bounds_hold(&params, &terms, proofs);
            let after = std::mem::replace(&mut proofs.next, next);
            if held && found.is_none() {
                let selected = Selected {
                    imp: at,
                    regions,
                    terms,
                };
                found = Some((selected, after));
            }
        }
        let (selected, after) = found?;
        proofs.next = after;
        Some(selected)
    }

    /// Whether type arguments `terms` of `params` meet their written
    /// bounds on the receiver traits (`impl<P: Deref> Deref for Pin<P>`).
    fn receiver_bounds_hold(
        &mut self,
        params: &[u32],
        terms: &[TyId],
        proofs: &mut Proofs,
    ) -> bool {
        if self.param_bounds.is_none() {
            self.index_param_bounds();
        }
        let langs = [Lang::LegacyReceiver, Lang::Deref];
        for (&param, &term) in params.iter().zip(terms) {
            let written: Vec<u32> = (self.param_bounds.as_ref())
                .and_then(|m| m.get(&param))
                .map(|b| b.iter().map(|b| b.0).collect())
                .unwrap_or_default();
            for bound in written {
                let receiver = langs
                    .iter()
                    .any(|&l| self.out.traits.lang_trait(l) == Some(bound));
                if receiver && term != NONE && self.prove_receiver(bound, term, proofs).is_none() {
                    return false;
                }
            }
        }
        true
    }

    /// The `Target` of receiver step `step` (`declared` under the
    /// signature's binder); `None` when no impl defines it.
    fn receiver_target(
        &mut self,
        deref: u32,
        (declared, step): (TyId, TyId),
        proofs: &mut Proofs,
    ) -> TResult<Option<TyId>> {
        let t = self.out.traits.of_def[&deref] as usize;
        let Some(&target) = self.out.traits.decls[t].assoc.first() else {
            return Ok(None);
        };
        for of in [declared, step] {
            let targs = self.out.types.intern_list(&[of]);
            self.out.types.intern(TyKind::Projection {
                def: target,
                owner: deref,
                args: List::EMPTY,
                targs,
            });
        }
        let mut ty = step;
        for _ in 0..STEPS {
            // (Its where-clauses' proofs here leave no region taken.)
            let from = proofs.next;
            let Some(s) = self.prove_receiver(deref, ty, proofs) else {
                return Ok(None);
            };
            let i = &self.out.traits.impls[s.imp as usize];
            proofs.next = from + i.lifetimes;
            let name = self.k.defs[target as usize].name;
            let defined = (i.assoc_defined.iter()).find(|&&d| self.k.defs[d as usize].name == name);
            let Some(&defined) = defined else {
                return Ok(None);
            };
            let template = self.impl_assoc_def(defined)?;
            let value = self.out.types.subst(
                template,
                Subst {
                    regions: Some(&s.regions),
                    types: &s.terms,
                },
            );
            // `P::Target` of `impl<P: Deref> Deref for Pin<P>`.
            match self.out.types.kind(value) {
                TyKind::Projection { def, targs, .. } if def == target => {
                    ty = self.out.types.list(targs)[0];
                }
                _ => return Ok(Some(value)),
            }
        }
        Ok(None)
    }

    /// The signature's aggregate type arguments under fresh regions after
    /// `base`, then erased, per parameter and result type.
    fn sized_argument_forms(&mut self, def: u32, count: u32, base: u32) {
        let Some((params, result, _)) = self.signature_parts(def) else {
            return;
        };
        let fresh: Vec<Region> = (base + 1..=base + count).map(Region::var).collect();
        for ty in params.into_iter().chain([result]) {
            self.aggregate_argument_forms(ty, &fresh);
        }
    }

    /// The type arguments of the aggregates `ty` names under its binder's
    /// lifetimes as `fresh`, then erased.
    pub(super) fn aggregate_argument_forms(&mut self, ty: TyId, fresh: &[Region]) {
        let arguments = aggregate_arguments(&self.out.types, ty);
        for &t in &arguments {
            self.out.types.subst(
                t,
                Subst {
                    regions: Some(fresh),
                    types: &[],
                },
            );
        }
        for &t in &arguments {
            self.out.types.static_regions(t);
        }
    }
}

impl super::body::Body<'_, '_> {
    /// A source core's plain types view proves its functions' parameters'
    /// aggregate type arguments sized as a body ends, under the function's
    /// universal aliases ([`Body::end_view_aliases`]): a method's whose
    /// typed receiver steps through a nominal type to `Self` (`self:
    /// Pin<&mut Self>`; not `&self`, `self: Self` or a function's
    /// parameter) and that step's own `deref`, created at the receiver's
    /// binding `node`.
    pub(super) fn parameter_aliases(&mut self, node: NodeId, ty: TyId) {
        if !self.cx.types_view || !self.cx.source_core() {
            return;
        }
        if self.cx.is_self_binding(self.file, node)
            && (self.cx.steps_to_self(self.def) || self.cx.derefs_receiver(self.def))
        {
            self.view_aliases.site = Some(node);
        }
        if self.view_aliases.site.is_some() {
            let arguments = aggregate_arguments(&self.cx.out.types, ty);
            self.view_aliases.arguments.extend(arguments);
        }
    }

    /// The call an implementation of the language member `poll` ends in,
    /// where its body's aliases are recorded instead of at the receiver
    /// (`fn poll(..) -> Poll<u16> { Poll::Ready(37) }`; not a method call,
    /// a `return` or a branch's value).
    fn poll_tail(&self) -> Option<NodeId> {
        let &at = self.cx.out.traits.impl_member.get(&self.def)?;
        let (future, poll) = self.cx.lang_member(Lang::Future, "poll")?;
        let defs = &self.cx.k.defs;
        if self.cx.out.traits.impls[at as usize].tref.def != future
            || defs[self.def as usize].name != defs[poll as usize].name
        {
            return None;
        }
        (self.cx).item_lang_as(poll, |role| (role == "poll").then_some(()))?;
        let mut value = self.root;
        while let Kind::Group(inner)
        | Kind::Block {
            tail: Some(inner), ..
        } = self.ast.node(value).kind
        {
            value = inner;
        }
        matches!(self.ast.node(value).kind, Kind::Call { .. }).then_some(value)
    }

    /// The plain types view's universal aliases, created at `node` when
    /// the body has none yet: a fresh region per lifetime of its function
    /// (a constant's initializer has none).
    pub(super) fn ensure_view_aliases(&mut self, node: NodeId) {
        if !self.cx.types_view
            || !self.view_aliases.regions.is_empty()
            || self.def == NONE
            || self.cx.k.defs[self.def as usize].kind != DefKind::Function
        {
            return;
        }
        let count = self.cx.out.generics_of(self.def).0.len() as u32;
        self.view_aliases.regions = (0..count)
            .map(|_| self.fresh_region(node, "universal-alias"))
            .collect();
    }

    /// Ends a body's plain types view: its aliases equal their lifetimes,
    /// and [`Body::parameter_aliases`]' arguments are proved under them.
    /// A body typed as the semantic view's has its own aliases
    /// ([`Body::ensure_aliases`]).
    pub(super) fn end_view_aliases(&mut self) {
        let own = self.cx.semantics;
        if let Some(node) = self.view_aliases.site {
            let node = self.poll_tail().unwrap_or(node);
            match own {
                true => self.ensure_aliases(node),
                false => self.ensure_view_aliases(node),
            }
        }
        let ViewAliases {
            mut regions,
            arguments,
            ..
        } = std::mem::take(&mut self.view_aliases);
        if own {
            regions.clone_from(&self.aliases);
        }
        let body = (self.file, self.root.index());
        for (index, var) in regions.iter().enumerate().filter(|_| !own) {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: var.raw(),
                right: Region::bound(0, index as u32).raw(),
            });
        }
        for t in arguments {
            self.cx.out.types.subst(
                t,
                Subst {
                    regions: Some(&regions),
                    types: &[],
                },
            );
        }
    }
}

/// A body's universal aliases in the plain types view, and its
/// parameters' proofs under them ([`Body::parameter_aliases`]).
#[derive(Default)]
pub(super) struct ViewAliases {
    pub regions: Vec<Region>,
    site: Option<NodeId>,
    arguments: Vec<TyId>,
}

/// The type arguments of the aggregates `ty` names outside function
/// pointers, in the reference's obligation order: an aggregate's own in
/// order, then the parts', the last first.
fn aggregate_arguments(types: &Types, ty: TyId) -> Vec<TyId> {
    let mut found = Vec::new();
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Adt { targs, .. } => {
                let items = types.list(targs);
                found.extend_from_slice(items);
                stack.extend_from_slice(items);
            }
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Reference { referent: t, .. }
            | TyKind::Pointer { pointee: t, .. }
            | TyKind::Slice(t)
            | TyKind::Array { elem: t, .. }
            | TyKind::ArrayN { elem: t, .. } => stack.push(t),
            _ => {}
        }
    }
    found
}

/// A match of an impl header, at fresh lifetimes, against a goal: the
/// values of its lifetimes and type parameters. Regions never decide it.
pub(super) struct Bound<'p> {
    pub params: &'p [u32],
    pub fresh: &'p [Region],
    pub regions: Vec<Region>,
    pub terms: Vec<TyId>,
}

impl Bound<'_> {
    fn region(&mut self, header: Region, goal: Region) {
        if let Some(at) = self.fresh.iter().position(|&f| f == header) {
            self.regions[at] = goal;
        }
    }

    fn lists(&mut self, types: &Types, header: List, goal: List) -> bool {
        let (a, b) = (types.list(header), types.list(goal));
        a.len() == b.len() && (a.iter().zip(b)).all(|(&a, &b)| self.matches(types, a, b))
    }

    pub fn matches(&mut self, types: &Types, header: TyId, goal: TyId) -> bool {
        match (types.kind(header), types.kind(goal)) {
            (TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }, _)
                if self.params.contains(&def) =>
            {
                let at = self.params.iter().position(|&p| p == def).expect("a param");
                let known = std::mem::replace(&mut self.terms[at], goal);
                known == NONE || known == goal || super::assoc::same_erased(types, known, goal)
            }
            (
                TyKind::Adt {
                    def: a,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: b,
                    args: s,
                    targs: y,
                },
            ) => {
                for (&r, &s) in types.list(r).iter().zip(types.list(s)) {
                    self.region(Region::from_raw(r), Region::from_raw(s));
                }
                a == b && self.lists(types, x, y)
            }
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: a,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: b,
                },
            ) => {
                self.region(r, s);
                m == n && self.matches(types, a, b)
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => self.lists(types, x, y),
            (TyKind::Slice(a), TyKind::Slice(b)) => self.matches(types, a, b),
            _ => header == goal || super::assoc::same_erased(types, header, goal),
        }
    }
}
