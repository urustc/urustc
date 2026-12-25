//! Type environments of the typer's constant machine: a generic `const
//! fn` call runs its body under its type arguments.
//!
//! The machine reads the typer's tables and cannot intern a substituted
//! type, so a type is a closure [`MTy`]: a type and the environment whose
//! arguments its parameters name. A call pushes an environment holding
//! its callee's type and const arguments, each under the caller's own;
//! an aggregate's field types and an impl's associated type definition
//! are read under environments of their arguments the same way. A
//! type's head is resolved on demand ([`Eval::resolve`]): a parameter is
//! its argument, a projection over arguments one impl header matches is
//! that impl's definition, read-only.
//!
//! Environments are a stack: a frame's are released when it leaves, and
//! an intrinsic's when it returns (values never hold one). A pointer that
//! records its storage's type ([`super::constmem`]) holds a kept copy of
//! that type's environments instead: kept environments are numbered
//! apart ([`KEPT`]), never released, and interned by their arguments, so
//! a loop's casts keep one copy.
//!
//! The reference runs generic frames (core's `checked_ilog2` calls
//! `NonZero::new(self)`, whose `transmute_unchecked::<T, Option<Self>>`
//! names the `T::NonZeroInner` field);.

use super::discr::{EResult, Eval, NOT_CONSTANT, Value};
use super::traits::{ImplDecl, Traits};
use super::ty::{List, TyId, TyKind, Types};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::NodeId;

/// Incremental per-trait and per-head impl index used by const-eval before
/// [`super::readiness::Readiness::indexed`] seals [`Traits`].
#[derive(Default)]
pub(super) struct EarlyConstImpls {
    cursor: usize,
    pending: Vec<u32>,
    by_head: FxMap<(u32, u64), Vec<u32>>,
    blanket: FxMap<u32, Vec<u32>>,
}

impl EarlyConstImpls {
    /// Registers newly checked impl headers since the last sync without
    /// rescanning already-indexed entries.
    fn sync(&mut self, types: &Types, traits: &Traits) {
        let len = traits.impls.len();
        if self.cursor == len && self.pending.is_empty() {
            return;
        }
        for imp in self.cursor..len {
            let imp = imp as u32;
            if !Self::insert(types, traits, &mut self.by_head, &mut self.blanket, imp) {
                self.pending.push(imp);
            }
        }
        self.cursor = len;
        let (by_head, blanket) = (&mut self.by_head, &mut self.blanket);
        self.pending
            .retain(|&imp| !Self::insert(types, traits, by_head, blanket, imp));
    }

    fn insert(
        types: &Types,
        traits: &Traits,
        by_head: &mut FxMap<(u32, u64), Vec<u32>>,
        blanket: &mut FxMap<u32, Vec<u32>>,
        imp: u32,
    ) -> bool {
        let tref = traits.impls[imp as usize].tref;
        if tref.def == NONE {
            return false;
        }
        let self_ty = types.list(tref.targs).first().copied();
        match self_ty.and_then(|s| super::traits::head_key(types, s)) {
            Some(head) => by_head.entry((tref.def, head)).or_default().push(imp),
            None => blanket.entry(tref.def).or_default().push(imp),
        }
        true
    }
}

/// Outcome of matching a trait goal against available checked impl headers.
enum ImplPick {
    /// Uniquely matched impl and its bound parameters.
    Unique(u32, Vec<MTy>),
    /// No unique match while `!ready.indexed`: header set is unsealed, so
    /// callers must not cache a definitive negative or ambiguous answer.
    Unsealed,
    /// Definitive no-match or ambiguity after `ready.indexed` seals headers.
    None,
}

/// The longest parameter and projection chain a head resolves through.
const RESOLVE_DEPTH: u32 = 64;
/// The deepest structural comparison of two types.
const MATCH_DEPTH: u32 = 64;

/// The bit of a kept environment's number.
const KEPT: u32 = 1 << 30;

/// A type under a machine environment: `ty`'s parameters name `env`'s
/// arguments ([`NONE`]: the evaluated instance's, or closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct MTy {
    pub ty: TyId,
    pub env: u32,
}

impl MTy {
    pub(super) fn closed(ty: TyId) -> MTy {
        MTy { ty, env: NONE }
    }
}

