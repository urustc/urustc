//! The semantic view's trait impl header predicates (PA20
//! `proved-results`, `header-demand`).
//!
//! The reference lowers a trait impl's predicates with its header, in
//! written order (parameter bounds, then where-clauses): each subject,
//! each trait bound's arguments, then its associated constraints, a
//! value before its projection (`J: Source<Out = <I as Source>::Out>`
//! interns `<I as Source>::Out` first) and an associated bound's
//! projection before its nested bounds. Once the header elaborates, the
//! lowered type nodes normalize under the header's assumptions and the
//! written equalities, readying impls on demand as a signature does
//! (`self-target`: `Self::Target` selects the other impl's definition).
//! The impl's `predicate` rows list those normal forms
//! ([`Cx::header_normal`]).

use super::Cx;
use super::elab::{Lower, Mode};
use super::infer::T;
use super::semantic::{Bound, Pred};
use super::traits::TraitRef;
use super::ty::{TyId, TyKind};
use crate::syntax::{Kind, NodeId};

/// A written predicate's subject: a parameter's term or a where-clause's
/// subject syntax.
enum Subject {
    Term(TyId),
    Node(NodeId),
}

/// Nested associated bounds deeper than this are left to the checks.
const DEPTH: u32 = 8;

/// A header's lowered predicates ([`Cx::lower_header_predicates`]).
pub(super) struct Header {
    /// The lowered type nodes.
    pub nodes: Vec<(u32, T)>,
    /// The written equalities, as equality applications.
    pub eqs: Vec<TraitRef>,
    /// Each user-trait bound's application, nested associated bounds
    /// included.
    pub bounds: Vec<TraitRef>,
    /// The written predicates' top-level type nodes (sorted): each
    /// subject (its parentheses' node), trait argument and constraint
    /// value.
    pub tops: Vec<u32>,
}

/// The equalities and bounds [`Cx::lower_bound_types`] gathers.
#[derive(Default)]
struct Found {
    eqs: Vec<TraitRef>,
    bounds: Vec<TraitRef>,
    tops: Vec<u32>,
}

