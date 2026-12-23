//! Const trait calls (PA31 `const_trait_impl`): whether a const context
//! may call a trait member function, as the reference decides
//! (`student.tests/pa31/loop176/consttrait.py`).
//!
//! A const context (a `const fn`'s body, a const impl's member, a const
//! trait's provided member, a constant initializer) may call a member of
//! a const trait unless the member is `#[rustc_non_const_trait_method]`
//! ([`NONCONST_METHOD`] at the call), and only where `Self: const Trait`
//! holds ([`UNPROVEN`] at the call): a type parameter by a `[const]` or
//! `const` bound of the context's item (or its impl's), or a const
//! trait's own `Self` in its provided members (and their `[const]`
//! supertraits); a concrete type by a const impl. A member of another
//! trait is an ordinary non-const call.
//!
//! A callee's own `const` bounds must hold at every call, its `[const]`
//! bounds at a const context's call ([`bound_error`], [`UNPROVEN`] at
//! the call; `consttrait.py` `q9`, `q10`, `q20`-`q22`, `q25`-`q28`).

use super::Typed;
use super::ty::{TyId, TyKind};
use crate::names::{Crate, NONE};
use crate::short::Short;
use crate::syntax::{BOUND_CONST, BOUND_MAYBE_CONST, BOUND_PLAIN, Kind, NodeId};

/// A non-const member of a const trait called in a const context.
pub const NONCONST_METHOD: &str = "non-const trait methods cannot be called in const contexts";
/// A const trait's member whose `Self: const Trait` does not hold.
pub const UNPROVEN: &str =
    "trait obligation requires an unambiguous matching assumption or implementation";

/// How a const context may call a trait member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstCall {
    Allowed,
    /// A member of a trait that is not const: the context's non-const
    /// call.
    NotConst,
    NonConstMethod,
    Unproven,
}

/// How the const context of item `owner` ([`NONE`] for a constant
/// initializer) may call function item `callee`, if it is a trait
/// member's.
pub fn classify(k: &Crate, typed: &Typed, owner: u32, callee: TyId) -> Option<ConstCall> {
    let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee) else {
        return None;
    };
    let traits = &typed.traits;
    let &t = traits.member_of.get(&def)?;
    let trait_def = traits.decls[t as usize].def;
    if !traits.const_items.contains_key(&trait_def) {
        return Some(ConstCall::NotConst);
    }
    if traits.nonconst_members.contains_key(&def) {
        return Some(ConstCall::NonConstMethod);
    }
    let targs = typed.types.list(targs);
    let &self_ty = targs.first()?;
    let goal = Goal {
        args: &targs[1..],
        binds: &[],
    };
    Some(
        match self_const_at(k, typed, owner, (trait_def, self_ty), goal, 0) {
            true => ConstCall::Allowed,
            false => ConstCall::Unproven,
        },
    )
}

/// The `Self` type and the first non-const impl that may apply to the
/// unproven call of trait member `callee` in `owner`'s const context,
/// whose `on_const` directive renders the error (PA41).
pub fn nonconst_impl(k: &Crate, typed: &Typed, owner: u32, callee: TyId) -> Option<(TyId, u32)> {
    let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee) else {
        return None;
    };
    let traits = &typed.traits;
    let &t = traits.member_of.get(&def)?;
    let trait_def = traits.decls[t as usize].def;
    let targs = typed.types.list(targs);
    let &self_ty = targs.first()?;
    let goal = Goal {
        args: &targs[1..],
        binds: &[],
    };
    candidate_impls(k, typed, owner, (trait_def, self_ty), goal)
        .into_iter()
        .find(|&c| {
            let i = &traits.impls[c as usize];
            i.tref.def == trait_def && !traits.const_items.contains_key(&i.self_def)
        })
        .map(|c| (self_ty, c))
}

