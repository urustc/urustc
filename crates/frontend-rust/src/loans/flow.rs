//! The loan proof of one body: its places and loans, use liveness and
//! region values, and the forward loan state with its conflict checks.
//!
//! A borrow value makes a loan of its place unless the place lies behind
//! a shared dereference (rustc's `ignore_borrow`: such a path is Copy, so
//! nothing done to it invalidates the reference). A shared borrow's loan
//! is shared; a mutable borrow's loan is mutable, or two-phase when a
//! coercion reborrowed it for a call argument: reserved at the borrow and
//! activated by the call.
//!
//! The loan state is a may-analysis over real and imaginary edges. At a
//! point, the state is the join of the predecessors' states, pruned to
//! the loans whose regions hold the point; a call then activates the
//! two-phase loans its arguments carry. The state is recorded there,
//! before the point's accesses are checked against it; then the point's
//! borrow generates its loan, a whole store of a local retires the loans
//! through it, and a value's definition retires the loans through its
//! previous temporary.
//!
//! An access conflicts with an overlapping live loan: a read with a
//! mutable or activated two-phase loan, a reservation with a mutable or
//! two-phase one, and a write, move, storage end or activation with any
//! other.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::live::{Cfg, Effects, Intervals};
use super::places::{PlaceIndex, Root, Step, StorageReach};
use super::typing::Typing;
use crate::bodies::{
    Bodies, EndKind, ExtLink, Place, ProjKind, Rvalue, Stmt, StmtKind, Term, ViewBind,
};
use crate::names::{FxMap, NONE};
use crate::ownership::CopyTable;
use crate::regions::facts::BodyView;
use crate::syntax::{Kind, NodeId, UnOp};
use crate::types::Typed;
use crate::types::generated::Generated;
use crate::types::ty::TyKind;

/// Whether loan `l`'s bit is set in `bits`.
pub(super) fn has(bits: &[u64], l: u32) -> bool {
    bits[l as usize / 64] & 1 << (l % 64) != 0
}

/// A loan state: the live and activated loans as bits over the body's
/// loans (activated ⊆ live), and `members`, the live loans ascending plus
/// at most as many retired ones (`stale`): a retirement clears bits, and
/// a point compacts the list once retired loans outnumber live ones.
/// `due` schedules each live loan's next region test: the first point
/// after the region interval that held it. A point's work follows the
/// loans whose intervals end there and its live loans, not the body's
/// loan count.
pub(super) struct State {
    pub live: Vec<u64>,
    pub act: Vec<u64>,
    pub members: Vec<u32>,
    stale: usize,
    due: BinaryHeap<Reverse<(u32, u32)>>,
}

impl State {
    fn new(loans: usize) -> State {
        let words = loans.div_ceil(64);
        State {
            live: vec![0; words],
            act: vec![0; words],
            members: Vec::new(),
            stale: 0,
            due: BinaryHeap::new(),
        }
    }

    /// Resets the state to the ascending lists `live` and `act`.
    fn enter(&mut self, live: &[u32], act: &[u32]) {
        for &l in &self.members {
            self.live[l as usize / 64] = 0;
            self.act[l as usize / 64] = 0;
        }
        self.members.clear();
        self.members.extend_from_slice(live);
        self.stale = 0;
        for &l in live {
            self.live[l as usize / 64] |= 1 << (l % 64);
        }
        for &l in act {
            self.act[l as usize / 64] |= 1 << (l % 64);
        }
    }

    /// Drops the members whose loans were retired.
    fn compact(&mut self) {
        let live = &self.live;
        self.members.retain(|&l| has(live, l));
        self.stale = 0;
    }

    /// Compacts once retired members outnumber live ones.
    fn tidy(&mut self) {
        if 2 * self.stale > self.members.len() {
            self.compact();
        }
    }

    /// Makes loan `l` live; whether it was not.
    fn generate(&mut self, l: u32) -> bool {
        if has(&self.live, l) {
            return false;
        }
        self.live[l as usize / 64] |= 1 << (l % 64);
        match self.members.binary_search(&l) {
            Err(at) => self.members.insert(at, l),
            Ok(_) => self.stale -= 1,
        }
        true
    }

    /// Makes live loan `l` dead.
    fn retire(&mut self, l: u32) {
        if has(&self.live, l) {
            self.live[l as usize / 64] &= !(1 << (l % 64));
            self.act[l as usize / 64] &= !(1 << (l % 64));
            self.stale += 1;
        }
    }
}

/// `to |= from` over ascending loan lists; whether `to` grew. `merged`
/// is scratch.
fn union_into(to: &mut Vec<u32>, from: &[u32], merged: &mut Vec<u32>) -> bool {
    let mut i = 0;
    let covered = from.iter().all(|&l| {
        while i < to.len() && to[i] < l {
            i += 1;
        }
        i < to.len() && to[i] == l
    });
    if covered {
        return false;
    }
    merged.clear();
    let (mut i, mut j) = (0, 0);
    while i < to.len() || j < from.len() {
        let next = if j == from.len() || i < to.len() && to[i] <= from[j] {
            i += 1;
            to[i - 1]
        } else {
            j += 1;
            from[j - 1]
        };
        if merged.last() != Some(&next) {
            merged.push(next);
        }
    }
    std::mem::swap(to, merged);
    true
}

