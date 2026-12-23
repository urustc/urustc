//! The semantic view's elaborated predicate records (PA19 supertraits,
//! PA20 associated equalities and where-clauses on associated types).
//!
//! Elaborating `X: Tr` adds, in `Tr`'s source order, its supertraits
//! (user, built-in and the equalities their bounds write) and its
//! where-clauses on associated types of `Self` (`where Self::Out: B +
//! Copy`, `Self::Out: C<Out = u8>`), each with `Self` replaced by `X`.
//! A user-trait bound such a where-clause writes is *hidden*: it is not
//! listed, its user-trait supertraits are hidden too, and its own
//! where-clauses only intern their subjects (`owned-builtin-through-trait`,
//! `header-recursive-copy`, `recursive-header-equality`). Built-in
//! bounds and equalities are always listed.

use std::rc::Rc;

use super::Cx;
use super::elab::{Lower, Mode};
use super::infer::T;
use super::node_key;
use super::quantified::ref_has_local;
use super::semantic::{Bound, Pred};
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::{FxMap, Ns};
use crate::syntax::{Kind, NodeId};

/// A clause's position, subject and bound.
type AssocWhere = (u32, TyId, Bound);

/// One implication of a trait application, a template over the trait's
/// parameters.
#[derive(Clone, Copy, Debug)]
enum Child {
    /// A supertrait or a supertrait bound's equality.
    Super(TraitRef),
    /// A built-in supertrait bound (`trait A: Copy`, `trait A<'a>: 'a`).
    Builtin(Bound),
    /// A where-clause on an associated type of `Self`: its subject and
    /// bound (an equality's subject is its projection).
    Assoc(TyId, Bound),
    /// A quantified where-clause on an associated type of `Self`, in its
    /// environment form ([`Cx::quantified_assoc_refs`]): its trait part
    /// is hidden, its equalities listed.
    Quantified(TraitRef),
}

/// A trait's where-clauses on associated types of its `Self`, as
/// `(bound node, subject, bound)` templates in written order (an
/// equality right after its bound), memoized per trait.
#[derive(Default)]
pub struct AssocWheres {
    by_trait: FxMap<u32, Rc<[AssocWhere]>>,
    /// Each header's elaborated trait predicates and equalities (as
    /// equality applications), for its signatures' normalization.
    envs: FxMap<u32, Vec<TraitRef>>,
    /// Each header's environment as its signatures' projection nodes
    /// instantiate it ([`ProbeEnv`]).
    probes: FxMap<u32, Rc<ProbeEnv>>,
    /// The normal forms of a trait impl's predicate types under its
    /// header, by `(owner, type)` ([`Cx::header_normal`]).
    pub normal: FxMap<(u32, TyId), TyId>,
    /// Each trait's written supertraits and their associated equalities
    /// ([`Cx::header_super_equalities`]).
    supers: FxMap<u32, Rc<SuperEqs>>,
    /// The traits on a cycle of written supertrait bounds, computed at
    /// the first header lowering ([`Cx::header_super_cyclic`]).
    cyclic: Option<FxMap<u32, ()>>,
    /// Each trait's elaborated listed predicates on subjects other than
    /// its `Self`, as types to intern (a subject, an equality's value
    /// after it), for its probes ([`Cx::trait_probes`]).
    pub elaborated: FxMap<u32, Vec<TyId>>,
    /// Each trait's quantified where-clauses on its `Self`'s associated
    /// types ([`Cx::quantified_assoc_refs`]).
    quantified: FxMap<u32, Rc<[(u32, TraitRef)]>>,
    /// While a record pass elaborates an owner's predicates, its hidden
    /// quantified ones with the listed count before each.
    hidden_rows: Option<Vec<(u32, Pred)>>,
    /// What each trait's methods leave to its rows, and the entry of the
    /// one whose method is being listed ([`Cx::elaborate_rows`]).
    trait_rows: FxMap<u32, TraitRows>,
    inherited: Option<(u32, TraitRows)>,
    /// Each function's listed built-in and outlives predicates on
    /// projections, in listed order (written, then implied).
    pub listed: FxMap<u32, Rc<[(TyId, Bound)]>>,
}

/// A header's environment as the semantic view's signature probes
/// instantiate it under a projection node's placeholders
/// ([`super::sigprobe`]): each written bound followed by its
/// implications (depth first), a trait predicate's types and a built-in
/// bound's subject, then the equalities. The reference instantiates it
/// only when it holds an equality or a built-in bound on a projection
/// (`header-projections/inherited-lifetime`: `<Self as B<'1>>::Out`
/// for `where Self::Out: Copy`; nothing for `where Self::Out: Need`
/// alone, `loop103/s12`).
#[derive(Default)]
pub struct ProbeEnv {
    pub types: Vec<TyId>,
    pub equalities: Vec<TraitRef>,
    pub open: bool,
}

/// The predicates a trait lists, for its methods' rows.
struct TraitRows {
    /// All but its own application and its header's supertrait bounds
    /// (a quantified one stays the trait's).
    listed: FxMap<(TyId, Bound), ()>,
    /// Its own application, on its `Self`.
    own: (TyId, TraitRef),
}

/// A trait's supertrait bounds on `Self` (written and `where Self:`), and
/// the `(projection, value)` equalities they write, over its parameters.
#[derive(Default)]
struct SuperEqs {
    supers: Vec<TraitRef>,
    eqs: Vec<(TyId, TyId)>,
    /// Each bound's application then its equalities (as equality
    /// applications), with the bound's node, in written order.
    children: Vec<(u32, TraitRef)>,
}

