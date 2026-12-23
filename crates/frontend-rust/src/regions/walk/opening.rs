//! Where a blamed path that starts by naming a value's type is reported.
//!
//! An argument that decides an open type parameter, a tuple element typed
//! without an expected type and an aggregate bound by a `let` give their
//! own type to the parameter, the tuple or the binding. The body graph
//! still makes the regions there fresh, which rustc's inference needs
//! (`first(x, y)` of two lifetimes holds), but such a requirement only
//! renames its region: a failure through it is reported at the path's next
//! requirement (`W(x).map(f)` of `x: &'a u8` as `W<&'b u8>` at the call of
//! `map`), and an aggregate's own lifetimes at the body block, as the
//! course reference does. Only a failed check asks.

use super::Walk;
use crate::lexer::Span;
use crate::literal::IntLit;
use crate::names::{DefKind, FxMap, NONE, ScopeKind, node_key};
use crate::regions::Rx;
use crate::regions::graph::{self, BodyMark, Edge, Moved, Rg, STATIC};
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::{BinOp, BlockFlavor, Kind, LitValue, NodeId, UnOp};
use crate::types::Fact;
use crate::types::argtarget::Opening;
use crate::types::closure::{CaptureMode, ClosureRec, Step as CaptureStep};
use crate::types::ty::{List, TyId, TyKind};

/// What a requirement does for the value it is made of.
enum Step {
    /// It names the value's region anew.
    Renames,
    /// It binds an aggregate by its own lifetimes.
    Binds,
    /// It moves an aggregate into an open parameter.
    Moves,
    /// It moves an element into this tuple.
    Element(u32),
    /// It decides a parameter a goal requires something of.
    Decides,
    /// Any other requirement.
    Meets,
}

