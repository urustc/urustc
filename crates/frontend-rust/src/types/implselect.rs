//! Concrete impl selection: the impl a complete trait application over
//! erased types selects and its arguments, the value an associated
//! constant use selects, the callable a trait member item resolves to,
//! and whether a candidate impl's where-clauses may hold. Associated
//! constants, size checks and monomorphization select here; bodies
//! select through [`super::solve`].

use super::conv::Conv;
use super::overlap::{HeaderMatch, impl_binds, may_match_impl, names_unbound};
use super::settled::Lifetimes;
use super::traits::{Lang, TraitRef, match_concrete, match_deferring};
use super::ty::{List, TyId, TyKind, Types};
use crate::names::{Crate, FxMap, NONE};

/// Maximum nesting depth of [`Typed::candidate_may_hold`] (deep enough for
/// long iterator adapter chains such as `Map<Map<...<vec::IntoIter<T>>>>`
/// checking `TrustedRandomAccessNoCoerce` -> `NonDrop` -> `Copy`).
const MAY_HOLD_DEPTH: u32 = 64;
/// Maximum candidate evaluations in one `may_hold` query so nested walks
/// stay strictly bounded even on diamond bounds.
const MAY_HOLD_WORK: u32 = 4096;

/// Outcome of a bounded `may_hold` evaluation, distinguishing definite
/// contradictions, active recursive cycles, proved/assumed possibilities,
/// and conservative cutoffs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MayVerdict {
    /// Definitely cannot hold (no candidate, sized mismatch, etc.).
    Impossible,
    /// Reached an active ancestor goal at stack depth `usize`: cannot prove
    /// on this recursive branch and must not be cached as a contradiction
    /// for intermediate goals.
    Cycle(usize),
    /// Holds (proved, assumed, or builtin) without hitting a cutoff.
    Possible,
    /// Conservatively kept alive due to depth, work, or incomplete header
    /// unification cutoff; never cached as settled.
    Incomplete,
}

impl MayVerdict {
    fn holds(self) -> bool {
        matches!(self, Self::Possible | Self::Incomplete)
    }

    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Impossible, _) | (_, Self::Impossible) => Self::Impossible,
            (Self::Cycle(a), Self::Cycle(b)) => Self::Cycle(a.min(b)),
            (Self::Cycle(a), _) | (_, Self::Cycle(a)) => Self::Cycle(a),
            (Self::Incomplete, _) | (_, Self::Incomplete) => Self::Incomplete,
            (Self::Possible, Self::Possible) => Self::Possible,
        }
    }

    fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Possible, _) | (_, Self::Possible) => Self::Possible,
            (Self::Incomplete, _) | (_, Self::Incomplete) => Self::Incomplete,
            (Self::Cycle(a), Self::Cycle(b)) => Self::Cycle(a.min(b)),
            (Self::Cycle(a), _) | (_, Self::Cycle(a)) => Self::Cycle(a),
            (Self::Impossible, Self::Impossible) => Self::Impossible,
        }
    }
}

/// Interned goal key within one fixed-environment [`MayHold`] walk.
type MayGoalKey = (u32, List);

/// Bounded state shared across one `may_hold` walk: optional assumptions,
/// work counter, active recursion stack, and per-goal memoization for
/// diamond predicates.
struct MayHold<'a> {
    env: Option<&'a [TraitRef]>,
    work: u32,
    multi: bool,
    active_stack: Vec<MayGoalKey>,
    memo: FxMap<MayGoalKey, bool>,
}

impl<'a> MayHold<'a> {
    fn new(env: Option<&'a [TraitRef]>) -> Self {
        Self {
            env,
            work: 0,
            multi: false,
            active_stack: Vec::new(),
            memo: FxMap::default(),
        }
    }
}

impl super::Typed {
    /// The associated equalities of impl `self_def` that fix a parameter
    /// its header left unbound in `out` (`impl<I, U> It for Flat<I> where
    /// I: It<Item = U>`), once their projection's inputs are bound: each
    /// as its value template and its projection under `out`. rustc counts
    /// such a parameter constrained; selecting the impl binds it to what
    /// the value matches in the projection's normal form.
    pub(super) fn equality_bindings(&mut self, self_def: u32, out: &[TyId]) -> Vec<(TyId, TyId)> {
        let preds: Vec<TraitRef> = self
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .filter(|p| self.traits.is_equality(p.def))
            .collect();
        let unbound = |types: &Types, t: TyId| {
            (0..out.len()).any(|i| out[i] == NONE && super::adt::mentions_param(types, t, i as u32))
        };
        let mut found = Vec::new();
        for p in preds {
            let items: Vec<TyId> = self.types.list(p.targs).to_vec();
            let Some((&value, inputs)) = items.split_last() else {
                continue;
            };
            if !unbound(&self.types, value) || inputs.iter().any(|&t| unbound(&self.types, t)) {
                continue;
            }
            let s = super::ty::Subst {
                regions: None,
                types: out,
            };
            let inputs: Vec<TyId> = inputs.iter().map(|&t| self.types.subst(t, s)).collect();
            let owner = self.traits.decls[self.traits.assoc_of[&p.def] as usize].def;
            let targs = self.types.intern_list(&inputs);
            let projection = self.types.intern(TyKind::Projection {
                def: p.def,
                owner,
                args: p.args,
                targs,
            });
            found.push((value, projection));
        }
        found
    }
}

impl super::Typed {
    /// The value a concrete use of associated constant `def` over erased
    /// arguments `args` selects: a trait declaration's impl override
    /// under the impl's arguments, or its default under the use's; an
    /// inherent constant is itself. `None` when no impl matches.
    pub fn select_const(&mut self, def: u32, args: List) -> Option<(u32, List)> {
        let Some(&t) = self.traits.member_of.get(&def) else {
            return Some((def, args));
        };
        let (imp, out) = self.const_impl(t, args)?;
        let mut own = self.traits.impls[imp as usize]
            .consts
            .iter()
            .find(|m| m.0 == def)
            .map_or(NONE, |m| m.1);
        let mut out = out;
        // A specializing impl's omitted constant is its nearest defining
        // ancestor's ([`super::specialize`]).
        if own == NONE {
            let goal: Vec<TyId> = self.types.list(args).to_vec();
            let n = self
                .params_of(self.traits.decls[t as usize].def)
                .len()
                .min(goal.len());
            if let Some((anc, anc_out)) =
                self.inherited_impl(imp, def, super::specialize::Item::Const, &goal[..n])
            {
                own = self.traits.impls[anc as usize]
                    .consts
                    .iter()
                    .find(|m| m.0 == def)
                    .map_or(NONE, |m| m.1);
                out = anc_out;
            }
        }
        if own == NONE {
            return Some((def, args));
        }
        Some((own, self.types.intern_list(&out)))
    }

