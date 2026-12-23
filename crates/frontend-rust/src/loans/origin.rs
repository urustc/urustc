//! Where a loan's pointer came from, for the loans view: a loan of what
//! a pointer leads to also ends where a new value replaces what the
//! pointer came from (the loan check handout: "Retire loans through the
//! replaced temporary", "Overwriting a local ends the loans reached
//! through a reference it held"). No access can meet such a loan any
//! more: its pointer is a temporary read once, or a local that every
//! store sets from the replaced value, so it is unset until then. A
//! proof without the view runs without these ends.
//!
//! A pointer comes from every store of the local it is read from, from
//! the operand of the aggregate it is a field of, from the pointer a
//! reborrow goes through and from each argument whose lifetime a call
//! gives its result. All of its origins must agree.

use super::flow::Body;
use super::live::Reach;
use super::places::Root;
use crate::bodies::{Place, ProjKind, Role, Rvalue, StmtKind};
use crate::names::{FxMap, FxSet, NONE};
use crate::regions::rty::RTypes;
use crate::types::ty::TyKind;

/// The ends of a body's loans by what replaces their pointers' origins.
#[derive(Default)]
pub struct Ends {
    /// Per call value, the loans whose pointers all came out of it.
    calls: FxMap<u32, Vec<u32>>,
    /// Per store of a whole local (its statement index), the loans it
    /// ends: the stored reference's own, taken through the reference the
    /// local held.
    stores: FxMap<u32, Vec<u32>>,
    /// The call values whose returned reference reborrows an argument:
    /// their loans end as they are borrowed again.
    reborrowing: FxSet<u32>,
}

impl Ends {
    pub fn call(&self, v: u32) -> &[u32] {
        self.calls.get(&v).map_or(&[], Vec::as_slice)
    }

    pub fn store(&self, stmt: u32) -> &[u32] {
        self.stores.get(&stmt).map_or(&[], Vec::as_slice)
    }

    pub fn reborrows(&self, v: u32) -> bool {
        self.reborrowing.contains(&v)
    }

    /// The ends of the loans of `b`.
    pub(super) fn of(b: &Body<'_>, rt: &RTypes) -> Ends {
        let mut ends = Ends::default();
        let stmts = b.stmts..b.stmts + b.stmt_count();
        let mut walk = Walk {
            b,
            rt,
            stores: FxMap::default(),
            reach: Reach::new(b.facts),
            related: FxMap::default(),
            calls: FxMap::default(),
        };
        for at in stmts.clone() {
            if let StmtKind::Store { place, value } = b.b.stmts[at].kind
                && let Some((Root::Local(l), path, false)) = walk.fields(place)
            {
                walk.stores.entry(l).or_default().push((path, value));
            }
        }
        for (q, loan) in b.loans.iter().enumerate() {
            let Some(at) = walk.pointer(loan.borrow) else {
                continue;
            };
            if let Root::Temp(v) = at.root
                && let Rvalue::Call { args, .. } = b.value(v).rvalue
                && {
                    walk.relate(v, args);
                    !walk.related[&v].is_empty()
                }
            {
                ends.reborrowing.insert(v);
            }
            if let Some(v) = walk.origin(at, Goal::Call) {
                ends.calls.entry(v).or_default().push(q as u32);
            }
        }
        for at in stmts {
            let StmtKind::Store {
                place: Place::Local(l),
                value,
            } = b.b.stmts[at].kind
            else {
                continue;
            };
            // The stored reference's own loan, and those of the
            // temporaries it was directly reborrowed through.
            let mut borrow = b.borrow_source(value);
            let mut taken = Vec::new();
            let start = (borrow != NONE).then(|| walk.pointer(borrow)).flatten();
            while borrow != NONE
                && b.loan_of[borrow as usize] != NONE
                && let Some(Root::Temp(from)) = walk.pointer(borrow).map(|at| at.root)
            {
                taken.push(b.loan_of[borrow as usize]);
                borrow = b.borrow_source(from);
            }
            if !taken.is_empty()
                && let Some(start) = start
                && walk.origin(start, Goal::Local(l)).is_some()
            {
                ends.stores.insert(at as u32, taken);
            }
        }
        ends
    }
}

