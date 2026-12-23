//! A body's late well-formedness of built-in aggregate bounds (PA18
//! release `cbae870609fd`, `constructors/uncalled-unpaid`).
//!
//! The reference proves a function item's (and method's) Copy and Clone
//! bounds where typing meets them, in the body's order. The aggregate
//! bounds a constructor path, a struct expression, a body annotation or a
//! written type argument needs, and each `let`'s own type, are proved
//! after typing: the first failure by source position is reported as
//! "generic argument must implement Copy" (or Clone) in every mode.
//! Probes against the reference (`student.tests/tools/pa18letwf.py`):
//!
//! - `let _f = S::<E>;` for `struct S<T: Copy>(T)` fails at `_f`, as
//!   `let _f = S::<E>(E);`, `let _f = (S::<E>(E), 1);` and `let _f =
//!   None::<S<E>>;` do: the local's type names `S<E>`.
//! - An unannotated `let`'s type is reported at its pattern when that
//!   is a by-value binding without subpattern or `_`, else at its
//!   initializer ([`Body::let_wf_site`], the semantic view's site). One
//!   without initializer reports each binding's type at the pattern.
//! - An annotation's written types fail at the annotation (a path's at
//!   the written argument holding the use, `None::<Option<S<E>>>`); each
//!   `_` it holds is the inferred type's own site, or its path's when it
//!   is the path's argument (`let _f: Option<(_, u8)>` at `_`, `let _f:
//!   Option<_>` at `Option<_>`).
//! - The walk follows tuples, references, pointers, arrays, slices,
//!   aggregates' and function items' type arguments and function
//!   pointers' inputs and result ([`Body::wf_aggregates`]'s, PA21); a
//!   constructor item's own aggregate counts only as the whole type
//!   (`let _f = (S::<E>, 1);` fails at the path).
//! - `S::<E>; h::<E>;` for `fn h<T: Copy>(_: T)` fails at `h`; `let _f:
//!   S<E>; let x: u8 = true;` at the mismatch.
//! - Each closure body is a group of its own, checked before the body
//!   that holds it, in the order closure bodies end (a nested one before
//!   its holder): its function bounds, then its late failures. `h::<E>;
//!   let c = || { let _y = S::<E>; };` fails at `_y`; `let c = || {
//!   let _y = S::<E>; h::<E>; };` at `h`; `let c = || { let _y =
//!   S::<E>; let d = || { S::<E>; }; };` at `d`'s path. Typing errors
//!   still come first.
//! - A closure body's `let` whose type (or `_`) is still unknown when
//!   the closure body ends takes no constructor item as its whole type:
//!   `let c = |x| { let _y = x; }; c(S::<E>);` fails at the path, while
//!   `let c = |x| { let _y = S(x); }; c(E);` fails at `_y`.
//!
//! Known differences: a temporary's type (`(None::<S<E>>, 1).1` fails at
//! the tuple), comparison-trait bounds, which are goals (PA19), and the
//! reference's checks of unannotated closure parameters (`let c = |x|
//! (); c(None::<S<E>>);` fails at `x`).

use super::TypeError;
use super::assume::{ARGUMENT_CLONE, ARGUMENT_COPY};
use super::body::{Body, PFact};
use super::elab::{Lower, Mode, OpenUse};
use super::infer::T;
use super::ty::{TyId, TyKind};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, NodeId};

/// The rank of the enclosing body's group: after every closure body's.
const HOLDER: u32 = u32::MAX;

/// What a `let` checks as the body ends.
enum LetWf {
    /// A type as a whole, at a node; `item` unless its closure body ended
    /// with the type unknown ([`Body::closure_wf_end`]).
    Whole { site: NodeId, t: T, item: bool },
    /// The inferred types of an annotation's `_`s.
    Holes(NodeId),
}

/// A closure body typed inline: the facts it recorded and its rank in
/// the order closure bodies ended.
struct Group {
    facts: (u32, u32),
    rank: u32,
}

/// A closure body being typed: what it judges as it ends.
#[derive(Default)]
struct Open {
    entry: u32,
    /// Its own `let`s' indices in [`LateWf::lets`].
    lets: Vec<u32>,
    /// Its own annotations' `_`s and their types.
    holes: Vec<(u32, T)>,
    /// The failures it deferred while typed.
    typed: Vec<TypeError>,
}

