//! Async closures and the async callable traits.
//!
//! `async |x| body` is a closure whose call runs nothing: it gives a
//! future made of the call's inputs and of the closure itself, whose body
//! is the written one. Its captures and its kind are those `body` would
//! give a closure of its own ([`super::capture`]); the future then holds
//!
//! - the closure by value, where its kind is `FnOnce`;
//! - a copy of it, where it only holds shared references;
//! - else `&Self` or `&mut Self`, as its kind is `Fn` or `FnMut`: it
//!   *lends* its captures to the future, so the call's borrow lasts as
//!   long as the future does.
//!
//! `AsyncFnOnce::async_call_once` consumes a closure of any kind, so a
//! closure has two futures ([`Futures`]): the one its calls give, and the
//! one that owns the closure. They are generated bodies
//! ([`super::generated`]) of the same typed `body`, whose environments
//! are the inputs, then the closure. `FnOnce::Output`, one type for every
//! ordinary call, is the second: a lending closure is no `Fn` or `FnMut`.
//!
//! No impl gives a closure, a function item or a function pointer the
//! async callable traits: the rules here do. An async closure meets them
//! up to its kind, and any other callable where it meets the ordinary
//! ones and its result is a future:
//!
//! | associated type | async closure | another callable |
//! |---|---|---|
//! | `AsyncFnOnce::Output` | the body's value | its result's `Future::Output` |
//! | `AsyncFnMut::CallRefFuture` | the call's future | its result |
//! | `AsyncFnOnce::CallOnceFuture` | the owning future | its result |

use super::body::Body;
use super::closure::{Capture, CaptureMode, Pending};
use super::generated::Generated;
use super::infer::{Projection, T, VarKind, View};
use super::solve::{Goal, Outcome};
use super::traits::Lang;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, Typed};
use crate::names::NONE;
use crate::syntax::NodeId;

const DECLARATIONS: &str = "async closures require genuine source async callable declarations";

/// The futures of an async closure, by closure id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Futures {
    /// The one a call through the closure's own kind gives.
    pub called: u32,
    /// The one that owns the closure.
    pub owning: u32,
}

/// The associated types of the async callable traits.
#[derive(Clone, Copy, Debug)]
pub struct AsyncCalls {
    output: u32,
    once_future: u32,
    ref_future: u32,
}

/// What one of them is for a callable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Given {
    Value,
    Called,
    Owning,
}

impl AsyncCalls {
    fn given(&self, def: u32) -> Option<Given> {
        Some(match def {
            _ if def == self.output => Given::Value,
            _ if def == self.ref_future => Given::Called,
            _ if def == self.once_future => Given::Owning,
            _ => return None,
        })
    }
}

impl Types {
    /// The futures of async closure type `ty`.
    pub fn futures(&self, ty: TyId) -> Option<Futures> {
        match self.kind(ty) {
            TyKind::Closure { id, .. } => self.closures.get(id as usize)?.futures,
            _ => None,
        }
    }

    /// Whether the futures async closure `id`'s calls give borrow it.
    pub fn lends(&self, id: u32) -> bool {
        let Some(futures) = self.closures[id as usize].futures else {
            return false;
        };
        let fields = self.list(self.closures[futures.called as usize].fields);
        (fields.last()).is_some_and(|&held| matches!(self.kind(held), TyKind::Reference { .. }))
    }

    /// The future `id` of an async closure over its arguments `targs`,
    /// its environment stated as [`Types::subst`] states a closure's.
    pub fn future_of(&mut self, id: u32, targs: List) -> TyId {
        let _ = self.closure_fields(id, targs);
        self.intern(TyKind::Closure {
            id,
            args: List::EMPTY,
            targs,
        })
    }
}

