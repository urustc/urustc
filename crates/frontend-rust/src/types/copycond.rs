//! `Copy` through conditions the built-in bits do not state (with a source
//! core): `impl<R: Source + Marker> Copy for Pool<R>` copies `Pool<R>`
//! only where `R: Marker` holds. An aggregate's bits answer for its
//! arguments' `Copy` and `Clone` alone ([`Cx::source_copy_impls`]), so
//! each body proves the applications of such an aggregate among its values
//! before its captures are classified; those that fail move
//! ([`super::adt::Adts::denies_copy`]). A type found free of such
//! aggregates is not looked into again.
//!
//! A condition on lifetimes (`impl Copy for S<'static>`, `impl<'a: 'b,
//! 'b: 'a> Copy for S<'a, 'b>`) does not decide whether a value copies:
//! rustc's `type_is_copy_modulo_regions` copies it, and the borrow check
//! proves `Copy` at each copy. So does the region check, by what the
//! proof needs of the regions of the value read
//! ([`super::Typed::copy_needs`]).

use super::Cx;
use super::adt::{CLONE, COPY};
use super::body::Body;
use super::body::PFact;
use super::traits::{Lang, TraitRef, head_key};
use super::ty::{List, Region, TyId, TyKind};
use super::useneeds::{Labels, ObjectNeeds};
use crate::names::{DefKind, FxMap, Ns, node_key};
use crate::short::Short;
use crate::syntax::{BinOp, Kind, NodeId, UnOp};
use std::rc::Rc;