/// The body's deferred failures and the `let`s it checks as it ends.
#[derive(Default)]
pub(super) struct LateWf {
    /// Each `let`'s check, with the closure body (or `NONE`) it is in.
    lets: Vec<(u32, LetWf)>,
    /// The `_`s of closure-body annotations whose types were unknown when
    /// their closure body ended.
    unknown: FxMap<u32, ()>,
    /// The written types whose aggregates' arguments waited on inference
    /// as they were lowered ([`Body::defer_open`]), with the closure body
    /// (or `NONE`) each is in; where only its own aggregate waits, the
    /// function pointer binders around it.
    open_types: Vec<(u32, NodeId, Option<u32>)>,
    /// Where a written aggregate's trait predicates are goals because it
    /// is over arguments the body infers: they take part in deciding those,
    /// are done once they are known, and report nothing, as the known type
    /// is checked ([`Body::open_wf`]).
    hints: FxMap<u32, ()>,
    /// The earliest deferred failure so far, with its group's rank.
    first: Option<(u32, TypeError)>,
    /// The closure bodies, in the order they began.
    groups: Vec<Group>,
    /// The closure bodies being typed, innermost last.
    open: Vec<Open>,
    /// How many closure bodies ended.
    ended: u32,
    /// The fact being materialized.
    pub(super) fact: u32,
}

impl LateWf {
    /// Defers `e`, met while the body is typed.
    pub(super) fn defer(&mut self, e: TypeError) {
        match self.open.last_mut() {
            Some(open) => open.typed.push(e),
            None => self.keep(HOLDER, e),
        }
    }

    /// Keeps `e` of group `rank` when it precedes the earliest failure.
    fn keep(&mut self, rank: u32, e: TypeError) {
        if self.precedes(rank, e.file, e.offset) {
            self.first = Some((rank, e));
        }
    }

    /// Whether a failure of group `rank` at `offset` would precede the
    /// earliest one.
    fn precedes(&self, rank: u32, file: u32, offset: u32) -> bool {
        match &self.first {
            Some((r, f)) => rank < *r || rank == *r && (file != f.file || offset < f.offset),
            None => true,
        }
    }

    /// The rank of closure body `entry` (`NONE`: the enclosing body).
    fn rank(&self, entry: u32) -> u32 {
        match entry {
            NONE => HOLDER,
            _ => self.groups[entry as usize].rank,
        }
    }

    /// The rank of the innermost closure body holding fact `at`.
    fn fact_rank(&self, at: u32) -> u32 {
        let holds = |g: &&Group| g.facts.0 <= at && at < g.facts.1;
        self.groups
            .iter()
            .filter(holds)
            .map(|g| g.rank)
            .min()
            .unwrap_or(HOLDER)
    }
}

/// Whether `message` is a built-in bound's failure the body reports
/// late.
pub(super) fn late_message(message: &str) -> bool {
    message == ARGUMENT_COPY || message == ARGUMENT_CLONE
}

impl Body<'_, '_> {
    /// Records what a `let` checks as the body ends: its annotation's
    /// holes (its lowered type nodes `written`), each of the `bindings`
    /// (their indices in [`Body::bindings`]) without initializer, else its
    /// own type `t`.
    pub(super) fn local_builtin_wf(
        &mut self,
        (pat, init, annotation): (NodeId, Option<NodeId>, Option<NodeId>),
        (t, written): (T, std::ops::Range<usize>),
        bindings: std::ops::Range<usize>,
    ) {
        let entry = self.late_wf.open.last().map_or(NONE, |o| o.entry);
        let first = self.late_wf.lets.len() as u32;
        match (annotation, init) {
            (Some(ty), _) => {
                self.late_wf.lets.push((entry, LetWf::Holes(ty)));
                if entry != NONE {
                    let holes: Vec<(u32, T)> = self.nodes[written]
                        .iter()
                        .filter(|&&(node, _)| {
                            let node = NodeId::from_index(node);
                            matches!(self.ast.node(node).kind, Kind::InferType)
                        })
                        .copied()
                        .collect();
                    if let Some(open) = self.late_wf.open.last_mut() {
                        open.holes.extend(holes);
                    }
                }
                return;
            }
            (None, None) => {
                for at in bindings {
                    let (def, t) = self.bindings[at];
                    let site = NodeId::from_index(self.cx.k.defs[def as usize].node);
                    let item = true;
                    self.late_wf
                        .lets
                        .push((entry, LetWf::Whole { site, t, item }));
                }
            }
            (None, Some(_)) => {
                let site = self.let_wf_site(pat, init);
                let item = true;
                self.late_wf
                    .lets
                    .push((entry, LetWf::Whole { site, t, item }));
            }
        }
        let last = self.late_wf.lets.len() as u32;
        if let Some(open) = self.late_wf.open.last_mut() {
            open.lets.extend(first..last);
        }
    }