impl Cx<'_> {
    /// Appends each predicate's implications to `preds`, once.
    pub(super) fn elaborate(&mut self, preds: &mut Vec<Pred>) {
        self.elaborate_into(preds, None, None, None);
    }

    /// [`Cx::elaborate`] of owner `def`'s record predicates, keeping its
    /// hidden quantified ones' places ([`super::Typed::hidden_quantified`]).
    /// A trait's method `def` (its item node `item`) that lists a trait
    /// predicate, neither callable nor quantified, elaborates its trait's own
    /// application last: what the trait lists already is left to it, but
    /// for its supertraits.
    pub(super) fn elaborate_rows(&mut self, def: u32, item: (u32, u32), preds: &mut Vec<Pred>) {
        let outer = self.assoc_wheres.hidden_rows.replace(Vec::new());
        let owner = self.out.semantic.member_owner.get(&def);
        let owner = owner.and_then(|o| self.assoc_wheres.trait_rows.remove_entry(o));
        let callables = &self.out.semantic.callables;
        let traits = preds.iter().any(|p| {
            matches!(&p.bound, Bound::Trait(t) if !ref_has_local(&self.out.types, t))
                && !callables.contains_key(&node_key(p.source.0, p.source.1))
        });
        let own = owner.as_ref().filter(|_| traits).map(|(_, rows)| Pred {
            owner: def,
            source: item,
            subject: rows.own.0,
            bound: Bound::Trait(rows.own.1),
        });
        self.assoc_wheres.inherited = owner;
        self.elaborate_into(preds, own, None, None);
        if let Some((owner, rows)) = self.assoc_wheres.inherited.take() {
            self.assoc_wheres.trait_rows.insert(owner, rows);
        }
        let rows = std::mem::replace(&mut self.assoc_wheres.hidden_rows, outer).unwrap_or_default();
        self.out
            .hidden_quantified
            .extend(rows.into_iter().map(|(at, p)| (def, at, p)));
    }

    /// Keeps trait `def`'s listed predicates `preds` for its methods' rows;
    /// `bounds` are its header's supertrait bounds.
    pub(super) fn note_trait_rows(&mut self, def: u32, bounds: (u32, &[u32]), preds: &[Pred]) {
        let on = self.out.traits.decls[self.out.traits.of_def[&def] as usize].self_term;
        let own = preds.iter().find_map(|p| match p.bound {
            Bound::Trait(tref) if tref.def == def && p.subject == on => Some((on, tref)),
            _ => None,
        });
        let Some(own) = own else {
            return;
        };
        let mut listed: FxMap<(TyId, Bound), ()> =
            preds.iter().map(|p| ((p.subject, p.bound), ())).collect();
        listed.remove(&(own.0, Bound::Trait(own.1)));
        for &bound in bounds.1 {
            if let Some(tref) = self.pred_at(bounds.0, bound)
                && !ref_has_local(&self.out.types, &tref)
            {
                listed.remove(&(on, Bound::Trait(tref)));
            }
        }
        let rows = TraitRows { listed, own };
        self.assoc_wheres.trait_rows.insert(def, rows);
    }

    /// [`Cx::elaborate`], also collecting into `hidden` the predicates it
    /// does not list (hidden bounds, and their where-clauses whose bound
    /// needs no new type), for a signature's assumptions.
    /// With `tree`, also every elaborated predicate with its parent's
    /// index there (`u32::MAX` for a given one), for [`ProbeEnv`].
    /// `own` is implied without being listed ([`Cx::elaborate_rows`]).
    fn elaborate_into(
        &mut self,
        preds: &mut Vec<Pred>,
        own: Option<Pred>,
        mut hidden_out: Option<&mut Vec<Pred>>,
        tree: Option<&mut Vec<(Pred, u32)>>,
    ) {
        let mut seen: FxMap<(TyId, Bound), ()> =
            preds.iter().map(|q| ((q.subject, q.bound), ())).collect();
        let given = preds.iter().copied().chain(own);
        let mut queue: Vec<(Pred, bool)> = given.map(|p| (p, false)).collect();
        let mut parents: Vec<u32> = vec![u32::MAX; queue.len()];
        let mut at = 0;
        while at < queue.len() {
            let (p, hidden) = queue[at];
            at += 1;
            let Bound::Trait(r) = p.bound else {
                continue;
            };
            let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
            // The trait's lifetimes are the application's (`T: A<'a>` with
            // `'a` a function's second lifetime implies `T: B<'a>`, not
            // `T: B<'b>`, for `trait A<'x>: B<'x>`).
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect();
            let app = App {
                targs: &targs,
                regions: (!regions.is_empty()).then_some(&regions[..]),
            };
            for child in self.implied_children(r) {
                let (subject, bound, child_hidden) = match child {
                    Child::Super(s) if self.out.traits.is_equality(s.def) => {
                        let s = self.subst_ref_in(s, app);
                        let (proj, value) = self.equality_parts(s);
                        (proj, Bound::Equal(value), false)
                    }
                    Child::Super(s) => {
                        let s = self.subst_ref_in(s, app);
                        let subject = self
                            .out
                            .types
                            .list(s.targs)
                            .first()
                            .copied()
                            .unwrap_or(p.subject);
                        (subject, Bound::Trait(s), hidden)
                    }
                    Child::Builtin(b) => (targs.first().copied().unwrap_or(p.subject), b, false),
                    Child::Assoc(subject, b) if hidden => {
                        let subject = self.subst_ty_in(subject, app);
                        // A hidden bound's where-clauses only intern.
                        if let Some(out) = hidden_out.as_deref_mut() {
                            let bound = match b {
                                Bound::Trait(s) => Some(Bound::Trait(self.subst_ref_in(s, app))),
                                Bound::Equal(v) if !self.out.types.has_params(v) => {
                                    Some(Bound::Equal(v))
                                }
                                _ => None,
                            };
                            if let Some(bound) = bound {
                                out.push(Pred {
                                    owner: p.owner,
                                    source: p.source,
                                    subject,
                                    bound,
                                });
                            }
                        }
                        continue;
                    }
                    Child::Quantified(_) if hidden => continue,
                    Child::Quantified(s) => {
                        let s = self.subst_ref_in(s, app);
                        if self.out.traits.is_equality(s.def) {
                            let (proj, value) = self.equality_parts(s);
                            (proj, Bound::Equal(value), false)
                        } else {
                            let subject = self
                                .out
                                .types
                                .list(s.targs)
                                .first()
                                .copied()
                                .unwrap_or(p.subject);
                            (subject, Bound::Trait(s), true)
                        }
                    }
                    Child::Assoc(subject, b) => {
                        let subject = self.subst_ty_in(subject, app);
                        let bound = match b {
                            Bound::Trait(s) => Bound::Trait(self.subst_ref_in(s, app)),
                            Bound::Equal(v) => Bound::Equal(self.subst_ty_in(v, app)),
                            Bound::Outlives(region) => {
                                Bound::Outlives(trait_region(self, region, r))
                            }
                            other => other,
                        };
                        (subject, bound, matches!(bound, Bound::Trait(_)))
                    }
                };
                let new = Pred {
                    owner: p.owner,
                    source: p.source,
                    subject,
                    bound,
                };
                let inherited = self.assoc_wheres.inherited.as_ref();
                if inherited.is_some_and(|(_, rows)| rows.listed.contains_key(&(subject, bound))) {
                    continue;
                }
                if seen.insert((subject, bound), ()).is_none() {
                    queue.push((new, child_hidden));
                    parents.push(at as u32 - 1);
                    if !child_hidden {
                        preds.push(new);
                    } else if let Some(out) = hidden_out.as_deref_mut() {
                        out.push(new);
                    }
                    if let (true, Some(rows), Bound::Trait(s)) =
                        (child_hidden, self.assoc_wheres.hidden_rows.as_mut(), bound)
                        && ref_has_local(&self.out.types, &s)
                    {
                        rows.push((preds.len() as u32, new));
                    }
                }
            }
        }
        if let Some(tree) = tree {
            tree.extend(queue.into_iter().map(|(p, _)| p).zip(parents));
        }
    }

    /// A written built-in bound `Copy`, `Clone` or `Sized` (not
    /// `?Sized`).
    fn written_builtin(&self, file: u32, bound: NodeId) -> Option<Bound> {
        if let Kind::Bound { maybe: true, .. } = self.k.files[file as usize].ast.node(bound).kind {
            return None;
        }
        match self.builtin_bound(file, bound) {
            Ok(Some(super::generics::Builtin::Copy)) => Some(Bound::Copy),
            Ok(Some(super::generics::Builtin::Clone)) => Some(Bound::Clone),
            Ok(Some(super::generics::Builtin::Sized)) => Some(Bound::Sized),
            _ => None,
        }
    }

    /// The [`ProbeEnv`] of elaboration `tree` ([`Cx::elaborate_into`]).
    fn probe_env_of(&mut self, tree: &[(Pred, u32)]) -> ProbeEnv {
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); tree.len()];
        let mut stack: Vec<u32> = Vec::new();
        for (i, &(_, parent)) in tree.iter().enumerate() {
            match parent {
                u32::MAX => stack.push(i as u32),
                p => children[p as usize].push(i as u32),
            }
        }
        stack.reverse();
        let mut env = ProbeEnv::default();
        while let Some(i) = stack.pop() {
            let p = tree[i as usize].0;
            let projected = matches!(self.out.types.kind(p.subject), TyKind::Projection { .. });
            match p.bound {
                Bound::Trait(r) => env.types.extend_from_slice(self.out.types.list(r.targs)),
                Bound::Copy | Bound::Clone | Bound::Sized => {
                    env.types.push(p.subject);
                    env.open |= projected;
                }
                Bound::Equal(value) => {
                    if let TyKind::Projection {
                        def, args, targs, ..
                    } = self.out.types.kind(p.subject)
                    {
                        let mut items: Vec<TyId> = self.out.types.list(targs).to_vec();
                        items.push(value);
                        let targs = self.out.types.intern_list(&items);
                        env.equalities.push(TraitRef { def, args, targs });
                        env.open = true;
                    }
                }
                Bound::Outlives(_) => {}
            }
            stack.extend(children[i as usize].iter().rev());
        }
        env
    }

    /// The implications of trait application `r`: its bound list's traits
    /// (an equality after its bound), then its built-in bounds, and the
    /// where-clauses on `Self` and its associated types in source order.
    fn implied_children(&mut self, r: TraitRef) -> Vec<Child> {
        // A callable trait's (the generic view's rows, PA21): `Fn: FnMut:
        // FnOnce`, and `FnOnce::Output: Sized`.
        if let (Some(kind), Some(records)) =
            (self.k.callable_kind(r.def), self.out.semantic.fn_records)
        {
            if kind == 2 {
                return vec![Child::Assoc(records.output, Bound::Sized)];
            }
            let at = kind as usize;
            let targs = self
                .out
                .types
                .intern_list(&[records.selfs[at], records.args[at]]);
            return vec![Child::Super(TraitRef {
                def: records.trait_of(kind + 1),
                args: super::ty::List::EMPTY,
                targs,
            })];
        }
        // A builtin auto trait implies nothing (PA23).
        if self.builtin_auto(r.def).is_some() {
            return Vec::new();
        }
        let list = self.bound_list_span(r.def);
        let mut keyed: Vec<(u32, Child)> = Vec::new();
        let mut last = 0;
        let mut supers: Vec<(u32, TraitRef)> = self
            .out
            .traits
            .supers_of(r.def)
            .map(|s| (s.node, s.tref))
            .collect();
        // Before the trait's checks record its supertraits, the semantic
        // view's header lowering has them (a signature's elaboration:
        // `diamond-equality`'s `T::Out: B` with `trait Left: C<Out = u8>`).
        // A trait on a supertrait cycle has none there: elaborating
        // `trait A<T>: A<(T,)>` would not end (the trait checks reject it,
        // rustc E0391).
        if supers.is_empty()
            && self.semantics
            && self.out.traits.of_def.contains_key(&r.def)
            && !self.header_super_cyclic(r.def)
        {
            supers = self.super_eqs(r.def).children.clone();
        }
        for (node, tref) in supers {
            if !self.out.traits.is_equality(tref.def) {
                last = node;
            }
            keyed.push((last, Child::Super(tref)));
        }
        for (file, bound) in self.self_bounds(r.def) {
            let builtin = match self.super_outlives(file, bound, r) {
                Some(region) => Bound::Outlives(region),
                None => match self.builtin_bound(file, bound) {
                    Ok(Some(super::generics::Builtin::Copy)) => Bound::Copy,
                    Ok(Some(super::generics::Builtin::Clone)) => Bound::Clone,
                    Ok(Some(super::generics::Builtin::Sized)) => Bound::Sized,
                    _ => continue,
                },
            };
            // The list's built-in bounds follow its traits.
            let at = match list.contains(&bound.index()) {
                true => list.end - 1,
                false => bound.index(),
            };
            keyed.push((at, Child::Builtin(builtin)));
        }
        for &(node, subject, bound) in self.assoc_wheres(r.def).iter() {
            keyed.push((node, Child::Assoc(subject, bound)));
        }
        if self.semantics && self.quantifiers {
            keyed.extend(
                self.quantified_assoc_refs(r.def)
                    .iter()
                    .map(|&(node, s)| (node, Child::Quantified(s))),
            );
        }
        keyed.sort_by_key(|k| k.0);
        keyed.into_iter().map(|k| k.1).collect()
    }

    /// Trait `def`'s where-clauses on associated types of its `Self`
    /// (see [`AssocWheres`]).
    pub(super) fn assoc_wheres(&mut self, def: u32) -> Rc<[(u32, TyId, Bound)]> {
        if let Some(found) = self.assoc_wheres.by_trait.get(&def) {
            return found.clone();
        }
        let mut out: Vec<(u32, TyId, Bound)> = Vec::new();
        // A builtin auto trait or a library trait (no source) has none.
        if let Some(&at) = self.out.traits.of_def.get(&def)
            && self.source_trait(at)
        {
            // A header elaboration may reach a trait declared later.
            if !self
                .impl_frames
                .contains_key(&self.out.traits.decls[at as usize].self_def)
            {
                self.trait_header(at as usize);
            }
            let (self_def, term) = {
                let t = &self.out.traits.decls[at as usize];
                (t.self_def, t.self_term)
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
                let Kind::Where {
                    has_binder: false,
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
                // A subject naming a definition is `Self`, a parameter or
                // a nominal type, unless it is an alias of a projection on
                // `Self` (`where Out<Self>: Copy`, `alias-owned-result-copy`).
                let named = self.reference(file, subject, Ns::Type);
                if self.is_lifetime(file, subject)
                    || named.is_some_and(|d| {
                        self.k.defs[d as usize].kind != crate::names::DefKind::Alias
                    })
                {
                    continue;
                }
                let mut nodes = Vec::new();
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.clone());
                let Some(t) = self
                    .lower(&mut lower, subject)
                    .ok()
                    .and_then(|t| t.as_canon())
                else {
                    continue;
                };
                let TyKind::Projection { targs, .. } = self.out.types.kind(t) else {
                    continue;
                };
                if self.out.types.list(targs).first() != Some(&term) {
                    continue;
                }
                let written: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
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
                        match self.region(&mut lower, value, Some(value)) {
                            Ok(region) => Bound::Outlives(region),
                            Err(_) => continue,
                        }
                    } else {
                        match self.builtin_bound(file, bound) {
                            Ok(Some(super::generics::Builtin::Copy)) => Bound::Copy,
                            Ok(Some(super::generics::Builtin::Clone)) => Bound::Clone,
                            Ok(Some(super::generics::Builtin::Sized)) => Bound::Sized,
                            // Lowered here: a header elaboration reaches
                            // it before the trait's checks record it.
                            Ok(None) => match self.user_trait_of(file, bound) {
                                Some(trait_def) => {
                                    match self.trait_ref(&mut lower, value, trait_def, T::canon(t))
                                    {
                                        Ok(tref) => Bound::Trait(tref),
                                        Err(_) => continue,
                                    }
                                }
                                None => continue,
                            },
                            Err(_) => continue,
                        }
                    };
                    out.push((b, t, kind));
                    if let Bound::Trait(tref) = kind {
                        for (proj, v) in self.intern_constraints(&mut lower, value, tref) {
                            out.push((b, proj, Bound::Equal(v)));
                        }
                    }
                }
            }
        }
        let found: Rc<[(u32, TyId, Bound)]> = out.into();
        self.assoc_wheres.by_trait.insert(def, found.clone());
        found
    }

    /// `ty` with the trait parameters replaced by `targs`.
    fn subst_ty(&mut self, ty: TyId, targs: &[TyId]) -> TyId {
        self.out.types.subst(
            ty,
            Subst {
                regions: None,
                types: targs,
            },
        )
    }

    /// `ty` of a trait's frame under application `app`: its parameters
    /// and, when the trait has lifetimes, its lifetimes replaced.
    fn subst_ty_in(&mut self, ty: TyId, app: App<'_>) -> TyId {
        self.out.types.subst(
            ty,
            Subst {
                regions: app.regions,
                types: app.targs,
            },
        )
    }

    /// Application `s` of a trait's frame under application `app`.
    fn subst_ref_in(&mut self, s: TraitRef, app: App<'_>) -> TraitRef {
        let items: Vec<TyId> = self.out.types.list(s.targs).to_vec();
        let subst: Vec<TyId> = items
            .into_iter()
            .map(|t| self.subst_ty_in(t, app))
            .collect();
        let args = match app.regions {
            Some(regions) => {
                let raws: Vec<u32> = self
                    .out
                    .types
                    .list(s.args)
                    .iter()
                    .map(|&raw| match Region::from_raw(raw).as_bound() {
                        Some((0, at)) => regions.get(at as usize).map_or(raw, |r| r.raw()),
                        _ => raw,
                    })
                    .collect();
                self.out.types.intern_list(&raws)
            }
            None => s.args,
        };
        TraitRef {
            def: s.def,
            args,
            targs: self.out.types.intern_list(&subst),
        }
    }
}