/// Whether impl `c` may apply to `self_ty` by its where-clauses on the
/// parameters its `Self` binds ([`bind_template`]): a built-in language
/// one that fails rules it out (core's `impl<F: FnPtr> PartialEq for F`
/// is no candidate for `TypeId`'s `==` in `unit.rs`' `IS_UNIT`), as does
/// a source or callable trait's that an aggregate has no impl of (PA32
/// core's `FnMut<A> for &mut F where F: FnMut<A>` is no candidate for
/// `&mut array::Drain`, which has its own impl), or that a parameter of
/// `owner` has neither a blanket impl nor a where-clause for (core's
/// `SpecArrayEq` specialization under `T: BytewiseEq<U>`).
fn conditions_may_hold(k: &Crate, typed: &Typed, owner: u32, c: u32, self_ty: TyId) -> bool {
    let traits = &typed.traits;
    let i = &traits.impls[c as usize];
    let Some(&template) = typed.types.list(i.tref.targs).first() else {
        return true;
    };
    let Some(&(start, end)) = traits.pred_range.get(&i.self_def) else {
        return true;
    };
    let mut binds = Vec::new();
    if !bind_template(&typed.types, template, self_ty, &mut binds) {
        return true;
    }
    (start..end).all(|at| {
        let p = traits.preds[at as usize].tref;
        let Some(&subject) = typed.types.list(p.targs).first() else {
            return true;
        };
        let Some(&(_, actual)) = binds.iter().find(|b| b.0 == subject) else {
            return true;
        };
        if typed.builtin_lang_holds(p.def, actual) == Some(false) {
            return false;
        }
        // `TrivialClone`'s built-in impls never meet an aggregate or a
        // parameter (PA33: core's `CloneFromSpec` specialization under
        // `T: [const] Clone` rules out its `T: TrivialClone` impl).
        let sourced = traits
            .lang_of(p.def)
            .is_none_or(|l| l.callable_kind().is_some() || l == super::traits::Lang::TrivialClone)
            && !traits.is_auto(p.def);
        let unproven = match typed.types.kind(actual) {
            TyKind::Adt { .. } => true,
            TyKind::Param { .. } => !env_names(k, typed, owner, (p.def, actual)),
            _ => false,
        };
        !(sourced && unproven && traits.candidates(&typed.types, p.def, actual).is_empty())
    })
}

/// Whether a where-clause of item `owner` or its impl, of any
/// constness, names `ty` with `trait_def` or a subtrait of it.
fn env_names(k: &Crate, typed: &Typed, owner: u32, (trait_def, ty): (u32, TyId)) -> bool {
    let traits = &typed.traits;
    owner_ranges(typed, owner)
        .into_iter()
        .flat_map(|(a, b)| a..b)
        .any(|p| {
            let pred = traits.preds[p as usize];
            typed.types.list(pred.tref.targs).first() == Some(&ty)
                && reaches(k, typed, pred.tref.def, trait_def, None)
        })
}

/// A goal's trait arguments after `Self` (`args`), over parameters that
/// `binds` substitute (`(parameter, actual)`); none when unknown.
#[derive(Clone, Copy, Default)]
struct Goal<'a> {
    args: &'a [TyId],
    binds: &'a [(TyId, TyId)],
}

/// Whether `self_ty: const trait_def` holds in `owner`'s const context.
pub(super) fn self_const(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    trait_def: u32,
    self_ty: TyId,
) -> bool {
    self_const_at(k, typed, owner, (trait_def, self_ty), Goal::default(), 0)
}

