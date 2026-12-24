//! Argument coercion to a bare type parameter.
//!
//! rustc resolves a call argument's target with the pending obligations
//! before coercing to it (`check_argument_types`), so `s.call(x)` for `T:
//! Service<&'a str>` and `x: &&'a str` takes the bound's `&'a str` and
//! dereferences `x`; one implementation of a concrete receiver's trait
//! decides its parameter alike. The course fixtures keep an argument of
//! the bound's own type a unification, and a mismatch the failure of the
//! call's obligation (`bound-argument-dot-priority`,
//! `trait-bounds/trait-call-wrong-type`), so only an argument that can
//! coerce, of another type than the one decided, takes this route; any
//! other must not pass by an implementation where an assumption decides.

use super::body::Body;
use super::infer::{T, VarKind, View};
use super::solve::{Outcome, UNPROVED};
use super::traits::Lang;
use super::ty::{List, TyId, TyKind};
use super::{INCOMPATIBLE, TResult, TypeError};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId, UnOp};

/// What decides an open argument target.
enum Decision {
    /// Where-clause pick `pinned[.0]`.
    Pin(usize),
    /// The one assumption or implementation the pending goal meets.
    Goal,
}

/// What decides an open argument target or the referent it borrows
/// ([`Body::deciding`]).
#[derive(Clone, Copy)]
pub(super) enum Decided {
    /// A pick or goal of the call, and whether it is a method call whose
    /// receiver's type was known by then.
    Call(NodeId, bool),
    /// The pending projection of this index.
    Projection(u32),
}

/// The type an argument gave the open parameter it decided.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// A reference, by value or anything behind a mutable one.
    Reference,
    /// An aggregate moved into it.
    Aggregate,
    /// A raw pointer, which passes as it is.
    Pointer,
}

impl Body<'_, '_> {
    /// Whether argument `node` is a closure, which rustc checks against
    /// its resolved target.
    pub(super) fn closure_argument(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(self.ast.node(node).kind, Kind::Closure { .. })
    }

    /// The trait's method that callee `callee` names, if it does, and the
    /// callee.
    pub(super) fn trait_method_callee(&mut self, callee: T) -> Option<(u32, T)> {
        match self.view(callee) {
            View::FnItem(def, ..) => {
                (self.cx.out.traits.member_of.contains_key(&def)).then_some((def, callee))
            }
            _ => None,
        }
    }

    /// Decides bare open argument target `target` by the pick or goal
    /// naming it, when an argument of type `t` (`None` a closure not yet
    /// checked) would have to coerce to the decided type. Returns the
    /// use an assumption decided it for, where a failed coercion is
    /// reported. An implementation's is the argument's mismatch, as is
    /// that of a reference to a reference, which any decided type might
    /// dereference (`borrowed-input-mismatch`).
    pub(super) fn bare_target(&mut self, t: Option<T>, target: T) -> TResult<Option<NodeId>> {
        if !self.open(target) || self.pinned.is_empty() && self.goals.is_empty() {
            return Ok(None);
        }
        let coercible = t.is_none_or(|t| {
            matches!(
                self.view(t),
                View::Reference(..)
                    | View::Pointer(true, _)
                    | View::Closure(_)
                    | View::FnItem(..)
                    | View::Adt(..)
            )
        });
        if !coercible {
            return match t {
                Some(t) if !self.env().is_empty() => self.premise_mismatch(t, target),
                _ => Ok(None),
            };
        }
        let reference = t.is_some_and(|t| matches!(self.view(t), View::Reference(..)));
        if reference && self.callable_input(target) {
            self.argument_target(target)?;
            return Ok(None);
        }
        let Some((decision, assumed)) = self.bare_decision(t, target)? else {
            return Ok(None);
        };
        let own = t.is_some_and(|t| self.double_reference(t));
        match decision {
            Decision::Pin(at) => {
                let (node, targs, assume) = self.pinned[at].clone();
                let items = self.env()[assume as usize].targs;
                self.take_pin(node, &targs, items);
            }
            Decision::Goal => self.argument_target(target)?,
        }
        Ok(assumed.filter(|_| !own && !self.open(target)))
    }

