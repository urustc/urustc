//! The generic-semantics view's proof of a use's quantified associated
//! equality (PA21 `contracts/equalities`: `where for<'a> T: A<'a, Out =
//! &'a u8>` at `f::<u8>(&n)`).
//!
//! The reference proves such a goal in the use's goal order (after its
//! trait part's quantified proof): a proof whose scope is the equality's
//! binder, each binder region opened by a fresh `quantified-proof`
//! region. It interns the opened value, then the opened projection, then
//! both with every region `'static`; it selects the projection's impl
//! (a fresh region per impl lifetime, the candidate block) and interns
//! the impl's value under them. The closing block relates the impl's
//! value to the opened one (impl region first), then the goal's header
//! to the impl's (goal first), then each opening to its binder region;
//! last the quantified projection itself is interned (`<u8 as
//! A<'^0>>::Out`). Its selection records no implementation use.

use super::body::Body;
use super::infer::T;
use super::solve::Goal;
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;

/// Whether quantified equality `p` of a use over closed `closed` is
/// proved at its goal ([`Body::defer_quantified_equality`]): its `Self`
/// and the arguments are known without regions or parameters.
pub(super) fn deferrable(
    types: &super::ty::Types,
    traits: &super::traits::Traits,
    p: &TraitRef,
    closed: &[TyId],
) -> bool {
    if !super::quantified::ref_has_local(types, p)
        || !traits.assoc_of.contains_key(&p.def)
        || closed.iter().any(|&c| types.has_params(c))
    {
        return false;
    }
    let (_, own) = types.family_counts(p.def);
    own == 0
        && types
            .list(p.targs)
            .first()
            .is_some_and(|&s| !types.has_regions(s))
        && known_regions(types, p, true)
}

/// Whether use predicate `p` over closed `closed` (its inputs `items`,
/// whether it is an equality) is interned as its goal is reached rather
/// than before the use's item: a goal argument with projections under fn
/// pointers ([`Body::pointer_goal_proof`]) or a quantified equality
/// ([`Body::quantified_equality_proof`]).
pub(super) fn interned_at_goal(
    types: &super::ty::Types,
    traits: &super::traits::Traits,
    p: &TraitRef,
    closed: &[TyId],
    (items, value): (&[TyId], bool),
) -> bool {
    match value {
        true => deferrable(types, traits, p, closed),
        false => {
            !closed.iter().any(|&c| types.has_params(c))
                && items
                    .iter()
                    .any(|&t| super::pointerproof::projected_under_pointer(types, t))
        }
    }
}

/// Whether `p` names no region but its binder's, `'static`, those of
/// fn pointers inside it and, with `item`, the item's (which the use's
/// lifetime arguments give).
fn known_regions(types: &super::ty::Types, p: &TraitRef, item: bool) -> bool {
    let inner = |r: Region, depth: u32| {
        super::quantified::is_local(r)
            || r == Region::STATIC
            || r.as_bound()
                .is_some_and(|(d, _)| d < depth || (item && d == depth))
    };
    if !types
        .list(p.args)
        .iter()
        .all(|&r| inner(Region::from_raw(r), 0))
    {
        return false;
    }
    let mut stack: Vec<(TyId, u32)> = types.list(p.targs).iter().map(|&t| (t, 0)).collect();
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if !inner(region, depth) {
                    return false;
                }
                stack.push((referent, depth));
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&x| (x, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&x| (x, depth))),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::ArrayN { elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => stack.push((elem, depth)),
            _ => return false,
        }
    }
    true
}

/// The region pairs of impl value `a` against opened value `b`, a
/// tuple's items last first (PA21 `equality-correlated`: `(&'16, &'14)`
/// before `(&'15, &'13)` for `(&'a u8, &'b u8)`).
fn value_pairs(types: &super::ty::Types, a: TyId, b: TyId, out: &mut Vec<(Region, Region)>) {
    match (types.kind(a), types.kind(b)) {
        (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
            for (&p, &q) in types.list(x).iter().zip(types.list(y)).rev() {
                value_pairs(types, p, q, out);
            }
        }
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
            out.push((r, s));
            value_pairs(types, x, y, out);
        }
        _ => {
            super::semantic::region_pairs(types, a, b, out);
        }
    }
}