/// [`self_const`] for `goal`'s trait arguments at impl condition nesting
/// `depth`.
fn self_const_at(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    (trait_def, self_ty): (u32, TyId),
    goal: Goal<'_>,
    depth: u32,
) -> bool {
    let traits = &typed.traits;
    // `Destruct` is built in: a type other than a parameter, projection
    // or opaque type holds as its parts do, an aggregate's fields taken
    // to hold (as [`bound_error`] holds a concrete subject without impls;
    // rustc's `evaluate_host_effect_for_destruct_goal`; PA32 core's
    // `Ord for NonZero<T>` under `T: [const] Destruct` at `usize`).
    if traits.lang_of(trait_def) == Some(super::traits::Lang::Destruct) {
        match typed.types.kind(self_ty) {
            TyKind::Tuple(list) => {
                return typed
                    .types
                    .list(list)
                    .iter()
                    .all(|&t| self_const_at(k, typed, owner, (trait_def, t), goal, depth));
            }
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => {
                return self_const_at(k, typed, owner, (trait_def, elem), goal, depth);
            }
            TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {}
            _ => return true,
        }
    }
    // rustc's own `Copy`, `Clone` and `TrivialClone` of a tuple are
    // const as its elements' are (PA33: core's `clone_from_slice` of
    // `(u32, u8)` elements).
    if matches!(
        traits.lang_of(trait_def),
        Some(
            super::traits::Lang::Copy
                | super::traits::Lang::Clone
                | super::traits::Lang::TrivialClone
        )
    ) && let TyKind::Tuple(list) = typed.types.kind(self_ty)
    {
        return typed
            .types
            .list(list)
            .iter()
            .all(|&t| self_const_at(k, typed, owner, (trait_def, t), goal, depth + 1));
    }
    // An opaque type meets its own `[const]` bounds (rustc's const
    // conditions of its item bounds, which its defining call proved).
    if let TyKind::Opaque { id, .. } = typed.types.kind(self_ty)
        && typed.opaques.decls.get(id as usize).is_some_and(|d| {
            d.const_traits
                .iter()
                .any(|&t| const_through(k, typed, t, trait_def))
        })
    {
        return true;
    }
    // A concrete type's impls of the trait, every one const with its
    // `[const]` conditions holding (rustc's const conditions of the
    // impl); so a type with parameters under a concrete head that has
    // impls of the trait (PA32 core `array::IntoIter::unsize`'s
    // `self.inner.deref()` for a `ManuallyDrop<PolymorphicIter<
    // [MaybeUninit<T>; N]>>`, probes `student.tests/pa32/loop177/
    // constimpl`).
    // A where-clause is preferred to impls (rustc's param-env candidates:
    // core's `BitOrAssign for NonZero<T>` under `Self: [const] BitOr<Output
    // = Self>`, which a blanket `BitOr<NonZero<T>> for T` would also
    // match; `i8::truncate` under `Self: [const] TruncateTarget<Target>`).
    let concrete = !typed.types.has_params(self_ty);
    if owner != NONE && own_bound(k, typed, owner, (trait_def, self_ty)) {
        return true;
    }
    if concrete
        || !matches!(
            typed.types.kind(self_ty),
            TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
        )
    {
        let candidates = candidate_impls(k, typed, owner, (trait_def, self_ty), goal);
        let headed = || {
            candidates
                .iter()
                .any(|&c| traits.impls[c as usize].tref.def == trait_def)
        };
        if concrete || headed() {
            return all_const(
                k,
                typed,
                owner,
                (trait_def, self_ty),
                (&candidates, goal),
                depth,
            );
        }
    }
    if owner == NONE {
        return false;
    }
    // A projection meets a `[const]` item bound of its associated type
    // (`type TT: [const] T2`) when its own trait reference is const in the
    // context (rustc's const conditions of an alias's item bounds; PA32
    // core's `residual_into_try_type`, probes `student.tests/pa32/
    // loop177/try/`).
    if let TyKind::Projection {
        def: assoc,
        owner: parent,
        targs,
        ..
    } = typed.types.kind(self_ty)
    {
        let (a, b) = traits.pred_range.get(&assoc).copied().unwrap_or((0, 0));
        let bound = (a..b).any(|p| {
            let pred = traits.preds[p as usize];
            let subject = typed
                .types
                .list(pred.tref.targs)
                .first()
                .map(|&t| typed.types.kind(t));
            matches!(subject, Some(TyKind::Projection { def, .. }) if def == assoc)
                && pred_constness(k, typed, p) != BOUND_PLAIN
                && const_through(k, typed, pred.tref.def, trait_def)
        });
        return bound
            && typed.types.list(targs).first().is_some_and(|&subject| {
                self_const_at(k, typed, owner, (parent, subject), Goal::default(), depth)
            });
    }
    // A const trait's provided member: its `Self` is `[const]`.
    if let Some(&t) = traits.member_of.get(&owner) {
        let decl = &traits.decls[t as usize];
        if traits.const_items.contains_key(&decl.def)
            && decl.self_term == self_ty
            && const_through(k, typed, decl.def, trait_def)
        {
            return true;
        }
    }
    if own_bound(k, typed, owner, (trait_def, self_ty)) {
        return true;
    }
    // A parameter is const by the blanket impls whose where-clauses may
    // hold (rustc's selection: core's `SpecArrayEq<U, N> for T` under `T:
    // [const] PartialEq<U>`, its `BytewiseEq` specialization ruled out).
    if !matches!(typed.types.kind(self_ty), TyKind::Param { .. }) {
        return false;
    }
    let candidates = candidate_impls(k, typed, owner, (trait_def, self_ty), goal);
    all_const(
        k,
        typed,
        owner,
        (trait_def, self_ty),
        (&candidates, goal),
        depth,
    )
}

