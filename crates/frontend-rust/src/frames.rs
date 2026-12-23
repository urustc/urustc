//! What a generated body keeps across its suspensions.
//!
//! An async block or function, a `gen` block or a `#[coroutine]` closure
//! runs as one procedure per activation. Whatever an activation makes and
//! a later one reads lives in the body's value, its *frame*, instead of
//! the procedure's own storage ([`crate::types::layout::Frame`]). This
//! phase decides what that is for each concrete instance, once the
//! instances are selected and their destruction is planned; then every
//! type is laid out again over the frames, and lowering follows.
//!
//! A frame saves a *cell*: a local, or a value (a temporary). A cell whose
//! address the body takes is needed from there to its storage's end,
//! whoever holds the address; any other from where it is written to its
//! last reader. The cells needed where a suspended body continues (its
//! next activation, or its cancellation) are saved. A `project`ed address
//! is never saved, as a movable frame moves between activations: what it
//! is formed from is needed instead, and a block that continues after a
//! suspension forms it again ([`Saves::reformed`]).
//!
//! Two saved cells share storage unless one is written while the other is
//! needed, or while a statement reads the other: an N-await body's frame
//! holds its largest child, not all of them.
//!
//! Each cell's blocks are found by a walk of its own from its readers (or
//! its starts), so the work is the sum of the ranges, not the product of
//! the cells and the blocks.

use crate::bodies::{
    Block, Bodies, EndKind, ExtLink, Place, ProjKind, Role, Rvalue, StmtKind, Term,
};
use crate::drops::{Op, Plan};
use crate::lower::LowerError;
use crate::monomorphization::Mono;
use crate::names::{Crate, FxMap, NONE};
use crate::types::generated::Generated;
use crate::types::layout::{Frame, Saved};
use crate::types::ty::{Region, TyId, TyKind};
use crate::types::{Scalar, TypeError, Typed};

/// The most steps the cells' walks may take over a crate: linear in its
/// bodies for any authored shape.
const MAX_WORK: u64 = 200_000_000;
const LIMIT: &str = "generated frame analysis exceeds its work limit";

/// What one concrete generated body saves, for its lowering.
#[derive(Clone, Debug, Default)]
pub struct Saves {
    /// The closure type its frame is of, regions erased.
    pub ty: TyId,
    /// What the protocol's member takes it by: `Pin<&mut _>`, `&mut _`.
    pub receiver: TyId,
    /// Each saved local's index in the frame's cells.
    pub locals: FxMap<u32, u32>,
    /// Each saved value's.
    pub values: FxMap<u32, u32>,
    /// The projections a block may use after a suspension their forming
    /// precedes: such a use forms them again.
    pub reformed: FxMap<u32, ()>,
    /// The body's suspending blocks, ascending: the frame's state names
    /// one by its index.
    pub suspends: Vec<u32>,
}

/// The generated instances' frames, by body index.
#[derive(Debug, Default)]
pub struct Frames {
    pub bodies: FxMap<u32, Saves>,
    /// The instance of each erased generated type.
    pub instances: FxMap<TyId, u32>,
}

