//! Use liveness and region values of one body.
//!
//! The CFG's points are each block's statements, then its terminator, in
//! block order. A value is defined by its statement and used by the
//! statements and terminators that name it; a local is defined by a
//! whole store and used by every read, borrow or projection through it
//! (a store through a deref uses the pointer; a field store neither
//! defines nor uses the local). Liveness is traced backward over real
//! and imaginary edges one entity at a time, from its uses to its
//! definitions, for only the values and locals whose types have regions.
//! A region holds the points where a live value or local's type names it
//! and the point of a borrow for it; `'static`, universals and
//! placeholders hold every point. Region values are point intervals, so
//! their storage follows the live ranges rather than regions × points.
//! Requirements `long: short` then propagate `short`'s points into
//! `long` along a worklist; the local region is a contract sentinel and
//! takes no part.

use std::borrow::Cow;

use crate::bodies::{Bodies, Place, Rvalue, Stmt, StmtKind, Term};
use crate::drops::Required;
use crate::names::{FxMap, NONE};
use crate::regions::rty::RTypes;
use crate::types::ty::TyKind;

/// Takes a region and the point intervals where it is required.
type RegionRow<'a> = dyn FnMut(u32, &[(u32, u32)]) + 'a;

/// The live points liveness may seed into one body's region values: the
/// distinct (region, point) pairs before propagation, rigid regions
/// aside (the reference compiler's seed budget: a body passes at
/// 2,000,000 and fails one pair above).
const SEED_POINTS: u64 = 2_000_000;
/// The handout's runtime region cap: the sparse 64-point words the
/// region values retain (the view's `region_words` unit) plus a pending
/// merge's.
const REGION_WORDS: u64 = 500_000;
/// The merge work one body's region propagation may spend (the handout's
/// per-body work charge).
const REGION_WORK: u64 = 32_000_000;
pub const SEED_LIMIT: &str = "liveness seed budget exceeded";
pub const STORAGE_LIMIT: &str = "runtime lifetime storage budget exceeded";
pub const REGION_WORK_LIMIT: &str = "runtime lifetime work budget exceeded";

/// Per row, sorted disjoint non-adjacent inclusive point intervals
/// (rustc's sparse interval matrix of region values): a region's value
/// costs its intervals, not the body's points. A row is a region's own
/// number when all are valued, else its place among those the loans reach
/// ([`super::flow::Loan::row`]).
#[derive(Clone, Default)]
pub struct Intervals {
    pub rows: Vec<Vec<(u32, u32)>>,
}

/// The row of each region that has one: dense for a body's own graph,
/// sparse for a closure body, which sees all of its owner's.
enum Rows {
    Dense(Vec<u32>),
    Sparse(FxMap<u32, u32>),
}

impl Rows {
    fn get(&self, region: u32) -> Option<u32> {
        match self {
            Rows::Dense(rows) => Some(rows[region as usize]).filter(|&row| row != NONE),
            Rows::Sparse(rows) => rows.get(&region).copied(),
        }
    }

    /// Adds `region` as the next of `order` unless it has a row.
    fn add(&mut self, region: u32, order: &mut Vec<u32>) {
        let row = order.len() as u32;
        let new = match self {
            Rows::Dense(rows) => {
                let new = rows[region as usize] == NONE;
                if new {
                    rows[region as usize] = row;
                }
                new
            }
            Rows::Sparse(rows) => {
                let before = rows.len();
                rows.entry(region).or_insert(row);
                rows.len() > before
            }
        };
        if new {
            order.push(region);
        }
    }
}

/// A region graph's requirements `long: short` by long region (the local
/// region's and self requirements left out), for valuing only the
/// regions some regions reach.
pub struct Reach {
    start: Vec<u32>,
    shorts: Vec<u32>,
}

impl Reach {
    pub fn new(facts: crate::regions::facts::BodyView<'_>) -> Reach {
        let n = facts.count();
        let kept = |&&(long, short): &&(u32, u32)| long != 1 && short != 1 && long != short;
        let mut start = vec![0u32; n + 1];
        for &(long, _) in facts.edges().iter().chain(facts.raised()).filter(kept) {
            start[long as usize + 1] += 1;
        }
        for at in 0..n {
            start[at + 1] += start[at];
        }
        let mut fill = start.clone();
        let mut shorts = vec![0u32; start[n] as usize];
        for &(long, short) in facts.edges().iter().chain(facts.raised()).filter(kept) {
            shorts[fill[long as usize] as usize] = short;
            fill[long as usize] += 1;
        }
        Reach { start, shorts }
    }

    pub(super) fn shorts(&self, long: u32) -> &[u32] {
        &self.shorts[self.start[long as usize] as usize..self.start[long as usize + 1] as usize]
    }
}

impl Intervals {
    /// The last point of row `r`'s interval holding `point`, if any.
    pub fn holding(&self, r: u32, point: u32) -> Option<u32> {
        let row = &self.rows[r as usize];
        let at = row.partition_point(|&(_, hi)| hi < point);
        (at < row.len() && row[at].0 <= point).then(|| row[at].1)
    }

