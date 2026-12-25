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
use crate::types::traits::{Lang, adt_head, head_key};
use crate::types::ty::{Region, Subst, TyId, TyKind};

/// How one ADT layer of a same-shape `CoerceUnsized` chain advances its
/// changing type parameter.
#[derive(Clone, Copy)]
enum CoerceStep {
    /// `Param(p): Unsize<Param(q)>` at type argument slot `at`.
    Unsize(usize),
    /// `Param(p): CoerceUnsized<Param(q)>` at type argument slot `at`.
    Coerce(usize),
}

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
    /// coercion, `AdjustKind::Unsize`, or same-shape trait-object lifetime
    /// shortening such as `Pin<&'b mut (dyn Future + 'a)>` to
    /// `Pin<&'b mut (dyn Future + 'b)>`) relates through its
    /// `CoerceUnsized` impl rather than plain invariance on `&mut`.
    pub(super) fn relate_value_coerced(&mut self, a: RTy, b: RTy, source: u32) {
        if let (Some(cu), TyKind::Adt { def, .. }, TyKind::Adt { def: d, .. }) = (
            self.typed.traits.lang_trait(Lang::CoerceUnsized),
            self.rt.kind(a),
            self.rt.kind(b),
        ) && def == d
        {
            if self.differs_beyond_regions(a, b) {
                self.relate_struct_coerced(a, b, source);
                return;
            }
            if self.same_shape_coercible(cu, a, b, 0) {
                self.relate_same_shape_coerced(cu, a, b, source, 0);
                return;
            }
        }
        self.relate_coerced(a, b, source, Unsized::at(source));
    }

    /// Whether same-erased-shape types `a` and `b` are related by
    /// `a: CoerceUnsized<b>` (for example `Pin<&'b mut (dyn Tr + 'a)>` to
    /// `Pin<&'b mut (dyn Tr + 'b)>` or `Cell<Box<dyn Tr + 'a>>` to
    /// `Cell<Box<dyn Tr + 'b>>`).
    fn same_shape_coercible(&self, cu: u32, a: RTy, b: RTy, depth: u8) -> bool {
        if depth >= 16 {
            return false;
        }
        match (self.rt.kind(a), self.rt.kind(b)) {
            (
                TyKind::Reference {
                    mutable: m1,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    mutable: m2,
                    referent: y,
                    ..
                },
            )
            | (
                TyKind::Pointer {
                    mutable: m1,
                    pointee: x,
                },
                TyKind::Pointer {
                    mutable: m2,
                    pointee: y,
                },
            )
            | (
                TyKind::Reference {
                    mutable: m1,
                    referent: x,
                    ..
                },
                TyKind::Pointer {
                    mutable: m2,
                    pointee: y,
                },
            ) if m1 || !m2 => self.unsizes_to_object_same_shape(x, y),
            (TyKind::Pattern { base: x, pat: p1 }, TyKind::Pattern { base: y, pat: p2 })
                if p1 == p2 =>
            {
                self.same_shape_coercible(cu, x, y, depth + 1)
            }
            (TyKind::Adt { .. }, TyKind::Adt { .. }) => {
                self.same_shape_coerce_step(cu, a, b, depth).is_some()
            }
            _ => false,
        }
    }

    /// The `CoerceUnsized` impl step connecting same-erased-shape ADT
    /// applications `a` and `b`, verifying its `Unsize`/`CoerceUnsized`
    /// and auxiliary bounds (such as `PinCoerceUnsized`).
    fn same_shape_coerce_step(&self, cu: u32, a: RTy, b: RTy, depth: u8) -> Option<CoerceStep> {
        let (
            TyKind::Adt { def, targs: x, .. },
            TyKind::Adt {
                def: d, targs: y, ..
            },
        ) = (self.rt.kind(a), self.rt.kind(b))
        else {
            return None;
        };
        if def != d {
            return None;
        }
        let traits = &self.typed.traits;
        let types = &self.typed.types;
        let unsize_trait = traits.lang_trait(Lang::Unsize);
        let (ax, ay) = (self.rt.list(x), self.rt.list(y));
        'impls: for i in traits.candidates_by(cu, adt_head(def), None) {
            let imp = &traits.impls[i as usize];
            let &[self_ty, target_ty] = types.list(imp.tref.targs) else {
                continue;
            };
            let (
                TyKind::Adt {
                    def: d1, targs: sx, ..
                },
                TyKind::Adt {
                    def: d2, targs: sy, ..
                },
            ) = (types.kind(self_ty), types.kind(target_ty))
            else {
                continue;
            };
            if d1 != def || d2 != def {
                continue;
            }
            let (sx, sy) = (types.list(sx), types.list(sy));
            if sx.len() != sy.len() || sx.len() != ax.len() || sy.len() != ay.len() {
                continue;
            }
            let mut changed = None;
            let mut bindings: Vec<(u32, RTy)> = Vec::new();
            for k in 0..sx.len() {
                if sx[k] != sy[k] {
                    if changed.is_some() {
                        continue 'impls;
                    }
                    let (TyKind::Param { index: p, .. }, TyKind::Param { index: q, .. }) =
                        (types.kind(sx[k]), types.kind(sy[k]))
                    else {
                        continue 'impls;
                    };
                    if p == q {
                        continue 'impls;
                    }
                    changed = Some((k, p, q));
                } else if !self.match_impl_pattern(sx[k], ax[k], &mut bindings) {
                    continue 'impls;
                }
            }
            let Some((at, p, q)) = changed else {
                continue;
            };
            if bindings.iter().any(|&(idx, _)| idx == p || idx == q) {
                continue;
            }
            let mut step = None;
            for pred in traits.preds_of(imp.self_def) {
                let p_targs = types.list(pred.tref.targs);
                if pred.tref.def == cu {
                    let &[lhs, rhs] = p_targs else {
                        continue 'impls;
                    };
                    if matches!(
                        (types.kind(lhs), types.kind(rhs)),
                        (TyKind::Param { index: a, .. }, TyKind::Param { index: b, .. })
                            if a == p && b == q
                    ) {
                        step = Some(CoerceStep::Coerce(at));
                        continue;
                    }
                    continue 'impls;
                }
                if Some(pred.tref.def) == unsize_trait {
                    let &[lhs, rhs] = p_targs else {
                        continue 'impls;
                    };
                    if matches!(
                        (types.kind(lhs), types.kind(rhs)),
                        (TyKind::Param { index: a, .. }, TyKind::Param { index: b, .. })
                            if a == p && b == q
                    ) {
                        step = Some(CoerceStep::Unsize(at));
                        continue;
                    }
                    continue 'impls;
                }
                if traits.lang_of(pred.tref.def) == Some(Lang::Unsized) {
                    continue;
                }
                let Some(&subj) = p_targs.first() else {
                    continue 'impls;
                };
                let (actual, changing) = match types.kind(subj) {
                    TyKind::Param { index, .. } if index == p => (ax[at], true),
                    TyKind::Param { index, .. } if index == q => (ay[at], true),
                    TyKind::Param { index, .. } => {
                        let Some(&(_, ty)) = bindings.iter().find(|&&(k, _)| k == index) else {
                            continue 'impls;
                        };
                        (ty, false)
                    }
                    _ => continue 'impls,
                };
                if traits.lang_of(pred.tref.def) == Some(Lang::Sized) {
                    if !self.rt.t.is_sized(actual) {
                        continue 'impls;
                    }
                    continue;
                }
                if !changing
                    && matches!(
                        self.rt.kind(actual),
                        TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
                    )
                {
                    continue;
                }
                if !self.satisfies_unary_trait(pred.tref.def, actual, depth + 1) {
                    continue 'impls;
                }
            }
            let ok = match step {
                Some(CoerceStep::Unsize(at)) => self.unsizes_to_object_same_shape(ax[at], ay[at]),
                Some(CoerceStep::Coerce(at)) => {
                    self.same_shape_coercible(cu, ax[at], ay[at], depth + 1)
                }
                None => false,
            };
            if ok {
                return step;
            }
        }
        None
    }

    /// Whether `ty` satisfies unary marker/pointer trait `trait_def` (such
    /// as `PinCoerceUnsized` or `Deref`) via an impl in `self.typed.traits`.
    fn satisfies_unary_trait(&self, trait_def: u32, ty: RTy, depth: u8) -> bool {
        if depth >= 16 {
            return false;
        }
        let traits = &self.typed.traits;
        if traits.lang_of(trait_def) == Some(Lang::Unsized) {
            return true;
        }
        if traits.lang_of(trait_def) == Some(Lang::Sized) {
            return self.rt.t.is_sized(ty);
        }
        let Some(key) = head_key(&self.rt.t, ty) else {
            return false;
        };
        let types = &self.typed.types;
        'impls: for i in traits.candidates_by(trait_def, key, None) {
            let imp = &traits.impls[i as usize];
            let Some(&self_pat) = types.list(imp.tref.targs).first() else {
                continue;
            };
            let mut bindings = Vec::new();
            if !self.match_impl_pattern(self_pat, ty, &mut bindings) {
                continue;
            }
            for pred in traits.preds_of(imp.self_def) {
                if traits.lang_of(pred.tref.def) == Some(Lang::Unsized) {
                    continue;
                }
                let Some(&subj) = types.list(pred.tref.targs).first() else {
                    continue 'impls;
                };
                let TyKind::Param { index, .. } = types.kind(subj) else {
                    continue 'impls;
                };
                let Some(&(_, bound)) = bindings.iter().find(|&&(k, _)| k == index) else {
                    continue 'impls;
                };
                if matches!(
                    self.rt.kind(bound),
                    TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
                ) {
                    continue;
                }
                if !self.satisfies_unary_trait(pred.tref.def, bound, depth + 1) {
                    continue 'impls;
                }
            }
            return true;
        }
        false
    }

    /// Matches an impl header type pattern `pat` (in `self.typed.types`)
    /// against region type `ty` (in `self.rt.t`), recording parameter
    /// bindings.
    fn match_impl_pattern(&self, pat: TyId, ty: RTy, bindings: &mut Vec<(u32, RTy)>) -> bool {
        let types = &self.typed.types;
        match (types.kind(pat), self.rt.kind(ty)) {
            (TyKind::Param { index, .. }, _) => {
                if let Some(&(_, prev)) = bindings.iter().find(|&&(k, _)| k == index) {
                    !self.differs_beyond_regions(prev, ty)
                } else {
                    bindings.push((index, ty));
                    true
                }
            }
            (
                TyKind::Reference {
                    mutable: m1,
                    referent: r1,
                    ..
                },
                TyKind::Reference {
                    mutable: m2,
                    referent: r2,
                    ..
                },
            )
            | (
                TyKind::Pointer {
                    mutable: m1,
                    pointee: r1,
                },
                TyKind::Pointer {
                    mutable: m2,
                    pointee: r2,
                },
            ) => m1 == m2 && self.match_impl_pattern(r1, r2, bindings),
            (
                TyKind::Adt {
                    def: d1, targs: t1, ..
                },
                TyKind::Adt {
                    def: d2, targs: t2, ..
                },
            ) => {
                if d1 != d2 {
                    return false;
                }
                let (t1, t2) = (types.list(t1), self.rt.list(t2));
                t1.len() == t2.len()
                    && t1
                        .iter()
                        .zip(t2)
                        .all(|(&p, &q)| self.match_impl_pattern(p, q, bindings))
            }
            (TyKind::Pattern { base: b1, pat: p1 }, TyKind::Pattern { base: b2, pat: p2 }) => {
                p1 == p2 && self.match_impl_pattern(b1, b2, bindings)
            }
            (TyKind::Slice(e1), TyKind::Slice(e2)) => self.match_impl_pattern(e1, e2, bindings),
            (TyKind::Tuple(l1), TyKind::Tuple(l2)) => {
                let (l1, l2) = (types.list(l1), self.rt.list(l2));
                l1.len() == l2.len()
                    && l1
                        .iter()
                        .zip(l2)
                        .all(|(&p, &q)| self.match_impl_pattern(p, q, bindings))
            }
            (TyKind::Prim(a), TyKind::Prim(b)) => a == b,
            (TyKind::Never, TyKind::Never) => true,
            _ => false,
        }
    }

    /// Whether same-erased-shape pointees `x` and `y` unsize as trait
    /// objects (directly or through struct tails), including when `x == y`
    /// (`dyn Tr + 'c: Unsize<dyn Tr + 'c>` under `Cell<&'a (dyn Tr + 'c)>`
    /// to `Cell<&'b (dyn Tr + 'c)>`).
    fn unsizes_to_object_same_shape(&self, mut x: RTy, mut y: RTy) -> bool {
        let typed = self.typed;
        for _ in 0..64 {
            match (self.rt.kind(x), self.rt.kind(y)) {
                (TyKind::Dynamic { .. }, TyKind::Dynamic { .. }) => return true,
                (
                    TyKind::Adt { def, targs: a, .. },
                    TyKind::Adt {
                        def: d, targs: b, ..
                    },
                ) if def == d => {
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
        false
    }

    /// Relates same-erased-shape types `a` and `b` through their proved
    /// `CoerceUnsized` chain: unchanged region and type arguments by the
    /// ADT's declared variances, the coerced slot by its `Unsize` or
    /// recursive `CoerceUnsized` step.
    fn relate_same_shape_coerced(&mut self, cu: u32, a: RTy, b: RTy, source: u32, depth: u8) {
        if a == b || depth >= 16 {
            return;
        }
        if let (TyKind::Pattern { base: x, .. }, TyKind::Pattern { base: y, .. }) =
            (self.rt.kind(a), self.rt.kind(b))
        {
            return self.relate_same_shape_coerced(cu, x, y, source, depth + 1);
        }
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
        let Some(step) = self.same_shape_coerce_step(cu, a, b, depth) else {
            return self.relate(a, b, Variance::Co, source);
        };
        let rpairs: Vec<(u32, u32)> = self
            .rt
            .list(ra)
            .iter()
            .copied()
            .zip(self.rt.list(rb).iter().copied())
            .collect();
        for (at, (p, q)) in rpairs.into_iter().enumerate() {
            let v = self.decls.variance(self.typed, def, at);
            if v != Variance::Bi {
                self.regions(Region::from_raw(p), Region::from_raw(q), v, source);
            }
        }
        let tpairs: Vec<(RTy, RTy)> = self
            .rt
            .list(x)
            .iter()
            .copied()
            .zip(self.rt.list(y).iter().copied())
            .collect();
        let params = self.typed.type_variances_of(def);
        for (k, (p, q)) in tpairs.into_iter().enumerate() {
            match step {
                CoerceStep::Unsize(at) if k == at => {
                    let v = params.get(k).copied().unwrap_or(Variance::Inv);
                    self.relate_unsized(p, q, v, Unsized::at(source));
                }
                CoerceStep::Coerce(at) if k == at => {
                    self.relate_same_shape_coerced(cu, p, q, source, depth + 1);
                }
                _ => {
                    let v = params.get(k).copied().unwrap_or(Variance::Co);
                    self.relate(p, q, v, source);
                }
            }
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
