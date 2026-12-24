//! Generated bodies: the state machines rustc makes of async blocks and
//! functions, `gen` blocks and `#[coroutine]` closures.
//!
//! A generated body is a closure no call reaches. Its anonymous type is
//! a [`TyKind::Closure`] whose shape names what it is
//! ([`ClosureShape::generated`](super::ty::ClosureShape::generated)): its
//! signature takes a coroutine's resume input and returns the body's
//! value, its environment holds the captures, and its yielded type is
//! stated beside them. The typer, capture analysis, the region walk and
//! instantiation therefore treat it as any closure; only what a `yield`
//! or `.await` means, and which traits the type implements, differ:
//!
//! | body | implements | value | yields |
//! |---|---|---|---|
//! | `async` | `Future` | `Output` | nothing |
//! | `gen` | `Iterator`, `FusedIterator` | `()` | `Item` |
//! | `#[coroutine]` | `Coroutine<R>` | `Return` | `Yield` |
//!
//! No impl declares them: the goal and projection rules here decide
//! them, as [`super::callsource`]'s decide a closure's callable traits.
//!
//! `x.await` is rustc's
//!
//! ```text
//! match IntoFuture::into_future(x) {
//!     mut future => loop {
//!         match Future::poll(Pin::new_unchecked(&mut future), context) {
//!             Poll::Ready(value) => break value,
//!             Poll::Pending => yield,
//!         }
//!     }
//! }
//! ```
//!
//! whose `into_future` call is the node's `Method` and `Call` facts and
//! whose `poll` call is its [`Fact::Poll`](super::Fact::Poll); the later
//! phases read the variants from [`super::Typed::suspension`].

use super::body::{Body, Expect, PFact};
use super::closure::Pending;
use super::features::Feature;
use super::infer::{T, VarKind, View};
use super::regionfold::{RegionFold, fold_regions};
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{self, List, Region, Subst, TyId, TyKind, Types};
use super::{Cx, TResult, TypeError};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{BlockFlavor, Kind, ListId, NodeId};

const GEN_GATE: &str = "generator blocks require gen_blocks";
const GEN_DECLARATIONS: &str =
    "generator block requires actual Iterator and FusedIterator declarations";
const NO_ITEM: &str = "generator without a yield requires its empty item type";
const COROUTINE_DECLARATIONS: &str = "generated coroutine requires genuine source declarations";
const COROUTINE_INPUTS: &str = "coroutine accepts at most one resume parameter";
const COROUTINE_ASYNC: &str = "coroutine requires its authored closure";
const STATIC_CLOSURE: &str = "coroutine closures require generated coroutine lowering";
const FUTURE_DECLARATIONS: &str = "async signatures require genuine source Future declarations";
const YIELD_OUTSIDE: &str = "yield requires an actual generated body";
const INTO_FUTURE: &str = "await requires its actual IntoFuture::into_future role";
const AWAIT_OUTSIDE: &str = "await is only allowed inside an async body";

/// What a generated body is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generated {
    /// An async block's or function's.
    Async,
    /// A `gen` block's.
    Gen,
    /// A `#[coroutine]` closure's, a `static` one immovable.
    Coroutine { immovable: bool },
}

/// The metadata flavour byte of an async closure, whose futures' types
/// follow.
pub const ASYNC_CLOSURE: u8 = 5;
/// Its flag: the body is a function's own (version 41), as the compiler's
/// `async_drop_in_place` is recognized by.
pub const FUNCTION_BODY: u8 = 0x80;
/// Another: the closure is `#[rustc_inherit_overflow_checks]` (version
/// 41).
pub const INHERITS: u8 = 0x40;

impl Generated {
    /// Its metadata flavour byte, 0 an ordinary closure's
    /// ([`crate::metadata`]'s closures section).
    pub fn flavor(kind: Option<Generated>) -> u8 {
        match kind {
            None => 0,
            Some(Generated::Async) => 1,
            Some(Generated::Gen) => 2,
            Some(Generated::Coroutine { immovable: false }) => 3,
            Some(Generated::Coroutine { immovable: true }) => 4,
        }
    }

    /// The flavour [`Generated::flavor`] writes as `byte`.
    pub fn of_flavor(byte: u8) -> Option<Option<Generated>> {
        Some(match byte {
            0 => None,
            1 => Some(Generated::Async),
            2 => Some(Generated::Gen),
            3 => Some(Generated::Coroutine { immovable: false }),
            4 => Some(Generated::Coroutine { immovable: true }),
            _ => return None,
        })
    }

    /// Whether the body may hold references into its own frame: it is
    /// not `Unpin`, and nothing moves it once resumed.
    pub fn is_immovable(self) -> bool {
        matches!(
            self,
            Generated::Async | Generated::Coroutine { immovable: true }
        )
    }

    /// Whether its type implements `trait_def` by rule.
    pub(super) fn implements_trait(self, traits: &super::traits::Traits, trait_def: u32) -> bool {
        traits
            .lang_of(trait_def)
            .is_some_and(|lang| self.implements(lang))
    }

    /// Whether language trait `lang` is one its type implements by rule.
    fn implements(self, lang: Lang) -> bool {
        match self {
            Generated::Async => lang == Lang::Future,
            Generated::Gen => matches!(lang, Lang::Iterator | Lang::FusedIterator),
            Generated::Coroutine { .. } => lang == Lang::Coroutine,
        }
    }
}

/// The innermost generated body around the node being typed: what a
/// `yield` gives and takes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Suspends {
    kind: Generated,
    yields: T,
    resume: T,
}

/// The `Future` protocol an `.await` drives.
#[derive(Clone, Copy, Debug)]
pub struct AwaitProtocol {
    pub future_def: u32,
    pub poll: u32,
    /// The trait declaring `into_future`, and that member, if the source
    /// has the role: only an `.await` needs it.
    pub into: Option<(u32, u32)>,
    /// `Poll`'s variants ([`super::adt::Adts::variants`] indices).
    pub ready: u32,
    pub pending: u32,
    /// `poll`'s declared context, `&mut Context<'_>`.
    pub context: TyId,
    /// The declared `Self::Output`.
    pub output: TyId,
}