/// Decides the frames of `mono`'s generated instances, states them in
/// `typed`'s layouts and lays every type out over them. `plan`'s offsets
/// and `mono`'s strides follow.
pub fn build(
    k: &Crate,
    typed: &mut Typed,
    b: &Bodies,
    plan: &mut Plan,
    mono: &mut Mono,
) -> Result<Frames, LowerError> {
    let mut out = Frames::default();
    let mut work = 0;
    // The template of each closure's instances: its first body.
    let mut templates: FxMap<u32, u32> = FxMap::default();
    for i in 0..mono.instances.len() {
        let instance = mono.instances[i];
        let (body, item) = (instance.body, instance.item);
        if body == NONE || item == NONE || typed.types.generated(item).is_none() {
            continue;
        }
        if templates.is_empty() {
            for (at, body) in b.bodies.iter().enumerate() {
                templates.entry(body.closure).or_insert(at as u32);
            }
        }
        let template = templates[&b.bodies[instance.body as usize].closure];
        let (saves, frame) = Analysis::new(typed, b, plan, instance.body, template, &mut work)
            .run()
            .ok_or(LowerError::new(0, 0, LIMIT))?;
        let saves = Saves {
            ty: instance.item,
            receiver: typed.resume_receiver(instance.item),
            ..saves
        };
        typed.layouts.frames.insert(instance.item, frame);
        out.bodies.insert(instance.body, saves);
        out.instances.insert(instance.item, i as u32);
    }
    if out.bodies.is_empty() {
        return Ok(out);
    }
    let located = |e: crate::types::TypeError| LowerError::new(e.file, e.offset, e.message);
    typed.instantiate_own_records().map_err(located)?;
    let renewed = typed.layouts.renewed();
    let old = std::mem::replace(&mut typed.layouts, renewed);
    typed.layouts.frames.clone_from(&old.frames);
    crate::types::layout::extend(&typed.types, &typed.adts, k, &mut typed.layouts)
        .map_err(located)?;
    plan.rebase(typed, b, &old);
    mono.rebase(typed, b);
    Ok(out)
}

/// States what the suspensions of each of the crate's generated bodies
/// hold, over its generics ([`crate::types::witness`]): rustc's
/// `mir_coroutine_witnesses`, coarser than what a frame saves. A match
/// guard's view of a binding is a reference to it.
pub fn witnesses(typed: &mut Typed, b: &Bodies, plan: &Plan) -> Result<(), TypeError> {
    let mut work = 0;
    for at in 0..b.bodies.len() as u32 {
        let id = b.bodies[at as usize].closure;
        let shape = typed.types.closures.get(id as usize);
        if shape.is_none_or(|s| s.generated.is_none() || s.witnesses.is_some()) {
            continue;
        }
        let immovable = shape
            .and_then(|s| s.generated)
            .is_some_and(Generated::is_immovable);
        let held = Analysis::new(typed, b, plan, at, at, &mut work).held(immovable);
        let held = held.ok_or_else(|| TypeError::new(0, 0, LIMIT))?;
        let held: Vec<TyId> = (held.into_iter())
            .map(|(ty, view)| {
                let ty = typed.types.erase_regions(ty);
                match view {
                    false => ty,
                    true => typed.types.intern(TyKind::Reference {
                        mutable: false,
                        region: Region::STATIC,
                        referent: ty,
                    }),
                }
            })
            .collect();
        let held = typed.types.intern_list(&held);
        typed.types.closures[id as usize].witnesses = Some(held);
    }
    Ok(())
}

/// What a statement does to a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// Reads it, or an address within it.
    Use,
    /// Takes its address, or one within it (after a [`Act::Use`]).
    Borrow,
    /// Moves it whole, one that destruction would run code for (after a
    /// [`Act::Use`]; only for [`Analysis::held`]).
    Move,
    /// Writes it whole: what it held is not needed before.
    Def,
    /// Writes a part of it.
    Part,
    /// Its storage begins.
    Start,
    /// Its storage ends.
    End,
}

/// One statement's effect on one cell, at a body-relative block and the
/// statement's position (a terminator is past the last).
#[derive(Clone, Copy, Debug)]
struct Event {
    cell: u32,
    block: u32,
    at: u32,
    act: Act,
}

/// The cells of a body: its locals, its values, then (to find where they
/// are formed again, never saved) its projections.
struct Analysis<'a> {
    typed: &'a Typed,
    b: &'a Bodies,
    plan: &'a Plan,
    at: usize,
    template: u32,
    locals: usize,
    values: usize,
    blocks: usize,
    projections: usize,
    /// The numbers of locals, of values and of projections.
    counts: [u32; 3],
    work: &'a mut u64,
    events: Vec<Event>,
    /// Per cell, whether the body takes its address.
    borrowed: Vec<bool>,
    preds: Vec<Vec<u32>>,
    succs: Vec<[u32; 2]>,
    /// Whether what its suspensions hold is found as rustc does, before
    /// destruction is elaborated ([`Analysis::held`]).
    built: bool,
}