    /// The mismatch at a call whose one assumption fixes open argument
    /// target `target` as another type than the argument's `t` while an
    /// implementation would take `t`
    /// (`premise-precedence/operand-mismatch`: a caller's bound goes
    /// before a blanket implementation, whose outputs differ). Without
    /// such an implementation the call's own obligation fails.
    fn premise_mismatch(&mut self, t: T, target: T) -> TResult<Option<NodeId>> {
        let var = self.inf.shallow(target);
        let env = self.env();
        for at in (0..self.goals.len()).rev() {
            let goal = &self.goals[at];
            if goal.serial < self.arg_mark {
                break;
            }
            if !goal.targs[1..].iter().any(|&a| self.inf.shallow(a) == var) {
                continue;
            }
            let goal = goal.clone();
            if matches!(self.view(goal.targs[0]), View::Var(_)) {
                continue;
            }
            let [assumed] = self.env_matches(&env, goal.def, &goal.targs)[..] else {
                return Ok(None);
            };
            self.inf.probe();
            let fixed = self.unify_list(env[assumed].targs, &goal.targs)
                && self.coerces_to(Some(t), target);
            self.inf.rollback();
            if !fixed {
                return Ok(None);
            }
            self.inf.probe();
            let taken = match self.inf.unify(t, target, &self.cx.out.types) {
                Ok(()) => self.query_goal(goal.node, goal.def, &goal.targs),
                Err(_) => Ok(Outcome::Failed),
            };
            self.inf.rollback();
            return match taken? {
                Outcome::Failed => Ok(None),
                _ => Err(self.error(goal.node, INCOMPATIBLE)),
            };
        }
        Ok(None)
    }

