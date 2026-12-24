//! Places of a body: dereference, field and index projections, borrows
//! and the reborrows type checking recorded as adjustments.
//!
//! A place expression is a local or static path, under groups without
//! adjustments, or a projection: a dereference, a field or an index. A
//! projection's base is the operand's own place when it is a place
//! expression, or else a temporary of its value; an index projection
//! evaluates its index after the base. The `project`
//! statement evaluates the projection where the dereference is evaluated;
//! reading, borrowing or reborrowing then names the projection. A reborrow
//! of a place expression projects that place without reading it.

use super::build::{Builder, Task};
use super::{Place, ProjKind, Projection, Rvalue, Stmt, StmtKind};
use crate::names::{DefKind, NONE};
use crate::regions::facts::operand_node;
use crate::syntax::{Kind, NodeId, UnOp};
use crate::types::closure::Step;
use crate::types::ty::{TyId, TyKind};
use crate::types::{AdjustKind, Fact};

/// A place expression's direct place: a local or parameter (formed at
/// the use, through a guard view when viewed) or another place.
#[derive(Clone, Copy, Debug)]
enum Direct {
    Local(u32),
    Place(Place),
}

impl Builder<'_> {
    /// Whether type checking adjusted the value of `node`.
    fn adjusted(&self, node: NodeId) -> bool {
        self.facts(node).iter().any(|(_, fact)| match fact {
            Fact::Adjust {
                kind: AdjustKind::Reborrow,
                ..
            } => !self.moves_whole(node),
            Fact::Adjust { .. } => true,
            _ => false,
        }) || self.extra_adjust(node).is_some()
    }

    /// Whether `node` is reborrowed and is a place expression, whose
    /// place the reborrow projects directly.
    pub fn reborrows_place(&self, node: NodeId) -> bool {
        let reborrowed = self.facts(node).iter().any(|(_, fact)| {
            matches!(
                fact,
                Fact::Adjust {
                    kind: AdjustKind::Reborrow,
                    ..
                }
            )
        });
        let reborrowed = reborrowed && !self.moves_whole(node)
            || self.extra_adjust(node) == Some(AdjustKind::Reborrow)
            || self.raw_reborrow(node).is_some();
        reborrowed && self.direct_place(node).is_some()
    }

    /// Whether `node` is a place expression the builder projects directly.
    pub(super) fn is_direct_place(&self, node: NodeId) -> bool {
        self.direct_place(node).is_some()
    }

    /// The raw pointer target of a mutable reference `node` that type
    /// checking coerced to one: reborrowed first, as at a reference
    /// coercion site (`pointer-coercions/reborrow`: `let p: *mut u8 = r`
    /// leaves `r` usable).
    pub fn raw_reborrow(&self, node: NodeId) -> Option<TyId> {
        if !matches!(
            self.typed.types.kind(self.ty(node)),
            TyKind::Reference { mutable: true, .. }
        ) {
            return None;
        }
        self.facts(node).iter().find_map(|&(_, fact)| match fact {
            Fact::Adjust {
                kind: AdjustKind::RawPointer,
                target,
            } => Some(target),
            _ => None,
        })
    }

    /// The operand of cast `node` when it is a mutable reference place
    /// cast to a raw pointer: reborrowed in place rather than read, so
    /// `r as *mut u8` leaves `r` usable (`pointer-coercions`).
    pub fn cast_reborrows_place(&self, node: NodeId) -> Option<NodeId> {
        let Kind::Cast { value, .. } = self.ast.node(node).kind else {
            return None;
        };
        let raw = self.facts(node).iter().any(|&(_, fact)| match fact {
            Fact::Cast { kind, source, .. } => {
                kind == crate::types::CastKind::PointerToPointer
                    && matches!(
                        self.typed.types.kind(source),
                        TyKind::Reference { mutable: true, .. }
                    )
            }
            _ => false,
        });
        (raw && !self.adjusted(value) && self.direct_place(value).is_some()).then_some(value)
    }

    /// The operand under the groups of reference cast `node` (operand
    /// `value`) when it is an rvalue its coercion reborrows: the cast
    /// retypes its value rather than spilling it (the pinned compiler's
    /// `(&a) as &[u8]` stores `&a` straight into the wide reference,
    /// `let s: &[u8] = &a` reborrows a temporary).
    pub fn direct_cast_operand(&self, node: NodeId, value: NodeId) -> Option<NodeId> {
        let coercion = self.facts(node).iter().any(|&(_, fact)| {
            matches!(
                fact,
                Fact::Cast {
                    kind: crate::types::CastKind::Coercion,
                    ..
                }
            )
        });
        let operand = crate::types::cast_operand(self.ast, value);
        // A deref coercion reads through its references or calls.
        let reborrowed = self.facts(operand).iter().any(|&(_, fact)| {
            matches!(
                fact,
                Fact::Adjust {
                    kind: AdjustKind::Reborrow,
                    ..
                }
            )
        }) && self.facts(operand).iter().all(|&(_, fact)| {
            !matches!(
                fact,
                Fact::Reborrow { derefs: 2.., .. } | Fact::CoerceStep { .. }
            )
        });
        // A mutable one that unsizes is reborrowed through its temporary,
        // as at a coercion site (`&mut a as &[u8]`; `&mut x as &mut u8`
        // is retyped).
        let shared = matches!(
            self.typed.types.kind(self.ty(operand)),
            TyKind::Reference { mutable: false, .. }
        );
        let unsizes = self
            .facts(operand)
            .iter()
            .any(|&(_, fact)| matches!(fact, Fact::Reborrow { unsize: true, .. }));
        (coercion && reborrowed && (shared || !unsizes) && !self.reborrows_place(operand))
            .then_some(operand)
    }

    /// The place expression under `node`'s groups, ignoring `node`'s own
    /// adjustments: a path's place, or a dereference node.
    fn direct_place(&self, mut node: NodeId) -> Option<Result<Direct, NodeId>> {
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) if !self.adjusted(inner) => node = inner,
                Kind::Name | Kind::Path { .. } => {
                    let def = self.typed.value_ref(self.file, node)?;
                    return match self.k.defs[def as usize].kind {
                        DefKind::Local | DefKind::Parameter => Some(Ok(Direct::Local(def))),
                        DefKind::Static => Some(Ok(Direct::Place(Place::Static(def)))),
                        _ => None,
                    };
                }
                Kind::Unary {
                    op: UnOp::Deref, ..
                }
                | Kind::Field { .. }
                | Kind::Index { .. } => return Some(Err(node)),
                _ => return None,
            }
        }
    }

    /// Evaluates `node` for its place, ignoring its own adjustments; the
    /// place is left on the place stack.
    pub fn place(&mut self, node: NodeId) {
        match self.direct_place(node) {
            Some(Ok(Direct::Place(place))) => self.push_place(place),
            Some(Ok(Direct::Local(def))) => {
                let place = self.local_place(def, node);
                self.push_place(place);
            }
            Some(Err(projection)) => self.projection_place(projection),
            None => self.temporary(node),
        }
    }

    /// Evaluates an operand for its place: an adjusted operand is a value.
    pub fn operand_place(&mut self, node: NodeId) {
        if self.adjusted(node) {
            self.temporary(node);
        } else {
            self.place(node);
        }
    }

    /// Evaluates `node`'s value into a temporary place.
    fn temporary(&mut self, node: NodeId) {
        self.push(Task::Temporary);
        self.push(Task::Expr(node));
    }

    /// Evaluates a projection node's place: the base, then an index.
    fn projection_place(&mut self, node: NodeId) {
        self.push(Task::Project(node));
        match self.ast.node(node).kind {
            // An overloaded index is the place `*index(&base, i)`
            // (`index_mut(&mut base, i)`): the callee, the receiver's
            // autoref, the index, then the call, whose reference is held
            // in a temporary. The builtin range index is the subslice of
            // `*&base`, the borrow before the index.
            Kind::Index { value, index } if self.ranged(node) => {
                match self.bounds(index) {
                    Some((start, end)) => {
                        self.push(Task::Expr(end));
                        self.push(Task::Expr(start));
                    }
                    None => self.push(Task::Expr(index)),
                }
                self.push(Task::Temporary);
                self.push(Task::MethodReceiver(node));
                self.operand_place(value);
            }
            Kind::Index { value, index } if self.overloaded(node) => {
                self.push(Task::Temporary);
                self.push(Task::Call(node));
                self.push(Task::Expr(index));
                self.push(Task::MethodReceiver(node));
                self.operand_place(value);
                self.push(Task::MethodCallee(node));
            }
            // A source core's overloaded dereference, of a `*` operand
            // or a field's base, is the place `*deref(&base)`
            // (`deref_mut(&mut base)`), as an overloaded index's.
            Kind::Unary { operand, .. } | Kind::Field { value: operand, .. }
                if self.overloaded(node) =>
            {
                self.push(Task::Temporary);
                self.push(Task::Call(node));
                self.push(Task::MethodReceiver(node));
                self.operand_place(operand);
                self.push(Task::MethodCallee(node));
            }
            Kind::Unary { operand, .. } | Kind::Field { value: operand, .. } => {
                self.operand_place(operand);
            }
            Kind::Index { value, index } => {
                if self.loans_view() {
                    self.push(Task::IndexLate);
                    self.push(Task::Expr(index));
                    self.push(Task::IndexBase(node));
                } else {
                    self.push(Task::Expr(index));
                }
                self.operand_place(value);
            }
            _ => unreachable!("a projection node"),
        }
    }

    /// The loans view's reference projects an index's base before a plain
    /// index, with one more statement at a field; it projects a base
    /// behind a dereference after any other index.
    pub(super) fn index_base(&mut self, node: NodeId) {
        let Kind::Index { value, index } = self.ast.node(node).kind else {
            unreachable!("an index");
        };
        let mut late = Vec::new();
        if !self.plain_index(index) {
            late = self.late_base();
        } else if let Some(Err(field)) = self.direct_place(value)
            && matches!(self.ast.node(field).kind, Kind::Field { .. })
            && matches!(
                self.typed.types.kind(self.ty(value)),
                TyKind::Array { .. } | TyKind::Slice(_)
            )
        {
            self.emit(StmtKind::GuardStart, node);
        }
        self.late_bases.push(late);
    }

    /// Projects the base that [`Self::index_base`] left for here.
    pub(super) fn index_late(&mut self) {
        let late = self.late_bases.pop().expect("an index's base");
        if self.live() {
            self.out.stmts.extend(late);
        }
    }

    /// Takes back the statements that project the last place, when they
    /// go through a dereference and select no element.
    fn late_base(&mut self) -> Vec<Stmt> {
        let mut place = *self.s.places.last().expect("an index's base");
        let mut from = self.out.stmts.len();
        let mut through = false;
        while let Place::Projection(p) = place {
            let at = (self.base_projection + p) as usize;
            let emitted = from.checked_sub(1).map(|at| self.out.stmts[at].kind);
            if !matches!(emitted, Some(StmtKind::Project(q)) if q == p) {
                return Vec::new();
            }
            let proj = self.out.projections[at];
            match proj.kind {
                ProjKind::Deref { .. } => through = true,
                ProjKind::Field(_) => {}
                _ => return Vec::new(),
            }
            from -= 1;
            place = proj.base;
        }
        match through && self.live() {
            true => self.out.stmts.split_off(from),
            false => Vec::new(),
        }
    }

    /// Whether index `node` is evaluated in one step with its base: a
    /// name, a literal, a field, or an operator over them.
    fn plain_index(&self, node: NodeId) -> bool {
        let mut work = vec![node];
        while let Some(node) = work.pop() {
            match self.ast.node(node).kind {
                Kind::Group(inner) => work.push(inner),
                Kind::Name | Kind::Path { .. } | Kind::Literal(_) => {}
                Kind::Field { value, .. } | Kind::Cast { value, .. } => work.push(value),
                Kind::Unary { op, operand } if op != UnOp::Deref => work.push(operand),
                Kind::Binary { left, right, .. } => work.extend([left, right]),
                _ => return false,
            }
        }
        true
    }

    /// A projection read as a value: `*operand`, a field or an element.
    pub fn deref_start(&mut self, node: NodeId) {
        self.push(Task::ReadPlace(node));
        self.projection_place(node);
    }

    /// `&operand` or `&mut operand`.
    pub fn borrow_start(&mut self, node: NodeId, operand: NodeId) {
        self.push(Task::BorrowEnd(node));
        self.operand_place(operand);
    }

    /// `&raw const operand` or `&raw mut operand`: the operand's place
    /// borrowed with the pointer's type. The address of a raw pointer's
    /// own referent (`&raw const *p`, under groups) is the pointer's
    /// value, retyped: nothing is projected, a wide pointer is copied
    /// whole (the reference's lowering).
    pub fn raw_address_start(&mut self, node: NodeId, operand: NodeId) {
        let mut place = operand;
        while let Kind::Group(inner) = self.ast.node(place).kind
            && !self.adjusted(place)
        {
            place = inner;
        }
        match self.ast.node(place).kind {
            Kind::Unary {
                op: UnOp::Deref,
                operand: pointer,
            } if matches!(
                self.typed.types.kind(self.ty(pointer)),
                TyKind::Pointer { .. }
            ) =>
            {
                self.push(Task::RawRetype(node));
                self.push(Task::Expr(pointer));
            }
            _ => self.borrow_start(node, operand),
        }
    }

    pub fn raw_retype_end(&mut self, node: NodeId) {
        let pointer = self.pop_result();
        let v = self.value(self.ty(node), Rvalue::Constrain(pointer), node);
        self.finish(node, v);
    }

    /// Projects `node` from its operand's place.
    pub fn project_end(&mut self, node: NodeId) {
        let p = match self.ast.node(node).kind {
            Kind::Unary { .. } if self.overloaded(node) => {
                let base = self.pop_place();
                let reference = self.call_result(node);
                self.project(reference, base, node)
            }
            Kind::Unary { operand, .. } => {
                let base = self.pop_place();
                self.project(self.ty(operand), base, node)
            }
            Kind::Field { .. } if self.overloaded(node) => {
                let base = self.pop_place();
                let reference = self.call_result(node);
                let p = self.project(reference, base, node);
                let base = if p == NONE {
                    base
                } else {
                    Place::Projection(p)
                };
                let TyKind::Reference { referent, .. } = self.typed.types.kind(reference) else {
                    unreachable!("a dereference call's reference");
                };
                let (base, owner) = self.autoderef(node, base, referent);
                let at = self.field_ordinal(node, owner);
                self.push_projection(self.ty(node), base, ProjKind::Field(at), node)
            }
            Kind::Field { value, .. } => {
                let base = self.pop_place();
                let (base, owner) = self.autoderef(node, base, self.ty(value));
                let at = self.field_ordinal(node, owner);
                self.push_projection(self.ty(node), base, ProjKind::Field(at), node)
            }
            Kind::Index { index, .. } if self.ranged(node) => {
                let last = self.pop_result();
                let kind = match self.bounds(index) {
                    Some(_) => ProjKind::Range {
                        start: self.pop_result(),
                        end: last,
                    },
                    None => ProjKind::Range {
                        start: last,
                        end: NONE,
                    },
                };
                let borrow = self.pop_place();
                let reference = self.receiver_formal(node);
                let p = self.project(reference, borrow, node);
                let base = if p == NONE {
                    borrow
                } else {
                    Place::Projection(p)
                };
                self.push_projection(self.ty(node), base, kind, node)
            }
            Kind::Index { .. } if self.overloaded(node) => {
                let base = self.pop_place();
                let reference = self.call_result(node);
                self.project(reference, base, node)
            }
            Kind::Index { value, index: at } => {
                let index = self.pop_result();
                let base = self.pop_place();
                // An index base's overloaded `Deref` steps first.
                let (base, ty) = match self.stepped(node) {
                    true => self.receiver_steps(node, base, self.ty(value)),
                    false => (base, self.ty(value)),
                };
                let (base, ty) = self.autoderef(node, base, ty);
                // Constant bounds within an array select its subslice
                // without a check; the range value is evaluated and unused.
                let kind = match self.typed.types.kind(self.ty(node)) {
                    TyKind::Slice(_) => self.constant_range(ty, at),
                    _ => None,
                };
                let kind = kind.unwrap_or(ProjKind::Index(index));
                self.push_projection(self.ty(node), base, kind, node)
            }
            _ => unreachable!("a projection node"),
        };
        self.push_place(Place::Projection(p));
    }

    /// The subslice range index `at` of integer literals selects from an
    /// array of type `ty` it lies within.
    fn constant_range(&self, ty: TyId, at: NodeId) -> Option<ProjKind> {
        let TyKind::Array { len_lo, len_hi, .. } = self.typed.types.kind(ty) else {
            return None;
        };
        let len = u64::from(len_lo) | u64::from(len_hi) << 32;
        let (prefix, suffix) = self.ast.constant_range(at, len)?;
        Some(ProjKind::Subslice { prefix, suffix })
    }

    /// The bounds of range index `at` written `start..end`, which are used
    /// without building the range.
    fn bounds(&self, at: NodeId) -> Option<(NodeId, NodeId)> {
        match self.ast.node(at).kind {
            Kind::Range {
                inclusive: false,
                start: Some(start),
                end: Some(end),
            } => Some((start, end)),
            _ => None,
        }
    }

    /// The place a field or index expression at `node` selects from:
    /// `base`, of type `ty`, below the references pattern checking's
    /// typing dereferenced automatically; and its type.
    fn autoderef(&mut self, node: NodeId, mut base: Place, mut ty: TyId) -> (Place, TyId) {
        let count = self
            .facts(node)
            .iter()
            .find_map(|&(_, fact)| match fact {
                Fact::AutoDeref(count) => Some(count),
                _ => None,
            })
            .unwrap_or(0);
        for _ in 0..count {
            // alloc's `Box` steps builtin too.
            let referent = match self.typed.types.kind(ty) {
                TyKind::Reference { referent, .. } => referent,
                TyKind::Adt { def, targs, .. } if def == self.k.owned_box_def() => {
                    self.typed.types.list(targs)[0]
                }
                _ => unreachable!("pattern checking typed an automatic dereference of a reference"),
            };
            let p = self.project(ty, base, node);
            base = if p == NONE {
                base
            } else {
                Place::Projection(p)
            };
            ty = referent;
        }
        (base, ty)
    }

    /// The ordinal among its owner's fields of the field type checking
    /// selected at `node`, on a value of type `owner`.
    pub fn field_ordinal(&self, node: NodeId, owner: TyId) -> u32 {
        let field = self.fact(node, |fact| match fact {
            Fact::Field(field) => Some(field),
            _ => None,
        });
        let adts = &self.typed.adts;
        match adts.template_of_ty(&self.typed.types, owner) {
            Some(adt) => {
                let first = adts.adts[adt as usize].first;
                field - adts.variants[first as usize].first
            }
            None => field,
        }
    }

    /// Projection `kind` of an upvar's pending place `base`, if it is
    /// one.
    pub(super) fn pending_projection(&mut self, base: Place, kind: ProjKind) -> Option<Place> {
        let step = match kind {
            ProjKind::Field(f) => Step::Field(f),
            ProjKind::Deref { .. } => Step::Deref,
            _ => return None,
        };
        self.pending_step(base, step)
    }

    /// Records a field or index projection and evaluates it at `source`.
    pub fn push_projection(
        &mut self,
        ty: TyId,
        base: Place,
        kind: ProjKind,
        source: NodeId,
    ) -> u32 {
        if let Some(Place::Projection(p)) = self.pending_projection(base, kind) {
            return p;
        }
        if !self.live() || self.uncaptured_root(base) {
            return NONE;
        }
        let id = self.out.projections.len() as u32 - self.base_projection;
        self.out.projections.push(Projection { ty, base, kind });
        self.emit(StmtKind::Project(id), source);
        // An index checks its bound.
        if kind.operands().next().is_some() {
            self.check_edge(source);
        }
        id
    }

    /// A projection of `base` formed by a later [`StmtKind::Select`], with
    /// no `project` statement of its own.
    pub fn select_projection(&mut self, ty: TyId, base: Place, kind: ProjKind) -> u32 {
        if !self.live() || self.uncaptured_root(base) {
            return NONE;
        }
        let id = self.out.projections.len() as u32 - self.base_projection;
        self.out.projections.push(Projection { ty, base, kind });
        id
    }

    /// The dereference of guard view `view` of type `ty`: the viewed
    /// place, with no `project` statement ([`super::Bodies::is_view_deref`]).
    pub fn view_deref(&mut self, ty: TyId, view: u32) -> u32 {
        if !self.live() {
            return NONE;
        }
        let id = self.out.projections.len() as u32 - self.base_projection;
        let kind = ProjKind::Deref {
            region: 0,
            mutable: false,
        };
        self.out.projections.push(Projection {
            ty,
            base: Place::Local(view),
            kind,
        });
        id
    }

    pub fn read_place_end(&mut self, node: NodeId) {
        let place = self.pop_place();
        let v = self.value(self.ty(node), Rvalue::Read(place), node);
        self.finish(node, v);
    }

    pub fn borrow_end(&mut self, node: NodeId) {
        let place = self.pop_place();
        let v = self.value(self.ty(node), Rvalue::Borrow(place), node);
        self.finish(node, v);
    }

    /// A reborrow of the place expression `node`.
    pub fn reborrow_end(&mut self, node: NodeId) {
        let base = self.pop_place();
        let v = match self.raw_reborrow(node) {
            Some(target) => self.raw_borrow(node, base, target),
            None => self.reborrow(node, base),
        };
        self.push_result(v);
    }

    /// The mutable reference place that raw pointer cast `node` reborrows
    /// (as at a coercion: [`Builder::raw_borrow`] for a `*const`).
    pub fn cast_reborrow_end(&mut self, node: NodeId) {
        let Kind::Cast { value, .. } = self.ast.node(node).kind else {
            unreachable!("a cast reborrow is a cast's");
        };
        let base = self.pop_place();
        let v = match self.typed.types.kind(self.ty(node)) {
            TyKind::Pointer { mutable: false, .. } => self.raw_borrow(value, base, self.ty(node)),
            _ => self.reborrow(value, base),
        };
        self.push_result(v);
    }

    /// The mutable reference held in `base`, the value of `node`, as raw
    /// pointer `target`: its referent borrowed again, mutably for a `*mut`
    /// and shared for a `*const` (rustc's `&raw mut *r` writes, `&raw
    /// const *r` reads: `let s = &*r; let p: *const u8 = r;` keeps `s`).
    /// The region check gives the borrow a fresh region the pointer does
    /// not keep.
    pub fn raw_borrow(&mut self, node: NodeId, base: Place, target: TyId) -> u32 {
        if matches!(
            self.typed.types.kind(target),
            TyKind::Pointer { mutable: false, .. }
        ) {
            let p = self.project(self.ty(node), base, node);
            return self.value(target, Rvalue::Borrow(Place::Projection(p)), node);
        }
        let v = self.reborrow(node, base);
        let kind = crate::types::CastKind::PointerToPointer;
        self.value(target, Rvalue::Cast { kind, value: v }, node)
    }

    /// Reborrows the reference held in `base`, the value of `node`, to
    /// type checking's target: a projection of its referent (through
    /// each of a deref coercion's dereferences), borrowed with type
    /// checking's borrow type and constrained to the target.
    pub fn reborrow(&mut self, node: NodeId, base: Place) -> u32 {
        // (A generated body's own block has its closure's type,
        // coroutine typing.)
        let mut reference = match base {
            Place::Temporary(v) if v != NONE && self.is_own_block(node) => self.value_ty(v),
            _ => self.ty(node),
        };
        // The region check's reborrows keep the node's
        // (region-insensitive) type.
        let facts = self.facts(node);
        let (borrow, derefs) = facts
            .iter()
            .find_map(|&(_, fact)| match fact {
                Fact::Reborrow { borrow, derefs, .. } => Some((borrow, derefs)),
                _ => None,
            })
            .unwrap_or((reference, 1));
        let target = facts
            .iter()
            .find_map(|&(_, fact)| match fact {
                Fact::Adjust {
                    kind: AdjustKind::Reborrow,
                    target,
                } => Some(target),
                _ => None,
            })
            .unwrap_or(reference);
        // An unsizing reborrow constrains the array borrow to the slice
        // reference (LowIR's wide borrow pairs the array's address with
        // its constant length).
        let mut place = base;
        // Overloaded `Deref` steps first.
        if self
            .facts(node)
            .iter()
            .any(|(_, f)| matches!(f, Fact::CoerceStep { .. }))
        {
            (place, reference) = self.coercion_steps(node, place, reference);
        }
        for _ in 0..derefs {
            let p = self.project(reference, place, node);
            place = Place::Projection(p);
            reference = self.stepped_referent(reference);
        }
        let b = self.value(borrow, Rvalue::Borrow(place), node);
        self.value(target, Rvalue::Constrain(b), node)
    }

    /// Whether `ty` is alloc's `Box`, which owns its referent.
    pub(super) fn is_box_ty(&self, ty: TyId) -> bool {
        matches!(self.typed.types.kind(ty), TyKind::Adt { def, .. } if def == self.k.owned_box_def())
    }

    /// The type a builtin receiver or reborrow step from `ty` reaches: a
    /// reference's referent or alloc's `Box`'s pointee.
    fn stepped_referent(&self, ty: TyId) -> TyId {
        match self.typed.types.kind(ty) {
            TyKind::Reference { referent, .. } => referent,
            TyKind::Adt { def, targs, .. } if def == self.k.owned_box_def() => {
                self.typed.types.list(targs)[0]
            }
            _ => ty,
        }
    }

    /// Projects the referent of `reference`, a reference type held in
    /// `base`, and evaluates the projection at `source`.
    pub(super) fn project(&mut self, reference: TyId, base: Place, source: NodeId) -> u32 {
        // An upvar's pending place.
        if let Some(Place::Projection(p)) = self.pending_step(base, Step::Deref) {
            return p;
        }
        if !self.live() || self.uncaptured_root(base) {
            return NONE;
        }
        let (mutable, region, referent) = match self.typed.types.kind(reference) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => (mutable, region, referent),
            // A raw pointer's pointee has no region.
            TyKind::Pointer { mutable, pointee } => {
                (mutable, crate::types::ty::Region::STATIC, pointee)
            }
            // alloc's `Box` owns its pointee: the place is its
            // pointer's referent.
            TyKind::Adt { def, targs, .. } if def == self.k.owned_box_def() => (
                true,
                crate::types::ty::Region::STATIC,
                self.typed.types.list(targs)[0],
            ),
            _ => {
                unreachable!(
                    "type checking reached a dereference of a reference, raw pointer or box"
                )
            }
        };
        let kind = ProjKind::Deref {
            region: region.raw(),
            mutable,
        };
        self.push_projection(referent, base, kind, source)
    }
}

