//! The error of a use that names a projection no implementation
//! validates, read on failure only.
//!
//! A use's failed goal is reported through the use's own projection of the
//! same application, in the course's words: an associated equality's
//! (`A: It<Item = u8>`) has no validated implementation, or no
//! implementation while its value is open (`A: It<Item = U>`) over types
//! that name no parameter. Without such an equality the trait obligation
//! itself is unmet.

use super::TResult;
use super::adt::mentions_param;
use super::body::Body;
use super::declproof::{PROJECTION_IMPL, PROJECTION_VALIDATED};
use super::infer::{Projection, T, VarKind, View};
use super::solve::{Goal, Outcome, PARENT, UNPROVED};
use super::ty::TyKind;
use crate::names::{DefKind, NONE};
use crate::syntax::{Kind, NodeId};

impl Body<'_, '_> {
    /// The message of projection `p` that no assumption or implementation
    /// validates.
    pub(super) fn unvalidated(&mut self, p: &Projection) -> &'static str {
        let open = p.equality && self.has_vars(p.var);
        let ground = |this: &mut Self, &t: &T| {
            (this.complete(t)).is_some_and(|t| !this.cx.out.types.has_params(t))
        };
        match open && p.targs.iter().all(|t| ground(self, t)) {
            true => PROJECTION_IMPL,
            false => PROJECTION_VALIDATED,
        }
    }

    /// The message of call `node`'s own result projection `p`, complete
    /// at the call, that nothing validates: a member path of this crate's
    /// trait has that trait's own goal first, and a header that selects it
    /// alone (`fn r<A: It>(a: A) -> A::Item` for `impl<A: Nm> It for W<A>`)
    /// leaves its requirements unmet.
    pub(super) fn unvalidated_result(&mut self, p: &Projection, node: NodeId) -> &'static str {
        let own = self.member_of(p, node);
        if own == Some(true) {
            return UNPROVED;
        }
        match !p.equality && own.is_none() && self.sole_header(p) {
            true => PARENT,
            false => self.refused(p),
        }
    }

    /// Whether `node` uses a member of this crate's trait whose own goal
    /// comes before signature projection `p` of the same application.
    pub(super) fn own_member(&mut self, p: &Projection, node: NodeId) -> bool {
        self.member_of(p, node) == Some(true)
    }

    /// Whether the member `node` uses, if it is of projection `p`'s own
    /// trait, is this crate's.
    pub(super) fn member_of(&mut self, p: &Projection, node: NodeId) -> Option<bool> {
        let (method, _) = self.picked_method(node)?;
        let owner = self.cx.out.traits.trait_of_member(method)?.def;
        (owner == p.owner).then(|| {
            self.cx.k.imported.origin(method).is_none()
                && !self.cx.out.library_traits.contains_key(&p.owner)
        })
    }

    /// Which of a use's signature projections `own` are known before its
    /// arguments are typed.
    pub(super) fn known_projections(&mut self, own: &[usize]) -> Vec<bool> {
        own.iter().map(|&at| !self.has_open_input(at)).collect()
    }

    /// Rejects at call `node` its signature's projections `own` that nothing
    /// normalizes ([`Body::reject_unnormalizable`]). One the arguments
    /// decided, not `known` before, is reported as the body ends
    /// ([`Body::failed_projection`]) in the words of the call: `r(true);
    /// i::<bool>(1u8);` for `fn r<T: It>(t: T) -> T::Item` fails at the
    /// mismatch, `r::<bool>(true)` at once. The semantic view reports each.
    pub(super) fn refuse_projections(
        &mut self,
        (own, known): (&[usize], &[bool]),
        node: NodeId,
    ) -> TResult<()> {
        for (&at, &known) in own.iter().zip(known) {
            let Err(error) = self.reject_unnormalizable(&[at], node) else {
                continue;
            };
            if known || self.cx.semantics || self.inf.probing() {
                return Err(error);
            }
            self.sem.refused_projections.insert(at as u32, error);
            self.result_projections.push(at as u32);
        }
        Ok(())
    }

    /// The error of the first projection a call refused that no failed goal
    /// of the body has reported.
    pub(super) fn refused_projection(&self) -> TResult<()> {
        let refused = &self.sem.refused_projections;
        match refused.iter().min_by_key(|(at, _)| **at) {
            Some((_, error)) => Err(error.clone()),
            None => Ok(()),
        }
    }

    /// Notes the projections of a use's signature (`brought`) that its
    /// arguments and the type its consumer expects of it (`expected`, with
    /// its result) leave open, in its inputs and result (`own`) or as an
    /// equality's value (`Self: It<Item = P::Item>`): once a later use
    /// decides them they fail before the goals of its pass
    /// ([`Body::failed_projection`]).
    pub(super) fn note_open_projections(
        &mut self,
        brought: std::ops::Range<usize>,
        own: &[usize],
        expected: Option<(T, T)>,
    ) {
        if brought.is_empty() {
            return;
        }
        let mut open = own.to_vec();
        self.equality_values(brought, &mut open);
        open.retain(|&at| !self.inf.projections[at].done && self.has_open_input(at));
        if let Some((result, expected)) = expected.filter(|_| !open.is_empty()) {
            self.inf.probe();
            let _ = self.inf.unify(result, expected, &self.cx.out.types);
            open.retain(|&at| self.has_open_input(at));
            self.inf.rollback();
        }
        let open = open.into_iter().map(|at| at as u32);
        self.result_projections.extend(open);
    }

    /// Whether failed goal `goal` is an opaque result's bound on a hidden
    /// type inference has not decided: the body's own open goals and types
    /// come first (`word.void()` for `impl Parser<&str, u8>`).
    pub(super) fn fails_open_hidden(&mut self, goal: &Goal) -> bool {
        if !goal.top() || !self.opaque_nodes.contains_key(&goal.node.index()) {
            return false;
        }
        self.holds_open_type(goal.targs[0])
    }

    /// Whether failed goal `goal` waits for the rest of the body: a
    /// callable goal, its own or its implementation's, whose signature an
    /// opaque type's bounds of weaker kinds alone have (`impl FnOnce(I)
    /// -> (I, E)` for `F: FnMut(I) -> (I, E)`), and with that signature
    /// the type's arguments stay open. It fails once they are known, or
    /// as the body ends.
    pub(super) fn refused_open_opaque(&mut self, goal: &Goal) -> bool {
        let subject = goal.targs[0];
        if self.cx.k.callable_kind(goal.def).is_some() {
            return self.open_opaque(subject)
                && self.meets_opaque(subject, goal.targs[1])
                && self.has_vars(subject);
        }
        if !self.holds_open_opaque(subject) {
            return false;
        }
        for imp in self.goal_candidates(goal.def, Some(subject)) {
            self.inf.probe();
            let vars = self.match_impl(imp, &goal.targs);
            let meets = vars.is_some_and(|vars| self.meets_opaques(imp, &vars));
            self.inf.rollback();
            if meets && let Some(vars) = self.match_impl(imp, &goal.targs) {
                self.meets_opaques(imp, &vars);
                self.give_values(goal, imp, &vars);
                return self.has_vars(subject);
            }
        }
        false
    }

    /// Binds what impl `imp` under `vars` leaves to its conditions to the
    /// values the equalities of `goal`'s own use give it.
    fn give_values(&mut self, goal: &Goal, imp: u32, vars: &[T]) {
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let own = p.equality && p.owner == goal.def && p.bound == goal.node.index();
            if !own || p.quantified {
                continue;
            }
            let p = p.clone();
            if self.inf.shallow(p.targs[0]) == self.inf.shallow(goal.targs[0])
                && self.left_to_conditions(imp, p.def)
            {
                self.defines_as(imp, &p, vars, p.var);
            }
        }
    }

    /// Whether a callable condition of impl `imp` under `vars` meets the
    /// signature of the opaque type it is about, which then binds what
    /// both leave open.
    fn meets_opaques(&mut self, imp: u32, vars: &[T]) -> bool {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let mut met = false;
        for c in (self.cx.callables.get(&self_def).cloned())
            .into_iter()
            .flatten()
        {
            let subject = (self.inf).instantiate(&mut self.cx.out.types, c.subject, vars);
            let sig = (self.inf).instantiate(&mut self.cx.out.types, c.sig, vars);
            met |= self.meets_opaque(subject, sig);
        }
        met
    }

    /// [`Body::meets_opaques`] for one `subject` and signature `sig`.
    fn meets_opaque(&mut self, subject: T, sig: T) -> bool {
        let sigs = self.opaque_callable_sigs(subject).unwrap_or_default();
        sigs.into_iter()
            .any(|(_, own)| self.meet_signature(own, sig))
    }

    /// Unifies callable signature `own` with `sig` where they meet.
    fn meet_signature(&mut self, own: T, sig: T) -> bool {
        self.inf.probe();
        let meets = self.inf.unify(own, sig, &self.cx.out.types).is_ok();
        self.inf.rollback();
        meets && self.inf.unify(own, sig, &self.cx.out.types).is_ok()
    }

    /// The error failed goal `goal` ends the body with.
    pub(super) fn reported_failure(&mut self, goal: &Goal) -> super::TypeError {
        if let Some((serial, error)) = self.sem.held_failure.take()
            && serial == goal.serial
        {
            return match error.message == UNPROVED {
                true => self.moved_failure(goal, error),
                false => error,
            };
        }
        let error = self.failed_goal(goal);
        // An opaque declaration's own bounds fail in their order.
        if self.opaque_nodes.contains_key(&goal.node.index()) {
            return error;
        }
        let unmet = error.message == UNPROVED;
        let own = goal.top().then_some(goal.def);
        match self.failed_projection(goal) {
            Some(first) => first,
            None if unmet => (self.unvalidated_use(goal.node.index(), own))
                .or_else(|| self.unvalidated_argument(goal.node, &goal.targs))
                .unwrap_or(error),
            None => error,
        }
    }

    /// Keeps the error of `goal`, which fails under a `let` that holds its
    /// failures, when it is the first: what the body still decides does not
    /// change what it is.
    pub(super) fn hold_failure(&mut self, goal: &Goal) -> bool {
        if self.sem.held_failure.is_none() {
            let error = self.reported_failure(goal);
            self.sem.held_failure = Some((goal.serial, error));
        }
        true
    }

    /// The obligation of `goal` held as `error`, where its `let` has since
    /// taken it ([`Body::unproved_local`], [`Body::let_autos`]).
    fn moved_failure(&mut self, goal: &Goal, error: super::TypeError) -> super::TypeError {
        match self.unproved_local() {
            Some(first) => first,
            None => match self.written_message(goal) {
                Some(message) => self.error(goal.node, message),
                None => error,
            },
        }
    }

    /// The error of the first of the goals pending before `write` that
    /// waits to fail ([`Body::refused_open_opaque`]): it precedes a later
    /// goal's.
    pub(super) fn waiting_failure(&mut self, write: usize) -> Option<super::TypeError> {
        if let Some(refusal) = self.refusal {
            return Some(self.refused_open(refusal));
        }
        for at in 0..write {
            if !self.holds_open_opaque(self.goals[at].targs[0]) {
                continue;
            }
            let goal = self.goals[at].clone();
            if self.refused_open_opaque(&goal) {
                return Some(self.failed_goal(&goal));
            }
        }
        None
    }

    /// Whether type `t` holds an undecided variable other than a number's.
    fn holds_open_type(&mut self, t: T) -> bool {
        let mut open = Vec::new();
        self.unbound_vars(t, &mut open);
        open.into_iter()
            .any(|v| self.inf.var_kind(v) == VarKind::General)
    }

    /// Whether an argument of projection `at` still holds a variable.
    fn has_open_input(&mut self, at: usize) -> bool {
        let count = self.inf.projections[at].targs.len();
        (0..count).any(|n| self.has_vars(self.inf.projections[at].targs[n]))
    }

    /// Adds to `open` the projections of `brought` that are values of its
    /// equalities.
    fn equality_values(&mut self, brought: std::ops::Range<usize>, open: &mut Vec<usize>) {
        let projections = &self.inf.projections[brought.clone()];
        if projections.len() < 2 || !projections.iter().any(|p| p.equality) {
            return;
        }
        let mut values = Vec::new();
        for at in brought.clone() {
            let p = &self.inf.projections[at];
            if p.equality && !p.quantified {
                values.extend(self.inf.var_root(p.var));
            }
        }
        values.sort_unstable();
        for at in brought {
            let p = &self.inf.projections[at];
            if !p.equality
                && let Some(root) = self.inf.var_root(p.var)
                && values.binary_search(&root).is_ok()
            {
                open.push(at);
            }
        }
    }

    /// Whether one implementation header alone meets `p`'s application,
    /// whatever its where-clauses, and decides its normal form: the
    /// definition's own projections have candidates, and no parameter of
    /// the header waits for a closure's signature.
    fn sole_header(&mut self, p: &Projection) -> bool {
        let nt = self.trait_part(p);
        let subject = p.targs.first().copied();
        let closure = subject.is_some_and(|t| matches!(self.view(t), View::Closure(_)));
        let declared = (
            self.cx.ready.declared_log.len(),
            self.cx.ready.elaborated_log.len(),
        );
        let mut met = 0;
        let mut decided = false;
        for imp in self.goal_candidates(p.owner, subject) {
            self.inf.probe();
            let first = self.inf.projections.len();
            if let Some(mut vars) = self.match_impl(imp, &p.targs[..nt]) {
                met += 1;
                let waits = closure && vars.iter().any(|&v| self.has_vars(v));
                vars.extend_from_slice(&p.targs[nt..]);
                decided = !waits
                    && self.normalize_selected(p, imp, vars, declared).is_some()
                    && (first..self.inf.projections.len()).all(|at| {
                        let q = self.inf.projections[at].clone();
                        q.targs.iter().any(|&t| self.has_vars(t)) || self.projection_candidate(&q)
                    });
            }
            self.inf.rollback();
        }
        met == 1 && decided
    }

    /// The message of a use that decided projection `p` of a `Self` still
    /// open as `value` rather than as its implementation does, when that
    /// header leaves the definition to its where-clauses: they fail under
    /// the use's value (`impl<B, I: It, F: FnMut(I::Item) -> B> It for
    /// Map<I, F>` with `Item = B`, at `Item = (T, u8)` for `|n| (n,
    /// false)`). An imported implementation is then no validated one.
    pub(super) fn unmet_conditions(
        &mut self,
        p: &Projection,
        value: Option<T>,
    ) -> Option<&'static str> {
        let subject = p.targs.first().copied()?;
        if !self.has_vars(subject) {
            return None;
        }
        let nt = self.trait_part(p);
        let mut found = None;
        for imp in self.goal_candidates(p.owner, Some(subject)) {
            self.inf.probe();
            let vars = self.match_impl(imp, &p.targs[..nt]);
            let left = vars.is_some_and(|vars| self.leaves_open(imp, p, &vars, value));
            self.inf.rollback();
            if left && found.replace(imp).is_some() {
                return None;
            }
        }
        let self_def = self.cx.out.traits.impls[found? as usize].self_def;
        Some(match self.cx.k.imported.origin(self_def) {
            None => PARENT,
            Some(_) => PROJECTION_VALIDATED,
        })
    }

    /// Whether impl `imp`, its header matched with `vars`, leaves `p`'s
    /// definition to its where-clauses, and the definition may be `value`.
    fn leaves_open(&mut self, imp: u32, p: &Projection, vars: &[T], value: Option<T>) -> bool {
        if !self.left_to_conditions(imp, p.def) {
            return false;
        }
        value.is_none_or(|value| self.defines_as(imp, p, vars, value))
    }

    /// Whether impl `imp`'s definition of `p` under `vars` may be `value`,
    /// which then binds what it leaves open.
    fn defines_as(&mut self, imp: u32, p: &Projection, vars: &[T], value: T) -> bool {
        let traits = &self.cx.out.traits;
        let own = traits.impls[imp as usize].assoc.iter();
        let own = own.clone().find(|m| m.0 == p.def);
        let Some(&template) = own.and_then(|m| traits.assoc_ty.get(&m.1)) else {
            return false;
        };
        let t = (self.inf).instantiate(&mut self.cx.out.types, template, vars);
        self.inf.unify(t, value, &self.cx.out.types).is_ok()
    }

    /// Whether impl `imp` defines associated type `def` with a parameter
    /// its header does not name, which a where-clause decides (`Item = B`
    /// of `Map<I, F>` where `F: FnMut(I::Item) -> B`).
    pub(super) fn left_to_conditions(&mut self, imp: u32, def: u32) -> bool {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let count = self.cx.params_of(self_def).len() as u32;
        let (types, traits) = (&self.cx.out.types, &self.cx.out.traits);
        let imp = &traits.impls[imp as usize];
        let own = imp.assoc.iter().find(|m| m.0 == def);
        let Some(&definition) = own.and_then(|m| traits.assoc_ty.get(&m.1)) else {
            return false;
        };
        let header = types.list(imp.tref.targs);
        (0..count).any(|at| {
            mentions_param(types, definition, at)
                && !header.iter().any(|&t| mentions_param(types, t, at))
        })
    }

    /// The failure `error` of a closure's written input to meet `input`, that
    /// of the callable bound on `expect`. An associated type of an
    /// application inference has not decided, whose implementations leave
    /// it to their where-clauses, takes the closure's type instead: the
    /// application's requirements are unmet, at the bound's use, as rustc
    /// reports the closure there (`map((digit(), tag(1)), |_: (I, u16)| ())`
    /// for `B: FnMut(A::Output) -> O`).
    #[cold]
    pub(super) fn refused_input(
        &mut self,
        error: super::TypeError,
        expect: super::body::Expect,
        input: T,
    ) -> super::TypeError {
        let (Some(at), super::body::Expect::Has(subject)) =
            (self.inf.normal_form_of(input), expect)
        else {
            return error;
        };
        let p = self.inf.projections[at].clone();
        // (An opaque type's own bounds give its associated types.)
        let open = p.targs.iter().any(|&t| self.has_vars(t));
        if !open || !self.open_opaque_refs(p.targs[0], p.def).is_empty() {
            return error;
        }
        let nt = self.trait_part(&p);
        let met = (self.goal_candidates(p.owner, p.targs.first().copied()))
            .into_iter()
            .find(|&imp| {
                self.inf.probe();
                let self_def = self.cx.out.traits.impls[imp as usize].self_def;
                let meets = (self.match_impl(imp, &p.targs[..nt]))
                    .is_some_and(|vars| !self.callables_refuted(self_def, &vars));
                self.inf.rollback();
                meets
            });
        let left = met.is_some_and(|imp| self.left_to_conditions(imp, p.def));
        let subject = self.inf.shallow(subject);
        let bound = (0..self.goals.len()).rev().find(|&at| {
            let goal = &self.goals[at];
            goal.targs.len() > 1
                && self.cx.k.callable_kind(goal.def).is_some()
                && self.inf.shallow(goal.targs[0]) == subject
        });
        match bound {
            Some(at) if left => self.error(self.goals[at].node, PARENT),
            _ => error,
        }
    }

    /// Whether function `method` is declared to return associated type
    /// `def` itself.
    fn results_in(&self, method: u32, def: u32) -> bool {
        let types = &self.cx.out.types;
        (self.cx.signature_parts(method)).is_some_and(|(_, result, _)| {
            matches!(types.kind(result), TyKind::Projection { def: d, .. } if d == def)
        })
    }

    /// Whether the member called at `node` takes an associated type or gives
    /// one as a part of its result: over an open type, that is what stays
    /// unresolved, where a whole result waits for the member's trait.
    pub(super) fn names_projections(&mut self, node: NodeId) -> bool {
        let Some((method, _)) = self.picked_method(node) else {
            return false;
        };
        let types = &self.cx.out.types;
        (self.cx.signature_parts(method)).is_some_and(|(inputs, result, _)| {
            inputs.iter().any(|&t| types.has_projections(t))
                || types.has_projections(result)
                    && !matches!(types.kind(result), TyKind::Projection { .. })
        })
    }

    /// Whether the call `node` of a member of projection `p`'s trait, whose
    /// result holds `p` as a part, left it to its consumer, which gave it
    /// `value`: each implementation whose header meets `p`'s application
    /// leaves the definition to its where-clauses ([`Body::leaves_open`]),
    /// and no receiver decided them (a path has none; one leaves a trait
    /// argument the header's `Self` does not name to the arguments, and a
    /// closure whose inputs a use deduces to it).
    pub(super) fn left_to_consumer(&mut self, p: &Projection, node: NodeId, value: T) -> bool {
        let whole = match self.picked_method(node) {
            Some((method, _)) => self.results_in(method, p.def),
            None => true,
        };
        if whole || self.stated_by_bounds(p.targs[0], p.owner) {
            return false;
        }
        let settles = matches!(self.ast.node(node).kind, Kind::MethodCall(_))
            && !self.names_closure(p.targs[0], Self::deduced_inputs);
        let nt = self.trait_part(p);
        let mut met = false;
        for imp in self.goal_candidates(p.owner, p.targs.first().copied()) {
            self.inf.probe();
            let vars = self.match_impl(imp, &p.targs[..nt]);
            let left = vars.map(|vars| self.leaves_open(imp, p, &vars, Some(value)));
            self.inf.rollback();
            match left {
                None => continue,
                Some(true) if !settles || self.leaves_argument(imp) => met = true,
                Some(_) => return false,
            }
        }
        met
    }

    /// Whether `t` is an opaque type or a parameter whose own bounds name
    /// trait `owner`: they state its associated types, no implementation.
    fn stated_by_bounds(&mut self, t: T, owner: u32) -> bool {
        let t = self.inf.shallow(t);
        let Some(ty) = t.as_canon() else {
            return !self.open_opaque_refs(t, owner).is_empty();
        };
        if self.cx.out.opaque_bounds_name(ty, owner) {
            return true;
        }
        let env = self.env();
        env.iter()
            .any(|r| r.def == owner && self.cx.out.types.list(r.targs).first() == Some(&ty))
    }

    /// Whether impl `imp`'s header names a parameter in its trait's
    /// arguments that its `Self` does not.
    fn leaves_argument(&self, imp: u32) -> bool {
        let (types, traits) = (&self.cx.out.types, &self.cx.out.traits);
        let imp = &traits.impls[imp as usize];
        let count = self.cx.params_of(imp.self_def).len() as u32;
        let Some((&subject, inputs)) = types.list(imp.tref.targs).split_first() else {
            return false;
        };
        (0..count).any(|at| {
            !mentions_param(types, subject, at)
                && inputs.iter().any(|&t| mentions_param(types, t, at))
        })
    }

    /// The error of a use one of whose settled projections value or target
    /// type `t` of a failed coercion holds ([`Body::unmet_result`]).
    pub(super) fn refuted_result(&mut self, t: T) -> Option<super::TypeError> {
        if self.inf.projections.is_empty() || self.inf.probing() {
            return None;
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            if self.inf.is_own_projection_var(t) {
                let p = self.inf.projections.iter().find(|p| p.var == t).cloned();
                match p.and_then(|p| self.unmet_result(&p)) {
                    Some(error) => return Some(error),
                    None => continue,
                }
            }
            let children = match self.view(t) {
                View::Reference(_, _, inner) => {
                    stack.push(inner);
                    continue;
                }
                View::Adt(_, children) | View::Tuple(children) => children,
                _ => continue,
            };
            let types = &self.cx.out.types;
            let count = self.inf.child_count(children, types);
            stack.extend((0..count).map(|at| self.inf.child(children, types, at)));
        }
        None
    }

    /// The error of the use that brought result or input projection `p`,
    /// whose value a consumer gave while its `Self` was open and the
    /// implementation's where-clauses refute ([`Body::unmet_conditions`]).
    pub(super) fn unmet_result(&mut self, p: &Projection) -> Option<super::TypeError> {
        if p.equality || p.condition || p.brought == NONE || self.inf.probing() {
            return None;
        }
        let message = self.unmet_conditions(p, Some(p.var))?;
        let node = NodeId::from_index(p.brought);
        let member = match self.own_member(p, node) {
            true => self.picked_method(node).map(|pick| pick.0),
            false => None,
        };
        let subject = p.targs[0];
        let waits = self.holds_open_closure(subject);
        // A trait member's own result is its goal's, which a `Self` open
        // in numbers alone already meets, but not a closure over them.
        let message = match member.is_some_and(|method| self.results_in(method, p.def)) {
            true if !waits && !self.holds_open_type(subject) => return None,
            true => UNPROVED,
            false if waits => super::projnorm::UNRESOLVED,
            false => message,
        };
        Some(self.error(node, message))
    }

    /// Whether the use that brought result or input projection `p` has a
    /// goal that decided its normal form `normal`, which the use's
    /// consumer took for another type, so that the goal is unmet.
    pub(super) fn own_goal_decided(&mut self, p: &Projection, normal: T) -> bool {
        !p.equality
            && !p.condition
            && p.brought != NONE
            && self.inf.decided_by(normal) == p.brought
            && self.member_of(p, NodeId::from_index(p.brought)).is_none()
    }

    /// The call whose consumer gave a value that settling projection `p`
    /// refutes ([`Body::left_to_consumer`]): of its result, or of the
    /// projection that result's definition is.
    pub(super) fn consumer_decided(&mut self, p: &Projection) -> Option<NodeId> {
        if p.equality || p.condition || self.inf.probing() {
            return None;
        }
        let results = match (p.brought, p.origin) {
            (NONE, NONE) => return None,
            (NONE, origin) => (self.inf.projections.iter())
                .filter(|q| q.brought == origin && !q.equality && !q.condition)
                .cloned()
                .collect(),
            _ => vec![p.clone()],
        };
        let site = NodeId::from_index(results.first()?.brought);
        (results.iter())
            .any(|q| self.own_member(q, site) && self.left_to_consumer(q, site, q.var))
            .then_some(site)
    }

    /// The error of the use at `node`, whose own goal of `targs` failed
    /// over an argument it takes from a projection
    /// ([`Body::unmet_conditions`]).
    pub(super) fn unvalidated_argument(
        &mut self,
        node: NodeId,
        targs: &[T],
    ) -> Option<super::TypeError> {
        if self.inf.probing() {
            return None;
        }
        for &t in targs.iter().skip(1) {
            if !self.inf.is_own_projection_var(t) {
                continue;
            }
            let p = self.inf.projections.iter().find(|p| p.var == t).cloned();
            let Some(p) = p else {
                continue;
            };
            if let Some(message) = self.unmet_conditions(&p, None) {
                let message = match self.holds_open_closure(p.targs[0]) {
                    true => super::projnorm::UNRESOLVED,
                    false => message,
                };
                return Some(self.error(node, message));
            }
        }
        None
    }

    /// Whether the use at `node` builds an aggregate, by its constructor or
    /// a struct expression, or is the `let` pattern such an expression's
    /// bounds are at ([`Body::struct_wf`]): an unmet equality of its bounds
    /// (`struct U<T: It<Item = u8>>(T)`) is the trait's obligation, where a
    /// function's is the associated type's.
    pub(super) fn builds_aggregate(&mut self, node: u32) -> bool {
        match self.ast.node(NodeId::from_index(node)).kind {
            Kind::Struct { .. } => return true,
            Kind::Call { .. } | Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => {
                return false;
            }
            _ => {}
        }
        match self.used_item(node) {
            Some(View::Adt(..)) => true,
            Some(View::FnItem(def, ..)) => matches!(
                self.cx.k.defs[def as usize].kind,
                DefKind::Constructor | DefKind::Variant
            ),
            _ => false,
        }
    }

    /// The error of the use at `node`, whose own goal of trait `own` (or
    /// a condition of such a goal's implementation) failed, through the
    /// first of its equalities (of that trait) whose application is unmet.
    pub(super) fn unvalidated_use(
        &mut self,
        node: u32,
        own: Option<u32>,
    ) -> Option<super::TypeError> {
        if self.inf.probing() || self.builds_aggregate(node) {
            return None;
        }
        let site = NodeId::from_index(node);
        if let Some(error) = self.unmet_parent(site, own.is_none()) {
            return Some(error);
        }
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let own_equality = p.equality && !p.condition && !p.quantified;
            if !own_equality || p.bound != node || p.targs.is_empty() {
                continue;
            }
            // (An argument the trait takes from another projection leaves
            // the goal its own: `F: Call<G::Output, Out = X>`.)
            let taken = |&t: &T| self.inf.is_own_projection_var(t);
            if own.is_some_and(|def| def != p.owner) || p.targs[1..].iter().any(taken) {
                continue;
            }
            let p = p.clone();
            if !self.application_fails(&p) {
                continue;
            }
            let open =
                p.targs.iter().any(|&t| self.has_vars(t)) || self.holds_open_closure(p.targs[0]);
            let settled = self.equality_parents.iter().find(|e| e.0 == at as u32);
            let message = match settled {
                // (One of a trait with arguments has its value compared.)
                Some(_) if !open && self.trait_part(&p) > 1 => match self.has_vars(p.var) {
                    true => return None,
                    false => PROJECTION_VALIDATED,
                },
                Some((_, true)) if !open => PARENT,
                Some((_, false)) if !open => return None,
                _ => self.refused_equality(&p)?,
            };
            return Some(self.error(site, message));
        }
        None
    }

    /// The message of projection `p`, whose application over complete
    /// arguments fails.
    pub(super) fn refused(&mut self, p: &Projection) -> &'static str {
        let refused = p.equality.then(|| self.refused_equality(p)).flatten();
        refused.unwrap_or_else(|| self.unvalidated(p))
    }

    /// The message of a use's equality `p`, whose application fails, once
    /// the first header that meets it and that header's callable
    /// conditions decided what inference left open. A known application has
    /// no validated implementation when its value is known, else an open
    /// value waits for the header's requirements, as one the application
    /// itself gave does. The trait's obligation itself (none) is unmet
    /// where an open argument leaves the value nothing to be compared with.
    fn refused_equality(&mut self, p: &Projection) -> Option<&'static str> {
        let nt = self.trait_part(p);
        let value = !self.has_vars(p.var);
        let unvalidated = self.unvalidated(p);
        let inferred = self.inf.meets_projections(p.var);
        self.inf.probe();
        let met = self.meets_header(p, nt);
        let header = met.is_some();
        let subject = !self.has_vars(p.targs[0]) && !self.holds_open_closure(p.targs[0]);
        let inputs = !p.targs[1..].iter().any(|&t| self.has_vars(t));
        let message = match (subject, inputs, value) {
            (true, true, false) if header && unvalidated == PROJECTION_VALIDATED => Some(PARENT),
            (true, true, _) => Some(unvalidated),
            (true, false, false) => Some(match header {
                true => PARENT,
                false => super::projnorm::UNRESOLVED,
            }),
            (true, false, true) => (inferred && header).then_some(PARENT),
            (false, true, true) if nt > 1 => met
                .is_some_and(|(imp, vars)| self.states_definition(imp, p, &vars))
                .then_some(unvalidated),
            (false, ..) if nt > 1 => None,
            (false, ..) => header.then_some(PARENT),
        };
        self.inf.rollback();
        message
    }

    /// The message of the use at `node`, whose own goal of trait `owner`
    /// picked an implementation whose arguments stay open: where the
    /// use's signature, or its equality of a trait without arguments,
    /// names an associated type the pick gives, that stays unresolved, or
    /// the pick's requirements are not met whatever the arguments are.
    pub(super) fn open_pick_message(&mut self, node: NodeId, owner: u32) -> &'static str {
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let nt = self.trait_part(p);
            let named = match p.equality {
                true => p.bound == node.index() && !p.quantified && nt == 1,
                false => p.brought == node.index() && !p.condition,
            };
            if !named || p.owner != owner {
                continue;
            }
            let p = p.clone();
            if self.member_of(&p, node).is_some() {
                continue;
            }
            let decides = nt == 1 || !self.has_vars(p.var);
            for imp in self.goal_candidates(owner, p.targs.first().copied()) {
                self.inf.probe();
                let refused = match self.match_impl(imp, &p.targs[..nt]) {
                    Some(vars) if self.defines_as(imp, &p, &vars, p.var) => {
                        Some(self.refuses_any(imp, &vars))
                    }
                    _ => None,
                };
                self.inf.rollback();
                match refused {
                    Some(true) => return PARENT,
                    Some(false) if decides => return super::projnorm::UNRESOLVED,
                    _ => {}
                }
            }
        }
        UNPROVED
    }

    /// Whether impl `imp`'s built-in bounds fail whatever its open
    /// arguments among `vars` are: for a type that has every one.
    fn refuses_any(&mut self, imp: u32, vars: &[T]) -> bool {
        let mut open = Vec::new();
        for &v in vars {
            self.unbound_vars(v, &mut open);
        }
        for v in open {
            let var = self.inf.var_t(v);
            if self.inf.var_kind(v) != VarKind::General {
                self.inf.default_numeric_var(v);
            } else if let View::Var(_) = self.view(var) {
                let any = T::canon(*super::ty::INTEGERS.start());
                let _ = self.inf.unify(var, any, &self.cx.out.types);
            }
        }
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        self.builtin_conditions(self_def, vars) == Outcome::Failed
    }

    /// Whether an implementation header meets `p`'s application over its
    /// first `nt` arguments and may give its value, and is about no type
    /// that its callable conditions refuse (`impl<I, F: FnMut(I) -> u8>
    /// Read<I> for F` for a struct): the first that does binds what they
    /// leave open, with the signatures its callable conditions give the
    /// opaque types they are about, and the value what those conditions
    /// decide. Gives the implementation and its arguments.
    fn meets_header(&mut self, p: &Projection, nt: usize) -> Option<(u32, Vec<T>)> {
        let mut met = None;
        for imp in self.goal_candidates(p.owner, p.targs.first().copied()) {
            self.inf.probe();
            let vars = self.match_impl(imp, &p.targs[..nt]);
            let self_def = self.cx.out.traits.impls[imp as usize].self_def;
            let meets = vars.is_some_and(|vars| {
                self.defines_as(imp, p, &vars, p.var) && !self.uncallable(self_def, &vars)
            });
            self.inf.rollback();
            if meets {
                met = Some((imp, self.left_to_conditions(imp, p.def)));
                break;
            }
        }
        let (imp, left) = met?;
        let vars = (self.match_impl(imp, &p.targs[..nt])).expect("the header met it");
        self.meets_opaques(imp, &vars);
        if left {
            self.defines_as(imp, p, &vars, p.var);
        }
        Some((imp, vars))
    }

    /// Whether a callable condition of impl `self_def` under `vars` is about
    /// a type that is not callable so. Run in a probe.
    fn uncallable(&mut self, self_def: u32, vars: &[T]) -> bool {
        if self.callables_refuted(self_def, vars) {
            return true;
        }
        // (A source core's callable traits are traits as others.)
        let traits = &self.cx.out.traits;
        let callable = |def| {
            traits
                .lang_of(def)
                .is_some_and(|l| l.callable_kind().is_some())
        };
        let conditions = traits.preds_of(self_def).iter().map(|q| q.tref);
        let conditions: Vec<_> = conditions.filter(|q| callable(q.def)).collect();
        conditions.into_iter().any(|q| {
            let targs = self.cx.out.types.list(q.targs).to_vec();
            let goal: Vec<T> = (targs.into_iter())
                .map(|t| self.inf.instantiate(&mut self.cx.out.types, t, vars))
                .collect();
            matches!(self.select_goal(q.def, &goal, 0, None), Ok(Outcome::Failed))
        })
    }

    /// Whether impl `imp` under `vars` says what its definition of `p` is
    /// whatever inference leaves open: its header does, or the bounds of
    /// the type the definition is an associated type of, which it names
    /// itself or by a condition (`type Out = T` where `A: Read<Out = T>`).
    fn states_definition(&mut self, imp: u32, p: &Projection, vars: &[T]) -> bool {
        let left = self.left_to_conditions(imp, p.def);
        let traits = &self.cx.out.traits;
        let own = traits.impls[imp as usize].assoc.iter();
        let own = own.clone().find(|m| m.0 == p.def);
        let Some(&template) = own.and_then(|m| traits.assoc_ty.get(&m.1)) else {
            return false;
        };
        if left {
            let types = &self.cx.out.types;
            let equality = traits
                .preds_of(traits.impls[imp as usize].self_def)
                .iter()
                .find(|q| {
                    traits.is_equality(q.tref.def)
                        && types.list(q.tref.targs).last() == Some(&template)
                });
            let Some(q) = equality else {
                return false;
            };
            let owner = traits.decls[traits.assoc_of[&q.tref.def] as usize].def;
            let of = types.list(q.tref.targs)[0];
            let of = (self.inf).instantiate(&mut self.cx.out.types, of, vars);
            return self.stated_by_bounds(of, owner);
        }
        let types = &self.cx.out.types;
        let TyKind::Projection { owner, targs, .. } = types.kind(template) else {
            return !types.has_projections(template);
        };
        let of = types.list(targs)[0];
        let of = (self.inf).instantiate(&mut self.cx.out.types, of, vars);
        self.stated_by_bounds(of, owner)
    }

    /// The error of the use at `node` whose result or inputs name a
    /// projection an implementation's header settled and its where-clauses
    /// then refuse (`fn visit<M: Entry>(m: M) -> Result<u8, M::Error>`).
    /// After such a clause itself failed (`condition`), the application
    /// may be left undecided by what its other clauses still wait for: its
    /// inputs are unresolved then.
    pub(super) fn unmet_parent(
        &mut self,
        node: NodeId,
        condition: bool,
    ) -> Option<super::TypeError> {
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            if p.brought != node.index() || !p.done || p.equality || p.condition {
                continue;
            }
            let p = p.clone();
            if self.member_of(&p, node).is_some() {
                continue;
            }
            let message = match self.application(&p) {
                Ok(Outcome::Failed) => PARENT,
                Ok(Outcome::Ambiguous) if condition => {
                    match p.targs.iter().any(|&t| self.has_vars(t)) {
                        true => super::projnorm::UNRESOLVED,
                        false => PARENT,
                    }
                }
                _ => continue,
            };
            return Some(self.error(node, message));
        }
        None
    }

    /// Whether `t` names a closure whose signature inference has not
    /// decided.
    pub(super) fn holds_open_closure(&mut self, t: T) -> bool {
        self.names_closure(t, |body, id, t| {
            let sig = body.closure_sig_of(id, t);
            body.has_vars(sig)
        })
    }

    /// Whether `t` names an opaque application whose arguments inference
    /// has not decided.
    pub(super) fn holds_open_opaque(&mut self, t: T) -> bool {
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            if self.open_opaque(t) {
                return true;
            }
            let children = match self.view(t) {
                View::Reference(_, _, inner) => {
                    stack.push(inner);
                    continue;
                }
                View::Adt(_, children) | View::Tuple(children) => children,
                _ => continue,
            };
            let types = &self.cx.out.types;
            let count = self.inf.child_count(children, types);
            stack.extend((0..count).map(|at| self.inf.child(children, types, at)));
        }
        false
    }

    /// Whether an input of closure `id`, of type `t`, has no written type:
    /// a use deduced it.
    fn deduced_inputs(&mut self, id: u32, t: T) -> bool {
        let written = self.cx.out.closures.recs[id as usize].annotated;
        let sig = self.closure_sig_of(id, t);
        let View::Function { params, .. } = self.view(sig) else {
            return false;
        };
        let count = self.inf.child_count(params, &self.cx.out.types);
        (written.count_ones() as usize) < count.min(32)
    }

    /// Whether `t` names a closure that `test` accepts.
    fn names_closure(&mut self, t: T, test: fn(&mut Self, u32, T) -> bool) -> bool {
        if self.closures.is_empty() {
            return false;
        }
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let children = match self.view(t) {
                View::Closure(id) => match test(self, id, t) {
                    true => return true,
                    false => continue,
                },
                View::Reference(_, _, inner) => {
                    stack.push(inner);
                    continue;
                }
                View::Adt(_, children) | View::Tuple(children) => children,
                _ => continue,
            };
            let types = &self.cx.out.types;
            let count = self.inf.child_count(children, types);
            stack.extend((0..count).map(|at| self.inf.child(children, types, at)));
        }
        false
    }

    /// Whether the trait application projection `p` names fails.
    fn application_fails(&mut self, p: &Projection) -> bool {
        matches!(self.application(p), Ok(Outcome::Failed))
    }

    /// The outcome of the trait application projection `p` names.
    fn application(&mut self, p: &Projection) -> super::TResult<Outcome> {
        let nt = self.trait_part(p);
        self.inf.probe();
        let outcome = self.select_goal(p.owner, &p.targs[..nt], 0, None);
        self.inf.rollback();
        outcome
    }
}