impl Cx<'_> {
    /// Lowers header `owner`'s predicates (see the module
    /// documentation): the lowered type nodes and the written equalities
    /// (as equality applications), and each user-trait bound's
    /// application, nested associated bounds included. A predicate that
    /// does not lower is the owner's checks' to report.
    pub(super) fn lower_header_predicates(
        &mut self,
        owner: u32,
        lifetimes: &[(u32, u32)],
    ) -> Header {
        let (file, _, item) = self.item_of(owner);
        let mut written: Vec<(Subject, Vec<u32>, Option<crate::syntax::ListId>)> = Vec::new();
        let quantified = self.semantics && self.quantifiers && !self.own_projections;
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
                written.push((
                    Subject::Term(term),
                    ast.list(ast.generic(id).bounds).to_vec(),
                    None,
                ));
            }
            for &raw in ast.list(item.where_clause) {
                if let Kind::Where {
                    has_binder,
                    subject,
                    bounds,
                    binders,
                } = ast.node(NodeId::from_index(raw)).kind
                    && (!has_binder || quantified)
                {
                    written.push((
                        Subject::Node(subject),
                        ast.list(bounds).to_vec(),
                        has_binder.then_some(binders),
                    ));
                }
            }
        }
        let mut nodes = Vec::new();
        let mut found = Found::default();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        for (subject, bounds, binders) in written {
            if let (Some(binders), Subject::Node(n)) = (binders, &subject) {
                let own = self.binder_lifetimes(file, binders);
                self.quantified_header_types(file, lifetimes, own, Ok(*n), &bounds);
                continue;
            }
            let t = match subject {
                Subject::Term(t) => t,
                Subject::Node(n) if self.is_lifetime(file, n) => continue,
                Subject::Node(n) => match self.lower(&mut lower, n).ok().and_then(|t| t.as_canon())
                {
                    Some(t) => {
                        found.tops.push(n.index());
                        // Its outlives bounds' subject (the semantic view).
                        if self.semantics && !self.own_projections {
                            self.out
                                .semantic
                                .outlives_at
                                .insert(crate::names::node_key(file, n.index()), t);
                        }
                        t
                    }
                    None => continue,
                },
            };
            for b in bounds {
                if let Some(kind) = self.callable_view_kind(file, NodeId::from_index(b)) {
                    if !self.own_projections {
                        let bound = (NodeId::from_index(b), kind);
                        self.callable_header_types(file, lifetimes, t, bound);
                    }
                    continue;
                }
                match self.bound_binder(file, NodeId::from_index(b)) {
                    Ok(Some(own)) if quantified => {
                        self.quantified_header_types(file, lifetimes, own, Err(t), &[b])
                    }
                    _ => {
                        self.lower_bound_types(&mut lower, NodeId::from_index(b), t, &mut found, 0)
                    }
                }
            }
        }
        found.tops.sort_unstable();
        Header {
            nodes,
            eqs: found.eqs,
            bounds: found.bounds,
            tops: found.tops,
        }
    }

    /// The semantic view interns a header's quantified predicates' types
    /// canonically with its other predicates', in written order (PA21
    /// `bound-result`: `where for<'a> T: Lend<'a, Out = U>` interns `<T
    /// as Lend<'0:0>>::Out` after the impl's self type): binder `own`'s
    /// subject (written, or lowered outside it) and `bounds`. They are
    /// no header assumptions, their nodes not the header's.
    pub(super) fn quantified_header_types(
        &mut self,
        file: u32,
        lifetimes: &[(u32, u32)],
        own: Vec<u32>,
        subject: Result<NodeId, TyId>,
        bounds: &[u32],
    ) {
        let outer = self.open_quantifier(Some(own));
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        self.quantify(&mut lower);
        let t = match subject {
            Ok(n) => self.lower(&mut lower, n).ok().and_then(|t| t.as_canon()),
            Err(t) => Some(self.canonical_subject(t)),
        };
        if let Some(t) = t {
            for &b in bounds {
                self.lower_bound_types(
                    &mut lower,
                    NodeId::from_index(b),
                    t,
                    &mut Found::default(),
                    0,
                );
            }
        }
        self.close_quantifier(outer);
    }

    /// Lowers user-trait bound `bound` on `subject`: its arguments, then
    /// its associated constraints (see [`Cx::lower_header_predicates`]).
    fn lower_bound_types(
        &mut self,
        lower: &mut Lower<'_>,
        bound: NodeId,
        subject: TyId,
        found: &mut Found,
        depth: u32,
    ) {
        let file = lower.file;
        let Some(trait_def) = self.user_trait_of(file, bound) else {
            return;
        };
        // A trait-position binder's under an open quantifier
        // ([`Cx::quantified_header_types`]).
        let Kind::Bound {
            value, has_binder, ..
        } = self.k.files[file as usize].ast.node(bound).kind
        else {
            return;
        };
        if has_binder && (lower.quantifier.is_none() || depth > 0) {
            return;
        }
        let Ok(tref) = self.trait_ref(lower, value, trait_def, T::canon(subject)) else {
            return;
        };
        found.bounds.push(tref);
        // Every constraint's value lowers before any projection.
        let mut written: Vec<(NodeId, Option<TyId>, crate::syntax::ListId)> = Vec::new();
        for arg in self.path_args(file, value) {
            let Kind::Constraint { target, eq, bounds } =
                self.k.files[file as usize].ast.node(arg).kind
            else {
                found.tops.push(arg.index());
                continue;
            };
            if let Some(ty) = eq {
                found.tops.push(ty.index());
            }
            let value = match eq {
                Some(ty) => match self.lower(lower, ty).ok().and_then(|v| v.as_canon()) {
                    Some(v) => Some(v),
                    None => continue,
                },
                None => None,
            };
            written.push((target, value, bounds));
        }
        for (target, value, bounds) in written {
            let Some((decl, app)) = self.constraint_target(file, target, tref) else {
                continue;
            };
            let Ok(app) = self.constraint_family(lower, target, decl, app) else {
                continue;
            };
            let proj = self.out.types.intern(TyKind::Projection {
                def: decl,
                owner: app.def,
                args: app.args,
                targs: app.targs,
            });
            if let Some(v) = value {
                let mut items: Vec<TyId> = self.out.types.list(app.targs).to_vec();
                items.push(v);
                let targs = self.out.types.intern_list(&items);
                found.eqs.push(TraitRef {
                    def: decl,
                    args: app.args,
                    targs,
                });
            }
            if depth < DEPTH {
                let nested: Vec<u32> = self.k.files[file as usize].ast.list(bounds).to_vec();
                for b in nested {
                    self.lower_bound_types(lower, NodeId::from_index(b), proj, found, depth + 1);
                }
            }
        }
    }

    /// Normalizes trait impl `owner`'s trait arguments (a defaulted
    /// `<Wrap<T> as Source>::Item` is `<T as Source>::Item`,
    /// `self-defaults/impl-generic`), then its lowered predicate nodes,
    /// under its elaborated header and equalities `eqs`, readying impls on
    /// demand (its header is declared before the impls are indexed).
    pub(super) fn normalize_impl_predicates(&mut self, owner: u32, header: Header) {
        let Header {
            nodes,
            eqs,
            bounds,
            tops,
        } = header;
        let nodes = &nodes[..];
        let Some(&at) = self.out.traits.impl_of.get(&owner) else {
            return;
        };
        let tref = self.out.traits.impls[at as usize].tref;
        let targs: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let projected_args = targs[1..]
            .iter()
            .any(|&t| self.out.types.has_projections(t));
        if !projected_args && !self.any_projected(nodes) {
            return;
        }
        let mut env = self.header_env_of(owner);
        env.extend(eqs);
        // A nested associated bound (`I: It<Item: IntoIt>`) is assumed.
        for b in bounds {
            if !env.contains(&b) {
                env.push(b);
            }
        }
        self.demand_assoc_decls(nodes, &env);
        let env = self.close_results(env);
        self.ready.signature = true;
        if projected_args {
            let mut normal = targs.clone();
            for t in &mut normal[1..] {
                *t = self.normalize_keeping(*t, &env);
            }
            if normal != targs {
                let targs = self.out.types.intern_list(&normal);
                self.out.traits.impls[at as usize].tref = TraitRef { targs, ..tref };
            }
        }
        self.normalize_header_nodes(owner, nodes, &tops, &env);
        self.ready.signature = false;
    }

    /// Whether a where-clause of `item` has a projection for its subject.
    pub(super) fn projected_clause(&self, file: u32, item: &crate::syntax::Item) -> bool {
        let ast = &self.k.files[file as usize].ast;
        (ast.list(item.where_clause).iter()).any(|&raw| {
            matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Where { subject, .. }
                if self.mentions_projection(file, subject))
        })
    }

    /// The semantic view's predicate nodes of free function, aggregate or
    /// family definition `owner`, normalized under its assumptions once the impls are
    /// indexed (`independent-assumptions`: `U: B<<T as A>::Out>` lists
    /// `B<u8>` through a blanket impl the parameter's `T: Copy` selects).
    pub(super) fn late_header_predicates(&mut self, owner: u32, lifetimes: &[(u32, u32)]) {
        let Header { nodes, tops, .. } = self.lower_header_predicates(owner, lifetimes);
        if !self.any_projected(&nodes) {
            return;
        }
        let mut env = self.assumptions(owner);
        let header = self.header_env_of(owner);
        env.extend(self.close_results(header));
        self.normalize_header_nodes(owner, &nodes, &tops, &env);
    }

    /// Aggregate `owner`'s recorded predicates and built-in where
    /// subjects over its header's normal forms: a use instantiates
    /// `U: B<u8>` for `U: B<<T as A>::Out>` (`nominal-run`).
    pub(super) fn normal_predicates(&mut self, owner: u32) {
        if self.assoc_wheres.normal.is_empty() {
            return;
        }
        if let Some(&(start, end)) = self.out.traits.pred_range.get(&owner) {
            for at in start..end {
                let tref = self.out.traits.preds[at as usize].tref;
                let items: Vec<TyId> = self
                    .out
                    .types
                    .list(tref.targs)
                    .iter()
                    .map(|&t| self.header_normal(owner, t))
                    .collect();
                if items.as_slice() != self.out.types.list(tref.targs) {
                    let targs = self.out.types.intern_list(&items);
                    self.out.traits.preds[at as usize].tref = TraitRef { targs, ..tref };
                }
            }
        }
        if let Some(mut subjects) = self.out.records.fn_bounds.remove(&owner) {
            for s in &mut subjects {
                s.0 = self.header_normal(owner, s.0);
            }
            self.out.records.fn_bounds.insert(owner, subjects);
        }
    }

    /// Declares, before the header's environment `env` closes over
    /// result bounds, the trait associated types a normalization of its
    /// nodes consults: a projection `<S as Tr>::A` on a rigid `S` that no
    /// assumption `S: Tr` decides declares `A`, then, when `S` is itself
    /// a projection `<X as Tr2>::B`, `B` with its bounds (its item bounds
    /// may give `A`; `header-demand/where-result-equality`: `IntoIter:
    /// It<Item = Self::Item>` declares `IntoIter`, then `Item`, and
    /// normalizes `<<X as IntoIt>::IntoIter as It>::Item` to `<X as
    /// IntoIt>::Item`). Other declarations keep the crate's order
    /// (`where-nested-premise`, `self-target`).
    fn demand_assoc_decls(&mut self, nodes: &[(u32, T)], env: &[TraitRef]) {
        for &(_, t) in nodes {
            let Some(ty) = t.as_canon() else {
                continue;
            };
            let TyKind::Projection {
                def, owner, targs, ..
            } = self.out.types.kind(ty)
            else {
                continue;
            };
            let Some(&subject) = self.out.types.list(targs).first() else {
                continue;
            };
            let rigid = matches!(
                self.out.types.kind(subject),
                TyKind::Param { .. } | TyKind::Projection { .. }
            );
            let assumed = env
                .iter()
                .any(|a| a.def == owner && self.out.types.list(a.targs).first() == Some(&subject));
            if !rigid || assumed {
                continue;
            }
            self.demand_assoc_decl(def, false);
            if let TyKind::Projection { def: inner, .. } = self.out.types.kind(subject) {
                self.demand_assoc_decl(inner, true);
            }
        }
    }

    /// Declares trait associated type `def` (and, with `bounds`, lowers
    /// its bounds) ahead of the crate's order. A declaration that fails is
    /// left to that order, which reports it.
    fn demand_assoc_decl(&mut self, def: u32, bounds: bool) {
        if !self.out.traits.assoc_of.contains_key(&def) {
            return;
        }
        if self.out.def_ty[def as usize] == crate::names::NONE
            && self.trait_assoc_decl(def).is_err()
        {
            return;
        }
        if !bounds || self.assoc_bounds_done.contains_key(&def) {
            return;
        }
        // A failure drops its partial predicates.
        if self.trait_assoc_bounds(def).is_ok() {
            self.assoc_bounds_done.insert(def, ());
        }
    }

    fn any_projected(&self, nodes: &[(u32, T)]) -> bool {
        nodes.iter().any(|&(_, t)| {
            t.as_canon()
                .is_some_and(|t| self.out.types.has_projections(t))
        })
    }

    /// Records `owner`'s predicate nodes normalized under `env` (the
    /// `normalized-node` rows, over any other recording of them),
    /// remembering each normal form for its predicate rows. A function
    /// pointer normalizing to itself is retained only at the top of a
    /// predicate `tops` lists (PA21 `callable-where-function-unused`:
    /// `(fn(u8) -> <T as C>::Out): Accept` keeps the pointer's row, `(fn(u8)
    /// -> <T as C>::Out,): Accept` only the tuple's).
    fn normalize_header_nodes(
        &mut self,
        owner: u32,
        nodes: &[(u32, T)],
        tops: &[u32],
        env: &[TraitRef],
    ) {
        let (file, _, _) = self.item_of(owner);
        for &(node, t) in nodes {
            let Some(ty) = t.as_canon() else {
                continue;
            };
            if !self.out.types.has_projections(ty) {
                continue;
            }
            let result = self.normalize_keeping(ty, env);
            if result == ty
                && matches!(self.out.types.kind(ty), TyKind::Function { .. })
                && tops.binary_search(&node).is_err()
            {
                continue;
            }
            self.out.assoc.header_nodes.push(((file, node), ty, result));
            if result != ty {
                self.assoc_wheres.normal.insert((owner, ty), result);
            }
        }
    }

    /// Type `t` of owner `owner`'s predicates in its header's normal
    /// form ([`Cx::normalize_header_nodes`]).
    fn header_normal(&self, owner: u32, t: TyId) -> TyId {
        self.assoc_wheres
            .normal
            .get(&(owner, t))
            .copied()
            .unwrap_or(t)
    }

    /// Predicate `p` of `owner` over its header's normal forms: the
    /// subject, a trait bound's arguments and an equality's value (its
    /// projection is not written as a type).
    pub(super) fn normal_pred(&mut self, owner: u32, p: Pred) -> Pred {
        let subject = self.header_normal(owner, p.subject);
        let bound = match p.bound {
            Bound::Trait(tref) => {
                let items: Vec<TyId> = self
                    .out
                    .types
                    .list(tref.targs)
                    .iter()
                    .map(|&t| self.header_normal(owner, t))
                    .collect();
                Bound::Trait(TraitRef {
                    targs: self.out.types.intern_list(&items),
                    ..tref
                })
            }
            Bound::Equal(v) => Bound::Equal(self.header_normal(owner, v)),
            other => other,
        };
        Pred {
            subject,
            bound,
            ..p
        }
    }
}
