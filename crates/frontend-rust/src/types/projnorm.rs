//! Projection normalization in a body: the goal passes settle each
//! pending projection variable once its `Self` is known, by a matching
//! assumption (rigid) or the unique impl whose header matches (its
//! definition, the impl's arguments unified in), and report the ones
//! inference leaves unsettled. Declaration-level normalization is
//! [`super::assoc`]'s.

use super::assoc::{AMBIGUOUS_EQUALITY, OVERFLOW, PROJECTION_DEPTH, same_erased};
use super::body::{Body, PFact};
use super::infer::{Projection, T, VarKind, View};
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use super::{Cx, TResult, TypeError};
use crate::names::{FxMap, NONE};
use crate::short::Short;
use crate::syntax::{Kind, NodeId};

pub(super) const UNRESOLVED: &str = "associated projection inputs remain unresolved";

/// A closed application's key argument for an inner projection's
/// variable class (its root, above every type id) in
/// [`Infer::closed`](super::infer::Infer).
const CLASS_KEY: u32 = 1 << 31;

/// The levels of nested where-clauses [`Body::where_refuted`] follows.
const REFUTE_DEPTH: u32 = 4;

/// The use that brought `p`, by a requirement, a signature or a path.
fn origin_of(p: &Projection) -> u32 {
    let known = [p.origin, p.brought, p.use_at];
    known.into_iter().find(|&n| n != NONE).unwrap_or(NONE)
}

impl Body<'_, '_> {
    /// Settles the pending projections whose `Self` is known: a matching
    /// assumption leaves the projection rigid, else the unique impl whose
    /// header matches gives its definition (its arguments unified in).
    /// A pass visits only the projections no pass examined and those
    /// stalled on a variable bound since ([`Infer::projection_work`]),
    /// until none settles: revisiting every pending projection per pass
    /// was quadratic (10000 `let x = A::mk(); let y = <_ as A>::get(x);`
    /// decided by later statements took 8.6 s). Probes leave projections
    /// to the pass after them. Whether any settled.
    pub(super) fn normalize_projections(&mut self) -> TResult<bool> {
        if self.inf.probing() {
            return Ok(false);
        }
        self.reprove_results();
        let mut progress = false;
        while self.inf.has_projection_work() {
            for (a, b) in std::mem::take(&mut self.inf.met) {
                self.meet_families(a as usize, b as usize)?;
            }
            for at in self.inf.projection_work() {
                progress |= self.settle_projection(at, true)?;
            }
        }
        Ok(progress)
    }

