//! Inline constants (PA25): `const { .. }` blocks, bodies of their own
//! that are typed with the body holding them (rustc's typeck root).
//!
//! - Typing: no `return` or loop of the holder reaches into the block
//!   ([`Body::enter_inline_const`]); one typed after its holder diverged
//!   is unreachable.
//! - Sites ([`Cx::inline_sites`]): one walk down each typed body root
//!   (function bodies, initializers, anonymous constants) gives every
//!   inline constant its parent (the innermost body holding it: the
//!   function's body block, the initializer item, a closure, an inline
//!   or anonymous constant) and its status:
//!   - suppressed: it is a known zero-length repeat's operand, or inside
//!     one without a closure or anonymous constant between, whatever its
//!     holder;
//!   - a template: its holder has type or const parameters;
//!   - an instance: its callable (the innermost function or closure
//!     holding it) has lifetime parameters (a binder in its signature),
//!     or is a closure in such a callable: a template too, but evaluated
//!     once and reported at that callable's instance (reference probes
//!     `l211/lb`); unless unreachable, when it is only a template;
//!   - unreachable: its holder diverged before it;
//!   - checked: otherwise, evaluated once.
//! - Checking ([`Cx::check_inline_constants`]): every inline constant,
//!   whatever its status, is const-checked like a constant initializer:
//!   a non-const call anywhere in it is an error at its root. The
//!   reference checks them after the discriminants and before any
//!   initializer is evaluated, innermost first.
//! - Evaluation ([`Cx::evaluate_inline_constants`]): after the
//!   initializers, each checked one runs on the constant machine as a
//!   body of its own, so a fault in it is reported at its root and one in
//!   a call at the callee's body (reference probes `l211/fault*`).

use super::body::Body;
use super::control::Frame;
use super::infer::T;
use super::ty::{List, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE, node_key, walk};
use crate::syntax::{BlockFlavor, Kind, NodeId};

/// An inline constant's status in its holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineStatus {
    Checked,
    Template,
    Suppressed,
    Unreachable,
}

impl InlineStatus {
    /// The constants view's spelling.
    pub fn name(self) -> &'static str {
        match self {
            InlineStatus::Checked => "checked-value",
            InlineStatus::Template => "deferred-template",
            InlineStatus::Suppressed => "suppressed-zero-repeat",
            InlineStatus::Unreachable => "deferred-unreachable",
        }
    }
}

/// An inline constant: its block, its parent body's node and its status.
#[derive(Clone, Copy, Debug)]
pub struct InlineSite {
    pub file: u32,
    pub node: u32,
    pub parent: u32,
    pub status: InlineStatus,
    /// An instance's callable type ([`NONE`] otherwise).
    pub instance: TyId,
    /// The definition whose typed body holds it (a function or an
    /// initializer; [`NONE`] in an anonymous constant), and that
    /// definition's identity arguments: a LowIR program reads it as a
    /// constant of its own, an instance per arguments
    /// ([`crate::bodies`]).
    pub holder: u32,
    pub targs: List,
}

impl Body<'_, '_> {
    /// Enters inline constant `node`: its body sees no `return` target,
    /// loop or suspension of the holder's. Returns the holder's, to
    /// restore.
    pub(super) fn enter_inline_const(&mut self, node: NodeId) -> Holder {
        self.cx
            .inline_roots
            .insert(node_key(self.file, self.root.index()), ());
        let key = node_key(self.file, node.index());
        if self.dead {
            self.cx.inline_dead.insert(key, ());
        } else {
            self.cx.inline_dead.remove(&key);
        }
        Holder {
            ret: self.ret.take(),
            frames: std::mem::take(&mut self.frames),
            generated: self.generated.take(),
        }
    }

    /// Leaves an inline constant for its holder's state.
    pub(super) fn leave_inline_const(&mut self, holder: Holder) {
        self.ret = holder.ret;
        self.frames = holder.frames;
        self.generated = holder.generated;
    }
}

/// What an inline constant's holder offers the nodes around it
/// ([`Body::enter_inline_const`]).
pub(super) struct Holder {
    ret: Option<T>,
    frames: Vec<Frame>,
    generated: Option<super::generated::Suspends>,
}

/// A node to visit in a body walk, with its holder's context.
#[derive(Clone, Copy)]
struct Visit {
    node: NodeId,
    parent: u32,
    template: bool,
    suppressed: bool,
    /// The instance callable holding it, or [`NONE`].
    callable: TyId,
    holder: u32,
}

