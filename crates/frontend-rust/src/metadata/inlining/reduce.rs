//! What a body shows by itself to have no effect, taken out before it is
//! published: a test that goes one way, a destruction of what was moved, a
//! local that only passes a value on, and a value that nothing uses.

use super::draft::{Draft, list_of, renamed, renamed_kind, targets};
use crate::bodies::{Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind, Term, Value};
use crate::names::{FxMap, NONE};
use crate::types::ty::{TyId, TyKind};
use crate::types::{CastKind, Scalar, Typed};

/// The most often that a body is looked through for what the last look
/// uncovered.
const ROUNDS: u32 = 12;
/// The most statements of a block that is left out of a way through it.
const TEST: usize = 8;

/// The storage a place is in: a local's, or a temporary's.
type Root = u32;
const TEMPORARY: Root = 1 << 31;

/// What is known of a root, in the high bits of a fact's second half.
const GONE: u32 = 0;
/// A field that was moved out, by its ordinal.
const MOVED: u32 = 1 << 30;
/// The variant it is, and one that it is not.
const IS: u32 = 2 << 30;
const NOT: u32 = 3 << 30;
const NUMBER: u32 = (1 << 30) - 1;

/// What is known of the roots on every way to a point, in order.
#[derive(Clone, Default)]
struct Facts(Vec<u64>);

impl Facts {
    fn of(&self, root: Root) -> &[u64] {
        let from = |root: u64| self.0.partition_point(|&f| f >> 32 < root);
        &self.0[from(u64::from(root))..from(u64::from(root) + 1)]
    }

    fn add(&mut self, root: Root, fact: u32) {
        let fact = u64::from(root) << 32 | u64::from(fact);
        if let Err(at) = self.0.binary_search(&fact) {
            self.0.insert(at, fact);
        }
    }

    fn has(&self, root: Root, fact: u32) -> bool {
        let fact = u64::from(root) << 32 | u64::from(fact);
        self.0.binary_search(&fact).is_ok()
    }

    fn forget(&mut self, root: Root) {
        self.0.retain(|&f| f >> 32 != u64::from(root));
    }

    fn meet(&mut self, other: &Facts) {
        self.0.retain(|f| other.0.binary_search(f).is_ok());
    }
}

/// A block, and the one that leads to each ([`Draft::ways`]).
type After<'a> = (u32, &'a [u32]);

/// Which destructions a body has, and of what they may be known.
struct Destroyed {
    /// The roots that are destroyed whole, and whether something may write
    /// to each behind its name.
    roots: FxMap<Root, bool>,
}

impl Draft {
    /// Calls of constructors become the aggregates that they make, and one
    /// of a function that is `quiet` gets no way out by an unwind.
    pub fn construct(&mut self, typed: &Typed, quiet: &dyn Fn(u32) -> bool) {
        let adts = &typed.adts;
        for at in 0..self.blocks.len() {
            for n in 0..self.blocks[at].stmts.len() {
                let StmtKind::Value(v) = self.blocks[at].stmts[n].kind else {
                    continue;
                };
                let Rvalue::Call { callee, args, .. } = self.values[v as usize].rvalue else {
                    continue;
                };
                let Some(def) = self.function(callee) else {
                    continue;
                };
                let variant = (adts.variant_of.get(&def).copied())
                    .filter(|&variant| adts.variants[variant as usize].ctor == def);
                if variant.is_none() && !quiet(def) {
                    continue;
                }
                if self.edge(at as u32, n).is_some()
                    && let Term::Unwind { next, .. } = self.blocks[at].term
                {
                    self.blocks[at].term = Term::Jump(next);
                }
                if let Some(variant) = variant {
                    self.values[v as usize].rvalue = Rvalue::Aggregate { variant, args };
                }
            }
        }
    }

    /// Takes out what has no effect.
    pub fn simplify(&mut self, typed: &mut Typed) {
        self.pass_on(typed);
        let mut order = Vec::new();
        let mut order_valid = false;
        for _ in 0..ROUNDS {
            order = self.straighten(typed);
            let changed = self.settle_drops(typed, &order)
                | self.forward(&order)
                | self.forward_within(typed, &order)
                | self.thread(typed, &order);
            if !changed {
                order_valid = true;
                break;
            }
        }
        self.pass_on(typed);
        if !order_valid {
            order = self.reached(true);
        }
        self.sweep(typed, &order);
    }

    /// Makes a value that is another one again, of the same type, that one,
    /// and casts a pointer once.
    fn pass_on(&mut self, typed: &mut Typed) {
        const CAST: CastKind = CastKind::PointerToPointer;
        for v in 0..self.values.len() {
            let Value { ty, rvalue } = self.values[v];
            let of = match rvalue {
                Rvalue::Constrain(of)
                | Rvalue::Cast {
                    kind: CastKind::IntegerToInteger,
                    value: of,
                } => of,
                Rvalue::Cast { kind: CAST, value } => match self.values[self.is(value) as usize] {
                    Value {
                        rvalue: Rvalue::Cast { kind: CAST, value },
                        ..
                    } => {
                        self.values[v].rvalue = Rvalue::Cast { kind: CAST, value };
                        value
                    }
                    _ => value,
                },
                // `&*p`
                Rvalue::Borrow(Place::Projection(p)) => match self.projections[p as usize] {
                    Projection {
                        base: Place::Temporary(of),
                        kind: ProjKind::Deref { .. },
                        ..
                    } => of,
                    _ => continue,
                },
                _ => continue,
            };
            let of = self.is(of);
            if self.same[v] == v as u32 && same(typed, ty, self.values[of as usize].ty) {
                self.same[v] = of;
            }
        }
        let same = &self.same;
        for part in &mut self.blocks {
            (part.stmts).retain(|s| !matches!(s.kind, StmtKind::Value(v) if same[v as usize] != v));
        }
    }

