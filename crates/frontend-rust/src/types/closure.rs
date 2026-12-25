//! Closure expressions: anonymous closure types, their signatures and
//! calls.
//!
//! A closure expression is typed inside its enclosing body, sharing its
//! inference: its inputs and result come from annotations, from the
//! expectation (a function pointer, or a pending callable goal on the
//! expected variable: rustc's `deduce_closure_signature`), or from later
//! uses (`let f = |x| x; f(7u8)`). Its type is [`TyKind::Closure`] over
//! the enclosing item's identity arguments; its shape (signature,
//! environment, kind) is stated once the crate's typing ends
//! ([`super::capture`]).
//!
//! A call of a closure value (or of references to one, which the callee
//! dereferences first) meets the closure's signature as a function
//! pointer call does. Its callee borrow (shared for `Fn`, mutable for
//! `FnMut`, a move for `FnOnce`) waits for the closure's kind, as does a
//! callable goal a closure meets: each records the kind it needs, checked
//! after capture analysis.

use super::body::{Body, Expect};
use super::infer::{CLOSURE, Shape, T, VarKind, View};
use super::quantified::{
    MODE_ALLOW_PENDING, finalize_qdepth, map_region_list_cow, record_slot, rewrite_slot_ty,
};
pub use super::quantified::{SlotArena, SlotNode, SlotPolicy};
use super::solve::Outcome;
use super::traits::{Lang, TraitRef};
use super::ty::{ClosureShape, List, Region, TyId, TyKind, Types};
use super::{TResult, UNSUPPORTED};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId};

/// A `no_core` crate's closure without the `Copy` and callable language
/// traits (the reference's message, at the closure in body order).
const SOURCE_CLOSURE: &str =
    "source closure typing requires actual source Copy and callable declarations";

/// One captured place: a root binding and its projections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    /// The captured place's root binding definition and its type.
    pub root: u32,
    pub root_ty: TyId,
    /// Its projections from the root, in order.
    pub path: Box<[Step]>,
    /// The type each projection yields.
    pub tys: Box<[TyId]>,
    pub mode: CaptureMode,
    /// The captured place's type (over the enclosing generics).
    pub ty: TyId,
    /// The use that decided the capture's mode (its node).
    pub node: u32,
}

/// A captured place's projection step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    Deref,
    /// A field by its ordinal among the base's tuple or struct fields.
    Field(u32),
    /// An element or subslice. A use's path only: its capture stops
    /// before it (rustc's `restrict_capture_precision`).
    Index,
}

impl Step {
    /// The step as a dense key of a path trie's edge.
    pub fn key(self) -> u64 {
        match self {
            Step::Deref => 0,
            Step::Index => 1,
            Step::Field(f) => 2 + u64::from(f),
        }
    }
}

/// How a place is captured, weakest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptureMode {
    Shared,
    /// A unique immutable borrow (a mutation through a captured `&mut`).
    Unique,
    Mutable,
    ByValue,
}

/// A closure's record.
#[derive(Clone, Debug)]
pub struct ClosureRec {
    /// Its file, [`NONE`] for another crate's.
    pub file: u32,
    /// Another crate's: that crate and its entry there
    /// ([`super::importclosure`]).
    pub origin: Option<(u32, crate::metadata::bodies::Key)>,
    /// The closure expression.
    pub node: u32,
    /// Its body expression.
    pub body: u32,
    /// The enclosing body's owner.
    pub def: u32,
    pub is_move: bool,
    /// A `const` closure (`const_closures`): it meets `[const]`
    /// callable bounds and is callable in a const context.
    pub is_const: bool,
    /// The captured places in environment order.
    pub captures: Vec<Capture>,
    /// Places the closure only inspects (a wildcard's): checked
    /// initialized where the closure is made (rustc's fake reads).
    pub fake_reads: Vec<Capture>,
    /// Its symbol number: the closure's position in source order. One of a
    /// providing crate has its position in its function
    /// ([`crate::metadata::numbers`]).
    pub index: u32,
    /// How many closures of its body hold it, an imported closure's
    /// ([`nesting`] states an own one's).
    pub depth: u32,
    /// Whether its result was an unresolved variable as its body was
    /// checked (no annotation, and no expectation stating it): a returned
    /// reference then moves into it (rustc's coercion to a variable).
    pub open_result: bool,
    /// Whether the type expected of the call it is an argument of states
    /// its result, which its value then meets ([`Body::states_result`]).
    pub stated_result: bool,
    /// Whether neither an annotation nor its expectation states its
    /// result: an inference variable of the use gives it, decided or not
    /// (`U` of `F: FnOnce(usize) -> U`, `&'static str` from an earlier
    /// `"a"` argument). The region walk infers its lifetimes.
    pub inferred_result: bool,
    /// Whether no expectation gave its signature: an elided lifetime in
    /// an input's annotation is then its own late-bound region (rustc's
    /// anonymous one), local to its body.
    pub unexpected: bool,
    /// Which inputs have an annotation, by position (the last bit's are
    /// any from it).
    pub annotated: u32,
    /// The expectation's signature of an annotated closure whose own type
    /// checking states without its binder ([`NONE`] otherwise): rustc's
    /// closure signature keeps the expectation's late-bound regions. For a
    /// callable bound that names projections, annotated or not, the bound
    /// normalized at the use: a projection type checking resolves has none
    /// of its binder's regions (`for<'l> Fn(<u8 as Lend<'l>>::Out)`).
    pub expected: TyId,
    /// The callable kind its expectation gives it, the least its bounds
    /// name (0 without one): a closure is at least that, whatever its
    /// captures need (rustc's `check_closure` fixes the kind to it), so
    /// one passed for an `FnMut` parameter is no `Fn`, and one passed for
    /// an `FnOnce` takes its environment by value.
    pub expected_kind: u8,
    /// Whether its signature is a use's callable bound's, unannotated
    /// (rustc's `deduce_sig_from_projection` of a pending goal): the
    /// signature states the bound's lifetimes in the bound's item's
    /// numbering, which the region walk relates at the use.
    pub bound_sig: bool,
    /// Whether an annotated closure's other positions are a use's
    /// callable bound's: those state the bound's lifetimes in the
    /// bound's item's numbering, as a [`ClosureRec::bound_sig`]
    /// signature does, and the annotations the body's.
    pub goal_sig: bool,
    /// The node of the use whose callable bound that is, for either
    /// ([`NONE`] otherwise).
    pub bound_use: u32,
    /// Whether it is an `async fn`'s body: its captures are the
    /// function's parameters, in order, each moved whole.
    pub of_fn: bool,
    /// Whether an imported one checks overflow as its client does
    /// ([`super::generated::INHERITS`]).
    pub inherits: bool,
    /// An async closure's signature as written, its value its body's
    /// ([`super::asyncclosure`]), or [`NONE`].
    pub written: TyId,
}

/// A closure kind needed through a reference to the closure (`&F:
/// FnOnce` of the library's `impl<F: Fn> FnOnce for &F`): the closure
/// failing it leaves the reference no validated implementation, so the
/// bound's output projection fails (the reference's message).
pub const VIA_REFERENCE: u8 = 4;

/// An ordinary `Fn` or `FnMut` need, which no async closure that lends
/// its captures to its futures meets ([`super::asyncclosure`]).
pub const ORDINARY: u8 = 8;

/// The crate's closures.
#[derive(Default)]
pub struct Closures {
    pub recs: Vec<ClosureRec>,
    /// Closure expression node key to id.
    pub of_node: FxMap<u64, u32>,
    /// The kinds callable goals require: `(id, kind, file, node)`, the
    /// kind marked [`VIA_REFERENCE`] when the goal's subject is a
    /// reference to the closure.
    pub needs: Vec<(u32, u8, u32, u32)>,
    /// Calls of closure values, by node key, whose callee borrow the
    /// closure's kind decides.
    pub calls: Vec<(u64, u32)>,
    /// Those whose callee is reached through overloaded places
    /// ([`super::calleeplace`]).
    pub placed: Vec<super::calleeplace::PlacedCall>,
    /// The plain types view's ([`super::Cx::types_view`]) closure calls'
    /// callee borrow regions, by node key.
    pub call_regions: FxMap<u64, u32>,
    /// The closures whose call signatures the plain types view interns
    /// after its listed types ([`super::ty::Types::unlist_rest`]).
    pub late_calls: Vec<u32>,
    /// The parts of a closure's inputs that its expectation left unknown,
    /// for its body to fix: each the child positions from the inputs on.
    pub open_inputs: FxMap<u32, Vec<Vec<u32>>>,
    /// Retained quantified callable expectations selected at
    /// [`Body::closure_expectation`] for closures whose deduced signature
    /// still held `QDEPTH` slots across inference; finalized once at
    /// [`Body::finish_closures`].
    pub expectations: FxMap<u32, SelectedCallable>,
}

/// Exact callable expectation provenance retained when
/// [`Body::closure_expectation`] selects a quantified callable bound whose
/// signature stays open across inference.
#[derive(Clone, Debug)]
pub struct SelectedCallable {
    /// Call/use node that supplied the selected callable goal (`NONE` if
    /// none).
    pub bound_use: u32,
    /// Selected callable trait (or supertrait-bearing trait) definition.
    pub predicate: u32,
    /// Quantified binder count on the selected goal (0 if unquantified or
    /// non-semantic).
    pub binder: u32,
    /// Structural bound-slot map for `(params, result)` distinguishing
    /// quantified slots of this bound from inferred placeholders.
    pub slots: SlotPolicy,
}

/// A closure of the body being typed.
#[derive(Clone, Debug)]
pub struct Pending {
    pub id: u32,
    pub sig: T,
    /// Whether `sig` is its expectation's signature, a callable bound's or
    /// an object's: under a binder that is not the body's.
    pub deduced: bool,
    /// The expectation's signature of an annotated closure.
    pub expected: Option<T>,
    /// A generated body's yielded type and a coroutine's resume input.
    pub yields: Option<T>,
    pub resume: Option<T>,
    /// An async closure's signature as written.
    pub written: Option<T>,
    /// How many variables the body had before it.
    pub vars: u32,
}

impl Body<'_, '_> {
    /// Whether `t` is written with an inference variable, decided or not.
    fn names_var(&mut self, t: T) -> bool {
        let mut stack = crate::short::Short::<T, 8>::of(&[t], t);
        while let Some(t) = stack.pop() {
            if t.as_canon().is_some() {
                continue;
            }
            if self.inf.shallow(t) != t {
                return true;
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Tuple(c) | View::Adt(_, c) => {
                    let parts = 0..self.inf.child_count(c, types);
                    stack.extend(parts.map(|at| self.inf.child(c, types, at)));
                }
                View::Reference(_, _, t) | View::Pointer(_, t) | View::Slice(t) => stack.push(t),
                _ if self.has_vars(t) => return true,
                _ => {}
            }
        }
        false
    }

