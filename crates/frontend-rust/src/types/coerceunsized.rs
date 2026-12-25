//! A struct value's unsizing coercion (core's `cell.rs`
//! `assert_coerce_unsized`: `let _: UnsafeCell<&dyn Send> = a` for `a:
//! UnsafeCell<&i32>`).
//!
//! rustc's `coerce_unsized` selects `Source: CoerceUnsized<Target>` over
//! a source core's `coerce_unsized` language trait: the struct's own
//! impl (`impl<T: CoerceUnsized<U>, U> CoerceUnsized<Uc<U>> for Uc<T>`)
//! reaches a pointer pair's (`impl<'a, 'b: 'a, T: ?Sized + Unsize<U>,
//! U: ?Sized> CoerceUnsized<&'a U> for &'b T`), whose `Unsize` is the
//! builtin rule ([`Body::unsize_outcome`]): an object of a sized type,
//! a slice of an array, a struct's tail. The selection decides; the
//! object's traits are the coercion's pending goals, as rustc defers
//! the nested obligations other than `CoerceUnsized` and `Unsize`.
//!
//! The reference's rules: a coercion between two applications of one
//! struct whose arguments do not unify selects the impl (a let, a result,
//! an argument, a join's branches, nested structs); a failed selection,
//! like other pairs and an object the source is known not to implement,
//! is "incompatible types" ("invalid scalar cast" of a cast). The value
//! is recorded as an [`AdjustKind::Unsize`] adjustment: the region walk
//! relates the changed argument as the pointer's coercion
//! ([`crate::regions`]' `relate_struct_coerced`), body IR casts the value
//! (`CastKind::Unsize`) and lowering rebuilds it field by field (rustc's
//! `coerce_unsized_into`).

use super::body::{Body, Expect};
use super::infer::{T, VarKind, View};
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{TyId, TyKind};
use super::{AdjustKind, INCOMPATIBLE, TResult};
use crate::syntax::NodeId;

impl Body<'_, '_> {
    /// Coerces value `node` of struct type `from` to `to`, another
    /// application of the same struct its arguments do not unify with,
    /// when a source core declares `coerce_unsized`: whether it applied.
    pub(super) fn struct_unsizing(
        &mut self,
        node: NodeId,
        from: T,
        to: T,
        (source, target): (View, View),
    ) -> TResult<bool> {
        let (View::Adt(a, _), View::Adt(b, _)) = (source, target) else {
            return Ok(false);
        };
        if a != b {
            return Ok(false);
        }
        if self.referents_unify(from, to) {
            self.demand_same_shape_coerce_unsized(from, to);
            return Ok(false);
        }
        let Some(trait_def) = self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
        else {
            return Ok(false);
        };
        if let Some((x, y)) = self.pointee_pair(from, to) {
            if let Some(xc) = self.known_object(x) {
                self.upcast_arguments(node, xc, y)?;
            } else if self.callable_output(node, x, y)? && self.resolve(y).is_none() {
                self.callable_objects.push((node, from, to));
                return Ok(true);
            }
        }
        self.inf.probe();
        let outcome = self.select_goal(trait_def, &[from, to], 0, None);
        self.inf.rollback();
        match outcome? {
            Outcome::Proved => {}
            // An unknown target takes the source (rustc's ambiguous
            // unsizing is no coercion).
            Outcome::Ambiguous => return Ok(false),
            Outcome::Failed => return Err(self.error(node, INCOMPATIBLE)),
        }
        // An object whose traits the source is known not to implement is
        // no target of its coercion.
        let start = self.goals.len();
        self.unsized_leaf(node, from, to)
            .and_then(|()| match self.goals.len() > start {
                true => self.progress_goals_from(start),
                false => Ok(()),
            })
            .map_err(|_| self.error(node, INCOMPATIBLE))?;
        self.adjust(node, AdjustKind::Unsize, to);
        Ok(true)
    }

