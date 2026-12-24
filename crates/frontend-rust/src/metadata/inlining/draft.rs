//! A body while calls are expanded in it: its blocks apart from each other,
//! its arenas growing, its numbers with gaps. [`Draft::finish`] numbers what
//! is left in the order of its evaluation.

use super::Body;
use crate::bodies::{
    Block, Bodies, BodyKind, Local, Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind,
    Template, Term, Value, ViewBind,
};
use crate::names::{FxMap, NONE};
use crate::types::Scalar;

/// The arenas a body is read from.
pub struct Source<'a> {
    file: u32,
    locals: &'a [Local],
    values: &'a [Value],
    stmts: &'a [Stmt],
    /// The first statement's index in the blocks' numbering.
    first_stmt: u32,
    blocks: &'a [Block],
    projections: &'a [Projection],
    scalars: &'a [Scalar],
    args: &'a [u32],
    view_binds: &'a [ViewBind],
}

impl<'a> Source<'a> {
    pub fn own(b: &'a Bodies, at: usize) -> Source<'a> {
        let [locals, values, stmts, blocks, projections] = b.ranges(at);
        debug_assert!(matches!(b.bodies[at].kind, BodyKind::Function { .. }));
        Source {
            file: b.bodies[at].source.0,
            locals: &b.locals[locals],
            values: &b.values[values],
            first_stmt: stmts.start as u32,
            stmts: &b.stmts[stmts],
            blocks: &b.blocks[blocks],
            projections: &b.projections[projections],
            scalars: &b.scalars,
            args: &b.args,
            view_binds: &b.view_binds,
        }
    }

    pub fn imported(t: &'a Template, file: u32) -> Source<'a> {
        Source {
            file,
            locals: &t.locals,
            values: &t.values,
            first_stmt: 0,
            stmts: &t.stmts,
            blocks: &t.blocks,
            projections: &t.projections,
            scalars: &t.scalars,
            args: &t.args,
            view_binds: &t.view_binds,
        }
    }
}

/// A block and its statements.
pub struct Part {
    pub stmts: Vec<Stmt>,
    pub term: Term,
    pub source: u32,
    /// Whether it is a callee's, whose calls are expanded.
    pub spliced: bool,
}

#[derive(Default)]
pub struct Draft {
    pub locals: Vec<Local>,
    pub values: Vec<Value>,
    /// Per value, the one it is, itself or the argument or result it
    /// stands for.
    pub same: Vec<u32>,
    pub scalars: Vec<Scalar>,
    pub args: Vec<u32>,
    pub blocks: Vec<Part>,
    pub projections: Vec<Projection>,
    pub view_binds: Vec<ViewBind>,
    pub nodes: Vec<(u32, u32)>,
    pub texts: Vec<(u32, u32)>,
}

/// `rvalue` with its operands and places renamed. Its scalar, argument list
/// and text stay.
pub fn renamed(
    rvalue: Rvalue,
    value: &mut impl FnMut(u32) -> u32,
    place: &mut impl FnMut(Place) -> Place,
) -> Rvalue {
    match rvalue {
        Rvalue::Read(p) => Rvalue::Read(place(p)),
        Rvalue::Borrow(p) => Rvalue::Borrow(place(p)),
        Rvalue::Reify(v) => Rvalue::Reify(value(v)),
        Rvalue::Constrain(v) => Rvalue::Constrain(value(v)),
        Rvalue::Unary {
            negate,
            literal,
            operand,
        } => Rvalue::Unary {
            negate,
            literal,
            operand: value(operand),
        },
        Rvalue::Binary { op, left, right } => Rvalue::Binary {
            op,
            left: value(left),
            right: value(right),
        },
        Rvalue::Cast { kind, value: v } => Rvalue::Cast {
            kind,
            value: value(v),
        },
        Rvalue::Repeat(v) => Rvalue::Repeat(value(v)),
        Rvalue::IsVariant { variant, place: p } => Rvalue::IsVariant {
            variant,
            place: place(p),
        },
        Rvalue::TextEq { place: p, text } => Rvalue::TextEq {
            place: place(p),
            text,
        },
        Rvalue::Len(p) => Rvalue::Len(place(p)),
        Rvalue::Validate(p) => Rvalue::Validate(place(p)),
        Rvalue::Call {
            signature,
            callee,
            args,
        } => Rvalue::Call {
            signature,
            callee: value(callee),
            args,
        },
        Rvalue::Unit
        | Rvalue::Scalar(_)
        | Rvalue::Function(_)
        | Rvalue::Constant(_)
        | Rvalue::Assoc { .. }
        | Rvalue::Asm(_)
        | Rvalue::Aggregate { .. }
        | Rvalue::Text(_)
        | Rvalue::Resumed => rvalue,
    }
}

/// `kind` with its operands renamed.
pub fn renamed_kind(kind: ProjKind, value: &mut impl FnMut(u32) -> u32) -> ProjKind {
    match kind {
        ProjKind::Index(v) => ProjKind::Index(value(v)),
        ProjKind::Range { start, end } => ProjKind::Range {
            start: value(start),
            end: match end {
                NONE => NONE,
                end => value(end),
            },
        },
        kind => kind,
    }
}

/// The argument list `rvalue` has, by its index.
pub fn list_of(rvalue: Rvalue) -> Option<u32> {
    match rvalue {
        Rvalue::Aggregate { args, .. } | Rvalue::Call { args, .. } => Some(args),
        _ => None,
    }
}

/// `rvalue` with argument list `args`.
pub fn with_list(rvalue: Rvalue, args: u32) -> Rvalue {
    match rvalue {
        Rvalue::Aggregate { variant, .. } => Rvalue::Aggregate { variant, args },
        Rvalue::Call {
            signature, callee, ..
        } => Rvalue::Call {
            signature,
            callee,
            args,
        },
        rvalue => rvalue,
    }
}

/// The blocks `term` goes to: those execution takes, then those an unwind
/// does.
fn targets(term: &mut Term) -> ([Option<&mut u32>; 2], [Option<&mut u32>; 2]) {
    match term {
        Term::Jump(to) => ([Some(to), None], [None, None]),
        Term::Branch { then, els, .. } => ([Some(then), Some(els)], [None, None]),
        Term::FalseEdge { real, imaginary } => ([Some(real), Some(imaginary)], [None, None]),
        Term::Unwind {
            next,
            cleanup,
            resume,
        }
        | Term::Cleanup {
            next,
            cleanup,
            resume,
        } => ([Some(next), None], [Some(cleanup), Some(resume)]),
        Term::Suspend { next, cancel, .. } => ([Some(next), Some(cancel)], [None, None]),
        Term::Open | Term::Return(_) | Term::Unreachable | Term::Resume | Term::Cancelled => {
            ([None, None], [None, None])
        }
    }
}

impl Draft {
    /// The body of `source`, or `None` for one that suspends, which is
    /// published as it is.
    pub fn load(source: &Source<'_>) -> Option<Draft> {
        let suspends =
            |b: &Block| matches!(b.term, Term::Open | Term::Suspend { .. } | Term::Cancelled);
        if source.blocks.iter().any(suspends) {
            return None;
        }
        let mut d = Draft {
            locals: source.locals.to_vec(),
            same: (0..source.values.len() as u32).collect(),
            projections: source.projections.to_vec(),
            ..Draft::default()
        };
        for value in source.values {
            let rvalue = match value.rvalue {
                Rvalue::Resumed => return None,
                Rvalue::Scalar(at) => {
                    d.scalars.push(source.scalars[at as usize]);
                    Rvalue::Scalar(d.scalars.len() as u32 - 1)
                }
                Rvalue::Text(literal) => {
                    d.texts.push((source.file, literal));
                    Rvalue::Text(d.texts.len() as u32 - 1)
                }
                rvalue => match list_of(rvalue) {
                    Some(at) => {
                        let at = at as usize;
                        let count = source.args[at] as usize;
                        let list = d.args.len() as u32;
                        d.args.extend_from_slice(&source.args[at..=at + count]);
                        with_list(rvalue, list)
                    }
                    None => rvalue,
                },
            };
            d.values.push(Value { rvalue, ..*value });
        }
        let mut known = FxMap::default();
        let mut number = |nodes: &mut Vec<(u32, u32)>, node: u32| match node {
            NONE => NONE,
            _ => *known.entry(node).or_insert_with(|| {
                nodes.push((source.file, node));
                nodes.len() as u32
            }),
        };
        for block in source.blocks {
            let (first, end) = (
                (block.first - source.first_stmt) as usize,
                (block.end - source.first_stmt) as usize,
            );
            let mut stmts = Vec::with_capacity(end - first);
            for &Stmt { kind, source: node } in &source.stmts[first..end] {
                let at = number(&mut d.nodes, node);
                let kind = match kind {
                    // Each local's storage ends by itself, in its order.
                    StmtKind::EndStorage { first, last } => {
                        let mut l = last;
                        while l != NONE {
                            let kind = StmtKind::Dead(l);
                            stmts.push(Stmt { kind, source: at });
                            l = match l == first {
                                true => NONE,
                                false => d.locals[l as usize].parent,
                            };
                        }
                        continue;
                    }
                    // Neither does anything at run time.
                    StmtKind::Mention(_) | StmtKind::FakeRead(_) => continue,
                    StmtKind::BindView(at) => StmtKind::BindView(d.view(source, at)),
                    StmtKind::GuardSuccess { first, end } => {
                        let at = d.view_binds.len() as u32;
                        (first..end).for_each(|view| {
                            d.view(source, view);
                        });
                        StmtKind::GuardSuccess {
                            first: at,
                            end: at + (end - first),
                        }
                    }
                    kind => kind,
                };
                stmts.push(Stmt { kind, source: at });
            }
            let node = number(&mut d.nodes, block.source);
            d.blocks.push(Part {
                stmts,
                term: block.term,
                source: node,
                spliced: false,
            });
        }
        Some(d)
    }

    fn view(&mut self, source: &Source<'_>, at: u32) -> u32 {
        self.view_binds.push(source.view_binds[at as usize]);
        self.view_binds.len() as u32 - 1
    }

    /// The value `v` is.
    pub fn is(&self, mut v: u32) -> u32 {
        while self.same[v as usize] != v {
            v = self.same[v as usize];
        }
        v
    }

    /// The first call of a function from statement `from` of block `block`,
    /// and its value.
    pub fn next_call(&self, block: usize, from: usize) -> Option<(usize, u32)> {
        let part = &self.blocks[block];
        if part.spliced {
            return None;
        }
        let stmts = part.stmts.iter().enumerate().skip(from);
        stmts.into_iter().find_map(|(at, s)| match s.kind {
            StmtKind::Value(v) if matches!(self.values[v as usize].rvalue, Rvalue::Call { .. }) => {
                Some((at, v))
            }
            _ => None,
        })
    }

    /// Joins the blocks that execution passes one after the other, and
    /// drops the destructions of locals whose values have been moved.
    pub fn simplify(&mut self) {
        loop {
            self.straighten();
            if !self.drop_moved() {
                return;
            }
        }
    }

    fn straighten(&mut self) {
        for part in &mut self.blocks {
            let destroys = |s: &Stmt| matches!(s.kind, StmtKind::Drop { .. });
            part.term = match part.term {
                // Nothing before the point unwinds.
                Term::Cleanup { next, .. } if !part.stmts.iter().any(destroys) => Term::Jump(next),
                Term::FalseEdge { real, .. } => Term::Jump(real),
                term => term,
            };
        }
        // An empty block is where it goes.
        for at in 0..self.blocks.len() {
            let mut term = self.blocks[at].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                *to = self.passed(*to);
            }
            self.blocks[at].term = term;
        }
        let mut ways = vec![0u32; self.blocks.len()];
        let order = self.reached(true);
        ways[0] = 1;
        for &at in &order {
            let mut term = self.blocks[at as usize].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                ways[*to as usize] += 1;
            }
        }
        for &at in &order {
            while let Term::Jump(to) = self.blocks[at as usize].term
                && to != at
                && ways[to as usize] == 1
                && !matches!(self.blocks[to as usize].term, Term::Resume)
            {
                let next = &mut self.blocks[to as usize];
                let (stmts, term) = (std::mem::take(&mut next.stmts), next.term);
                next.term = Term::Unreachable;
                ways[to as usize] = 0;
                let part = &mut self.blocks[at as usize];
                part.stmts.extend(stmts);
                part.term = term;
            }
        }
    }

