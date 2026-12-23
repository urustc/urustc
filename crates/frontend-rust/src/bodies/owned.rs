//! Owning temporaries: the values a body evaluates and has not given
//! away, whose destruction ends their scope or runs when an exit
//! interrupts it.
//!
//! A statement, a condition operand, a branch and, from edition 2024, a
//! block tail open a scope ([`Builder::open_owned`]); what is unconsumed
//! at its end is destroyed in reverse order ([`Builder::end_owned`]). An
//! exit before then (a transfer, an unwind edge, a suspended body's
//! cancellation) destroys every pending one of the scopes it leaves
//! ([`Builder::exit_order`]): an operand belongs to the expression that
//! takes it, inside the statement's scope, so it is destroyed before the
//! places of the same statement, however the two were evaluated:
//! `f(a(), b().id(), return)` destroys `a()` and then `b()`.

use super::build::{Builder, Frame};
use super::extended::Floors;
use super::{EndKind, Place, Rvalue, StmtKind};
use crate::names::NONE;
use crate::syntax::{Kind, NodeId};
use crate::types::ty::{TyId, TyKind};

/// An owning temporary of an open scope.
#[derive(Clone, Copy, Debug)]
pub(super) struct Owned {
    /// The value, or a `super let`'s local ([`super::EXT_LOCAL`]).
    pub value: u32,
    /// The storage depth it was evaluated at.
    pub depth: u32,
    /// Whether it is the scope's own: a place's storage (a receiver, a
    /// scrutinee, a borrow's operand), or an operand of the expression
    /// the scope is of. Any other operand is of an expression inside.
    pub direct: bool,
}

/// An open temporary scope.
#[derive(Clone, Copy, Debug)]
pub(super) struct OwnedScope {
    /// Its first entry of [`Builder::owned`].
    pub first: usize,
    /// The storage depth at its opening: an exit ends its temporaries and
    /// `super let` bindings after the storage stacked since.
    pub depth: u32,
    /// The expression it is of, or [`NONE`] where it holds one.
    root: u32,
}

/// An owning temporary an exit destroys, ordered as the later destroyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Exit {
    /// The storage depth it is destroyed at, after what is stacked above.
    pub depth: u32,
    scope: u32,
    operand: bool,
    at: u32,
    pub value: u32,
}

