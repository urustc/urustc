//! Region types of one body's BodyIR values, locals and projections.
//!
//! The region check's walk recorded the region type of each expression
//! node; BodyIR values take them by their source node and role: a borrow
//! the borrow's region over its place's type (an expression borrow first,
//! then a coercion's reborrow), a constrained or reified value the
//! coerced type, a call, path, aggregate, cast or repeat the evaluated
//! type, and a read its place's type. Bindings take their walk types; a
//! merge local the type of its construct. Places project their base
//! types: a field under its aggregate's region arguments, an element or a
//! subarray of its array. A value or local without a recorded region type
//! has no regions.

use std::ops::Range;

use crate::bodies::{Bodies, Place, ProjKind, Role, Rvalue, StmtKind};
use crate::names::{FxMap, NONE};
use crate::regions::facts::{BodyView, NodeFacts};
use crate::regions::rty::{self, RTy, RTypes};
use crate::types::Typed;
use crate::types::ty::{Region, TyKind};

/// The region types of one body, by body-relative index.
pub struct Typing {
    pub values: Vec<RTy>,
    pub locals: Vec<RTy>,
    pub projections: Vec<RTy>,
    /// Per value, the graph number of the region it borrows for, or
    /// [`NONE`].
    pub borrow_region: Vec<u32>,
    /// Per value, whether a coercion's reborrow made the borrow.
    pub reborrow: Vec<bool>,
}

/// The arena ranges of one body.
pub struct Ranges {
    pub locals: Range<usize>,
    pub values: Range<usize>,
    pub stmts: Range<usize>,
    pub projections: Range<usize>,
}

pub struct Typer<'a> {
    pub typed: &'a Typed,
    pub b: &'a Bodies,
    pub facts: BodyView<'a>,
    pub rt: &'a mut RTypes,
    pub r: &'a Ranges,
    /// The node of the generated body being typed, or [`NONE`]: an async
    /// or `gen` block's facts here are its own body's.
    pub own: u32,
    /// Whether the loans view reads the types.
    pub view: bool,
}

