//! The semantic views' lexical and where-clause picks whose receiver the
//! body's inference already knows. The reference builds a type as soon as
//! its parts are types, so such a pick's probe steps, callee, normalized
//! result and instantiated signature are listed as the call is typed;
//! those of a receiver a variable leaves open (`R(1).f()`), or whose type
//! is one of inferred regions (`(&n).f()`), wait for the write-back
//! ([`super::semantic::DeferredPick`]).

use super::body::Body;
use super::conform::names_late;
use super::elab::signature_of;
use super::infer::{T, View};
use super::method::Cand;
use super::semantic::Origin;
use super::ty::{List, TyId, TyKind};
use crate::names::{FxMap, Ns, node_key};
use crate::syntax::{Kind, NodeId};

/// The constructor calls a trait method's receiver may be
/// ([`Body::list_built_receiver`]), each with its callee's item type and
/// instantiated signature.
#[derive(Default)]
pub(super) struct Built {
    /// The last one typed.
    pub call: Option<(NodeId, T, T)>,
    /// Those that initialize a local, by its definition (the view).
    locals: FxMap<u32, (T, T)>,
}

impl Body<'_, '_> {
    /// Interns a pick's autoref steps `probes` and adjusted receiver.
    pub(super) fn list_pick_steps(&mut self, probes: (u32, u32), adjusted: Option<T>) {
        for at in probes.0..probes.1 {
            let (step, borrow) = self.sem.probe_steps[at as usize];
            let adjusted = self.adjusted(step, borrow);
            let _ = self.complete(adjusted);
        }
        if let Some(adjusted) = adjusted {
            let _ = self.complete(adjusted);
        }
    }

    /// Whether the receiver of method call `node` has type `recv` without
    /// an inference variable standing for it: a place has the type its
    /// binding settled.
    pub(super) fn has_known_type(&mut self, node: NodeId, recv: T) -> bool {
        recv.as_canon().is_some()
            || match self.ast.node(node).kind {
                Kind::MethodCall(id) => {
                    let receiver = self.ast.method(id).receiver;
                    self.inf.shallow(recv).as_canon().is_some() && self.is_place(receiver)
                }
                _ => false,
            }
    }

    /// The type of a pick's receiver or argument `t` once its variables
    /// are bound (`R<u8>` of `R(1u8)`). A type of inferred regions itself
    /// (`&n`) waits: what its impl's header (`&'a u8`) instantiates is
    /// listed before the pick.
    pub(super) fn known_part(&mut self, t: T) -> Option<TyId> {
        let t = self.inf.shallow(t);
        let waits = t.as_canon().is_none()
            && match self.view(t) {
                View::Reference(..) => true,
                View::Adt(..) => {
                    let args = self.inf.adt_args(t, &self.cx.out.types);
                    args.is_some_and(|args| args != List::EMPTY)
                }
                _ => false,
            };
        match waits {
            true => None,
            false => self.complete(t),
        }
    }

    /// Whether pick `c` on receiver step `step`, of the method of item
    /// type `item` at `vars`, is listed as its call is typed: by value,
    /// one that settles ([`Body::settled_pick`]); by an autoref of a known
    /// type ([`Body::known_part`]), but where the type or result is an
    /// `impl` type, or the result a projection the view lists later
    /// ([`Body::waits_result`]) or, of an implementation's method, names a
    /// lifetime of the call.
    fn is_known_pick(&mut self, (c, borrow): (Cand, u8), item: TyId, step: T, vars: &[T]) -> bool {
        if borrow == 0 {
            return self.settled_pick(item, vars);
        }
        let Some(on) = self.known_part(step) else {
            return false;
        };
        let types = &self.cx.out.types;
        let TyKind::Function { result, .. } = types.kind(signature_of(types, item)) else {
            return false;
        };
        !types.has_opaques(on)
            && !types.has_opaques(result)
            && (c.origin != Origin::Lexical || !names_late(types, result, 0))
            && !self.waits_result(c.method)
    }