/// The environments of one evaluation: each a run of arguments.
#[derive(Default)]
pub(super) struct Envs {
    spans: Vec<(u32, u32)>,
    args: Vec<MTy>,
    /// The kept environments' arguments (each under kept environments or
    /// closed), and each one's number by its arguments.
    kept: Vec<Vec<MTy>>,
    kept_ids: FxMap<Vec<MTy>, u32>,
}

/// An [`Envs`] length to release back to.
#[derive(Clone, Copy)]
pub(super) struct EnvMark(u32, u32);

impl EnvMark {
    /// The environments live at the mark: those numbered below it.
    pub(super) fn envs(self) -> u32 {
        self.0
    }
}

impl Envs {
    pub(super) fn mark(&self) -> EnvMark {
        EnvMark(self.spans.len() as u32, self.args.len() as u32)
    }

    pub(super) fn release(&mut self, EnvMark(spans, args): EnvMark) {
        self.spans.truncate(spans as usize);
        self.args.truncate(args as usize);
    }

    fn push(&mut self, args: impl Iterator<Item = MTy>) -> u32 {
        let first = self.args.len() as u32;
        self.args.extend(args);
        self.spans.push((first, self.args.len() as u32 - first));
        self.spans.len() as u32 - 1
    }

    fn arg(&self, env: u32, index: u32) -> Option<MTy> {
        if env & KEPT != 0 {
            return self
                .kept
                .get((env & !KEPT) as usize)?
                .get(index as usize)
                .copied();
        }
        let &(first, len) = self.spans.get(env as usize)?;
        (index < len).then(|| self.args[(first + index) as usize])
    }

    /// Whether `env` holds arguments.
    pub(super) fn is_generic(&self, env: u32) -> bool {
        if env != NONE && env & KEPT != 0 {
            return self
                .kept
                .get((env & !KEPT) as usize)
                .is_some_and(|args| !args.is_empty());
        }
        self.spans
            .get(env as usize)
            .is_some_and(|&(_, len)| len > 0)
    }

    /// A kept environment with `env`'s arguments, each kept the same way.
    pub(super) fn keep(&mut self, env: u32) -> u32 {
        if env == NONE || env & KEPT != 0 {
            return env;
        }
        let Some(&(first, len)) = self.spans.get(env as usize) else {
            return NONE;
        };
        let mut args = Vec::with_capacity(len as usize);
        for i in first..first + len {
            let arg = self.args[i as usize];
            args.push(MTy {
                ty: arg.ty,
                env: self.keep(arg.env),
            });
        }
        if let Some(&id) = self.kept_ids.get(&args) {
            return id;
        }
        let id = self.kept.len() as u32 | KEPT;
        self.kept.push(args.clone());
        self.kept_ids.insert(args, id);
        id
    }
}

impl Eval<'_, '_> {
    pub(super) fn env_mark(&self) -> EnvMark {
        self.machine.borrow().envs.mark()
    }

    pub(super) fn env_release(&self, mark: EnvMark) {
        self.machine.borrow_mut().envs.release(mark);
    }

    /// `ty` read in the innermost body: under its call's environment.
    pub(super) fn here(&self, ty: TyId) -> MTy {
        if !self.cx.out.types.has_params(ty) {
            return MTy::closed(ty);
        }
        MTy {
            ty,
            env: self.frame_env(),
        }
    }

    /// An environment of `targs`, each under `env`; [`NONE`] for none.
    pub(super) fn push_env(&self, targs: List, env: u32) -> u32 {
        let types = &self.cx.out.types;
        let list = types.list(targs);
        if list.is_empty() {
            return NONE;
        }
        let args = list.iter().map(|&ty| match types.has_params(ty) {
            true => MTy { ty, env },
            false => MTy::closed(ty),
        });
        self.machine.borrow_mut().envs.push(args)
    }