    pub(super) fn is_method_call(&self, node: NodeId) -> bool {
        matches!(
            self.ast.node(node).kind,
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. }
        )
    }

    /// What decides open argument target `target` of `call` (only an
    /// associated equality) or the open referent it borrows.
    pub(super) fn deciding(&mut self, call: NodeId, target: T) -> Option<Decided> {
        if target.as_canon().is_some() {
            return None;
        }
        let referent = match self.view(target) {
            View::Var(_) => None,
            View::Reference(_, _, y) => Some(y),
            _ => return None,
        };
        let var = referent.unwrap_or(target);
        if !self.open(var) {
            return None;
        }
        if self.inf.has_projection_work()
            && let Some(at) = self.inf.pending_projection_at(var)
        {
            let decides = referent.is_some() || self.inf.projections[at].equality;
            return decides.then_some(Decided::Projection(at as u32));
        }
        referent?;
        let known = self.is_method_call(call)
            && (self.picked_method(call)).is_some_and(|(_, targs)| !self.has_vars(targs[0]));
        Some(Decided::Call(call, known))
    }

    /// Whether an associated equality `decided` the target an argument of
    /// type `t` does not meet: it disagrees at its use
    /// (`equality-arguments/`, [`Body::differing`]), at once when `t` is
    /// open.
    pub(super) fn decided_by_equality(&mut self, t: T, decided: Option<Decided>) -> TResult<bool> {
        let Some(Decided::Projection(at)) = decided else {
            return Ok(false);
        };
        let p = self.inf.projections[at as usize].clone();
        if p.equality && self.has_vars(t) {
            return Err(self.equality_mismatch(&p));
        }
        if p.equality {
            self.differing(&p)?;
        }
        Ok(p.equality)
    }

    /// The error of the failed coercion of argument `t` to the type
    /// `decided` gave, unless it is the argument's own. A borrow of
    /// no reference gives the referent its type, and the call's bound is
    /// unmet (`borrowed-header/receiver-wrong`), or its signature's
    /// projection another type; a deeper one dereferences toward what the
    /// call decides. So does any at a method whose signature's projections
    /// are normal by then, or whose receiver's closed type has a closed
    /// implementation, selected before the arguments.
    pub(super) fn decided_failure(&mut self, t: T, decided: Decided) -> Option<TypeError> {
        let View::Reference(_, _, x) = self.view(t) else {
            return None;
        };
        if matches!(self.view(x), View::Reference(..)) {
            return None;
        }
        match decided {
            Decided::Projection(at) => {
                let use_at = self.inf.projections[at as usize].brought;
                let node = NodeId::from_index(use_at);
                (use_at != NONE && !self.is_method_call(node))
                    .then(|| self.error(node, INCOMPATIBLE))
            }
            Decided::Call(call, true) if self.closed_pick(call) => None,
            Decided::Call(call, _) => Some(self.error(call, UNPROVED)),
        }
    }

    /// Whether method call `call` picked a trait's method by an
    /// implementation without type parameters or lifetimes of its
    /// receiver's region-free type (a primitive's of a library operator).
    pub(super) fn closed_pick(&mut self, call: NodeId) -> bool {
        let Some((method, targs)) = self.picked_method(call) else {
            return false;
        };
        let Some(def) = self.cx.out.traits.trait_of_member(method).map(|t| t.def) else {
            return false;
        };
        let Some(subject) = self.resolve(targs[0]) else {
            return false;
        };
        let types = &self.cx.out.types;
        let traits = &self.cx.out.traits;
        if types.has_regions(subject) {
            return false;
        }
        if self.cx.library_trait(def).is_some() && matches!(types.kind(subject), TyKind::Prim(_)) {
            return true;
        }
        (traits.candidates(types, def, subject).into_iter())
            .map(|i| &traits.impls[i as usize])
            .filter(|i| types.list(i.tref.targs).first() == Some(&subject))
            .any(|i| {
                self.cx.impl_lifetime_count(i.self_def) == 0
                    && self.cx.params_of(i.self_def).is_empty()
            })
    }

    /// Whether implementations alone give the traits of `t`: no parameter,
    /// projection or opaque type, nor a type over one.
    fn implemented_type(&mut self, t: T) -> bool {
        let t = self.inf.shallow(t);
        match (self.view(t), t.as_canon()) {
            (View::Var(_), _) => false,
            (_, Some(ty)) => {
                let types = &self.cx.out.types;
                !types.has_params(ty) && !types.has_projections(ty) && !types.has_opaques(ty)
            }
            (_, None) => self.cx.out.opaques.decls.is_empty(),
        }
    }

    fn double_reference(&mut self, t: T) -> bool {
        match self.view(t) {
            View::Reference(_, _, inner) => matches!(self.view(inner), View::Reference(..)),
            _ => false,
        }
    }

    /// The callee method call `node` picked or path `node` names, looked
    /// up from the newest records on.
    fn used_callee(&self, node: NodeId) -> Option<T> {
        if self.is_method_call(node) {
            let facts = self.facts.iter().rev();
            let mut picks = facts.filter(|f| f.0 == node.index());
            return picks.find_map(|f| match f.1 {
                super::body::PFact::Method { callee, .. } => Some(callee),
                _ => None,
            });
        }
        let mut nodes = self.nodes.iter().rev();
        nodes.find(|n| n.0 == node.index()).map(|n| n.1)
    }

    /// Whether use `node` of function item `item`, a path or a method
    /// call, is called and passes or returns an unsized value.
    #[cold]
    pub(super) fn calls_unsized(&self, node: NodeId, item: TyId) -> bool {
        let Some((params, result, _)) = self.cx.item_signature_parts(item) else {
            return false;
        };
        let types = &self.cx.out.types;
        if types.is_sized(result) && params.iter().all(|&p| types.is_sized(p)) {
            return false;
        }
        self.is_method_call(node)
            || self.facts.iter().any(|&(at, fact)| {
                matches!(fact, super::body::PFact::Call { .. })
                    && matches!(
                        self.ast.node(NodeId::from_index(at)).kind,
                        Kind::Call { callee, .. } if callee == node
                    )
            })
    }

    /// Whether the function use `node` names (a path or method call) is
    /// an associated function's.
    pub(super) fn associated_use(&mut self, node: NodeId) -> bool {
        let Some(callee) = self.used_callee(node) else {
            return false;
        };
        let View::FnItem(def, ..) = self.view(callee) else {
            return false;
        };
        self.cx.impl_of_member(def).is_some() || self.cx.out.traits.member_of.contains_key(&def)
    }

    /// The method and type arguments of the trait call at `node`, once
    /// picked.
    pub(super) fn picked_method(&mut self, node: NodeId) -> Option<(u32, Vec<T>)> {
        let callee = match self.ast.node(node).kind {
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. } => self.used_callee(node)?,
            Kind::Call { callee, .. } => self.used_callee(callee)?,
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } => self.used_callee(node)?,
            _ => return None,
        };
        let View::FnItem(method, _, targs) = self.view(callee) else {
            return None;
        };
        self.cx.out.traits.trait_of_member(method)?;
        let count = self.inf.child_count(targs, &self.cx.out.types);
        let targs = (0..count).map(|at| self.inf.child(targs, &self.cx.out.types, at));
        Some((method, targs.collect()))
    }

    /// The failure of method call `node`'s goal of trait `def` over
    /// `targs` as its argument's: one implementation of the receiver's
    /// type decides the trait's arguments before the call's arguments are
    /// checked (rustc's selection there), so the argument a decided type
    /// rejects is incompatible (`p.pairs(1u16)` for `impl Pair<u8> for
    /// P`). Several implementations leave the failure to the goal.
    pub(super) fn argument_failure(
        &mut self,
        node: NodeId,
        def: u32,
        targs: &[T],
    ) -> Option<super::TypeError> {
        if !self.is_method_call(node) || targs.len() < 2 || !self.implemented_type(targs[0]) {
            return None;
        }
        let (method, _) = self.picked_method(node)?;
        if self.cx.out.traits.trait_of_member(method)?.def != def {
            return None;
        }
        let args = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).args,
            Kind::GenericMethodCall { args, .. } => args,
            _ => return None,
        };
        let sig =
            super::elab::signature_of(&self.cx.out.types, self.cx.out.def_ty[method as usize]);
        let TyKind::Function { params, .. } = self.cx.out.types.kind(sig) else {
            return None;
        };
        let formals: Vec<TyId> = self.cx.out.types.list(params)[1..].to_vec();
        self.inf.probe();
        let fresh: Vec<T> = (1..targs.len())
            .map(|_| self.inf.new_var(VarKind::General))
            .collect();
        let goal: Vec<T> = std::iter::once(targs[0])
            .chain(fresh.iter().copied())
            .collect();
        let mut met = self.goal_candidates(def, Some(targs[0]));
        met.retain(|&imp| {
            self.inf.probe();
            let meets = self.match_impl(imp, &goal).is_some();
            self.inf.rollback();
            meets
        });
        let failed = match met[..] {
            [imp] if self.match_impl(imp, &goal).is_some() => (1..targs.len()).find(|&at| {
                self.inf
                    .unify(targs[at], goal[at], &self.cx.out.types)
                    .is_err()
            }),
            _ => None,
        };
        self.inf.rollback();
        let types = &self.cx.out.types;
        let failed = failed? as u32;
        let at = formals
            .iter()
            .position(|&f| super::adt::mentions_param(types, f, failed))?;
        let arg = NodeId::from_index(*self.ast.list(args).get(at)?);
        Some(self.error(arg, super::INCOMPATIBLE))
    }

    /// Records argument `node` of type `t` when it is what decides open
    /// parameter `target` ([`super::Typed::openings`]): the parameter
    /// takes the argument's own reference type, by value or behind a
    /// mutable reference, its aggregate, or its raw pointer. A borrow
    /// expression's region is its own.
    pub(super) fn note_opening(&mut self, node: NodeId, t: T, target: T) {
        let (from, to, behind) = match self.view(target) {
            View::Var(_) => (t, target, false),
            View::Reference(true, _, to) => match self.view(t) {
                View::Reference(true, _, from) => (from, to, true),
                _ => return,
            },
            _ => return,
        };
        let opening = match self.view(from) {
            View::Adt(..) if !behind => Opening::Aggregate,
            View::Reference(..) | View::Adt(..) => Opening::Reference,
            View::Pointer(..) if !behind => Opening::Pointer,
            _ => return,
        };
        let View::Var(var) = self.view(to) else {
            return;
        };
        if self.inf.var_kind(var) != VarKind::General || self.inf.probing() {
            return;
        }
        let own = matches!(
            self.ast.node(node).kind,
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                ..
            }
        );
        if !behind && opening == Opening::Reference && own {
            return;
        }
        let key = crate::names::node_key(self.file, node.index());
        self.cx.out.openings.push((key, opening));
    }

    /// The pick or goal that decides open variable `target` as a type
    /// `t` does not unify with, and an assumption's use.
    fn bare_decision(
        &mut self,
        t: Option<T>,
        target: T,
    ) -> TResult<Option<(Decision, Option<NodeId>)>> {
        let var = self.inf.shallow(target);
        let env = self.env();
        for at in 0..self.pinned.len() {
            let (site, targs, assume) = &self.pinned[at];
            let (site, assume) = (*site, *assume as usize);
            if !targs.iter().any(|&a| self.inf.shallow(a) == var) {
                continue;
            }
            let targs = targs.clone();
            self.inf.probe();
            let decided = self.unify_assumption(&targs, env[assume].targs, false)
                && self.coerces_to(t, target);
            self.inf.rollback();
            return Ok(decided.then_some((Decision::Pin(at), Some(site))));
        }
        for at in (0..self.goals.len()).rev() {
            let goal = &self.goals[at];
            if goal.serial < self.arg_mark {
                break;
            }
            if !goal.targs[1..].iter().any(|&a| self.inf.shallow(a) == var) {
                continue;
            }
            let goal = goal.clone();
            if matches!(self.view(goal.targs[0]), View::Var(_)) {
                continue;
            }
            let decided = self.goal_decides(&goal.targs, goal.def, t, target)?;
            return Ok(decided.map(|assumed| (Decision::Goal, assumed.then_some(goal.node))));
        }
        Ok(None)
    }

    /// Whether one assumption, or else one implementation, meets the goal
    /// of `trait_def` over `targs` and gives `target` a type `t` coerces
    /// to. Of several implementations whose headers match, those a
    /// condition of refutes do not count (alloc's `[S]: Join<&str>` for
    /// `S: Borrow<str>` beside `[V]: Join<&T>` for `V: Borrow<[T]>`:
    /// `rows.join(&sep)` of `String`s). Says whether an assumption did.
    fn goal_decides(
        &mut self,
        targs: &[T],
        trait_def: u32,
        t: Option<T>,
        target: T,
    ) -> TResult<Option<bool>> {
        let env = self.env();
        let matched = self.env_matches(&env, trait_def, targs);
        if !matched.is_empty() {
            let [at] = matched[..] else {
                return Ok(None);
            };
            self.inf.probe();
            let decided = self.unify_list(env[at].targs, targs) && self.coerces_to(t, target);
            self.inf.rollback();
            return Ok(decided.then_some(true));
        }
        let mut met = Vec::new();
        for imp in self.goal_candidates(trait_def, Some(targs[0])) {
            self.inf.probe();
            let gives = self
                .match_impl(imp, targs)
                .map(|_| self.coerces_to(t, target));
            self.inf.rollback();
            met.extend(gives.map(|gives| (imp, gives)));
        }
        if met.len() > 1 {
            let mut kept = None;
            for (imp, gives) in met {
                self.inf.probe();
                let vars = self
                    .match_impl(imp, targs)
                    .expect("the probed impl matches");
                let outcome = self.impl_conditions(imp, &vars, 1);
                self.inf.rollback();
                match (outcome? == Outcome::Failed, kept) {
                    (true, _) => {}
                    (false, None) => kept = Some(gives),
                    (false, Some(_)) => return Ok(None),
                }
            }
            return Ok((kept == Some(true)).then_some(false));
        }
        Ok(met.first().is_some_and(|m| m.1).then_some(false))
    }

    /// Whether `t` is an open variable of no literal.
    pub(super) fn open(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Var(v) if self.inf.var_kind(v) == VarKind::General)
    }

    /// Whether `target` is known, and not as a type `t` already has. A
    /// mutable reference is reborrowed for one of its own type, too: the
    /// caller keeps it.
    fn coerces_to(&mut self, t: Option<T>, target: T) -> bool {
        let reference = match self.view(target) {
            View::Var(_) => return false,
            View::Reference(..) => true,
            _ => false,
        };
        t.is_none_or(|t| {
            reference && matches!(self.view(t), View::Reference(true, ..))
                || self.inf.unify(t, target, &self.cx.out.types).is_err()
        })
    }

    /// Whether a pending bound of the call on a known callable has open
    /// variable `target` in its inputs: the callable's own then decide it
    /// (`call(add, v)` for `F: FnMut(A)`, `a: A` and `add: fn(&mut
    /// Vec<u8>)`).
    fn callable_input(&mut self, target: T) -> bool {
        let View::Var(var) = self.view(target) else {
            return false;
        };
        let mut vars = Vec::new();
        for at in (0..self.goals.len()).rev() {
            let goal = &self.goals[at];
            if goal.serial < self.arg_mark {
                break;
            }
            let lang = self.cx.out.traits.lang_of(goal.def);
            if self.cx.k.callable_kind(goal.def).is_none()
                && lang.and_then(Lang::callable_kind).is_none()
            {
                continue;
            }
            let (subject, inputs) = (goal.targs[0], goal.targs[1]);
            if !matches!(self.view(subject), View::Var(_)) {
                self.unbound_vars(inputs, &mut vars);
            }
        }
        vars.contains(&var)
    }
}