impl Cx<'_> {
    /// The async callable traits' associated types.
    pub(super) fn find_async_calls(&self) -> Option<AsyncCalls> {
        let traits = &self.out.traits;
        let once = traits.lang_trait(Lang::AsyncFnOnce)?;
        let exclusive = traits.lang_trait(Lang::AsyncFnMut)?;
        Some(AsyncCalls {
            output: self.assoc_role(once, "async_fn_once_output")?,
            once_future: self.assoc_role(once, "call_once_future")?,
            ref_future: self.assoc_role(exclusive, "call_ref_future")?,
        })
    }

    /// The future `which` of async closure `maker`, recorded at its first
    /// typing.
    fn future_body(&mut self, maker: u32, known: Option<u32>) -> u32 {
        if let Some(id) = known {
            return id;
        }
        let rec = self.out.closures.recs[maker as usize].clone();
        let id = self.push_closure(super::closure::ClosureRec {
            is_move: true,
            unexpected: true,
            annotated: 0,
            expected: NONE,
            expected_kind: 0,
            bound_sig: false,
            goal_sig: false,
            bound_use: NONE,
            ..rec
        });
        let shape = &mut self.out.types.closures[id as usize];
        shape.generated = Some(Generated::Async);
        shape.maker = maker;
        id
    }

    /// States the environments of the futures of async closure `id`,
    /// whose own is stated: the calls' borrows it where it `lends`.
    pub(super) fn state_futures(&mut self, id: u32, lends: bool) {
        let shape = self.out.types.closures[id as usize];
        let Some(futures) = shape.futures else {
            return;
        };
        let types = &mut self.out.types;
        let TyKind::Function { params, .. } = types.kind(shape.sig) else {
            return;
        };
        let inputs: Vec<TyId> = types.list(params).to_vec();
        let mut fields: Vec<TyId> = (inputs.into_iter())
            .map(|input| types.erase_regions(input))
            .collect();
        for (future, held) in [
            (
                futures.called,
                match lends {
                    true => types.intern(TyKind::Reference {
                        mutable: shape.kind == 1,
                        region: Region::AUTOREF,
                        referent: shape.ty,
                    }),
                    false => shape.ty,
                },
            ),
            (futures.owning, shape.ty),
        ] {
            fields.push(held);
            let list = self.out.types.intern_list(&fields);
            fields.pop();
            self.state_environment(future, list, 2);
        }
    }
}

impl Cx<'_> {
    /// Whether built-in callable `raw[0]` meets async callable goal
    /// `raw[0]: K<raw[1]>` as far as its signature and kind decide, and
    /// the type that must then be a future; `None` for another trait or
    /// `Self` ([`Body::async_callable_outcome`] in a proof).
    pub(super) fn async_callable_proves(
        &mut self,
        trait_def: u32,
        raw: &[TyId],
    ) -> Option<(bool, Option<TyId>)> {
        let kind = self.out.traits.lang_of(trait_def)?.async_callable_kind()?;
        let &[subject, args] = raw else {
            return None;
        };
        let futures = self.out.types.futures(subject);
        let ordinary = match kind {
            _ if futures.is_some() => Lang::FnOnce,
            0 => Lang::Fn,
            1 => Lang::FnMut,
            _ => Lang::FnOnce,
        };
        let ordinary = self.out.traits.lang_trait(ordinary)?;
        let holds = self.source_callable_proves(ordinary, raw)?;
        if let (Some(_), TyKind::Closure { id, .. }) = (futures, self.out.types.kind(subject)) {
            return Some((
                holds && self.out.types.closures[id as usize].kind <= kind,
                None,
            ));
        }
        let normal = &mut |out: &mut Typed, t| out.normalize(t);
        let future = self.out.call_result((subject, args), normal);
        Some((holds, future))
    }
}

/// Whether captures `captures` are only shared references, which each
/// future of an async closure can hold a copy of.
pub(super) fn are_shared(types: &Types, captures: &[Capture]) -> bool {
    captures.iter().all(|c| match c.mode {
        CaptureMode::Shared => true,
        CaptureMode::Unique | CaptureMode::Mutable => false,
        CaptureMode::ByValue => {
            matches!(types.kind(c.ty), TyKind::Reference { mutable: false, .. })
        }
    })
}

impl Body<'_, '_> {
    /// Rejects async closure `node` without the declarations it uses.
    pub(super) fn async_closure_declared(&mut self, node: NodeId) -> TResult<()> {
        let known = self.cx.suspension();
        match known.future.is_some() && known.calls.is_some() {
            true => Ok(()),
            false => Err(self.error(node, DECLARATIONS)),
        }
    }

    /// Opens the futures of async closure `id` at `node`, whose body
    /// gives `value`: the call's, and its type.
    pub(super) fn open_futures(&mut self, node: NodeId, id: u32, value: T) -> (u32, T) {
        let known = self.cx.out.types.closures[id as usize].futures;
        let called = self.cx.future_body(id, known.map(|f| f.called));
        let owning = self.cx.future_body(id, known.map(|f| f.owning));
        let futures = Futures { called, owning };
        self.cx.out.types.closures[id as usize].futures = Some(futures);
        let sig = self.inf.function(0, &[], value, false);
        for id in [called, owning] {
            self.closure_at
                .entry(id)
                .or_insert(self.closures.len() as u32);
            self.closures.push(Pending {
                id,
                sig,
                deduced: false,
                expected: None,
                yields: None,
                resume: None,
                written: None,
                vars: self.inf.var_count(),
            });
        }
        (called, self.closure_value(called, node))
    }