    /// The impl of trait declaration `t` that a use of its constant at
    /// (erased) arguments `args` selects, with the impl's type arguments.
    pub fn const_impl(&mut self, t: u32, args: List) -> Option<(u32, Vec<TyId>)> {
        let trait_def = self.traits.decls[t as usize].def;
        let n = self.params_of(trait_def).len();
        let goal: Vec<TyId> = self.types.list(args).to_vec();
        let self_ty = *goal.first()?;
        let mut found: Vec<(u32, Vec<TyId>)> = Vec::new();
        for imp in self.traits.candidates(&self.types, trait_def, self_ty) {
            let (self_def, tref) = {
                let i = &self.traits.impls[imp as usize];
                (i.self_def, i.tref)
            };
            let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let mut out = vec![NONE; params.len()];
            let templates: Vec<TyId> = self.types.list(tref.targs).to_vec();
            if templates.len() != n
                || goal.len() < n
                || !templates
                    .iter()
                    .zip(&goal[..n])
                    .all(|(&tpl, &a)| match_concrete(&mut self.types, tpl, a, &params, &mut out))
            {
                continue;
            }
            if out.contains(&NONE) {
                self.bind_equalities(self_def, &params, &mut out);
            }
            if out.contains(&NONE) {
                continue;
            }
            found.push((imp, out));
        }
        self.pick_candidate(found)
    }

    /// The impl among header matches `found` (with their arguments) that
    /// selection takes: the only one, else the first whose where-clauses
    /// may hold (headers unify for impls their where-clauses keep
    /// disjoint: `rigid-candidate-headers`).
    fn pick_candidate(&mut self, found: Vec<(u32, Vec<TyId>)>) -> Option<(u32, Vec<TyId>)> {
        if found.len() <= 1 {
            return found.into_iter().next();
        }
        // An impl whose sized parameter would take an unsized tail does
        // not apply (`tail-overlap`).
        let found: Vec<(u32, Vec<TyId>)> = found
            .into_iter()
            .filter(|(imp, out)| {
                let self_def = self.traits.impls[*imp as usize].self_def;
                self.sized_args_hold(self_def, out)
            })
            .collect();
        if found.len() <= 1 {
            return found.into_iter().next();
        }
        // One another specializes does not apply ([`super::specialize`]),
        // unless its own where-clauses cannot hold: a child that does not
        // apply hides no parent.
        let mut found = found;
        found.retain(|(imp, out)| self.where_may_hold(*imp, out));
        self.narrow_nested(&mut found);
        if !self.traits.spec_parent.is_empty() {
            self.traits.drop_specialized(&mut found, |f| f.0);
        }
        found.into_iter().next()
    }

    /// Narrows several candidates whose where-clauses may hold to those
    /// whose nested obligations may hold too, once every impl is indexed,
    /// as rustc's evaluation of each candidate does (core: `<[u8; 8] as
    /// TryFrom<&[u8]>>` is the array impl, not the blanket `impl<T, U:
    /// Into<T>> TryFrom<U> for T`, whose `[u8; 8]: From<&[u8]>` no impl
    /// gives). Keeps them all when none passes.
    fn narrow_nested(&mut self, found: &mut Vec<(u32, Vec<TyId>)>) {
        if found.len() <= 1 || !self.traits.all_indexed {
            return;
        }
        let keep: Vec<bool> = found
            .iter()
            .map(|(imp, out)| self.where_may_hold_under(*imp, out, &[]))
            .collect();
        if keep.iter().any(|&k| k) {
            let mut at = 0;
            found.retain(|_| {
                at += 1;
                keep[at - 1]
            });
        }
    }

    /// Whether impl `imp`'s where-clauses under its arguments `args` may
    /// hold without assumptions: none names a type parameter, and the
    /// user-trait ones may hold ([`Self::where_may_hold`]). A type
    /// alias's `<W<T> as A>::Out` stays rigid for `impl<T: Copy> A for
    /// W<T>` (`structured-identity-result`, `r1`, `r5`).
    pub(super) fn where_closed(&mut self, imp: u32, args: &[TyId]) -> bool {
        let self_def = self.traits.impls[imp as usize].self_def;
        // A built-in bound (`T: Copy`, `T: Clone`) on an impl parameter
        // bound to a type naming the goal's parameters.
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        for (&pdef, &arg) in params.iter().zip(args) {
            if self.param_caps.contains_key(&pdef) && self.types.has_params(arg) {
                return false;
            }
        }
        if let Some(&(start, end)) = self.traits.pred_range.get(&self_def) {
            for at in start..end {
                let p = self.traits.preds[at as usize].tref;
                let items: Vec<TyId> = self.types.list(p.targs).to_vec();
                for t in items {
                    let t = self.types.subst(
                        t,
                        super::ty::Subst {
                            regions: None,
                            types: args,
                        },
                    );
                    if self.types.has_params(t) {
                        return false;
                    }
                }
            }
        }
        self.where_may_hold(imp, args)
    }

    /// Whether impl `imp`'s user-trait where-clauses under its arguments
    /// `args` may hold: an impl of each one's trait may match it.
    pub(super) fn where_may_hold(&mut self, imp: u32, args: &[TyId]) -> bool {
        let mut cx = MayHold::new(None);
        self.where_may_hold_at(imp, args, 0, &mut cx).holds()
    }

