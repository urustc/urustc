//! Trait object regions.
//!
//! A trait object `dyn P<'x..> + 'r` is well formed when the object
//! lifetime `'r` outlives every region its principal's traits declare
//! `Self` to outlive (`trait P<'a>: 'a`, through supertraits): the
//! written bound is the master bound that implies the others (rustc's
//! `add_wf_preds_for_dyn_ty`, `'r: 'implicit`). Its type and const arguments are well
//! formed in turn; regions its own binder binds are skipped.
//!
//! The equalities its principal's supertraits bind for `Self` are the
//! object's own too ([`super::bindings`]).

use super::relate::Variance;
use super::rty::{self, RTy, Src};
use super::{Rg, Rx};
use crate::types::callobj::callable_object;
use crate::types::ty::{Region, Subst, TyKind};

/// Where the parts of an unsizing to an object are reported.
#[derive(Clone, Copy)]
pub(super) struct Unsized {
    /// Its pointer's region and the object's.
    pub(super) value: u32,
    /// What the object's traits need.
    pub(super) object: u32,
}

impl Unsized {
    /// All of it at `node`.
    pub(super) fn at(node: u32) -> Unsized {
        Unsized {
            value: node,
            object: node,
        }
    }
}

impl Rx<'_> {
    /// Pushes the outlives pairs trait object `ty`'s well-formedness needs.
    pub(super) fn dyn_wf(&mut self, ty: rty::RTy, out: &mut Vec<(Rg, Rg)>) {
        let TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        } = self.rt.kind(ty)
        else {
            return;
        };
        let principal = self.rt.t.dyn_shape(shape).principal;
        if let Some(long) = rty::rg(region) {
            let space: Vec<Region> = self
                .rt
                .list(args)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect();
            for short in self.principal_outlives(principal, &space) {
                out.push((long, short));
            }
        }
        for item in self.rt.list(targs).to_vec() {
            self.wf(item, out);
        }
        let start = out.len();
        if self.object_bindings(ty, out) {
            self.binding_ranges.push((start, out.len()));
        }
    }

    /// The free regions trait `principal` (and its supertraits) declare
    /// its `Self` to outlive, under the principal's region arguments
    /// `space`; `'static` among them.
    pub(super) fn principal_outlives(&self, principal: u32, space: &[Region]) -> Vec<Rg> {
        let traits = &self.typed.traits;
        let mut found = Vec::new();
        if traits.self_outlives.is_empty() || principal == crate::names::NONE {
            return found;
        }
        let inst = |r: Region, space: &[Option<Region>]| match r.as_bound() {
            Some((0, k)) => space.get(k as usize).copied().flatten(),
            Some(_) => None,
            None => (r == Region::STATIC).then_some(r),
        };
        let first: Vec<Option<Region>> = space.iter().map(|&r| Some(r)).collect();
        let mut work = vec![(principal, first)];
        let mut seen: Vec<u32> = Vec::new();
        while let Some((t, regions)) = work.pop() {
            if seen.contains(&t) {
                continue;
            }
            seen.push(t);
            for &r in traits.self_outlives.get(&t).map_or(&[][..], Vec::as_slice) {
                if let Some(rg) = inst(r, &regions).and_then(rty::rg)
                    && !found.contains(&rg)
                {
                    found.push(rg);
                }
            }
            for p in traits.supers_of(t) {
                let inner = self
                    .typed
                    .types
                    .list(p.tref.args)
                    .iter()
                    .map(|&raw| inst(Region::from_raw(raw), &regions))
                    .collect();
                work.push((p.tref.def, inner));
            }
        }
        found
    }
}