/// What a walk back from a pointer looks for.
#[derive(Clone, Copy)]
enum Goal {
    /// The call the pointer came out of.
    Call,
    /// Whether it was reached through the reference this local held.
    Local(u32),
}

/// The field path of the pointers an opaque value holds.
const HELD: u32 = NONE;

/// A pointer to follow: a field path in a local or a value, and whether
/// a dereference led there.
#[derive(Clone, PartialEq, Eq, Hash)]
struct At {
    root: Root,
    path: Vec<u32>,
    through: bool,
}

struct Walk<'w, 'a> {
    b: &'w Body<'a>,
    rt: &'w RTypes,
    /// Each local's stores: the stored field path and value.
    stores: FxMap<u32, Vec<(Vec<u32>, u32)>>,
    reach: Reach,
    /// Each asked call's related operands ([`Self::related`]).
    related: FxMap<u32, Vec<u32>>,
    /// Each asked pointer's call ([`Goal::Call`]).
    calls: FxMap<At, Option<u32>>,
}

impl Walk<'_, '_> {
    /// The pointer that borrow `v` goes through first, if it does.
    fn pointer(&self, v: u32) -> Option<At> {
        let Rvalue::Borrow(place) = self.b.value(v).rvalue else {
            return None;
        };
        let (root, path, through) = self.fields(place)?;
        through.then_some(At {
            root,
            path,
            through,
        })
    }

    /// `place`'s root, the fields it selects before its first
    /// dereference, and whether it has one; `None` with another step
    /// among them.
    fn fields(&self, mut place: Place) -> Option<(Root, Vec<u32>, bool)> {
        let mut path = Vec::new();
        let mut known = true;
        let mut through = false;
        let root = loop {
            match place {
                Place::Local(l) => break Root::Local(l),
                Place::Temporary(v) => break Root::Temp(v),
                Place::Static(def) => break Root::Static(def),
                Place::Projection(p) => {
                    let proj = self.b.b.projections[self.b.fx.projections + p as usize];
                    match proj.kind {
                        ProjKind::Deref { .. } => {
                            path.clear();
                            known = true;
                            through = true;
                        }
                        ProjKind::Field(at) => path.push(at),
                        _ => known = false,
                    }
                    place = proj.base;
                }
            }
        };
        path.reverse();
        known.then_some((root, path, through))
    }

    /// Follows a pointer back over every store it may come from: the one
    /// call it came out of, or, when each way goes through the goal's
    /// local, that local.
    fn origin(&mut self, start: At, goal: Goal) -> Option<u32> {
        let mut found = None;
        let mut seen: FxSet<At> = FxSet::default();
        let mut work = vec![start.clone()];
        while let Some(at) = work.pop() {
            if !seen.insert(at.clone()) {
                continue;
            }
            let known = match goal {
                Goal::Call => self.calls.get(&at).copied(),
                Goal::Local(l) => (at.through && at.root == Root::Local(l) && at.path.is_empty())
                    .then_some(Some(l)),
            };
            let end = match known {
                Some(end) => end,
                None => self.step(&at, goal, &mut work),
            };
            match end {
                Some(NONE) => {}
                Some(end) if found.is_none_or(|v| v == end) => found = Some(end),
                _ => {
                    found = None;
                    break;
                }
            }
        }
        if let Goal::Call = goal {
            self.calls.insert(start, found);
        }
        found
    }