impl Rx<'_> {
    /// The node a failure over the blamed path `path` (not empty) of body
    /// `source` is reported at: its first requirement's past those that
    /// only rename the failing region. Once an argument has decided its
    /// parameter, or the closure `closure` gave its result to a call's,
    /// what the use's selection and other equalities give that region and
    /// what closures make of it are the same region too; one made
    /// `'static` is so at the selection.
    pub(in crate::regions) fn past_openings(
        &self,
        source: (u32, u32),
        (path, chosen): (&[u32], u32),
        closure: Option<u32>,
    ) -> u32 {
        let mut report = Report::new(self, source, path);
        report.chosen = path.iter().position(|&k| k == chosen).unwrap_or(0);
        let own = report.past_stated().or_else(|| report.past_equation());
        match (own, closure) {
            (Some(at), _) => at,
            (None, Some(closure)) => report.past_closure(closure),
            (None, None) => report.past_renames(),
        }
    }

    /// Where a late-bound lifetime of a closure's input that leaves the
    /// closure is reported, and whether as one of its signature that
    /// nothing names: in the body when a region outside that has a value
    /// is what it reaches, else at the closure; there the lifetime is named
    /// when the body's value is the input's own part, or a tuple of it.
    pub(in crate::regions) fn input_escape(&self, file: u32, path: &[u32]) -> Option<(u32, bool)> {
        let (closure, to) = self.g.late_escape(path)?;
        let kind = |k: u32| {
            let source = self.g.edges[k as usize].source;
            let ast = &self.k.files[file as usize].ast;
            (source != NONE).then(|| ast.node(NodeId::from_index(source)).kind)
        };
        let (&first, last) = (path.first()?, path.len() - 1);
        let borrows = matches!(
            kind(first),
            Some(Kind::Unary {
                op: UnOp::Borrow,
                ..
            })
        );
        let sources = self.g.sources_of(closure, to, path);
        if sources.open {
            return Some((closure, false));
        }
        if sources.outside || borrows || last == 0 || self.gives_expected(file, closure) {
            return Some((self.g.edges[first as usize].source, false));
        }
        let own = path[1..last]
            .iter()
            .all(|&k| matches!(kind(k), Some(Kind::Tuple(_))));
        Some((closure, sources.inputs > 1 || !own))
    }

    /// How many requirements of blamed path `path` a `for` loop's pattern
    /// makes at its start: its bindings are values as a parameter is.
    pub(in crate::regions) fn loop_bindings(&self, file: u32, path: &[u32]) -> usize {
        let ast = &self.k.files[file as usize].ast;
        let source = |k: usize| self.g.edges[path[k] as usize].source;
        let node = |n: u32| ast.node(NodeId::from_index(n));
        let Some(Kind::For { pat, .. }) =
            (!path.is_empty() && source(0) != NONE).then(|| node(source(0)).kind)
        else {
            return 0;
        };
        let bound = ast.node(pat).span;
        let binds = |&k: &usize| {
            let source = source(k);
            source != NONE && {
                let span = node(source).span;
                bound.lo <= span.lo && span.hi <= bound.hi
            }
        };
        1 + (1..path.len()).take_while(binds).count()
    }

    /// Whether the callable bound closure expression `closure` is an
    /// argument for gives its result a lifetime, or it gives the result of
    /// a call that a type is expected of.
    fn gives_expected(&self, file: u32, closure: u32) -> bool {
        let report = Report::new(self, (file, NONE), &[]);
        let types = &self.typed.types;
        let named = report.callable_sig(closure).is_some_and(|sig| {
            matches!(types.kind(sig), TyKind::Function { result, .. }
                if types.has_regions(result))
        });
        named || report.closure(closure).is_some_and(|c| c.stated_result)
    }

    /// Whether blamed path `path` goes from what a closure expression names
    /// in its written inputs into the goal it is given for.
    pub(in crate::regions) fn names_input(&self, path: &[u32]) -> bool {
        let &[named, _] = path else {
            return false;
        };
        let source = self.g.edges[named as usize].source;
        self.g.bodies.iter().any(|b| b.node == source)
    }

    /// The report of a path that names a lifetime of the owner by its
    /// alias at its start or its end, as a callable value's signature does:
    /// the call, when what a `&mut` argument holds is the input's or its
    /// result projects what is assumed, the argument for what its input
    /// needs to be well formed, else [`Report::past_alias`] of one that
    /// starts there.
    pub(in crate::regions) fn past_named(
        &self,
        source: (u32, u32),
        path: &[u32],
        (from, to): (bool, bool),
    ) -> Option<u32> {
        if !from && !to {
            return None;
        }
        let report = Report::new(self, source, path);
        let value = report.value(0);
        match report.holders.get(&value) {
            Some(&(holder, _))
                if self.is_mutable(source.0, value)
                    && report.reversed(report.edge(0))
                    && report.calls_value(holder) =>
            {
                Some(holder.index())
            }
            _ => from.then(|| {
                let own = (report.projected_result(value))
                    .or_else(|| report.past_item())
                    .or_else(|| report.past_goal())
                    .or_else(|| report.past_formal());
                own.unwrap_or_else(|| report.past_alias())
            }),
        }
    }

    /// Whether blamed path `path`, between lifetimes its owner declares, is
    /// a failure of the closure body it is made in. It is the
    /// closure's when its value is the capture itself: a borrow of exactly
    /// the captured place, or a `&mut` reborrowed for the input of a
    /// callable bound (a further requirement), unless another argument of
    /// its call gives the lifetime it meets; when it is assigned to a
    /// place captured by reference; and when it is the result of a closure
    /// that writes none, which the expectation gave.
    pub(in crate::regions) fn settled(&self, file: u32, path: &[u32]) -> bool {
        if self.g.bodies.is_empty() {
            return false;
        }
        let ast = &self.k.files[file as usize].ast;
        let source = |k: Option<&u32>| k.map_or(NONE, |&k| self.g.edges[k as usize].source);
        let (first, last) = (source(path.first()), source(path.last()));
        let within = |b: &&BodyMark| {
            let made = |k: &u32| b.edges.0 <= *k && *k < b.edges.1;
            path.first().is_some_and(made)
        };
        let Some(body) = self.g.bodies.iter().find(within) else {
            return false;
        };
        let inferred = matches!(
            ast.node(NodeId::from_index(body.node)).kind,
            Kind::Closure { ret: None, body, .. } if self.gives_value(file, body, last)
        );
        if inferred || first == NONE || self.assigns_captured(file, body.node, last) {
            return false;
        }
        if path.len() > 1 && self.share_call(file, first, last) {
            return true;
        }
        let value = NodeId::from_index(first);
        // The value is not the capture itself: a borrow of exactly the
        // captured place, or a `&mut` reborrowed for an input.
        !match ast.node(value).kind {
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                operand,
            } => self.is_captured(file, body.node, operand),
            _ => path.len() > 1 && self.reborrows_mut(file, value),
        }
    }

    /// Whether closure expression `closure`, by reference, assigns the
    /// value of `node` to a place it captures.
    fn assigns_captured(&self, file: u32, closure: u32, node: u32) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let by_move = matches!(
            ast.node(NodeId::from_index(closure)).kind,
            Kind::Closure { is_move: true, .. }
        );
        !by_move
            && ast.nodes().iter().any(|n| {
                matches!(n.kind, Kind::Binary { op: BinOp::Assign, left, right }
                    if right.index() == node && self.is_captured(file, closure, left))
            })
    }

    /// Whether `one` and `other` are operands of the same call.
    fn share_call(&self, file: u32, one: u32, other: u32) -> bool {
        let ast = &self.k.files[file as usize].ast;
        one != other
            && ast.nodes().iter().any(|n| {
                let (receiver, args) = match n.kind {
                    Kind::Call { args, .. } => (NONE, args),
                    Kind::MethodCall(id) => (ast.method(id).receiver.index(), ast.method(id).args),
                    _ => return false,
                };
                let holds = |n: u32| n == receiver || ast.list(args).contains(&n);
                holds(one) && holds(other)
            })
    }

    /// Whether `node` is coerced by reborrowing its `&mut`.
    fn reborrows_mut(&self, file: u32, node: NodeId) -> bool {
        let reborrow = |f: Fact| matches!(f, Fact::Reborrow { .. });
        self.is_mutable(file, node.index()) && self.facts_of(file, node).any(reborrow)
    }

    /// Whether the value of `node` is a `&mut`.
    fn is_mutable(&self, file: u32, node: u32) -> bool {
        node != NONE
            && crate::regions::node_type(self.typed, file, NodeId::from_index(node)).is_some_and(
                |ty| {
                    let kind = self.typed.types.kind(ty);
                    matches!(kind, TyKind::Reference { mutable: true, .. })
                },
            )
    }

    fn facts_of(&self, file: u32, node: NodeId) -> impl Iterator<Item = Fact> + '_ {
        let key = node_key(file, node.index());
        let from = self.typed.facts.partition_point(|f| f.0 < key);
        let own = self.typed.facts[from..].iter();
        own.take_while(move |f| f.0 == key).map(|f| f.1)
    }

    /// Whether blamed path `path` starts, in a closure's body, at a value
    /// that the outermost closure around it captures by reference.
    pub(in crate::regions) fn starts_captured(&self, file: u32, path: &[u32]) -> bool {
        let Some(&first) = path.first() else {
            return false;
        };
        let within = |b: &&BodyMark| b.edges.0 <= first && first < b.edges.1;
        let outermost = self.g.bodies.iter().rfind(within);
        let source = self.g.edges[first as usize].source;
        let (Some(outermost), true) = (outermost, source != NONE) else {
            return false;
        };
        let closures = &self.typed.closures;
        let id = closures.of_node.get(&node_key(file, outermost.node));
        let root = self.variable(file, NodeId::from_index(source));
        let (Some(&id), Some(root)) = (id, root) else {
            return false;
        };
        let mut captures = closures.recs[id as usize].captures.iter();
        captures.any(|c| c.root == root && c.mode != CaptureMode::ByValue)
    }

    /// The variable whose place `node` is, or is within.
    fn variable(&self, file: u32, mut node: NodeId) -> Option<u32> {
        let ast = &self.k.files[file as usize].ast;
        while let Kind::Group(inner)
        | Kind::Field { value: inner, .. }
        | Kind::Unary {
            op: UnOp::Deref,
            operand: inner,
        } = ast.node(node).kind
        {
            node = inner;
        }
        let root = self.typed.value_ref(file, node)?;
        let kind = self.k.defs[root as usize].kind;
        matches!(kind, DefKind::Local | DefKind::Parameter).then_some(root)
    }

    /// Whether closure expression `closure` captures the variable place
    /// `node` is of; `None` when that is no variable's.
    fn captures_from(&self, file: u32, closure: u32, node: NodeId) -> Option<bool> {
        let (closures, root) = (&self.typed.closures, self.variable(file, node)?);
        let id = *closures.of_node.get(&node_key(file, closure))?;
        let mut captures = closures.recs[id as usize].captures.iter();
        Some(captures.any(|c| c.root == root))
    }

    /// Where a requirement of a higher-ranked goal of the function named
    /// at `callee` is reported: at the argument that is a function pointer
    /// or a closure holding borrows and no callable bound is on, else there
    /// (a function item's or other closure's regions are its own).
    pub(in crate::regions) fn goal_argument(&self, file: u32, callee: u32) -> u32 {
        let report = Report::new(self, (file, NONE), &[]);
        let ast = &self.k.files[file as usize].ast;
        let args = ast.nodes().iter().find_map(|n| match n.kind {
            Kind::Call { callee: c, args } if c.index() == callee => Some(args),
            _ => None,
        });
        let given = |n: &&u32| report.gives_signature(**n) && !report.meets_callable(**n);
        args.and_then(|args| ast.list(args).iter().find(given).copied())
            .unwrap_or(callee)
    }

    /// Whether place `node` is one closure expression `closure` captures,
    /// not a part of it.
    fn is_captured(&self, file: u32, closure: u32, node: NodeId) -> bool {
        let ast = &self.k.files[file as usize].ast;
        // Its steps from the last: a field's index, `NONE` a dereference.
        let mut steps: Vec<u32> = Vec::new();
        let mut place = node;
        let root = loop {
            match ast.node(place).kind {
                Kind::Group(inner) => place = inner,
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    steps.push(NONE);
                    place = operand;
                }
                Kind::Field { value, .. } => {
                    let mut derefs = 0;
                    for fact in self.facts_of(file, place) {
                        match fact {
                            Fact::Field(index) => steps.push(index),
                            Fact::AutoDeref(count) => derefs = count as usize,
                            _ => {}
                        }
                    }
                    steps.resize(steps.len() + derefs, NONE);
                    place = value;
                }
                Kind::Name | Kind::Path { .. } => break self.typed.value_ref(file, place),
                _ => return false,
            }
        };
        let closures = &self.typed.closures;
        let Some(&id) = closures.of_node.get(&node_key(file, closure)) else {
            return false;
        };
        closures.recs[id as usize].captures.iter().any(|c| {
            Some(c.root) == root
                && c.path.len() == steps.len()
                && c.path
                    .iter()
                    .zip(steps.iter().rev())
                    .enumerate()
                    .all(|(at, (&step, &own))| match step {
                        CaptureStep::Deref => own == NONE,
                        CaptureStep::Field(field) => {
                            let base = at.checked_sub(1).map_or(c.root_ty, |at| c.tys[at]);
                            own != NONE && own == field + self.first_field(base)
                        }
                        CaptureStep::Index => false,
                    })
        })
    }

    /// The index of the first field of struct type `ty` among all
    /// aggregates' (a tuple's fields count from 0).
    fn first_field(&self, ty: TyId) -> u32 {
        let adts = &self.typed.records;
        let first = |a: u32| adts.variants[adts.adts[a as usize].first as usize].first;
        adts.template_of_ty(&self.typed.types, ty).map_or(0, first)
    }

    /// Whether `node` is `body`'s value, or one of its branches' or of a
    /// tuple's elements.
    pub(in crate::regions) fn gives_value(&self, file: u32, body: NodeId, node: u32) -> bool {
        let ast = &self.k.files[file as usize].ast;
        let mut open = vec![body];
        while let Some(at) = open.pop() {
            if at.index() == node {
                return true;
            }
            match ast.node(at).kind {
                Kind::Group(inner) | Kind::Attributed { owned: inner, .. } => open.push(inner),
                Kind::Block { tail, .. } => open.extend(tail),
                Kind::If { then, els, .. } => {
                    open.push(then);
                    open.extend(els);
                }
                Kind::Match { arms: list, .. } | Kind::Tuple(list) => {
                    open.extend(ast.list(list).iter().map(|&n| NodeId::from_index(n)));
                }
                Kind::Arm { body, .. } => open.push(body),
                _ => {}
            }
        }
        false
    }

    /// Whether requirement `index` moves an argument of a trait member's
    /// call that its receiver's implementation leaves open.
    pub(in crate::regions) fn opens_header(&self, file: u32, index: u32) -> bool {
        let report = Report::new(self, (file, NONE), std::slice::from_ref(&index));
        report.follows_header(report.value(0)) == Some(true)
    }
}

/// A closure expression by its span, and the index of the one around it.
struct Around {
    span: Span,
    node: u32,
    parent: u32,
}

impl Around {
    fn holds(&self, span: Span) -> bool {
        self.span.lo <= span.lo && span.hi <= self.span.hi
    }
}

/// A failed check's blamed path, with what its steps look up indexed once:
/// the first failure ends the region phase, so one is made a compile.
struct Report<'r, 'a> {
    rx: &'r Rx<'a>,
    file: u32,
    /// The body's block.
    block: u32,
    path: &'r [u32],
    /// The path's requirement the graph chose; those before it are blamed
    /// only as openings.
    chosen: usize,
    /// Per operand of the file's calls, method calls and tuples, that
    /// expression and the operand's position there.
    holders: FxMap<u32, (NodeId, usize)>,
    /// Per receiver of the file's method calls, that call.
    receivers: FxMap<u32, NodeId>,
    /// The calls by their callees.
    callees: FxMap<u32, NodeId>,
    /// The scrutinees of its `match`es.
    matched: FxMap<u32, ()>,
    /// The body's requirements `(long, short, source)`.
    made: FxMap<(Rg, Rg, u32), ()>,
    /// The body's closures in source order, an outer one first.
    closures: Vec<Around>,
    /// The file's [`crate::types::Typed::openings`].
    openings: FxMap<u32, Opening>,
}

