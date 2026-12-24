//! Objects made where they are wanted, in a whole graph.
//!
//! An object value has a slot of its own: a read copies its place there,
//! an aggregate is built there and a call fills it, and the value's use
//! copies it on. In a source core with its guests ([`super::compact`]) a
//! value with one use in its own block, or in one that this block alone
//! runs on into ([`Span`]), goes straight there instead:
//!
//! * **At home.** The value of a binding just made live (`live l; store l
//!   v`), and a returned value, is evaluated into the binding's slot or
//!   the caller's result object. Nothing can reach either in between: the
//!   binding is not live yet, and the caller's object is its alone. So is
//!   the value of a local no one borrows, when no statement from the
//!   value's first read on names the local (a `match`'s result, which
//!   each arm stores). A binding every return reads whole is the
//!   caller's object all along, and a `match`'s result that is only read
//!   to make another local is that local; so is a binding stored and read
//!   once in the block that makes the other.
//! * **Late.** A read is only noted, and its place copied once, at its
//!   use as an aggregate's field or a store's value, when no statement
//!   between the two writes memory (what is moved out of a binding, only
//!   a store writes) and the two places do not overlap in part
//!   ([`super::apart`]). An aggregate is built at its use as a
//!   field or a store's value. Its operands are evaluated by then; one
//!   that is a late read itself keeps the aggregate from a store to a
//!   place that may hold what it reads (`*t = Two { x: t.y, y: t.x }`),
//!   and from passing a write.
//!
//! A reborrow `&*p` through a wide pointer that nothing else uses the
//! referent of is a read of `p`, its two words one value.
//!
//! A call of a tuple struct's or variant's constructor is an aggregate
//! like any other; only a constructor used as a value is a procedure
//! ([`super::ctor`]).
//!
//! An object passed by address is the callee's: the caller passes a copy
//! no one else has, or the place a value is moved out of or read from for
//! the last time, and the callee's binding is that object.
//!
//! The caller's object is [`RESULT_SLOT`] and the object of parameter
//! `n` is `RESULT_SLOT - n`, whose loads, stores and address
//! [`super::Lower::emit`] turns into the parameter's.

use super::aggr::{Addr, At, Repr};
use super::func::Frame;
use super::generated::FRAME_SLOT;
use super::held::From;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::drops::Op;
use crate::lowered::{Inst, Operand};
use crate::names::NONE;
use crate::types::adt::Adt;
use crate::types::ty::{TyId, TyKind};

/// The slot standing for the caller's result object.
pub(super) const RESULT_SLOT: u32 = FRAME_SLOT - 1;

/// The slot of a local until it is given another's
/// ([`Lower::share_slots`]).
pub(super) const SHARED: u32 = NONE - 1;

/// The reader of a local that has other uses than being read whole once.
const MANY: u32 = NONE - 1;

/// The parameters whose objects have slots.
const PARAMS: u32 = 1 << 16;
/// The first slot number that stands for a parameter's object or the
/// caller's, or for a part of a generated body's frame.
pub(super) const FIRST_PARAM_SLOT: u32 = RESULT_SLOT - PARAMS;

/// The most statements, or locals, looked through for one plan.
const NEAR: usize = 256;

/// A use that keeps a value in a slot of its own: its place is used.
pub(super) const KEPT: u8 = 2;

/// Marks a value that a cleanup destroys, in whatever slot it is.
const CLEANED: u8 = 0x80;

/// Where the current body's object values are made.
#[derive(Default)]
pub struct Direct {
    /// Whether the body has a plan at all.
    on: bool,
    /// How often each value is used, up to more than [`KEPT`], and whether
    /// it is [`CLEANED`].
    pub(super) uses: Vec<u8>,
    /// The block, the first of its [`Span`], and the statement of each
    /// value.
    pub(super) defs: Vec<(u32, u32)>,
    /// The first late read among an aggregate's fields or a call's
    /// arguments, or [`NONE`].
    since: Vec<u32>,
    /// The local each value is evaluated into, [`RESULT_SLOT`] or
    /// [`NONE`].
    pub(super) home: Vec<u32>,
    pub(super) late: Vec<bool>,
    /// Whether each value's home is no one's before the value is made.
    pub(super) vacant: Vec<bool>,
    /// The local that is the caller's object, or [`NONE`].
    returned: u32,
    /// Whether each local's address may be known.
    borrowed: Vec<bool>,
    /// How many statements store each local whole, up to two.
    stores: Vec<u8>,
    /// The late reads copied as one scalar ([`super::apart`]).
    scalar: Vec<bool>,
    /// How often each projection is used, up to [`KEPT`].
    places: Vec<u8>,
    /// The dereferences not formed: their borrow reads the pointer whole.
    whole: Vec<bool>,
    /// The objects kept in registers ([`super::held`]).
    pub(super) held: Vec<bool>,
    /// The block and value of the latest whole store of each local.
    pub(super) given: Vec<(u32, u32)>,
    /// The bindings that may be the local they are read to make.
    joined: Vec<bool>,
    /// The held value each local passes on, or [`NONE`].
    pub(super) through: Vec<u32>,
    /// The one value that reads each local whole, [`NONE`] before any and
    /// [`MANY`] once the local is used otherwise.
    pub(super) reader: Vec<u32>,
    /// The parameters before the body's own: the caller's object.
    leading: u32,
}

impl Direct {
    pub(super) fn reset(&mut self) {
        self.on = false;
        self.returned = NONE;
    }