    /// Types closure expression `node`.
    pub(super) fn closure_expr(&mut self, node: NodeId, expect: Expect) -> TResult<T> {
        let ast = self.ast;
        if let Some(coroutine) = self.coroutine_closure(node)? {
            return Ok(coroutine);
        }
        let Kind::Closure {
            is_move,
            is_async,
            params,
            ret,
            body,
            ..
        } = ast.node(node).kind
        else {
            unreachable!("a closure");
        };
        if is_async {
            self.async_closure_declared(node)?;
        }
        if self.cx.k.no_core {
            use super::traits::Lang;
            let traits = &self.cx.out.traits;
            if [Lang::Copy, Lang::Fn, Lang::FnMut, Lang::FnOnce]
                .into_iter()
                .any(|l| traits.lang_trait(l).is_none())
            {
                return Err(self.error(node, SOURCE_CLOSURE));
            }
        }
        let vars = self.inf.var_count();
        let nodes: Vec<NodeId> = ast
            .list(params)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        let (expected, expected_kind, bound_use, selected_expectation) =
            self.closure_expectation(expect, nodes.len(), is_async);
        let from_goal = bound_use != NONE;
        let own = ret.is_some()
            || nodes
                .iter()
                .any(|&p| matches!(ast.node(p).kind, Kind::Parameter { ty: Some(_), .. }));
        let (exp_params, exp_result, exp_sig) = match expected {
            Some(sig) => {
                // Outside the semantic view an annotated closure's own
                // signature takes the expectation's late-bound lifetimes
                // as unrecorded regions, not its dangling binder's (read
                // as the function's lifetimes); the region walk rebinds
                // them by the expectation's positions.
                let opened = match own && !self.cx.semantics {
                    true => {
                        let n = self.inf.binders(sig, &self.cx.out.types);
                        self.instantiate_late(sig, &vec![super::ty::Region::AUTOREF; n as usize])
                    }
                    false => self.instantiate_call(node, sig),
                };
                match self.view(opened) {
                    View::Function { params, result, .. } => {
                        let types = &self.cx.out.types;
                        let count = self.inf.child_count(params, types);
                        let mut items: Vec<T> = (0..count)
                            .map(|at| self.inf.child(params, types, at))
                            .collect();
                        if !self.cx.semantics {
                            for item in &mut items {
                                *item = self.unquantified(*item);
                            }
                        }
                        (items, Some(result), Some(sig))
                    }
                    _ => (Vec::new(), None, None),
                }
            }
            None => (Vec::new(), None, None),
        };
        // A callable bound's signature of another arity (rustc's E0593).
        if expected_kind.is_some() && exp_sig.is_some() && exp_params.len() != nodes.len() {
            return Err(self.error(node, super::INCOMPATIBLE));
        }
        // The call's obligations are selected before its closures (rustc's
        // `check_argument_types`): one implementation may say what the
        // closure gives or takes (`U::make(|_| &BYTES)` for `U:
        // Make<&'static [u8]>` and `F: Fn(usize) -> T`).
        if from_goal {
            self.settle_deduced(&exp_params, exp_result)?;
        }
        // A bound's inputs take their normal forms first, as rustc
        // normalizes the signature it deduces: `filter(|p| c.is_synthetic(
        // p))`'s `p` is `&&P`, which derefs to `&P`, not `&<Iter<P> as
        // Iterator>::Item`, whose open variable the call would bind to `P`.
        // rustc selects the call's obligations before its closures, which
        // may decide a projection's own inputs (`visit(&x, |row| f(&row))`
        // for `A: Read<T>, F: Fn(T::Value)`).
        if from_goal
            && exp_params
                .iter()
                .any(|&p| self.inf.holds_pending_projection(p, &self.cx.out.types))
        {
            self.decide_projections(&exp_params)?;
            if self.inf.has_projection_work() {
                self.normalize_projections()?;
            }
        }
        // A pointer type's result is what its annotation normalizes to
        // (`fn(&T::Out) -> &'static T::Out`), not a variable of the use.
        if !from_goal
            && self.inf.has_projection_work()
            && exp_result.is_some_and(|r| self.inf.holds_pending_projection(r, &self.cx.out.types))
        {
            self.normalize_projections()?;
        }
        let mut inputs = Vec::with_capacity(nodes.len());
        let (mut annotated, mut written) = (false, 0);
        for (at, &param) in nodes.iter().enumerate() {
            let Kind::Parameter { ty, .. } = ast.node(param).kind else {
                return Err(self.error(param, UNSUPPORTED));
            };
            let t = match ty {
                Some(ty_node) => {
                    annotated = true;
                    written |= 1 << at.min(31);
                    let a = self.closure_annotation(ty_node)?;
                    if let Some(&e) = exp_params.get(at) {
                        self.unify(param, a, e)
                            .map_err(|error| self.refused_input(error, expect, e))?;
                    }
                    a
                }
                None => match exp_params.get(at) {
                    Some(&e) if exp_params.len() == nodes.len() => e,
                    _ => self.inf.new_var(VarKind::General),
                },
            };
            inputs.push(t);
        }
        let result = match ret {
            Some(r) => {
                annotated = true;
                let a = self.closure_result(r)?;
                if let Some(e) = exp_result {
                    self.unify(r, a, e)?;
                }
                a
            }
            None => exp_result.unwrap_or_else(|| self.inf.new_var(VarKind::General)),
        };
        let id = self.cx.closure_id(self.file, node, body, self.def, is_move);
        let open_result = matches!(self.view(result), View::Var(_))
            && !(from_goal && self.pending_projection_for(result).is_some());
        self.cx.out.closures.recs[id as usize].open_result = open_result;
        // A bound's result keeps the variable of the use a decided one is.
        let inferred_result =
            ret.is_none() && (self.has_vars(result) || from_goal && self.names_var(result));
        self.cx.out.closures.recs[id as usize].inferred_result = inferred_result;
        self.cx.out.closures.recs[id as usize].stated_result = self.states_result(result);
        self.cx.out.closures.recs[id as usize].unexpected = exp_sig.is_none();
        self.cx.out.closures.recs[id as usize].annotated = written;
        self.cx.out.closures.recs[id as usize].expected_kind = expected_kind.unwrap_or(0);
        // The deduced signature keeps its binder; an annotated or
        // inferred one is the closure's own.
        let bound_sig = from_goal && !annotated && exp_params.len() == nodes.len();
        self.cx.out.closures.recs[id as usize].bound_sig = bound_sig;
        let goal_sig = from_goal && annotated && exp_params.len() == nodes.len();
        self.cx.out.closures.recs[id as usize].goal_sig = goal_sig;
        if bound_sig || goal_sig {
            self.cx.out.closures.recs[id as usize].bound_use = bound_use;
        }
        if let Some(selected) = selected_expectation {
            self.cx.out.closures.expectations.insert(id, selected);
        }
        if exp_sig.is_some() {
            let open = self.open_parts(&inputs);
            if !open.is_empty() {
                self.cx.out.closures.open_inputs.insert(id, open);
            }
        }
        let (sig, deduced, expected) = match exp_sig {
            Some(sig) if !annotated && exp_params.len() == nodes.len() => (sig, true, None),
            _ => {
                let own = self.inf.function(0, &inputs, result, false);
                (own, false, exp_sig)
            }
        };
        // An async closure's call gives the future whose body is written.
        let (body, sig, written) = match is_async {
            true => {
                let (called, future) = self.open_futures(node, id, result);
                (called, self.giving(sig, future), Some(sig))
            }
            false => (id, sig, None),
        };
        self.closure_at
            .entry(id)
            .or_insert(self.closures.len() as u32);
        self.closures.push(Pending {
            id,
            sig,
            deduced,
            expected,
            yields: None,
            resume: None,
            written,
            vars,
        });
        for (at, &param) in nodes.iter().enumerate() {
            let Kind::Parameter { pat, .. } = ast.node(param).kind else {
                unreachable!("checked above");
            };
            self.bind_pattern(pat, inputs[at], true, None)?;
            self.record(param, inputs[at]);
        }
        let result = match self.cx.semantics {
            true => result,
            false => self.unquantified(result),
        };
        self.closure_body(body, node, result)?;
        Ok(self.closure_value(id, node))
    }

    /// The unknown parts of `inputs` ([`Closures::open_inputs`]).
    fn open_parts(&mut self, inputs: &[T]) -> Vec<Vec<u32>> {
        let mut found = Vec::new();
        let mut stack: Vec<(T, Vec<u32>)> = Vec::new();
        let mut kids = inputs.to_vec();
        let mut path = Vec::new();
        loop {
            for (at, &kid) in kids.iter().enumerate() {
                if self.has_vars(kid) {
                    let mut path = path.clone();
                    path.push(at as u32);
                    stack.push((kid, path));
                }
            }
            let Some((t, at)) = stack.pop() else {
                return found;
            };
            path = at;
            kids = match self.view(t) {
                View::Var(var) if self.inf.var_kind(var) == VarKind::General => {
                    found.push(path.clone());
                    Vec::new()
                }
                View::Adt(_, items) | View::Tuple(items) => {
                    let types = &self.cx.out.types;
                    (0..self.inf.child_count(items, types))
                        .map(|at| self.inf.child(items, types, at))
                        .collect()
                }
                View::Slice(t)
                | View::Array(t, _)
                | View::ArrayN(t, _)
                | View::Pointer(_, t)
                | View::Reference(_, _, t) => vec![t],
                _ => Vec::new(),
            };
        }
    }