/// The handout's loan block state cap, 64 MB: the reference's 4,000,000
/// dense sixteen-byte words, here the blocks' sparse four-byte entries.
const STATE_ENTRIES: u64 = 16_000_000;
/// The handout's work charge per body: block visits (their points and
/// entry states) and state merges.
const FLOW_WORK: u64 = 32_000_000;
/// The handout's inspection snapshot cap: 2,000,000 nonzero 24-byte
/// state words (48 MB).
const SNAPSHOT_WORDS: usize = 2_000_000;
pub const STATE_LIMIT: &str = "loan block states exceed 64 MB budget";
pub const WORK_LIMIT: &str = "loan dataflow work budget exceeded";
pub const SNAPSHOT_LIMIT: &str = "loan inspection exceeds 48 MB snapshot budget";
pub const CONFLICT: &str = "access conflicts with a live reference loan";
pub const TEMPORARY: &str = "borrowed temporary does not live long enough";
/// rustc's E0626, by whether the body is a `gen` block.
const ACROSS_YIELD: [&str; 2] = [
    "borrow may still be in use when coroutine yields",
    "borrow may still be in use when `gen` block yields",
];

/// A temporary's storage end while a loan of it is live.
#[derive(Clone, Copy, Debug)]
pub struct TempError {
    pub loan: u32,
    /// The temporary.
    pub value: u32,
    pub point: u32,
    /// The global statement index of the end.
    pub at: u32,
    /// Whether it is reported where its holder is used or destroyed, a
    /// conflict met until then coming first: the end of a statement's
    /// temporary, which has no node of its own.
    pub deferred: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoanKind {
    Shared,
    Mutable,
    TwoPhase,
}

impl LoanKind {
    pub fn name(self) -> &'static str {
        match self {
            LoanKind::Shared => "shared",
            LoanKind::Mutable => "mutable",
            LoanKind::TwoPhase => "two-phase",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Loan {
    pub borrow: u32,
    /// The borrow's global statement index.
    pub at: u32,
    /// The place accesses meet.
    pub place: u32,
    /// The place the view lists: one below a guard's by-reference view
    /// for a loan of the binding's referent.
    pub listed: u32,
    /// The by-reference binding a guard borrows through its view: the loan
    /// is one of the binding too, whose storage a failed guard ends.
    pub binding: u32,
    pub region: u32,
    /// The row of `region`'s points in [`Body::regions`].
    pub row: u32,
    pub kind: LoanKind,
    /// Whether the borrow is of promoted constant storage: rustc
    /// borrows the promoted constant, so redefining its temporary (the
    /// next iteration of a loop) retires the loan without accessing it.
    pub promoted: bool,
}

/// How a point accesses a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    /// The read of a tag by this test, which may read nothing new
    /// ([`Body::knows_tag`]).
    Tag(u32),
    Reservation,
    Write,
    StorageDead,
    /// The activation of this loan.
    Activation(u32),
}

/// One body's proof and inspection records.
pub struct Body<'a> {
    pub b: &'a Bodies,
    /// The body's syntax.
    pub ast: &'a crate::syntax::Ast,
    pub typed: &'a Typed,
    pub copy: &'a CopyTable,
    /// alloc's `Box`, or [`NONE`].
    pub box_def: u32,
    pub facts: BodyView<'a>,
    pub fx: Effects<'a>,
    pub cfg: Cfg,
    pub t: Typing,
    /// The body's first statement and block, and its statement count.
    pub stmts: usize,
    pub blocks: usize,
    pub nstmts: usize,
    pub places: PlaceIndex,
    /// Per BodyIR projection, its canonical place ([`NONE`] until used).
    pub proj_place: Vec<u32>,
    /// The guard views, by view.
    pub views: Vec<ViewBind>,
    /// The loans of each borrowed place's root, in loan order, and its
    /// mutable and two-phase loans (the only ones a read or a
    /// reservation can conflict with).
    pub by_root: FxMap<Root, Vec<u32>>,
    pub exclusive_by_root: FxMap<Root, Vec<u32>>,
    pub loans: Vec<Loan>,
    /// Per value, its loan or [`NONE`].
    pub loan_of: Vec<u32>,
    /// Per graph region, the points it holds.
    pub regions: Intervals,
    /// Recorded states: point, word, live and activated bits. Only an
    /// inspection records them (`trace`); an executable runs the same
    /// proof without them.
    pub states: Vec<(u32, u32, u64, u64)>,
    pub trace: bool,
    /// The loans that end with their pointers' origins (`trace` alone).
    pub ends: super::origin::Ends,
    /// Scratch: the loans an access is tested against.
    pub picked: Vec<u32>,
    /// The generated body this is, when it may move between its
    /// suspensions ([`Generated::is_immovable`]).
    pub movable: Option<Generated>,
    /// The first conflict: its node and message.
    pub error: Option<(u32, &'static str)>,
    /// The body's borrowed temporaries' scope ends, by statement index.
    pub temp_ends: &'a [crate::bodies::TempEnd],
    /// The body's guards, in creation (and success block) order.
    pub guards: &'a [crate::bodies::GuardRec],
    /// The destruction plan and this body's index in it (LowIR only).
    pub drops: Option<(&'a crate::drops::Plan, usize)>,
    /// Region values without destruction requirements (see
    /// [`Body::classify_temporary_error`]).
    pub use_only: bool,
    /// The first borrowed temporary whose storage ends while a loan of it
    /// is live ([`Body::classify_temporary_error`]).
    pub temp_error: Option<TempError>,
    /// The global statement index the replay is at: once an error is
    /// found, where it is.
    pub at: u32,
    /// A closure body's check: its owner graph's requirements by long
    /// region, so only the regions its loans reach get values
    /// ([`super::live::Reach`]).
    pub reach: Option<&'a super::live::Reach>,
    /// Whether the unit is a hosted one ([`crate::names::room`]).
    pub hosted: bool,
}

impl Body<'_> {
    fn block(&self, at: usize) -> crate::bodies::Block {
        self.b.blocks[self.blocks + at]
    }

    pub(super) fn value(&self, v: u32) -> crate::bodies::Value {
        self.b.values[self.fx.values + v as usize]
    }

    /// The canonical place of a BodyIR place.
    pub(super) fn canon(&mut self, place: Place) -> u32 {
        match place {
            Place::Local(l) => self.places.root(Root::Local(l)),
            Place::Temporary(v) => self.places.root(Root::Temp(v)),
            Place::Static(def) => self.places.root(Root::Static(def)),
            Place::Projection(p) => match self.proj_place[p as usize] {
                NONE => {
                    let id = self.project(p as usize);
                    self.proj_place[p as usize] = id;
                    id
                }
                id => id,
            },
        }
    }

    fn pa9_place_ty(&self, place: Place) -> u32 {
        match place {
            Place::Local(l) => self.b.locals[self.fx.locals + l as usize].ty,
            Place::Temporary(v) => self.value(v).ty,
            Place::Projection(p) => self.b.projections[self.fx.projections + p as usize].ty,
            // A static's declared type (`static N: (u8, u8)`: `N.1` is a
            // tuple field, as the reference prints it).
            Place::Static(def) => {
                let types = &self.typed.def_types;
                let at = types.binary_search_by_key(&def, |&(d, _)| d);
                at.map_or(NONE, |at| types[at].1)
            }
        }
    }

    /// The overlap step of BodyIR projection `p`.
    fn step_of(&self, p: usize) -> Step {
        let types = &self.typed.types;
        let proj = self.b.projections[self.fx.projections + p];
        let base_ty = self.pa9_place_ty(proj.base);
        match proj.kind {
            ProjKind::Deref { mutable, .. } => match (base_ty != NONE).then(|| types.kind(base_ty))
            {
                Some(TyKind::Adt { def, .. }) if def == self.box_def => Step::Boxed,
                _ => Step::Deref { mutable },
            },
            ProjKind::Field(at) => {
                if base_ty == NONE || matches!(types.kind(base_ty), TyKind::Tuple(_)) {
                    return match base_ty {
                        NONE => Step::NominalField(at),
                        _ => Step::TupleField(at),
                    };
                }
                let adts = &self.typed.adts;
                let Some(record) = adts.of_ty(types, base_ty) else {
                    return Step::NominalField(at);
                };
                let adt = &adts.adts[record as usize];
                // Numbered among the crate's fields, in declaration order.
                let at = match adts.variants.get(adt.first as usize) {
                    Some(variant) => variant.first + at,
                    None => at,
                };
                let dtor = adt.drop != NONE;
                match (adt.is_union, dtor) {
                    (true, _) => Step::UnionField { at, dtor },
                    (false, true) => Step::DtorField(at),
                    (false, false) => Step::NominalField(at),
                }
            }
            ProjKind::Index(v) | ProjKind::Range { start: v, .. } => Step::Dynamic(v),
            ProjKind::FromEnd { offset, minimum } => Step::FromEnd { offset, minimum },
            ProjKind::Subslice { prefix, suffix } => Step::Subslice { prefix, suffix },
            ProjKind::Element(at) => {
                let elem = match (base_ty != NONE).then(|| types.kind(base_ty)) {
                    Some(TyKind::Array { elem, .. } | TyKind::Slice(elem)) => elem,
                    _ => NONE,
                };
                match types.kind(proj.ty) {
                    TyKind::Array { len_lo, .. } if proj.ty != elem => Step::Range(at, at + len_lo),
                    _ => Step::Index(at),
                }
            }
        }
    }

    /// The place a guard view's dereference names: the viewed place (a
    /// by-reference binding's in the loans view: the reference).
    pub(super) fn viewed(&self, p: usize) -> Option<Place> {
        self.view_of(p).map(|v| v.named())
    }

    /// The guard view that projection `p` dereferences.
    fn view_of(&self, p: usize) -> Option<ViewBind> {
        let proj = self.b.projections[self.fx.projections + p];
        match (proj.kind, proj.base) {
            (ProjKind::Deref { .. }, Place::Local(l)) => {
                let at = self.views.binary_search_by_key(&l, |v| v.view).ok()?;
                Some(self.views[at])
            }
            _ => None,
        }
    }

    /// Interns every BodyIR projection's place, in arena order. A guard
    /// view's dereference is the viewed place itself, interned (with the
    /// projections through it) when first used. In this pass, as the
    /// reference's, a projection below a view's dereference interns a
    /// place below the view's local, the dereference elided, which no
    /// use names (`match x { (a, b) if b.0 == 2 => .. }` interns `l.0`
    /// for `b`'s view `l`), and the viewed places follow.
    pub fn intern_projections(&mut self, count: usize) {
        for at in self.stmts..self.stmts + self.stmt_count() {
            if let StmtKind::BindView(i) = self.b.stmts[at].kind {
                self.views.push(self.b.view_binds[i as usize]);
            }
        }
        let bound: Vec<Place> = (self.views.iter())
            .filter(|v| v.place != Place::Local(v.binding))
            .map(|v| v.place)
            .collect();
        self.views.sort_unstable_by_key(|v| v.view);
        self.proj_place = vec![NONE; count];
        let mut elided = vec![NONE; count];
        for p in 0..count {
            let base = self.b.projections[self.fx.projections + p].base;
            let under = match base {
                Place::Projection(q) if self.proj_place[q as usize] == NONE => Some(q as usize),
                _ => None,
            };
            match under {
                _ if self.viewed(p).is_some() => {}
                None => self.proj_place[p] = self.project(p),
                Some(q) => {
                    let base = match self.viewed(q) {
                        Some(_) => self.canon(self.b.projections[self.fx.projections + q].base),
                        None => elided[q],
                    };
                    if base != NONE {
                        elided[p] = self.project_from(p, base);
                    }
                }
            }
        }
        // Then every view's place, in binding order, as the reference
        // resolves the views before the loans. A by-reference binding's
        // local is interned by its accesses (`guard-reborrow/saved-disjoint`).
        for place in bound {
            self.canon(place);
        }
    }

    /// Interns, for the view, the places read whole as the runtime index
    /// of a projection, then those read as the element of an empty
    /// repeat: the reference's places after the loans and before the
    /// accesses.
    pub fn intern_index_sources(&mut self) {
        for p in 0..self.proj_place.len() {
            let proj = self.b.projections[self.fx.projections + p];
            if let ProjKind::Index(v) | ProjKind::Range { start: v, .. } = proj.kind {
                self.intern_read(v);
            }
        }
        for v in 0..self.fx.nv {
            let value = self.value(v);
            if let Rvalue::Repeat(element) = value.rvalue
                && let TyKind::Array { len_lo, len_hi, .. } = self.typed.types.kind(value.ty)
                && (len_lo, len_hi) == (0, 0)
            {
                self.intern_read(element);
            }
        }
    }

    fn intern_read(&mut self, mut v: u32) {
        while let Rvalue::Constrain(inner) = self.value(v).rvalue {
            v = inner;
        }
        if let Rvalue::Read(place) = self.value(v).rvalue {
            self.canon(place);
        }
    }

    /// Whether `place` is what a temporary refers to: nothing else names
    /// it before the borrow's use, so a reservation is none.
    fn of_temporary(&self, place: Place) -> bool {
        let Place::Projection(p) = place else {
            return false;
        };
        let proj = self.b.projections[self.fx.projections + p as usize];
        matches!(
            (proj.kind, proj.base),
            (ProjKind::Deref { .. }, Place::Temporary(_))
        )
    }

    /// The guard view of a by-reference binding that `place` goes through.
    fn behind_view(&self, mut place: Place) -> Option<ViewBind> {
        if self.views.is_empty() {
            return None;
        }
        while let Place::Projection(p) = place {
            if let Some(view) = self.view_of(p as usize) {
                return (view.binding != NONE).then_some(view);
            }
            place = self.b.projections[self.fx.projections + p as usize].base;
        }
        None
    }

    /// Interns the guard views' locals that `place` reads through, after
    /// the place itself: a loan's (`loans/guards-...-001`, `-002`).
    fn view_roots(&mut self, mut place: Place) {
        while let Place::Projection(p) = place {
            let base = self.b.projections[self.fx.projections + p as usize].base;
            if self.viewed(p as usize).is_some() {
                self.canon(base);
            }
            place = base;
        }
    }

    /// Interns projection `p`'s place.
    fn project(&mut self, p: usize) -> u32 {
        if let Some(place) = self.viewed(p) {
            return self.canon(place);
        }
        let proj = self.b.projections[self.fx.projections + p];
        let base = self.canon(proj.base);
        self.project_from(p, base)
    }

    /// Interns projection `p`'s step below place `base`.
    fn project_from(&mut self, p: usize, base: u32) -> u32 {
        let proj = self.b.projections[self.fx.projections + p];
        let step = self.step_of(p);
        let id = self.places.child(base, step);
        // A raw pointer's dereference (its base's type is fixed by the
        // base place, so the memoized child agrees).
        let base_ty = self.pa9_place_ty(proj.base);
        if matches!(proj.kind, ProjKind::Deref { .. })
            && base_ty != NONE
            && matches!(self.typed.types.kind(base_ty), TyKind::Pointer { .. })
        {
            self.places.places[id as usize].raw = true;
        }
        id
    }

    /// Follows constrained values back to the borrow they constrain.
    pub(super) fn borrow_source(&self, mut v: u32) -> u32 {
        loop {
            match self.value(v).rvalue {
                Rvalue::Constrain(inner) => v = inner,
                Rvalue::Borrow(_) => return v,
                _ => return NONE,
            }
        }
    }

    /// Creates the loans of the body's borrows, in statement order.
    pub fn make_loans(&mut self) {
        let nv = self.fx.nv as usize;
        self.loan_of = vec![NONE; nv];
        // A reborrow is two-phase when it is a call's argument expression
        // itself (under groups), not a block's tail, and not an explicit
        // `&mut` borrow, which is immediately exclusive
        // (`loans/guards-...-010`: `change(&mut p.1)`). A dot call's
        // receiver borrow (its autoref, sourced at the call) is two-phase
        // too, of any place (`s.set(s.get())`).
        let mut two_phase = vec![false; nv];
        let mut autoref = vec![false; nv];
        let mut source = vec![NONE; nv];
        for at in self.stmts..self.stmts + self.stmt_count() {
            if let StmtKind::Value(v) = self.b.stmts[at].kind {
                source[v as usize] = self.b.stmts[at].source;
            }
        }
        // A dot call's overloaded receiver steps' calls come first at its
        // node, a coercion's last; their autorefs are not two-phase.
        let mut step_calls: FxMap<u32, (usize, usize)> = FxMap::default();
        let has_steps = self.facts.has_steps();
        if self.facts.has_coerce_steps() {
            for v in 0..nv as u32 {
                if matches!(self.value(v).rvalue, Rvalue::Call { .. })
                    && self.facts.coerce_steps(source[v as usize]).is_some()
                {
                    step_calls.entry(source[v as usize]).or_insert((0, 0)).1 += 1;
                }
            }
        }
        for v in 0..nv as u32 {
            let Rvalue::Call { args, .. } = self.value(v).rvalue else {
                continue;
            };
            let call = NodeId::from_index(source[v as usize]);
            if has_steps {
                let receiver = self.facts.deref_steps(call.index()).map_or(0, |s| s.len());
                let coerce = self.facts.coerce_steps(call.index()).map_or(0, |s| s.len());
                if receiver + coerce > 0 {
                    let (seen, total) = step_calls.entry(call.index()).or_insert((0, 0));
                    *seen += 1;
                    if *seen <= receiver || *seen + coerce > *total && coerce > 0 {
                        continue;
                    }
                }
            }
            let (receiver, nodes) = match self.ast.node(call).kind {
                Kind::Call { args: nodes, .. } => (None, Some(nodes)),
                Kind::MethodCall(id) => {
                    let m = self.ast.method(id);
                    (Some(m.receiver), Some(m.args))
                }
                Kind::GenericMethodCall { receiver, args, .. } => (Some(receiver), Some(args)),
                // An overloaded compound assignment's autoref,
                // two-phase as rustc's operator autoref is.
                Kind::Binary { left, .. } => (Some(left), None),
                _ => continue,
            };
            let mut args = self.fx.args(args);
            if let Some(outer) = receiver {
                let Some((&a, rest)) = args.split_first() else {
                    continue;
                };
                args = rest;
                let mut node = outer;
                // The implicit reborrow of a reference receiver (`&mut
                // *s`, sourced at the receiver) is the autoref too, an
                // explicit `(&mut *s)` is not (rustc: `s.get_mut(s.len()
                // - 1)` for `s: &mut [T]`, core's `index.rs` `Clamp`).
                while let Kind::Group(inner) = self.ast.node(node).kind {
                    node = inner;
                }
                let explicit = matches!(
                    self.ast.node(node).kind,
                    Kind::Unary {
                        op: UnOp::BorrowMut,
                        ..
                    }
                );
                let w = self.borrow_source(a);
                let at = |n: NodeId| source[w as usize] == n.index();
                if w != NONE && (at(call) || (at(outer) || at(node)) && !explicit) {
                    two_phase[w as usize] = true;
                    autoref[w as usize] = true;
                }
            }
            let nodes = nodes.map_or(&[][..], |nodes| self.ast.list(nodes));
            for (&a, &node) in args.iter().zip(nodes) {
                let mut node = NodeId::from_index(node);
                while let Kind::Group(inner) = self.ast.node(node).kind {
                    node = inner;
                }
                if let Kind::Unary {
                    op: UnOp::BorrowMut,
                    ..
                } = self.ast.node(node).kind
                {
                    continue;
                }
                let w = self.borrow_source(a);
                if w != NONE && source[w as usize] == node.index() {
                    two_phase[w as usize] = true;
                }
            }
        }
        let stmts = self.stmts..self.stmts + self.stmt_count();
        for at in stmts {
            let StmtKind::Value(v) = self.b.stmts[at].kind else {
                continue;
            };
            let value = self.value(v);
            let Rvalue::Borrow(place) = value.rvalue else {
                continue;
            };
            // A raw address keeps no loan: its place is accessed where it
            // is formed alone (rustc's `RawPtr` is no borrow).
            if matches!(self.typed.types.kind(value.ty), TyKind::Pointer { .. }) {
                continue;
            }
            let id = self.canon(place);
            self.view_roots(place);
            let borrowed = place;
            let place = &self.places.places[id as usize];
            if place.shared || place.raw {
                continue;
            }
            let mutable = matches!(
                self.typed.types.kind(value.ty),
                TyKind::Reference { mutable: true, .. }
            );
            let kind = match mutable {
                false => LoanKind::Shared,
                true if (self.t.reborrow[v as usize] || autoref[v as usize])
                    && two_phase[v as usize]
                    && !self.of_temporary(borrowed) =>
                {
                    LoanKind::TwoPhase
                }
                true => LoanKind::Mutable,
            };
            let region = match self.t.borrow_region[v as usize] {
                NONE => 0,
                r => r,
            };
            let promoted = self
                .facts
                .node(self.b.stmts[at].source)
                .is_some_and(|n| n.promoted() || n.const_ref());
            if !self.trace && Self::is_lasting(place.root, promoted) {
                continue;
            }
            self.loan_of[v as usize] = self.loans.len() as u32;
            let listed = id;
            let view = self.behind_view(borrowed);
            let id = match view {
                Some(view) if view.named() != view.place => self.canon(view.place),
                _ => id,
            };
            let root = self.places.places[id as usize].root;
            self.by_root
                .entry(root)
                .or_default()
                .push(self.loans.len() as u32);
            if kind != LoanKind::Shared {
                self.exclusive_by_root
                    .entry(root)
                    .or_default()
                    .push(self.loans.len() as u32);
            }
            self.loans.push(Loan {
                borrow: v,
                at: at as u32,
                place: id,
                listed,
                binding: view.map_or(NONE, |v| v.binding),
                region,
                row: region,
                kind,
                promoted,
            });
        }
    }

    /// Whether no access conflicts with a borrow of a place rooted at
    /// `root`: of a promoted temporary, which nothing else names, or of a
    /// static, which rustc reaches through a pointer (a `static mut`
    /// through a raw one). A table of thousands of `&CARD` would carry each
    /// through every later block.
    fn is_lasting(root: Root, promoted: bool) -> bool {
        match root {
            Root::Static(_) => true,
            Root::Temp(_) => promoted,
            Root::Local(_) => false,
        }
    }

    pub fn stmt_count(&self) -> usize {
        self.nstmts
    }

    /// Runs the forward loan state to its fixed point, then replays every
    /// reachable block in block order, recording the states and the
    /// first conflict or permission error. Without loans only the
    /// permission checks run, over the reachable blocks' statements.
    pub fn flow(&mut self) {
        let n = self.loans.len();
        let blocks = self.cfg.first.len();
        if n == 0 {
            for b in 0..blocks {
                if self.cfg.reachable[b] {
                    self.permit_block(b);
                }
            }
            return;
        }
        let mut state = State::new(n);
        let mut live_in: Vec<Vec<u32>> = vec![Vec::new(); blocks];
        let mut act_in: Vec<Vec<u32>> = vec![Vec::new(); blocks];
        let (mut out, mut out_act, mut merged) = (Vec::new(), Vec::new(), Vec::new());
        let order = self.cfg.order.clone();
        let born = self.born(blocks);
        let (mut work, mut entries) = (0u64, 0usize);
        let most_work = self.room(FLOW_WORK);
        let most_entries = self.room(STATE_ENTRIES);
        // Nothing leaves a block that no loan enters and none starts in. A
        // visited one is visited again once its entry state has grown.
        let mut pending = born.clone();
        let mut left = born.iter().filter(|&&b| b).count();
        while left > 0 {
            for &b in &order {
                let b = b as usize;
                if !std::mem::replace(&mut pending[b], false) {
                    continue;
                }
                left -= 1;
                work += self.visit_work(b, &live_in[b], &act_in[b]);
                if work > most_work {
                    return self.flow_limit(b, WORK_LIMIT);
                }
                state.enter(&live_in[b], &act_in[b]);
                self.transfer(b, &mut state, false);
                state.compact();
                if state.members.is_empty() {
                    continue;
                }
                for &s in self.cfg.successors(b) {
                    let s = s as usize;
                    // A loan whose region ends on the way would only fill
                    // the set of a block that many lead to (the cleanup all
                    // of a body's calls share).
                    let enters = |&l: &u32| {
                        let row = self.loans[l as usize].row;
                        self.regions.holding(row, self.cfg.first[s]).is_some()
                    };
                    out.clear();
                    out.extend(state.members.iter().copied().filter(enters));
                    if out.is_empty() {
                        continue;
                    }
                    out_act.clear();
                    out_act.extend(out.iter().copied().filter(|&l| has(&state.act, l)));
                    let before = live_in[s].len() + act_in[s].len();
                    work += (before + out.len() + out_act.len()) as u64;
                    let grew = union_into(&mut live_in[s], &out, &mut merged)
                        | union_into(&mut act_in[s], &out_act, &mut merged);
                    if grew && !std::mem::replace(&mut pending[s], true) {
                        left += 1;
                    }
                    entries += live_in[s].len() + act_in[s].len() - before;
                    if entries as u64 > most_entries {
                        return self.flow_limit(b, STATE_LIMIT);
                    }
                }
            }
        }
        let entry = (&live_in[..], &act_in[..]);
        let mut order = order;
        order.sort_unstable();
        // The points are checked in evaluation order: an arm before the
        // join its block follows. Only an error or the view tells it from
        // the blocks' own.
        if !self.trace {
            self.replay((&order, &born), entry, &mut state, work);
            if self.error.is_none() && self.temp_error.is_none() {
                return;
            }
            (self.error, self.temp_error) = (None, None);
        }
        order.sort_by_key(|&b| self.block(b as usize).first);
        self.replay((&order, &born), entry, &mut state, work);
        self.states.sort_unstable();
    }

    /// Checks the points of the blocks `order` from their entry states
    /// `(live, act)`; without loans (none enters the block and none is
    /// `born` in it) only the permission checks run. `work` is the flow's.
    fn replay(
        &mut self,
        (order, born): (&[u32], &[bool]),
        (live, act): (&[Vec<u32>], &[Vec<u32>]),
        state: &mut State,
        mut work: u64,
    ) {
        let most_work = self.room(FLOW_WORK);
        for &b in order {
            let b = b as usize;
            if !self.trace && !born[b] && live[b].is_empty() {
                self.permit_block(b);
                continue;
            }
            work += self.visit_work(b, &live[b], &act[b]);
            if work > most_work {
                return self.flow_limit(b, WORK_LIMIT);
            }
            state.enter(&live[b], &act[b]);
            self.transfer(b, state, true);
        }
    }

    /// The permission checks of block `b`'s statements, up to the first
    /// error.
    fn permit_block(&mut self, b: usize) {
        let block = self.block(b);
        for at in block.first..block.end {
            if self.error.is_some() {
                return;
            }
            self.at = at;
            self.permit(self.b.stmts[at as usize]);
        }
    }

    /// Per block, whether a loan starts in it. The loans are in statement
    /// order.
    fn born(&self, blocks: usize) -> Vec<bool> {
        let born = |b| {
            let block = self.block(b);
            let at = self.loans.partition_point(|l| l.at < block.first);
            self.loans.get(at).is_some_and(|l| l.at < block.end)
        };
        (0..blocks).map(born).collect()
    }

    /// The work of visiting block `b` from its entry state: its points
    /// and the state's entries.
    fn visit_work(&self, b: usize, live: &[u32], act: &[u32]) -> u64 {
        let block = self.block(b);
        u64::from(block.end - block.first) + 1 + (live.len() + act.len()) as u64
    }

    /// Fails the body at block `b` with an exceeded loan flow cap, unless
    /// an earlier error stands.
    fn flow_limit(&mut self, b: usize, message: &'static str) {
        let source = self.block(b).source;
        self.error.get_or_insert((source, message));
    }

    /// The storage ends without statements before statement index `at` of
    /// block `b` ([`crate::bodies::TempEnd`]): a live loan of an ended
    /// temporary is reported at the point (`loans/storage-ends-...-003`: at
    /// the later use) or the end's source, one of a `super let` local as a
    /// local's conflict (`super-let/escape`). A promoted borrow's temporary
    /// lives on, as does a scoped end's extended one.
    fn temp_ends_at(&mut self, b: usize, at: u32, live: &[u64], source: u32, point: u32) {
        let lo = self.temp_ends.partition_point(|e| e.at < at);
        // Without a live loan no storage end conflicts (exits record the
        // ends of all the storage they leave).
        if self.temp_ends.get(lo).is_none_or(|e| e.at != at) || live.iter().all(|&w| w == 0) {
            return;
        }
        for i in lo..self.temp_ends.len() {
            let e = self.temp_ends[i];
            if e.at != at {
                break;
            }
            if e.block as usize != b {
                continue;
            }
            let deferred = e.source == NONE;
            let source = if deferred { source } else { e.source };
            let ended = match e.kind {
                EndKind::Scoped { value, borrow } => {
                    // (A guard's view of a match's input is no loan.)
                    let node = self.facts.node(borrow);
                    let ignored =
                        borrow == NONE || node.is_some_and(|n| n.extended() || n.promoted());
                    !ignored && self.temp_ended(value, live, source, point, deferred)
                }
                EndKind::Local(local) => self.local_ended(local, live, source),
                EndKind::Extended(entry) => self.entry_ended(entry, live, source, point),
                EndKind::Linked { top, floor } => {
                    let mut link = top;
                    let mut ended = false;
                    while !ended && link != floor && link != NONE {
                        let ExtLink { entry, below } = self.b.ext_links[link as usize];
                        ended = self.entry_ended(entry, live, source, point);
                        link = below;
                    }
                    ended
                }
            };
            if ended {
                return;
            }
        }
    }

    /// Extended storage `entry`'s end ([`ExtLink::root`]).
    fn entry_ended(&mut self, entry: u32, live: &[u64], source: u32, point: u32) -> bool {
        match ExtLink::root(entry) {
            Place::Local(local) => self.local_ended(local, live, source),
            _ => self.temp_ended(entry, live, source, point, false),
        }
    }

    /// A `super let` local's storage end: a live loan reaching its storage
    /// (not behind a reference dereference) conflicts.
    fn local_ended(&mut self, local: u32, live: &[u64], source: u32) -> bool {
        let held = self.by_root.get(&Root::Local(local)).is_some_and(|loans| {
            loans.iter().any(|&l| {
                has(live, l)
                    && self.places.places[self.loans[l as usize].place as usize].reach
                        != StorageReach::BehindDeref
            })
        });
        if !held {
            return false;
        }
        self.error = Some((source, CONFLICT));
        true
    }

    /// Temporary `t`'s storage end: a live loan of its own storage (not
    /// behind a reference dereference) other than a promoted constant's is
    /// a borrowed temporary's error, `deferred` to the end of the flow.
    fn temp_ended(
        &mut self,
        t: u32,
        live: &[u64],
        source: u32,
        point: u32,
        deferred: bool,
    ) -> bool {
        if deferred && self.temp_error.is_some() {
            return false;
        }
        let held = self.by_root.get(&Root::Temp(t)).and_then(|loans| {
            loans.iter().copied().find(|&l| {
                has(live, l)
                    && !self.loans[l as usize].promoted
                    && self.places.places[self.loans[l as usize].place as usize].reach
                        != StorageReach::BehindDeref
            })
        });
        let Some(l) = held else {
            return false;
        };
        self.temp_error = Some(TempError {
            loan: l,
            value: t,
            point,
            at: self.at,
            deferred,
        });
        if !deferred {
            self.error = Some((source, TEMPORARY));
        }
        !deferred
    }

    /// Whether a loan of the state borrows a place rooted at `root`.
    pub(super) fn rooted(&self, live: &[u64], root: Root) -> bool {
        self.by_root.get(&root).is_some_and(|loans| {
            loans
                .iter()
                .any(|&l| live[l as usize / 64] & 1 << (l % 64) != 0)
        })
    }

    /// Whether `stmt` borrows a place of temporary `v`.
    fn borrows_from(&self, stmt: Option<Stmt>, v: u32) -> bool {
        let Some(StmtKind::Value(borrow)) = stmt.map(|stmt| stmt.kind) else {
            return false;
        };
        let Rvalue::Borrow(place) = self.value(borrow).rvalue else {
            return false;
        };
        self.place_root(place) == Root::Temp(v)
    }

    fn kill_rooted(&self, state: &mut State, root: Root) {
        for &l in self.by_root.get(&root).map_or(&[][..], Vec::as_slice) {
            state.retire(l);
        }
    }

    /// An assignment to part of a root ends the loans of the place it
    /// replaces and of what that place led to: `l.0 = next` those of
    /// `(*l.0).value` (rustc's `kill_borrows_on_place`). An element a
    /// value selects may be another than the borrowed one, and ends none.
    fn kill_assigned(&self, state: &mut State, place: Place) {
        let Some(at) = self.interned(place) else {
            return;
        };
        let root = self.places.places[at as usize].root;
        for &l in self.by_root.get(&root).map_or(&[][..], Vec::as_slice) {
            if has(&state.live, l) && self.places.leads_to(at, self.loans[l as usize].place) {
                state.retire(l);
            }
        }
    }

    /// The canonical place of `place` when a loan may be of it or below:
    /// one already interned that names no chosen element.
    fn interned(&self, place: Place) -> Option<u32> {
        match place {
            Place::Local(l) => self.places.known(Root::Local(l)),
            Place::Temporary(v) => self.places.known(Root::Temp(v)),
            Place::Static(def) => self.places.known(Root::Static(def)),
            Place::Projection(p) => {
                let step = self.step_of(p as usize);
                if matches!(
                    step,
                    Step::Dynamic(_) | Step::Range(..) | Step::Subslice { .. }
                ) {
                    return None;
                }
                let base = self.b.projections[self.fx.projections + p as usize].base;
                let base = self.interned(base)?;
                self.places.known_child(base, step)
            }
        }
    }

    /// Prunes the state at `point` to the loans whose regions hold it:
    /// each loan due there is retired, or due again after the region
    /// interval holding the point (within the block ending at `last`).
    fn prune(&self, state: &mut State, point: u32, last: u32) {
        while let Some(&Reverse((at, l))) = state.due.peek() {
            if at > point {
                break;
            }
            state.due.pop();
            if !has(&state.live, l) {
                continue;
            }
            let row = self.loans[l as usize].row;
            match self.regions.holding(row, point) {
                Some(end) if end < last => state.due.push(Reverse((end + 1, l))),
                Some(_) => {}
                None => state.retire(l),
            }
        }
    }

    /// A movable body's frame moves between its suspensions, so no loan
    /// of its own storage may be live at one (rustc's
    /// `check_for_local_borrow`; a loan behind a dereference is of storage
    /// elsewhere): reported at the borrow.
    fn check_suspension(&mut self, term: Term, state: &State) {
        let (Some(kind), Term::Suspend { .. }) = (self.movable, term) else {
            return;
        };
        let held = state.members.iter().find(|&&l| {
            let loan = &self.loans[l as usize];
            has(&state.live, l) && !loan.promoted && self.places.in_frame(loan.place)
        });
        let Some(&l) = held else {
            return;
        };
        let borrow = self.loans[l as usize].borrow;
        let stmts = &self.b.stmts[self.stmts..self.stmts + self.nstmts];
        let source = stmts
            .iter()
            .find(|s| matches!(s.kind, StmtKind::Value(v) if v == borrow))
            .map(|s| s.source);
        let message = ACROSS_YIELD[usize::from(kind == Generated::Gen)];
        self.error = source.map(|source| (source, message));
    }

    /// One block's points from `state`.
    fn transfer(&mut self, b: usize, state: &mut State, replay: bool) {
        let block = self.block(b);
        let first_point = self.cfg.first[b] as usize;
        let count = (block.end - block.first) as usize;
        let last = (first_point + count) as u32;
        // Each live loan's region is tested at the entry; only one whose
        // interval ends inside the block is scheduled again, so a loan
        // held across the block costs one test, not a heap entry.
        state.due.clear();
        let entry = first_point as u32;
        for i in 0..state.members.len() {
            let l = state.members[i];
            if !has(&state.live, l) {
                continue;
            }
            let row = self.loans[l as usize].row;
            match self.regions.holding(row, entry) {
                Some(end) if end < last => state.due.push(Reverse((end + 1, l))),
                Some(_) => {}
                None => state.retire(l),
            }
        }
        // The view keeps the loans of a returned reference until its next
        // borrow, which follows in the block.
        let mut again = NONE;
        for k in 0..=count {
            let point = first_point + k;
            self.prune(state, point as u32, last);
            state.tidy();
            let stmt = (k < count).then(|| self.b.stmts[block.first as usize + k]);
            // A call activates the two-phase loans its arguments carry.
            let mut activated = Vec::new();
            if let Some(stmt) = stmt
                && let StmtKind::Value(v) = stmt.kind
                && let Rvalue::Call { args, .. } = self.value(v).rvalue
            {
                for &a in self.fx.args(args) {
                    let w = self.borrow_source(a);
                    let l = if w == NONE {
                        NONE
                    } else {
                        self.loan_of[w as usize]
                    };
                    // The call uses the argument, so it activates the
                    // loan even where the loan's region has ended (a
                    // receiver reborrow for a method returning nothing:
                    // `let r = &s.0; s.set(2); *r` for `s: &mut W`, rustc
                    // E0502 at the call).
                    if l != NONE && self.loans[l as usize].kind == LoanKind::TwoPhase {
                        if has(&state.live, l) {
                            state.act[l as usize / 64] |= 1 << (l % 64);
                        }
                        activated.push(l);
                    }
                }
            }
            if replay && self.trace {
                let mut last = NONE;
                for &l in state.members.iter().filter(|&&l| has(&state.live, l)) {
                    let w = l / 64;
                    if w != last {
                        if self.states.len() == SNAPSHOT_WORDS {
                            let source = stmt.map_or(block.source, |stmt| stmt.source);
                            self.error.get_or_insert((source, SNAPSHOT_LIMIT));
                            self.trace = false;
                            break;
                        }
                        let (live, act) = (state.live[w as usize], state.act[w as usize]);
                        self.states.push((point as u32, w, live, act));
                        last = w;
                    }
                }
            }
            if again != NONE && (k == count || self.borrows_from(stmt, again)) {
                self.kill_rooted(state, Root::Temp(again));
                again = NONE;
            }
            if replay {
                if self.error.is_none() {
                    let source = stmt.map_or(block.source, |stmt| stmt.source);
                    let at = block.first + k as u32;
                    self.at = at;
                    self.temp_ends_at(b, at, &state.live, source, point as u32);
                }
                if self.error.is_none()
                    && let Some(stmt) = stmt
                {
                    self.permit(stmt);
                    if self.error.is_none() && !state.members.is_empty() {
                        self.check(stmt, state, &activated);
                    }
                }
                if self.error.is_none() && k == count {
                    self.check_suspension(block.term, state);
                }
            }
            let Some(stmt) = stmt else {
                continue;
            };
            match stmt.kind {
                StmtKind::Value(v) => {
                    if self.trace && self.ends.reborrows(v) {
                        again = v;
                    } else {
                        self.kill_rooted(state, Root::Temp(v));
                    }
                    for &l in self.ends.call(v) {
                        state.retire(l);
                    }
                    // A new loan's region is first tested at the next point.
                    let l = self.loan_of[v as usize];
                    if l != NONE && state.generate(l) && (point as u32) < last {
                        state.due.push(Reverse((point as u32 + 1, l)));
                    }
                }
                StmtKind::Store {
                    place: Place::Local(l),
                    ..
                } => self.kill_rooted(state, Root::Local(l)),
                StmtKind::Store { place, .. } if !state.members.is_empty() => {
                    self.kill_assigned(state, place)
                }
                _ => {}
            }
            for &l in self.ends.store(block.first + k as u32) {
                state.retire(l);
            }
        }
    }
}
