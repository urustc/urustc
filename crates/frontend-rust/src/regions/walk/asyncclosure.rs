//! Async closures in the region walk ([`crate::types::asyncclosure`]).
//!
//! The closure's body is walked once, as a closure's of its written
//! signature `fn(P..) -> R`. A call gives a future instead, whose region
//! type lists, as [`rty::env_regions`] counts them, the regions of the
//! call's inputs, the region of the callee's borrow where the closure
//! lends, the closure's own and the value's: what keeps the future live
//! keeps the call's borrow, so a second call of a closure whose captures
//! the first holds mutably conflicts with it, and an `.await` reads the
//! value's regions off the future's type.

use super::{RTy, Walk};
use crate::names::NONE;
use crate::regions::graph::Rg;
use crate::regions::rty;
use crate::syntax::NodeId;
use crate::types::Fact;
use crate::types::generated::Exchange;
use crate::types::ty::{List, Region, TyId, TyKind};

impl Walk<'_, '_> {
    /// The signature of a call of async closure `id`, whose value is of
    /// type `subject` and whose written one is `written`: its result the
    /// future the closure's own calls give, the callee borrowed for
    /// `lent`, or the one that `owns` it.
    pub(super) fn future_sig(
        &mut self,
        (id, subject): (u32, RTy),
        written: RTy,
        (owns, lent): (bool, Option<Rg>),
    ) -> RTy {
        let types = &self.rx.typed.types;
        let Some(futures) = types.closures[id as usize].futures else {
            return written;
        };
        let TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.rx.rt.kind(written)
        else {
            return written;
        };
        let (mut own, mut targs) = (List::EMPTY, List::EMPTY);
        if let TyKind::Closure { args, targs: t, .. } = self.rx.rt.kind(subject) {
            (own, targs) = (args, t);
        }
        if own == List::EMPTY {
            own = (self.rx.rt.closure_args.get(&id).copied()).unwrap_or(own);
        }
        let params = self.rx.rt.list(params).to_vec();
        let mut regions = Vec::new();
        for &param in &params {
            self.named_regions(param, &mut regions);
        }
        if !owns {
            let lent = lent.unwrap_or_else(|| self.var());
            regions.push(rty::region(lent).raw());
        }
        regions.extend_from_slice(self.rx.rt.list(own));
        self.named_regions(result, &mut regions);
        let id = match owns {
            true => futures.owning,
            false => futures.called,
        };
        let args = self.rx.rt.t.intern_list(&regions);
        let types = &mut self.rx.rt.t;
        let future = types.intern(TyKind::Closure { id, args, targs });
        types.function_abi(u32::from(binders), &params, future, is_unsafe, c_abi)
    }

    /// Appends the regions of `ty`, part of a signature, but those its own
    /// binders bind, as a list directly under the signature's binder
    /// names them.
    fn named_regions(&self, ty: RTy, out: &mut Vec<u32>) {
        (self.rx.rt).visit(ty, 0, &mut |r, depth| match r.as_bound() {
            Some((d, _)) if d < depth => {}
            Some((d, index)) => out.push(Region::bound(d - depth, index).raw()),
            None => out.push(r.raw()),
        });
    }

    /// The value an `.await` of `future` gives, where this graph walked
    /// the body: its own regions, or those an async closure's call gave.
    pub(super) fn walked_value(&mut self, future: RTy) -> Option<RTy> {
        let TyKind::Closure { id, args, .. } = self.rx.rt.kind(future) else {
            return None;
        };
        let maker = self.rx.typed.types.closures[id as usize].maker;
        let body = match maker {
            NONE => id,
            maker => maker,
        };
        let &sig = self.closure_sigs.get(&body)?;
        let TyKind::Function { result, .. } = self.rx.rt.kind(sig) else {
            return None;
        };
        if maker == NONE {
            return Some(result);
        }
        let mut own = Vec::new();
        self.named_regions(result, &mut own);
        let given = self.rx.rt.list(args).to_vec();
        let others = given.len().checked_sub(own.len())?;
        let mut given = given.into_iter().skip(others);
        let mut next = |r: Region, depth: u32| match r.as_bound() {
            Some((d, _)) if d < depth => r,
            _ => given.next().map_or(r, Region::from_raw),
        };
        Some((self.rx.rt).fold(rty::Src::Own, result, 0, &mut next))
    }

    /// Records what the futures of async closure `id`, of type `closure`,
    /// give: the value of its calls' written signature `calls`.
    pub(super) fn state_futures(&mut self, id: u32, closure: RTy, calls: RTy) {
        let typed = self.rx.typed;
        let Some(futures) = typed.types.closures[id as usize].futures else {
            return;
        };
        let node = typed.closures.recs[id as usize].node;
        if let TyKind::Function { result, .. } = self.rx.rt.kind(calls) {
            for (future, owns) in [(futures.called, false), (futures.owning, true)] {
                (self.rx).state_value(future, Exchange::Completed, &[result], node);
                self.state_held((id, closure), calls, (future, owns));
            }
        }
    }