    /// The nonzero 64-point words of row `r`, ascending, into `out`.
    pub fn words(&self, r: usize, out: &mut Vec<(u32, u64)>) {
        out.clear();
        for &(lo, hi) in &self.rows[r] {
            let mut p = lo;
            loop {
                let w = p / 64;
                let end = hi.min(w * 64 + 63);
                let bits = (u64::MAX >> (63 - end % 64)) & (u64::MAX << (p % 64));
                match out.last_mut() {
                    Some((last, word)) if *last == w => *word |= bits,
                    _ => out.push((w, bits)),
                }
                if end == hi {
                    break;
                }
                p = end + 1;
            }
        }
    }

    /// `row(to) |= row(from)`; whether `to` changed. `merged` is scratch.
    pub fn union_rows(&mut self, to: usize, from: usize, merged: &mut Vec<(u32, u32)>) -> bool {
        let (long, short) = (&self.rows[to], &self.rows[from]);
        if to == from || covers(long, short) {
            return false;
        }
        merged.clear();
        let (mut i, mut j) = (0, 0);
        while i < long.len() || j < short.len() {
            let next = if j == short.len() || i < long.len() && long[i].0 <= short[j].0 {
                i += 1;
                long[i - 1]
            } else {
                j += 1;
                short[j - 1]
            };
            match merged.last_mut() {
                Some(last) if next.0 <= last.1.saturating_add(1) => last.1 = last.1.max(next.1),
                _ => merged.push(next),
            }
        }
        std::mem::swap(&mut self.rows[to], merged);
        true
    }
}

/// Whether every interval of `short` lies inside one of `long`'s.
fn covers(long: &[(u32, u32)], short: &[(u32, u32)]) -> bool {
    let mut i = 0;
    for &(lo, hi) in short {
        while i < long.len() && long[i].1 < lo {
            i += 1;
        }
        if i == long.len() || long[i].0 > lo || long[i].1 < hi {
            return false;
        }
    }
    true
}

/// One body's CFG shape.
pub struct Cfg {
    /// Per block, its first point.
    pub first: Vec<u32>,
    pub points: usize,
    /// Successor ranges into `succs`, per block.
    pub succ: Vec<(u32, u32)>,
    pub succs: Vec<u32>,
    /// Per block, whether a real or imaginary path reaches it.
    pub reachable: Vec<bool>,
    /// Blocks in reverse postorder over all edges (reachable ones).
    pub order: Vec<u32>,
}

pub fn successors(term: Term, out: &mut Vec<u32>) {
    match term {
        Term::Jump(t) => out.push(t),
        Term::Branch { then, els, .. } => {
            out.push(then);
            out.push(els);
        }
        Term::FalseEdge { real, imaginary } => {
            out.push(real);
            out.push(imaginary);
        }
        Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
            out.push(next);
            out.push(cleanup);
        }
        Term::Suspend { next, cancel, .. } => {
            out.push(next);
            out.extend((cancel != crate::names::NONE).then_some(cancel));
        }
        Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {}
    }
}

impl Cfg {
    pub fn new(blocks: &[crate::bodies::Block]) -> Cfg {
        let mut first = Vec::with_capacity(blocks.len());
        let mut points = 0usize;
        let mut succ = Vec::with_capacity(blocks.len());
        let mut succs = Vec::new();
        for block in blocks {
            first.push(points as u32);
            points += (block.end - block.first) as usize + 1;
            let lo = succs.len() as u32;
            successors(block.term, &mut succs);
            succ.push((lo, succs.len() as u32));
        }
        let mut reachable = Vec::new();
        let mut stack = Vec::new();
        let mut order = Vec::new();
        crate::bodies::reverse_postorder_all(blocks, &mut reachable, &mut stack, &mut order);
        Cfg {
            first,
            points,
            succ,
            succs,
            reachable,
            order,
        }
    }

    pub fn successors(&self, block: usize) -> &[u32] {
        let (lo, hi) = self.succ[block];
        &self.succs[lo as usize..hi as usize]
    }
}

/// The entities (values, then locals) a statement or terminator uses and
/// defines, for one body.
pub struct Effects<'a> {
    pub b: &'a Bodies,
    pub values: usize,
    pub locals: usize,
    pub projections: usize,
    /// The number of values (locals follow them as entities).
    pub nv: u32,
}