impl Rx<'_> {
    /// Relates the principal arguments of objects `a` (actual) and `b`
    /// invariantly: under one shape pairwise; an upcast's through the
    /// application of `b`'s principal in `a`'s supertrait closure at `a`'s
    /// arguments, and each equality `b` writes with `a`'s value of it
    /// (rustc's upcast `Unsize` equates the trait references: `dyn B<'a>`
    /// as `dyn A<'b>` for `trait B<'a>: A<'a>` needs `'a == 'b`). A
    /// quantified supertrait's own regions stay bound and relate nothing.
    pub(super) fn relate_principals(&mut self, a: RTy, b: RTy, v: Variance, source: u32) {
        let (
            TyKind::Dynamic {
                shape: s1,
                args: x,
                targs: tx,
                ..
            },
            TyKind::Dynamic {
                shape: s2,
                args: y,
                targs: ty,
                ..
            },
        ) = (self.rt.kind(a), self.rt.kind(b))
        else {
            return;
        };
        if self.rt.t.same_erased_shape(s1, s2) {
            match v {
                Variance::Co => self.object_sub(a, b, source),
                Variance::Contra => self.object_sub(b, a, source),
                _ => {
                    self.object_sub(a, b, source);
                    self.object_sub(b, a, source);
                }
            }
            return;
        }
        // An upcast's equations are the typed body's, reported at its root
        // (the reference: `dyn Sub<'a>` as `dyn Su<'static>`), where the
        // object lifetime's is the coercion's.
        let source = crate::names::NONE;
        let (one, two) = (self.rt.t.dyn_shape(s1), self.rt.t.dyn_shape(s2));
        let (p1, p2) = (one.principal, two.principal);
        let (assoc1, assoc2) = (one.assoc.to_vec(), two.assoc.to_vec());
        let typed = self.typed;
        if p1 == crate::names::NONE || p2 == crate::names::NONE {
            return;
        }
        let Some(closure) = typed.object_closures.get(&p1).cloned() else {
            return;
        };
        let apps = closure.apps.iter().filter(|ap| ap.def == p2);
        let apps: Vec<_> = apps.copied().collect();
        let own: Vec<Region> = self
            .rt
            .list(x)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        // `a`'s trait arguments (`Self` first) instantiate the closure.
        let items: Vec<RTy> = self.rt.list(tx).to_vec();
        let mut subject = vec![a];
        subject.extend_from_slice(&items[..items.len() - assoc1.len()]);
        let at_object = |this: &mut Self, t: crate::types::ty::TyId| -> RTy {
            let free = |r: Region| r.as_bound().is_none();
            let t = this
                .rt
                .import(&typed.types, t, &mut |r, depth| match r.as_bound() {
                    Some((d, k)) if d == depth => own
                        .get(k as usize)
                        .copied()
                        .filter(|&o| free(o))
                        .unwrap_or(r),
                    _ => r,
                });
            this.rt.t.subst(
                t,
                Subst {
                    regions: None,
                    types: &subject,
                },
            )
        };
        // A principal applied more than once (`trait Sub: Su<u8> +
        // Su<u16>`) is met by the application of the target's arguments
        // up to their regions, as the typer chose it.
        let wants: Vec<RTy> = self.rt.list(ty).to_vec();
        let n2 = wants.len() - assoc2.len();
        let app = apps.iter().find(|app| {
            let targs = typed.types.list(app.targs).to_vec();
            targs.into_iter().skip(1).zip(&wants[..n2]).all(|(t, &w)| {
                let h = at_object(self, t);
                crate::types::quantified::same_but_regions(&self.rt.t, h, w)
                    && crate::types::binders_differ(&self.rt.t, h, w).is_none()
            })
        });
        let Some(app) = app.or(apps.first()) else {
            return;
        };
        let have: Vec<Region> = typed
            .types
            .list(app.args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let want: Vec<Region> = self
            .rt
            .list(y)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        for (h, w) in have.into_iter().zip(want) {
            let h = match h.as_bound() {
                Some((0, k)) => own.get(k as usize).copied().unwrap_or(h),
                _ => h,
            };
            self.regions(h, w, Variance::Inv, source);
        }
        let app_targs: Vec<crate::types::ty::TyId> = typed.types.list(app.targs).to_vec();
        for (k, &t) in app_targs.iter().skip(1).enumerate().take(n2) {
            let h = at_object(self, t);
            self.relate(h, wants[k], Variance::Inv, source);
        }
        let n1 = items.len() - assoc1.len();
        for (k, decl) in assoc2.into_iter().enumerate() {
            let h = match assoc1.iter().position(|&d| d == decl) {
                Some(i) => items[n1 + i],
                None => match closure.fixed.iter().find(|&&(d, _, _)| d == decl) {
                    Some(&(_, _, v)) => at_object(self, v),
                    None => continue,
                },
            };
            self.relate(h, wants[n2 + k], Variance::Inv, source);
        }
    }

    /// `sub <: sup` for two objects of one principal: `sup`'s quantified
    /// lifetimes placeholders, `sub`'s existentials of a fresh universe,
    /// the opened arguments then equal (rustc relates the binders of
    /// existential predicates covariantly: a `dyn for<'a> Tr<'a>` is a
    /// `dyn Tr<'static>`). A callable object's lifetimes are its
    /// signature's binder's ([`crate::types::ty::Types::object_level`]).
    fn object_sub(&mut self, sub: RTy, sup: RTy, source: u32) {
        if sub == sup {
            return;
        }
        let quantified = self.rt.t.dyn_binders(sub) + self.rt.t.dyn_binders(sup) > 0;
        if !quantified
            && let Some((_, actual)) = callable_object(self.k, &self.rt.t, sub)
            && let Some((_, bound)) = callable_object(self.k, &self.rt.t, sup)
        {
            return self.callable_eq(actual, bound, source);
        }
        if quantified {
            self.universe += 1;
        }
        let (args1, targs1) = self.open_object(sub, false);
        let (args2, targs2) = self.open_object(sup, true);
        for (x, y) in args1.into_iter().zip(args2) {
            self.regions(x, y, Variance::Inv, source);
        }
        for (x, y) in targs1.into_iter().zip(targs2) {
            self.relate(x, y, Variance::Inv, source);
        }
    }

    /// Object `ty`'s arguments with its own quantified lifetimes opened in
    /// the current universe, as placeholders or existentials.
    fn open_object(&mut self, ty: RTy, placeholders: bool) -> (Vec<Region>, Vec<RTy>) {
        let TyKind::Dynamic { args, targs, .. } = self.rt.kind(ty) else {
            return (Vec::new(), Vec::new());
        };
        let universe = self.universe;
        let vars: Vec<Region> = (0..self.rt.t.dyn_binders(ty))
            .map(|_| rty::region(self.g.hidden(universe, placeholders)))
            .collect();
        let open = |r: Region, depth: u32| match r.as_bound() {
            Some((d, k)) if d == depth => vars.get(k as usize).copied().unwrap_or(r),
            _ => r,
        };
        let args: Vec<Region> = self
            .rt
            .list(args)
            .iter()
            .map(|&raw| open(Region::from_raw(raw), 0))
            .collect();
        let mut items = self.rt.list(targs).to_vec();
        if !vars.is_empty() {
            for item in &mut items {
                *item = self
                    .rt
                    .fold(Src::Own, *item, 0, &mut |r, depth| open(r, depth));
            }
        }
        (args, items)
    }

    /// Relates a coercion's source pointer `a` to its target `b`
    /// (references or raw pointers) covariantly, except that a pointee
    /// unsizing to an object (directly or as struct tails) relates as
    /// rustc's `Unsize`: the object region shortens even under `&mut`
    /// (`&'a mut (dyn A + 'b)` as `&'a mut (dyn A + 'a)` needs `'b: 'a`)
    /// and the principal arguments stay invariant. An unsizing to an object
    /// is reported `at` its site.
    pub(super) fn relate_coerced(&mut self, a: RTy, b: RTy, source: u32, at: Unsized) {
        let (x, y, regions, mutable) = match (self.rt.kind(a), self.rt.kind(b)) {
            (
                TyKind::Reference {
                    mutable,
                    region: r1,
                    referent: x,
                },
                TyKind::Reference {
                    region: r2,
                    referent: y,
                    ..
                },
            ) => (x, y, Some((r1, r2)), mutable),
            (
                TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. },
                TyKind::Pointer {
                    mutable,
                    pointee: y,
                },
            ) => (x, y, None, mutable),
            _ => return self.relate(a, b, Variance::Co, source),
        };
        if x == y || !self.unsizes_to_object(x, y) {
            return self.relate(a, b, Variance::Co, source);
        }
        if let Some((r1, r2)) = regions {
            self.regions(r1, r2, Variance::Co, at.value);
        }
        let v = if mutable { Variance::Inv } else { Variance::Co };
        self.relate_unsized(x, y, v, at);
    }

    /// The type in `x` and the object in `y` that a coercion of `x` to `y`
    /// unsizes: through pointers and, within each struct, the argument
    /// that changes beyond its regions (a struct's tail, a smart
    /// pointer's pointee); `None` where no value unsizes to an object.
    pub(super) fn unsized_pair(&self, mut x: RTy, mut y: RTy) -> Option<(RTy, RTy)> {
        for _ in 0..64 {
            (x, y) = match (self.rt.kind(x), self.rt.kind(y)) {
                (TyKind::Dynamic { .. }, _) => return None,
                (_, TyKind::Dynamic { .. }) => return Some((x, y)),
                (
                    TyKind::Reference { referent: a, .. } | TyKind::Pointer { pointee: a, .. },
                    TyKind::Reference { referent: b, .. } | TyKind::Pointer { pointee: b, .. },
                ) => (a, b),
                (
                    TyKind::Adt { def, targs: a, .. },
                    TyKind::Adt {
                        def: d, targs: b, ..
                    },
                ) if def == d => {
                    let pairs = self.rt.list(a).iter().zip(self.rt.list(b));
                    (pairs.map(|(&p, &q)| (p, q)))
                        .find(|&(p, q)| self.differs_beyond_regions(p, q))?
                }
                _ => return None,
            };
        }
        None
    }

    /// Whether pointee `x` unsizes to an object in `y`: `y` an object, or
    /// both the same struct whose tail parameters (through nested
    /// structs') do.
    fn unsizes_to_object(&self, mut x: RTy, mut y: RTy) -> bool {
        let typed = self.typed;
        loop {
            match (self.rt.kind(x), self.rt.kind(y)) {
                (_, TyKind::Dynamic { .. }) => return true,
                (
                    TyKind::Adt { def, targs: a, .. },
                    TyKind::Adt {
                        def: d, targs: b, ..
                    },
                ) if def == d && a != b => {
                    let Some(at) = typed.adts.tail_param(&typed.types, def) else {
                        return false;
                    };
                    match (
                        self.rt.list(a).get(at as usize),
                        self.rt.list(b).get(at as usize),
                    ) {
                        (Some(&p), Some(&q)) => (x, y) = (p, q),
                        _ => return false,
                    }
                }
                _ => return false,
            }
        }
    }

    /// Relates pointee `x` to the pointee `y` it unsizes to, under the
    /// pointer's pointee variance `v`: an object's region covariantly,
    /// a struct's other arguments by `v`, its tail in turn.
    fn relate_unsized(&mut self, x: RTy, y: RTy, v: Variance, at: Unsized) {
        let source = at.value;
        match (self.rt.kind(x), self.rt.kind(y)) {
            (TyKind::Dynamic { region: r1, .. }, TyKind::Dynamic { region: r2, .. }) => {
                self.regions(r1, r2, Variance::Co, source);
                self.relate_principals(x, y, Variance::Co, at.object);
            }
            (TyKind::Adt { def, targs: a, .. }, TyKind::Adt { args, targs: b, .. }) => {
                let typed = self.typed;
                let Some(tail) = typed
                    .adts
                    .tail_param(&typed.types, def)
                    .map(|at| at as usize)
                else {
                    return self.relate(x, y, v, source);
                };
                let (mut items, theirs) = (self.rt.list(b).to_vec(), self.rt.list(a).to_vec());
                let (Some(&p), Some(&q)) = (theirs.get(tail), items.get(tail)) else {
                    return self.relate(x, y, v, source);
                };
                // `y` with `x`'s tail: the other arguments relate by `v`.
                items[tail] = p;
                let targs = self.rt.t.intern_list(&items);
                let same_tail = self.rt.t.intern(TyKind::Adt { def, args, targs });
                self.relate(x, same_tail, v, source);
                self.relate_unsized(p, q, v, at);
            }
            _ => self.relate(x, y, v, source),
        }
    }
}

