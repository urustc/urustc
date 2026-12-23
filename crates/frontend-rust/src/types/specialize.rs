//! Trait impl specialization (`min_specialization`, PA31
//! `specialization-transport`; probes `/tmp/l177/sp`).
//!
//! Under the feature, two source impls whose headers overlap are ordered
//! when one's header is an instance of the other's (`impl Answer for [u8;
//! 2]` of `impl<T, const N: usize> Answer for [T; N]`): the instance
//! specializes the other, and its parent ([`Traits::spec_parent`]) is the
//! most specific impl it specializes. An overlap neither header orders
//! is the reference's error at the later impl; without the feature every
//! overlap is ([`Cx::check_trait_impls`]).
//!
//! An item a specializing impl omits is its nearest ancestor's, then the
//! trait's default (rustc's `leaf_def`), so the impl's required-item
//! checks wait for the order ([`Pending::missing`]). Selection among
//! several matching impls drops each one another matching impl
//! specializes (rustc's winnowing); an omitted member, constant or
//! associated type resolves at the ancestor that defines it, under that
//! impl's arguments matched against the goal.

use super::generics::SIZED_BOUND;
use super::traits::{Traits, match_concrete, match_deferring};
use super::ty::{Region, TyId, TyKind};
use super::{Cx, TResult, TypeError};
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::{Kind, ModifierKind, NodeId};

const UNORDERED: &str = "overlapping implementation headers have no specialization ordering";
const EQUIVALENT: &str = "equivalent overlapping implementation headers cannot specialize";
// The reference's order checks, reported without a position after the
// impls' own checks and before the bodies (`input:`).
const MUST_DEFINE: &str = "minimal specializing implementation must define an associated item";
const STATIC: &str = "minimal specialization introduces a static lifetime";
const REPEATS: &str = "minimal specializing implementation repeats a parameter";
const NON_MARKER: &str = "minimal specialization introduces a non-marker predicate";
const ASSOC_VALUES: &str = "specialization of associated values or types is not implemented";
const FINAL_MEMBER: &str = "specializing method overrides a final parent member";
const FINAL_TYPE: &str = "specializing implementation overrides a final parent associated type";
const ENDPOINT: &str = "source specialization endpoint is not a positive trait implementation";

/// Whether sourced definition `def`'s item has the `default` modifier.
fn is_default(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    if d.file == NONE {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => ast
            .item_modifier(id)
            .is_some_and(|m| m.kind == ModifierKind::Default),
        _ => false,
    }
}

/// An error at the input, without a position.
fn input_error(message: &'static str) -> TypeError {
    TypeError::new(crate::lower::INPUT, 0, message)
}

/// The order's work until every overlap is known.
#[derive(Default)]
pub(super) struct Pending {
    /// `(child, ancestor)`: impl `child`'s header is a strict instance of
    /// `ancestor`'s and they overlap.
    pub pairs: Vec<(u32, u32)>,
    /// `(impl, trait item, its kind, message)`: a required item the
    /// impl omits, an error unless an ancestor defines it.
    pub missing: Vec<(u32, u32, Item, &'static str)>,
}

/// Which mapping of an impl defines a trait item.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    Member,
    Const,
    Assoc,
}

impl Traits {
    /// Whether impl `anc` is a strict specialization ancestor of `imp`.
    pub fn specializes(&self, imp: u32, anc: u32) -> bool {
        let mut at = imp;
        while let Some(&p) = self.spec_parent.get(&at) {
            if p == anc {
                return true;
            }
            at = p;
        }
        false
    }

    /// Drops from `list` each entry whose impl (`imp(entry)`) another
    /// entry's impl specializes.
    pub fn drop_specialized<E>(&self, list: &mut Vec<E>, imp: impl Fn(&E) -> u32) {
        if self.spec_parent.is_empty() || list.len() < 2 {
            return;
        }
        let impls: Vec<u32> = list.iter().map(&imp).collect();
        list.retain(|e| {
            let a = imp(e);
            !impls.iter().any(|&b| b != a && self.specializes(b, a))
        });
    }

    /// Whether impl `imp` defines trait item `item` of kind `kind`
    /// itself.
    pub(super) fn defines(&self, imp: u32, item: u32, kind: Item) -> bool {
        let i = &self.impls[imp as usize];
        match kind {
            Item::Member => i.members.iter().any(|&(m, own)| m == item && own != NONE),
            Item::Const => i.consts.iter().any(|&(m, own)| m == item && own != NONE),
            Item::Assoc => i.assoc.iter().any(|&(m, _)| m == item),
        }
    }

    /// The nearest strict ancestor of impl `imp` that defines `item`.
    pub(super) fn defining_ancestor(&self, imp: u32, item: u32, kind: Item) -> Option<u32> {
        let mut at = imp;
        loop {
            at = *self.spec_parent.get(&at)?;
            if self.defines(at, item, kind) {
                return Some(at);
            }
        }
    }
}