impl Effects<'_> {
    /// Pushes the entities `place` uses: its root and its index values.
    pub fn place_uses(&self, place: Place, out: &mut Vec<u32>) {
        self.uses_of(place, true, out);
    }

    /// Pushes the entity at `place`'s root (a local or temporary).
    pub fn root_use(&self, mut place: Place, out: &mut Vec<u32>) {
        loop {
            match place {
                Place::Local(l) => return out.push(self.nv + l),
                Place::Temporary(v) => return out.push(v),
                Place::Static(_) => return,
                Place::Projection(p) => {
                    place = self.b.projections[self.projections + p as usize].base
                }
            }
        }
    }

    fn uses_of(&self, mut place: Place, root: bool, out: &mut Vec<u32>) {
        loop {
            match place {
                Place::Local(l) => {
                    if root {
                        out.push(self.nv + l);
                    }
                    return;
                }
                Place::Temporary(v) => {
                    if root {
                        out.push(v);
                    }
                    return;
                }
                Place::Static(_) => return,
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    for i in proj.kind.operands() {
                        out.push(i);
                    }
                    place = proj.base;
                }
            }
        }
    }

    /// Whether `place` dereferences a pointer.
    pub fn indirect(&self, mut place: Place) -> bool {
        while let Place::Projection(p) = place {
            let proj = self.b.projections[self.projections + p as usize];
            if let crate::bodies::ProjKind::Deref { .. } = proj.kind {
                return true;
            }
            place = proj.base;
        }
        false
    }

    pub fn rvalue_uses(&self, rvalue: Rvalue, out: &mut Vec<u32>) {
        match rvalue {
            Rvalue::Read(place)
            | Rvalue::Borrow(place)
            | Rvalue::IsVariant { place, .. }
            | Rvalue::Len(place)
            | Rvalue::TextEq { place, .. }
            | Rvalue::Validate(place) => self.place_uses(place, out),
            Rvalue::Constrain(v)
            | Rvalue::Reify(v)
            | Rvalue::Repeat(v)
            | Rvalue::Unary { operand: v, .. }
            | Rvalue::Cast { value: v, .. } => out.push(v),
            Rvalue::Binary { left, right, .. } => {
                out.push(left);
                out.push(right);
            }
            Rvalue::Aggregate { args, .. } => out.extend_from_slice(self.args(args)),
            Rvalue::Call { callee, args, .. } => {
                out.push(callee);
                out.extend_from_slice(self.args(args));
            }
            Rvalue::Unit
            | Rvalue::Scalar(_)
            | Rvalue::Function(_)
            | Rvalue::Asm(_)
            | Rvalue::Constant(_)
            | Rvalue::Assoc { .. }
            | Rvalue::Resumed
            | Rvalue::Text(_) => {}
        }
    }

    pub fn args(&self, args: u32) -> &[u32] {
        let count = self.b.args[args as usize] as usize;
        &self.b.args[args as usize + 1..args as usize + 1 + count]
    }

    /// The entity a statement defines ([`NONE`] for none); pushes its uses.
    pub fn stmt(&self, stmt: Stmt, out: &mut Vec<u32>) -> u32 {
        match stmt.kind {
            StmtKind::Value(v) => {
                let value = self.b.values[self.values + v as usize];
                self.rvalue_uses(value.rvalue, out);
                v
            }
            StmtKind::Store { place, value } => {
                out.push(value);
                match place {
                    Place::Local(l) => return self.nv + l,
                    _ if self.indirect(place) => self.place_uses(place, out),
                    // A direct partial store uses only its indices.
                    _ => self.uses_of(place, false, out),
                }
                NONE
            }
            StmtKind::Project(p) => {
                let proj = self.b.projections[self.projections + p as usize];
                self.place_uses(proj.base, out);
                for i in proj.kind.operands() {
                    out.push(i);
                }
                NONE
            }
            // A selection's steps use its anchor's root and their indices.
            StmtKind::Select { proj, .. } => {
                self.place_uses(Place::Projection(proj), out);
                NONE
            }
            StmtKind::BindView(i) => {
                let bind = self.b.view_binds[i as usize];
                self.place_uses(bind.place, out);
                self.nv + bind.view
            }
            // A mention uses the place's regions (rustc's `PlaceMention`
            // is a liveness use).
            StmtKind::Mention(place) | StmtKind::FakeRead(place) => {
                self.place_uses(place, out);
                NONE
            }
            // A projected destruction uses its root (rustc's projection
            // context); a whole one is a drop use (`Plan::drop_live`).
            StmtKind::Drop {
                place: place @ Place::Projection(_),
                ..
            } => {
                self.place_uses(place, out);
                NONE
            }
            // A guard's success uses every by-value binding's view (the
            // handout's `guard-use`: decisions protect read-only guard
            // bindings; rustc's `FakeRead(ForGuardBinding)`), so the loans
            // they see last through the guard.
            StmtKind::GuardSuccess { first, end } => {
                for bind in &self.b.view_binds[first as usize..end as usize] {
                    if bind.binding == NONE {
                        out.push(self.nv + bind.view);
                    }
                }
                NONE
            }
            StmtKind::Live(_)
            | StmtKind::Dead(_)
            | StmtKind::EndStorage { .. }
            | StmtKind::GuardStart
            | StmtKind::Drop { .. } => NONE,
        }
    }

    pub fn term(&self, term: Term, out: &mut Vec<u32>) {
        match term {
            Term::Branch { cond, .. } => out.push(cond),
            Term::Return(v) => out.push(v),
            Term::Suspend { value, .. } if value != crate::names::NONE => out.push(value),
            _ => {}
        }
    }
}