impl Cx<'_> {
    /// Whether impl `self_def` has any declared outlives predicates (without
    /// allocating a `Vec` for imported impls).
    fn impl_has_outlives(&mut self, self_def: u32) -> bool {
        if let Some(frame) = self.impl_frames.get(&self_def).cloned() {
            !self.frame_predicates(&frame, None).is_empty()
        } else {
            !self.out.generics_of(self_def).1.is_empty()
        }
    }

    /// Whether `Copy` or `Clone` impl `(self_def, targs)` holds at some
    /// lifetimes only: its header names `'static` or one lifetime twice, or
    /// it has an outlives predicate.
    pub(super) fn impl_at_lifetimes(&mut self, self_def: u32, targs: List) -> bool {
        let mut seen: Short<Region, 8> = Short::new(Region::STATIC);
        let mut fixed = false;
        let types = &self.out.types;
        for &subject in types.list(targs) {
            if !types.has_regions(subject) {
                continue;
            }
            super::declbindings::visit_regions(types, subject, &mut |r, depth| {
                if r.as_bound().is_none_or(|(d, _)| d >= depth) {
                    fixed |= r.as_bound().is_none() || seen.contains(&r);
                    seen.push(r);
                }
            });
            if fixed {
                return true;
            }
        }
        self.impl_has_outlives(self_def)
    }

    /// Notes the aggregates whose `Copy` or `Clone` impl has a condition
    /// besides built-in bounds, holds at some lifetimes only, or needs
    /// per-impl templates ([`Self::refine_copy_templates`]), scanning only
    /// impls added since the last call (and once after `bounds_collected`,
    /// impls that gained composite `fn_bounds`).
    pub(super) fn note_copy_impls(&mut self) {
        if !self.out.traits.all_indexed {
            return;
        }
        let len = self.out.traits.impls.len();
        let sync_bounds = self.bounds_collected && !self.out.records.copy_bounds_synced;
        if self.out.records.copy_impls == len && !sync_bounds {
            return;
        }
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        if copy.is_none() && clone.is_none() {
            self.out.records.copy_impls = len;
            if sync_bounds {
                self.out.records.copy_bounds_synced = true;
            }
            return;
        }
        let from = std::mem::replace(&mut self.out.records.copy_impls, len);
        let classified = self.out.records.copy_classified;
        let mut touched: Vec<(u32, u32)> = Vec::new();
        for at in from..len {
            let is_local =
                self.k.defs[self.out.traits.impls[at].self_def as usize].file != crate::names::NONE;
            if at < classified && !is_local {
                continue;
            }
            self.note_one_copy_impl(at, copy, clone, true, &mut touched);
        }
        if sync_bounds {
            self.out.records.copy_bounds_synced = true;
            let bound_owners: Vec<u32> = self
                .out
                .records
                .fn_bounds
                .keys()
                .chain(self.out.records.quantified_bounds.keys())
                .copied()
                .collect();
            for owner in bound_owners {
                if let Some(&at) = self.out.traits.impl_of.get(&owner)
                    && (at as usize) < len
                {
                    self.note_one_copy_impl(at as usize, copy, clone, true, &mut touched);
                }
            }
        }
        if !touched.is_empty() {
            touched.sort_unstable();
            touched.dedup();
            self.refine_copy_templates(&touched);
        }
        self.out.records.copy_classified = self.out.records.copy_classified.max(len);
    }

    /// Classifies newly-indexed `Copy` or `Clone` impl `at` and records its
    /// aggregate in `touched` when template refinement may be affected.
    fn note_one_copy_impl(
        &mut self,
        at: usize,
        copy: Option<u32>,
        clone: Option<u32>,
        reclassify: bool,
        touched: &mut Vec<(u32, u32)>,
    ) {
        let (self_def, tref_targs, is_copy, def, conditional) = {
            let (traits, types) = (&self.out.traits, &self.out.types);
            let i = &traits.impls[at];
            let is_copy = copy == Some(i.tref.def);
            let is_clone = clone == Some(i.tref.def);
            if !is_copy && !is_clone {
                return;
            }
            let Some(TyKind::Adt { def, .. }) =
                (types.list(i.tref.targs).first()).map(|&t| types.kind(t))
            else {
                return;
            };
            let projected = (types.list(i.tref.targs).iter()).any(|&t| types.has_projections(t));
            let composite = self
                .out
                .records
                .fn_bounds
                .get(&i.self_def)
                .is_some_and(|b| !b.is_empty())
                || self
                    .out
                    .records
                    .quantified_bounds
                    .get(&i.self_def)
                    .is_some_and(|b| !b.is_empty());
            let callable = self.callables.contains_key(&i.self_def)
                || self.out.impl_callables.contains_key(&i.self_def);
            let conditional = projected
                || composite
                || callable
                || (traits.preds_of(i.self_def).iter()).any(|p| {
                    if traits.is_equality(p.tref.def) {
                        return true;
                    }
                    match traits.lang_of(p.tref.def) {
                        Some(Lang::Copy | Lang::Clone) => {
                            let subject = types.list(p.tref.targs).first();
                            subject.is_none_or(|&t| !matches!(types.kind(t), TyKind::Param { .. }))
                        }
                        Some(Lang::Sized) => {
                            let subject = types.list(p.tref.targs).first();
                            subject.is_none_or(|&t| !matches!(types.kind(t), TyKind::Param { .. }))
                        }
                        Some(
                            Lang::Unsized | Lang::Destruct | Lang::Pointee | Lang::DiscriminantKind,
                        ) => false,
                        _ => true,
                    }
                });
            (i.self_def, i.tref.targs, is_copy, def, conditional)
        };
        if reclassify && let Some(&adt) = self.out.records.of_def.get(&def) {
            touched.push((def, adt));
        }
        if !is_copy {
            if conditional {
                self.out.records.conditional_clones.insert(def, ());
            }
            return;
        }
        let lifetimes = self.impl_at_lifetimes(self_def, tref_targs);
        let records = &mut self.out.records;
        let known = (
            records.conditional_copies.len(),
            records.lifetime_copies.len(),
        );
        if conditional {
            records.conditional_copies.insert(def, ());
        }
        if lifetimes {
            records.lifetime_copies.insert(def, ());
        }
        if known
            != (
                records.conditional_copies.len(),
                records.lifetime_copies.len(),
            )
        {
            records.copy_free.clear();
        }
    }

    /// Rebuilds per-impl [`super::adt::BuiltinTemplate`]s for aggregates
    /// whose `Copy` and `Clone` impls cannot be represented by one shared
    /// parameter mask or carry non-exact predicates, reusing the shared
    /// O(arity) header classifier and allocating templates only when needed.
    fn refine_copy_templates(&mut self, touched: &[(u32, u32)]) {
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        let langs = [copy, clone];
        let mut seen_params: Vec<u32> = Vec::new();
        for &(def, adt) in touched {
            let mut impl_indices: Short<u32, 4> = Short::new(0);
            let key = head_key(&self.out.types, self.out.records.adts[adt as usize].ty);
            if let Some(key) = key {
                for lang in langs.into_iter().flatten() {
                    if let Some(v) = self.out.traits.by_head.get(&(lang, key)) {
                        for &idx in v {
                            let i = &self.out.traits.impls[idx as usize];
                            if self.out.types.list(i.tref.targs).first().is_some_and(
                                |&s| matches!(self.out.types.kind(s), TyKind::Adt { def: d, .. } if d == def),
                            ) && !impl_indices.contains(&idx)
                            {
                                impl_indices.push(idx);
                            }
                        }
                    }
                }
            }
            if impl_indices.is_empty() {
                continue;
            }
            impl_indices.sort_unstable();
            let mut need_templates = self.out.records.builtin_templates.contains_key(&adt);
            let mut first_mask: Option<u64> = None;
            let mut exact_flags: Short<(u32, u32, TyId, u8, bool), 4> =
                Short::new((0, 0, 0, 0, false));
            for &idx in impl_indices.iter() {
                let (self_def, tref_def, tref_targs, subject) = {
                    let i = &self.out.traits.impls[idx as usize];
                    (
                        i.self_def,
                        i.tref.def,
                        i.tref.targs,
                        self.out.types.list(i.tref.targs)[0],
                    )
                };
                let flag = if Some(tref_def) == copy {
                    COPY | CLONE
                } else {
                    CLONE
                };
                let info =
                    self.classify_copy_impl(self_def, tref_targs, subject, flag, &mut seen_params);
                if let Some(prev) = first_mask {
                    if prev != info.mask {
                        need_templates = true;
                    }
                } else {
                    first_mask = Some(info.mask);
                }
                if info.irregular || info.composite || info.weak_copy_param || !info.exact {
                    need_templates = true;
                }
                exact_flags.push((idx, self_def, subject, flag, info.exact));
            }
            if need_templates {
                let templates = exact_flags
                    .iter()
                    .map(|&(idx, self_def, subject, flag, exact)| {
                        self.build_copy_template(idx, self_def, subject, flag, exact)
                    })
                    .collect();
                self.out.records.builtin_templates.insert(adt, templates);
            }
        }
    }
}