impl<'a> Analysis<'a> {
    fn new(
        typed: &'a Typed,
        b: &'a Bodies,
        plan: &'a Plan,
        at: u32,
        template: u32,
        work: &'a mut u64,
    ) -> Analysis<'a> {
        let at = at as usize;
        let [locals, values, _, blocks, projections] = b.ranges(at);
        let counts = [&locals, &values, &projections].map(|r| r.len() as u32);
        Analysis {
            typed,
            b,
            plan,
            at,
            template,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            counts,
            work,
            events: Vec::new(),
            borrowed: vec![false; (counts[0] + counts[1]) as usize],
            preds: vec![Vec::new(); blocks.len()],
            succs: Vec::new(),
            built: false,
        }
    }

    fn block(&self, block: u32) -> Block {
        self.b.blocks[self.blocks + block as usize]
    }

    /// Spends `units` of work; `None` past the limit.
    fn spend(&mut self, units: u64) -> Option<()> {
        *self.work += units;
        (*self.work <= MAX_WORK).then_some(())
    }

    /// The events of every cell, by cell.
    fn all_events(&mut self) -> Option<Vec<Event>> {
        let count = self.preds.len() as u32;
        self.edges(count);
        for block in 0..count {
            self.scan(block);
        }
        self.storage_ends();
        self.spend(self.events.len() as u64)?;
        // (Stable: a statement's events keep their order.)
        self.events.sort_by_key(|e| (e.cell, e.block, e.at));
        Some(std::mem::take(&mut self.events))
    }

    /// The types its suspensions hold, each once, and whether each is a
    /// guard view's place: rustc's `locals_live_across_suspend_points`. A
    /// cell is held where its storage is required (written, and not moved
    /// whole since unless it was borrowed) and it is live, its destruction
    /// a use though it was moved from; the address of an `immovable`
    /// body's cell keeps it live as well.
    fn held(mut self, immovable: bool) -> Option<Vec<(TyId, bool)>> {
        self.built = true;
        let events = self.all_events()?;
        let mut seen = FxMap::default();
        let cells = self.counts[0] + self.counts[1];
        let mut out: Vec<(TyId, bool)> = Vec::new();
        for run in events.chunk_by(|a, b| a.cell == b.cell) {
            let cell = run[0].cell;
            if cell == 0 || cell >= cells {
                continue;
            }
            let ty = self.cell_ty(cell);
            if !seen.contains_key(&ty) && self.suspended(run, immovable)? {
                seen.insert(ty, ());
                out.push(ty);
            }
        }
        for ty in self.yielded() {
            if seen.insert((ty, false), ()).is_none() {
                out.push((ty, false));
            }
        }
        Some(out)
    }

    /// Whether a suspension holds the cell of `run` ([`Analysis::held`]).
    fn suspended(&mut self, run: &[Event], immovable: bool) -> Option<bool> {
        const REQUIRED: u8 = 1;
        const BORROWED: u8 = 2;
        let live = self.needed(run)?;
        let live: FxMap<u32, ()> = live.into_iter().map(|b| (b, ())).collect();
        let mut of_block: FxMap<u32, &[Event]> = FxMap::default();
        of_block.extend((run.chunk_by(|a, b| a.block == b.block)).map(|e| (e[0].block, e)));
        // A parameter's storage begins with its argument in it.
        let cell = run[0].cell as usize;
        let parameter = cell < self.counts[0] as usize
            && matches!(self.b.locals[self.locals + cell].role, Role::Parameter(_));
        let started = if parameter { REQUIRED } else { 0 };
        let after = |block: u32, mut state: u8| {
            for e in of_block.get(&block).copied().unwrap_or_default() {
                match e.act {
                    Act::Use => {}
                    Act::Def | Act::Part => state |= REQUIRED,
                    Act::Borrow => state |= REQUIRED | BORROWED,
                    Act::Move if state & BORROWED == 0 => state = 0,
                    Act::Move => {}
                    Act::Start => state = started,
                    Act::End => state = 0,
                }
            }
            state
        };
        // Each reached block's state at its entry: the union of its
        // predecessors' at their ends.
        let mut entry: FxMap<u32, u8> = FxMap::default();
        let mut work: Vec<u32> = of_block.keys().copied().collect();
        work.retain(|&b| after(b, 0) != 0);
        while let Some(block) = work.pop() {
            self.spend(1)?;
            let state = after(block, entry.get(&block).copied().unwrap_or(0));
            if state == 0 {
                continue;
            }
            let required = state & REQUIRED != 0;
            if let Term::Suspend { next, cancel, .. } = self.block(block).term
                && required
                && (immovable && state & BORROWED != 0
                    || live.contains_key(&next)
                    || live.contains_key(&cancel))
            {
                return Some(true);
            }
            for s in self.succs[block as usize] {
                if s == NONE {
                    continue;
                }
                let known = entry.entry(s).or_insert(0);
                if *known | state != *known {
                    *known |= state;
                    work.push(s);
                }
            }
        }
        Some(false)
    }

    /// The types of the yielded values that destroying runs code for:
    /// rustc finds what is live while the moved operand's destruction
    /// still follows the suspension. (A constant item is no temporary.)
    fn yielded(&self) -> Vec<TyId> {
        let mut out = Vec::new();
        for block in 0..self.preds.len() as u32 {
            let Term::Suspend { value, .. } = self.block(block).term else {
                continue;
            };
            if value == NONE {
                continue;
            }
            let value = self.b.values[self.values + value as usize];
            let owns = self.typed.layouts.get(value.ty).needs_drop();
            if owns && !matches!(value.rvalue, Rvalue::Constant(_)) {
                out.push(value.ty);
            }
        }
        out
    }

    fn run(mut self) -> Option<(Saves, Frame)> {
        let count = self.preds.len() as u32;
        let events = self.all_events()?;
        // Where a suspended body continues.
        let mut continues = vec![false; count as usize];
        let mut suspends = Vec::new();
        for block in 0..count {
            if let Term::Suspend { next, cancel, .. } = self.block(block).term {
                suspends.push(block);
                for target in [next, cancel] {
                    if target != NONE {
                        continues[target as usize] = true;
                    }
                }
            }
        }
        let mut saves = Saves {
            suspends,
            ..Saves::default()
        };
        let cells = self.counts[0] + self.counts[1];
        let mut saved: Vec<u32> = Vec::new();
        let mut live: Vec<Vec<u32>> = vec![Vec::new(); count as usize];
        for run in events.chunk_by(|a, b| a.cell == b.cell) {
            let cell = run[0].cell;
            // The environment is the frame's own captures.
            if cell == 0 {
                continue;
            }
            let mut blocks = self.needed(run)?;
            if cell < cells && self.borrowed[cell as usize] {
                self.stored(run, &mut blocks)?;
            }
            if !blocks.iter().any(|&b| continues[b as usize]) {
                continue;
            }
            if cell >= cells {
                saves.reformed.insert(cell - cells, ());
                continue;
            }
            let index = saved.len() as u32;
            match cell.checked_sub(self.counts[0]) {
                Some(value) => saves.values.insert(value, index),
                None => saves.locals.insert(cell, index),
            };
            saved.push(cell);
            for block in blocks {
                live[block as usize].push(index);
            }
        }
        let frame = self.frame(&events, &saved, &live)?;
        Some((saves, frame))
    }

    /// The executable edges. A suspension continues in its next
    /// activation or its cancellation.
    fn edges(&mut self, count: u32) {
        for block in 0..count {
            let succ = match self.block(block).term {
                Term::Jump(t) | Term::FalseEdge { real: t, .. } => [t, NONE],
                Term::Branch { then, els, .. } => [then, els],
                Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
                    [next, cleanup]
                }
                Term::Suspend { next, cancel, .. } => [next, cancel],
                Term::Return(_)
                | Term::Unreachable
                | Term::Open
                | Term::Resume
                | Term::Cancelled => [NONE, NONE],
            };
            for s in succ {
                if s != NONE {
                    self.preds[s as usize].push(block);
                }
            }
            self.succs.push(succ);
        }
    }

    /// The cell `place` is rooted in, and whether it is reached through
    /// a pointer held there.
    fn root(&self, mut place: Place) -> Option<(u32, bool)> {
        let mut through = false;
        loop {
            match place {
                Place::Local(l) => return Some((l, through)),
                Place::Temporary(v) => return Some((self.counts[0] + v, through)),
                Place::Static(_) => return None,
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    through |= matches!(proj.kind, ProjKind::Deref { .. });
                    place = proj.base;
                }
            }
        }
    }

    /// Records the events of block `block`.
    fn scan(&mut self, block: u32) {
        let record = self.block(block);
        for at in record.first..record.end {
            let start = self.events.len();
            self.statement(at);
            for e in &mut self.events[start..] {
                (e.block, e.at) = (block, at - record.first);
            }
        }
        let start = self.events.len();
        match record.term {
            Term::Branch { cond: v, .. } | Term::Return(v) | Term::Suspend { value: v, .. } => {
                self.read(v)
            }
            _ => {}
        }
        for e in &mut self.events[start..] {
            (e.block, e.at) = (block, record.end - record.first);
        }
    }

    fn event(&mut self, cell: u32, act: Act) {
        self.events.push(Event {
            cell,
            block: 0,
            at: 0,
            act,
        });
    }

    /// Reads value `v`: a function item or a small literal has no
    /// storage, and a region-only retyping may be its operand's.
    fn read(&mut self, mut v: u32) {
        while v != NONE {
            let value = self.b.values[self.values + v as usize];
            let literal = |at: u32| {
                matches!(
                    self.b.scalars[at as usize],
                    Scalar::Integer(_) | Scalar::Bool(_) | Scalar::Char(_)
                )
            };
            match value.rvalue {
                Rvalue::Unit | Rvalue::Function(_) | Rvalue::Asm(_) => return,
                Rvalue::Scalar(at) if literal(at) => return,
                _ => {}
            }
            self.event(self.counts[0] + v, Act::Use);
            match value.rvalue {
                Rvalue::Constrain(inner) => v = inner,
                _ => return,
            }
        }
    }

    /// Reads `place`: its root and what its projections were formed
    /// from, however long ago.
    fn reach(&mut self, mut place: Place) {
        while let Place::Projection(p) = place {
            let proj = self.b.projections[self.projections + p as usize];
            self.event(self.counts[0] + self.counts[1] + p, Act::Use);
            for v in proj.kind.operands() {
                self.read(v);
            }
            place = proj.base;
        }
        match place {
            Place::Local(l) => self.event(l, Act::Use),
            Place::Temporary(v) => self.read(v),
            _ => {}
        }
    }

    fn statement(&mut self, at: u32) {
        let projection = self.counts[0] + self.counts[1];
        match self.b.stmts[at as usize].kind {
            StmtKind::Live(l) => self.event(l, Act::Start),
            StmtKind::Dead(l) => self.event(l, Act::End),
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                while local != NONE {
                    self.event(local, Act::End);
                    if local == first {
                        break;
                    }
                    local = self.b.locals[self.locals + local as usize].parent;
                }
            }
            StmtKind::Store { place, value } => {
                self.read(value);
                match place {
                    Place::Local(l) => self.event(l, Act::Def),
                    Place::Projection(p) => {
                        let root = self.root(place);
                        self.reach_base(p);
                        match root {
                            Some((cell, false)) => self.event(cell, Act::Part),
                            _ => self.reach(place),
                        }
                    }
                    place => self.reach(place),
                }
            }
            StmtKind::Value(v) => {
                self.operands(self.b.values[self.values + v as usize].rvalue);
                self.event(self.counts[0] + v, Act::Def);
            }
            StmtKind::Project(p) => {
                self.reach_base(p);
                self.event(projection + p, Act::Def);
            }
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(self.projections, proj, steps, &mut chain);
                for p in chain {
                    self.reach_base(p);
                    self.event(projection + p, Act::Def);
                }
            }
            StmtKind::BindView(at) => {
                let bind = self.b.view_binds[at as usize];
                self.reach(bind.place);
                // (rustc's view is a reference; the commit reads the place.)
                if self.built {
                    self.borrow(bind.place);
                }
                self.event(bind.view, Act::Def);
            }
            StmtKind::Drop { place, .. } => {
                let runs =
                    || matches!(self.plan.op(self.at, at), Some(op) if !matches!(op, Op::Nothing));
                if self.built || runs() {
                    self.reach(place);
                }
                // (rustc's `MaybeBorrowedLocals`: what destroys it may
                // keep the address it was given. A temporary's storage
                // ends there.)
                match place {
                    _ if !self.built => {}
                    Place::Temporary(v) => self.event(self.counts[0] + v, Act::End),
                    place => self.borrow(place),
                }
            }
            // (rustc's fake reads.)
            StmtKind::GuardSuccess { first, end } if self.built => {
                for bind in &self.b.view_binds[first as usize..end as usize] {
                    self.event(bind.view, Act::Use);
                }
            }
            StmtKind::Mention(_)
            | StmtKind::FakeRead(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. } => {}
        }
    }

    /// The body holds the address of `place` from here.
    fn borrow(&mut self, place: Place) {
        if let Some((cell, false)) = self.root(place) {
            self.borrowed[cell as usize] = true;
            self.event(cell, Act::Borrow);
        }
    }

    /// Moves the whole of `place`, if it is a cell that owns something.
    fn moved(&mut self, place: Place) {
        if let (true, Place::Local(_) | Place::Temporary(_)) = (self.built, place)
            && let Some((cell, _)) = self.root(place)
            && self.typed.layouts.get(self.cell_ty(cell).0).needs_drop()
        {
            self.event(cell, Act::Move);
        }
    }

    /// Reads what projection `p` is formed from.
    fn reach_base(&mut self, p: u32) {
        let proj = self.b.projections[self.projections + p as usize];
        for v in proj.kind.operands() {
            self.read(v);
        }
        self.reach(proj.base);
    }

    /// Reads the operands of `rvalue`.
    fn operands(&mut self, rvalue: Rvalue) {
        match rvalue {
            Rvalue::Borrow(place) => {
                self.reach(place);
                self.borrow(place);
            }
            Rvalue::Read(place) => {
                self.reach(place);
                self.moved(place);
            }
            Rvalue::IsVariant { place, .. } | Rvalue::TextEq { place, .. } | Rvalue::Len(place) => {
                self.reach(place)
            }
            Rvalue::Constrain(v)
            | Rvalue::Reify(v)
            | Rvalue::Repeat(v)
            | Rvalue::Unary { operand: v, .. }
            | Rvalue::Cast { value: v, .. } => self.read(v),
            Rvalue::Binary { left, right, .. } => {
                self.read(left);
                self.read(right);
            }
            Rvalue::Aggregate { args, .. } => self.list(args),
            Rvalue::Call { callee, args, .. } => {
                self.read(callee);
                self.list(args);
            }
            Rvalue::Unit
            | Rvalue::Scalar(_)
            | Rvalue::Function(_)
            | Rvalue::Constant(_)
            | Rvalue::Assoc { .. }
            | Rvalue::Asm(_)
            | Rvalue::Validate(_)
            | Rvalue::Text(_)
            | Rvalue::Resumed => {}
        }
    }

    fn list(&mut self, args: u32) {
        let count = self.b.args[args as usize];
        for i in 0..count {
            self.read(self.b.args[(args + 1 + i) as usize]);
        }
    }

    /// Records the ends of storage without a statement of its own: a
    /// borrowed temporary's with its scope's, extended storage with its
    /// `let`'s ([`crate::bodies::TempEnd`], the template's).
    fn storage_ends(&mut self) {
        let ends = &self.b.temp_ends;
        let lo = ends.partition_point(|e| e.body < self.template);
        let hi = ends.partition_point(|e| e.body <= self.template);
        let entries = |kind: EndKind| {
            let mut out = Vec::new();
            match kind {
                EndKind::Extended(entry) => out.push(entry),
                EndKind::Linked { top, floor } => {
                    let mut link = top;
                    while link != floor && link != NONE {
                        let ExtLink { entry, below } = self.b.ext_links[link as usize];
                        out.push(entry);
                        link = below;
                    }
                }
                EndKind::Scoped { .. } | EndKind::Local(_) => {}
            }
            out
        };
        let mut extended: FxMap<u32, ()> = FxMap::default();
        for e in &ends[lo..hi] {
            extended.extend(entries(e.kind).into_iter().map(|entry| (entry, ())));
        }
        let template = self.b.ranges(self.template as usize)[3].start;
        let mut found = Vec::new();
        for e in &ends[lo..hi] {
            let first = self.b.blocks[template + e.block as usize].first;
            let at = e.at - first;
            let cell = |place: Place| match place {
                Place::Temporary(v) => self.counts[0] + v,
                Place::Local(l) => l,
                _ => unreachable!("a storage root"),
            };
            let mut end = |cell: u32| {
                found.push(Event {
                    cell,
                    block: e.block,
                    at,
                    act: Act::End,
                });
            };
            match e.kind {
                // (The scoped end of extended storage ends nothing.)
                EndKind::Scoped { value, .. } if !extended.contains_key(&value) => {
                    end(self.counts[0] + value);
                }
                EndKind::Local(l) => end(l),
                kind => {
                    for entry in entries(kind) {
                        end(cell(ExtLink::root(entry)));
                    }
                }
            }
        }
        // An end precedes the statement it is recorded at.
        found.append(&mut self.events);
        self.events = found;
    }

    /// The blocks at whose entry the cell of `run` (its events, by block)
    /// is needed: those with a path to a reader that no writer is on. The
    /// end of its storage is neither: the statement it is recorded at may
    /// destroy it (`let r = &*Box::new(v);`, the box extended).
    fn needed(&mut self, run: &[Event]) -> Option<Vec<u32>> {
        let mut out = Vec::new();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        // The blocks the walk stops in: the cell is written there.
        let mut closed: FxMap<u32, ()> = FxMap::default();
        let reads = |e: &Event| matches!(e.act, Act::Use | Act::Borrow | Act::Part);
        for events in run.chunk_by(|a, b| a.block == b.block) {
            let block = events[0].block;
            let mut acts = (events.iter()).filter(|e| !matches!(e.act, Act::Move | Act::End));
            if acts.clone().next().is_some_and(reads) {
                seen.insert(block, ());
                out.push(block);
            }
            if acts.any(|e| !reads(e)) {
                closed.insert(block, ());
            }
        }
        let mut at = 0;
        while let Some(&block) = out.get(at) {
            at += 1;
            self.spend(1 + self.preds[block as usize].len() as u64)?;
            for &p in &self.preds[block as usize] {
                if !closed.contains_key(&p) && seen.insert(p, ()).is_none() {
                    out.push(p);
                }
            }
        }
        Some(out)
    }

    /// Adds to `out` the blocks at whose entry the address of the cell of
    /// `run` may be held: those a path from a borrow of it reaches before
    /// its storage ends.
    fn stored(&mut self, run: &[Event], out: &mut Vec<u32>) -> Option<()> {
        // Per block that decides it, whether the address is held after it.
        let mut after: FxMap<u32, bool> = FxMap::default();
        let mut work = Vec::new();
        for events in run.chunk_by(|a, b| a.block == b.block) {
            let block = events[0].block;
            let decides = |e: &&Event| matches!(e.act, Act::Borrow | Act::Start | Act::End);
            if let Some(e) = events.iter().rev().find(decides) {
                after.insert(block, e.act == Act::Borrow);
                if e.act == Act::Borrow {
                    work.push(block);
                }
            }
        }
        let mut known: FxMap<u32, ()> = out.iter().map(|&b| (b, ())).collect();
        let mut seen: FxMap<u32, ()> = FxMap::default();
        while let Some(block) = work.pop() {
            self.spend(1)?;
            for s in self.succs[block as usize] {
                if s == NONE || seen.insert(s, ()).is_some() {
                    continue;
                }
                if known.insert(s, ()).is_none() {
                    out.push(s);
                }
                if !after.contains_key(&s) {
                    work.push(s);
                }
            }
        }
        Some(())
    }

    /// The frame of the cells `saved`, each needed at the entry of the
    /// blocks `live` lists it in.
    fn frame(&mut self, events: &[Event], saved: &[u32], live: &[Vec<u32>]) -> Option<Frame> {
        let index: FxMap<u32, u32> = (saved.iter().enumerate())
            .map(|(i, &cell)| (cell, i as u32))
            .collect();
        let mut of_block: Vec<Vec<Event>> = vec![Vec::new(); live.len()];
        for &e in events {
            if let Some(&cell) = index.get(&e.cell) {
                of_block[e.block as usize].push(Event { cell, ..e });
            }
        }
        let mut pairs: FxMap<(u32, u32), ()> = FxMap::default();
        for (block, mut events) in of_block.into_iter().enumerate() {
            if events.is_empty() {
                continue;
            }
            events.sort_by_key(|e| e.at);
            let held = |cell: u32| self.borrowed[saved[cell as usize] as usize];
            // Forward: the borrowed cells in use at each write.
            let mut using: FxMap<u32, ()> = FxMap::default();
            using.extend((live[block].iter()).filter(|&&c| held(c)).map(|&c| (c, ())));
            // Backward: the others needed after it.
            let mut after: FxMap<u32, ()> = FxMap::default();
            for s in self.succs[block] {
                if s != NONE {
                    let live = live[s as usize].iter().filter(|&&c| !held(c));
                    after.extend(live.map(|&c| (c, ())));
                }
            }
            let mut spent = 0;
            let mut conflict = |cell: u32, with: &FxMap<u32, ()>| {
                spent += 1 + with.len() as u64;
                for &c in with.keys() {
                    if c != cell {
                        pairs.insert((c.min(cell), c.max(cell)), ());
                    }
                }
            };
            for e in &events {
                match e.act {
                    Act::Use | Act::Borrow | Act::Move => {}
                    Act::End => {
                        using.remove(&e.cell);
                    }
                    Act::Start | Act::Def | Act::Part => {
                        conflict(e.cell, &using);
                        if held(e.cell) {
                            using.insert(e.cell, ());
                        }
                    }
                }
            }
            for statement in events.chunk_by(|a, b| a.at == b.at).rev() {
                let writes = || {
                    (statement.iter())
                        .filter(|e| matches!(e.act, Act::Def | Act::Part | Act::Start))
                };
                for e in writes() {
                    conflict(e.cell, &after);
                }
                for e in statement {
                    if matches!(e.act, Act::Def | Act::Start | Act::End) {
                        after.remove(&e.cell);
                    }
                }
                let read = || (statement.iter()).filter(|e| matches!(e.act, Act::Use | Act::Part));
                let reads: FxMap<u32, ()> = read().map(|e| (e.cell, ())).collect();
                for e in writes() {
                    conflict(e.cell, &reads);
                }
                after.extend(read().filter(|e| !held(e.cell)).map(|e| (e.cell, ())));
            }
            self.spend(spent)?;
        }
        let mut conflicts = vec![Vec::new(); saved.len()];
        for (a, b) in pairs.into_keys() {
            conflicts[a as usize].push(b);
            conflicts[b as usize].push(a);
        }
        let cells = saved.iter().zip(conflicts).map(|(&cell, mut conflicts)| {
            conflicts.sort_unstable();
            let ty = match self.cell_ty(cell) {
                (_, true) => NONE,
                (ty, false) => ty,
            };
            // A by-value object callee is its wide pointer.
            if ty != NONE && matches!(self.typed.types.kind(ty), TyKind::Dynamic { .. }) {
                unreachable!("a saved unsized value");
            }
            Saved { ty, conflicts }
        });
        Some(Frame {
            flags: self.plan.bodies.get(self.at).map_or(0, |b| b.flags),
            saved: cells.collect(),
        })
    }

    /// The type of a saved cell, and whether the cell is a guard view: the
    /// address of a place of that type.
    fn cell_ty(&self, cell: u32) -> (TyId, bool) {
        match cell.checked_sub(self.counts[0]) {
            Some(v) => (self.b.values[self.values + v as usize].ty, false),
            None => {
                let local = self.b.locals[self.locals + cell as usize];
                (local.ty, local.role == Role::View)
            }
        }
    }
}
