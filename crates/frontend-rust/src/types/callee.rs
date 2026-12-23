//! What a call's `callee` value is: its subject behind references, and the
//! signature a callable bound, an object or a callable trait gives it (PA24).

use super::TResult;
use super::body::Body;
use super::control::NO_SIGNATURE;
use super::infer::{T, View};
use super::ty::{self, TyId, TyKind};
use crate::syntax::{Kind, NodeId};

/// How a value is called: the callable kind, the dereferences to its
/// subject and the subject.
pub(super) type CallForm = (u8, u8, T);

/// A call of a scalar or an aggregate.
const NOT_CALLABLE: &str = "call requires a known function type";

impl Body<'_, '_> {
    /// The type under a callee's references and their count
    /// ([`Body::callable_callee`]).
    pub(super) fn callee_subject(&mut self, callee: T) -> Option<(TyId, u8)> {
        let (subject, derefs) = self.behind_callee(callee)?;
        Some((self.complete(subject)?, derefs))
    }

    /// [`Body::callee_subject`], the type maybe an opaque application over
    /// arguments still open (`f(1)(2)` for `fn f<T>(t: T) -> impl Fn(T)`)
    /// or an object whose output is (`dyn Fn(u8) -> _`), whose bounds give
    /// the call as a known one's do. An object's own lifetimes need its
    /// known signature.
    pub(super) fn open_callee_subject(&mut self, callee: T) -> Option<(T, u8)> {
        let (subject, derefs) = self.behind_callee(callee)?;
        if let Some(ty) = self.complete(subject) {
            return Some((T::canon(ty), derefs));
        }
        let subject = self.inf.shallow(subject);
        let types = &self.cx.out.types;
        let open = match self.inf.object_targs(subject, types) {
            Some((shape, _)) => types.dyn_shape(shape).binders == 0,
            None => self.inf.is_local_opaque(subject),
        };
        open.then_some((subject, derefs))
    }

    /// What `callee` is behind its references and `Box`es, and their
    /// count.
    pub(super) fn behind_callee(&mut self, callee: T) -> Option<(T, u8)> {
        let (mut inner, mut derefs) = (callee, 0u8);
        let boxed = self.cx.k.owned_box_def();
        loop {
            // alloc's `Box` dereferences as a builtin place too (PA33:
            // `counter()` for `counter: Box<dyn FnMut() -> u32>`).
            let referent = match self.view(inner) {
                View::Reference(_, _, referent) => referent,
                View::Adt(def, targs)
                    if def == boxed && self.inf.child_count(targs, &self.cx.out.types) > 0 =>
                {
                    self.inf.child(targs, &self.cx.out.types, 0)
                }
                _ => break,
            };
            if derefs == 8 {
                return None;
            }
            (inner, derefs) = (referent, derefs + 1);
        }
        Some((inner, derefs))
    }

    /// The signature and callable of call `node` of a `callee` value no
    /// single callable bound gives: [`Body::ambiguous_callee`]'s, else a
    /// source core's callable traits' ([`super::callvalue`]).
    fn open_callee(&mut self, node: NodeId, callee: T, arity: usize) -> TResult<(T, (u8, u8, T))> {
        if let Some(found) = self.ambiguous_callee(node, callee, arity) {
            return Ok(found);
        }
        if let Some(found) = self.open_opaque_callee(callee) {
            return Ok(found);
        }
        self.source_call_callee(node, callee)?
            .ok_or_else(|| self.not_callable(node, callee))
    }

    /// The error of call `node` of a `callee` that is not callable, by what
    /// it is behind its references.
    #[cold]
    pub(super) fn not_callable(&mut self, node: NodeId, mut callee: T) -> super::TypeError {
        while let View::Reference(_, _, referent) = self.view(callee) {
            callee = referent;
        }
        let words = match self.view(callee) {
            View::Prim | View::Adt(..) => NOT_CALLABLE,
            View::Tuple(c) if self.inf.child_count(c, &self.cx.out.types) == 0 => NOT_CALLABLE,
            _ => NO_SIGNATURE,
        };
        self.error(node, words)
    }