    /// Signature `sig` with the result `result`.
    pub(super) fn giving(&mut self, sig: T, result: T) -> T {
        let View::Function { params, .. } = self.view(sig) else {
            return sig;
        };
        let types = &self.cx.out.types;
        let inputs: Vec<T> = (0..self.inf.child_count(params, types))
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let binders = self.inf.binders(sig, types);
        self.inf.function(binders, &inputs, result, false)
    }

    /// The value an async closure's body gives where an ordinary callable
    /// bound expects the closure to give `future` (rustc's
    /// `extract_sig_from_projection_and_future_bound`).
    pub(super) fn expected_value(&mut self, future: T) -> T {
        let future = self.inf.shallow(future);
        let Some(known) = self.cx.suspension().future else {
            return self.inf.new_var(VarKind::General);
        };
        let pending: Vec<(T, T)> = (self.inf.projections.iter())
            .filter(|p| p.owner == known.future_def)
            .filter_map(|p| Some((*p.targs.first()?, p.var)))
            .collect();
        (pending.into_iter())
            .find(|&(subject, _)| self.inf.shallow(subject) == future)
            .map_or_else(|| self.inf.new_var(VarKind::General), |(_, value)| value)
    }

    /// The signature an object's `sig` expects of a closure: an async
    /// one's gives the value of `sig`'s result.
    pub(super) fn expected_body(&mut self, sig: T, is_async: bool) -> T {
        match self.view(sig) {
            View::Function { result, .. } if is_async => {
                let value = self.expected_value(result);
                self.giving(sig, value)
            }
            _ => sig,
        }
    }

    /// The owning future's type in signature `sig`'s result, where
    /// closure `id` of type `ty` is async: an ordinary call's.
    pub(super) fn owning_signature(&mut self, id: u32, ty: T, sig: T) -> T {
        let Some(futures) = self.cx.out.types.closures[id as usize].futures else {
            return sig;
        };
        let owning = self.future_type(futures.owning, ty);
        self.giving(sig, owning)
    }

    /// Future `id` of async closure type `ty`.
    fn future_type(&mut self, id: u32, ty: T) -> T {
        let targs = self.inf.closure_targs(ty, &self.cx.out.types);
        let types = &mut self.cx.out.types;
        let own = types.future_of(id, types.closures[id as usize].identity);
        self.inf.instantiate(types, own, &targs)
    }

    /// Async callable goal `targs[0]: K<targs[1]>` of a built-in callable
    /// type; `None` for another trait or `Self`.
    pub(super) fn async_callable_outcome(
        &mut self,
        trait_def: u32,
        targs: &[T],
        (node, depth): (Option<NodeId>, u32),
    ) -> TResult<Option<Outcome>> {
        let lang = self.cx.out.traits.lang_of(trait_def);
        let Some(kind) = lang.and_then(Lang::async_callable_kind) else {
            return Ok(None);
        };
        let (Some(&subject), Some(&args)) = (targs.first(), targs.get(1)) else {
            return Ok(None);
        };
        if matches!(self.view(subject), View::Var(_)) {
            return Ok(Some(Outcome::Ambiguous));
        }
        let Some((sig, closure)) = self.builtin_callable_sig(subject) else {
            return Ok(None);
        };
        self.settle_input_projections(args);
        let Some(future) = self.builtin_callable_inputs(sig, args) else {
            return Ok(Some(Outcome::Failed));
        };
        if let Some(id) = closure
            && !self.inf.probing()
        {
            let at = node.unwrap_or(self.root);
            let need = (id, kind, self.file, at.index());
            self.cx.out.closures.needs.push(need);
        }
        let Some(known) = self.cx.suspension().future else {
            return Ok(Some(Outcome::Failed));
        };
        let met = self.select_goal(known.future_def, &[future], depth + 1, None)?;
        // One waiting on a projection (`impl<P: DerefMut<Target: Future>>
        // Future for Pin<P>`) is a goal of its own.
        let (Outcome::Ambiguous, Some(node)) = (met, node) else {
            return Ok(Some(met));
        };
        self.push_goal(Goal {
            def: known.future_def,
            targs: Box::new([future]),
            node,
            regions: None,
            serial: 0,
            group: self.inf.goal_serial + 1,
            binder: 0,
            elaborated: false,
        });
        Ok(Some(Outcome::Proved))
    }