impl<'r, 'a> Report<'r, 'a> {
    fn new(rx: &'r Rx<'a>, (file, block): (u32, u32), path: &'r [u32]) -> Report<'r, 'a> {
        let ast = &rx.k.files[file as usize].ast;
        let (mut holders, mut receivers) = (FxMap::default(), FxMap::default());
        let (mut matched, mut callees) = (FxMap::default(), FxMap::default());
        for n in 0..ast.nodes().len() as u32 {
            let holder = NodeId::from_index(n);
            let operands = match ast.node(holder).kind {
                Kind::Call { callee, args } => {
                    callees.insert(callee.index(), holder);
                    args
                }
                Kind::Tuple(args) => args,
                Kind::MethodCall(id) => {
                    receivers.insert(ast.method(id).receiver.index(), holder);
                    ast.method(id).args
                }
                Kind::Match { scrutinee, .. } => {
                    matched.insert(scrutinee.index(), ());
                    continue;
                }
                _ => continue,
            };
            for (at, &operand) in ast.list(operands).iter().enumerate() {
                holders.entry(operand).or_insert((holder, at));
                let mut node = NodeId::from_index(operand);
                while let Kind::Group(inner) = ast.node(node).kind {
                    holders.entry(inner.index()).or_insert((holder, at));
                    node = inner;
                }
            }
        }
        let edges = rx.g.edges.iter();
        let made = edges.map(|e| ((e.long, e.short, e.source), ())).collect();
        let mut closures: Vec<Around> = (rx.g.bodies.iter())
            .map(|b| Around {
                span: ast.node(NodeId::from_index(b.node)).span,
                node: b.node,
                parent: NONE,
            })
            .collect();
        closures.sort_by_key(|c| (c.span.lo, std::cmp::Reverse(c.span.hi)));
        let mut open: Vec<u32> = Vec::new();
        for at in 0..closures.len() {
            let lo = closures[at].span.lo;
            while open
                .last()
                .is_some_and(|&o| closures[o as usize].span.hi <= lo)
            {
                open.pop();
            }
            closures[at].parent = open.last().copied().unwrap_or(NONE);
            open.push(at as u32);
        }
        let noted = rx.typed.openings.iter();
        let noted = noted.filter(|o| (o.0 >> 32) as u32 == file);
        let openings = noted.map(|&(key, by)| (key as u32, by)).collect();
        Report {
            rx,
            file,
            block,
            path,
            chosen: 0,
            holders,
            receivers,
            callees,
            matched,
            made,
            closures,
            openings,
        }
    }

    fn edge(&self, k: usize) -> Edge {
        self.rx.g.edges[self.path[k] as usize]
    }

    fn kind(&self, node: u32) -> Kind {
        let ast = &self.rx.k.files[self.file as usize].ast;
        ast.node(NodeId::from_index(node)).kind
    }

    /// The report of a path that starts at a value of the body itself.
    fn past_renames(&self) -> u32 {
        let last = self.path.len() - 1;
        let start = (0..self.chosen)
            .find(|&k| self.is_operand(self.value(k)) || !matches!(self.step(k), Step::Meets))
            .unwrap_or(self.chosen);
        let first = self.value(start);
        // A borrow of a local is blamed itself, as is a constructor's
        // argument when only a borrow of the constructed value, unsized,
        // follows (`&Pair(2, x)` as `&Pair<dyn A>`).
        let borrows_holder = |e: Edge| {
            e.source != NONE
                && matches!(self.kind(e.source), Kind::Unary { operand, .. }
                    if self.holders.get(&first).is_some_and(|h| h.0 == operand))
        };
        if let Some(at) = self.past_capture() {
            return at;
        }
        if self.rx.g.is_placeholder(self.edge(last).short) && self.edge(last).source != self.block
            || self.rx.g.is_local(self.edge(0).long)
            || last == start + 1 && borrows_holder(self.edge(last))
        {
            return first;
        }
        let at = (self.projected_result(first))
            .or_else(|| self.past_item())
            .or_else(|| self.past_goal())
            .or_else(|| self.past_projected());
        if let Some(at) = at {
            return at;
        }
        for k in start..=last {
            // A lifetime of another closure's input is the captures' own.
            let closure = self.edge(k).source;
            if k < last
                && self.rx.g.is_late(self.edge(0).long)
                && self.closures.iter().any(|c| c.node == closure)
            {
                continue;
            }
            let step = self.step(k);
            if !matches!(step, Step::Meets | Step::Decides)
                && let Some(at) = self.past_entry(0)
            {
                return at;
            }
            match step {
                Step::Renames if k < last => {
                    let value = self.value(k);
                    let header = self.follows_header(value) == Some(true);
                    if header || self.opening(value).is_some() {
                        return self.past_equal(k + 1, first, Some(value));
                    }
                }
                Step::Binds => return self.body_block(k),
                // An aggregate argument the use's selection requires
                // something of is blamed itself.
                Step::Moves => {
                    let next = (k < last).then(|| self.edge(k + 1));
                    let owed = next.is_some_and(|e| e.source == self.value(k) || self.selected(k));
                    return match owed {
                        true => first,
                        false => self.body_block(k),
                    };
                }
                Step::Element(mut tuple) => loop {
                    // Its elements' lifetimes are a whole tuple's own, but
                    // what takes the tuple takes its type as it is.
                    match self.holders.get(&tuple) {
                        Some(&(outer, _)) if matches!(self.kind(outer.index()), Kind::Tuple(_)) => {
                            tuple = outer.index();
                        }
                        Some(_) => return self.body_block(k),
                        None => return tuple,
                    }
                },
                // What an object type states of an associated type meets the
                // bound itself, as the object's own.
                Step::Decides | Step::Meets if k < last && self.states_item(k) => {
                    return self.block;
                }
                Step::Decides => return self.value(k),
                Step::Renames | Step::Meets => {
                    return self.past_input(k).unwrap_or_else(|| self.site(k));
                }
            }
        }
        first
    }

    /// The report of a path that ends where the aggregate a function gives
    /// is used, when its region comes through an argument that is a mutable
    /// borrow, which gives an inferred type argument its exact type, or
    /// from an assumption: the call, whose result projects the argument
    /// (`first(&mut words)` for `fn first<I: Source>(_: &mut I) ->
    /// Maybe<I::Item>`), but such a borrow made before.
    fn projected_result(&self, first: u32) -> Option<u32> {
        let last = self.path.len() - 1;
        let end = self.edge(last);
        let call = match self.moved(last) {
            Some(Moved::Value(node)) => node,
            None if end.source == self.block => self.value_of(self.block),
            _ => return None,
        };
        let value = self.rx.rec.as_ref()?.nodes.get(&call)?.value;
        let given = value != NONE
            && matches!(self.rx.rt.kind(value), TyKind::Adt { .. })
            && self.names(value, end.long);
        let id = NodeId::from_index(call);
        let def = self.called(id).filter(|_| given)?;
        if !self.rx.typed.projects_result(def) {
            return None;
        }
        let member = self.rx.typed.traits.trait_of_member(def);
        let ast = &self.rx.k.files[self.file as usize].ast;
        let receiver = match self.kind(call) {
            Kind::Call { callee, .. } => {
                let mut facts = self.facts_at(callee.index());
                if facts.any(|f| matches!(f, Fact::WrittenArgs(_))) {
                    return None;
                }
                // `I::next` states the trait's `Self`.
                let (k, text) = (self.rx.k, &self.rx.k.files[self.file as usize].text);
                if let (Some(tref), Kind::Path { segments, .. }) =
                    (member, self.kind(callee.index()))
                    && let &[.., owner, _] = ast.list(segments)
                    && k.names.get(k.defs[tref.def as usize].name)
                        != &text[self.span(owner).range()]
                {
                    return None;
                }
                None
            }
            Kind::MethodCall(method) => Some(ast.method(method).receiver),
            _ => return None,
        };
        let given = |value: &u32| (self.holders.get(value)).is_some_and(|h| h.0 == id);
        let argument = (0..=last).map(|k| self.value(k)).find(given);
        let types = &self.rx.typed.types;
        let kind = |node: u32| match self.rx.typed.node_types[self.file as usize][node as usize] {
            NONE => TyKind::Tuple(List::EMPTY),
            ty => types.kind(ty),
        };
        match (argument, receiver) {
            (Some(argument), None) if argument == first => {
                let exact = matches!(kind(argument), TyKind::Reference { mutable: true, .. });
                let made = matches!(
                    self.kind(argument),
                    Kind::Unary {
                        op: UnOp::BorrowMut,
                        ..
                    }
                );
                let whole = made || member.is_some();
                let input = (self.rx.typed).declared_part(def, Some(self.holders[&argument].1));
                let open = input.is_some_and(|input| types.has_params(input));
                (exact && open).then_some(if whole { call } else { argument })
            }
            (None, None) => (last == 0).then_some(call),
            (None, Some(receiver)) => {
                let part = matches!(kind(receiver.index()), TyKind::Adt { .. });
                let assumed = (0..last).all(|k| {
                    let edge = self.edge(k);
                    edge.source == self.block && self.moved(k).is_none()
                        || self.innermost(edge.source).is_some()
                });
                (assumed && part).then_some(call)
            }
            _ => None,
        }
    }

    /// The expression that gives block `node` its value.
    fn value_of(&self, mut node: u32) -> u32 {
        while let Kind::Block {
            tail: Some(inner), ..
        }
        | Kind::Group(inner) = self.kind(node)
        {
            node = inner.index();
        }
        node
    }

