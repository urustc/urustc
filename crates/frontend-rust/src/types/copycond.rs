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
use super::body::Body;
use super::body::PFact;
use super::traits::{ImplDecl, Lang, TraitRef};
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

    /// Notes the aggregates whose `Copy` impl has a condition besides
    /// built-in bounds, or holds at some lifetimes only, over the impls
    /// declared since the last call.
    fn note_conditional_copies(&mut self, copy: u32) {
        let len = self.out.traits.impls.len();
        let from = std::mem::replace(&mut self.out.records.copy_impls, len);
        for at in from..len {
            let (traits, types) = (&self.out.traits, &self.out.types);
            let i = &traits.impls[at];
            if i.tref.def != copy {
                continue;
            }
            let Some(TyKind::Adt { def, .. }) =
                (types.list(i.tref.targs).first()).map(|&t| types.kind(t))
            else {
                continue;
            };
            // So does one whose header names an associated type, which
            // the bits take for any type.
            let projected = (types.list(i.tref.targs).iter()).any(|&t| types.has_projections(t));
            let conditional = projected
                || (traits.preds_of(i.self_def).iter()).any(|p| match traits.lang_of(p.tref.def) {
                    // The bits state such a bound on a parameter only, not
                    // `where [T; 2]: Copy`.
                    Some(Lang::Copy | Lang::Clone) => {
                        let subject = types.list(p.tref.targs).first();
                        subject.is_none_or(|&t| !matches!(types.kind(t), TyKind::Param { .. }))
                    }
                    lang => lang != Some(Lang::Sized),
                });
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
        self.cx.note_conditional_copies(copy);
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