    /// The block that execution reaches from `at` without a statement.
    fn passed(&self, mut at: u32) -> u32 {
        for _ in 0..self.blocks.len() {
            match &self.blocks[at as usize] {
                Part {
                    stmts,
                    term: Term::Jump(to),
                    ..
                } if stmts.is_empty() => at = *to,
                _ => break,
            }
        }
        at
    }

    /// The blocks execution reaches, in reverse postorder, then with
    /// `cleanup` those that only an unwind does.
    pub fn reached(&self, cleanup: bool) -> Vec<u32> {
        let mut seen = vec![false; self.blocks.len()];
        let mut order = self.walk(0, &mut seen);
        if cleanup {
            let mut at = 0;
            while at < order.len() {
                let mut term = self.blocks[order[at] as usize].term;
                let (_, unwound) = targets(&mut term);
                for to in unwound.into_iter().flatten() {
                    order.extend(self.walk(*to, &mut seen));
                }
                at += 1;
            }
        }
        order
    }

    fn walk(&self, root: u32, seen: &mut [bool]) -> Vec<u32> {
        let mut order = Vec::new();
        if std::mem::replace(&mut seen[root as usize], true) {
            return order;
        }
        let mut stack = vec![(root, 0)];
        while let Some((at, next)) = stack.last_mut() {
            let mut term = self.blocks[*at as usize].term;
            let (taken, _) = targets(&mut term);
            let to = taken.into_iter().flatten().nth(*next).map(|to| *to);
            *next += 1;
            match to {
                Some(to) if to != NONE && !seen[to as usize] => {
                    seen[to as usize] = true;
                    stack.push((to, 0));
                }
                Some(_) => {}
                None => {
                    order.push(*at);
                    stack.pop();
                }
            }
        }
        order.reverse();
        order
    }