    /// A cast of value `value` of struct type `from` to another
    /// application `to` of the struct: its operand's unsizing coercion
    /// (rustc's coercion cast; `a as Uc<&dyn A>`), when it is one.
    pub(super) fn struct_cast(&mut self, value: NodeId, from: T, to: T) -> TResult<bool> {
        let (View::Adt(a, _), View::Adt(b, _)) = (self.view(from), self.view(to)) else {
            return Ok(false);
        };
        if a != b {
            return Ok(false);
        }
        if self.referents_unify(from, to) {
            self.demand_same_shape_coerce_unsized(from, to);
            return Ok(false);
        }
        if self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
            .is_none()
        {
            return Ok(false);
        }
        let operand = super::refcast::cast_operand(self.ast, value);
        // A pair the trait does not relate is no coercion, so no cast.
        self.coerce(operand, from, to)
            .map_err(|e| match e.message == INCOMPATIBLE {
                true => self.error(value, super::body::CAST),
                false => e,
            })?;
        Ok(true)
    }

    /// The type branches `ta` and `tb`, applications of one struct whose
    /// arguments do not unify, meet at (rustc's `CoerceMany`): the
    /// expected application, which each branch coerces to (`Box<[u8]>` of
    /// `Box::new([1])` and a `let`'s `Box::new([1, 1])`), else the least
    /// upper bound: the earlier branch's when the later one unsizes to
    /// it, or the later's (`Box::new(Number(8))` and a `Box<dyn Read>`).
    pub(super) fn struct_join(&mut self, (ta, tb): (T, T), expect: Expect) -> TResult<Option<T>> {
        let (View::Adt(a, _), View::Adt(b, _)) = (self.view(ta), self.view(tb)) else {
            return Ok(None);
        };
        if a != b || self.referents_unify(ta, tb) {
            return Ok(None);
        }
        if let Expect::Has(target) = expect
            && matches!(self.view(target), View::Adt(def, _) if def == a)
        {
            return Ok(Some(target));
        }
        let Some(trait_def) = self
            .cx
            .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized")
        else {
            return Ok(None);
        };
        for (from, to) in [(tb, ta), (ta, tb)] {
            self.inf.probe();
            let outcome = self.select_goal(trait_def, &[from, to], 0, None);
            self.inf.rollback();
            if outcome? == Outcome::Proved {
                return Ok(Some(to));
            }
        }
        Ok(None)
    }

    /// Whether a type seen as `view` is one nothing is known of.
    fn is_open(&mut self, view: View) -> bool {
        matches!(view, View::Var(var) if self.inf.var_kind(var) == VarKind::General)
    }

    /// The pointees of struct values `x` and `y`, two applications of one
    /// smart pointer ([`Body::unsized_leaf`]'s walk): a source and an
    /// object over pending arguments.
    fn pointee_pair(&mut self, mut x: T, mut y: T) -> Option<(T, T)> {
        while let (View::Adt(a, cx), View::Adt(b, cy)) = (self.view(x), self.view(y))
            && a == b
        {
            let types = &self.cx.out.types;
            let n = (self.inf.child_count(cx, types)).min(self.inf.child_count(cy, types));
            (x, y) = (0..n).find_map(|at| {
                let types = &self.cx.out.types;
                let (p, q) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                (!self.referents_unify(p, q)).then_some((p, q))
            })?;
        }
        let y = self.inf.shallow(y);
        let object = self.inf.object_targs(y, &self.cx.out.types).is_some();
        (object && y.as_canon().is_none()).then_some((x, y))
    }

    /// Unifies the arguments struct values `x` and `y` keep and proves
    /// the goals of the pointer pair their changed arguments reach: an
    /// object's traits ([`Body::object_goals`]), an upcast's, an array's
    /// element with the slice's.
    fn unsized_leaf(&mut self, node: NodeId, mut x: T, mut y: T) -> TResult<()> {
        loop {
            match (self.view(x), self.view(y)) {
                (View::Adt(d1, cx), View::Adt(d2, cy)) if d1 == d2 => {
                    let types = &self.cx.out.types;
                    let n = self
                        .inf
                        .child_count(cx, types)
                        .min(self.inf.child_count(cy, types));
                    let mut changed = None;
                    for at in 0..n {
                        let types = &self.cx.out.types;
                        let (p, q) = (self.inf.child(cx, types, at), self.inf.child(cy, types, at));
                        if changed.is_none() && !self.referents_unify(p, q) {
                            changed = Some((p, q));
                        } else {
                            self.unify(node, p, q)?;
                        }
                    }
                    match changed {
                        Some((p, q)) => (x, y) = (p, q),
                        None => return Ok(()),
                    }
                }
                (
                    View::Reference(_, _, p) | View::Pointer(_, p),
                    View::Reference(_, _, q) | View::Pointer(_, q),
                ) => {
                    return self.pointee_unsizing(node, p, q);
                }
                // A smart pointer's array pointee unsizing to a slice
                // takes the slice's element (`Box::new([])` for
                // `Box<[Value]>`: the empty array's element is inferred).
                (View::Array(..) | View::ArrayN(..), View::Slice(_)) => {
                    return self.pointee_unsizing(node, x, y);
                }
                // A smart pointer's own pointee pair (`Box<T>`, `Rc<T>`)
                // owes an object's goals once its source is known or
                // numeric, whatever it is (a reference, a function item,
                // a parameter, an opaque type); a pair of parameters
                // holds by its assumption.
                (source, View::Rigid) if !self.is_open(source) => {
                    return self.pointee_unsizing(node, x, y);
                }
                _ => return Ok(()),
            }
        }
    }