    /// The `impl` type of a path that no value is on, only what the opaque
    /// type states of its hidden type (`fn f<'i>() -> impl Parser<&'i u8,
    /// Output = &'static u8>`).
    fn past_stated(&self) -> Option<u32> {
        let stated = &self.rx.g.stated;
        if stated.is_empty() {
            return None;
        }
        let valued = |k: usize| {
            let own = self.edge(k).source == self.block;
            !own || matches!(self.moved(k), Some(Moved::Value(_)))
        };
        if (0..self.path.len()).any(valued) {
            return None;
        }
        let within = |k: &u32| {
            let at = stated.partition_point(|s| s.1 <= *k);
            stated.get(at).filter(|s| s.0 <= *k)
        };
        self.path.iter().find_map(within).map(|s| s.2)
    }

    /// The report of a path through an equality of two arguments' items that
    /// the function called requires (`B: Source<Item = A::Item>`): the call
    /// when the path starts at a value made within an argument, outside a
    /// closure, and the call's result projects an item or an argument
    /// before gave the other, else the body block.
    fn past_equation(&self) -> Option<u32> {
        let typed = self.rx.typed;
        let (call, def) = (1..self.path.len()).find_map(|k| {
            let call = *self.callees.get(&self.edge(k).source)?;
            let def = (self.called(call)).filter(|&def| typed.equates_items(def))?;
            Some((call, def))
        })?;
        let start = self.edge(0).source;
        let (mut part, mut at) = (start, None);
        while let Some(&(holder, position)) = self.holders.get(&part) {
            if holder == call {
                at = (part != start).then_some(position);
                break;
            }
            part = holder.index();
        }
        let projects =
            (typed.declared_sig(def)).is_some_and(|(_, result)| typed.types.has_params(result));
        Some(match at.is_some_and(|at| projects || at > 0) {
            true => call.index(),
            false => self.block,
        })
    }

    /// The item path a path ends with: what is expected of the function
    /// reaches a lifetime that a bound of its item, not a written argument,
    /// makes the owner's (`visit::<T>` for `fn visit<'a, T: Tag<'a>>`).
    fn past_item(&self) -> Option<u32> {
        let types = &self.rx.rec.as_ref()?.nodes;
        let last = self.path.len() - 1;
        let meets = |k: usize| {
            let edge = self.edge(k);
            if edge.source == NONE {
                return None;
            }
            let item = self.value_of(edge.source);
            let ty = types.get(&item).map_or(NONE, |facts| facts.value);
            if ty == NONE || !matches!(self.kind(item), Kind::Path { .. }) {
                return None;
            }
            let TyKind::FnItem { def, .. } = self.rx.rt.kind(ty) else {
                return None;
            };
            let own = self.rx.typed.traits.trait_of_member(def).is_none();
            // The bound's own requirement, or one before it.
            let bound = k == last && graph::universal_index(edge.short).is_some();
            let reached = self.names(ty, edge.long) || k == last && self.names(ty, edge.short);
            (own && k > 0 && (k < last || bound) && reached).then_some(item)
        };
        let item = (0..=last).rev().find_map(meets)?;
        let written = (self.facts_at(item)).any(|f| matches!(f, Fact::WrittenArgs(_)));
        (!written && !self.writes_lifetimes(item)).then_some(item)
    }

    /// Whether path `node` gives its item lifetimes itself, as arguments or
    /// by `Self`.
    fn writes_lifetimes(&self, node: u32) -> bool {
        let file = &self.rx.k.files[self.file as usize];
        let Kind::Path { segments, .. } = self.kind(node) else {
            return false;
        };
        let text = |node: u32| &file.text[self.span(node).range()];
        (file.ast.list(segments).iter()).any(|&segment| match self.kind(segment) {
            Kind::Applied { args, .. } => (file.ast.list(args).iter())
                .any(|&arg| text(arg).starts_with('\'') && text(arg) != "'_"),
            _ => text(segment) == "Self",
        })
    }

    /// The report of a path that a `&mut` argument starts or ends and a
    /// bound of its call goes on from, which the argument gave an inferred
    /// type argument exactly: the call when its result is a type parameter
    /// the bound relates, else the argument whose bound is assumed for a
    /// lifetime of the owner (`F: On<Text<'a>>`), else the argument.
    fn past_goal(&self) -> Option<u32> {
        let last = self.path.len() - 1;
        let at = [0, last].into_iter().find(|&k| {
            let value = self.value(k);
            self.holders.contains_key(&value) && self.rx.is_mutable(self.file, value)
        })?;
        let argument = self.value(at);
        let (call, position) = self.holders[&argument];
        let own = |def: &u32| self.rx.typed.traits.trait_of_member(*def).is_none();
        let def = self.called(call).filter(own)?;
        // A callee's bounds are met before its arguments.
        let bound = (0..=last).any(|k| {
            let own = self.edge(k).source == self.block && self.moved(k).is_none();
            own && self.path[k] < self.path[at]
        });
        let (inputs, result) = self.rx.typed.declared_sig(def)?;
        let types = &self.rx.typed.types;
        let open = |ty: TyId| matches!(types.kind(ty), TyKind::Param { .. });
        let input = *types.list(inputs).get(position)?;
        let Kind::Call { args, .. } = self.kind(call.index()) else {
            return None;
        };
        if !bound || !types.has_params(input) {
            return None;
        }
        if open(result) {
            return Some(call.index());
        }
        let ast = &self.rx.k.files[self.file as usize].ast;
        let node_types = &self.rx.typed.node_types[self.file as usize];
        let assumed = (ast.list(args).iter()).find(|&&arg| {
            let ty = node_types[arg as usize];
            arg != argument && ty != NONE && open(ty)
        });
        let fixed = self.edge(last).short == STATIC;
        Some(assumed.copied().filter(|_| !fixed).unwrap_or(argument))
    }

    /// The report of a path that starts at what an input of a value called
    /// needs to be well formed: the argument, or in it the constructor
    /// without values that gives a type with such a need (`c((1, None))`).
    fn past_formal(&self) -> Option<u32> {
        let (first, typed) = (self.edge(0), self.rx.typed);
        let argument = first.source;
        let called = |h: &(NodeId, usize)| self.calls_value(h.0);
        if !first.quiet || !self.holders.get(&argument).is_some_and(called) {
            return None;
        }
        let constructs = |n: u32| {
            let node = NodeId::from_index(n);
            let kind = |def: u32| self.rx.k.defs[def as usize].kind;
            matches!(self.kind(n), Kind::Name | Kind::Path { .. })
                && typed
                    .value_ref(self.file, node)
                    .is_some_and(|def| matches!(kind(def), DefKind::Constructor | DefKind::Variant))
                && crate::regions::node_type(typed, self.file, node).is_some_and(|ty| {
                    matches!(typed.types.kind(ty), TyKind::Adt { .. }) && self.rx.may_require(ty)
                })
        };
        let whole = self.span(argument);
        let within = |s: Span| whole.lo <= s.lo && s.hi <= whole.hi;
        let nodes = 0..self.rx.k.files[self.file as usize].ast.nodes().len() as u32;
        let given = nodes.filter(|&n| within(self.span(n)) && constructs(n));
        given.min_by_key(|&n| self.span(n).lo).or(Some(argument))
    }

    /// The report of a path from a reference held by an argument of a call
    /// (`run(Slices(words), consumer)`) to what a bound of the function
    /// states: the argument alone of its type that the bound is on when the
    /// owner assumes it for a type parameter, else the call; for one on the
    /// argument itself that states no associated type, the argument.
    fn past_projected(&self) -> Option<u32> {
        let (first, last) = (self.edge(0).source, self.path.len() - 1);
        let types = &self.rx.typed.node_types[self.file as usize];
        let kind = |node: u32| match types[node as usize] {
            NONE => None,
            ty => Some(self.rx.typed.types.kind(ty)),
        };
        if last == 0
            || self.path[last] > self.path[0]
            || first == NONE
            || matches!(self.kind(first), Kind::Unary { .. })
            || !matches!(kind(first), Some(TyKind::Reference { .. }))
        {
            return None;
        }
        // Up the values that hold it to the argument.
        let mut argument = first;
        let call = loop {
            argument = match self.holders.get(&argument) {
                Some(&(holder, _)) if self.holds(holder) => holder.index(),
                Some(&(call, _)) => break call,
                None => {
                    let span = self.span(argument);
                    let holds = |node: &u32| {
                        let own = self.span(*node);
                        own != span && own.lo <= span.lo && span.hi <= own.hi
                    };
                    let nodes = (1..last).map(|k| self.edge(k).source);
                    nodes.filter(|&node| node != NONE).find(holds)?
                }
            };
            // It holds the reference as a type argument, not a lifetime.
            if matches!(kind(argument), Some(TyKind::Adt { args, .. }) if args != List::EMPTY) {
                return None;
            }
        };
        let def = self.called(call)?;
        if argument == first || self.rx.typed.traits.trait_of_member(def).is_some() {
            return None;
        }
        let args = match self.kind(call.index()) {
            Kind::Call { args, .. } => args,
            Kind::MethodCall(id) => self.rx.k.files[self.file as usize].ast.method(id).args,
            _ => return None,
        };
        let args = self.rx.k.files[self.file as usize].ast.list(args);
        let method = usize::from(matches!(self.kind(call.index()), Kind::MethodCall(_)));
        let Some(related) = self.rx.typed.relating_input(def) else {
            return Some(argument);
        };
        let assumed = related
            .and_then(|at| args.get(at.checked_sub(method)?))
            .filter(|&&arg| {
                let same = |other: &&u32| types[**other as usize] == types[arg as usize];
                matches!(kind(arg), Some(TyKind::Param { .. }))
                    && args.iter().filter(same).count() == 1
            });
        Some(assumed.copied().unwrap_or(call.index()))
    }

