//! The trait goal a mismatch leaves unmet (PA19).
//!
//! The course checks a call's bounds once its value met what is expected:
//! `let _: u8 = f(D)` for `D: P<u16>` and `fn f<O, X: P<O>>(x: X) -> O`
//! takes `O = u8`, and the bound fails at `f`. Inference here selects such
//! a bound before the value coerces, as rustc does, so the variable a goal
//! decides keeps the goal's node ([`Infer::decided_by`]), and a mismatch
//! with the decided type is that goal's failure. The variable carries it
//! through unification; nothing is recorded per goal, and only a failure
//! reads it.
//!
//! [`Infer::decided_by`]: super::infer::Infer::decided_by

use super::body::Body;
use super::infer::{CALLABLE, CLOSURE, GIVEN, NORMALIZED, Shape, T, View};
use super::solve::{PARENT, UNPROVED};
use super::ty::TyKind;
use super::{INCOMPATIBLE, TResult, TypeError};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, NodeId, UnOp};

impl Body<'_, '_> {
    /// The failure `e` of `from`, the type of `node`'s value, to meet `to`:
    /// the error of the unmet goal that decided the types that differ. One
    /// of a family's application waits for the body's end
    /// ([`Body::family_use`]).
    #[cold]
    pub(super) fn decided_error(
        &mut self,
        node: NodeId,
        e: TypeError,
        from: T,
        to: T,
    ) -> TResult<()> {
        if e.message != INCOMPATIBLE || self.inf.probing() {
            return Err(e);
        }
        if let Some((site, message)) = self.decided_site(node, from, to) {
            return Err(self.error(site, message));
        }
        if let Some(site) = self.family_use(node, from, to) {
            let error = self.error(site, INCOMPATIBLE);
            self.unmet_equality.get_or_insert(error);
            return Ok(());
        }
        Err(self.value_error(node, e, to))
    }

    /// The failure `e` of `node`'s value to meet `to`, of the value itself
    /// where that is behind groups and blocks and reports its own type
    /// ([`Body::reports_itself`]); of a function's or closure's block only
    /// a `match` does.
    fn value_error(&mut self, node: NodeId, e: TypeError, to: T) -> TypeError {
        let inner = self.innermost(node);
        if inner == node || e != self.error(node, INCOMPATIBLE) {
            return e;
        }
        let recs = &self.cx.out.closures.recs;
        let result = node == self.root
            || (self.closures.iter()).any(|c| recs[c.id as usize].body == node.index());
        let own = match result {
            true => matches!(self.ast.node(inner).kind, Kind::Match { .. }),
            false => self.reports_itself(inner, to),
        };
        if !own {
            return e;
        }
        if let Some(unmet) = &mut self.unmet_closure
            && unmet.0 == node
        {
            unmet.0 = inner;
        }
        self.error(inner, INCOMPATIBLE)
    }

    /// The expression whose value that of `node` is, behind groups and the
    /// tails of blocks.
    fn innermost(&self, mut node: NodeId) -> NodeId {
        while let Kind::Group(inner)
        | Kind::Block {
            tail: Some(inner), ..
        } = self.ast.node(node).kind
        {
            node = inner;
        }
        node
    }

    /// Whether value `node`, not of type `to`, is reported itself rather
    /// than what takes it: a `match`, a call or literal of another
    /// application of the struct or enum `to` is (`W::<u32>(1)` for a
    /// `W<u8>`) or a closure for a function pointer.
    fn reports_itself(&mut self, node: NodeId, to: T) -> bool {
        match self.ast.node(node).kind {
            Kind::Match { .. } => true,
            Kind::Closure { .. } => matches!(self.view(to), View::Function { .. }),
            Kind::Call { .. } | Kind::MethodCall(_) | Kind::Struct { .. } => {
                self.same_nominal(node, to)
            }
            _ => false,
        }
    }