/// A trait application's arguments, as [`Cx::elaborate`] instantiates
/// its trait's implications.
#[derive(Clone, Copy)]
struct App<'a> {
    targs: &'a [TyId],
    regions: Option<&'a [Region]>,
}

/// A where-clause region of trait application `r`: the application's
/// argument for one of the trait's lifetimes, otherwise unchanged.
fn trait_region(cx: &Cx<'_>, region: Region, r: TraitRef) -> Region {
    match region.as_bound() {
        Some((0, at)) => cx
            .out
            .types
            .list(r.args)
            .get(at as usize)
            .map_or(region, |&raw| Region::from_raw(raw)),
        _ => region,
    }
}

impl Cx<'_> {
    /// The semantic view elaborates a trait's, trait impl's or function's
    /// predicates while declaring its header: the reference lowers them
    /// and interns the projections their associated where-clauses imply
    /// then, before any later signature (PA20 `header-recursive`,
    /// `header-nested-*`, `recursive-header-equality`). The
    /// records themselves are collected later ([`Cx::elaborate`] again,
    /// over the same types); a bound that does not lower is the checks'.
    pub(super) fn header_elaboration(&mut self, owner: u32, lifetimes: &[(u32, u32)]) {
        let (file, _, item) = self.item_of(owner);
        let self_trait = self
            .out
            .traits
            .of_def
            .get(&owner)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        let mut written: Vec<(TyId, NodeId)> = Vec::new();
        {
            let source = &self.k.files[file as usize];
            let ast = &source.ast;
            for &raw in ast.list(item.generics) {
                let Some(node) =
                    crate::names::walk::active(ast, &source.configured, NodeId::from_index(raw))
                else {
                    continue;
                };
                let Kind::Generic(id) = ast.node(node).kind else {
                    continue;
                };
                let Some(&term) = self
                    .def_at
                    .get(&crate::names::node_key(file, node.index()))
                    .and_then(|d| self.out.param_terms.get(d))
                else {
                    continue;
                };
                written.extend(
                    ast.list(ast.generic(id).bounds)
                        .iter()
                        .map(|&b| (term, NodeId::from_index(b))),
                );
            }
            if let (crate::syntax::ItemKind::Trait { bounds, .. }, Some(term)) =
                (item.kind, self_trait)
            {
                written.extend(
                    ast.list(bounds)
                        .iter()
                        .map(|&b| (term, NodeId::from_index(b))),
                );
            }
        }
        let wheres: Vec<u32> = self.k.files[file as usize]
            .ast
            .list(item.where_clause)
            .to_vec();
        for raw in wheres {
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(raw))
                .kind
            else {
                continue;
            };
            if self.is_lifetime(file, subject) {
                continue;
            }
            let bound_nodes: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
            // A trait's quantified where-clause interns its types with its
            // header, canonically (PA21 `result-header-result`: `where
            // for<'a> Self::Item: A<'a, Out = &'a u8>` interns `<Self as
            // Family>::Item`, `&'^0 u8`, then its projection, before the
            // associated type declarations).
            if has_binder {
                if self_trait.is_some() && self.semantics && self.quantifiers {
                    let own = self.binder_lifetimes(file, binders);
                    self.quantified_header_types(file, lifetimes, own, Ok(subject), &bound_nodes);
                }
                continue;
            }
            // Built-in bounds count for the signature probes ([`ProbeEnv`]).
            if !bound_nodes.iter().any(|&b| {
                let b = NodeId::from_index(b);
                self.user_trait_of(file, b).is_some() || self.written_builtin(file, b).is_some()
            }) {
                continue;
            }
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            let Some(t) = self
                .lower(&mut lower, subject)
                .ok()
                .and_then(|t| t.as_canon())
            else {
                continue;
            };
            written.extend(bound_nodes.into_iter().map(|b| (t, NodeId::from_index(b))));
        }
        let mut preds: Vec<Pred> = Vec::new();
        for (subject, bound) in written {
            let Some(trait_def) = self.user_trait_of(file, bound) else {
                let Some(builtin) = self.written_builtin(file, bound) else {
                    continue;
                };
                preds.push(Pred {
                    owner,
                    source: (file, bound.index()),
                    subject,
                    bound: builtin,
                });
                continue;
            };
            let Kind::Bound { value, .. } = self.k.files[file as usize].ast.node(bound).kind else {
                continue;
            };
            // A later trait's header is declared on demand (its defaults
            // lower in its frame, `self-defaults/impl-header-phase`).
            self.declare_trait_header(trait_def);
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.to_vec());
            let Ok(tref) = self.trait_ref(&mut lower, value, trait_def, T::canon(subject)) else {
                continue;
            };
            preds.push(Pred {
                owner,
                source: (file, bound.index()),
                subject,
                bound: Bound::Trait(tref),
            });
        }
        if let Some(term) = self_trait {
            let terms: Vec<u32> = self.params_of(owner).iter().map(|p| p.term).collect();
            let count = self.out.traits.decls[self.out.traits.of_def[&owner] as usize].lifetimes;
            let regions: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
            let tref = TraitRef {
                def: owner,
                args: self.out.types.intern_list(&regions),
                targs: self.out.types.intern_list(&terms),
            };
            preds.push(Pred {
                owner,
                source: (file, 0),
                subject: term,
                bound: Bound::Trait(tref),
            });
        }
        let mut hidden = Vec::new();
        let mut tree = Vec::new();
        let written = preds.len();
        self.elaborate_into(&mut preds, None, Some(&mut hidden), Some(&mut tree));
        // A function's listed built-in and outlives predicates on
        // projections, written or implied, are proved at its calls
        // ([`super::body::Body::listed_proofs`]; the semantic view's).
        if self.semantics && self.k.defs[owner as usize].kind == crate::names::DefKind::Function {
            let types = &self.out.types;
            let listed: Vec<(TyId, Bound)> = preds
                .iter()
                .filter(|p| {
                    matches!(
                        p.bound,
                        Bound::Copy | Bound::Clone | Bound::Sized | Bound::Outlives(_)
                    ) && matches!(types.kind(p.subject), TyKind::Projection { .. })
                })
                .map(|p| (p.subject, p.bound))
                .collect();
            // Empty too: the function's calls prove its listed set,
            // whatever it holds ([`super::body::Body::listed_use`]).
            self.assoc_wheres.listed.insert(owner, listed.into());
        }
        // A trait's implied predicates on other subjects are its probes'
        // too (`loop122/nest_f2`: `<<Self as A<'1>>::Out as B<'1>>::Out`
        // for `where Self::Out: B<'a>` with `B`'s `where Self::Out: 'b`).
        if let Some(term) = self_trait.filter(|_| self.semantics) {
            let mut implied: Vec<TyId> = Vec::new();
            for p in preds[written..].iter().filter(|p| p.subject != term) {
                implied.push(p.subject);
                if let Bound::Equal(v) = p.bound {
                    implied.push(v);
                }
            }
            if !implied.is_empty() {
                self.assoc_wheres.elaborated.insert(owner, implied);
            }
        }
        let probe = self.probe_env_of(&tree);
        if probe.open {
            self.assoc_wheres.probes.insert(owner, Rc::new(probe));
        }
        preds.extend(hidden);
        let mut env: Vec<TraitRef> = Vec::new();
        for p in preds {
            match p.bound {
                Bound::Trait(tref) => env.push(tref),
                Bound::Equal(value) => {
                    if let TyKind::Projection {
                        def, args, targs, ..
                    } = self.out.types.kind(p.subject)
                    {
                        let mut items: Vec<TyId> = self.out.types.list(targs).to_vec();
                        items.push(value);
                        let targs = self.out.types.intern_list(&items);
                        env.push(TraitRef { def, args, targs });
                    }
                }
                _ => {}
            }
        }
        if !env.is_empty() {
            self.assoc_wheres.envs.insert(owner, env);
        }
    }

    /// The semantic view's supertrait equalities at trait `def`'s header,
    /// before the associated type declarations: its own supertrait (or
    /// `where Self:`) bounds' equalities, values then projections
    /// (`trait Left: C<Out = u8>` interns `<Self as C>::Out`), then,
    /// breadth first and each trait once, those its supertraits write,
    /// over its `Self`, projection then value (`trait B: Left<u16>`:
    /// `<Self_B as C<u16>>::Out`, `(u16, i8)` for `trait Left<U>: C<U,
    /// Out = (U, i8)>`). A later trait's are interned first, on demand.
    pub(super) fn header_super_equalities(&mut self, def: u32) {
        let own = self.super_eqs(def);
        let mut queue: Vec<TraitRef> = own.supers.clone();
        let mut seen = vec![def];
        let mut next = 0;
        while next < queue.len() && seen.len() < 64 {
            let s = queue[next];
            next += 1;
            if seen.contains(&s.def) {
                continue;
            }
            seen.push(s.def);
            let inner = self.super_eqs(s.def);
            let targs: Vec<TyId> = self.out.types.list(s.targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(s.args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            let sub = Subst {
                regions: Some(&regions),
                types: &targs,
            };
            for &(proj, value) in &inner.eqs {
                self.out.types.subst(proj, sub);
                self.out.types.subst(value, sub);
            }
            for t in &inner.supers {
                let items: Vec<TyId> = self.out.types.list(t.targs).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|x| self.out.types.subst(x, sub))
                    .collect();
                let map = |r: Region| match r.as_bound() {
                    Some((0, k)) => regions.get(k as usize).copied().unwrap_or(r),
                    _ => r,
                };
                let args: Vec<u32> = self
                    .out
                    .types
                    .list(t.args)
                    .iter()
                    .map(|&r| map(Region::from_raw(r)).raw())
                    .collect();
                queue.push(TraitRef {
                    def: t.def,
                    args: self.out.types.intern_list(&args),
                    targs: self.out.types.intern_list(&items),
                });
            }
        }
    }

    /// Trait `def`'s supertrait applications and equalities in written
    /// order: the recorded ones once its checks ran, before that (a
    /// [`Cx::header_supertraits`] in either view: the header lowering's until
    /// the trait's checks record them (PA20's inherited equality
    /// conflicts, [`Cx::check_equality_conflicts`], precede them).
    pub(super) fn header_supertraits(&mut self, def: u32) -> Vec<TraitRef> {
        let recorded: Vec<TraitRef> = self.out.traits.supers_of(def).map(|p| p.tref).collect();
        if !recorded.is_empty()
            || !self.out.traits.of_def.contains_key(&def)
            || self.header_super_cyclic(def)
        {
            return recorded;
        }
        self.super_eqs(def).children.iter().map(|c| c.1).collect()
    }

    /// Whether trait `def` is on a cycle of written supertrait bounds
    /// (its own or `where Self:` ones, by trait): the semantic view's
    /// header supertraits, read before the trait checks reject the
    /// cycle, are not elaborated through it.
    pub(super) fn header_super_cyclic(&mut self, def: u32) -> bool {
        if self.assoc_wheres.cyclic.is_none() {
            let cyclic = self.super_cycles();
            self.assoc_wheres.cyclic = Some(cyclic);
        }
        self.assoc_wheres
            .cyclic
            .as_ref()
            .is_some_and(|c| c.contains_key(&def))
    }

    /// Whether no trait is on a cycle of written supertrait bounds
    /// ([`Cx::header_super_cyclic`]).
    pub(super) fn super_cycle_free(&mut self) -> bool {
        self.header_super_cyclic(crate::names::NONE);
        self.assoc_wheres
            .cyclic
            .as_ref()
            .is_none_or(|c| c.is_empty())
    }

    /// The traits in the strongly connected components with a cycle of
    /// the written supertrait graph (iterative Tarjan, linear).
    fn super_cycles(&self) -> FxMap<u32, ()> {
        let decls = &self.out.traits.decls;
        let n = decls.len();
        let edges: Vec<Vec<usize>> = (0..n)
            .map(|t| {
                self.written_super_defs(decls[t].def)
                    .into_iter()
                    .filter_map(|d| self.out.traits.of_def.get(&d).map(|&u| u as usize))
                    .collect()
            })
            .collect();
        const UNSEEN: u32 = u32::MAX;
        let (mut index, mut low, mut on) = (vec![UNSEEN; n], vec![0u32; n], vec![false; n]);
        let (mut stack, mut next, mut out) = (Vec::new(), 0u32, FxMap::default());
        for root in 0..n {
            if index[root] != UNSEEN {
                continue;
            }
            let mut work: Vec<(usize, usize)> = vec![(root, 0)];
            (index[root], low[root], on[root]) = (next, next, true);
            next += 1;
            stack.push(root);
            while let Some(&(v, i)) = work.last() {
                if let Some(&w) = edges[v].get(i) {
                    work.last_mut().expect("a frame").1 += 1;
                    if index[w] == UNSEEN {
                        (index[w], low[w], on[w]) = (next, next, true);
                        next += 1;
                        stack.push(w);
                        work.push((w, 0));
                    } else if on[w] {
                        low[v] = low[v].min(index[w]);
                    }
                    continue;
                }
                work.pop();
                if let Some(&(u, _)) = work.last() {
                    low[u] = low[u].min(low[v]);
                }
                if low[v] == index[v] {
                    let mut component = Vec::new();
                    while let Some(w) = stack.pop() {
                        on[w] = false;
                        component.push(w);
                        if w == v {
                            break;
                        }
                    }
                    if component.len() > 1 || edges[v].contains(&v) {
                        out.extend(component.into_iter().map(|w| (decls[w].def, ())));
                    }
                }
            }
        }
        out
    }

    /// The traits trait `def`'s supertrait bounds name, as written (its
    /// bound list and `where Self:` clauses, [`Cx::super_eqs`]'s bounds).
    /// Trait `def` and its written supertraits, transitively (syntactic,
    /// as [`Cx::written_super_defs`]).
    pub(super) fn written_super_closure(&self, def: u32) -> Vec<u32> {
        let mut out = vec![def];
        let mut at = 0;
        while at < out.len() {
            for s in self.written_super_defs(out[at]) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
            at += 1;
        }
        out
    }

    pub(super) fn written_super_defs(&self, def: u32) -> Vec<u32> {
        let Some(&at) = self.out.traits.of_def.get(&def) else {
            return Vec::new();
        };
        // A builtin auto trait (PA23) or a library trait has no source.
        if !self.source_trait(at) {
            return Vec::new();
        }
        let self_def = self.out.traits.decls[at as usize].self_def;
        let (file, _, item) = self.item_of(def);
        let ast = &self.k.files[file as usize].ast;
        let mut written: Vec<u32> = Vec::new();
        if let crate::syntax::ItemKind::Trait { bounds, .. } = item.kind {
            written.extend_from_slice(ast.list(bounds));
        }
        for &raw in ast.list(item.where_clause) {
            if let Kind::Where {
                has_binder: false,
                subject,
                bounds,
                ..
            } = ast.node(NodeId::from_index(raw)).kind
                && self.reference(file, subject, Ns::Type) == Some(self_def)
            {
                written.extend_from_slice(ast.list(bounds));
            }
        }
        written
            .into_iter()
            .filter_map(|b| self.user_trait_of(file, NodeId::from_index(b)))
            .collect()
    }

    /// Trait `def`'s supertrait bounds and their equalities
    /// ([`SuperEqs`]), lowered (and interned) once.
    fn super_eqs(&mut self, def: u32) -> Rc<SuperEqs> {
        if let Some(found) = self.assoc_wheres.supers.get(&def) {
            return found.clone();
        }
        self.assoc_wheres
            .supers
            .insert(def, Rc::new(SuperEqs::default()));
        let mut out = SuperEqs::default();
        // A builtin auto trait (PA23) or a library trait has no source
        // supertraits.
        if let Some(&at) = self.out.traits.of_def.get(&def)
            && self.source_trait(at)
        {
            self.declare_trait_header(def);
            let (self_def, term) = {
                let t = &self.out.traits.decls[at as usize];
                (t.self_def, t.self_term)
            };
            let (file, _, item) = self.item_of(def);
            let lifetimes = self
                .impl_frames
                .get(&self_def)
                .map(|f| f.lifetimes.clone())
                .unwrap_or_default();
            let mut written: Vec<u32> = Vec::new();
            {
                let ast = &self.k.files[file as usize].ast;
                if let crate::syntax::ItemKind::Trait { bounds, .. } = item.kind {
                    written.extend_from_slice(ast.list(bounds));
                }
                for &raw in ast.list(item.where_clause) {
                    if let Kind::Where {
                        has_binder: false,
                        subject,
                        bounds,
                        ..
                    } = ast.node(NodeId::from_index(raw)).kind
                        && self.reference(file, subject, Ns::Type) == Some(self_def)
                    {
                        written.extend_from_slice(ast.list(bounds));
                    }
                }
            }
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(lifetimes.clone());
            for b in written {
                let bound = NodeId::from_index(b);
                let Some(trait_def) = self.user_trait_of(file, bound) else {
                    continue;
                };
                let Kind::Bound {
                    value, has_binder, ..
                } = self.k.files[file as usize].ast.node(bound).kind
                else {
                    continue;
                };
                // A quantified supertrait bound's types intern canonically
                // with the header (PA21 `result-inherited-result`: `trait
                // Mid: for<'a> A<'a, Out = &'a u8>` interns `&'^0 u8`,
                // then `<Self as A<'^0>>::Out`).
                if has_binder {
                    if self.semantics
                        && self.quantifiers
                        && let Ok(Some(own)) = self.bound_binder(file, bound)
                    {
                        self.quantified_header_types(
                            file,
                            &lifetimes,
                            own.clone(),
                            Err(term),
                            &[b],
                        );
                        out.children.extend(self.quantified_super_children(
                            file,
                            &lifetimes,
                            own,
                            term,
                            (bound, value, trait_def),
                        ));
                    }
                    continue;
                }
                let Ok(tref) = self.trait_ref(&mut lower, value, trait_def, T::canon(term)) else {
                    continue;
                };
                out.supers.push(tref);
                out.children.push((bound.index(), tref));
                for (proj, v) in self.intern_constraints(&mut lower, value, tref) {
                    out.eqs.push((proj, v));
                    if let TyKind::Projection {
                        def, args, targs, ..
                    } = self.out.types.kind(proj)
                    {
                        let mut items: Vec<TyId> = self.out.types.list(targs).to_vec();
                        items.push(v);
                        let targs = self.out.types.intern_list(&items);
                        out.children
                            .push((bound.index(), TraitRef { def, args, targs }));
                    }
                }
            }
        }
        let out = Rc::new(out);
        self.assoc_wheres.supers.insert(def, out.clone());
        out
    }

    /// A quantified supertrait bound's applications in their environment
    /// form, as the trait's checks record them: the bound, then each of
    /// its equalities, each quantified over the bound's binder `own`
    /// (PA21 `result-inherited-result`: `trait Mid: for<'a> A<'a, Out =
    /// &'a u8>` gives `<T as Family>::Item: Mid` its `for<'a>` result
    /// equality before `Mid`'s checks run).
    fn quantified_super_children(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        own: Vec<u32>,
        term: TyId,
        (bound, value, trait_def): (NodeId, NodeId, u32),
    ) -> Vec<(u32, TraitRef)> {
        let outer = self.open_quantifier(Some(own));
        let subject = self.canonical_subject(term);
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        self.quantify(&mut lower);
        let mut out = Vec::new();
        self.quantified_bound_refs(&mut lower, (bound, value, trait_def), subject, &mut out);
        self.close_quantifier(outer);
        out
    }

    /// Bound `value` of trait `trait_def` (node `bound`) on canonical
    /// `subject` under the open quantifier, then each of its equalities,
    /// in their environment form, onto `out` with the bound's node.
    fn quantified_bound_refs(
        &mut self,
        lower: &mut Lower<'_>,
        (bound, value, trait_def): (NodeId, NodeId, u32),
        subject: TyId,
        out: &mut Vec<(u32, TraitRef)>,
    ) {
        let count = self.quantifier.as_ref().map_or(0, |own| own.len() as u32);
        let Ok(tref) = self.trait_ref(lower, value, trait_def, T::canon(subject)) else {
            return;
        };
        let mut refs = vec![self.env_ref(tref)];
        for (proj, v) in self.intern_constraints(lower, value, tref) {
            if let TyKind::Projection {
                def, args, targs, ..
            } = self.out.types.kind(proj)
            {
                let mut items: Vec<TyId> = self.out.types.list(targs).to_vec();
                items.push(v);
                let targs = self.out.types.intern_list(&items);
                refs.push(self.env_ref(TraitRef { def, args, targs }));
            }
        }
        for r in refs {
            self.out.traits.quantified_refs.entry(r).or_insert(count);
            out.push((bound.index(), r));
        }
    }

    /// Trait `def`'s quantified where-clauses on associated types of its
    /// `Self` in their environment form, as its checks record them (each
    /// bound, then its equalities, with the bound's node), before they
    /// run (PA21 `result-header-result`: `where for<'a> Self::Item: A<'a,
    /// Out = &'a u8>` normalizes `<<T as Family>::Item as A<'x>>::Out`
    /// in a signature naming `T: Family`). Memoized; empty outside the
    /// semantic view.
    pub(super) fn quantified_assoc_refs(&mut self, def: u32) -> Rc<[(u32, TraitRef)]> {
        if let Some(found) = self.assoc_wheres.quantified.get(&def) {
            return found.clone();
        }
        let mut out: Vec<(u32, TraitRef)> = Vec::new();
        // A builtin auto trait (no source) has none (PA23).
        let sourced = |at: &&u32| self.source_trait(**at);
        if let Some(&at) = self
            .out
            .traits
            .of_def
            .get(&def)
            .filter(sourced)
            .filter(|_| self.semantics && self.quantifiers)
        {
            self.declare_trait_header(def);
            let (self_def, term) = {
                let t = &self.out.traits.decls[at as usize];
                (t.self_def, t.self_term)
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
                let Kind::Where {
                    has_binder: true,
                    binders,
                    subject,
                    bounds,
                } = self.k.files[file as usize]
                    .ast
                    .node(NodeId::from_index(raw))
                    .kind
                else {
                    continue;
                };
                if self.is_lifetime(file, subject) {
                    continue;
                }
                let own = self.binder_lifetimes(file, binders);
                let outer = self.open_quantifier(Some(own));
                let mut nodes = Vec::new();
                let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
                lower.declare(lifetimes.clone());
                self.quantify(&mut lower);
                let t = self
                    .lower(&mut lower, subject)
                    .ok()
                    .and_then(|t| t.as_canon());
                let on_self = t.is_some_and(|t| matches!(self.out.types.kind(t), TyKind::Projection { targs, .. } if self.out.types.list(targs).first() == Some(&term)));
                if let (Some(t), true) = (t, on_self) {
                    let written: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
                    for b in written {
                        let bound = NodeId::from_index(b);
                        let Some(trait_def) = self.user_trait_of(file, bound) else {
                            continue;
                        };
                        if let Kind::Bound {
                            value,
                            maybe: false,
                            has_binder: false,
                            ..
                        } = self.k.files[file as usize].ast.node(bound).kind
                        {
                            self.quantified_bound_refs(
                                &mut lower,
                                (bound, value, trait_def),
                                t,
                                &mut out,
                            );
                        }
                    }
                }
                self.close_quantifier(outer);
            }
        }
        let found: Rc<[(u32, TraitRef)]> = out.into();
        self.assoc_wheres.quantified.insert(def, found.clone());
        found
    }

    /// Declares trait `trait_def`'s header unless it is.
    pub(super) fn declare_trait_header(&mut self, trait_def: u32) {
        let Some(&at) = self.out.traits.of_def.get(&trait_def) else {
            return;
        };
        if self.source_trait(at)
            && !self
                .impl_frames
                .contains_key(&self.out.traits.decls[at as usize].self_def)
        {
            self.trait_header(at as usize);
        }
    }

    /// Header `owner`'s own elaborated assumptions.
    pub(super) fn header_env_of(&self, owner: u32) -> Vec<TraitRef> {
        self.assoc_wheres
            .envs
            .get(&owner)
            .cloned()
            .unwrap_or_default()
    }

    /// The [`ProbeEnv`]s of function `def` and its owner (trait, trait
    /// impl) that the signature probes instantiate, in
    /// [`Cx::header_env`]'s order.
    pub(super) fn header_probes(&self, def: u32) -> Vec<Rc<ProbeEnv>> {
        let mut owners = vec![def];
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            owners.push(self.out.traits.decls[t as usize].def);
        }
        if let Some(&i) = self.out.traits.impl_member.get(&def) {
            owners.push(self.out.traits.impls[i as usize].self_def);
        }
        owners
            .iter()
            .filter_map(|o| self.assoc_wheres.probes.get(o).cloned())
            .collect()
    }

    /// The elaborated header assumptions of function `def` and its
    /// owner (trait, trait impl), for its signature's normalization.
    pub(super) fn header_env(&self, def: u32) -> Vec<TraitRef> {
        let mut owners = vec![def];
        if let Some(&t) = self.out.traits.member_of.get(&def) {
            owners.push(self.out.traits.decls[t as usize].def);
        }
        if let Some(&i) = self.out.traits.impl_member.get(&def) {
            owners.push(self.out.traits.impls[i as usize].self_def);
        }
        owners
            .iter()
            .flat_map(|o| self.assoc_wheres.envs.get(o).into_iter().flatten().copied())
            .collect()
    }
}

