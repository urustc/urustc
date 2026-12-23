//! The types view's listing of the table (PA21, PA28, PA41): the types
//! it hides where they were interned and lists where a later interning
//! meets them, and the types it lists earlier than they were interned.

use super::{Done, Memo, Subst, TyId, TyKind, Types};

/// What one substitution made of each type, some given
/// ([`Types::subst_given`]).
pub struct Given(Memo);

impl Default for Given {
    fn default() -> Self {
        Given(Memo {
            done: Done::default(),
            open: false,
            forward: true,
            flat: true,
        })
    }
}

impl Given {
    /// What type `ty` became.
    pub fn get(&self, ty: TyId) -> Option<TyId> {
        self.0.done.get((ty, 0))
    }

    /// Type `ty` becomes `value`.
    pub fn set(&mut self, ty: TyId, value: TyId) {
        self.0.done.insert((ty, 0), value);
    }
}

impl Types {
    /// Hides type `ty` from the semantic view's listing until an
    /// interning meets it again (a callable bound's signature, which the
    /// reference never interns: PA21 `scoped-lookup`).
    pub fn hide(&mut self, ty: TyId) {
        self.hidden.insert(ty, ());
    }

    /// Hides the types interned at or after extent `at`
    /// ([`Types::hide`]).
    pub fn hide_since(&mut self, at: usize) {
        for ty in at..self.kinds.len() {
            self.hide(ty as TyId);
        }
    }

    /// Where a computation starts whose types the view never lists
    /// ([`Types::unlist`]).
    pub fn listing_mark(&self) -> (usize, usize) {
        (self.kinds.len(), self.reveals.len())
    }

    /// Hides the types interned since `mark` and again those hidden types
    /// met since then.
    pub fn unlist(&mut self, mark: (usize, usize)) {
        self.hide_since(mark.0);
        for (_, ty) in self.reveals.split_off(mark.1) {
            self.hide(ty);
        }
    }

    /// [`Types::unlist`]; returns the types it hides in the order they
    /// were listed, for the caller to list later ([`Types::reveal`]).
    pub fn set_aside(&mut self, mark: (usize, usize)) -> Vec<TyId> {
        let mut made = mark.0 as TyId..self.kinds.len() as TyId;
        let mut order = Vec::new();
        for &(at, ty) in &self.reveals[mark.1..] {
            let before = at.saturating_sub(made.start) as usize;
            order.extend(made.by_ref().take(before));
            order.push(ty);
        }
        order.extend(made);
        self.unlist(mark);
        order
    }

    /// [`Types::unlist`] after the normalization of `application`, but for
    /// the definitions it met that name projections: the reference lists
    /// `<u8 as A>::Out` for `type Value = <T as A>::Out` before what it is.
    pub fn unlist_normalized(&mut self, application: TyId, mark: (usize, usize)) {
        for ty in self.unlist_steps(application, mark) {
            self.reveal_parts(ty);
        }
    }

    /// [`Types::unlist`]; returns those of the types it hides that name
    /// projections, but for `application`.
    pub fn unlist_steps(&mut self, application: TyId, mark: (usize, usize)) -> Vec<TyId> {
        let made = mark.0 as TyId..self.kinds.len() as TyId;
        let met = self.reveals[mark.1..].iter().map(|r| r.1);
        let steps = (made.chain(met))
            .filter(|&ty| ty != application && self.has_projections(ty))
            .collect();
        self.unlist(mark);
        steps
    }

    /// The hidden types listed since `from` of them were, each with the
    /// table's extent then.
    pub fn reveals_since(&self, from: usize) -> &[(u32, TyId)] {
        &self.reveals[from.min(self.reveals.len())..]
    }

    /// Lists type `ty` with its regions erased; an earlier erasure may
    /// have made it unlisted.
    pub fn list_erased(&mut self, ty: TyId) {
        let erased = self.erase_regions(ty);
        self.reveal_parts(erased);
    }