impl super::flow::Body<'_> {
    /// Pushes the roots a guard's success (at the start of block `then`)
    /// keeps live through the guard: the match's tested places, which the
    /// decision protects (rustc's fake borrows, read by
    /// `FakeRead(ForMatchGuard)` there). A tested place behind a
    /// dereference keeps the references it goes through live, and with
    /// them their loans (`loans/guard-alias-write`: `*src = 3` in a guard
    /// of `match *alias` for `alias = &mut *src`); a direct one keeps its
    /// local's regions live, as the reference compiler does (`match
    /// x{(1,_) if ..}` for `x: (u32, &u32)`).
    fn tested_uses(&self, then: u32, out: &mut Vec<u32>) {
        let at = self.guards.partition_point(|g| g.then < then);
        let guard = match self.guards.get(at) {
            Some(g) if g.then == then => g,
            _ => match self.guards.iter().find(|g| g.then == then) {
                Some(g) => g,
                None => return,
            },
        };
        let (lo, hi) = guard.shallow;
        for p in &self.b.protects[lo as usize..hi as usize] {
            self.fx.root_use(p.base, out);
        }
    }

    /// The `kept` regions of each value (then local) with any, as ranges
    /// of `arena`; the tracked entities' dense indices.
    fn entity_regions(
        &self,
        rt: &RTypes,
        kept: impl Fn(u32) -> bool,
    ) -> (Vec<u32>, Vec<(u32, u32)>, Vec<u32>) {
        let nv = self.t.values.len();
        let nl = self.t.locals.len();
        let mut arena = Vec::new();
        let mut ranges = Vec::new();
        let mut tracked = vec![NONE; nv + nl];
        let coercions_at_use = self
            .drops
            .is_some_and(|(plan, at)| plan.drop_live(at).next().is_some());
        let types = self.t.values.iter().chain(&self.t.locals);
        let mut stack = Vec::new();
        for (e, (slot, &ty)) in tracked.iter_mut().zip(types).enumerate() {
            let lo = arena.len();
            // With destruction liveness, a coercion or an aggregate is
            // formed at its use (rustc's operands keep their own types
            // until the assignment): its value is live in its operands'
            // regions, so a store's coerced value does not extend the
            // destination's old loans over the store. The loan check
            // model (and view) keeps the value's own type.
            if e < nv && coercions_at_use {
                stack.push(e as u32);
                while let Some(v) = stack.pop() {
                    match self.value(v).rvalue {
                        crate::bodies::Rvalue::Constrain(inner) => stack.push(inner),
                        crate::bodies::Rvalue::Aggregate { args, .. } => {
                            stack.extend_from_slice(self.fx.args(args))
                        }
                        _ => {
                            let from = arena.len();
                            self.facts
                                .regions_of(rt, self.t.values[v as usize], &mut arena);
                            let mut keep = from;
                            for i in from..arena.len() {
                                if !arena[lo..keep].contains(&arena[i]) {
                                    arena[keep] = arena[i];
                                    keep += 1;
                                }
                            }
                            arena.truncate(keep);
                        }
                    }
                }
            } else {
                self.facts.regions_of(rt, ty, &mut arena);
            }
            let mut keep = lo;
            for i in lo..arena.len() {
                if kept(arena[i]) {
                    arena[keep] = arena[i];
                    keep += 1;
                }
            }
            arena.truncate(keep);
            if arena.len() > lo {
                *slot = ranges.len() as u32;
                ranges.push((lo as u32, arena.len() as u32));
            }
        }
        (arena, ranges, tracked)
    }

    /// A borrowed temporary's storage end that only a destruction's
    /// requirements reach (the loan's region does not hold the point by
    /// use liveness alone) is a conflict with the destruction's access,
    /// not a later ordinary use of the expired temporary: ordinary and
    /// destructor requirements stay distinct. A statement's temporary's
    /// is [`Self::deferred_temporary_error`]'s.
    pub fn classify_temporary_error(&mut self, rt: &mut RTypes) {
        let Some(t) = self.temp_error else {
            return;
        };
        if t.deferred {
            return self.deferred_temporary_error(rt, t);
        }
        let drop_live = self
            .drops
            .is_some_and(|(plan, at)| plan.drop_live(at).next().is_some());
        if !drop_live {
            return;
        }
        let full = std::mem::take(&mut self.regions);
        self.use_only = true;
        self.region_values(rt);
        self.use_only = false;
        let row = self.loans[t.loan as usize].row;
        if self.regions.holding(row, t.point).is_none()
            && let Some((_, message)) = &mut self.error
        {
            *message = super::flow::CONFLICT;
        }
        self.regions = full;
    }

    /// The error of a statement's temporary borrowed past the statement,
    /// unless the flow found another: when a value that needs drop holds
    /// the loan, a conflict with its destruction, at the body
    /// (`dropck/temporary-receivers/retained`); else the expired
    /// temporary's, where a reference (or closure) that holds the loan is
    /// first used (`let p = id(&value()); let y = *p;`), or at the
    /// temporary when only an aggregate holds it (`let p =
    /// view(&value()); p.get()`).
    fn deferred_temporary_error(&mut self, rt: &mut RTypes, t: super::flow::TempError) {
        use super::flow::{CONFLICT, TEMPORARY};
        let mut edges = self.facts.edges().to_vec();
        edges.extend_from_slice(self.facts.raised());
        edges.sort_unstable();
        let mut held = vec![false; self.facts.count()];
        let mut stack = vec![self.loans[t.loan as usize].region];
        while let Some(r) = stack.pop() {
            if std::mem::replace(&mut held[r as usize], true) {
                continue;
            }
            let own = &edges[edges.partition_point(|e| e.0 < r)..];
            stack.extend(own.iter().take_while(|e| e.0 == r).map(|e| e.1));
        }
        let mut destroyed = false;
        self.destruction_rows(rt, &mut |r, runs| {
            destroyed |= held[r as usize] && runs.iter().any(|run| run.1 >= t.point);
        });
        if destroyed {
            self.error.get_or_insert((NONE, CONFLICT));
            return;
        }
        let end = match self.error {
            Some(_) => self.at,
            None => (self.stmts + self.stmt_count()) as u32,
        };
        let mut earlier = vec![false; self.t.values.len()];
        for stmt in &self.b.stmts[self.stmts..t.at as usize] {
            if let StmtKind::Value(v) = stmt.kind {
                earlier[v as usize] = true;
            }
        }
        for at in t.at..end {
            let stmt = self.b.stmts[at as usize];
            if let Some(waiting) = self.uses_holder(rt, stmt.kind, &held, &earlier) {
                // A reference waiting as an operand is in use all along.
                let at = if waiting { t.at } else { at };
                self.error = Some((self.b.stmts[at as usize].source, TEMPORARY));
                return;
            }
        }
        if self.error.is_none() {
            let created =
                |s: &&crate::bodies::Stmt| matches!(s.kind, StmtKind::Value(v) if v == t.value);
            let source = self.b.stmts[self.stmts..].iter().find(created);
            self.error = Some((source.map_or(NONE, |s| s.source), TEMPORARY));
        }
    }

    /// Whether statement `stmt` reads a reference or uses a closure one
    /// of whose regions is `held`: a local's, or an `earlier` value a call
    /// takes (`Some(true)`).
    fn uses_holder(
        &self,
        rt: &RTypes,
        stmt: StmtKind,
        held: &[bool],
        earlier: &[bool],
    ) -> Option<bool> {
        let StmtKind::Value(v) = stmt else {
            return None;
        };
        let holds = |region: crate::types::ty::Region| {
            (region.as_var()).is_some_and(|r| held[self.facts.number(r) as usize])
        };
        let (mut place, mut read) = match self.value(v).rvalue {
            Rvalue::Read(place) => (place, true),
            Rvalue::Borrow(place) => (place, false),
            Rvalue::Call { args, .. } => {
                let waiting = self.fx.args(args).iter().any(|&a| {
                    let ty = self.t.values[a as usize];
                    earlier[a as usize]
                        && ty != NONE
                        && matches!(rt.kind(ty), TyKind::Reference { region, .. } if holds(region))
                });
                return waiting.then_some(true);
            }
            _ => return None,
        };
        while let Place::Projection(p) = place {
            // Reborrowing the referent reads the reference.
            let step = self.b.projections[self.fx.projections + p as usize];
            read |= matches!(step.kind, crate::bodies::ProjKind::Deref { .. });
            place = step.base;
        }
        let Place::Local(l) = place else {
            return None;
        };
        let ty = self.t.locals[l as usize];
        if ty == NONE {
            return None;
        }
        let uses = match rt.kind(ty) {
            TyKind::Reference { region, .. } => read && holds(region),
            TyKind::Closure { .. } => {
                let mut regions = Vec::new();
                self.facts.regions_of(rt, ty, &mut regions);
                regions.iter().any(|&r| held[r as usize])
            }
            _ => false,
        };
        uses.then_some(false)
    }

    /// Use liveness of every tracked entity, then each region's points.
    pub fn region_values(&mut self, rt: &mut RTypes) {
        if let Some(reach) = self.reach {
            return self.reached_values(rt, reach, Rows::Sparse(FxMap::default()));
        }
        let count = self.facts.count();
        // The view shows every region's value, and the handout's bounds
        // count them.
        if self.hosted && !self.trace {
            let rows = Rows::Dense(vec![NONE; count]);
            return self.reached_values(rt, &Reach::new(self.facts), rows);
        }
        for loan in &mut self.loans {
            loan.row = loan.region;
        }
        let rigid: Vec<bool> = (0..count as u32).map(|r| self.facts.is_rigid(r)).collect();
        let (arena, ranges, tracked) = self.entity_regions(rt, |r| !rigid[r as usize]);
        let points = self.cfg.points as u32;
        let mut rows: Vec<Vec<(u32, u32)>> = vec![Vec::new(); count];
        for (row, _) in rows.iter_mut().zip(&rigid).filter(|(_, rigid)| **rigid) {
            if points > 0 {
                row.push((0, points - 1));
            }
        }
        if !ranges.is_empty() {
            let mut trace = self.trace(&tracked, ranges.len());
            let mut runs = Vec::new();
            let mut traced = 0u64;
            for (t, &(lo, hi)) in ranges.iter().enumerate() {
                trace.live(&self.cfg, t as u32, &mut runs);
                traced += self.weight(&runs);
                if traced > self.room(REGION_WORK) {
                    return self.region_limit(REGION_WORK_LIMIT);
                }
                for &r in &arena[lo as usize..hi as usize] {
                    rows[r as usize].extend_from_slice(&runs);
                }
            }
        }
        // A borrow's type names its regions at the borrow's point.
        let mut named = Vec::new();
        for b in 0..self.cfg.first.len() {
            let block = self.b.blocks[self.blocks + b];
            for at in block.first..block.end {
                if let StmtKind::Value(v) = self.b.stmts[at as usize].kind
                    && self.t.borrow_region[v as usize] != NONE
                {
                    let point = self.cfg.first[b] + (at - block.first);
                    named.clear();
                    self.facts
                        .regions_of(rt, self.t.values[v as usize], &mut named);
                    for &r in &named {
                        rows[r as usize].push((point, point));
                    }
                }
            }
        }
        // A destruction requires its required regions where the value
        // is drop-live.
        self.destruction_rows(rt, &mut |r, runs| {
            if !rigid[r as usize] {
                rows[r as usize].extend_from_slice(runs);
            }
        });
        for row in &mut rows {
            normalize(row);
        }
        if self.seeded(&rows, |r| !rigid[r]) > self.room(SEED_POINTS) {
            return self.region_limit(SEED_LIMIT);
        }
        let mut regions = Intervals { rows };
        let edges: Cow<'_, [(u32, u32)]> = match self.facts.raised().is_empty() {
            true => Cow::Borrowed(self.facts.edges()),
            false => Cow::Owned([self.facts.edges(), self.facts.raised()].concat()),
        };
        if let Err(message) = propagate(&mut regions, (count, self.hosted), &edges, true) {
            return self.region_limit(message);
        }
        self.regions = regions;
    }

    /// Calls `row` with each region destroying a drop-live value requires
    /// and the point intervals where the value is drop-live.
    fn destruction_rows(&self, rt: &mut RTypes, row: &mut RegionRow<'_>) {
        let Some((plan, at)) = self.drops.filter(|_| !self.use_only) else {
            return;
        };
        let nv = self.t.values.len();
        let body = self.b.bodies[at];
        let mut named: Vec<u32> = Vec::new();
        for (entity, runs) in plan.drop_live(at) {
            let e = entity as usize;
            let types = match e.checked_sub(nv) {
                None => (self.b.values[body.values as usize + e].ty, self.t.values[e]),
                Some(l) => (self.b.locals[body.locals as usize + l].ty, self.t.locals[l]),
            };
            named.clear();
            (plan.dropck).required(rt, self.typed, types, &mut |required| {
                let mut name = |n: u32| {
                    if n > 1 && !named.contains(&n) {
                        named.push(n);
                    }
                };
                match required {
                    Required::Region(r) => {
                        if let Some(rg) = r.as_var() {
                            name(self.facts.number(rg));
                        }
                    }
                    Required::Signature(id) => {
                        let regions = self.facts.closure_sig(id);
                        regions.into_iter().flatten().for_each(|&n| name(n));
                    }
                }
            });
            for &r in &named {
                row(r, runs);
            }
        }
    }

    /// What the body may use where the handout's bound is `bound`.
    pub(super) fn room(&self, bound: u64) -> u64 {
        crate::names::room(self.hosted, bound)
    }

    /// What the bounds count of `runs`: the points, or in a hosted unit
    /// the intervals, which are what the work and storage are.
    fn weight(&self, runs: &[(u32, u32)]) -> u64 {
        match self.hosted {
            true => runs.len() as u64,
            false => run_points(runs),
        }
    }

    /// The [`Body::weight`] of normalized rows `rows`, over the rows
    /// `counted` keeps.
    fn seeded(&self, rows: &[Vec<(u32, u32)>], counted: impl Fn(usize) -> bool) -> u64 {
        let rows = rows.iter().enumerate().filter(|&(r, _)| counted(r));
        rows.map(|(_, row)| self.weight(row)).sum()
    }

    /// Fails the body at its root with an exceeded region cap; the
    /// regions stay empty and the loan flow does not run.
    fn region_limit(&mut self, message: &'static str) {
        self.regions = Intervals::default();
        self.error.get_or_insert((NONE, message));
    }

    /// [`Self::region_values`] of only the regions the loans' regions
    /// reach in the body's (a closure body's: its owner's) graph `reach`:
    /// the loans' values are exact, the work and rows proportional to what
    /// they reach. `index` is empty.
    fn reached_values(&mut self, rt: &mut RTypes, reach: &Reach, mut index: Rows) {
        let mut order: Vec<u32> = Vec::new();
        for l in &mut self.loans {
            // (Loans may share a region: its first row is every one's.)
            index.add(l.region, &mut order);
            l.row = index.get(l.region).expect("a row just added");
        }
        let mut at = 0;
        while at < order.len() {
            for &short in reach.shorts(order[at]) {
                index.add(short, &mut order);
            }
            at += 1;
        }
        let points = self.cfg.points as u32;
        let rigid: Vec<bool> = order.iter().map(|&r| self.facts.is_rigid(r)).collect();
        let mut rows: Vec<Vec<(u32, u32)>> = vec![Vec::new(); order.len()];
        for (row, _) in rows.iter_mut().zip(&rigid).filter(|(_, rigid)| **rigid) {
            if points > 0 {
                row.push((0, points - 1));
            }
        }
        let local = |r: u32| index.get(r).filter(|&i| !rigid[i as usize]);
        let (arena, ranges, tracked) = self.entity_regions(rt, |r| local(r).is_some());
        if !ranges.is_empty() {
            let mut trace = self.trace(&tracked, ranges.len());
            let mut runs = Vec::new();
            let mut traced = 0u64;
            for (t, &(lo, hi)) in ranges.iter().enumerate() {
                trace.live(&self.cfg, t as u32, &mut runs);
                traced += self.weight(&runs);
                if traced > self.room(REGION_WORK) {
                    return self.region_limit(REGION_WORK_LIMIT);
                }
                for &r in &arena[lo as usize..hi as usize] {
                    if let Some(i) = local(r) {
                        rows[i as usize].extend_from_slice(&runs);
                    }
                }
            }
        }
        let mut named = Vec::new();
        for b in 0..self.cfg.first.len() {
            let block = self.b.blocks[self.blocks + b];
            for at in block.first..block.end {
                if let StmtKind::Value(v) = self.b.stmts[at as usize].kind
                    && self.t.borrow_region[v as usize] != NONE
                {
                    let point = self.cfg.first[b] + (at - block.first);
                    named.clear();
                    self.facts
                        .regions_of(rt, self.t.values[v as usize], &mut named);
                    for &r in &named {
                        if let Some(i) = index.get(r) {
                            rows[i as usize].push((point, point));
                        }
                    }
                }
            }
        }
        self.destruction_rows(rt, &mut |r, runs| {
            if let Some(i) = local(r) {
                rows[i as usize].extend_from_slice(runs);
            }
        });
        for row in &mut rows {
            normalize(row);
        }
        if self.seeded(&rows, |i| !rigid[i]) > self.room(SEED_POINTS) {
            return self.region_limit(SEED_LIMIT);
        }
        let edges: Vec<(u32, u32)> = order
            .iter()
            .enumerate()
            .flat_map(|(long, &r)| reach.shorts(r).iter().map(move |&s| (long as u32, s)))
            .map(|(long, s)| (long, index.get(s).expect("a reached region")))
            .collect();
        let mut regions = Intervals { rows };
        let size = (order.len(), self.hosted);
        if let Err(message) = propagate(&mut regions, size, &edges, false) {
            return self.region_limit(message);
        }
        self.regions = regions;
    }

    /// The use and definition index of the tracked entities.
    fn trace(&self, tracked: &[u32], nt: usize) -> Trace {
        let blocks = self.cfg.first.len();
        let mut defined = Vec::new();
        let mut found = Vec::new();
        let mut out = Vec::new();
        for b in 0..blocks {
            let block = self.b.blocks[self.blocks + b];
            let first = self.cfg.first[b];
            let count = block.end - block.first;
            for k in 0..=count {
                out.clear();
                if k < count {
                    let stmt = self.b.stmts[(block.first + k) as usize];
                    let def = self.fx.stmt(stmt, &mut out);
                    if let StmtKind::GuardSuccess { .. } = stmt.kind {
                        self.tested_uses(b as u32, &mut out);
                    }
                    if def != NONE && tracked[def as usize] != NONE {
                        defined.push((tracked[def as usize], first + k));
                    }
                } else {
                    self.fx.term(block.term, &mut out);
                }
                for &e in &out {
                    let t = tracked[e as usize];
                    if t != NONE {
                        found.push((t, first + k, b as u32));
                    }
                }
            }
        }
        let (starts, uses) = group(nt, found.iter().map(|&(t, p, b)| (t, (p, b))));
        // Points ascend, so each entity's definitions do.
        let (def_starts, defs) = group(nt, defined.iter().copied());
        let edges =
            (0..blocks).flat_map(|b| self.cfg.successors(b).iter().map(move |&s| (s, b as u32)));
        let (pred, preds) = group(blocks, edges);
        Trace {
            def_starts,
            defs,
            starts,
            uses,
            pred,
            preds,
            ended: vec![NONE; blocks],
            entered: vec![NONE; blocks],
            stack: Vec::new(),
        }
    }
}

