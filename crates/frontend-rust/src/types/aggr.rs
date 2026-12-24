//! Aggregate expressions in bodies: tuples, arrays and repeats, struct
//! expressions, field access and indexing.
//!
//! Struct expressions and field expressions select their variant and
//! fields here, once, and record them as facts ([`super::Fact::Aggregate`]
//! and [`super::Fact::Field`]) for the later phases. Field privacy is
//! checked from the body's module against each field's retained access.

use super::AdjustKind;
use super::body::{Body, Expect, PFact};
use super::infer::{Shape, T, View};
use super::storagefields::{FieldValue, LiteralListing};
use super::ty::{self, List, Region, TyKind};
use super::{INCOMPATIBLE, TResult};
use crate::literal::IntTy;
use crate::names::{DefKind, NONE, Ns, walk};
use crate::syntax::{Kind, ListId, NodeId};

/// The head of an aggregate expression ([`Body::head_mismatch`]): a
/// struct literal's aggregate, a tuple's arity, an array's length (none
/// for a repeat expression's).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Head {
    Adt(u32),
    Tuple(usize),
    Array(Option<u64>),
}

const BASE_REQUIRED: &str = "base expression required after `..`";
const DUPLICATE_INIT: &str = "duplicate field initializer";
pub(super) const UNKNOWN_FIELD: &str = "unknown aggregate field";
/// A base that is no struct, union or tuple, or not known to be one.
const NO_FIELDS: &str = "field access requires a known aggregate type";
const MISSING_FIELD: &str = "missing aggregate field initializer";
const UNION_INIT: &str = "union initializer requires exactly one field";
const UNION_UPDATE: &str = "functional update requires a struct";
pub(super) const PRIVATE_FIELD: &str = "aggregate field is private";
pub(super) const NOT_ARRAY: &str = "indexing requires a known array type";
const TUPLE_INDEX: &str = "tuple field index is out of range";
pub(super) const NO_CONSTRUCTOR: &str = "aggregate path requires a resolved constructor";
const OPEN_LITERAL: &str = "cannot construct another crate's non-exhaustive type";
/// A range form other than `a..b` (the library declares `Range` alone).
const RANGE_FORM: &str = "this range form requires actual source range declarations";
const REPEAT_COPY: &str = "repeated array element must implement Copy";

impl Body<'_, '_> {
    /// The canonical or local array type.
    /// The type of array expression `node`.
    fn array_of(&mut self, node: NodeId, elem: T, len: u64) -> T {
        let Some(elem) = elem.as_canon().filter(|_| !self.cx.semantics) else {
            return self.inf.shape(Shape::Array(elem, len));
        };
        let extent = self.cx.out.types.len();
        let array = self.cx.out.types.intern(TyKind::array(elem, len));
        if self.cx.patterns_view && self.literal_typed(node) {
            self.cx.out.types.hide_since(extent);
        }
        T::canon(array)
    }

    /// The active nodes of a syntax list.
    pub(super) fn active_list(&self, list: ListId) -> Vec<NodeId> {
        self.ast
            .list(list)
            .iter()
            .filter_map(|&raw| walk::active(self.ast, self.configured, NodeId::from_index(raw)))
            .collect()
    }

    /// Rejects an aggregate expression whose known expectation `expect`
    /// no value of its head (`head`) can coerce to: the reference reports
    /// the mismatch at the aggregate expression itself, before its
    /// elements or fields (`fn f() -> O { W { v: 1 } }`, `-> O {
    /// (1u8,) }`, `-> (u8, u8) { (1u8,) }`, `-> [u8; 2] { [1u8] }`), where
    /// a call's, a path's or a scalar literal's tail mismatch is the
    /// block's. An open expectation, a rigid projection (it may still
    /// normalize), `!` or an array of a symbolic length decides nothing.
    /// Whether `t`'s struct tail is unsized (rustc's `rvalue_hint` reads
    /// `struct_tail`), through open inference variables: `U<[_]>` for
    /// `U<T: ?Sized> { k: u8, v: T }` is; an open tail is taken as sized.
    fn tail_unsized(&mut self, mut t: T) -> bool {
        loop {
            if let Some(c) = self.inf.shallow(t).as_canon() {
                return !self.cx.out.types.is_sized(c);
            }
            let types = &self.cx.out.types;
            match self.inf.view(t, types) {
                View::Slice(_) => return true,
                View::Adt(def, children) => {
                    let Some(at) = types.tail_param(def) else {
                        return false;
                    };
                    if at as usize >= self.inf.child_count(children, types) {
                        return false;
                    }
                    t = self.inf.child(children, types, at as usize);
                }
                View::Tuple(children) => match self.inf.child_count(children, types) {
                    0 => return false,
                    n => t = self.inf.child(children, types, n - 1),
                },
                _ => return false,
            }
        }
    }

