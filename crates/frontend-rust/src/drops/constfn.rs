//! Const function destruction (PA25): a `const fn` body, used or not,
//! cannot destroy a value that needs destruction (rustc's const checker:
//! a non-const `Drop` of its MIR is an error, E0493).
//!
//! The check reads the body built for LowIR, whose `drop` statements are
//! rustc's pre-elaboration drops (scope ends, returns, statement
//! temporaries, replaced values), and follows rustc's flow-sensitive
//! `NeedsNonConstDrop` qualification, not initialization:
//!
//! - a parameter starts qualified when its type needs destruction (a
//!   type parameter does unless it is `Copy`);
//! - a value's qualification is its type's need, narrowed by its operands:
//!   a read of a place has its root's qualification while every projected
//!   type needs destruction, an aggregate is qualified when its type has a
//!   custom destructor or an operand is, a named constant by its recorded
//!   value qualification ([`crate::types::Typed::const_drops`]) or else
//!   its type, a call result by its type;
//! - a store qualifies its root local or temporary (a store never clears);
//! - a move of a whole local clears it, unless the local was borrowed so
//!   that its value may change (a mutable or raw borrow, or a shared one
//!   of a type that is not known to be freeze);
//! - states unite at a join, and only blocks reachable from the entry
//!   are checked.
//!
//! A `drop` of a place whose type needs destruction is an error when the
//! dropped local or temporary is qualified, or when it is a projection.
//! The error is reported at the body's root (the reference's position).
//! Closure bodies are not const-checked.
//!
//! The analysis is a forward worklist over the reachable blocks. A
//! block's entry state is two sorted sets (the qualified locals and the
//! borrowed ones), so its storage is proportional to the qualified locals
//! live at each block, not to every local (a dense bit set per block made
//! an 8000-branch body's peak memory 116 MB instead of 69 MB), and the
//! work is proportional to the body times its loop depth.

use crate::bodies::{Bodies, BodyKind, Place, ProjKind, Rvalue, StmtKind, Term};
use crate::lower::{LResult, LowerError};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::ownership::CopyTable;
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::sysroot::stability::ConstDrops;
use crate::types::ty::{TyId, TyKind};
use crate::types::{Destruct, Typed};

const DESTROY: &str = "constant evaluation cannot run destructors";

/// Whether body `at` is a `const fn`'s own body (not a closure's).
pub fn is_const_fn_body(k: &Crate, b: &Bodies, at: usize) -> bool {
    let body = &b.bodies[at];
    if body.closure != NONE || !matches!(body.kind, BodyKind::Function { .. }) {
        return false;
    }
    let Some(d) = k.defs.get(body.def as usize) else {
        return false;
    };
    if d.kind != DefKind::Function || d.file == NONE {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.is_const),
        _ => false,
    }
}

/// Whether body `at` is const-checked for destruction: a `const fn`'s
/// own body, or an initializer's (PA28: the reference reports a binding's,
/// an expression statement's or a replaced value's destruction in an
/// initializer at its root, as in a `const fn`; [`crate::types`]'s walk
/// keeps temporaries used as places).
pub fn is_const_checked_body(k: &Crate, b: &Bodies, at: usize) -> bool {
    matches!(b.bodies[at].kind, BodyKind::Initializer(_)) || is_const_fn_body(k, b, at)
}