/// The impls of `trait_def` that may apply to `self_ty` and `goal`'s
/// arguments in `owner`'s context ([`may_match`],
/// [`conditions_may_hold`]).
fn candidate_impls(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    (trait_def, self_ty): (u32, TyId),
    goal: Goal<'_>,
) -> crate::short::Short<u32, 8> {
    let mut candidates = typed.traits.candidates(&typed.types, trait_def, self_ty);
    candidates.retain(|&c| {
        may_match(typed, c, self_ty, goal) && conditions_may_hold(k, typed, owner, c, self_ty)
    });
    candidates
}

/// Whether some impl is a candidate and every one is a const impl of
/// `trait_def` whose conditions hold ([`impl_conditions`]).
fn all_const(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    (trait_def, self_ty): (u32, TyId),
    (candidates, goal): (&[u32], Goal<'_>),
    depth: u32,
) -> bool {
    let traits = &typed.traits;
    !candidates.is_empty()
        && candidates.iter().all(|&c| {
            let i = &traits.impls[c as usize];
            i.tref.def == trait_def
                && traits.const_items.contains_key(&i.self_def)
                && impl_conditions(k, typed, owner, (c, self_ty), goal, depth)
        })
}

/// Whether a bound of item `owner`, then of its impl, makes `self_ty:
/// const trait_def` hold: a `[const]` (or `const`) one through `[const]`
/// supertraits, any through `const` ones ([`reaches`]).
fn own_bound(k: &Crate, typed: &Typed, owner: u32, (trait_def, self_ty): (u32, TyId)) -> bool {
    let traits = &typed.traits;
    owner_ranges(typed, owner)
        .into_iter()
        .flat_map(|(a, b)| a..b)
        .any(|p| {
            let pred = traits.preds[p as usize];
            typed.types.list(pred.tref.targs).first() == Some(&self_ty)
                && reaches(
                    k,
                    typed,
                    pred.tref.def,
                    trait_def,
                    Some(pred_constness(k, typed, p) != BOUND_PLAIN),
                )
        })
}

/// The predicate ranges of item `owner`, then of its impl (a trait
/// impl's or an inherent `const impl`'s).
fn owner_ranges(typed: &Typed, owner: u32) -> [(u32, u32); 2] {
    let traits = &typed.traits;
    let own = traits.pred_range.get(&owner).copied().unwrap_or((0, 0));
    let impl_def = traits
        .impl_member
        .get(&owner)
        .map(|&at| traits.impls[at as usize].self_def);
    let of_impl = impl_def.or_else(|| traits.const_inherent.get(&owner).copied());
    [
        own,
        of_impl
            .and_then(|d| traits.pred_range.get(&d).copied())
            .unwrap_or((0, 0)),
    ]
}

/// Whether impl `at`'s `[const]` (and `const`) bounds on its parameters
/// hold for `self_ty` in `owner`'s const context: each parameter as
/// `self_ty` binds it in the impl's `Self` ([`bind_template`]). Nesting
/// past 64 impls holds nothing.
fn impl_conditions(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    (at, self_ty): (u32, TyId),
    goal: Goal<'_>,
    depth: u32,
) -> bool {
    let traits = &typed.traits;
    let decl = &traits.impls[at as usize];
    let (a, b) = traits
        .pred_range
        .get(&decl.self_def)
        .copied()
        .unwrap_or((0, 0));
    let conditional = (a..b).filter(|&p| pred_constness(k, typed, p) != BOUND_PLAIN);
    let mut conditions = conditional.peekable();
    if conditions.peek().is_none() {
        return true;
    }
    if depth >= 64 {
        return false;
    }
    let Some(&template) = typed.types.list(decl.tref.targs).first() else {
        return true;
    };
    let mut binds = Vec::new();
    if !bind_template(&typed.types, template, self_ty, &mut binds) {
        return true;
    }
    for (&a, &b) in typed.types.list(decl.tref.targs)[1..].iter().zip(goal.args) {
        bind_parts(&typed.types, (a, b), goal.binds, &mut binds);
    }
    conditions.all(|p| {
        let pred = traits.preds[p as usize];
        let Some(&subject) = typed.types.list(pred.tref.targs).first() else {
            return true;
        };
        let goal = Goal {
            args: &typed.types.list(pred.tref.targs)[1..],
            binds: &binds,
        };
        match binds.iter().find(|b| b.0 == subject) {
            Some(&(_, actual)) => {
                self_const_at(k, typed, owner, (pred.tref.def, actual), goal, depth + 1)
            }
            None => true,
        }
    })
}

/// Whether impl `c`'s `Self` template may match `ty`, whose parameters
/// are rigid (rustc's unification): its parameters bind anything and a
/// projection or opaque part of `ty` may normalize to anything, but
/// otherwise the heads agree, through applications, references,
/// pointers, arrays, slices and tuples (PA32: a non-const `PartialEq for
/// [u8; K]` is no candidate for `[T; N]`). The impl's trait arguments
/// match `goal`'s, substituted (core's `SliceIndex<ByteStr> for
/// IndexRange` is no candidate for `SliceIndex<[T]>`).
fn may_match(typed: &Typed, c: u32, ty: TyId, goal: Goal<'_>) -> bool {
    let types = &typed.types;
    let targs = types.list(typed.traits.impls[c as usize].tref.targs);
    let Some(&template) = targs.first() else {
        return true;
    };
    let mut stack = Short::<_, 16>::of(&[(template, ty, false)], (template, ty, false));
    stack.extend(
        targs[1..]
            .iter()
            .zip(goal.args)
            .map(|(&a, &b)| (a, b, true)),
    );
    while let Some((a, mut b, mut subst)) = stack.pop() {
        if subst && let Some(&(_, actual)) = goal.binds.iter().find(|x| x.0 == b) {
            (b, subst) = (actual, false);
        }
        if a == b {
            continue;
        }
        let zip =
            |stack: &mut Short<(TyId, TyId, bool), 16>, x: super::ty::List, y: super::ty::List| {
                let (x, y) = (types.list(x), types.list(y));
                stack.extend(x.iter().zip(y).map(|(&a, &b)| (a, b, subst)));
                x.len() == y.len()
            };
        let agree = match (types.kind(a), types.kind(b)) {
            (TyKind::Param { .. } | TyKind::ConstParam { .. }, _)
            | (_, TyKind::Projection { .. } | TyKind::Opaque { .. }) => true,
            (_, TyKind::Param { .. } | TyKind::ConstParam { .. })
            | (TyKind::Prim(_) | TyKind::ConstValue { .. }, _) => false,
            (
                TyKind::Adt {
                    def: d, targs: x, ..
                },
                TyKind::Adt {
                    def: e, targs: y, ..
                },
            ) => d == e && zip(&mut stack, x, y),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => zip(&mut stack, x, y),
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
            ) => {
                stack.push((x, y, subst));
                m == n
            }
            (TyKind::Slice(x), TyKind::Slice(y))
            | (TyKind::ArrayN { elem: x, .. }, TyKind::Array { elem: y, .. }) => {
                stack.push((x, y, subst));
                true
            }
            (
                TyKind::Array {
                    elem: x,
                    len_lo,
                    len_hi,
                },
                TyKind::Array {
                    elem: y,
                    len_lo: l,
                    len_hi: h,
                },
            ) => {
                stack.push((x, y, subst));
                (len_lo, len_hi) == (l, h)
            }
            (TyKind::ArrayN { elem: x, len }, TyKind::ArrayN { elem: y, len: n }) => {
                stack.extend([(x, y, subst), (len, n, subst)]);
                true
            }
            (TyKind::Array { elem: x, .. }, TyKind::ArrayN { elem: y, len }) => {
                stack.push((x, y, subst));
                !matches!(types.kind(len), TyKind::ConstParam { .. })
            }
            (x, y) => std::mem::discriminant(&x) == std::mem::discriminant(&y),
        };
        if !agree {
            return false;
        }
    }
    true
}