impl super::Typed {
    /// The inputs and result function `def` declares.
    pub fn declared_sig(&self, def: u32) -> Option<(List, TyId)> {
        let at = self.def_types.binary_search_by_key(&def, |d| d.0).ok()?;
        let TyKind::FnItem { sig, .. } = self.types.kind(self.def_types[at].1) else {
            return None;
        };
        match self.types.kind(sig) {
            TyKind::Function { params, result, .. } => Some((params, result)),
            _ => None,
        }
    }

    /// Whether a bound of function `def`, or the goal of the trait it is a
    /// member of, names a type parameter of its declared input `at`: the
    /// goal, not the argument, then gives the parameter its regions. Only
    /// a failed region check asks.
    pub fn bounded_input(&self, def: u32, at: usize) -> bool {
        use super::adt::mentions_param;
        let types = &self.types;
        let Some(input) = self.declared_part(def, Some(at)) else {
            return false;
        };
        // Behind a mutable reference the parameter is the argument's own.
        if matches!(types.kind(input), TyKind::Reference { mutable: true, .. }) {
            return false;
        }
        let names = |bound: Option<TyId>, p: &super::generics::ParamDecl| match types.kind(p.term) {
            TyKind::Param { index, .. } => {
                mentions_param(types, input, index)
                    && bound.is_none_or(|b| mentions_param(types, b, index))
            }
            _ => false,
        };
        let owner = self.traits.trait_of_member(def).map(|t| t.def);
        if owner.is_some_and(|t| self.params_of(t).iter().any(|p| names(None, p))) {
            return true;
        }
        let traits = (self.traits.preds_of(def).iter()).flat_map(|p| types.list(p.tref.targs));
        let calls = self.fn_callables.get(&def).into_iter().flatten();
        let mut bounds = traits.copied().chain(calls.map(|c| c.sig));
        bounds.any(|b| self.params_of(def).iter().any(|p| names(Some(b), p)))
    }

