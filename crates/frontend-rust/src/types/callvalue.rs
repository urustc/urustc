//! Calls of callable values through a source core's callable traits
//! (PA32, group 5): rustc's `try_overloaded_call_traits` tries `Fn`,
//! then `FnMut`, then `FnOnce` on the callee below its references, the
//! first whose goal `S: K<A>` may hold for fresh inputs `A` (a type
//! parameter's or opaque type's bound, an object's trait); the call is
//! its method's (`call`, `call_mut`, `call_once`) with the rust-call
//! tuple spread over the arguments, so `A` (the assumption decides it)
//! gives the inputs and `<S as FnOnce<A>>::Output` the result.
//!
//! The call is then PA24's callable call ([`super::body::PFact::Callable`]):
//! the callee borrowed shared for `Fn`, mutably for `FnMut`, moved for
//! `FnOnce`, the arguments meeting the inputs as a function pointer's
//! do. A callee none of them may hold for tries the async callable traits
//! in the same order (PA44): that call is of their member itself, whose
//! result names the callee's borrow ([`super::body::PFact::AsyncCall`]).
//! Function items, pointers and closures keep their own calls
//! ([`Body::call`](super::body::Body)); the course library's callable
//! traits keep PA24's signature model ([`super::callable`]).

use super::body::{Body, PFact};
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{Region, TyId, TyKind};
use super::{TResult, UNSUPPORTED};
use crate::syntax::NodeId;

/// The callable traits a call tries, strongest first, with their
/// methods; then the async ones.
const CALL_TRAITS: [(Lang, &str); 6] = [
    (Lang::Fn, "call"),
    (Lang::FnMut, "call_mut"),
    (Lang::FnOnce, "call_once"),
    (Lang::AsyncFn, "async_call"),
    (Lang::AsyncFnMut, "async_call_mut"),
    (Lang::AsyncFnOnce, "async_call_once"),
];

impl Body<'_, '_> {
    /// Call `node` of a `callee` value through the source callable traits:
    /// its signature (the inputs and output of the first trait whose goal
    /// may hold) and callable (kind, dereferences, subject); `None`
    /// without the traits or when none may hold.
    pub(super) fn source_call_callee(
        &mut self,
        node: NodeId,
        callee: T,
    ) -> TResult<Option<(T, super::callee::CallForm)>> {
        if self.cx.out.traits.lang_trait(Lang::FnOnce).is_none() {
            return Ok(None);
        }
        let Some((subject, derefs)) = self.open_callee_subject(callee) else {
            return Ok(None);
        };
        for (at, (lang, name)) in CALL_TRAITS.into_iter().enumerate() {
            let (is_async, kind) = (at >= 3, at % 3);
            let Some((trait_def, method)) = self.cx.lang_member(lang, name) else {
                continue;
            };
            let args = self.inf.new_var(VarKind::General);
            let targs = [subject, args];
            self.inf.probe();
            let outcome = self.select_goal(trait_def, &targs, 0, None);
            self.inf.rollback();
            if !matches!(outcome?, Outcome::Proved | Outcome::Ambiguous) {
                continue;
            }
            self.push_member_goal(node, trait_def, targs.to_vec(), None);
            let first = self.inf.projections.len();
            let item = self.inf.instantiate(
                &mut self.cx.out.types,
                self.cx.out.def_ty[method as usize],
                &targs,
            );
            let View::FnItem(_, sig, _) = self.view(item) else {
                return Err(self.error(node, UNSUPPORTED));
            };
            let signature = self.instantiate_call(node, sig);
            let View::Function { result, .. } = self.view(signature) else {
                return Err(self.error(node, UNSUPPORTED));
            };
            // The assumption decides the inputs, then the output
            // normalizes ([`Body::trait_method_call_at`]'s order).
            self.progress_goals_for(args)?;
            let own = self.projections_in(first..self.inf.projections.len(), signature);
            if !own.is_empty() {
                self.normalize_projections()?;
                self.reject_unnormalizable(&own, node)?;
            }
            let View::Tuple(items) = self.view(args) else {
                return Ok(None);
            };
            if is_async {
                let callee = item;
                self.fact(node, PFact::AsyncCall { callee, signature });
            }
            let types = &self.cx.out.types;
            let inputs: Vec<T> = (0..self.inf.child_count(items, types))
                .map(|at| self.inf.child(items, types, at))
                .collect();
            // A quantified bound's own regions bind the signature (`F:
            // Fn(&L) -> &L` called on a local's borrow), as an object's
            // binder lifetimes do, which its selection opened `'static`
            // (PA33 audit: `f(&x)` for `f: &dyn Fn(&u8) -> u8`).
            if let Some(sig) = self.object_binder_sig(node, subject, kind as u8, (args, result))? {
                return Ok(Some((T::canon(sig), (kind as u8, derefs, subject))));
            }
            let sig = match self.quantified_sig(&inputs, result) {
                Some(sig) => sig,
                None => {
                    // The caller's lifetimes lie outside the signature's
                    // binder (`F: Fn(&'x u8) -> &'x u8`).
                    let mut below = |t: T| match self.resolve(t) {
                        Some(c) => T::canon(self.cx.out.types.shift(c, 1)),
                        None => t,
                    };
                    let inputs: Vec<T> = inputs.iter().map(|&t| below(t)).collect();
                    let result = below(result);
                    self.inf.function(0, &inputs, result, false)
                }
            };
            return Ok(Some((sig, (kind as u8, derefs, subject))));
        }
        Ok(None)
    }

    /// The signature of call `node` of kind `kind` on object `subject`
    /// whose own binder has lifetimes: its callable principal's, under
    /// that binder ([`Cx::source_object_sig`](super::Cx)), which the
    /// goal's inputs `args` and the method's output `result` meet (their
    /// regions are the region checker's); `None` for another subject.
    fn object_binder_sig(
        &mut self,
        node: NodeId,
        subject: T,
        kind: u8,
        (args, result): (T, T),
    ) -> TResult<Option<TyId>> {
        let Some(subject) = subject.as_canon() else {
            return Ok(None);
        };
        let TyKind::Dynamic { shape, .. } = self.cx.out.types.kind(subject) else {
            return Ok(None);
        };
        let binders = self.cx.out.types.dyn_shape(shape).binders;
        if binders == 0 {
            return Ok(None);
        }
        let Some((_, sig)) = self
            .cx
            .source_object_sig(subject)
            .filter(|&(own, _)| own == kind)
        else {
            return Ok(None);
        };
        let TyKind::Function {
            params,
            result: output,
            ..
        } = self.cx.out.types.kind(sig)
        else {
            return Ok(None);
        };
        let opened = vec![Region::STATIC; binders as usize];
        let types = &mut self.cx.out.types;
        let inputs: Vec<TyId> = types.list(params).to_vec();
        let inputs: Vec<TyId> = inputs
            .into_iter()
            .map(|t| types.open_binder(t, &opened))
            .collect();
        let (inputs, output) = (types.tuple(&inputs), types.open_binder(output, &opened));
        self.unify(node, args, T::canon(inputs))?;
        self.unify(node, result, T::canon(output))?;
        Ok(Some(sig))
    }
}