    /// The goals of pointee `x` unsizing to `y` at `node`.
    fn pointee_unsizing(&mut self, node: NodeId, x: T, y: T) -> TResult<()> {
        if let Some((pairs, xt, yc)) = self.object_tail(x, y) {
            match self.resolve(xt) {
                Some(xc) if matches!(self.cx.out.types.kind(xc), TyKind::Dynamic { .. }) => {
                    if !self.same_shape(T::canon(xc), T::canon(yc)) {
                        self.object_upcast(node, xc, yc)?;
                    }
                }
                _ => {
                    self.object_goals(node, xt, yc);
                    self.object_region_use(node, xt, yc);
                    // A numeric source's default now, as a reference's
                    // ([`Body::object_coercion`]).
                    if matches!(self.view(xt), View::Var(v) if self.inf.var_kind(v) != VarKind::General)
                    {
                        self.progress_goals()?;
                        self.inf.default_numeric(xt);
                    }
                }
            }
            for (a, b) in pairs {
                self.unify(node, a, b)?;
            }
        } else if self.pending_pointee(node, x, y)? {
            // Its goals infer the object's arguments.
        } else if let Some((pairs, e, f)) = self.tail_unsizing(x, y) {
            for (a, b) in pairs {
                self.unify(node, a, b)?;
            }
            self.unify(node, e, f)?;
        }
        Ok(())
    }

