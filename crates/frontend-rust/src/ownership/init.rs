//! The ownership proof: definite initialization, possible writes and
//! possible moves of every body, on its CFG.
//!
//! Each block's entry state is two packed bitsets over the body's locals:
//! the definitely initialized locals (intersected at a join) and the
//! possibly written ones (united at a join), plus [`super::moves`]'
//! possibly moved paths below whole locals (united). A bounded monotone
//! worklist replays block statements, queuing only successors whose entry
//! state changed, until the states converge; only then are the reached
//! blocks replayed once more, in reverse postorder, to diagnose:
//!
//! - a read (or borrow, or dereference of a reference local) needs
//!   definite initialization and no overlapping moved path;
//! - a by-value read of a non-`Copy` value cannot move it out of a
//!   reference's or pointer's referent, out of static storage, or
//!   through array indexing (an array stays indivisible), or out of a
//!   field of a type with a custom destructor (the projection nearest
//!   the root decides);
//! - indexing an owned array needs all of it initialized;
//! - a store to an immutable local needs no prior possible write;
//! - a store into a field needs its parent structure (no write makes an
//!   uninitialized or wholly moved parent), and a store into any
//!   projection of an owned local needs the local to be mutable;
//! - a store through a reference reads the reference (it must be
//!   initialized and not moved), and every reference it writes through
//!   must be mutable.
//!
//! As in rustc's borrowck (`rustc_borrowck`: blocks in reverse postorder,
//! one uninitialized-use error per local, buffered errors sorted by span),
//! only the first uninitialized read of each local found in that order is
//! a candidate, every other violation is, and the earliest candidate in
//! the source is reported.
//!
//! A parameter's `live` initializes and writes it; any other `live`, and
//! `dead` and `end-storage`, reset a local on that path. Zero-sized
//! locals are checked like any other.

use super::moves::Moved;
use super::{BodyFacts, CopyTable, Inspection, MOVE};
use crate::bodies::{Bodies, Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::lower::{LResult, LowerError};
use crate::names::{Crate, NONE};
use crate::syntax::{ItemKind, Kind, NodeId, UnOp};
use crate::types::Typed;

/// The most 16-byte state cells (a block's two words for 64 locals) a
/// body may use.
pub const MAX_CELLS: u64 = 4_000_000;
/// The most word and statement steps the analysis of one body may charge.
pub const MAX_STEPS: u64 = 32_000_000;
/// The most boundaries one body's selected array partitions may retain.
pub const MAX_BOUNDARIES: u64 = 1_000_000;

const UNINITIALIZED: &str = "local may be uninitialized at this read";
/// A store through a reference that may be uninitialized or moved.
const DEREF_UNINITIALIZED: &str = "dereferenced pointer may be uninitialized or moved";
const ASSIGNED_TWICE: &str = "cannot assign twice to an immutable local";
const VIEW_UNINITIALIZED: &str = "guard binding may be uninitialized or moved";
const MOVED: &str = "local may be uninitialized or moved at this read";
/// A borrow (or raw address) of a place that may be uninitialized or
/// moved, any borrow's (the reference's rule: `&x`, `ref`, an autoref
/// receiver).
const BORROWED: &str = "borrowed place may be uninitialized or moved";
const PATTERN_INPUT: &str = "pattern input may be uninitialized or moved";
const CLOSURE_WILDCARD: &str = "closure wildcard input may be uninitialized or moved";
const COMPLETION: &str = "guard binding may be uninitialized at guard completion";
const INDEXED: &str = "indexed array may be uninitialized or moved";
const MOVE_INDEX: &str = "cannot move a non-Copy value through array indexing";
const MOVE_STATIC: &str = "cannot move a non-Copy value out of static storage";
const MOVE_REFERENCE: &str = "cannot move a non-Copy value out of a reference";
/// The same moves in a constant's body, which the constant machine runs.
const CONST_MOVE_INDEX: &str = "cannot move a non-Copy value through an array index";
const CONST_MOVE_STATIC: &str = "cannot move a non-Copy constant value out of static storage";
const CONST_MOVE_REFERENCE: &str =
    "cannot move a non-Copy constant value out of borrowed or static storage";
const MOVE_DROP: &str = "cannot move a non-Copy field out of a type that implements Drop";
const IMMUTABLE: &str = "cannot assign through an immutable local";
const IMMUTABLE_CAPTURED: &str = "cannot assign through an immutable captured binding";
const IMMUTABLE_CAPTURED_BORROW: &str = "cannot mutably borrow an immutable captured binding";
const IMMUTABLE_BORROW: &str = "cannot mutably borrow an immutable local";
const SHARED: &str = "cannot assign through a shared reference";
const PARENT: &str = "cannot assign a field of an uninitialized or wholly moved value";
const UNION_PARENT: &str = "cannot assign a union field of an uninitialized or wholly moved value";
const IMMUTABLE_STATIC: &str = "cannot assign to immutable static storage";

/// Reusable per-body storage.
#[derive(Default)]
struct Scratch {
    /// Entry states, `words` per block.
    init: Vec<u64>,
    written: Vec<u64>,
    reached: Vec<bool>,
    queued: Vec<bool>,
    queue: std::collections::VecDeque<u32>,
    cur_init: Vec<u64>,
    cur_written: Vec<u64>,
    /// The locals whose uninitialized read is already a candidate.
    reported: Vec<u64>,
    visited: Vec<bool>,
    stack: Vec<(u32, u8)>,
    order: Vec<u32>,
    moves: super::moves::Moves,
    /// The body's guard commits, statement ranges in order.
    commits: Vec<(u32, u32)>,
    guards: super::protect::GuardScratch,
    paths: super::paths::PathScratch,
}

/// Checks every constructed body in body order; a read the typer's
/// constant evaluation reached without a value is its error, reported
/// before ([`crate::types`]'s constant machine). With `inspect`, each
/// body's facts are retained there for the ownership view; `drops` says
/// what the const-checked bodies may destroy.
pub fn check_bodies(
    k: &Crate,
    typed: &Typed,
    bodies: &Bodies,
    mut inspect: Option<&mut Inspection>,
    drops: &crate::sysroot::stability::ConstDrops,
) -> LResult<()> {
    let mut scratch = Scratch::default();
    let copy = CopyTable::new(typed);
    for at in 0..bodies.bodies.len() {
        let mut analysis = check_body(k, typed, bodies, at, (&copy, &mut scratch), drops)?;
        if let Some(facts) = inspect.as_deref_mut() {
            analysis.inspect(facts);
        }
    }
    Ok(())
}

/// Checks body `at` alone, as [`check_bodies`] does each.
pub fn check_one(
    k: &Crate,
    typed: &Typed,
    bodies: &Bodies,
    at: usize,
    copy: &CopyTable,
    drops: &crate::sysroot::stability::ConstDrops,
) -> LResult<()> {
    let state = (copy, &mut Scratch::default());
    check_body(k, typed, bodies, at, state, drops).map(drop)
}

/// Checks body `at`'s ownership, then a `const fn` body's destructions
/// (after its ownership, before the next body: the reference's order);
/// its analysis on success.
fn check_body<'a>(
    k: &'a Crate,
    typed: &'a Typed,
    bodies: &'a Bodies,
    at: usize,
    (copy, scratch): (&'a CopyTable, &'a mut Scratch),
    drops: &crate::sysroot::stability::ConstDrops,
) -> LResult<Analysis<'a>> {
    typed.adts.enter_body(bodies.bodies[at].def);
    let mut analysis = Analysis::new(k, typed, bodies, at, copy, scratch);
    let mut ran = analysis.run();
    if ran.is_ok() && crate::drops::is_const_checked_body(k, bodies, at) {
        ran = crate::drops::check_const_fn_drops(k, typed, bodies, at, copy, drops);
    }
    typed.adts.enter_body(NONE);
    ran.map(|()| analysis)
}