    /// Adds what the pointer at `at` came from to `work` ([`NONE`]), or
    /// gives the call it came out of; `None` when it came from elsewhere.
    fn step(&mut self, at: &At, goal: Goal, work: &mut Vec<At>) -> Option<u32> {
        let v = match at.root {
            Root::Static(_) => return None,
            Root::Local(l) => {
                let role = self.b.b.locals[self.b.fx.locals + l as usize].role;
                if !matches!(role, Role::Binding | Role::Merge) {
                    return None;
                }
                let before = work.len();
                for (path, value) in self.stores.get(&l)? {
                    if let Some(rest) = at.path.strip_prefix(&path[..]) {
                        work.push(At {
                            root: Root::Temp(*value),
                            path: rest.to_vec(),
                            through: false,
                        });
                    }
                }
                return (work.len() > before).then_some(NONE);
            }
            Root::Temp(v) => v,
        };
        let mut push = |root, path, through| {
            work.push(At {
                root,
                path,
                through,
            })
        };
        match self.b.value(v).rvalue {
            Rvalue::Constrain(inner) => push(Root::Temp(inner), at.path.clone(), at.through),
            Rvalue::Read(place) => {
                let (root, mut path, through) = self.fields(place)?;
                if !through {
                    path.extend_from_slice(&at.path);
                }
                push(root, path, through);
            }
            Rvalue::Borrow(_) => {
                let from = self.pointer(v)?;
                push(from.root, from.path, true);
            }
            Rvalue::Aggregate { args, .. } => {
                let (&field, rest) = at.path.split_first()?;
                let operands = self.b.fx.args(args);
                if field == HELD {
                    for &operand in operands {
                        if let Some(path) = self.held(operand) {
                            push(Root::Temp(operand), path, false);
                        }
                    }
                } else {
                    let &operand = operands.get(field as usize)?;
                    push(Root::Temp(operand), rest.to_vec(), false);
                }
            }
            Rvalue::Call { args, .. } => {
                let whole = self.reference(v);
                self.relate(v, args);
                let related = &self.related[&v];
                // A reference passes on its arguments' origins; what
                // holds one is new, and a call of no such argument
                // makes only what is borrowed from its temporary.
                if let Goal::Call = goal
                    && (related.is_empty() || !whole)
                {
                    let new = at.through || !related.is_empty() && !at.path.is_empty();
                    return new.then_some(v);
                }
                if related.is_empty() {
                    return None;
                }
                for &operand in related {
                    push(Root::Temp(operand), self.held(operand)?, false);
                }
            }
            _ => return None,
        }
        Some(NONE)
    }

    fn reference(&self, v: u32) -> bool {
        let types = &self.b.typed.types;
        matches!(types.kind(self.b.value(v).ty), TyKind::Reference { .. })
    }

    /// The path of the pointers in value `v`: its own, or those it holds.
    fn held(&self, v: u32) -> Option<Vec<u32>> {
        if self.reference(v) {
            return Some(Vec::new());
        }
        let mut regions = Vec::new();
        let ty = self.b.t.values[v as usize];
        self.b.facts.regions_of(self.rt, ty, &mut regions);
        (!regions.is_empty()).then(|| vec![HELD])
    }

    /// Finds [`Self::related`]'s operands of call `v`: those that hold a
    /// reference (an aggregate argument's among them) whose lifetime its
    /// signature gives the result.
    fn relate(&mut self, v: u32, args: u32) {
        if !self.related.contains_key(&v) {
            let mut out = Vec::new();
            let mut work: Vec<u32> = self.b.fx.args(args).iter().rev().copied().collect();
            while let Some(mut arg) = work.pop() {
                while let Rvalue::Constrain(inner) = self.b.value(arg).rvalue {
                    arg = inner;
                }
                if let Rvalue::Aggregate { args, .. } = self.b.value(arg).rvalue {
                    work.extend(self.b.fx.args(args).iter().rev());
                } else if self.outlives(arg, v) {
                    out.push(arg);
                }
            }
            self.related.insert(v, out);
        }
    }

    /// Whether reference `arg`'s lifetime, or one another value holds,
    /// must outlive one in `v`'s type.
    fn outlives(&self, arg: u32, v: u32) -> bool {
        let (mut from, mut to) = (Vec::new(), Vec::new());
        let values = &self.b.t.values;
        let facts = self.b.facts;
        facts.regions_of(self.rt, values[arg as usize], &mut from);
        facts.regions_of(self.rt, values[v as usize], &mut to);
        if self.reference(arg) {
            from.truncate(1);
        }
        let mut seen: FxSet<u32> = from.iter().copied().collect();
        while let Some(region) = from.pop() {
            if to.contains(&region) {
                return true;
            }
            from.extend(
                self.reach
                    .shorts(region)
                    .iter()
                    .filter(|&&r| seen.insert(r)),
            );
        }
        false
    }
}