    /// A call of a `callee` value whose callable bounds of the strongest
    /// kind have several signatures (`F: Fn(u8) -> u8 + Fn(u16) -> u16`):
    /// rustc's overloaded call opens the trait over fresh inputs, whose
    /// goal the arguments select later (an unsuffixed literal selects
    /// neither and fails as its fallback's, probes `/tmp/l145/mc`). The
    /// open signature and the call's callable (kind, dereferences,
    /// subject).
    fn ambiguous_callee(
        &mut self,
        node: NodeId,
        callee: T,
        arity: usize,
    ) -> Option<(T, (u8, u8, T))> {
        let (ty, derefs) = self.callee_subject(callee)?;
        let bounds = self.cx.callable_bounds(self.def, ty, arity);
        let kind = bounds.first().filter(|_| bounds.len() > 1)?.kind;
        let inputs: Vec<T> = (0..arity)
            .map(|_| self.inf.new_var(super::infer::VarKind::General))
            .collect();
        let output = self.inf.new_var(super::infer::VarKind::General);
        let sig = self.inf.function(0, &inputs, output, false);
        let def = self.cx.callable_trait(kind);
        self.push_goal(super::objcoerce::goal(
            def,
            vec![T::canon(ty), sig],
            node,
            None,
        ));
        self.ambiguous_calls
            .insert(node.index(), bounds.iter().map(|c| c.sig).collect());
        Some((sig, (kind, derefs, T::canon(ty))))
    }

    /// The signature call `node`'s fact records: an ambiguous callable
    /// call's ([`Body::ambiguous_callee`]) is the selected bound's, whose
    /// binder the region walk opens as a bound's (its arguments' regions
    /// are not the inputs'), else `signature`.
    pub(super) fn selected_callable(&mut self, node: NodeId, signature: TyId) -> TyId {
        let Some(candidates) = self.ambiguous_calls.get(&node.index()) else {
            return signature;
        };
        let types = &mut self.cx.out.types;
        let erased = |types: &mut ty::Types, sig: TyId| -> Option<(Vec<TyId>, TyId)> {
            let TyKind::Function { params, result, .. } = types.kind(sig) else {
                return None;
            };
            let params: Vec<TyId> = types.list(params).to_vec();
            let params = params.into_iter().map(|p| types.erase_regions(p)).collect();
            Some((params, types.erase_regions(result)))
        };
        let own = erased(types, signature);
        candidates
            .iter()
            .copied()
            .find(|&c| erased(types, c) == own)
            .unwrap_or(signature)
    }

    /// The signature, callable (kind, dereferences, subject) and bound of
    /// call `node` of a `callee` value of arity `arity`, after its
    /// overloaded `steps`: a callable bound's, else (bounds of one kind
    /// and several signatures, a source core's callable traits)
    /// [`Body::open_callee`]'s. An `FnMut` call steps through `DerefMut`
    /// and its callee's overloaded indexes `IndexMut` instead (rustc's
    /// `apply_adjustments` `autoborrow_mut`: `fs[0]()`).
    pub(super) fn value_callee(
        &mut self,
        node: NodeId,
        callee: T,
        steps: &[usize],
        arity: usize,
    ) -> TResult<(T, CallForm, Option<super::callable::Callable>)> {
        let (sig, call, bound) = match self.callable_callee(callee, arity) {
            Some((c, derefs)) => {
                let call = (c.kind, derefs, T::canon(c.subject));
                (T::canon(c.sig), call, Some(c))
            }
            None => {
                let (sig, call) = self.open_callee(node, callee, arity)?;
                (sig, call, None)
            }
        };
        if call.0 == 1 {
            if !steps.is_empty() {
                self.mutable_steps(node, steps)?;
            }
            if !self.place_calls_empty()
                && let Kind::Call { callee, .. } = self.ast.node(node).kind
            {
                self.index_mutably_as(callee, false)?;
            }
        }
        Ok((sig, call, bound))
    }
}
