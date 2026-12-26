//! Small objects kept in a register, in a whole graph.
//!
//! An object of at most 16 bytes crosses a call as one scalar
//! ([`super::compact`]). A call's result that is only passed on is that
//! scalar all the way: to another call, the caller, or a place it fills.
//! Between the two it may go through retypings, casts of one wide pointer
//! to another, and locals that are stored and read whole once in the same
//! block; none of these has storage then. So may what is read from a
//! place of exactly the scalar's size, which the read loads. A scalar is
//! a snapshot: nothing written in between changes it.
//!
//! The bytes a scalar has over its object mean nothing. They go no
//! further than calls: only an object of the scalar's size is stored from
//! one here.

use super::aggr::{Addr, At, Repr};
use super::direct::{Direct, KEPT, Span};
use super::func::Frame;
use super::{LResult, Lower};
use crate::bodies::{Place, Role, Rvalue};
use crate::lowered::{Inst, Operand, Ty};
use crate::names::NONE;
use crate::types::CastKind;
use crate::types::ty::TyId;

/// Where a held value may come from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum From {
    /// Anywhere.
    Any,
    /// A call, or another place through a local of its own.
    Moved,
    /// Anywhere, through a local of its own.
    Local,
}

impl Lower<'_> {
    /// The scalar an object of type `t` crosses calls as, and whether it
    /// has the object's size.
    fn scalar_of(&self, t: TyId) -> Option<(Ty, bool)> {
        match self.repr(t) {
            Some(Repr::Obj { abi: Some(ty), .. }) => {
                Some((ty, ty.size(self.platform) == self.typed.layouts.get(t).size))
            }
            _ => None,
        }
    }

    /// The value that `v` is an unchanged copy of, made in the same block
    /// only for that, and the local it goes through or [`NONE`].
    fn passes_on(&self, frame: Frame, span: &Span, v: u32, plan: &Direct) -> Option<(u32, u32)> {
        let record = self.b.values[frame.values + v as usize];
        let (next, uses, l) = match record.rvalue {
            Rvalue::Constrain(inner) => (inner, 1, NONE),
            Rvalue::Cast {
                kind: CastKind::PointerToPointer,
                value: inner,
            } if self.is_wide(record.ty)
                && !self.mono.objects.contains_key(&(frame.values as u32 + v)) =>
            {
                (inner, 1, NONE)
            }
            _ => match self.copied_by(frame, v, plan)? {
                (Place::Temporary(t), _) => (t, KEPT, NONE),
                (Place::Local(l), reader) => {
                    let (block, stored) = plan.given[l as usize];
                    let local = self.b.locals[frame.locals + l as usize];
                    // (A parameter is stored before the body, and a merge
                    // or a view otherwise than by a store of its own.)
                    if plan.reader[l as usize] != reader
                        || plan.stores(l) != 1
                        || plan.borrowed(l)
                        || block != span.block
                        || matches!(local.role, Role::View | Role::Merge | Role::Parameter(_))
                        || self.typed.layouts.get(local.ty).needs_drop()
                    {
                        return None;
                    }
                    (stored, 1, l)
                }
                _ => return None,
            },
        };
        let ty = self.b.values[frame.values + next as usize].ty;
        (plan.uses[next as usize] == uses
            && plan.defs[next as usize].0 == span.block
            && self.repr(ty) == self.repr(record.ty))
        .then_some((next, l))
    }

    /// Holds object value `v`, whose only use this is, if it comes `from`
    /// where that may.
    pub(super) fn plan_held(
        &self,
        frame: Frame,
        span: &Span,
        v: u32,
        from: From,
        plan: &mut Direct,
    ) -> bool {
        let ty = self.b.values[frame.values + v as usize].ty;
        if !self.whole_graph()
            || plan.uses[v as usize] != 1
            || plan.defs[v as usize].0 != span.block
        {
            return false;
        }
        let Some((_, exact)) = self.scalar_of(ty) else {
            return false;
        };
        let mut source = v;
        let mut moved = false;
        while let Some((next, l)) = self.passes_on(frame, span, source, plan) {
            moved |= l != NONE;
            source = next;
        }
        let called = matches!(
            self.b.values[frame.values + source as usize].rvalue,
            Rvalue::Call { .. }
        ) && self.built(frame, source).is_none();
        let read = exact && self.copied(frame, source, plan).is_some();
        let wanted = match from {
            From::Any => true,
            From::Moved => moved || called,
            From::Local => moved,
        };
        if !(called || read) || !wanted {
            return false;
        }
        let mut at = v;
        loop {
            let next = self.passes_on(frame, span, at, plan);
            plan.held[at as usize] = true;
            plan.late[at as usize] = false;
            plan.home[at as usize] = NONE;
            plan.vacant[at as usize] = false;
            if at == source {
                return true;
            }
            let (next, l) = next.expect("walked before");
            if l != NONE {
                plan.through[l as usize] = next;
            }
            at = next;
        }
    }

    /// Whether object value `v` has the size of its scalar.
    pub(super) fn exact(&self, frame: Frame, v: u32) -> bool {
        let ty = self.b.values[frame.values + v as usize].ty;
        self.scalar_of(ty).is_some_and(|(_, exact)| exact)
    }

    /// Whether value `v` is an object in a register.
    pub(super) fn holds_value(&self, v: u32) -> bool {
        self.f.direct.on() && self.f.direct.held[v as usize]
    }

    /// The scalar of object value `v` if that is in a register.
    pub(super) fn in_register(&self, v: u32) -> Option<Operand> {
        self.f.vals[v as usize].filter(|_| self.holds_value(v))
    }

    /// Whether local `l` only passes its value on.
    pub(super) fn passes(&self, l: usize) -> bool {
        self.f.direct.on() && self.f.direct.through[l] != NONE
    }

    /// The scalar held value `v` is a read of `place` as, whose value is
    /// of type `t`.
    pub(super) fn read_held(
        &mut self,
        frame: Frame,
        (t, place): (TyId, Place),
        node: u32,
    ) -> LResult<Operand> {
        match place {
            Place::Local(l) if self.passes(l as usize) => {
                let given = self.f.direct.through[l as usize];
                return self.operand(frame, given, node);
            }
            Place::Temporary(t) if let Some(value) = self.in_register(t) => return Ok(value),
            _ => {}
        }
        let at = self.place_at(frame, place, node)?;
        let ptr = self.ptr(frame, at);
        let (ty, _) = self.scalar_of(t).expect("a held value has a scalar");
        Ok(self.load_whole(t, ty, ptr))
    }

    /// The scalar that value `v` of type `from` is, for one of type `to`
    /// that is the same scalar and need not have a slot (a transmute's
    /// result).
    pub(super) fn same_scalar(
        &mut self,
        frame: Frame,
        (from, to): (TyId, TyId),
        v: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        if !self.whole_graph() {
            return Ok(None);
        }
        let result = match self.repr(to) {
            Some(Repr::Scalar(ty)) => ty,
            Some(Repr::Obj { abi: Some(ty), .. }) if self.f.call_held => ty,
            _ => return Ok(None),
        };
        match self.repr(from) {
            Some(Repr::Scalar(ty)) if ty == result => self.operand(frame, v, node).map(Some),
            _ if self.scalar_of(from) == Some((result, true)) => {
                if let Some(value) = self.in_register(v) {
                    return Ok(Some(value));
                }
                let ptr = self.object_address(frame, v, node)?;
                Ok(Some(self.load_whole(from, result, ptr)))
            }
            _ => Ok(None),
        }
    }

    /// The scalar of the object of type `t` a call left in slot `slot`,
    /// for a held result it has no register for.
    pub(super) fn load_held(&mut self, t: TyId, slot: u32) -> Operand {
        let (ty, _) = self.scalar_of(t).expect("a held value has a scalar");
        let ptr = self.slot_addr(slot);
        self.load_whole(t, ty, ptr)
    }

    /// Stores held `value`, an object of type `t`, at `at`.
    pub(super) fn store_held(&mut self, frame: Frame, t: TyId, value: Operand, at: At) {
        let (ty, exact) = self.scalar_of(t).expect("a held value has a scalar");
        match at.addr {
            Addr::Slot(slot) if exact => self.emit(Inst::Store { ty, value, slot }),
            _ => {
                let ptr = self.ptr(frame, at);
                self.store_whole(t, ty, value, ptr);
            }
        }
    }

    /// The address of a slot of its own for held `value`, an object of
    /// type `t`.
    pub(super) fn spill_held(&mut self, t: TyId, value: Operand) -> Operand {
        let Some(Repr::Obj {
            size,
            align,
            abi: Some(ty),
        }) = self.repr(t)
        else {
            unreachable!("a held value has a scalar")
        };
        let slot = self.obj_slot(size, align);
        self.emit(Inst::Store { ty, value, slot });
        self.slot_addr(slot)
    }
}