    pub(super) fn on(&self) -> bool {
        self.on
    }

    pub(super) fn borrowed(&self, l: u32) -> bool {
        self.borrowed[l as usize]
    }

    pub(super) fn stores(&self, l: u32) -> u8 {
        self.stores[l as usize]
    }

    /// Whether the pointer at `place` is one local's, the same as long as
    /// that is live.
    pub(super) fn constant(&self, place: Place) -> bool {
        matches!(place, Place::Local(l) if !self.borrowed(l) && self.stores(l) < 2)
    }

    fn count(&mut self, v: u32, uses: u8) {
        let at = &mut self.uses[v as usize];
        *at = (*at & CLEANED) | ((*at & !CLEANED) + uses).min(KEPT + 1);
    }

    /// Whether value `v` has one use but for cleanups.
    fn used_once(&self, v: u32) -> bool {
        self.uses[v as usize] & !CLEANED == 1
    }

    fn count_place(&mut self, place: Place) {
        match place {
            Place::Temporary(v) => self.count(v, KEPT),
            Place::Projection(p) => {
                let at = &mut self.places[p as usize];
                *at = (*at + 1).min(KEPT);
            }
            Place::Local(_) | Place::Static(_) => {}
        }
    }

    /// Whether dereference `p` is left out.
    pub(super) fn whole(&self, p: u32) -> bool {
        self.on && self.whole[p as usize]
    }
}

/// The block being planned, with those before it that run on into it: a
/// call that may unwind ends its block, and what follows it is entered from
/// nowhere else. On the way out of such a call only destructors run, and a
/// value they destroy has more than one use.
#[derive(Default)]
pub(super) struct Span {
    /// The first of the blocks.
    pub(super) block: u32,
    first: u32,
    /// The statement after the last one that may have written memory.
    written: u32,
    /// The statement after the last store.
    stored: u32,
}