    /// [`Self::where_may_hold`] under the known assumptions `env`: once
    /// every impl is indexed, a source impl's own where-clauses are
    /// consulted too, as rustc's evaluation of a candidate's nested
    /// obligations does (core: `&'a mut [T; N]: Iterator` fails through
    /// `impl<I: Iterator + ?Sized> Iterator for &mut I`, so the blanket
    /// `impl<I: Iterator> IntoIterator for I` gives no `<&'a mut [T; N]
    /// as IntoIterator>::Item`), unless an assumption of the nested
    /// goal's trait may give it.
    pub(super) fn where_may_hold_under(
        &mut self,
        imp: u32,
        args: &[TyId],
        env: &[TraitRef],
    ) -> bool {
        let mut cx = MayHold::new(Some(env));
        self.where_may_hold_at(imp, args, 0, &mut cx).holds()
    }

    /// Whether a `no_core` crate's builtin language trait `trait_def`
    /// holds for `self_ty` (no impl declares them): `sized` for the sized
    /// types, `meta_sized`, `pointee_sized`, `destruct`, `pointee_trait`
    /// and `discriminant_kind` for any, `tuple_trait` for the tuples and
    /// `fn_ptr_trait` for the function pointers. `None` for another
    /// trait.
    pub(super) fn builtin_lang_holds(&self, trait_def: u32, self_ty: TyId) -> Option<bool> {
        // A generated body's traits.
        if let Some(holds) = self.generated_holds(trait_def, self_ty) {
            return Some(holds);
        }
        Some(match self.traits.lang_of(trait_def)? {
            Lang::Sized => self.types.is_sized(self_ty),
            Lang::Tuple => matches!(self.types.kind(self_ty), TyKind::Tuple(_)),
            Lang::FnPtr => matches!(self.types.kind(self_ty), TyKind::Function { .. }),
            Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind => true,
            _ => return None,
        })
    }

    /// A parameter `args` leaves unbound ([`NONE`]: a goal's parameter
    /// meets the header's as a wildcard) may be anything, so only the
    /// where-clauses that name none are consulted (alloc's `impl<I,
    /// A: Allocator> IntoIterator for Box<[I], A>` beside core's blanket
    /// `impl<I: Iterator> IntoIterator for I`: `Box<[I], A>: Iterator`
    /// fails through `impl<I: Iterator + ?Sized, A: Allocator> Iterator
    /// for Box<I, A>`'s `[I]: Iterator`, whatever `A` is).
    fn where_may_hold_at(
        &mut self,
        imp: u32,
        args: &[TyId],
        depth: u32,
        cx: &mut MayHold<'_>,
    ) -> MayVerdict {
        let self_def = self.traits.impls[imp as usize].self_def;
        if !self.callables_may_hold(self_def, args) {
            return MayVerdict::Impossible;
        }
        let Some(&(start, end)) = self.traits.pred_range.get(&self_def) else {
            return MayVerdict::Possible;
        };
        if end.saturating_sub(start) > 1 {
            cx.multi = true;
        }
        let mut acc = MayVerdict::Possible;
        for at in start..end {
            let clause = self.traits.preds[at as usize].tref;
            let v = self.clause_may_hold_in(imp, clause, args, depth, cx);
            acc = acc.and(v);
            if acc == MayVerdict::Impossible {
                return MayVerdict::Impossible;
            }
        }
        acc
    }

    /// Whether where-clause `clause` of impl `imp` under its arguments
    /// `args` may hold ([`Self::where_may_hold_at`]).
    pub(super) fn clause_may_hold(
        &mut self,
        imp: u32,
        clause: TraitRef,
        args: &[TyId],
        depth: u32,
        env: Option<&[TraitRef]>,
    ) -> bool {
        let mut cx = MayHold::new(env);
        self.clause_may_hold_in(imp, clause, args, depth, &mut cx)
            .holds()
    }

    fn clause_may_hold_in(
        &mut self,
        imp: u32,
        clause: TraitRef,
        args: &[TyId],
        depth: u32,
        cx: &mut MayHold<'_>,
    ) -> MayVerdict {
        if self.traits.is_equality(clause.def) {
            return match self.equality_may_hold(imp, clause, args) {
                true => MayVerdict::Possible,
                false => MayVerdict::Impossible,
            };
        }
        let items: Vec<TyId> = self.types.list(clause.targs).to_vec();
        if args.contains(&NONE) && items.iter().any(|&t| names_unbound(&self.types, t, args)) {
            return MayVerdict::Possible;
        }
        let under = super::ty::Subst {
            regions: None,
            types: args,
        };
        let goal: Vec<TyId> = (items.into_iter())
            .map(|t| {
                let t = self.types.subst(t, under);
                self.settled(t)
            })
            .collect();
        self.goal_may_hold_in(clause.def, &goal, depth, cx)
    }

    /// Type `t` of a candidate's condition with its projections
    /// normalized once it names no parameter and every impl is indexed:
    /// `I::Item: Shape` at `I = Bytes` asks about `u8`. A condition met
    /// while one is normalized keeps its projections and may hold
    /// ([`Self::equality_may_hold`]'s bound on the recursion), as does one
    /// past the recursion limit.
    pub(super) fn settled(&mut self, t: TyId) -> TyId {
        let types = &self.types;
        if !types.has_projections(t)
            || types.has_params(t)
            || self.equality_probe
            || !self.traits.all_indexed
        {
            return t;
        }
        self.equality_probe = true;
        let outer = std::mem::replace(&mut self.normalize_overflow, false);
        let normal = self.normalize(t);
        let overflow = std::mem::replace(&mut self.normalize_overflow, outer);
        self.equality_probe = false;
        if overflow { t } else { normal }
    }

