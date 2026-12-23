//! Extended storage and storage ends without statements (PA16; PA17
//! destroys the storage).
//!
//! An extending borrow's temporary, a by-reference binding's initializer
//! temporary (rustc's `record_rvalue_scope_if_borrow_expr` and
//! `is_binding_pat`) and an extended `super let`'s binding (rustc's
//! `extended_super_lets`) live in their `let`'s remainder scope. They end
//! with the `let`'s block, after its bindings and in reverse evaluation
//! order, on every exit that leaves the block or, before the bindings,
//! the `let`'s initializer, and on a `let`-`else` failure.
//!
//! While a `let` with an initializer is open, a marker on the storage
//! stack holds the place of its remainder scope, and its extended
//! storage waits in [`Builder::pending_ext`]: an exit to a target below
//! the marker ends it there. At the bindings the marker leaves the stack
//! and the extended storage takes its place, each entry linked to the
//! one beneath it ([`ExtLink`]), so a scope end or an exit records one
//! [`TempEnd`] for all the extended storage it leaves. Like a `super
//! let`'s, extended storage has no `live` or `dead` statement: the
//! reference's loans view has none (`let _ = { super let x = 1; &x };`).
//!
//! An exit also ends the temporaries borrowed and the other `super let`
//! bindings declared inside its target ([`Floors`]), as a let chain's
//! failure edge ends those of the chain's scope.

use super::build::Builder;
use super::{EndKind, ExtLink, Place, StmtKind, TempEnd};
use crate::names::NONE;
use crate::syntax::NodeId;

/// A storage stack entry that is a let's remainder-scope marker.
pub(super) const MARK: u32 = 1 << 30;
/// A storage stack entry that is extended storage: [`ExtLink`] index.
const LINK: u32 = 1 << 31;

/// A storage stack entry.
#[derive(Clone, Copy)]
pub(super) enum Entry {
    Local(u32),
    /// Extended storage: its [`ExtLink`]'s entry.
    Extended(u32),
    Mark,
}

/// An open `let` statement's remainder scope: the stack index of its
/// marker until its bindings join it, then [`NONE`] and the stack range
/// its extended storage took.
#[derive(Clone, Copy, Debug)]
pub(super) struct LetMark {
    pub marker: u32,
    pub joined: (u32, u32),
}

/// The scopes open at a transfer target's entry (or a let chain's): the
/// temporaries' scopes with borrow ends and the owning-temporary scopes.
/// An exit ends the temporaries borrowed and the `super let` bindings
/// declared in the scopes opened since (the default: every scope).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Floors {
    pub temps: u32,
    pub supers: u32,
}

