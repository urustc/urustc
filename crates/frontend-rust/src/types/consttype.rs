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
use super::ty::{List, TyId, TyKind};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::NodeId;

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
        let (imp, binds) = self.select_impl(owner, &goal)?;
        let entry = &cx.out.traits.impls[imp as usize];
        let definition = entry
            .assoc
            .iter()
            .find(|&&(d, _)| d == def)
            .map(|&(_, d)| d)
            .or_else(|| {
                let name = cx.k.defs[def as usize].name;
                entry
                    .assoc_defined
                    .iter()
                    .copied()
                    .find(|&d| cx.k.defs[d as usize].name == name)
            })?;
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
    /// `goal` (`Self` first), and its parameters' bindings; `None` for
    /// none, several, or a parameter its header leaves unbound.
    fn select_impl(&self, trait_def: u32, goal: &[MTy]) -> Option<(u32, Vec<MTy>)> {
        let cx = self.cx;
        let types = &cx.out.types;
        let traits = &cx.out.traits;
        let subject = self.resolve(*goal.first()?)?;
        let head = super::traits::head_key(types, subject.ty)?;
        let candidates: Vec<u32> = if cx.ready.indexed {
            traits
                .candidates_by(trait_def, head, None)
                .into_iter()
                .collect()
        } else {
            (0..traits.impls.len() as u32)
                .filter(|&imp| traits.impls[imp as usize].tref.def == trait_def)
                .collect()
        };
        let mut found = None;
        for imp in candidates {
            let pattern = types.list(traits.impls[imp as usize].tref.targs);
            if pattern.len() != goal.len() {
                continue;
            }
            let mut binds = Vec::new();
            if !pattern
                .iter()
                .zip(goal)
                .all(|(&p, &g)| self.match_ty(p, g, &mut binds, 0))
            {
                continue;
            }
            if found.is_some() {
                return None;
            }
            found = Some((imp, binds));
        }
        let (imp, binds) = found?;
        let binds: Option<Vec<MTy>> = binds.into_iter().collect();
        Some((imp, binds?))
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
            Some(&t) => self
                .select_impl(cx.out.traits.decls[t as usize].def, &goal)
                .map(|(imp, binds)| {
                    let entry = &cx.out.traits.impls[imp as usize];
                    let constant = entry
                        .consts
                        .iter()
                        .find(|&&(d, _)| d == def)
                        .map(|&(_, c)| c)
                        .unwrap_or_else(|| {
                            let name = cx.k.defs[def as usize].name;
                            entry
                                .consts_defined
                                .iter()
                                .copied()
                                .find(|&d| cx.k.defs[d as usize].name == name)
                                .unwrap_or(NONE)
                        });
                    match constant {
                        NONE => (def, goal),
                        constant => (constant, binds),
                    }
                }),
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
        let (imp, mut binds) = self.select_impl(trait_def, goal)?;
        let &(_, member) = (cx.out.traits.impls[imp as usize].members.iter())
            .find(|&&(declared, _)| declared == def)?;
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