    /// Lists the types of `order` in that order, parts first, though some
    /// were listed since `mark`; those that make up `before` keep their
    /// places.
    pub fn relist(&mut self, mark: (usize, usize), before: &[TyId], order: &[TyId]) {
        let met: crate::names::FxMap<TyId, ()> =
            self.reveals[mark.1..].iter().map(|r| (r.1, ())).collect();
        let mut seen: crate::names::FxMap<TyId, ()> = Default::default();
        let mut moved: crate::names::FxMap<TyId, ()> = Default::default();
        for (kept, types) in [(true, before), (false, order)] {
            let mut stack = types.to_vec();
            while let Some(ty) = stack.pop() {
                let listed = ty as usize >= mark.0 || met.contains_key(&ty);
                if !listed || seen.insert(ty, ()).is_some() {
                    continue;
                }
                if !kept {
                    moved.insert(ty, ());
                    self.hide(ty);
                }
                self.push_parts(ty, &mut stack);
            }
        }
        let mut at = 0;
        self.reveals.retain(|r| {
            at += 1;
            at <= mark.1 || !moved.contains_key(&r.1)
        });
        for &ty in order {
            self.reveal_parts(ty);
        }
    }

    /// Whether type `ty` is hidden ([`Types::hide`]).
    pub fn is_hidden(&self, ty: TyId) -> bool {
        !self.hidden.is_empty() && self.hidden.contains_key(&ty)
    }

    /// Lists the types still hidden, in the order they were interned.
    pub fn reveal_rest(&mut self) {
        let mut rest: Vec<TyId> = self.hidden.keys().copied().collect();
        rest.sort_unstable();
        for ty in rest {
            self.reveal(ty);
        }
    }

    /// Lists hidden type `ty` from here on, as an interning that meets it
    /// does ([`Types::hide`]).
    pub fn reveal(&mut self, ty: TyId) {
        if !self.hidden.is_empty() && self.hidden.remove(&ty).is_some() {
            self.reveals.push((self.kinds.len() as u32, ty));
        }
    }

    /// Lists type `ty`, which inference had interned before, and its parts
    /// if hidden, as its interning would.
    #[inline]
    pub fn meet(&mut self, ty: TyId) {
        if !self.hidden.is_empty() && !self.quiet {
            self.reveal_parts(ty);
        }
    }