/// `items` grouped by key in `0..n`: per key its range of the values.
fn group<T: Copy + Default>(
    n: usize,
    items: impl Iterator<Item = (u32, T)> + Clone,
) -> (Vec<u32>, Vec<T>) {
    let mut starts = vec![0u32; n + 1];
    for (key, _) in items.clone() {
        starts[key as usize + 1] += 1;
    }
    for k in 0..n {
        starts[k + 1] += starts[k];
    }
    let mut fill = starts.clone();
    let mut values = vec![T::default(); starts[n] as usize];
    for (key, value) in items {
        values[fill[key as usize] as usize] = value;
        fill[key as usize] += 1;
    }
    (starts, values)
}

/// The backward use liveness of one tracked entity at a time (rustc's
/// per-local liveness trace): from each use back to a definition of the
/// entity, through block starts into predecessors' terminators. A run
/// ends at the entity's latest definition before it in its block (a
/// search of the entity's ascending definitions), and each block is
/// entered at its end and left through its start at most once per
/// entity, so the work is the uses and the blocks the entity is live
/// across with their predecessors, not the live points.
struct Trace {
    /// Per tracked entity, its range of `defs` (ascending points).
    def_starts: Vec<u32>,
    defs: Vec<u32>,
    /// Per tracked entity, its range of `uses` (point, block).
    starts: Vec<u32>,
    uses: Vec<(u32, u32)>,
    /// Per block, its range of `preds`.
    pred: Vec<u32>,
    preds: Vec<u32>,
    /// Per block, the last entity traced into its end, and the last
    /// whose trace left through its start.
    ended: Vec<u32>,
    entered: Vec<u32>,
    stack: Vec<(u32, u32)>,
}