    /// Whether the projections an impl header's instantiation pushed since
    /// `mark` agree with the goal arguments unification gave them: once
    /// complete, each one's normal form under the body's assumptions is
    /// its argument up to regions, as rustc normalizes the impl header
    /// before unifying it (`projected-lifetime-headers/other- argument`:
    /// `impl<'de, A: Seq<'de>> Convert<'de, A::Error> for D<A>` is no
    /// `D<A>: Convert<'de, u8>`, nor `D<S>: Convert<'static, u8>` under
    /// `type Error = u16`). An open one decides nothing.
    pub(super) fn header_projections_hold(&mut self, mark: usize) -> bool {
        if self.inf.projections.len() <= mark {
            return true;
        }
        let env = self.env();
        for at in mark..self.inf.projections.len() {
            let p = self.inf.projections[at].clone();
            let Some(value) = self.complete(p.var) else {
                continue;
            };
            let items: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.complete(t)).collect();
            let Some(items) = items else {
                continue;
            };
            let targs = self.cx.out.types.intern_list(&items);
            let ty = self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            });
            let normal = self.cx.normalize_assuming(ty, &env);
            if !same_erased(&self.cx.out.types, normal, value) {
                return false;
            }
        }
        true
    }

    /// Where a normal form disagreeing with projection `p`'s variable is
    /// reported: the goal that gave it, the coercion that bound it (but an
    /// input's, [`Body::binds_input`]) or the equality's use, if any
    /// (`ambiguous-header-later-input`, `assoc-bounds/eqcall`), else the
    /// body.
    pub(super) fn bound_site(&self, p: &Projection) -> NodeId {
        let first = match p.given {
            true => p.origin,
            false if self.binds_input(p) => NONE,
            false => p.bound,
        };
        [first, origin_of(p)]
            .into_iter()
            .find(|&n| n != NONE)
            .map_or(self.root, NodeId::from_index)
    }

    /// Whether what bound projection `p` was an argument of the call whose
    /// path, the trait's own, brought it: `Build::make(n)` of `fn
    /// make(x: Self::Element) -> Self`, whose result decides `Self`, is
    /// what differs then.
    fn binds_input(&self, p: &Projection) -> bool {
        let (path, bound) = (origin_of(p), p.bound);
        if p.equality || path == NONE || bound == NONE {
            return false;
        }
        let span = |n: u32| self.ast.node(NodeId::from_index(n)).span;
        let (of, at) = (span(path), span(bound));
        let holds = at.lo <= of.lo && of.hi <= at.hi;
        !holds
            && !self.relative_use(NodeId::from_index(path))
            && p.targs.first().is_some_and(|t| t.as_canon().is_none())
    }

    /// Notes that the arguments of the use at `node` left its result
    /// `result` a variable, which its goals decide.
    pub(super) fn note_open_result(&mut self, node: NodeId, result: T) {
        if let View::Var(_) = self.view(result) {
            self.open_results_at.insert(node.index(), result);
        }
    }

    /// A normal form disagrees with projection `p`'s variable. An
    /// equality over known types fails once every goal holds and
    /// inference decided the body's types ([`Body::unmet_equality`]).
    /// One over an open type fails at once, as does one over the type
    /// its use's goals gave the result (`kr(mk)` for `fn kr<R: It<Item =
    /// u16>, F: FnMut() -> R>(f: F) -> R`) and an implementation's
    /// condition.
    pub(super) fn differing(&mut self, p: &Projection) -> TResult<()> {
        if let Some(error) = self.unmet_result(p) {
            return Err(error);
        }
        if let Some(site) = self.consumer_decided(p) {
            return Err(self.error(site, super::solve::PARENT));
        }
        let error = self.equality_mismatch(p);
        let subject = p.targs.first().and_then(|&t| self.inf.var_root(t));
        let at_once = !p.equated
            || p.condition
            || self.inf.probing()
            || self.has_vars(p.var)
            || (p.targs.iter()).any(|&t| self.has_vars(t) && !self.open_opaque(t))
            || (self.open_results_at.get(&p.bound))
                .is_some_and(|&t| self.inf.var_root(t) == subject);
        if at_once {
            let unmet = p.condition && error.message == super::solve::UNPROVED;
            let site = self.bound_site(p).index();
            return Err(unmet
                .then(|| self.unvalidated_use(site, None))
                .flatten()
                .unwrap_or(error));
        }
        self.unmet_equality.get_or_insert(error);
        Ok(())
    }

    /// The error of a normal form disagreeing with projection `p`'s
    /// variable, at [`Body::bound_site`]: a quantified equality's bound
    /// is unproved (reference `equality-wrong-impl-result`: `for<'a> T:
    /// A<'a, Out = &'a u8>` at `f::<u8>` with `Out = u16`), as is one an
    /// implementation of a type still open gives (`need(S(7))` for `R:
    /// Read<Item = bool>`).
    pub(super) fn equality_mismatch(&mut self, p: &Projection) -> super::TypeError {
        let site = self.bound_site(p);
        // (An opaque type's bound on its hidden type is the body's result.)
        let hidden = self.opaque_nodes.contains_key(&site.index());
        let open = p.equality
            && !hidden
            && p.targs
                .first()
                .is_some_and(|&s| self.has_vars(s) && !self.open_opaque(s));
        // An opaque's quantified equality bound on its hidden type is a
        // quantified body requirement (the reference's).
        let message = match p.quantified || p.condition || p.given {
            true if hidden => match p.quantified {
                true => super::declproof::QUANTIFIED_BODY,
                false => super::declproof::NOMINAL_BODY,
            },
            true => super::solve::UNPROVED,
            false if open => {
                (self.unmet_conditions(p, Some(p.var))).unwrap_or(super::solve::UNPROVED)
            }
            false if p.brought == site.index() && self.is_trait_receiver(site) => {
                super::method::NO_METHOD
            }
            false => super::INCOMPATIBLE,
        };
        self.error(site, message)
    }

    /// Whether item path `path` is the receiver of a dot call that picked a
    /// trait's method. What a goal decided of its signature is the picked
    /// trait's then, which the receiver turns out not to implement: `any:
    /// Read<I, &u16, E>` of `any.map(u16::clone)`, for `any`'s own output
    /// `<I as Stream>::Part` that is `&u8`.
    fn is_trait_receiver(&mut self, path: NodeId) -> bool {
        let call = (self.facts.iter().rev()).find_map(|&(node, _)| {
            let call = NodeId::from_index(node);
            let receiver = match self.ast.node(call).kind {
                Kind::MethodCall(id) => self.ast.method(id).receiver,
                Kind::GenericMethodCall { receiver, .. } => receiver,
                _ => return None,
            };
            (self.ungrouped(receiver) == path).then_some(call)
        });
        call.is_some_and(|call| self.picked_method(call).is_some())
    }

    /// Settles projection `at` if it is pending and decided, else (with
    /// `watch`) stalls it on its unbound variables: its `Self` when that
    /// is one, else every variable its arguments name (none leaves it to
    /// [`Body::finish_projections`]).
    pub(super) fn settle_projection(&mut self, at: u32, watch: bool) -> TResult<bool> {
        match self.cx.semantics && !self.inf.probing() {
            true if at < self.sem.earlier => {
                let mark = self.cx.out.types.listing_mark();
                let settled = self.settle_use_equality(at, watch);
                let types = self.cx.out.types.set_aside(mark);
                self.sem.settled.extend(types);
                settled
            }
            true => self.settle_use_equality(at, watch),
            false => self.settle_one(at, watch),
        }
    }

    /// Placed projection `p` ([`Projection::placed`]) with each argument
    /// inferred for the body under the binders around it, once all are
    /// known, and whether some argument moved there: one of these, or one
    /// an instantiation gave. Another as it is.
    fn settled_place(&mut self, mut p: Projection) -> (Projection, bool) {
        let mut moved = p.placed > 0 && p.node == NONE;
        if p.placed > 0 && p.targs.iter().any(|t| t.as_canon().is_none()) {
            let types = &mut self.cx.out.types;
            let under: Option<Vec<T>> = (p.targs.iter())
                .map(|&t| self.inf.resolve_shifted(t, p.placed, types).map(T::canon))
                .collect();
            if let Some(targs) = under {
                (p.targs, moved) = (targs, true);
            }
        }
        (p, moved)
    }

    /// Normal form `t` of projection `p` where its variable's value stands
    /// ([`super::infer::Infer::place`]): a placed projection's under the
    /// binders around it. One of `moved` arguments that names no lifetime of
    /// those binders is the body's own (`T` of `<Borrow<&'_ mut T> as
    /// Raw>::Elem`) and moves out again.
    fn placed_normal(&mut self, p: &Projection, moved: bool, t: T) -> T {
        if p.placed == 0 {
            return t;
        }
        let Some(c) = self.complete(t) else {
            return t;
        };
        let types = &mut self.cx.out.types;
        if moved && !types.binds_within(c, p.placed) {
            return T::canon(types.unshift(c, p.placed));
        }
        self.inf.place(p.var, p.placed);
        t
    }

    /// [`Body::settle_projection`] of any projection.
    pub(super) fn settle_one(&mut self, at: u32, watch: bool) -> TResult<bool> {
        let p = match self.inf.projections.get(at as usize) {
            Some(p) if !p.done => p.clone(),
            Some(_) => {
                self.reprove(at);
                return Ok(false);
            }
            None => return Ok(false),
        };
        let (p, moved) = self.settled_place(p);
        // A quantified goal's subject is normalized by its proof.
        if self.sem.proofs.subjects.contains_key(&p.var) && !self.inf.probing() {
            return Ok(false);
        }
        if p.goal_at != NONE && !p.equality && !self.sem.goal_pass && !self.inf.probing() {
            // One under a goal argument's fn pointer is held under it.
            if !self.sem.pointer_held.contains_key(&at) {
                self.sem.held.entry(p.var).or_default().push(at);
            }
            return Ok(false);
        }
        // A closed application settled before is the same type (the
        // semantic view's at the same binder level, [`Projection::binder`];
        // there, an application over an inner projection's variable is
        // closed over that variable's class: `canonical-queries/
        // recursive-lifetimes` proves each level of `X = <<<u8 as
        // A<'1>>::Out as A<'1>>::Out as A<'1>>::Out` once for `fn(X) ->
        // (X, X)`).
        let resolved: Option<Vec<TyId>> = match self.inf.probing() {
            true => None,
            false => p
                .targs
                .iter()
                .map(|&t| match t.as_canon() {
                    Some(c) => Some(c),
                    None if self.cx.semantics && self.inf.is_own_projection_var(t) => {
                        let root = self.inf.var_root(t)?;
                        Some(CLASS_KEY | self.inf.same_class.get(&root).copied().unwrap_or(root))
                    }
                    None => None,
                })
                .collect(),
        };
        let closed = resolved.is_some();
        // A goal subject is proved for its goal alone (a where-clause
        // written twice proves its subject twice).
        if let Some(targs) = resolved.filter(|_| p.goal_at == NONE) {
            // (So is one placed as it is, [`Projection::placed`].)
            let binder = match self.cx.semantics {
                true => p.binder,
                false => p.placed,
            };
            let first = *self
                .inf
                .closed
                .entry((p.def, p.args, targs, binder))
                .or_insert(at);
            if first != at && !self.sem.site_each {
                let var = self.inf.projections[first as usize].var;
                if self.cx.semantics
                    && let (Some(root), Some(class)) =
                        (self.inf.var_root(p.var), self.inf.var_root(var))
                {
                    let class = self.inf.same_class.get(&class).copied().unwrap_or(class);
                    self.inf.same_class.insert(root, class);
                }
                self.inf.projections[at as usize].done = true;
                self.inf.place(p.var, self.inf.placed(var));
                let imp = self.inf.closed_picks.get(&first).copied();
                if !self.equality_binders((&p, at), imp) {
                    self.differing(&p)?;
                }
                // Another use's proof of the same application is its own
                // (`proof` rows).
                if self.projection_due(&p) {
                    let open = self.open_projection_proof(&p);
                    self.close_projection_proof(at, &p, open, true);
                }
                if self.inf.unify(p.var, var, &self.cx.out.types).is_err() {
                    self.differing(&p)?;
                }
                if p.use_at != NONE {
                    self.proved_signature(p.use_at);
                }
                return Ok(true);
            }
        }
        if self.cx.semantics
            && !self.inf.probing()
            && let Some(subject) = p.targs.first().and_then(|&t| self.complete(t))
            && matches!(self.cx.out.types.kind(subject), TyKind::Projection { .. })
        {
            self.cx.out.list_application_bounds(subject);
        }
        // The semantic view interns an application its inference closed
        // before its normal form (`numeric-identity-result`); one an
        // inner projection's normal form closed is not
        // (`member-nested-copy`), but one over a variable an equality
        // merged with a projection's is (`flatten-shape`: `<U as
        // It>::Item` for an impl's `U` is interned once `U` is known).
        if self.cx.semantics
            && !closed
            && !self.inf.probing()
            && !p.targs.iter().any(|&t| self.inf.is_own_projection_var(t))
        {
            let items: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.complete(t)).collect();
            if let Some(items) = items {
                self.subject_equalities(items.first());
                let targs = self.cx.out.types.intern_list(&items);
                self.cx.out.types.intern(TyKind::Projection {
                    def: p.def,
                    owner: p.owner,
                    args: p.args,
                    targs,
                });
            }
        }
        let open_subject = p.equality
            && p.bound != NONE
            && !self.inf.probing()
            && (p.targs.first()).is_some_and(|&t| self.has_vars(t) || self.holds_open_closure(t));
        let mark = self.inf.projections.len();
        self.projection_pick = None;
        // A use's proof of its signature's application (`proof` rows)
        // spans its normalization.
        let proof = self
            .projection_due(&p)
            .then(|| self.open_projection_proof(&p));
        let normal = self
            .normalize_one(&p)
            .map(|t| self.placed_normal(&p, moved, t));
        if let Some(open) = proof {
            let settled = normal.is_some() || self.rigid_pending(&p);
            self.close_projection_proof(at, &p, open, settled);
        }
        if !self.sem.opaque_commits.is_empty() {
            self.opaque_commits(None);
        }
        if let Some(t) = normal {
            // So is one its selection closed, before its normal form
            // (`partial-projection-selection/unique-concrete-header`:
            // `<W<u8> as A>::Out` for `<W<_> as A>::Out`).
            if self.cx.semantics
                && !closed
                && !self.inf.probing()
                && !p.targs.iter().any(|&t| self.inf.is_own_projection_var(t))
            {
                let items: Option<Vec<TyId>> = p.targs.iter().map(|&t| self.complete(t)).collect();
                match items {
                    Some(items) => {
                        let targs = self.cx.out.types.intern_list(&items);
                        self.cx.out.types.intern(TyKind::Projection {
                            def: p.def,
                            owner: p.owner,
                            args: p.args,
                            targs,
                        });
                        // (Its normal form follows it.)
                        let _ = self.complete(t);
                    }
                    // Else once inference closes it, before the body's
                    // types (`structured-identity-result`).
                    None => self.sem.open_apps.push(at),
                }
            }
            // An equality's value meets the impl's definition in binder
            // structure too ([`super::eqshape`]).
            let imp = self.projection_pick.as_ref().map(|pick| pick.0);
            if !self.equality_binders((&p, at), imp) {
                self.differing(&p)?;
            }
            if let Some(imp) = imp.filter(|_| closed && p.goal_at == NONE) {
                self.inf.closed_picks.insert(at, imp);
            }
            // A written projection's impl brings its where-clauses as
            // goals at the projection (rustc's projection confirmation
            // registers the impl's nested obligations). So does a use's
            // associated equality's, whose own trait goal fails at the
            // use as theirs ([`Body::equality_parent`]).
            if let Some((imp, vars)) = self.projection_pick.take()
                && !self.inf.probing()
            {
                if p.node != NONE {
                    self.parent_requirements(NodeId::from_index(p.node), imp, vars);
                } else if open_subject {
                    let shaped = !matches!(self.view(p.var), View::Var(_))
                        || !matches!(self.view(t), View::Var(_));
                    let parent = shaped || self.left_to_conditions(imp, p.def);
                    self.equality_parents.push((at, parent));
                }
            }
            // The projections the definition brought are one substitution
            // deeper: a cyclic or growing definition stops at the limit.
            if self.inf.projections.len() > mark && p.depth + 1 >= PROJECTION_DEPTH {
                return Err(self.error(self.root, OVERFLOW));
            }
            // An equality's normal form disagrees with its value at the
            // use through the projections it names too (`Item = I::Item`
            // of `Wrap<Counter>` for `S: Source<Item = i64>`).
            let origin = origin_of(&p);
            for q in &mut self.inf.projections[mark..] {
                q.depth = p.depth + 1;
                q.origin = origin;
                q.given = p.given;
                // (And leaves the same bound unproved: `&mut F`'s output
                // is `F`'s.)
                q.quantified |= p.quantified;
                q.condition |= p.condition;
                q.equated |= p.equated;
                if (p.equality || q.condition) && q.bound == NONE {
                    q.bound = p.bound;
                }
            }
            self.inf.projections[at as usize].done = true;
            if !closed && p.brought != NONE && p.targs.iter().skip(1).any(|&t| self.has_vars(t)) {
                self.inf.open_results.push(at);
            }
            if p.quantified && p.equality && self.decides_nothing(p.var, t) {
                self.sem.quantified_results.push((at, t));
                return Ok(true);
            }
            if let Err(mismatch) = self.inf.unify(p.var, t, &self.cx.out.types) {
                // A pattern that shaped the pending value disagrees with
                // its normal form (`parameter-projections/wrong-mutability`).
                if let Some(message) = self.pattern_mismatch(p.var, t) {
                    return Err(self.error(self.bound_site(&p), message));
                }
                // A body's result needs an equality wherever a projection
                // meets another type, as [`Body::coerce_result`]'s does
                // (`member-inputs/nooutput`).
                if mismatch == super::infer::Mismatch::Projection
                    && p.bound == self.root.index()
                    && !p.given
                {
                    return Err(self.mismatch(self.root, mismatch));
                }
                if self.own_goal_decided(&p, t) {
                    let node = NodeId::from_index(p.brought);
                    return Err(self.error(node, super::solve::PARENT));
                }
                if self.refuses_open(&p, t) {
                    return Ok(true);
                }
                self.differing(&p)?;
            }
            self.flush_deferred(at, &p)?;
            if p.use_at != NONE {
                self.proved_signature(p.use_at);
            }
            return Ok(true);
        }
        if self.equality_overflow {
            return Err(self.error(self.bound_site(&p), OVERFLOW));
        }
        if std::mem::take(&mut self.ambiguous_equality) {
            let at = [p.node, p.brought].into_iter().find(|&n| n != NONE);
            let site = at.map_or_else(|| self.bound_site(&p), NodeId::from_index);
            return Err(self.error(site, AMBIGUOUS_EQUALITY));
        }
        if self.rigid_family_inputs(&p)? {
            return self.settle_projection(at, watch);
        }
        if !watch {
            return Ok(false);
        }
        if self.int_self_settles(&p)? {
            return self.settle_projection(at, watch);
        }
        let mut vars = Vec::new();
        // (What a family application meets can give its own arguments.)
        if self.cx.out.types.family_counts(p.def).1 > 0
            && let View::Var(var) = self.view(p.var)
        {
            vars.push(var);
        }
        match p.targs.first().map(|&t| self.view(t)) {
            Some(View::Var(var)) => vars.push(var),
            _ => {
                for &t in &p.targs {
                    self.unbound_vars(t, &mut vars);
                }
            }
        }
        for var in vars {
            self.inf.watch(var, at);
        }
        Ok(false)
    }

    /// Rejects at use `node` a projection of `pending` whose
    /// inputs are complete but which no assumption or impl header can
    /// normalize: the use's projection is not well formed (the
    /// reference's "unambiguous validated implementation" at a field
    /// initializer `W::<u32>{v: ..}` for `v: T::Out` without `u32: A`
    /// (`missing-implementation`), a call instantiating `T::Out` for a
    /// `T` without the bound's impl (`wrong-trait-argument`), a method
    /// whose argument picks `Shift<u16>` (`wrong-rhs`)). Pending ones
    /// with variables, or with a candidate, wait.
    pub(super) fn reject_unnormalizable(&mut self, pending: &[usize], node: NodeId) -> TResult<()> {
        for &at in pending {
            if self.inf.projections[at].done {
                continue;
            }
            let p = self.inf.projections[at].clone();
            // A method's own result is its trait goal's failure, but for a
            // projected receiver (`wrong-rhs`: `T::Int`).
            let projected = (self.complete(p.targs[0]))
                .is_some_and(|t| matches!(self.cx.out.types.kind(t), TyKind::Projection { .. }));
            if !projected
                && self.is_method_call(node)
                && self.own_result(node.index()) == Some(p.def)
            {
                continue;
            }
            // One over an argument that waits for its own projections,
            // which came after it (`r(a.chain(b))`).
            if p.targs.iter().any(|&t| self.has_vars(t)) {
                for inner in at + 1..self.inf.projections.len() {
                    self.settle_projection(inner as u32, false)?;
                }
            }
            if p.targs.iter().any(|&t| self.has_vars(t)) || self.projection_candidate(&p) {
                continue;
            }
            if let Some(error) = self.unmet_output(&p) {
                return Err(error);
            }
            let message = match self.ast.node(node).kind {
                Kind::Call { .. } => self.unvalidated_result(&p, node),
                Kind::MethodCall(_) | Kind::GenericMethodCall { .. }
                    if self.member_of(&p, node).is_none() =>
                {
                    self.unvalidated_result(&p, node)
                }
                _ => self.unvalidated(&p),
            };
            return Err(self.error(node, message));
        }
        Ok(())
    }

    /// Whether `t` is the variable of a projection still pending, bound
    /// or not: a use that needs its structure (a call, field, receiver
    /// or dereference) cannot proceed (the reference's "requires
    /// normalization": `(p.1)(7)` for `p.1: <W<{integer}> as A>::Out`
    /// under two headers, `ambiguous-concrete-headers`). One that is some
    /// number already has its structure (`(x * x) as f32` for `x:
    /// &{float}`).
    pub(super) fn pending_projection(&mut self, t: T) -> bool {
        !self.is_open_number(t) && self.inf.pending_projection_var(t)
    }

    /// Whether `t` is a number of some type not known yet.
    fn is_open_number(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Var(v) if self.inf.var_kind(v) != VarKind::General)
    }

    /// The index of the pending projection whose own variable `t` is (a
    /// call's `I::Output`, a binding annotated with one), not one merely
    /// unified with it (a `let` copy's or an argument's variable).
    pub(super) fn own_projection(&mut self, t: T) -> Option<u32> {
        if !self.inf.pending_projection_var(t) {
            return None;
        }
        if let Some(at) = self.inf.pending_projection_at(t) {
            return (self.inf.projections[at].var == t).then_some(at as u32);
        }
        self.inf
            .projections
            .iter()
            .position(|p| !p.done && p.var == t)
            .map(|at| at as u32)
    }

    /// Leaves casts whose operand is a number of a type not known yet out
    /// of [`Body::projection_casts`], before numeric defaults.
    pub(super) fn numeric_casts(&mut self) {
        let casts = std::mem::take(&mut self.projection_casts);
        self.projection_casts = (casts.into_iter())
            .filter(|&(_, _, operand)| !self.is_open_number(operand))
            .collect();
    }

    /// Checks the casts of pending projections' own values
    /// ([`Body::own_projection`]) as typing ends: one still pending
    /// requires normalization (rustc's deferred cast check finds its
    /// operand unresolved). The reference checks the body's own casts as
    /// they are typed, so they report before every ambiguous goal; a
    /// closure's as its typing completes, after the ambiguous goals of
    /// closures completed before it and before the later ones' and the
    /// body's (`projection-casts/uncalled`: `|n| read(n) as usize`; a
    /// sibling `|m| read(m)` before it reports its goal). After the
    /// goals' end (`all`), any still pending reports.
    pub(super) fn projection_casts(&mut self, all: bool) -> TResult<()> {
        if self.projection_casts.is_empty() {
            return Ok(());
        }
        let mut first: Option<(u32, NodeId)> = None;
        for at in 0..self.projection_casts.len() {
            let (node, index, var) = self.projection_casts[at];
            let pending = self
                .inf
                .projections
                .get(index as usize)
                .is_some_and(|p| p.var == var && !p.done);
            if !pending {
                continue;
            }
            let end = self.completing_closure(node);
            // The body's own first, then the earliest completed closure's.
            if first.is_none_or(|(e, _)| e != u32::MAX && (end == u32::MAX || end < e)) {
                first = Some((end, node));
            }
        }
        let Some((end, node)) = first else {
            self.projection_casts.clear();
            return Ok(());
        };
        if !all
            && end != u32::MAX
            && let Some((first, _)) = self.first_unresolved()
            && self.completing_closure(first) < end
        {
            return Ok(());
        }
        Err(self.unnormalized(node))
    }

    /// Whether the unresolved projection reported at `node` waits for the
    /// arguments of an opaque type, which the use that gave its value left
    /// open: that use's failure is the error (`wrap(p).read(i)` for `p` no
    /// `Read`, rustc's E0277).
    pub(super) fn waits_for_opaque(&mut self, node: NodeId) -> bool {
        (0..self.inf.projections.len()).any(|at| {
            self.unresolved_projection(at, false) == Some(node)
                && self.open_opaque(self.inf.projections[at].targs[0])
        })
    }

    /// Where projection `at` is reported if its inputs stay unresolved: a
    /// pending one, or a written one its impl settled without fixing them
    /// (`<W<_> as Q<_>>::Out` with `type Out = u8`,
    /// `inferred-parents/erased-unresolved`). The trait goal reports the
    /// rest: a trait item's own result (`x.change()`,
    /// `method-outputs/ambiguous`), unlike one within it
    /// (`Answer<Self::Out, Self::Error>`, `receiver-results/hidden`),
    /// another goal's argument (`FnMut(T::Out)`, `flatten-helper-inputs`),
    /// an impl condition's or opaque bound's equality (`ambiguous-headers`,
    /// `forwarded-equations/hidden-output`) and a use's whose `Self` is
    /// unknown or an opaque type's still open or whose trait has an open
    /// argument.
    /// One settled while its subject stays open counts too if `settled`.
    pub(super) fn unresolved_projection(&mut self, at: usize, settled: bool) -> Option<NodeId> {
        let subject = self.inf.projections[at].targs[0];
        let held = settled && self.open_subject(subject);
        let p = &self.inf.projections[at];
        if p.done && p.node == NONE && !held {
            return None;
        }
        let (equality, item, brought) = (p.equality, p.def, p.brought);
        if p.condition {
            return None;
        }
        let sites = [p.node, p.site, brought];
        let site = match equality {
            true => p.bound,
            false => sites.into_iter().find(|&n| n != NONE)?,
        };
        let targs = p.targs.clone();
        let mut open: Vec<bool> = targs.iter().map(|&t| self.has_vars(t)).collect();
        open[0] |= held;
        if !open.contains(&true) {
            return None;
        }
        if equality
            && (self.opaque_nodes.contains_key(&site)
                || matches!(self.view(targs[0]), View::Var(_))
                || open[1..].contains(&true)
                || self.open_opaque(targs[0]))
        {
            return None;
        }
        let own = !equality && site == brought && self.own_result(site) == Some(item);
        (!own).then(|| NodeId::from_index(site))
    }

    /// The item the path or method call `node` names.
    pub(super) fn used_item(&mut self, node: u32) -> Option<View> {
        let method = self.facts.iter().find_map(|f| match f.1 {
            PFact::Method { callee, .. } if f.0 == node => Some(callee),
            _ => None,
        });
        let path = || self.nodes.iter().rev().find(|n| n.0 == node);
        let callee = method.or_else(|| path().map(|n| n.1))?;
        Some(self.view(callee))
    }

    /// The trait's member the path or method call `node` names.
    pub(super) fn used_member(&mut self, node: u32) -> Option<u32> {
        let View::FnItem(def, ..) = self.used_item(node)? else {
            return None;
        };
        (self.cx.out.traits.member_of.contains_key(&def)).then_some(def)
    }

    /// The associated type that is the result of the trait function the
    /// path or method call `node` names.
    fn own_result(&mut self, node: u32) -> Option<u32> {
        let def = self.used_member(node)?;
        self.member_result(def)
    }

    /// The associated type that is the result of trait member `def`.
    pub(super) fn member_result(&self, def: u32) -> Option<u32> {
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[def as usize]);
        let TyKind::Function { result, .. } = types.kind(sig) else {
            return None;
        };
        match types.kind(result) {
            TyKind::Projection { def, .. } => Some(def),
            _ => None,
        }
    }

    /// The error of a use at `node` that needs a pending projection's
    /// structure: the projection requires normalization, unless its impl
    /// definition is the one under elaboration, which then names itself
    /// (`partial-definition-cycle`: `type Out = W<{<G<u8> as A>::C.0 as
    /// usize}>` for `const C: Self::Out`).
    pub(super) fn unnormalized(&mut self, node: NodeId) -> TypeError {
        match self.open_definition.take() {
            Some(own) => {
                let (file, at, _) = self.cx.item_of(own);
                self.cx.error(file, at, super::elab::CYCLE)
            }
            None => self.error(node, super::solve::NEEDS_NORMALIZATION),
        }
    }

    /// The pending projections pushed in `range` whose variables `ty`
    /// names unbound: a signature's own projections, not those of its
    /// predicates, whose failed goals report first (`assoc-bounds/owner`:
    /// `f::<u8>()` for `T: A<Out: B>`).
    pub(super) fn projections_in(&mut self, range: std::ops::Range<usize>, ty: T) -> Vec<usize> {
        if range.is_empty() {
            return Vec::new();
        }
        let mut vars = Vec::new();
        self.unbound_vars(ty, &mut vars);
        vars.sort_unstable();
        let mut own = Vec::new();
        for at in range {
            if self.inf.projections[at].done {
                continue;
            }
            let var = self.inf.projections[at].var;
            if let View::Var(v) = self.view(var)
                && vars.binary_search(&v).is_ok()
            {
                own.push(at);
            }
        }
        own
    }

    /// Decides the open arguments of trait member `method`'s own trait at
    /// a call from its signature's projections `own` of that trait, before
    /// the call's arguments are checked: a type that holds one (`fn
    /// parse(&mut self, i: I) -> (I, Self::Output)`) needs it, so the one
    /// bound of a parameter or opaque receiver that gives it does (rustc
    /// matches the sole assumption either way). A member whose result is
    /// the projection itself waits for its arguments.
    pub(super) fn needed_inputs(&mut self, method: u32, own: &[usize]) {
        let result = self.member_result(method);
        for &at in own {
            let p = &self.inf.projections[at];
            if p.done || Some(p.def) == result || p.targs.len() < 2 {
                continue;
            }
            let p = p.clone();
            let nt = self.trait_part(&p);
            if !(1..nt).any(|at| self.has_vars(p.targs[at])) {
                continue;
            }
            let Some(subject) = p.targs[0].as_canon().or_else(|| self.complete(p.targs[0])) else {
                // (One whose own arguments are open. What it knows is what
                // the argument meets, not the goal that decided it.)
                if let [bound] = &self.open_opaque_refs(p.targs[0], p.def)[..] {
                    for (&item, &targ) in bound[..nt].iter().zip(&p.targs) {
                        let item = self.inf.resolved_ty(item).map_or(item, T::canon);
                        let _ = self.inf.unify(item, targ, &self.cx.out.types);
                    }
                }
                continue;
            };
            // An opaque type's bound gives it by its equality.
            let (bounds, def) = match self.cx.out.types.kind(subject) {
                TyKind::Opaque { .. } => (self.cx.out.opaque_refs(subject), p.def),
                TyKind::Param { .. } | TyKind::Projection { .. } => (self.env().to_vec(), p.owner),
                _ => continue,
            };
            let mut found: Option<Vec<TyId>> = None;
            let mut several = false;
            for bound in bounds.iter().filter(|b| b.def == def) {
                let items = &self.cx.out.types.list(bound.targs)[..nt];
                if items[0] == subject {
                    several |= found.as_deref().is_some_and(|f| f != items);
                    found = Some(items.to_vec());
                }
            }
            if let Some(items) = found.filter(|_| !several) {
                for (&item, &targ) in items.iter().zip(&p.targs) {
                    let _ = self.inf.unify(T::canon(item), targ, &self.cx.out.types);
                }
            }
        }
    }

    /// Whether an assumption or an impl header of `p`'s trait meets its
    /// application ([`Body::normalize_one`]'s candidates).
    pub(super) fn projection_candidate(&mut self, p: &Projection) -> bool {
        let env = self.env();
        // A family's own arguments follow its trait application's:
        // assumptions of the trait, impls and item bounds meet the trait
        // part, as in [`Body::normalize_one`] (`T::wrap(v)` for `fn
        // wrap<X>(x: X) -> Self::G<X>` under `T: F`).
        let nt = self.trait_part(p);
        let trait_targs = &p.targs[..nt];
        let meets = |this: &mut Self, items: &[TyId]| {
            this.inf.probe();
            let ok = items
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| this.inf.unify(T::canon(x), y, &this.cx.out.types).is_ok());
            this.inf.rollback();
            ok
        };
        for a in env.iter() {
            let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
            let fits = (a.def == p.def && items.len() == p.targs.len() + 1)
                || (a.def == p.owner && items.len() == nt);
            if fits && meets(self, &items) {
                return true;
            }
        }
        let Some(self_ty) = p.targs.first().map(|&t| self.inf.shallow(t)) else {
            return true;
        };
        // The built-in `Pointee` and `DiscriminantKind`.
        if super::pointee::is_pointee(&self.cx.out.traits, p.owner)
            || super::pointee::is_discriminant_kind(&self.cx.out.traits, p.owner)
        {
            return true;
        }
        if self.source_callable_candidate(p, self_ty)
            || self.async_callable_candidate(p, self_ty)
            || self.generated_projection(p.def, p.owner, self_ty).is_some()
        {
            return true;
        }
        // A library operator implementation for a primitive.
        self.inf.probe();
        let library = !matches!(
            self.primitive_op(p.owner, &p.targs[..nt]),
            super::libtraits::PrimOp::NotLibrary
        );
        self.inf.rollback();
        if library {
            return true;
        }
        // An opaque `Self` decides it through its bounds or keeps it
        // rigid ([`Body::normalize_one`]) unless they name the trait over
        // other arguments only ([`Body::opaque_projection_candidate`]).
        if self.opaque_projection_candidate(p, self_ty, nt) == Some(true) {
            return true;
        }
        // So does an object `Self` its own equalities.
        if let Some(c) = self.known_object(self_ty)
            && self
                .object_bounds(c, false)
                .iter()
                .any(|a| a.def == p.def || a.def == p.owner)
        {
            return true;
        }
        if self.pending_object_meets(p.owner, &p.targs[..nt], false) {
            return true;
        }
        let impls: Vec<u32> = match self_ty.as_canon() {
            Some(s) => self
                .cx
                .out
                .traits
                .candidates(&self.cx.out.types, p.owner, s)
                .to_vec(),
            None => self
                .cx
                .out
                .traits
                .by_trait
                .get(&p.owner)
                .cloned()
                .unwrap_or_default(),
        };
        let matched = impls.into_iter().any(|imp| {
            self.inf.probe();
            let mut matched = self.match_impl(imp, trait_targs);
            // An impl's where-clauses validate it: a blanket header whose
            // condition fails is no candidate (`<&C as
            // IntoIterator>::IntoIter` for `C: Iterator` alone,
            // `iteration/shared-reference-reject`: `go(c)` for `fn go<F:
            // P>(f: F) -> F::Out` and `impl<F, T> P for F where F:
            // FnOnce(&u8) -> Res<T, Er>` with `c` returning `Res<(), u8>`
            // fails its output projection, the reference's order,
            // `blanket-callable-projections/conflicting-result`).
            if let Some(vars) = &matched {
                let outcome = self.impl_conditions(imp, vars, 1);
                // A condition on a closed projection (`impl<P> Read for
                // Cursor<P> where P: Pattern<Searcher: Reverse>` for `P =
                // bool`) is judged by its normal form
                // (`written-associated-result/reject-bound`, the
                // reference's projection error).
                if matches!(outcome, Ok(super::solve::Outcome::Failed)) {
                    matched = None;
                }
            }
            self.inf.rollback();
            matched.is_some()
        });
        // A rigid projection `Self` may meet the trait by an item bound.
        matched || {
            self.inf.probe();
            let holds = self.alias_bound_holds(p.owner, trait_targs, 0);
            self.inf.rollback();
            holds.unwrap_or(false)
        }
    }

    /// Whether two of `impls`, candidates for a trait over `targs`, apply
    /// whatever its unknown arguments become: headers without parameters
    /// or conditions that state every known argument (`From<bool> for u32`
    /// and `From<u8> for u32` for `u32: From<_>`). Which one is known once
    /// the unknowns are, so none is matched before: a use of such a trait
    /// asks for each argument, and `From` has a dozen impls for a number.
    ///
    /// One unknown that is two arguments (`u16: Two<T, T>`) tells impls
    /// apart, so its goal is matched. Two unknowns that a value's coercion
    /// to both made one (`two(x, x)`) do not: the types they stand for may
    /// still differ. The semantic view records what it matches.
    pub(super) fn open_between(&mut self, impls: &[u32], targs: &[T]) -> bool {
        if impls.len() < 2 || self.cx.semantics {
            return false;
        }
        let mut known = Short::<TyId, 8>::new(NONE);
        let mut open = false;
        for (at, &argument) in targs.iter().enumerate() {
            let t = self.inf.shallow(argument);
            known.push(match (t.as_canon(), self.view(t)) {
                (Some(ty), _) => ty,
                (None, View::Var(var))
                    if self.inf.var_kind(var) == VarKind::General
                        && !targs[..at].contains(&argument) =>
                {
                    open = true;
                    NONE
                }
                _ => return false,
            });
        }
        if !open {
            return false;
        }
        let states = |cx: &Cx<'_>, imp: u32| {
            let types = &cx.out.types;
            let i = &cx.out.traits.impls[imp as usize];
            let items = types.list(i.tref.targs);
            let same = |(&item, &known): (&TyId, &TyId)| {
                (known == NONE || item == known)
                    && !types.has_params(item)
                    && !types.has_projections(item)
            };
            items.len() == known.len()
                && items.iter().zip(known.iter()).all(same)
                && cx.out.traits.preds_of(i.self_def).is_empty()
                && !cx.callables.contains_key(&i.self_def)
        };
        let mut applying = impls.iter().filter(|&&imp| states(self.cx, imp));
        applying.next().is_some() && applying.next().is_some()
    }

    /// Unifies a genuinely rigid pending GAT projection's open own arguments
    /// (`p.targs[nt..]`) with the canonical rigid projection `p.var` is
    /// already bound to (`nalgebra`'s `<Self as Allocator<R, C>>::Buffer<?T>`
    /// equated to `Self::Buffer<T>`). Never propagates backwards across
    /// trait inputs (`p.targs[..nt]`) or when any associated-type equality
    /// or normalization applies to `p.def`, preventing unsound collapse of
    /// many-to-one associated types.
    fn unify_rigid_projection_args(&mut self, p: &Projection, env: &[TraitRef], nt: usize) {
        if self.inf.probing()
            || nt >= p.targs.len()
            || !p.targs[nt..].iter().any(|&t| self.complete(t).is_none())
        {
            return;
        }
        // Only valid when the trait application itself is already complete
        // and no associated-type equality in `env` can equate `p.def`.
        if env.iter().any(|a| a.def == p.def) {
            return;
        }
        let Some(canon) = self.inf.shallow(p.var).as_canon() else {
            return;
        };
        let TyKind::Projection {
            def,
            owner,
            targs: known,
            ..
        } = self.cx.out.types.kind(canon)
        else {
            return;
        };
        if def != p.def || owner != p.owner {
            return;
        }
        let known: Vec<TyId> = self.cx.out.types.list(known).to_vec();
        if known.len() != p.targs.len() {
            return;
        }
        // Verify that the trait application arguments are already complete
        // and match `known[..nt]` up to regions (same rigid parent), and
        // that `canon` itself is rigid in `env`.
        for (&pt, &kt) in p.targs[..nt].iter().zip(&known[..nt]) {
            let Some(pc) = self.complete(pt) else {
                return;
            };
            if !same_erased(&self.cx.out.types, pc, kt) {
                return;
            }
        }
        if self.cx.normalize_assuming(canon, env) != canon {
            return;
        }
        self.inf.probe();
        let fits = p.targs[nt..]
            .iter()
            .zip(&known[nt..])
            .all(|(&x, &y)| self.inf.unify(x, T::canon(y), &self.cx.out.types).is_ok());
        self.inf.rollback();
        if fits {
            for (&x, &y) in p.targs[nt..].iter().zip(&known[nt..]) {
                if self.inf.unify(x, T::canon(y), &self.cx.out.types).is_err() {
                    break;
                }
            }
        }
    }

    /// The type projection `p` normalizes to now, if its `Self` decides
    /// it.
    pub(super) fn normalize_one(&mut self, p: &Projection) -> Option<T> {
        // Only the settlement that asked reads it ([`Body::settle_projection`]).
        self.ambiguous_equality = false;
        if self.equality_overflow {
            return None;
        }
        let self_ty = self.interned_opaque(*p.targs.first()?);
        // As in [`Body::select_active`], a literal's variable selects
        // among the impls it can be: a sole one gives the definition.
        if let View::Var(var) = self.view(self_ty)
            && self.inf.var_kind(var) == super::infer::VarKind::General
        {
            return None;
        }
        // An early evaluation's projection makes its trait's impls for
        // its `Self` head ready (`definition-readiness/v2-different-
        // selected-results`: `<u8 as A>::Out` does not elaborate `impl A
        // for u16`'s definition).
        let declared = (
            self.cx.ready.declared_log.len(),
            self.cx.ready.elaborated_log.len(),
        );
        if !self.cx.ready.indexed && self.cx.anon.depth > 0 {
            let head = self_ty
                .as_canon()
                .and_then(|t| super::traits::head_key(&self.cx.out.types, t));
            self.cx.ready.lazy_definitions = self.sem.const_site && !self.inf.probing();
            if self.cx.ready_trait_for(p.owner, head).is_err() {
                return None;
            }
        }
        let env = self.env();
        // A family's own arguments follow its trait application's: impls
        // and assumptions of the trait meet the trait part.
        let nt = self.trait_part(p);
        let trait_targs = &p.targs[..nt];
        if self.awaits_assumption(&env, p.owner, trait_targs) {
            return None;
        }
        // An assumed equality over these arguments gives its value, unless
        // another gives a different one ([`Cx::conflicting_equality`]).
        for (at, a) in env.iter().enumerate().filter(|(_, a)| a.def == p.def) {
            let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
            if items.len() != p.targs.len() + 1 {
                continue;
            }
            self.inf.probe();
            let ok = items
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
            self.inf.rollback();
            if ok {
                if !self.inf.probing() && self.cx.conflicting_equality(&env, at) {
                    self.ambiguous_equality = true;
                    return None;
                }
                // A quantified equality's own regions are the goal's
                // (`for<'a> T: A<'a, Out = &'a u8>` gives `<T as
                // A<'x>>::Out` the value `&'x u8`, a fn pointer's bound
                // region included).
                if !self.cx.semantics && super::quantified::ref_has_local(&self.cx.out.types, a) {
                    let goal: Vec<TyId> = items
                        .iter()
                        .zip(&p.targs)
                        .map(|(&x, &y)| self.inf.resolved_ty(y).unwrap_or(x))
                        .collect();
                    let regions: Vec<Region> = self
                        .cx
                        .out
                        .types
                        .list(p.args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let a = self.cx.instantiate_quantified(*a, &goal, &regions);
                    let value = self.cx.out.types.list(a.targs)[p.targs.len()];
                    // As below (`type CallOnceFuture: Future<Output =
                    // Self::Output>` under `F: AsyncFnOnce(&u8) -> u8`).
                    if self.cx.out.types.has_projections(value) {
                        return Some(T::canon(self.cx.normalize_assuming(value, &env)));
                    }
                    return Some(T::canon(value));
                }
                // A value naming another projection the assumptions decide
                // is theirs (an item bound's `IntoIter: Iterator<Item =
                // Self::Item>` under `I: IntoIterator<Item = u8>`,
                // `iteration/generic-into-iterator`).
                let value = items[p.targs.len()];
                return Some(T::canon(self.cx.normalize_assuming(value, &env)));
            }
        }
        // A library operator trait's `Output` for a primitive `Self` is
        // the library implementation's.
        match self.primitive_op(p.owner, &p.targs) {
            super::libtraits::PrimOp::Holds(output) => return Some(T::canon(output)),
            super::libtraits::PrimOp::Wait => return None,
            super::libtraits::PrimOp::NotLibrary => {}
        }
        if let Some(item) = self.range_item(p.def, self_ty) {
            return Some(item);
        }
        if super::pointee::is_pointee(&self.cx.out.traits, p.owner) {
            return self.pointee_projection(p, self_ty);
        }
        if super::pointee::is_discriminant_kind(&self.cx.out.traits, p.owner) {
            return self.discriminant_projection(p, self_ty);
        }
        if let Some(output) = self.source_callable_output(p, self_ty) {
            return Some(output);
        }
        // A generated body's.
        if let Some(value) = self.generated_projection(p.def, p.owner, self_ty) {
            return Some(value);
        }
        if let Some(value) = self.async_callable_projection(p, self_ty) {
            return Some(value);
        }
        // An opaque `Self` normalizes through its published equalities,
        // else stays rigid when its bounds name the trait; another
        // trait's projection is an impl's (rustc's impl candidates for an
        // opaque: `<impl Iterator as IntoIterator>::IntoIter` through
        // `impl<I: Iterator> IntoIterator for I`, a `for` loop over an
        // opaque). So is one of arguments its bounds do not meet
        // (`receiver-results/explicit`: `Tag<u16>` of an `impl Tag<u8>`
        // through `impl<H> Tag<u16> for H`), or no projection of it
        // (`forwarded-equations/wrong-input`).
        if let Some(c) = self_ty.as_canon()
            && matches!(self.cx.out.types.kind(c), TyKind::Opaque { .. })
            && let Some(normal) = self.opaque_self_normal(p, c, nt)
        {
            return normal;
        }
        if let Some(value) = self.open_opaque_value(p) {
            return Some(value);
        }
        // An object `Self` normalizes through the equalities it writes or
        // its supertraits fix.
        if let Some(c) = self.known_object(self_ty)
            && let Some(normal) = self.object_self_normal(p, c)
        {
            return normal;
        }
        if let Some(value) = self.pending_object_value((p.def, p.owner), &p.targs) {
            return Some(value);
        }
        // An assumption of the trait meets a rigid application (rustc prefers
        // a unique param-env WhereClause over impl candidates, binding open
        // trait arguments such as `nalgebra`'s `Allocator<?D, U1>` to `D`).
        if let Some(normal) = self.assumed_projection_normal(p, &env, trait_targs, nt) {
            return normal;
        }
        // So do an application's item bounds no assumption states, their
        // equalities first ([`super::itembounds`]).
        if let Some(c) = self_ty.as_canon()
            && matches!(self.cx.out.types.kind(c), TyKind::Projection { .. })
            && let Some(normal) = self.application_self_normal(p, c, nt)
        {
            return normal.map(|t| T::canon(self.cx.normalize_assuming(t, &env)));
        }
        // A local `Self` structure narrows them by its heads too
        // (`<G7<_> as A>::C`).
        let impls = self.goal_candidates(p.owner, Some(self_ty));
        if self.open_between(&impls, trait_targs) {
            return None;
        }
        let mut viable: Vec<u32> = Vec::new();
        for imp in impls {
            self.inf.probe();
            let matched = self.match_impl(imp, trait_targs).is_some();
            self.inf.rollback();
            if matched {
                viable.push(imp);
            }
        }
        // Several headers: the unique impl whose where-clauses may hold
        // (`rigid-candidate-headers`). A sole header whose decided
        // where-clauses fail is no candidate either: the projection stays
        // pending (`unsatisfied-conditional-header`: `impl<T: B> A<T> for
        // W<u8>` for `<W<_> as A<C>>::Out`); undecided ones remain its
        // parent requirements (`inferred-parents/missing-trait-parent`).
        //
        // Only several headers are winnowed by where-clauses their unknowns
        // cannot meet ([`Body::where_refuted`]; rustc evaluates candidates
        // only to choose among several): a sole header is selected, and its
        // failing where-clauses are its parent requirements (`FilterMap<u8,
        // C>: Source<Item = i64>` for `impl<B, I: Source, F: FnMut(I::Item)
        // -> Option<B>>`).
        let several = viable.len() > 1;
        viable.retain(|&imp| self.impl_may_apply(imp, trait_targs, several));
        // Among several, an impl whose sized parameter would take an
        // unsized tail does not apply (`tail-overlap`: `<str as K>::O`
        // beside `impl<T> K for T`), as [`Typed::pick_candidate`].
        if viable.len() > 1 {
            viable.retain(|&imp| self.impl_sized_may_apply(imp, trait_targs));
        }
        // One another specializes does not apply; an omitted definition
        // is the nearest defining ancestor's ([`super::specialize`]).
        self.cx.out.traits.drop_specialized(&mut viable, |&i| i);
        if viable.len() > 1 {
            return None;
        }
        if let [leaf] = viable[..]
            && self.cx.out.traits.spec_parent.contains_key(&leaf)
            && !self
                .cx
                .out
                .traits
                .defines(leaf, p.def, super::specialize::Item::Assoc)
            && let Some(anc) =
                self.cx
                    .out
                    .traits
                    .defining_ancestor(leaf, p.def, super::specialize::Item::Assoc)
        {
            viable[0] = anc;
        }
        // No impl: a rigid projection `Self` meeting the trait by an item
        // bound keeps the application rigid, as an assumption does
        // ([`Body::alias_bound_holds`]).
        if viable.is_empty()
            && self_ty
                .as_canon()
                .is_some_and(|s| matches!(self.cx.out.types.kind(s), TyKind::Projection { .. }))
        {
            let mut items = Vec::with_capacity(p.targs.len());
            for &t in &p.targs {
                items.push(self.complete(t)?);
            }
            self.inf.probe();
            let holds = self
                .alias_bound_holds(p.owner, trait_targs, 0)
                .unwrap_or(false);
            self.inf.rollback();
            if !holds {
                return None;
            }
            let targs = self.cx.out.types.intern_list(&items);
            return Some(T::canon(self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            })));
        }
        let imp = *viable.first()?;
        let opened = self.open_header_regions(p, imp, declared.0);
        let mut vars = self.match_impl_under(imp, trait_targs, opened.as_deref())?;
        // The definition's own parameters follow the impl's.
        vars.extend_from_slice(&p.targs[nt..]);
        if opened.is_some() {
            match p.binder > 0 {
                true => self.sem.matched_regions = opened,
                false => self.sem.proof_regions = opened,
            }
        }
        let normal = self.normalize_selected(p, imp, vars, declared);
        // Regions no proof took stay unused (a later proof makes its own).
        self.sem.proof_regions = None;
        self.sem.matched_regions = None;
        normal
    }

    /// Normalizes projection `p` (trait part `nt` long) when a `ParamEnv`
    /// assumption in `env` matches `p.owner` over `trait_targs`. Returns
    /// `Some(Some(t))` when settled, `Some(None)` when the assumption claims
    /// the projection but it must stay pending, and `None` when no assumption
    /// matches.
    fn assumed_projection_normal(
        &mut self,
        p: &Projection,
        env: &[TraitRef],
        trait_targs: &[T],
        nt: usize,
    ) -> Option<Option<T>> {
        let matched = self.env_matches(env, p.owner, trait_targs);
        let &at = matched.first()?;
        let same = matched.iter().all(|&i| {
            let types = &self.cx.out.types;
            let (x, y) = (types.list(env[i].targs), types.list(env[at].targs));
            x.len() == y.len() && x.iter().zip(y).all(|(&l, &r)| same_erased(types, l, r))
        });
        if !same || self.awaits_pending_projection_arg(env[at].targs, trait_targs) {
            return Some(None);
        }
        if !self.inf.probing() && trait_targs.iter().any(|&t| self.has_vars(t)) {
            let owns_goal = self.goals.iter().any(|g| {
                g.def == p.owner
                    && g.targs.len() == trait_targs.len()
                    && g.targs
                        .iter()
                        .zip(trait_targs)
                        .all(|(&a, &b)| self.inf.shallow(a) == self.inf.shallow(b))
            }) || self.pinned.iter().any(|(_, targs, assume)| {
                env[*assume as usize].def == p.owner
                    && targs.len() == trait_targs.len()
                    && targs
                        .iter()
                        .zip(trait_targs)
                        .all(|(&a, &b)| self.inf.shallow(a) == self.inf.shallow(b))
            });
            if owns_goal {
                return Some(None);
            }
            let ok =
                match self.aliases.is_empty() {
                    true => self.unify_list(env[at].targs, trait_targs),
                    false => {
                        let aliased = self.aliased_env();
                        aliased[at].1.iter().zip(trait_targs).all(|(&a, &b)| {
                            self.inf.unify(T::canon(a), b, &self.cx.out.types).is_ok()
                        })
                    }
                };
            if !ok {
                return Some(None);
            }
        }
        self.unify_rigid_projection_args(p, env, nt);
        let mut items = Vec::with_capacity(p.targs.len());
        for &t in &p.targs {
            let Some(c) = self.complete(t) else {
                return Some(None);
            };
            items.push(c);
        }
        if self.cx.semantics && !self.cx.out.traits.quantified_refs.is_empty() {
            self.quantified_site_rows(p, env[at]);
        }
        let targs = self.cx.out.types.intern_list(&items);
        let ty = self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        });
        Some(Some(T::canon(self.cx.normalize_assuming(ty, env))))
    }

    /// The normal form of projection `p` (trait part `nt` long) whose
    /// `Self` is opaque `c`: the value of a published equality that meets
    /// `p`'s arguments, else the rigid projection when one of its bounds
    /// of the trait does. `None` when they decide nothing.
    fn opaque_self_normal(&mut self, p: &Projection, c: TyId, nt: usize) -> Option<Option<T>> {
        let refs = self.cx.out.opaque_refs(c);
        let given = self.deciding_bound(p, &refs, nt)?;
        // The semantic view interns the projection before the value
        // its bounds give (`return-regions/receiver-item`: `<opaque<'3>
        // as Get>::Item`, then `&'3 u8`).
        if self.cx.semantics {
            self.opaque_projection(p);
        }
        Some(match given {
            Some(k) => self.opaque_equality_value(p, c, &refs, k),
            None => self.rigid_projection(p),
        })
    }

    /// [`Body::opaque_self_normal`] of a projection `c` whose item bounds
    /// no scope assumes.
    fn application_self_normal(
        &mut self,
        p: &Projection,
        c: TyId,
        nt: usize,
    ) -> Option<Option<TyId>> {
        let refs = self.cx.out.application_bounds(c);
        let normal = match self.deciding_bound(p, &refs, nt)? {
            Some(k) => self.cx.out.types.list(refs[k].targs).last().copied(),
            None => self.rigid_projection(p).and_then(T::as_canon),
        };
        Some(normal)
    }

    /// Whether application `targs` of trait `owner` is open and may be more
    /// than one that `env` assumes (`Option<_>: Tr` under `Option<A>: Tr,
    /// Option<B>: Tr`), whose values differ: which one is known once the
    /// rest of the body decides its arguments.
    fn awaits_assumption(&mut self, env: &[TraitRef], owner: u32, targs: &[T]) -> bool {
        let mut assumed = env.iter().filter(|a| a.def == owner);
        if assumed.next().is_none()
            || assumed.next().is_none()
            || targs.iter().all(|&t| self.inf.resolved_ty(t).is_some())
        {
            return false;
        }
        let mut first: Option<Vec<TyId>> = None;
        for a in env.iter().filter(|a| a.def == owner) {
            if self.cx.out.types.list(a.targs).len() != targs.len()
                || !self.meets_prefix(a.targs, targs)
            {
                continue;
            }
            let types = &mut self.cx.out.types;
            let items = types.list(a.targs).to_vec();
            let items: Vec<TyId> = items.iter().map(|&t| types.erase_regions(t)).collect();
            match &first {
                Some(other) if *other != items => return true,
                _ => first = Some(items),
            }
        }
        false
    }

    /// Which of the bounds `refs` of a `Self` type is an equality that
    /// gives projection `p` its value, `Some(None)` when one only
    /// implements its trait (the trait part of its arguments `nt` long);
    /// `None` when they decide nothing.
    fn deciding_bound(
        &mut self,
        p: &Projection,
        refs: &[TraitRef],
        nt: usize,
    ) -> Option<Option<usize>> {
        if !refs.iter().any(|r| r.def == p.owner) {
            return None;
        }
        for (k, r) in refs.iter().enumerate() {
            if r.def == p.def
                && self.cx.out.types.list(r.targs).len() == p.targs.len() + 1
                && self.meets_prefix(r.targs, &p.targs)
            {
                return Some(Some(k));
            }
        }
        let bound = |this: &mut Self, r: &TraitRef| {
            r.def == p.owner
                && this.cx.out.types.list(r.targs).len() == nt
                && this.meets_prefix(r.targs, &p.targs[..nt])
        };
        refs.iter().any(|r| bound(self, r)).then_some(None)
    }

    /// Whether the leading types of `items` unify with `goal`.
    fn meets_prefix(&mut self, items: super::ty::List, goal: &[T]) -> bool {
        self.inf.probe();
        let ok = goal.iter().enumerate().all(|(at, &y)| {
            let x = self.cx.out.types.list(items)[at];
            self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok()
        });
        self.inf.rollback();
        ok
    }

    /// The value equality `k` of opaque `c`'s bounds `refs` gives
    /// projection `p`.
    fn opaque_equality_value(
        &mut self,
        p: &Projection,
        c: TyId,
        refs: &[TraitRef],
        k: usize,
    ) -> Option<T> {
        if let Some(t) = self.quantified_opaque_value(p, c, refs, k) {
            return Some(t);
        }
        let items: Vec<TyId> = self.cx.out.types.list(refs[k].targs).to_vec();
        let (&value, inputs) = items.split_last()?;
        self.opaque_goal_regions(inputs);
        // A value naming a projection of the owner's arguments (`impl
        // Iterator<Item = (usize, I::Item)>`) is what they make of it.
        if !self.cx.out.types.has_projections(value) {
            return Some(T::canon(value));
        }
        // Inference selects it as it does a wrapper's: a normal form is
        // erased, and a function item's result `'static` (`drive(relay(
        // read)).run(i)`, `item-callback-input/opaque-first`).
        if !self.cx.semantics {
            let types = &mut self.cx.out.types;
            return Some(self.inf.instantiate(types, value, &[]));
        }
        let env = self.env();
        let value = self.cx.normalize_assuming(value, &env);
        let types = &mut self.cx.out.types;
        // One of a closure or generated body this body is typing is its
        // pending signature's (`id(async { "a" })` for `async fn id<A:
        // Future>(a: A) -> A::Output`).
        Some(
            match types.has_projections(value) && projects_unstated(types, value) {
                true => self.inf.instantiate(types, value, &[]),
                false => T::canon(value),
            },
        )
    }

    /// Projection `p` itself, once its arguments are known.
    fn rigid_projection(&mut self, p: &Projection) -> Option<T> {
        let mut items = Vec::with_capacity(p.targs.len());
        for &t in &p.targs {
            items.push(self.complete(t)?);
        }
        let targs = self.cx.out.types.intern_list(&items);
        let ty = self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        });
        Some(T::canon(ty))
    }

    /// The normal form of projection `p` whose `Self` is object `c`: the
    /// value of the equality it writes or its supertraits fix that meets
    /// `p`'s arguments; `Some(None)` while two applications of a
    /// supertrait are not told apart; `None` when no equality meets.
    fn object_self_normal(&mut self, p: &Projection, c: TyId) -> Option<Option<T>> {
        // A quantified object's binder is instantiated by the
        // projection's lifetimes (`quantified-result-escape`: `<dyn
        // for<'b> T<'b, A = &'b u8> as T<'1>>::A` is `&'1 u8`) and its
        // known type arguments, as the typed normalizer's: the binder's
        // regions follow the goal's inputs, not `'static`.
        let quantified = self.cx.out.types.dyn_quantifies(c);
        let refs = self.object_bounds(c, quantified);
        let mut hit: Option<&TraitRef> = None;
        for a in refs.iter().filter(|a| a.def == p.def) {
            let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
            if items.len() != p.targs.len() + 1 {
                continue;
            }
            self.inf.probe();
            let ok = items
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
            self.inf.rollback();
            if !ok {
                continue;
            }
            // Applications of a supertrait applied twice that the
            // projection's arguments do not tell apart yet wait.
            if let Some(h) = hit {
                let types = &self.cx.out.types;
                let (x, y) = (types.list(h.targs), types.list(a.targs));
                if !x.iter().zip(y).all(|(&l, &r)| same_erased(types, l, r)) {
                    return Some(None);
                }
                continue;
            }
            hit = Some(a);
        }
        if let Some(a) = hit {
            if quantified && super::quantified::ref_has_local(&self.cx.out.types, a) {
                let a = *a;
                let goal: Vec<TyId> = p
                    .targs
                    .iter()
                    .map(|&t| self.complete(t))
                    .collect::<Option<_>>()
                    .unwrap_or_default();
                let regions: Vec<Region> = self
                    .cx
                    .out
                    .types
                    .list(p.args)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect();
                let inst =
                    super::quantified::instantiate_in(&mut self.cx.out.types, a, &goal, &regions);
                let value = *self
                    .cx
                    .out
                    .types
                    .list(inst.targs)
                    .last()
                    .expect("an equality's value");
                return Some(Some(T::canon(value)));
            }
            return Some(Some(T::canon(
                self.cx.out.types.list(a.targs)[p.targs.len()],
            )));
        }
        None
    }

    /// The semantic view's regions for impl `imp`'s lifetimes when the
    /// projection `p` a path proof settles still has open arguments the
    /// impl's header decides: a fresh region per lifetime at the proof
    /// site, `quantified-proof` when the proof will be quantified (its
    /// header declared since `declared`, or its definition elaborated
    /// on demand), else `inference`; the header meets the goal under
    /// them (the reference: `<G<_> as A>::C` for `impl<'a> A for G<&'a
    /// u8>` makes `G<&'1 u8>`, not the impl's `'a`).
    fn open_header_regions(
        &mut self,
        p: &Projection,
        imp: u32,
        declared: usize,
    ) -> Option<Vec<Region>> {
        let site = self.sem.proof_site?;
        // An annotation's quantified proof under a fn pointer's binder
        // matches a header naming the impl's lifetimes under its own
        // regions too, before the proof's (`m11`: `W<&'2 u8>`, then
        // `W<&'3 u8>` for `fn(<W<_> as A<'b>>::Out)`).
        let pointer = p.binder > 0 && self.sem.annotation_site.is_some();
        if !self.cx.semantics
            || self.inf.probing()
            || p.use_at != NONE
            || p.goal_at != NONE
            || ((p.binder > 0 || self.sem.annotation_site.is_some()) && !pointer)
        {
            return None;
        }
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let count = self.cx.impl_lifetime_count(self_def);
        if count == 0 || p.targs.iter().all(|&t| self.complete(t).is_some()) {
            return None;
        }
        if pointer {
            let tref = self.cx.out.traits.impls[imp as usize].tref;
            if !self
                .cx
                .out
                .types
                .list(tref.targs)
                .iter()
                .any(|&t| self.cx.out.types.has_regions(t))
            {
                return None;
            }
            return Some(
                (0..count)
                    .map(|_| self.fresh_region(site, "quantified-proof"))
                    .collect(),
            );
        }
        let own = self.cx.out.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == p.def)?
            .1;
        let quantified = self.sem.const_site
            && (!self.cx.out.traits.assoc_ty.contains_key(&own)
                || self.cx.ready.declared_log[declared..].contains(&self_def));
        let origin = if quantified {
            "quantified-proof"
        } else {
            "inference"
        };
        Some(
            (0..count)
                .map(|_| self.fresh_region(site, origin))
                .collect(),
        )
    }

    /// [`Body::normalize_one`] through the unique impl `imp` its header
    /// matched (arguments `vars`).
    pub(super) fn normalize_selected(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: Vec<T>,
        declared: (usize, usize),
    ) -> Option<T> {
        // An annotation's keyed site proof keys it itself, after the
        // goal under its opened regions ([`Body::site_proof_at`]).
        let keyed = self.sem.annotation_site.is_some()
            && self.sem.proof_site.is_some()
            && p.use_at == NONE
            && p.goal_at == NONE
            && p.binder == 0;
        if !keyed {
            self.selection_key(imp, &p.targs, p.binder);
        }
        self.bind_impl_equalities(imp, &vars, (p.depth, p.bound));
        let own = self.cx.out.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == p.def)?
            .1;
        // A mapped definition an early evaluation reaches first
        // elaborates now; its error is the impl check's.
        if !self.cx.out.traits.assoc_ty.contains_key(&own) {
            // A trait constant's type proof interns its impl's header
            // first ([`Body::const_proof_header`]).
            if !self.cx.ready.definitions_open.contains_key(&own) {
                self.const_proof_header(p, imp, &vars);
            }
            if self.cx.ready.definitions_open.contains_key(&own) {
                // The definition under elaboration reaches itself
                // ([`Body::unnormalized`]).
                if !self.inf.probing() {
                    self.open_definition = Some(own);
                }
                return None;
            }
            self.cx.impl_assoc_def(own).ok()?;
            self.cx.finish_lazy_impl(imp).ok()?;
        }
        let template = *self.cx.out.traits.assoc_ty.get(&own)?;
        if let Some(t) = self.goal_proof(p, imp, &vars, template) {
            self.projection_pick = Some((imp, vars));
            return Some(t);
        }
        if let Some(t) = self.quantified_proof(p, imp, &vars, template) {
            if !self.use_header_contracts(p, imp, &vars, template, t) {
                self.member_where_again(p, imp, &vars, template);
            }
            self.projection_pick = Some((imp, vars));
            return Some(t);
        }
        // A trait constant's type's proof that elaborated its impl's
        // definition or declared its header is quantified, as a goal's is
        // ([`Body::const_use_proofs`]).
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let quantified = self.sem.const_site
            && (self.cx.ready.elaborated_log[declared.1..].contains(&own)
                || self.cx.ready.declared_log[declared.0..].contains(&self_def));
        if let Some(t) = self
            .site_proof(p, imp, &vars, template, quantified)
            .or_else(|| self.mapped_proof(p, imp, &vars, template))
        {
            self.projection_pick = Some((imp, vars));
            return Some(t);
        }
        if self.sem.site_only {
            // A storage normalization through an impl without lifetimes
            // is its definition.
            let self_def = self.cx.out.traits.impls[imp as usize].self_def;
            if self.cx.impl_lifetime_count(self_def) > 0 {
                return None;
            }
            let t = self
                .inf
                .instantiate(&mut self.cx.out.types, template, &vars);
            self.projection_pick = Some((imp, vars));
            return Some(t);
        }
        // Lowir keeps the goal's regions in the definition, as rustc's
        // normalization does: an erased `'static` would pin a later use's
        // instantiation (`id(s.out())`, `s.out().n()`) while the region
        // check reads the call's signature normalized at the use.
        let template = match self.cx.semantics {
            false => match self.goal_regions(p, imp) {
                Some(regions) => self.cx.out.types.subst(
                    template,
                    Subst {
                        regions: Some(&regions),
                        types: &[],
                    },
                ),
                None => self.cx.out.types.erase_regions(template),
            },
            true => {
                self.equality_family_rows(p);
                self.family_regions(p, imp, template, &vars)
            }
        };
        // The semantic view interns a closed selection's instantiated
        // definition before normalizing the projections it names, as a
        // canonical normalization does (`generic-callable-late`: `fn() ->
        // <u8 as P>::Out` for `<S as A<u8>>::Out`, then `fn() -> V`).
        if self.cx.semantics && !self.inf.probing() && self.cx.out.types.has_projections(template) {
            let closed: Option<Vec<TyId>> = vars.iter().map(|&v| self.complete(v)).collect();
            if let Some(closed) = closed {
                self.cx.out.types.subst(
                    template,
                    Subst {
                        regions: None,
                        types: &closed,
                    },
                );
            }
        }
        let t = self
            .inf
            .instantiate(&mut self.cx.out.types, template, &vars);
        self.projection_pick = Some((imp, vars));
        Some(t)
    }

    /// The number of projection `p`'s type arguments that are its trait
    /// application's (a family's own follow them).
    pub(super) fn trait_part(&self, p: &Projection) -> usize {
        let (_, own) = self.cx.out.types.family_counts(p.def);
        p.targs.len().saturating_sub(own)
    }

    /// Pushes impl `imp`'s where-clauses under `vars` as goals at written
    /// projection `node`, failing as parent requirements, and records its
    /// built-in bounds for the end of inference.
    pub(super) fn parent_requirements(&mut self, node: NodeId, imp: u32, vars: Vec<T>) {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        if !preds.is_empty() {
            self.parent_nodes.insert(node.index(), ());
            self.push_goals_as(node, &preds, &vars, false, None);
        }
        self.parent_picks.push((node, imp, vars));
    }

    /// Whether impl `imp`'s where-clauses may hold for an application to
    /// `targs` (unknown arguments may, unless `refute` and a where-clause
    /// no header meets whatever they become: [`Body::where_refuted`]).
    pub(super) fn impl_may_apply(&mut self, imp: u32, targs: &[T], refute: bool) -> bool {
        self.inf.probe();
        let vars = self.match_impl(imp, targs);
        let args: Option<Vec<TyId>> = vars
            .as_ref()
            .and_then(|vars| vars.iter().map(|&v| self.complete(v)).collect());
        let refuted =
            refute && args.is_none() && vars.is_some_and(|vars| self.where_refuted(imp, &vars, 0));
        self.inf.rollback();
        if refuted {
            return false;
        }
        let env = self.env();
        // (What its where-clauses name is listed as they become goals, or
        // after the definition an annotation takes from it.)
        let mark = self.cx.out.types.listing_mark();
        let may = args.is_none_or(|args| self.cx.out.where_may_hold_under(imp, &args, &env));
        if self.cx.semantics {
            self.cx.out.types.unlist(mark);
            self.cx.checked_impl(imp, mark.0);
        }
        may
    }

    /// Whether a where-clause of impl `imp`, matched with `vars` some of
    /// which are still unknown, has a structural `Self` (a known head)
    /// that no assumption and no impl header of its trait may meet: the
    /// impl does not apply whatever the unknowns become, as rustc's nested
    /// obligation without candidates rejects it (core's `impl<T> Default
    /// for Iter<'_, T>`'s `(&[]).into_iter()`: `&[_; 0]: Iterator` has no
    /// impl, so the blanket `impl<I: Iterator> IntoIterator for I` gives
    /// way to `impl IntoIterator for &[T; N]`). Auto and library traits
    /// and the language traits with builtin rules no header states (all
    /// but `iterator`, `index`, `index_mut`, `Try`, `deref`, `deref_mut`,
    /// and the call traits of a source core, whose built-in callables no
    /// structural `Self` is) are never refuted here. A candidate header
    /// meets the goal unless its own where-clauses are refuted, to
    /// [`REFUTE_DEPTH`] levels (`&mut [_; 0]: Iterator` meets `impl<I:
    /// Iterator + ?Sized> Iterator for &mut I` only if `[_; 0]: Iterator`
    /// may hold, core's `IterMut`). A callable bound no known subject
    /// meets refutes too (`opaque-callback-results/single`: `<Optional<F>
    /// as Parser<I>>::Output` beside `impl<I, O, F: FnMut(I) -> O>
    /// Parser<I> for F`).
    fn where_refuted(&mut self, imp: u32, vars: &[T], depth: u32) -> bool {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        if self.cx.callables.contains_key(&self_def)
            && matches!(
                self.impl_callable_conditions(imp, vars),
                Ok(super::solve::Outcome::Failed)
            )
        {
            return true;
        }
        let preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        for p in preds {
            let traits = &self.cx.out.traits;
            use super::traits::Lang;
            let lang = traits.lang_of(p.def);
            let copy_clone = matches!(lang, Some(Lang::Copy | Lang::Clone | Lang::TrivialClone));
            let is_sized = lang == Some(Lang::Sized);
            let builtin = lang.is_some_and(|l| {
                l.callable_kind().is_none()
                    && !matches!(
                        l,
                        Lang::Iterator
                            | Lang::Index
                            | Lang::IndexMut
                            | Lang::Try
                            | Lang::Deref
                            | Lang::DerefMut
                            | Lang::Sized
                            | Lang::Copy
                            | Lang::Clone
                            | Lang::TrivialClone
                    )
            });
            if traits.is_equality(p.def)
                || builtin
                || traits.is_auto(p.def)
                || self.cx.out.library_traits.contains_key(&p.def)
            {
                continue;
            }
            let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            let goal: Vec<T> = items
                .into_iter()
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            let Some(&first) = goal.first() else {
                continue;
            };
            if is_sized {
                if self.unsized_tail(first) {
                    let env = self.env();
                    let assumed = env.iter().any(|a| {
                        a.def == p.def
                            && self.cx.out.types.list(a.targs).len() == goal.len()
                            && self.unify_list_probe(a.targs, &goal)
                    });
                    if !assumed {
                        return true;
                    }
                }
                continue;
            }
            // For Copy/Clone/TrivialClone, tuples, arrays, closures, and
            // functions may hold via built-in rules without a written impl
            // header; only refute ADTs, slices, and mutable references by
            // header absence (`image`'s `[?B]: Clone`, `openssl`'s
            // `KeyRef<?T>: Clone` against blanket `impl<T: Clone> ToOwned`).
            if copy_clone
                && !matches!(
                    self.view(first),
                    View::Adt(..) | View::Slice(_) | View::Reference(true, ..)
                )
            {
                continue;
            }
            let structural = matches!(
                self.view(first),
                View::Prim
                    | View::Tuple(_)
                    | View::Array(..)
                    | View::ArrayN(..)
                    | View::Slice(_)
                    | View::Pointer(..)
                    | View::Reference(..)
                    | View::Adt(..)
            );
            if !structural {
                continue;
            }
            let env = self.env();
            let assumed = env.iter().any(|a| {
                a.def == p.def
                    && self.cx.out.types.list(a.targs).len() == goal.len()
                    && self.unify_list_probe(a.targs, &goal)
            });
            if assumed {
                continue;
            }
            let candidates = self.goal_candidates(p.def, Some(first));
            let met = candidates.into_iter().any(|c| {
                self.inf.probe();
                let ok = match self.match_impl(c, &goal) {
                    Some(inner) => {
                        depth + 1 >= REFUTE_DEPTH || !self.where_refuted(c, &inner, depth + 1)
                    }
                    None => false,
                };
                self.inf.rollback();
                ok
            });
            if !met {
                return true;
            }
        }
        false
    }

    /// Probes whether canonical list `list` unifies element-wise with `goal`.
    fn unify_list_probe(&mut self, list: super::ty::List, goal: &[T]) -> bool {
        let items: Vec<TyId> = self.cx.out.types.list(list).to_vec();
        self.inf.probe();
        let ok = items
            .iter()
            .zip(goal)
            .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
        self.inf.rollback();
        ok
    }

    /// Whether impl `imp`'s sized type parameters take, for an
    /// application to `targs`, no argument whose completed storage tail or
    /// open structural tail (`[?B]`, `dyn ...`) is definitely unsized.
    fn impl_sized_may_apply(&mut self, imp: u32, targs: &[T]) -> bool {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        self.inf.probe();
        let matched = self.match_impl(imp, targs);
        let closed: Option<Vec<TyId>> = matched
            .as_ref()
            .and_then(|vars| vars.iter().map(|&v| self.complete(v)).collect());
        let open_ok = if closed.is_some() {
            true
        } else if let Some(vars) = matched {
            let params: Vec<(u32, bool)> = self
                .cx
                .params_of(self_def)
                .iter()
                .map(|p| (p.def, p.is_const()))
                .collect();
            params.into_iter().zip(vars).all(|((pdef, is_const), v)| {
                if is_const
                    || !super::tails::sized_param(&self.cx.out.types, &self.cx.out.records, pdef)
                {
                    return true;
                }
                match self.complete(v) {
                    Some(ty) => !self.cx.tail_unsized(ty),
                    None => !self.unsized_tail(v),
                }
            })
        } else {
            false
        };
        self.inf.rollback();
        match closed {
            Some(args) => self.cx.sized_args_hold(self_def, &args),
            None => open_ok,
        }
    }

    /// The semantic view's selection key of a projection's application
    /// `targs` (under `binder` fn pointers) normalized through impl `imp`
    /// without lifetimes: its known types with their regions erased,
    /// interned before the definition ([`Body::keys_selection`];
    /// `captured-input-established-by-callable`: `&'static u8` for `<&'2
    /// u8 as A>::Out` under `impl<T: Copy> A for T`). An impl with
    /// lifetimes relates the goal's regions instead
    /// ([`Body::site_proof_at`]).
    pub(super) fn selection_key(&mut self, imp: u32, targs: &[T], binder: u32) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        if self.cx.impl_lifetime_count(self_def) > 0 || !self.keys_selection(self_def, binder) {
            return;
        }
        for &t in targs {
            if let Some(g) = self.inf.resolved_ty(t) {
                self.cx.out.types.erase_regions(g);
            }
        }
    }

    /// Whether a selection through the impl with definition `self_def` of
    /// a projection under `binder` fn pointers interns its erased key:
    /// outside fn pointers its trait application is proved well-formed
    /// (`<&u8 as A>::Out` under `impl<T> A for T`), under one only when
    /// the impl has where-clauses to prove (`h3`: `impl<T: Copy>`; none
    /// for `c1`'s `impl<T>`): trait predicates, built-in bounds on its
    /// parameters (`T: Copy`) or on composite subjects.
    pub(super) fn keys_selection(&self, self_def: u32, binder: u32) -> bool {
        if binder == 0 {
            return true;
        }
        if self
            .cx
            .out
            .traits
            .pred_range
            .get(&self_def)
            .is_some_and(|&(start, end)| start < end)
        {
            return true;
        }
        if self
            .cx
            .out
            .records
            .fn_bounds
            .get(&self_def)
            .is_some_and(|b| !b.is_empty())
        {
            return true;
        }
        let params = self.cx.out.params_of(self_def);
        params.iter().any(|p| {
            self.cx
                .out
                .records
                .param_bounds
                .get(&p.def)
                .is_some_and(|&f| f != 0)
        })
    }

    /// Unifies the values the semantic view's unification met while
    /// projection `p` was pending with its normal form
    /// ([`Infer::defer_projections`]).
    pub(super) fn flush_deferred(&mut self, at: u32, p: &Projection) -> TResult<()> {
        if self.inf.probing() {
            return Ok(());
        }
        for v in self.inf.take_deferred(at) {
            if self.inf.unify(p.var, v, &self.cx.out.types).is_err() {
                self.differing(p)?;
            }
        }
        match self.sem.late_families.is_empty() {
            true => Ok(()),
            false => self.flush_late_families(at),
        }
    }

    /// The last looks of [`Body::finish_projections`].
    fn finish_pending(&mut self) -> TResult<()> {
        loop {
            self.normalize_projections()?;
            let mut progress = false;
            for at in 0..self.inf.projections.len() as u32 {
                progress |= self.settle_projection(at, false)?;
            }
            if !progress {
                self.flush_late_families(NONE)?;
                // What no normalization bound binds as unified.
                self.inf.defer_projections = false;
                for (at, v) in self.inf.take_all_deferred() {
                    let var = self.inf.projections[at as usize].var;
                    if self.inf.unify(var, v, &self.cx.out.types).is_err() {
                        return Err(self.error(self.root, super::INCOMPATIBLE));
                    }
                }
                return Ok(());
            }
        }
    }

    /// Whether result `t` of a quantified equality (`for<'a> F: A<'a,
    /// Out = X>`) names a lifetime the bound quantifies while `value` is
    /// unknown: no one `X` is every lifetime's result, so it decides
    /// nothing (`equality-arguments/binder-result`).
    fn decides_nothing(&mut self, value: T, t: T) -> bool {
        if self.inf.probing() || !matches!(self.view(value), View::Var(_)) {
            return false;
        }
        let mut regions = Vec::new();
        self.inf.regions_in(t, &self.cx.out.types, &mut regions);
        regions
            .into_iter()
            .any(|r| (r.as_bound()).is_some_and(|(depth, _)| depth >= super::quantified::QDEPTH))
    }

    /// Gives value `value`, a method call's receiver, the
    /// result a quantified equality left open: its regions fail there.
    pub(super) fn quantified_result(&mut self, value: T) -> TResult<()> {
        let root = self.inf.var_root(value);
        for (at, t) in self.sem.quantified_results.clone() {
            let var = self.inf.projections[at as usize].var;
            if root.is_some() && self.inf.var_root(var) == root {
                self.sem.quantified_results.retain(|r| r.0 != at);
                self.meet_quantified(at, t)?;
            }
        }
        Ok(())
    }

    /// Unifies projection `at`'s value with its result `t`.
    fn meet_quantified(&mut self, at: u32, t: T) -> TResult<()> {
        let p = self.inf.projections[at as usize].clone();
        match self.inf.unify(p.var, t, &self.cx.out.types) {
            Ok(()) => Ok(()),
            Err(_) => Err(self.equality_mismatch(&p)),
        }
    }

    /// Reports a projection still pending once inference stops, after a
    /// last look at every pending one (those stalled on no variable, and
    /// those numeric defaults decided).
    pub(super) fn finish_projections(&mut self) -> TResult<()> {
        // Inference stopped: the held goal subjects settle too.
        let pass = std::mem::replace(&mut self.sem.goal_pass, true);
        let finished = self.finish_pending();
        self.sem.goal_pass = pass;
        self.sem.held.clear();
        finished?;
        for (at, t) in std::mem::take(&mut self.sem.quantified_results) {
            let value = self.inf.projections[at as usize].var;
            if matches!(self.view(value), View::Var(_)) {
                return Err(self.error(self.root, super::ANNOTATIONS_NEEDED));
            }
            self.meet_quantified(at, t)?;
        }
        // One whose inputs are complete but which no assumption or impl
        // header meets (`<W<i32> as A>::Out` after the integer default,
        // `output-cannot-select-header`) is not well formed where it was
        // written.
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let site = if p.node != NONE { p.node } else { p.site };
            if p.done || site == NONE {
                continue;
            }
            let p = p.clone();
            if !p.targs.iter().any(|&t| self.has_vars(t)) && !self.projection_candidate(&p) {
                return Err(self.error(
                    NodeId::from_index(site),
                    super::declproof::PROJECTION_VALIDATED,
                ));
            }
        }
        if let Some((node, left)) = self.first_unresolved() {
            return Err(self.unresolved(node, left));
        }
        if self.inf.projections.iter().any(|p| !p.done) {
            return Err(self.error(self.root, UNRESOLVED));
        }
        Ok(())
    }
}

/// Whether a projection in `ty` is of a closure whose environment capture
/// analysis has not stated ([`super::ty::Types::unstated_closure`]).
fn projects_unstated(types: &super::ty::Types, ty: TyId) -> bool {
    let mut stack = vec![ty];
    let mut seen: FxMap<TyId, ()> = FxMap::default();
    while let Some(t) = stack.pop() {
        if !types.has_projections(t) || seen.insert(t, ()).is_some() {
            continue;
        }
        let kind = types.kind(t);
        if let TyKind::Projection { targs, .. } = kind
            && types.list(targs).iter().any(|&a| types.unstated_closure(a))
        {
            return true;
        }
        super::variance::push_children(types, kind, &mut stack);
    }
    false
}