    /// The failure `e` of the body. A mismatch with the result of a closure
    /// that its call's expected type states ([`Body::states_result`]) is the
    /// closure's: its body, checked against that type, tells what differs.
    #[cold]
    pub(super) fn stated_error(&mut self, e: TypeError) -> TypeError {
        let Some((node, closure, stated)) = self.unmet_closure.take() else {
            return e;
        };
        let key = crate::names::node_key(self.file, closure);
        let id = self.cx.out.closures.of_node.get(&key).copied();
        match id {
            Some(id) if e == self.error(node, INCOMPATIBLE) => {
                let checked = self.closure_body(id, NodeId::from_index(closure), stated);
                match checked {
                    // (One of a closure in it, that closure's.)
                    Err(own) if own.message == INCOMPATIBLE => self.stated_error(own),
                    _ => e,
                }
            }
            _ => e,
        }
    }

    /// Whether the type expected of the call that closure expression
    /// `closure` is an argument of states its result.
    fn stated_closure(&self, closure: u32) -> bool {
        let closures = &self.cx.out.closures;
        let id = closures
            .of_node
            .get(&crate::names::node_key(self.file, closure));
        id.is_some_and(|&id| closures.recs[id as usize].stated_result)
    }

    /// The error `e` of the result `node` of a body, of type `from`. One
    /// that is a call's own over what inference decided is the call's
    /// ([`Body::inferred_result`]). One that is an
    /// associated type needs an equality, unless its use was checked before
    /// the types of its operands were known (`(|a, b| a + b)(x, y)` for
    /// `T: Add`): that use's value had already met the result, and is the
    /// one that differs.
    #[cold]
    pub(super) fn result_error(&mut self, node: NodeId, e: TypeError, from: T) -> TypeError {
        if e.offset == self.ast.node(node).span.lo
            && let Some(call) = self.inferred_result(node, from)
        {
            return self.error(call, INCOMPATIBLE);
        }
        if e.message != super::body::PROJECTION_EQUALITY {
            return e;
        }
        match self.unknown_operand_use(from) {
            Some(site) => self.error(site, INCOMPATIBLE),
            None => e,
        }
    }