/// Binds the parameters of impl `Self` template `template` to the parts
/// of `ty` in their places (`binds`: `(parameter, actual)`), structurally
/// through applications, references, pointers, arrays, slices and
/// tuples; other parts are taken as matching. `false` when a part
/// differs in kind.
fn bind_template(
    types: &super::ty::Types,
    template: TyId,
    ty: TyId,
    binds: &mut Vec<(TyId, TyId)>,
) -> bool {
    bind_parts(types, (template, ty), &[], binds)
}

/// [`bind_template`] for a `ty` over the parameters `outer` substitutes
/// (`(parameter, actual)`: a goal's trait argument, PA32 core's `&&[T]:
/// PartialOrd<&&[T]>` binds `PartialOrd<&B> for &A`'s `B`).
fn bind_parts(
    types: &super::ty::Types,
    (template, ty): (TyId, TyId),
    outer: &[(TyId, TyId)],
    binds: &mut Vec<(TyId, TyId)>,
) -> bool {
    let mut stack = Short::<_, 16>::of(
        &[(template, ty, !outer.is_empty())],
        (template, ty, !outer.is_empty()),
    );
    while let Some((a, mut b, mut subst)) = stack.pop() {
        if subst && let Some(&(_, actual)) = outer.iter().find(|x| x.0 == b) {
            (b, subst) = (actual, false);
        }
        if !types.has_params(a) {
            continue;
        }
        let zip =
            |stack: &mut Short<(TyId, TyId, bool), 16>, x: super::ty::List, y: super::ty::List| {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .zip(types.list(y))
                        .map(|(&a, &b)| (a, b, subst)),
                );
            };
        match (types.kind(a), types.kind(b)) {
            (TyKind::Param { .. }, _) => {
                if !binds.iter().any(|x| x.0 == a) {
                    binds.push((a, b));
                }
            }
            (
                TyKind::Adt {
                    def: d, targs: x, ..
                },
                TyKind::Adt {
                    def: e, targs: y, ..
                },
            ) if d == e => zip(&mut stack, x, y),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => zip(&mut stack, x, y),
            (TyKind::Reference { referent: x, .. }, TyKind::Reference { referent: y, .. })
            | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y))
            | (
                TyKind::Array { elem: x, .. } | TyKind::ArrayN { elem: x, .. },
                TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. },
            ) => stack.push((x, y, subst)),
            (x, y) if std::mem::discriminant(&x) != std::mem::discriminant(&y) => return false,
            _ => {}
        }
    }
    true
}

