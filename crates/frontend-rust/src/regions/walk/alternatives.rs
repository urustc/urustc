//! Or-pattern bindings in the body walk: one binding shares its local
//! between the alternatives, whose types are equal.
//!
//! A by-value reference is copied into a region of its own in each
//! alternative, at the binding. A by-reference capture after the first
//! alternative's borrows for that one's region. A later alternative's type
//! then equals the first's, so a referent stays invariant; the body is to
//! blame.
//!
//! The reference compiler equates the rest of the types too, and rejects
//! `(a, _) | (_, a)` over `(S<'a>, S<'b>)`, which rustc accepts: rustc
//! relates each alternative's value to the local's type. A binding whose
//! types differ within what it copies takes a fresh copy of the first
//! alternative's type, which each alternative's value outlives.

use std::ops::Range;

use super::{Place, Walk};
use crate::names::FxMap;
use crate::regions::graph::Rg;
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::ty::TyKind;

/// The bindings of an or-pattern being bound.
#[derive(Default)]
pub(super) struct Alternatives {
    /// The or-patterns around the pattern being bound.
    pub(super) depth: u32,
    /// Each binding's type, its first alternative's node, whether the
    /// type is a copy every alternative's value outlives, and whether it
    /// captures by value.
    types: FxMap<u32, (RTy, u32, bool, bool)>,
}

impl Walk<'_, '_> {
    /// Binds or-pattern alternatives `alts`.
    pub(super) fn bind_alternatives(
        &mut self,
        alts: Range<u32>,
        ty: RTy,
        own: RTy,
        place: Place,
        fresh: bool,
    ) {
        let typed: &crate::types::Typed = self.rx.typed;
        self.alternatives.depth += 1;
        for at in alts {
            self.bind_pat(typed.patterns.alts[at as usize], ty, own, place, fresh);
        }
        self.alternatives.depth -= 1;
        if self.alternatives.depth == 0 {
            let mut entries: Vec<(u32, RTy, u32, bool, bool)> = self
                .alternatives
                .types
                .drain()
                .map(|(def, (ty, node, copied, by_val))| (def, ty, node, copied, by_val))
                .collect();
            if fresh {
                entries.sort_unstable_by_key(|&(def, ..)| def);
                for (def, ty, node, copied, by_val) in entries {
                    if by_val && !copied && !self.is_reference(ty) {
                        let local = self.fresh_binding(ty, node);
                        if local != ty {
                            self.locals.insert(def, local);
                        }
                    }
                }
            }
        }
    }

    /// The local of by-value binding `def`, whose value in this
    /// alternative has type `ty`; `node` is the binding and `is_mut`
    /// whether it is declared `mut`.
    pub(super) fn shared_value(&mut self, def: u32, ty: RTy, node: u32, is_mut: bool) -> RTy {
        if !self.is_reference(ty) {
            return self.shared_local_kind(def, ty, node, is_mut);
        }
        let first = self.alternatives.types.get(&def).copied();
        if let Some((first, _, copied, _)) = first
            && (copied || !self.same_referent(first, ty))
        {
            return self.shared_local_kind(def, ty, node, is_mut);
        }
        let own = self.fresh_reference(ty);
        self.rx.relate(ty, own, Variance::Co, node);
        self.shared_local_kind(def, own, node, is_mut)
    }

    /// The local of binding `def`, given a value of type `ty`: the first
    /// alternative's type, equal to `ty` where a copied reference's own
    /// region may differ from its, or the copy of it both outlive.
    pub(super) fn shared_local(&mut self, def: u32, ty: RTy, node: u32) -> RTy {
        self.shared_local_kind(def, ty, node, false)
    }

    fn shared_local_kind(&mut self, def: u32, ty: RTy, node: u32, mut_val: bool) -> RTy {
        let source = self.root.index();
        let Some(&(first, at, copied, _)) = self.alternatives.types.get(&def) else {
            self.alternatives
                .types
                .insert(def, (ty, node, false, mut_val));
            return ty;
        };
        if !copied && (self.same_regions(first, ty) || self.same_referent(first, ty)) {
            self.rx.relate(first, ty, Variance::Inv, source);
            return first;
        }
        let shared = match copied {
            true => first,
            false => {
                let g = &mut self.rx.g;
                let shared = self.rx.rt.freshen(first, &mut || g.var());
                self.rx.relate(first, shared, Variance::Co, source);
                self.alternatives
                    .types
                    .insert(def, (shared, at, true, mut_val));
                shared
            }
        };
        self.rx.relate(ty, shared, Variance::Co, source);
        shared
    }

    /// The first alternative's type and node of by-reference binding `def`, when
    /// this alternative's borrow is of the same referent: of type `ty` in
    /// the matched value, `own` in its place.
    pub(super) fn shared_borrow(
        &mut self,
        def: u32,
        mutable: bool,
        (ty, own): (RTy, RTy),
    ) -> Option<(RTy, u32)> {
        let &(first, at, copied, _) = self.alternatives.types.get(&def)?;
        let TyKind::Reference {
            mutable: m,
            referent,
            ..
        } = self.rx.rt.kind(first)
        else {
            return None;
        };
        let borrowed = match mutable {
            true => own,
            false => ty,
        };
        if copied || m != mutable || !self.same_regions(referent, borrowed) {
            return None;
        }
        self.rx
            .relate(referent, borrowed, Variance::Inv, self.root.index());
        Some((first, at))
    }

    /// Borrows `place` at binding node `node` for the region of `first`,
    /// the first alternative's reference, at its node `at`; this
    /// alternative's own region equals it.
    pub(super) fn shared_region(
        &mut self,
        node: u32,
        (first, at): (RTy, u32),
        place: Place,
    ) -> RTy {
        let own = self.fresh_reference(first);
        self.rx.relate(first, own, Variance::Inv, self.root.index());
        if let TyKind::Reference { region, .. } = self.rx.rt.kind(first)
            && let Some(r) = rty::rg(region)
        {
            let source = NodeId::from_index(node);
            self.constrain_borrow(r, NodeId::from_index(at), place);
            if let Some(n) = self.note(source) {
                n.borrow = r;
                n.set_const_ref(matches!(place, Place::Const | Place::ConstBase));
            }
            self.note_coerced(source, first);
        }
        first
    }

    fn same_referent(&self, a: RTy, b: RTy) -> bool {
        match (self.rx.rt.kind(a), self.rx.rt.kind(b)) {
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. }) => {
                self.same_regions(x, y)
            }
            _ => false,
        }
    }

    /// Whether `a` and `b`, types of one binding, name the same regions
    /// in the listing.
    fn same_regions(&self, a: RTy, b: RTy) -> bool {
        a == b || self.regions_in(a) == self.regions_in(b)
    }

    fn regions_in(&self, ty: RTy) -> Vec<Rg> {
        let mut regions = Vec::new();
        let g = &self.rx.g;
        self.rx.rt.visit(ty, 0, &mut |r, _| {
            regions.extend(rty::rg(r).map(|rg| g.listed(rg)));
        });
        regions
    }
}