    /// Types closure `id`'s body, whose value coerces to `result`: its
    /// `return`s are its own, and no loop of its holder reaches into it.
    pub(super) fn closure_body(&mut self, id: u32, node: NodeId, result: T) -> TResult<()> {
        let body = NodeId::from_index(self.cx.out.closures.recs[id as usize].body);
        let suspends = self.suspends(id);
        let saved_generated = std::mem::replace(&mut self.generated, suspends);
        let saved_ret = self.ret.replace(result);
        let saved_frames = std::mem::take(&mut self.frames);
        let saved_label = self.pending_label.take();
        self.div = false;
        // The closure's body is reachable in itself.
        let saved_dead = std::mem::replace(&mut self.dead, false);
        let saved_context = self.enter_closure_context();
        self.closure_wf_start();
        let outer_equality = self.unmet_equality.take();
        let inline_mark = self.sem.inline_exits.len();
        let checked = match self.ast.node(body).kind {
            Kind::Block {
                flavor,
                stmts,
                tail,
            } if body == node && flavor.is_coroutine() => {
                self.generated_statements(body, (stmts, tail), result)
            }
            _ => self.expr(body, Expect::Has(result)),
        };
        self.closure_context = saved_context;
        let open = self.cx.out.closures.recs[id as usize].open_result && !self.cx.semantics;
        let checked = checked.and_then(|t| match open {
            true => self.open_result_coercion(body, t, result),
            false => {
                (self.coerce_result(body, t, result)).map_err(|e| self.result_error(body, e, t))
            }
        });
        // Its call decides the type its value gives.
        if open {
            self.inf.decide(result, node.index() | CLOSURE);
        }
        self.generated = saved_generated;
        self.ret = saved_ret;
        self.frames = saved_frames;
        self.pending_label = saved_label;
        self.div = false;
        self.dead = saved_dead;
        checked?;
        // Its equalities fail as it ends, after its goals, once its
        // signature is known. One of the use it is an argument of is not
        // its own.
        if self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        let span = self.ast.node(node).span;
        if (self.unmet_equality.as_ref()).is_some_and(|e| span.lo <= e.offset && e.offset < span.hi)
        {
            let sig = self.closure_sig(id);
            if !self.has_vars(sig) {
                self.process_goals()?;
                return Err(self.unmet_equality.take().expect("an unmet equality"));
            }
        }
        self.unmet_equality = outer_equality.or(self.unmet_equality.take());
        // Its late well-formedness is a group of its own.
        self.closure_wf_end();
        if self.cx.semantics && self.sem.inline_exits.len() > inline_mark {
            self.sem.closure_inline.insert(id, ());
        }
        Ok(())
    }

    /// Closure `id`'s type, the value of closure expression `node` once
    /// its body is typed.
    pub(super) fn closure_value(&mut self, id: u32, node: NodeId) -> T {
        // The plain types view's closure type follows its signature, when
        // its body decided it (`ffi-unwind/boundary`,
        // `closure-inherits`).
        if self.cx.types_view {
            let sig = self.closure_sig(id);
            let _ = self.resolve(sig);
        }
        let targs = self.cx.identity_targs(self.def);
        let ty = self.cx.out.types.intern(TyKind::Closure {
            id,
            args: List::EMPTY,
            targs,
        });
        // The semantic view lists a closure's type once its holder's
        // writeback leaves it ([`Body::closure_exit`]).
        if self.cx.semantics {
            self.cx.out.types.hide(ty);
            self.sem.closure_exits.push((node.index(), id, ty));
        }
        T::canon(ty)
    }

    /// The signature a closure's expectation gives it: a function
    /// pointer's, or a pending callable goal's on the expected variable.
    /// The coercion of a closure body's value, of type `t`, into its
    /// result, a variable when the body began (rustc coerces it into the
    /// signature's unresolved variable). A reference of the shape an
    /// earlier `return` gave the result meets it without a reborrow: `||
    /// { if c { return &x; } &y }` reads `&y` itself (the reference's
    /// `output-interfaces/branch-return`), while a later `return` still
    /// reborrows.
    fn open_result_coercion(&mut self, body: NodeId, t: T, result: T) -> TResult<()> {
        let types = &mut self.cx.out.types;
        let resolved = (self.inf.resolve(t, types), self.inf.resolve(result, types));
        if let (Some(actual), Some(expected)) = resolved
            && matches!(self.cx.out.types.kind(actual), TyKind::Reference { .. })
            && self.same_shape(T::canon(actual), T::canon(expected))
        {
            self.same_shape_coercion(body, actual, expected);
            return Ok(());
        }
        self.coerce_result(body, t, result)
            .map_err(|e| self.result_error(body, e, t))
    }

    /// Progresses the pending goals that can decide an unknown input or
    /// result a callable bound expects of a closure.
    fn settle_deduced(&mut self, inputs: &[T], result: Option<T>) -> TResult<()> {
        for &t in inputs.iter().chain(&result) {
            if let View::Var(var) = self.view(t)
                && self.inf.pending_projection_of(var).is_none()
            {
                self.progress_goals_for(t)?;
            }
        }
        Ok(())
    }

    /// Progresses the pending goals that can decide the inputs of the
    /// pending projections `types` hold.
    fn decide_projections(&mut self, types: &[T]) -> TResult<()> {
        let mut vars = Vec::new();
        for &t in types {
            self.unbound_vars(t, &mut vars);
        }
        for var in vars {
            let Some(at) = self.inf.pending_projection_of(var) else {
                continue;
            };
            for input in self.inf.projections[at].targs.clone() {
                self.progress_goals_for(input)?;
            }
        }
        Ok(())
    }

    /// The signature a closure's expectation deduces, the callable kind
    /// it expects (rustc's `deduce_closure_signature`: the least of its
    /// callable bounds' kinds; none for a function pointer) and the node of
    /// the pending callable goal that gave it, [`NONE`] without one. The
    /// operand of a cast expects the cast's type: `(|x| x) as fn(&u8) ->
    /// &u8`. An async closure's signature has the value of the future it gives as
    /// its result.
    fn closure_expectation(
        &mut self,
        expect: Expect,
        arity: usize,
        is_async: bool,
    ) -> (Option<T>, Option<u8>, u32, Option<SelectedCallable>) {
        let (Expect::Has(e) | Expect::Cast(e)) = expect else {
            return (None, None, NONE, None);
        };
        match self.view(e) {
            View::Function { params, .. } => (
                (self.inf.child_count(params, &self.cx.out.types) == arity).then_some(e),
                None,
                NONE,
                None,
            ),
            View::Var(_) => {
                let e = self.inf.shallow(e);
                let mut found: Option<(u32, T, usize, u32)> = None;
                // The closure's bounds by other traits, whose supertraits
                // may be callable.
                let mut others: Vec<(usize, u32)> = Vec::new();
                for (at, g) in self.goals.iter().enumerate().rev() {
                    // A use's goals are pushed together.
                    if found.is_some_and(|(_, _, at, _)| self.goals[at].node != g.node) {
                        break;
                    }
                    if g.targs.first().is_none_or(|&t| self.inf.shallow(t) != e) {
                        continue;
                    }
                    if self.any_callable_kind(g.def, is_async).is_none() {
                        others.push((at, g.def));
                    } else if g.targs.len() > 1 && found.is_none() {
                        found = Some((g.def, g.targs[1], at, g.binder));
                    }
                }
                others.retain(|&(_, def)| self.cx.callable_super_kind(def, is_async).is_some());
                // A source callable bound's signature: its inputs' tuple,
                // then the exact `FnOnce::Output` (or `AsyncFnOnce::Output`)
                // its equality projects, under the bound's binder.
                let found = match found {
                    Some((def, args, at, binder)) if self.cx.k.callable_kind(def).is_none() => {
                        let goal_node = self.goals[at].node;
                        self.source_callable_sig((e, def), args, binder, is_async, goal_node)
                            .map(|(sig, selected)| (sig, at, selected))
                    }
                    other => other.map(|(_, sig, at, _)| (sig, at, None)),
                };
                let found = found.or_else(|| {
                    let mut supers = others.iter().map(|&(at, _)| at);
                    supers.find_map(|at| {
                        let (sig, selected) = self.supertrait_goal_sig(at, is_async)?;
                        Some((sig, at, selected))
                    })
                });
                let Some((sig, at, selected)) = found else {
                    return match self.defining_callable_sig(e).filter(|_| !is_async) {
                        Some((sig, kind)) => (Some(sig), Some(kind), NONE, None),
                        None => (None, None, NONE, None),
                    };
                };
                // The use's other callable bounds on the closure: its
                // goals are pushed together.
                let node = self.goals[at].node;
                let mut kind = None::<u8>;
                for g in self.goals[..=at]
                    .iter()
                    .rev()
                    .take_while(|g| g.node == node)
                {
                    if let Some(k) = self.any_callable_kind(g.def, is_async)
                        && g.targs.first().is_some_and(|&t| self.inf.shallow(t) == e)
                    {
                        kind = Some(kind.map_or(k, |m| m.min(k)));
                    }
                }
                for (at, def) in others {
                    if self.goals[at].node == node {
                        let given = self.cx.callable_super_kind(def, is_async);
                        kind = super::callable::least(kind, given);
                    }
                }
                (Some(sig), kind, node.index(), selected)
            }
            // An object expectation (rustc's `deduce_closure_signature`
            // of `ty::Dynamic`, through `&`'s unsized hint): its callable
            // signature (`&move|_|x` as `&dyn for<'b> Fn(&'b u8) ->
            // &'static u8`, `quantified-dispatch/capture-as-static`).
            _ => {
                let Some(ty) = self.inf.shallow(e).as_canon() else {
                    return match self.local_object_sig(e) {
                        Some((kind, sig, n)) => {
                            let sig = (n == arity).then(|| self.expected_body(sig, is_async));
                            (sig, Some(kind), NONE, None)
                        }
                        None => (None, None, NONE, None),
                    };
                };
                if !matches!(self.cx.out.types.kind(ty), TyKind::Dynamic { .. }) {
                    return (None, None, NONE, None);
                }
                let Some((kind, sig)) = self
                    .cx
                    .object_callable(ty)
                    .or_else(|| self.cx.source_object_sig(ty))
                else {
                    let sig = self.supertrait_object_sig(ty).filter(|s| s.1 == arity);
                    let sig = sig.map(|(sig, _)| self.expected_body(sig, is_async));
                    return (sig, None, NONE, None);
                };
                let TyKind::Function { params, .. } = self.cx.out.types.kind(sig) else {
                    return (None, None, NONE, None);
                };
                let fits = self.cx.out.types.list(params).len() == arity;
                let sig = fits.then(|| self.expected_body(T::canon(sig), is_async));
                (sig, Some(kind), NONE, None)
            }
        }
    }

    /// The signature of object `ty` of a trait with a source core's
    /// callable supertrait, and its number of inputs: the `Output` equality
    /// that bound fixes (rustc's object types carry their supertraits'
    /// projections). A closure that the object expects takes it, without a
    /// callable kind.
    pub(super) fn supertrait_object_sig(&mut self, ty: TyId) -> Option<(T, usize)> {
        let refs = self.object_bounds(ty, true);
        let traits = &self.cx.out.traits;
        let equality = refs.iter().find(|r| {
            let owner = traits.assoc_of.get(&r.def);
            owner.is_some_and(|&at| {
                traits.lang_of(traits.decls[at as usize].def) == Some(super::traits::Lang::FnOnce)
            })
        })?;
        let types = &self.cx.out.types;
        let &[_, inputs, output] = types.list(equality.targs) else {
            return None;
        };
        let TyKind::Tuple(inputs) = types.kind(inputs) else {
            return None;
        };
        let params: Vec<T> = types.list(inputs).iter().map(|&t| T::canon(t)).collect();
        let output = T::canon(output);
        let sig = match self.quantified_sig(&params, output) {
            Some(sig) => sig,
            None => self.inf.function(0, &params, output, false),
        };
        Some((sig, params.len()))
    }