    /// Whether the value requirement `k` moves is an argument, not a
    /// receiver, whose object type has the region in an associated type's
    /// value.
    fn states_item(&self, k: usize) -> bool {
        let Some(rec) =
            (self.rx.rec.as_ref()).filter(|_| self.holders.contains_key(&self.value(k)))
        else {
            return false;
        };
        let rt = &self.rx.rt;
        let mut ty = (rec.nodes.get(&self.value(k))).map_or(NONE, |facts| facts.value);
        while ty != NONE {
            ty = match rt.kind(ty) {
                TyKind::Reference { referent, .. } => referent,
                TyKind::Dynamic { shape, targs, .. } => {
                    let stated = rt.t.dyn_shape(shape).assoc.len();
                    let values = rt.list(targs).iter().rev().take(stated);
                    let region = self.edge(k).long;
                    return values.copied().any(|value| self.names(value, region));
                }
                _ => return false,
            };
        }
        false
    }

    /// The closure that fails for requirement `k` of a path between
    /// lifetimes the owner declares, a `&mut` argument that gives a
    /// closure's input: the closure's when it passes the input on to a
    /// callable value of the other lifetime.
    fn past_input(&self, k: usize) -> Option<u32> {
        let fixed = self.edge(self.path.len() - 1).short == STATIC;
        let argument = self.value(k);
        if fixed
            || !self.holders.contains_key(&argument)
            || !self.rx.is_mutable(self.file, argument)
        {
            return None;
        }
        let passes = |&k: &u32| {
            let source = self.rx.g.edges[k as usize].source;
            let call = self.holders.get(&source).map(|h| h.0);
            let within = self.in_closure(source, Some(argument));
            (within && call.is_some_and(|call| self.calls_value(call))).then_some(source)
        };
        let source = self.path[k + 1..].iter().find_map(passes)?;
        Some(self.outermost(source)?.node)
    }

    /// The report of a path that ends in the body of a closure it entered
    /// from outside, which that body's own check meets: at the value that
    /// flows into what is required, but the call for a method's receiver, a
    /// trait member's argument and a part of a captured place, and the
    /// closure for a borrow of one. Within several closures it is the
    /// innermost, which propagates it.
    fn past_entry(&self, from: usize) -> Option<u32> {
        let last = self.path.len() - 1;
        let end = self.edge(last).source;
        let node = match end == self.block || self.callees.contains_key(&end) {
            true => self.edge(last.checked_sub(1)?).source,
            false => end,
        };
        let closure = self.innermost(node)?;
        let outside = |k: usize| self.innermost(self.edge(k).source).is_none();
        if closure.node == node || from == 0 && !outside(0) {
            return None;
        }
        let entry = (from..=last).find(|&k| !outside(k))?;
        if !self.of_captured(closure.node, self.edge(entry).long) {
            return None;
        }
        if closure.parent != NONE {
            return Some(closure.node);
        }
        if let Some(call) = self.receivers.get(&node) {
            return Some(call.index());
        }
        if let Some(&(call, _)) = self.holders.get(&node) {
            let member = (self.called(call))
                .is_some_and(|def| self.rx.typed.traits.trait_of_member(def).is_some());
            if member || matches!(self.kind(node), Kind::Field { .. }) {
                return Some(call.index());
            }
        }
        Some(match self.kind(node) {
            Kind::Unary {
                op: UnOp::Borrow | UnOp::BorrowMut,
                ..
            } => closure.node,
            _ => node,
        })
    }

    /// Whether the argument the path's requirement `k` moves meets a bound
    /// a member's result comes from.
    fn selected(&self, k: usize) -> bool {
        let call = self.holders.get(&self.value(k)).map(|h| h.0);
        (call.and_then(|call| self.called(call)))
            .is_some_and(|def| self.rx.typed.result_from_bound(def))
    }

    /// The report of a path from a variable of the body by a closure that
    /// captures it by reference: what borrows it there, but the closure for
    /// its result, for what it assigns to another captured place and for
    /// what it stores in a callable bound's input.
    fn past_capture(&self) -> Option<u32> {
        let closure = self.edge(0).source;
        let last = self.path.len() - 1;
        let captures = self.rx.g.is_local(self.edge(0).long)
            && last > 0
            && self.closures.iter().any(|c| c.node == closure);
        if !captures {
            return None;
        }
        let made = |k: usize| {
            let node = self.edge(k).source;
            node != closure && self.in_closure(node, None)
        };
        let own = !self.returned_by(closure, self.edge(1).source) && made(1);
        let inside = own
            && match (1..=last).find(|&k| !made(k)) {
                None => {
                    let end = self.edge(last);
                    let node = NodeId::from_index(end.source);
                    let stored = self.rx.assigns_captured(self.file, closure, end.source);
                    let called = self.meets_callable(closure)
                        && self.rx.captures_from(self.file, closure, node) != Some(true);
                    end.short != STATIC && !stored && !called
                }
                Some(k) => (k..=last).any(|k| {
                    self.edge(k).source == self.block && self.moved(k).is_none() && k < last
                }),
            };
        Some(match inside {
            true => self.value(1),
            false => closure,
        })
    }

    /// Where the path's requirement `k` is reported on its own: at the
    /// argument it moves, else at its source.
    fn site(&self, k: usize) -> u32 {
        let value = self.value(k);
        match self.holders.get(&value) {
            Some((holder, _)) if !matches!(self.kind(holder.index()), Kind::Tuple(_)) => value,
            _ => self.edge(k).source,
        }
    }

    /// Whether `node` is an operand of a call or tuple, or a method's
    /// receiver.
    fn is_operand(&self, node: u32) -> bool {
        self.holders.contains_key(&node) || self.receivers.contains_key(&node)
    }

    /// The report of a path that starts with a lifetime's alias, which a
    /// path's lifetime argument, a constant or a callable value's signature
    /// names: the block of the body it is made in, where the alias equals
    /// the lifetime, but
    ///
    /// - the first callable value that states its result among the arguments
    ///   of a function that gives what it is given, and
    /// - the call of a value itself, unless it is a closure's that gives an
    ///   aggregate, whose lifetimes are related there ([`Step::Binds`]), to
    ///   no call's input, or a parameter's bound or a closure's inline
    ///   constant gives all that body does.
    fn past_alias(&self) -> u32 {
        let block = self.body_block(0);
        let source = match self.moved(0) {
            Some(Moved::Value(node)) => node,
            _ => self.edge(0).source,
        };
        let called = match self.kind(source) {
            Kind::MethodCall(_) => Some(source),
            _ => self.callees.get(&source).map(|call| call.index()),
        };
        if let Some(call) = called {
            let written = (self.facts_at(source)).any(|f| matches!(f, Fact::WrittenArgs(_)));
            return match self.stated_argument(call) {
                Some(_) if written => call,
                Some(argument) => argument,
                None => block,
            };
        }
        let call = match source == self.block {
            true => self.giving_call(),
            false => self.read_from(self.reborrowed(source)),
        };
        let Some(call) = call.filter(|&call| self.calls_value(call)) else {
            return block;
        };
        let typed = self.rx.typed;
        let call = call.index();
        let given = match source == self.block {
            true => call,
            false => source,
        };
        let given = typed.node_types[self.file as usize][given as usize];
        let whole = given == NONE
            || matches!(
                typed.types.kind(given),
                TyKind::Reference { .. } | TyKind::Function { .. }
            );
        let callee = self.called_type(NodeId::from_index(call));
        let own = match callee.map(|ty| typed.types.kind(ty)) {
            Some(TyKind::Param { .. }) => self.returns_call(block, call),
            Some(TyKind::Closure { id, .. }) => {
                !whole && !self.is_argument(call)
                    || self.gives_constant(typed.closures.recs[id as usize].node)
                        && self.returns_call(block, call)
            }
            _ => false,
        };
        if own { block } else { call }
    }

    /// The first call of a value whose result has a region of the path.
    fn giving_call(&self) -> Option<NodeId> {
        let nodes = self.rx.rec.as_ref()?.nodes.entries.iter();
        let calls = nodes.filter(|(node, facts)| {
            facts.value != NONE
                && self.calls_value(NodeId::from_index(*node))
                && (0..self.path.len()).any(|k| self.names(facts.value, self.edge(k).long))
        });
        let first = calls
            .map(|(node, _)| *node)
            .min_by_key(|&n| self.span(n).lo);
        first.map(NodeId::from_index)
    }

    /// The expression whose value `node` reads a part of, or `node`.
    fn read_from(&self, mut node: u32) -> Option<NodeId> {
        if node == NONE {
            return None;
        }
        while let Kind::Field { value, .. } | Kind::Group(value) | Kind::Index { value, .. } =
            self.kind(node)
        {
            node = value.index();
        }
        Some(NodeId::from_index(node))
    }