impl Builder<'_> {
    /// Records value `id`'s operand uses as consumed, and an owning value
    /// as a temporary of the innermost open scope; an extending borrow
    /// of an owning temporary keeps it to the end of the block.
    pub(super) fn own_value(&mut self, id: u32, ty: TyId, rvalue: Rvalue, source: NodeId) {
        if self.consumed.len() <= id as usize {
            self.consumed.resize(id as usize + 1, false);
        }
        match rvalue {
            // A zero-length repeat destroys its evaluated operand at once
            // (rustc's `build_zero_repeat`); a constant's is not evaluated.
            Rvalue::Repeat(v) if self.is_empty_array(ty) && !self.is_constant_value(v) => {
                if self.needs_drop(self.value_ty(v)) {
                    let place = Place::Temporary(v);
                    self.emit(
                        StmtKind::Drop {
                            place,
                            replace: false,
                        },
                        source,
                    );
                }
                self.consume(v);
            }
            Rvalue::Constrain(v)
            | Rvalue::Reify(v)
            | Rvalue::Repeat(v)
            | Rvalue::Unary { operand: v, .. }
            | Rvalue::Cast { value: v, .. } => self.consume(v),
            Rvalue::Binary { left, right, .. } => {
                self.consume(left);
                self.consume(right);
            }
            Rvalue::Aggregate { args, .. } | Rvalue::Call { args, .. } => {
                let count = self.out.args[args as usize] as usize;
                for i in 0..count {
                    let v = self.out.args[args as usize + 1 + i];
                    self.consume(v);
                }
                if let Rvalue::Call { callee, .. } = rvalue {
                    self.consume(callee);
                }
            }
            _ => {}
        }
        if !self.owned_scopes.is_empty() && self.needs_drop(ty) {
            self.own(id, self.is_root_operand(source));
        }
    }

    /// Adds entry `value`, evaluated here, to the owning temporaries of
    /// the innermost scope: its own (`direct`), or of an expression in it.
    pub(super) fn own(&mut self, value: u32, direct: bool) {
        self.owned.push(Owned {
            value,
            depth: self.depth(),
            direct,
        });
    }

    /// Makes value `v`, an operand until now, a place: its statement's
    /// temporary (rustc's `as_place` schedules it in the temporary scope,
    /// where `as_operand` uses the scope of the expression it is of).
    pub(super) fn place_owned(&mut self, v: u32) {
        if v == NONE || self.owned_scopes.is_empty() || !self.needs_drop(self.value_ty(v)) {
            return;
        }
        let scopes = self.owned_scopes.len() as u32;
        // A pre-2024 tail's is the enclosing scope's, below its blocks'
        // locals.
        let first = self.plain_tails.partition_point(|t| t.0 < scopes);
        let floor = self.plain_tails.get(first).map_or(u32::MAX, |t| t.1);
        if let Some(entry) = self.owned.iter_mut().rev().find(|o| o.value == v) {
            entry.direct = true;
            entry.depth = entry.depth.min(floor);
        }
    }

    /// Makes the owning temporary `v` its scope's last evaluated.
    pub(super) fn owned_last(&mut self, v: u32) {
        let first = self.owned_scopes.last().map_or(0, |scope| scope.first);
        if let Some(at) = self.owned[first..].iter().position(|o| o.value == v) {
            self.owned[first + at..].rotate_left(1);
        }
    }

    /// The exit order of the owning temporaries in entries `range` still
    /// to be destroyed, last first in `out`: innermost scope and storage
    /// first; in one scope its expressions' operands before its own
    /// (places, and what a tail itself takes); each in reverse order. Those
    /// `left` accepts are not destroyed.
    pub(super) fn exit_order(
        &self,
        range: std::ops::Range<usize>,
        left: impl Fn(u32) -> bool,
        out: &mut Vec<Exit>,
    ) {
        out.clear();
        let mut scope = self
            .owned_scopes
            .partition_point(|s| s.first <= range.start);
        // The scope's first exit, and the storage depth of its operands.
        let (mut first, mut operands) = (0, u32::MAX);
        let floor = |out: &mut [Exit], operands: u32| {
            for exit in out.iter_mut().filter(|exit| !exit.operand) {
                exit.depth = exit.depth.min(operands);
            }
        };
        for at in range {
            while (self.owned_scopes.get(scope)).is_some_and(|s| s.first <= at) {
                floor(&mut out[first..], operands);
                (scope, first, operands) = (scope + 1, out.len(), u32::MAX);
            }
            let Owned {
                value,
                depth,
                direct,
            } = self.owned[at];
            if self.is_consumed(value) || self.extended_at.contains_key(&value) || left(value) {
                continue;
            }
            if !direct {
                operands = operands.min(depth);
            }
            out.push(Exit {
                depth,
                scope: scope as u32,
                operand: !direct,
                at: at as u32,
                value,
            });
        }
        floor(&mut out[first..], operands);
        out.sort_unstable();
    }

    /// Destroys the innermost statement's unconsumed owning temporaries
    /// in reverse order, keeping them pending: a `let`-`else` failure
    /// runs its else block after the initializer's temporaries end.
    pub(super) fn drop_statement_temps(&mut self, source: NodeId) {
        let Some(&OwnedScope { first: mark, .. }) = self.owned_scopes.last() else {
            return;
        };
        if !self.drops || !self.live() {
            return;
        }
        for i in (mark..self.owned.len()).rev() {
            let v = self.owned[i].value;
            // The `let`'s extended storage ends after these.
            if self.is_consumed(v) || self.extended_at.contains_key(&v) {
                continue;
            }
            let place = super::superlet::owned_place(v);
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: false,
                },
                source,
            );
        }
    }

    /// A `let`-`else` failure edge: the statement's temporaries and
    /// `super let` bindings, then the `let`'s extended storage, end before
    /// the else block runs (rustc drops them there).
    pub(super) fn let_else_failure(&mut self, source: NodeId) {
        self.drop_statement_temps(source);
        let Kind::Let(id) = self.ast.node(source).kind else {
            return;
        };
        // A `super let` has no statement scope or remainder scope.
        if self.ast.let_stmt(id).super_let {
            return;
        }
        let floors = self.floors();
        let floors = Floors {
            temps: floors.temps.saturating_sub(1),
            supers: floors.supers.saturating_sub(1),
        };
        let mut ends = std::mem::take(&mut self.exit_ends_buf);
        self.exit_ends(floors, &mut ends);
        for &(_, kind) in &ends {
            self.end_record(kind, NONE);
        }
        self.exit_ends_buf = ends;
        self.let_else_ends(source);
    }

    /// Opens the temporaries' scope of `owner`'s let chain (an `if`,
    /// `while` or guard): its temporaries end on each failure edge and
    /// at the end of the success branch (edition 2024 `if let`
    /// rescoping), with the chain's bindings. Before edition 2024 an
    /// `if`'s chain has no scope of its own ([`NONE`]): its temporaries
    /// stay pending in the enclosing one, past the `else` (rustc's
    /// `IfThen` scope by the `if`'s edition).
    pub(super) fn open_chain(&mut self, owner: NodeId) {
        let rescope =
            !matches!(self.ast.node(owner).kind, Kind::If { .. }) || self.at_least_2024(owner);
        let floors = self.floors();
        if !rescope {
            self.chain_floors.push((owner.index(), NONE, floors));
            return;
        }
        let floor = self.owned.len() as u32;
        self.open_owned(None);
        self.temp_scopes.push(self.temp_borrows.len());
        self.chain_floors.push((owner.index(), floor, floors));
    }

    /// A failure edge of the innermost chain: ends its bindings above
    /// `depth`, its temporaries and `super let` bindings (rustc rejects
    /// `if let Some(_) = { super let x = 1; v = &x; Some(1) } && c {}
    /// else { use(v) }`), destroying the owning ones.
    pub(super) fn chain_exit(&mut self, depth: u32, source: NodeId) {
        let (floor, floors) = match self.chain_floors.last() {
            Some(&(_, floor, floors)) if floor != NONE => (floor, floors),
            _ => (self.owned.len() as u32, self.floors()),
        };
        self.exit_storage(depth, floor, floors, source);
    }

    /// Leaves a branch of `owner` down to `depth`: the end of its chain's
    /// success branch also destroys the chain's temporaries and closes
    /// the chain scope.
    pub(super) fn close_chain(&mut self, owner: NodeId, depth: u32, source: NodeId) {
        let Some(&(at, floor, _)) = self.chain_floors.last() else {
            return self.close(depth, source);
        };
        if at != owner.index() {
            return self.close(depth, source);
        }
        if floor == NONE {
            self.chain_floors.pop();
            return self.close(depth, source);
        }
        // The temporaries the branch extends are their `let`'s extended
        // storage and outlive the chain.
        self.leave_storage(depth, floor, &mut [], source);
        self.truncate_stack(depth);
        self.owned_scopes.pop();
        self.end_supers();
        self.tail_temps_end(NONE);
        self.chain_floors.pop();
        self.owned.truncate(floor as usize);
        self.clamp_owned(depth);
    }

    /// Opens an owning-temporary scope: of expression `root` (a condition
    /// operand, whose temporaries end before its branch, or a block's
    /// tail), or of what holds one (a statement, a match arm).
    pub(super) fn open_owned(&mut self, root: Option<NodeId>) {
        self.owned_scopes.push(OwnedScope {
            first: self.owned.len(),
            depth: self.depth(),
            root: root.map_or(NONE, |root| self.peeled(root).index()),
        });
    }

    /// Expression `node` below its groups, attributes and the macros that
    /// expand to it alone, none an expression of its own in rustc's HIR.
    fn peeled(&self, mut node: NodeId) -> NodeId {
        loop {
            node = match self.ast.node(node).kind {
                Kind::Group(inner) | Kind::Attributed { owned: inner, .. } => inner,
                Kind::Expansion {
                    items,
                    tail: Some(inner),
                } if self.ast.list(items).is_empty() => inner,
                _ => return node,
            };
        }
    }

    /// Whether the value of expression `node` is an operand of the
    /// innermost scope's own expression, whose scope is then both's.
    fn is_root_operand(&self, node: NodeId) -> bool {
        let root = match self.owned_scopes.last() {
            Some(scope) if scope.root != NONE => NodeId::from_index(scope.root),
            _ => return false,
        };
        let is = |child: NodeId| self.peeled(child) == node;
        // (An operand's parts are numbered before it, its siblings' after.)
        let lists = |list: crate::syntax::ListId| {
            let items = self.ast.list(list);
            let at = items.partition_point(|&item| item < node.index());
            (items.get(at)).is_some_and(|&item| {
                let item = self.peeled(NodeId::from_index(item));
                match self.ast.node(item).kind {
                    Kind::FieldInit { value, .. } => is(value),
                    _ => item == node,
                }
            })
        };
        match self.ast.node(root).kind {
            Kind::Call { args, .. } => lists(args),
            // (A receiver read from its place is the call's own.)
            Kind::MethodCall(id) => {
                let m = *self.ast.method(id);
                node == root || is(m.receiver) || lists(m.args)
            }
            Kind::GenericMethodCall { receiver, args, .. } => {
                node == root || is(receiver) || lists(args)
            }
            Kind::Tuple(items) | Kind::Array(items) => lists(items),
            Kind::Struct { fields, .. } => lists(fields),
            Kind::Binary { left, right, .. } => is(left) || is(right),
            Kind::Index { index, .. } => is(index),
            Kind::Range { start, end, .. } => [start, end].into_iter().flatten().any(is),
            _ => false,
        }
    }

    /// Notes that `v`, kept by a scope that closed, is the value of
    /// expression `node`, an operand in the enclosing one.
    pub(super) fn note_operand(&mut self, v: u32, node: NodeId) {
        if self.owned.last().is_some_and(|entry| entry.value == v) && self.is_root_operand(node) {
            self.owned.last_mut().expect("the kept value").direct = true;
        }
    }

    /// The storage depth at the innermost temporary scope's opening.
    pub(super) fn scope_depth(&self) -> u32 {
        self.owned_scopes.last().map_or(0, |scope| scope.depth)
    }

    pub(super) fn end_operand(&mut self, source: NodeId) {
        self.end_owned(source, NONE);
    }

    /// The pending owning temporaries (a transfer target's floor).
    pub(super) fn owned_floor(&self) -> u32 {
        self.owned.len() as u32
    }

    /// The open owning temporaries' scopes (a [`Frame::kept`]).
    pub(super) fn open_owned_scopes(&self) -> u32 {
        self.owned_scopes.len() as u32
    }

    /// The pending owning temporaries a break to `frame` keeps: those of
    /// the scopes outside it, with what a labeled block adds to the
    /// enclosing one, below the first scope opened inside it
    /// ([`Frame::kept`]).
    pub(super) fn transfer_floor(&self, frame: &Frame) -> u32 {
        match frame.kept {
            NONE => frame.owned,
            kept => self
                .owned_scopes
                .get(kept as usize)
                .map_or(self.owned_floor(), |scope| scope.first as u32),
        }
    }

    /// A transfer to a target inside storage depth `depth` whose pending
    /// owning temporaries were `floor` and scopes `floors`: ends the
    /// temporaries borrowed and the `super let` bindings of the scopes it
    /// leaves, then the storage above `depth`, destroying with it,
    /// innermost first, the unconsumed owning temporaries evaluated since
    /// (each after the storage stacked after it).
    pub(super) fn exit_storage(&mut self, depth: u32, floor: u32, floors: Floors, source: NodeId) {
        let mut ends = std::mem::take(&mut self.exit_ends_buf);
        self.exit_ends(floors, &mut ends);
        self.leave_storage(depth, floor, &mut ends, source);
        self.exit_ends_buf = ends;
    }

    /// Ends the storage above `depth` and the scopes' storage `ends`
    /// (the storage depth each was borrowed or declared at), destroying
    /// the unconsumed owning temporaries from `floor` but the extended
    /// ones, which end with their storage.
    fn leave_storage(
        &mut self,
        depth: u32,
        floor: u32,
        ends: &mut [(u32, EndKind)],
        source: NodeId,
    ) {
        if !self.live() {
            return;
        }
        let mut temps = std::mem::take(&mut self.exit_temps);
        temps.clear();
        if self.drops {
            self.exit_order(floor as usize..self.owned.len(), |_| false, &mut temps);
        }
        ends.sort_by_key(|&(d, _)| d);
        self.end_storage_with(depth, floor, &temps, ends, source);
        self.exit_temps = temps;
    }

    fn is_empty_array(&self, ty: TyId) -> bool {
        matches!(
            self.typed.types.kind(ty),
            TyKind::Array {
                len_lo: 0,
                len_hi: 0,
                ..
            }
        )
    }

    /// Whether value `v` is a constant item's (through conversions).
    fn is_constant_value(&self, mut v: u32) -> bool {
        loop {
            match self.out.values[(self.base_value + v) as usize].rvalue {
                Rvalue::Constrain(inner) => v = inner,
                Rvalue::Constant(_) | Rvalue::Assoc { .. } => return true,
                _ => return false,
            }
        }
    }

    pub(super) fn consume(&mut self, v: u32) {
        if v == NONE {
            return;
        }
        if self.consumed.len() <= v as usize {
            self.consumed.resize(v as usize + 1, false);
        }
        self.consumed[v as usize] = true;
    }

    /// Ends the innermost owning-temporary scope: its unconsumed owning
    /// temporaries other than `keep` and the extended ones (which end with
    /// their storage) are destroyed in reverse order, and `keep` is
    /// retained ([`Self::retain_owned`]). Returns whether the enclosing
    /// scope takes `keep`.
    pub(super) fn end_owned(&mut self, source: NodeId, keep: u32) -> bool {
        let Some(scope) = self.owned_scopes.pop() else {
            return false;
        };
        let mark = scope.first;
        if !self.live() {
            self.owned.truncate(mark);
            self.end_supers();
            return false;
        }
        let extending = !self.extended_at.is_empty();
        // A scope that held owning temporaries is followed by a cleanup
        // point, with its kept result pending.
        let held = self.owned.len() > mark;
        for i in (mark..self.owned.len()).rev() {
            let v = self.owned[i].value;
            if v == keep || self.is_consumed(v) || extending && self.extended_at.contains_key(&v) {
                continue;
            }
            let place = super::superlet::owned_place(v);
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: false,
                },
                source,
            );
        }
        self.end_supers();
        let taken = self.retain_owned(scope, keep);
        if held && self.cleans_up() {
            let kept = if taken { NONE } else { keep };
            self.cleanup_point(self.depth(), self.owned.len() as u32, kept, source);
        }
        taken
    }

    /// Ends the innermost owning-temporary scope as [`Self::end_owned`],
    /// but for its entries from `kept` on, the last it evaluated: they pass
    /// to the enclosing scope, above the storage stacked by now.
    pub(super) fn end_owned_before(&mut self, source: NodeId, kept: usize) {
        let depth = self.depth();
        for entry in &mut self.owned[kept..] {
            entry.depth = depth;
        }
        let mark = self.owned_scopes.pop().expect("an open scope").first;
        for i in (mark..kept).rev() {
            let v = self.owned[i].value;
            if !self.live() || self.is_consumed(v) || self.extended_at.contains_key(&v) {
                continue;
            }
            let place = super::superlet::owned_place(v);
            self.emit(
                StmtKind::Drop {
                    place,
                    replace: false,
                },
                source,
            );
        }
        self.end_supers();
        self.owned.drain(mark..kept);
        if kept > mark && self.live() && self.cleans_up() {
            self.cleanup_point(self.depth(), self.owned.len() as u32, NONE, source);
        }
    }

    pub(super) fn is_consumed(&self, v: u32) -> bool {
        self.consumed.get(v as usize).copied().unwrap_or(false)
    }

    /// Drops the owned temporaries of `closed`, a closed scope, but its
    /// unconsumed `keep` (the result), which the enclosing scope takes if
    /// any (returns whether). The others were destroyed or are extended
    /// storage.
    fn retain_owned(&mut self, closed: OwnedScope, keep: u32) -> bool {
        let mark = closed.first;
        let at = match keep {
            NONE => None,
            _ if self.owned_scopes.is_empty() || self.is_consumed(keep) => None,
            _ => (mark..self.owned.len()).find(|&i| self.owned[i].value == keep),
        };
        let Some(at) = at else {
            self.owned.truncate(mark);
            return false;
        };
        // It outlives the storage stacked since the scope's opening.
        self.owned[mark] = Owned {
            value: keep,
            depth: self.owned[at].depth.min(closed.depth),
            direct: false,
        };
        self.owned.truncate(mark + 1);
        true
    }

    /// The retained temporaries of scopes closed above storage depth
    /// `depth` outlive their locals.
    pub(super) fn clamp_owned(&mut self, depth: u32) {
        for entry in self.owned.iter_mut().rev() {
            // (One of the scope's own may lie below the operands around it.)
            if entry.depth <= depth && !entry.direct {
                break;
            }
            entry.depth = entry.depth.min(depth);
        }
    }
}