    /// The signature that goal `at`'s trait expects of a closure by its
    /// callable supertrait, together with its retained slot expectation when
    /// `QDEPTH` slots remain open.
    fn supertrait_goal_sig(
        &mut self,
        at: usize,
        is_async: bool,
    ) -> Option<(T, Option<SelectedCallable>)> {
        let goal = self.goals[at].clone();
        let args = (goal.regions).or_else(|| self.quantified_args.get(&goal.serial).copied());
        let bound = (goal.def, args.unwrap_or(List::EMPTY));
        self.supertrait_sig_selected(
            bound,
            &goal.targs,
            is_async,
            (goal.node.index(), goal.binder),
        )
    }

    /// The signature that a bound by trait `def` at lifetime arguments
    /// `args` and type arguments `targs` expects of a closure by its
    /// callable supertrait: `fn(u32) -> bool` for `F: Rule` with `trait
    /// Rule: Fn(u32) -> bool` (rustc's `deduce_closure_signature` reads the
    /// elaborated bounds).
    pub(super) fn supertrait_sig(
        &mut self,
        bound: (u32, List),
        targs: &[T],
        is_async: bool,
    ) -> Option<T> {
        self.supertrait_sig_selected(bound, targs, is_async, (NONE, 0))
            .map(|(sig, _)| sig)
    }

    fn supertrait_sig_selected(
        &mut self,
        (def, args): (u32, List),
        targs: &[T],
        is_async: bool,
        (goal_node, binder): (u32, u32),
    ) -> Option<(T, Option<SelectedCallable>)> {
        let args = self.cx.out.types.list(args);
        let regions: Vec<Region> = args.iter().map(|&raw| Region::from_raw(raw)).collect();
        // The bound's own lifetimes precede the supertrait's.
        let slots = regions
            .iter()
            .filter_map(|&r| super::quantified::local_slot(r, 0));
        let mut own = slots.max().map_or(0, |slot| slot + 1);
        for &t in targs {
            own = own.max(self.own_lifetimes(t));
        }
        let closure = self.cx.object_closure(def);
        let identity = self.cx.identity_targs(def);
        let identity: Vec<TyId> = self.cx.out.types.list(identity).to_vec();
        let library = |a: &TraitRef| self.cx.k.callable_kind(a.def).is_some();
        if closure.apps.iter().any(library) {
            let apps = (self.cx.out).closure_apps_of(&closure, &regions, &identity, own);
            let app = apps.iter().find(|a| library(a))?;
            let &sig = self.cx.out.types.list(app.targs).get(1)?;
            return Some((
                self.inf.instantiate(&mut self.cx.out.types, sig, targs),
                None,
            ));
        }
        let form = (own, is_async);
        let given = (self.cx.out).callable_super(&closure, &regions, &identity, form);
        // An ordinary callable's output is an async closure's future.
        let future = is_async && given.is_none();
        let (inputs_tmpl, output_tmpl) = given.or_else(|| {
            let form = (own, false);
            is_async.then(|| (self.cx.out).callable_super(&closure, &regions, &identity, form))?
        })?;
        let types = &mut self.cx.out.types;
        let inputs = self.inf.instantiate(types, inputs_tmpl, targs);
        let output = self.inf.instantiate(types, output_tmpl, targs);
        let View::Tuple(inputs) = self.view(inputs) else {
            return None;
        };
        let types = &self.cx.out.types;
        let params: Vec<T> = (0..self.inf.child_count(inputs, types))
            .map(|at| self.inf.child(inputs, types, at))
            .collect();
        let (sig, selected) = match self.quantified_sig(&params, output) {
            Some(sig) => (sig, None),
            None => {
                let sig = self.outer_sig(&params, output);
                let selected = (goal_node != NONE)
                    .then(|| {
                        self.selected_from_open(
                            (goal_node, def, binder),
                            &params,
                            (!future).then_some(output),
                            inputs_tmpl,
                            (!future).then_some(output_tmpl),
                        )
                    })
                    .flatten();
                (sig, selected)
            }
        };
        let sig = match future {
            true => self.expected_body(sig, true),
            false => sig,
        };
        Some((sig, selected))
    }

    /// The callable kind, signature and arity of a source core's callable
    /// local object `e` over pending arguments ([`super::callobj`]'s
    /// `source_object_sig` of a known one: std's `run_with_cstr(bytes,
    /// &|k| ..)` for `&dyn Fn(&CStr) -> io::Result<T>`).
    fn local_object_sig(&mut self, e: T) -> Option<(u8, T, usize)> {
        let types = &self.cx.out.types;
        let (shape, children) = self.inf.object_targs(e, types)?;
        let s = types.dyn_shape(shape);
        let (principal, binders, assoc) = (s.principal, s.binders, s.assoc.to_vec());
        let kind = self.cx.out.traits.lang_of(principal)?.callable_kind()?;
        let n = children.len().checked_sub(assoc.len())?;
        let View::Tuple(inputs) = self.view(*children[..n].first()?) else {
            return None;
        };
        let at = assoc
            .iter()
            .position(|&d| self.cx.k.name(self.cx.k.defs[d as usize].name) == "Output")?;
        let types = &self.cx.out.types;
        let params: Vec<T> = (0..self.inf.child_count(inputs, types))
            .map(|i| self.inf.child(inputs, types, i))
            .collect();
        Some((
            kind,
            self.inf.function(binders, &params, children[n + at], false),
            params.len(),
        ))
    }

    /// Trait `def`'s callable kind (`Fn` 0, `FnMut` 1, `FnOnce` 2): the
    /// course library's or a source core's, or for an async closure an
    /// async callable trait's.
    fn any_callable_kind(&self, def: u32, is_async: bool) -> Option<u8> {
        let lang = || self.cx.out.traits.lang_of(def);
        self.cx
            .k
            .callable_kind(def)
            .or_else(|| lang()?.callable_kind())
            .or_else(|| lang().filter(|_| is_async)?.async_callable_kind())
    }

    /// The signature a goal of source callable trait `def` on closure
    /// variable `e` with inputs' tuple `args` expects (rustc's
    /// `deduce_sig_from_projection`): `fn(args..) -> O` for the exact
    /// pending `FnOnce::Output` (or `AsyncFnOnce::Output`) projection of `e`
    /// at `goal_node`, a fresh result without one. Retains the selected
    /// quantified slot provenance whenever `QDEPTH` slots remain open.
    fn source_callable_sig(
        &mut self,
        (e, def): (T, u32),
        args: T,
        binder: u32,
        is_async: bool,
        goal_node: NodeId,
    ) -> Option<(T, Option<SelectedCallable>)> {
        let View::Tuple(children) = self.view(args) else {
            return None;
        };
        let types = &self.cx.out.types;
        let params: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        let traits = &self.cx.out.traits;
        let futures = |d: u32| {
            traits
                .lang_of(d)
                .is_some_and(|l| l.async_callable_kind().is_some())
        };
        // An ordinary bound's output is the async closure's future.
        let future = is_async && !futures(def);
        let output_proj = self.find_callable_output(e, args, goal_node, is_async && !future);
        let result = match output_proj {
            Some((output, _, _)) if future => self.expected_value(output),
            Some((output, _, _)) => output,
            None => self.inf.new_var(VarKind::General),
        };
        // A quantified bound's own regions (its environment form, e.g.
        // `Fn(&L) -> &L`'s elided input) bind the signature itself.
        if let Some(sig) = self.quantified_sig(&params, result) {
            return Some((sig, None));
        }
        let sig = self.inf.function(binder, &params, result, false);
        let selected = self.build_source_selected(
            (goal_node.index(), def, binder),
            &params,
            result,
            output_proj,
            future,
        );
        Some((sig, selected))
    }

    /// Finds the exact pending `FnOnce::Output` (or `AsyncFnOnce::Output`
    /// when `async_output`) projection for closure subject `e` and input
    /// tuple `args` at `goal_node`, returning `(var, quantified, template)`.
    fn find_callable_output(
        &mut self,
        e: T,
        args: T,
        goal_node: NodeId,
        async_output: bool,
    ) -> Option<(T, bool, TyId)> {
        let target_node = goal_node.index();
        let args_shallow = self.inf.shallow(args);
        let mut best: Option<(u8, usize)> = None;
        for at in (0..self.inf.projections.len()).rev() {
            let p = &self.inf.projections[at];
            let owner_ok = match self.cx.out.traits.lang_of(p.owner) {
                Some(Lang::AsyncFnOnce) if async_output => true,
                Some(Lang::FnOnce) if !async_output => true,
                Some(lang) if async_output => lang.async_callable_kind().is_some(),
                Some(lang) => lang.callable_kind().is_some(),
                None => false,
            };
            if !owner_ok || self.cx.k.name(self.cx.k.defs[p.def as usize].name) != "Output" {
                continue;
            }
            let Some(&subj) = p.targs.first() else {
                continue;
            };
            let arg_t = p.targs.get(1).copied();
            let bound = p.bound;
            if self.inf.shallow(subj) != e {
                continue;
            }
            let same_args = arg_t.is_some_and(|a| self.inf.shallow(a) == args_shallow);
            let same_node = bound == target_node;
            let rank = match (same_node, same_args) {
                (true, true) => 3,
                (true, false) => 2,
                (false, true) => 1,
                (false, false) => 0,
            };
            if best.is_none_or(|(b, _)| rank > b) {
                best = Some((rank, at));
                if rank == 3 {
                    break;
                }
            }
        }
        best.map(|(_, at)| {
            let p = &self.inf.projections[at];
            (p.var, p.quantified, p.value)
        })
    }

    /// Retains the exact bound-slot map for an open source callable goal
    /// whenever the selected predicate actually carries quantified slots.
    fn build_source_selected(
        &mut self,
        (bound_use, predicate, binder): (u32, u32, u32),
        params: &[T],
        result: T,
        output_proj: Option<(T, bool, TyId)>,
        future: bool,
    ) -> Option<SelectedCallable> {
        let quantified = match output_proj {
            Some((_, q, _)) => q || binder > 0,
            None => {
                binder > 0
                    || params.iter().any(|&p| self.own_lifetimes(p) > 0)
                    || self.own_lifetimes(result) > 0
            }
        };
        if !quantified {
            return None;
        }
        let mut arena = SlotArena::default();
        let mut memo = FxMap::default();
        let mut seen = Vec::new();
        let param_slots: Vec<u32> = params
            .iter()
            .map(|&p| self.slot_from_t(&mut arena, p, 0, &mut memo, &mut seen))
            .collect();
        let result_slot = if future {
            let future_val = output_proj.and_then(|(out, _, _)| self.find_future_output_tmpl(out));
            match future_val {
                Some(tmpl) => arena.intern_ty(&self.cx.out.types, tmpl, 0, &mut memo),
                None => 0,
            }
        } else {
            let from_t = self.slot_from_t(&mut arena, result, 0, &mut memo, &mut seen);
            if from_t != 0 {
                from_t
            } else if let Some((_, _, tmpl)) = output_proj
                && tmpl != NONE
            {
                arena.intern_ty(&self.cx.out.types, tmpl, 0, &mut memo)
            } else {
                0
            }
        };
        if param_slots.iter().all(|&s| s == 0) && result_slot == 0 {
            return None;
        }
        Some(SelectedCallable {
            bound_use,
            predicate,
            binder,
            slots: SlotPolicy::Template {
                arena,
                params: param_slots,
                result: result_slot,
            },
        })
    }