impl Trace {
    /// The points where tracked entity `t` is live, as point intervals.
    fn live(&mut self, cfg: &Cfg, t: u32, runs: &mut Vec<(u32, u32)>) {
        runs.clear();
        let at = t as usize;
        let uses = &self.uses[self.starts[at] as usize..self.starts[at + 1] as usize];
        self.stack.extend(uses.iter().map(|&(p, b)| (b, p)));
        let defs = &self.defs[self.def_starts[at] as usize..self.def_starts[at + 1] as usize];
        while let Some((b, p)) = self.stack.pop() {
            let start = cfg.first[b as usize];
            // A definition at the use's own point follows the use.
            let before = defs.partition_point(|&d| d < p);
            let q = match before.checked_sub(1).map(|i| defs[i]) {
                Some(d) if d >= start => d + 1,
                _ => start,
            };
            runs.push((q, p));
            if q != start || self.entered[b as usize] == t {
                continue;
            }
            self.entered[b as usize] = t;
            let (lo, hi) = (self.pred[b as usize], self.pred[b as usize + 1]);
            for &pred in &self.preds[lo as usize..hi as usize] {
                if self.ended[pred as usize] == t {
                    continue;
                }
                self.ended[pred as usize] = t;
                let end = match cfg.first.get(pred as usize + 1) {
                    Some(&next) => next - 1,
                    None => cfg.points as u32 - 1,
                };
                self.stack.push((pred, end));
            }
        }
        normalize(runs);
    }
}