    /// Whether function `def`'s declared result is an associated type.
    pub fn returns_item(&self, def: u32) -> bool {
        let result = self.declared_part(def, None).map(|r| self.types.kind(r));
        matches!(result, Some(super::ty::TyKind::Projection { .. }))
    }

    /// Whether function `def`'s declared result is an associated type, or
    /// an aggregate its inputs give only through one (`Maybe<I::Item>`, or
    /// `Maybe<B>` for `I: Source<Item = B>`).
    pub fn projects_result(&self, def: u32) -> bool {
        use super::adt::mentions_param;
        let types = &self.types;
        let Some((inputs, result)) = self.declared_sig(def) else {
            return false;
        };
        match types.kind(result) {
            TyKind::Projection { .. } => true,
            TyKind::Adt { .. } => {
                let given = |p: u32| {
                    let mut inputs = types.list(inputs).iter();
                    mentions_param(types, result, p) && inputs.any(|&i| mentions_param(types, i, p))
                };
                let params = self.params_of(def).len() as u32;
                types.has_projections(result) || params > 0 && !(0..params).any(given)
            }
            _ => false,
        }
    }

    /// The input of function `def` that a bound relates another's types to
    /// (`c` of `C: Consumer<P::Item>`), if one is of its type; else
    /// `Some(None)` when a bound states an associated type.
    pub fn relating_input(&self, def: u32) -> Option<Option<usize>> {
        let types = &self.types;
        let open = |ty: &TyId| types.has_params(*ty) || types.has_projections(*ty);
        let (inputs, _) = self.declared_sig(def)?;
        let preds = self.traits.preds_of(def);
        let related = preds.iter().find_map(|p| {
            let (&subject, given) = types.list(p.tref.targs).split_first()?;
            let relates = !self.traits.is_equality(p.tref.def) && given.iter().any(open);
            relates.then_some(subject)
        });
        match related {
            Some(subject) => Some(
                types
                    .list(inputs)
                    .iter()
                    .position(|&input| input == subject),
            ),
            None => (preds.iter().any(|p| self.traits.is_equality(p.tref.def))).then_some(None),
        }
    }