impl Body<'_, '_> {
    /// Pushes quantified equality `p` of a closed use at `node` (its own
    /// predicate, type arguments `targs`) as a goal its visit proves
    /// ([`Body::quantified_equality_proof`]); whether it did.
    pub(super) fn defer_quantified_equality(
        &mut self,
        node: NodeId,
        p: &TraitRef,
        (targs, regions): (&[T], Option<&[Region]>),
        top: bool,
    ) -> bool {
        if !top
            || !self.cx.semantics
            || self.inf.probing()
            || !super::quantified::ref_has_local(&self.cx.out.types, p)
        {
            return false;
        }
        let Some(closed) = targs
            .iter()
            .map(|t| t.as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            return false;
        };
        if !deferrable(&self.cx.out.types, &self.cx.out.traits, p, &closed)
            || (regions.is_none() && !known_regions(&self.cx.out.types, p, false))
        {
            return false;
        }
        let subject = self.cx.out.types.list(p.targs)[0];
        let subject = self.cx.out.types.subst(
            subject,
            Subst {
                regions: None,
                types: &closed,
            },
        );
        let binder = super::quantified::local_count(&self.cx.out.types, p);
        self.push_goal(Goal {
            def: p.def,
            targs: vec![T::canon(subject)].into(),
            node,
            regions: None,
            serial: 0,
            group: 0,
            binder,
            elaborated: false,
        });
        self.sem.equality_goals.insert(
            self.inf.goal_serial - 1,
            (*p, closed, regions.unwrap_or_default().to_vec()),
        );
        true
    }

