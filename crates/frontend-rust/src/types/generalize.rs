//! A `let`'s generalized type (PA20, semantic view): the initializer's
//! type with a fresh inference region for each free region, but an
//! aggregate's region arguments a projection in its fields names
//! ([`Body::generalize`]).
//! The rule comes from reduced probes diffed against the reference
//! compiler (`student.tests/pa20/audit/review96/gen_*`). Moved from
//! [`super::body`].

use super::RegionRecord;
use super::body::Body;
use super::infer::{Children, Shape, T, View};
use super::ty::{Region, TyId, TyKind};
use crate::names::{DefKind, NONE};
use crate::syntax::{BlockFlavor, Kind, NodeId};

impl Body<'_, '_> {
    /// A lazy borrow's mutability and referent, its type uninterned
    /// (moved from [`super::body`]).
    pub(super) fn lazy_referent(&mut self, t: T) -> Option<(bool, T)> {
        if !self.is_lazy(t) {
            return None;
        }
        match self.view(t) {
            View::Reference(mutable, _, x) if !self.has_vars(x) => Some((mutable, x)),
            _ => None,
        }
    }

    /// Referent `x` of a lazy borrow (a lazy local's type itself
    /// uninterned) with a fresh inference region at `node` per
    /// reference, allocated in preorder; types intern bottom-up but an
    /// uninterned outer reference.
    pub(super) fn fresh_open(&mut self, node: NodeId, x: T) -> T {
        if let Some(ty) = x.as_canon() {
            return T::canon(self.fresh_shape(node, ty).unwrap_or(ty));
        }
        match self.view(x) {
            View::Reference(mutable, _, inner) if self.is_lazy(x) => {
                let region = self.fresh_region(node, "inference");
                let inner = self.fresh_open(node, inner);
                match inner.as_canon() {
                    Some(referent) => T::canon(self.cx.out.types.intern(TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    })),
                    None => self.inf.shape(Shape::Reference(mutable, region, inner)),
                }
            }
            _ => match self.resolve(x) {
                Some(ty) => T::canon(self.fresh_shape(node, ty).unwrap_or(ty)),
                None => x,
            },
        }
    }

    /// The semantic view's `let` of a resolved tuple holding references
    /// (only references and tuples): a fresh inference region per
    /// reference in preorder now, the local's type interned as the
    /// writeback walk reaches its pattern (probes
    /// `/tmp/l130/C/probes/ec{2,4}.rs`: `(&'7 u8, &'8 u8)` for `let p =
    /// f::<u8>(&n, &m)` after the use's equality proof, which the body's
    /// end runs).
    pub(super) fn lazy_tuple_let(&mut self, init: NodeId, actual: TyId) -> Option<T> {
        if !self.cx.semantics
            || !matches!(self.cx.out.types.kind(actual), TyKind::Tuple(_))
            || !self.cx.out.types.has_regions(actual)
        {
            return None;
        }
        let mut count = 0usize;
        let mut stack = vec![actual];
        while let Some(ty) = stack.pop() {
            match self.cx.out.types.kind(ty) {
                TyKind::Reference { referent, .. } => {
                    count += 1;
                    stack.push(referent);
                }
                TyKind::Tuple(items) => stack.extend(self.cx.out.types.list(items).iter().copied()),
                TyKind::Opaque { args, .. } if self.lazy_leaf(ty) => {
                    count += self.cx.out.types.list(args).len()
                }
                _ if self.cx.out.types.has_regions(ty) => return None,
                _ => {}
            }
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(init, "inference"))
            .collect();
        let mut next = 0;
        let target = self.lazy_regions(actual, &regions, &mut next);
        self.sem.lazy_lets.push((self.regions.len() as u32, target));
        self.regions.push(RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, init.index()),
            actual,
            expected: NONE,
            kind: "same-shape",
        });
        self.adjust(init, super::AdjustKind::Equality, target);
        Some(target)
    }

    /// The semantic view's `let` of a raw pointer whose pointee holds
    /// references (through pointers and tuples only): a fresh inference
    /// region per reference in preorder now, the local's type interned as
    /// the writeback walk reaches its pattern, the initializer's as it
    /// leaves its node (`student.tests/pa28/l169/g1`: `let p = &raw const
    /// r;` for `r: &'2 mut u32` is `*const &'3 mut u32`, interned before
    /// the raw borrow's `*const &'2 mut u32`; `read(p)` is then over
    /// `&'3 mut u32`).
    pub(super) fn lazy_pointer_let(&mut self, init: NodeId, value: T) -> Option<T> {
        if !self.cx.semantics || !matches!(self.view(value), View::Pointer(..)) {
            return None;
        }
        let mut count = 0usize;
        let mut stack = vec![value];
        while let Some(t) = stack.pop() {
            match self.view(t) {
                View::Reference(_, _, x) => {
                    count += 1;
                    stack.push(x);
                }
                View::Pointer(_, x) => stack.push(x),
                View::Tuple(c) => {
                    for at in 0..self.inf.child_count(c, &self.cx.out.types) {
                        stack.push(self.inf.child(c, &self.cx.out.types, at));
                    }
                }
                _ if self.inf.holds_regions(t, &self.cx.out.types) || self.has_vars(t) => {
                    return None;
                }
                _ => {}
            }
        }
        if count == 0 {
            return None;
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(init, "inference"))
            .collect();
        let mut next = 0;
        let target = self.pointer_regions(value, &regions, &mut next);
        let at = self.regions.len();
        self.lazy_coercion(init, value, NONE, "same-shape");
        self.sem.lazy_lets.push((at as u32, target));
        self.adjust(init, super::AdjustKind::Equality, target);
        Some(target)
    }

    /// Whether `t` is a generalized reference local's type not yet
    /// interned: a check-time coercion reborrows it as a lazy borrow, its
    /// record patched as writeback interns it at its pattern
    /// (`student.tests/pa28/l169/g6`: `f(s)` for `let s = p.r;` keeps
    /// `s`'s `&'4 u32` after a preceding `read`'s item).
    pub(super) fn uninterned_let(&mut self, t: T) -> bool {
        if !self.cx.semantics || self.sem.let_shapes.is_empty() {
            return false;
        }
        let t = self.inf.shallow(t);
        self.sem.let_shapes.contains_key(&t) && self.inf.resolved_ty(t).is_none()
    }

    /// The semantic view's `let` of a reference not yet interned (a
    /// generalized local's part): a fresh inference region now, the
    /// local's type interned at its pattern and the initializer's where
    /// writeback reaches it (`student.tests/pa28/l169/g1`: `let q =
    /// read(p)` for `p: *const &'3 mut u32` interns `&'3 mut u32` with
    /// `p`'s type).
    pub(super) fn uninterned_reference_let(&mut self, init: NodeId, value: T) -> Option<T> {
        if !self.cx.semantics || self.inf.resolved_ty(value).is_some() {
            return None;
        }
        let View::Reference(mutable, _, x) = self.view(value) else {
            return None;
        };
        let referent = self.inf.resolved_ty(x)?;
        let region = self.fresh_region(init, "inference");
        let referent = self.fresh_shape(init, referent).unwrap_or(referent);
        let target = self
            .inf
            .shape(Shape::Reference(mutable, region, T::canon(referent)));
        let at = self.regions.len();
        self.lazy_coercion(init, value, NONE, "same-shape");
        self.sem.lazy_lets.push((at as u32, target));
        self.sem.let_shapes.insert(target, ());
        self.adjust(init, super::AdjustKind::Equality, target);
        Some(target)
    }

    /// `t` (of [`Body::lazy_pointer_let`]) with its references' regions
    /// replaced, in preorder, by `regions[*next..]`, uninterned.
    fn pointer_regions(&mut self, t: T, regions: &[Region], next: &mut usize) -> T {
        match self.view(t) {
            View::Reference(mutable, _, x) => {
                let region = regions[*next];
                *next += 1;
                let inner = self.pointer_regions(x, regions, next);
                self.inf.shape(Shape::Reference(mutable, region, inner))
            }
            View::Pointer(mutable, x) if self.inf.holds_regions(x, &self.cx.out.types) => {
                let inner = self.pointer_regions(x, regions, next);
                self.inf.shape(Shape::Pointer(mutable, inner))
            }
            View::Tuple(c) if self.inf.holds_regions(t, &self.cx.out.types) => {
                let items: Vec<T> = (0..self.inf.child_count(c, &self.cx.out.types))
                    .map(|at| self.inf.child(c, &self.cx.out.types, at))
                    .collect();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|x| self.pointer_regions(x, regions, next))
                    .collect();
                self.deferred_tuple(&items)
            }
            _ => t,
        }
    }

    /// [`Body::lazy_tuple_let`] for a local tuple of local opaque
    /// applications (and tuples of them) not yet interned: a fresh
    /// inference region per lifetime in preorder now, the local's type
    /// interned at its pattern, the record's actual type as the body
    /// ends (`shared-method-input`: `let _ = <u8 as A>::f(&n);` with `T`
    /// inferred from the argument makes `(opaque2<'8, u8>, opaque3<'9,
    /// u8>)` after the borrow's `'7`, interned before the callee's
    /// signature).
    fn lazy_local_tuple_let(&mut self, init: NodeId, from: T) -> Option<T> {
        let mut count = 0usize;
        let mut stack = vec![from];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            match self.view(t) {
                View::Tuple(c) => {
                    for at in 0..self.inf.child_count(c, &self.cx.out.types) {
                        stack.push(self.inf.child(c, &self.cx.out.types, at));
                    }
                }
                View::Rigid if self.local_leaf(t) => {
                    count += self
                        .inf
                        .local_opaque(t)
                        .map_or(0, |o| self.cx.out.types.list(o.1).len())
                }
                _ if self.inf.holds_regions(t, &self.cx.out.types) || self.has_vars(t) => {
                    return None;
                }
                _ => {}
            }
        }
        if count == 0 {
            return None;
        }
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(init, "inference"))
            .collect();
        let mut next = 0;
        let target = self.local_lazy_regions(from, &regions, &mut next);
        let at = self.regions.len();
        self.lazy_coercion(init, from, NONE, "same-shape");
        self.sem.lazy_lets.push((at as u32, target));
        self.adjust(init, super::AdjustKind::Equality, target);
        Some(target)
    }

    /// Whether `t` is a local opaque application [`Body::lazy_leaf`]
    /// would generalize.
    fn local_leaf(&mut self, t: T) -> bool {
        let Some((id, args, targs)) = self.inf.local_opaque(t) else {
            return false;
        };
        let types = &self.cx.out.types;
        !types.is_trait_result(id)
            && types
                .list(args)
                .iter()
                .all(|&raw| Region::from_raw(raw).as_bound().is_none())
            && !targs.iter().any(|&x| {
                self.inf.holds_regions(x, types)
                    || x.as_canon().is_some_and(|c| types.names_lifetime(c))
            })
    }

    /// Local `t` (tuples of local opaque applications) with its
    /// applications' lifetimes `regions[*next..]` in preorder, uninterned.
    fn local_lazy_regions(&mut self, t: T, regions: &[Region], next: &mut usize) -> T {
        let t = self.inf.shallow(t);
        match self.view(t) {
            View::Tuple(c) => {
                let n = self.inf.child_count(c, &self.cx.out.types);
                let mut items = Vec::with_capacity(n);
                for at in 0..n {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    items.push(self.local_lazy_regions(child, regions, next));
                }
                self.deferred_tuple(&items)
            }
            View::Rigid if self.local_leaf(t) => {
                let Some((id, args, targs)) = self.inf.local_opaque(t) else {
                    return t;
                };
                let n = self.cx.out.types.list(args).len();
                let raws: Vec<u32> = regions[*next..*next + n].iter().map(|r| r.raw()).collect();
                *next += n;
                let args = self.cx.out.types.intern_list(&raws);
                let general = self.inf.opaque(id, args, &targs);
                self.sem.deferred.insert(general, ());
                general
            }
            _ => t,
        }
    }

    /// `ty` (references and tuples) with its references' regions
    /// `regions[*next..]` in preorder, uninterned.
    fn lazy_regions(&mut self, ty: TyId, regions: &[Region], next: &mut usize) -> T {
        match self.cx.out.types.kind(ty) {
            TyKind::Reference {
                mutable, referent, ..
            } => {
                let region = regions[*next];
                *next += 1;
                let inner = self.lazy_regions(referent, regions, next);
                self.inf.shape(Shape::Reference(mutable, region, inner))
            }
            TyKind::Tuple(items) if self.cx.out.types.has_regions(ty) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                let items: Vec<T> = items
                    .into_iter()
                    .map(|t| self.lazy_regions(t, regions, next))
                    .collect();
                self.deferred_tuple(&items)
            }
            // Deferred, so a `let` of the local generalizes it again
            // ([`Body::fresh_deferred`]).
            TyKind::Opaque { id, args, targs } if self.lazy_leaf(ty) => {
                let n = self.cx.out.types.list(args).len();
                let raws: Vec<u32> = regions[*next..*next + n].iter().map(|r| r.raw()).collect();
                *next += n;
                let args = self.cx.out.types.intern_list(&raws);
                let targs: Vec<T> = self
                    .cx
                    .out
                    .types
                    .list(targs)
                    .iter()
                    .map(|&t| T::canon(t))
                    .collect();
                let general = self.inf.opaque(id, args, &targs);
                self.sem.deferred.insert(general, ());
                general
            }
            _ => T::canon(ty),
        }
    }

    /// Whether opaque application `ty` generalizes lazily inside a `let`'s
    /// tuple ([`Body::lazy_tuple_let`]): a function's result (a trait's
    /// keeps its regions) whose lifetimes are all free and whose type
    /// arguments name none. Each of its lifetimes takes a fresh region in
    /// preorder, and the walk or a goal interns it as it reaches it
    /// (`return-regions/nested-results`: `p.0.value()` interns `opaque0<'7,
    /// '8>` and its erased form before `opaque1<'9, '10>` and the tuple).
    fn lazy_leaf(&self, ty: TyId) -> bool {
        let types = &self.cx.out.types;
        match types.kind(ty) {
            TyKind::Opaque { id, args, targs } => {
                !types.is_trait_result(id)
                    && types
                        .list(args)
                        .iter()
                        .all(|&raw| Region::from_raw(raw).as_bound().is_none())
                    && !types
                        .list(targs)
                        .iter()
                        .any(|&t| types.has_regions(t) || types.names_lifetime(t))
            }
            _ => false,
        }
    }

    /// A `let`'s generalization of a tuple not yet interned (one holding
    /// a tuple element's deferred generalization, `aggr.rs::
    /// element_general`): like that element's, the local's general type
    /// waits for the writeback walk, which interns it at the pattern; the
    /// same-shape record keeps its typing position
    /// (`loop115/s5`: `let y = t0;` after `let t0 = (x, &0u8);`).
    pub(super) fn deferred_let(&mut self, init: NodeId, value: T) -> Option<T> {
        if !self.cx.semantics || !self.deferred_shape(value) {
            return None;
        }
        let target = self.fresh_deferred(init, value);
        self.deferred_record(init, value, target);
        self.adjust(init, super::AdjustKind::Equality, target);
        Some(target)
    }

    /// The semantic view's join at `node` of shared reference branches
    /// `a` and `b` of one known referent without regions, toward no
    /// expectation: a reference with a fresh inference region at `node`,
    /// uninterned until the walk reaches it, which each branch reaches by
    /// a same-shape coercion at its own node, without a reborrow (probes
    /// `/tmp/l130/A/probes3/i{1,2}.rs`, `review108/join_m01`: `let z = if
    /// c { x } else { &5 };` records the blocks' coercions into `&'2 u8`
    /// and interns `z`'s `&'3 u8` first; an expected reference, `let z:
    /// &u8 = ..`, reborrows each branch as before).
    pub(super) fn deferred_join(
        &mut self,
        node: NodeId,
        (a, ta): (NodeId, T),
        (b, tb): (NodeId, T),
    ) -> Option<T> {
        if !self.cx.semantics {
            return None;
        }
        let (View::Reference(false, _, x), View::Reference(false, _, y)) =
            (self.view(ta), self.view(tb))
        else {
            return None;
        };
        let referent = self.inf.shallow(x).as_canon()?;
        if self.inf.shallow(y).as_canon() != Some(referent)
            || self.cx.out.types.has_regions(referent)
        {
            return None;
        }
        let region = self.fresh_region(node, "inference");
        let joined = self
            .inf
            .shape(Shape::Reference(false, region, T::canon(referent)));
        // Its node's type interns after the branches' borrows (`i2`: `&5`'s
        // `&'1 u8` before the join's `&'2 u8`).
        self.sem.deferred_joins.insert(joined, ());
        self.deferred_record(a, ta, joined);
        self.deferred_record(b, tb, joined);
        Some(joined)
    }

    /// The semantic view's coercion at `node` of deferred join `from`
    /// into a known reference `to` of its shape (a result a recursive
    /// branch decided during the join, [`Body::defining_branch`]): a
    /// same-shape coercion, its actual type interned as the body ends,
    /// without a reborrow (`/tmp/l131/D/probes/r0.rs`: the body block's
    /// `&'4 u8` as the hidden `&'a u8`).
    pub(super) fn join_into_known(&mut self, node: NodeId, from: T, to: T) -> super::TResult<bool> {
        if self.sem.deferred_joins.is_empty()
            || !self
                .sem
                .deferred_joins
                .contains_key(&self.inf.shallow(from))
        {
            return Ok(false);
        }
        let Some(expected) = self.resolve(to) else {
            return Ok(false);
        };
        let (
            View::Reference(false, _, x),
            TyKind::Reference {
                mutable: false,
                referent,
                ..
            },
        ) = (self.view(from), self.cx.out.types.kind(expected))
        else {
            return Ok(false);
        };
        let x = self.inf.shallow(x);
        if !self.same_shape(x, T::canon(referent)) {
            return Ok(false);
        }
        self.unify(node, from, to)?;
        self.lazy_coercion(node, from, expected, "same-shape");
        Ok(true)
    }

    /// Records at `node` the same-shape coercion of `from` into deferred
    /// general type `general`, whose types the writeback walk interns:
    /// `from`'s as it leaves `node` (unless known), `general` as it reaches
    /// the type holding it, both patched into the record then. A lazily
    /// borrowed local's own `let` records first (`loop115/s2`).
    pub(super) fn deferred_record(&mut self, node: NodeId, from: T, general: T) {
        self.sem.deferred.insert(general, ());
        if let Some(at) = self.sem.let_borrows.remove(&self.inf.shallow(from)) {
            self.flush_borrow(at as usize);
        }
        let at = self.regions.len();
        match from.as_canon() {
            Some(actual) => self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected: NONE,
                kind: "same-shape",
            }),
            None => self.lazy_coercion(node, from, NONE, "same-shape"),
        }
        self.sem.lazy_lets.push((at as u32, general));
    }

    /// Whether value `init` builds its tuple, array or struct itself,
    /// through parentheses and block tails: its elements generalized
    /// where they meet the aggregate, so a fresh local or variable keeps
    /// the built type (the reference: `let y = (x, 0u8);`, `let y = [x];`,
    /// `let y = {(x, 0u8)};`, `let y = S { a: x };`, `id(S { a: x })` make
    /// no region there, `let z = y;` and `let q = Q(x);` do, `loop115/t*`).
    /// Outside the semantic view a tuple's elements freshen as a `let`'s
    /// initializer would and a struct's region arguments are PA15's, so
    /// neither freshens again (`elems` in `student.tests/tools/
    /// pa16probes.py`: `let x = (&1u32, 2u32);` constrains `&1u32`, as
    /// PA16's loan view shows); an array still does.
    pub(super) fn built_aggregate(&self, mut init: NodeId) -> bool {
        loop {
            match self.ast.node(init).kind {
                Kind::Group(inner) => init = inner,
                Kind::Block {
                    flavor: BlockFlavor::Plain | BlockFlavor::Unsafe,
                    tail: Some(tail),
                    ..
                } => init = tail,
                Kind::Tuple(items) => return !self.ast.list(items).is_empty(),
                Kind::Struct { .. } => return true,
                Kind::Array(_) | Kind::Repeat { .. } => return self.cx.semantics,
                _ => return false,
            }
        }
    }

    /// Whether a `let`'s initializer of type `t` is a struct expression
    /// of an aggregate without type or const parameters, through
    /// parentheses and block tails: a known type in the semantic view,
    /// whose regions the local generalizes (`let a = R { c: x };`, not
    /// `let a = Q { c: x };` for `Q<'a, T>`; `listing-rows/literal.txt`).
    pub(super) fn known_literal(&mut self, mut init: NodeId, t: T) -> bool {
        let View::Adt(def, _) = self.view(t) else {
            return false;
        };
        if !self.cx.semantics || !self.cx.params_of(def).is_empty() {
            return false;
        }
        loop {
            match self.ast.node(init).kind {
                Kind::Group(inner) => init = inner,
                Kind::Block {
                    flavor: BlockFlavor::Plain | BlockFlavor::Unsafe,
                    tail: Some(tail),
                    ..
                } => init = tail,
                Kind::Struct { .. } => return true,
                _ => return false,
            }
        }
    }

    /// Whether `t` is a tuple or reference not yet interned that holds a
    /// deferred general type (its tuples are new, its references deferred).
    /// A local tuple for another reason (an annotation's `_`, `let p:
    /// P<'b, _, U> = (W(0), x); let _ = p;`) is not one: its `let`
    /// generalizes at typing (`audit/review117/hole_*`).
    pub(super) fn deferred_shape(&mut self, t: T) -> bool {
        let t = self.inf.shallow(t);
        match self.view(t) {
            View::Tuple(Children::Local(..)) => self.sem.deferred_tuples.contains_key(&t),
            View::Reference(..) => self.sem.deferred.contains_key(&t),
            _ => false,
        }
    }

    /// The local tuple of `items`, recorded in
    /// [`Pending::deferred_tuples`](super::semantic::Pending) when an item
    /// is a deferred general type or such a tuple (one check per tuple
    /// built: a walk per `let` of a wide tuple was quadratic).
    pub(super) fn deferred_tuple(&mut self, items: &[T]) -> T {
        let tuple = self.inf.tuple(items);
        if !self.sem.deferred.is_empty() {
            let held = items.iter().any(|&t| {
                let t = self.inf.shallow(t);
                self.sem.deferred.contains_key(&t) || self.sem.deferred_tuples.contains_key(&t)
            });
            if held {
                self.sem.deferred_tuples.insert(tuple, ());
            }
        }
        tuple
    }

    /// `t` with a fresh inference region at `node` per reference,
    /// allocated in preorder; its tuples and references stay uninterned,
    /// other known parts intern as [`Body::fresh_shape`]'s.
    pub(super) fn fresh_deferred(&mut self, node: NodeId, t: T) -> T {
        match self.view(t) {
            View::Tuple(c) => {
                let n = self.inf.child_count(c, &self.cx.out.types);
                let mut items = Vec::with_capacity(n);
                for at in 0..n {
                    let child = self.inf.child(c, &self.cx.out.types, at);
                    items.push(self.fresh_deferred(node, child));
                }
                self.deferred_tuple(&items)
            }
            View::Reference(mutable, _, inner) => {
                let region = self.fresh_region(node, "inference");
                let inner = self.fresh_deferred(node, inner);
                let general = self.inf.shape(Shape::Reference(mutable, region, inner));
                self.sem.deferred.insert(general, ());
                general
            }
            // A deferred local aggregate stays uninterned too.
            View::Adt(..) if self.sem.deferred.contains_key(&self.inf.shallow(t)) => {
                match self.general_local(node, t) {
                    Some(general) => {
                        self.sem.deferred.insert(general, ());
                        general
                    }
                    None => t,
                }
            }
            // A deferred opaque application takes fresh regions, uninterned
            // (`let q = p;` for `p: (opaque0<'4>, opaque1<'5>)` is
            // `(opaque0<'6>, opaque1<'7>)`, interned at the walk).
            _ if self.sem.deferred.contains_key(&self.inf.shallow(t))
                && self.inf.local_opaque(t).is_some() =>
            {
                let Some((id, args, targs)) = self.inf.local_opaque(t) else {
                    return t;
                };
                let general = self.general_opaque(node, id, args, &targs, 0);
                self.sem.deferred.insert(general, ());
                general
            }
            _ => match self.resolve(t) {
                Some(ty) => T::canon(self.fresh_shape(node, ty).unwrap_or(ty)),
                None => t,
            },
        }
    }

    /// The type the semantic view freshens as the `Self` of trait pick
    /// `method` at call `node`, and the receiver it does so at: the
    /// receiver step `step`'s (borrowed when `borrow` is set) when another
    /// input of the member or its result names a parameter, which then
    /// meets the fresh type ([`Body::freshened_self`]). `&mut self` keeps
    /// its type, as does a `Self` that is a reference or an opaque type
    /// (`selection/tuple-receiver/semantics`).
    pub(super) fn freshens_self(
        &mut self,
        node: NodeId,
        method: u32,
        (step, borrow): (T, u8),
    ) -> Option<(NodeId, T)> {
        let Kind::MethodCall(call) = self.ast.node(node).kind else {
            return None;
        };
        if !self.cx.semantics {
            return None;
        }
        let types = &self.cx.out.types;
        let sig = super::elab::signature_of(types, self.cx.out.def_ty[method as usize]);
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return None;
        };
        let (receiver, others) = types.list(params).split_first()?;
        let direct = match types.kind(*receiver) {
            TyKind::Reference { mutable: true, .. } => return None,
            TyKind::Reference { .. } => false,
            _ => true,
        };
        let decides = |&t: &TyId| types.has_params(t) && !types.has_trait_results(t);
        if !decides(&result) && !others.iter().any(decides) {
            return None;
        }
        let own = match (direct || borrow > 0, self.view(step)) {
            (false, View::Reference(_, _, inner)) => self.inf.shallow(inner),
            _ if direct && borrow > 0 => return None,
            _ => self.inf.shallow(step),
        };
        let types = &self.cx.out.types;
        let known = own.as_canon().map(|t| types.kind(t));
        let mut regions = Vec::new();
        if (self.inf.regions_in(own, types, &mut regions) && regions.is_empty())
            || matches!(known, Some(TyKind::Opaque { .. }))
            || matches!(self.view(own), View::Reference(..))
            || self.inf.local_opaque(own).is_some()
        {
            return None;
        }
        self.sem.picked = node.index() + 1;
        Some((self.ast.method(call).receiver, own))
    }

    /// `own` with a fresh region at receiver `at` for each of its own
    /// ([`Body::freshens_self`]): `annotation` ones when it is known,
    /// `inference` ones when it is still inferred.
    pub(super) fn freshened_self(&mut self, at: NodeId, own: T) -> T {
        let first = self.region_count();
        match self.has_vars(own) {
            true => self.fresh_deferred(at, own),
            false => {
                let general = match self.complete(own) {
                    Some(ty) => T::canon(self.generalize(at, ty, 0)),
                    None => own,
                };
                self.annotated_from(first);
                general
            }
        }
    }

    /// `ty` (inside `depth` function binders) with a fresh inference
    /// region at `node` for each region its binders do not bind,
    /// allocated in preorder; types intern bottom-up. An aggregate's
    /// region arguments whose parameters a projection in its fields names
    /// are kept ([`Body::projected_region_params`]). The reference
    /// freshens every other region, under `&mut`, in invariant aggregate
    /// parameters (`M<'b>(&'b mut &'b u8)`, `C<'b>(fn(&'b u8) -> &'b
    /// u8)`) and in type arguments (`P<&'a u8>`) alike: the fifth audit's
    /// probes, `student.tests/pa20/audit/review96/gen_*`, where rustc's
    /// generalizer would keep invariant regions.
    pub(super) fn generalize(&mut self, node: NodeId, ty: TyId, depth: u32) -> TyId {
        if !self.cx.out.types.has_regions(ty) && !self.cx.out.types.names_lifetime(ty) {
            return ty;
        }
        let free = |r: Region| r.as_bound().is_none_or(|(d, _)| d >= depth);
        match self.cx.out.types.kind(ty) {
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let region = match free(region) {
                    true => self.fresh_region(node, "inference"),
                    false => region,
                };
                let referent = self.generalize(node, referent, depth);
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            TyKind::Adt { def, args, targs } => {
                let (args, items) = self.general_arguments(node, def, args, targs, depth);
                let types = &mut self.cx.out.types;
                let targs = types.intern_list(&items);
                types.intern(TyKind::Adt { def, args, targs })
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.generalize(node, t, depth))
                    .collect();
                self.cx.out.types.tuple(&items)
            }
            TyKind::Slice(elem) => {
                let elem = self.generalize(node, elem, depth);
                self.cx.out.types.intern(TyKind::Slice(elem))
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.generalize(node, elem, depth);
                self.cx.out.types.intern(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                })
            }
            TyKind::Function {
                binders,
                params,
                result,
                is_unsafe,
                c_abi,
            } => {
                let items: Vec<TyId> = self.cx.out.types.list(params).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.generalize(node, t, depth + 1))
                    .collect();
                let result = self.generalize(node, result, depth + 1);
                self.cx
                    .out
                    .types
                    .function_abi(binders as u32, &items, result, is_unsafe, c_abi)
            }
            // An opaque application's lifetimes are fresh too (PA21
            // reference probes: `let y = f(&x);` for `fn f(x: &u8) ->
            // impl V` is `opaque<'4>`).
            TyKind::Opaque { id, args, targs }
                if self.cx.semantics && !self.cx.out.types.is_trait_result(id) =>
            {
                let raws: Vec<u32> = self.cx.out.types.list(args).to_vec();
                let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
                let mut regions = Vec::with_capacity(raws.len());
                for raw in raws {
                    let r = Region::from_raw(raw);
                    regions.push(match free(r) {
                        true => self.fresh_region(node, "inference").raw(),
                        false => raw,
                    });
                }
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.generalize(node, t, depth))
                    .collect();
                let types = &mut self.cx.out.types;
                let (args, targs) = (types.intern_list(&regions), types.intern_list(&items));
                types.intern(TyKind::Opaque { id, args, targs })
            }
            // A rigid projection's lifetimes are invariant: the function's
            // own take their universal aliases (`member-second-lifetime`:
            // `x: T::Out` as `keep::<'b, _>`'s input).
            TyKind::Projection { .. }
                if depth == 0 && self.cx.semantics && self.cx.out.types.has_params(ty) =>
            {
                self.ensure_aliases(node);
                if self.aliases.is_empty() {
                    return ty;
                }
                let aliases = std::mem::take(&mut self.aliases);
                let general = self.cx.out.types.substitute(ty, &aliases);
                self.aliases = aliases;
                general
            }
            _ => ty,
        }
    }

    /// The semantic view's copy of aggregate expression `node`'s type `t`
    /// once an element met an expected type still open below its top
    /// ([`Pending::open_element`](super::semantic::Pending)): `t` with a
    /// fresh inference region at `node` per region, in preorder, left
    /// uninterned until the writeback walk reaches `node` (before `t`'s
    /// own type there). A `t` its pending projections leave open waits for
    /// its coercion, which makes and interns the copy once they normalized,
    /// before `t` ([`Body::delayed_copy`]). The reference (export
    /// `8f8cf4e9`, `student.tests/pa20/repair-probes/aggrcopy.txt`): `let
    /// _: (fn(_), u8) = (g, 1)` for `g: fn(&'a u8)` interns `(fn(&'1 u8),
    /// u8)` after the tuple's `(fn(&'a u8), u8)`; `let _: P<_> =
    /// (take::<&'a u8>, x)` for `P<T> = (fn(<T as A>::Out), T)` interns
    /// `(fn(&'3 u8), &'4 u8)` before the normalized `(fn(&'2 u8), &'2 u8)`
    /// (`captured-input-established-by-callable`); an element meeting a
    /// bare hole (`(_,)`) or its own expectation (`((_,),)` for `((x,),)`)
    /// makes none.
    pub(super) fn aggregate_copy(&mut self, node: NodeId, t: T) {
        // A probe's shapes roll back.
        if self.inf.probing() {
            return;
        }
        let t = self.inf.shallow(t);
        if self.has_vars(t) {
            self.sem.aggregate_copies.insert(t, node);
        } else if let Some(copy) = self.make_copy(node, t) {
            self.sem.pattern_opens.push((node.index(), copy));
        }
    }

    /// [`Body::aggregate_copy`]'s copy of resolved `t` at `node`, when it
    /// holds regions.
    fn make_copy(&mut self, node: NodeId, t: T) -> Option<T> {
        if !self.inf.holds_regions(t, &self.cx.out.types) {
            return None;
        }
        Some(self.lazy_general(node, t, 0))
    }

    /// The copy of aggregate type `from` its pending projections delayed
    /// ([`Body::aggregate_copy`]), made and interned as a coercion of
    /// `from` meets it with them normalized; none while `from` is open.
    pub(super) fn delayed_copy(&mut self, from: T) {
        let from = self.inf.shallow(from);
        let Some(node) = self.sem.aggregate_copies.remove(&from) else {
            return;
        };
        if self.has_vars(from) || self.inf.probing() {
            return;
        }
        if let Some(copy) = self.make_copy(node, from) {
            let _ = self.resolve(copy);
        }
    }

    /// Resolved `t` (inside `depth` function binders) with a fresh
    /// inference region at `node` for each region its binders do not
    /// bind, allocated in preorder, its references, tuples, arrays and
    /// function pointers uninterned; other parts generalize as
    /// [`Body::generalize`]'s, interned.
    fn lazy_general(&mut self, node: NodeId, t: T, depth: u32) -> T {
        let t = self.inf.shallow(t);
        if let Some(ty) = t.as_canon()
            && !self.cx.out.types.has_regions(ty)
            && !self.cx.out.types.names_lifetime(ty)
        {
            return t;
        }
        let fresh = |this: &mut Self, r: Region| match r.as_bound().is_none_or(|(d, _)| d >= depth)
        {
            true => this.fresh_region(node, "inference"),
            false => r,
        };
        match self.view(t) {
            View::Reference(mutable, region, x) => {
                let region = fresh(self, region);
                let x = self.lazy_general(node, x, depth);
                self.inf.shape(Shape::Reference(mutable, region, x))
            }
            View::Tuple(c) => {
                let items = self.lazy_children(node, c, depth);
                self.inf.tuple(&items)
            }
            View::Array(elem, len) => {
                let elem = self.lazy_general(node, elem, depth);
                self.inf.shape(Shape::Array(elem, len))
            }
            View::Function {
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let binders = self.inf.binders(t, &self.cx.out.types);
                let params = self.lazy_children(node, params, depth + 1);
                let result = self.lazy_general(node, result, depth + 1);
                self.inf
                    .function_abi(binders, &params, result, is_unsafe, c_abi)
            }
            _ => match self.resolve(t) {
                Some(ty) => T::canon(self.generalize(node, ty, depth)),
                None => t,
            },
        }
    }

    /// [`Body::lazy_general`] of each of children `c`.
    fn lazy_children(&mut self, node: NodeId, c: Children, depth: u32) -> Vec<T> {
        let n = self.inf.child_count(c, &self.cx.out.types);
        let items: Vec<T> = (0..n)
            .map(|at| self.inf.child(c, &self.cx.out.types, at))
            .collect();
        items
            .into_iter()
            .map(|x| self.lazy_general(node, x, depth))
            .collect()
    }

    /// The semantic view's generalization at `node` of lazy borrow `from`
    /// whose referent is still a numeric variable: `&'r ?int` with a fresh
    /// inference region `'r`, uninterned, its same-shape record patched
    /// as the body ends; the writeback walk interns it with the type
    /// holding it (PA21 `guarantees/type-capture`: `f(&a)` for `let a =
    /// 1;` and `fn f<T>(_: T)` interns `&'2 i32` with `f::<&'2 i32>`,
    /// before the borrow's `&'1 i32`; `/tmp/l134/F5/tc4.rs`).
    pub(super) fn lazy_numeric(&mut self, node: NodeId, from: T) -> Option<T> {
        if !self.is_lazy(from) {
            return None;
        }
        let View::Reference(mutable, _, x) = self.view(from) else {
            return None;
        };
        let View::Var(var) = self.view(x) else {
            return None;
        };
        if !matches!(
            self.inf.var_kind(var),
            super::infer::VarKind::Int | super::infer::VarKind::Float
        ) {
            return None;
        }
        let region = self.fresh_region(node, "inference");
        let general = self.inf.shape(Shape::Reference(mutable, region, x));
        let at = self.regions.len();
        self.lazy_coercion(node, from, NONE, "same-shape");
        self.sem.lazy_lets.push((at as u32, general));
        self.adjust(node, super::AdjustKind::Equality, general);
        Some(general)
    }

    /// The semantic view's generalization at `node` of opaque application
    /// `actual`: fresh inference regions for its lifetimes and its type
    /// arguments generalized, left uninterned ([`Shape::Opaque`]): the
    /// reference interns it as the writeback walk or a goal reaches it,
    /// after earlier borrows (PA21 `guarantees/static-scalar`: `take(x)`
    /// for `x: opaque<'4>` interns `opaque<'5>` after `&a`'s types;
    /// `let y = x;` the same). Its same-shape record keeps its typing
    /// position, its expected type patched.
    pub(super) fn lazy_opaque(&mut self, node: NodeId, from: T) -> Option<T> {
        if !self.cx.semantics {
            return None;
        }
        let (id, args, targs) = match from.as_canon().map(|c| self.cx.out.types.kind(c)) {
            Some(TyKind::Opaque { id, args, targs }) => (
                id,
                args,
                self.cx
                    .out
                    .types
                    .list(targs)
                    .iter()
                    .map(|&t| T::canon(t))
                    .collect(),
            ),
            // A `let`'s tuple of opaque applications stays uninterned too.
            Some(TyKind::Tuple(_))
                if self.sem.let_coercion && self.cx.out.types.has_opaques(from.as_canon()?) =>
            {
                return self.lazy_tuple_let(node, from.as_canon()?);
            }
            Some(_) => return None,
            None if self.sem.let_coercion
                && matches!(self.view(from), View::Tuple(Children::Local(..))) =>
            {
                return self.lazy_local_tuple_let(node, from);
            }
            None => self.inf.local_opaque(from)?,
        };
        // A trait's result keeps its regions (reference probes: `let _ =
        // S.make();` for `fn make(&self) -> impl Value` makes no region).
        if self.cx.out.types.is_trait_result(id) {
            return None;
        }
        if args == super::ty::List::EMPTY
            && !targs
                .iter()
                .any(|&t| self.inf.holds_regions(t, &self.cx.out.types))
        {
            return None;
        }
        let general = self.general_opaque(node, id, args, &targs, 0);
        let at = self.regions.len();
        match from.as_canon() {
            Some(actual) => self.regions.push(RegionRecord::Coercion {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                actual,
                expected: NONE,
                kind: "same-shape",
            }),
            None => self.lazy_coercion(node, from, NONE, "same-shape"),
        }
        self.sem.lazy_lets.push((at as u32, general));
        self.adjust(node, super::AdjustKind::Equality, general);
        Some(general)
    }

    /// `t`, interned first if it is a generalized opaque application
    /// ([`Body::lazy_opaque`]): a method probe or goal selection over it
    /// interns it (`return-regions/input-item`: `f.get()` for `f:
    /// opaque<'4>`).
    pub(super) fn interned_opaque(&mut self, t: T) -> T {
        let t = self.inf.shallow(t);
        if !self.inf.is_local_opaque(t) {
            return t;
        }
        match self.resolve(t) {
            Some(c) => T::canon(c),
            None => t,
        }
    }

    /// Opaque application `id<args, targs>` (inside `depth` function
    /// binders) with a fresh inference region at `node` for each region
    /// its binders do not bind, then its type arguments generalized,
    /// uninterned.
    fn general_opaque(
        &mut self,
        node: NodeId,
        id: u32,
        args: super::ty::List,
        targs: &[T],
        depth: u32,
    ) -> T {
        let raws: Vec<u32> = self.cx.out.types.list(args).to_vec();
        let mut regions = Vec::with_capacity(raws.len());
        for raw in raws {
            let free = Region::from_raw(raw)
                .as_bound()
                .is_none_or(|(d, _)| d >= depth);
            regions.push(match free {
                true => self.fresh_region(node, "inference").raw(),
                false => raw,
            });
        }
        // A local type argument (`&'2 ?int`, `guarantees/type-capture`)
        // generalizes uninterned.
        let items: Vec<T> = targs
            .iter()
            .map(|&t| match t.as_canon() {
                Some(c) => T::canon(self.generalize(node, c, depth)),
                None => self.fresh_deferred(node, t),
            })
            .collect();
        let args = self.cx.out.types.intern_list(&regions);
        self.inf.opaque(id, args, &items)
    }

    /// The semantic view's generalization of a function item `actual`
    /// proves each distinct rigid projection among its type arguments
    /// that its signature does not name (one it names generalizes there,
    /// under the signature's binder, first): PA20 loop 120, `loop120/tf_c1`:
    /// `let _f = id::<T::Out>;` for `fn id<X: ?Sized>()` proves `'2 =
    /// '2`; `fn id<X>(_: X)` (`tf_d4`) and `fn id<X: ?Sized>(_: &X)`
    /// (`tf_d10`) prove none.
    pub(super) fn item_argument_proofs(&mut self, actual: T) {
        if !self.cx.semantics {
            return;
        }
        let actual = self.inf.shallow(actual);
        let View::FnItem(_, sig, c) = self.inf.view(actual, &self.cx.out.types) else {
            return;
        };
        let Some(sig) = self.inf.shallow(sig).as_canon() else {
            return;
        };
        let mut items: Vec<TyId> = Vec::new();
        for at in 0..self.inf.child_count(c, &self.cx.out.types) {
            let t = self.inf.child(c, &self.cx.out.types, at);
            if let Some(t) = self.inf.shallow(t).as_canon() {
                items.push(t);
            }
        }
        for (k, &t) in items.iter().enumerate() {
            let types = &self.cx.out.types;
            if matches!(types.kind(t), TyKind::Projection { .. })
                && types.has_params(t)
                && !items[..k].contains(&t)
                && !occurs(types, sig, t)
            {
                self.projection_rows(t);
            }
        }
    }

    /// Aggregate `def`'s region arguments `args` with a fresh inference
    /// region at `node` for each its parameters do not keep
    /// ([`Body::projected_region_params`]) and `depth` binders do not
    /// bind, then its type arguments `targs` generalized, in preorder.
    fn general_arguments(
        &mut self,
        node: NodeId,
        def: u32,
        args: super::ty::List,
        targs: super::ty::List,
        depth: u32,
    ) -> (super::ty::List, Vec<TyId>) {
        let raws: Vec<u32> = self.cx.out.types.list(args).to_vec();
        let kept = match raws.is_empty() {
            true => Vec::new(),
            false => self.projected_region_params(def),
        };
        let mut fresh: Vec<u32> = Vec::with_capacity(raws.len());
        for (i, raw) in raws.into_iter().enumerate() {
            let keep = kept.get(i).copied().unwrap_or(false);
            let free = Region::from_raw(raw)
                .as_bound()
                .is_none_or(|(d, _)| d >= depth);
            fresh.push(match !keep && free {
                true => self.fresh_region(node, "inference").raw(),
                false => raw,
            });
        }
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| self.generalize(node, t, depth))
            .collect();
        (self.cx.out.types.intern_list(&fresh), items)
    }

    /// [`Body::general_arguments`] for an aggregate left uninterned: its
    /// opaque type arguments stay uninterned too ([`Body::general_opaque`];
    /// the reference interns `W<opaque<'5>>`'s `opaque<'5>` with it at
    /// writeback, `dropck/guarantees/custom-wrapper-drop`). `None` when
    /// nothing generalizes.
    pub(super) fn general_local_arguments(
        &mut self,
        node: NodeId,
        def: u32,
        args: super::ty::List,
        targs: super::ty::List,
    ) -> Option<(super::ty::List, Vec<T>)> {
        let (general, _) = self.general_arguments(node, def, args, super::ty::List::EMPTY, 0);
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let mut out = Vec::with_capacity(items.len());
        let mut changed = general != args;
        for t in items {
            let general = match self.cx.out.types.kind(t) {
                TyKind::Opaque { id, args, targs }
                    if args != super::ty::List::EMPTY || self.cx.out.types.has_regions(t) =>
                {
                    let targs: Vec<T> = self
                        .cx
                        .out
                        .types
                        .list(targs)
                        .iter()
                        .map(|&t| T::canon(t))
                        .collect();
                    self.general_opaque(node, id, args, &targs, 0)
                }
                _ => {
                    let fresh = self.cx.next_region;
                    let general = self.lazy_general(node, T::canon(t), 0);
                    if matches!(self.view(general), View::Reference(..)) {
                        self.sem.let_shapes.insert(general, ());
                    }
                    // `fn(&u8) -> bool` binds its own lifetimes.
                    match self.cx.next_region == fresh {
                        true => T::canon(t),
                        false => general,
                    }
                }
            };
            changed |= general != T::canon(t);
            out.push(general);
        }
        changed.then_some((general, out))
    }

    /// A `let`'s generalization of known aggregate `actual` at `node`:
    /// [`Body::generalize`]'s, the aggregate itself left uninterned for
    /// the writeback walk, which interns it at the pattern; the
    /// same-shape record keeps its typing position, its expected type
    /// patched (`mixed-variance-still-infers-local-lifetime`: `let mut w
    /// = <u8 as Q>::C;` interns `W<'1, u8>` after a later statement's
    /// field type; `loop116/a1`, `a4`). `None` when nothing generalizes.
    pub(super) fn deferred_aggregate(&mut self, node: NodeId, actual: TyId) -> Option<T> {
        let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(actual) else {
            return None;
        };
        // A generic aggregate's constructor call does not generalize
        // ([`Body::deferred_local`]; `loop116/c10`: `E::<u8>::X(4, &x)`).
        if targs != super::ty::List::EMPTY && self.ctor_call(node) {
            return None;
        }
        let (general, items) = self.general_local_arguments(node, def, args, targs)?;
        let general = self.inf.adt(def, general, &items);
        self.deferred_record(node, T::canon(actual), general);
        self.adjust(node, super::AdjustKind::Equality, general);
        Some(general)
    }

    /// A `let`'s generalization of an aggregate `from` with local type
    /// arguments, all known: as [`Body::deferred_aggregate`]'s, its
    /// same-shape record's actual type patched as `from` is interned. A
    /// call to a generic aggregate's constructor does not generalize
    /// (the reference: `let w = mk(4u8, &x);`, `let w = v;` do, `let w =
    /// W(4u8, &x);`, `W::<u16>(4, &x)` do not, `loop116/c*`;
    /// `generic-lifetime-nested-context`: `let _w = make::<u8>(..);`).
    /// A deferred local's aggregate generalizes the same way wherever it
    /// meets a fresh type: a tuple element, an annotation's hole, another
    /// `let` (the reference: `let w = KV; let q = (w, 1);` makes `V<'2>`
    /// at `w`, interned after `w`'s `V<'1>`, `audit/review117/defer_*`).
    pub(super) fn deferred_local(&mut self, node: NodeId, from: T) -> Option<T> {
        if !self.cx.semantics || self.ctor_call(node) {
            return None;
        }
        if !self.sem.let_coercion
            && (self.sem.array_element || !self.sem.deferred.contains_key(&self.inf.shallow(from)))
        {
            return None;
        }
        // A deferred join's reference generalizes at once outside a `let`
        // (`ordered-branches`: a body's `if c { x } else { y }` into its
        // opaque result interns the hidden `&'3 u8` before the join's
        // `&'2 u8`).
        if !self.sem.let_coercion && matches!(self.view(from), View::Reference(..)) {
            let target = self.fresh_deferred(node, from);
            self.deferred_record(node, from, target);
            let _ = self.resolve(target);
            self.adjust(node, super::AdjustKind::Equality, target);
            return Some(target);
        }
        let general = self.general_local(node, from)?;
        self.deferred_record(node, from, general);
        self.adjust(node, super::AdjustKind::Equality, general);
        Some(general)
    }

    /// Interns resolved local value type `from` as it flows into a fresh
    /// variable when it holds an aggregate whose only regions are its fn
    /// pointers' own (PA21 `split-pointer`: `let _ = split(predicate as
    /// fn(&u8) -> bool)` interns `Split<for<'a> fn(&'a u8) -> bool>`
    /// before the body's end proves `split`'s callable bound; so do a
    /// `let`'s tuple or array of it and a tuple element, reference probes
    /// `/tmp/l134/F4/p/m1`, `m7`, `w2`, `w3`, `k2`-`k4`; a tuple of the
    /// pointer itself (`k1`, `k5`) or `Split<u32>` (`v1`) stays for
    /// writeback).
    pub(super) fn binder_regions_value(&mut self, from: T) {
        if self.cx.semantics
            && from.as_canon().is_none()
            && self.binder_regions_local(from, 0) == Some(true)
        {
            let _ = self.complete(from);
        }
    }

    /// [`binder_regions_only`] of resolved local value type `t` (its
    /// aggregates', tuples' and arrays' children), interning nothing.
    fn binder_regions_local(&mut self, t: T, depth: u32) -> Option<bool> {
        let t = self.inf.shallow(t);
        if let Some(c) = t.as_canon() {
            return binder_regions_only(&self.cx.out.types, c);
        }
        if depth > 32 {
            return None;
        }
        let (children, adt) = match self.view(t) {
            View::Adt(_, children) => {
                if self
                    .inf
                    .adt_args(t, &self.cx.out.types)
                    .is_none_or(|args| args != super::ty::List::EMPTY)
                {
                    return None;
                }
                (children, true)
            }
            View::Tuple(children) => (children, false),
            View::Array(elem, _) => return self.binder_regions_local(elem, depth + 1),
            _ => return None,
        };
        let mut found = false;
        for at in 0..self.inf.child_count(children, &self.cx.out.types) {
            let child = self.inf.child(children, &self.cx.out.types, at);
            let shallow = self.inf.shallow(child);
            found |= match (adt, shallow.as_canon()) {
                (true, Some(c)) => {
                    binder_regions_only(&self.cx.out.types, c)? || self.cx.out.types.has_regions(c)
                }
                _ => self.binder_regions_local(child, depth + 1)?,
            };
        }
        Some(found)
    }

    /// The general instance at `node` of local aggregate `from`, all its
    /// type arguments known: [`Body::general_arguments`]' regions and
    /// types, left uninterned. `None` when nothing generalizes.
    fn general_local(&mut self, node: NodeId, from: T) -> Option<T> {
        let View::Adt(def, children) = self.view(from) else {
            return None;
        };
        let args = self.inf.adt_args(from, &self.cx.out.types)?;
        let count = self.inf.child_count(children, &self.cx.out.types);
        let mut items: Vec<TyId> = Vec::with_capacity(count);
        for at in 0..count {
            let child = self.inf.child(children, &self.cx.out.types, at);
            items.push(self.complete(child)?);
        }
        let targs = self.cx.out.types.intern_list(&items);
        let (general, items) = self.general_local_arguments(node, def, args, targs)?;
        Some(self.inf.adt(def, general, &items))
    }

    /// Whether a value path to item `def` (`prefixed`: through a type or
    /// trait prefix) is a use whose typing instantiates an item's generic
    /// arguments, after which a `let` of a rigid-projection local
    /// generalizes ([`Pending::item_uses`](super::semantic::Pending)): an
    /// associated function or constant, inherent or trait, generic or not
    /// (`S::st()`, `<u8 as K>::C`), or a function or tuple constructor
    /// with type or const parameters (`id::<u8>()`, `take(1u8)`,
    /// `Some(1u8)`, `cn::<3>()`). A unit variant (`None::<u8>`), a free
    /// constant or static, a non-generic free function or constructor and
    /// one generic only in lifetimes are not (PA20 eleventh audit,
    /// `review121/let_*`).
    pub(super) fn instantiating_use(&self, def: u32, prefixed: bool) -> bool {
        let d = &self.cx.k.defs[def as usize];
        match d.kind {
            DefKind::Function => {
                prefixed
                    || self.cx.out.traits.member_of.contains_key(&def)
                    || !self.cx.params_of(def).is_empty()
            }
            DefKind::Const => self.cx.const_owner(def).is_some(),
            DefKind::Constructor | DefKind::Variant => {
                d.flags & crate::names::DEF_UNIT == 0 && !self.cx.params_of(def).is_empty()
            }
            _ => false,
        }
    }

    /// Whether `node` (through parentheses) names a local or parameter.
    pub(super) fn local_path(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(self.ast.node(node).kind, Kind::Name | Kind::Path { .. })
            && self
                .cx
                .reference(self.file, node, crate::names::Ns::Value)
                .is_some_and(|d| {
                    matches!(
                        self.cx.k.defs[d as usize].kind,
                        crate::names::DefKind::Local | crate::names::DefKind::Parameter
                    )
                })
    }

    /// Whether `node` (through parentheses) calls a constructor or variant.
    fn ctor_call(&self, mut node: NodeId) -> bool {
        loop {
            match self.ast.node(node).kind {
                Kind::Group(inner) => node = inner,
                Kind::Call { callee, .. } => {
                    let def = self
                        .cx
                        .reference(self.file, callee, crate::names::Ns::Value);
                    return def.is_some_and(|d| {
                        matches!(
                            self.cx.k.defs[d as usize].kind,
                            crate::names::DefKind::Constructor | crate::names::DefKind::Variant
                        )
                    });
                }
                _ => return false,
            }
        }
    }

    /// Which of aggregate `def`'s region parameters a projection in its
    /// field types names (`'a` in `W<'a, T: A<'a>> { v: T::Out }`, the
    /// field `<T as A<'a>>::Out`): its generalized arguments keep them
    /// ([`Body::generalize`]). Memoized per definition.
    fn projected_region_params(&mut self, def: u32) -> Vec<bool> {
        if let Some(kept) = self.sem.projected_params.get(&def) {
            return kept.clone();
        }
        let mut kept: Vec<bool> = Vec::new();
        let mark = |kept: &mut Vec<bool>, r: Region, depth: u32| {
            if let Some((d, k)) = r.as_bound()
                && d == depth
            {
                let k = k as usize;
                if kept.len() <= k {
                    kept.resize(k + 1, false);
                }
                kept[k] = true;
            }
        };
        let types = &self.cx.out.types;
        let mut stack: Vec<(TyId, u32, bool)> = self
            .cx
            .field_types(def)
            .into_iter()
            .map(|f| (f, 0, false))
            .collect();
        while let Some((t, depth, inside)) = stack.pop() {
            if !types.has_regions(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection { args, targs, .. } => {
                    for &raw in types.list(args) {
                        mark(&mut kept, Region::from_raw(raw), depth);
                    }
                    stack.extend(types.list(targs).iter().map(|&x| (x, depth, true)));
                }
                TyKind::Adt { args, targs, .. } => {
                    if inside {
                        for &raw in types.list(args) {
                            mark(&mut kept, Region::from_raw(raw), depth);
                        }
                    }
                    stack.extend(types.list(targs).iter().map(|&x| (x, depth, inside)));
                }
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if inside {
                        mark(&mut kept, region, depth);
                    }
                    stack.push((referent, depth, inside));
                }
                TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().map(|&x| (x, depth, inside)))
                }
                TyKind::Function { params, result, .. } => {
                    stack.push((result, depth + 1, inside));
                    stack.extend(types.list(params).iter().map(|&x| (x, depth + 1, inside)));
                }
                TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e)
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. } => {
                    stack.push((e, depth, inside));
                }
                _ => {}
            }
        }
        self.sem.projected_params.insert(def, kept.clone());
        kept
    }
}