/// A trait whose member resumes a generated body, and the two variants
/// of that member's result: the one a suspension gives, then the one the
/// body's completion does.
#[derive(Clone, Copy, Debug)]
pub struct ResumeProtocol {
    pub member: u32,
    pub suspended: u32,
    pub complete: u32,
}

/// The source declarations the crate's generated bodies use.
#[derive(Clone, Copy, Debug, Default)]
pub struct Suspension {
    pub future: Option<AwaitProtocol>,
    pub iterator: Option<ResumeProtocol>,
    pub coroutine: Option<ResumeProtocol>,
    /// The async callable traits' declarations.
    pub calls: Option<super::asyncclosure::AsyncCalls>,
}

impl Suspension {
    /// The protocol resuming a body of kind `kind`.
    pub fn resumes(&self, kind: Generated) -> Option<ResumeProtocol> {
        match kind {
            Generated::Async => self.future.map(|f| ResumeProtocol {
                member: f.poll,
                suspended: f.pending,
                complete: f.ready,
            }),
            Generated::Gen => self.iterator,
            Generated::Coroutine { .. } => self.coroutine,
        }
    }
}

impl super::Typed {
    /// The type by which its protocol's member takes generated body type
    /// `ty`, regions erased, or [`NONE`] without the protocol.
    pub fn resume_receiver(&mut self, ty: TyId) -> TyId {
        let protocol = (self.types.generated(ty)).and_then(|kind| self.suspension.resumes(kind));
        let member = protocol.map_or(NONE, |p| p.member);
        let Some(item) = self.def_type(member) else {
            return NONE;
        };
        let TyKind::FnItem { sig, .. } = self.types.kind(item) else {
            return NONE;
        };
        let TyKind::Function { params, .. } = self.types.kind(sig) else {
            return NONE;
        };
        let Some(&receiver) = self.types.list(params).first() else {
            return NONE;
        };
        let s = Subst {
            regions: None,
            types: &[ty],
        };
        let receiver = self.types.subst(receiver, s);
        self.types.erase_regions(receiver)
    }
}

impl Types {
    /// What generated body closure type `ty` is of, if any.
    pub fn generated(&self, ty: TyId) -> Option<Generated> {
        match self.kind(ty) {
            TyKind::Closure { id, .. } => self.closures.get(id as usize)?.generated,
            _ => None,
        }
    }

    /// `ty` of closure `id`'s shape under the application's arguments
    /// `targs`.
    pub(super) fn applied(&mut self, id: u32, targs: List, ty: TyId) -> TyId {
        if targs == self.closures[id as usize].identity {
            return ty;
        }
        let args = self.list(targs).to_vec();
        self.subst(
            ty,
            Subst {
                regions: None,
                types: &args,
            },
        )
    }

    /// The signature generated body `id` of type `ty` is resumed with:
    /// its whole environment, which its resumer passes by address, and
    /// its input (a poll's context, a coroutine's resume value), giving
    /// what its protocol's member does.
    pub(super) fn resumed_signature(
        &mut self,
        adts: &super::adt::Adts,
        known: &Suspension,
        id: u32,
        ty: TyId,
    ) -> TyId {
        let shape = self.closures[id as usize];
        let (Some(kind), TyKind::Function { params, result, .. }) =
            (shape.generated, self.kind(shape.sig))
        else {
            return NONE;
        };
        // Nothing resumes a body of a source core without its protocol: its
        // checks read it as a function of its environment.
        let Some(protocol) = known.resumes(kind) else {
            return self.function(0, &[ty], result, false);
        };
        let mut inputs = vec![ty];
        let values = match kind {
            Generated::Async => {
                let context = known.future.map_or(ty::UNIT, |f| f.context);
                inputs.push(self.erase_regions(context));
                vec![result]
            }
            Generated::Gen => vec![shape.yields],
            Generated::Coroutine { .. } => {
                inputs.push(self.list(params).first().copied().unwrap_or(ty::UNIT));
                vec![shape.yields, result]
            }
        };
        let adt = adts.variants[protocol.complete as usize].adt;
        let targs = self.intern_list(&values);
        let TyKind::Adt { def, .. } = self.kind(adts.adts[adt as usize].ty) else {
            return NONE;
        };
        let wrapped = self.intern(TyKind::Adt {
            def,
            args: List::EMPTY,
            targs,
        });
        self.function(0, &inputs, wrapped, false)
    }

    /// The resume input of generated body type `ty`, `()` without one.
    pub fn resume_input(&mut self, ty: TyId) -> Option<TyId> {
        let TyKind::Closure { id, targs, .. } = self.kind(ty) else {
            return None;
        };
        let shape = self.closures.get(id as usize).filter(|s| s.sig != NONE)?;
        let TyKind::Function { params, .. } = self.kind(shape.sig) else {
            return None;
        };
        match self.list(params).first().copied() {
            Some(input) => Some(self.applied(id, targs, input)),
            None => Some(ty::UNIT),
        }
    }

    /// The yielded and completed types of generated body type `ty`.
    pub fn generated_types(&mut self, ty: TyId) -> Option<(TyId, TyId)> {
        let TyKind::Closure { id, targs, .. } = self.kind(ty) else {
            return None;
        };
        let shape = *self.closures.get(id as usize).filter(|s| s.sig != NONE)?;
        shape.generated?;
        let TyKind::Function { result, .. } = self.kind(shape.sig) else {
            return None;
        };
        let yields = match shape.yields {
            NONE => ty::UNIT,
            yields => self.applied(id, targs, yields),
        };
        Some((yields, self.applied(id, targs, result)))
    }

