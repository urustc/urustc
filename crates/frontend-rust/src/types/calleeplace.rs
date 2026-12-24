//! Callees that are overloaded places: a callee behind `Deref` steps
//! (`f(7)` for `f: Rc<dyn Fn(u32) -> u32>`), and a closure reached through
//! overloaded places, whose kind decides whether they are mutable.
//!
//! rustc's callee autoderef (`try_overloaded_call_step` over its
//! `Autoderef`) goes through references and alloc's `Box` as places and
//! through every other type that implements `Deref` by it, an aggregate or
//! a type parameter, opaque type or object with that bound (`g()` for `g:
//! impl Deref<Target = fn()>`), each such step a receiver step of the call
//! ([`Body::receiver_deref`]). At each type a callable trait's
//! implementation comes first (`AssertUnwindSafe(f)()`).
//!
//! An `FnMut` callee's place is borrowed mutably, so its overloaded steps,
//! dereferences and indexes are `deref_mut` and `index_mut` calls (rustc's
//! `convert_place_derefs_to_mutable`). A closure has its kind only once its
//! captures are known, after the crate's typing: rustc defers the call's
//! resolution to there, and so do the calls recorded in
//! [`PlacedCall`]. Each is made mutable as its closure's kind is stated and
//! before a later closure, which may hold the call, is analyzed: the place
//! it captures is the mutable one's.

use super::body::Body;
use super::callable::Callable;
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{List, TyId, TyKind};
use super::useneeds::step_key;
use super::{Cx, Fact, TResult};
use crate::names::{NONE, node_key};
use crate::syntax::{Kind, NodeId, UnOp};

/// A closure call whose callee is reached through overloaded places.
#[derive(Clone, Copy, Debug)]
pub struct PlacedCall {
    /// The closure called.
    id: u32,
    /// The body holding the call.
    body: u32,
    file: u32,
    node: NodeId,
}

impl Body<'_, '_> {
    /// Call `node`'s callee of type `callee` through its overloaded
    /// `Deref` steps: the last step's referent, the steps' fact positions
    /// and whether the type it ends at implements a callable trait.
    pub(super) fn callee_steps(
        &mut self,
        node: NodeId,
        callee: T,
    ) -> TResult<(T, Vec<usize>, bool)> {
        let saved = std::mem::take(&mut self.receiver_derefs);
        let (mut t, mut implements) = (callee, false);
        while let Some((behind, derefs)) = self.behind_callee(t)
            && (self.unboxed_adt(behind) || self.bounded_deref(behind)?)
        {
            implements = self.implements_callable(behind)?;
            if implements {
                break;
            }
            match self.receiver_deref(node, behind, derefs)? {
                Some(referent) => t = referent,
                None => break,
            }
        }
        let steps = std::mem::replace(&mut self.receiver_derefs, saved);
        Ok((t, steps, implements))
    }

    /// Whether callee type `callee` is an aggregate other than alloc's
    /// `Box`, which no call dereferences.
    pub(super) fn unboxed_adt(&mut self, callee: T) -> bool {
        matches!(self.view(callee), View::Adt(def, _) if def != self.cx.k.owned_box_def())
    }

    /// Whether `callee` is a type parameter, an opaque type or an object
    /// with a bound that gives it `Deref`.
    fn bounded_deref(&mut self, callee: T) -> TResult<bool> {
        Ok(matches!(self.view(callee), View::Rigid)
            && self.derefs_overloaded(callee)
            && self.implements_deref(callee)?)
    }