impl Body<'_, '_> {
    /// Proves `Copy` for each application of a conditionally `Copy`
    /// aggregate among the body's value types, and records what the
    /// copies of one whose `Copy` holds at some lifetimes only need.
    pub(super) fn settle_copies(&mut self) -> super::TResult<()> {
        let Some(copy) = self.cx.out.traits.lang_trait(Lang::Copy) else {
            return Ok(());
        };
        self.cx.note_copy_impls();
        let records = &self.cx.out.records;
        let reads = self.cx.records_uses() && !records.lifetime_copies.is_empty();
        if (records.conditional_copies.is_empty() && !reads) || self.nodes.is_empty() {
            return Ok(());
        }
        let mut env: Option<Rc<Vec<TraitRef>>> = None;
        let mut copied: Vec<(NodeId, TyId)> = Vec::new();
        let mut held = false;
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack: Short<TyId, 8> = Short::new(0);
        let words = self.cx.out.types.len().div_ceil(64);
        let known = &mut self.cx.out.records.copy_free;
        if known.len() < words {
            known.resize(words, 0);
        }
        for at in 0..self.nodes.len() {
            let node = NodeId::from_index(self.nodes[at].0);
            let root = self.cx.out.node_types[self.file as usize][node.index() as usize];
            let (word, bit) = (root as usize / 64, 1u64 << (root % 64));
            let known = &self.cx.out.records.copy_free;
            if known.get(word).is_some_and(|w| w & bit != 0) {
                continue;
            }
            let mut fast = root;
            let skip = loop {
                match self.cx.out.types.kind(fast) {
                    TyKind::Reference { referent: t, .. }
                    | TyKind::Array { elem: t, .. }
                    | TyKind::ArrayN { elem: t, .. }
                    | TyKind::Slice(t) => fast = t,
                    TyKind::Tuple(_) | TyKind::Adt { .. } => break false,
                    _ => break true,
                }
            };
            if skip {
                if let Some(w) = self.cx.out.records.copy_free.get_mut(word) {
                    *w |= bit;
                }
                continue;
            }
            // (A part seen under another root may hold one.)
            let mut free = true;
            stack.push(fast);
            while let Some(ty) = stack.pop() {
                let types = &self.cx.out.types;
                match types.kind(ty) {
                    TyKind::Tuple(items) => match seen.insert(ty, ()) {
                        None => stack.extend(types.list(items).iter().copied()),
                        Some(()) => free = false,
                    },
                    TyKind::Reference { referent: t, .. }
                    | TyKind::Array { elem: t, .. }
                    | TyKind::ArrayN { elem: t, .. }
                    | TyKind::Slice(t) => stack.push(t),
                    TyKind::Adt { def, targs, .. } => {
                        if seen.insert(ty, ()).is_some() {
                            free = false;
                            continue;
                        }
                        stack.extend(types.list(targs).iter().copied());
                        let records = &self.cx.out.records;
                        if reads && records.lifetime_copies.contains_key(&def) {
                            (free, held) = (false, true);
                        }
                        if !records.conditional_copies.contains_key(&def) {
                            continue;
                        }
                        free = false;
                        // A type copies where one body's assumptions make it
                        // (methods of one impl may differ).
                        let body_env = env.get_or_insert_with(|| self.env());
                        let holds =
                            (self.cx).proves(body_env, copy, &[ty], &[], 0, self.file, node)?;
                        let verdicts = &mut self.cx.out.records.copy_verdicts;
                        *verdicts.entry(ty).or_default() |= holds;
                    }
                    _ => {}
                }
            }
            if free && let Some(w) = self.cx.out.records.copy_free.get_mut(word) {
                *w |= bit;
            }
            if !free && reads && self.is_place(node) {
                copied.push((node, root));
            }
        }
        if held && !copied.is_empty() {
            let body_env = env.get_or_insert_with(|| self.env());
            self.copy_needs(body_env, copy, copied);
        }
        Ok(())
    }