    /// The declared `Future::Output` template for pending future variable
    /// `future`, when quantified.
    fn find_future_output_tmpl(&mut self, future: T) -> Option<TyId> {
        let future = self.inf.shallow(future);
        let future_def = self.cx.suspension().future?.future_def;
        for at in (0..self.inf.projections.len()).rev() {
            let p = &self.inf.projections[at];
            if p.owner != future_def || !p.quantified || p.value == NONE {
                continue;
            }
            let Some(&subj) = p.targs.first() else {
                continue;
            };
            let value = p.value;
            if self.inf.shallow(subj) == future {
                return Some(value);
            }
        }
        None
    }

    /// Builds a [`SelectedCallable`] from open instantiated supertrait
    /// `(params, output)` (preserving pending projections), falling back to
    /// unsubstituted templates where needed.
    fn selected_from_open(
        &mut self,
        (bound_use, predicate, binder): (u32, u32, u32),
        params: &[T],
        output: Option<T>,
        inputs_tmpl: TyId,
        output_tmpl: Option<TyId>,
    ) -> Option<SelectedCallable> {
        let types = &self.cx.out.types;
        let has_any = super::quantified::has_local(types, inputs_tmpl)
            || output_tmpl.is_some_and(|o| super::quantified::has_local(types, o));
        if !has_any {
            return None;
        }
        let TyKind::Tuple(items) = types.kind(inputs_tmpl) else {
            return None;
        };
        let tmpl_params: Vec<TyId> = types.list(items).to_vec();
        let mut arena = SlotArena::default();
        let mut memo = FxMap::default();
        let mut seen = Vec::new();
        let param_slots: Vec<u32> = params
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let s = self.slot_from_t(&mut arena, p, 0, &mut memo, &mut seen);
                if s != 0 {
                    s
                } else {
                    tmpl_params
                        .get(i)
                        .map_or(0, |&t| arena.intern_ty(&self.cx.out.types, t, 0, &mut memo))
                }
            })
            .collect();
        let result_slot = match output {
            Some(out) => {
                let s = self.slot_from_t(&mut arena, out, 0, &mut memo, &mut seen);
                if s != 0 {
                    s
                } else {
                    output_tmpl.map_or(0, |o| arena.intern_ty(&self.cx.out.types, o, 0, &mut memo))
                }
            }
            None => 0,
        };
        if param_slots.iter().all(|&s| s == 0) && result_slot == 0 {
            return None;
        }
        Some(SelectedCallable {
            bound_use,
            predicate,
            binder,
            slots: SlotPolicy::Template {
                arena,
                params: param_slots,
                result: result_slot,
            },
        })
    }

    /// `for<..> fn(params..) -> result` for an open higher-ranked call whose
    /// `params` or `result` still contain inference variables (so
    /// [`Self::quantified_sig`] could not resolve them), rebinding `QDEPTH`
    /// regions into the signature's own binder so calling it opens them
    /// instead of leaking `QDEPTH` into the body.
    pub(super) fn quantified_open_sig(&mut self, params: &[T], result: T) -> Option<T> {
        let mut count = self.own_lifetimes(result);
        for &p in params {
            count = count.max(self.own_lifetimes(p));
        }
        if count == 0 {
            return None;
        }
        let mut bound_count = 0u32;
        let mut canon_memo = FxMap::default();
        let mapped_params: Vec<T> = params
            .iter()
            .map(|&p| self.canonical_open_t(p, 0, &mut bound_count, &mut canon_memo))
            .collect();
        let mapped_result = self.canonical_open_t(result, 0, &mut bound_count, &mut canon_memo);
        (bound_count > 0).then(|| {
            self.inf
                .function(bound_count, &mapped_params, mapped_result, false)
        })
    }

    /// Rebinds `QDEPTH` regions of open inference type `t` at binder depth
    /// `depth` into canonical `bound(depth, slot)` form (copy-on-write).
    fn canonical_open_t(
        &mut self,
        t: T,
        depth: u32,
        count: &mut u32,
        canon_memo: &mut FxMap<(TyId, u32), TyId>,
    ) -> T {
        use super::quantified::{canonical_region, local_slot};
        let t = self.inf.shallow(t);
        if let Some(ty) = t.as_canon() {
            if !self.cx.out.types.has_regions(ty) {
                return t;
            }
            let cell = std::cell::Cell::new(*count);
            let canonical = |r: Region, d: u32| {
                if let Some(i) = local_slot(r, d) {
                    cell.set(cell.get().max(i + 1));
                }
                canonical_region(r, d)
            };
            let mapped = super::declproof::map_outer::<true, true>(
                &mut self.cx.out.types,
                ty,
                depth,
                &canonical,
                canon_memo,
            );
            *count = cell.get();
            return T::canon(mapped);
        }
        if self.inf.is_var(t) {
            return t;
        }
        let Some(shape) = self.inf.local_shape(t) else {
            return t;
        };
        let map_reg = |r: Region, d: u32, count: &mut u32| {
            if let Some(i) = local_slot(r, d) {
                *count = (*count).max(i + 1);
            }
            canonical_region(r, d)
        };
        match shape {
            Shape::Reference(mutable, region, referent) => {
                let r2 = map_reg(region, depth, count);
                let ref2 = self.canonical_open_t(referent, depth, count, canon_memo);
                if r2 == region && ref2 == referent {
                    t
                } else {
                    self.inf.shape(Shape::Reference(mutable, r2, ref2))
                }
            }
            Shape::Tuple(start, end) => {
                let items = self.inf.local_children((start, end));
                let mut changed = false;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, depth, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                if changed { self.inf.tuple(&mapped) } else { t }
            }
            Shape::Array(elem, len) => {
                let e2 = self.canonical_open_t(elem, depth, count, canon_memo);
                if e2 == elem {
                    t
                } else {
                    self.inf.shape(Shape::Array(e2, len))
                }
            }
            Shape::ArrayN(elem, len) => {
                let e2 = self.canonical_open_t(elem, depth, count, canon_memo);
                if e2 == elem {
                    t
                } else {
                    self.inf.shape(Shape::ArrayN(e2, len))
                }
            }
            Shape::Slice(elem) => {
                let e2 = self.canonical_open_t(elem, depth, count, canon_memo);
                if e2 == elem {
                    t
                } else {
                    self.inf.shape(Shape::Slice(e2))
                }
            }
            Shape::Pattern(base, pat) => {
                let b2 = self.canonical_open_t(base, depth, count, canon_memo);
                if b2 == base {
                    t
                } else {
                    self.inf.shape(Shape::Pattern(b2, pat))
                }
            }
            Shape::Pointer(mutable, pointee) => {
                let p2 = self.canonical_open_t(pointee, depth, count, canon_memo);
                if p2 == pointee {
                    t
                } else {
                    self.inf.shape(Shape::Pointer(mutable, p2))
                }
            }
            Shape::Adt { def, args, targs } => {
                let args2 =
                    map_region_list_cow(&mut self.cx.out.types, args, |r| map_reg(r, depth, count));
                let items = self.inf.local_children(targs);
                let mut changed = args2 != args;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, depth, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                if changed {
                    self.inf.adt(def, args2, &mapped)
                } else {
                    t
                }
            }
            Shape::Opaque { id, args, targs } => {
                let args2 =
                    map_region_list_cow(&mut self.cx.out.types, args, |r| map_reg(r, depth, count));
                let items = self.inf.local_children(targs);
                let mut changed = args2 != args;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, depth, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                if changed {
                    self.inf.opaque(id, args2, &mapped)
                } else {
                    t
                }
            }
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let r2 = map_reg(region, depth, count);
                let inner = depth
                    + self
                        .cx
                        .out
                        .types
                        .object_level(self.cx.out.types.list(shape));
                let args2 =
                    map_region_list_cow(&mut self.cx.out.types, args, |r| map_reg(r, inner, count));
                let items = self.inf.local_children(targs);
                let mut changed = r2 != region || args2 != args;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, inner, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                if changed {
                    self.inf.dynamic((shape, args2, r2), &mapped)
                } else {
                    t
                }
            }
            Shape::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let items = self.inf.local_children(params);
                let mut changed = false;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, depth + 1, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                let res2 = self.canonical_open_t(result, depth + 1, count, canon_memo);
                changed |= res2 != result;
                if changed {
                    self.inf
                        .function_abi(binders, &mapped, res2, is_unsafe, c_abi)
                } else {
                    t
                }
            }
            Shape::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let args2 = if args != List::EMPTY && args != self.cx.out.types.item_marker {
                    map_region_list_cow(&mut self.cx.out.types, args, |r| map_reg(r, depth, count))
                } else {
                    args
                };
                let sig2 = self.canonical_open_t(sig, depth, count, canon_memo);
                let items = self.inf.local_children(targs);
                let mut changed = args2 != args || sig2 != sig;
                let mapped: Vec<T> = items
                    .into_iter()
                    .map(|c| {
                        let m = self.canonical_open_t(c, depth, count, canon_memo);
                        changed |= m != c;
                        m
                    })
                    .collect();
                if changed {
                    self.inf.fn_item(def, sig2, args2, &mapped)
                } else {
                    t
                }
            }
            Shape::Var(_) | Shape::Len(_) | Shape::Closure { .. } => t,
        }
    }

    /// `fn(params..) -> result` of types whose lifetimes lie outside the
    /// signature's binder (`F: Fn(&'x u8) -> &'x u8`).
    pub(super) fn outer_sig(&mut self, params: &[T], result: T) -> T {
        let mut below = |t: T| match self.resolve(t) {
            Some(c) => T::canon(self.cx.out.types.shift(c, 1)),
            None => t,
        };
        let params: Vec<T> = params.iter().map(|&t| below(t)).collect();
        let result = below(result);
        self.inf.function(0, &params, result, false)
    }

    /// `for<..> fn(params..) -> result` when complete `params` and `result`
    /// name a quantified bound's own regions ([`super::quantified::QDEPTH`]
    /// form), rebound by the signature in canonical form.
    pub(super) fn quantified_sig(&mut self, params: &[T], result: T) -> Option<T> {
        use super::quantified::{canonical_region, has_local, local_slot};
        let items = (params.iter().chain([&result]))
            .map(|&t| self.resolve(t))
            .collect::<Option<Vec<TyId>>>()?;
        if !items.iter().any(|&t| has_local(&self.cx.out.types, t)) {
            return None;
        }
        let count = std::cell::Cell::new(0u32);
        let canonical = |r: super::ty::Region, depth: u32| {
            if let Some(i) = local_slot(r, depth) {
                count.set(count.get().max(i + 1));
            }
            canonical_region(r, depth)
        };
        let mut memo = FxMap::default();
        let mapped: Vec<T> = (items.into_iter())
            .map(|t| {
                T::canon(super::declproof::map_outer::<true, true>(
                    &mut self.cx.out.types,
                    t,
                    0,
                    &canonical,
                    &mut memo,
                ))
            })
            .collect();
        let (&result, params) = mapped.split_last()?;
        Some(self.inf.function(count.get(), params, result, false))
    }

    /// Expected input or result `t` of a closure, as its body sees it, with
    /// the lifetimes of a quantified bound still in its environment form (a
    /// part of the signature is open) as unrecorded regions. The body gives
    /// its types to closures of its own, whose signatures would take such a
    /// lifetime for one of theirs.
    fn unquantified(&mut self, t: T) -> T {
        let count = self.own_lifetimes(t);
        if count == 0 {
            return t;
        }
        let opened = vec![Region::AUTOREF; count as usize];
        let types = &mut self.cx.out.types;
        (self.inf).instantiate_bound(types, t, &opened, super::quantified::QDEPTH)
    }

    /// The number of a quantified bound's own lifetimes up to the last that
    /// `t` names.
    fn own_lifetimes(&mut self, t: T) -> u32 {
        use super::quantified::{is_local, slot_count};
        let mut count = 0;
        let mut note = |r: Region| {
            if let Some((_, i)) = r.as_bound().filter(|_| is_local(r)) {
                count = count.max(i + 1);
            }
        };
        let mut known = 0;
        let mut stack = vec![t];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            let types = &self.cx.out.types;
            if let Some(c) = t.as_canon() {
                known = known.max(slot_count(types, c));
                continue;
            }
            match self.inf.view(t, types) {
                View::Tuple(children) | View::Adt(_, children) => {
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n).map(|at| self.inf.child(children, types, at)));
                    let args = self.inf.adt_args(t, types).unwrap_or(List::EMPTY);
                    (types.list(args).iter()).for_each(|&raw| note(Region::from_raw(raw)));
                }
                View::Reference(_, region, inner) => {
                    note(region);
                    stack.push(inner);
                }
                View::Array(e, _) | View::ArrayN(e, _) | View::Slice(e) | View::Pointer(_, e) => {
                    stack.push(e)
                }
                _ => {
                    if let Some((args, region)) = self.inf.object_regions(t) {
                        (types.list(args).iter()).for_each(|&raw| note(Region::from_raw(raw)));
                        note(region);
                    }
                    if let Some((_, items)) = self.inf.object_targs(t, types) {
                        stack.extend(items);
                    }
                }
            }
        }
        known.max(count)
    }

    /// The closure a callee of type `callee` calls, its signature and the
    /// references it dereferences first.
    pub(super) fn closure_callee(&mut self, callee: T) -> Option<(u32, T, u8)> {
        let mut t = callee;
        for derefs in 0..8u8 {
            match self.view(t) {
                View::Closure(id) if self.is_generated(id) => return None,
                View::Closure(id) => return Some((id, self.closure_sig_of(id, t), derefs)),
                View::Reference(_, _, inner) => t = inner,
                _ => return None,
            }
        }
        None
    }

    /// The signature of a function item or pointer behind the references
    /// of callee type `callee`, their count and the callee's resolved
    /// type; `callee` itself one only when `stepped`, the referent of an
    /// overloaded step.
    pub(super) fn pointer_callee(&mut self, callee: T, stepped: bool) -> Option<(T, u8, T)> {
        let mut t = callee;
        for derefs in 0..8u8 {
            match self.view(t) {
                View::Reference(_, _, inner) => t = inner,
                View::FnItem(_, sig, _) if stepped || derefs > 0 => {
                    return Some((sig, derefs, self.resolve(t).map_or(t, T::canon)));
                }
                View::Function { .. } if stepped || derefs > 0 => {
                    return Some((t, derefs, self.resolve(t).map_or(t, T::canon)));
                }
                _ => return None,
            }
        }
        None
    }

    /// Closure `id` of type `from` as a function pointer of type `to` (rustc's
    /// `ClosureFnPointer`): only a closure mentioning no binding of its
    /// enclosing body coerces, and only to a pointer of Rust's own calling
    /// convention; its signature meets the pointer's.
    pub(super) fn closure_pointer(
        &mut self,
        node: NodeId,
        (id, from): (u32, T),
        to: T,
        is_unsafe: bool,
    ) -> TResult<()> {
        let foreign = matches!(self.view(to), View::Function { c_abi, .. } if !c_abi.is_rust());
        let shape = &self.cx.out.types.closures[id as usize];
        let generated = shape.generated.is_some() || shape.futures.is_some();
        if foreign || generated || self.closure_mentions_upvar(id) {
            return Err(self.error(node, super::INCOMPATIBLE));
        }
        let own = self.closure_sig_of(id, from);
        // A closure that took the target's signature from its expectation
        // meets it as it is: the semantic view interns no instance of it
        // (the reference's `region-coercion actual=closure expected=fn`).
        if self.cx.semantics
            && !is_unsafe
            && let (Some(a), Some(b)) = (self.resolve(own), self.resolve(to))
            && a == b
        {
            return Ok(());
        }
        let mut opened = self.instantiate_call(node, own);
        // An `unsafe` target (rustc's `ClosureFnPointer(Unsafe)`).
        if is_unsafe {
            opened = self.inf.as_unsafe(opened, &mut self.cx.out.types);
        }
        self.unify(node, opened, to)
    }

    /// Whether closure `id`'s body names a local binding outside it (an
    /// imported one's captures are counted).
    pub(super) fn closure_mentions_upvar(&self, id: u32) -> bool {
        let rec = &self.cx.out.closures.recs[id as usize];
        if rec.is_imported() {
            return !rec.captures.is_empty();
        }
        let ast = self.ast;
        let extent = self.cx.closure_extent(rec);
        let mut stack = vec![NodeId::from_index(rec.body)];
        while let Some(n) = stack.pop() {
            if matches!(ast.node(n).kind, Kind::Name | Kind::Path { .. })
                && let Some(def) = self.cx.reference(self.file, n, crate::names::Ns::Value)
            {
                let d = &self.cx.k.defs[def as usize];
                if matches!(
                    d.kind,
                    crate::names::DefKind::Local | crate::names::DefKind::Parameter
                ) && !extent.declares(self.cx.k, def)
                {
                    return true;
                }
            }
            crate::names::walk::children(ast, n, &mut stack);
        }
        false
    }

    /// Closure `id`'s signature in this body: its pending one, or its
    /// stated shape's.
    pub(super) fn closure_sig(&mut self, id: u32) -> T {
        if let Some(&at) = self.closure_at.get(&id) {
            return self.closures[at as usize].sig;
        }
        T::canon(self.cx.out.types.closures[id as usize].sig)
    }

    /// The signature a value of closure `id`'s type `t` is called with:
    /// [`Self::closure_sig`] under the type's arguments. Another
    /// definition's closure, an imported function's result, states it
    /// over its own generics.
    pub(super) fn closure_sig_of(&mut self, id: u32, t: T) -> T {
        let sig = self.closure_sig(id);
        match sig.as_canon() {
            Some(own) if self.cx.out.types.has_params(own) => {
                let targs = self.inf.closure_targs(t, &self.cx.out.types);
                self.inf.instantiate(&mut self.cx.out.types, own, &targs)
            }
            _ => sig,
        }
    }

    /// What `t` refers to through `derefs` references.
    fn behind(&mut self, mut t: T, derefs: u8) -> T {
        for _ in 0..derefs {
            if let View::Reference(_, _, inner) = self.view(t) {
                t = inner;
            }
        }
        t
    }

    /// The plain types view's callee borrow of closure call `node`
    /// through `derefs` references of `callee`: a shared reference to the
    /// closure in an `expression-borrow` region made before the
    /// arguments' (a `|x: &u8|` argument's regions follow it), its type
    /// interned as the writeback reaches it, after the body's closures
    /// (`c()`, `(|| {})()`, `d()` for `d = &c`; `c(); let d = || {};
    /// d();` lists both closures first).
    pub(super) fn closure_borrow(&mut self, node: NodeId, derefs: u8, callee: T) {
        let subject = self.behind(callee, derefs);
        let Some(referent) = self.resolve(subject) else {
            return;
        };
        let region = self.fresh_region(node, "expression-borrow");
        self.closure_borrows.push((region, referent));
        self.cx
            .out
            .closures
            .call_regions
            .insert(node_key(self.file, node.index()), region.raw());
    }

    /// Records call `node` of closure `id`'s value: its callee borrow
    /// waits for the closure's kind.
    pub(super) fn closure_call(&mut self, node: NodeId, id: u32, derefs: u8, callee: T) {
        let subject = self.behind(callee, derefs);
        self.fact(
            node,
            super::body::PFact::Callable {
                borrow: 0,
                derefs,
                receiver: subject,
            },
        );
        self.cx
            .out
            .closures
            .calls
            .push((node_key(self.file, node.index()), id));
        if self.cx.semantics {
            self.sem.called_closures.insert(id, ());
        }
    }

    /// Selects callable goal `subject: Kind(sig)` of closure `id`: its
    /// signature meets `sig`, and its kind must be at least as strong as
    /// `kind` once known.
    pub(super) fn select_closure(
        &mut self,
        (id, subject): (u32, T),
        kind: u8,
        sig: T,
        node: Option<NodeId>,
    ) -> Outcome {
        if self.is_generated(id) {
            return Outcome::Failed;
        }
        let own = self.closure_sig_of(id, subject);
        let opened = self.instantiate_call(node.unwrap_or(self.root), own);
        if !self.inf.probing() {
            self.normalize_named(sig);
        }
        self.inf.probe();
        let ok = self.inf.unify(opened, sig, &self.cx.out.types).is_ok();
        self.inf.rollback();
        if !ok {
            return Outcome::Failed;
        }
        let _ = self.inf.unify(opened, sig, &self.cx.out.types);
        let at = node.unwrap_or(self.root);
        self.cx
            .out
            .closures
            .needs
            .push((id, kind, self.file, at.index()));
        Outcome::Proved
    }

    /// States the body's closures' signatures as its typing completes,
    /// finalizing any retained quantified-slot expectations once across
    /// both regular and semantic views.
    pub(super) fn finish_closures(&mut self) -> TResult<()> {
        self.closure_at.clear();
        for p in std::mem::take(&mut self.closures) {
            let mut selected = if self.cx.out.closures.expectations.is_empty() {
                None
            } else {
                self.cx.out.closures.expectations.remove(&p.id)
            };
            if let Some(sel) = selected.as_mut()
                && sel.slots.has_pending()
            {
                self.resolve_pending_slots(sel);
            }
            let policy = selected.as_ref().map_or(&SlotPolicy::None, |s| &s.slots);
            let (param_annot, ret_annot) = self.closure_annotations(p.id, p.deduced);
            let mark = self.cx.out.types.len() as TyId;
            let raw_sig = self.resolved_closure_sig(&p)?;
            let sig = finalize_qdepth(
                &mut self.cx.out.types,
                raw_sig,
                policy,
                p.written.is_some(),
                (param_annot, ret_annot),
            );
            self.cx.out.types.closures[p.id as usize].sig = sig;
            // The plain types view lists an `async fn`'s own signature,
            // not its body's.
            let of_fn = self.cx.out.closures.recs[p.id as usize].of_fn;
            if self.cx.types_view && of_fn && sig >= mark {
                self.cx.out.types.hide(sig);
            }
            self.finish_generated(&p)?;
            let written = (p.written).and_then(|w| self.resolved_signature(w, p.deduced));
            if let Some(written) = written {
                let written = finalize_qdepth(
                    &mut self.cx.out.types,
                    written,
                    policy,
                    false,
                    (param_annot, ret_annot),
                );
                self.cx.out.closures.recs[p.id as usize].written = written;
            }
            // The body's lifetimes in it are not its binder's
            // (`borrowed-reader-inputs/callable`: `I` of `F: FnMut(&mut I)
            // -> O` is `Input<'a>`).
            let expected = (p.expected).and_then(|e| self.resolved_signature(e, true));
            if let Some(expected) = expected {
                let expected =
                    finalize_qdepth(&mut self.cx.out.types, expected, policy, false, (0, false));
                self.cx.out.closures.recs[p.id as usize].expected = expected;
            }
        }
        for (region, referent) in std::mem::take(&mut self.closure_borrows) {
            self.cx.out.types.intern(TyKind::Reference {
                mutable: false,
                region,
                referent,
            });
        }
        Ok(())
    }

    /// Signature `sig` resolved, a `deduced` one's open parts taking the
    /// body's types under its binder: a lifetime of the body's item in them
    /// is not one of the signature's own (`borrowed-callback-input/later`:
    /// `slot.edit(|_| {})` of a `Slot<_>` later given a `&'a u32`).
    fn resolved_signature(&mut self, sig: T, deduced: bool) -> Option<TyId> {
        match deduced && !self.cx.semantics && sig.as_canon().is_none() {
            true => self.deduced_signature(sig),
            false => self.resolve(sig),
        }
    }

    /// Open deduced signature `sig` resolved, each variable's value
    /// shifted under its binder.
    fn deduced_signature(&mut self, sig: T) -> Option<TyId> {
        let types = &mut self.cx.out.types;
        let binders = self.inf.binders(sig, types);
        let View::Function { params, result, .. } = self.inf.view(sig, types) else {
            return self.inf.resolve(sig, types);
        };
        if binders == 0 {
            return self.inf.resolve(sig, types);
        }
        let mut inputs = Vec::new();
        for at in 0..self.inf.child_count(params, types) {
            let input = self.inf.child(params, types, at);
            inputs.push(self.inf.resolve_shifted(input, 1, types)?);
        }
        let result = self.inf.resolve_shifted(result, 1, types)?;
        Some(types.function(binders, &inputs, result, false))
    }

    /// Pending closure `p`'s signature once inference ends; one it left
    /// open is the body's error, a generated body's its own.
    fn resolved_closure_sig(&mut self, p: &Pending) -> TResult<TyId> {
        if let Some(ty) = self.resolved_signature(p.sig, p.deduced) {
            return Ok(ty);
        }
        let generated = self.cx.out.types.closures[p.id as usize].generated;
        let node = match generated {
            Some(_) => self.cx.out.closures.recs[p.id as usize].node,
            None => self.root.index(),
        };
        Err(self.error(NodeId::from_index(node), super::ANNOTATIONS_NEEDED))
    }
}