    /// `node`, or what it is a reborrow of.
    fn reborrowed(&self, node: u32) -> u32 {
        let operand = |node: u32, wanted: fn(UnOp) -> bool| match self.kind(node) {
            Kind::Unary { op, operand } if wanted(op) => Some(operand.index()),
            _ => None,
        };
        if node == NONE {
            return node;
        }
        operand(node, |op| matches!(op, UnOp::Borrow | UnOp::BorrowMut))
            .and_then(|place| operand(place, |op| matches!(op, UnOp::Deref)))
            .unwrap_or(node)
    }

    /// The first argument of `call` that is a callable value whose result
    /// is stated: a closure that writes it, or a value a bound of the
    /// owner's gives it, unless only a field of the result is read.
    fn stated_argument(&self, call: u32) -> Option<u32> {
        let ast = &self.rx.k.files[self.file as usize].ast;
        let args = match self.kind(call) {
            Kind::Call { args, .. } => args,
            Kind::MethodCall(method) => ast.method(method).args,
            _ => return None,
        };
        let typed = self.rx.typed;
        let part = (0..self.path.len()).any(|k| {
            let source = self.edge(k).source;
            source != call && self.place_base(source) == Some(NodeId::from_index(call))
        });
        let states = |&&arg: &&u32| {
            let mut ty = typed.node_types[self.file as usize][arg as usize];
            while ty != NONE
                && let TyKind::Reference { referent, .. } = typed.types.kind(ty)
            {
                ty = referent;
            }
            match (ty != NONE).then(|| typed.types.kind(ty)) {
                Some(TyKind::Param { .. }) => !part && self.meets_callable(arg),
                Some(TyKind::Closure { id, .. }) => {
                    let node = typed.closures.recs[id as usize].node;
                    matches!(self.kind(node), Kind::Closure { ret: Some(_), .. })
                }
                _ => false,
            }
        };
        ast.list(args).iter().find(states).copied()
    }

    /// The body closure expression `closure` is in.
    fn around(&self, closure: u32) -> u32 {
        let own = self.closures.iter().find(|c| c.node == closure);
        let outer = own.and_then(|c| self.closures.get(c.parent as usize));
        match outer.map(|c| self.kind(c.node)) {
            Some(Kind::Closure { body, .. }) => body.index(),
            _ => self.block,
        }
    }

    /// Whether `node`, a call without arguments, is all that body `block`
    /// gives, through plain blocks and a `return`.
    fn returns_call(&self, block: u32, node: u32) -> bool {
        let ast = &self.rx.k.files[self.file as usize].ast;
        self.own_value(block) == node
            && matches!(self.kind(node), Kind::Call { args, .. } if ast.list(args).is_empty())
    }

    /// Whether all that the body of `closure` gives is an inline constant.
    fn gives_constant(&self, closure: u32) -> bool {
        let Kind::Closure { body, .. } = self.kind(closure) else {
            return false;
        };
        let value = self.kind(self.own_value(body.index()));
        matches!(value, Kind::Block { flavor, .. } if flavor == BlockFlavor::Const)
    }

    /// The expression that gives the value of `node` through plain blocks,
    /// parentheses and a `return` alone.
    fn own_value(&self, mut node: u32) -> u32 {
        while let Kind::Group(inner)
        | Kind::Return(Some(inner))
        | Kind::Block {
            tail: Some(inner),
            flavor: BlockFlavor::Plain,
            ..
        } = self.kind(node)
        {
            node = inner.index();
        }
        node
    }

    /// The report of a path that starts in the bodies within `closure`:
    /// the closure, or what [`Self::past_returned`] and
    /// [`Self::past_result`] give for a value it returns, unless it gives
    /// an open parameter the type it leaves by, which is what it stores in
    /// its input when no argument decided that.
    fn past_closure(&self, closure: u32) -> u32 {
        let last = self.path.len() - 1;
        if self.gives_constant(closure) {
            let block = self.around(closure);
            let value = self.own_value(block);
            if self.returns_call(block, value) && self.calls_closure(value, closure) {
                return block;
            }
        }
        let inside = |k: usize| self.in_closure(self.edge(k).source, None);
        // (A path expression's lifetime arguments are tied at the block.)
        let first = (0..last).find(|&k| self.edge(k).source != self.block);
        let first = first.filter(|&k| inside(k));
        let left = first.and_then(|first| (first + 1..=last).find(|&k| !inside(k)));
        let (Some(first), Some(left)) = (first, left) else {
            return closure;
        };
        if let Some(call) = self.given_by(left, closure) {
            return call;
        }
        if let Some(k) = (first..left).find(|&k| self.stores_captured(k)) {
            if let Some(at) = self.past_entry(k + 1) {
                return at;
            }
            let at = self.past_renames();
            return match self.innermost(at) {
                Some(within) => within.node,
                None => at,
            };
        }
        if left == last && !self.is_called(left, closure) {
            return closure;
        }
        let stored = self.edge(left - 1);
        if (self.innermost(stored.source)).is_some_and(|c| c.node != closure) {
            return self.past_returned(left, closure);
        }
        if self.returned_by(closure, self.edge(first).source) {
            return self.past_result(first, left, closure);
        }
        let decided = |k: usize| self.opening(self.value(k)).is_some();
        let decides = stored.source == closure
            && self.reversed(stored)
            && self.equates(self.edge(left))
            && !(left..=last).any(decided);
        match decides {
            true => self.past_equal(left, closure, None),
            false => closure,
        }
    }

    /// Whether the path's requirement `k`, of a closure's body, is met by a
    /// region of a variable the closure captures.
    fn stores_captured(&self, k: usize) -> bool {
        let edge = self.edge(k);
        let closure = self.innermost(edge.source);
        closure.is_some_and(|c| c.node != edge.source && self.of_captured(c.node, edge.short))
    }

    /// Whether region `rg` is one of a variable that `closure` captures.
    fn of_captured(&self, closure: u32, rg: Rg) -> bool {
        let closures = &self.rx.typed.closures;
        let id = closures.of_node.get(&node_key(self.file, closure));
        let (Some(&id), Some(rec)) = (id, self.rx.rec.as_ref()) else {
            return false;
        };
        let mut types = (closures.recs[id as usize].captures.iter())
            .filter_map(|c| rec.locals.iter().rfind(|local| local.0 == c.root));
        types.any(|&(_, ty)| self.names(ty, rg))
    }

    /// Whether an argument of `call` is closure `id`, or a reference to it.
    fn takes_closure(&self, call: u32, id: u32) -> bool {
        let ast = &self.rx.k.files[self.file as usize].ast;
        let args = match self.kind(call) {
            Kind::Call { args, .. } => args,
            Kind::MethodCall(method) => ast.method(method).args,
            _ => return false,
        };
        ast.list(args).iter().any(|arg| {
            let value = self.rx.rec.as_ref().and_then(|rec| rec.nodes.get(arg));
            let mut ty = value.map_or(NONE, |facts| facts.value);
            while ty != NONE {
                ty = match self.rx.rt.kind(ty) {
                    TyKind::Reference { referent, .. } => referent,
                    TyKind::Closure { id: own, .. } => return own == id,
                    _ => return false,
                };
            }
            false
        })
    }

    /// Whether type `ty` has region `rg`.
    fn names(&self, ty: RTy, rg: Rg) -> bool {
        let mut named = false;
        let mut meet = |r, _| named |= rty::rg(r) == Some(rg);
        self.rx.rt.visit(ty, 0, &mut meet);
        named
    }

    /// The call around or after `closure` whose result first holds what
    /// leaves it by the path's requirement `left`, when that is another item's than one the
    /// closure is an argument of.
    fn given_by(&self, left: usize, closure: u32) -> Option<u32> {
        let nodes = &self.rx.rec.as_ref()?.nodes;
        let made = self.span(closure).lo;
        let calls = |node: &u32| {
            matches!(self.kind(*node), Kind::Call { .. } | Kind::MethodCall(_))
                && self.span(*node).hi > made
                && self.innermost(*node).is_none()
        };
        let mut calls: Vec<(Span, u32, RTy)> = (nodes.entries.iter())
            .filter(|(node, facts)| facts.value != NONE && calls(node))
            .map(|(node, facts)| (self.span(*node), *node, facts.value))
            .collect();
        calls.sort_unstable_by_key(|&(span, node, _)| (span.hi, std::cmp::Reverse(span.lo), node));
        let last = self.path.len() - 1;
        let call = (left..=last).find_map(|k| {
            let region = self.edge(k).long;
            calls
                .iter()
                .find(|&&(_, _, ty)| self.names(ty, region))
                .map(|c| c.1)
        })?;
        let given = self
            .rx
            .typed
            .closures
            .of_node
            .get(&node_key(self.file, closure));
        let given = given.is_some_and(|&id| self.takes_closure(call, id));
        (!given && self.called(NodeId::from_index(call)).is_some()).then_some(call)
    }

    /// The report of a path that leaves `closure` through a closure it
    /// returns, whose signature decides parameters of the call `closure`
    /// is an argument of: that call, or for a method of an impl with
    /// generics, which its selection relates, the body block.
    fn past_returned(&self, left: usize, closure: u32) -> u32 {
        let call = match self.passed(closure) {
            Some(given) if given == closure => self.holders[&closure].0,
            Some(_) => return closure,
            None => return self.past_equal(left, closure, None),
        };
        let method = match self.kind(call.index()) {
            Kind::MethodCall(_) => self.called(call),
            _ => None,
        };
        match method.is_some_and(|def| self.in_generic_impl(def)) {
            true => self.block,
            false => call.index(),
        }
    }