    /// Joins the blocks that execution passes one after the other, returning
    /// the reachable block order after straightening.
    fn straighten(&mut self, typed: &Typed) -> Vec<u32> {
        for at in 0..self.blocks.len() {
            let part = &self.blocks[at];
            let destroys = |s: &Stmt| matches!(s.kind, StmtKind::Drop { .. });
            let term = match part.term {
                // Nothing before the point unwinds.
                Term::Cleanup { next, .. } if !part.stmts.iter().any(destroys) => Term::Jump(next),
                Term::FalseEdge { real, .. } => Term::Jump(real),
                Term::Branch { cond, then, els } => match self.known(typed, cond, None) {
                    Some(true) => Term::Jump(then),
                    Some(false) => Term::Jump(els),
                    None => part.term,
                },
                term => term,
            };
            self.blocks[at].term = term;
        }
        if self.blocks.len() <= 1 {
            return if self.blocks.is_empty() {
                Vec::new()
            } else {
                vec![0]
            };
        }
        // An empty block is where it goes, and one that execution does not
        // reach is no way to go.
        for at in 0..self.blocks.len() {
            let mut term = self.blocks[at].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                *to = self.passed(*to);
            }
            if let Term::Branch { then, els, .. } = term {
                let never = |to: u32| {
                    let part = &self.blocks[to as usize];
                    part.stmts.is_empty() && matches!(part.term, Term::Unreachable)
                };
                if then == els || never(els) {
                    term = Term::Jump(then);
                } else if never(then) {
                    term = Term::Jump(els);
                }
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
        let mut merged = false;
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
                merged = true;
            }
        }
        if merged { self.reached(true) } else { order }
    }

    /// The truth of condition `v`, where the body says it: after a block, for
    /// what a local holds then.
    fn known(&self, typed: &Typed, v: u32, after: Option<After<'_>>) -> Option<bool> {
        let held = |l: u32| self.stored_by(after?.0, l);
        match self.values[self.is(v) as usize].rvalue {
            Rvalue::Scalar(at) => match self.scalars[at as usize] {
                Scalar::Bool(known) => Some(known),
                _ => None,
            },
            Rvalue::Unary {
                negate: false,
                operand,
                ..
            } => self.known(typed, operand, after).map(|known| !known),
            Rvalue::Read(Place::Local(l)) => {
                let stored = held(l)?;
                let known = self.known(typed, stored, None);
                known.or_else(|| self.tested(after?, stored))
            }
            Rvalue::IsVariant { variant, place } => {
                let mut value = match place {
                    Place::Local(l) => held(l)?,
                    Place::Temporary(v) => self.is(v),
                    _ => return None,
                };
                if let Rvalue::Read(Place::Local(l)) = self.values[value as usize].rvalue {
                    value = held(l)?;
                }
                match self.values[value as usize].rvalue {
                    Rvalue::Aggregate { variant: made, .. } => {
                        Some(ordinal(typed, made)? == ordinal(typed, variant)?)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The truth of condition `v` in block `at`, if its one way in is a test
    /// of it.
    fn tested(&self, (at, ways): After<'_>, v: u32) -> Option<bool> {
        match self.blocks.get(ways[at as usize] as usize)?.term {
            Term::Branch { cond, then, els } if then != els && self.is(cond) == v => {
                Some(then == at)
            }
            _ => None,
        }
    }

    /// The block that leads to each of those in `order`, or [`NONE`] where
    /// several do.
    fn ways(&self, order: &[u32]) -> Vec<u32> {
        let mut ways = vec![NONE - 1; self.blocks.len()];
        ways[0] = NONE;
        for &at in order {
            let mut term = self.blocks[at as usize].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                let from = &mut ways[*to as usize];
                *from = if *from == NONE - 1 { at } else { NONE };
            }
        }
        ways
    }

    /// The value that block `at` leaves in local `l`, if it stores it whole.
    fn stored_by(&self, at: u32, l: u32) -> Option<u32> {
        let stmts = self.blocks[at as usize].stmts.iter().rev();
        for s in stmts {
            match s.kind {
                StmtKind::Store {
                    place: Place::Local(to),
                    value,
                } if to == l => return Some(self.is(value)),
                StmtKind::Store { place, .. } if self.root(place) == Some(l) => return None,
                StmtKind::Live(to) | StmtKind::Dead(to) if to == l => return None,
                _ => {}
            }
        }
        None
    }

    /// The locals whose storage nothing but their own reads and stores is
    /// after: none borrows or destroys them, or stores a part.
    fn private(&self, order: &[u32]) -> Vec<bool> {
        let mut private: Vec<bool> = (self.locals.iter())
            .map(|l| !matches!(l.role, Role::Parameter(_)))
            .collect();
        if !private.iter().any(|&p| p) {
            return private;
        }
        let mut shared = |root: Option<Root>| {
            if let Some(local) = root.and_then(|l| private.get_mut(l as usize)) {
                *local = false;
            }
        };
        for &at in order {
            for s in &self.blocks[at as usize].stmts {
                match s.kind {
                    StmtKind::Value(v) => {
                        if let Rvalue::Borrow(place) = self.values[v as usize].rvalue {
                            shared(self.root(place));
                        }
                    }
                    StmtKind::Store {
                        place: Place::Local(_),
                        ..
                    } => {}
                    StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => {
                        shared(self.root(place));
                    }
                    StmtKind::Select { proj, .. } => shared(self.root(Place::Projection(proj))),
                    _ => {}
                }
            }
        }
        for view in &self.view_binds {
            shared(self.root(view.place));
            shared(Some(view.view));
            shared(Some(view.binding));
        }
        private
    }

    /// Makes what a block reads of a local that it stored before, or of an
    /// aggregate, the value that is there. Whether there was any.
    fn forward_within(&mut self, typed: &mut Typed, order: &[u32]) -> bool {
        let private = self.private(order);
        let mut destroyed = vec![false; self.values.len()];
        for &at in order {
            for s in &self.blocks[at as usize].stmts {
                if let StmtKind::Drop {
                    place: Place::Temporary(v),
                    ..
                } = s.kind
                {
                    destroyed[self.is(v) as usize] = true;
                }
            }
        }
        let mut changed = false;
        // What each local holds, by the last block that stored it.
        let mut held = vec![(NONE, NONE); self.locals.len()];
        for &at in order {
            let mut stmts = std::mem::take(&mut self.blocks[at as usize].stmts);
            stmts.retain(|s| {
                match s.kind {
                    StmtKind::Store {
                        place: Place::Local(l),
                        value,
                    } if private[l as usize] => held[l as usize] = (at, self.is(value)),
                    StmtKind::Live(l) | StmtKind::Dead(l) => held[l as usize] = (NONE, NONE),
                    StmtKind::Value(v) => {
                        let within = |place: Place| match place {
                            Place::Local(l) => {
                                Some(held[l as usize]).filter(|h| h.0 == at).map(|h| h.1)
                            }
                            Place::Temporary(t) => {
                                Some(self.is(t)).filter(|&t| !destroyed[t as usize])
                            }
                            _ => None,
                        };
                        let is = match self.values[v as usize].rvalue {
                            Rvalue::Read(place @ Place::Local(_)) => within(place),
                            Rvalue::Read(Place::Projection(p)) => {
                                let p = self.projections[p as usize];
                                within(p.base).and_then(|of| self.field(typed, of, p.kind))
                            }
                            _ => None,
                        };
                        if let Some(is) = is.filter(|&is| {
                            let ty = |v: u32| self.values[v as usize].ty;
                            same(typed, ty(v), ty(is))
                        }) {
                            self.same[v as usize] = is;
                            changed = true;
                            return false;
                        }
                    }
                    _ => {}
                }
                true
            });
            self.blocks[at as usize].stmts = stmts;
        }
        self.unread(order, &private) | changed
    }

    /// The operand that field `kind` of aggregate `v` was made of.
    fn field(&self, typed: &Typed, v: u32, kind: ProjKind) -> Option<u32> {
        let (Rvalue::Aggregate { variant, args }, ProjKind::Field(field)) =
            (self.values[v as usize].rvalue, kind)
        else {
            return None;
        };
        let first = match variant {
            NONE => 0,
            _ => {
                let adts = &typed.adts;
                let variant = adts.variants.get(variant as usize)?;
                let record = adts.adts[variant.adt as usize];
                if record.is_union {
                    return None;
                }
                variant.first - adts.variants[record.first as usize].first
            }
        };
        let at = field.checked_sub(first)?;
        let args = args as usize;
        (at < self.args[args]).then(|| self.is(self.args[args + 1 + at as usize]))
    }

    /// Drops the stores of the `private` locals that nothing reads.
    fn unread(&mut self, order: &[u32], private: &[bool]) -> bool {
        let mut read = vec![false; self.locals.len()];
        let mut mark = |place: Place| {
            if let Some(local) = (self.root(place)).and_then(|l| read.get_mut(l as usize)) {
                *local = true;
            }
        };
        // A pointer that a local holds is read by what is behind it.
        for p in &self.projections {
            mark(p.base);
        }
        for &at in order {
            for s in &self.blocks[at as usize].stmts {
                if let StmtKind::Value(v) = s.kind {
                    renamed(self.values[v as usize].rvalue, &mut |v| v, &mut |place| {
                        mark(place);
                        place
                    });
                }
            }
        }
        let mut changed = false;
        for &at in order {
            self.blocks[at as usize].stmts.retain(|s| match s.kind {
                StmtKind::Store {
                    place: Place::Local(l),
                    ..
                }
                | StmtKind::Live(l)
                | StmtKind::Dead(l)
                    if private[l as usize] && !read[l as usize] =>
                {
                    changed = true;
                    false
                }
                _ => true,
            });
        }
        changed
    }

    /// Sends a block that stores what the next one tests on to where that
    /// goes. Whether there was any.
    fn thread(&mut self, typed: &Typed, order: &[u32]) -> bool {
        if order.len() <= 1 {
            return false;
        }
        let tests = |d: &Draft, at: u32| {
            let part = &d.blocks[at as usize];
            matches!(part.term, Term::Branch { .. }) && part.stmts.len() <= TEST
        };
        if !order.iter().any(|&at| tests(self, at)) {
            return false;
        }
        let mut changed = self.keep_tested(order);
        let uses = self.uses(order);
        let mut ways = self.ways(order);
        for &at in order {
            let Term::Jump(to) = self.blocks[at as usize].term else {
                continue;
            };
            if to == at || !tests(self, to) {
                continue;
            }
            let Term::Branch { cond, then, els } = self.blocks[to as usize].term else {
                continue;
            };
            // Nothing else uses what the test evaluates.
            let own = |s: &Stmt| match s.kind {
                StmtKind::Value(v) => self.idle_or_read(v) && uses[v as usize] == Some(to),
                StmtKind::Dead(_) => true,
                _ => false,
            };
            if !self.blocks[to as usize].stmts.iter().all(own) {
                continue;
            }
            let Some(known) = self.known(typed, cond, Some((at, &ways))) else {
                continue;
            };
            let next = if known { then } else { els };
            ways[next as usize] = NONE;
            let ends: Vec<Stmt> = (self.blocks[to as usize].stmts.iter())
                .filter(|s| matches!(s.kind, StmtKind::Dead(_)))
                .copied()
                .collect();
            let part = &mut self.blocks[at as usize];
            part.stmts.extend(ends);
            part.term = Term::Jump(next);
            changed = true;
        }
        changed
    }

    fn idle_or_read(&self, v: u32) -> bool {
        matches!(
            self.values[v as usize].rvalue,
            Rvalue::Read(Place::Local(_))
                | Rvalue::IsVariant { .. }
                | Rvalue::Scalar(_)
                | Rvalue::Unary { negate: false, .. }
        )
    }

    /// The one block that uses each value, but for one that several use or
    /// that a place is in.
    fn uses(&self, order: &[u32]) -> Vec<Option<u32>> {
        let mut uses: Vec<Option<u32>> = vec![None; self.values.len()];
        let mut several = vec![false; self.values.len()];
        let mut mark = |v: u32, at: Option<u32>| {
            let v = self.is(v) as usize;
            match at {
                Some(at) if !several[v] && uses[v].is_none_or(|known| known == at) => {
                    uses[v] = Some(at);
                }
                _ => (uses[v], several[v]) = (None, true),
            }
        };
        for p in &self.projections {
            if let Place::Temporary(v) = p.base {
                mark(v, None);
            }
            p.kind.operands().for_each(|v| mark(v, None));
        }
        for &at in order {
            let part = &self.blocks[at as usize];
            for s in &part.stmts {
                match s.kind {
                    StmtKind::Value(v) => {
                        let rvalue = self.values[v as usize].rvalue;
                        let mut places = Vec::new();
                        renamed(
                            rvalue,
                            &mut |v| {
                                mark(v, Some(at));
                                v
                            },
                            &mut |place| {
                                places.push(place);
                                place
                            },
                        );
                        for place in places {
                            if let Place::Temporary(v) = place {
                                mark(v, Some(at));
                            }
                        }
                        if let Some(list) = list_of(rvalue) {
                            let list = list as usize;
                            let args = &self.args[list + 1..=list + self.args[list] as usize];
                            args.iter().for_each(|&v| mark(v, Some(at)));
                        }
                    }
                    StmtKind::Store { place, value } => {
                        mark(value, Some(at));
                        if let Place::Temporary(v) = place {
                            mark(v, Some(at));
                        }
                    }
                    StmtKind::Drop {
                        place: Place::Temporary(v),
                        ..
                    } => mark(v, Some(at)),
                    _ => {}
                }
            }
            match part.term {
                Term::Branch { cond: v, .. } => mark(v, Some(at)),
                Term::Return(v) if v != NONE => mark(v, Some(at)),
                _ => {}
            }
        }
        for view in &self.view_binds {
            if let Place::Temporary(v) = view.place {
                mark(v, None);
            }
        }
        uses
    }

    /// Where the ways out of a `match` meet at a test of its result, whose
    /// parts are read after that, reads them from the result's local. (Each
    /// way knows what it stored there.) Whether there was any.
    fn keep_tested(&mut self, order: &[u32]) -> bool {
        let private = self.private(order);
        // Where each local is read whole and by which value, and whether
        // every store of it goes on there.
        let mut reads = vec![(NONE, NONE); self.locals.len()];
        let mut apart = vec![false; self.locals.len()];
        for &at in order {
            for s in &self.blocks[at as usize].stmts {
                if let StmtKind::Value(v) = s.kind
                    && let Rvalue::Read(Place::Local(l)) = self.values[v as usize].rvalue
                {
                    match reads[l as usize] {
                        (NONE, _) => reads[l as usize] = (at, v),
                        _ => apart[l as usize] = true,
                    }
                }
            }
        }
        for &at in order {
            let part = &self.blocks[at as usize];
            for s in &part.stmts {
                if let StmtKind::Store {
                    place: Place::Local(l),
                    ..
                } = s.kind
                    && !matches!(part.term, Term::Jump(to) if to == reads[l as usize].0)
                {
                    apart[l as usize] = true;
                }
            }
        }
        // A value that is used as such, not by its parts.
        let mut whole = vec![false; self.values.len()];
        let mut tested = vec![false; self.values.len()];
        let mut mark = |v: u32| whole[self.is(v) as usize] = true;
        for p in &self.projections {
            p.kind.operands().for_each(&mut mark);
        }
        for &at in order {
            let part = &self.blocks[at as usize];
            for s in &part.stmts {
                match s.kind {
                    StmtKind::Value(v) => {
                        let rvalue = self.values[v as usize].rvalue;
                        renamed(
                            rvalue,
                            &mut |v| {
                                mark(v);
                                v
                            },
                            &mut |p| p,
                        );
                        if let Rvalue::IsVariant {
                            place: Place::Temporary(of),
                            ..
                        } = rvalue
                            && matches!(part.term, Term::Branch { cond, .. } if self.is(cond) == v)
                        {
                            tested[self.is(of) as usize] = true;
                        }
                        if let Some(list) = list_of(rvalue) {
                            let list = list as usize;
                            let args = &self.args[list + 1..=list + self.args[list] as usize];
                            args.iter().for_each(|&v| mark(v));
                        }
                    }
                    StmtKind::Store { value, .. } => mark(value),
                    _ => {}
                }
            }
            match part.term {
                Term::Branch { cond: v, .. } => mark(v),
                Term::Return(v) if v != NONE => mark(v),
                _ => {}
            }
        }
        for view in &self.view_binds {
            if let Place::Temporary(v) = view.place {
                mark(v);
            }
        }
        let mut local_of = vec![NONE; self.values.len()];
        for (l, &(_, v)) in reads.iter().enumerate() {
            if v != NONE && private[l] && !apart[l] && tested[v as usize] && !whole[v as usize] {
                local_of[v as usize] = l as u32;
            }
        }
        if local_of.iter().all(|&l| l == NONE) {
            return false;
        }
        let place = |d: &Draft, place: Place| match place {
            Place::Temporary(v) => match local_of[d.is(v) as usize] {
                NONE => place,
                l => Place::Local(l),
            },
            place => place,
        };
        for v in 0..self.values.len() {
            let rvalue = self.values[v].rvalue;
            self.values[v].rvalue = renamed(rvalue, &mut |v| v, &mut |p| place(self, p));
        }
        for p in 0..self.projections.len() {
            self.projections[p].base = place(self, self.projections[p].base);
        }
        for &at in order {
            let mut stmts = std::mem::take(&mut self.blocks[at as usize].stmts);
            stmts.retain_mut(|s| match &mut s.kind {
                StmtKind::Value(v) => local_of[*v as usize] == NONE,
                // Its storage lasts as long as its parts are read.
                StmtKind::Dead(l) => match reads[*l as usize].1 {
                    NONE => true,
                    v => local_of[v as usize] == NONE,
                },
                StmtKind::Store { place: to, .. } | StmtKind::Drop { place: to, .. } => {
                    *to = place(self, *to);
                    true
                }
                _ => true,
            });
            self.blocks[at as usize].stmts = stmts;
        }
        true
    }

    /// The storage that `place` is in, unless it is behind a pointer.
    fn root(&self, mut place: Place) -> Option<Root> {
        loop {
            match place {
                Place::Local(l) => return Some(l),
                Place::Temporary(v) => return Some(self.is(v) | TEMPORARY),
                Place::Static(_) => return None,
                Place::Projection(p) => {
                    let p = self.projections[p as usize];
                    if matches!(p.kind, ProjKind::Deref { .. }) {
                        return None;
                    }
                    place = p.base;
                }
            }
        }
    }

    /// The root that `place` is the whole of.
    fn whole_root(&self, place: Place) -> Option<Root> {
        match place {
            Place::Local(l) => Some(l),
            Place::Temporary(v) => Some(self.is(v) | TEMPORARY),
            _ => None,
        }
    }

    fn root_ty(&self, root: Root) -> TyId {
        match root & TEMPORARY {
            0 => self.locals[root as usize].ty,
            _ => self.values[(root & !TEMPORARY) as usize].ty,
        }
    }

    /// Drops the destructions that nothing is left for on every way there:
    /// of what was moved out of, whole or by all its fields, or is a variant
    /// that holds nothing. Whether there were any. A value that is read
    /// either moves or is of a type that nothing destroys.
    fn settle_drops(&mut self, typed: &Typed, order: &[u32]) -> bool {
        let mut destroyed = Destroyed {
            roots: FxMap::default(),
        };
        let stmts = |d: &Draft, at: u32| 0..d.blocks[at as usize].stmts.len();
        for &at in order {
            for n in stmts(self, at) {
                if let StmtKind::Drop { place, .. } = self.blocks[at as usize].stmts[n].kind
                    && let Some(root) = self.whole_root(place)
                {
                    destroyed.roots.insert(root, false);
                }
            }
        }
        if destroyed.roots.is_empty() {
            return false;
        }
        for &at in order {
            for n in stmts(self, at) {
                if let StmtKind::Value(v) = self.blocks[at as usize].stmts[n].kind
                    && let Rvalue::Borrow(place) = self.values[v as usize].rvalue
                    && let Some(root) = self.root(place)
                    && let Some(written) = destroyed.roots.get_mut(&root)
                {
                    *written = true;
                }
            }
        }
        let mut known: Vec<Option<Facts>> = Vec::new();
        known.resize_with(self.blocks.len(), || None);
        known[0] = Some(Facts::default());
        // Nothing is known at a block that a later one leads back to.
        let mut place = vec![u32::MAX; self.blocks.len()];
        for (n, &at) in order.iter().enumerate() {
            place[at as usize] = n as u32;
        }
        for (n, &at) in order.iter().enumerate() {
            let mut term = self.blocks[at as usize].term;
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                if place[*to as usize] <= n as u32 {
                    known[*to as usize] = Some(Facts::default());
                }
            }
        }
        let mut changed = false;
        for &at in order {
            let mut facts = known[at as usize].take().unwrap_or_default();
            let mut stmts = std::mem::take(&mut self.blocks[at as usize].stmts);
            stmts.retain(|s| {
                let kept = self.follow(typed, &destroyed, &mut facts, s.kind);
                changed |= !kept;
                kept
            });
            self.blocks[at as usize].stmts = stmts;
            let mut leave = |to: u32, facts: &Facts| match &mut known[to as usize] {
                Some(known) => known.meet(facts),
                unset => *unset = Some(facts.clone()),
            };
            let mut term = self.blocks[at as usize].term;
            if let Term::Branch { cond, then, els } = term
                && let Rvalue::IsVariant { variant, place } =
                    self.values[self.is(cond) as usize].rvalue
                && let Some(root) = self.whole_root(place)
                && destroyed.roots.get(&root) == Some(&false)
            {
                for (to, fact) in [(then, IS), (els, NOT)] {
                    let mut facts = facts.clone();
                    if let Some(at) = ordinal(typed, variant) {
                        facts.add(root, fact | at & NUMBER);
                    }
                    self.close(typed, &destroyed, &mut facts, root);
                    leave(to, &facts);
                }
                continue;
            }
            let (taken, unwound) = targets(&mut term);
            for to in taken.into_iter().chain(unwound).flatten() {
                leave(*to, &facts);
            }
        }
        changed
    }

    /// Follows the facts through a statement; whether it has an effect.
    fn follow(
        &self,
        typed: &Typed,
        destroyed: &Destroyed,
        facts: &mut Facts,
        stmt: StmtKind,
    ) -> bool {
        let forget = |facts: &mut Facts, place: Place| {
            if let Some(root) = self.root(place) {
                facts.forget(root);
            }
        };
        match stmt {
            StmtKind::Value(v) => {
                facts.forget(v | TEMPORARY);
                match self.values[v as usize].rvalue {
                    Rvalue::Read(place) => match (self.whole_root(place), place) {
                        (Some(root), _) if destroyed.roots.contains_key(&root) => {
                            facts.add(root, GONE);
                        }
                        (None, Place::Projection(p)) => {
                            let p = self.projections[p as usize];
                            if let (Some(root), ProjKind::Field(field)) =
                                (self.whole_root(p.base), p.kind)
                                && destroyed.roots.contains_key(&root)
                            {
                                facts.add(root, MOVED | field);
                                self.close(typed, destroyed, facts, root);
                            }
                        }
                        _ => {}
                    },
                    Rvalue::Borrow(place) => forget(facts, place),
                    _ => {}
                }
            }
            StmtKind::Store { place, value } => {
                forget(facts, place);
                let value = self.values[self.is(value) as usize].rvalue;
                if let (Place::Local(l), Rvalue::Aggregate { variant, .. }) = (place, value)
                    && destroyed.roots.get(&l) == Some(&false)
                    && let Some(at) = ordinal(typed, variant)
                {
                    facts.add(l, IS | at & NUMBER);
                    self.close(typed, destroyed, facts, l);
                }
            }
            StmtKind::Dead(l) => facts.forget(l),
            StmtKind::Live(l) => {
                facts.forget(l);
                // Nothing is in it yet, but for a parameter.
                let parameter = matches!(self.locals[l as usize].role, Role::Parameter(_));
                if !parameter && destroyed.roots.contains_key(&l) {
                    facts.add(l, GONE);
                }
            }
            StmtKind::Drop { place, .. } => {
                let ty = match place {
                    Place::Projection(p) => self.projections[p as usize].ty,
                    Place::Static(_) => return true,
                    _ => self.root_ty(self.whole_root(place).expect("a root")),
                };
                let gone = self
                    .whole_root(place)
                    .is_some_and(|root| facts.has(root, GONE));
                return !gone && holds(typed, ty);
            }
            _ => {}
        }
        true
    }

    /// The declaration of the type of `root`, if values are destroyed by
    /// their fields.
    fn record(&self, typed: &Typed, root: Root) -> Option<crate::types::adt::Adt> {
        let TyKind::Adt { def, .. } = typed.types.kind(self.root_ty(root)) else {
            return None;
        };
        let adts = &typed.adts;
        let record = adts.adts[*adts.of_def.get(&def)? as usize];
        let fields = record.drop == NONE && !record.is_union && def != adts.manually_drop;
        fields.then_some(record)
    }

    /// Notes that nothing is left of `root` where its known variant has no
    /// field left that anything destroys.
    fn close(&self, typed: &Typed, destroyed: &Destroyed, facts: &mut Facts, root: Root) {
        let Some(record) = self.record(typed, root) else {
            return;
        };
        let has = |kind: u32| {
            let known = facts.of(root).iter().map(|&f| f as u32);
            known
                .filter(move |f| f & !NUMBER == kind)
                .map(|f| f & NUMBER)
        };
        // Something else may have made another variant of one that is
        // borrowed.
        let written = destroyed.roots.get(&root) != Some(&false);
        let variant = match record.count {
            1 => 0,
            _ if written => return,
            count => match has(IS).next() {
                Some(variant) => variant,
                None if has(NOT).count() as u32 + 1 == count => {
                    let ruled_out = |v: &u32| has(NOT).any(|n| n == *v);
                    (0..count).find(|v| !ruled_out(v)).unwrap_or(0)
                }
                None => return,
            },
        };
        let adts = &typed.adts;
        let Some(variant) =
            (variant < record.count).then(|| adts.variants[(record.first + variant) as usize])
        else {
            return;
        };
        let start = adts.variants[record.first as usize].first;
        let TyKind::Adt { targs, .. } = typed.types.kind(self.root_ty(root)) else {
            return;
        };
        let left = (variant.first..variant.first + variant.count).any(|field| {
            let mut ty = adts.fields[field as usize].ty;
            if let TyKind::Param { index, .. } = typed.types.kind(ty)
                && let Some(&arg) = typed.types.list(targs).get(index as usize)
            {
                ty = arg;
            }
            holds(typed, ty) && !facts.has(root, MOVED | (field - start))
        });
        if !left {
            facts.add(root, GONE);
        }
    }

    /// Makes a local that is stored once, by the block that makes the
    /// value, and never borrowed or destroyed, that value. Whether there
    /// was any.
    fn forward(&mut self, order: &[u32]) -> bool {
        if !self.view_binds.is_empty()
            || !self
                .locals
                .iter()
                .any(|l| !matches!(l.role, Role::Parameter(_)))
        {
            return false;
        }
        /// What a local is: not stored yet, one value or storage.
        #[derive(Clone, Copy, PartialEq)]
        enum Holds {
            Nothing,
            Value(u32),
            Storage,
        }
        let parameter = |l: &crate::bodies::Local| match l.role {
            Role::Parameter(_) => Holds::Storage,
            _ => Holds::Nothing,
        };
        let mut locals: Vec<Holds> = self.locals.iter().map(parameter).collect();
        let mut made = vec![NONE; self.values.len()];
        let count = self.locals.len();
        let keep = |locals: &mut Vec<Holds>, root: Option<Root>| {
            if let Some(l) = root.filter(|&l| (l as usize) < count) {
                locals[l as usize] = Holds::Storage;
            }
        };
        for &at in order {
            for s in &self.blocks[at as usize].stmts {
                match s.kind {
                    StmtKind::Value(v) => {
                        made[v as usize] = at;
                        match self.values[v as usize].rvalue {
                            Rvalue::Borrow(place) => keep(&mut locals, self.root(place)),
                            Rvalue::Asm(_) => return false,
                            _ => {}
                        }
                    }
                    StmtKind::Store {
                        place: Place::Local(l),
                        value,
                    } => {
                        let value = self.is(value);
                        let local = &mut locals[l as usize];
                        *local = match *local {
                            Holds::Nothing if made[value as usize] == at => Holds::Value(value),
                            _ => Holds::Storage,
                        };
                    }
                    StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => {
                        keep(&mut locals, self.root(place));
                    }
                    StmtKind::Select { proj, .. } => {
                        keep(&mut locals, self.root(Place::Projection(proj)));
                    }
                    StmtKind::GuardStart => return false,
                    _ => {}
                }
            }
        }
        let value = |l: u32| match locals[l as usize] {
            Holds::Value(v) => Some(v),
            _ => None,
        };
        if !(0..count).any(|l| value(l as u32).is_some()) {
            return false;
        }
        let mut place = |place: Place| match place {
            Place::Local(l) => value(l).map_or(place, Place::Temporary),
            place => place,
        };
        for (v, &at) in made.iter().enumerate() {
            match self.values[v].rvalue {
                Rvalue::Read(Place::Local(l)) if let Some(held) = value(l) => {
                    // A read that nothing reaches may come before the store.
                    if at != NONE {
                        self.same[v] = held;
                    }
                }
                rvalue => self.values[v].rvalue = renamed(rvalue, &mut |v| v, &mut place),
            }
        }
        for p in &mut self.projections {
            p.base = place(p.base);
            p.kind = renamed_kind(p.kind, &mut |v| v);
        }
        let same = &self.same;
        for part in &mut self.blocks {
            part.stmts.retain(|s| match s.kind {
                StmtKind::Value(v) => same[v as usize] == v,
                StmtKind::Live(l)
                | StmtKind::Dead(l)
                | StmtKind::Store {
                    place: Place::Local(l),
                    ..
                } => value(l).is_none(),
                _ => true,
            });
        }
        true
    }

    /// Takes out the values and projections that nothing uses and that do
    /// nothing else.
    fn sweep(&mut self, typed: &Typed, order: &[u32]) {
        let mut used = Used {
            draft: self,
            values: vec![false; self.values.len()],
            projections: vec![false; self.projections.len()],
            work: Vec::new(),
        };
        for &at in order {
            let part = &self.blocks[at as usize];
            for s in &part.stmts {
                match s.kind {
                    StmtKind::Value(v) if !self.idle(typed, v) => used.value(v),
                    StmtKind::Project(p)
                        if (self.projections[p as usize].kind.operands().next()).is_some() =>
                    {
                        used.projection(p);
                    }
                    StmtKind::Select { proj, .. } => used.projection(proj),
                    StmtKind::Store { place, value } => {
                        used.place(place);
                        used.value(value);
                    }
                    StmtKind::Drop { place, .. } => used.place(place),
                    _ => {}
                }
            }
            match part.term {
                Term::Branch { cond: v, .. } | Term::Return(v) if v != NONE => used.value(v),
                _ => {}
            }
        }
        for view in &self.view_binds {
            used.place(view.place);
        }
        while let Some(v) = used.work.pop() {
            used.operands(v);
        }
        let (values, projections) = (used.values, used.projections);
        for part in &mut self.blocks {
            part.stmts.retain(|s| match s.kind {
                StmtKind::Value(v) => values[v as usize],
                StmtKind::Project(p) => projections[p as usize],
                _ => true,
            });
        }
    }

    /// Whether evaluating value `v` does nothing but make it. One that is
    /// read out of a place may have been moved out.
    fn idle(&self, typed: &Typed, v: u32) -> bool {
        use crate::syntax::BinOp;
        let Value { ty, rvalue } = self.values[v as usize];
        match rvalue {
            Rvalue::Unit
            | Rvalue::Function(_)
            | Rvalue::Scalar(_)
            | Rvalue::Text(_)
            | Rvalue::Constrain(_)
            | Rvalue::Reify(_)
            | Rvalue::Borrow(_)
            | Rvalue::IsVariant { .. }
            | Rvalue::Len(_)
            | Rvalue::Aggregate { .. }
            | Rvalue::Cast { .. }
            | Rvalue::Unary { negate: false, .. } => true,
            Rvalue::Binary { op, .. } => matches!(
                op,
                BinOp::Eq
                    | BinOp::Ne
                    | BinOp::Lt
                    | BinOp::Le
                    | BinOp::Gt
                    | BinOp::Ge
                    | BinOp::BitAnd
                    | BinOp::BitOr
                    | BinOp::BitXor
            ),
            Rvalue::Read(_) => !holds(typed, ty),
            _ => false,
        }
    }
}

/// The number of `variant` among those of its type.
fn ordinal(typed: &Typed, variant: u32) -> Option<u32> {
    let adts = &typed.adts;
    let record = adts.variants.get(variant as usize)?.adt;
    Some(variant - adts.adts[record as usize].first)
}

/// Whether the types are the same up to their lifetimes.
fn same(typed: &mut Typed, a: TyId, b: TyId) -> bool {
    a == b || typed.types.erase_regions(a) == typed.types.erase_regions(b)
}

/// Whether a value of `ty` may hold something to destroy.
fn holds(typed: &Typed, ty: TyId) -> bool {
    match typed.types.kind(ty) {
        TyKind::Never
        | TyKind::Prim(_)
        | TyKind::Pointer { .. }
        | TyKind::Reference { .. }
        | TyKind::Function { .. }
        | TyKind::FnItem { .. } => false,
        TyKind::Tuple(list) => typed.types.list(list).iter().any(|&t| holds(typed, t)),
        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
            holds(typed, elem)
        }
        _ => true,
    }
}

/// The values and projections found to be used, and those whose operands are
/// still to be seen.
struct Used<'a> {
    draft: &'a Draft,
    values: Vec<bool>,
    projections: Vec<bool>,
    work: Vec<u32>,
}

