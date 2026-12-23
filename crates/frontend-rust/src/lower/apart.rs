//! Which objects are copied straight from one place to another.
//!
//! An assignment reads its whole value before it writes any of it, and
//! `copyobj` copies between spans that are the same or have no byte in
//! common (`shared/lowir.md`). So `*right = *left` goes through a slot of
//! its own unless the two places cannot overlap in part: through raw
//! pointers, or references made from them or from one array's elements
//! (`a[0] = *w` for a `w: &[u8; 4]` into `a.as_flattened()`), they may.
//! The two places have one type, so they cannot where
//!
//! - either is a whole variable, temporary, static or `Box` content: that
//!   allocation has no room for another place of the type but itself;
//! - both are selected from one place, a union's fields aside;
//! - one is in a variable no one borrows, and the other behind a pointer;
//! - one is in this body's own storage, or behind another parameter,
//!   and the other behind a reference or pointer the caller passed. Of
//!   two parameters one must be a `&mut`: while the body runs, no other
//!   pointer may reach what that one does.
//!
//! In a whole graph an object of at most 16 bytes is copied anyway, as
//! the one scalar it crosses calls as ([`super::compact`]), loaded before
//! it is stored.

use super::Lower;
use super::direct::Direct;
use super::func::Frame;
use crate::bodies::{Place, ProjKind, Role};
use crate::types::ty::TyKind;

/// What a place is selected from.
struct Origin {
    /// A variable, temporary or static, or the last dereference.
    root: Place,
    /// Whether the place fills its allocation.
    whole: bool,
}

impl Lower<'_> {
    /// Whether `to` and `from`, places of one type, are the same or have
    /// no byte in common.
    pub(super) fn apart(&self, frame: Frame, to: Place, from: Place, plan: &Direct) -> bool {
        let (a, b) = (self.origin(frame, to), self.origin(frame, from));
        if a.whole || b.whole {
            return true;
        }
        match (self.pointer(frame, a.root), self.pointer(frame, b.root)) {
            (None, None) => !self.within(frame, from, |a| a.is_union),
            (None, Some(p)) => self.clear_of(frame, a.root, p, plan),
            (Some(p), None) => self.clear_of(frame, b.root, p, plan),
            (Some(p), Some(q)) if p == q => {
                plan.constant(p) && !self.within(frame, from, |a| a.is_union)
            }
            (Some(p), Some(q)) => {
                self.passed_by_caller(frame, p, plan)
                    && self.passed_by_caller(frame, q, plan)
                    && [p, q].into_iter().any(|p| {
                        let ty = self.place_ty(frame, p);
                        matches!(
                            self.typed.types.kind(ty),
                            TyKind::Reference { mutable: true, .. }
                        )
                    })
            }
        }
    }

    /// Whether no place of `from`'s type overlaps it in part, whatever
    /// pointer it is reached through.
    pub(super) fn alone(&self, frame: Frame, from: Place, plan: &Direct) -> bool {
        let Origin { root, whole } = self.origin(frame, from);
        whole || matches!(root, Place::Local(l) if !plan.borrowed(l))
    }

    fn origin(&self, frame: Frame, place: Place) -> Origin {
        let mut root = place;
        while let Place::Projection(p) = root {
            let proj = self.b.projections[frame.projections + p as usize];
            if let ProjKind::Deref { .. } = proj.kind {
                let base = self.place_ty(frame, proj.base);
                let whole = root == place && self.box_pointee(base).is_some();
                return Origin { root, whole };
            }
            root = proj.base;
        }
        Origin {
            root,
            whole: root == place,
        }
    }

    /// The place of the pointer that root `root` dereferences, if it
    /// does.
    fn pointer(&self, frame: Frame, root: Place) -> Option<Place> {
        match root {
            Place::Projection(p) => Some(self.b.projections[frame.projections + p as usize].base),
            _ => None,
        }
    }

    /// Whether own root `root` is out of reach of the pointer at
    /// `pointer`.
    fn clear_of(&self, frame: Frame, root: Place, pointer: Place, plan: &Direct) -> bool {
        match root {
            Place::Local(l) if !plan.borrowed(l) => true,
            Place::Local(_) | Place::Temporary(_) => self.passed_by_caller(frame, pointer, plan),
            _ => false,
        }
    }

    /// Whether `pointer` is a parameter that holds what the caller passed.
    fn passed_by_caller(&self, frame: Frame, pointer: Place, plan: &Direct) -> bool {
        matches!(pointer, Place::Local(l)
            if matches!(self.b.locals[frame.locals + l as usize].role, Role::Parameter(_))
                && !plan.borrowed(l)
                && plan.stores(l) == 0)
    }
}