/// Checks the destructions of `const fn` body `at` (see the module
/// documentation). The caller has entered the body's bounds. A body
/// `drops` selects as precise sees only the destructions that may destroy
/// something ([`super::precise`]); without `const_destruct` no
/// destruction is allowed, `const` or not.
pub fn check_const_fn_drops(
    k: &Crate,
    typed: &Typed,
    b: &Bodies,
    at: usize,
    copy: &CopyTable,
    drops: &ConstDrops,
) -> LResult<()> {
    let [locals, values, stmts, blocks, projections] = b.ranges(at);
    // A body without destruction has nothing to check.
    if !b.stmts[stmts]
        .iter()
        .any(|s| matches!(s.kind, StmtKind::Drop { .. }))
    {
        return Ok(());
    }
    let krate = k.crate_of_file(b.bodies[at].source.0);
    let inert = |t: TyId| !typed.layouts.get(t).needs_drop() || copy.is_copy(typed, t);
    let mut q = Qualif {
        typed,
        b,
        copy,
        destruct: Destruct {
            types: &typed.types,
            adts: &typed.adts,
            traits: &typed.traits,
            bounded: crate::types::const_destruct_params(k, typed, b.bodies[at].def),
            strict: !drops.destructs(krate),
            inert: &inert,
            opened: Default::default(),
        },
        locals: locals.start,
        values: values.start,
        projections: projections.start,
        value_bits: vec![false; values.len()],
        placed: placed_temporaries(b, at),
        locals_len: locals.len() as u32,
        live: FxMap::default(),
        memo: Default::default(),
    };
    if drops.precise(krate, b.bodies[at].def, is_const_fn_body(k, b, at)) {
        q.live = super::precise::live_drops(k, typed, b, at, copy)?;
    }
    let nblocks = blocks.len();
    let mut entry: Vec<Option<State>> = vec![None; nblocks];
    let mut start = State::default();
    for l in 0..locals.len() {
        if let crate::bodies::Role::Parameter(_) = b.locals[locals.start + l].role
            && q.needs(b.locals[locals.start + l].ty)
        {
            start.qualified.push(l as u32);
        }
    }
    entry[0] = Some(start);
    let mut queued = vec![false; nblocks];
    let mut work = vec![0u32];
    queued[0] = true;
    let mut state = State::default();
    // Per call or drop statement, the join after it ([`Qualif::ends_block`]).
    let mut rest: FxMap<u32, Rest> = FxMap::default();
    while let Some(block) = work.pop() {
        queued[block as usize] = false;
        state.clone_from(entry[block as usize].as_ref().expect("a reached block"));
        let blk = b.blocks[blocks.start + block as usize];
        for s in blk.first..blk.end {
            let kind = b.stmts[s as usize].kind;
            if q.statement(&mut state, kind, s) {
                let (file, root) = b.bodies[at].source;
                let offset = k.files[file as usize]
                    .ast
                    .node(NodeId::from_index(root))
                    .span
                    .lo;
                return Err(LowerError::new(file, offset, DESTROY));
            }
            // A call or a drop ends rustc's block: the rest starts from
            // the join of the states reaching it.
            if q.ends_block(kind) {
                join_rest(rest.entry(s).or_default(), &mut state);
            }
        }
        let successors = match blk.term {
            Term::Jump(to) => [to, NONE],
            Term::Branch { then, els, .. } => [then, els],
            Term::FalseEdge { real, imaginary } => [real, imaginary],
            // Constant evaluation never unwinds: its checks skip the
            // cleanup chains (PA40, rustc's const checks skip cleanup
            // blocks).
            Term::Unwind { next, .. } | Term::Cleanup { next, .. } => [next, NONE],
            Term::Suspend { next, .. } => [next, NONE],
            Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {
                [NONE, NONE]
            }
        };
        for to in successors.into_iter().filter(|&to| to != NONE) {
            let slot = &mut entry[to as usize];
            let changed = match slot {
                None => {
                    let mut entered = State::default();
                    join(&mut entered, &state);
                    *slot = Some(entered);
                    true
                }
                Some(old) => join(old, &state),
            };
            if changed && !queued[to as usize] {
                queued[to as usize] = true;
                work.push(to);
            }
        }
    }
    Ok(())
}