impl Cx<'_> {
    /// The semantic view's subjects of a proven hidden bound `X: B`
    /// (an impl check's instantiated item bound or trait where-clause):
    /// `B`'s associated types with a built-in bound (`type Out: Copy`,
    /// `where Self::Out: Copy`) over `X`, whose bound the reference
    /// checks there (PA20 `member-nested-copy`, `header-recursive-copy`;
    /// a user-trait bound's subject is not, `header-recursive`).
    /// Whether trait `trait_def` has subjects [`Cx::intern_bound_subjects`]
    /// interns.
    pub(super) fn has_bound_subjects(&mut self, trait_def: u32) -> bool {
        let Some(&t) = self.out.traits.of_def.get(&trait_def) else {
            return false;
        };
        let assoc = self.out.traits.decls[t as usize].assoc.clone();
        assoc.iter().any(|d| {
            self.out
                .records
                .assoc_bits
                .get(d)
                .copied()
                .unwrap_or(super::generics::SIZED_BOUND)
                & !super::generics::SIZED_BOUND
                != 0
        }) || self
            .assoc_wheres(trait_def)
            .iter()
            .any(|&(_, _, bound)| matches!(bound, Bound::Copy | Bound::Clone | Bound::Sized))
    }

    pub(super) fn intern_bound_subjects(
        &mut self,
        trait_def: u32,
        goal: &[TyId],
        regions: &[Region],
    ) {
        if !self.semantics {
            return;
        }
        let Some(&t) = self.out.traits.of_def.get(&trait_def) else {
            return;
        };
        let assoc = self.out.traits.decls[t as usize].assoc.clone();
        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
        let args = self.out.types.intern_list(&raws);
        let targs = self.out.types.intern_list(goal);
        for d in assoc {
            let bits = self
                .out
                .records
                .assoc_bits
                .get(&d)
                .copied()
                .unwrap_or(super::generics::SIZED_BOUND);
            if bits & !super::generics::SIZED_BOUND != 0 {
                self.out.types.intern(TyKind::Projection {
                    def: d,
                    owner: trait_def,
                    args,
                    targs,
                });
            }
        }
        for &(_, subject, bound) in self.assoc_wheres(trait_def).iter() {
            if matches!(bound, Bound::Copy | Bound::Clone | Bound::Sized) {
                self.subst_ty(subject, goal);
            }
        }
    }
}