impl Used<'_> {
    fn value(&mut self, v: u32) {
        let v = self.draft.is(v);
        if !std::mem::replace(&mut self.values[v as usize], true) {
            self.work.push(v);
        }
    }

    fn place(&mut self, place: Place) {
        match place {
            Place::Temporary(v) => self.value(v),
            Place::Projection(p) => self.projection(p),
            Place::Local(_) | Place::Static(_) => {}
        }
    }

    fn projection(&mut self, mut p: u32) {
        while !std::mem::replace(&mut self.projections[p as usize], true) {
            let Projection { base, kind, .. } = self.draft.projections[p as usize];
            kind.operands().for_each(|v| self.value(v));
            match base {
                Place::Projection(base) => p = base,
                base => return self.place(base),
            }
        }
    }

    fn operands(&mut self, v: u32) {
        let rvalue = self.draft.values[v as usize].rvalue;
        let (mut values, mut places) = (Vec::new(), Vec::new());
        renamed(
            rvalue,
            &mut |v| {
                values.push(v);
                v
            },
            &mut |p| {
                places.push(p);
                p
            },
        );
        values.into_iter().for_each(|v| self.value(v));
        places.into_iter().for_each(|p| self.place(p));
        if let Some(at) = list_of(rvalue) {
            let at = at as usize;
            let count = self.draft.args[at] as usize;
            for n in at + 1..=at + count {
                self.value(self.draft.args[n]);
            }
        }
    }
}