    /// Proves deferred quantified equality goal `goal` (see the module
    /// documentation).
    pub(super) fn quantified_equality_proof(&mut self, goal: &Goal) -> super::TResult<()> {
        let Some((p, closed, early)) = self.sem.equality_goals.remove(&goal.serial) else {
            return Ok(());
        };
        let node = goal.node;
        self.open_goal_proof(node.index(), goal.binder, false);
        let opened = self
            .sem
            .proofs
            .goal
            .as_ref()
            .map(|g| g.opened.clone())
            .unwrap_or_default();
        // An item lifetime is the use's argument.
        let item = |r: Region, depth: u32| match r.as_bound() {
            Some((d, j)) if d == depth => early.get(j as usize).copied().unwrap_or(r),
            _ => r,
        };
        let open = |r: Region, depth: u32| match super::quantified::local_slot(r, depth) {
            Some(i) => opened.get(i as usize).copied().unwrap_or(r),
            None => item(r, depth),
        };
        let types = &mut self.cx.out.types;
        let items: Vec<TyId> = types.list(p.targs).to_vec();
        let (&value, inputs) = items.split_last().expect("an equality's value");
        let s = Subst {
            regions: None,
            types: &closed,
        };
        let mut memo = FxMap::default();
        let v = super::declproof::map_outer::<true, true>(types, value, 0, &open, &mut memo);
        let v = types.subst(v, s);
        let goal_items: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                let t = super::declproof::map_outer::<true, true>(types, t, 0, &open, &mut memo);
                types.subst(t, s)
            })
            .collect();
        let args: Vec<u32> = types
            .list(p.args)
            .iter()
            .map(|&r| open(Region::from_raw(r), 0).raw())
            .collect();
        let args = types.intern_list(&args);
        let owner = self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&p.def] as usize].def;
        let list = types.intern_list(&goal_items);
        let projection = types.intern(TyKind::Projection {
            def: p.def,
            owner,
            args,
            targs: list,
        });
        types.static_regions(projection);
        types.static_regions(v);
        // A projected `Self` selects by its normal form (PA21 `result-
        // header-result`: `<u16 as Family>::Item` is `u8`).
        let goal_items: Vec<TyId> = goal_items
            .into_iter()
            .map(|t| self.cx.out.normalize(t))
            .collect();
        let held = self.equality_candidate(
            node,
            (p.def, owner, args),
            &goal_items,
            (v, (value, &closed)),
        );
        self.close_goal_proof();
        // The quantified application itself, as the path's type resolves
        // (probes `/tmp/l130/C/probes/ec{3,4}.rs`: after an earlier let's
        // type, before the function item).
        let types = &mut self.cx.out.types;
        let bound = |r: Region, depth: u32| match super::quantified::local_slot(r, depth) {
            Some(i) => Region::bound(depth, i),
            None => item(r, depth),
        };
        let mut memo = FxMap::default();
        let inputs: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                let t = super::declproof::map_outer::<true, true>(types, t, 0, &bound, &mut memo);
                types.subst(t, s)
            })
            .collect();
        let args: Vec<u32> = types
            .list(p.args)
            .iter()
            .map(|&r| bound(Region::from_raw(r), 0).raw())
            .collect();
        let (args, targs) = (types.intern_list(&args), types.intern_list(&inputs));
        self.sem
            .equality_tails
            .entry(node.index())
            .or_default()
            .push(TyKind::Projection {
                def: p.def,
                owner,
                args,
                targs,
            });
        match held {
            true => Ok(()),
            false => Err(self.error(node, super::solve::UNPROVED)),
        }
    }

    /// The candidate of the open equality proof of projection `(def,
    /// owner, args)` over `goal` with opened value `v` (`v.1` as
    /// written, over the use's arguments): its unique impl meets it with
    /// fresh regions and its value is `v`'s up to regions; whether it
    /// holds.
    fn equality_candidate(
        &mut self,
        node: NodeId,
        projection: (u32, u32, super::ty::List),
        goal: &[TyId],
        v: (TyId, (TyId, &[TyId])),
    ) -> bool {
        let Some((kept, same)) = self.equality_pairs(node, projection, goal, v) else {
            return false;
        };
        if let Some(proof) = &mut self.sem.proofs.goal {
            proof.pairs.extend(kept);
        }
        same
    }

    /// The relations of [`Body::equality_candidate`] (impl value against
    /// `v`, impl region first, then the goal's header against the
    /// impl's, goal first; neither side bound, no repeats) and whether
    /// the impl's value is `v`'s up to regions, and in binder structure
    /// the value `written` as written over the use's arguments
    /// ([`super::eqshape`], [`NONE`] unchecked); `None` without a unique
    /// candidate.
    pub(super) fn equality_pairs(
        &mut self,
        node: NodeId,
        (def, owner, args): (u32, u32, super::ty::List),
        goal: &[TyId],
        (v, written): (TyId, (TyId, &[TyId])),
    ) -> Option<(Vec<(Region, Region)>, bool)> {
        let goal_t: Vec<T> = goal.iter().map(|&t| T::canon(t)).collect();
        let &first = goal_t.first()?;
        let mut viable = Vec::new();
        for imp in self.goal_candidates(owner, Some(first)) {
            self.inf.probe();
            let matched = self.match_impl(imp, &goal_t).is_some();
            self.inf.rollback();
            if matched && self.impl_may_apply(imp, &goal_t, true) {
                viable.push(imp);
            }
        }
        let &[imp] = viable.as_slice() else {
            return None;
        };
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let member = self.cx.out.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == def)
            .map(|m| m.1)?;
        let &template = self.cx.out.traits.assoc_ty.get(&member)?;
        if self.cx.out.types.has_projections(template) {
            return None;
        }
        let count = self.cx.impl_lifetime_count(self_def);
        let mut regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        let vars = self.match_impl(imp, &goal_t)?;
        // A family definition's own lifetimes are the projection's family
        // arguments, after the impl's (PA21 `gat-values/
        // quantified-equality`: `type Out<'a> = &'a u8` under `'5` relates
        // nothing).
        {
            let types = &self.cx.out.types;
            let (ra, _) = types.family_split(def, args, super::ty::List::EMPTY);
            regions.extend(types.list(args)[ra..].iter().map(|&r| Region::from_raw(r)));
        }
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        let mut header: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(goal) {
            let t = self.cx.out.types.subst(t, s);
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut header);
            }
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        header.extend(
            given
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
        );
        let value = self.cx.out.types.subst(template, s);
        let inst = self.inf.instantiate(&mut self.cx.out.types, value, &vars);
        let under = self.complete(inst)?;
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        value_pairs(&self.cx.out.types, under, v, &mut pairs);
        pairs.extend(header);
        let mut kept: Vec<(Region, Region)> = Vec::new();
        for pair in pairs {
            if pair.0 != pair.1
                && pair.0.as_bound().is_none()
                && pair.1.as_bound().is_none()
                && !kept.contains(&pair)
            {
                kept.push(pair);
            }
        }
        self.inf.probe();
        let same = self
            .inf
            .unify(T::canon(under), T::canon(v), &self.cx.out.types)
            .is_ok();
        self.inf.rollback();
        let shaped = written.0 == NONE
            || super::eqshape::same_binders_under(&self.cx.out.types, written, template);
        Some((kept, same && shaped))
    }
}