    /// Writes generated body `id`'s row in the types view: an async
    /// body's as its `future`, whose fields are no part of its type yet.
    pub(super) fn write_generated(
        &self,
        id: u32,
        targs: List,
        names: &super::ty::ParamNames,
        out: &mut String,
    ) {
        use std::fmt::Write as _;
        let shape = &self.closures[id as usize];
        let future = names.futures.get(&id).copied().unwrap_or(id);
        let _ = match shape.generated {
            Some(Generated::Async) => write!(out, "future opaque={future}  arguments=["),
            Some(Generated::Gen) => write!(out, "generator id={id} arguments=["),
            _ => write!(out, "coroutine id={id} arguments=["),
        };
        self.write_mixed(&[], self.list(targs), names, out);
        out.push(']');
    }
}

impl super::Typed {
    /// The types view's numbers of the `async` bodies' futures: an `async
    /// fn`'s is its declared future's, a block's follows the declarations
    /// in source order.
    pub(super) fn future_numbers(&self) -> FxMap<u32, u32> {
        let mut numbers: FxMap<u32, u32> = (self.async_fns.values())
            .map(|f| (f.closure, f.opaque))
            .collect();
        let mut next = self.opaques.decls.len() as u32;
        for (id, shape) in self.types.closures.iter().enumerate() {
            let id = id as u32;
            if shape.generated == Some(Generated::Async) && !numbers.contains_key(&id) {
                numbers.insert(id, next);
                next += 1;
            }
        }
        numbers
    }

    /// The number of each `.await` by node key: the bodies' in the order
    /// their typing ends (an inner body's before its enclosing one's),
    /// each body's in evaluation order. Nodes are numbered parts first,
    /// so a body's awaits are the last unnumbered ones within its span.
    pub(super) fn await_plans(&self, k: &crate::names::Crate) -> FxMap<u64, u32> {
        let awaits = (self.facts.iter())
            .filter(|(_, fact)| matches!(fact, super::Fact::Poll { .. }))
            .map(|&(key, _)| (key, false));
        let bodies = (self.closures.recs.iter())
            .map(|rec| (crate::names::node_key(rec.file, rec.body), true));
        let mut nodes: Vec<(u64, bool)> = awaits.chain(bodies).collect();
        nodes.sort_unstable();
        let span = |key: u64| {
            let ast = &k.files[(key >> 32) as usize].ast;
            ast.node(NodeId::from_index(key as u32)).span
        };
        let (mut plans, mut open) = (FxMap::default(), Vec::<u64>::new());
        for (key, body) in nodes {
            if !body {
                open.push(key);
                continue;
            }
            let lo = span(key).lo;
            let from = open.partition_point(|&a| a >> 32 != key >> 32 || span(a).lo < lo);
            for at in open.drain(from..) {
                let number = plans.len() as u32;
                plans.insert(at, number);
            }
        }
        plans
    }

    /// Whether the rules here decide `self_ty: trait_def`: a generated
    /// body implements its own traits, is `Unpin` unless immovable, and
    /// is neither `Copy` nor `Clone`. `None` for another type or trait.
    pub(super) fn generated_holds(&self, trait_def: u32, self_ty: TyId) -> Option<bool> {
        let kind = self.types.generated(self_ty)?;
        generated_rule(kind, self.traits.lang_of(trait_def)?)
    }

    /// The built-in projection `def` of trait `owner` over `targs`
    /// (`Self` first) of a generated body's type; `None` for another.
    pub(super) fn generated_projection(
        &mut self,
        def: u32,
        owner: u32,
        targs: List,
    ) -> Option<TyId> {
        let &self_ty = self.types.list(targs).first()?;
        let kind = self.types.generated(self_ty)?;
        let given = self.given_item(kind, owner, def)?;
        let (yields, output) = self.types.generated_types(self_ty)?;
        let value = match given {
            Exchange::Completed => output,
            _ => yields,
        };
        Some(match self.marks_values {
            true => self.mark_value(self_ty, given, value),
            false => value,
        })
    }

    /// The type coroutine `self_ty` is resumed with, its regions marked,
    /// where the use's proof meets `self_ty: Coroutine<R>`.
    pub(super) fn marked_resume(&mut self, trait_def: u32, self_ty: TyId) -> Option<TyId> {
        if !self.marks_values || self.traits.lang_of(trait_def) != Some(Lang::Coroutine) {
            return None;
        }
        let input = self.types.resume_input(self_ty)?;
        Some(self.mark_value(self_ty, Exchange::Resumed, input))
    }

    /// `value`, what body type `self_ty` exchanges with its resumer as
    /// `given`, its regions marked ([`ValueRegion`]).
    fn mark_value(&mut self, self_ty: TyId, given: Exchange, value: TyId) -> TyId {
        let TyKind::Closure { id, args, .. } = self.types.kind(self_ty) else {
            return value;
        };
        // The future of an async closure's call names its value's regions
        // last.
        if given == Exchange::Completed
            && args != List::EMPTY
            && self.types.closures[id as usize].is_call_future()
        {
            let mut own = Trailing {
                regions: self.types.list(args).to_vec(),
                at: 0,
            };
            fold_regions(&mut self.types, value, 0, &mut own);
            let named = own.at;
            own.at = own.regions.len().saturating_sub(named);
            return fold_regions(&mut self.types, value, 0, &mut own);
        }
        let held = self.closures.recs[id as usize].is_imported().then(|| {
            let environment = self.types.list(args).iter().map(|&r| Region::from_raw(r));
            ValueRegion::Held {
                environment: environment.collect(),
            }
        });
        let mut mark = Mark {
            marks: &mut self.value_regions,
            source: held.ok_or((id, given)),
            at: 0,
            late: &[],
        };
        fold_regions(&mut self.types, value, 0, &mut mark)
    }