    /// Whether an implementation of a source core's `FnOnce`, which the
    /// stronger callable traits require, may make `ty` callable, or a bound
    /// of its `AsyncFnOnce`. The call asks for the traits: the crate may
    /// name none of them.
    fn implements_callable(&mut self, ty: T) -> TResult<bool> {
        self.cx.demand_lang_trait(Lang::Fn, "fn");
        for lang in [Lang::FnOnce, Lang::AsyncFnOnce] {
            let Some(once) = self.cx.out.traits.lang_trait(lang) else {
                continue;
            };
            let args = self.inf.new_var(VarKind::General);
            self.inf.probe();
            let outcome = self.select_goal(once, &[ty, args], 0, None);
            self.inf.rollback();
            if outcome? != Outcome::Failed {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Callable bound `c` with the projections in its signature that an
    /// equality the body assumes decides normalized: `f(1)` is a `u8` for
    /// `F: Fn(u8) -> T::I` and `T: S<I = u8>`.
    pub(super) fn decided_callable(&mut self, mut c: Callable) -> Callable {
        if self.cx.out.types.has_projections(c.sig) {
            let env = self.env();
            if self.cx.names_decided(c.sig, &env) {
                c.sig = self.cx.normalize_keeping(c.sig, &env);
            }
        }
        c
    }

    /// The function item a callee that is `place` calls, if one: through
    /// references (`(&f)()`, `let r = &mut f; r()`) or overloaded steps it
    /// is the item's call after autoderef (`tf/p/r04`, `s01`).
    pub(super) fn called_item(&mut self, mut place: T) -> u32 {
        loop {
            match self.view(place) {
                View::Reference(_, _, referent) => place = referent,
                View::FnItem(def, ..) => return def,
                _ => return NONE,
            }
        }
    }

    /// Records call `node` of closure `id` when its callee may be reached
    /// through overloaded places: it was `stepped` through one, or the body
    /// has some.
    pub(super) fn placed_call(&mut self, node: NodeId, id: u32, stepped: bool) {
        if !stepped && self.place_calls_empty() {
            return;
        }
        let call = PlacedCall {
            id,
            body: self.def,
            file: self.file,
            node,
        };
        self.cx.out.closures.placed.push(call);
    }
}

impl Cx<'_> {
    /// The recorded placed calls, by closure.
    pub(super) fn placed_calls(&mut self) -> Vec<PlacedCall> {
        let mut calls = std::mem::take(&mut self.out.closures.placed);
        calls.sort_by_key(|c| c.id);
        calls
    }

    /// Makes the places of the `calls` of closure `id` mutable when it is
    /// `FnMut`. `failed` is the first place, by position, whose base has no
    /// mutable operator.
    pub(super) fn settle_placed(
        &mut self,
        id: u32,
        calls: &[PlacedCall],
        failed: &mut Option<((u32, u32), &'static str)>,
    ) -> TResult<()> {
        let lo = calls.partition_point(|c| c.id < id);
        if calls.get(lo).is_none_or(|c| c.id != id)
            || self.out.types.closures[id as usize].kind != 1
        {
            return Ok(());
        }
        for &call in calls[lo..].iter().take_while(|c| c.id == id) {
            if let Some(node) = self.mutable_callee(call)? {
                let at = (call.file, self.span(call.file, node).lo);
                if failed.is_none_or(|f| at < f.0) {
                    *failed = Some((at, super::capture::KIND_MISMATCH));
                }
            }
        }
        Ok(())
    }

    /// Makes `call`'s steps and its callee's overloaded places mutable, the
    /// outermost first; the first whose base has no mutable operator.
    fn mutable_callee(&mut self, call: PlacedCall) -> TResult<Option<NodeId>> {
        let ast = &self.k.files[call.file as usize].ast;
        let Kind::Call { callee, .. } = ast.node(call.node).kind else {
            unreachable!("a closure's call");
        };
        if !self.mutable_operators(call, call.node, true)? {
            return Ok(Some(call.node));
        }
        let mut node = callee;
        loop {
            let base = match ast.node(node).kind {
                Kind::Group(inner) => {
                    node = inner;
                    continue;
                }
                Kind::Field { value, .. } | Kind::Index { value, .. } => value,
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => operand,
                _ => return Ok(None),
            };
            if !self.mutable_operators(call, node, false)? {
                return Ok(Some(node));
            }
            let ty = self.out.node_types[call.file as usize]
                .get(base.index() as usize)
                .map_or(NONE, |&t| t);
            if ty != NONE && matches!(self.out.types.kind(ty), TyKind::Pointer { .. }) {
                return Ok(None);
            }
            node = base;
        }
    }

    /// Makes the shared operator calls of place `node` (a call's own
    /// `steps` only) inside `call`'s callee mutable; whether their bases
    /// implement the mutable operators.
    fn mutable_operators(&mut self, call: PlacedCall, node: NodeId, steps: bool) -> TResult<bool> {
        let key = node_key(call.file, node.index());
        let lo = self.out.facts.partition_point(|&(k, _)| k < key);
        let hi = lo + self.out.facts[lo..].partition_point(|&(k, _)| k == key);
        let mut step = 0;
        for at in lo..hi {
            let made = match self.out.facts[at].1 {
                Fact::DerefStep {
                    callee,
                    signature,
                    derefs,
                } => {
                    let use_key = step_key(call.file, node.index(), step);
                    step += 1;
                    if self.mutable_receiver(signature) {
                        continue;
                    }
                    (self.mutable_operator(call, (use_key, node), callee)?).map(|callee| {
                        Fact::DerefStep {
                            callee,
                            signature: self.mutable_signature(signature),
                            derefs,
                        }
                    })
                }
                Fact::Method {
                    callee,
                    derefs,
                    borrow: 1,
                    unsize,
                } if !steps => {
                    let made = match super::rangeindex::is_builtin(&self.out.types, callee) {
                        true => Some(self.mutable_signature(callee)),
                        false => self.mutable_operator(call, (key, node), callee)?,
                    };
                    made.map(|callee| Fact::Method {
                        callee,
                        derefs,
                        borrow: 2,
                        unsize,
                    })
                }
                Fact::Call { signature } if !steps => Some(Fact::Call {
                    signature: self.mutable_signature(signature),
                }),
                _ => continue,
            };
            match made {
                Some(fact) => self.out.facts[at].1 = fact,
                None => return Ok(false),
            }
        }
        Ok(true)
    }

    /// The mutable counterpart of shared operator `callee` (`Deref::deref`
    /// or `Index::index` of its trait's arguments), the use of `node` at
    /// `key`; `None` when its base does not implement the mutable one.
    fn mutable_operator(
        &mut self,
        call: PlacedCall,
        (key, node): (u64, NodeId),
        callee: TyId,
    ) -> TResult<Option<TyId>> {
        let TyKind::FnItem {
            def,
            sig,
            targs,
            args,
        } = self.out.types.kind(callee)
        else {
            unreachable!("an operator's item");
        };
        let deref = self.out.traits.lang_trait(Lang::Deref);
        let owner = self.out.traits.trait_of_member(def).map(|t| t.def);
        let member = match owner == deref {
            true => self.lang_member(Lang::DerefMut, "deref_mut"),
            false => self.index_mut_member(),
        };
        let Some((trait_def, method)) = member else {
            return Ok(None);
        };
        let env = self.assumptions(call.body);
        let goal = super::autotraits::Leak {
            body: call.body,
            owners: Vec::new(),
            def: trait_def,
            targs: self.out.types.list(targs).to_vec(),
            file: call.file,
            node,
            error: self.error(call.file, node, super::capture::KIND_MISMATCH),
        };
        if !self.holds_settled(&goal, &env)? {
            return Ok(None);
        }
        if self.records_uses() {
            self.operator_use(&env, call, (key, node), (method, targs));
        }
        let sig = self.mutable_signature(sig);
        let item = TyKind::FnItem {
            def: method,
            sig,
            targs,
            args,
        };
        Ok(Some(self.out.types.intern(item)))
    }

    /// Records what the use at `key` of operator `method`, which replaces
    /// the shared one, requires ([`Body::use_needs`]).
    fn operator_use(
        &mut self,
        env: &[super::traits::TraitRef],
        call: PlacedCall,
        (key, node): (u64, NodeId),
        (method, targs): (u32, List),
    ) {
        let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[method as usize])
        else {
            return;
        };
        let ast = &self.k.files[call.file as usize].ast;
        self.out.records.enter_body(call.body);
        self.out.marks_values = true;
        self.out.use_callables = self.callable_env(call.body);
        self.proofs.slot_statics = super::useneeds::inferred_args(key, ast.node(node).kind, || {
            self.receiver_params(method)
        });
        self.out.use_sigs.remove(&key);
        self.out.use_callable_sigs.remove(&key);
        self.out.use_outlives.remove(&key);
        self.record_use_signature(env, key, (method, targs, sig));
        let needs = self.record_item_needs(env, key, (method, targs), (call.file, node));
        match needs.is_empty() {
            true => self.out.use_needs.remove(&key),
            false => self.out.use_needs.insert(key, needs),
        };
        self.proofs.slot_statics = 0;
        self.out.use_callables.clear();
        self.out.marks_values = false;
        self.out.records.enter_body(NONE);
    }

    /// Whether operator signature `sig` takes its base mutably.
    pub(super) fn mutable_receiver(&self, sig: TyId) -> bool {
        let types = &self.out.types;
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return false;
        };
        types
            .list(params)
            .first()
            .is_some_and(|&t| matches!(types.kind(t), TyKind::Reference { mutable: true, .. }))
    }

    /// Shared operator signature `sig` with its base and its result
    /// mutable references.
    fn mutable_signature(&mut self, sig: TyId) -> TyId {
        let types = &mut self.out.types;
        let TyKind::Function {
            binders,
            params,
            result,
            ..
        } = types.kind(sig)
        else {
            unreachable!("an operator's signature");
        };
        let mut inputs = types.list(params).to_vec();
        let mut mutable = |t: TyId| match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => types.intern(TyKind::Reference {
                mutable: true,
                region,
                referent,
            }),
            _ => t,
        };
        if let Some(base) = inputs.first_mut() {
            *base = mutable(*base);
        }
        let result = mutable(result);
        types.function(u32::from(binders), &inputs, result, false)
    }
}