    /// Drops the destructions of the locals that were moved out of on every
    /// way there; whether there were any. A value that is read whole either
    /// moves or is of a type that nothing destroys.
    fn drop_moved(&mut self) -> bool {
        let order = self.reached(true);
        let mut moved: Vec<Option<Vec<u32>>> = Vec::new();
        moved.resize_with(self.blocks.len(), || None);
        moved[0] = Some(Vec::new());
        // A block that a later one leads back to starts with nothing moved.
        let mut place = vec![u32::MAX; self.blocks.len()];
        for (n, &at) in order.iter().enumerate() {
            place[at as usize] = n as u32;
        }
        for (n, &at) in order.iter().enumerate() {
            let mut term = self.blocks[at as usize].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                if place[*to as usize] <= n as u32 {
                    moved[*to as usize] = Some(Vec::new());
                }
            }
        }
        let mut changed = false;
        for &at in &order {
            let mut state = moved[at as usize].take().unwrap_or_default();
            let mut stmts = std::mem::take(&mut self.blocks[at as usize].stmts);
            stmts.retain(|s| {
                match s.kind {
                    StmtKind::Value(v) => match self.values[v as usize].rvalue {
                        Rvalue::Read(Place::Local(l)) => state.push(l),
                        Rvalue::Borrow(p) => self.unmoved(p, &mut state),
                        _ => {}
                    },
                    StmtKind::Store { place, .. } => self.unmoved(place, &mut state),
                    StmtKind::Live(l) => state.retain(|&m| m != l),
                    StmtKind::Drop {
                        place: Place::Local(l),
                        ..
                    } if state.contains(&l) => {
                        changed = true;
                        return false;
                    }
                    _ => {}
                }
                true
            });
            self.blocks[at as usize].stmts = stmts;
            state.sort_unstable();
            state.dedup();
            let mut term = self.blocks[at as usize].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                match &mut moved[*to as usize] {
                    Some(known) => known.retain(|l| state.binary_search(l).is_ok()),
                    unset => *unset = Some(state.clone()),
                }
            }
        }
        changed
    }

    /// Forgets that the local `place` is part of was moved.
    fn unmoved(&self, mut place: Place, state: &mut Vec<u32>) {
        while let Place::Projection(p) = place {
            place = self.projections[p as usize].base;
        }
        if let Place::Local(l) = place {
            state.retain(|&m| m != l);
        }
    }

    /// The body as it is published.
    pub fn finish(self) -> Body {
        let used = self.uses();
        let order = self.reached(true);
        let mut out = Numbering {
            locals: vec![NONE; self.locals.len()],
            values: vec![NONE; self.values.len()],
            projections: vec![NONE; self.projections.len()],
            nodes: vec![NONE; self.nodes.len()],
            draft: &self,
            body: Body::default(),
        };
        for (l, local) in self.locals.iter().enumerate() {
            if let Role::Parameter(_) = local.role {
                out.local(l as u32);
            }
        }
        let mut blocks = vec![NONE; self.blocks.len()];
        for (n, &at) in order.iter().enumerate() {
            blocks[at as usize] = n as u32;
        }
        let mut cost = 0;
        let main = self.reached(false).len();
        for (n, &at) in order.iter().enumerate() {
            let part = &self.blocks[at as usize];
            let first = out.body.stmts.len() as u32;
            for &stmt in &part.stmts {
                if let StmtKind::Value(v) = stmt.kind
                    && !used[v as usize]
                    && matches!(
                        self.values[v as usize].rvalue,
                        Rvalue::Function(_) | Rvalue::Scalar(_)
                    )
                {
                    continue;
                }
                if n < main {
                    cost += self.cost(stmt);
                }
                out.stmt(stmt);
            }
            let mut term = part.term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                *to = blocks[*to as usize];
            }
            match &mut term {
                Term::Branch { cond, .. } => {
                    *cond = out.value(*cond);
                    cost += 1;
                }
                Term::Return(v) if *v != NONE => *v = out.value(*v),
                Term::Unwind { .. } | Term::Cleanup { .. } => out.body.unwinds = true,
                _ => {}
            }
            let source = out.node(part.source);
            let end = out.body.stmts.len() as u32;
            out.body.blocks.push(Block {
                first,
                end,
                term,
                source,
            });
        }
        out.finish(cost)
    }

    /// Per value, whether anything uses it.
    fn uses(&self) -> Vec<bool> {
        let used = std::cell::RefCell::new(vec![false; self.values.len()]);
        let mark = |v: u32| {
            used.borrow_mut()[self.is(v) as usize] = true;
            v
        };
        let place = |p: Place| {
            if let Place::Temporary(v) = p {
                mark(v);
            }
            p
        };
        for p in &self.projections {
            place(p.base);
            p.kind.operands().for_each(|v| {
                mark(v);
            });
        }
        for at in self.reached(true) {
            let part = &self.blocks[at as usize];
            for s in &part.stmts {
                match s.kind {
                    StmtKind::Value(v) => {
                        let rvalue = self.values[v as usize].rvalue;
                        renamed(rvalue, &mut { mark }, &mut { place });
                        if let Some(at) = list_of(rvalue) {
                            let at = at as usize;
                            let list = &self.args[at + 1..=at + self.args[at] as usize];
                            list.iter().for_each(|&v| {
                                mark(v);
                            });
                        }
                    }
                    StmtKind::Store { place: p, value } => {
                        place(p);
                        mark(value);
                    }
                    StmtKind::Drop { place: p, .. } => {
                        place(p);
                    }
                    _ => {}
                }
            }
            match part.term {
                Term::Branch { cond: v, .. } | Term::Return(v) if v != NONE => {
                    mark(v);
                }
                _ => {}
            }
        }
        for view in &self.view_binds {
            place(view.place);
        }
        used.into_inner()
    }

    /// About how many instructions `stmt` takes.
    fn cost(&self, stmt: Stmt) -> u32 {
        match stmt.kind {
            StmtKind::Value(v) => match self.values[v as usize].rvalue {
                Rvalue::Call { args, .. } => 4 + self.args[args as usize],
                Rvalue::Unit
                | Rvalue::Function(_)
                | Rvalue::Scalar(_)
                | Rvalue::Constrain(_)
                | Rvalue::Validate(_) => 0,
                Rvalue::TextEq { .. } => 6,
                _ => 1,
            },
            StmtKind::Store { .. } => 1,
            StmtKind::Drop { .. } => 4,
            StmtKind::Project(p) => {
                u32::from(
                    self.projections[p as usize]
                        .kind
                        .operands()
                        .next()
                        .is_some(),
                ) * 2
            }
            StmtKind::Select { steps, .. } => steps,
            _ => 0,
        }
    }

    /// Whether it may not be spliced into another body.
    fn whole(&self) -> bool {
        let asm = |v: &Value| matches!(v.rvalue, Rvalue::Asm(_));
        let guards = |s: &Stmt| matches!(s.kind, StmtKind::GuardStart);
        let first = |part: &Part| {
            let mut term = part.term;
            let (taken, unwound) = targets(&mut term);
            let to = &mut taken.into_iter().chain(unwound).flatten();
            to.any(|to| *to == 0)
        };
        let special = |part: &Part| part.stmts.iter().any(guards) || first(part);
        !self.view_binds.is_empty()
            || self.values.iter().any(asm)
            || self.blocks.iter().any(special)
    }
}