/// How a place selects from its root place.
struct Chain {
    root: Place,
    /// Whether it selects through a dereference.
    deref: bool,
    /// Whether it selects through a reference or pointer's referent
    /// (a dereference other than a guard view's).
    referent: bool,
    /// Whether it selects through an ordinary (non-pattern) index.
    index: bool,
    /// Whether its dereference nearest the root reads a raw pointer.
    raw: bool,
    /// Whether the projection nearest the root that blocks a move is a
    /// field of a type with a custom destructor (rustc's move paths
    /// stop at the first such projection from the root).
    drop_field: bool,
}

struct Analysis<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    at: usize,
    file: u32,
    locals: usize,
    values: usize,
    stmts: usize,
    blocks: usize,
    projections: usize,
    block_count: usize,
    words: usize,
    steps: u64,
    /// The earliest violation found so far: its offset and message.
    found: Option<(u32, &'static str)>,
    copy: &'a CopyTable,
    s: &'a mut Scratch,
}

impl<'a> Analysis<'a> {
    fn new(
        k: &'a Crate,
        typed: &'a Typed,
        b: &'a Bodies,
        at: usize,
        copy: &'a CopyTable,
        s: &'a mut Scratch,
    ) -> Analysis<'a> {
        let [locals, values, stmts, blocks, projections] = b.ranges(at);
        let words = locals.len().div_ceil(64);
        Analysis {
            k,
            typed,
            b,
            at,
            file: b.bodies[at].source.0,
            locals: locals.start,
            values: values.start,
            stmts: stmts.start,
            blocks: blocks.start,
            projections: projections.start,
            block_count: blocks.len(),
            words,
            steps: 0,
            found: None,
            copy,
            s,
        }
    }

    /// The place resolver of this body.
    fn resolver(&self) -> super::protect::Protection<'a> {
        super::protect::Protection {
            k: self.k,
            typed: self.typed,
            b: self.b,
            at: self.at,
            file: self.file,
            locals: self.locals,
            values: self.values,
            blocks: self.blocks,
            projections: self.projections,
            block_count: self.block_count,
            copy: self.copy,
        }
    }

    /// The projections of `place` down to its root place.
    fn chain(&self, mut place: Place) -> Chain {
        let (mut deref, mut referent, mut index) = (false, false, false);
        let (mut drop_field, mut raw) = (false, false);
        while let Place::Projection(p) = place {
            let proj = self.b.projections[self.projections + p as usize];
            match proj.kind {
                ProjKind::Deref { .. } => {
                    deref = true;
                    raw = self.is_raw_pointer(proj.base);
                    let view = self.is_view(proj.base);
                    // alloc's `Box` owns its pointee: `*b` moves, and what
                    // cannot move out of a local cannot out of `*b`.
                    let owned = view || self.is_box(proj.base);
                    referent |= !owned;
                    drop_field &= owned;
                }
                ProjKind::Index(_) | ProjKind::Range { .. } => {
                    index = true;
                    drop_field = false;
                }
                ProjKind::Field(_) => drop_field |= self.has_destructor(proj.base),
                ProjKind::Element(_) | ProjKind::FromEnd { .. } | ProjKind::Subslice { .. } => {}
            }
            place = proj.base;
        }
        Chain {
            root: place,
            deref,
            referent,
            index,
            raw,
            drop_field,
        }
    }

    /// Whether `place` is a guard view of another place.
    fn is_view(&self, place: Place) -> bool {
        matches!(place, Place::Local(local)
            if self.b.locals[self.locals + local as usize].role == Role::View)
    }

    /// Whether `place` holds alloc's `Box`.
    fn is_box(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(local) => self.b.locals[self.locals + local as usize].ty,
            Place::Temporary(v) => self.b.values[self.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            Place::Static(_) => return false,
        };
        ty != NONE
            && matches!(self.typed.types.kind(ty), crate::types::ty::TyKind::Adt { def, .. } if def == self.k.owned_box_def())
    }

    /// Whether `place` holds a raw pointer.
    fn is_raw_pointer(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(local) => self.b.locals[self.locals + local as usize].ty,
            Place::Temporary(v) => self.b.values[self.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            Place::Static(_) => return false,
        };
        ty != NONE
            && matches!(
                self.typed.types.kind(ty),
                crate::types::ty::TyKind::Pointer { .. }
            )
    }

    /// Whether `place` holds a nominal type with a custom destructor.
    fn has_destructor(&self, place: Place) -> bool {
        self.resolver().has_destructor(place)
    }

    /// The root local of `place`, if any.
    fn root_local(&self, mut place: Place) -> Option<u32> {
        loop {
            match place {
                Place::Local(local) => return Some(local),
                Place::Projection(p) => {
                    place = self.b.projections[self.projections + p as usize].base;
                }
                Place::Temporary(_) | Place::Static(_) => return None,
            }
        }
    }

    fn offset(&self, node: u32) -> u32 {
        let ast = &self.k.files[self.file as usize].ast;
        ast.node(NodeId::from_index(node)).span.lo
    }

    fn error(&self, node: u32, message: &'static str) -> LowerError {
        LowerError::new(self.file, self.offset(node), message)
    }

    /// Where permission error `message` at `node` is reported: a free
    /// initializer's at its root, as its loan errors
    /// ([`Bodies::errors_at_root`]), but a closure's capture's.
    fn permission(&mut self, node: u32, message: &'static str) {
        let ast = &self.k.files[self.file as usize].ast;
        let capture = matches!(
            ast.node(NodeId::from_index(node)).kind,
            Kind::Closure { .. }
        );
        match !capture && self.b.errors_at_root(self.k, self.at) {
            true => self.violation(self.b.bodies[self.at].source.1, message),
            false => self.violation(node, message),
        }
    }

    /// Records move `message` at `node`, or in a body the constant machine
    /// runs, its `constant` message.
    fn forbidden_move(&mut self, node: u32, message: &'static str, constant: &'static str) {
        let own = self.b.bodies[self.at].closure == NONE;
        match own && crate::drops::is_const_checked_body(self.k, self.b, self.at) {
            true => self.violation(node, constant),
            false => self.violation(node, message),
        }
    }

    /// Records a move of the whole static `def` at `node`; a constant
    /// body's is the static's own, at its initializer.
    fn static_move(&mut self, node: u32, def: u32) {
        let d = &self.k.defs[def as usize];
        let mut at = node;
        if d.file == self.file
            && let ast = &self.k.files[d.file as usize].ast
            && let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind
            && let ItemKind::Static {
                value: Some(value), ..
            } = ast.item(id).kind
            && crate::drops::is_const_checked_body(self.k, self.b, self.at)
        {
            at = value.index();
        }
        self.forbidden_move(at, MOVE_STATIC, CONST_MOVE_STATIC);
    }

    /// Records a violation at `node`, keeping the earliest in the source.
    fn violation(&mut self, node: u32, message: &'static str) {
        let offset = self.offset(node);
        if self.found.is_none_or(|(best, _)| offset < best) {
            self.found = Some((offset, message));
        }
    }

    fn run(&mut self) -> LResult<()> {
        if self.block_count == 0 {
            return Ok(());
        }
        let res = self.resolver();
        if res.boundaries_exceed(self.k.room(MAX_BOUNDARIES)) {
            let source = self.b.bodies[self.at].source.1;
            return Err(self.error(
                source,
                "selected array partitions exceed their boundary limit",
            ));
        }
        let stmts = self.b.ranges(self.at)[2].clone();
        self.s
            .moves
            .collect(&res, stmts.start, stmts.end, self.block_count);
        let guards = &self.b.guards;
        let first = guards.partition_point(|g| (g.body as usize) < self.at);
        let end = guards.partition_point(|g| (g.body as usize) <= self.at);
        self.s.commits.clear();
        self.s
            .commits
            .extend(guards[first..end].iter().map(|g| g.commit));
        self.s.commits.sort_unstable();
        let state = self.words + self.s.moves.words;
        let cells = (self.block_count as u64) * (state as u64);
        if cells > self.k.room(MAX_CELLS) {
            let source = self.b.bodies[self.at].source.1;
            return Err(self.error(source, "initialization analysis exceeds its state limit"));
        }
        self.reset();
        self.converge()?;
        self.diagnose()
    }

    fn reset(&mut self) {
        let size = self.block_count * self.words;
        let s = &mut *self.s;
        s.init.clear();
        s.init.resize(size, 0);
        s.written.clear();
        s.written.resize(size, 0);
        s.reached.clear();
        s.reached.resize(self.block_count, false);
        s.queued.clear();
        s.queued.resize(self.block_count, false);
        s.queue.clear();
        s.cur_init.clear();
        s.cur_init.resize(self.words, 0);
        s.cur_written.clear();
        s.cur_written.resize(self.words, 0);
        s.reported.clear();
        s.reported.resize(self.words, 0);
        // The entry block starts with nothing initialized or written.
        s.reached[0] = true;
        s.queued[0] = true;
        s.queue.push_back(0);
    }

    fn charge(&mut self, steps: usize) -> LResult<()> {
        self.steps += steps as u64;
        if self.steps > self.k.room(MAX_STEPS) {
            let source = self.b.bodies[self.at].source.1;
            return Err(self.error(source, "initialization analysis exceeds its step limit"));
        }
        Ok(())
    }

    /// Propagates entry states along the CFG until nothing changes.
    fn converge(&mut self) -> LResult<()> {
        while let Some(block) = self.s.queue.pop_front() {
            self.s.queued[block as usize] = false;
            self.load(block);
            let record = self.b.blocks[self.blocks + block as usize];
            self.charge(self.words + self.s.moves.words + (record.end - record.first) as usize)?;
            for at in record.first..record.end {
                self.transfer(at as usize, false)?;
            }
            match record.term {
                Term::Jump(target) => self.merge(target)?,
                Term::Branch {
                    then: a, els: b, ..
                }
                | Term::FalseEdge {
                    real: a,
                    imaginary: b,
                }
                | Term::Unwind {
                    next: a,
                    cleanup: b,
                    ..
                }
                | Term::Cleanup {
                    next: a,
                    cleanup: b,
                    ..
                } => {
                    self.merge(a)?;
                    self.merge(b)?;
                }
                Term::Suspend { next, cancel, .. } => {
                    self.merge(next)?;
                    if cancel != NONE {
                        self.merge(cancel)?;
                    }
                }
                Term::Return(_)
                | Term::Unreachable
                | Term::Open
                | Term::Resume
                | Term::Cancelled => {}
            }
        }
        Ok(())
    }

    fn load(&mut self, block: u32) {
        self.s.moves.load(block);
        let at = block as usize * self.words;
        let s = &mut *self.s;
        s.cur_init.copy_from_slice(&s.init[at..at + self.words]);
        s.cur_written
            .copy_from_slice(&s.written[at..at + self.words]);
    }

    /// Joins the current state into `target`'s entry state.
    fn merge(&mut self, target: u32) -> LResult<()> {
        self.charge(self.words + self.s.moves.words)?;
        let first = !self.s.reached[target as usize];
        let moves_changed = self.s.moves.merge(target, first);
        let at = target as usize * self.words;
        let s = &mut *self.s;
        let init = &mut s.init[at..at + self.words];
        let written = &mut s.written[at..at + self.words];
        let changed = if s.reached[target as usize] {
            let mut changed = false;
            for (word, &cur) in init.iter_mut().zip(&s.cur_init) {
                let next = *word & cur;
                changed |= next != *word;
                *word = next;
            }
            for (word, &cur) in written.iter_mut().zip(&s.cur_written) {
                let next = *word | cur;
                changed |= next != *word;
                *word = next;
            }
            changed
        } else {
            s.reached[target as usize] = true;
            init.copy_from_slice(&s.cur_init);
            written.copy_from_slice(&s.cur_written);
            true
        };
        if (changed || moves_changed) && !s.queued[target as usize] {
            s.queued[target as usize] = true;
            s.queue.push_back(target);
        }
        Ok(())
    }

    /// Replays the reachable blocks from their converged states, in
    /// reverse postorder, and reports the earliest candidate violation.
    fn diagnose(&mut self) -> LResult<()> {
        let blocks = &self.b.blocks[self.blocks..self.blocks + self.block_count];
        let s = &mut *self.s;
        crate::bodies::reverse_postorder_all(blocks, &mut s.visited, &mut s.stack, &mut s.order);
        let order = std::mem::take(&mut self.s.order);
        let mut replayed = Ok(());
        for &block in &order {
            self.load(block);
            let record = self.b.blocks[self.blocks + block as usize];
            replayed =
                (record.first..record.end).try_for_each(|at| self.transfer(at as usize, true));
            if replayed.is_err() {
                break;
            }
        }
        self.s.order = order;
        replayed?;
        let protection = self.resolver();
        let mut found = Vec::new();
        protection.check(&mut self.s.guards, &mut |source, message| {
            found.push((source, message))
        });
        for (source, message) in found {
            self.violation(source, message);
        }
        match self.found {
            Some((offset, message)) => Err(LowerError::new(self.file, offset, message)),
            None => Ok(()),
        }
    }

    fn set(&mut self, local: u32, on: bool) {
        let (word, bit) = (local as usize / 64, 1u64 << (local % 64));
        let s = &mut *self.s;
        if on {
            s.cur_init[word] |= bit;
            s.cur_written[word] |= bit;
        } else {
            s.cur_init[word] &= !bit;
            s.cur_written[word] &= !bit;
        }
    }

    fn test(words: &[u64], local: u32) -> bool {
        words[local as usize / 64] & (1u64 << (local % 64)) != 0
    }

    /// Checks a read of `place`: its local must be initialized and no
    /// possibly moved path may overlap it. Each guard view's read is a
    /// candidate of its own; otherwise only a local's first violating
    /// read is.
    fn read(&mut self, place: Place, source: u32, check: bool, message: &'static str) {
        if !check {
            return;
        }
        let root = self.root_local(place);
        let uninit = root.is_some_and(|local| !Self::test(&self.s.cur_init, local));
        let res = self.resolver();
        // Through a view, the viewed local may have been moved.
        let mut viewed = NONE;
        let moved = match message {
            // A store through a dereference needs the pointer itself
            // initialized: a moved path within it, a box's moved contents,
            // does not stop it (rustc's `check_if_full_path_is_moved` on
            // the dereferenced base; syn's `if let Type::Path(ty) =
            // *group.elem { .. *group.elem = Type::Path(ty) }`).
            DEREF_UNINITIALIZED => self.s.moves.contains_moved(&res, place),
            _ => self.s.moves.is_moved(&res, place, &mut viewed),
        };
        let viewed_moved =
            viewed != NONE && Some(viewed) != root && !Self::test(&self.s.cur_init, viewed);
        if !uninit && !moved && !viewed_moved {
            return;
        }
        if message == VIEW_UNINITIALIZED || message == COMPLETION {
            self.violation(source, message);
            return;
        }
        // Through a dereference the pointer is what may be uninitialized
        // or moved (the reference's rule for `&*r`, `*r`, `&*p.0` and an
        // autoref receiver `a.len()`).
        let chain = self.chain(place);
        let raw = match message {
            BORROWED | MOVED | UNINITIALIZED if chain.referent => chain.raw,
            DEREF_UNINITIALIZED => self.is_raw_pointer(place),
            _ => false,
        };
        let message = match message {
            BORROWED | MOVED | UNINITIALIZED if chain.referent => DEREF_UNINITIALIZED,
            message => message,
        };
        let source = match message {
            DEREF_UNINITIALIZED => self.deref_site(source),
            _ => source,
        };
        // A raw pointer's is reported as the reference reports it
        // (`contexts/raw-uninitialized`, `raw-uninitialized-write`).
        let message = if raw && message == DEREF_UNINITIALIZED {
            INDEXED
        } else {
            message
        };
        // A moved local's read or borrow with its aggregate's `on_move`
        // directive: a moved path, or an uninitialized local the body
        // moves whole somewhere (flow-insensitive: rustc's move-outs
        // reaching the read).
        let message = match root {
            Some(local)
                if matches!(message, MOVED | UNINITIALIZED | BORROWED)
                    && !self.typed.on_move.is_empty()
                    && (moved || uninit && self.moves_whole(local)) =>
            {
                self.on_move_message(local, message).unwrap_or(message)
            }
            _ => message,
        };
        match root {
            Some(local) => self.first_of_local(local, source, message),
            None => self.violation(source, message),
        }
    }

    /// Whether some statement of the body moves local `local` whole.
    fn moves_whole(&self, local: u32) -> bool {
        (0..self.s.moves.statements()).any(|at| self.s.moves.moving(at) == Moved::Local(local))
    }

    /// The error of a read of moved local `local` whose type is an
    /// aggregate with a `#[diagnostic::on_move]` directive
    /// (`diagnostic-directives/move-custom-failure`, `move-branch`; a
    /// local that was never initialized keeps `base`,
    /// `move-uninitialized`): its message with `{This}` the aggregate's
    /// name and its type parameters by name, label and notes.
    fn on_move_message(&self, local: u32, base: &'static str) -> Option<&'static str> {
        let ty = self.b.locals[self.locals + local as usize].ty;
        let types = &self.typed.types;
        let crate::types::ty::TyKind::Adt { def, targs, .. } = types.kind(ty) else {
            return None;
        };
        let directive = self.typed.on_move.get(&def)?;
        let name = self.k.name(self.k.defs[def as usize].name).to_owned();
        let params = crate::lints::attrs::trait_params(self.k, def);
        let args = types.list(targs);
        let render = |t| crate::types::unimplemented::render_type(self.k, self.typed, t);
        let arg = |n: &str| match n {
            "This" => Some(name.clone()),
            n => params
                .iter()
                .position(|p| *p == n)
                .and_then(|at| args.get(at))
                .map(|&t| render(t)),
        };
        let text = crate::lints::unimplemented::custom_text(directive.eval(&arg), base)?;
        // The diagnostic ends the checks.
        Some(Box::leak(text.into_boxed_str()))
    }

    /// The expression a read or borrow at `node` dereferences its
    /// possibly moved pointer at: the innermost explicit `*` along the
    /// place path (`&(*r).0`, `&**q`), else the base an automatic
    /// dereference reached (`&r.0` at `r`, an argument `r`), as the
    /// reference reports.
    fn deref_site(&self, node: u32) -> u32 {
        let ast = &self.k.files[self.file as usize].ast;
        let (mut at, mut deref) = (NodeId::from_index(node), None);
        loop {
            at = match ast.node(at).kind {
                Kind::Group(inner) => inner,
                Kind::Unary {
                    op: UnOp::Deref,
                    operand,
                } => {
                    deref = Some(at);
                    operand
                }
                Kind::Unary {
                    op: UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
                    operand,
                } => operand,
                Kind::Field { value, .. } | Kind::Index { value, .. } => value,
                _ => break,
            };
        }
        deref.unwrap_or(at).index()
    }

    /// Records a violation of `local`'s state unless an earlier one in
    /// replay order was recorded: rustc reports a local's uninitialized
    /// uses, partial assignments among them, once.
    fn first_of_local(&mut self, local: u32, source: u32, message: &'static str) {
        if Self::test(&self.s.reported, local) {
            return;
        }
        self.s.reported[local as usize / 64] |= 1u64 << (local % 64);
        self.violation(source, message);
    }

    /// Whether statement `at` belongs to a guard's commit of its arm's
    /// bindings.
    fn in_commit(&self, at: usize) -> bool {
        let commits = &self.s.commits;
        let next = commits.partition_point(|&(first, _)| first as usize <= at);
        next > 0 && at < commits[next - 1].1 as usize
    }

    /// Applies statement `at`; with `check`, diagnoses it first.
    fn transfer(&mut self, at: usize, check: bool) -> LResult<()> {
        let stmt = self.b.stmts[at];
        match stmt.kind {
            // A mention neither reads nor checks its place; a guard's
            // protection markers are the loan check's. A destruction
            // reads nothing it requires: the drop plan elaborates it
            // from the initialization state.
            StmtKind::FakeRead(place) => self.read(place, stmt.source, check, CLOSURE_WILDCARD),
            StmtKind::Mention(_)
            | StmtKind::GuardStart
            | StmtKind::GuardSuccess { .. }
            | StmtKind::Drop { .. } => {}
            StmtKind::Live(local) => {
                let role = self.b.locals[self.locals + local as usize].role;
                self.set(local, matches!(role, Role::Parameter(_)));
                self.s.moves.clear_local(local);
            }
            StmtKind::Dead(local) => {
                self.set(local, false);
                self.s.moves.clear_local(local);
            }
            StmtKind::EndStorage { first, last } => {
                self.charge(1)?;
                let mut local = last;
                loop {
                    self.set(local, false);
                    self.s.moves.clear_local(local);
                    if local == first {
                        break;
                    }
                    local = self.b.locals[self.locals + local as usize].parent;
                    if local == NONE {
                        break;
                    }
                    self.charge(1)?;
                }
            }
            StmtKind::Store { place, .. } => {
                if let Place::Local(local) = place {
                    let record = self.b.locals[self.locals + local as usize];
                    if check && !record.mutable && Self::test(&self.s.cur_written, local) {
                        self.violation(stmt.source, ASSIGNED_TWICE);
                    }
                    self.set(local, true);
                } else if check {
                    self.check_projection_store(place, stmt.source);
                }
                let res = self.resolver();
                self.s.moves.store(&res, place);
            }
            StmtKind::Value(value) => {
                self.s.moves.define(value);
                self.value(at, value, check);
            }
            // A guard view reads its viewed place's state; binding it is
            // not an assignment.
            StmtKind::BindView(at) => {
                let crate::bodies::ViewBind { view, place, .. } = self.b.view_binds[at as usize];
                self.read(place, stmt.source, check, VIEW_UNINITIALIZED);
                self.set(view, true);
                let res = self.resolver();
                self.s.moves.store(&res, Place::Local(view));
            }
            StmtKind::Project(p) => self.project(p, stmt.source, check),
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(self.projections, proj, steps, &mut chain);
                for p in chain {
                    self.project(p, stmt.source, check);
                }
            }
        }
        Ok(())
    }

    /// Forming projection `p` reads nothing; its uses are checked.
    /// Indexing an owned array needs all of it.
    fn project(&mut self, p: u32, source: u32, check: bool) {
        let proj = self.b.projections[self.projections + p as usize];
        if check && matches!(proj.kind, ProjKind::Index(_)) {
            let chain = self.chain(proj.base);
            if !chain.deref && matches!(chain.root, Place::Local(_)) {
                self.read(proj.base, source, true, INDEXED);
            }
        }
    }

    /// A store into a projection of an owned local: a field's parent
    /// structure must exist (written fields never make a parent), and a
    /// possibly initialized local must be mutable. A write through a
    /// reference has its own rules ([`Self::check_referent_store`]), and
    /// one through a guard view is the protection's to reject.
    fn check_projection_store(&mut self, place: Place, source: u32) {
        if self.check_referent_store(place, source) {
            return;
        }
        let chain = self.chain(place);
        // A store into an immutable static's storage (rustc's E0594,
        // `statics/immutable-store`).
        if let (Place::Static(def), false) = (chain.root, chain.deref) {
            if !self.typed.is_static_mut(def) {
                self.violation(source, IMMUTABLE_STATIC);
            }
            return;
        }
        let (Place::Local(local), false) = (chain.root, chain.deref) else {
            return;
        };
        let record = self.b.locals[self.locals + local as usize];
        if record.role == Role::View {
            return;
        }
        // An index projection already required its whole array.
        if !chain.index
            && let Place::Projection(p) = place
        {
            let proj = self.b.projections[self.projections + p as usize];
            let parent = proj.base;
            let res = self.resolver();
            let uninit = !Self::test(&self.s.cur_init, local);
            if (uninit || self.s.moves.contains_moved(&res, parent))
                && let Some(union) = self.uninitialized_parent(place, uninit)
            {
                self.first_of_local(local, source, if union { UNION_PARENT } else { PARENT });
                return;
            }
        }
        self.check_immutable_store(local, place, source);
    }

    /// A store into `place`, which `local` owns, needs a mutable binding.
    /// As rustc's `check_access_permissions`, only a local that may have
    /// been initialized is reported immutable; a never initialized one has
    /// its uninitialized parent or array.
    fn check_immutable_store(&mut self, local: u32, place: Place, source: u32) {
        let record = self.b.locals[self.locals + local as usize];
        if !record.mutable && Self::test(&self.s.cur_written, local) {
            match self.captured_binding(place) {
                Some(true) => {}
                Some(false) => self.violation(source, IMMUTABLE_CAPTURED),
                None => self.violation(source, IMMUTABLE),
            }
        }
    }

    /// For a field store `place` into a local whose parent may be
    /// uninitialized (`uninit`: the local itself), whether it is an
    /// error, as rustc's `check_if_assigned_path_is_moved` checks each
    /// field's base: `Some` with whether the shortest possibly
    /// uninitialized prefix is a union (the reference's message), or
    /// `None` when every field's base from that prefix out is a union
    /// the prefix's move left (a union field's store after a move
    /// initializes the union again, `check_parent_of_field`).
    fn uninitialized_parent(&mut self, place: Place, uninit: bool) -> Option<bool> {
        let mut chain = Vec::new();
        let mut at = place;
        while let Place::Projection(p) = at {
            let proj = self.b.projections[self.projections + p as usize];
            chain.push(proj);
            at = proj.base;
        }
        chain.reverse();
        let res = self.resolver();
        let first = if uninit {
            0
        } else {
            let moves = &mut self.s.moves;
            chain
                .iter()
                .position(|proj| moves.contains_moved(&res, proj.base))?
        };
        let union = self.union_place(chain[first].base);
        let reinit = !uninit
            && chain[first..].iter().all(|proj| {
                !matches!(proj.kind, ProjKind::Field(_)) || self.reinitializable(proj.base)
            });
        (!reinit).then_some(union)
    }

    /// Whether `place` is a union without a destructor, which a store to
    /// a field may initialize again (rustc requires a destructor's base
    /// initialized whole).
    fn reinitializable(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(l) => self.b.locals[self.locals + l as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            _ => return false,
        };
        let adts = &self.typed.adts;
        self.copy.is_union(self.typed, ty)
            && adts
                .of_ty(&self.typed.types, ty)
                .is_some_and(|a| adts.adts[a as usize].drop == NONE)
    }

    /// Whether `place` has a union type.
    fn union_place(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(l) => self.b.locals[self.locals + l as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            _ => return false,
        };
        self.copy.is_union(self.typed, ty)
    }

    /// For a write of `place` in a closure body's owned environment,
    /// whether the by-value capture it selects is of a mutable binding.
    fn captured_binding(&self, mut place: Place) -> Option<bool> {
        while let Place::Projection(p) = place {
            let proj = self.b.projections[self.projections + p as usize];
            if let ProjKind::Field(f) = proj.kind
                && let Some(mutable) = self.capture_binding(proj.base, f)
            {
                return Some(mutable);
            }
            place = proj.base;
        }
        None
    }

    /// Where `held` is the closure whose body this is, or that a future of
    /// an async closure's call holds in its last field, whether the
    /// by-value capture in field `f` is of a mutable binding.
    fn capture_binding(&self, held: Place, f: u32) -> Option<bool> {
        let closures = &self.typed.closures;
        let mut id = self.b.bodies[self.at].closure;
        if id == NONE {
            return None;
        }
        let shape = &self.typed.types.closures[id as usize];
        let env = match held {
            Place::Projection(p) if shape.is_call_future() => {
                let proj = self.b.projections[self.projections + p as usize];
                let last = self.typed.types.list(shape.fields).len() as u32 - 1;
                if !matches!(proj.kind, ProjKind::Field(at) if at == last) {
                    return None;
                }
                id = shape.maker;
                proj.base
            }
            _ if shape.is_call_future() => return None,
            held => held,
        };
        let Place::Local(env) = env else {
            return None;
        };
        if self.b.locals[self.locals + env as usize].role != Role::Parameter(0) {
            return None;
        }
        let c = closures.recs[id as usize].captures.get(f as usize)?;
        if c.mode != crate::types::closure::CaptureMode::ByValue {
            return None;
        }
        let d = &self.k.defs[c.root as usize];
        let ast = &self.k.files[d.file as usize].ast;
        Some(matches!(
            ast.node(crate::syntax::NodeId::from_index(d.node)).kind,
            crate::syntax::Kind::Binding {
                mutable: true,
                by_ref: false,
                ..
            }
        ))
    }

    /// A mutable borrow (`&mut`, `ref mut`) of an immutable local's own
    /// storage (rustc's E0596; through a dereference the reference's
    /// mutability decides). As rustc's `check_access_permissions`, only a
    /// local that may have been initialized is reported; a never
    /// initialized one is an uninitialized read.
    fn check_mutable_borrow(&mut self, place: Place, ty: crate::types::ty::TyId, source: u32) {
        use crate::types::ty::TyKind;
        // A `&raw mut` address too.
        if !matches!(
            self.typed.types.kind(ty),
            TyKind::Reference { mutable: true, .. } | TyKind::Pointer { mutable: true, .. }
        ) {
            return;
        }
        let chain = self.chain(place);
        // What a box holds is as mutable as the place of the box.
        let (Place::Local(local), false) = (chain.root, chain.referent) else {
            return;
        };
        let record = self.b.locals[self.locals + local as usize];
        // rustc's synthetic locals for destructuring patterns (parameter
        // patterns, `async fn` held parameters, and `for`-loop `next()`
        // scrutinees) are mutable temporaries so `ref mut` bindings may
        // borrow them (`fn f(ref mut p: P)`, `for (a, ref mut b) in ..`);
        // a closure's environment (`Parameter(0)`) is not.
        let closure = self.b.bodies[self.at].closure != NONE;
        let synthetic = record.def == NONE
            && match record.role {
                Role::Parameter(i) => i > 0 || !closure,
                Role::Binding => true,
                Role::Merge | Role::View => false,
            };
        if !record.mutable
            && !synthetic
            && record.role != Role::View
            && Self::test(&self.s.cur_written, local)
            && !self.unique_capture(source, record.def)
        {
            // A by-value capture in an owned environment (a `FnOnce`
            // body's) is as mutable as its binding, as a store into it is
            // (std's `lazy_resolve`: `capture.frames.iter_mut()` in a
            // `move` closure over `mut capture`).
            match self.captured_binding(place) {
                Some(true) => {}
                Some(false) => self.violation(source, IMMUTABLE_CAPTURED_BORROW),
                None => self.permission(source, IMMUTABLE_BORROW),
            }
        }
    }

    /// Whether closure expression `source` captures binding `def` by a
    /// unique immutable borrow (a mutation through a `&mut` the binding
    /// holds needs no mutable binding).
    fn unique_capture(&self, source: u32, def: u32) -> bool {
        let closures = &self.typed.closures;
        closures
            .of_node
            .get(&crate::names::node_key(self.file, source))
            .is_some_and(|&id| {
                closures.recs[id as usize]
                    .captures
                    .iter()
                    .any(|c| c.root == def && c.mode == crate::types::closure::CaptureMode::Unique)
            })
    }

    /// Checks a store through a dereference, and whether `place` selects
    /// through one. As rustc's `check_if_assigned_path_is_moved`, the
    /// outermost dereferenced place is read: the reference must be
    /// initialized and not moved. As its `check_access_permissions`, each
    /// reference the write passes through, from the outermost inward, must
    /// be mutable; a `&mut` needs no mutable binding of its own. The walk
    /// stops at a guard view.
    fn check_referent_store(&mut self, place: Place, source: u32) -> bool {
        let (mut at, mut deref) = (place, false);
        // Whether the place so far is the box's own that was dereferenced.
        let (mut owned, mut field) = (true, None);
        while let Place::Projection(p) = at {
            let proj = self.b.projections[self.projections + p as usize];
            at = proj.base;
            let ProjKind::Deref { mutable, .. } = proj.kind else {
                if let ProjKind::Field(f) = proj.kind {
                    field = Some(f);
                }
                continue;
            };
            if let Place::Local(local) = proj.base
                && self.b.locals[self.locals + local as usize].role == Role::View
            {
                return true;
            }
            if !deref {
                deref = true;
                // A field store into a box's contents needs the field's
                // parents there initialized (rustc's `check_parent_of_field`
                // before the dereference's own check): `b.1 = 2` after
                // `let whole = *b`.
                let res = self.resolver();
                if place != Place::Projection(p)
                    && !self.s.moves.contains_moved(&res, proj.base)
                    && let Some(union) = self.uninitialized_parent(place, false)
                {
                    let message = if union { UNION_PARENT } else { PARENT };
                    match self.root_local(place) {
                        Some(local) => self.first_of_local(local, source, message),
                        None => self.violation(source, message),
                    }
                }
                self.read(proj.base, source, true, DEREF_UNINITIALIZED);
            }
            if owned {
                // A by-value capture is its binding's place: through a
                // borrowed environment it is as mutable as the binding
                // (`captures/immutable-owned-field`).
                if let Some(f) = field
                    && self.capture_binding(proj.base, f) == Some(false)
                {
                    self.violation(source, IMMUTABLE_CAPTURED);
                    break;
                }
                // What a box holds is as mutable as the place of the box.
                if self.is_box(proj.base) {
                    continue;
                }
                owned = false;
            }
            if !mutable {
                self.permission(source, SHARED);
                break;
            }
            // A raw pointer's referent is reached through the pointer's
            // value alone: the storage holding the pointer is not
            // written (`index-mut/raw-deref-shared`: `*w[false] = 9`
            // for a `*mut u32` read through `Index`).
            if self.is_raw_pointer(proj.base) {
                break;
            }
        }
        if let (true, true, Place::Local(local)) = (deref, owned, at) {
            self.check_immutable_store(local, place, source);
        }
        deref
    }

    /// Retains the checked body's paths, selected reads and reached
    /// blocks.
    fn inspect(&mut self, facts: &mut Inspection) {
        let [locals, values, _, _, projections] = self.b.ranges(self.at);
        let res = self.resolver();
        let paths = facts.paths.len() as u32;
        self.s
            .paths
            .build(&res, locals.len(), projections.len(), &mut facts.paths);
        let uses = facts.uses.len() as u32;
        for (v, value) in self.b.values[values].iter().enumerate() {
            if let Rvalue::Read(_) = value.rvalue {
                let moved = if self.copy.is_copy(self.typed, value.ty) {
                    0
                } else {
                    MOVE
                };
                facts.uses.push(v as u32 | moved);
            }
        }
        let blocks = facts.reached.len() as u32;
        if self.block_count > 0 {
            facts
                .reached
                .extend_from_slice(&self.s.reached[..self.block_count]);
        }
        facts.bodies.push(BodyFacts {
            paths: (paths, facts.paths.len() as u32),
            uses: (uses, facts.uses.len() as u32),
            blocks: (blocks, facts.reached.len() as u32),
        });
    }

    /// The reads of value statement `at` defining `value`.
    fn value(&mut self, at: usize, value: u32, check: bool) {
        let stmt = self.b.stmts[at];
        let record = self.b.values[self.values + value as usize];
        if check
            && let Rvalue::Read(place) = record.rvalue
            && !self.copy.is_copy(self.typed, record.ty)
        {
            // A guard view's own moves are the protection's to reject.
            let chain = self.chain(place);
            if chain.drop_field && !matches!(chain.root, Place::Static(_)) {
                self.violation(stmt.source, MOVE_DROP);
            } else if chain.referent {
                self.forbidden_move(stmt.source, MOVE_REFERENCE, CONST_MOVE_REFERENCE);
            } else if !chain.deref && matches!(chain.root, Place::Static(_)) {
                match place {
                    Place::Static(def) => self.static_move(stmt.source, def),
                    _ => self.forbidden_move(stmt.source, MOVE_STATIC, CONST_MOVE_STATIC),
                }
            } else if chain.index && !self.is_view(chain.root) {
                self.forbidden_move(stmt.source, MOVE_INDEX, CONST_MOVE_INDEX);
            }
        }
        if check && let Rvalue::Borrow(place) = record.rvalue {
            self.check_mutable_borrow(place, record.ty, stmt.source);
        }
        match record.rvalue {
            Rvalue::Read(place) | Rvalue::Borrow(place) => {
                let moved = self.s.moves.moving(at - self.stmts);
                let message = if check && self.in_commit(at) {
                    COMPLETION
                } else if matches!(record.rvalue, Rvalue::Borrow(_)) {
                    BORROWED
                } else if moved != Moved::Nothing {
                    MOVED
                } else {
                    UNINITIALIZED
                };
                self.read(place, stmt.source, check, message);
                match moved {
                    Moved::Nothing => {}
                    // A moved local stays written: assigning it again
                    // is still a second assignment.
                    Moved::Local(local) => {
                        self.s.cur_init[local as usize / 64] &= !(1u64 << (local % 64));
                    }
                    Moved::Path(path) => self.s.moves.set(path),
                }
            }
            Rvalue::IsVariant { place, .. }
            | Rvalue::Len(place)
            | Rvalue::TextEq { place, .. }
            | Rvalue::Validate(place) => {
                self.read(place, stmt.source, check, PATTERN_INPUT);
            }
            _ => {}
        }
    }
}