impl Typer<'_> {
    fn node(&self, node: u32) -> NodeFacts {
        let facts = match node == self.own {
            true => self.facts.own_block(node),
            false => self.facts.node(node),
        };
        facts.copied().unwrap_or_default()
    }

    /// A local's region type.
    fn local_ty(&self, local: usize) -> RTy {
        let l = self.b.locals[self.r.locals.start + local];
        match l.role {
            // A `for` loop's hidden locals hold its calls' results.
            Role::Binding if l.def == NONE => self
                .facts
                .for_result(l.source)
                .or_else(|| self.facts.await_result(l.source).map(|r| r.0))
                .unwrap_or(NONE),
            Role::Parameter(_) | Role::Binding | Role::View => {
                self.facts.local(l.def).unwrap_or(NONE)
            }
            Role::Merge => {
                let n = self.node(l.source);
                // An aggregate's branches join in a type of their own,
                // which the coercion after the merge starts from.
                // The view's reference makes a binding's copy only there.
                let joined = n.value != NONE
                    && (self.view || matches!(self.rt.kind(n.value), TyKind::Adt { .. }));
                if n.coerced != NONE && !joined {
                    n.coerced
                } else {
                    n.value
                }
            }
        }
    }

    pub fn type_body(&mut self) -> Typing {
        let values = self.r.values.len();
        let mut t = Typing {
            values: vec![NONE; values],
            locals: (0..self.r.locals.len()).map(|l| self.local_ty(l)).collect(),
            projections: vec![NONE; self.r.projections.len()],
            borrow_region: vec![NONE; values],
            reborrow: vec![false; values],
        };
        // The borrows each node has made so far.
        let mut borrows_at: FxMap<u32, u32> = FxMap::default();
        // The calls each node with overloaded steps has made so far, and
        // the borrows and calls of each node with coercion steps (a
        // receiver's steps' `deref` calls come first, a coercion's last,
        // before its reborrow).
        let mut calls_at: FxMap<u32, u32> = FxMap::default();
        let totals = self.step_totals();
        for at in self.r.stmts.clone() {
            let stmt = self.b.stmts[at];
            match stmt.kind {
                StmtKind::Value(v) => {
                    let ty = match self.step_value(
                        &mut t,
                        v as usize,
                        stmt.source,
                        (&mut borrows_at, &mut calls_at),
                        &totals,
                    ) {
                        Some(ty) => ty,
                        None => {
                            let constrained = self.constrained_after(at, v, stmt.source);
                            let source = (stmt.source, constrained);
                            self.value_ty(&mut t, v as usize, source, &mut borrows_at)
                        }
                    };
                    t.values[v as usize] = ty;
                }
                StmtKind::Project(p) => {
                    let ty = self.projection_ty(&t, p as usize);
                    t.projections[p as usize] = ty;
                }
                StmtKind::Select { proj, steps } => {
                    let mut chain = Vec::new();
                    self.b
                        .select_chain(self.r.projections.start, proj, steps, &mut chain);
                    for p in chain {
                        let ty = self.projection_ty(&t, p as usize);
                        t.projections[p as usize] = ty;
                    }
                }
                _ => {}
            }
        }
        t
    }

    /// The region type of place `place`. A guard view's dereference,
    /// formed with no statement, has the view's type.
    pub fn place_ty(&self, t: &Typing, place: Place) -> RTy {
        match place {
            Place::Local(l) => t.locals[l as usize],
            Place::Temporary(v) => t.values[v as usize],
            Place::Projection(p) => {
                let (locals, projections) = (self.r.locals.start, self.r.projections.start);
                if t.projections[p as usize] == NONE && self.b.is_view_deref(locals, projections, p)
                {
                    let base = self.b.projections[projections + p as usize].base;
                    return self.place_ty(t, base);
                }
                t.projections[p as usize]
            }
            Place::Static(_) => NONE,
        }
    }

    /// The type checking type of a place.
    fn pa9_place_ty(&self, place: Place) -> crate::types::ty::TyId {
        match place {
            Place::Local(l) => self.b.locals[self.r.locals.start + l as usize].ty,
            Place::Temporary(v) => self.b.values[self.r.values.start + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.r.projections.start + p as usize].ty,
            Place::Static(_) => NONE,
        }
    }

    fn projection_ty(&mut self, t: &Typing, p: usize) -> RTy {
        let proj = self.b.projections[self.r.projections.start + p];
        let base = self.place_ty(t, proj.base);
        if base == NONE {
            return NONE;
        }
        let view = match proj.base {
            Place::Local(l) => self.b.locals[self.r.locals.start + l as usize].role == Role::View,
            _ => false,
        };
        match proj.kind {
            // A guard view's dereference has the view's type.
            ProjKind::Deref { .. } if view => base,
            ProjKind::Deref { .. } => match self.rt.kind(base) {
                TyKind::Reference { referent, .. } => referent,
                TyKind::Pointer { pointee, .. } => pointee,
                _ => NONE,
            },
            ProjKind::Field(at) => self.field_ty(base, at),
            ProjKind::Index(_) | ProjKind::FromEnd { .. } => match self.rt.kind(base) {
                TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
                _ => NONE,
            },
            ProjKind::Range { .. } => match self.rt.kind(base) {
                TyKind::Array { elem, .. } => self.rt.t.intern(TyKind::Slice(elem)),
                _ => base,
            },
            // A subslice has its slice's type.
            ProjKind::Subslice { .. } => base,
            ProjKind::Element(_) => {
                let elem = match self.rt.kind(base) {
                    TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
                    _ => return NONE,
                };
                let pa9_elem = match self.typed.types.kind(self.pa9_place_ty(proj.base)) {
                    TyKind::Array { elem, .. } | TyKind::Slice(elem) => elem,
                    _ => NONE,
                };
                match self.typed.types.kind(proj.ty) {
                    TyKind::Array { len_lo, len_hi, .. } if proj.ty != pa9_elem => {
                        self.rt.t.intern(TyKind::Array {
                            elem,
                            len_lo,
                            len_hi,
                        })
                    }
                    _ => elem,
                }
            }
        }
    }

    /// The region of the reference whose dereference `place` is, or
    /// [`NONE`].
    fn reborrowed_region(&self, t: &Typing, place: Place) -> u32 {
        let Place::Projection(p) = place else {
            return NONE;
        };
        let proj = self.b.projections[self.r.projections.start + p as usize];
        let ProjKind::Deref { .. } = proj.kind else {
            return NONE;
        };
        let base = self.place_ty(t, proj.base);
        match (base != NONE).then(|| self.rt.kind(base)) {
            Some(TyKind::Reference { region, .. }) => rty::rg(region).unwrap_or(NONE),
            _ => NONE,
        }
    }

    /// Field ordinal `at` of a tuple or aggregate region type.
    fn field_ty(&mut self, base: RTy, at: u32) -> RTy {
        match self.rt.kind(base) {
            TyKind::Tuple(items) => self
                .rt
                .list(items)
                .get(at as usize)
                .copied()
                .unwrap_or(NONE),
            TyKind::Adt { def, args, targs } => {
                let adts = &self.typed.adts;
                let Some(&adt) = adts.of_def.get(&def) else {
                    return NONE;
                };
                let first = adts.variants[adts.adts[adt as usize].first as usize].first;
                let field_ty = adts.fields[(first + at) as usize].ty;
                let args: Vec<u32> = self
                    .rt
                    .list(args)
                    .iter()
                    .filter_map(|&raw| rty::rg(Region::from_raw(raw)))
                    .collect();
                let template = self.rt.import(&self.typed.types, field_ty, &mut |r, _| r);
                self.rt.substitute_all(template, &args, targs)
            }
            _ => NONE,
        }
    }

    /// The borrows and calls of each node whose reference coercion has
    /// overloaded steps.
    fn step_totals(&self) -> FxMap<u32, (u32, u32)> {
        let mut totals: FxMap<u32, (u32, u32)> = FxMap::default();
        if !self.facts.has_coerce_steps() {
            return totals;
        }
        for at in self.r.stmts.clone() {
            let stmt = self.b.stmts[at];
            let StmtKind::Value(v) = stmt.kind else {
                continue;
            };
            if self.facts.coerce_steps(stmt.source).is_none() {
                continue;
            }
            let e = totals.entry(stmt.source).or_insert((0, 0));
            match self.b.values[self.r.values.start + v as usize].rvalue {
                Rvalue::Borrow(_) => e.0 += 1,
                Rvalue::Call { .. } => e.1 += 1,
                _ => {}
            }
        }
        totals
    }

    /// The region type of value `v` at `source` when it is one of its
    /// overloaded steps' borrows or calls: a dot call's receiver steps'
    /// are its first ([`BodyFacts::deref_steps`]), a coercion's its
    /// last before the reborrow ([`BodyFacts::coerce_steps`]; the
    /// node's borrow and call totals `totals`).
    fn step_value(
        &mut self,
        t: &mut Typing,
        v: usize,
        source: u32,
        (borrows_at, calls_at): (&mut FxMap<u32, u32>, &mut FxMap<u32, u32>),
        totals: &FxMap<u32, (u32, u32)>,
    ) -> Option<RTy> {
        if !self.facts.has_steps() {
            return None;
        }
        let receiver = self.facts.deref_steps(source);
        let coerce = self.facts.coerce_steps(source);
        if receiver.is_none() && coerce.is_none() {
            return None;
        }
        let value = self.b.values[self.r.values.start + v];
        let (k1, k2) = (
            receiver.map_or(0, |s| s.len()) as u32,
            coerce.map_or(0, |s| s.len()) as u32,
        );
        let (total_b, total_c) = totals.get(&source).copied().unwrap_or((0, 0));
        let step = match value.rvalue {
            Rvalue::Borrow(_) => {
                let j = *borrows_at.get(&source).unwrap_or(&0);
                let first = total_b.saturating_sub(1 + k2);
                match () {
                    () if j < k1 => receiver.map(|s| s[j as usize]),
                    () if k2 > 0 && j >= first && j < first + k2 => {
                        coerce.map(|s| s[(j - first) as usize])
                    }
                    () => None,
                }
            }
            Rvalue::Call { .. } => {
                let seen = calls_at.entry(source).or_insert(0);
                let j = *seen;
                *seen += 1;
                let first = total_c.saturating_sub(k2);
                match () {
                    () if j < k1 => receiver.map(|s| s[j as usize]),
                    () if k2 > 0 && j >= first => {
                        coerce.and_then(|s| s.get((j - first) as usize).copied())
                    }
                    () => None,
                }
            }
            _ => return None,
        };
        let (rg, result) = step?;
        let Rvalue::Borrow(place) = value.rvalue else {
            return Some(result);
        };
        *borrows_at.entry(source).or_insert(0) += 1;
        t.borrow_region[v] = self.facts.number(rg);
        let mutable = matches!(
            self.typed.types.kind(value.ty),
            TyKind::Reference { mutable: true, .. }
        );
        let referent = match self.place_ty(t, place) {
            NONE => crate::types::ty::UNIT,
            referent => referent,
        };
        Some(self.rt.t.intern(TyKind::Reference {
            mutable,
            region: rty::region(rg),
            referent,
        }))
    }

    /// Whether the statement after `at` constrains value `v` at the same
    /// node (BodyIR's adjustment of a coerced aggregate).
    fn constrained_after(&self, at: usize, v: u32, source: u32) -> bool {
        let next = at + 1;
        if next >= self.r.stmts.end {
            return false;
        }
        let stmt = self.b.stmts[next];
        let StmtKind::Value(w) = stmt.kind else {
            return false;
        };
        stmt.source == source
            && matches!(self.b.values[self.r.values.start + w as usize].rvalue, Rvalue::Constrain(x) if x == v)
    }

    /// The region type of value `v` from its source node; `constrained`
    /// when a constraint of it at that node follows.
    fn value_ty(
        &mut self,
        t: &mut Typing,
        v: usize,
        (source, constrained): (u32, bool),
        borrows_at: &mut FxMap<u32, u32>,
    ) -> RTy {
        let value = self.b.values[self.r.values.start + v];
        let n = self.node(source);
        // In the view a nominal value its node constrains is made with the
        // constrained type (a program's until the constraint alone: a
        // replaced value is destroyed in between,
        // `replacement-loans/direct`).
        if constrained
            && self.view
            && n.coerced != NONE
            && matches!(self.rt.kind(n.coerced), TyKind::Adt { .. })
        {
            return n.coerced;
        }
        match value.rvalue {
            Rvalue::Read(place) => self.place_ty(t, place),
            Rvalue::Borrow(place) => {
                let seen = borrows_at.entry(source).or_insert(0);
                let steps = self.facts.deref_steps(source).map_or(0, |s| s.len() as u32);
                let first = *seen == steps;
                *seen += 1;
                // A node's own borrow comes first, then a coercion's
                // reborrow. Without a region check reborrow region, a
                // later borrow is a guard commit's capture again (the
                // binding's borrow) or a reborrow the region check related
                // by value rules (an untargeted reference join): the
                // reference it reborrows, so its loan lives as long as
                // that reference.
                let capture = self.facts.capture_loan(source, *seen);
                let (rg, reborrow) = match () {
                    () if let Some(rg) = capture => (rg, false),
                    () if first && n.borrow != NONE => (n.borrow, false),
                    () if n.reborrow != NONE => (n.reborrow, true),
                    () if n.borrow != NONE => (n.borrow, false),
                    () => (self.reborrowed_region(t, place), false),
                };
                let mutable = matches!(
                    self.typed.types.kind(value.ty),
                    TyKind::Reference { mutable: true, .. }
                );
                t.reborrow[v] = reborrow;
                if rg == NONE {
                    return NONE;
                }
                t.borrow_region[v] = self.facts.number(rg);
                // A raw borrow (the reborrow of a mutable reference as a
                // `*const`) is the pointer, which does not keep the loan's
                // region (`P { a: &mut x, b: { x = 2; x } }`).
                if matches!(self.typed.types.kind(value.ty), TyKind::Pointer { .. }) {
                    if n.coerced != NONE
                        && matches!(self.rt.kind(n.coerced), TyKind::Pointer { .. })
                    {
                        return n.coerced;
                    }
                    let pointee = self.place_ty(t, place);
                    return match pointee {
                        NONE => NONE,
                        _ => self.rt.t.intern(TyKind::Pointer {
                            mutable: false,
                            pointee,
                        }),
                    };
                }
                // A reborrow takes its target's referent.
                let target = match (reborrow, n.coerced) {
                    (true, ty) if ty != NONE => match self.rt.kind(ty) {
                        TyKind::Reference { referent, .. } => referent,
                        _ => NONE,
                    },
                    _ => NONE,
                };
                let referent = if target != NONE {
                    target
                } else {
                    self.place_ty(t, place)
                };
                let referent = if referent == NONE {
                    crate::types::ty::UNIT
                } else {
                    referent
                };
                // A capture's reference has the closure's borrow region, which
                // its loan's outlives: one live region for all, not one
                // each until the closure is made.
                let held = match capture {
                    Some(_) if n.borrow != NONE => n.borrow,
                    _ => rg,
                };
                self.rt.t.intern(TyKind::Reference {
                    mutable,
                    region: rty::region(held),
                    referent,
                })
            }
            Rvalue::Constrain(v)
                if let Some(formal) = self.facts.receiver_formal(source)
                    && let Rvalue::Borrow(_) =
                        self.b.values[self.r.values.start + v as usize].rvalue =>
            {
                formal
            }
            Rvalue::Constrain(_) | Rvalue::Reify(_) => {
                if n.coerced != NONE {
                    n.coerced
                } else {
                    n.value
                }
            }
            // A tuple or array is built in its destination, with the type a
            // coercion gives it; a nominal argument has its own (`inc(S {
            // r: &mut x })`: `thin-native/lifetime-struct`).
            Rvalue::Aggregate { .. }
                if n.coerced != NONE && !matches!(self.rt.kind(n.coerced), TyKind::Adt { .. }) =>
            {
                n.coerced
            }
            // A coercion's cast to a raw pointer has the pointer's type, not
            // the reference's: `(&x, {x = 2; x})` as `(*const u8, u8)` keeps
            // no loan of `x`.
            Rvalue::Cast { .. }
                if n.coerced != NONE
                    && matches!(self.rt.kind(n.coerced), TyKind::Pointer { .. }) =>
            {
                n.coerced
            }
            Rvalue::Call { .. } if let Some(ty) = self.facts.for_result(source) => ty,
            // A `?`'s calls: `branch`'s `ControlFlow`, then the residual's
            // call (its node's value is the output); its callees are fn
            // items.
            Rvalue::Call { callee, .. }
                if let Some((flow, returned)) = self.facts.try_result(source) =>
            {
                let branch = self.typed.try_protocol.map(|p| p.branch);
                match self.b.values[self.r.values.start + callee as usize].rvalue {
                    Rvalue::Function(def) if Some(def) == branch => flow,
                    _ => returned,
                }
            }
            // An `.await`'s calls: `into_future`'s, then `poll`'s.
            Rvalue::Call { callee, .. }
                if let Some((future, polled)) = self.facts.await_result(source) =>
            {
                let known = self.typed.suspension.future;
                match self.b.values[self.r.values.start + callee as usize].rvalue {
                    Rvalue::Function(def) if known.is_some_and(|f| f.poll == def) => polled,
                    _ => future,
                }
            }
            Rvalue::Aggregate { .. } if self.facts.await_result(source).is_some() => NONE,
            // A function item holds no region.
            Rvalue::Function(_) => NONE,
            Rvalue::Asm(_)
            | Rvalue::Call { .. }
            | Rvalue::Aggregate { .. }
            | Rvalue::Cast { .. }
            | Rvalue::Repeat(_) => n.value,
            Rvalue::Unit
            | Rvalue::Scalar(_)
            | Rvalue::Constant(_)
            | Rvalue::Assoc { .. }
            | Rvalue::Unary { .. }
            | Rvalue::Binary { .. }
            | Rvalue::IsVariant { .. }
            | Rvalue::Len(_)
            | Rvalue::TextEq { .. }
            | Rvalue::Validate(_)
            | Rvalue::Text(_) => NONE,
            // A yield's value is the resume input; an await's context
            // holds no loan.
            Rvalue::Resumed => n.value,
        }
    }
}