impl Lower<'_> {
    /// Plans where body `at`, whose blocks are ordered, makes its object
    /// values; `result` is its result's representation when the caller
    /// passes an object for it.
    pub(super) fn plan_direct(&mut self, frame: Frame, at: usize, result: Option<Repr>) {
        if !self.rich_lowering() {
            return;
        }
        let mut plan = std::mem::take(&mut self.f.direct);
        plan.on = true;
        plan.leading = u32::from(result.is_some());
        self.count_uses(frame, at, &mut plan);
        self.count_locals(frame, at, &mut plan);
        let values = plan.uses.len();
        plan.defs.clear();
        plan.defs.resize(values, (NONE, 0));
        plan.since.clear();
        plan.since.resize(values, NONE);
        plan.home.clear();
        plan.home.resize(values, NONE);
        plan.late.clear();
        plan.late.resize(values, false);
        plan.vacant.clear();
        plan.vacant.resize(values, false);
        plan.scalar.clear();
        plan.scalar.resize(values, false);
        plan.held.clear();
        plan.held.resize(values, false);
        plan.whole.clear();
        plan.whole.resize(plan.places.len(), false);
        // The local every return so far reads whole.
        let mut returned = None;
        let mut agreed = true;
        let mut span = Span::default();
        // The end of the block before, if that runs on into this one.
        let mut run = None;
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            if run != Some(b.first) {
                span = Span {
                    block,
                    first: b.first,
                    written: b.first,
                    stored: b.first,
                };
            }
            run = self.f.runs_on[block as usize].then_some(b.end);
            for at in b.first..b.end {
                match self.b.stmts[at as usize].kind {
                    StmtKind::Value(v) => {
                        plan.defs[v as usize] = (span.block, at);
                        match self.b.values[frame.values + v as usize].rvalue {
                            _ if let Some((_, args)) = self.built(frame, v) => {
                                self.plan_fields(frame, &span, (v, args), &mut plan);
                            }
                            Rvalue::Call {
                                signature,
                                callee,
                                args,
                            } => {
                                if !self.takes_slots(frame, signature, callee) {
                                    self.plan_args(frame, &span, (v, callee, args), &mut plan);
                                }
                                span.written = at + 1;
                            }
                            _ => {}
                        }
                    }
                    StmtKind::Project(p) if at + 1 < b.end => {
                        self.plan_whole(frame, &span, (at + 1, p), &mut plan);
                    }
                    StmtKind::Store { place, value } => {
                        if let Place::Local(l) = place {
                            plan.given[l as usize] = (span.block, value);
                        }
                        self.plan_store(frame, &span, (at, place, value), &mut plan);
                        span.written = at + 1;
                        span.stored = at + 1;
                    }
                    StmtKind::Drop { .. } => span.written = at + 1,
                    _ => {}
                }
            }
            match (b.term, result) {
                (Term::Return(v), Some(result)) => {
                    let whole = self.plan_return(frame, &span, (v, result), &mut plan);
                    agreed &= whole.is_some() && returned.is_none_or(|l| Some(l) == whole);
                    returned = whole;
                }
                (Term::Return(v), None) if !self.f.c_abi => {
                    self.plan_loaded(frame, &span, v, &mut plan);
                }
                _ => {}
            }
        }
        plan.returned = returned.filter(|_| agreed).unwrap_or(NONE);
        self.f.direct = plan;
    }

    /// Counts the uses of body `at`'s values; one whose place is used
    /// keeps its slot.
    fn count_uses(&self, frame: Frame, at: usize, plan: &mut Direct) {
        let [_, values, _, blocks, projections] = self.b.ranges(at);
        plan.uses.clear();
        plan.uses.resize(values.len(), 0);
        plan.places.clear();
        plan.places.resize(projections.len(), 0);
        for v in &self.b.values[values] {
            match v.rvalue {
                Rvalue::Read(place)
                | Rvalue::Borrow(place)
                | Rvalue::IsVariant { place, .. }
                | Rvalue::Len(place)
                | Rvalue::TextEq { place, .. }
                | Rvalue::Validate(place) => plan.count_place(place),
                Rvalue::Constrain(v)
                | Rvalue::Reify(v)
                | Rvalue::Repeat(v)
                | Rvalue::Unary { operand: v, .. }
                | Rvalue::Cast { value: v, .. } => plan.count(v, 1),
                Rvalue::Binary { left, right, .. } => {
                    plan.count(left, 1);
                    plan.count(right, 1);
                }
                Rvalue::Aggregate { args, .. } => {
                    self.args_of(args).iter().for_each(|&v| plan.count(v, 1));
                }
                Rvalue::Call { callee, args, .. } => {
                    plan.count(callee, 1);
                    self.args_of(args).iter().for_each(|&v| plan.count(v, 1));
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
        for p in &self.b.projections[projections] {
            plan.count_place(p.base);
            for v in p.kind.operands() {
                plan.count(v, 1);
            }
        }
        let first = blocks.start as u32;
        let cleanups = self.cleanups(frame, blocks.len());
        let ordered = self.f.order.iter().map(|&block| (block, false));
        for (block, cleans) in ordered.chain(cleanups.iter().map(|&block| (block, true))) {
            let b = &self.b.blocks[(first + block) as usize];
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                match stmt.kind {
                    StmtKind::Drop {
                        place: Place::Temporary(v),
                        ..
                    } if cleans => plan.uses[v as usize] |= CLEANED,
                    StmtKind::Store { place, value } => {
                        plan.count_place(place);
                        plan.count(value, 1);
                    }
                    StmtKind::Mention(place)
                    | StmtKind::FakeRead(place)
                    | StmtKind::Drop { place, .. } => plan.count_place(place),
                    StmtKind::BindView(at) => {
                        plan.count_place(self.b.view_binds[at as usize].place);
                    }
                    _ => {}
                }
            }
            match b.term {
                Term::Branch { cond: v, .. } | Term::Return(v) => plan.count(v, 1),
                Term::Suspend { value: v, .. } if v != NONE => plan.count(v, KEPT),
                _ => {}
            }
        }
    }

    /// The blocks of the cleanups that the ordered blocks go to when they
    /// unwind. Of those before a cleanup point, only destructors do.
    fn cleanups(&self, frame: Frame, count: usize) -> Vec<u32> {
        let mut found = Vec::new();
        if self.f.eh.chains.is_empty() {
            return found;
        }
        let mut seen = vec![false; count];
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            let mut at = match b.term {
                Term::Unwind { cleanup, .. } => cleanup,
                Term::Cleanup { cleanup, .. } if self.destroys(b.first..b.end) => cleanup,
                _ => continue,
            };
            while !std::mem::replace(&mut seen[at as usize], true) {
                found.push(at);
                match self.b.blocks[frame.blocks + at as usize].term {
                    Term::Jump(next) => at = next,
                    _ => break,
                }
            }
        }
        found
    }

    /// Whether one of the current body's statements `range` runs a
    /// destructor.
    fn destroys(&self, mut range: std::ops::Range<u32>) -> bool {
        range.any(|at| {
            matches!(self.b.stmts[at as usize].kind, StmtKind::Drop { .. })
                && !matches!(self.plan.op(self.f.body, at), None | Some(Op::Nothing))
        })
    }

    /// Notes which of body `at`'s locals are borrowed, and which are only
    /// stored and read whole once.
    fn count_locals(&self, frame: Frame, at: usize, plan: &mut Direct) {
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        plan.borrowed.clear();
        plan.borrowed.resize(locals.len(), false);
        plan.stores.clear();
        plan.stores.resize(locals.len(), 0);
        plan.given.clear();
        plan.given.resize(locals.len(), (NONE, NONE));
        plan.joined.clear();
        plan.joined.resize(locals.len(), false);
        plan.through.clear();
        plan.through.resize(locals.len(), NONE);
        // (Here, the wide pointers that only one borrow goes through.)
        plan.whole.clear();
        plan.whole.resize(projections.len(), false);
        plan.reader.clear();
        plan.reader.resize(locals.len(), NONE);
        for (v, value) in self.b.values[values].iter().enumerate() {
            let read = match value.rvalue {
                Rvalue::Read(Place::Local(l)) => Some(l),
                Rvalue::Borrow(Place::Projection(p)) => {
                    let proj = self.b.projections[projections.start + p as usize];
                    match proj.base {
                        Place::Local(l)
                            if plan.places[p as usize] == 1
                                && matches!(proj.kind, ProjKind::Deref { .. })
                                && self.is_wide(self.b.locals[locals.start + l as usize].ty) =>
                        {
                            plan.whole[p as usize] = true;
                            Some(l)
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(l) = read {
                let reader = &mut plan.reader[l as usize];
                *reader = if *reader == NONE { v as u32 } else { MANY };
                continue;
            }
            let place = match value.rvalue {
                Rvalue::Borrow(place) => {
                    if let Some(l) = self.root_local(frame, place) {
                        plan.borrowed[l as usize] = true;
                    }
                    place
                }
                Rvalue::IsVariant { place, .. }
                | Rvalue::Len(place)
                | Rvalue::TextEq { place, .. }
                | Rvalue::Validate(place) => place,
                _ => continue,
            };
            if let Place::Local(l) = place {
                plan.reader[l as usize] = MANY;
            }
        }
        for (p, proj) in self.b.projections[projections].iter().enumerate() {
            if let Place::Local(l) = proj.base
                && !plan.whole[p]
            {
                plan.reader[l as usize] = MANY;
            }
        }
        for b in &self.b.blocks[blocks] {
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                if let StmtKind::BindView(at) = stmt.kind
                    && let Some(l) = self.root_local(frame, self.b.view_binds[at as usize].place)
                {
                    plan.borrowed[l as usize] = true;
                    plan.reader[l as usize] = MANY;
                }
                if let StmtKind::Store {
                    place: Place::Local(l),
                    ..
                } = stmt.kind
                {
                    let stores = &mut plan.stores[l as usize];
                    *stores = (*stores + 1).min(2);
                }
            }
        }
    }

    /// Whether statement `kind` names local `l`.
    fn names_local(&self, frame: Frame, kind: StmtKind, l: u32, plan: &Direct) -> bool {
        let named = |place: Place| self.root_local(frame, place) == Some(l);
        match kind {
            StmtKind::Value(v) if let Some(place) = self.copied(frame, v, plan) => named(place),
            StmtKind::Value(v) => match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Read(place)
                | Rvalue::Borrow(place)
                | Rvalue::IsVariant { place, .. }
                | Rvalue::Len(place)
                | Rvalue::TextEq { place, .. }
                | Rvalue::Validate(place) => named(place),
                _ => false,
            },
            StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => named(place),
            StmtKind::Project(p) => named(Place::Projection(p)),
            StmtKind::Select { .. } | StmtKind::BindView(_) => true,
            StmtKind::Live(live) | StmtKind::Dead(live) => live == l,
            StmtKind::EndStorage { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. } => false,
        }
    }

    /// Whether a call takes its arguments from their slots: a C one its
    /// objects whole, an assembly block its operands.
    fn takes_slots(&self, frame: Frame, signature: TyId, callee: u32) -> bool {
        let callee = self.b.values[frame.values + callee as usize].rvalue;
        matches!(callee, Rvalue::Asm(_))
            || !matches!(
                self.typed.types.kind(signature),
                TyKind::Function { c_abi, .. } if !c_abi.is_c()
            )
    }

    /// Notes a returned value that is loaded from its place: a small
    /// object's scalar.
    fn plan_loaded(&self, frame: Frame, span: &Span, v: u32, plan: &mut Direct) {
        if self.plan_held(frame, span, v, From::Any, plan) {
            return;
        }
        if let Some(source) = self.sole_source(frame, span, v, plan)
            && let Some(place) = self.copied(frame, source, plan)
            && self.unwritten(frame, span, (source, place), plan)
        {
            self.mark_late(frame, v, plan);
        }
    }

    /// The object value that `v` is through region-only retypings, when
    /// this use is its only one and it is evaluated in this block.
    fn sole_source(&self, frame: Frame, span: &Span, v: u32, plan: &Direct) -> Option<u32> {
        self.source_of(frame, span, v, plan)
            .filter(|&(_, cleaned)| !cleaned)
            .map(|(source, _)| source)
    }

    /// [`Lower::sole_source`], also of what a cleanup destroys: it does so
    /// where the value is made, which so must be known from the start.
    fn source_of(
        &self,
        frame: Frame,
        span: &Span,
        mut v: u32,
        plan: &Direct,
    ) -> Option<(u32, bool)> {
        let mut cleaned = false;
        let record = |v: u32| self.b.values[frame.values + v as usize];
        let repr = self.repr(record(v).ty);
        if !matches!(repr, Some(Repr::Obj { .. })) {
            return None;
        }
        loop {
            if !plan.used_once(v) || plan.defs[v as usize].0 != span.block {
                return None;
            }
            cleaned |= plan.uses[v as usize] & CLEANED != 0;
            match record(v).rvalue {
                Rvalue::Constrain(inner) if self.repr(record(inner).ty) == repr => v = inner,
                Rvalue::Constrain(_) => return None,
                // A by-value object is its wide pointer.
                Rvalue::Read(_)
                    if matches!(self.typed.types.kind(record(v).ty), TyKind::Dynamic { .. }) =>
                {
                    return None;
                }
                _ => return Some((v, cleaned)),
            }
        }
    }

    /// Marks `v` and the value it retypes late.
    fn mark_late(&self, frame: Frame, mut v: u32, plan: &mut Direct) {
        loop {
            plan.late[v as usize] = true;
            match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Constrain(inner) => v = inner,
                _ => return,
            }
        }
    }

    /// The fields of aggregate `v` that are copied or built in place.
    fn plan_fields(&self, frame: Frame, span: &Span, (v, args): (u32, u32), plan: &mut Direct) {
        for &arg in self.args_of(args) {
            if self.exact(frame, arg) && self.plan_held(frame, span, arg, From::Moved, plan) {
                continue;
            }
            let Some(source) = self.sole_source(frame, span, arg, plan) else {
                continue;
            };
            let (since, kept) = match self.copied(frame, source, plan) {
                Some(place) => (
                    plan.defs[source as usize].1,
                    self.unwritten(frame, span, (source, place), plan),
                ),
                _ if self.builds_late(frame, source) => {
                    let since = plan.since[source as usize];
                    (since, since >= span.written)
                }
                _ => continue,
            };
            if kept {
                self.mark_late(frame, arg, plan);
                let first = &mut plan.since[v as usize];
                *first = since.min(*first);
            }
        }
    }

    /// Whether nothing since value `v` read `place` has written it. What
    /// is moved out of a binding, or read for the last time, is no one's
    /// until a store.
    fn unwritten(
        &self,
        frame: Frame,
        span: &Span,
        (v, place): (u32, Place),
        plan: &Direct,
    ) -> bool {
        let read = plan.defs[v as usize].1;
        if read >= span.written || read < span.stored {
            return read >= span.written;
        }
        self.spent(frame, span, (v, place), plan)
            || self.moved(frame, v) && {
                let mut at = place;
                loop {
                    match at {
                        Place::Local(_) => break true,
                        Place::Projection(p) => {
                            let proj = self.b.projections[frame.projections + p as usize];
                            if !matches!(proj.kind, ProjKind::Field(_)) {
                                break false;
                            }
                            at = proj.base;
                        }
                        Place::Temporary(_) | Place::Static(_) => break false,
                    }
                }
            }
    }

    /// Whether `place`, which value `v` of this block reads, is no one's
    /// after that: a temporary or an unborrowed local with no other use,
    /// made in this block or passed to the body.
    fn spent(&self, frame: Frame, span: &Span, (v, place): (u32, Place), plan: &Direct) -> bool {
        match place {
            Place::Temporary(t) => {
                plan.uses[t as usize] == KEPT && plan.defs[t as usize].0 == span.block
            }
            Place::Local(l) if plan.reader[l as usize] == v => {
                let read = plan.defs[v as usize].1;
                let from = span.first.max(read.saturating_sub(NEAR as u32));
                let mut before = self.b.stmts[from as usize..read as usize].iter().rev();
                let role = self.b.locals[frame.locals + l as usize].role;
                before.any(|s| {
                    matches!(s.kind, StmtKind::Store { place, .. } if place == Place::Local(l))
                        || matches!(s.kind, StmtKind::Live(live) if live == l)
                            && matches!(role, Role::Parameter(_))
                })
            }
            _ => false,
        }
    }

    /// Whether reading value `v` moves it.
    fn moved(&self, frame: Frame, v: u32) -> bool {
        let record = self.b.values[frame.values + v as usize];
        matches!(record.rvalue, Rvalue::Read(_))
            && !self.typed.adts.is_copy(&self.typed.types, record.ty)
    }

    /// The place value `v` is a copy of: what it reads, or the wide
    /// pointer it reborrows through; for one in a temporary that is a late
    /// copy itself, what that is a copy of.
    pub(super) fn copied(&self, frame: Frame, v: u32, plan: &Direct) -> Option<Place> {
        self.copied_by(frame, v, plan).map(|(place, _)| place)
    }

    /// That place, and the value that names it.
    pub(super) fn copied_by(
        &self,
        frame: Frame,
        mut v: u32,
        plan: &Direct,
    ) -> Option<(Place, u32)> {
        let rvalue = |v: u32| self.b.values[frame.values + v as usize].rvalue;
        loop {
            let base = match rvalue(v) {
                Rvalue::Read(place) => return Some((place, v)),
                Rvalue::Borrow(Place::Projection(p)) if plan.whole(p) => {
                    self.b.projections[frame.projections + p as usize].base
                }
                _ => return None,
            };
            match base {
                Place::Temporary(t) if plan.late[t as usize] => {
                    v = t;
                    while let Rvalue::Constrain(inner) = rvalue(v) {
                        v = inner;
                    }
                }
                _ => return Some((base, v)),
            }
        }
    }

    /// Leaves out dereference `p`, formed for the next statement, `at`,
    /// alone to borrow, when that keeps the whole of a wide pointer; and
    /// the temporary the pointer is in, if it is a copy only for this.
    fn plan_whole(&self, frame: Frame, span: &Span, (at, p): (u32, u32), plan: &mut Direct) {
        let proj = self.b.projections[frame.projections + p as usize];
        let StmtKind::Value(v) = self.b.stmts[at as usize].kind else {
            return;
        };
        let borrow = self.b.values[frame.values + v as usize].rvalue;
        if plan.places[p as usize] != 1
            || !self.whole_graph()
            || !matches!(borrow, Rvalue::Borrow(Place::Projection(of)) if of == p)
            || !matches!(proj.kind, ProjKind::Deref { .. })
            || !self.is_wide(self.place_ty(frame, proj.base))
            || self.mono.objects.contains_key(&(frame.values as u32 + v))
        {
            return;
        }
        if let Place::Local(l) = proj.base
            && self.b.locals[frame.locals + l as usize].role == Role::View
        {
            return;
        }
        plan.whole[p as usize] = true;
        let Place::Temporary(t) = proj.base else {
            return;
        };
        let mut source = t;
        let mut uses = KEPT;
        loop {
            if plan.uses[source as usize] != uses || plan.defs[source as usize].0 != span.block {
                return;
            }
            uses = 1;
            match self.b.values[frame.values + source as usize].rvalue {
                Rvalue::Constrain(inner)
                    if self.is_wide(self.b.values[frame.values + inner as usize].ty) =>
                {
                    source = inner;
                }
                _ => break,
            }
        }
        if let Some(from) = self.copied(frame, source, plan)
            && self.unwritten(frame, span, (source, from), plan)
        {
            self.mark_late(frame, t, plan);
        }
    }

    /// The arguments of a call that are moved out of their places: they
    /// are passed there. What a `Copy` value is read from may be used
    /// again, so but for the last read ([`Lower::spent`]) only an
    /// intrinsic that copies its argument takes one there. A
    /// small object is loaded from its place. The callee may change what
    /// it is given, which in an enum may hold the tag that the enum's
    /// destruction reads yet.
    fn plan_args(
        &self,
        frame: Frame,
        span: &Span,
        (v, callee, args): (u32, u32, u32),
        plan: &mut Direct,
    ) {
        let ty = self.b.values[frame.values + callee as usize].ty;
        let copied = self.copied_argument(ty);
        for (at, &arg) in self.args_of(args).iter().enumerate() {
            if copied.is_some_and(|copied| copied != at)
                || copied.is_none() && self.plan_held(frame, span, arg, From::Any, plan)
                || copied == Some(0) && self.plan_held(frame, span, arg, From::Moved, plan)
            {
                continue;
            }
            let Some(source) = self.sole_source(frame, span, arg, plan) else {
                continue;
            };
            let record = self.b.values[frame.values + source as usize];
            if let Some(place) = self.copied(frame, source, plan)
                // (An intrinsic that writes its argument may write over it.)
                && (copied != Some(1) || self.alone(frame, place, plan))
                && (copied.is_some()
                    || matches!(self.repr(record.ty), Some(Repr::Obj { abi: Some(_), .. }))
                    || self.moved(frame, source) && !self.within(frame, place, |a| a.is_enum)
                    || self.spent(frame, span, (source, place), plan))
                && self.unwritten(frame, span, (source, place), plan)
            {
                self.mark_late(frame, arg, plan);
                let first = &mut plan.since[v as usize];
                *first = plan.defs[source as usize].1.min(*first);
            }
        }
    }

    /// The address of object value `v`, which is only read there: its
    /// place's when it is late.
    pub(super) fn object_address(&mut self, frame: Frame, v: u32, node: u32) -> LResult<Operand> {
        let mut source = v;
        while self.late(source) {
            if let Rvalue::Constrain(inner) = self.b.values[frame.values + source as usize].rvalue {
                source = inner;
                continue;
            }
            let place = self
                .copied(frame, source, &self.f.direct)
                .expect("a late argument is a read");
            let at = self.place_at(frame, place, node)?;
            return Ok(self.ptr(frame, at));
        }
        if let Some(value) = self.in_register(source) {
            let ty = self.b.values[frame.values + source as usize].ty;
            return Ok(self.spill_held(ty, value));
        }
        match self.f.val_slots[source as usize] {
            NONE => Err(self.error(frame, node, UNSUPPORTED)),
            slot => Ok(self.slot_addr(slot)),
        }
    }

    /// A slot for the object the call being lowered results in: its
    /// value's, or a fresh one of `size` bytes at `align`.
    pub(super) fn call_slot(&mut self, size: u64, align: u32) -> u32 {
        match std::mem::replace(&mut self.f.call_home, NONE) {
            NONE => self.obj_slot(size, align),
            home => home,
        }
    }

    /// The address argument `v` of type `t`, an object, is passed by: of
    /// the place it is moved out of, or of a slot nothing else uses.
    pub(super) fn argument_address(
        &mut self,
        frame: Frame,
        t: TyId,
        v: u32,
        node: u32,
    ) -> LResult<Operand> {
        if !self.rich_lowering() {
            let slot = self.f.val_slots[v as usize];
            return Ok(self.slot_addr(slot));
        }
        if self.late(v) {
            return self.object_address(frame, v, node);
        }
        let slot = self.f.val_slots[v as usize];
        if !self.whole_graph() {
            return Ok(self.slot_addr(slot));
        }
        let mut source = v;
        let mut owned = self.f.direct.on;
        let rvalue = loop {
            owned = owned && self.f.direct.uses[source as usize] == 1;
            match self.b.values[frame.values + source as usize].rvalue {
                Rvalue::Constrain(inner) => source = inner,
                rvalue => break rvalue,
            }
        };
        let made = matches!(
            rvalue,
            Rvalue::Read(_) | Rvalue::Aggregate { .. } | Rvalue::Call { .. }
        );
        if owned && made {
            return Ok(self.slot_addr(slot));
        }
        let layout = *self.typed.layouts.get(t);
        let fresh = self.obj_slot(layout.size, layout.align);
        let src = self.copy_slot(slot);
        let dst = self.copy_slot(fresh);
        self.copy_obj(layout.size, layout.align, src, dst);
        Ok(self.slot_addr(fresh))
    }

    /// The number of the first parameter that is a local's.
    pub(super) fn leading_params(&self) -> u32 {
        self.f.direct.leading
    }

    /// The slot standing for the object that parameter `local` is passed
    /// the address of; `param` numbers the parameters.
    pub(super) fn param_object(&self, local: crate::bodies::Local, param: &mut u32) -> Option<u32> {
        if !self.f.direct.on
            || !self.whole_graph()
            || self.f.c_abi
            || !matches!(local.role, Role::Parameter(_))
        {
            return None;
        }
        let repr = self.repr(local.ty).filter(|&repr| repr != Repr::Zero)?;
        let at = *param;
        *param += 1;
        matches!(repr, Repr::Obj { abi: None, .. } if at < PARAMS).then(|| RESULT_SLOT - at)
    }

    /// The parameter whose object slot `slot` stands for.
    pub(super) fn slot_param(&self, slot: u32) -> Option<Operand> {
        RESULT_SLOT
            .checked_sub(slot)
            .filter(|&param| param < PARAMS)
            .map(Operand::Param)
    }

    /// The variant and operands of value `v` if it is an aggregate, by
    /// an expression of its fields or, in a whole graph, a constructor's
    /// call.
    pub(super) fn built(&self, frame: Frame, v: u32) -> Option<(u32, u32)> {
        let record = self.b.values[frame.values + v as usize];
        match record.rvalue {
            Rvalue::Aggregate { variant, args } => Some((variant, args)),
            Rvalue::Call { callee, args, .. } if self.rich_lowering() => {
                let callee = self.b.values[frame.values + callee as usize].ty;
                let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
                    return None;
                };
                if !self.is_ctor(def) {
                    return None;
                }
                let adts = &self.typed.adts;
                Some((adts.variant_in(record.ty, adts.variant_of[&def]), args))
            }
            _ => None,
        }
    }

    /// Whether value `v` is an aggregate that can be built anywhere: a
    /// generated body's frame starts out with its state.
    fn builds_late(&self, frame: Frame, v: u32) -> bool {
        let ty = self.b.values[frame.values + v as usize].ty;
        self.built(frame, v).is_some() && self.typed.types.generated(ty).is_none()
    }

    /// Where the value statement `at` stores is made.
    fn plan_store(
        &self,
        frame: Frame,
        span: &Span,
        (at, place, value): (u32, Place, u32),
        plan: &mut Direct,
    ) {
        let from = match place {
            Place::Local(_) => From::Local,
            _ => From::Moved,
        };
        if self.exact(frame, value) && self.plan_held(frame, span, value, from, plan) {
            return;
        }
        let Some((source, cleaned)) = self.source_of(frame, span, value, plan) else {
            return;
        };
        let record = self.b.values[frame.values + source as usize];
        if let Place::Local(l) = place
            && at > span.first
            && matches!(self.b.stmts[at as usize - 1].kind, StmtKind::Live(live) if live == l)
        {
            if self.holds(frame, l, record.ty) {
                plan.home[source as usize] = l;
                plan.vacant[source as usize] = true;
                self.join(frame, span, source, plan);
            }
            return;
        }
        // A local no one else can reach, unnamed since the value's first
        // read. An old value a call's panic would destroy stays; a
        // `match`'s result has none.
        let role = |l: u32| self.b.locals[frame.locals + l as usize].role;
        if let Place::Local(l) = place
            && !plan.borrowed[l as usize]
            && self.holds(frame, l, record.ty)
            && (role(l) == Role::Merge
                || !(self.unwind && self.typed.layouts.get(record.ty).needs_drop()))
        {
            let first = plan.defs[source as usize]
                .1
                .min(plan.since[source as usize]);
            let since = &self.b.stmts[first as usize..at as usize];
            if since.len() <= NEAR
                && !since
                    .iter()
                    .any(|s| self.names_local(frame, s.kind, l, plan))
            {
                plan.home[source as usize] = l;
                plan.vacant[source as usize] = role(l) == Role::Merge;
                self.join(frame, span, source, plan);
                return;
            }
        }
        if cleaned {
            return;
        }
        let late = match self.copied(frame, source, plan) {
            Some(from) if !self.unwritten(frame, span, (source, from), plan) => false,
            Some(from) => {
                let apart = self.apart(frame, place, from, plan);
                let abi = matches!(self.repr(record.ty), Some(Repr::Obj { abi: Some(_), .. }));
                plan.scalar[source as usize] = !apart && abi;
                apart || abi
            }
            _ => plan.since[source as usize] == NONE && self.builds_late(frame, source),
        };
        if late {
            self.mark_late(frame, value, plan);
        }
    }

    /// Notes a binding that value `v` moves on to its home, which is no
    /// one's while the binding is live: from its one store, earlier in this
    /// block, to `v`. (Read in another block, it may be read again.)
    fn join(&self, frame: Frame, span: &Span, v: u32, plan: &mut Direct) {
        let Rvalue::Read(Place::Local(l)) = self.b.values[frame.values + v as usize].rvalue else {
            return;
        };
        plan.joined[l as usize] = plan.reader[l as usize] == v
            && plan.stores[l as usize] == 1
            && plan.given[l as usize].0 == span.block
            && self.b.locals[frame.locals + l as usize].role == Role::Binding;
    }

    /// Whether local `l` has a slot for a value of type `t`.
    fn holds(&self, frame: Frame, l: u32, t: TyId) -> bool {
        let local = self.b.locals[frame.locals + l as usize];
        local.role != Role::View && self.repr(local.ty) == self.repr(t)
    }

    /// Whether `place` is within an aggregate that `test` holds for.
    pub(super) fn within(
        &self,
        frame: Frame,
        mut place: Place,
        test: impl Fn(&Adt) -> bool,
    ) -> bool {
        while let Place::Projection(p) = place {
            place = self.b.projections[frame.projections + p as usize].base;
            let adts = &self.typed.adts;
            let ty = self.place_ty(frame, place);
            if (adts.of_ty(&self.typed.types, ty)).is_some_and(|a| test(&adts.adts[a as usize])) {
                return true;
            }
        }
        false
    }

    /// Makes returned value `v` in the caller's object, and gives the
    /// local it reads whole, if that may be the caller's object itself.
    fn plan_return(
        &self,
        frame: Frame,
        span: &Span,
        (v, result): (u32, Repr),
        plan: &mut Direct,
    ) -> Option<u32> {
        let (source, _) = self.source_of(frame, span, v, plan)?;
        let record = self.b.values[frame.values + source as usize];
        if self.repr(record.ty) != Some(result) {
            return None;
        }
        plan.home[source as usize] = RESULT_SLOT;
        plan.vacant[source as usize] = true;
        self.join(frame, span, source, plan);
        let Rvalue::Read(Place::Local(l)) = record.rvalue else {
            return None;
        };
        // A destructor that runs after the read may write what is
        // borrowed.
        let kept = !plan.borrowed[l as usize]
            || self.unwritten(frame, span, (source, Place::Local(l)), plan);
        (self.holds(frame, l, record.ty) && kept).then_some(l)
    }

    /// Whether value `v` is made at its use.
    pub(super) fn late(&self, v: u32) -> bool {
        self.f.direct.on && self.f.direct.late[v as usize]
    }

    /// The slot value `v` is evaluated into, or [`NONE`] for a fresh one.
    pub(super) fn home_slot(&self, v: u32) -> u32 {
        if !self.f.direct.on {
            return NONE;
        }
        match self.f.direct.home[v as usize] {
            local if local < RESULT_SLOT - PARAMS => self.f.local_slots[local as usize],
            slot => slot,
        }
    }

    /// Whether local `l` is the caller's object.
    pub(super) fn is_returned(&self, l: usize) -> bool {
        self.f.direct.on && self.f.direct.returned == l as u32
    }

    /// What `match` result or binding `l` is made for, when all it is read
    /// for is to make another local or the caller's object, which no one uses
    /// while the arms run or the binding is live: that one's home.
    pub(super) fn made_for(&self, frame: Frame, l: usize) -> Option<u32> {
        let plan = &self.f.direct;
        let role = self.b.locals[frame.locals + l].role;
        if !plan.on || role != Role::Merge && !plan.joined[l] {
            return None;
        }
        let reader = plan.reader[l];
        if reader >= MANY
            || plan.borrowed[l]
            || !plan.vacant[reader as usize]
            || self.copied(frame, reader, plan) != Some(Place::Local(l as u32))
        {
            return None;
        }
        Some(plan.home[reader as usize]).filter(|&home| home != NONE && home != l as u32)
    }

    /// Gives each `match` result that is another local's its slot, once
    /// the others have theirs; one whose target has none gets its own.
    pub(super) fn share_slots(&mut self, frame: Frame) {
        if !self.f.direct.on {
            return;
        }
        for l in 0..self.f.local_slots.len() {
            if self.f.local_slots[l] != SHARED {
                continue;
            }
            let mut at = l;
            let mut steps = 0;
            let mut slot = loop {
                match self.made_for(frame, at) {
                    Some(home) if home > RESULT_SLOT - PARAMS => break home,
                    Some(home) if steps < NEAR => at = home as usize,
                    _ => break self.f.local_slots[at],
                }
                if self.f.local_slots[at] != SHARED {
                    break self.f.local_slots[at];
                }
                steps += 1;
            };
            if slot == NONE || slot == SHARED {
                let layout = *self.typed.layouts.get(self.b.locals[frame.locals + l].ty);
                slot = self.obj_slot(layout.size, layout.align);
            }
            self.f.local_slots[l] = slot;
        }
    }

    /// Makes late value `v` of type `t` at `at`.
    pub(super) fn store_late(
        &mut self,
        frame: Frame,
        t: TyId,
        mut v: u32,
        at: At,
        node: u32,
    ) -> LResult<()> {
        loop {
            let record = self.b.values[frame.values + v as usize];
            if let Rvalue::Constrain(inner) = record.rvalue {
                v = inner;
                continue;
            }
            match self.copied(frame, v, &self.f.direct) {
                Some(place) => {
                    let from = self.place_at(frame, place, node)?;
                    if let (Addr::Slot(from), Addr::Slot(to)) = (from.addr, at.addr)
                        && from == to
                    {
                        return Ok(());
                    }
                    match self.repr(t) {
                        Some(Repr::Obj { abi: Some(ty), .. })
                            if self.f.direct.scalar[v as usize] =>
                        {
                            let src = self.ptr(frame, from);
                            let dst = self.ptr(frame, at);
                            let value = self.load_whole(t, ty, src);
                            self.store_whole(t, ty, value, dst);
                        }
                        _ => {
                            let src = self.copy_end(frame, from);
                            let dst = self.copy_end(frame, at);
                            self.transfer(t, src, from.align, dst, at.align);
                        }
                    }
                    return Ok(());
                }
                _ => {
                    let (variant, args) = self
                        .built(frame, v)
                        .expect("only reads and aggregates are late");
                    let operands = self.args_of(args).to_vec();
                    return self.construct_at(frame, (record.ty, variant), &operands, at, node);
                }
            }
        }
    }

    /// Instruction `inst`, its use of a parameter's object as the
    /// parameter's.
    pub(super) fn in_param(&self, inst: Inst) -> Inst {
        match inst {
            Inst::Load { dst, ty, slot } if let Some(ptr) = self.slot_param(slot) => {
                Inst::LoadPtr { dst, ty, ptr }
            }
            Inst::Store { ty, value, slot } if let Some(ptr) = self.slot_param(slot) => {
                Inst::StorePtr { ty, value, ptr }
            }
            Inst::SlotAddr { dst, slot } if let Some(base) = self.slot_param(slot) => Inst::Index {
                dst,
                base,
                offset: Operand::Int(0),
            },
            inst => inst,
        }
    }
}