impl Cx<'_> {
    /// Every typed inline constant of the crate, by file and node.
    fn inline_sites(&self) -> Vec<InlineSite> {
        if self.inline_roots.is_empty() {
            return Vec::new();
        }
        let mut roots: Vec<(u32, u32, u32, bool, TyId, u32)> = Vec::new();
        for f in &self.out.functions {
            if !self
                .inline_roots
                .contains_key(&node_key(f.body.0, f.body.1))
            {
                continue;
            }
            let template = self.template_def(f.def);
            let callable = match template {
                true => NONE,
                false => self.lifetime_callable(f.def),
            };
            roots.push((f.body.0, f.body.1, f.body.1, template, callable, f.def));
        }
        for i in &self.out.initializers {
            if !self
                .inline_roots
                .contains_key(&node_key(i.value.0, i.value.1))
            {
                continue;
            }
            let template = self.const_owner(i.def).is_some();
            roots.push((i.value.0, i.value.1, i.source.1, template, NONE, i.def));
        }
        let mut anon: FxMap<u64, ()> = FxMap::default();
        let bodies = self.out.records.discriminant_bodies(&self.out.types);
        let anons = bodies.iter().map(|b| (b.file, b.node));
        for (file, node) in anons.chain(self.out.anon_typed.iter().map(|a| (a.0, a.1))) {
            let key = node_key(file, node);
            if anon.insert(key, ()).is_none() && self.inline_roots.contains_key(&key) {
                roots.push((file, node, node, false, NONE, NONE));
            }
        }
        let mut sites = Vec::new();
        let mut stack = Vec::new();
        let mut children = Vec::new();
        for (file, root, parent, template, callable, holder) in roots {
            let Some(source) = self.k.files.get(file as usize) else {
                continue;
            };
            let ast = &source.ast;
            let types = &self.out.node_types[file as usize];
            stack.push(Visit {
                node: NodeId::from_index(root),
                parent,
                template,
                suppressed: false,
                callable,
                holder,
            });
            while let Some(v) = stack.pop() {
                let mut inner = v;
                match ast.node(v.node).kind {
                    Kind::Item(_) => continue,
                    _ if v.node.index() != root
                        && anon.contains_key(&node_key(file, v.node.index())) =>
                    {
                        continue;
                    }
                    Kind::Closure { .. } => {
                        inner.parent = v.node.index();
                        inner.suppressed = false;
                        let ty = types.get(v.node.index() as usize).copied();
                        let ty = ty.unwrap_or(NONE);
                        let bound = v.callable != NONE || self.bound_closure(file, v.node, ty);
                        if !v.template && bound {
                            inner.callable = ty;
                        }
                    }
                    Kind::Block {
                        flavor: BlockFlavor::Const,
                        ..
                    } if types
                        .get(v.node.index() as usize)
                        .is_some_and(|&t| t != NONE) =>
                    {
                        let key = node_key(file, v.node.index());
                        let dead = self.inline_dead.contains_key(&key);
                        let (status, instance) = if v.suppressed {
                            (InlineStatus::Suppressed, NONE)
                        } else if v.template || (v.callable != NONE && dead) {
                            (InlineStatus::Template, NONE)
                        } else if v.callable != NONE {
                            (InlineStatus::Template, v.callable)
                        } else if dead {
                            (InlineStatus::Unreachable, NONE)
                        } else {
                            (InlineStatus::Checked, NONE)
                        };
                        sites.push(InlineSite {
                            file,
                            node: v.node.index(),
                            parent: v.parent,
                            status,
                            instance,
                            holder: v.holder,
                            targs: List::EMPTY,
                        });
                        inner.parent = v.node.index();
                    }
                    Kind::Repeat { value, count } if self.zero_repeat(file, v.node) => {
                        let operand = Visit {
                            node: value,
                            suppressed: is_inline(ast, value),
                            ..inner
                        };
                        stack.push(Visit {
                            node: count,
                            ..inner
                        });
                        stack.push(operand);
                        continue;
                    }
                    _ => {}
                }
                children.clear();
                walk::children(ast, v.node, &mut children);
                stack.extend(children.iter().map(|&node| Visit { node, ..inner }));
            }
        }
        sites.sort_unstable_by_key(|s| (s.file, s.node));
        sites
    }

    /// Whether function `def` is a template: a trait member, or a body
    /// over generic arguments.
    fn template_def(&self, def: u32) -> bool {
        if self.out.traits.member_of.contains_key(&def) {
            return true;
        }
        let ty = self.out.def_ty.get(def as usize).copied().unwrap_or(NONE);
        ty != NONE
            && matches!(self.out.types.kind(ty), TyKind::FnItem { targs, .. } if targs != List::EMPTY)
    }

    /// Function `def`'s item type if its signature binds lifetimes (its
    /// own, early or late, or its impl's), or [`NONE`].
    fn lifetime_callable(&self, def: u32) -> TyId {
        let ty = self.out.def_ty.get(def as usize).copied().unwrap_or(NONE);
        if ty == NONE {
            return NONE;
        }
        match self.out.types.kind(ty) {
            TyKind::FnItem { sig, .. } if binds(&self.out.types, sig) => ty,
            _ => NONE,
        }
    }

    /// Whether closure `node` of type `ty` binds lifetimes: its
    /// signature's binder (an expectation's), or, with no expectation, an
    /// elided reference lifetime in an input's annotation (its own
    /// late-bound region).
    fn bound_closure(&self, file: u32, node: NodeId, ty: TyId) -> bool {
        let types = &self.out.types;
        let Some(TyKind::Closure { id, .. }) = (ty != NONE).then(|| types.kind(ty)) else {
            return false;
        };
        if types
            .closures
            .get(id as usize)
            .is_some_and(|c| binds(types, c.sig))
        {
            return true;
        }
        let unexpected = self
            .out
            .closures
            .recs
            .get(id as usize)
            .is_some_and(|r| r.unexpected);
        let ast = &self.k.files[file as usize].ast;
        let Kind::Closure { params, .. } = ast.node(node).kind else {
            return false;
        };
        unexpected
            && ast.list(params).iter().any(|&raw| {
                matches!(ast.node(NodeId::from_index(raw)).kind,
                    Kind::Parameter { ty: Some(t), .. } if elided(ast, t, 0))
            })
    }

    /// Whether repeat `node` has a known zero length.
    fn zero_repeat(&self, file: u32, node: NodeId) -> bool {
        let ty = self.out.node_types[file as usize]
            .get(node.index() as usize)
            .copied()
            .unwrap_or(NONE);
        ty != NONE
            && matches!(
                self.out.types.kind(ty),
                TyKind::Array {
                    len_lo: 0,
                    len_hi: 0,
                    ..
                }
            )
    }

    /// Const-checks every inline constant, innermost first: a call other
    /// than a constructor's or a `const fn`'s is an error at its root.
    pub(super) fn check_inline_constants(&mut self) -> TResult<()> {
        let mut sites = self.inline_sites();
        for s in &mut sites {
            if s.holder != NONE {
                s.targs = self.identity_targs(s.holder);
            }
        }
        let mut deps = Vec::new();
        for s in &sites {
            deps.clear();
            self.scan(s.file, NodeId::from_index(s.node), &mut deps)?;
        }
        self.out.inline_sites = sites;
        Ok(())
    }

    /// Evaluates every checked inline constant on the constant machine; a
    /// fault is the program's error.
    pub(super) fn evaluate_inline_constants(
        &self,
        solved: &mut super::discr::Solved,
    ) -> TResult<()> {
        for s in &self.out.inline_sites {
            if s.status != InlineStatus::Checked && s.instance == NONE {
                continue;
            }
            let node = NodeId::from_index(s.node);
            if let Err(error) = self.evaluate_on(solved, s.file, node, (true, true))
                && super::discr::FAULTS.contains(&error.message)
            {
                return Err(error);
            }
        }
        Ok(())
    }
}