    /// The async callable projection `p` of built-in callable `self_ty`.
    pub(super) fn async_callable_projection(&mut self, p: &Projection, self_ty: T) -> Option<T> {
        let lang = self.cx.out.traits.lang_of(p.owner)?;
        lang.async_callable_kind()?;
        let given = self.cx.suspension().calls?.given(p.def)?;
        let args = *p.targs.get(1)?;
        let (sig, closure) = self.builtin_callable_sig(self_ty)?;
        let future = self.builtin_callable_inputs(sig, args)?;
        let futures = closure.and_then(|id| self.cx.out.types.closures[id as usize].futures);
        match (given, futures) {
            (Given::Value, Some(futures)) => {
                let held = self.future_type(futures.called, self_ty);
                let sig = self.closure_sig_of(futures.called, held);
                match self.view(sig) {
                    View::Function { result, .. } => Some(result),
                    _ => None,
                }
            }
            (Given::Called, Some(futures)) => Some(self.future_type(futures.called, self_ty)),
            (Given::Value, None) => {
                let output = self.cx.suspension().future?.output;
                Some(
                    self.inf
                        .instantiate(&mut self.cx.out.types, output, &[future]),
                )
            }
            _ => Some(future),
        }
    }

    /// Whether built-in callable `self_ty` meets async callable
    /// projection `p`'s application.
    pub(super) fn async_callable_candidate(&mut self, p: &Projection, self_ty: T) -> bool {
        let lang = self.cx.out.traits.lang_of(p.owner);
        if lang.and_then(Lang::async_callable_kind).is_none() {
            return false;
        }
        let (Some(&args), Some((sig, _))) = (p.targs.get(1), self.builtin_callable_sig(self_ty))
        else {
            return false;
        };
        self.inf.probe();
        let hit = self.builtin_callable_inputs(sig, args).is_some();
        self.inf.rollback();
        hit
    }
}

impl Typed {
    /// Closure `id`'s signature as its body has it: an async closure's
    /// gives the value its call's future does.
    pub fn written_signature(&self, id: u32) -> TyId {
        match self.closures.recs[id as usize].written {
            NONE => self.types.closures[id as usize].sig,
            written => written,
        }
    }

    /// Whether closure `id` is the future that owns an async closure: the
    /// second body made of one written body, which the checks of written
    /// code leave out.
    pub fn owns_closure(&self, id: u32) -> bool {
        match self.types.closures[id as usize].maker {
            NONE => false,
            maker => {
                let futures = self.types.closures[maker as usize].futures;
                futures.is_some_and(|f| f.owning == id)
            }
        }
    }

    /// Async callable projection `def` of trait `owner` over `targs` for
    /// a built-in callable, its regions erased.
    pub(super) fn async_call_projection(
        &mut self,
        def: u32,
        owner: u32,
        targs: List,
        normal: super::callsource::Normal<'_>,
    ) -> Option<TyId> {
        self.traits.lang_of(owner)?.async_callable_kind()?;
        let given = self.suspension.calls?.given(def)?;
        let &[subject, args, ..] = self.types.list(targs) else {
            return None;
        };
        if let TyKind::Closure { id, targs, .. } = self.types.kind(subject)
            && let Some(futures) = self.types.closures.get(id as usize)?.futures
        {
            // At a use whose regions are marked, the value's are the
            // closure's, the late-bound ones its given inputs'.
            if given == Given::Value
                && let Some((id, targs, sig)) = self.marked_body(subject)
                && let TyKind::Tuple(items) = self.types.kind(args)
            {
                let items = self.types.list(items).to_vec();
                let sig = self.types.applied(id, targs, sig);
                return self.types.opened_result(sig, &items);
            }
            let called = self.types.future_of(futures.called, targs);
            return match given {
                Given::Value => Some(self.types.generated_types(called)?.1),
                Given::Called => Some(called),
                Given::Owning => Some(self.types.future_of(futures.owning, targs)),
            };
        }
        let future = self.call_result((subject, args), normal)?;
        if given != Given::Value {
            return Some(future);
        }
        let output = self.suspension.future?.output;
        Some(self.types.subst(
            output,
            Subst {
                regions: None,
                types: &[future],
            },
        ))
    }
}