    /// Whether impl `self_def`'s callable bounds under its arguments
    /// `args` may hold: only a safe Rust function, a closure, a callable
    /// object and a reference to a callable (`&F` by `F: Fn`, `&mut F` by
    /// `F: FnMut`) are callable, of the bound's input count
    /// (`callback-results/binding`: `(P, Q): Parser` is the pair's impl,
    /// not `impl<F: FnMut(&mut I) -> O> Parser for F`).
    pub(super) fn callables_may_hold(&mut self, self_def: u32, args: &[TyId]) -> bool {
        let Some(count) = self.impl_callables.get(&self_def).map(Vec::len) else {
            return true;
        };
        (0..count).all(|at| {
            let c = self.impl_callables[&self_def][at];
            if names_unbound(&self.types, c.subject, args) {
                return true;
            }
            let s = super::ty::Subst {
                regions: None,
                types: args,
            };
            let (mut kind, mut subject) = (c.kind, self.types.subst(c.subject, s));
            while let TyKind::Reference {
                mutable, referent, ..
            } = self.types.kind(subject)
            {
                if mutable && kind == 0 {
                    return false;
                }
                (kind, subject) = (u8::from(mutable), referent);
            }
            match self.types.kind(subject) {
                TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => true,
                TyKind::FnItem { .. } | TyKind::Function { .. } | TyKind::Closure { .. } => {
                    let Some(sig) = self.signature_given(kind, subject, false) else {
                        return true;
                    };
                    match (self.types.kind(sig), self.types.kind(c.sig)) {
                        (
                            TyKind::Function {
                                is_unsafe,
                                c_abi,
                                params: given,
                                ..
                            },
                            TyKind::Function { params, .. },
                        ) => {
                            let count = |l: List| self.types.list(l).len();
                            !is_unsafe && c_abi == Conv::Rust && count(given) == count(params)
                        }
                        _ => true,
                    }
                }
                TyKind::Dynamic { .. } => (0..=kind).any(|k| {
                    let def = self.types.fn_traits + 3 * u32::from(k);
                    self.object_meets_auto(def, subject)
                }),
                _ => false,
            }
        })
    }

    /// Whether trait `def`'s goal `goal` (its type arguments, `Self`
    /// first) may hold: a builtin candidate, an assumption of `env` or an
    /// impl whose own where-clauses may.
    pub(crate) fn goal_may_hold(
        &mut self,
        def: u32,
        goal: &[TyId],
        depth: u32,
        env: Option<&[TraitRef]>,
    ) -> bool {
        let mut cx = MayHold::new(env);
        self.goal_may_hold_in(def, goal, depth, &mut cx).holds()
    }

    fn goal_may_hold_in(
        &mut self,
        def: u32,
        goal: &[TyId],
        depth: u32,
        cx: &mut MayHold<'_>,
    ) -> MayVerdict {
        let env = cx.env;
        // A parameter or projection `Self` may be anything.
        let Some(&first) = goal.first() else {
            return MayVerdict::Possible;
        };
        if matches!(
            self.types.kind(first),
            TyKind::Param { .. } | TyKind::Projection { .. }
        ) {
            return MayVerdict::Possible;
        }
        // So may an opaque `Self` its bounds name.
        if matches!(self.types.kind(first), TyKind::Opaque { .. })
            && self.opaque_bounds_name(first, def)
        {
            return MayVerdict::Possible;
        }
        if !goal.contains(&NONE) && self.types.is_known(def, goal, Lifetimes::Ignored) {
            return MayVerdict::Possible;
        }
        // An auto trait is met by structure (coinductively across cycles),
        // which decides no candidate of a body's: coherence tells no
        // headers apart by it, and the goal is the selected
        // implementation's requirement at the use.
        if self.traits.is_auto(def) {
            return match env.is_some() || self.auto_holds(def, first, depth) {
                true => MayVerdict::Possible,
                false => MayVerdict::Impossible,
            };
        }
        // A builtin language trait holds by its rule (a source core's
        // `impl<T: PointeeSized> BuiltinDeref for *const T` at `u32`).
        if let Some(holds) = self.builtin_lang_holds(def, first) {
            return match holds {
                true => MayVerdict::Possible,
                false => MayVerdict::Impossible,
            };
        }
        // So may a callable trait of a built-in callable, which no
        // impl declares (core's `impl<I: Iterator, P> Iterator for
        // TakeWhile<I, P> where P: FnMut(&I::Item) -> bool` for a
        // closure `P`; its goal is proved at the use,
        // [`Body::source_callable_outcome`]).
        if self.traits.lang_of(def).is_some_and(Lang::is_callable)
            && matches!(
                self.types.kind(first),
                TyKind::Closure { .. } | TyKind::FnItem { .. } | TyKind::Function { .. }
            )
        {
            return MayVerdict::Possible;
        }
        if let Some(w) = &mut self.wanted_traits
            && !w.contains(&def)
        {
            w.push(def);
        }
        // The library's primitive operator implementations (`impl<T:
        // Add<Output = T>> Add for W<T>` for `<W<u8> as Add>::Output`).
        if let Some(t) = self.library_traits.get(&def).copied()
            && matches!(self.types.kind(first), TyKind::Prim(_))
            && super::libtraits::primitive_op_output(
                &self.types,
                t.kind,
                first,
                (t.rhs != NONE).then(|| goal.get(1).copied()).flatten(),
            )
            .is_some()
        {
            return MayVerdict::Possible;
        }
        // So do its comparison implementations over a type whose
        // structure decides them (`impl<T: PartialOrd> Add for W<T>`
        // at `u8`).
        if let Some(t) = self.library_traits.get(&def).copied()
            && let crate::names::library::LibTraitKind::Cmp(bit) = t.kind
            && goal.get(1).is_none_or(|&r| r == first)
        {
            use crate::names::library::{CMP_EQ, CMP_PARTIAL_EQ, CMP_PARTIAL_ORD};
            let flag = match bit {
                CMP_PARTIAL_EQ => super::adt::PARTIAL_EQ,
                CMP_EQ => super::adt::EQ,
                CMP_PARTIAL_ORD => super::adt::PARTIAL_ORD,
                _ => super::adt::ORD,
            };
            if self.adts.implements_cmp(&self.types, first, flag, &[]) {
                return MayVerdict::Possible;
            }
        }
        if let Some(env) = env
            && goal.iter().any(|&t| self.types.has_params(t))
            && env.iter().any(|a| {
                let types = &self.types;
                let x = types.list(a.targs);
                a.def == def
                    && x.len() == goal.len()
                    && x.iter().zip(goal).all(|(&l, &r)| {
                        (depth > 0
                            && (types.has_projections(l) || types.has_projections(r))
                            && !self.rigid_apart(l, r, env))
                            || super::assoc::same_erased(types, l, r)
                    })
            })
        {
            return MayVerdict::Possible;
        }
        // An object meets its principal's closure (rustc's object
        // candidate: `impl<T: ?Sized + Debug> Debug for &T` at `T =
        // dyn Debug`).
        if matches!(self.types.kind(first), TyKind::Dynamic { .. })
            && self.object_meets_auto(def, first)
        {
            return MayVerdict::Possible;
        }
        // rustc's own `Copy`, `Clone` and `TrivialClone` of a tuple or
        // function (`copy_clone_conditions`; alloc's `impl<T: Clone +
        // IsZero> SpecFromElem for T` at `(usize, u32)`).
        if let Some(verdict) = self.builtin_clone_may_hold(def, first, depth, cx) {
            return verdict;
        }
        // Each level of `Chain<Chain<Chain<A, B>, C>, D>: Iterator` asks
        // about those below it, and each step of its normal form again.
        // (Without assumptions, an auto trait's condition may wait for a
        // structure that is not stated yet; closed assumptions are excluded.)
        let judging = self.equality_probe;
        let levels = MAY_HOLD_DEPTH.saturating_sub(depth);
        let kept = env.is_some()
            && !env.is_some_and(|e| e.iter().any(|a| self.types.is_closed_assumption(a)))
            && self.keeps_answers()
            && (goal.iter()).all(|&t| t != NONE && self.types.is_steady(t));
        if kept && let Some(raw) = self.types.known_may_raw(def, goal, levels, judging) {
            return if raw < 0 {
                MayVerdict::Impossible
            } else if raw > MAY_HOLD_DEPTH as i8 + 1 {
                MayVerdict::Possible
            } else {
                MayVerdict::Incomplete
            };
        }
        let candidates = self.traits.candidates(&self.types, def, first);
        if candidates.is_empty() {
            if kept {
                self.types.set_may(def, goal, 0, judging, false);
            }
            return MayVerdict::Impossible;
        }
        let goal_list = self.types.intern_list(goal);
        let key: MayGoalKey = (def, goal_list);
        if !cx.memo.is_empty()
            && let Some(&cached) = cx.memo.get(&key)
        {
            return match cached {
                true => MayVerdict::Possible,
                false => MayVerdict::Impossible,
            };
        }
        if let Some(pos) = cx.active_stack.iter().position(|&k| k == key) {
            return MayVerdict::Cycle(pos);
        }
        let own_pos = cx.active_stack.len();
        cx.active_stack.push(key);
        let mut verdict = MayVerdict::Impossible;
        for &c in candidates.iter() {
            let v = self.candidate_may_hold(c, goal, depth, cx);
            verdict = verdict.or(v);
            if verdict == MayVerdict::Possible {
                break;
            }
        }
        cx.active_stack.pop();
        match verdict {
            MayVerdict::Possible => {
                if own_pos > 0 || cx.multi {
                    cx.memo.insert(key, true);
                }
                if kept {
                    self.types
                        .set_may(def, goal, MAY_HOLD_DEPTH + 1, judging, true);
                }
                MayVerdict::Possible
            }
            MayVerdict::Impossible => {
                if own_pos > 0 || cx.multi {
                    cx.memo.insert(key, false);
                }
                if kept {
                    self.types.set_may(def, goal, 0, judging, false);
                }
                MayVerdict::Impossible
            }
            MayVerdict::Incomplete => {
                if kept && cx.work < MAY_HOLD_WORK {
                    self.types.set_may(def, goal, levels, judging, true);
                }
                MayVerdict::Incomplete
            }
            MayVerdict::Cycle(min_pos) => {
                // If every cycle reached leaned only on this goal itself
                // (not an enclosing ancestor), this inductive goal has no
                // non-cyclic proof; otherwise propagate the ancestor cycle
                // without poisoning memoization.
                if min_pos >= own_pos {
                    if kept {
                        self.types.set_may(def, goal, 0, judging, false);
                    }
                    MayVerdict::Impossible
                } else {
                    MayVerdict::Cycle(min_pos)
                }
            }
        }
    }