/// How many closures hold each closure of `typed` in its body: what its
/// path names between them (`f::{{closure}}::{{closure}}`). An async
/// closure's futures are inside it, whose node they may have, and not in
/// one another.
pub fn nesting(k: &crate::names::Crate, typed: &super::Typed) -> Vec<u32> {
    let recs = &typed.closures.recs;
    let maker = |id: u32| typed.types.closures[id as usize].maker;
    let span = |id: u32| span_of(k, &recs[id as usize]);
    let mut depths: Vec<u32> = recs.iter().map(|rec| rec.depth).collect();
    let mut holders: Vec<u32> = Vec::new();
    for id in in_source_order(k, typed) {
        let (rec, own) = (&recs[id as usize], span(id));
        while let Some(&last) = holders.last() {
            let held = &recs[last as usize];
            if (held.def, held.file) == (rec.def, rec.file) && own.hi <= span(last).hi {
                break;
            }
            holders.pop();
        }
        let makes = maker(id);
        let holds = |&&at: &&u32| maker(at) == NONE || maker(at) != makes;
        depths[id as usize] = holders.iter().filter(holds).count() as u32;
        holders.push(id);
    }
    depths
}

/// The source of own closure `rec`.
fn span_of(k: &crate::names::Crate, rec: &ClosureRec) -> crate::lexer::Span {
    let ast = &k.files[rec.file as usize].ast;
    ast.node(NodeId::from_index(rec.node)).span
}