    /// Whether a bound of function `def` states an associated type as
    /// another (`B: Source<Item = A::Item>`).
    pub fn equates_items(&self, def: u32) -> bool {
        let item = |ty: &TyId| matches!(self.types.kind(*ty), TyKind::Projection { .. });
        (self.traits.preds_of(def).iter()).any(|p| {
            self.traits.is_equality(p.tref.def)
                && self.types.list(p.tref.targs).last().is_some_and(item)
        })
    }

    /// Whether trait member `def` returns an associated type of its own
    /// `Self` that a bound of its own names as a value (`fn follow<S:
    /// Stream<Item = Self::Item>>(self, other: S) -> Self::Item`): `Self`'s
    /// goal being the last, the bound's argument gives the result.
    pub fn result_from_bound(&self, def: u32) -> bool {
        use super::ty::TyKind;
        let (Some(of), Some(result)) = (
            self.traits.trait_of_member(def),
            self.declared_part(def, None),
        ) else {
            return false;
        };
        let TyKind::Projection { owner, targs, .. } = self.types.kind(result) else {
            return false;
        };
        owner == of.def
            && self.types.list(targs).first() == Some(&of.self_term)
            && (self.traits.preds_of(def).iter()).any(|p| {
                self.traits.is_equality(p.tref.def)
                    && self.types.list(p.tref.targs).last() == Some(&result)
            })
    }