    /// The signature in-crate closure type `subject` is called with, its
    /// regions marked ([`ValueRegion`]) but the late-bound ones, which
    /// its binder binds: its inputs' in order as one exchange, then its
    /// result's. An async closure gives the future that owns it.
    pub(super) fn marked_signature(&mut self, subject: TyId) -> Option<TyId> {
        let (id, targs, sig) = self.marked_body(subject)?;
        let sig = match self.types.closures[id as usize].futures {
            Some(futures) => self.marked_future(id, futures.owning, sig),
            None => sig,
        };
        Some(self.types.applied(id, targs, sig))
    }

    /// Closure type `subject`'s number, its arguments, and the signature
    /// its body has ([`Self::written_signature`]) marked.
    pub(super) fn marked_body(&mut self, subject: TyId) -> Option<(u32, List, TyId)> {
        let TyKind::Closure { id, targs, .. } = self.types.kind(subject) else {
            return None;
        };
        let shape = self.types.closures.get(id as usize)?;
        let called = self.marks_values && shape.sig != NONE && shape.generated.is_none();
        if !called || self.closures.recs[id as usize].is_imported() {
            return None;
        }
        let TyKind::Function {
            binders,
            params,
            result,
            ..
        } = self.types.kind(self.written_signature(id))
        else {
            return None;
        };
        // The lifetimes typing left out of an aggregate (`|data| St { data
        // }`) count among the regions, as the region walk's do.
        let params: Vec<TyId> = (self.types.list(params).to_vec().into_iter())
            .map(|t| super::quantified::fill_static(self, t))
            .collect();
        let result = super::quantified::fill_static(self, result);
        let sig = (self.types).function(u32::from(binders), &params, result, false);
        let (count, late) = self.late_regions(id, sig);
        let mut mark = Mark {
            marks: &mut self.value_regions,
            source: Err((id, Exchange::Resumed)),
            at: 0,
            late: &late,
        };
        let params: Vec<TyId> = (params.into_iter())
            .map(|t| fold_regions(&mut self.types, t, 0, &mut mark))
            .collect();
        (mark.late, mark.at) = (&late[late.len().min(mark.at as usize)..], 0);
        mark.source = Err((id, Exchange::Completed));
        let result = fold_regions(&mut self.types, result, 0, &mut mark);
        let sig = self.types.function(count, &params, result, false);
        Some((id, targs, sig))
    }

    /// Marked signature `sig` of async closure `id` ([`Self::marked_body`])
    /// giving instead `future`, which owns the closure: its type names the
    /// regions of the inputs and the value's, those the region walk cannot
    /// read off the closure ([`crate::regions::rty::Origin`]).
    fn marked_future(&mut self, id: u32, future: u32, sig: TyId) -> TyId {
        use crate::regions::rty;
        let TyKind::Function {
            binders,
            params,
            result,
            ..
        } = self.types.kind(sig)
        else {
            return sig;
        };
        let mut regions: Vec<u32> = Vec::new();
        let params = self.types.list(params).to_vec();
        for &part in params.iter().chain([&result]) {
            let mut budget = 1u32 << 16;
            rty::visit_origins(&self.types, part, 0, &mut budget, &mut |r, origin| {
                if origin == rty::Origin::Call {
                    regions.push(r.raw());
                }
            });
        }
        let future = TyKind::Closure {
            id: future,
            args: self.types.intern_list(&regions),
            targs: self.types.closures[id as usize].identity,
        };
        let future = self.types.intern(future);
        (self.types).function(u32::from(binders), &params, future, false)
    }

    /// The late-bound regions of closure `id`'s signature `sig`, as the region
    /// walk binds them: how many, and each region's index by its position
    /// among the signature's. They are its binder's (a quantified source
    /// bound's at [`super::quantified::QDEPTH`]), else the inferred ones
    /// where its expectation's signature has its binder's, else those of
    /// its annotated inputs.
    fn late_regions(&mut self, id: u32, sig: TyId) -> (u32, Vec<Option<u32>>) {
        let rec = &self.closures.recs[id as usize];
        let (expected, unexpected, annotated) = (rec.expected, rec.unexpected, rec.annotated);
        let (bound_sig, goal_sig) = (rec.bound_sig, rec.goal_sig);
        let (binders, inputs, own) = signature_regions(&mut self.types, sig);
        let stated = match expected {
            NONE => (binders, own.clone()),
            _ => {
                let (binders, _, regions) = signature_regions(&mut self.types, expected);
                (binders, regions)
            }
        };
        let mut count = stated.0;
        let mut late = Vec::with_capacity(own.len());
        for (at, &(r, depth)) in own.iter().enumerate() {
            // A written input's own.
            let input = inputs.partition_point(|&end| end <= at);
            if unexpected && binders == 0 {
                let free = input < inputs.len() && r.as_var().is_some();
                let bound = free && annotated >> input.min(31) & 1 != 0;
                late.push(bound.then_some(count));
                count += u32::from(bound);
                continue;
            }
            // A written part may state the expectation's own already
            // (`|n| -> Result<_, ()>`'s `_`, of a quantified source bound),
            // and a signature the expectation gave keeps the binder. A
            // lifetime outside it in what a use's bound gave is the use's
            // to infer, as the region walk has it.
            let given = bound_sig
                || goal_sig && input < inputs.len() && annotated >> input.min(31) & 1 == 0;
            let states = r.as_var().is_some()
                || super::quantified::is_local(r)
                || given && matches!(r.as_bound(), Some((d, _)) if d > depth);
            let given = match expected == NONE || states {
                true => stated.1.get(at),
                false => own.get(at).filter(|_| binders > 0),
            };
            let index = match given.and_then(|&(g, d)| Some((g.as_bound()?, d))) {
                Some(((d, j), at)) if d == at && at == depth && j < stated.0 => Some(j),
                Some(((d, j), _)) if d >= super::quantified::QDEPTH => Some(stated.0 + j),
                _ => None,
            };
            count = count.max(index.map_or(0, |j| j + 1));
            late.push(index);
        }
        (count, late)
    }

