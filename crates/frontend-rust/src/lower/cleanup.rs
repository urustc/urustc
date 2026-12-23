//! Cleanup the calls of a hosted unit's body share.
//!
//! What a call leaves to destroy when it unwinds is a list, and the lists
//! of a body's calls mostly have the same end: what was made before both
//! of two calls is destroyed after either. Here a step and the list after
//! it are one [`Node`], found again by each call, so a body destroys a
//! value in one place, and its cleanup grows with its owning values and
//! not with its calls times them. (A course unit writes each call's list
//! out: [`super::unwind`].)
//!
//! A scope's exit goes through the same lists: a destructor that unwinds
//! continues with what the exit, then the scopes around it, still
//! destroy, and one that returns meets no test of a pending exception. So
//! does a glue procedure for the parts of its value. An exit that
//! destroys a value in several calls at once (what is left of a box or an
//! enum), and the glue of an unsized tail, keep the group and its pending
//! exception.
//!
//! In a body that unwinds, a call with nothing to destroy after it has no
//! handler region: the exception passes the body by. A pad holds the list
//! it alone goes to; a list two ways meet at is a block of its own. One
//! handler serves every destructor that unwinds during the cleanup.

use super::drops::Base;
use super::func::Frame;
use super::unwind::Group;
use super::{LResult, Lower};
use crate::bodies::{Block, Place, StmtKind, Term as BodyTerm};
use crate::drops::Op;
use crate::lowered::{Inst, Operand, Term, Ty};
use crate::names::{FxMap, NONE};
use crate::types::ty::TyId;

/// The cleanup of an unwind edge with nothing to destroy.
pub(super) const NOTHING: u32 = NONE - 1;

/// A cleanup chain whose list is not made yet.
pub(super) const UNREAD: u32 = NONE - 2;

/// One step of a cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    /// `op` on what is `offset` bytes into a place of the body.
    Place { place: Place, offset: u64, op: Op },
    /// Statement `at` of body block `block` as it stands: the store after
    /// a replaced value's destruction, a chain's projection.
    Statement { at: u32, block: u32 },
    /// A cloned leaf `offset` bytes into the copy in `slot`.
    Leaf { slot: u32, offset: u64, recipe: u32 },
    /// A field of a glue procedure's value of type `outer`.
    Field {
        outer: TyId,
        field: TyId,
        offset: u64,
        recipe: u32,
    },
    /// The destructor of a glue procedure's value.
    Destructor(u32),
    /// The variant's fields of the enum glue `n` destroys.
    Variants(u32),
    /// The elements a loop has left ([`Lists::loops`]).
    Elements(u32),
    /// A box's content, before which nothing unwinds.
    Content,
}

/// A step and what follows it.
#[derive(Clone, Copy, Debug)]
struct Node {
    step: Step,
    /// The syntax the step is of.
    source: u32,
    /// The next node, or [`NONE`] at the list's end.
    next: u32,
    /// How many ways lead here, and the block it begins when several do.
    ways: u32,
    label: u32,
}

/// An element loop of a glue procedure, whose counter is past an element
/// as its destructor runs.
#[derive(Clone, Copy, Debug)]
pub struct Loop {
    pub counter: u32,
    pub end: Operand,
    pub stride: u64,
    pub recipe: u32,
    pub base: Operand,
}

/// The cleanup lists of the body being lowered.
#[derive(Default)]
pub struct Lists {
    nodes: Vec<Node>,
    known: FxMap<(Step, u32), u32>,
    loops: Vec<Option<Loop>>,
    /// The blocks groups go to with their pending exceptions, each with
    /// its target.
    saved: Vec<(u32, u32)>,
}

impl Lists {
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.known.clear();
        self.loops.clear();
        self.saved.clear();
    }

    /// The list of `step` before list `next`.
    fn before(&mut self, step: Step, source: u32, next: u32) -> u32 {
        let new = self.nodes.len() as u32;
        let at = *self.known.entry((step, next)).or_insert(new);
        if at == new {
            self.nodes.push(Node {
                step,
                source,
                next,
                ways: 0,
                label: NONE,
            });
        }
        at
    }

    /// Counts the ways the pads' `targets` lead to each node, and those
    /// that lead to the end.
    fn count(&mut self, targets: impl Iterator<Item = u32>) -> u32 {
        let mut ends = 0;
        for target in targets {
            let mut at = listed(target);
            while at != NONE {
                let node = &mut self.nodes[at as usize];
                node.ways += 1;
                if node.ways > 1 {
                    break;
                }
                at = node.next;
            }
            ends += u32::from(at == NONE);
        }
        ends
    }
}