    /// `m`'s head: a parameter replaced by its argument and a projection
    /// by the definition it selects, repeatedly; `None` when one is
    /// unknown (a parameter outside any environment, an unselected
    /// projection).
    pub(super) fn resolve(&self, mut m: MTy) -> Option<MTy> {
        let types = &self.cx.out.types;
        for _ in 0..RESOLVE_DEPTH {
            m = match types.kind(m.ty) {
                TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                    self.argument(m.env, index)?
                }
                TyKind::Projection {
                    def, owner, targs, ..
                } => self.select_assoc(def, owner, targs, m.env)?,
                _ => return Some(m),
            };
        }
        None
    }

    /// Argument `index` of environment `env`; outside any, the evaluated
    /// instance's.
    fn argument(&self, env: u32, index: u32) -> Option<MTy> {
        if env != NONE {
            return self.machine.borrow().envs.arg(env, index);
        }
        if self.env == NONE {
            return None;
        }
        let args = self.cx.consts.insts[self.env as usize].1;
        self.cx
            .out
            .types
            .list(args)
            .get(index as usize)
            .map(|&ty| MTy::closed(ty))
    }

    /// The closed value term of const argument `m`.
    pub(super) fn const_term(&self, m: MTy) -> Option<TyId> {
        let m = self.resolve(m)?;
        matches!(self.cx.out.types.kind(m.ty), TyKind::ConstValue { .. }).then_some(m.ty)
    }

    /// Resolves trait member `decl` on checked impl `entry`, reusing its
    /// resolved `(declared, own)` index once populated and falling back to
    /// matching by name in `defined` only before `ready.indexed` seals
    /// member mappings (`Some(NONE)` selects the trait's default when allowed).
    fn resolve_impl_member(
        &self,
        resolved: &[(u32, u32)],
        defined: &[u32],
        decl: u32,
        allow_default: bool,
    ) -> Option<u32> {
        if let Some(&(_, own)) = resolved.iter().find(|&&(d, _)| d == decl) {
            return (own != NONE || allow_default).then_some(own);
        }
        if !self.cx.ready.indexed {
            let name = self.cx.k.defs[decl as usize].name;
            if let Some(&own) = defined
                .iter()
                .find(|&&d| self.cx.k.defs[d as usize].name == name)
            {
                return Some(own);
            }
            if allow_default {
                return Some(NONE);
            }
        }
        None
    }

    /// The definition of associated type `def` of trait `owner` over
    /// `targs` (`Self` first) under `env`: the selected impl's definition
    /// under its header's bindings.
    fn select_assoc(&self, def: u32, owner: u32, targs: List, env: u32) -> Option<MTy> {
        let cx = self.cx;
        let types = &cx.out.types;
        let goal: Vec<MTy> = types
            .list(targs)
            .iter()
            .map(|&ty| MTy { ty, env })
            .collect();
        let ImplPick::Unique(imp, binds) = self.select_impl(owner, &goal) else {
            return None;
        };
        let entry = &cx.out.traits.impls[imp as usize];
        let definition =
            self.resolve_impl_member(&entry.assoc, &entry.assoc_defined, def, false)?;
        let ty = cx.out.def_ty[definition as usize];
        if ty == NONE {
            return None;
        }
        if !types.has_params(ty) {
            return Some(MTy::closed(ty));
        }
        let env = self.machine.borrow_mut().envs.push(binds.into_iter());
        Some(MTy { ty, env })
    }

    /// The one checked impl of trait `trait_def` whose header matches
    /// `goal` (`Self` first), and its parameters' bindings. Borrows candidate
    /// lists directly in both the early (`!ready.indexed`) and sealed
    /// (`ready.indexed`) phases and defers definitive negative/ambiguous
    /// verdicts until headers are sealed.
    fn select_impl(&self, trait_def: u32, goal: &[MTy]) -> ImplPick {
        let cx = self.cx;
        let types = &cx.out.types;
        let traits = &cx.out.traits;
        let sealed = cx.ready.indexed;
        let missing = if sealed {
            ImplPick::None
        } else {
            ImplPick::Unsealed
        };
        let Some(subject) = goal.first().and_then(|&g| self.resolve(g)) else {
            return missing;
        };
        let Some(head) = super::traits::head_key(types, subject.ty) else {
            return missing;
        };
        if sealed {
            let blanket = traits
                .blanket
                .get(&trait_def)
                .map_or(&[][..], Vec::as_slice);
            let headed = traits
                .by_head
                .get(&(trait_def, head))
                .map_or(&[][..], Vec::as_slice);
            return self.select_from_slices(goal, [blanket, headed], true);
        }
        // Sync outside any immutable borrow so recursive `select_impl` calls
        // through `resolve` -> `select_assoc` can share `Ref` safely.
        if let Ok(mut early) = cx.early_const_impls.try_borrow_mut() {
            early.sync(types, traits);
        }
        let early = cx.early_const_impls.borrow();
        let blanket = early.blanket.get(&trait_def).map_or(&[][..], Vec::as_slice);
        let headed = early
            .by_head
            .get(&(trait_def, head))
            .map_or(&[][..], Vec::as_slice);
        self.select_from_slices(goal, [blanket, headed], false)
    }

    /// Shared candidate matching over borrowed impl-id slices.
    fn select_from_slices(&self, goal: &[MTy], lists: [&[u32]; 2], sealed: bool) -> ImplPick {
        let types = &self.cx.out.types;
        let impls: &[ImplDecl] = &self.cx.out.traits.impls;
        let missing = if sealed {
            ImplPick::None
        } else {
            ImplPick::Unsealed
        };
        let mut found: Option<(u32, Vec<Option<MTy>>)> = None;
        let mut trial: Vec<Option<MTy>> = Vec::new();
        for list in lists {
            for &imp in list {
                let pattern = types.list(impls[imp as usize].tref.targs);
                if pattern.len() != goal.len() {
                    continue;
                }
                trial.clear();
                if !pattern
                    .iter()
                    .zip(goal)
                    .all(|(&p, &g)| self.match_ty(p, g, &mut trial, 0))
                {
                    continue;
                }
                if found.is_some() {
                    return missing;
                }
                found = Some((imp, std::mem::take(&mut trial)));
            }
        }
        let Some((imp, binds)) = found else {
            return missing;
        };
        match binds.into_iter().collect::<Option<Vec<MTy>>>() {
            Some(binds) => ImplPick::Unique(imp, binds),
            None => missing,
        }
    }

    /// A use of an associated constant whose arguments name the innermost
    /// generic call's parameters (core's `size_of::<T>()` reads `<T as
    /// SizedTypeProperties>::SIZE`): the selected impl's constant, or the
    /// trait's default, run as a frame under the selection's arguments.
    /// The call remembers a scalar value, so a loop reading it runs it
    /// once (the reference charges the read as a constant's: 300,000
    /// iterations reading an 8-level `T::S` chain stay in its step
    /// limit). `None` for any other path.
    pub(super) fn generic_const(
        &self,
        file: u32,
        node: NodeId,
        depth: u32,
    ) -> Option<EResult<Value>> {
        let cx = self.cx;
        let types = &cx.out.types;
        if self.frame_env() == NONE {
            return None;
        }
        let key = node_key(file, node.index());
        let &(def, args) = cx.out.const_uses.get(&key)?;
        if !types.list(args).iter().any(|&t| types.has_params(t)) {
            return None;
        }
        if let Some(value) = self.remembered_const(key) {
            return Some(Ok(value));
        }
        let result = self.selected_const((file, node), (def, args), depth);
        if let Ok(value) = result {
            self.remember_const(key, value);
        }
        Some(result)
    }

    /// The value of associated constant `def` over arguments `args`, under
    /// the innermost frame's environment: the selected impl's constant, or
    /// the trait's default, run as a frame under the selection's
    /// arguments; an imported one's is its provider's value, else its
    /// initializer's template.
    pub(super) fn selected_const(
        &self,
        (file, node): (u32, NodeId),
        (def, args): (u32, List),
        depth: u32,
    ) -> EResult<Value> {
        let cx = self.cx;
        let env = self.frame_env();
        let envs = self.env_mark();
        let goal: Vec<MTy> = (cx.out.types.list(args).iter())
            .map(|&ty| MTy { ty, env })
            .collect();
        let stop = |message| {
            self.env_release(envs);
            Err(self.error(file, node, message))
        };
        let selected = match cx.out.traits.member_of.get(&def) {
            Some(&t) => match self.select_impl(cx.out.traits.decls[t as usize].def, &goal) {
                ImplPick::Unique(imp, binds) => {
                    let entry = &cx.out.traits.impls[imp as usize];
                    self.resolve_impl_member(&entry.consts, &entry.consts_defined, def, true)
                        .map(|constant| match constant {
                            NONE => (def, goal),
                            constant => (constant, binds),
                        })
                }
                ImplPick::Unsealed | ImplPick::None => None,
            },
            None => Some((def, goal)),
        };
        let Some((constant, args)) = selected else {
            return stop(NOT_CONSTANT);
        };
        if cx.k.imported.contains(constant) {
            let value = (cx.imported_value(constant))
                .or_else(|| cx.imported_const_leaves(&mut self.arena.borrow_mut(), constant));
            if let Some(value) = value {
                self.env_release(envs);
                return Ok(value);
            }
            let Some(&at) = cx.out.template_of.get(&constant) else {
                self.env_release(envs);
                return Err(self.undecoded((file, node), constant));
            };
            let env = self.args_env(args);
            let t = &cx.out.imported_templates[at as usize];
            self.step()?;
            return self.activate(t, (file, node), (env, envs), &[], depth + 1);
        }
        let (body_file, _, item) = cx.item_of(constant);
        let Some(value) = super::discr::initializer(&item.kind) else {
            return stop(NOT_CONSTANT);
        };
        if let Some(unchecked) = cx.unchecked_body(super::discr::Dep::Def(constant)) {
            // Checked by the early evaluation, which resumes.
            cx.anon.missing.set(Some(unchecked));
            return stop(NOT_CONSTANT);
        }
        let env = self.args_env(args);
        self.step().and_then(|()| {
            self.in_frame((body_file, value), (env, envs), || {
                self.expr(body_file, value, depth + 1)
            })
        })
    }

    /// The value of imported constant `def`, which its provider did not
    /// evaluate: its initializer's template, run under the arguments of
    /// the evaluated instance.
    pub(super) fn imported_root(&self, def: u32) -> EResult<Value> {
        let site = (0, NodeId::from_index(0));
        let out = &self.cx.out;
        let Some(&at) = out.template_of.get(&def) else {
            return Err(self.undecoded(site, def));
        };
        self.step()?;
        let t = &out.imported_templates[at as usize];
        self.whole(|| self.activate(t, site, (NONE, self.env_mark()), &[], 1))
    }

    /// An environment of arguments `args`; [`NONE`] for none.
    fn args_env(&self, args: Vec<MTy>) -> u32 {
        match args.is_empty() {
            true => NONE,
            false => self.machine.borrow_mut().envs.push(args.into_iter()),
        }
    }

    /// The function trait member `def` of trait `trait_def` is under type
    /// arguments `targs` (the trait's, then its own) and the innermost
    /// frame's environment: the selected impl's member, or the trait's
    /// default, and the environment of its arguments.
    pub(super) fn select_member(
        &self,
        (trait_def, def): (u32, u32),
        targs: List,
    ) -> Option<(u32, u32)> {
        let cx = self.cx;
        let env = self.frame_env();
        let targs: Vec<MTy> = (cx.out.types.list(targs).iter())
            .map(|&ty| MTy { ty, env })
            .collect();
        let count = cx.params_of(trait_def).len().min(targs.len());
        let (goal, own) = targs.split_at(count);
        let ImplPick::Unique(imp, mut binds) = self.select_impl(trait_def, goal) else {
            return None;
        };
        let entry = &cx.out.traits.impls[imp as usize];
        let member = self.resolve_impl_member(&entry.members, &entry.defined, def, true)?;
        Some(match member {
            NONE => (def, self.args_env(targs)),
            member => {
                binds.extend_from_slice(own);
                (member, self.args_env(binds))
            }
        })
    }

    /// Whether impl header type `pattern` matches `actual`, binding the
    /// impl's parameters in `binds`.
    fn match_ty(
        &self,
        pattern: TyId,
        actual: MTy,
        binds: &mut Vec<Option<MTy>>,
        depth: u32,
    ) -> bool {
        let types = &self.cx.out.types;
        if depth > MATCH_DEPTH {
            return false;
        }
        if let TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } = types.kind(pattern)
        {
            let index = index as usize;
            if binds.len() <= index {
                binds.resize(index + 1, None);
            }
            return match binds[index] {
                Some(bound) => self.same_ty(bound, actual, depth + 1),
                None => {
                    binds[index] = Some(actual);
                    true
                }
            };
        }
        if !types.has_params(pattern) {
            return self.same_ty(MTy::closed(pattern), actual, depth + 1);
        }
        let Some(actual) = self.resolve(actual) else {
            return false;
        };
        let env = actual.env;
        let all = |this: &Self, ps: List, qs: List, binds: &mut Vec<Option<MTy>>| {
            let (ps, qs) = (types.list(ps), types.list(qs));
            ps.len() == qs.len()
                && ps
                    .iter()
                    .zip(qs)
                    .all(|(&p, &q)| this.match_ty(p, MTy { ty: q, env }, binds, depth + 1))
        };
        match (types.kind(pattern), types.kind(actual.ty)) {
            (
                TyKind::Adt {
                    def: a, targs: p, ..
                },
                TyKind::Adt {
                    def: b, targs: q, ..
                },
            ) => a == b && all(self, p, q, binds),
            (TyKind::Tuple(p), TyKind::Tuple(q)) => all(self, p, q, binds),
            (
                TyKind::Array {
                    elem: p,
                    len_lo,
                    len_hi,
                },
                TyKind::Array {
                    elem: q,
                    len_lo: lo,
                    len_hi: hi,
                },
            ) => {
                (len_lo, len_hi) == (lo, hi)
                    && self.match_ty(p, MTy { ty: q, env }, binds, depth + 1)
            }
            (TyKind::Slice(p), TyKind::Slice(q)) => {
                self.match_ty(p, MTy { ty: q, env }, binds, depth + 1)
            }
            (
                TyKind::Pointer {
                    mutable: a,
                    pointee: p,
                },
                TyKind::Pointer {
                    mutable: b,
                    pointee: q,
                },
            )
            | (
                TyKind::Reference {
                    mutable: a,
                    referent: p,
                    ..
                },
                TyKind::Reference {
                    mutable: b,
                    referent: q,
                    ..
                },
            ) => a == b && self.match_ty(p, MTy { ty: q, env }, binds, depth + 1),
            (TyKind::Pattern { base: p, pat: a }, TyKind::Pattern { base: q, pat: b }) => {
                a == b && self.match_ty(p, MTy { ty: q, env }, binds, depth + 1)
            }
            _ => false,
        }
    }

    /// Whether `a` and `b` are the same type (regions erased).
    pub(super) fn same_ty(&self, a: MTy, b: MTy, depth: u32) -> bool {
        let types = &self.cx.out.types;
        if a.ty == b.ty && (a.env == b.env || !types.has_params(a.ty)) {
            return true;
        }
        if depth > MATCH_DEPTH {
            return false;
        }
        let (Some(a), Some(b)) = (self.resolve(a), self.resolve(b)) else {
            return false;
        };
        if a.ty == b.ty && (a.env == b.env || !types.has_params(a.ty)) {
            return true;
        }
        let all = |ps: List, qs: List| {
            let (ps, qs) = (types.list(ps), types.list(qs));
            ps.len() == qs.len()
                && ps.iter().zip(qs).all(|(&p, &q)| {
                    self.same_ty(
                        MTy { ty: p, env: a.env },
                        MTy { ty: q, env: b.env },
                        depth + 1,
                    )
                })
        };
        let one = |p: TyId, q: TyId| {
            self.same_ty(
                MTy { ty: p, env: a.env },
                MTy { ty: q, env: b.env },
                depth + 1,
            )
        };
        match (types.kind(a.ty), types.kind(b.ty)) {
            (
                TyKind::Adt {
                    def: x, targs: p, ..
                },
                TyKind::Adt {
                    def: y, targs: q, ..
                },
            ) => x == y && all(p, q),
            (TyKind::Tuple(p), TyKind::Tuple(q)) => all(p, q),
            (
                TyKind::Array {
                    elem: p,
                    len_lo,
                    len_hi,
                },
                TyKind::Array {
                    elem: q,
                    len_lo: lo,
                    len_hi: hi,
                },
            ) => (len_lo, len_hi) == (lo, hi) && one(p, q),
            (TyKind::Slice(p), TyKind::Slice(q)) => one(p, q),
            (
                TyKind::Pointer {
                    mutable: x,
                    pointee: p,
                },
                TyKind::Pointer {
                    mutable: y,
                    pointee: q,
                },
            )
            | (
                TyKind::Reference {
                    mutable: x,
                    referent: p,
                    ..
                },
                TyKind::Reference {
                    mutable: y,
                    referent: q,
                    ..
                },
            ) => x == y && one(p, q),
            (TyKind::Pattern { base: p, pat: x }, TyKind::Pattern { base: q, pat: y }) => {
                x == y && one(p, q)
            }
            _ => false,
        }
    }
}