    /// `<C as FnOnce<A>>::Output` of closure `C`, its regions marked, the
    /// late-bound ones `A`'s.
    pub(super) fn marked_output(&mut self, owner: u32, targs: List) -> Option<TyId> {
        if self.traits.lang_of(owner) != Some(Lang::FnOnce) {
            return None;
        }
        let &[subject, given] = self.types.list(targs) else {
            return None;
        };
        let sig = self.marked_signature(subject)?;
        let given = match self.types.kind(given) {
            TyKind::Tuple(items) => self.types.list(items).to_vec(),
            _ => return None,
        };
        self.types.opened_result(sig, &given)
    }

    /// [`Self::marked_output`] of type `projection`.
    pub(super) fn marked_projection(&mut self, projection: TyId) -> Option<TyId> {
        match self.types.kind(projection) {
            TyKind::Projection { owner, targs, .. } => self.marked_output(owner, targs),
            _ => None,
        }
    }

    /// What associated type `def` of `owner`, a trait a body of kind
    /// `kind` implements, is the type of: `Future::Output` and
    /// `Coroutine::Return` its completed value's, `Iterator::Item` and
    /// `Coroutine::Yield` its yielded ones'.
    fn given_item(&self, kind: Generated, owner: u32, def: u32) -> Option<Exchange> {
        if !kind.implements(self.traits.lang_of(owner)?) {
            return None;
        }
        let at = *self.traits.of_def.get(&owner)?;
        let assoc = &self.traits.decls[at as usize].assoc;
        let position = assoc.iter().position(|&a| a == def)?;
        Some(match kind == Generated::Async || position == 1 {
            true => Exchange::Completed,
            false => Exchange::Yielded,
        })
    }
}

/// The first region number of a generated body's value regions in a use's
/// signature and lifetime requirements ([`ValueRegion`]), below a proof's
/// own variables ([`super::quantified::EXISTENTIAL`]).
pub const VALUE_REGION: u32 = 1 << 27;

/// What a generated body and its resumer give each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Exchange {
    Yielded,
    Completed,
    Resumed,
}

/// A region of what a generated body and its resumer give each other,
/// which a type of the resumer's names by its index
/// ([`super::Typed::value_regions`]): the region checker alone knows it
/// ([`crate::regions`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueRegion {
    /// The `at`-th region of the type of what body `id` exchanges.
    Own { id: u32, given: Exchange, at: u32 },
    /// Any region of a value another crate's body gives: each lifetime of
    /// its environment outlives it.
    Held { environment: Vec<Region> },
}

/// The value regions a crate's uses name.
#[derive(Default)]
pub struct ValueRegions {
    list: Vec<ValueRegion>,
    /// The index of each body's own ones.
    own: FxMap<(u32, Exchange, u32), u32>,
}

impl ValueRegions {
    /// The region `r` marks, if it is a mark.
    pub fn of(&self, r: Region) -> Option<&ValueRegion> {
        let n = r.as_var()?;
        match (VALUE_REGION..super::quantified::EXISTENTIAL).contains(&n) {
            true => self.list.get((n - VALUE_REGION) as usize),
            false => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The mark of `value`.
    fn mark(&mut self, value: ValueRegion) -> Region {
        let next = self.list.len() as u32;
        let index = match value {
            ValueRegion::Own { id, given, at } => *self.own.entry((id, given, at)).or_insert(next),
            ValueRegion::Held { .. } => next,
        };
        if index == next {
            self.list.push(value);
        }
        Region::var(VALUE_REGION + index)
    }
}

/// Marks a value's regions.
struct Mark<'a> {
    marks: &'a mut ValueRegions,
    source: Result<ValueRegion, (u32, Exchange)>,
    at: u32,
    /// The index of the late-bound region at each position from `at` 0,
    /// where one is.
    late: &'a [Option<u32>],
}

impl RegionFold for Mark<'_> {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        let at = self.at;
        self.at += 1;
        let stated = r == Region::STATIC && self.source.is_ok();
        if stated || matches!(r.as_bound(), Some((d, _)) if d < depth) {
            return r;
        }
        if let Some(&Some(index)) = self.late.get(at as usize) {
            return Region::bound(depth, index);
        }
        self.marks.mark(match &self.source {
            Ok(held) => held.clone(),
            &Err((id, given)) => ValueRegion::Own { id, given, at },
        })
    }
}

/// Gives a value's regions those of `regions` from `at` on.
struct Trailing {
    regions: Vec<u32>,
    at: usize,
}

impl RegionFold for Trailing {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        if matches!(r.as_bound(), Some((d, _)) if d < depth) {
            return r;
        }
        self.at += 1;
        (self.regions.get(self.at - 1)).map_or(r, |&raw| Region::from_raw(raw))
    }
}

/// The regions of a signature, each with its depth below the binder.
struct SignatureRegions(Vec<(Region, u32)>);

impl RegionFold for SignatureRegions {
    fn region(&mut self, r: Region, depth: u32) -> Region {
        self.0.push((r, depth));
        r
    }
}

/// Signature `sig`'s binder's width, the number of regions its inputs up
/// to each name, and its inputs' and result's regions in order.
fn signature_regions(types: &mut Types, sig: TyId) -> (u32, Vec<usize>, Vec<(Region, u32)>) {
    let TyKind::Function {
        binders,
        params,
        result,
        ..
    } = types.kind(sig)
    else {
        return (0, Vec::new(), Vec::new());
    };
    let mut regions = SignatureRegions(Vec::new());
    let mut ends = Vec::new();
    for input in types.list(params).to_vec() {
        fold_regions(types, input, 0, &mut regions);
        ends.push(regions.0.len());
    }
    fold_regions(types, result, 0, &mut regions);
    (u32::from(binders), ends, regions.0)
}