    /// Lists the steps and closed inputs of the pick deferred at call
    /// `node`, when it is known ([`Body::is_known_pick`]): before what its
    /// signature's projections normalize to (`x.next()` lists `&mut X`
    /// before `<X as Iterator>::Item`).
    pub(super) fn list_known_steps(
        &mut self,
        (node, c, borrow): (NodeId, Cand, u8),
        item: TyId,
        step: T,
        vars: &[T],
    ) {
        if self.sem.instance_pins.contains_key(&node.index())
            || !self.is_known_pick((c, borrow), item, step, vars)
        {
            return;
        }
        let receiver = self.sem.known_receiver;
        let Some(pick) = self.sem.deferred_picks.get_mut(&node.index()) else {
            return;
        };
        let Some(late) = pick.late else {
            return;
        };
        pick.known = Some(receiver);
        let probes = std::mem::take(&mut pick.probes);
        let adjusted = pick.adjusted.take();
        // An alias's method is its declared bound's, whose equalities come
        // first.
        let on = self.complete(step);
        self.subject_equalities(on.as_ref());
        let first = self.cx.out.types.len() as u32;
        self.list_pick_steps(probes, adjusted);
        self.note_view_only(first);
        let View::FnItem(_, signature, _) = self.view(late.callee) else {
            return;
        };
        if let View::Function { params, .. } = self.view(signature) {
            for at in 0..self.inf.child_count(params, &self.cx.out.types) {
                let input = self.inf.child(params, &self.cx.out.types, at);
                let _ = self.complete(input);
            }
        }
    }

    /// Lists the known pick at call `node` once its signature is
    /// normalized: its callee, its instantiated signature and, of a
    /// receiver that is itself known, its autoref borrow. What an
    /// argument still decides waits for the write-back.
    pub(super) fn list_known_pick(&mut self, node: NodeId) {
        let Some((late, receiver)) = self
            .sem
            .deferred_picks
            .get(&node.index())
            .and_then(|d| d.late.zip(d.known))
        else {
            return;
        };
        let callee = self.complete(late.callee);
        if let Some(item) = callee {
            self.list_use_equalities(item);
        }
        let _ = self.complete(late.receiver);
        let signature = callee.is_some() && self.complete(late.signature).is_some();
        if !receiver {
            return;
        }
        if signature {
            self.sem.deferred_picks.remove(&node.index());
            self.intern_late_call(late);
        } else if let Some(borrowed) = late.borrowed {
            let _ = self.complete(borrowed);
        }
    }

    /// Lists what the projections in the `result` of a call of trait
    /// member `callee` normalize to as the call ends (`V<u8>` for `x.w()`
    /// of `fn w(self) -> Self::O`); its signature and item follow at the
    /// write-back. Another function's (`f(x)` for `fn f<T: A>(x: T) ->
    /// T::O`) waits with them.
    pub(super) fn list_member_result(&mut self, callee: T, result: T) {
        if !self.cx.semantics || result.as_canon().is_some() || !self.trait_member_callee(callee) {
            return;
        }
        let View::FnItem(def, ..) = self.view(callee) else {
            return;
        };
        let types = &self.cx.out.types;
        let declared = signature_of(types, self.cx.out.def_ty[def as usize]);
        if matches!(types.kind(declared), TyKind::Function { result, .. }
            if types.has_projections(result))
        {
            let _ = self.complete(result);
        }
    }

    /// Notes the local a `let`'s pattern `pat` names when its initializer
    /// `init` is a constructor's call.
    pub(super) fn note_built_local(&mut self, init: NodeId, pat: NodeId) {
        if !self.cx.generic_semantics {
            return;
        }
        let pat = self.ungrouped(pat);
        if let Some((call, callee, signature)) = self.sem.built.call
            && call == self.ungrouped(init)
            && matches!(
                self.ast.node(pat).kind,
                Kind::Binding {
                    by_ref: false,
                    sub: None,
                    ..
                }
            )
            && let Some(&local) = (self.cx.def_at).get(&node_key(self.file, pat.index()))
        {
            self.sem.built.locals.insert(local, (callee, signature));
        }
    }

    /// Notes `call`, a constructor's or variant's, with its callee and
    /// signature.
    pub(super) fn note_built(&mut self, call: (NodeId, T, T)) {
        self.sem.built.call = Some(call);
    }

    /// Lists the constructor or variant whose call is the receiver of
    /// method call `node`, a trait's pick (`Array(x).wrap()`), before the
    /// pick's own types: its instantiated signature and item, once known.
    /// Those the constructor's arguments call wait for the write-back. The
    /// bound checking view does so for a local such a call initializes
    /// too.
    pub(super) fn list_built_receiver(&mut self, node: NodeId) {
        let Kind::MethodCall(id) = self.ast.node(node).kind else {
            return;
        };
        if !self.cx.semantics {
            return;
        }
        let receiver = self.ungrouped(self.ast.method(id).receiver);
        let built = match self.sem.built.call {
            Some((call, callee, signature)) if call == receiver => Some((callee, signature)),
            _ if self.sem.built.locals.is_empty() => None,
            _ => (self.cx.reference(self.file, receiver, Ns::Value))
                .and_then(|local| self.sem.built.locals.get(&local).copied()),
        };
        if let Some((callee, signature)) = built {
            let _ = self.complete(signature);
            let _ = self.complete(callee);
        }
    }
}