/// The points `runs` covers.
fn run_points(runs: &[(u32, u32)]) -> u64 {
    runs.iter().map(|&(lo, hi)| u64::from(hi - lo) + 1).sum()
}

/// Sorts `runs` and merges its overlapping or adjacent intervals.
fn normalize(runs: &mut Vec<(u32, u32)>) {
    runs.sort_unstable();
    let mut n = 0;
    for i in 0..runs.len() {
        let (lo, hi) = runs[i];
        if n > 0 && lo <= runs[n - 1].1.saturating_add(1) {
            runs[n - 1].1 = runs[n - 1].1.max(hi);
        } else {
            runs[n] = (lo, hi);
            n += 1;
        }
    }
    runs.truncate(n);
}

/// The 64-point words a row's intervals touch (a sparse bit set's).
fn row_words(row: &[(u32, u32)]) -> usize {
    let mut words = 0;
    let mut last = u32::MAX;
    for &(lo, hi) in row {
        let first = if lo / 64 == last {
            lo / 64 + 1
        } else {
            lo / 64
        };
        if hi / 64 >= first {
            words += (hi / 64 - first + 1) as usize;
        }
        last = hi / 64;
    }
    words
}

/// Propagates requirements `long: short` (`long` holds `short`'s points)
/// among `n` regions to a fixed point; edges of the local region (graph
/// number 1, when `local`) and self edges are skipped. Fails once the
/// retained interval words with a pending merge exceed [`REGION_WORDS`] or
/// the merges' work exceeds [`REGION_WORK`] (their [`crate::names::room`]
/// in a `hosted` unit).
fn propagate(
    regions: &mut Intervals,
    (n, hosted): (usize, bool),
    edges: &[(u32, u32)],
    local: bool,
) -> Result<(), &'static str> {
    let most_words = crate::names::room(hosted, REGION_WORDS) as usize;
    let most_work = crate::names::room(hosted, REGION_WORK);
    // (The words cost a hosted unit nothing: the intervals do.)
    let size = |row: &[(u32, u32)]| match hosted {
        true => row.len(),
        false => row_words(row),
    };
    let mut retained: usize = regions.rows.iter().map(|row| size(row)).sum();
    if retained > most_words {
        return Err(STORAGE_LIMIT);
    }
    let mut work = 0u64;
    let kept = |long: u32, short: u32| long != short && !(local && (long == 1 || short == 1));
    let mut start = vec![0u32; n + 1];
    for &(long, short) in edges {
        if kept(long, short) {
            start[short as usize + 1] += 1;
        }
    }
    for at in 0..n {
        start[at + 1] += start[at];
    }
    let mut fill = start.clone();
    let mut adjacent = vec![0u32; start[n] as usize];
    for &(long, short) in edges {
        if kept(long, short) {
            adjacent[fill[short as usize] as usize] = long;
            fill[short as usize] += 1;
        }
    }
    let mut queued = vec![true; n];
    let mut pending: Vec<u32> = (0..n as u32).rev().collect();
    let mut merged = Vec::new();
    while let Some(short) = pending.pop() {
        queued[short as usize] = false;
        for k in start[short as usize]..start[short as usize + 1] {
            let long = adjacent[k as usize];
            let runs = regions.rows[long as usize].len() + regions.rows[short as usize].len();
            work += runs as u64 + 1;
            if work > most_work {
                return Err(REGION_WORK_LIMIT);
            }
            let before = size(&regions.rows[long as usize]);
            if !regions.union_rows(long as usize, short as usize, &mut merged) {
                continue;
            }
            // The merged row was pending beside the row it replaces.
            let after = size(&regions.rows[long as usize]);
            if retained + after > most_words {
                return Err(STORAGE_LIMIT);
            }
            retained = retained + after - before;
            if !queued[long as usize] {
                queued[long as usize] = true;
                pending.push(long);
            }
        }
    }
    Ok(())
}