impl Builder<'_> {
    /// The selected callee and receiver adjustment of method call `node`.
    pub fn method_fact(&self, node: NodeId) -> (TyId, u8, u8, bool) {
        self.fact(node, |fact| match fact {
            Fact::Method {
                callee,
                derefs,
                borrow,
                unsize,
            } => Some((callee, derefs, borrow, unsize)),
            _ => None,
        })
    }

    /// A method call: the callee, the adjusted receiver, the arguments,
    /// then the call.
    pub fn method_start(&mut self, node: NodeId, receiver: NodeId, args: crate::syntax::ListId) {
        let (_, mut derefs, borrow, _) = self.method_fact(node);
        derefs += u8::from(self.closure_receiver_reborrow(node, receiver).is_some());
        self.push(Task::Call(node));
        for &raw in self.ast.list(args).iter().rev() {
            self.push(Task::Expr(NodeId::from_index(raw)));
        }
        // A by-value aggregate rvalue receiver is evaluated into a temporary
        // its read moves from (`dot-methods/known-before-call`). An opaque
        // receiver is its hidden type's (`associated-output-inference`). A
        // parameter or projection may be an aggregate in an instance, which
        // copies it as a concrete body does; a scalar instance reads the
        // value itself (`ordering-impls/generic-helpers`).
        let rvalue = self.direct_place(receiver).is_none()
            && matches!(
                self.revealed_kind(self.ty(receiver)),
                TyKind::Adt { .. }
                    | TyKind::Tuple(_)
                    | TyKind::Array { .. }
                    | TyKind::ArrayN { .. }
                    | TyKind::Param { .. }
                    | TyKind::Projection { .. }
            );
        if derefs == 0 && borrow == 0 && !rvalue && !self.stepped(node) {
            self.push(Task::Expr(receiver));
        } else {
            self.push(Task::MethodReceiver(node));
            self.operand_place(receiver);
        }
        self.push(Task::MethodCallee(node));
    }

    /// The kind of `ty` behind its outer opaque applications (their
    /// hidden types under their type arguments).
    fn revealed_kind(&self, ty: TyId) -> TyKind {
        let (types, decls) = (&self.typed.types, &self.typed.opaques.decls);
        let mut ty = ty;
        for _ in 0..crate::types::opaque::REVEAL_DEPTH {
            let TyKind::Opaque { id, targs, .. } = types.kind(ty) else {
                break;
            };
            let hidden = decls[id as usize].hidden;
            // (A trait method's is its impl's.)
            if hidden == NONE || types.is_trait_result(id) {
                break;
            }
            ty = match types.kind(hidden) {
                TyKind::Param { index, .. } => match types.list(targs).get(index as usize) {
                    Some(&t) => t,
                    None => break,
                },
                _ => hidden,
            };
        }
        types.kind(ty)
    }

    /// The callee borrow, dereferences and callee value type of a call
    /// `node` through a callable bound ([`Fact::Callable`]), if it is one.
    pub fn callable_borrow(&self, node: NodeId) -> Option<(u8, u8, TyId)> {
        self.facts(node).iter().find_map(|&(_, fact)| match fact {
            Fact::Callable {
                borrow,
                derefs,
                receiver,
            } => Some((borrow, derefs, receiver)),
            _ => None,
        })
    }

    /// The callee of callable-bound call `node` from its place:
    /// dereferenced, then borrowed (rustc's overloaded call autoref, not
    /// two-phase) or read.
    pub fn callable_receiver(&mut self, node: NodeId) {
        let (borrow, derefs, receiver) = self
            .callable_borrow(node)
            .expect("type checking recorded the callee's borrow");
        let mut place = self.pop_place();
        let Kind::Call { callee, .. } = self.ast.node(node).kind else {
            unreachable!("a call");
        };
        let mut ty = self.ty(callee);
        // An aggregate callee's overloaded `Deref` steps first.
        if self.stepped(node) {
            (place, ty) = self.receiver_steps(node, place, ty);
        }
        for _ in 0..derefs {
            let p = self.project(ty, place, node);
            place = if p == NONE {
                place
            } else {
                Place::Projection(p)
            };
            ty = self.stepped_referent(ty);
        }
        let rvalue = match borrow {
            0 => Rvalue::Read(place),
            _ => Rvalue::Borrow(place),
        };
        let v = self.value(receiver, rvalue, node);
        self.push_result(v);
    }

    /// The callee function item value of method call `node`.
    pub fn method_callee(&mut self, node: NodeId) {
        let (callee, ..) = self.method_fact(node);
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            unreachable!("type checking selected a function item");
        };
        let v = self.value(callee, Rvalue::Function(def), node);
        self.push_result(v);
    }

    /// Whether index `node` is the builtin range index
    /// ([`crate::types::rangeindex`]), whose place is a slice.
    fn ranged(&self, node: NodeId) -> bool {
        if !matches!(self.typed.types.kind(self.ty(node)), TyKind::Slice(_)) {
            return false;
        }
        self.facts(node).iter().any(|&(_, f)| {
            matches!(f, Fact::Method { callee, .. }
                if crate::types::rangeindex::is_builtin(&self.typed.types, callee))
        })
    }

    /// Whether operator expression `node` is a call of its selected
    /// method.
    pub(super) fn overloaded(&self, node: NodeId) -> bool {
        self.facts(node)
            .iter()
            .any(|(_, f)| matches!(f, Fact::Method { .. }))
    }

    /// The result type of call `node`'s typed signature.
    pub(super) fn call_result(&self, node: NodeId) -> TyId {
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        match self.typed.types.kind(signature) {
            TyKind::Function { result, .. } => result,
            _ => unreachable!("a signature"),
        }
    }

    /// An overloaded comparison's right operand borrowed as its method's
    /// second formal (`PartialEq::eq(&left, &right)`), its borrow
    /// recorded at the operand.
    pub fn operand_borrow(&mut self, node: NodeId) {
        let place = self.pop_place();
        let Kind::Binary { right, .. } = self.ast.node(node).kind else {
            unreachable!("a comparison");
        };
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        let formal = match self.typed.types.kind(signature) {
            TyKind::Function { params, .. } => self.typed.types.list(params)[1],
            _ => unreachable!("a signature"),
        };
        let source = self.operand_source(right);
        let v = self.value(formal, Rvalue::Borrow(place), source);
        self.push_result(v);
    }

    /// The node that records the borrow of comparison operand `right`.
    fn operand_source(&self, right: NodeId) -> NodeId {
        let own = self.facts(right).iter().any(|(_, fact)| {
            matches!(
                fact,
                Fact::Method { borrow: 1.., .. }
                    | Fact::Callable { borrow: 1.., .. }
                    | Fact::DerefStep { .. }
            )
        });
        match own {
            true => operand_node(self.ast, right, |node| self.promoted_at(node)),
            false => right,
        }
    }

    /// The first formal of call `node`'s typed signature.
    fn receiver_formal(&self, node: NodeId) -> TyId {
        let signature = self.fact(node, |fact| match fact {
            Fact::Call { signature } => Some(signature),
            _ => None,
        });
        match self.typed.types.kind(signature) {
            TyKind::Function { params, .. } => self.typed.types.list(params)[0],
            _ => unreachable!("a signature"),
        }
    }

    /// The receiver of method call `node` from its place: dereferenced,
    /// then borrowed or read.
    pub fn method_receiver(&mut self, node: NodeId) {
        let (_, mut derefs, mut borrow, _) = self.method_fact(node);
        let mut place = self.pop_place();
        let receiver = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } => receiver,
            // An overloaded compound assignment's left operand, an
            // overloaded index's base, an overloaded dereference's
            // operand or field base.
            Kind::Binary { left, .. } | Kind::Index { value: left, .. } => left,
            Kind::Unary { operand, .. } | Kind::Field { value: operand, .. } => operand,
            _ => unreachable!("a method call"),
        };
        if let Some(reborrow) = self.closure_receiver_reborrow(node, receiver) {
            (derefs, borrow) = (derefs + 1, reborrow);
        }
        let mut ty = self.ty(receiver);
        // Overloaded `Deref` steps first.
        if self.stepped(node) {
            (place, ty) = self.receiver_steps(node, place, ty);
        }
        for _ in 0..derefs {
            let p = self.project(ty, place, node);
            place = if p == NONE {
                place
            } else {
                Place::Projection(p)
            };
            ty = self.stepped_referent(ty);
        }
        let formal = self.receiver_formal(node);
        let v = match borrow {
            0 => self.value(ty, Rvalue::Read(place), node),
            _ => {
                let v = self.value(formal, Rvalue::Borrow(place), node);
                // The loans view constrains the borrow to its formal.
                match self.loans_view() {
                    true => self.value(formal, Rvalue::Constrain(v), node),
                    false => v,
                }
            }
        };
        self.push_result(v);
    }
}