    /// Whether assumption type `l` is a rigid projection of a parameter
    /// (`S::Iter`), which no assumption of `env` equates, and so not the
    /// type `r` of another kind: `S::Iter: Iterator` gives no `Map<S>:
    /// Iterator` (litemap's `impl<S: Store> IntoIterator for &mut Map<S>`
    /// beside the blanket `impl<I: Iterator> IntoIterator for I`).
    fn rigid_apart(&self, l: TyId, r: TyId, env: &[TraitRef]) -> bool {
        let types = &self.types;
        let mut at = l;
        while let TyKind::Projection { def, targs, .. } = types.kind(at) {
            // (An equality about another application says nothing of this
            // one: `<T::Dim as Dimension>::Pattern: IntoDimension<Dim =
            // T::Dim>` gives `<T as IntoDimension>::Dim` no value.)
            let own = types.list(targs);
            let decided = |a: &TraitRef| {
                a.def == def
                    && (types.list(a.targs).split_last()).is_some_and(|(_, inputs)| {
                        inputs.len() == own.len()
                            && (inputs.iter().zip(own))
                                .all(|(&x, &y)| super::assoc::same_erased(types, x, y))
                    })
            };
            if env.iter().any(decided) {
                return false;
            }
            match types.list(targs).first() {
                Some(&inner) => at = inner,
                None => return false,
            }
        }
        at != l
            && matches!(types.kind(at), TyKind::Param { .. })
            && !matches!(
                types.kind(r),
                TyKind::Projection { .. } | TyKind::Param { .. } | TyKind::Opaque { .. }
            )
    }