/// The numbers of the body being published.
struct Numbering<'a> {
    draft: &'a Draft,
    body: Body,
    locals: Vec<u32>,
    values: Vec<u32>,
    projections: Vec<u32>,
    nodes: Vec<u32>,
}

impl Numbering<'_> {
    fn local(&mut self, l: u32) -> u32 {
        if self.locals[l as usize] == NONE {
            self.locals[l as usize] = self.body.locals.len() as u32;
            let mut local = self.draft.locals[l as usize];
            (local.parent, local.source) = (NONE, NONE);
            self.body.locals.push(local);
        }
        self.locals[l as usize]
    }

    fn node(&mut self, node: u32) -> u32 {
        if node == NONE {
            return NONE;
        }
        let known = &mut self.nodes[node as usize - 1];
        if *known == NONE {
            self.body.nodes.push(self.draft.nodes[node as usize - 1]);
            *known = self.body.nodes.len() as u32;
        }
        *known
    }

    fn place(&mut self, place: Place) -> Place {
        match place {
            Place::Local(l) => Place::Local(self.local(l)),
            Place::Projection(p) => Place::Projection(self.projection(p)),
            Place::Temporary(v) => Place::Temporary(self.value(v)),
            Place::Static(def) => Place::Static(def),
        }
    }

    fn projection(&mut self, p: u32) -> u32 {
        if self.projections[p as usize] == NONE {
            let mut projection = self.draft.projections[p as usize];
            projection.base = self.place(projection.base);
            projection.kind = renamed_kind(projection.kind, &mut |v| self.value(v));
            self.projections[p as usize] = self.body.projections.len() as u32;
            self.body.projections.push(projection);
        }
        self.projections[p as usize]
    }

    /// The number of the value `v` is; it is numbered with what it is made
    /// of at its first use, or where it is evaluated.
    fn value(&mut self, v: u32) -> u32 {
        let v = self.draft.is(v);
        if self.values[v as usize] == NONE {
            let Value { ty, rvalue } = self.draft.values[v as usize];
            let rvalue = match rvalue {
                Rvalue::Scalar(at) => {
                    self.body.scalars.push(self.draft.scalars[at as usize]);
                    Rvalue::Scalar(self.body.scalars.len() as u32 - 1)
                }
                Rvalue::Text(at) => {
                    self.body.texts.push(self.draft.texts[at as usize]);
                    Rvalue::Text(self.body.texts.len() as u32 - 1)
                }
                Rvalue::Read(p) => Rvalue::Read(self.place(p)),
                Rvalue::Borrow(p) => Rvalue::Borrow(self.place(p)),
                Rvalue::IsVariant { variant, place } => Rvalue::IsVariant {
                    variant,
                    place: self.place(place),
                },
                Rvalue::TextEq { place, text } => Rvalue::TextEq {
                    place: self.place(place),
                    text,
                },
                Rvalue::Len(p) => Rvalue::Len(self.place(p)),
                Rvalue::Validate(p) => Rvalue::Validate(self.place(p)),
                rvalue => renamed(rvalue, &mut |v| self.value(v), &mut |p| p),
            };
            let rvalue = match list_of(rvalue) {
                Some(at) => {
                    let at = at as usize;
                    let list = &self.draft.args[at + 1..=at + self.draft.args[at] as usize];
                    let list: Vec<u32> = list.iter().map(|&v| self.value(v)).collect();
                    let first = self.body.args.len() as u32;
                    self.body.args.push(list.len() as u32);
                    self.body.args.extend(list);
                    with_list(rvalue, first)
                }
                None => rvalue,
            };
            self.values[v as usize] = self.body.values.len() as u32;
            self.body.values.push(Value { ty, rvalue });
        }
        self.values[v as usize]
    }

    fn stmt(&mut self, stmt: Stmt) {
        let kind = match stmt.kind {
            StmtKind::Value(v) => StmtKind::Value(self.value(v)),
            StmtKind::Live(l) => StmtKind::Live(self.local(l)),
            StmtKind::Dead(l) => StmtKind::Dead(self.local(l)),
            StmtKind::Store { place, value } => StmtKind::Store {
                value: self.value(value),
                place: self.place(place),
            },
            StmtKind::Drop { place, replace } => StmtKind::Drop {
                place: self.place(place),
                replace,
            },
            StmtKind::Project(p) => StmtKind::Project(self.projection(p)),
            StmtKind::Select { proj, steps } => StmtKind::Select {
                proj: self.projection(proj),
                steps,
            },
            StmtKind::BindView(at) => StmtKind::BindView(self.view(at)),
            StmtKind::GuardSuccess { first, end } => {
                let at = self.body.view_binds.len() as u32;
                (first..end).for_each(|view| {
                    self.view(view);
                });
                StmtKind::GuardSuccess {
                    first: at,
                    end: at + (end - first),
                }
            }
            kind @ (StmtKind::GuardStart
            | StmtKind::EndStorage { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_)) => kind,
        };
        let source = self.node(stmt.source);
        self.body.stmts.push(Stmt { kind, source });
    }

    fn view(&mut self, at: u32) -> u32 {
        let view = self.draft.view_binds[at as usize];
        let view = ViewBind {
            view: self.local(view.view),
            place: self.place(view.place),
            binding: match view.binding {
                NONE => NONE,
                binding => self.local(binding),
            },
        };
        self.body.view_binds.push(view);
        self.body.view_binds.len() as u32 - 1
    }

    fn finish(self, cost: u32) -> Body {
        let mut body = self.body;
        body.cost = cost;
        body.whole = self.draft.whole();
        body
    }
}