impl Rx<'_> {
    /// Relates a coercion's source value `a` to its target `b` as
    /// [`Rx::relate_coerced`] does, except that a struct value unsizing
    /// to another application of the struct (core's `CoerceUnsized`
    /// coercion, `AdjustKind::Unsize`) relates as the selected impl's
    /// arguments ([`Rx::relate_struct_coerced`]), not by the struct's
    /// variances (an invariant `T` of `Iv<&'static u8>` as `Iv<&'a dyn
    /// A>` needs only `'static: 'a`, rustc's `&'b T: CoerceUnsized<&'a
    /// U>` with `'b: 'a`).
    pub(super) fn relate_value_coerced(&mut self, a: RTy, b: RTy, source: u32) {
        let unsizing = self
            .typed
            .traits
            .lang_trait(crate::types::traits::Lang::CoerceUnsized)
            .is_some()
            && matches!((self.rt.kind(a), self.rt.kind(b)), (TyKind::Adt { def, .. }, TyKind::Adt { def: d, .. }) if def == d)
            && self.differs_beyond_regions(a, b);
        match unsizing {
            true => self.relate_struct_coerced(a, b, source),
            false => self.relate_coerced(a, b, source, Unsized::at(source)),
        }
    }

    /// Relates struct value `a` to the application `b` it unsizes to: the
    /// region arguments and the type arguments the impl keeps
    /// invariantly (it names them in both its `Self` and its target),
    /// each changed one as its own coercion (a nested struct's in turn,
    /// a pointer pair's as [`Rx::relate_coerced`]).
    fn relate_struct_coerced(&mut self, a: RTy, b: RTy, source: u32) {
        let (
            TyKind::Adt {
                def,
                args: ra,
                targs: x,
            },
            TyKind::Adt {
                def: d,
                args: rb,
                targs: y,
            },
        ) = (self.rt.kind(a), self.rt.kind(b))
        else {
            return self.relate_coerced(a, b, source, Unsized::at(source));
        };
        if def != d {
            return self.relate_coerced(a, b, source, Unsized::at(source));
        }
        let pairs: Vec<(u32, u32)> = self
            .rt
            .list(ra)
            .iter()
            .copied()
            .zip(self.rt.list(rb).iter().copied())
            .collect();
        for (p, q) in pairs {
            self.regions(
                Region::from_raw(p),
                Region::from_raw(q),
                Variance::Inv,
                source,
            );
        }
        let pairs: Vec<(RTy, RTy)> = self
            .rt
            .list(x)
            .iter()
            .copied()
            .zip(self.rt.list(y).iter().copied())
            .collect();
        for (p, q) in pairs {
            match self.differs_beyond_regions(p, q) {
                true => self.relate_struct_coerced(p, q, source),
                false => self.relate(p, q, Variance::Inv, source),
            }
        }
    }

    /// Whether types `a` and `b` differ in more than their regions (a
    /// shape this does not compare differs).
    pub(super) fn differs_beyond_regions(&self, a: RTy, b: RTy) -> bool {
        if a == b {
            return false;
        }
        let lists = |this: &Self, x: crate::types::ty::List, y: crate::types::ty::List| {
            let (x, y) = (this.rt.list(x), this.rt.list(y));
            x.len() != y.len()
                || x.iter()
                    .zip(y)
                    .any(|(&p, &q)| this.differs_beyond_regions(p, q))
        };
        match (self.rt.kind(a), self.rt.kind(b)) {
            (
                TyKind::Reference {
                    mutable: m,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    mutable: n,
                    referent: y,
                    ..
                },
            )
            | (
                TyKind::Pointer {
                    mutable: m,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: y,
                },
            ) => m != n || self.differs_beyond_regions(x, y),
            (
                TyKind::Adt { def, targs: x, .. },
                TyKind::Adt {
                    def: d, targs: y, ..
                },
            ) => def != d || lists(self, x, y),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => lists(self, x, y),
            (TyKind::Slice(x), TyKind::Slice(y)) => self.differs_beyond_regions(x, y),
            (
                TyKind::Array {
                    elem: x,
                    len_lo,
                    len_hi,
                },
                TyKind::Array {
                    elem: y,
                    len_lo: lo,
                    len_hi: hi,
                },
            ) => (len_lo, len_hi) != (lo, hi) || self.differs_beyond_regions(x, y),
            (TyKind::ArrayN { elem: x, len: lx }, TyKind::ArrayN { elem: y, len: ly }) => {
                lx != ly || self.differs_beyond_regions(x, y)
            }
            (
                TyKind::Function {
                    params: x,
                    result: r,
                    ..
                },
                TyKind::Function {
                    params: y,
                    result: q,
                    ..
                },
            ) => lists(self, x, y) || self.differs_beyond_regions(r, q),
            (
                TyKind::Projection { def, targs: x, .. },
                TyKind::Projection {
                    def: d, targs: y, ..
                },
            )
            | (
                TyKind::Opaque {
                    id: def, targs: x, ..
                },
                TyKind::Opaque {
                    id: d, targs: y, ..
                },
            )
            | (
                TyKind::Closure {
                    id: def, targs: x, ..
                },
                TyKind::Closure {
                    id: d, targs: y, ..
                },
            ) => def != d || lists(self, x, y),
            (
                TyKind::Dynamic {
                    shape: s, targs: x, ..
                },
                TyKind::Dynamic {
                    shape: t, targs: y, ..
                },
            ) => s != t || lists(self, x, y),
            _ => true,
        }
    }
}
