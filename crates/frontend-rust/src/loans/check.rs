//! The conflict check of one point: the places the point's statement
//! accesses, each against the live loans that overlap it.

use super::flow::{Access, Body, CONFLICT, LoanKind, State, TEMPORARY, has};
use super::places::{Depth, Root};
use crate::bodies::{GuardRec, Place, ProjKind, Role, Rvalue, Stmt, StmtKind};
use crate::names::NONE;
use crate::types::ty::TyKind;

/// rustc's E0596 for a place behind a shared reference or in a static.
const SHARED_MUTABLE: &str = "cannot mutably borrow shared or static storage";

/// A place access: the place (a BodyIR place or a temporary's root), how
/// it is accessed and how deep the access reaches.
#[derive(Clone, Copy)]
enum Target {
    Place(Place),
    Root(Root),
}

impl Body<'_> {
    /// The permission check of a statement, at every reachable point
    /// whatever loans are live: a mutable borrow of storage behind a
    /// shared reference or in a static is an error.
    pub(super) fn permit(&mut self, stmt: Stmt) {
        let StmtKind::Value(v) = stmt.kind else {
            return;
        };
        let value = self.value(v);
        let Rvalue::Borrow(place) = value.rvalue else {
            return;
        };
        // A `&raw mut` address too (of a `*const` pointer's own
        // referent type checking rejects it).
        if !matches!(
            self.typed.types.kind(value.ty),
            TyKind::Reference { mutable: true, .. } | TyKind::Pointer { mutable: true, .. }
        ) {
            return;
        }
        if self.shared_storage(place) {
            self.error = Some((stmt.source, SHARED_MUTABLE));
        }
    }

    /// Whether `place` holds a raw pointer.
    fn raw_pointer_place(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(l) => self.b.locals[self.fx.locals + l as usize].ty,
            Place::Temporary(v) => self.b.values[self.fx.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.fx.projections + p as usize].ty,
            Place::Static(_) => return false,
        };
        ty != crate::names::NONE && matches!(self.typed.types.kind(ty), TyKind::Pointer { .. })
    }

    /// Whether `place` is behind a shared reference's dereference or in
    /// an immutable static, so a mutable borrow of it is not permitted.
    fn shared_storage(&self, mut place: Place) -> bool {
        loop {
            match place {
                Place::Projection(p) => {
                    let proj = self.b.projections[self.fx.projections + p as usize];
                    if let ProjKind::Deref { mutable, .. } = proj.kind {
                        if !mutable {
                            return true;
                        }
                        // A raw pointer's referent is not the pointer's
                        // storage (`index-mut/raw-method-shared`).
                        if self.raw_pointer_place(proj.base) {
                            return false;
                        }
                    }
                    place = proj.base;
                }
                // A `static mut` is mutable storage (rustc's E0596 names
                // an immutable static only; `&raw mut S`, `&mut S` under
                // `allow(static_mut_refs)`).
                Place::Static(def) => return !self.typed.is_static_mut(def),
                Place::Local(_) | Place::Temporary(_) => return false,
            }
        }
    }

    pub(super) fn check(&mut self, stmt: Stmt, state: &State, activated: &[u32]) {
        let mut accesses: Vec<(Target, Access, Depth)> = Vec::new();
        match stmt.kind {
            StmtKind::Value(v) => {
                let value = self.value(v);
                match value.rvalue {
                    Rvalue::Read(place) => {
                        let copy = self.copy.is_copy(self.typed, value.ty);
                        let access = if copy { Access::Read } else { Access::Write };
                        accesses.push((Target::Place(place), access, Depth::Deep));
                    }
                    Rvalue::Borrow(place) => {
                        let l = self.loan_of[v as usize];
                        // A raw address accesses its place as the borrow
                        // of its mutability would, keeping no loan.
                        let mutable = matches!(
                            self.typed.types.kind(value.ty),
                            TyKind::Reference { mutable: true, .. }
                                | TyKind::Pointer { mutable: true, .. }
                        );

                        let access = match (l, mutable) {
                            (NONE, false) => Access::Read,
                            (NONE, true) => Access::Write,
                            _ => match self.loans[l as usize].kind {
                                LoanKind::Shared => Access::Read,
                                LoanKind::Mutable => Access::Write,
                                LoanKind::TwoPhase => Access::Reservation,
                            },
                        };
                        accesses.push((Target::Place(place), access, Depth::Deep));
                    }
                    Rvalue::IsVariant { place, .. } => {
                        accesses.push((Target::Place(place), Access::Tag(v), Depth::Shallow));
                    }
                    // A text test reads the bytes.
                    Rvalue::TextEq { place, .. } => {
                        accesses.push((Target::Place(place), Access::Read, Depth::Deep));
                    }
                    Rvalue::Len(place) => {
                        accesses.push((Target::Place(place), Access::Read, Depth::Length));
                    }
                    _ => {}
                }
                for &l in activated {
                    accesses.push((
                        Target::Root(Root::Temp(NONE)),
                        Access::Activation(l),
                        Depth::Deep,
                    ));
                }
                // Redefining a borrowed temporary writes it, unless each of
                // its loans is a promoted borrow's ([`super::flow::Loan`]).
                let promoted = self
                    .by_root
                    .get(&Root::Temp(v))
                    .is_some_and(|loans| loans.iter().all(|&l| self.loans[l as usize].promoted));
                if !promoted && self.rooted(&state.live, Root::Temp(v)) {
                    accesses.push((Target::Root(Root::Temp(v)), Access::Write, Depth::Shallow));
                }
            }
            StmtKind::Store { place, .. } => {
                accesses.push((Target::Place(place), Access::Write, Depth::Shallow))
            }
            // A guard view borrows its place shared (rustc's `ref_for_guard`
            // binding: `loans/guard-field-reject`, `(a, 2) if ..` while `m =
            // &mut x.0` is live); the view keeps no loan, the ownership
            // check protects its place until the guard's success.
            StmtKind::BindView(i) => {
                let place = self.b.view_binds[i as usize].place;
                accesses.push((Target::Place(place), Access::Read, Depth::Deep))
            }
            // A storage start conflicts with no loan (its local's earlier
            // loans ended with its storage), but the reference interns the
            // local while any loan is live (`let r = &y; let z; ..`
            // numbers `z` before the places formed until its store), but
            // for a join's own local.
            StmtKind::Live(l) => {
                let merge = || self.b.locals[self.fx.locals + l as usize].role == Role::Merge;
                if self.trace && state.live.iter().any(|&word| word != 0) && !merge() {
                    self.canon(Place::Local(l));
                }
            }
            // A destruction (a replacement's included) writes its place
            // to the drop depth, initialized or not (rustc's `Drop`).
            StmtKind::Drop { place, .. } => {
                accesses.push((Target::Place(place), Access::Write, Depth::Drop))
            }
            // The end of a local's storage meets its own loans alone, and
            // the view interns no local for it.
            StmtKind::Dead(l) => {
                if self.by_root.contains_key(&Root::Local(l)) {
                    accesses.push((
                        Target::Place(Place::Local(l)),
                        Access::StorageDead,
                        Depth::Shallow,
                    ));
                }
            }
            StmtKind::EndStorage { first, last } => {
                let mut l = last;
                loop {
                    if self.by_root.contains_key(&Root::Local(l)) {
                        accesses.push((
                            Target::Place(Place::Local(l)),
                            Access::StorageDead,
                            Depth::Shallow,
                        ));
                    }
                    if l == first || l == NONE {
                        break;
                    }
                    l = self.b.locals[self.fx.locals + l as usize].parent;
                }
            }
            _ => {}
        }
        for (target, access, depth) in accesses {
            // Only loans of the access's root can conflict with it, and
            // only its exclusive loans with a read or a reservation. The
            // view's place numbering depends on which accesses are
            // interned, so an inspection tests every live loan; a proof
            // alone tests those loans when they are fewer.
            let mut picked = std::mem::take(&mut self.picked);
            picked.clear();
            let rooted = !self.trace && {
                let root = match (target, access) {
                    (_, Access::Activation(l)) => {
                        self.places.places[self.loans[l as usize].place as usize].root
                    }
                    (Target::Place(place), _) => self.place_root(place),
                    (Target::Root(root), _) => root,
                };
                let index = match access {
                    Access::Read | Access::Tag(_) | Access::Reservation => &self.exclusive_by_root,
                    _ => &self.by_root,
                };
                match index.get(&root) {
                    Some(loans) if loans.len() < state.members.len() => {
                        picked.extend_from_slice(loans);
                        true
                    }
                    Some(_) => false,
                    None => true,
                }
            };
            let candidates = if rooted {
                &picked[..]
            } else {
                &state.members[..]
            };
            let found = self.first_conflict(candidates, state, target, access, depth);
            self.picked = picked;
            if let Some(message) = found {
                self.error = Some((stmt.source, message));
                return;
            }
        }
    }

    /// The root of `place`'s canonical place (a guard view's dereference
    /// is the viewed place).
    pub(super) fn place_root(&self, mut place: Place) -> Root {
        loop {
            match place {
                Place::Local(l) => return Root::Local(l),
                Place::Temporary(v) => return Root::Temp(v),
                Place::Static(s) => return Root::Static(s),
                Place::Projection(p) => match self.proj_place[p as usize] {
                    NONE => {
                        place = match self.viewed(p as usize) {
                            Some(viewed) => viewed,
                            None => self.b.projections[self.fx.projections + p as usize].base,
                        };
                    }
                    id => return self.places.places[id as usize].root,
                },
            }
        }
    }

    /// Whether tag test `v` is the first of an arm in a run of them, and
    /// `borrow` a binding made before a guard of that run ([`crate::bodies::TagRun`]).
    fn knows_tag(&self, v: u32, borrow: u32) -> bool {
        let base = self.fx.values as u32;
        let (test, made) = (base + v, base + borrow);
        let runs = &self.b.tag_runs;
        let at = runs.partition_point(|run| run.values.1 <= test);
        let Some(run) = runs.get(at).filter(|run| run.values.0 <= test) else {
            return false;
        };
        let at = self.guards.partition_point(|g| g.bound.1 <= made);
        let bound = |g: &&GuardRec| g.bound.0 <= made && g.run == run.guard;
        if self.guards.get(at).filter(bound).is_none() {
            return false;
        }
        let tag = |v: u32| match self.b.values[v as usize].rvalue {
            Rvalue::IsVariant { place, .. } => Some(self.known_place(place)),
            _ => None,
        };
        (run.values.0..=test).find_map(tag) == tag(test)
    }

    /// `place`, or an interned projection's canonical place.
    fn known_place(&self, place: Place) -> (Place, u32) {
        match place {
            Place::Projection(p) if self.proj_place[p as usize] != NONE => {
                (Place::Projection(NONE), self.proj_place[p as usize])
            }
            _ => (place, NONE),
        }
    }

    /// The message of the first live loan among `candidates` (ascending)
    /// that an access conflicts with, if any. The accessed place is
    /// interned when a live loan's kind may conflict with the access.
    fn first_conflict(
        &mut self,
        candidates: &[u32],
        state: &State,
        target: Target,
        access: Access,
        depth: Depth,
    ) -> Option<&'static str> {
        let mut id = NONE;
        for &l in candidates {
            if !has(&state.live, l) {
                continue;
            }
            let loan = self.loans[l as usize];
            let active = has(&state.act, l);
            let conflicting = match access {
                Access::Read | Access::Tag(_) => match loan.kind {
                    LoanKind::Shared => false,
                    LoanKind::Mutable => true,
                    LoanKind::TwoPhase => active,
                },
                Access::Reservation => loan.kind != LoanKind::Shared,
                Access::Activation(own) => own != l,
                Access::Write | Access::StorageDead => true,
            };
            let root = self.places.places[loan.place as usize].root;
            if !conflicting || matches!(root, Root::Static(_)) {
                continue;
            }
            if id == NONE {
                id = match (target, access) {
                    (_, Access::Activation(l)) => self.loans[l as usize].place,
                    (Target::Place(place), _) => self.canon(place),
                    (Target::Root(root), _) => self.places.root(root),
                };
            }
            let ends = access == Access::StorageDead
                && matches!(target, Target::Place(Place::Local(l)) if l == loan.binding);
            if ends || self.places.conflicts(loan.place, id, depth) {
                if matches!(access, Access::Tag(v) if self.knows_tag(v, loan.borrow)) {
                    continue;
                }
                let temp = matches!(root, Root::Temp(_));
                return Some(if access == Access::StorageDead && temp {
                    TEMPORARY
                } else {
                    CONFLICT
                });
            }
        }
        None
    }
}