/// The list of edge target `target`.
fn listed(target: u32) -> u32 {
    if target == NOTHING { NONE } else { target }
}

/// Where a cleanup's last step goes.
#[derive(Clone, Copy)]
enum End {
    /// The body's one pad: its exception resumes.
    Pad(Operand),
    /// The only way to the end: the saved exception resumes.
    Here,
    /// The resume block.
    Block(u32),
}

impl Lower<'_> {
    /// Whether the unit's bodies share their cleanup.
    pub(super) fn shares_cleanup(&self) -> bool {
        self.whole_graph()
    }

    pub(super) fn list_before(&mut self, step: Step, source: u32, next: u32) -> u32 {
        self.f.eh.lists.before(step, source, listed(next))
    }

    /// What cleanup chain `cleanup` destroys: a list, [`NONE`] for
    /// nothing. A chain that goes on in another
    /// ([`crate::bodies`]' `unwind`) is read after it.
    fn chain_list(&mut self, frame: Frame, cleanup: u32) -> u32 {
        let (mut unread, mut at) = (Vec::new(), cleanup);
        let mut list = loop {
            let chain = (self.f.eh.chains).binary_search_by_key(&at, |c| c.0);
            match chain.map(|chain| self.f.eh.chains[chain].1) {
                Ok(UNREAD) => {}
                Ok(list) => break list,
                Err(_) if at == cleanup => return NONE,
                Err(_) => {}
            }
            let term = self.b.blocks[frame.blocks + at as usize].term;
            if matches!(term, BodyTerm::Resume) {
                break NONE;
            }
            unread.push((chain, at));
            let BodyTerm::Jump(next) = term else {
                break NONE;
            };
            at = next;
        };
        while let Some((chain, at)) = unread.pop() {
            list = self.chain_steps(frame, at, list);
            if let Ok(chain) = chain {
                self.f.eh.chains[chain].1 = list;
            }
        }
        list
    }

    /// The list of what block `cleanup` of a chain destroys before `list`.
    fn chain_steps(&mut self, frame: Frame, cleanup: u32, mut list: u32) -> u32 {
        let record = self.b.blocks[frame.blocks + cleanup as usize];
        for at in (record.first..record.end).rev() {
            let stmt = self.b.stmts[at as usize];
            list = match stmt.kind {
                StmtKind::Drop { place, .. } => match self.plan.op(self.f.body, at) {
                    Some(op) => self.op_list((place, 0, op), stmt.source, list),
                    None => list,
                },
                // (Async destruction's: what is left of the value is
                // reached from the frame.)
                StmtKind::Project(_) => {
                    let block = cleanup;
                    self.list_before(Step::Statement { at, block }, stmt.source, list)
                }
                _ => list,
            };
        }
        list
    }

    /// The cleanup of a call whose edge goes to chain `cleanup`.
    pub(super) fn edge_list(&mut self, frame: Frame, cleanup: u32) -> u32 {
        match self.chain_list(frame, cleanup) {
            NONE => NOTHING,
            list => list,
        }
    }

    /// The block a group's pending exception, saved for the resume block,
    /// goes on in to chain `cleanup`.
    pub(super) fn saved_entry(&mut self, frame: Frame, cleanup: u32) -> u32 {
        let target = self.edge_list(frame, cleanup);
        let label = self.label();
        self.f.eh.lists.saved.push((label, target));
        label
    }

    /// `op` on what is `offset` bytes into `place`, then list `next`: the
    /// fields of an open destruction are steps of their own.
    fn op_list(&mut self, (place, offset, op): (Place, u64, Op), source: u32, next: u32) -> u32 {
        match op {
            Op::Nothing => next,
            Op::Fields { first, end } => (first..end).rev().fold(next, |next, at| {
                let part = self.plan.parts[at as usize];
                self.op_list((place, offset + part.offset, part.op), source, next)
            }),
            _ => self.list_before(Step::Place { place, offset, op }, source, next),
        }
    }

    /// Whether each value `op` destroys is destroyed by one call.
    fn calls_once(&self, op: Op) -> bool {
        match op {
            Op::Whole { .. } | Op::Nothing => true,
            Op::Interval { lo, hi, .. } => hi - lo == 1,
            Op::Fields { first, end } => {
                (first..end).all(|at| self.calls_once(self.plan.parts[at as usize].op))
            }
            Op::Variants { first, end, .. } => {
                first + 1 == end && self.is_one_call(self.plan.parts[first as usize].op)
            }
            Op::Elements { .. } | Op::Box { .. } => false,
        }
    }

    /// Whether `op` is one call exactly.
    fn is_one_call(&self, op: Op) -> bool {
        match op {
            Op::Fields { first, end } | Op::Variants { first, end, .. } => {
                first + 1 == end && self.is_one_call(self.plan.parts[first as usize].op)
            }
            Op::Nothing => false,
            op => self.calls_once(op),
        }
    }

    /// What the exit whose destruction begins at statement `at` of block
    /// `block` destroys from there on, with the cleanup after it, when
    /// each destructor can go to its own list. A generated body's address
    /// of a projection does not outlast its block.
    pub(super) fn exit_list(
        &mut self,
        frame: Frame,
        (at, block): (u32, u32),
        record: Block,
    ) -> Option<u32> {
        let BodyTerm::Cleanup { cleanup, .. } = record.term else {
            return None;
        };
        if !self.shares_cleanup() || self.in_activation() {
            return None;
        }
        let shared = (at..record.end).all(|at| match self.b.stmts[at as usize].kind {
            StmtKind::Drop { .. } => {
                (self.plan.op(self.f.body, at)).is_none_or(|op| self.calls_once(op))
            }
            StmtKind::Live(_)
            | StmtKind::Dead(_)
            | StmtKind::EndStorage { .. }
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. }
            | StmtKind::Mention(_)
            | StmtKind::FakeRead(_)
            | StmtKind::Store { .. } => true,
            _ => false,
        });
        if !shared {
            return None;
        }
        let mut list = self.chain_list(frame, cleanup);
        for at in (at..record.end).rev() {
            let stmt = self.b.stmts[at as usize];
            match stmt.kind {
                StmtKind::Drop { place, .. } => {
                    if let Some(op) = self.plan.op(self.f.body, at) {
                        list = self.op_list((place, 0, op), stmt.source, list);
                    }
                }
                StmtKind::Store { .. } => {
                    list = self.list_before(Step::Statement { at, block }, stmt.source, list);
                }
                _ => {}
            }
        }
        Some(list)
    }

    /// Goes past statement `at` of a shared exit's list, if it is a step
    /// of its own.
    pub(super) fn past_statement(&mut self, at: u32) {
        let eh = &mut self.f.eh;
        if let Some(node) = eh.lists.nodes.get(eh.rest as usize)
            && matches!(node.step, Step::Statement { at: step, .. } if step == at)
        {
            eh.rest = node.next;
        }
    }

    /// Emits destructor call `call`, the next step of the list being gone
    /// through: its pad goes to the steps after it, or, of a loop, to the
    /// elements after its own.
    pub(super) fn listed_call(&mut self, call: Inst) {
        let eh = &mut self.f.eh;
        let node = eh.lists.nodes[eh.rest as usize];
        if !matches!(node.step, Step::Elements(_)) {
            eh.rest = node.next;
        }
        eh.target = match eh.rest {
            NONE => NOTHING,
            list => list,
        };
        self.eh_begin();
        self.emit(call);
        self.eh_after();
    }

    /// A loop's list before list `next`: [`Lower::begin_loop`] says which
    /// elements it destroys.
    pub(super) fn loop_list(&mut self, next: u32) -> u32 {
        let lists = &mut self.f.eh.lists;
        let at = lists.loops.len() as u32;
        lists.loops.push(None);
        lists.before(Step::Elements(at), 0, next)
    }

    /// States the loop a shared list has come to.
    pub(super) fn begin_loop(&mut self, elements: Loop) {
        let eh = &mut self.f.eh;
        if eh.group == Group::Shared
            && let Step::Elements(at) = eh.lists.nodes[eh.rest as usize].step
        {
            eh.lists.loops[at as usize] = Some(elements);
        }
    }

    /// Goes past the loop [`Lower::begin_loop`] stated.
    pub(super) fn end_loop(&mut self) {
        let eh = &mut self.f.eh;
        if eh.group == Group::Shared {
            eh.rest = eh.lists.nodes[eh.rest as usize].next;
        }
    }

    /// Emits the pads of the body's calls and the lists they go to, after
    /// its other blocks. A glue procedure has no `frame`.
    pub(super) fn finish_lists(&mut self, frame: Option<Frame>) -> LResult<()> {
        self.f.eh.group = Group::None;
        let pads = std::mem::take(&mut self.f.eh.pads);
        let mut lists = std::mem::take(&mut self.f.eh.lists);
        let saved = std::mem::take(&mut lists.saved);
        if pads.is_empty() && saved.is_empty() {
            return Ok(());
        }
        let sole = pads.len() == 1 && saved.is_empty();
        let ends = lists.count(pads.iter().chain(&saved).map(|&(_, target)| target));
        for node in lists.nodes.iter_mut().filter(|node| node.ways > 1) {
            node.label = self.label();
        }
        let end = match ends {
            1 => End::Here,
            _ => End::Block(match self.f.eh.resume {
                NONE => self.label(),
                resume => resume,
            }),
        };
        let handler = self.label();
        let mut handled = false;
        for (i, &(entry, target)) in pads.iter().chain(&saved).enumerate() {
            self.start(entry);
            let mut end = end;
            if i < pads.len() {
                let exception = self.pad_exception(!sole);
                if sole {
                    end = End::Pad(exception);
                }
            }
            let at = listed(target);
            if at == NONE || lists.nodes[at as usize].label != NONE {
                self.leave(&lists, at, end);
            } else {
                handled = true;
                self.run(frame, &lists, (at, handler), end)?;
            }
        }
        for at in 0..lists.nodes.len() {
            if lists.nodes[at].label != NONE {
                handled = true;
                self.start(lists.nodes[at].label);
                self.run(frame, &lists, (at as u32, handler), end)?;
            }
        }
        if let (End::Block(resume), false) = (end, sole) {
            self.start(resume);
            let term = self.resume_term();
            self.terminate(term);
        }
        if handled {
            self.eh_aborts(handler);
        }
        lists.clear();
        self.f.eh.lists = lists;
        self.f.eh.pads = pads;
        self.f.eh.pads.clear();
        Ok(())
    }

    /// The steps from node `at` to the list's end or the next block.
    fn run(
        &mut self,
        frame: Option<Frame>,
        lists: &Lists,
        (mut at, handler): (u32, u32),
        end: End,
    ) -> LResult<()> {
        self.emit(Inst::EhTry { handler });
        loop {
            let node = lists.nodes[at as usize];
            self.step(frame, lists, node)?;
            at = node.next;
            if at == NONE || lists.nodes[at as usize].label != NONE {
                break;
            }
        }
        self.emit(Inst::EhEnd);
        self.leave(lists, at, end);
        Ok(())
    }

    /// Goes to the block of node `at`, or resumes after the last step.
    fn leave(&mut self, lists: &Lists, at: u32, end: End) {
        let term = match (at, end) {
            (NONE, End::Pad(exception)) => self.resume_with(exception),
            (NONE, End::Here) => self.resume_term(),
            (NONE, End::Block(resume)) => Term::Jump(resume),
            _ => Term::Jump(lists.nodes[at as usize].label),
        };
        self.terminate(term);
    }

    fn step(&mut self, frame: Option<Frame>, lists: &Lists, node: Node) -> LResult<()> {
        let value = Operand::Param(0);
        match node.step {
            Step::Place { place, offset, op } => {
                let frame = frame.expect("a body's step");
                self.lower_op(frame, Base::Place(place, node.source), offset, op)?;
            }
            Step::Statement { at, block } => {
                self.statement_step(frame.expect("a body's step"), at, block)?;
            }
            Step::Leaf {
                slot,
                offset,
                recipe,
            } => {
                let base = self.slot_addr(slot);
                let ptr = self.offset_ptr(base, offset);
                self.call_glue(recipe, ptr);
            }
            Step::Field {
                outer,
                field,
                offset,
                recipe,
            } => self.glue_field((outer, field), offset, value, recipe),
            Step::Destructor(def) => self.call_proc(def, value),
            Step::Variants(n) => self.glue_variants(n),
            Step::Elements(at) => {
                let elements = lists.loops[at as usize].expect("a lowered loop");
                self.rest_of_loop(elements);
            }
            Step::Content => unreachable!("nothing unwinds before a box's content"),
        }
        Ok(())
    }

    fn statement_step(&mut self, frame: Frame, at: u32, block: u32) -> LResult<()> {
        let stmt = self.b.stmts[at as usize];
        let term = self.b.blocks[frame.blocks + block as usize].term;
        let saved = self.load_stored(frame, block, Some(stmt.kind), term);
        match stmt.kind {
            StmtKind::Store { place, value } => {
                self.store_stmt(frame, (place, value), stmt.source)?;
            }
            StmtKind::Project(p) => self.project(frame, p, stmt.source)?,
            _ => unreachable!("a store or projection"),
        }
        self.flag_events(at);
        self.restore_stored(saved);
        Ok(())
    }

    /// Begins the handler of a call's pad: its exception, saved for the
    /// resume block if `saves`.
    fn pad_exception(&mut self, saves: bool) -> Operand {
        if !self.f.eh.unwinds {
            self.emit(Inst::EhCatchAll { selector: 1 });
            return self.exception();
        }
        let exception = self.exception();
        self.emit(Inst::EhEnd);
        if saves {
            let slot = self.resume_slot();
            self.store(Ty::Ptr, exception, slot);
        }
        exception
    }
}