    /// Opens the group of a closure body about to be typed.
    pub(super) fn closure_wf_start(&mut self) {
        let entry = self.late_wf.groups.len() as u32;
        let at = self.facts.len() as u32;
        self.late_wf.groups.push(Group {
            facts: (at, at),
            rank: NONE,
        });
        let open = Open {
            entry,
            ..Default::default()
        };
        self.late_wf.open.push(open);
    }

    /// Closes the innermost closure body's group as the body ends: its
    /// rank, its facts, its deferred failures. Its `let`s whose types (or
    /// `_`s) are still unknown take no constructor item as their whole
    /// type: the reference judges them as the closure body ends (`let c
    /// = |x| { let _y = x; }; c(S::<E>);` fails at the path; `let c = |x|
    /// { let _y = S(x); }; c(E);` at `_y`).
    pub(super) fn closure_wf_end(&mut self) {
        let late = &mut self.late_wf;
        let Some(open) = late.open.pop() else {
            return;
        };
        let rank = late.ended;
        late.ended += 1;
        let group = &mut late.groups[open.entry as usize];
        group.facts.1 = self.facts.len() as u32;
        group.rank = rank;
        for e in open.typed {
            late.keep(rank, e);
        }
        for at in open.lets {
            if let LetWf::Whole { t, item, .. } = &mut self.late_wf.lets[at as usize].1 {
                let known = self.inf.shallow(*t);
                if self.inf.is_var(known) {
                    *item = false;
                }
            }
        }
        for (node, t) in open.holes {
            let known = self.inf.shallow(t);
            if self.inf.is_var(known) {
                self.late_wf.unknown.insert(node, ());
            }
        }
    }