impl Builder<'_> {
    /// The storage stack entry at `index`.
    pub(super) fn entry_at(&self, index: usize) -> Entry {
        match self.s.stack[index] {
            MARK => Entry::Mark,
            e if e & LINK != 0 => Entry::Extended(self.out.ext_links[(e & !LINK) as usize].entry),
            e => Entry::Local(e),
        }
    }

    /// Pushes local `local` onto the storage stack.
    pub(super) fn push_local(&mut self, local: u32) {
        self.push_entry(local);
    }

    fn push_entry(&mut self, e: u32) {
        let below = match e {
            MARK => self.top_local(),
            e if e & LINK != 0 => self.top_local(),
            local => local,
        };
        let ext = match e {
            e if e != MARK && e & LINK != 0 => e & !LINK,
            _ => self.s.ext_below.last().copied().unwrap_or(NONE),
        };
        let owning = self.drops
            && match e {
                MARK => false,
                e if e & LINK != 0 => {
                    self.owns_extended(self.out.ext_links[(e & !LINK) as usize].entry)
                }
                local => self.owning_local(local),
            };
        let count = self.s.owning.last().copied().unwrap_or(0) + owning as u32;
        self.s.stack.push(e);
        self.s.below.push(below);
        self.s.ext_below.push(ext);
        self.s.owning.push(count);
    }

    /// Pops the storage stack down to `depth` entries.
    pub(super) fn truncate_stack(&mut self, depth: u32) {
        let depth = depth as usize;
        self.s.stack.truncate(depth);
        self.s.below.truncate(depth);
        self.s.ext_below.truncate(depth);
        self.s.owning.truncate(depth);
    }

    /// Moves the locals stacked since depth `end` below the storage of the
    /// innermost let chain, `start..end`: a guard's bindings and
    /// temporaries end before its arm's pattern's bindings, which its
    /// success declares (rustc's `MatchGuard` scope).
    pub(super) fn sink_storage(&mut self, (start, end): (u32, u32)) {
        let moved = self.s.stack.split_off(end as usize);
        let count = moved.len() as u32;
        let above = self.s.stack.split_off(start as usize);
        self.truncate_stack(start);
        for e in moved.into_iter().chain(above) {
            if e & (MARK | LINK) == 0 {
                self.out.locals[(self.base_local + e) as usize].parent = self.top_local();
            }
            self.push_entry(e);
        }
        let floor = match self.chain_floors.last() {
            Some(&(_, floor, _)) if floor != NONE => floor as usize,
            _ => self.owned.len(),
        };
        for entry in &mut self.owned[floor..] {
            entry.depth += count;
        }
        if let Some(scope) = self.owned_scopes.last_mut() {
            scope.depth += count;
        }
        let first = self.temp_scopes.last().copied().unwrap_or(0);
        for borrow in &mut self.temp_borrows[first..] {
            borrow.2 += count;
        }
        let open = self.owned_scopes.len() as u32;
        for end in self.super_ends.iter_mut().filter(|end| end.0 >= open) {
            end.2 += count;
        }
    }

    /// The innermost local on the storage stack (a new local's storage
    /// parent), or [`NONE`].
    pub(super) fn top_local(&self) -> u32 {
        self.s.below.last().copied().unwrap_or(NONE)
    }

    /// The innermost extended storage link at or below stack index
    /// `depth - 1`, or [`NONE`].
    fn ext_floor(&self, depth: u32) -> u32 {
        match depth {
            0 => NONE,
            d => self.s.ext_below[d as usize - 1],
        }
    }

    /// Opens a `let` statement's remainder scope: with an initializer, a
    /// marker holds its place on the storage stack.
    pub(super) fn open_let(&mut self, init: bool) {
        let marker = match init {
            true => {
                let at = self.depth();
                self.push_entry(MARK);
                at
            }
            false => NONE,
        };
        self.let_marks.push(LetMark {
            marker,
            joined: (0, 0),
        });
    }

    /// Records extended storage `entry` (a temporary, or a local with
    /// [`super::EXT_LOCAL`]) in the innermost open `let`'s remainder scope. Without
    /// one (a constant's initializer) it is static.
    pub(super) fn extend(&mut self, entry: u32) {
        if let Some(&LetMark { marker, .. }) = self.let_marks.last()
            && marker != NONE
        {
            self.pending_ext.push((marker, entry));
        }
    }

    /// Joins the innermost `let`'s extended storage to its block before
    /// its bindings: the marker leaves the stack and the extended storage
    /// is stacked in evaluation order, so it ends after the bindings in
    /// reverse order.
    pub(super) fn join_extended(&mut self) {
        let Some(mark) = self.let_marks.last().copied() else {
            return;
        };
        if mark.marker == NONE {
            return;
        }
        let marker = mark.marker as usize;
        // An unreachable initializer's scopes may have popped it.
        if self.s.stack.get(marker) == Some(&MARK) {
            // The entries above the marker (merge locals) keep their order.
            let above: Vec<u32> = self.s.stack[marker + 1..].to_vec();
            self.truncate_stack(marker as u32);
            for e in above {
                self.push_entry(e);
            }
        }
        let first = self.pending_from(mark.marker);
        let lo = self.depth();
        if self.live() {
            for i in first..self.pending_ext.len() {
                let entry = self.pending_ext[i].1;
                let below = self.s.ext_below.last().copied().unwrap_or(NONE);
                let link = self.out.ext_links.len() as u32;
                self.out.ext_links.push(ExtLink { entry, below });
                self.push_entry(LINK | link);
            }
        }
        self.pending_ext.truncate(first);
        let hi = self.depth();
        *self.let_marks.last_mut().expect("the open let") = LetMark {
            marker: NONE,
            joined: (lo, hi),
        };
    }

    /// Closes the innermost `let`'s remainder scope (its statement ends).
    pub(super) fn close_let(&mut self) {
        // A `let` that never bound (no binding path) leaves the stack too.
        if self.let_marks.last().is_some_and(|m| m.marker != NONE) {
            self.join_extended();
        }
        self.let_marks.pop();
    }

    /// The first pending extended storage entry of the markers at stack
    /// index `depth` and above.
    pub(super) fn pending_from(&self, depth: u32) -> usize {
        self.pending_ext.partition_point(|&(at, _)| at < depth)
    }

    /// Records a storage end without a statement before the next point.
    pub(super) fn end_record(&mut self, kind: EndKind, source: u32) {
        if !self.live() {
            return;
        }
        self.out.temp_ends.push(TempEnd {
            body: self.out.bodies.len() as u32 - 1,
            at: self.out.stmts.len() as u32,
            block: self.cursor,
            kind,
            source,
        });
    }

    /// Records the end of the extended storage above stack depth `depth`
    /// (stacked or pending at a marker there), reported at `source`.
    pub(super) fn ext_ends(&mut self, depth: u32, source: NodeId) {
        let top = self.s.ext_below.last().copied().unwrap_or(NONE);
        let floor = self.ext_floor(depth);
        if top != floor {
            self.end_record(EndKind::Linked { top, floor }, source.index());
        }
        for i in self.pending_from(depth)..self.pending_ext.len() {
            let entry = self.pending_ext[i].1;
            self.end_record(EndKind::Extended(entry), source.index());
        }
    }

    /// The scopes open here: an exit to a target entered here, or a let
    /// chain's failure edge, ends those opened since.
    pub(super) fn floors(&self) -> Floors {
        Floors {
            temps: self.temp_scopes.len() as u32,
            supers: self.owned_scopes.len() as u32,
        }
    }

    /// The storage ends, at an exit or a failure edge, of the temporaries
    /// borrowed and the `super let` bindings declared in the scopes opened
    /// since `floors`, each with the storage depth it was borrowed or
    /// declared at, into `out` (PA16: `break &value()` ends `value()`'s
    /// storage; a pre-2024 labeled block's tail has no scope, so a break
    /// to it ends none of its temporaries).
    pub(super) fn exit_ends(&self, floors: Floors, out: &mut Vec<(u32, EndKind)>) {
        out.clear();
        let temps = self.temp_scopes.get(floors.temps as usize);
        let temps = temps.map_or(self.temp_borrows.len(), |&first| first);
        for &(value, borrow, depth) in &self.temp_borrows[temps..] {
            out.push((depth, EndKind::Scoped { value, borrow }));
        }
        let supers = self
            .super_ends
            .partition_point(|&(at, ..)| at <= floors.supers);
        for &(_, local, depth) in &self.super_ends[supers..] {
            out.push((depth, EndKind::Local(local)));
        }
    }

    /// A `let`-`else` failure: the `let`'s extended storage ends before
    /// the else block runs (rustc drops it there, PA16), innermost first,
    /// each owning entry destroyed before the storage beneath it ends.
    pub(super) fn let_else_ends(&mut self, node: NodeId) {
        let Some(&LetMark {
            joined: (lo, hi), ..
        }) = self.let_marks.last()
        else {
            return;
        };
        if lo == hi || !self.live() {
            return;
        }
        if !self.drops {
            let top = self.s.ext_below[hi as usize - 1];
            let floor = self.ext_floor(lo);
            self.end_record(EndKind::Linked { top, floor }, node.index());
            return;
        }
        for i in (lo..hi).rev() {
            if let Entry::Extended(entry) = self.entry_at(i as usize) {
                self.end_extended(entry, node);
            }
        }
    }

    /// Destroys extended storage `entry` if it owns a value.
    pub(super) fn drop_extended(&mut self, entry: u32, source: NodeId) {
        if self.owns_extended(entry) {
            let place = ExtLink::root(entry);
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: false,
                },
                source,
            );
        }
    }

    /// Whether extended storage `entry` owns a value that its end
    /// destroys.
    pub(super) fn owns_extended(&self, entry: u32) -> bool {
        match ExtLink::root(entry) {
            Place::Temporary(v) => !self.is_consumed(v) && self.needs_drop(self.value_ty(v)),
            place => self.needs_drop(self.place_ty(place)),
        }
    }

    /// Ends extended storage `entry` at `source`, destroying an owning
    /// one.
    pub(super) fn end_extended(&mut self, entry: u32, source: NodeId) {
        self.end_record(EndKind::Extended(entry), source.index());
        self.drop_extended(entry, source);
    }

    /// Whether ending the storage above stack depth `depth` destroys a
    /// value: an owning local, extended storage or pending extended
    /// storage.
    pub(super) fn owning_above(&self, depth: u32) -> bool {
        if !self.drops {
            return false;
        }
        let top = self.s.owning.last().copied().unwrap_or(0);
        let floor = match depth {
            0 => 0,
            d => self.s.owning.get(d as usize - 1).copied().unwrap_or(top),
        };
        top > floor
            || self.pending_ext[self.pending_from(depth)..]
                .iter()
                .any(|&(_, e)| self.owns_extended(e))
    }
}