/// [`super::Typed::generated_holds`] of a body of kind `kind`.
fn generated_rule(kind: Generated, lang: Lang) -> Option<bool> {
    match lang {
        Lang::Future | Lang::Iterator | Lang::FusedIterator | Lang::Coroutine => {
            kind.implements(lang).then_some(true)
        }
        Lang::Unpin => Some(!kind.is_immovable()),
        Lang::Copy | Lang::Clone | Lang::TrivialClone => Some(false),
        _ => None,
    }
}

impl Cx<'_> {
    /// The declarations generated bodies use, found once.
    pub(super) fn suspension(&mut self) -> super::generated::Suspension {
        if let Some(known) = self.suspension_known {
            return known;
        }
        let found = Suspension {
            future: self.find_await_protocol(),
            iterator: self.find_iterator(),
            coroutine: self.find_coroutine(),
            calls: self.find_async_calls(),
        };
        self.suspension_known = Some(found);
        self.out.suspension = found;
        found
    }

    /// Trait `trait_def`'s member named `name`.
    fn member_of_trait(&self, trait_def: u32, name: &str) -> Option<u32> {
        let name = self.k.names.find(name)?;
        (self.out.traits.member_named)
            .get(&(trait_def, name.0))
            .copied()
    }

    /// The variant that is language item `tag`.
    fn lang_variant(&self, tag: &str) -> Option<u32> {
        self.k
            .lang_struct(tag)
            .and_then(|def| self.out.records.variant_of.get(&def).copied())
    }

    fn find_await_protocol(&self) -> Option<AwaitProtocol> {
        let traits = &self.out.traits;
        let future_def = traits.lang_trait(Lang::Future)?;
        let poll = self.member_of_trait(future_def, "poll")?;
        let into = traits.decls.iter().find_map(|d| {
            self.member_of_trait(d.def, "into_future")
                .filter(|&m| {
                    self.item_lang_as(m, |s| (s == "into_future").then_some(()))
                        .is_some()
                })
                .map(|m| (d.def, m))
        });
        let signature = super::elab::signature_of(&self.out.types, self.out.def_ty[poll as usize]);
        let TyKind::Function { params, result, .. } = self.out.types.kind(signature) else {
            return None;
        };
        let &context = self.out.types.list(params).get(1)?;
        let TyKind::Adt { targs, .. } = self.out.types.kind(result) else {
            return None;
        };
        let &output = self.out.types.list(targs).first()?;
        Some(AwaitProtocol {
            future_def,
            poll,
            into,
            ready: self.lang_variant("Ready")?,
            pending: self.lang_variant("Pending")?,
            context,
            output,
        })
    }

    fn find_iterator(&self) -> Option<ResumeProtocol> {
        let traits = &self.out.traits;
        traits.lang_trait(Lang::FusedIterator)?;
        let trait_def = traits.lang_trait(Lang::Iterator)?;
        Some(ResumeProtocol {
            member: self.member_of_trait(trait_def, "next")?,
            suspended: self.lang_variant("Some")?,
            complete: self.lang_variant("None")?,
        })
    }

    /// `Coroutine` and `CoroutineState`, whose variants are no language
    /// items: `Yielded`, then `Complete`.
    fn find_coroutine(&self) -> Option<ResumeProtocol> {
        let trait_def = self.out.traits.lang_trait(Lang::Coroutine)?;
        let state = self.k.lang_struct("coroutine_state")?;
        let &adt = self.out.records.of_def.get(&state)?;
        let adt = &self.out.records.adts[adt as usize];
        (adt.count == 2).then_some(ResumeProtocol {
            member: self.member_of_trait(trait_def, "resume")?,
            suspended: adt.first,
            complete: adt.first + 1,
        })
    }

    /// Whether closure expression `node` of `def`'s body is marked
    /// `#[coroutine]`: name resolution gave it a generator block's
    /// definition.
    fn is_coroutine(&self, file: u32, node: NodeId) -> bool {
        let k = self.k;
        k.generated
            .get(&node_key(file, node.index()))
            .is_some_and(|&d| k.defs[d as usize].kind == crate::names::DefKind::GeneratorBlock)
    }
}

impl Body<'_, '_> {
    /// Types async or `gen` block `node`: a generated body of its own
    /// whose value is the block's type.
    pub(super) fn generated_block(&mut self, node: NodeId, flavor: BlockFlavor) -> TResult<T> {
        let kind = match flavor {
            BlockFlavor::Async | BlockFlavor::AsyncMove => Generated::Async,
            _ => Generated::Gen,
        };
        let known = self.cx.suspension();
        match kind {
            Generated::Gen if !self.cx.feature(self.file, Feature::GenBlocks) => {
                return Err(self.error(node, GEN_GATE));
            }
            Generated::Async if known.future.is_none() => {
                return Err(TypeError::new(crate::lower::INPUT, 0, FUTURE_DECLARATIONS));
            }
            _ => {}
        }
        let result = match kind {
            Generated::Gen => T::canon(ty::UNIT),
            _ => self.inf.new_var(VarKind::General),
        };
        let id = self.open_generated(node, node, kind, &[], (result, flavor.is_move()));
        self.closure_body(id, node, result)?;
        if kind == Generated::Gen && known.iterator.is_none() {
            return Err(self.error(node, GEN_DECLARATIONS));
        }
        Ok(self.closure_value(id, node))
    }

    /// Records generated body `node` of kind `kind`, its inputs and value
    /// `result`, and enters what its `yield`s mean for
    /// [`Body::closure_body`].
    fn open_generated(
        &mut self,
        node: NodeId,
        body: NodeId,
        kind: Generated,
        inputs: &[T],
        (result, is_move): (T, bool),
    ) -> u32 {
        let id = self.cx.closure_id(self.file, node, body, self.def, is_move);
        let yields = match kind {
            Generated::Async => None,
            _ => Some(self.inf.new_var(VarKind::General)),
        };
        self.cx.out.types.closures[id as usize].generated = Some(kind);
        self.cx.out.closures.recs[id as usize].unexpected = true;
        let sig = self.inf.function(0, inputs, result, false);
        self.closure_at
            .entry(id)
            .or_insert(self.closures.len() as u32);
        self.closures.push(Pending {
            id,
            sig,
            deduced: false,
            expected: None,
            yields,
            resume: None,
            written: None,
            vars: self.inf.var_count(),
        });
        id
    }