/// The crate's own closures by function, each function's in source order: a
/// closure before those it holds.
pub fn in_source_order(k: &crate::names::Crate, typed: &super::Typed) -> Vec<u32> {
    let recs = &typed.closures.recs;
    let mut order: Vec<u32> = (0..recs.len() as u32)
        .filter(|&id| !recs[id as usize].is_imported())
        .collect();
    order.sort_by_key(|&id| {
        let rec = &recs[id as usize];
        let span = span_of(k, rec);
        (rec.def, rec.file, span.lo, std::cmp::Reverse(span.hi), id)
    });
    order
}

impl super::Cx<'_> {
    /// The id of closure expression `node`, recording it at its first
    /// typing.
    pub(super) fn closure_id(
        &mut self,
        file: u32,
        node: NodeId,
        body: NodeId,
        def: u32,
        is_move: bool,
    ) -> u32 {
        let key = node_key(file, node.index());
        if let Some(&id) = self.out.closures.of_node.get(&key) {
            return id;
        }
        let id = self.push_closure(ClosureRec {
            file,
            origin: None,
            node: node.index(),
            body: body.index(),
            def,
            is_move,
            is_const: false,
            captures: Vec::new(),
            fake_reads: Vec::new(),
            index: NONE,
            depth: 0,
            open_result: false,
            stated_result: false,
            inferred_result: false,
            unexpected: false,
            annotated: 0,
            expected: NONE,
            expected_kind: 0,
            bound_sig: false,
            goal_sig: false,
            bound_use: NONE,
            of_fn: false,
            inherits: false,
            written: NONE,
        });
        self.out.closures.of_node.insert(key, id);
        id
    }

    /// Records closure `rec`, its shape open; its id.
    pub(super) fn push_closure(&mut self, rec: ClosureRec) -> u32 {
        let id = self.out.closures.recs.len() as u32;
        let identity = self.identity_targs(rec.def);
        self.out.closures.recs.push(rec);
        self.out.types.closures.push(ClosureShape {
            sig: NONE,
            fields: List::EMPTY,
            identity,
            kind: 0,
            ty: NONE,
            call: NONE,
            copy_fields: false,
            generated: None,
            yields: NONE,
            futures: None,
            maker: NONE,
            witnesses: None,
        });
        id
    }
}

impl Body<'_, '_> {
    /// Returns the non-equality pending projection index attached to open
    /// inference variable `t` (handling both single-projection and
    /// `MANY_PROJECTIONS` roots where e.g. `FnOnce::Output` unified directly
    /// with `Yokeable::Output`).
    fn pending_projection_for(&mut self, t: T) -> Option<usize> {
        let t = self.inf.shallow(t);
        let View::Var(var) = self.view(t) else {
            return None;
        };
        if let Some(at) = self.inf.pending_projection_of(var) {
            let p = &self.inf.projections[at];
            return (!p.done && !p.equality).then_some(at);
        }
        if self.inf.projection_state(t).is_some() {
            return None;
        }
        for at in (0..self.inf.projections.len()).rev() {
            let p = &self.inf.projections[at];
            if p.done || p.equality {
                continue;
            }
            let pvar = p.var;
            if self.inf.shallow(pvar) == t {
                return Some(at);
            }
        }
        None
    }

    /// Which positions of closure `id`'s own signature are user-annotated
    /// (never overwritten by restored `PendingProj` slots).
    fn closure_annotations(&self, id: u32, deduced: bool) -> (u32, bool) {
        if deduced {
            return (0, false);
        }
        let rec = &self.cx.out.closures.recs[id as usize];
        let ret_annot = matches!(
            self.ast.node(NodeId::from_index(rec.node)).kind,
            Kind::Closure { ret: Some(_), .. }
        );
        (rec.annotated, ret_annot)
    }

    /// Resolves any [`SlotNode::PendingProj`] entries in `selected` now that
    /// inference has completed, normalizing each projection under `mark`/`rollback`
    /// so no temporary types leak into any view.
    fn resolve_pending_slots(&mut self, selected: &mut SelectedCallable) {
        let SlotPolicy::Template { arena, .. } = &mut selected.slots else {
            return;
        };
        let env = self.env();
        let mut rewrite_memo = FxMap::default();
        let initial_len = arena.nodes.len();
        for idx in 0..initial_len {
            let (def, owner, args, targs, depth) = match &arena.nodes[idx] {
                SlotNode::PendingProj {
                    def,
                    owner,
                    args,
                    targs,
                    depth,
                    ..
                } => (*def, *owner, *args, targs.clone(), *depth),
                _ => continue,
            };
            let mut resolved_targs = Vec::with_capacity(targs.len());
            let mut complete = true;
            for &(t, child_slot) in &targs {
                let Some(mut ty) = self.resolve(t) else {
                    complete = false;
                    break;
                };
                if child_slot != 0 {
                    ty = rewrite_slot_ty(
                        &mut self.cx.out.types,
                        ty,
                        child_slot,
                        depth,
                        MODE_ALLOW_PENDING,
                        arena,
                        &mut rewrite_memo,
                    );
                }
                resolved_targs.push(ty);
            }
            if !complete {
                continue;
            }
            let mark = self.cx.out.types.mark();
            let list = self.cx.out.types.intern_list(&resolved_targs);
            let raw_proj = self.cx.out.types.intern(TyKind::Projection {
                def,
                owner,
                args,
                targs: list,
            });
            let norm = self.cx.normalize_keeping(raw_proj, &env);
            let mut from_memo = FxMap::default();
            let resolved_node = arena.intern_ty(&self.cx.out.types, norm, depth, &mut from_memo);
            self.cx.out.types.rollback(mark);
            if let SlotNode::PendingProj { resolved, .. } = &mut arena.nodes[idx] {
                *resolved = Some(resolved_node);
            }
        }
    }