/// Per value of body `at`, whether some place selects from its
/// temporary.
fn placed_temporaries(b: &Bodies, at: usize) -> Vec<bool> {
    let [_, values, stmts, _, projections] = b.ranges(at);
    let mut placed = vec![false; values.len()];
    let mut mark = |mut place: Place| loop {
        match place {
            Place::Temporary(v) => {
                placed[v as usize] = true;
                return;
            }
            Place::Projection(p) => place = b.projections[projections.start + p as usize].base,
            _ => return,
        }
    };
    for s in &b.stmts[stmts] {
        match s.kind {
            StmtKind::Store { place, .. }
            | StmtKind::Drop { place, .. }
            | StmtKind::Mention(place)
            | StmtKind::FakeRead(place) => mark(place),
            StmtKind::Value(v) => match b.values[values.start + v as usize].rvalue {
                Rvalue::Read(place)
                | Rvalue::Borrow(place)
                | Rvalue::IsVariant { place, .. }
                | Rvalue::TextEq { place, .. }
                | Rvalue::Len(place)
                | Rvalue::Validate(place) => mark(place),
                _ => {}
            },
            _ => {}
        }
    }
    placed
}

/// A program point's state: the locals that may be qualified, and those
/// borrowed so that their value may change, each sorted.
#[derive(Clone, Default)]
struct State {
    qualified: Vec<u32>,
    borrowed: Vec<u32>,
}

fn set(set: &mut Vec<u32>, l: u32) {
    if let Err(at) = set.binary_search(&l) {
        set.insert(at, l);
    }
}

fn get(set: &[u32], l: u32) -> bool {
    set.binary_search(&l).is_ok()
}

fn clear(set: &mut Vec<u32>, l: u32) {
    if let Ok(at) = set.binary_search(&l) {
        set.remove(at);
    }
}

/// Joins state `new` into `old` as rustc's qualification state does
/// (`qualif.join(..) || borrow.join(..)`): the borrowed locals unite
/// only when the qualified ones do not grow, so a block entered with new
/// qualified locals forgets which were borrowed. True when `old` grew.
/// Core's `MaybeDangling::into_inner` relies on it: `ptr::read(&self.0)`
/// borrows `self` (its `P` is not known freeze), the call ends the
/// block, and `mem::forget(self)` then clears `self`.
fn join(old: &mut State, new: &State) -> bool {
    unite(&mut old.qualified, &new.qualified) || unite(&mut old.borrowed, &new.borrowed)
}

/// The join of the states after one call or drop statement over the
/// worklist's visits, which rustc's block after it starts from. The flow
/// is monotone (block entries only grow, and more borrowed locals only
/// keep more qualified), so a visit's qualified set contains the earlier
/// visits' and the joined qualified set is the current one: keeping its
/// size and the joined borrowed set is [`join`] without a whole state per
/// statement (`let w = W(w.0).id();` N times leaves N partly moved
/// locals qualified, N² entries over N calls).
#[derive(Default)]
struct Rest {
    qualified: usize,
    borrowed: Vec<u32>,
}

fn join_rest(rest: &mut Rest, state: &mut State) {
    debug_assert!(
        state.qualified.len() >= rest.qualified,
        "monotone qualification flow"
    );
    if state.qualified.len() == rest.qualified {
        unite(&mut rest.borrowed, &state.borrowed);
    }
    rest.qualified = state.qualified.len();
    state.borrowed.clone_from(&rest.borrowed);
}

/// Unites sorted set `new` into `old`; true when `old` grew.
fn unite(old: &mut Vec<u32>, new: &[u32]) -> bool {
    if new.iter().all(|&l| get(old, l)) {
        return false;
    }
    let mut merged = Vec::with_capacity(old.len() + new.len());
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        let next = match (old.get(i), new.get(j)) {
            (Some(&a), Some(&b)) if a == b => {
                i += 1;
                j += 1;
                a
            }
            (Some(&a), Some(&b)) if a < b => {
                i += 1;
                a
            }
            (Some(&a), None) => {
                i += 1;
                a
            }
            (_, Some(&b)) => {
                j += 1;
                b
            }
            (None, None) => unreachable!(),
        };
        merged.push(next);
    }
    *old = merged;
    true
}