    /// The report of a path from the result of `closure` (requirement
    /// `first`), which leaves it by requirement `left`. A trait goal takes the signature as the
    /// argument gives it, so that argument is blamed, as is a named closure
    /// a callable bound's input meets. An expected type has reached an open
    /// result before the body is checked, so a borrowed capture fails where
    /// the body gives it; without one the result names its region. A closure
    /// called with inputs has its own call for that.
    fn past_result(&self, first: usize, left: usize, closure: u32) -> u32 {
        let Some(passed) = self.passed(closure) else {
            let open = self.closure(closure).is_some_and(|c| c.open_result);
            return match open && self.is_called(left, closure) {
                true => self.past_equal(left, closure, None),
                false => closure,
            };
        };
        if self.edge(left).source == self.block && self.moved(left).is_none() {
            return passed;
        }
        let ast = &self.rx.k.files[self.file as usize].ast;
        let Kind::Closure {
            is_move,
            params,
            ret,
            ..
        } = self.kind(closure)
        else {
            return closure;
        };
        if passed != closure {
            return match ast.list(params).is_empty() {
                true => closure,
                false => passed,
            };
        }
        let (first, last) = (self.edge(first).source, self.path.len() - 1);
        let (place, borrowed) = match self.kind(first) {
            Kind::Unary {
                op: UnOp::Borrow,
                operand,
            } => (operand, true),
            _ => (NodeId::from_index(first), false),
        };
        let call = self.holders[&closure].0;
        let variable = self.rx.captures_from(self.file, closure, place);
        if ret.is_some() || variable == Some(false) || !self.gives_open(call) {
            return closure;
        }
        // Several closures' results meet at theirs.
        let others = |n: &u32| *n != closure && self.closure_type(*n);
        let joined = match self.kind(call.index()) {
            Kind::Call { args, .. } => ast.list(args),
            Kind::MethodCall(id) => ast.list(ast.method(id).args),
            _ => &[],
        };
        if !self.closure(closure).is_some_and(|c| c.stated_result) {
            return match joined.iter().any(others) {
                true => closure,
                false => self.past_equal(left, first, None),
            };
        }
        if is_move || variable.is_none() {
            return closure;
        }
        if !self.rx.is_captured(self.file, closure, place) {
            return first;
        }
        let whole = borrowed || !self.holders.contains_key(&first);
        match whole && (borrowed || self.edge(last).short != STATIC) {
            true => closure,
            false => first,
        }
    }