    /// The use whose associated type `from` is, when it was checked with an
    /// operand of unknown type. A variable merges with another only while
    /// both are unbound, so an input that shares a binding's tells. (A call
    /// through the trait's own path is selected with its goal.)
    fn unknown_operand_use(&mut self, from: T) -> Option<NodeId> {
        let root = self.inf.var_root(from)?;
        let (value, by) = self.inf.decided_step(from)?;
        let mut unknown: FxMap<u32, ()> = FxMap::default();
        for at in 0..self.bindings.len() {
            if let Some(var) = self.inf.var_root(self.bindings[at].1) {
                unknown.insert(var, ());
            }
        }
        let mut types: FxMap<u32, T> = FxMap::default();
        for &(node, t) in self.nodes.iter() {
            types.entry(node).or_insert(t);
        }
        // The projection itself, else those a value stored since may be.
        let mut found = None;
        for at in 0..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let (var, owner, brought, count) = (p.var, p.owner, p.brought, p.targs.len());
            let own = self.inf.var_root(var);
            let stored = by == NORMALIZED && self.inf.shallow(var) == value;
            if own != Some(root) && !stored {
                continue;
            }
            let path = types.get(&brought).copied();
            let early = !path.is_some_and(|t| self.names_member(t, owner))
                && (0..count).any(|k| {
                    let input = self.inf.projections[at].targs[k];
                    (self.inf.var_root(input)).is_some_and(|var| unknown.contains_key(&var))
                });
            if own == Some(root) {
                found = early.then_some(own);
                break;
            }
            if !early {
                return None;
            }
            found = found.or(Some(own));
        }
        let var = found?;
        let of = |&at: &usize| self.inf.var_root(self.nodes[at].1) == var;
        let first = (0..self.nodes.len()).find(of)?;
        Some(NodeId::from_index(self.nodes[first].0))
    }

    /// Whether `t` is the type of a function of trait `owner`.
    fn names_member(&mut self, t: T, owner: u32) -> bool {
        let View::FnItem(def, ..) = self.view(t) else {
            return false;
        };
        let of = self.cx.out.traits.trait_of_member(def);
        of.is_some_and(|t| t.def == owner)
    }

    /// The trait goal that decided a type where `from`, the type of
    /// `node`'s value, and `to` differ: with the other type there, the goal
    /// is unmet (`let _: u8 = f(D)` for `D: P<u16>` and `fn f<O, X: P<O>>(
    /// x: X) -> O`). The first one written, when several do. A reference to
    /// a reference is dereferenced toward the known type. A value the goal
    /// decided through the call's own settled result (`M::Error` of `fn
    /// visit<M: Entry>(m: M) -> M::Error`) leaves that projection's parent
    /// requirements unmet, at the call's direct consumer alone.
    fn decided_site(&mut self, node: NodeId, from: T, to: T) -> Option<(NodeId, &'static str)> {
        let mut site = (NONE, UNPROVED);
        let mut budget = 10_000u32;
        // Each side with what decided it and the closure that gave it, and
        // whether a reference holds them.
        let plain = ((NONE, UNPROVED), NONE);
        // The last closure met whose result its call states, and the type
        // that result meets.
        let mut given = (NONE, to);
        let mut stack = vec![(from, to, plain, plain, false)];
        while let Some((mut a, mut b, mut by, mut with, held)) = stack.pop() {
            budget = budget.checked_sub(1)?;
            let (x, y) = (a, b);
            for (t, own, other) in [(&mut a, &mut by, y), (&mut b, &mut with, x)] {
                let mut result = NONE;
                while let Some((value, decided)) = self.inf.decided_step(*t) {
                    let merged = match decided {
                        NORMALIZED => {
                            result = self.settled_result(node, *t, other);
                            result != NONE
                                && (self.inf.class_decided(*t) & !(GIVEN | CALLABLE) == result
                                    || self.own_part(*t, result))
                        }
                        _ => false,
                    };
                    *t = value;
                    let none = (NONE, UNPROVED);
                    let goal = decided & !(GIVEN | CALLABLE);
                    *own = match decided {
                        _ if own.0.1 == PARENT && own.1 == NORMALIZED => *own,
                        NONE => (none, own.1),
                        NORMALIZED if merged => ((result, PARENT), NORMALIZED),
                        NORMALIZED => (none, NORMALIZED),
                        _ if decided & CLOSURE != 0 => {
                            let closure = decided & !CLOSURE;
                            if self.stated_closure(closure) {
                                given = (closure, other);
                            }
                            (none, closure)
                        }
                        _ if goal == result => ((result, PARENT), own.1),
                        _ if self.settled_within(goal, own.1, node) => (none, own.1),
                        _ if decided & CALLABLE != 0 => match self.is_returned_call(goal) {
                            true => (none, own.1),
                            false => ((goal, INCOMPATIBLE), own.1),
                        },
                        _ => match self.unmet_by_value(decided, node) {
                            Some(site) => ((site, UNPROVED), own.1),
                            None => *own,
                        },
                    };
                }
            }
            if a == b {
                continue;
            }
            let types = &self.cx.out.types;
            let (x, y) = match (self.inf.view(a, types), self.inf.view(b, types)) {
                (View::Var(_), _) | (_, View::Var(_)) => continue,
                (View::Reference(m, _, x), View::Reference(n, _, y)) if m || !n => {
                    stack.push((x, y, by, with, true));
                    continue;
                }
                (View::Reference(..), _) if held => continue,
                (View::Slice(x), View::Slice(y)) => {
                    stack.push((x, y, by, with, false));
                    continue;
                }
                (View::Array(x, m), View::Array(y, n)) if m == n => {
                    stack.push((x, y, by, with, false));
                    continue;
                }
                (View::Tuple(x), View::Tuple(y)) => (x, y),
                (View::Adt(d, x), View::Adt(e, y)) if d == e => (x, y),
                _ => {
                    site = site.min(by.0).min(with.0);
                    if given.0 != NONE {
                        self.unmet_closure = Some((node, given.0, given.1));
                    }
                    continue;
                }
            };
            for at in 0..self.inf.child_count(x, types) {
                let of = self.inf.child(x, types, at);
                stack.push((of, self.inf.child(y, types, at), by, with, false));
            }
        }
        (site.0 != NONE).then(|| (NodeId::from_index(site.0), site.1))
    }

    /// The call whose value `node`'s is, when `t` is its own settled result
    /// or input projection, or [`NONE`]. A member of that projection's
    /// trait counts where its result holds the projection: the consumer
    /// gives a part its value, `value` (`n.read(s)` of `fn read(..) ->
    /// Result<Self::Out, Self::Err>`), while a whole result is resolved
    /// first.
    fn settled_result(&mut self, node: NodeId, t: T, value: T) -> u32 {
        let Some(at) = self.inf.normal_form_of(t) else {
            return NONE;
        };
        let p = &self.inf.projections[at];
        let (brought, own) = (p.brought, !p.equality && !p.condition);
        if brought == NONE || !own || !self.gives_value(node, |n| n.index() == brought) {
            return NONE;
        }
        let p = p.clone();
        let site = NodeId::from_index(brought);
        match self.member_of(&p, site) {
            None => brought,
            Some(true) if self.left_to_consumer(&p, site, value) => brought,
            Some(_) => NONE,
        }
    }

    /// Whether `t`, a settled result of `call` ([`Body::settled_result`]),
    /// is a projection of the member's own trait.
    fn own_part(&mut self, t: T, call: u32) -> bool {
        let at = self.inf.normal_form_of(t).expect("a normal form");
        let p = self.inf.projections[at].clone();
        self.own_member(&p, NodeId::from_index(call))
    }

    /// The goal that decided an argument of the opaque type whose bound
    /// gives member `call` its trait's arguments (`repeat(byte).fold(..)
    /// .run(&mut src)` for `fold`'s `impl Read<I, R>`: `repeat`'s bound).
    fn opaque_given(&mut self, call: NodeId) -> Option<u32> {
        let Kind::MethodCall(id) = self.ast.node(call).kind else {
            return None;
        };
        let receiver = self.ast.method(id).receiver.index();
        let mut of = (self.nodes.iter().rev().find(|n| n.0 == receiver))?.1;
        while let Some((value, _)) = self.inf.decided_step(of) {
            of = value;
        }
        let Some(Shape::Opaque { targs, .. }) = self.inf.local_shape(of) else {
            return None;
        };
        (self.inf.local_children(targs).into_iter())
            .map(|t| self.inf.decided_by(t))
            .find(|&by| by & CLOSURE == 0 && by != call.index())
    }

    /// The bound left unmet when the value of `node` disagrees with a type
    /// the goal at `site` decided. A function's bound is. A trait member's
    /// own trait is selected with the call: a value met later leaves it
    /// unmet when a bound of `Self` gave the type or an implementation's
    /// projection did ([`GIVEN`]), or when the call names the trait; the
    /// call's own value or an open `Self` always; and none does when the
    /// member's selection alone gave the trait's arguments.
    fn unmet_by_value(&mut self, decided: u32, node: NodeId) -> Option<u32> {
        let site = decided & !GIVEN;
        let call = NodeId::from_index(site);
        let Some((_, targs)) = self.picked_method(call) else {
            return Some(site);
        };
        let mut stack = vec![targs[0]];
        let mut budget = 10_000u32;
        while let Some(t) = stack.pop()
            && budget > 0
        {
            budget -= 1;
            if self.inf.decided_by(t) == site {
                return Some(site);
            }
            let types = &self.cx.out.types;
            if let View::Adt(_, c) | View::Tuple(c) = self.inf.view(t, types) {
                stack.extend(
                    (0..self.inf.child_count(c, types)).map(|k| self.inf.child(c, types, k)),
                );
            }
        }
        let gives = decided & GIVEN != 0
            || self.gives_value(node, |n| n == call)
            || !self.relative_use(call)
            || self.bounded_self(targs[0]);
        match gives && !self.fixed_pick(call) {
            true => Some(site),
            false => self.opaque_given(call),
        }
    }

    /// Whether bounds, not implementations, say what `Self` type `t`
    /// implements: a parameter or an opaque type.
    fn bounded_self(&mut self, t: T) -> bool {
        // (A local type resolved before is its canonical one here.)
        let t = self.inf.shallow(t);
        match t.as_canon() {
            Some(c) => matches!(
                self.cx.out.types.kind(c),
                TyKind::Param { .. } | TyKind::Opaque { .. }
            ),
            None => self.inf.is_local_opaque(t),
        }
    }

    /// Whether goal `site` arose in the body of `closure` ([`NONE`]
    /// without one), which gave its value's type as its call ended, before
    /// the value of `node`.
    fn settled_within(&self, site: u32, closure: u32, node: NodeId) -> bool {
        if closure == NONE || closure == NORMALIZED {
            return closure == NORMALIZED;
        }
        let span = |n: u32| self.ast.node(NodeId::from_index(n)).span;
        let (inner, outer) = (span(site), span(closure));
        let passes = |n: NodeId| {
            let args = match self.ast.node(n).kind {
                Kind::MethodCall(id) => self.ast.method(id).args,
                Kind::Call { args, .. } | Kind::GenericMethodCall { args, .. } => args,
                _ => return false,
            };
            self.ast.list(args).contains(&closure)
        };
        outer.lo <= inner.lo && inner.hi <= outer.hi && !self.gives_value(node, passes)
    }

    /// The error `e` of branches that do not join at `node`, of which one
    /// whose value is a call's own over what inference decided is the
    /// call's where the branches' type is expected.
    #[cold]
    pub(super) fn branch_error(
        &mut self,
        (node, expect): (NodeId, super::body::Expect),
        e: TypeError,
        branches: [(NodeId, T); 2],
    ) -> TypeError {
        if let super::body::Expect::Has(expected) = expect
            && e == self.error(node, INCOMPATIBLE)
            && !self.has_vars(expected)
        {
            for (branch, t) in branches {
                if let Some(call) = self.inferred_result(branch, t) {
                    return self.error(call, INCOMPATIBLE);
                }
            }
        }
        e
    }

    /// The error of the assignment `node` to `place` whose `value` failed
    /// with `error`: where the value itself does not meet the type `to` of
    /// a whole variable (`count = face.id`), the assignment's, unless the
    /// value reports its own ([`Body::reports_itself`]). Of a part
    /// (`pair.0 = n`, `*r = n`) and of a function item's variable (`p =
    /// f::<u16>` for a `p` of `f::<u8>`) the value's error stays, as does
    /// one inside the value or (`typing` it) of an arm.
    #[cold]
    pub(super) fn assignment_error(
        &mut self,
        error: TypeError,
        (node, place): (NodeId, NodeId),
        (value, to): (NodeId, T),
        typing: bool,
    ) -> TypeError {
        let place = self.ast.node(self.ungrouped(place)).kind;
        let whole = matches!(
            place,
            Kind::Name | Kind::Path { .. } | Kind::Qualified { .. }
        );
        let whole = whole && !matches!(self.view(to), View::FnItem(..));
        let inner = self.innermost(value);
        let start = |node: NodeId| self.ast.node(node).span.lo;
        let own = match error.offset {
            at if !typing => at == start(value),
            _ if error.message != INCOMPATIBLE => false,
            at if at == start(inner) => matches!(
                self.ast.node(inner).kind,
                Kind::Tuple(_)
                    | Kind::Array(_)
                    | Kind::Repeat { .. }
                    | Kind::Struct { .. }
                    | Kind::Block { .. }
            ),
            at => self.enclosed_block(value, at),
        };
        match whole && own && !self.reports_itself(inner, to) {
            true => TypeError {
                offset: self.ast.node(node).span.lo,
                ..error
            },
            false => error,
        }
    }

    /// Whether a block that starts at `at` gives `node`'s value.
    fn enclosed_block(&self, mut node: NodeId, at: u32) -> bool {
        while let Kind::Group(inner)
        | Kind::Block {
            tail: Some(inner), ..
        } = self.ast.node(node).kind
        {
            if self.ast.node(node).span.lo == at {
                return true;
            }
            node = inner;
        }
        false
    }

    /// Whether the value recorded at `node` is of the struct or enum `to`
    /// is of.
    fn same_nominal(&mut self, node: NodeId, to: T) -> bool {
        let recorded = self.nodes.iter().rev().find(|n| n.0 == node.index());
        let Some(from) = recorded.map(|n| n.1) else {
            return false;
        };
        let of = |view: View| match view {
            View::Adt(def, _) => Some(def),
            _ => None,
        };
        let from = of(self.view(from));
        from.is_some() && from == of(self.view(to))
    }

    /// The call whose value is that of `node`, when the value's type
    /// `from` is the normal form of the call's own result over an argument
    /// inference decided (`w(true)` for `fn w<T: Mode>(t: T) -> T::Value`,
    /// not `w::<bool>(true)`): the call's value had met the body's result.
    /// (A member's own trait is selected with the call, and a bound of the
    /// call that states the type, `T: Mode<Value = u16>`, gives it.)
    pub(super) fn inferred_result(&mut self, node: NodeId, from: T) -> Option<NodeId> {
        let at = self.inf.normal_form_of(from)?;
        let p = self.inf.projections[at].clone();
        if p.equality || p.condition || p.brought == NONE {
            return None;
        }
        let brought = p.brought;
        let inferred = p.targs.iter().any(|t| t.as_canon().is_none());
        let stated = (self.inf.projections.iter())
            .any(|q| q.equality && q.bound == brought && q.def == p.def);
        if !inferred || stated || self.member_of(&p, NodeId::from_index(brought)).is_some() {
            return None;
        }
        let mut value = node;
        while let Kind::Group(inner)
        | Kind::Block {
            tail: Some(inner), ..
        } = self.ast.node(value).kind
        {
            value = inner;
        }
        let call = match self.ast.node(value).kind {
            Kind::Call { callee, .. } => callee.index() == brought || value.index() == brought,
            _ => value.index() == brought,
        };
        call.then_some(value)
    }

    /// Whether `call` is a method call whose value is the body's own: its
    /// callable bound's output has met the result, which is what differs.
    pub(super) fn is_returned_call(&self, call: u32) -> bool {
        let mut value = self.root;
        while let Kind::Group(inner)
        | Kind::Block {
            tail: Some(inner), ..
        } = self.ast.node(value).kind
        {
            value = inner;
        }
        value.index() == call && self.is_method_call(value)
    }

    /// Whether the value of `node` is that of a call `of` accepts (or of
    /// its callee).
    fn gives_value(&self, node: NodeId, of: impl Fn(NodeId) -> bool + Copy) -> bool {
        match self.ast.node(node).kind {
            Kind::Call { callee, .. } if of(callee) => true,
            _ if of(node) => true,
            Kind::Group(inner)
            | Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                operand: inner,
            }
            | Kind::Block {
                tail: Some(inner), ..
            } => self.gives_value(inner, of),
            Kind::If { then, els, .. } => {
                self.gives_value(then, of) || els.is_some_and(|e| self.gives_value(e, of))
            }
            _ => false,
        }
    }

    /// Whether `call` names a member of its receiver or a type, not of a
    /// trait.
    pub(super) fn relative_use(&self, call: NodeId) -> bool {
        match self.ast.node(call).kind {
            Kind::Qualified { trait_path, .. } => trait_path.is_none(),
            Kind::Path { .. } => {
                let key = crate::names::node_key(self.file, call.index());
                self.cx.drops.associated.contains_key(&key)
            }
            _ => self.is_method_call(call),
        }
    }

    /// Whether the member `call` names of its receiver or a type had its
    /// trait's arguments when it was selected: by a closed implementation,
    /// a bound its projection's item declares, or one of several
    /// assumptions the arguments chose.
    fn fixed_pick(&mut self, call: NodeId) -> bool {
        if !self.relative_use(call) {
            return false;
        }
        let Some((method, targs)) = self.picked_method(call) else {
            return false;
        };
        let subject = self.resolve(targs[0]);
        match subject.map(|t| self.cx.out.types.kind(t)) {
            Some(TyKind::Projection { .. }) => true,
            Some(TyKind::Param { .. }) => {
                let def = self.cx.out.traits.trait_of_member(method).map(|t| t.def);
                let env = self.env();
                let types = &self.cx.out.types;
                let of = |a: &&super::traits::TraitRef| {
                    Some(a.def) == def && types.list(a.targs).first().copied() == subject
                };
                env.iter().filter(of).count() > 1
            }
            _ => self.closed_pick(call),
        }
    }
}