struct Qualif<'a> {
    typed: &'a Typed,
    b: &'a Bodies,
    copy: &'a CopyTable,
    /// Which types' destruction the body may run, none but the empty ones
    /// unless its crate may ([`ConstDrops::destructs`]).
    destruct: Destruct<'a>,
    locals: usize,
    values: usize,
    projections: usize,
    /// Per body value, whether it may be qualified (united over the
    /// worklist's visits).
    value_bits: Vec<bool>,
    /// Per body value, whether a place selects from its temporary; such a
    /// temporary's qualification is the state's, after the locals.
    placed: Vec<bool>,
    locals_len: u32,
    /// A precisely checked body's `drop` statements: whether each
    /// survives rustc's `RemoveUninitDrops`.
    live: FxMap<u32, bool>,
    /// [`Qualif::needs`] per type.
    memo: std::cell::RefCell<FxMap<TyId, bool>>,
}

impl Qualif<'_> {
    /// Whether a value of type `t` may need a non-const destruction
    /// (rustc's `NeedsNonConstDrop`: `t: [const] Destruct` fails).
    /// Memoized per type.
    fn needs(&self, t: TyId) -> bool {
        if t == NONE || !self.typed.layouts.get(t).needs_drop() || self.copy.is_copy(self.typed, t)
        {
            return false;
        }
        if let Some(&known) = self.memo.borrow().get(&t) {
            return known;
        }
        let needs = !self.destruct.holds(t);
        self.memo.borrow_mut().insert(t, needs);
        needs
    }

    /// Whether statement `kind` is a terminator of rustc's MIR, which
    /// ends its block: a call, or a drop of a value whose type needs
    /// destruction.
    fn ends_block(&self, kind: StmtKind) -> bool {
        match kind {
            StmtKind::Value(id) => matches!(
                self.b.values[self.values + id as usize].rvalue,
                Rvalue::Call { .. }
            ),
            StmtKind::Drop { place, .. } => self.needs(self.place_ty(place)),
            _ => false,
        }
    }

    /// Applies statement `kind` (global statement `at`) to `state`; true
    /// when it destroys a qualified value.
    fn statement(&mut self, state: &mut State, kind: StmtKind, at: u32) -> bool {
        match kind {
            StmtKind::Value(id) => {
                let qualified = self.rvalue(state, id);
                if qualified {
                    self.value_bits[id as usize] = true;
                }
                // A temporary used as a place is qualified by its
                // evaluation, as rustc's temporary local by its assignment.
                if self.placed[id as usize] {
                    let slot = self.locals_len + id;
                    match qualified {
                        true => set(&mut state.qualified, slot),
                        false => clear(&mut state.qualified, slot),
                    }
                }
                false
            }
            StmtKind::Store { place, value } => {
                if self.value_bits[value as usize] {
                    if let Some(Place::Temporary(v)) = self.root(place) {
                        self.value_bits[v as usize] = true;
                    }
                    if let Some(slot) = self.root(place).and_then(|root| self.slot(root)) {
                        set(&mut state.qualified, slot);
                    }
                }
                false
            }
            StmtKind::Drop { place, .. } => {
                if !self.needs(self.place_ty(place)) {
                    return false;
                }
                // rustc's `RemoveUninitDrops` removed it.
                if self.live.get(&at) == Some(&false) {
                    return false;
                }
                match place {
                    Place::Local(_) | Place::Temporary(_) => self
                        .slot(place)
                        .is_some_and(|slot| get(&state.qualified, slot)),
                    Place::Static(_) => false,
                    Place::Projection(_) => true,
                }
            }
            _ => false,
        }
    }

    /// The qualification of value `id`, applying its moves and borrows.
    fn rvalue(&mut self, state: &mut State, id: u32) -> bool {
        let value = self.b.values[self.values + id as usize];
        let needs = self.needs(value.ty);
        let operand = |q: &Self, v: u32| q.value_bits[v as usize];
        match value.rvalue {
            Rvalue::Read(place) => {
                let qualified = needs && self.in_place(state, place);
                // A move of a whole local or temporary clears it unless it
                // was borrowed (a by-value receiver temporary:
                // `Cy::new(t).get()`).
                if let Some(slot) = self.slot(place)
                    && !self.copy.is_copy(self.typed, value.ty)
                    && !get(&state.borrowed, slot)
                {
                    clear(&mut state.qualified, slot);
                }
                qualified
            }
            Rvalue::Borrow(place) => {
                self.borrow(state, place, value.ty);
                false
            }
            // A named constant has its value's qualification where the
            // types phase recorded it (rustc's `mir_const_qualif`).
            Rvalue::Constant(def) => {
                needs && self.typed.const_drops.get(&def).copied().unwrap_or(true)
            }
            // A tuple constructor's call is its aggregate (rustc's MIR
            // builds `E::B(1)` as an aggregate).
            Rvalue::Call { callee, args, .. } if self.is_constructor(callee) => {
                needs && self.aggregate(value.ty, args)
            }
            Rvalue::Assoc { .. } | Rvalue::Call { .. } => needs,
            Rvalue::Constrain(v)
            | Rvalue::Unary { operand: v, .. }
            | Rvalue::Cast { value: v, .. }
            | Rvalue::Repeat(v) => needs && operand(self, v),
            Rvalue::Binary { left, right, .. } => {
                needs && (operand(self, left) || operand(self, right))
            }
            Rvalue::Aggregate { args, .. } => needs && self.aggregate(value.ty, args),
            _ => false,
        }
    }

    /// The qualification of an aggregate of type `ty` over the operands
    /// at `args`: its type's custom destructor, or a qualified operand.
    fn aggregate(&self, ty: TyId, args: u32) -> bool {
        let adts = &self.typed.adts;
        if adts
            .of_ty(&self.typed.types, ty)
            .is_some_and(|a| adts.adts[a as usize].drop != NONE)
        {
            return true;
        }
        let count = self.b.args[args as usize] as usize;
        (0..count).any(|i| self.value_bits[self.b.args[args as usize + 1 + i] as usize])
    }

    /// Whether callee value `v` names a tuple struct's or variant's
    /// constructor.
    fn is_constructor(&self, v: u32) -> bool {
        match self.b.values[self.values + v as usize].rvalue {
            Rvalue::Function(def) => self.typed.adts.variant_of.contains_key(&def),
            _ => false,
        }
    }

    /// A borrow of `place` as a value of type `t`: one through which the
    /// value may change qualifies and marks its root local.
    fn borrow(&self, state: &mut State, place: Place, t: TyId) {
        let Some(l) = self.root(place).and_then(|root| self.slot(root)) else {
            return;
        };
        let referent = self.place_ty(place);
        let mutates = match self.typed.types.kind(t) {
            TyKind::Reference { mutable, .. } => mutable || self.typed.types.has_params(referent),
            TyKind::Pointer { .. } => true,
            _ => false,
        };
        if mutates && self.needs(referent) {
            set(&mut state.qualified, l);
            set(&mut state.borrowed, l);
        }
    }

    /// The state slot of a local, or of a temporary used as a place (after
    /// the locals).
    fn slot(&self, place: Place) -> Option<u32> {
        match place {
            Place::Local(l) => Some(l),
            Place::Temporary(v) if self.placed[v as usize] => Some(self.locals_len + v),
            _ => None,
        }
    }

    /// The local or temporary a place selects from without dereferencing.
    fn root(&self, mut place: Place) -> Option<Place> {
        loop {
            match place {
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    if matches!(proj.kind, ProjKind::Deref { .. }) {
                        return None;
                    }
                    place = proj.base;
                }
                Place::Static(_) => return None,
                place => return Some(place),
            }
        }
    }

    /// rustc's `in_place`: every projected type needs destruction and the
    /// root is qualified.
    fn in_place(&self, state: &State, mut place: Place) -> bool {
        loop {
            match place {
                Place::Local(_) | Place::Temporary(_) => {
                    return self
                        .slot(place)
                        .is_some_and(|slot| get(&state.qualified, slot));
                }
                Place::Static(_) => return true,
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    if !self.needs(proj.ty) {
                        return false;
                    }
                    place = proj.base;
                }
            }
        }
    }

    fn place_ty(&self, place: Place) -> TyId {
        match place {
            Place::Local(l) => self.b.locals[self.locals + l as usize].ty,
            Place::Temporary(v) => self.b.values[self.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            Place::Static(_) => NONE,
        }
    }
}