    /// The record of closure expression `closure`.
    fn closure(&self, closure: u32) -> Option<&'a ClosureRec> {
        let closures = &self.rx.typed.closures;
        let id = *closures.of_node.get(&node_key(self.file, closure))?;
        Some(&closures.recs[id as usize])
    }

    /// Whether requirement `k` is of a call by name of `closure`, or of a
    /// field of its result, that decides a type: it has arguments, or the
    /// result holds a number of no written type.
    fn is_called(&self, k: usize, closure: u32) -> bool {
        let ast = &self.rx.k.files[self.file as usize].ast;
        let base = self.place_base(self.edge(k).source);
        let Some(Kind::Call { args, .. }) = base.map(|n| self.kind(n.index())) else {
            return false;
        };
        !ast.list(args).is_empty()
            || matches!(self.kind(closure), Kind::Closure { body, .. }
                if self.holds_open(self.own_value(body.index())))
    }

    /// Whether tuple `node`, or one in it, has an element that is a number
    /// of no written type.
    fn holds_open(&self, node: u32) -> bool {
        let ast = &self.rx.k.files[self.file as usize].ast;
        let Kind::Tuple(items) = self.kind(node) else {
            return false;
        };
        let mut open = ast.list(items).to_vec();
        while let Some(item) = open.pop() {
            match self.kind(item) {
                Kind::Group(inner) => open.push(inner.index()),
                Kind::Tuple(items) => open.extend(ast.list(items)),
                Kind::Literal(id) => match *ast.literal(id) {
                    LitValue::Int(IntLit { ty: None, .. }) | LitValue::Float { ty: None, .. } => {
                        return true;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        false
    }

    /// Whether the value of `node` is a function pointer or a closure whose
    /// captures hold a borrow.
    fn gives_signature(&self, node: u32) -> bool {
        let typed = self.rx.typed;
        let ty = typed.node_types[self.file as usize][node as usize];
        match (ty != NONE).then(|| typed.types.kind(ty)) {
            Some(TyKind::Function { .. }) => true,
            Some(TyKind::Closure { id, .. }) => {
                let captures = &typed.closures.recs[id as usize].captures;
                (captures.iter())
                    .any(|c| c.mode != CaptureMode::ByValue || typed.types.has_regions(c.ty))
            }
            _ => false,
        }
    }

    /// Whether the value of `node` is a closure.
    fn closure_type(&self, node: u32) -> bool {
        let ty = self.rx.typed.node_types[self.file as usize][node as usize];
        ty != NONE && matches!(self.rx.typed.types.kind(ty), TyKind::Closure { .. })
    }

    /// Whether the result the function called at `call` declares names a
    /// type parameter.
    fn gives_open(&self, call: NodeId) -> bool {
        let typed = self.rx.typed;
        (self.called(call).and_then(|def| typed.declared_sig(def)))
            .is_some_and(|(_, result)| typed.types.has_params(result))
    }

    /// Whether argument `closure` is one a callable bound of the function
    /// called is on.
    fn meets_callable(&self, closure: u32) -> bool {
        self.callable_sig(closure).is_some()
    }

    /// The signature of the callable bound of the function called that
    /// argument `closure` is for.
    fn callable_sig(&self, closure: u32) -> Option<TyId> {
        let &(call, at) = self.holders.get(&closure)?;
        let def = self.called(call)?;
        let at = at + usize::from(matches!(self.kind(call.index()), Kind::MethodCall(_)));
        let typed = self.rx.typed;
        let input = typed.declared_part(def, Some(at))?;
        let mut bounds = typed.fn_callables.get(&def)?.iter();
        bounds.find(|c| c.subject == input).map(|c| c.sig)
    }

    /// The argument that is `closure`, or the value of that type.
    fn passed(&self, closure: u32) -> Option<u32> {
        if self.is_argument(closure) {
            return Some(closure);
        }
        let types = &self.rx.typed.node_types[self.file as usize];
        let own = types[closure as usize];
        let given = |n: &u32| types[*n as usize] == own && self.is_argument(*n);
        self.holders.keys().copied().filter(given).min()
    }

    /// Whether `node` is an argument of a call.
    fn is_argument(&self, node: u32) -> bool {
        (self.holders.get(&node)).is_some_and(|h| !matches!(self.kind(h.0.index()), Kind::Tuple(_)))
    }

    /// Whether `node` is the value of the body of `closure`, or a part of
    /// it that a tuple or constructor holds.
    fn returned_by(&self, closure: u32, mut node: u32) -> bool {
        let Kind::Closure { body, .. } = self.kind(closure) else {
            return false;
        };
        loop {
            if self.rx.gives_value(self.file, body, node) {
                return true;
            }
            match self.holders.get(&node) {
                Some(&(holder, _)) if self.holds(holder) => node = holder.index(),
                _ => return false,
            }
        }
    }

    /// Whether `node` calls the closure expression `closure`.
    fn calls_closure(&self, node: u32, closure: u32) -> bool {
        let callee = self.called_type(NodeId::from_index(node));
        let types = &self.rx.typed.types;
        matches!(callee.map(|ty| types.kind(ty)), Some(TyKind::Closure { id, .. })
            if self.rx.typed.closures.recs[id as usize].node == closure)
    }

    /// Whether `node` is a call of a value, not of an item.
    fn calls_value(&self, node: NodeId) -> bool {
        matches!(self.kind(node.index()), Kind::Call { .. }) && self.called(node).is_none()
    }

    /// Whether `node` is a tuple or a call of a constructor.
    fn holds(&self, node: NodeId) -> bool {
        let constructs = |def| {
            let kind = self.rx.k.defs[def as usize].kind;
            matches!(kind, DefKind::Constructor | DefKind::Variant)
        };
        matches!(self.kind(node.index()), Kind::Tuple(_))
            || self.called(node).is_some_and(constructs)
    }

    /// Whether method `def` is an inherent impl's that declares generics.
    fn in_generic_impl(&self, def: u32) -> bool {
        let (k, scope) = (self.rx.k, self.rx.k.defs[def as usize].scope);
        let own = scope != NONE && k.scopes[scope as usize].kind == ScopeKind::Impl;
        own && self.rx.typed.traits.trait_of_member(def).is_none()
            && (k.defs.iter())
                .any(|d| d.scope == scope && matches!(d.kind, DefKind::Generic | DefKind::Lifetime))
    }

    /// The report from requirement `from` of the path on, once `argument`
    /// (or a closure) has given the region to a parameter: `first` when
    /// nothing after makes one.
    fn past_equal(&self, from: usize, first: u32, argument: Option<u32>) -> u32 {
        let (typed, last) = (self.rx.typed, self.path.len() - 1);
        let fixed = self.edge(last).short == STATIC;
        let call = argument.and_then(|a| self.holders.get(&a)).map(|h| h.0);
        let member = call.and_then(|c| self.called(c));
        let member = member.filter(|&def| typed.traits.trait_of_member(def).is_some());
        let selected = member.is_some_and(|def| typed.gives_trait_input(def));
        let mut through = false;
        for k in from..=last {
            let e = self.edge(k);
            if e.source == self.block && self.moved(k).is_none() {
                match (member, call) {
                    (Some(_), _) if fixed => return self.block,
                    (None, Some(call)) if fixed && k < last => return call.index(),
                    _ if k == last => return self.block,
                    _ => continue,
                }
            }
            if k < last && self.in_closure(e.source, argument) {
                through = true;
                continue;
            }
            // The expected type reaches the selection through a result
            // that is a parameter of the trait.
            if selected && !through && call == self.place_base(e.source) {
                match k == last {
                    true => return self.block,
                    false => continue,
                }
            }
            match self.step(k) {
                Step::Renames if k < last => {}
                Step::Binds | Step::Moves => return self.body_block(k),
                Step::Element(tuple) => return tuple,
                _ if k < last && self.equates(e) => {}
                // Another call's argument within a closure: the closure's
                // input is the argument's, but between lifetimes the owner
                // declares the closure's own check fails.
                _ if self.in_closure(e.source, argument) && self.is_operand(e.source) => {
                    let within = self.outermost(e.source).filter(|_| !fixed);
                    return within.map_or(first, |closure| closure.node);
                }
                _ => return e.source,
            }
        }
        first
    }

    /// Whether requirement `edge` is an equality: a selection's at the
    /// body block, or one also made in reverse.
    fn equates(&self, edge: Edge) -> bool {
        edge.source == self.block || self.reversed(edge)
    }

    fn reversed(&self, edge: Edge) -> bool {
        let key = (edge.short, edge.long, edge.source);
        self.made.contains_key(&key)
    }

    /// Whether requirement source `node` is a closure expression, or in
    /// one's body, that does not hold `argument`: the innermost one, as
    /// those around it hold what it holds.
    fn in_closure(&self, node: u32, argument: Option<u32>) -> bool {
        self.innermost(node)
            .is_some_and(|c| !argument.is_some_and(|a| c.holds(self.span(a))))
    }

    /// The innermost closure expression `node` is, or is in.
    fn innermost(&self, node: u32) -> Option<&Around> {
        if node == NONE || self.closures.is_empty() {
            return None;
        }
        let own = self.span(node);
        let mut at = self.closures.partition_point(|c| c.span.lo <= own.lo) as u32;
        at = at.wrapping_sub(1);
        while let Some(c) = self.closures.get(at as usize) {
            if c.holds(own) {
                return Some(c);
            }
            at = c.parent;
        }
        None
    }

    /// The outermost closure expression `node` is in.
    fn outermost(&self, node: u32) -> Option<&Around> {
        let mut closure = self.innermost(node)?;
        while let Some(around) = self.closures.get(closure.parent as usize) {
            closure = around;
        }
        Some(closure)
    }

    fn span(&self, node: u32) -> Span {
        let ast = &self.rx.k.files[self.file as usize].ast;
        ast.node(NodeId::from_index(node)).span
    }

    /// What argument `node` gave the open parameter it decided
    /// ([`crate::types::Typed::openings`]).
    fn opening(&self, node: u32) -> Option<Opening> {
        self.openings.get(&node).copied()
    }

    /// The expression `node` projects a field of.
    fn place_base(&self, mut node: u32) -> Option<NodeId> {
        if node == NONE {
            return None;
        }
        while let Kind::Field { value, .. } | Kind::Group(value) = self.kind(node) {
            node = value.index();
        }
        Some(NodeId::from_index(node))
    }

    /// For an argument `node` by mutable reference of a trait member's
    /// input, whether the receiver's implementation leaves that open
    /// ([`crate::types::Typed::header_open`]).
    fn follows_header(&self, node: u32) -> Option<bool> {
        let &(call, at) = self.holders.get(&node)?;
        let method = matches!(self.kind(call.index()), Kind::MethodCall(_));
        let callee = self.called_type(call)?;
        self.rx.typed.header_open(callee, at + usize::from(method))
    }

    /// What the path's requirement `k` moves, when that is recorded.
    fn moved(&self, k: usize) -> Option<Moved> {
        let (moves, index) = (&self.rx.g.moves, self.path[k]);
        let at = moves.partition_point(|m| m.1 <= index);
        moves.get(at).filter(|m| m.0 <= index).map(|m| m.2)
    }

    /// The node whose value the path's requirement `k` relates.
    fn value(&self, k: usize) -> u32 {
        match self.moved(k) {
            Some(Moved::Value(node)) => node,
            _ => self.edge(k).source,
        }
    }

    fn step(&self, k: usize) -> Step {
        let mut source = self.edge(k).source;
        match self.moved(k) {
            Some(Moved::Types) => return Step::Renames,
            Some(Moved::Lifetimes) => return Step::Binds,
            Some(Moved::Value(node)) => source = node,
            None => {}
        }
        if source == NONE {
            return Step::Meets;
        }
        match self.follows_header(source) {
            Some(true) => return Step::Renames,
            Some(false) => return Step::Decides,
            None => {}
        }
        match self.opening(source) {
            Some(Opening::Aggregate) => return Step::Moves,
            Some(Opening::Reference) if self.bounded(source) => return Step::Decides,
            Some(_) => return Step::Renames,
            None => {}
        }
        let free = (self.facts_at(source)).any(|f| matches!(f, Fact::FreeElement));
        match (free, self.holders.get(&source)) {
            // A matched tuple's elements are bound in place.
            (true, Some((tuple, _))) if self.matched.contains_key(&tuple.index()) => Step::Renames,
            (true, Some((tuple, _))) => Step::Element(tuple.index()),
            _ => Step::Meets,
        }
    }

    fn facts_at(&self, node: u32) -> impl Iterator<Item = Fact> + '_ {
        let key = node_key(self.file, node);
        let facts = &self.rx.typed.facts;
        let from = facts.partition_point(|f| f.0 < key);
        let own = facts[from..].iter().take_while(move |f| f.0 == key);
        own.map(|f| f.1)
    }

    /// The function item called at `call`.
    fn called(&self, call: NodeId) -> Option<u32> {
        match self.rx.typed.types.kind(self.called_type(call)?) {
            TyKind::FnItem { def, .. } => Some(def),
            _ => None,
        }
    }

    /// The callee's type at `call`.
    fn called_type(&self, call: NodeId) -> Option<TyId> {
        let callee = match self.kind(call.index()) {
            Kind::Call { callee, .. } => {
                self.rx.typed.node_types[self.file as usize][callee.index() as usize]
            }
            Kind::MethodCall(_) => self.facts_at(call.index()).find_map(|f| match f {
                Fact::Method { callee, .. } => Some(callee),
                _ => None,
            })?,
            _ => return None,
        };
        (callee != NONE).then_some(callee)
    }

    /// Whether a bound of the function called decides the parameter that
    /// argument `node` meets, there or through the constructors it is an
    /// operand of (`next(Wrap(x))` for `fn next<I: Source>(_: Wrap<I>)`,
    /// not `fn next<S: Source>(_: S)`, which takes what they made); a call
    /// of a value has no parameter to decide.
    fn bounded(&self, argument: u32) -> bool {
        let mut node = argument;
        while let Some(&(call, at)) = self.holders.get(&node) {
            let kind = self.kind(call.index());
            let Some(def) = self.called(call) else {
                return !matches!(kind, Kind::Tuple(_));
            };
            let at = at + usize::from(matches!(kind, Kind::MethodCall(_)));
            if self.rx.typed.bounded_input(def, at) {
                return node == argument || !self.rx.typed.takes_whole(def, at);
            }
            let constructs = matches!(
                self.rx.k.defs[def as usize].kind,
                DefKind::Constructor | DefKind::Variant
            );
            if !constructs {
                return false;
            }
            node = call.index();
        }
        false
    }

    /// The block of the innermost body the path's requirement `k` was
    /// made in: a closure's own, or that of the body checked.
    fn body_block(&self, k: usize) -> u32 {
        let index = self.path[k];
        let within = |b: &&BodyMark| b.edges.0 <= index && index < b.edges.1;
        let Some(body) = self.rx.g.bodies.iter().find(within) else {
            return self.block;
        };
        match self.kind(body.node) {
            Kind::Closure { body, .. } => body.index(),
            _ => body.node,
        }
    }
}

impl Walk<'_, '_> {
    /// Relates a value of type `own` to its binding's type `fresh`, where
    /// it moves at `at` ([`Walk::moved_at`]). An aggregate's type
    /// arguments are the binding's as they are; its own lifetimes meet
    /// the binding's at the body block.
    pub(super) fn relate_binding(&mut self, own: RTy, fresh: RTy, at: NodeId) {
        let from = self.rx.g.edges.len();
        self.rx.relate(own, fresh, Variance::Co, at.index());
        if let TyKind::Adt { args, .. } = self.rx.rt.kind(own) {
            let what = match args == List::EMPTY {
                true => Moved::Types,
                false => Moved::Lifetimes,
            };
            self.rx.g.moves_from(from, what);
        }
    }

    /// Records that the requirements from edge `from` on move the value
    /// of `node`, when they are made at another node `at`.
    pub(super) fn moves_from(&mut self, from: usize, node: NodeId, at: NodeId) {
        if at != node {
            self.rx.g.moves_from(from, Moved::Value(node.index()));
        }
    }
}