    /// Records the environment of `future` of async closure `id`, of type
    /// `closure`: the inputs of its calls' written signature `calls`, then
    /// the closure or its borrow ([`rty::RTypes::environments`]).
    fn state_held(&mut self, (id, closure): (u32, RTy), calls: RTy, (future, owns): (u32, bool)) {
        if self.rx.rec.is_none() {
            return;
        }
        let lent = (!owns && self.rx.typed.types.lends(id)).then(|| self.var());
        let sig = self.future_sig((id, closure), calls, (owns, lent));
        let TyKind::Function { params, result, .. } = self.rx.rt.kind(sig) else {
            return;
        };
        let TyKind::Closure { args, .. } = self.rx.rt.kind(result) else {
            return;
        };
        let held = match lent {
            Some(lent) => self.rx.rt.t.intern(TyKind::Reference {
                mutable: self.rx.typed.types.closures[id as usize].kind == 1,
                region: rty::region(lent),
                referent: closure,
            }),
            None => closure,
        };
        let mut fields = self.rx.rt.list(params).to_vec();
        fields.push(held);
        let fields = self.rx.rt.t.intern_list(&fields);
        self.rx.rt.environments.insert(future, (args, fields));
    }

    /// Declares the closures whose environments the futures of async
    /// closures' calls in `ty`, a use's type argument, name
    /// ([`rty::Origin::Held`]): each has one value in the body, which
    /// another argument may precede.
    pub(super) fn future_makers(&mut self, ty: TyId) {
        let mut makers = Vec::new();
        let futures = &self.rx.rt.futures;
        rty::visit_closures(&self.rx.typed.types, ty, &|_| false, &mut |id, _| {
            makers.extend(futures.get(&id).into_iter().flatten().filter_map(
                |&origin| match origin {
                    rty::Origin::Held(maker, 0) => Some(maker),
                    _ => None,
                },
            ));
        });
        for maker in makers {
            self.declare_closure(maker);
        }
    }

    /// Gives each future of an async closure's call that type arguments
    /// `targs` of the use at `node` hold their regions there, for a use's
    /// signature whose `types` type checking names without them
    /// ([`rty::RTypes::closure_args`]): two calls' futures are two types
    /// of one closure, so nothing else does. Returns the futures, whose
    /// regions end with the use.
    pub(super) fn enter_futures(&mut self, node: NodeId, targs: List, types: &[TyId]) -> Vec<u32> {
        let mut unnamed = false;
        for &ty in types {
            let futures = &self.rx.rt.futures;
            rty::visit_closures(&self.rx.typed.types, ty, &|_| false, &mut |id, args| {
                unnamed |= args == List::EMPTY && futures.contains_key(&id);
            });
        }
        if !unnamed {
            return Vec::new();
        }
        let shapes = &self.rx.typed.types.closures;
        let mut held: Vec<(u32, List)> = Vec::new();
        for &targ in self.rx.rt.list(targs) {
            rty::visit_closures(&self.rx.rt.t, targ, &|_| false, &mut |id, args| {
                if shapes[id as usize].is_call_future() && !held.contains(&(id, args)) {
                    held.push((id, args));
                }
            });
        }
        let mut entered = Vec::new();
        for (id, args) in held {
            match self.rx.rt.closure_args.get(&id).copied() {
                Some(known) if known != args => self.equate(known, args, node),
                Some(_) => {}
                None => {
                    self.rx.rt.closure_args.insert(id, args);
                    entered.push(id);
                }
            }
        }
        entered
    }

    /// Relates region arguments `left` and `right` of one closure, equal.
    fn equate(&mut self, left: List, right: List, node: NodeId) {
        let pairs = (self.rx.region_args(left).into_iter()).zip(self.rx.region_args(right));
        for (left, right) in pairs.collect::<Vec<_>>() {
            self.require(left, right, node);
            self.require(right, left, node);
        }
    }

    /// The signature `sig` of call `node` through an async callable
    /// trait's bound ([`Fact::AsyncCall`]): the future it gives names the
    /// callee's type `subject`, with its lifetimes, and its borrow `lent`.
    pub(super) fn lent_result(
        &mut self,
        node: NodeId,
        sig: RTy,
        (subject, lent): (RTy, Option<Rg>),
    ) -> RTy {
        if !(self.facts(node).iter()).any(|(_, f)| matches!(f, Fact::AsyncCall { .. })) {
            return sig;
        }
        let TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.rx.rt.kind(sig)
        else {
            return sig;
        };
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.rx.rt.kind(result)
        else {
            return sig;
        };
        let mut regions = self.rx.rt.list(args).to_vec();
        if let (Some(last), Some(lent)) = (regions.last_mut(), lent) {
            *last = rty::region(lent).raw();
        }
        let mut items = self.rx.rt.list(targs).to_vec();
        let params = self.rx.rt.list(params).to_vec();
        let types = &mut self.rx.rt.t;
        if let Some(callee) = items.first_mut()
            && types.erase_regions(*callee) == types.erase_regions(subject)
        {
            *callee = subject;
        }
        let args = types.intern_list(&regions);
        let targs = types.intern_list(&items);
        let result = types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        });
        types.function_abi(u32::from(binders), &params, result, is_unsafe, c_abi)
    }
}