    /// Whether `ty` may meet a source core's `Copy`, `Clone` or
    /// `TrivialClone` (`def`) by rustc's built-in rule: a function item or
    /// pointer always, a tuple as each element may (by the rule or an
    /// impl), a closure as each capture may (`vec![c].clone()` selects
    /// among alloc's specialized impls by it), before they are known too.
    /// `None` for another trait or type.
    fn builtin_clone_may_hold(
        &mut self,
        def: u32,
        ty: TyId,
        depth: u32,
        cx: &mut MayHold<'_>,
    ) -> Option<MayVerdict> {
        if !matches!(
            self.traits.lang_of(def),
            Some(Lang::Copy | Lang::Clone | Lang::TrivialClone)
        ) {
            return None;
        }
        let items: Vec<TyId> = match self.types.kind(ty) {
            TyKind::Tuple(items) => self.types.list(items).to_vec(),
            TyKind::FnItem { .. } | TyKind::Function { .. } => Vec::new(),
            TyKind::Closure { id, targs, .. } if self.types.generated(ty).is_none() => {
                if !self.types.closures[id as usize].copy_fields {
                    return Some(MayVerdict::Possible);
                }
                let captures = self.types.closure_fields(id, targs);
                self.types.list(captures).to_vec()
            }
            _ => return None,
        };
        if items.len() > 1 {
            cx.multi = true;
        }
        let mut acc = MayVerdict::Possible;
        for t in items {
            if let Some(v) = self.builtin_clone_may_hold(def, t, depth, cx) {
                acc = acc.and(v);
                if acc == MayVerdict::Impossible {
                    return Some(MayVerdict::Impossible);
                }
                continue;
            }
            if matches!(
                self.types.kind(t),
                TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }
            ) {
                continue;
            }
            let candidates = self.traits.candidates(&self.types, def, t);
            let mut item_v = MayVerdict::Impossible;
            for &c in candidates.iter() {
                let v = self.candidate_may_hold(c, &[t], depth + 1, cx);
                item_v = item_v.or(v);
                if item_v == MayVerdict::Possible {
                    break;
                }
            }
            acc = acc.and(item_v);
            if acc == MayVerdict::Impossible {
                return Some(MayVerdict::Impossible);
            }
        }
        Some(acc)
    }

    /// Whether impl `c`'s header may match `goal`, and, for a library
    /// impl, its own where-clauses may hold under the match (`&mut [u8]:
    /// Iterator` meets `impl<'a, I: Iterator + ?Sized> Iterator for &'a
    /// mut I` only if `[u8]: Iterator`, so `IntoIterator for &'a mut [T]`
    /// is the one candidate of a `for` over `&mut [u8]`, beside the
    /// blanket `impl<I: Iterator>`). A source impl's are consulted only
    /// under known assumptions `env` ([`Self::where_may_hold_under`];
    /// `rigid-candidate-headers`), or for a goal without parameters, which
    /// no assumption gives. Stops at [`MAY_HOLD_DEPTH`] or [`MAY_HOLD_WORK`],
    /// returning [`MayVerdict::Incomplete`] rather than fabricating bindings.
    fn candidate_may_hold(
        &mut self,
        c: u32,
        goal: &[TyId],
        depth: u32,
        cx: &mut MayHold<'_>,
    ) -> MayVerdict {
        let source = !self.traits.library_impls.contains_key(&c);
        let assumable = cx.env.is_none() && goal.iter().any(|&t| self.types.has_params(t));
        if depth >= MAY_HOLD_DEPTH
            || cx.work >= MAY_HOLD_WORK
            || (source && (assumable || !self.traits.all_indexed))
        {
            return match may_match_impl(&self.traits, &self.types, c, goal, &|t| t) {
                true => MayVerdict::Incomplete,
                false => MayVerdict::Impossible,
            };
        }
        cx.work += 1;
        let binds = match impl_binds(&self.traits, &self.types, c, goal, &|t| t) {
            HeaderMatch::Impossible => return MayVerdict::Impossible,
            HeaderMatch::PossibleIncomplete => return MayVerdict::Incomplete,
            HeaderMatch::Complete(binds) => binds,
        };
        let self_def = self.traits.impls[c as usize].self_def;
        let args: Vec<TyId> = self
            .params_of(self_def)
            .iter()
            .map(|p| binds.get(&p.def).copied().unwrap_or(NONE))
            .collect();
        if !self.sized_args_hold(self_def, &args) {
            return MayVerdict::Impossible;
        }
        self.where_may_hold_at(c, &args, depth + 1, cx)
    }

    /// Whether each projection part a header match set aside
    /// ([`match_deferring`]) normalizes under the impl's arguments `out`
    /// to its counterpart (rustc's normalized impl header).
    fn deferred_match(&mut self, deferred: &[(TyId, TyId)], out: &[TyId]) -> bool {
        for &(template, actual) in deferred {
            let t = self.types.subst(
                template,
                super::ty::Subst {
                    regions: None,
                    types: out,
                },
            );
            let outer = std::mem::replace(&mut self.normalize_overflow, false);
            let normal = self.normalize(t);
            let overflow = std::mem::replace(&mut self.normalize_overflow, outer);
            if overflow || !super::assoc::same_erased(&self.types, normal, actual) {
                return false;
            }
        }
        true
    }

    /// The impl of trait `trait_def` concrete trait arguments `args`
    /// select and its arguments (the impl's parameters by matching its
    /// header, an unmatched one through its equalities).
    pub fn select_concrete(&mut self, trait_def: u32, args: &[TyId]) -> Option<(u32, Vec<TyId>)> {
        let found = self.matching_impls(trait_def, args);
        self.pick_candidate(found)
    }

    /// The impls of trait `trait_def` whose headers concrete trait
    /// arguments `args` match, each with its own arguments.
    pub(super) fn matching_impls(
        &mut self,
        trait_def: u32,
        args: &[TyId],
    ) -> Vec<(u32, Vec<TyId>)> {
        let mut found: Vec<(u32, Vec<TyId>)> = Vec::new();
        let Some(&first) = args.first() else {
            return found;
        };
        let impls = self.traits.candidates(&self.types, trait_def, first);
        for imp in impls {
            let (self_def, tref) = {
                let i = &self.traits.impls[imp as usize];
                (i.self_def, i.tref)
            };
            let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let mut out = vec![NONE; params.len()];
            let templates: Vec<TyId> = self.types.list(tref.targs).to_vec();
            let mut deferred = Vec::new();
            if templates.len() != args.len()
                || !templates.iter().zip(args).all(|(&tpl, &a)| {
                    match_deferring(&mut self.types, tpl, a, &params, &mut out, &mut deferred)
                })
            {
                continue;
            }
            if out.contains(&NONE) {
                self.bind_equalities(self_def, &params, &mut out);
            }
            if out.contains(&NONE) || !self.deferred_match(&deferred, &out) {
                continue;
            }
            // An implicitly sized type parameter takes no unsized argument
            // (`impl<T: I> A for T` is no `dyn A: A`).
            let unsized_arg = self.params_of(self_def).iter().zip(&out).any(|(p, &t)| {
                !p.is_const() && !self.types.is_unsized_param(p.def) && !self.types.is_sized(t)
            });
            if unsized_arg {
                continue;
            }
            found.push((imp, out));
        }
        found
    }

    /// The callable a concrete trait member function item `item` selects:
    /// the implementing impl's member under the impl's and the member's
    /// own arguments, or the item itself for the trait's default body.
    pub fn resolve_member(&mut self, item: TyId) -> Option<TyId> {
        let TyKind::FnItem { def, targs, .. } = self.types.kind(item) else {
            return None;
        };
        let &t = self.traits.member_of.get(&def)?;
        let trait_def = self.traits.decls[t as usize].def;
        let n = self.params_of(trait_def).len();
        let args: Vec<TyId> = self.types.list(targs).to_vec();
        if args.len() < n {
            return None;
        }
        // The library's operator implementation for a primitive is the
        // trait method's own instance, lowered as the builtin operator
        // (the reference's instance of the trait method).
        if let Some(t) = self.library_traits.get(&trait_def).copied()
            && matches!(self.types.kind(args[0]), TyKind::Prim(_))
            && super::libtraits::primitive_op_output(
                &self.types,
                t.kind,
                args[0],
                args.get(1).copied(),
            )
            .is_some()
        {
            return Some(item);
        }
        // So is a provided member of a trait a generated body implements
        // by rule, which no impl defines.
        if self.generated_holds(trait_def, args[0]) == Some(true) {
            return Some(item);
        }
        if let Some((imp, out)) = self.select_concrete(trait_def, &args[..n]) {
            let member = self.traits.impls[imp as usize]
                .members
                .iter()
                .find(|m| m.0 == def)
                .map_or(NONE, |m| m.1);
            // A specializing impl's omitted member is its nearest
            // defining ancestor's ([`super::specialize`]).
            let (member, out) = match member {
                NONE => {
                    match self.inherited_impl(imp, def, super::specialize::Item::Member, &args[..n])
                    {
                        Some((anc, out)) => (
                            self.traits.impls[anc as usize]
                                .members
                                .iter()
                                .find(|m| m.0 == def)
                                .map_or(NONE, |m| m.1),
                            out,
                        ),
                        None => (NONE, out),
                    }
                }
                member => (member, out),
            };
            if member == NONE {
                return Some(item);
            }
            let mut new_args = out;
            new_args.extend_from_slice(&args[n..]);
            self.demand_member(member);
            let template = self.def_type(member)?;
            let s = super::ty::Subst {
                regions: None,
                types: &new_args,
            };
            let resolved = self.types.subst(template, s);
            return Some(self.types.erase_regions(resolved));
        }
        // The library's comparison implementations, and its `Clone` of a
        // `Copy` type, are its methods' own instances.
        if self
            .library_traits
            .get(&trait_def)
            .is_some_and(|t| matches!(t.kind, crate::names::library::LibTraitKind::Cmp(_)))
            || self.copy_clone(trait_def, &args[..n])
        {
            return Some(item);
        }
        None
    }

    /// The callable that trait member item `item` of a checked body selects
    /// at every instance of the parameters its type names, as
    /// [`Self::resolve_member`] gives a concrete one's; `None` where an
    /// instance decides it.
    ///
    /// Some implementation applies at each instance. It is the one whose
    /// header matches the types as they are, if no other known one may
    /// match them. One that another crate adds would overlap with it, which
    /// only a specialization of a `default` member may — unless the impl is
    /// conditional, a downstream crate can legally add a disjoint impl for
    /// some instantiation of `goal` under the orphan rule, and `caller` does
    /// not already assume the impl's where-clauses.
    pub fn settled_member(
        &mut self,
        k: &Crate,
        caller: u32,
        item: TyId,
        is_fundamental: &dyn Fn(u32) -> bool,
    ) -> Option<TyId> {
        let TyKind::FnItem { def, targs, .. } = self.types.kind(item) else {
            return None;
        };
        let &t = self.traits.member_of.get(&def)?;
        let trait_def = self.traits.decls[t as usize].def;
        let n = self.params_of(trait_def).len();
        let args: Vec<TyId> = self.types.list(targs).to_vec();
        let goal = args.get(..n)?;
        let &first = goal.first()?;
        // An object's member is its vtable's, and a rule gives those of some
        // traits.
        let ruled = match self.traits.lang_of(trait_def) {
            Some(Lang::Clone | Lang::TrivialClone) => {
                !matches!(self.types.kind(first), TyKind::Adt { .. })
            }
            Some(lang) => lang.is_callable(),
            None => false,
        };
        if ruled
            || self.library_traits.contains_key(&trait_def)
            || self.generated_holds(trait_def, first).is_some()
            || matches!(
                self.types.kind(first),
                TyKind::Param { .. }
                    | TyKind::Projection { .. }
                    | TyKind::Opaque { .. }
                    | TyKind::Dynamic { .. }
            )
        {
            return None;
        }
        if !goal.iter().any(|&t| self.types.has_params(t)) {
            return match goal.iter().any(|&t| self.types.has_projections(t)) {
                true => None,
                false => self.resolve_member(item),
            };
        }
        let candidates = self.traits.candidates(&self.types, trait_def, first);
        let mut cx = MayHold::new(None);
        let mut candidates = (candidates.iter().copied())
            .filter(|&c| self.candidate_may_hold(c, goal, 0, &mut cx).holds());
        let (imp, None) = (candidates.next()?, candidates.next()) else {
            return None;
        };
        let (found, mut out) =
            (self.matching_impls(trait_def, goal).into_iter()).find(|&(found, _)| found == imp)?;
        // A conditional impl (for example `core`'s `impl<T, I:
        // SliceIndex<[T]>> Index<I> for [T]`) can be bypassed by a
        // downstream disjoint impl (`impl<T> Index<Table> for [T]`) only
        // when the orphan rule allows a downstream crate to implement
        // `trait_def` for some instantiation of `goal` and `caller` does
        // not itself assume `found`'s where-clauses.
        if self.impl_is_conditional(found)
            && self.downstream_impl_possible(trait_def, goal, is_fundamental)
            && !self.caller_assumes_impl(caller, found, &out)
        {
            return None;
        }
        let members = &self.traits.impls[found as usize].members;
        let member = members.iter().find(|m| m.0 == def)?.1;
        if member == NONE {
            // The trait's own body, or that of the implementation it
            // specializes.
            let inherits = self.traits.spec_parent.contains_key(&found);
            return (!inherits).then_some(item);
        }
        if super::specialize::is_default(k, member) || k.imported.specializable(member) {
            return None;
        }
        out.extend_from_slice(&args[n..]);
        self.demand_member(member);
        let template = self.def_type(member)?;
        let under = super::ty::Subst {
            regions: None,
            types: &out,
        };
        let resolved = self.types.subst(template, under);
        Some(self.types.erase_regions(resolved))
    }

    /// Whether a downstream crate could legally define an impl of
    /// `trait_def` for some instantiation of `goal` under Rust's orphan
    /// rule (RFC 2451): true only if `trait_def` is fundamental or some
    /// input of `goal` has an uncovered parameter/projection/opaque behind
    /// zero or more fundamental constructors (`&`, `&mut`, `#[fundamental]`
    /// ADTs such as `Box`/`Pin`).
    fn downstream_impl_possible(
        &self,
        trait_def: u32,
        goal: &[TyId],
        is_fundamental: &dyn Fn(u32) -> bool,
    ) -> bool {
        if is_fundamental(trait_def) {
            return true;
        }
        goal.iter().any(|&t| {
            let mut cur = t;
            loop {
                match self.types.kind(cur) {
                    TyKind::Reference { referent, .. } => cur = referent,
                    TyKind::Adt { def, targs, .. } if is_fundamental(def) => {
                        match self.types.list(targs).first() {
                            Some(&inner) => cur = inner,
                            None => return false,
                        }
                    }
                    TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. } => {
                        return true;
                    }
                    _ => return false,
                }
            }
        })
    }

    /// Whether every non-trivial where-clause of conditional impl `found`
    /// under arguments `out` is directly assumed by `caller` (or its
    /// enclosing impl), guaranteeing `found` applies at every valid
    /// monomorphization of `caller`.
    fn caller_assumes_impl(&mut self, caller: u32, found: u32, out: &[TyId]) -> bool {
        if caller == NONE {
            return false;
        }
        let self_def = self.traits.impls[found as usize].self_def;
        if self.impl_callables.contains_key(&self_def)
            || self
                .adts
                .fn_bounds
                .get(&self_def)
                .is_some_and(|b| !b.is_empty())
            || self
                .adts
                .quantified_bounds
                .get(&self_def)
                .is_some_and(|b| !b.is_empty())
            || self
                .params_of(self_def)
                .iter()
                .any(|p| self.adts.param_bounds.get(&p.def).is_some_and(|&b| b != 0))
        {
            return false;
        }
        let owner_impl = self
            .traits
            .impl_member
            .get(&caller)
            .map(|&imp| self.traits.impls[imp as usize].self_def)
            .or_else(|| self.inherent_impls.get(&caller).copied());
        let Some(&(start, end)) = self.traits.pred_range.get(&self_def) else {
            return true;
        };
        let under = super::ty::Subst {
            regions: None,
            types: out,
        };
        for at in start..end {
            let tref = self.traits.preds[at as usize].tref;
            if self.traits.is_equality(tref.def) {
                return false;
            }
            if matches!(
                self.traits.lang_of(tref.def),
                Some(Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind)
            ) {
                continue;
            }
            if self.traits.lang_of(tref.def) == Some(Lang::Sized)
                && self
                    .types
                    .list(tref.targs)
                    .first()
                    .is_some_and(|&s| matches!(self.types.kind(s), TyKind::Param { .. }))
            {
                continue;
            }
            let raw: Vec<TyId> = self.types.list(tref.targs).to_vec();
            let need: Vec<TyId> = raw
                .into_iter()
                .map(|t| self.types.subst(t, under))
                .collect();
            let assumed_in = |owner: u32, types: &Types, traits: &super::traits::Traits| {
                traits.preds_of(owner).iter().any(|p| {
                    p.tref.def == tref.def && {
                        let got = types.list(p.tref.targs);
                        got.len() == need.len()
                            && got
                                .iter()
                                .zip(&need)
                                .all(|(&a, &b)| super::assoc::same_erased(types, a, b))
                    }
                })
            };
            let ok = assumed_in(caller, &self.types, &self.traits)
                || owner_impl.is_some_and(|imp_def| assumed_in(imp_def, &self.types, &self.traits));
            if !ok {
                return false;
            }
        }
        true
    }

    /// Whether impl `imp` carries non-trivial where-clauses or bounds that
    /// could leave it disjoint from a downstream impl; cached once trait
    /// impls are sealed (`self.traits.all_indexed`).
    fn impl_is_conditional(&mut self, imp: u32) -> bool {
        if self.traits.all_indexed
            && let Some(&known) = self.adts.conditional_impls.get(&imp)
        {
            return known;
        }
        let self_def = self.traits.impls[imp as usize].self_def;
        let conditional = self.impl_callables.contains_key(&self_def)
            || self
                .adts
                .fn_bounds
                .get(&self_def)
                .is_some_and(|b| !b.is_empty())
            || self
                .adts
                .quantified_bounds
                .get(&self_def)
                .is_some_and(|b| !b.is_empty())
            || self
                .params_of(self_def)
                .iter()
                .any(|p| self.adts.param_bounds.get(&p.def).is_some_and(|&b| b != 0))
            || self.traits.preds_of(self_def).iter().any(|p| {
                !matches!(
                    self.traits.lang_of(p.tref.def),
                    Some(Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind)
                ) && !(self.traits.lang_of(p.tref.def) == Some(Lang::Sized)
                    && self
                        .types
                        .list(p.tref.targs)
                        .first()
                        .is_some_and(|&s| matches!(self.types.kind(s), TyKind::Param { .. })))
            });
        if self.traits.all_indexed {
            self.adts.conditional_impls.insert(imp, conditional);
        }
        conditional
    }
}