    /// Defers the built-in failures `found` of the aggregate uses a body
    /// annotation (`args` false) or a path's written arguments lowered
    /// at `node`: an annotation's at itself, a path's at the written
    /// argument holding the use.
    pub(super) fn defer_written(
        &mut self,
        node: NodeId,
        found: Vec<(u32, &'static str)>,
        args: bool,
    ) {
        for (used, message) in found {
            let at = match used {
                NONE => node,
                // A trait's names the aggregate itself.
                _ if !late_message(message) => NodeId::from_index(used),
                _ if args => self.written_root(node, NodeId::from_index(used)),
                _ => node,
            };
            let e = self.error(at, message);
            self.late_wf.defer(e);
        }
    }

    /// The written type argument of path `node` whose syntax holds `used`,
    /// else `node`.
    fn written_root(&self, node: NodeId, used: NodeId) -> NodeId {
        let mut args = Vec::new();
        self.written_types(node, &mut args);
        let span = self.ast.node(used).span;
        let holds = |a: &NodeId| {
            let s = self.ast.node(*a).span;
            s.lo <= span.lo && span.hi <= s.hi
        };
        args.into_iter().find(holds).unwrap_or(node)
    }

    /// Whether a use's failed built-in obligation `message` of `item` (a
    /// constructor item or an aggregate) is reported late.
    pub(super) fn late_bounds(&self, item: TyId, message: &str) -> bool {
        late_message(message)
            && match self.cx.out.types.kind(item) {
                TyKind::Adt { .. } => true,
                TyKind::FnItem { def, .. } => self.cx.out.records.variant_of.contains_key(&def),
                _ => false,
            }
    }

    /// Whether `goal` only helps to decide a written type's arguments
    /// ([`LateWf::hints`]).
    pub(super) fn is_hint(&self, goal: &super::solve::Goal) -> bool {
        !self.late_wf.hints.is_empty() && self.late_wf.hints.contains_key(&goal.node.index())
    }

    /// The semantic view proves what its values and written types need as
    /// the body ends ([`Body::finish_wf`]): those over types still unknown
    /// before numbers take their defaults are hints first
    /// ([`LateWf::hints`]), each listed where it decides one.
    pub(super) fn open_wf_hints(&mut self) -> super::TResult<()> {
        let open = self.open_wf_goals();
        if open.is_empty() {
            return Ok(());
        }
        for goal in open {
            self.late_wf.hints.insert(goal.node.index(), ());
            self.push_goal(goal);
        }
        self.process_goals()?;
        let mut goals = std::mem::take(&mut self.goals);
        goals.retain(|g| !self.is_hint(g));
        self.goals = goals;
        self.late_wf.hints.clear();
        Ok(())
    }

    /// Defers the late failure `e` of the fact being materialized, in its
    /// closure body's group.
    pub(super) fn defer_fact(&mut self, e: TypeError) {
        let rank = self.late_wf.fact_rank(self.late_wf.fact);
        self.late_wf.keep(rank, e);
    }

    /// The failure reported for function bound failure `e` of the fact
    /// being materialized: the first of an earlier group (a closure body
    /// ending before the fact's), its function bounds before its late
    /// failures, else `e` (`h::<E>; let c = || { let _y = S::<E>; };`
    /// fails at `_y`).
    pub(super) fn closures_first(&mut self, e: TypeError) -> TypeError {
        let at = self.late_wf.fact;
        let bound = match self.late_wf.groups.is_empty() {
            true => 0,
            false => self.late_wf.fact_rank(at),
        };
        if bound == 0 {
            return e;
        }
        // The later facts of earlier groups (earlier facts met no function
        // bound failure and deferred their late ones).
        let mut bounds: Option<(u32, TypeError)> = None;
        for f in at + 1..self.facts.len() as u32 {
            let (node, PFact::Bounds(item)) = self.facts[f as usize] else {
                continue;
            };
            let rank = self.late_wf.fact_rank(f);
            if rank >= bound || bounds.as_ref().is_some_and(|(r, _)| *r <= rank) {
                continue;
            }
            let node = NodeId::from_index(node);
            let Some(ty) = self.resolve(item) else {
                continue;
            };
            if let Some(message) = self.body_obligation(node, ty) {
                let failure = self.error(node, message);
                match self.late_bounds(ty, message) {
                    true => self.late_wf.keep(rank, failure),
                    false => bounds = Some((rank, failure)),
                }
            }
        }
        self.lets_wf(bound - 1);
        let late = self.late_wf.first.take().filter(|(r, _)| *r < bound);
        match (bounds, late) {
            (Some((r, f)), Some((l, _))) if r <= l => f,
            (_, Some((_, l))) | (Some((_, l)), None) => l,
            (None, None) => e,
        }
    }

    /// Keeps annotation `node`, or path `node`'s written types when
    /// `args`, for the body's end when lowering it added a projection
    /// since `first`, and the aggregates `uses` it wrote over a `_`: an
    /// aggregate's use is recorded only once its arguments are known (`let
    /// w: W<X::O>;` with `struct W<T: P>`, PA45; `let w: W<_> = n(); let x:
    /// u16 = w.0;`). The semantic view proves such a type as it does any
    /// other.
    pub(super) fn defer_open(
        &mut self,
        node: NodeId,
        args: bool,
        (first, uses): (usize, Vec<OpenUse>),
    ) {
        if self.cx.semantics {
            return;
        }
        let entry = self.late_wf.open.last().map_or(NONE, |o| o.entry);
        for used in uses {
            let own = (entry, used.node, Some(used.binders));
            self.late_wf.open_types.push(own);
            if used.binders == 0 {
                self.late_wf.hints.insert(used.node.index(), ());
                self.push_own_goals(used.node, used.t);
            }
        }
        if self.inf.projections.len() == first {
            return;
        }
        let mut sites = Vec::new();
        match args {
            true => self.written_types(node, &mut sites),
            false => sites.push(node),
        }
        let open = sites.into_iter().map(|site| (entry, site, None));
        self.late_wf.open_types.extend(open);
    }

    /// Checks the aggregates of the types [`Body::defer_open`] kept, each
    /// type once, as those of a written type known as it was lowered. One
    /// over a closure of this body was proved where the value was made.
    fn open_wf(&mut self) {
        let mut held: FxMap<(TyId, Option<u32>), ()> = FxMap::default();
        for (entry, site, own) in std::mem::take(&mut self.late_wf.open_types) {
            let rank = self.late_wf.rank(entry);
            let offset = self.ast.node(site).span.lo;
            let ty = self.cx.out.node_types[self.file as usize][site.index() as usize];
            if ty == NONE
                || !self.late_wf.precedes(rank, self.file, offset)
                || held.insert((ty, own), ()).is_some()
            {
                continue;
            }
            let mark = self.cx.out.types.mark();
            let types = &self.cx.out.types;
            let mut uses = match own {
                Some(binders) => super::elab::own_application(types, ty, (site, binders)),
                None => super::elab::applications(types, &[ty], 0),
            };
            uses.retain(|u| !u.targs.iter().any(|&t| types.unstated_closure(t)));
            let mut lower = Lower::new(self.file, Mode::Body, None, self.nodes);
            lower.nominal = Some(uses);
            let checked = self
                .cx
                .check_body_uses_late(self.def, &mut lower, (self.file, site));
            match checked {
                Ok(found) => {
                    for (_, message) in found {
                        let e = self.error(site, message);
                        self.late_wf.keep(rank, e);
                    }
                }
                Err(e) => self.late_wf.keep(rank, e),
            }
            if self.cx.types_view {
                self.cx.out.types.rollback_grown(mark);
            }
        }
    }

    /// Reports the earliest late failure: the deferred ones, each `let`'s
    /// and each written type's, by group.
    pub(super) fn finish_late_wf(&mut self) -> super::TResult<()> {
        self.lets_wf(HOLDER);
        self.open_wf();
        match self.late_wf.first.take() {
            Some((_, e)) => Err(e),
            None => Ok(()),
        }
    }

    /// Checks the `let`s of the groups ranked up to `upto`.
    fn lets_wf(&mut self, upto: u32) {
        let mut held = FxMap::default();
        for (entry, check) in std::mem::take(&mut self.late_wf.lets) {
            let rank = self.late_wf.rank(entry);
            if rank > upto {
                continue;
            }
            match check {
                LetWf::Whole { site, t, item } => {
                    if let Some(ty) = self.resolve(t) {
                        self.whole_wf((rank, site), (ty, item), &mut held);
                    }
                }
                LetWf::Holes(ty) => self.holes_wf((rank, ty), &mut held),
            }
        }
    }

    /// Checks type `ty` as a whole at `site` (a constructor item's own
    /// aggregate too when `item`) for group `rank` unless an earlier
    /// failure precedes it or `held` already holds it.
    fn whole_wf(
        &mut self,
        (rank, site): (u32, NodeId),
        key: (TyId, bool),
        held: &mut FxMap<(TyId, bool), ()>,
    ) {
        let offset = self.ast.node(site).span.lo;
        if key.0 == NONE
            || !self.late_wf.precedes(rank, self.file, offset)
            || held.contains_key(&key)
        {
            return;
        }
        match self.local_failure(site, key) {
            Some(message) => {
                let e = self.error(site, message);
                self.late_wf.keep(rank, e);
            }
            None => {
                held.insert(key, ());
            }
        }
    }
    /// Checks the inferred type of each `_` annotation `node` holds at
    /// itself or, for a path with a `_` argument, the path's type at the
    /// path (`let _f: Option<_> = Some(S::<E>);` holds: the constructor
    /// item is no whole type there).
    fn holes_wf(&mut self, (rank, node): (u32, NodeId), held: &mut FxMap<(TyId, bool), ()>) {
        let mut stack = vec![(node, node)];
        while let Some((node, site)) = stack.pop() {
            let list = |list| {
                self.ast
                    .list(list)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
            };
            match self.ast.node(node).kind {
                Kind::InferType => {
                    let ty = self.cx.out.node_types[self.file as usize][node.index() as usize];
                    let item = !self.late_wf.unknown.contains_key(&node.index());
                    self.whole_wf((rank, site), (ty, item), held);
                }
                Kind::Group(inner) => stack.push((inner, site)),
                Kind::Type { children, .. } => stack.extend(list(children).map(|c| (c, c))),
                Kind::Path { segments, .. } => {
                    let mut hole = false;
                    for segment in list(segments) {
                        if let Kind::Applied { args, .. } = self.ast.node(segment).kind {
                            for a in list(args) {
                                match self.ast.node(a).kind {
                                    Kind::InferType => hole = true,
                                    _ => stack.push((a, a)),
                                }
                            }
                        }
                    }
                    if hole {
                        let ty = self.cx.out.node_types[self.file as usize][node.index() as usize];
                        self.whole_wf((rank, node), (ty, true), held);
                    }
                }
                Kind::FunctionType(id) => {
                    let fn_ty = *self.ast.fn_type(id);
                    for p in list(fn_ty.params) {
                        match self.ast.node(p).kind {
                            Kind::FieldDef(field) => {
                                let ty = self.ast.field(field).ty;
                                stack.push((ty, ty));
                            }
                            _ => stack.push((p, p)),
                        }
                    }
                    stack.extend(fn_ty.result.map(|r| (r, r)));
                }
                _ => {}
            }
        }
    }

    /// The first built-in failure among the aggregates a type `ty` names,
    /// outer first (a constructor item's own aggregate as the whole type
    /// when `item`), skipping those naming a function pointer's own
    /// regions.
    fn local_failure(&mut self, site: NodeId, (ty, item): (TyId, bool)) -> Option<&'static str> {
        if item
            && let TyKind::FnItem { def, .. } = self.cx.out.types.kind(ty)
            && self.cx.out.records.variant_of.contains_key(&def)
            && let Some(message) = self.builtin_failure(site, ty)
        {
            return Some(message);
        }
        let mut stack = vec![(ty, 0)];
        while let Some((ty, depth)) = stack.pop() {
            let types = &self.cx.out.types;
            match types.kind(ty) {
                TyKind::Adt { targs, .. } => {
                    let items = types.list(targs);
                    let escaping = depth > 0 && items.iter().any(|&t| types.binds_within(t, depth));
                    stack.extend(items.iter().rev().map(|&t| (t, depth)));
                    if !items.is_empty()
                        && !escaping
                        && let Some(message) = self.builtin_failure(site, ty)
                    {
                        return Some(message);
                    }
                }
                TyKind::FnItem { targs: items, .. } | TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().rev().map(|&t| (t, depth)))
                }
                TyKind::Function { params, result, .. } => {
                    stack.push((result, depth + 1));
                    stack.extend(types.list(params).iter().rev().map(|&t| (t, depth + 1)));
                }
                TyKind::Reference {
                    referent: inner, ..
                }
                | TyKind::Pointer { pointee: inner, .. }
                | TyKind::Array { elem: inner, .. }
                | TyKind::ArrayN { elem: inner, .. }
                | TyKind::Slice(inner) => stack.push((inner, depth)),
                _ => {}
            }
        }
        None
    }

    fn builtin_failure(&mut self, site: NodeId, ty: TyId) -> Option<&'static str> {
        self.body_obligation(site, ty).filter(|m| late_message(m))
    }
}

impl super::Cx<'_> {
    /// [`super::Cx::check_body_uses`] of a body annotation or written
    /// arguments, returning the aggregates' built-in failures it defers
    /// (the failing use's type node and message) for
    /// [`Body::defer_written`].
    pub(super) fn check_body_uses_late(
        &mut self,
        owner: u32,
        lower: &mut super::elab::Lower<'_>,
        (file, node): (u32, NodeId),
    ) -> super::TResult<Vec<(u32, &'static str)>> {
        let outer = self.body_builtins.replace(Vec::new());
        let checked = self.check_body_uses(owner, lower, file, node);
        let found = std::mem::replace(&mut self.body_builtins, outer);
        checked.map(|()| found.unwrap_or_default())
    }
}