impl super::Typed {
    /// The nearest strict ancestor of impl `imp` that defines `item`,
    /// with its arguments by matching its header against the (erased)
    /// trait arguments `goal`.
    pub(super) fn inherited_impl(
        &mut self,
        imp: u32,
        item: u32,
        kind: Item,
        goal: &[TyId],
    ) -> Option<(u32, Vec<TyId>)> {
        let at = self.traits.defining_ancestor(imp, item, kind)?;
        let (self_def, tref) = {
            let i = &self.traits.impls[at as usize];
            (i.self_def, i.tref)
        };
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        let mut out = vec![NONE; params.len()];
        let templates: Vec<TyId> = self.types.list(tref.targs).to_vec();
        if templates.len() > goal.len()
            || !templates
                .iter()
                .zip(goal)
                .all(|(&tpl, &g)| match_concrete(&mut self.types, tpl, g, &params, &mut out))
        {
            return None;
        }
        if out.contains(&NONE) {
            self.bind_equalities(self_def, &params, &mut out);
        }
        Some((at, out))
    }

    /// Among several impls matching a projection's goal before the
    /// specialization order is settled (a member's conformance while the
    /// impls are checked), the position of the one defining associated
    /// type `def` when every other omits it and its header is an
    /// instance of the definer's: a specializing impl inherits the type
    /// (core's `OneShot` impls of `Iterator for FlattenCompat` beside the
    /// one defining `Item`).
    pub(super) fn unsettled_definer(
        &mut self,
        found: &[(u32, Vec<TyId>)],
        def: u32,
    ) -> Option<usize> {
        let defining: Vec<usize> = (0..found.len())
            .filter(|&i| self.traits.defines(found[i].0, def, Item::Assoc))
            .collect();
        let &[at] = &defining[..] else {
            return None;
        };
        let (anc, b_def) = {
            let i = &self.traits.impls[found[at].0 as usize];
            (i.tref, i.self_def)
        };
        let params: Vec<u32> = self.params_of(b_def).iter().map(|p| p.def).collect();
        let x: Vec<TyId> = self.types.list(anc.targs).to_vec();
        for (i, f) in found.iter().enumerate() {
            if i == at {
                continue;
            }
            let y: Vec<TyId> = self
                .types
                .list(self.traits.impls[f.0 as usize].tref.targs)
                .to_vec();
            let mut out = vec![NONE; params.len()];
            let mark = self.types.mark();
            let types = &mut self.types;
            let instance = x.len() == y.len()
                && x.iter()
                    .zip(&y)
                    .all(|(&t, &g)| match_concrete(types, t, g, &params, &mut out));
            self.types.rollback(mark);
            if !instance {
                return None;
            }
        }
        Some(at)
    }

    /// Whether impl `imp`'s associated equality `p` (`I: It<Item = &'a
    /// [T; N]>`) may hold under its arguments `args`, an unbound one
    /// ([`NONE`]) a wildcard: once the projection's inputs are concrete
    /// and it normalizes, its value must match the normal form, as
    /// rustc's evaluation of the candidate's nested obligations does
    /// (PA33: core's `TrustedLen for FlattenCompat<I, <&'a [T; N] as
    /// IntoIterator>::IntoIter>` is no impl at `I = slice::Iter<'_,
    /// Vec<i32>>`, whose `Item` is `&Vec<i32>`, so alloc's
    /// `SpecFromIterNested` keeps its default for a flattened vector).
    /// A nested selection the normalization makes skips the probe.
    pub(super) fn equality_may_hold(
        &mut self,
        imp: u32,
        p: super::traits::TraitRef,
        args: &[TyId],
    ) -> bool {
        if self.equality_probe {
            return true;
        }
        let items: Vec<TyId> = self.types.list(p.targs).to_vec();
        let Some((&value, inputs)) = items.split_last() else {
            return true;
        };
        let owner = self.traits.decls[self.traits.assoc_of[&p.def] as usize].def;
        let named = self.types.has_projections(value);
        if (named && super::overlap::names_unbound(&self.types, value, args))
            || self
                .traits
                .lang_of(owner)
                .and_then(super::traits::Lang::callable_kind)
                .is_some()
        {
            return true;
        }
        let s = super::ty::Subst {
            regions: None,
            types: args,
        };
        let mut bound = Vec::with_capacity(inputs.len());
        for &t in inputs {
            if super::overlap::names_unbound(&self.types, t, args) {
                return true;
            }
            let t = self.types.subst(t, s);
            if self.types.has_params(t) {
                return true;
            }
            bound.push(t);
        }
        let targs = self.types.intern_list(&bound);
        let projection = self.types.intern(TyKind::Projection {
            def: p.def,
            owner,
            args: p.args,
            targs,
        });
        self.equality_probe = true;
        let outer = std::mem::replace(&mut self.normalize_overflow, false);
        let normal = self.normalize(projection);
        // A value naming a projection is its normal form under `args`
        // (`impl<A: It, B: It<Item = A::Item>> It for Chain<A, B>`).
        let stated = named.then(|| {
            let t = self.types.subst(value, s);
            self.normalize(t)
        });
        let overflow = std::mem::replace(&mut self.normalize_overflow, outer);
        self.equality_probe = false;
        let open = |t: TyId| self.types.has_projections(t) || self.types.has_params(t);
        if overflow || open(normal) || stated.is_some_and(open) {
            return true;
        }
        if let Some(stated) = stated {
            return super::assoc::same_erased(&self.types, stated, normal);
        }
        let normal = self.types.erase_regions(normal);
        let params: Vec<u32> = self
            .params_of(self.traits.impls[imp as usize].self_def)
            .iter()
            .map(|p| p.def)
            .collect();
        // A bound argument naming parameters stays a wildcard.
        let mut out: Vec<TyId> = Vec::with_capacity(args.len());
        for &t in args {
            out.push(match t != NONE && !self.types.has_params(t) {
                true => self.types.erase_regions(t),
                false => NONE,
            });
        }
        match_concrete(&mut self.types, value, normal, &params, &mut out)
    }