    /// Collects all `QDEPTH` bound slots reachable inside inference type `t`
    /// (including pending projections) into `(mask, extra)`.
    fn collect_t_slots(
        &mut self,
        t: T,
        depth: u32,
        mask: &mut u64,
        extra: &mut Vec<u32>,
        seen: &mut Vec<usize>,
    ) {
        use super::quantified::{local_slot, visit_regions};
        let t = self.inf.shallow(t);
        if let Some(ty) = t.as_canon() {
            visit_regions(
                &self.cx.out.types,
                &[(ty, depth)],
                true,
                false,
                &mut |r, d| {
                    if let Some(slot) = local_slot(r, d) {
                        record_slot(slot, mask, extra);
                    }
                    false
                },
            );
            return;
        }
        if let View::Var(_) = self.view(t) {
            if let Some(at) = self.pending_projection_for(t)
                && !seen.contains(&at)
            {
                seen.push(at);
                let args = self.inf.projections[at].args;
                let targs = self.inf.projections[at].targs.clone();
                for &raw in self.cx.out.types.list(args) {
                    if let Some(slot) = local_slot(Region::from_raw(raw), depth) {
                        record_slot(slot, mask, extra);
                    }
                }
                for child in targs {
                    self.collect_t_slots(child, depth, mask, extra, seen);
                }
                seen.pop();
            }
            return;
        }
        let Some(shape) = self.inf.local_shape(t) else {
            return;
        };
        let note_list =
            |types: &Types, list: List, d: u32, mask: &mut u64, extra: &mut Vec<u32>| {
                for &raw in types.list(list) {
                    if let Some(slot) = local_slot(Region::from_raw(raw), d) {
                        record_slot(slot, mask, extra);
                    }
                }
            };
        match shape {
            Shape::Reference(_, r, inner) => {
                if let Some(slot) = local_slot(r, depth) {
                    record_slot(slot, mask, extra);
                }
                self.collect_t_slots(inner, depth, mask, extra, seen);
            }
            Shape::Tuple(s, e) => {
                for c in self.inf.local_children((s, e)) {
                    self.collect_t_slots(c, depth, mask, extra, seen);
                }
            }
            Shape::Array(e, _)
            | Shape::ArrayN(e, _)
            | Shape::Slice(e)
            | Shape::Pattern(e, _)
            | Shape::Pointer(_, e) => self.collect_t_slots(e, depth, mask, extra, seen),
            Shape::Adt { args, targs, .. }
            | Shape::Opaque { args, targs, .. }
            | Shape::Closure { args, targs, .. } => {
                note_list(&self.cx.out.types, args, depth, mask, extra);
                for c in self.inf.local_children(targs) {
                    self.collect_t_slots(c, depth, mask, extra, seen);
                }
            }
            Shape::FnItem {
                sig, args, targs, ..
            } => {
                if args != List::EMPTY && args != self.cx.out.types.item_marker {
                    note_list(&self.cx.out.types, args, depth, mask, extra);
                }
                self.collect_t_slots(sig, depth, mask, extra, seen);
                for c in self.inf.local_children(targs) {
                    self.collect_t_slots(c, depth, mask, extra, seen);
                }
            }
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                if let Some(slot) = local_slot(region, depth) {
                    record_slot(slot, mask, extra);
                }
                let inner = depth
                    + self
                        .cx
                        .out
                        .types
                        .object_level(self.cx.out.types.list(shape));
                note_list(&self.cx.out.types, args, inner, mask, extra);
                for c in self.inf.local_children(targs) {
                    self.collect_t_slots(c, inner, mask, extra, seen);
                }
            }
            Shape::Function { params, result, .. } => {
                for c in self.inf.local_children(params) {
                    self.collect_t_slots(c, depth + 1, mask, extra, seen);
                }
                self.collect_t_slots(result, depth + 1, mask, extra, seen);
            }
            Shape::Var(_) | Shape::Len(_) => {}
        }
    }

    /// Builds a [`SlotNode`] subtree from open inference type `t` at selection
    /// time: pending projections record their own bound slots, while ordinary
    /// inference variables become [`SlotNode::None`].
    fn slot_from_t(
        &mut self,
        arena: &mut SlotArena,
        t: T,
        depth: u32,
        memo: &mut FxMap<(TyId, u32), u32>,
        seen: &mut Vec<usize>,
    ) -> u32 {
        use super::quantified::local_slot;
        let t = self.inf.shallow(t);
        if let Some(ty) = t.as_canon() {
            return arena.intern_ty(&self.cx.out.types, ty, depth, memo);
        }
        if let View::Var(_) = self.view(t) {
            let Some(at) = self.pending_projection_for(t) else {
                return 0;
            };
            if seen.contains(&at) {
                return 0;
            }
            seen.push(at);
            let (mut mask, mut extra) = (0u64, Vec::new());
            let (def, owner, args) = (
                self.inf.projections[at].def,
                self.inf.projections[at].owner,
                self.inf.projections[at].args,
            );
            let targs = self.inf.projections[at].targs.clone();
            for &raw in self.cx.out.types.list(args) {
                if let Some(slot) = local_slot(Region::from_raw(raw), depth) {
                    record_slot(slot, &mut mask, &mut extra);
                }
            }
            let mut targ_slots = Vec::with_capacity(targs.len());
            for child in targs {
                self.collect_t_slots(child, depth, &mut mask, &mut extra, seen);
                let child_slot = self.slot_from_t(arena, child, depth, memo, seen);
                targ_slots.push((child, child_slot));
            }
            seen.pop();
            return if mask == 0 && extra.is_empty() {
                0
            } else {
                arena.push(SlotNode::PendingProj {
                    def,
                    owner,
                    args,
                    targs: targ_slots.into_boxed_slice(),
                    depth,
                    mask,
                    extra: extra.into_boxed_slice(),
                    resolved: None,
                })
            };
        }
        let Some(shape) = self.inf.local_shape(t) else {
            return 0;
        };
        let region_slots = |types: &Types, list: List, d: u32| -> Box<[Option<u32>]> {
            types
                .list(list)
                .iter()
                .map(|&raw| local_slot(Region::from_raw(raw), d))
                .collect()
        };
        match shape {
            Shape::Reference(_, region, referent) => {
                let slot = local_slot(region, depth);
                let ref_id = self.slot_from_t(arena, referent, depth, memo, seen);
                if slot.is_none() && ref_id == 0 {
                    0
                } else {
                    arena.push(SlotNode::Reference {
                        slot,
                        referent: ref_id,
                    })
                }
            }
            Shape::Tuple(start, end) => {
                let kids: Box<[u32]> = self
                    .inf
                    .local_children((start, end))
                    .into_iter()
                    .map(|c| self.slot_from_t(arena, c, depth, memo, seen))
                    .collect();
                if kids.iter().all(|&s| s == 0) {
                    0
                } else {
                    arena.push(SlotNode::Tuple(kids))
                }
            }
            Shape::Array(e, _)
            | Shape::ArrayN(e, _)
            | Shape::Slice(e)
            | Shape::Pattern(e, _)
            | Shape::Pointer(_, e) => {
                let inner = self.slot_from_t(arena, e, depth, memo, seen);
                if inner == 0 {
                    0
                } else {
                    arena.push(SlotNode::Elem(inner))
                }
            }
            Shape::Adt { args, targs, .. }
            | Shape::Opaque { args, targs, .. }
            | Shape::Closure { args, targs, .. } => {
                let args = region_slots(&self.cx.out.types, args, depth);
                let targs: Box<[u32]> = self
                    .inf
                    .local_children(targs)
                    .into_iter()
                    .map(|c| self.slot_from_t(arena, c, depth, memo, seen))
                    .collect();
                if args.iter().all(Option::is_none) && targs.iter().all(|&s| s == 0) {
                    0
                } else {
                    arena.push(SlotNode::Applied { args, targs })
                }
            }
            Shape::FnItem {
                sig, args, targs, ..
            } => {
                let args = if args != List::EMPTY && args != self.cx.out.types.item_marker {
                    region_slots(&self.cx.out.types, args, depth)
                } else {
                    Box::new([])
                };
                let sig_id = self.slot_from_t(arena, sig, depth, memo, seen);
                let targs: Box<[u32]> = self
                    .inf
                    .local_children(targs)
                    .into_iter()
                    .map(|c| self.slot_from_t(arena, c, depth, memo, seen))
                    .collect();
                if sig_id == 0 && args.iter().all(Option::is_none) && targs.iter().all(|&s| s == 0)
                {
                    0
                } else {
                    arena.push(SlotNode::FnItem {
                        sig: sig_id,
                        args,
                        targs,
                    })
                }
            }
            Shape::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let reg_slot = local_slot(region, depth);
                let inner = depth
                    + self
                        .cx
                        .out
                        .types
                        .object_level(self.cx.out.types.list(shape));
                let args = region_slots(&self.cx.out.types, args, inner);
                let targs: Box<[u32]> = self
                    .inf
                    .local_children(targs)
                    .into_iter()
                    .map(|c| self.slot_from_t(arena, c, inner, memo, seen))
                    .collect();
                if reg_slot.is_none()
                    && args.iter().all(Option::is_none)
                    && targs.iter().all(|&s| s == 0)
                {
                    0
                } else {
                    arena.push(SlotNode::Dynamic {
                        region: reg_slot,
                        args,
                        targs,
                    })
                }
            }
            Shape::Function { params, result, .. } => {
                let ps: Box<[u32]> = self
                    .inf
                    .local_children(params)
                    .into_iter()
                    .map(|c| self.slot_from_t(arena, c, depth + 1, memo, seen))
                    .collect();
                let res = self.slot_from_t(arena, result, depth + 1, memo, seen);
                if ps.iter().all(|&s| s == 0) && res == 0 {
                    0
                } else {
                    arena.push(SlotNode::Function {
                        params: ps,
                        result: res,
                    })
                }
            }
            Shape::Var(_) | Shape::Len(_) => 0,
        }
    }
}