    /// A source core's builtin `Unsize` goal over `targs` (`Self`, then
    /// the target): rustc's unsizing candidates, the object's traits left
    /// to the coercion's goals. `None` for another trait.
    pub(super) fn unsize_outcome(&mut self, trait_def: u32, targs: &[T]) -> Option<Outcome> {
        if self.cx.out.traits.lang_of(trait_def) != Some(Lang::Unsize) || targs.len() < 2 {
            return None;
        }
        let (a, b) = (self.inf.shallow(targs[0]), self.inf.shallow(targs[1]));
        let general = |this: &mut Self, t: T| matches!(this.view(t), View::Var(var) if this.inf.var_kind(var) == VarKind::General);
        if general(self, a) || general(self, b) {
            return Some(Outcome::Ambiguous);
        }
        if let (Some(x), Some(y)) = (self.resolve(a), self.resolve(b)) {
            return Some(
                match self.unsizes(T::canon(x), T::canon(y)) || self.same_shape_dyn_unsize(x, y) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                },
            );
        }
        // An object takes any source but a general variable (rustc's
        // `assemble_candidates_for_unsizing`), its traits the coercion's
        // goals: a numeric one (`Box::new(1.5)` as `Box<dyn Display>`),
        // an open one (`Box::new([1, 2])`), and one its pending
        // arguments wait for (`T: Unsize<dyn Future<Output = ?U>>`). A
        // struct whose tail reaches an object unsizes through it (syn's
        // `Box::new(NoDrop::new(iter::empty()))` for `Box<NoDrop<dyn
        // IterTrait<'a, T>>>`, where the goals infer the iterator's
        // item).
        if let Some((pairs, x, y)) = self.tail_object(a, b) {
            let ready = y.as_canon().is_some() || self.pending_tail(a, b).is_some();
            if !ready || self.inf.object_targs(x, &self.cx.out.types).is_some() {
                return Some(Outcome::Ambiguous);
            }
            return Some(
                match pairs.iter().all(|&(p, q)| self.referents_unify(p, q)) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                },
            );
        }
        // An array unsizes to a slice, and a struct through a tail that
        // is one (`Box::new(D(1, [2]))` for `Box<D<[u8]>>`), once their
        // elements agree, which the coercion's goals unify.
        Some(match self.tail_unsizing(a, b) {
            Some((mut pairs, e, f)) => {
                pairs.push((e, f));
                match pairs.iter().all(|&(p, q)| self.referents_unify(p, q)) {
                    true => Outcome::Proved,
                    false => Outcome::Failed,
                }
            }
            None => Outcome::Ambiguous,
        })
    }

    /// Loads `coerce_unsized` and `unsize` when a same-shape ADT coercion
    /// holds a trait object (e.g. `Pin<&'b mut (dyn Future + 'a)>` to
    /// `Pin<&'b mut (dyn Future + 'b)>`), so region checking can consult
    /// the struct's `CoerceUnsized` impls without emitting a runtime
    /// `CastKind::Unsize`.
    fn demand_same_shape_coerce_unsized(&mut self, from: T, to: T) {
        if self.cx.out.traits.lang_trait(Lang::CoerceUnsized).is_some()
            && self.cx.out.traits.lang_trait(Lang::Unsize).is_some()
        {
            return;
        }
        if self.holds_dynamic(from) || self.holds_dynamic(to) {
            let _ = self
                .cx
                .demand_lang_trait(Lang::CoerceUnsized, "coerce_unsized");
            let _ = self.cx.demand_lang_trait(Lang::Unsize, "unsize");
        }
    }

    /// Whether `root` reaches a trait object through ADT, pointer,
    /// reference or pattern-type wrappers (the constructors `CoerceUnsized`
    /// and `Unsize` traverse). Visits each unique term at most once.
    fn holds_dynamic(&mut self, root: T) -> bool {
        let mut stack = vec![root];
        let mut seen = crate::names::FxSet::default();
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            if !seen.insert(t.0) {
                continue;
            }
            if t.as_canon()
                .is_some_and(|c| matches!(self.cx.out.types.kind(c), TyKind::Dynamic { .. }))
                || self.inf.object_targs(t, &self.cx.out.types).is_some()
            {
                return true;
            }
            match self.view(t) {
                View::Reference(_, _, inner)
                | View::Pointer(_, inner)
                | View::Pattern(inner, _) => stack.push(inner),
                View::Adt(_, children) => {
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(children, types);
                    for at in 0..n {
                        stack.push(self.inf.child(children, types, at));
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Whether `a` unsizes to `b` with the same erased trait-object shape
    /// (object lifetime shortening, directly or through struct tails):
    /// `dyn Tr + 'a: Unsize<dyn Tr + 'b>` and `Tail<dyn Tr + 'a>:
    /// Unsize<Tail<dyn Tr + 'b>>`.
    fn same_shape_dyn_unsize(&mut self, mut a: TyId, mut b: TyId) -> bool {
        for _ in 0..64 {
            let types = &self.cx.out.types;
            match (types.kind(a), types.kind(b)) {
                (
                    TyKind::Dynamic {
                        shape: s1,
                        targs: t1,
                        ..
                    },
                    TyKind::Dynamic {
                        shape: s2,
                        targs: t2,
                        ..
                    },
                ) => {
                    if s1 != s2 {
                        return false;
                    }
                    let (t1, t2) = (types.list(t1).to_vec(), types.list(t2).to_vec());
                    return t1.len() == t2.len()
                        && t1
                            .into_iter()
                            .zip(t2)
                            .all(|(p, q)| self.same_shape(T::canon(p), T::canon(q)));
                }
                (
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
                ) if def == d => {
                    let Some(at) = self.cx.out.records.tail_param(types, def) else {
                        match self.struct_tails(def, (ra, x), (rb, y)) {
                            Some((p, q)) => (a, b) = (p, q),
                            None => return false,
                        }
                        continue;
                    };
                    let (x, y) = (types.list(x).to_vec(), types.list(y).to_vec());
                    let at = at as usize;
                    if x.len() != y.len() || at >= x.len() {
                        return false;
                    }
                    let others_match = x
                        .iter()
                        .zip(&y)
                        .enumerate()
                        .filter(|&(i, _)| i != at)
                        .all(|(_, (&p, &q))| self.same_shape(T::canon(p), T::canon(q)));
                    if !others_match {
                        return false;
                    }
                    (a, b) = (x[at], y[at]);
                }
                _ => return false,
            }
        }
        false
    }
}