    /// Impl `imp`'s trait arguments under its arguments `args`.
    pub(super) fn impl_goal(&mut self, imp: u32, args: &[TyId]) -> Vec<TyId> {
        let targs = self.traits.impls[imp as usize].tref.targs;
        let templates: Vec<TyId> = self.types.list(targs).to_vec();
        let s = super::ty::Subst {
            regions: None,
            types: args,
        };
        templates
            .into_iter()
            .map(|t| self.types.subst(t, s))
            .collect()
    }
}

impl Cx<'_> {
    /// Whether impl `a`'s header is an instance of impl `b`'s: `b`'s
    /// parameters bound by matching, `a`'s rigid, and `b`'s projections
    /// what those select (alloc's `SpecExtend<LinkedList<T>> for
    /// LinkedList<T>` of `impl<I: IntoIterator, A> SpecExtend<I> for
    /// LinkedList<I::Item, A>`).
    fn header_instance(&mut self, a: u32, b: u32) -> bool {
        let (ta, tb, b_def) = {
            let impls = &self.out.traits.impls;
            (
                impls[a as usize].tref,
                impls[b as usize].tref,
                impls[b as usize].self_def,
            )
        };
        let params: Vec<u32> = self.params_of(b_def).iter().map(|p| p.def).collect();
        let mut out = vec![NONE; params.len()];
        let mark = self.out.types.mark();
        let x: Vec<TyId> = self.out.types.list(tb.targs).to_vec();
        let y: Vec<TyId> = self.out.types.list(ta.targs).to_vec();
        let types = &mut self.out.types;
        let mut deferred = Vec::new();
        let mut instance = x.len() == y.len()
            && x.iter()
                .zip(&y)
                .all(|(&t, &g)| match_deferring(types, t, g, &params, &mut out, &mut deferred));
        for (t, g) in deferred {
            instance = instance && !super::overlap::names_unbound(&self.out.types, t, &out) && {
                let t = self.out.types.subst(
                    t,
                    super::ty::Subst {
                        regions: None,
                        types: &out,
                    },
                );
                let t = self.out.normalize(t);
                super::assoc::same_erased(&self.out.types, t, g)
            };
        }
        self.out.types.rollback(mark);
        instance
    }

    /// Whether impls `a` and `b`'s headers unify with neither's
    /// where-clauses nor a sized tail keeping them apart (as
    /// [`Cx::check_trait_impls`]' overlap check decides).
    fn headers_overlap(&mut self, a: u32, b: u32) -> bool {
        let header = |i: &super::traits::ImplDecl| (i.self_def, i.tref.targs);
        let (ia, ib) = (
            header(&self.out.traits.impls[a as usize]),
            header(&self.out.traits.impls[b as usize]),
        );
        let mine: Vec<u32> = self.params_of(ia.0).iter().map(|p| p.def).collect();
        let theirs: Vec<u32> = self.params_of(ib.0).iter().map(|p| p.def).collect();
        let bindable = |d: u32| mine.contains(&d) || theirs.contains(&d);
        let mut subst = FxMap::default();
        let mark = self.out.types.mark();
        let x: Vec<TyId> = self.out.types.list(ia.1).to_vec();
        let y: Vec<TyId> = self.out.types.list(ib.1).to_vec();
        let pair = [ia.0, ib.0];
        let overlap = self.unify_headers(&x, &y, &mut subst, &bindable)
            && !self.where_disjoint(pair, &subst)
            && self.sized_disjoint(pair, &subst).is_none();
        self.out.types.rollback(mark);
        overlap
    }

    /// Orders overlapping source impls `at` and the earlier `other`
    /// under the specialization feature: the instance specializes the
    /// other. `false` when neither header orders them.
    pub(super) fn order_overlap(&mut self, at: u32, other: u32) -> Result<(), &'static str> {
        let order = match (
            self.header_instance(at, other),
            self.header_instance(other, at),
        ) {
            (true, true) => match (self.preds_contain(at, other), self.preds_contain(other, at)) {
                (true, true) => return Err(EQUIVALENT),
                order => order,
            },
            order => order,
        };
        match order {
            (true, false) => self.spec.pairs.push((at, other)),
            (false, true) => self.spec.pairs.push((other, at)),
            _ => return Err(UNORDERED),
        }
        Ok(())
    }

    /// The built-in bounds ([`super::adt::IMPL_BUILTINS`]) parameters of
    /// impl `parent_def` require beyond those of the other impl's
    /// parameters `bindings` binds them to (`impl<U: It + Copy>` beside
    /// `impl<U: It>`: `Copy`, from the latter's view).
    fn builtin_excess(&self, parent_def: u32, bindings: &[TyId]) -> u8 {
        let mut excess = 0;
        for (p, &t) in self.params_of(parent_def).iter().zip(bindings) {
            if let TyKind::Param { def, .. } = self.out.types.kind(t) {
                excess |= self.builtin_bits(p.def) & !self.builtin_bits(def);
            }
        }
        excess
    }

    /// Parameter `def`'s built-in bounds, `Copy`'s `Clone` included, and
    /// [`SIZED_BOUND`] unless it is `?Sized`.
    fn builtin_bits(&self, def: u32) -> u8 {
        let mut bits = self
            .out
            .records
            .param_bounds
            .get(&def)
            .copied()
            .unwrap_or(0)
            & super::adt::IMPL_BUILTINS;
        if bits & super::adt::COPY != 0 {
            bits |= super::adt::CLONE;
        }
        if !self.out.types.is_unsized_param(def) {
            bits |= SIZED_BOUND;
        }
        bits
    }

    /// Whether impl `at`'s predicates, with their supertraits, contain
    /// each of `other`'s under `other`'s parameters bound by `at`'s
    /// header: headers equal up to renaming are ordered by their
    /// where-clauses (rustc's entailment; core's `impl Iterator for
    /// FlattenCompat<I, U> where U: Iterator + OneShot` specializes the
    /// one over `U: Iterator`).
    fn preds_contain(&mut self, at: u32, other: u32) -> bool {
        let mut bindings = self.parent_bindings(at, other);
        if bindings.contains(&NONE) {
            self.bind_by_equalities(at, other, &mut bindings);
        }
        if bindings.contains(&NONE) {
            return false;
        }
        let (child_def, other_def) = (
            self.out.traits.impls[at as usize].self_def,
            self.out.traits.impls[other as usize].self_def,
        );
        let mine: Vec<super::traits::TraitRef> = self
            .out
            .traits
            .preds_of(child_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let mine = self.close_supers(mine);
        let mut erased: Vec<(u32, Vec<TyId>)> = Vec::with_capacity(mine.len());
        for p in mine {
            let targs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
            erased.push((
                p.def,
                targs
                    .into_iter()
                    .map(|t| self.out.types.erase_regions(t))
                    .collect(),
            ));
        }
        if self.builtin_excess(other_def, &bindings) != 0 {
            return false;
        }
        let theirs: Vec<super::traits::TraitRef> = self
            .out
            .traits
            .preds_of(other_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let s = super::ty::Subst {
            regions: None,
            types: &bindings,
        };
        theirs.into_iter().all(|p| {
            let targs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
            let targs: Vec<TyId> = targs
                .into_iter()
                .map(|t| {
                    let t = self.out.types.subst(t, s);
                    self.out.types.erase_regions(t)
                })
                .collect();
            erased.iter().any(|(d, t)| *d == p.def && *t == targs)
        })
    }

    /// Binds the parameters of impl `other` only its associated
    /// equalities name (core's `T` of `impl<ExtendT, I, T> SpecExtend<I>
    /// for ExtendT where I: Iterator<Item = T>`) by matching each against
    /// an equality of impl `at` over the same associated type.
    fn bind_by_equalities(&mut self, at: u32, other: u32, bindings: &mut [TyId]) {
        let traits = &self.out.traits;
        let equalities = |def: u32| -> Vec<super::traits::TraitRef> {
            traits
                .preds_of(def)
                .iter()
                .map(|p| p.tref)
                .filter(|r| traits.is_equality(r.def))
                .collect()
        };
        let (mine, theirs) = (
            equalities(traits.impls[at as usize].self_def),
            equalities(traits.impls[other as usize].self_def),
        );
        let params: Vec<u32> = self
            .params_of(traits.impls[other as usize].self_def)
            .iter()
            .map(|p| p.def)
            .collect();
        loop {
            let open = bindings.iter().filter(|&&t| t == NONE).count();
            for p in &theirs {
                let x: Vec<TyId> = self.out.types.list(p.targs).to_vec();
                for q in mine.iter().filter(|q| q.def == p.def) {
                    let y: Vec<TyId> = self.out.types.list(q.targs).to_vec();
                    let mut out = bindings.to_vec();
                    let types = &mut self.out.types;
                    if x.len() == y.len()
                        && x.iter()
                            .zip(&y)
                            .all(|(&t, &g)| match_concrete(types, t, g, &params, &mut out))
                    {
                        bindings.copy_from_slice(&out);
                        break;
                    }
                }
            }
            if bindings.iter().filter(|&&t| t == NONE).count() == open {
                return;
            }
        }
    }

    /// Defers impl `at`'s omitted required `item` under the feature:
    /// whether it was deferred.
    pub(super) fn defer_missing(
        &mut self,
        at: u32,
        item: u32,
        kind: Item,
        message: &'static str,
    ) -> bool {
        let self_def = self.out.traits.impls[at as usize].self_def;
        if self.specialization_of(self_def) == 0 {
            return false;
        }
        self.spec.missing.push((at, item, kind, message));
        true
    }

    /// Whether trait `def` is `#[rustc_specialization_trait]`.
    fn is_specialization_trait(&self, def: u32) -> bool {
        self.has_attr_word(def, "rustc_specialization_trait")
            || (self.k.imported).trait_mark(def, crate::metadata::HEAD_SPECIALIZATION)
    }

    /// Whether trait `def` is `#[rustc_unsafe_specialization_marker]`.
    fn is_specialization_marker(&self, def: u32) -> bool {
        self.has_attr_word(def, "rustc_unsafe_specialization_marker")
            || (self.k.imported).trait_mark(def, crate::metadata::HEAD_SPECIALIZATION_MARKER)
    }

    /// Whether the crate is typed by a source core's rules: it declares
    /// the `sized` language trait, or is a library over the core that
    /// does (PA46).
    pub(super) fn source_core(&self) -> bool {
        self.k.source_library
            || self
                .out
                .traits
                .lang_trait(super::traits::Lang::Sized)
                .is_some_and(|d| self.k.defs[d as usize].file != NONE)
    }

    /// Impl `at`'s error for an omitted required item `message`: an
    /// overlap with another source impl of its trait is the error
    /// instead, at the later impl (the reference orders the impls before
    /// deciding the omission: probes `u3`, `std/m1`..`m7`; a where-clause
    /// that keeps them disjoint leaves the omission).
    pub(super) fn missing_error(&mut self, at: u32, message: &'static str) -> TypeError {
        let trait_def = self.out.traits.impls[at as usize].tref.def;
        for other in 0..self.out.traits.impls.len() as u32 {
            if other == at
                || self.out.traits.impls[other as usize].tref.def != trait_def
                || self.is_library_impl(other)
            {
                continue;
            }
            if self.headers_overlap(at, other) {
                let site = self.out.traits.impls[at.max(other) as usize].self_def;
                let (file, node, _) = self.item_of(site);
                return self.error(file, node, super::traits::OVERLAP);
            }
        }
        let self_def = self.out.traits.impls[at as usize].self_def;
        let (file, node, _) = self.item_of(self_def);
        self.error(file, node, message)
    }

    /// Takes each specializing impl's parent, the most specific impl it
    /// specializes, then rejects an omitted required item no ancestor
    /// defines (at its impl, in definition order).
    pub(super) fn settle_specialization(&mut self) -> TResult<()> {
        let mut pairs = std::mem::take(&mut self.spec.pairs);
        pairs.sort_unstable();
        let mut start = 0;
        while start < pairs.len() {
            let child = pairs[start].0;
            let end = start + pairs[start..].iter().take_while(|p| p.0 == child).count();
            let candidates: Vec<u32> = pairs[start..end].iter().map(|p| p.1).collect();
            // The one whose header is an instance of every other's.
            let mut parent = candidates[0];
            for &c in &candidates[1..] {
                if self.header_instance(c, parent) {
                    parent = c;
                }
            }
            self.out.traits.spec_parent.insert(child, parent);
            start = end;
        }
        let mut missing = std::mem::take(&mut self.spec.missing);
        missing.sort_by_key(|m| (m.0, m.1));
        missing.dedup_by_key(|m| (m.0, m.1));
        // A specializing impl's omission first; an unordered impl's
        // after the overrides (probes `loop177/typing2` `fl_h4`,
        // `fl_m2`: the reference rejects a child's type before its
        // parent's omitted one).
        let (roots, children): (Vec<_>, Vec<_>) = missing
            .into_iter()
            .partition(|m| !self.out.traits.spec_parent.contains_key(&m.0));
        self.check_missing(children)?;
        // The crate's own specializing impls (an imported one's order was
        // its provider's to check).
        let traits = &self.out.traits;
        let mut children: Vec<(u32, u32)> = traits
            .spec_parent
            .iter()
            .map(|(&c, &p)| (c, p))
            .filter(|&(c, _)| self.k.defs[traits.impls[c as usize].self_def as usize].file != NONE)
            .collect();
        children.sort_unstable();
        // The overriding types, `min_specialization`'s always-applicable
        // impls, then the overriding members (probes `r1`..`r6`,
        // `v1`..`v4`).
        for &(at, _) in &children {
            self.final_types(at)?;
        }
        for &(at, parent) in &children {
            let self_def = self.out.traits.impls[at as usize].self_def;
            if self.specialization_of(self_def) == 1 {
                self.always_applicable(at, parent)?;
            }
        }
        for &(at, _) in &children {
            self.final_overrides(at)?;
        }
        self.check_missing(roots)?;
        // A source core's `default` inherent member, after the overrides
        // (probes `q6`, `r17`, `v1`, `v5`; a library crate's is accepted:
        // PA19 `default-methods/inherent`).
        if self.source_core()
            && self
                .out
                .inherent
                .members
                .keys()
                .any(|&d| is_default(self.k, d))
        {
            return Err(input_error(ENDPOINT));
        }
        Ok(())
    }

    /// Rejects the first omitted required item no ancestor defines.
    fn check_missing(&mut self, missing: Vec<(u32, u32, Item, &'static str)>) -> TResult<()> {
        for (at, item, kind, message) in missing {
            if self.out.traits.defining_ancestor(at, item, kind).is_none() {
                let self_def = self.out.traits.impls[at as usize].self_def;
                let (file, node, _) = self.item_of(self_def);
                return Err(self.error(file, node, message));
            }
        }
        Ok(())
    }

    /// rustc's `check_always_applicable` of specializing impl `at` over
    /// `parent`: it defines an item, and the parent's arguments under its
    /// header name no `'static` and no parameter twice; each of its
    /// predicates is the parent's or a specialization marker's.
    fn always_applicable(&mut self, at: u32, parent: u32) -> TResult<()> {
        let traits = &self.out.traits;
        let i = &traits.impls[at as usize];
        if i.members.iter().all(|m| m.1 == NONE)
            && i.assoc.is_empty()
            && i.consts.iter().all(|c| c.1 == NONE)
        {
            return Err(input_error(MUST_DEFINE));
        }
        let (child_def, parent_def) = (i.self_def, traits.impls[parent as usize].self_def);
        let mut bindings = self.parent_bindings(at, parent);
        if bindings.contains(&NONE) {
            self.bind_by_equalities(at, parent, &mut bindings);
        }
        let mine: Vec<u32> = self.params_of(child_def).iter().map(|p| p.def).collect();
        let mut seen: FxMap<u32, u32> = FxMap::default();
        // The parent's parameters its associated equalities fix are not
        // its arguments here (rustc's `unconstrained_parent_impl_args`:
        // core's `impl<'a, I, T: 'a> SpecNextChunk<'a, N, T> for I where
        // I: Iterator<Item = &'a T>` beside the one for `slice::Iter<'a,
        // T>`).
        let fixed = self.equality_fixed(parent_def);
        let theirs: Vec<u32> = self.params_of(parent_def).iter().map(|p| p.def).collect();
        let mut stack: Vec<TyId> = bindings
            .iter()
            .zip(&theirs)
            .filter(|&(&t, d)| t != NONE && !fixed.contains_key(d))
            .map(|(&t, _)| t)
            .collect();
        let mut statics = false;
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }
                    if mine.contains(&def) =>
                {
                    *seen.entry(def).or_default() += 1
                }
                TyKind::Reference { region, .. } => statics |= region == Region::STATIC,
                TyKind::Adt { args, .. } | TyKind::Projection { args, .. } => {
                    statics |= types.list(args).contains(&Region::STATIC.raw())
                }
                TyKind::Dynamic { args, region, .. } => {
                    statics |=
                        region == Region::STATIC || types.list(args).contains(&Region::STATIC.raw())
                }
                _ => {}
            }
            self.out.types.parts(t, &mut stack);
        }
        if statics {
            return Err(input_error(STATIC));
        }
        if seen.values().any(|&n| n > 1) {
            return Err(input_error(REPEATS));
        }
        // A built-in bound the parent's parameter lacks is a predicate of
        // its own (`impl<U: It + Copy>` beside `impl<U: It>`), unless a
        // source core's `Copy` is a specialization marker, or `Sized`.
        // A specialization trait's supertraits are its own (rustc's
        // always-applicable elaboration: core's `T: TrustedStep`, whose
        // `Copy` the parent's `A: Step` lacks).
        let child_preds: Vec<super::traits::TraitRef> = self
            .out
            .traits
            .preds_of(child_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let mut excess = 0;
        for c in self.params_of(child_def) {
            let provided = self
                .params_of(parent_def)
                .iter()
                .zip(&bindings)
                .filter(|&(_, &t)| t == c.term)
                .fold(0, |b, (p, _)| b | self.builtin_bits(p.def));
            let implied = child_preds
                .iter()
                .filter(|r| {
                    self.out.types.list(r.targs).first() == Some(&c.term)
                        && self.is_specialization_trait(r.def)
                })
                .fold(0, |b, r| b | self.builtin_implied(r.def));
            let implied = if implied & super::adt::COPY != 0 {
                implied | super::adt::CLONE
            } else {
                implied
            };
            excess |= self.builtin_bits(c.def) & !provided & !implied;
        }
        let copy_marker = self
            .out
            .traits
            .lang_trait(super::traits::Lang::Copy)
            .is_some_and(|d| self.is_specialization_marker(d));
        if copy_marker {
            excess &= !super::adt::COPY;
        }
        // `Sized` is a specialization trait (`impl<I> .. for &mut I`
        // beside `impl<I: ?Sized>`, core's `DoubleEndedIteratorRefSpec`).
        excess &= !SIZED_BOUND;
        if excess != 0 {
            return Err(input_error(NON_MARKER));
        }
        // The parent's predicates under its arguments, with their
        // supertraits (rustc elaborates them: `U: It` of `impl<U: De>`).
        let mut theirs: Vec<(u32, Vec<TyId>)> = match bindings.contains(&NONE) {
            true => Vec::new(),
            false => {
                let preds: Vec<super::traits::TraitRef> = self
                    .out
                    .traits
                    .preds_of(parent_def)
                    .iter()
                    .map(|p| p.tref)
                    .collect();
                let preds = self.close_supers(preds);
                let s = super::ty::Subst {
                    regions: None,
                    types: &bindings,
                };
                preds
                    .into_iter()
                    .map(|p| {
                        let targs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
                        (
                            p.def,
                            targs
                                .into_iter()
                                .map(|t| {
                                    let t = self.out.types.subst(t, s);
                                    self.out.types.erase_regions(t)
                                })
                                .collect(),
                        )
                    })
                    .collect()
            }
        };
        theirs.extend(self.header_wf_preds(at));
        let mine: Vec<super::traits::TraitRef> = self
            .out
            .traits
            .preds_of(child_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        for p in mine {
            let marker =
                self.is_specialization_trait(p.def) || self.is_specialization_marker(p.def);
            let targs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
            let targs: Vec<TyId> = targs
                .into_iter()
                .map(|t| self.out.types.erase_regions(t))
                .collect();
            if !marker && !theirs.iter().any(|(d, t)| *d == p.def && *t == targs) {
                return Err(input_error(NON_MARKER));
            }
        }
        Ok(())
    }

    /// The well-formedness predicates of impl `at`'s header arguments,
    /// with their supertraits, regions erased: each aggregate the
    /// arguments name brings its own trait predicates under its
    /// arguments (rustc's `check_predicates` extends the parent's with
    /// `wf::obligations` of the specializing impl's trait arguments:
    /// alloc's `impl<T, A1: Allocator, A2: Allocator> SpecExtend<T,
    /// vec::IntoIter<T, A2>> for VecDeque<T, A1>`, whose `A2:
    /// Allocator` is `IntoIter`'s).
    fn header_wf_preds(&mut self, at: u32) -> Vec<(u32, Vec<TyId>)> {
        let tref = self.out.traits.impls[at as usize].tref;
        let mut stack: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut found = Vec::new();
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            if let TyKind::Adt { def, targs, .. } = self.out.types.kind(t) {
                let targs = self.out.types.list(targs).to_vec();
                for r in self.aggregate_trait_preds(def) {
                    let s = super::ty::Subst {
                        regions: None,
                        types: &targs,
                    };
                    let args: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                    let args: Vec<TyId> = args
                        .into_iter()
                        .map(|a| self.out.types.subst(a, s))
                        .collect();
                    found.push(super::traits::TraitRef {
                        targs: self.out.types.intern_list(&args),
                        ..r
                    });
                }
            }
            self.out.types.parts(t, &mut stack);
        }
        let found = self.close_supers(found);
        found
            .into_iter()
            .map(|p| {
                let targs: Vec<TyId> = self.out.types.list(p.targs).to_vec();
                (
                    p.def,
                    targs
                        .into_iter()
                        .map(|t| self.out.types.erase_regions(t))
                        .collect(),
                )
            })
            .collect()
    }

    /// Aggregate `def`'s trait predicates: recorded ones, else a source
    /// aggregate's lowered now and dropped again (impl checks precede
    /// [`Cx::collect_fn_bounds`]); none when they fail to lower.
    pub(super) fn aggregate_trait_preds(&mut self, def: u32) -> Vec<super::traits::TraitRef> {
        if self.out.traits.pred_range.contains_key(&def) || self.k.defs[def as usize].file == NONE {
            return self
                .out
                .traits
                .preds_of(def)
                .iter()
                .map(|p| p.tref)
                .collect();
        }
        let (file, _, item) = self.item_of(def);
        if item.where_clause == crate::syntax::ListId::EMPTY
            && item.generics == crate::syntax::ListId::EMPTY
        {
            return Vec::new();
        }
        let lifetimes = self.declared_lifetimes(file, &item);
        let (done, (start, end)) = self.item_bounds(file, &item, &lifetimes);
        let range = start as usize..end as usize;
        let found = if done.is_ok() {
            self.out.traits.preds[range.clone()]
                .iter()
                .map(|p| p.tref)
                .collect()
        } else {
            Vec::new()
        };
        for i in range {
            let def = self.out.traits.preds[i].tref.def;
            if let Some(count) = self.out.traits.equated.get_mut(&def) {
                *count = count.saturating_sub(1);
            }
        }
        self.drop_preds((start, end));
        found
    }

    /// The parameters of impl `self_def` its associated equalities fix:
    /// each value's parameters not named by an earlier equality's
    /// projection or value.
    fn equality_fixed(&self, self_def: u32) -> FxMap<u32, ()> {
        let (mut open, mut fixed) = (FxMap::default(), FxMap::default());
        for p in self.out.traits.preds_of(self_def) {
            if !self.out.traits.is_equality(p.tref.def) {
                continue;
            }
            let targs = self.out.types.list(p.tref.targs);
            let Some((&value, inputs)) = targs.split_last() else {
                continue;
            };
            for &t in inputs {
                self.params_in(t, &mut open);
            }
            let mut named = FxMap::default();
            self.params_in(value, &mut named);
            for &d in named.keys() {
                if !open.contains_key(&d) {
                    fixed.insert(d, ());
                }
            }
            open.extend(named);
        }
        fixed
    }

    /// The parent's arguments under impl `at`'s header: each of
    /// `parent`'s parameters bound to the part of `at`'s header its
    /// template meets, regions kept ([`NONE`] when unbound).
    fn parent_bindings(&self, at: u32, parent: u32) -> Vec<TyId> {
        let traits = &self.out.traits;
        let (mine, theirs) = (
            traits.impls[at as usize].tref.targs,
            traits.impls[parent as usize].tref.targs,
        );
        let params: Vec<u32> = self
            .params_of(traits.impls[parent as usize].self_def)
            .iter()
            .map(|p| p.def)
            .collect();
        let mut out = vec![NONE; params.len()];
        let types = &self.out.types;
        let mut stack: Vec<(TyId, TyId)> = types
            .list(theirs)
            .iter()
            .copied()
            .zip(types.list(mine).iter().copied())
            .collect();
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        while let Some((tpl, ty)) = stack.pop() {
            if let TyKind::Param { def, index } | TyKind::ConstParam { def, index, .. } =
                types.kind(tpl)
                && params.contains(&def)
            {
                if out[index as usize] == NONE {
                    out[index as usize] = ty;
                }
                continue;
            }
            // A projection binds nothing: the rest of the header does.
            if matches!(types.kind(tpl), TyKind::Projection { .. }) {
                continue;
            }
            xs.clear();
            ys.clear();
            self.out.types.parts(tpl, &mut xs);
            self.out.types.parts(ty, &mut ys);
            // A const length meets a known one (`[T; N]` at `[u8; 2]`):
            // their elements.
            let n = if xs.len() == ys.len() {
                xs.len()
            } else {
                xs.len().min(ys.len()).min(1)
            };
            stack.extend(xs[..n].iter().copied().zip(ys[..n].iter().copied()));
        }
        out
    }

    /// A specializing impl `at` of a trait with associated constants, and
    /// one that defines an associated type its ancestor or trait fixes:
    /// before the always-applicable rules (probes `loop177/typing2`
    /// `fl_v1`..`fl_v3`, `fl_w1`).
    fn final_types(&self, at: u32) -> TResult<()> {
        let traits = &self.out.traits;
        let i = &traits.impls[at as usize];
        let t = traits.of_def[&i.tref.def];
        if !traits.decls[t as usize].consts.is_empty() {
            return Err(input_error(ASSOC_VALUES));
        }
        // Under `min_specialization` no associated type is `default`: a
        // specializing impl's own overrides its ancestor's or the trait's.
        let min = self.specialization_of(i.self_def) == 1;
        if i.assoc
            .iter()
            .any(|&(d, _)| min || traits.defining_ancestor(at, d, Item::Assoc).is_some())
        {
            return Err(input_error(FINAL_TYPE));
        }
        Ok(())
    }

    /// A specializing impl `at` defining a member its nearest defining
    /// ancestor defines without `default`.
    fn final_overrides(&mut self, at: u32) -> TResult<()> {
        let traits = &self.out.traits;
        let i = &traits.impls[at as usize];
        for &(m, own) in &i.members {
            if own == NONE {
                continue;
            }
            if let Some(anc) = traits.defining_ancestor(at, m, Item::Member) {
                let theirs = traits.impls[anc as usize]
                    .members
                    .iter()
                    .find(|x| x.0 == m)
                    .map_or(NONE, |x| x.1);
                if !is_default(self.k, theirs) {
                    return Err(input_error(FINAL_MEMBER));
                }
            }
        }
        Ok(())
    }
}