    /// Whether trait member `def`'s declared result names a parameter of
    /// its trait other than `Self`.
    pub fn gives_trait_input(&self, def: u32) -> bool {
        let Some((owner, result)) = self.member_part(def, None) else {
            return false;
        };
        !self.types.has_projections(result)
            && (1..self.params_of(owner).len() as u32)
                .any(|p| super::adt::mentions_param(&self.types, result, p))
    }

    /// Whether function `def`'s declared input `at` is a type parameter.
    pub fn takes_whole(&self, def: u32, at: usize) -> bool {
        (self.declared_part(def, Some(at)))
            .is_some_and(|input| matches!(self.types.kind(input), TyKind::Param { .. }))
    }

    /// The trait of member `def` and its declared input `at`, or its
    /// result.
    fn member_part(&self, def: u32, at: Option<usize>) -> Option<(u32, TyId)> {
        let owner = self.traits.trait_of_member(def)?.def;
        Some((owner, self.declared_part(def, at)?))
    }

    /// Function `def`'s declared input `at`, or its result.
    pub fn declared_part(&self, def: u32, at: Option<usize>) -> Option<TyId> {
        let (params, result) = self.declared_sig(def)?;
        match at {
            Some(at) => self.types.list(params).get(at).copied(),
            None => Some(result),
        }
    }