    /// Whether closure `id` is a generated body: nothing calls it.
    pub(super) fn is_generated(&self, id: u32) -> bool {
        self.cx.out.types.closures[id as usize].generated.is_some()
    }

    /// What suspends the body of closure `id`: nothing in an ordinary
    /// closure's.
    pub(super) fn suspends(&self, id: u32) -> Option<Suspends> {
        let kind = self.cx.out.types.closures[id as usize].generated?;
        let pending = &self.closures[self.closure_at[&id] as usize];
        let unit = T::canon(ty::UNIT);
        Some(Suspends {
            kind,
            yields: pending.yields.unwrap_or(unit),
            resume: pending.resume.unwrap_or(unit),
        })
    }

    /// The statements of async or `gen` block `node`, the body of the
    /// closure it is.
    pub(super) fn generated_statements(
        &mut self,
        node: NodeId,
        (stmts, tail): (ListId, Option<NodeId>),
        result: T,
    ) -> TResult<T> {
        let scope = self.block_scope(node);
        self.scopes.extend(scope);
        let t = self.block(stmts, tail, Expect::Has(result));
        if scope.is_some() {
            self.scopes.pop();
        }
        t
    }

    /// An `async fn`'s written result `output` as its body sees it: its
    /// signature's normal form.
    pub(super) fn body_output(&mut self, output: TyId) -> TyId {
        if !self.cx.out.types.has_projections(output) {
            return output;
        }
        let env = self.cx.assumptions(self.def);
        self.cx.normalize_keeping(output, &env)
    }

    /// Types the body `root` of an `async fn` whose written result is
    /// `output`: a generated body that takes the function's parameters
    /// as its environment; its closure.
    pub(super) fn async_fn_body(&mut self, root: NodeId, output: T) -> TResult<u32> {
        self.cx.suspension();
        let id = self.open_generated(root, root, Generated::Async, &[], (output, true));
        self.cx.out.closures.recs[id as usize].of_fn = true;
        self.closure_body(id, root, output)?;
        Ok(id)
    }

    /// Types closure expression `node` marked `#[coroutine]`, or rejects
    /// a `static` closure that is not; `None` for an ordinary closure.
    pub(super) fn coroutine_closure(&mut self, node: NodeId) -> TResult<Option<T>> {
        let ast = self.ast;
        let Kind::Closure {
            is_move,
            is_async,
            is_static,
            params,
            ret,
            body,
        } = ast.node(node).kind
        else {
            unreachable!("a closure");
        };
        if !self.cx.is_coroutine(self.file, node) {
            return match is_static {
                true => Err(self.error(node, STATIC_CLOSURE)),
                false => Ok(None),
            };
        }
        if is_async {
            return Err(self.error(node, COROUTINE_ASYNC));
        }
        let params: Vec<NodeId> = (ast.list(params).iter())
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        if params.len() > 1 {
            return Err(self.error(node, COROUTINE_INPUTS));
        }
        let mut inputs = Vec::with_capacity(1);
        for &param in &params {
            let Kind::Parameter { ty, .. } = ast.node(param).kind else {
                return Err(self.error(param, super::UNSUPPORTED));
            };
            inputs.push(match ty {
                Some(written) => self.closure_annotation(written)?,
                None => self.inf.new_var(VarKind::General),
            });
        }
        let result = match ret {
            Some(written) => self.closure_result(written)?,
            None => self.inf.new_var(VarKind::General),
        };
        let kind = Generated::Coroutine {
            immovable: is_static,
        };
        let id = self.open_generated(node, body, kind, &inputs, (result, is_move));
        let at = self.closure_at[&id] as usize;
        self.closures[at].resume = inputs.first().copied();
        for (&param, &input) in params.iter().zip(&inputs) {
            let Kind::Parameter { pat, .. } = ast.node(param).kind else {
                unreachable!("checked above");
            };
            self.bind_pattern(pat, input, true, None)?;
            self.record(param, input);
        }
        self.closure_body(id, node, result)?;
        if self.cx.suspension().coroutine.is_none() {
            return Err(self.error(node, COROUTINE_DECLARATIONS));
        }
        Ok(Some(self.closure_value(id, node)))
    }

    /// `yield value` at `node`: the value coerces to the body's yielded
    /// type, and the expression is the next resumption's input.
    pub(super) fn yield_expr(&mut self, node: NodeId, value: Option<NodeId>) -> TResult<T> {
        let Some(body) = self.generated.filter(|g| g.kind != Generated::Async) else {
            return Err(self.error(node, YIELD_OUTSIDE));
        };
        match value {
            Some(value) => self.expr_coerce(value, body.yields)?,
            None => self.coerce(node, T::canon(ty::UNIT), body.yields)?,
        }
        Ok(body.resume)
    }