/// The error of the first of function item `callee`'s own `const`
/// bounds, and in a const context (`in_const`) its `[const]` bounds,
/// that does not hold at a call in `owner`'s context ([`NONE`]: a
/// constant initializer), if any: each subject must be `const Trait`
/// ([`self_const`], else [`UNPROVEN`]); a concrete subject without
/// impls of the trait (a built-in one: `Destruct`) holds, and a function
/// item, pointer or closure meets a source callable trait's bound when
/// it is a `const fn` item ([`super::callsource::builtin_const`], else
/// [`super::callsource::const_bound_message`]; PA32).
pub fn bound_error(
    k: &Crate,
    typed: &Typed,
    owner: u32,
    callee: TyId,
    in_const: bool,
) -> Option<&'static str> {
    if callee == NONE {
        return None;
    }
    let TyKind::FnItem { def, targs, .. } = typed.types.kind(callee) else {
        return None;
    };
    let traits = &typed.traits;
    // An inherent `const impl`'s member owes its impl's bounds too.
    let range = |owner: Option<&u32>| {
        owner
            .and_then(|o| traits.pred_range.get(o))
            .map_or(0..0, |&(a, b)| a..b)
    };
    let preds = range(traits.const_inherent.get(&def)).chain(range(Some(&def)));
    let targs = typed.types.list(targs);
    let params = typed.params_of(def);
    preds.into_iter().find_map(|at| {
        let constness = pred_constness(k, typed, at);
        if constness == BOUND_PLAIN || constness == BOUND_MAYBE_CONST && !in_const {
            return None;
        }
        let pred = traits.preds[at as usize];
        let &subject = typed.types.list(pred.tref.targs).first()?;
        let &actual = params
            .iter()
            .position(|p| p.term == subject)
            .and_then(|i| targs.get(i))?;
        let callable = traits
            .lang_of(pred.tref.def)
            .and_then(super::traits::Lang::callable_kind)
            .is_some();
        if callable && let Some(holds) = super::callsource::builtin_const(k, typed, owner, actual) {
            if holds {
                return None;
            }
            let &inputs = typed.types.list(pred.tref.targs).get(1)?;
            let terms: Vec<TyId> = params.iter().map(|p| p.term).collect();
            return Some(super::callsource::const_bound_message(
                k,
                typed,
                (pred.tref.def, inputs),
                actual,
                (&terms, targs),
            ));
        }
        let builtin = !typed.types.has_params(actual)
            && traits
                .candidates(&typed.types, pred.tref.def, actual)
                .is_empty();
        let binds: Vec<(TyId, TyId)> = params
            .iter()
            .map(|p| p.term)
            .zip(targs.iter().copied())
            .collect();
        let goal = Goal {
            args: &typed.types.list(pred.tref.targs)[1..],
            binds: &binds,
        };
        (!(builtin || self_const_at(k, typed, owner, (pred.tref.def, actual), goal, 0)))
            .then_some(UNPROVEN)
    })
}