    /// For called trait member `callee` (its item type) that takes its
    /// input `at` as `&mut P`, `P` a parameter of the trait: whether no
    /// implementation of the receiver's type fixes it.
    pub fn header_open(&self, callee: TyId, at: usize) -> Option<bool> {
        use super::ty::TyKind;
        let types = &self.types;
        let TyKind::FnItem { def, targs, .. } = types.kind(callee) else {
            return None;
        };
        let (owner, input) = self.member_part(def, Some(at))?;
        let TyKind::Reference {
            mutable: true,
            referent,
            ..
        } = types.kind(input)
        else {
            return None;
        };
        let TyKind::Param { index, .. } = types.kind(referent) else {
            return None;
        };
        let own = index > 0 && (index as usize) < self.params_of(owner).len();
        let &on = types.list(targs).first()?;
        own.then(|| !self.header_fixes((owner, on, index), 0))
    }

    /// Whether an implementation of trait `owner` for `on` writes trait
    /// argument `at` itself, or a bound of it does for the part of `on`
    /// it is on (`impl<I, O, P: Read<I, O>, ..> Read<I, R> for Map<P, ..>`
    /// takes `P`'s).
    fn header_fixes(&self, (owner, on, at): (u32, TyId, u32), depth: u32) -> bool {
        use super::ty::TyKind;
        let types = &self.types;
        if depth > 64 {
            return true;
        }
        let args = |t: TyId| match types.kind(t) {
            TyKind::Adt { targs, .. } | TyKind::Tuple(targs) => types.list(targs),
            _ => &[][..],
        };
        self.traits.candidates(types, owner, on).iter().any(|&imp| {
            let i = &self.traits.impls[imp as usize];
            let header = types.list(i.tref.targs);
            let (subject, written) = (header[0], header[at as usize]);
            if !matches!(types.kind(written), TyKind::Param { .. }) {
                return true;
            }
            let part = |holder: TyId| match holder == subject {
                true => Some(on),
                false => (args(subject).iter().zip(args(on)))
                    .find_map(|(&h, &part)| (h == holder).then_some(part)),
            };
            let calls = self.impl_callables.get(&i.self_def);
            let called = calls.into_iter().flatten().any(|c| {
                self.takes(c.sig, written) && part(c.subject).is_some_and(|f| self.fixes_input(f))
            });
            called
                || self.traits.preds_of(i.self_def).iter().any(|p| {
                    let bound = types.list(p.tref.targs);
                    let Some(&holder) = bound.first() else {
                        return false;
                    };
                    let own = !self.traits.is_equality(p.tref.def);
                    let place = bound.iter().skip(1).position(|&b| b == written);
                    match (part(holder), place) {
                        (Some(part), Some(place)) if own => {
                            let goal = (p.tref.def, part, place as u32 + 1);
                            self.header_fixes(goal, depth + 1)
                        }
                        _ => false,
                    }
                })
        })
    }

    /// Whether callable signature `sig` names parameter `param` in an
    /// input.
    fn takes(&self, sig: TyId, param: TyId) -> bool {
        use super::ty::TyKind;
        let types = &self.types;
        match (types.kind(sig), types.kind(param)) {
            (TyKind::Function { params, .. }, TyKind::Param { index, .. }) => {
                let mut inputs = types.list(params).iter();
                inputs.any(|&t| super::adt::mentions_param(types, t, index))
            }
            _ => false,
        }
    }

    /// Whether callable `f` fixes what its inputs refer to: an item
    /// whose lifetimes there are late-bound leaves them to each call.
    fn fixes_input(&self, f: TyId) -> bool {
        use super::ty::TyKind;
        let types = &self.types;
        let def = match types.kind(f) {
            TyKind::FnItem { def, .. } => def,
            // No callable: its blanket implementation is not the one.
            TyKind::Adt { .. } | TyKind::Tuple(_) => return false,
            _ => return true,
        };
        let Ok(d) = self.def_types.binary_search_by_key(&def, |d| d.0) else {
            return true;
        };
        let TyKind::FnItem { sig, .. } = types.kind(self.def_types[d].1) else {
            return true;
        };
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return true;
        };
        let mut late = false;
        for &input in types.list(params) {
            if let TyKind::Reference { referent, .. } = types.kind(input) {
                super::declbindings::visit_regions(types, referent, &mut |r, depth| {
                    late |= r.as_bound().is_some_and(|(d, _)| d == depth);
                });
            }
        }
        !late
    }
}