    /// Lists the hidden parts of type `ty` and itself from here on, parts
    /// first ([`Types::reveal`]).
    pub fn reveal_parts(&mut self, ty: TyId) {
        let mut found = Vec::new();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if self.is_hidden(t) {
                found.push(t);
                self.push_parts(t, &mut stack);
            }
        }
        found.sort_unstable();
        for t in found {
            self.reveal(t);
        }
    }

    /// Hides type `ty` ([`Types::hide`]) where a substitution leaves it
    /// unchanged too (PA41: a callable object's signature, which the
    /// reference never interns, and which a function's early view
    /// re-interns with the object).
    pub fn seal(&mut self, ty: TyId) {
        self.hidden.insert(ty, ());
        self.sealed.insert(ty, ());
    }

    /// Lists type `ty` and its parts interned at or after extent `at`
    /// (none listed earlier yet) where the table held `at` types, parts
    /// first: the view's order of a type its typing interned later than
    /// the reference does (PA28 [`crate::types::body::Body`]'s eager arguments).
    pub fn list_earlier(&mut self, at: u32, ty: TyId) {
        if ty < at {
            return;
        }
        let mut found = Vec::new();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if t < at || self.listed_earlier.insert(t, ()).is_some() {
                continue;
            }
            found.push(t);
            self.push_parts(t, &mut stack);
        }
        // A part is interned before what holds it.
        found.sort_unstable();
        self.earlier.extend(found.into_iter().map(|t| (at, t)));
    }

    /// [`Types::subst_in_order`] with the types `given` holds replaced by
    /// its values, and what it replaces added to it. The arguments name no
    /// bound region.
    pub fn subst_given(&mut self, ty: TyId, s: Subst<'_>, given: &mut Given) -> TyId {
        self.subst_at(ty, s, 0, &mut given.0)
    }

    /// The types `ty` is made of ([`Types::push_parts`]).
    pub(crate) fn parts_of(&self, ty: TyId) -> Vec<TyId> {
        let mut parts = Vec::new();
        self.push_parts(ty, &mut parts);
        parts
    }

    /// Pushes the types `ty` is made of onto `stack`.
    pub(crate) fn push_parts(&self, ty: TyId, stack: &mut Vec<TyId>) {
        match self.kind(ty) {
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::Param { .. }
            | TyKind::ConstValue { .. }
            | TyKind::ConstParam { .. } => {}
            TyKind::Tuple(items) => stack.extend_from_slice(self.list(items)),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. }
            | TyKind::Reference { referent: elem, .. }
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::ArrayN { elem, len } => stack.extend([elem, len]),
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(self.list(params));
                stack.push(result);
            }
            TyKind::FnItem { sig, targs, .. } => {
                stack.push(sig);
                stack.extend_from_slice(self.list(targs));
            }
            TyKind::Adt { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. }
            | TyKind::Dynamic { targs, .. } => stack.extend_from_slice(self.list(targs)),
        }
    }

    /// The view's listing order of type ids `base` (a permutation of the
    /// table): each hidden type at its first later interning, never when
    /// none met it; each type listed earlier before the type interned at
    /// its extent.
    pub fn listing_order(&self, base: impl Iterator<Item = u32>) -> Vec<u32> {
        let order = self.revealed_order(base);
        if self.earlier.is_empty() {
            return order;
        }
        let len = self.kinds.len();
        let mut index = vec![u32::MAX; len];
        for (at, &ty) in order.iter().enumerate() {
            index[ty as usize] = at as u32;
        }
        let mut moved = vec![false; len];
        // Each moved type's slot: the first listed type at or after its
        // extent.
        let mut slots: Vec<(u32, u32, TyId)> = Vec::with_capacity(self.earlier.len());
        for (k, &(at, ty)) in self.earlier.iter().enumerate() {
            moved[ty as usize] = true;
            let slot = (at as usize..len)
                .map(|t| index[t])
                .find(|&i| i != u32::MAX)
                .unwrap_or(order.len() as u32);
            slots.push((slot, k as u32, ty));
        }
        slots.sort_unstable();
        let mut out = Vec::with_capacity(order.len());
        let mut next = 0;
        for (at, &ty) in order.iter().enumerate() {
            while next < slots.len() && slots[next].0 as usize == at {
                out.push(slots[next].2);
                next += 1;
            }
            if !moved[ty as usize] {
                out.push(ty);
            }
        }
        out.extend(slots[next..].iter().map(|s| s.2));
        out
    }

    /// [`Types::listing_order`] before the earlier listings.
    fn revealed_order(&self, base: impl Iterator<Item = u32>) -> Vec<u32> {
        if self.hidden.is_empty() && self.reveals.is_empty() {
            return base.collect();
        }
        let len = self.kinds.len() as u32;
        let mut out = Vec::with_capacity(self.kinds.len());
        // One reveal per hidden type: each closure's in the semantic view.
        let mut revealed = vec![false; self.kinds.len()];
        for r in &self.reveals {
            revealed[r.1 as usize] = true;
        }
        let mut next = 0;
        for ty in base {
            while next < self.reveals.len() && self.reveals[next].0 <= ty {
                out.push(self.reveals[next].1);
                next += 1;
            }
            if !self.hidden.contains_key(&ty) && !revealed[ty as usize] {
                out.push(ty);
            }
        }
        out.extend(
            self.reveals[next..]
                .iter()
                .filter(|r| r.0 <= len)
                .map(|r| r.1),
        );
        out
    }
}