    /// `operand.await` at `node` once its operand is typed `t` (a chain
    /// step, [`Body::chain`]).
    pub(super) fn await_step(&mut self, node: NodeId, t: T) -> TResult<T> {
        if self.generated.is_none_or(|g| g.kind != Generated::Async) {
            return Err(self.error(node, AWAIT_OUTSIDE));
        }
        if matches!(self.view(t), View::Var(_)) {
            self.process_goals()?;
        }
        let protocol = self.cx.suspension().future;
        let Some((protocol, into)) = protocol.and_then(|p| Some((p, p.into?))) else {
            return Err(self.error(node, INTO_FUTURE));
        };
        let future = self.trait_method_call(node, into, &[t], 0, 0)?;
        // `Future::poll` of the converted value, whose result's `Ready`
        // payload is the expression's type.
        self.push_member_goal(node, protocol.future_def, vec![future], None);
        let first = self.inf.projections.len();
        let item = self.cx.out.def_ty[protocol.poll as usize];
        let callee = self
            .inf
            .instantiate(&mut self.cx.out.types, item, &[future]);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        // The types view instantiates `poll` at fresh regions, as an
        // inherent call's callee ([`super::viewcall`]).
        let signature = match self.cx.types_view {
            true => {
                let late: Vec<Region> = (0..self.inf.binders(sig, &self.cx.out.types))
                    .map(|_| self.fresh_region(node, "call-argument"))
                    .collect();
                self.instantiate_late(sig, &late)
            }
            false => self.instantiate_call(node, sig),
        };
        let View::Function { result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let own = self.projections_in(first..self.inf.projections.len(), signature);
        if !own.is_empty() {
            self.normalize_projections()?;
            self.reject_unnormalizable(&own, node)?;
        }
        self.region_uses.push((
            node,
            super::useneeds::RegionUse::Step(callee, super::STEP_AWAIT),
        ));
        self.fact(node, PFact::Poll { callee, signature });
        let ready = self.cx.out.records.variants[protocol.ready as usize];
        match self.payload_type(result, ready) {
            Some(output) => Ok(output),
            None => Err(self.error(node, super::UNSUPPORTED)),
        }
    }

    /// Goal `targs[0]: trait_def<targs[1..]>` of a generated body's type
    /// ([`generated_rule`]), a coroutine's resume input meeting its
    /// trait's argument; `None` where an impl or nothing decides it.
    pub(super) fn generated_outcome(&mut self, trait_def: u32, targs: &[T]) -> Option<Outcome> {
        let lang = self.cx.out.traits.lang_of(trait_def)?;
        let &self_ty = targs.first()?;
        let View::Closure(id) = self.view(self_ty) else {
            return None;
        };
        let kind = self.cx.out.types.closures[id as usize].generated?;
        if !generated_rule(kind, lang)? {
            return Some(Outcome::Failed);
        }
        if lang != Lang::Coroutine {
            return Some(Outcome::Proved);
        }
        let input = self.generated_parts(id, self_ty)?.2;
        let &written = targs.get(1)?;
        self.inf.probe();
        let met = (self.inf.unify(input, written, &self.cx.out.types)).is_ok();
        self.inf.rollback();
        if !met {
            return Some(Outcome::Failed);
        }
        let _ = self.inf.unify(input, written, &self.cx.out.types);
        Some(Outcome::Proved)
    }

    /// Generated body `id`'s yielded type, value and resume input: its
    /// pending ones in this body, or its stated shape's under type
    /// `self_ty`'s arguments.
    fn generated_parts(&mut self, id: u32, self_ty: T) -> Option<(T, T, T)> {
        let unit = T::canon(ty::UNIT);
        if let Some(&at) = self.closure_at.get(&id) {
            let Pending {
                sig,
                yields,
                resume,
                ..
            } = self.closures[at as usize];
            let View::Function { result, .. } = self.view(sig) else {
                return None;
            };
            return Some((yields.unwrap_or(unit), result, resume.unwrap_or(unit)));
        }
        if let Some(known) = self.complete(self_ty) {
            let types = &mut self.cx.out.types;
            let (yields, output) = types.generated_types(known)?;
            let resume = types.resume_input(known)?;
            return Some((T::canon(yields), T::canon(output), T::canon(resume)));
        }
        // An imported function's body, whose arguments the use still infers
        // (`let x: u8 = later(2).await`).
        let shape = self.cx.out.types.closures[id as usize];
        let sig = self.closure_sig_of(id, self_ty);
        let View::Function { params, result, .. } = self.view(sig) else {
            return None;
        };
        let types = &self.cx.out.types;
        let resume = match self.inf.child_count(params, types) {
            0 => unit,
            _ => self.inf.child(params, types, 0),
        };
        let yields = match shape.yields {
            NONE => unit,
            yields => {
                let targs = self.inf.closure_targs(self_ty, &self.cx.out.types);
                (self.inf).instantiate(&mut self.cx.out.types, yields, &targs)
            }
        };
        Some((yields, result, resume))
    }

    /// Whether a closure or generated body of this body gives a value
    /// whose type is not decided yet.
    pub(super) fn undecided_closure(&mut self) -> bool {
        let values: Vec<T> = (self.closures.iter())
            .flat_map(|p| [Some(p.sig), p.yields])
            .flatten()
            .collect();
        let types = &self.cx.out.types;
        (values.into_iter()).any(|t| self.inf.holds_unbound(t, types))
    }

    /// The built-in projection `def` of trait `owner` of generated body
    /// type `self_ty` ([`super::Typed::generated_projection`]).
    pub(super) fn generated_projection(&mut self, def: u32, owner: u32, self_ty: T) -> Option<T> {
        let View::Closure(id) = self.view(self_ty) else {
            return None;
        };
        let kind = self.cx.out.types.closures[id as usize].generated?;
        let given = self.cx.out.given_item(kind, owner, def)?;
        let (yields, output, _) = self.generated_parts(id, self_ty)?;
        Some(match given {
            Exchange::Completed => output,
            _ => yields,
        })
    }

    /// States generated body `p`'s yielded type as its holder's typing
    /// completes: a body without a `yield` whose item nothing else
    /// decides has none.
    pub(super) fn finish_generated(&mut self, p: &Pending) -> TResult<()> {
        let Some(yields) = p.yields else {
            return Ok(());
        };
        let node = NodeId::from_index(self.cx.out.closures.recs[p.id as usize].node);
        let Some(yields) = self.resolve(yields) else {
            return Err(self.error(node, NO_ITEM));
        };
        self.cx.out.types.closures[p.id as usize].yields = yields;
        Ok(())
    }
}
