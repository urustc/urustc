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
use super::adt::{BuiltinTemplate, CLONE, COPY};
use super::body::Body;
use super::body::PFact;
use super::traits::{ImplDecl, Lang, TraitRef, head_key};
use super::ty::{Region, TyId, TyKind};
use super::useneeds::{Labels, ObjectNeeds};
use crate::names::{DefKind, FxMap, Ns, node_key};
use crate::syntax::{BinOp, Kind, NodeId, UnOp};
use std::rc::Rc;

impl Cx<'_> {
    /// Whether `Copy` impl `i` holds at some lifetimes only: its header
    /// names `'static` or one lifetime twice, or it has an outlives
    /// predicate.
    fn at_lifetimes(&mut self, i: &ImplDecl) -> bool {
        let mut seen: Vec<Region> = Vec::new();
        let mut fixed = false;
        for &subject in self.out.types.list(i.tref.targs) {
            super::declbindings::visit_regions(&self.out.types, subject, &mut |r, depth| {
                if r.as_bound().is_none_or(|(d, _)| d >= depth) {
                    fixed |= r.as_bound().is_none() || seen.contains(&r);
                    seen.push(r);
                }
            });
        }
        fixed || !self.owner_outlives(i.self_def).is_empty()
    }

    /// Notes the aggregates whose `Copy` or `Clone` impl has a condition
    /// besides built-in bounds, holds at some lifetimes only, or needs
    /// per-impl templates ([`Self::refine_copy_templates`]), over the impls
    /// declared since the last call once all impls are indexed.
    pub(super) fn note_copy_impls(&mut self) {
        if !self.out.traits.all_indexed {
            return;
        }
        let len = self.out.traits.impls.len();
        if self.out.records.copy_impls == len {
            return;
        }
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        if copy.is_none() && clone.is_none() {
            self.out.records.copy_impls = len;
            return;
        }
        let from = std::mem::replace(&mut self.out.records.copy_impls, len);
        let mut touched: Vec<(u32, u32)> = Vec::new();
        for at in from..len {
            let (traits, types) = (&self.out.traits, &self.out.types);
            let i = &traits.impls[at];
            let is_copy = copy == Some(i.tref.def);
            let is_clone = clone == Some(i.tref.def);
            if !is_copy && !is_clone {
                continue;
            }
            let Some(TyKind::Adt { def, .. }) =
                (types.list(i.tref.targs).first()).map(|&t| types.kind(t))
            else {
                continue;
            };
            if let Some(&adt) = self.out.records.of_def.get(&def) {
                touched.push((def, adt));
            }
            // An impl whose header names an associated type, has a
            // composite built-in where-clause, or adds a user-trait bound
            // cannot be decided by the aggregate's parameter bits alone.
            let projected = (types.list(i.tref.targs).iter()).any(|&t| types.has_projections(t));
            let composite = self
                .out
                .records
                .fn_bounds
                .get(&i.self_def)
                .is_some_and(|b| !b.is_empty());
            let conditional = projected
                || composite
                || (traits.preds_of(i.self_def).iter()).any(|p| match traits.lang_of(p.tref.def) {
                    // The bits state such a bound on a parameter only, not
                    // `where [T; 2]: Copy` or `where Tz::Offset: Copy`.
                    Some(Lang::Copy | Lang::Clone) => {
                        let subject = types.list(p.tref.targs).first();
                        subject.is_none_or(|&t| !matches!(types.kind(t), TyKind::Param { .. }))
                    }
                    lang => lang != Some(Lang::Sized),
                });
            if is_clone {
                continue;
            }
            let i = i.clone();
            let lifetimes = self.at_lifetimes(&i);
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
        if !touched.is_empty() {
            touched.sort_unstable();
            touched.dedup();
            self.refine_copy_templates(&touched);
        }
    }

    /// Refines [`super::adt::Adts::builtin_templates`] over all currently
    /// declared `Copy` and `Clone` impls before trait indexing completes
    /// (for early header nominal checks).
    pub(super) fn refine_all_copy_templates(&mut self) {
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        if copy.is_none() && clone.is_none() {
            return;
        }
        let mut touched: Vec<(u32, u32)> = Vec::new();
        for i in &self.out.traits.impls {
            if Some(i.tref.def) != copy && Some(i.tref.def) != clone {
                continue;
            }
            if let Some(&subject) = self.out.types.list(i.tref.targs).first()
                && let TyKind::Adt { def, .. } = self.out.types.kind(subject)
                && let Some(&adt) = self.out.records.of_def.get(&def)
            {
                touched.push((def, adt));
            }
        }
        if !touched.is_empty() {
            touched.sort_unstable();
            touched.dedup();
            self.refine_copy_templates(&touched);
        }
    }

    /// Rebuilds per-impl [`BuiltinTemplate`]s for aggregates whose `Copy`
    /// and `Clone` impls cannot be represented by one shared parameter
    /// mask: asymmetric `Copy` vs `Clone` bounds (`Hasher`), a `Copy` impl
    /// bounding a parameter only by `Clone` (`UnitRef`), or a composite
    /// built-in where-clause (`DateTime` with `Tz::Offset: Copy`).
    fn refine_copy_templates(&mut self, touched: &[(u32, u32)]) {
        let copy = self.out.traits.lang_trait(Lang::Copy);
        let clone = self.out.traits.lang_trait(Lang::Clone);
        let langs = [copy, clone];
        let indexed = self.out.traits.all_indexed;
        let mut by_adt: FxMap<u32, Vec<usize>> = FxMap::default();
        if !indexed {
            let wanted: FxMap<u32, ()> = touched.iter().map(|&(def, _)| (def, ())).collect();
            for (at, i) in self.out.traits.impls.iter().enumerate() {
                if !langs.contains(&Some(i.tref.def)) {
                    continue;
                }
                if let Some(&subject) = self.out.types.list(i.tref.targs).first()
                    && let TyKind::Adt { def, .. } = self.out.types.kind(subject)
                    && wanted.contains_key(&def)
                {
                    by_adt.entry(def).or_default().push(at);
                }
            }
        }
        for &(def, adt) in touched {
            let mut impl_indices: Vec<usize> = if indexed {
                let mut list = Vec::new();
                let key = head_key(&self.out.types, self.out.records.adts[adt as usize].ty);
                if let Some(key) = key {
                    for lang in langs.into_iter().flatten() {
                        if let Some(v) = self.out.traits.by_head.get(&(lang, key)) {
                            list.extend(v.iter().map(|&idx| idx as usize));
                        }
                    }
                }
                list.sort_unstable();
                list.dedup();
                list
            } else {
                by_adt.remove(&def).unwrap_or_default()
            };
            impl_indices.retain(|&idx| {
                let i = &self.out.traits.impls[idx];
                self.out.types.list(i.tref.targs).first().is_some_and(
                    |&s| matches!(self.out.types.kind(s), TyKind::Adt { def: d, .. } if d == def),
                )
            });
            if impl_indices.is_empty() {
                continue;
            }
            let mut need_templates = self.out.records.builtin_templates.contains_key(&adt);
            let mut first_mask: Option<u64> = None;
            let mut templates = Vec::with_capacity(impl_indices.len());
            for idx in impl_indices {
                let i = &self.out.traits.impls[idx];
                let flag = if Some(i.tref.def) == copy {
                    COPY | CLONE
                } else {
                    CLONE
                };
                let subject = self.out.types.list(i.tref.targs)[0];
                let TyKind::Adt { targs, .. } = self.out.types.kind(subject) else {
                    continue;
                };
                let params = self.out.params_of(i.self_def);
                let targs = self.out.types.list(targs);
                let composite = self
                    .out
                    .records
                    .fn_bounds
                    .get(&i.self_def)
                    .is_some_and(|b| !b.is_empty())
                    || self.out.traits.preds_of(i.self_def).iter().any(|p| {
                        match self.out.traits.lang_of(p.tref.def) {
                            Some(Lang::Copy | Lang::Clone) => {
                                self.out.types.list(p.tref.targs).first().is_none_or(|&t| {
                                    !matches!(self.out.types.kind(t), TyKind::Param { .. })
                                })
                            }
                            _ => false,
                        }
                    });
                let irregular = targs.iter().any(|&a| {
                    !matches!(self.out.types.kind(a), TyKind::Param { def: d, .. } if params.iter().any(|p| p.def == d))
                        || targs.iter().filter(|&&b| b == a).count() > 1
                });
                let mut mask = if targs.len() > 64 { u64::MAX } else { 0 };
                let mut weak_copy_param = false;
                for (pos, &a) in targs.iter().enumerate().take(64) {
                    if let TyKind::Param { def: d, .. } = self.out.types.kind(a)
                        && params.iter().any(|p| p.def == d)
                    {
                        let b = self.out.records.param_bounds.get(&d).copied().unwrap_or(0)
                            & (COPY | CLONE);
                        if b != 0 {
                            mask |= 1 << pos;
                        }
                        if flag & COPY != 0 && b == CLONE {
                            weak_copy_param = true;
                        }
                    }
                }
                if let Some(prev) = first_mask {
                    if prev != mask {
                        need_templates = true;
                    }
                } else {
                    first_mask = Some(mask);
                }
                if irregular || composite || weak_copy_param {
                    need_templates = true;
                }
                let needs = params
                    .iter()
                    .map(|p| {
                        (
                            p.def,
                            self.out
                                .records
                                .param_bounds
                                .get(&p.def)
                                .copied()
                                .unwrap_or(0)
                                & (COPY | CLONE),
                        )
                    })
                    .collect();
                templates.push(BuiltinTemplate {
                    flag,
                    subject,
                    needs,
                });
            }
            if need_templates {
                self.out.records.builtin_templates.insert(adt, templates);
            }
        }
    }

    /// Proves every field of `Copy` impl `at` implements `Copy` under the
    /// impl's closed parameter environment when [`Cx::check_source_copy`]'s
    /// structural bit check cannot see transitive supertrait or composite
    /// projection bounds (`nalgebra`'s `Transform` with `DimNameSum:
    /// DimName: Dim: Copy` and `Owned<...>: Copy`).
    pub(super) fn source_copy_fields_hold(
        &mut self,
        at: u32,
        copy: u32,
        err: super::TypeError,
    ) -> super::TResult<()> {
        if self.semantics {
            return Err(err);
        }
        let imp = &self.out.traits.impls[at as usize];
        let owner = imp.self_def;
        let Some(&subject) = self.out.types.list(imp.tref.targs).first() else {
            return Err(err);
        };
        let TyKind::Adt { def, targs, .. } = self.out.types.kind(subject) else {
            return Err(err);
        };
        let Some(&a) = self.out.records.of_def.get(&def) else {
            return Err(err);
        };
        let a = self.out.records.adts[a as usize];
        let targs: Vec<TyId> = self.out.types.list(targs).to_vec();
        let fields: Vec<TyId> = (a.first..a.first + a.count)
            .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
            .collect();
        let env = self.assumptions(owner);
        let (file, node, _) = self.item_of(owner);
        let saved = self.proofs.needs.take();
        let guard = (copy, self.out.types.tuple(&[subject]));
        self.proofs.stack.push(guard);
        let mut ok = true;
        for field in fields {
            let field = self.out.types.subst(
                field,
                super::ty::Subst {
                    regions: None,
                    types: &targs,
                },
            );
            let field = self.normalize_assuming(field, &env);
            if !self
                .proves(&env, copy, &[field], &[], 0, file, node)
                .unwrap_or(false)
            {
                ok = false;
                break;
            }
        }
        self.proofs.stack.pop();
        self.proofs.needs = saved;
        if ok { Ok(()) } else { Err(err) }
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
        if records.conditional_copies.is_empty() && !reads {
            return Ok(());
        }
        let env = self.env();
        let mut copied: Vec<(NodeId, TyId)> = Vec::new();
        let mut held = false;
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut stack = Vec::new();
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
            // (A part seen under another root may hold one.)
            let mut free = true;
            stack.push(root);
            while let Some(ty) = stack.pop() {
                let types = &self.cx.out.types;
                match types.kind(ty) {
                    TyKind::Tuple(items) => match seen.insert(ty, ()) {
                        None => stack.extend_from_slice(types.list(items)),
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
                        stack.extend_from_slice(types.list(targs));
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
                        let holds = (self.cx).proves(&env, copy, &[ty], &[], 0, self.file, node)?;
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
            self.copy_needs(&env, copy, copied);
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