/// The types item `owner`'s own `[const]` or `const` `Destruct` bounds
/// name: a `const fn` may destroy their values (PA31), a parameter's or
/// a composite's (core's `ControlFlow::break_value` under `Self: [const]
/// Destruct`).
pub fn const_destruct_params(k: &Crate, typed: &Typed, owner: u32) -> Vec<TyId> {
    let traits = &typed.traits;
    let Some(destruct) = traits.lang_trait(super::traits::Lang::Destruct) else {
        return Vec::new();
    };
    let (a, b) = traits.pred_range.get(&owner).copied().unwrap_or((0, 0));
    (a..b)
        .filter_map(|at| {
            let pred = traits.preds[at as usize];
            let &subject = typed.types.list(pred.tref.targs).first()?;
            (pred.tref.def == destruct && pred_constness(k, typed, at) != BOUND_PLAIN)
                .then_some(subject)
        })
        .collect()
}

/// The constness of predicate `at`'s bound: a local one's as written, an
/// imported one's as its record says.
pub fn pred_constness(k: &Crate, typed: &Typed, at: u32) -> u8 {
    let pred = typed.traits.preds[at as usize];
    if pred.file == NONE || pred.node == NONE {
        return typed
            .traits
            .imported_constness
            .get(&at)
            .copied()
            .unwrap_or(BOUND_PLAIN);
    }
    match k.files[pred.file as usize]
        .ast
        .node(NodeId::from_index(pred.node))
        .kind
    {
        Kind::Bound { constness, .. } => constness,
        _ => BOUND_PLAIN,
    }
}

/// Whether any predicate has a `const` bound (else no runtime call has
/// a bound to check).
pub fn any_const_bound(k: &Crate, typed: &Typed) -> bool {
    typed
        .traits
        .imported_constness
        .values()
        .any(|&c| c == BOUND_CONST)
        || (0..typed.traits.preds.len() as u32)
            .any(|at| pred_constness(k, typed, at) == BOUND_CONST)
}

/// Whether `Self: [const] from` gives `Self: [const] to`: the same trait
/// or, transitively, a `[const]` or `const` supertrait bound.
fn const_through(k: &Crate, typed: &Typed, from: u32, to: u32) -> bool {
    reaches(k, typed, from, to, Some(true))
}

/// Whether trait `to` is `from` or, transitively, a supertrait bound of
/// it; with `constant`, whether `Self: from` (const when `constant` is
/// `Some(true)`) gives `Self: const to`: a `const` supertrait always is,
/// a `[const]` one as its subtrait is (PA32 core_arch's plain `T:
/// SimdElement` with `SimdElement: const PartialEq`).
fn reaches(k: &Crate, typed: &Typed, from: u32, to: u32, constant: Option<bool>) -> bool {
    let mut stack = vec![(from, constant.unwrap_or(true))];
    let mut seen = Vec::new();
    while let Some((t, is_const)) = stack.pop() {
        if t == to && is_const {
            return true;
        }
        if seen.contains(&(t, is_const)) {
            continue;
        }
        seen.push((t, is_const));
        let traits = &typed.traits;
        let (a, b) = traits.supers.get(&t).copied().unwrap_or((0, 0));
        let wheres = traits.where_supers.get(&t).map_or(&[][..], Vec::as_slice);
        for p in (a..b).chain(wheres.iter().copied()) {
            let next = match constant {
                None => true,
                Some(_) => match pred_constness(k, typed, p) {
                    BOUND_PLAIN => false,
                    BOUND_MAYBE_CONST => is_const,
                    _ => true,
                },
            };
            stack.push((traits.preds[p as usize].tref.def, next));
        }
    }
    false
}