/// Whether function type `sig` has a binder.
fn binds(types: &super::ty::Types, sig: TyId) -> bool {
    matches!(types.kind(sig), TyKind::Function { binders, .. } if binders > 0)
}

/// Whether type annotation `node` has an elided reference lifetime,
/// through references, tuples, slices and arrays.
fn elided(ast: &crate::syntax::Ast, node: NodeId, depth: u32) -> bool {
    use crate::syntax::TyFlavor;
    let Kind::Type { flavor, children } = ast.node(node).kind else {
        return false;
    };
    let children = ast.list(children);
    let inner = |at: Option<&u32>| {
        depth < 64 && at.is_some_and(|&c| elided(ast, NodeId::from_index(c), depth + 1))
    };
    match flavor {
        TyFlavor::Ref | TyFlavor::RefMut => children.len() == 1 || inner(children.last()),
        TyFlavor::Tuple => children.iter().any(|c| inner(Some(c))),
        TyFlavor::Slice | TyFlavor::Array => inner(children.first()),
        _ => false,
    }
}

/// Whether `node` is an inline constant, through groups.
fn is_inline(ast: &crate::syntax::Ast, mut node: NodeId) -> bool {
    loop {
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            Kind::Block {
                flavor: BlockFlavor::Const,
                ..
            } => return true,
            _ => return false,
        }
    }
}