    pub(super) fn head_mismatch(
        &mut self,
        node: NodeId,
        head: Head,
        expect: Expect,
    ) -> TResult<()> {
        let Expect::Has(t) = expect else {
            return Ok(());
        };
        let t = self.inf.shallow(t);
        let differs = match self.view(t) {
            View::Var(_) | View::Never | View::Len(_) => false,
            View::Rigid => t
                .as_canon()
                .is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Param { .. })),
            View::Adt(def, _) => head != Head::Adt(def),
            View::Tuple(children) => {
                let n = self.inf.child_count(children, &self.cx.out.types);
                head != Head::Tuple(n)
            }
            View::Array(_, len) => {
                !matches!(head, Head::Array(have) if have.is_none_or(|have| have == len))
            }
            View::ArrayN(..) | View::Slice(_) => !matches!(head, Head::Array(_)),
            View::Prim
            | View::Pointer(..)
            | View::Reference(..)
            | View::Function { .. }
            | View::FnItem(..)
            | View::Closure(_)
            | View::Pattern(..) => true,
        };
        if differs {
            return Err(self.error(node, INCOMPATIBLE));
        }
        Ok(())
    }

    pub fn tuple_expr(&mut self, node: NodeId, items: ListId, expect: Expect) -> TResult<T> {
        let items = self.active_list(items);
        let borrowed = self.sem.borrowed_tuple.take() == Some(node.index());
        self.head_mismatch(node, Head::Tuple(items.len()), expect)?;
        // rustc's `check_expr_tuple` reads the expectation through
        // `resolve_vars_with_obligations`: the pending goals may make an
        // open one a tuple, whose elements are then coerced (`S.take((r,))`
        // with `impl A<(&mut u8,)> for S` reborrows `r`; rustc 1.98 accepts
        // a later use of `r`).
        let open = matches!(expect, Expect::Has(t) if matches!(self.view(t), View::Var(_)));
        if let (true, Expect::Has(t)) = (open, expect) {
            // The region walk meets an open expectation's tuple as a
            // whole (`impl-lifetimes/tuple-rhs`).
            self.fact(node, PFact::Uncoerced);
            self.progress_goals_for(t)?;
        }
        let expected: Option<Vec<T>> = match expect {
            Expect::Has(t) => match self.view(t) {
                View::Tuple(children) => {
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(children, types);
                    (n == items.len()).then(|| {
                        (0..n)
                            .map(|at| self.inf.child(children, types, at))
                            .collect()
                    })
                }
                // Still open: the elements have no expectation.
                _ => None,
            },
            _ => None,
        };
        let mut types = Vec::with_capacity(items.len());
        let open_outer = std::mem::take(&mut self.sem.open_element);
        let inferred_outer = std::mem::take(&mut self.sem.inferred_element);
        let mut typed = Ok(());
        for (at, &item) in items.iter().enumerate() {
            // A constant's value read as an element is stored in the tuple,
            // one of a nested tuple where it is read ([`Body::constant_wf`]).
            let nested = matches!(self.sem.consumer, Some((value, _)) if value == node);
            let at_tuple = if nested { item } else { node };
            let outer = self.sem.consumer.replace((item, at_tuple));
            self.sem.borrowed_tuple = borrowed.then(|| self.ungrouped(item).index());
            let t = self.tuple_element(node, item, at, &expected, (open, borrowed));
            self.sem.consumer = outer;
            match t {
                Ok(t) => types.push(t),
                Err(error) => {
                    typed = Err(error);
                    break;
                }
            }
        }
        let copied = std::mem::replace(&mut self.sem.open_element, open_outer);
        let inferred = std::mem::replace(&mut self.sem.inferred_element, inferred_outer);
        typed?;
        // The semantic view keeps one with an inferred element, and one
        // holding lifetimes to generalize.
        let plain = |t: &T| {
            t.as_canon()
                .is_some_and(|t| !self.cx.semantics || !self.cx.out.types.has_regions(t))
        };
        if !inferred && types.iter().all(plain) {
            let types: Vec<u32> = types.iter().map(|t| t.0).collect();
            return Ok(T::canon(self.cx.out.types.tuple(&types)));
        }
        let tuple = self.deferred_tuple(&types);
        if copied {
            self.aggregate_copy(node, tuple);
        }
        Ok(tuple)
    }

    /// The generalization of an element read from an associated constant of
    /// aggregate type in a tuple of a const argument a declaration writes
    /// (`definition-readiness/reference-only`: `X<{(<u8 as A>::C,
    /// 3usize).1}>`); a body's own and an enclosing tuple's element keep
    /// their types.
    fn declared_constant_element(&mut self, tuple: NodeId, item: NodeId, t: T) -> Option<T> {
        let nested = self.sem.consumer.is_some_and(|(_, at)| at != tuple);
        let constant = self.sem.declared_constant
            && !nested
            && matches!(self.view(t), View::Adt(..))
            && matches!(self.facts.last(), Some(&(at, PFact::Constant { .. })) if at == item.index());
        match constant {
            true => self.generalized(item, t),
            false => None,
        }
    }

    /// Tuple expression `node`'s element `item` at index `at`, typed
    /// against the expected elements; `open` marks an expectation the
    /// pending goals made a tuple, and `borrowed` a borrow's operand
    /// ([`Pending::borrowed_tuple`](super::semantic::Pending)).
    fn tuple_element(
        &mut self,
        node: NodeId,
        item: NodeId,
        at: usize,
        expected: &Option<Vec<T>>,
        (open, borrowed): (bool, bool),
    ) -> TResult<T> {
        Ok({
            match expected {
                Some(expected) => {
                    let e = expected[at];
                    let callable = self.cx.semantics
                        && matches!(self.view(e), View::Function { .. })
                        && self.has_pending_work();
                    let outer = self.sem.callable_tuple.take();
                    self.sem.callable_tuple = callable.then_some(node);
                    let t = self.expr(item, Expect::Has(e));
                    self.sem.callable_tuple = outer;
                    let t = t?;
                    if borrowed
                        && let (Some(a), Some(b)) = (self.complete(t), self.complete(e))
                        && a != b
                        && super::quantified::same_but_regions(&self.cx.out.types, a, b)
                    {
                        self.sem.inferred_element = true;
                        return Ok(t);
                    }
                    // An expected type the element left open below its
                    // top copies the tuple ([`Body::aggregate_copy`]).
                    if self.open_below(e) {
                        self.sem.open_element = true;
                    }
                    let facts = self.facts.len();
                    // A projection the expectation brought binds at the
                    // tuple (`ambiguous-header-later-input`).
                    let outer = self.enter_site(node);
                    let coerced = self.coerce(item, t, e);
                    self.inf.site = outer;
                    coerced?;
                    // A shared reference element of an expectation only
                    // the goals resolved keeps its value when the expected
                    // element is a shared reference to the same referent:
                    // the reference lowers `K::sum(&&a, (&b, &c))` for
                    // `impl K<(&S, &S)> for &S` without element reborrows
                    // (`impl-lifetimes/tuple-rhs`), while a mutable one is
                    // reborrowed as rustc's coercion does.
                    if open && self.same_shared_reference(t, e) {
                        self.retract_reborrows(facts..self.facts.len());
                    }
                    e
                }
                // An element without an expected type is coerced into a
                // fresh one: a known type holding regions generalizes at
                // the element (the reference: `let y = (x, 0u8)` for `x:
                // &u8` makes `&'1 u8` at `x`, and the `let` keeps the
                // tuple; its BodyIR constrains the element). Outside the
                // semantic view the element freshens as a `let`'s
                // initializer does, its references only: an aggregate's
                // region arguments stay its declaration's for the region
                // check (`(W(x), t).0` as an opaque's hidden type keeps
                // `W<'a>`), and a built tuple or struct keeps its
                // elements'.
                None => {
                    let t = self.expr(item, Expect::None)?;
                    if self.cx.semantics && t.as_canon().is_none() {
                        self.sem.inferred_element = true;
                    }
                    let t = self.inf.shallow(t);
                    if self.cx.semantics {
                        self.binder_regions_value(t);
                        self.declared_constant_element(node, item, t).unwrap_or(t)
                    } else if self.is_never(t) || self.built_aggregate(item) {
                        t
                    } else {
                        self.fact(item, PFact::FreeElement);
                        self.inferred_reference(item, item, t).unwrap_or(t)
                    }
                }
            }
        })
    }

    /// Whether `t` and `e` are shared references to one known referent
    /// (up to their regions), without interning.
    fn same_shared_reference(&mut self, t: T, e: T) -> bool {
        match (self.view(t), self.view(e)) {
            (View::Reference(false, _, x), View::Reference(false, _, y)) => {
                let (x, y) = (self.inf.shallow(x), self.inf.shallow(y));
                x.as_canon().is_some() && x == y
            }
            _ => false,
        }
    }

    /// The element type an array expression's context expects: rustc's
    /// `check_expr_array` and `check_expr_repeat` resolve an open
    /// expectation with the pending goals first. A cast's array target
    /// expects its element too.
    fn expected_elem(&mut self, expect: Expect) -> TResult<T> {
        if let Expect::Has(t) | Expect::Cast(t) = expect {
            if matches!(self.view(t), View::Var(_)) {
                self.progress_goals_for(t)?;
            }
            if let View::Array(elem, _) | View::ArrayN(elem, _) | View::Slice(elem) = self.view(t) {
                return Ok(elem);
            }
        }
        Ok(self.inf.new_var(super::infer::VarKind::General))
    }

    /// Whether array element type `elem` is still an open general
    /// variable (no expectation decided it).
    fn fresh_elem(&mut self, elem: T) -> bool {
        matches!(self.view(elem), View::Var(var) if self.inf.var_kind(var) == super::infer::VarKind::General)
    }

    pub fn array_expr(&mut self, node: NodeId, items: ListId, expect: Expect) -> TResult<T> {
        let items = self.active_list(items);
        self.head_mismatch(node, Head::Array(Some(items.len() as u64)), expect)?;
        if !matches!(expect, Expect::None) && !items.is_empty() {
            self.assumed_goal_aliases(node);
        }
        let mut elem = self.expected_elem(expect)?;
        // An expected element type is each element's coercion target: a
        // mismatch is the element's (`f([1u8, 2])` for `[u16; 2]`,
        // `reject-element`); an inferred one's is the array's.
        let expected = !self.fresh_elem(elem);
        // An inferred one is no target: the elements' least upper bound
        // is (`let v: [_; 2] = [foo, bar]` of two functions).
        if !expected && !self.cx.semantics {
            elem = self.inf.new_var(super::infer::VarKind::General);
        }
        // With no expected element, the reference's only element is the
        // element type itself (`[V(&mut n)]`: no region at the array).
        let single = self.cx.semantics && items.len() == 1 && !expected;
        // An expectation the goals left open gives the elements a fresh
        // element type (rustc's `CoerceMany` to a new variable: `g([r])`
        // for `fn g<R>(_: R)` moves `r`); the region walk must not coerce
        // them to the array's eventual element type either.
        if let Expect::Has(t) = expect
            && matches!(self.view(t), View::Var(_))
        {
            self.fact(node, PFact::Uncoerced);
        }
        // The elements so far: their own types and their coercions' facts.
        let mut earlier: Vec<(NodeId, T, std::ops::Range<usize>)> = Vec::new();
        // Each element's hint is rustc's coercion target, the expected or
        // first element's type, which a least upper bound does not
        // change: `[|| 1u8, || 2u8, || 3u16]` checks the last closure on
        // its own and fails at the array.
        let hint = elem;
        for (at, &item) in items.iter().enumerate() {
            let t = self.expr(item, Expect::Has(hint))?;
            // A literal of the element type meets it as it is: most
            // elements of a long table.
            if t == elem
                && t.as_canon().is_some_and(ty::is_scalar)
                && matches!(self.ast.node(item).kind, Kind::Literal(_))
            {
                earlier.push((item, t, 0..0));
                continue;
            }
            let target = if expected {
                Expect::Has(hint)
            } else {
                Expect::None
            };
            self.settle_branch(t, target)?;
            if at > 0
                && let Some(merged) = self.pointer_lub(elem, t)
            {
                let before = items[..at].iter().map(|&e| (e, elem));
                self.meet_pointer(node, before.chain([(item, t)]), merged)?;
                elem = merged;
                continue;
            }
            if let Some(merged) = self.fn_item_lub(node, &items[..at], elem, (item, t))? {
                elem = merged;
                continue;
            }
            if let Some(merged) = self.closure_lub(node, &items[..at], elem, (item, t))? {
                elem = merged;
                continue;
            }
            if at > 0 && self.lub_to_element(elem, t, &earlier)? {
                for (_, _, facts) in &earlier {
                    self.retract_reborrows(facts.clone());
                }
                for (before, own, _) in std::mem::take(&mut earlier) {
                    self.coerce(before, own, t)?;
                }
                elem = t;
            }
            let start = self.facts.len();
            let outer = std::mem::replace(&mut self.sem.array_element, true);
            let alone = std::mem::replace(&mut self.sem.array_single, single);
            let coerced = self.coerce(item, t, elem);
            self.sem.array_element = outer;
            self.sem.array_single = alone;
            earlier.push((item, t, start..self.facts.len()));
            coerced.map_err(|error| {
                if error.message == INCOMPATIBLE && !expected {
                    self.error(node, INCOMPATIBLE)
                } else {
                    error
                }
            })?;
        }
        let array = self.array_of(node, elem, items.len() as u64);
        // The semantic view interns an array whose elements say their type
        // as it is typed (`let n = N { f: 1u8 }; let a = [1u8, 2];`: `[u8;
        // 2]` before `N<u8>`), one of an expected type with the body.
        if self.cx.semantics && !expected && self.inf.resolved_ty(elem).is_some() {
            self.resolve(array);
        }
        Ok(array)
    }

    /// Whether the semantic view's expected element type `e` is still open
    /// below its top: not a bare variable, but holding an inference hole,
    /// a pending projection's only through its inputs (`fn(<_ as A>::Out)`
    /// is open, a written `fn(<&'a u8 as A>::Out)` is not).
    fn open_below(&mut self, e: T) -> bool {
        if !self.cx.semantics {
            return false;
        }
        let e = self.inf.shallow(e);
        if e.as_canon().is_some() || matches!(self.view(e), View::Var(_)) {
            return false;
        }
        let mut stack = vec![e];
        // Projections nest at most the recursion limit's depth.
        let mut budget = 256u32;
        let mut vars = Vec::new();
        while let Some(t) = stack.pop() {
            vars.clear();
            self.unbound_vars(t, &mut vars);
            for &var in &vars {
                match self.inf.pending_projection_of(var) {
                    Some(at) if budget > 0 => {
                        budget -= 1;
                        stack.extend(self.inf.projections[at].targs.iter().copied());
                    }
                    _ => return true,
                }
            }
        }
        false
    }

    /// Whether element type `t` takes over the merged element type `elem`
    /// of the elements `earlier` (rustc's `CoerceMany` least upper bound:
    /// the new element cannot coerce to `elem`, but every earlier element
    /// coerces to `t`, none of them adjusted beyond a reborrow): `[&a, p]`
    /// with `p: *const u8`, `[q, p]` with `q: *mut u8`, `[&mut a, &b]`,
    /// `[&arr, s]` with `s: &[u8]`.
    fn lub_to_element(
        &mut self,
        elem: T,
        t: T,
        earlier: &[(NodeId, T, std::ops::Range<usize>)],
    ) -> TResult<bool> {
        let moves = match (self.resolve(elem), self.resolve(t)) {
            (Some(e), Some(n)) if !matches!(self.cx.out.types.kind(e), TyKind::Adt { .. }) => {
                !self.pointer_coercible(n, e) && self.pointer_coercible(e, n)
            }
            _ => self.open_lub(elem, t)?,
        };
        Ok(moves
            && earlier.iter().all(|(_, _, facts)| {
                self.facts[facts.clone()]
                    .iter()
                    .all(|(_, fact)| match fact {
                        PFact::Adjust { kind, .. } => *kind == AdjustKind::Reborrow,
                        _ => true,
                    })
            }))
    }

    /// Whether element type `t` takes over `elem`, one of them still being
    /// inferred or a struct (`[&v, s]` of a vector of integers and a
    /// slice, `[Box::new(1), b]` with `b: Box<dyn Debug>`): the branches'
    /// least upper bound.
    fn open_lub(&mut self, elem: T, t: T) -> TResult<bool> {
        Ok(match (self.view(elem), self.view(t)) {
            (View::Reference(m1, _, x), View::Reference(m2, _, y)) => {
                match self.inferred_array_slice(elem, t) {
                    Some(_) => (m1 || !m2) && matches!(self.view(y), View::Slice(_)),
                    None if self.referents_unify(x, y) => false,
                    None => {
                        self.deref_target_branch((m1, x), (m2, y))?
                            == Some(super::derefsource::Branch::Later)
                    }
                }
            }
            (View::Adt(..), View::Adt(..)) => self.struct_join((elem, t), Expect::None)? == Some(t),
            _ => false,
        })
    }

    /// Whether a reference or raw pointer `from` coerces to reference or
    /// raw pointer `to` by weakening mutability and keeping (up to
    /// regions) or unsizing the referent, or dereferencing it.
    fn pointer_coercible(&mut self, from: ty::TyId, to: ty::TyId) -> bool {
        let types = &self.cx.out.types;
        let ((m1, x), (m2, y)) = match (types.kind(from), types.kind(to)) {
            (
                TyKind::Reference {
                    mutable: m1,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    mutable: m2,
                    referent: y,
                    ..
                },
            )
            | (
                TyKind::Reference {
                    mutable: m1,
                    referent: x,
                    ..
                },
                TyKind::Pointer {
                    mutable: m2,
                    pointee: y,
                },
            )
            | (
                TyKind::Pointer {
                    mutable: m1,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: m2,
                    pointee: y,
                },
            ) => ((m1, x), (m2, y)),
            _ => return false,
        };
        let references = [from, to].iter().all(|&t| {
            let kind = self.cx.out.types.kind(t);
            matches!(kind, TyKind::Reference { .. })
        });
        let (x, y) = (T::canon(x), T::canon(y));
        (m1 || !m2)
            && (self.same_shape(x, y)
                || self.unsizes(x, y)
                || references && matches!(self.derefs_onto(x, y, m2), Ok(true)))
    }

    /// The function pointer type the elements of type `elem` and a next
    /// one of type `t` coerce to when it is a pointer of theirs (`[f, g as
    /// fn()]`) or one of them is `unsafe` ([`Self::safety_join`]).
    fn pointer_lub(&mut self, elem: T, t: T) -> Option<T> {
        let joined = self.safety_join(elem, t);
        joined.or_else(|| match (self.view(elem), self.view(t)) {
            (View::FnItem(..), View::Function { .. }) => Some(t),
            _ => None,
        })
    }

    /// The function pointer element type `[a, b]`'s elements merge at
    /// when element `item` of type `t` is a function item other than the
    /// one earlier elements `before` gave `elem` (rustc's `CoerceMany`
    /// least upper bound of two function items: every element so far and
    /// this one reify to the first's signature,
    /// `borrowed-callable-literal`).
    fn fn_item_lub(
        &mut self,
        node: NodeId,
        before: &[NodeId],
        elem: T,
        (item, t): (NodeId, T),
    ) -> TResult<Option<T>> {
        let (View::FnItem(d1, sig, _), View::FnItem(d2, s2, _)) = (self.view(elem), self.view(t))
        else {
            return Ok(None);
        };
        if d1 == d2 {
            return Ok(None);
        }
        self.unify(node, sig, s2)?;
        for &earlier in before {
            self.adjust(earlier, AdjustKind::FunctionPointer, sig);
        }
        self.adjust(item, AdjustKind::FunctionPointer, sig);
        Ok(Some(sig))
    }

    /// The function pointer element type `[a, b]`'s elements merge at
    /// when a closure meets another closure, a function item or a
    /// function pointer (rustc's `CoerceMany` least upper bound, as
    /// [`Self::fn_item_lub`]): the earlier elements' signature, or the
    /// pointer's; a signature mismatch fails at the array, a capturing
    /// closure at its element (the reference's `[|| 1, || x]`).
    fn closure_lub(
        &mut self,
        node: NodeId,
        before: &[NodeId],
        elem: T,
        (item, t): (NodeId, T),
    ) -> TResult<Option<T>> {
        let earlier = |id: u32| before.iter().map(|&e| (e, id, elem)).collect::<Vec<_>>();
        match (self.view(elem), self.view(t)) {
            (View::Closure(i1), View::Closure(i2)) if i1 != i2 => {
                let sig = self.closure_sig_of(i1, elem);
                let sig = self.instantiate_call(before[0], sig);
                let mut branches = earlier(i1);
                branches.push((item, i2, t));
                self.pointer_join(node, &branches, sig)?;
                Ok(Some(sig))
            }
            (View::FnItem(_, sig, _), View::Closure(id)) => {
                self.pointer_join(node, &[(item, id, t)], sig)?;
                for &e in before {
                    self.adjust(e, AdjustKind::FunctionPointer, sig);
                }
                Ok(Some(sig))
            }
            (View::Closure(id), View::FnItem(_, sig, _)) => {
                self.pointer_join(node, &earlier(id), sig)?;
                self.adjust(item, AdjustKind::FunctionPointer, sig);
                Ok(Some(sig))
            }
            (View::Closure(id), View::Function { .. }) => {
                self.pointer_join(node, &earlier(id), t)?;
                Ok(Some(t))
            }
            (View::Function { .. }, View::Closure(id)) => {
                self.pointer_join(node, &[(item, id, t)], elem)?;
                Ok(Some(elem))
            }
            _ => Ok(None),
        }
    }

    /// A repeat expression `node`: `[value; count]`.
    pub fn repeat_expr(
        &mut self,
        node: NodeId,
        value: NodeId,
        count: NodeId,
        expect: Expect,
    ) -> TResult<T> {
        self.head_mismatch(node, Head::Array(None), expect)?;
        let elem = self.expected_elem(expect)?;
        let t = self.expr(value, Expect::Has(elem))?;
        self.coerce(value, t, elem)?;
        let mut length = count;
        while let Kind::Group(inner) = self.ast.node(length).kind {
            length = inner;
        }
        // `[value; _]`: the length is inferred.
        if let Kind::Wildcard = self.ast.node(length).kind {
            if !self.is_constant_path(value) {
                self.require_copy(node, elem)?;
            }
            let len = self.inf.new_var(super::infer::VarKind::General);
            return Ok(self.inf.shape(Shape::ArrayN(elem, len)));
        }
        let len = self.repeat_count(length)?;
        self.record(count, T::canon(ty::int_ty(IntTy::Usize)));
        if len == Some(0) && self.resolve(elem).is_none() {
            self.fact(node, PFact::OpenElement);
        }
        if len.is_none_or(|len| len > 1) && !self.is_constant_path(value) {
            self.require_copy(node, elem)?;
        }
        Ok(match len {
            Some(len) => self.array_of(node, elem, len),
            None => {
                let term = self.repeat_term(length);
                match elem.as_canon() {
                    Some(e) => T::canon(
                        self.cx
                            .out
                            .types
                            .intern(TyKind::ArrayN { elem: e, len: term }),
                    ),
                    None => self.inf.shape(Shape::ArrayN(elem, T::canon(term))),
                }
            }
        })
    }

    /// A repeat count: a literal length, or `None` for a `usize` const
    /// parameter, bare or alone in a block.
    fn repeat_count(&mut self, length: NodeId) -> TResult<Option<u64>> {
        let inner = self.lone_block_tail(length);
        if let Kind::Name | Kind::Path { .. } = self.ast.node(inner).kind
            && let Some(def) = self.cx.reference(self.file, inner, Ns::Value)
        {
            if let Some(&term) = self.cx.out.param_terms.get(&def) {
                return match self.cx.out.types.kind(term) {
                    TyKind::ConstParam { ty, .. } if ty == ty::USIZE => Ok(None),
                    _ => Err(self.error(inner, super::elab::ARRAY_LENGTH)),
                };
            }
            if matches!(
                self.cx.k.defs[def as usize].kind,
                DefKind::Local | DefKind::Parameter
            ) {
                return Err(self.error(inner, super::generics::CONST_KIND));
            }
        }
        let saved = self.cx.anon.module.replace(self.module);
        let counted = self.cx.array_length(self.file, length);
        self.cx.anon.module = saved;
        match counted {
            Err(error) if error.message == super::UNSUPPORTED => {
                match self.cx.first_param_use_at(self.file, length) {
                    Some(at) => Err(self.error(at, super::generics::CONST_GENERIC)),
                    None => Err(error),
                }
            }
            result => result.map(Some),
        }
    }

    /// The const parameter term of a symbolic repeat count.
    fn repeat_term(&mut self, length: NodeId) -> ty::TyId {
        let inner = self.lone_block_tail(length);
        let def = self
            .cx
            .reference(self.file, inner, Ns::Value)
            .expect("a checked count");
        self.cx.out.param_terms[&def]
    }

    /// A block's tail when the block has no statements, else the node.
    fn lone_block_tail(&self, node: NodeId) -> NodeId {
        match self.ast.node(node).kind {
            Kind::Block {
                stmts,
                tail: Some(tail),
                ..
            } if self.ast.list(stmts).is_empty() => tail,
            _ => node,
        }
    }

    /// Whether an expression is a path to a constant item or an inline
    /// `const` block (core's `[const { MaybeUninit::uninit() }; N]`),
    /// parentheses aside: rustc inserts such a repeat operand for every
    /// element rather than copying it (`check_repeat_exprs`).
    fn is_constant_path(&self, node: NodeId) -> bool {
        let mut inner = node;
        while let Kind::Group(g) = self.ast.node(inner).kind {
            inner = g;
        }
        matches!(
            self.ast.node(inner).kind,
            Kind::Block {
                flavor: crate::syntax::BlockFlavor::Const,
                ..
            }
        ) || self.constant_path(node).is_some()
    }

    /// The constant item an expression is a path to, parentheses aside.
    fn constant_path(&self, mut node: NodeId) -> Option<u32> {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        if !matches!(self.ast.node(node).kind, Kind::Name | Kind::Path { .. }) {
            return None;
        }
        self.cx
            .reference(self.file, node, Ns::Value)
            .filter(|&def| self.cx.k.defs[def as usize].kind == DefKind::Const)
    }

    /// Keeps the value of a constant item named as a division operand or
    /// an index (under block tails and casts, which the region check's
    /// index test passes) for the region check's promotion test
    /// ([`super::Typed::operand_ints`]).
    pub fn note_operand_constant(&mut self, mut node: NodeId) {
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) | Kind::Cast { value: inner, .. } => node = inner,
                Kind::Block {
                    tail: Some(tail), ..
                } => node = tail,
                _ => break,
            }
        }
        if let Some(def) = self.constant_path(node) {
            self.cx.operand_consts.push(def);
        }
    }

    /// rustc's Copy obligation on an element repeated more than once,
    /// at the repeat expression `node`: checked now for a known type,
    /// once resolved otherwise.
    fn require_copy(&mut self, node: NodeId, elem: T) -> TResult<()> {
        let elem = self.inf.shallow(elem);
        match elem.as_canon() {
            Some(ty) => self.repeat_copy(node, ty),
            None => {
                self.fact(node, PFact::Copy(elem));
                Ok(())
            }
        }
    }

    /// Requires that element type `ty` repeated at `node` is Copy: a closure
    /// in it is as its captures are, once they are known
    /// ([`super::capture::Owed`]).
    pub(super) fn repeat_copy(&mut self, node: NodeId, ty: ty::TyId) -> TResult<()> {
        let types = &self.cx.out.types;
        if self.cx.out.records.is_copy(types, ty) {
            return Ok(());
        }
        if !types.unstated_closure(ty) {
            return Err(self.error(node, REPEAT_COPY));
        }
        let at = (self.def, self.file, node);
        (self.cx.closure_owed).repeat(at, ty, &self.aliases, REPEAT_COPY);
        Ok(())
    }

    /// The field text of a field expression or initializer.
    pub(super) fn field_text(&self, span: crate::lexer::Span) -> &str {
        let text = &self.cx.k.files[self.file as usize].text[span.range()];
        text.strip_prefix("r#").unwrap_or(text)
    }

    /// The absolute field of `variant` that `text` names: a record field's
    /// name or a tuple field's decimal index.
    pub(super) fn variant_field(&mut self, variant: u32, text: &str) -> Option<u32> {
        let v = self.cx.out.records.variants[variant as usize];
        match v.shape {
            crate::syntax::Shape::Record => self.cx.out.records.field_named(variant, text),
            _ => tuple_index(text)
                .filter(|&at| at < v.count)
                .map(|at| v.first + at),
        }
    }

    /// [`Body::variant_field`] for the field name at `at` of the body's
    /// unit, without a field a procedural macro named at another
    /// expansion's def site ([`super::Cx::hides_field`]).
    pub(super) fn variant_field_at(&mut self, variant: u32, text: &str, at: u32) -> Option<u32> {
        (self.variant_field(variant, text)).filter(|&f| !self.cx.hides_field(f, self.file, at))
    }

    pub(super) fn field_accessible(&self, field: u32) -> bool {
        let access = self.cx.out.records.fields[field as usize].access;
        self.cx.k.accessible(access, self.module)
    }

    /// A struct literal's field initializer `node` coerced to field type
    /// `target`. LowIR's reference generalizes a known reference met by a
    /// still unresolved field type, as a `let` does
    /// ([`Body::fresh_shape`]): `Tail { tag: 7, tail: &v }` constrains the
    /// borrow's `&'1 u8` into `&'2 u8`, which its lowering reads without a
    /// spill (reference body IR, `nominal-reference-casts/borrowed`).
    pub(super) fn field_coerce(&mut self, node: NodeId, target: T) -> TResult<()> {
        let open = |b: &mut Self| matches!(b.view(target), View::Var(var) if b.inf.var_kind(var) == super::infer::VarKind::General);
        if self.cx.semantics || !open(self) {
            return self.expr_coerce(node, target);
        }
        let t = self.expr(node, Expect::Has(target))?;
        if open(self)
            && matches!(self.view(t), View::Reference(..))
            && let Some(actual) = self.inf.resolve(t, &mut self.cx.out.types)
            && let Some(expected) = self.fresh_shape(node, actual)
        {
            self.regions.push(super::RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected,
                kind: "same-shape",
            });
            let general = T::canon(expected);
            self.adjust(node, AdjustKind::Equality, general);
            return self.unify(node, general, target);
        }
        self.coerce(node, t, target)
    }

    /// The type arguments of an unsized-tail expectation of the literal's
    /// own aggregate (`&W { v: [1u16, 2] }` for `&W<[u8]>`): its fields'
    /// values are checked against them, as the reference does
    /// (`dst-tail-metadata/wrong-element` fails at `1u16`), while the
    /// literal's instance takes no hint from them.
    fn tail_hints(&mut self, expect: Expect, adt_ty: T) -> Option<Vec<T>> {
        let Expect::Has(t) = expect else {
            return None;
        };
        let (View::Adt(want, children), View::Adt(have, _)) = (self.view(t), self.view(adt_ty))
        else {
            return None;
        };
        if want != have || !self.tail_unsized(t) {
            return None;
        }
        let types = &self.cx.out.types;
        let count = self.inf.child_count(children, types);
        Some(
            (0..count)
                .map(|at| self.inf.child(children, types, at))
                .collect(),
        )
    }

    /// A value `t` at `node` filling a slice tail `hint` (`[u8]`) is an
    /// array of its element; another value is rejected there.
    fn slice_tail(&mut self, node: NodeId, t: T, hint: T) -> TResult<()> {
        let View::Slice(elem) = self.view(hint) else {
            return Ok(());
        };
        match self.view(t) {
            View::Array(have, _) | View::ArrayN(have, _) => self.unify(node, have, elem),
            View::Var(_) | View::Never => Ok(()),
            _ => Err(self.error(node, super::INCOMPATIBLE)),
        }
    }

    pub fn struct_expr(
        &mut self,
        node: NodeId,
        path: NodeId,
        fields: ListId,
        base: Option<NodeId>,
        expect: Expect,
    ) -> TResult<T> {
        if let Some(base) = base
            && self.ast.node(base).kind == Kind::RestPattern
        {
            return Err(self.error(base, BASE_REQUIRED));
        }
        let Some((variant, adt_ty, mut targs, regions)) = self.struct_target(node, path, expect)?
        else {
            return Err(self.error(node, NO_CONSTRUCTOR));
        };
        if self.cx.out.records.variants[variant as usize].open {
            return Err(self.error(node, OPEN_LITERAL));
        }
        // The literal's aggregate against a known expectation, before its
        // fields.
        if let View::Adt(def, _) = self.view(adt_ty) {
            self.head_mismatch(node, Head::Adt(def), expect)?;
            self.region_fields(node, adt_ty, def);
        }
        self.cx.ready_variant(variant)?;
        self.region_written(path);
        // The field types take an expected instance's arguments first
        // (rustc's `check_expr_struct_fields` hint: `nested-drop-zero`'s
        // inner `W { .. }`; `-> W<u16> { W { v: 1u8 } }` fails at the
        // field, `W { v: f }` for `W<fn()>` coerces the field). An
        // unsized expectation (`&W { v: [1, 2] }` for `&W<[u8]>`, also
        // `&U<[_]>`) is only rustc's rvalue hint: no instance hint.
        let mut late = false;
        let mut listing = self.literal_listing(adt_ty, &targs);
        let hints = self.tail_hints(expect, adt_ty);
        if let Expect::Has(t) = expect
            && let (View::Adt(want, _), View::Adt(have, _)) = (self.view(t), self.view(adt_ty))
            && want == have
            && !self.tail_unsized(t)
        {
            self.inf.probe();
            let ok = self.inf.unify(adt_ty, t, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if ok {
                let _ = self.inf.unify(adt_ty, t, &self.cx.out.types);
                // The semantic view interns the instance before its field
                // types (`-> S<'a, T> { S { v: x } }`: `S<'1, T>` before
                // `&'1 T`), after the instances of projection fields
                // (`id(W::<u8> { v: 7 })` for `W<T: A> { v: T::Out }`: `<u8
                // as A>::Out` before `W<u8>`), held ones too: as the body
                // writes it back (`X::<u8> { w: W { .. } }` in `main`,
                // `nested-drop-zero`), or, in a function naming lifetimes,
                // right after its fields (`W<'1, T>`, then `Outer<'1, T>`,
                // `generic-lifetime-nested-context`).
                if self.cx.semantics
                    && let View::Adt(def, _) = self.view(adt_ty)
                {
                    let known = self.sem.borrowed_tuple != Some(node.index())
                        && (targs.iter()).all(|&t| self.inf.shallow(t).as_canon().is_some());
                    match self.projected_literal(def) {
                        // As if written with those arguments (`W { v:
                        // .. }` for `W<T4>`: `W<T4>` and `[u8; 2]` before
                        // the value of `v: [T::P; 2]`), but for a borrow's
                        // operand, whose expectation is a hint.
                        Some(LiteralListing::Projected) if listing == LiteralListing::Projected => {
                        }
                        Some(LiteralListing::Projected) if known => {
                            listing = LiteralListing::Expected;
                        }
                        Some(_) => late = self.names_lifetimes(),
                        None if self.inf.shallow(t).as_canon().is_some() => {
                            self.resolve(adt_ty);
                            for t in &mut targs {
                                *t = self.inf.shallow(*t);
                            }
                        }
                        None => {}
                    }
                }
            }
        }
        if let Some(def) = self.cx.reference(self.file, path, Ns::Type)
            && self.cx.k.defs[def as usize].kind != DefKind::Alias
        {
            self.explicit_lifetimes(path, def)?;
        }
        let v = self.cx.out.records.variants[variant as usize];
        let inits = self.active_list(fields);
        // Each initializer's field, rejecting a repeated field at its
        // first initializer before any value is checked.
        let mut selected = Vec::with_capacity(inits.len());
        for &init in &inits {
            let Kind::FieldInit { name, .. } = self.ast.node(init).kind else {
                return Err(self.error(init, super::UNSUPPORTED));
            };
            let text = self.field_text(name).to_owned();
            let Some(field) = self.variant_field_at(variant, &text, name.lo) else {
                return Err(self.error(init, UNKNOWN_FIELD));
            };
            selected.push(field);
        }
        // Counted per variant field (linear in the literal: a scan per
        // initializer was quadratic for wide records).
        let mut written = vec![0u32; v.count as usize];
        for &field in &selected {
            written[(field - v.first) as usize] += 1;
        }
        if let Some(at) = selected
            .iter()
            .position(|&f| written[(f - v.first) as usize] > 1)
        {
            return Err(self.error(inits[at], DUPLICATE_INIT));
        }
        self.callable_field_goals(node, adt_ty, &targs);
        // LowIR has the literal's own bounds before those its fields'
        // values add (`V { a: V { a: 4u16 } }` at the outer literal).
        match self.cx.semantics {
            true => self.literal_goals(node, path, adt_ty),
            false => self.struct_wf(node, adt_ty),
        }
        for (&init, &field) in inits.iter().zip(&selected) {
            if !self.field_accessible(field) {
                return Err(self.error(init, PRIVATE_FIELD));
            }
            let Kind::FieldInit { value, .. } = self.ast.node(init).kind else {
                unreachable!("checked above");
            };
            if listing == LiteralListing::Listed {
                self.cx.sweep_applications();
            }
            let mut template = self.cx.out.records.fields[field as usize].ty;
            if !regions.is_empty() {
                template = self.cx.out.types.substitute(template, &regions);
            }
            let mark = self.inf.projections.len();
            self.inf.lazy_aggregates = self.cx.semantics;
            let ty = self
                .inf
                .instantiate(&mut self.cx.out.types, template, &targs);
            self.inf.lazy_aggregates = false;
            // A projection field's type is normalized before its
            // initializer meets it, as a call argument's is (rustc's
            // `check_expr_struct_fields` normalizes the field type): `v:
            // &x` for `T::Out = &'a u8` is a reborrow coercion.
            if self.inf.has_projection_work() && self.cx.out.types.has_projections(template) {
                self.sem.proof_site = Some(init);
                // Each initializer proves its own (a second `W::<'a,
                // 'b> { v: 7 }` proves `v` again).
                let each = std::mem::replace(&mut self.sem.site_each, self.cx.semantics);
                let normalized = self.normalize_projections();
                self.sem.site_each = each;
                self.sem.proof_site = None;
                normalized?;
                let end = self.inf.projections.len();
                let own = self.projections_in(mark..end, ty);
                self.reject_unnormalizable(&own, init)?;
                // One over an argument a later initializer decides fails
                // here too once it does.
                for at in own {
                    let p = &mut self.inf.projections[at];
                    if !self.cx.semantics && !p.done && p.node == NONE && p.site == NONE {
                        p.site = init.index();
                        self.result_projections.push(at as u32);
                    }
                }
            }
            let ty = self.list_field(node, &mut listing, (adt_ty, template), ty);
            // A field type that stays a projection over the function's
            // parameters is proved under the universal aliases before its
            // value meets it (`W::<'a, T> { v: x }` for field `T::Out`;
            // a call's input is not).
            if self.cx.semantics
                && !self.aliases.is_empty()
                && self.cx.out.types.has_projections(template)
                && let Some(field_ty) = self.resolve(ty)
            {
                self.projection_rows(field_ty);
            }
            let outer = self.sem.consumer.replace((value, init));
            let mark = self.nodes.len();
            let field_value = self.sem.field_value.replace(FieldValue {
                value,
                literal: adt_ty,
                listed: listing == LiteralListing::Listed,
            });
            let checked = match &hints {
                Some(hargs) => {
                    let hint = self
                        .inf
                        .instantiate(&mut self.cx.out.types, template, hargs);
                    self.expr(value, Expect::Has(hint))
                        .and_then(|t| self.slice_tail(value, t, hint).map(|()| t))
                        .and_then(|t| self.coerce(value, t, ty))
                }
                None => self.field_coerce(value, ty),
            };
            self.sem.field_value = field_value;
            self.sem.consumer = outer;
            checked?;
            // A value meeting a field under its aggregate's regions copies
            // the field's projections ([`Body::copy_rows`]); `!` meets none
            // (`semrows9/fv0`).
            if !regions.is_empty()
                && self.cx.semantics
                && !self.aliases.is_empty()
                && self.cx.out.types.has_projections(template)
                && !self.diverged(mark, value)
                && let Some(field_ty) = self.resolve(ty)
            {
                self.note_copies(field_ty);
            }
            self.fact(init, PFact::Field(field));
            self.record(init, ty);
        }
        // A union literal initializes exactly one field and has no base
        // (rustc's E0784 and E0436).
        let union = self.cx.out.records.adts[v.adt as usize].is_union;
        if union && inits.len() != 1 {
            return Err(self.error(node, UNION_INIT));
        }
        // So has an enum variant's (E0436, `fru-on-enum-variant`).
        if (union || self.cx.out.records.adts[v.adt as usize].is_enum) && base.is_some() {
            return Err(self.error(node, UNION_UPDATE));
        }
        match base {
            Some(base) => {
                // The base supplies every field not written explicitly.
                let inherited =
                    (v.first..v.first + v.count).filter(|&f| written[(f - v.first) as usize] == 0);
                if inherited.clone().any(|f| !self.field_accessible(f)) {
                    return Err(self.error(node, PRIVATE_FIELD));
                }
                self.expr_coerce(base, adt_ty)?;
                self.inherited_fields(node, inherited, &targs, &regions)?;
            }
            None => {
                if !union && (selected.len() as u32) < v.count {
                    return Err(self.error(node, MISSING_FIELD));
                }
            }
        }
        if late {
            self.resolve(adt_ty);
        }
        self.fact(node, PFact::Aggregate(variant));
        // The value's well-formedness as the semantic view records it.
        if self.cx.semantics {
            self.literal_wf(node, path, adt_ty);
        }
        if !targs.is_empty() {
            // The aggregate's bounds under its arguments.
            self.fact(node, PFact::Bounds(adt_ty));
        }
        // Its trait predicates' selections require lifetimes of the use
        // (`impl<'a, 'b: 'a> A<'a> for &'b u8` for `W::<'a, &'b u8> { ..
        // }` or `W::<'a, 'b> { .. }`, `field-normalization/missing-outlives`,
        // `lifetime-only-missing`), as a call's do.
        if let View::Adt(def, _) = self.view(adt_ty)
            && !self.cx.use_preds(def).is_empty()
        {
            self.region_use(node, adt_ty);
        }
        Ok(adt_ty)
    }

    /// Records the types under `targs` and `regions` of the `fields` that
    /// struct update `node` takes from its base: a generic body has no
    /// instance of the aggregate to read them from.
    fn inherited_fields(
        &mut self,
        node: NodeId,
        fields: impl Iterator<Item = u32>,
        targs: &[T],
        regions: &[Region],
    ) -> TResult<()> {
        if self.cx.semantics {
            return Ok(());
        }
        for field in fields {
            let mut template = self.cx.out.records.fields[field as usize].ty;
            if !self.cx.out.types.has_params(template) {
                continue;
            }
            if !regions.is_empty() {
                template = self.cx.out.types.substitute(template, regions);
            }
            let ty = (self.inf).instantiate(&mut self.cx.out.types, template, targs);
            self.fact(node, PFact::Inherited { field, ty });
        }
        if self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        Ok(())
    }

    /// Pushes the callable bounds of struct expression `node`'s aggregate
    /// (`struct H<F: Fn(u8) -> u16> { f: F }`) before its initializers are
    /// checked: they give a closure's signature, as a call's do (rustc
    /// registers the path's obligations first).
    fn callable_field_goals(&mut self, node: NodeId, t: T, targs: &[T]) {
        if targs.is_empty() || self.cx.semantics {
            return;
        }
        let View::Adt(def, _) = self.view(t) else {
            return;
        };
        let mut preds = self.cx.use_callables(def);
        preds.extend(self.cx.source_callables(def));
        self.push_goals(node, &preds, targs);
    }

    /// A range expression: `a..b` is `core::ops::Range { start: a, end: b
    /// }` (rustc's lowering), each endpoint coerced to the one parameter
    /// in order, so a mismatched end is reported at it. The other forms
    /// (`a..`, `..b`, `..`, `a..=b`) name declarations the library lacks
    /// (the reference's message, at the range).
    pub fn range_expr(
        &mut self,
        node: NodeId,
        (start, end, inclusive): (Option<NodeId>, Option<NodeId>, bool),
        expect: Expect,
    ) -> TResult<T> {
        // A source core's or its graph's language structs.
        if self.cx.k.no_core || self.cx.k.imported.has_source_core() {
            return self.source_range(node, (start, end, inclusive), expect);
        }
        let (Some(start), Some(end), false) = (start, end, inclusive) else {
            return Err(self.error(node, RANGE_FORM));
        };
        let range = self.cx.k.library.range;
        let variant = match range {
            NONE => None,
            _ => self.cx.out.records.variant_of.get(&range).copied(),
        };
        let Some(variant) = variant else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        self.head_mismatch(node, Head::Adt(range), expect)?;
        let param = self.inf.new_var(super::infer::VarKind::General);
        let adt_ty = self.inf.adt(range, List::EMPTY, &[param]);
        self.region_fields(node, adt_ty, range);
        self.cx.ready_variant(variant)?;
        // An expected `Range<X>` gives the endpoints `X` first (as a
        // struct literal's expected instance does).
        if let Expect::Has(t) = expect
            && let View::Adt(want, _) = self.view(t)
            && want == range
        {
            self.inf.probe();
            let ok = self.inf.unify(adt_ty, t, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if ok {
                let _ = self.inf.unify(adt_ty, t, &self.cx.out.types);
            }
        }
        for value in [start, end] {
            self.field_coerce(value, param)?;
        }
        self.fact(node, PFact::Aggregate(variant));
        self.struct_wf(node, adt_ty);
        self.fact(node, PFact::Bounds(adt_ty));
        Ok(adt_ty)
    }

    /// A source client's `start..=end`: the call
    /// `RangeInclusive::new(start, end)` of its graph's
    /// `range_inclusive_new` (rustc's lowering), recorded as an operator's
    /// call is (its callee and signature facts at the range).
    pub(super) fn range_inclusive(
        &mut self,
        node: NodeId,
        new: u32,
        values: [NodeId; 2],
    ) -> TResult<T> {
        let item = self.cx.out.def_ty[new as usize];
        if item == NONE {
            return Err(self.error(node, RANGE_FORM));
        }
        let count = self.cx.out.params_of(new).len();
        let targs: Vec<T> = (0..count)
            .map(|_| self.inf.new_var(super::infer::VarKind::General))
            .collect();
        let callee = self.inf.instantiate(&mut self.cx.out.types, item, &targs);
        let View::FnItem(_, sig, _) = self.view(callee) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        let signature = self.instantiate_call(node, sig);
        let View::Function { params, result, .. } = self.view(signature) else {
            return Err(self.error(node, super::UNSUPPORTED));
        };
        if self.inf.child_count(params, &self.cx.out.types) != 2 {
            return Err(self.error(node, RANGE_FORM));
        }
        for (at, value) in values.into_iter().enumerate() {
            let param = self.inf.child(params, &self.cx.out.types, at);
            self.expr_coerce(value, param)?;
        }
        self.call_facts(node, (signature, callee), (0, 0));
        Ok(result)
    }

    /// The variant a struct expression's path names, its aggregate type
    /// and that type's arguments: written, defaulted through an alias,
    /// or inferred; in the semantic view, the regions of a named
    /// aggregate's lifetimes ([`Body::struct_regions`]).
    #[allow(clippy::type_complexity)]
    fn struct_target(
        &mut self,
        node: NodeId,
        path: NodeId,
        expect: Expect,
    ) -> TResult<Option<(u32, T, Vec<T>, Vec<Region>)>> {
        if let Some((def, template)) = self.self_constructor(path, Ns::Type)? {
            // `Self { .. }` or `Self::V { .. }` in an impl: its `Self`
            // type.
            let Some(&variant) = self.cx.out.records.variant_of.get(&def) else {
                return Ok(None);
            };
            let TyKind::Adt { targs, .. } = self.cx.out.types.kind(template) else {
                return Ok(None);
            };
            let targs: Vec<T> = self
                .cx
                .out
                .types
                .list(targs)
                .iter()
                .map(|&t| T::canon(t))
                .collect();
            return Ok(Some((variant, T::canon(template), targs, Vec::new())));
        }
        let aliased = match self.alias_constructor(path, Ns::Type)? {
            None => self.projected_constructor(path)?,
            found => found,
        };
        if let Some((def, ty)) = aliased {
            let Some(&variant) = self.cx.out.records.variant_of.get(&def) else {
                return Ok(None);
            };
            let targs = match self.view(ty) {
                View::Adt(_, children) => {
                    let types = &self.cx.out.types;
                    let count = self.inf.child_count(children, types);
                    (0..count)
                        .map(|at| self.inf.child(children, types, at))
                        .collect()
                }
                _ => Vec::new(),
            };
            return Ok(Some((variant, ty, targs, Vec::new())));
        }
        let Some(def) = self.cx.reference(self.file, path, Ns::Type) else {
            return Ok(None);
        };
        match self.cx.k.defs[def as usize].kind {
            DefKind::Struct | DefKind::Variant => {
                let Some(&variant) = self.cx.out.records.variant_of.get(&def) else {
                    return Ok(None);
                };
                let a = self.cx.out.records.adts
                    [self.cx.out.records.variants[variant as usize].adt as usize];
                let TyKind::Adt {
                    def: adt_def, args, ..
                } = self.cx.out.types.kind(a.ty)
                else {
                    return Ok(None);
                };
                // Its written type arguments come before its field types
                // (`field-normalization/conditional-lifetimes`).
                let expected = match expect {
                    Expect::Has(t) => match self.view(t) {
                        View::Adt(d, _) if d == adt_def => self.inf.adt_args(t, &self.cx.out.types),
                        _ => None,
                    },
                    _ => None,
                };
                let regions = self.struct_regions(node, path, adt_def, expected);
                let targs = match self.cx.params_of(adt_def).is_empty() {
                    true => Vec::new(),
                    false => self.value_targs_of(path, def, adt_def)?,
                };
                if !regions.is_empty() {
                    self.struct_fields(adt_def, &regions);
                }
                let args = match regions.is_empty() {
                    true => args,
                    false => {
                        let raws: Vec<u32> = regions.iter().map(|r| r.raw()).collect();
                        self.cx.out.types.intern_list(&raws)
                    }
                };
                if self.cx.params_of(adt_def).is_empty() {
                    let ty = match regions.is_empty() {
                        true => a.ty,
                        false => self.cx.out.types.intern(TyKind::Adt {
                            def: adt_def,
                            args,
                            targs: List::EMPTY,
                        }),
                    };
                    return Ok(Some((variant, T::canon(ty), Vec::new(), regions)));
                }
                Ok(Some((
                    variant,
                    self.inf.adt(adt_def, args, &targs),
                    targs,
                    regions,
                )))
            }
            _ => Ok(None),
        }
    }

    /// A field expression on a value of type `t`.
    pub fn field(&mut self, node: NodeId, t: T, name: crate::lexer::Span) -> TResult<T> {
        let text = self.field_text(name).to_owned();
        let facts = self.facts.len();
        let mut t = self.autoderef(node, t)?;
        t = self.box_field_steps(node, t, facts, &text)?;
        let mut derefed = self.facts[facts..]
            .iter()
            .any(|&(n, ref fact)| n == node.index() && matches!(fact, PFact::AutoDeref(_)));
        // A base without the field takes a source core's overloaded
        // step ([`super::derefsource`]).
        if self.field_steps(t, &text)? {
            t = self.field_deref(node, t, facts, &text)?;
            derefed = true;
        }
        self.places.field_step = (false, derefed);
        match self.view(t) {
            View::Tuple(children) => {
                let types = &self.cx.out.types;
                let n = self.inf.child_count(children, types) as u32;
                let Some(at) = tuple_index(&text).filter(|&at| at < n) else {
                    return Err(self.error(node, TUPLE_INDEX));
                };
                let child = self.inf.child(children, types, at as usize);
                self.fact(node, PFact::Field(at));
                // A pending projection's own value read back out of a
                // tuple is the reference's copy of it, not the projection
                // a cast checks ([`Body::own_projection`]; `(read(n),
                // 0).0 as usize` reports the ambiguous goal). A bound one
                // keeps its class (`(p.1)(7)` for a coerced `p.1`).
                if matches!(self.view(child), View::Var(_)) && self.own_projection(child).is_some()
                {
                    let copy = self.inf.new_var(super::infer::VarKind::General);
                    let _ = self.inf.unify(copy, child, &self.cx.out.types);
                    return Ok(copy);
                }
                Ok(child)
            }
            View::Adt(def, targs) => {
                self.cx.ready_fields(def)?;
                let adt = self.cx.out.records.of_def[&def];
                let a = self.cx.out.records.adts[adt as usize];
                if a.is_enum {
                    return Err(self.error(node, NO_FIELDS));
                }
                let Some(field) = self.variant_field_at(a.first, &text, name.lo) else {
                    return Err(self.error(node, UNKNOWN_FIELD));
                };
                if !self.field_accessible(field) {
                    return Err(self.error(node, PRIVATE_FIELD));
                }
                self.places.field_step.0 = a.is_union;
                self.fact(node, PFact::Field(field));
                self.region_fields(node, t, def);
                let mut template = self.cx.out.records.fields[field as usize].ty;
                self.list_field_read(t, template);
                if let Some(ty) = self.closed_field(node, def, t, template, targs)? {
                    return Ok(ty);
                }
                let mark = self.inf.projections.len();
                if self.cx.semantics {
                    // Its aggregate's regions first, as a struct
                    // expression's (`field-normalization/borrowed-result`).
                    if let Some(args) = self.inf.adt_args(t, &self.cx.out.types)
                        && args != List::EMPTY
                    {
                        let regions: Vec<Region> = self
                            .cx
                            .out
                            .types
                            .list(args)
                            .iter()
                            .map(|&r| Region::from_raw(r))
                            .collect();
                        // The body's own lifetimes keep their binders
                        // ([`Body::field_regions`]).
                        if regions.iter().all(|r| r.as_bound().is_none()) {
                            template = self.cx.out.types.substitute(template, &regions);
                        }
                    }
                }
                self.inf.lazy_aggregates = self.cx.semantics;
                let ty = self.instantiate_with(template, targs);
                self.inf.lazy_aggregates = false;
                for p in &mut self.inf.projections[mark..] {
                    p.site = node.index();
                    p.mapped = self.cx.semantics;
                }
                Ok(self.field_regions(t, ty))
            }
            View::Var(_) => Err(self.open_use(node, t, NO_FIELDS)),
            _ => Err(self.error(node, NO_FIELDS)),
        }
    }

    /// The semantic view's type of a field declared as a projection
    /// naming no type parameter (`v: <&'b u8 as A<'a>>::Out`) read from a
    /// value of aggregate type `adt` at `node`: the field under the
    /// instance's regions, normalized at the field expression (a proof of
    /// its own per access, `field-normalization/lifetime-only`'s `w.v`),
    /// when a where-clause of aggregate `def` keeps the projection rigid
    /// ([`kept_by_where`]). `None` for any other field (a `T::Out` field
    /// is met through its aggregate's storage, [`Projection::mapped`]).
    fn closed_field(
        &mut self,
        node: NodeId,
        def: u32,
        adt: T,
        template: super::TyId,
        targs: super::infer::Children,
    ) -> TResult<Option<T>> {
        let types = &self.cx.out.types;
        if !self.cx.semantics || !types.has_projections(template) || types.has_params(template) {
            return Ok(None);
        }
        if !kept_by_where(types, self.cx.out.traits.preds_of(def), template) {
            return Ok(None);
        }
        let mut template = template;
        if let Some(args) = self.inf.adt_args(adt, &self.cx.out.types)
            && args != List::EMPTY
        {
            let regions: Vec<Region> = self
                .cx
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            template = self.cx.out.types.substitute(template, &regions);
        }
        let ty = self.instantiate_with(template, targs);
        if self.inf.has_projection_work() {
            self.sem.proof_site = Some(node);
            let each = std::mem::replace(&mut self.sem.site_each, true);
            let normalized = self.normalize_projections();
            self.sem.site_each = each;
            self.sem.proof_site = None;
            normalized?;
        }
        Ok(Some(ty))
    }

    /// The semantic view's field type `ty` of a value of aggregate type
    /// `adt`: the aggregate's own lifetimes as its region arguments.
    pub(super) fn field_regions(&mut self, adt: T, ty: T) -> T {
        if !self.cx.semantics {
            return ty;
        }
        let Some(args) = self.inf.adt_args(adt, &self.cx.out.types) else {
            return ty;
        };
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        if regions.is_empty() {
            return ty;
        }
        self.inf
            .instantiate_bound(&mut self.cx.out.types, ty, &regions, 0)
    }

    /// An index expression on a value of type `t`.
    pub fn index(&mut self, node: NodeId, t: T, index: NodeId) -> TResult<T> {
        // A `no_core` crate without the `index` language trait types the
        // index, then reports the operator ([`super::opcall`]).
        if self.cx.lacks_source_lang(super::opcall::LANG_INDEX) {
            self.expr(index, Expect::None)?;
            return self
                .source_operator(node, super::opcall::LANG_INDEX)
                .map(|()| t);
        }
        // A source core's `Index` types it ([`Body::source_index`]).
        if let Some(output) = self.source_index(node, t, index)? {
            return Ok(output);
        }
        // A base the published `Index` overloads below its references
        // is the call of its method.
        if self
            .cx
            .k
            .library
            .op_trait(crate::names::library::OP_INDEX)
            .is_some()
        {
            let (mut base, mut derefs) = (t, 0u8);
            while let View::Reference(_, _, referent) = self.view(base) {
                base = referent;
                derefs += 1;
            }
            if !matches!(
                self.view(base),
                View::Array(..) | View::ArrayN(..) | View::Slice(_)
            ) && let Some(output) = self.overloaded_index(node, base, derefs, index)?
            {
                return Ok(output);
            }
        }
        let facts = self.facts.len();
        let t = self.autoderef(node, t)?;
        let (View::Array(elem, _) | View::ArrayN(elem, _) | View::Slice(elem)) = self.view(t)
        else {
            return Err(self.error(node, NOT_ARRAY));
        };
        let auto = self.facts.len();
        let old = self.div;
        let usize = T::canon(ty::int_ty(IntTy::Usize));
        let ti = self.expr(index, Expect::None)?;
        if self.is_range(ti) {
            self.div |= old;
            // Literal bounds within an array select a constant subslice of
            // the base itself.
            if let View::Array(_, len) = self.view(t)
                && self.ast.constant_range(index, len).is_some()
            {
                let range = self.cx.k.library.range;
                let want = self.inf.adt(range, List::EMPTY, &[usize]);
                self.coerce(index, ti, want)?;
                return Ok(self.inf.shape(Shape::Slice(elem)));
            }
            let derefs = match self.facts[facts..auto].last() {
                Some(&(_, PFact::AutoDeref(count))) => count as u8,
                _ => 0,
            };
            return self.range_index(node, (t, elem), (auto, derefs), (index, ti));
        }
        self.coerce(index, ti, usize)?;
        self.div |= old;
        self.note_operand_constant(index);
        Ok(elem)
    }
}

impl Body<'_, '_> {
    /// The value a field or index expression at `node` selects from: `t`
    /// below its references, whose count the node records.
    pub(super) fn autoderef(&mut self, node: NodeId, mut t: T) -> TResult<T> {
        let base = t;
        let mut count = 0;
        let mut progressed = false;
        loop {
            match self.view(t) {
                View::Reference(_, _, referent) => {
                    t = referent;
                    count += 1;
                }
                // Pending trait goals (or projections) may determine an
                // unknown base (rustc resolves it structurally).
                View::Var(_) if !progressed && self.has_pending_work() => {
                    self.progress_pending()?;
                    progressed = true;
                }
                _ => break,
            }
        }
        if count > 0 {
            // A known adjusted base type is interned with its adjustment
            // (fixture `references/accept-borrow-index`), but a
            // generalized reference local's at its pattern, in writeback
            // (`unaligned-memory-native/wide-reference`: `r[index()]` for
            // `let r = read_unaligned(..)`), as is a borrowed local's
            // (`let r = &a; r.0` after another borrow).
            let shallow = self.inf.shallow(base);
            if !self.sem.let_shapes.contains_key(&shallow)
                && !self.sem.let_borrows.contains_key(&shallow)
            {
                let _ = self.inf.resolve(base, &mut self.cx.out.types);
            }
            self.fact(node, PFact::AutoDeref(count));
        }
        Ok(t)
    }
}

/// A tuple field's decimal index without leading zeros.
pub(super) fn tuple_index(text: &str) -> Option<u32> {
    if text.is_empty() || (text.len() > 1 && text.starts_with('0')) {
        return None;
    }
    text.parse()
        .ok()
        .filter(|_| text.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether a where-clause among `preds` (an aggregate's) is the trait
/// application of a projection in field template `template`: `struct W<'a,
/// 'b> where &'b u8: A<'a> { v: <&'b u8 as A<'a>>::Out }` keeps the field
/// rigid, each access proving it ([`Body::closed_field`]); without one the
/// reference normalizes the field at its declaration and a body proves
/// nothing there.
fn kept_by_where(
    types: &ty::Types,
    preds: &[super::traits::TraitPred],
    template: super::TyId,
) -> bool {
    if preds.is_empty() {
        return false;
    }
    let mut stack = vec![template];
    while let Some(t) = stack.pop() {
        if !types.has_projections(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Projection {
                owner, args, targs, ..
            } => {
                if preds
                    .iter()
                    .any(|p| p.tref.def == owner && p.tref.args == args && p.tref.targs == targs)
                {
                    return true;
                }
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().copied())
            }
            _ => {}
        }
    }
    false
}