    /// Whether `node` is a place expression, parentheses aside.
    pub(super) fn is_place(&mut self, node: NodeId) -> bool {
        match self.ast.node(node).kind {
            Kind::Name | Kind::Path { .. } => {
                let def = self.cx.reference(self.file, node, Ns::Value);
                def.is_some_and(|def| {
                    matches!(
                        self.cx.k.defs[def as usize].kind,
                        DefKind::Local | DefKind::Parameter | DefKind::Static
                    )
                })
            }
            Kind::Field { .. }
            | Kind::Index { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } => true,
            _ => false,
        }
    }

    /// Whether a value of type `ty` holds an aggregate whose `Copy` holds
    /// at some lifetimes only.
    fn holds_lifetime_copy(&self, ty: TyId) -> bool {
        let (types, records) = (&self.cx.out.types, &self.cx.out.records);
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            match types.kind(ty) {
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array { elem: t, .. } | TyKind::ArrayN { elem: t, .. } => stack.push(t),
                TyKind::Adt { def, targs, .. } => {
                    if records.lifetime_copies.contains_key(&def) {
                        return true;
                    }
                    stack.extend_from_slice(types.list(targs));
                }
                _ => {}
            }
        }
        false
    }

    /// Records what `Copy` needs of the regions of each value of `copied`
    /// (places and their types) that is read.
    fn copy_needs(&mut self, env: &[TraitRef], copy: u32, copied: Vec<(NodeId, TyId)>) {
        let kept = self.unread_places();
        // Per type, its needs.
        let mut known: FxMap<TyId, Option<Rc<ObjectNeeds>>> = FxMap::default();
        for (node, ty) in copied {
            if kept.contains_key(&node.index()) {
                continue;
            }
            let at = (self.file, node);
            let holds = !known.contains_key(&ty) && self.holds_lifetime_copy(ty);
            let cx = &mut *self.cx;
            let needs = known.entry(ty).or_insert_with(|| {
                if !holds {
                    return None;
                }
                let mark = cx.out.types.mark();
                let mut next = 1;
                let x = cx.label_with(ty, 0, &mut next, Labels::ALL);
                let needs = cx.recorded_needs(at, |cx| cx.goal_needs(env, (copy, &[x], &[]), at));
                cx.forget_unnamed(mark, needs.iter().map(|n| n.0));
                let slots = next - 1;
                (!needs.is_empty()).then(|| Rc::new(ObjectNeeds { slots, needs }))
            });
            if let Some(needs) = needs {
                let key = node_key(self.file, node.index());
                self.cx.out.copy_needs.insert(key, needs.clone());
            }
        }
    }

    /// The operands the body's expressions use as places, not reading
    /// their value: a borrow's, a projection's base, an assignment's
    /// target, a comparison's operands, a matched value, an adjusted
    /// receiver, a struct update's base.
    fn unread_places(&self) -> FxMap<u32, ()> {
        let ast = self.ast;
        let mut kept: FxMap<u32, ()> = FxMap::default();
        let mut keep = |mut node: NodeId| {
            while let Kind::Group(inner) = ast.node(node).kind {
                node = inner;
            }
            kept.insert(node.index(), ());
        };
        let receiver = |node: NodeId| match ast.node(node).kind {
            Kind::MethodCall(id) => Some(ast.method(id).receiver),
            Kind::GenericMethodCall { receiver, .. } => Some(receiver),
            _ => None,
        };
        for &(node, ref fact) in self.facts.iter() {
            if let PFact::Method { derefs, borrow, .. } = *fact
                && derefs + borrow > 0
                && let Some(receiver) = receiver(NodeId::from_index(node))
            {
                keep(receiver);
            }
        }
        for at in 0..self.nodes.len() {
            match ast.node(NodeId::from_index(self.nodes[at].0)).kind {
                Kind::Unary {
                    op: UnOp::Deref | UnOp::Borrow | UnOp::BorrowMut | UnOp::RawConst | UnOp::RawMut,
                    operand: value,
                }
                | Kind::Field { value, .. }
                | Kind::Index { value, .. }
                | Kind::LetCondition { value, .. }
                | Kind::Match {
                    scrutinee: value, ..
                }
                | Kind::Struct {
                    base: Some(value), ..
                } => keep(value),
                Kind::Binary { op, left, right } if op.is_comparison() => {
                    keep(left);
                    keep(right);
                }
                Kind::Binary { op, left, right } if op.assigns() => {
                    keep(left);
                    if op == BinOp::Assign && matches!(ast.node(left).kind, Kind::Wildcard) {
                        keep(right);
                    }
                }
                Kind::Block { stmts: list, .. } | Kind::Expansion { items: list, .. } => {
                    for &stmt in ast.list(list) {
                        let mut stmt = NodeId::from_index(stmt);
                        while let Kind::Attributed { owned, .. } = ast.node(stmt).kind {
                            stmt = owned;
                        }
                        let Kind::Let(id) = ast.node(stmt).kind else {
                            continue;
                        };
                        let stmt = ast.let_stmt(id);
                        let bound = matches!(
                            ast.node(stmt.pat).kind,
                            Kind::Binding {
                                by_ref: false,
                                sub: None,
                                ..
                            }
                        );
                        if let Some(init) = stmt.init.filter(|_| !bound) {
                            keep(init);
                        }
                    }
                }
                _ => {}
            }
        }
        kept
    }
}