/// Whether type `needle` (a projection) occurs in `hay`.
pub(super) fn occurs(types: &super::ty::Types, hay: TyId, needle: TyId) -> bool {
    let mut stack = vec![hay];
    // A shared part is walked once (a type alias doubling a tuple per
    // level is linear in its levels, not exponential).
    let mut seen: crate::names::FxMap<TyId, ()> = crate::names::FxMap::default();
    while let Some(t) = stack.pop() {
        if t == needle {
            return true;
        }
        if !types.has_projections(t) || seen.insert(t, ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items)
            | TyKind::Adt { targs: items, .. }
            | TyKind::Projection { targs: items, .. } => {
                stack.extend(types.list(items).iter().copied())
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().copied());
                stack.push(result);
            }
            TyKind::FnItem { sig, targs, .. } => {
                stack.push(sig);
                stack.extend(types.list(targs).iter().copied());
            }
            _ => {}
        }
    }
    false
}

/// Whether `ty` holds an aggregate naming regions (`Some(true)`), all
/// of `ty`'s regions bound by fn pointer binders inside it; `None` when
/// it names another region or a structure this does not look into.
fn binder_regions_only(types: &super::ty::Types, ty: TyId) -> Option<bool> {
    if !types.has_regions(ty) {
        return Some(false);
    }
    let mut found = false;
    let mut stack = vec![(ty, 0u32)];
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if !inner(region) {
                    return None;
                }
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. } => {
                if types
                    .list(args)
                    .iter()
                    .any(|&r| !inner(Region::from_raw(r)))
                {
                    return None;
                }
                found = true;
                stack.extend(types.list(targs).iter().map(|&x| (x, depth)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&x| (x, depth))),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pointer { pointee: elem, .. } => stack.push((elem, depth)),
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&x| (x, depth + 1)));
                stack.push((result, depth + 1));
            }
            _ => return None,
        }
    }
    Some(found)
}
