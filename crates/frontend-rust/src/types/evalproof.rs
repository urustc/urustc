//! The semantic view's evaluation proofs (PA20 loop 111).
//!
//! The reference keeps the requesting body's lifetime proof when a
//! constant's value is computed: evaluating a body proves again each
//! associated constant selection it demands, in the body, under fresh
//! regions (`selection/lookup-readiness/interleaved-trait-lookup`,
//! `trait-caller-lifetime`). Derived from reduced probes
//! (`student.tests/pa20/loop111/`):
//!
//! - A const argument (or repeat count), once typed, proves its own
//!   uses at its root, in use order, then evaluates.
//! - Evaluating a body for the first time proves its own uses at their
//!   paths, then, for each free constant it reads (in source order):
//!   that constant's body is checked, the reading body proves the
//!   constant's own uses at its root (only while a const argument's
//!   evaluation demands it), and the constant is evaluated (once).
//! - Once every body is typed, the free constants, statics and
//!   discriminants not evaluated yet are, in definition order.
//! - Only a use whose arguments name a region variable (`S::<'static>::C`
//!   takes an `item-argument` lifetime) is proved again, unless the
//!   argument is in a trait impl's header: there every use is.
//! - A proof made in another body than the use's reads the use's region
//!   numbers as that body's (`L = K` proves `K`'s `<S<'static> as
//!   A<'1>>` at `L`'s root as `'1`).
//!
//! An associated constant's own initializer (an impl's or inherent
//! constant read through a selection) is not walked: its proofs land in
//! the requesting body at sources the probes do not settle yet.

use super::body::{Body, Scratch};
use super::discr::Dep;
use super::infer::T;
use super::ty::{Region, TyId};
use super::{Cx, RegionRecord};
use crate::names::{DefKind, FxMap, Ns, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId};
use std::rc::Rc;

/// A trait impl's `(file, lo, header end, end, innermost enclosing entry)`.
type HeaderSpan = (u32, u32, u32, u32, u32);

/// An initializer's root and its reads.
type InitReads = ((u32, u32), Rc<[Read]>);

/// What an evaluated body reads, in source order.
#[derive(Clone, Copy)]
enum Read {
    /// An associated constant use: its node key.
    Use(u64),
    /// A free constant.
    Free(u32),
}

#[derive(Default)]
pub struct EvalProofs {
    /// The bodies whose evaluation proved their uses.
    walked: FxMap<Dep, ()>,
    /// Whether the evaluation under way proves closed uses too.
    all: bool,
    /// Each typed body's next region number after its recorded
    /// variables, by its root's key (the typing's discarded probes take
    /// none: `S::<'static>::C` records `'1`, `'2`, and its proofs
    /// continue at `'3`).
    next: FxMap<u64, u32>,
    /// The trait impls' spans by `(file, lo)`: `(file, lo, header end,
    /// end, innermost enclosing entry)`, built on first demand.
    headers: Option<Vec<HeaderSpan>>,
    /// The reads of each typed free constant's initializer, by its
    /// definition: each initializer is walked once, however many bodies
    /// read it (walking it per reader was O(readers x initializer)).
    reads: FxMap<u32, Rc<[Read]>>,
}

impl Cx<'_> {
    /// Notes the region variables typed body `(file, root)` recorded.
    pub(super) fn note_recorded_regions(&mut self, file: u32, root: u32, records: &[RegionRecord]) {
        let next = records
            .iter()
            .filter_map(|r| match r {
                RegionRecord::Var { id, .. } => Some(id + 1),
                _ => None,
            })
            .max()
            .unwrap_or(1);
        self.eval_proofs.next.insert(node_key(file, root), next);
    }

    /// The evaluation proofs of const argument `expr`, typed: its own
    /// uses at its root, then its evaluation's.
    pub(super) fn anon_eval_proofs(&mut self, file: u32, expr: NodeId) {
        let saved = self.next_region;
        let outer = self.eval_proofs.all;
        self.eval_proofs.all = outer || self.in_trait_header(file, expr);
        let reads: Rc<[Read]> = self.eval_reads(file, expr).into();
        let body = (file, expr.index());
        for read in reads.iter() {
            if let Read::Use(key) = *read {
                self.eval_proof(body, expr.index(), key);
            }
        }
        self.eval_body(Dep::Anon(file, expr.index()), body, reads, true);
        self.eval_proofs.all = outer;
        self.next_region = saved;
    }

    /// The evaluation proofs of the free constants, statics and
    /// discriminants no const argument evaluated, once every body is
    /// typed, in definition order.
    pub(super) fn final_eval_proofs(&mut self) {
        let k = self.k;
        for def in k.own_defs() {
            let d = k.defs[def as usize];
            if d.file == crate::names::NONE {
                continue;
            }
            match d.kind {
                DefKind::Const | DefKind::Static if self.const_owner(def).is_none() => {
                    if self.eval_proofs.walked.contains_key(&Dep::Def(def)) {
                        continue;
                    }
                    let Some((body, reads)) = self.free_reads(def, true) else {
                        continue;
                    };
                    self.eval_body(Dep::Def(def), body, reads, false);
                }
                DefKind::Enum => {
                    let Some(&adt) = self.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let a = self.out.records.adts[adt as usize];
                    for v in a.first..a.first + a.count {
                        let node = self.out.records.variants[v as usize].discr_node;
                        if node != crate::names::NONE
                            && !self.eval_proofs.walked.contains_key(&Dep::Variant(v))
                        {
                            let reads: Rc<[Read]> =
                                self.eval_reads(a.file, NodeId::from_index(node)).into();
                            self.eval_body(Dep::Variant(v), (a.file, node), reads, false);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The first evaluation of `dep`, whose body is rooted at `body` and
    /// reads `reads`: its own uses at their paths, then each free
    /// constant it reads, depth first. The descent is an explicit stack
    /// (a chain of N constants is N levels: recursion overflowed the
    /// stack at 60000, ninth audit).
    fn eval_body(&mut self, dep: Dep, body: (u32, u32), reads: Rc<[Read]>, early: bool) {
        if !self.enter_eval(dep, body, &reads, early) {
            return;
        }
        // Each level: its body, its reads, the next read to visit.
        let mut stack: Vec<(_, Rc<[Read]>, usize)> = vec![(body, reads, 0)];
        while let Some((body, reads, from)) = stack.last().cloned() {
            let mut at = from;
            let mut inner_level = None;
            while at < reads.len() {
                let read = reads[at];
                at += 1;
                let Read::Free(def) = read else {
                    continue;
                };
                if early && self.check_single(def).is_err() {
                    at = reads.len();
                    break;
                }
                let walked = self.eval_proofs.walked.contains_key(&Dep::Def(def));
                if walked && !early {
                    continue;
                }
                let Some((inner, inner_reads)) =
                    self.free_reads(def, !early || self.anon.checked.contains_key(&def))
                else {
                    continue;
                };
                if early {
                    for r in inner_reads.iter() {
                        if let Read::Use(key) = *r {
                            self.eval_proof(body, body.1, key);
                        }
                    }
                }
                if !walked && self.enter_eval(Dep::Def(def), inner, &inner_reads, early) {
                    inner_level = Some((inner, inner_reads));
                    break;
                }
            }
            match inner_level {
                Some((inner, inner_reads)) => {
                    if let Some(level) = stack.last_mut() {
                        level.2 = at;
                    }
                    stack.push((inner, inner_reads, 0));
                }
                None => {
                    stack.pop();
                }
            }
        }
    }

    /// Marks `dep` evaluated and proves its own uses at their paths;
    /// `false` when it was already. An `early` evaluation compares the
    /// impl constant a use proved again selects with its declaration
    /// first (PA20 `definition-readiness/partial-unique-reference-header`:
    /// `<G<&'a u8> as A>::Out` after the root's proof `'3`, before the
    /// path's `'4`; a use not proved again keeps the comparison for its
    /// read, `paid-early-other-first`).
    fn enter_eval(&mut self, dep: Dep, body: (u32, u32), reads: &[Read], early: bool) -> bool {
        if self.eval_proofs.walked.insert(dep, ()).is_some() {
            return false;
        }
        for read in reads {
            if let Read::Use(key) = *read {
                if early
                    && self.proves_again(key).is_some()
                    && let Some(selected) = self.selected_const(key)
                {
                    // Its error is the evaluation's, at the read.
                    let _ = self.early_const_type(selected);
                }
                self.eval_proof(body, key as u32, key);
            }
        }
        true
    }

    /// The impl constant closed use `key` selects, once resolved.
    fn selected_const(&self, key: u64) -> Option<u32> {
        match self.consts.dep_of(crate::names::NONE, key)? {
            Dep::Def(def) => Some(def),
            Dep::Inst(i) => Some(self.consts.insts[i as usize].0),
            _ => None,
        }
    }

    /// The root of free constant or static `def`'s initializer and its
    /// reads, kept when `typed` (its initializer is typed, so its uses are
    /// all recorded).
    fn free_reads(&mut self, def: u32, typed: bool) -> Option<InitReads> {
        let inner = self.initializer_body(def)?;
        if let Some(reads) = self.eval_proofs.reads.get(&def) {
            return Some((inner, reads.clone()));
        }
        let reads: Rc<[Read]> = self.eval_reads(inner.0, NodeId::from_index(inner.1)).into();
        if typed {
            self.eval_proofs.reads.insert(def, reads.clone());
        }
        Some((inner, reads))
    }

    /// The root of free constant or static `def`'s initializer.
    fn initializer_body(&self, def: u32) -> Option<(u32, u32)> {
        let (file, _, item) = self.item_of(def);
        match item.kind {
            ItemKind::Const {
                value: Some(value), ..
            }
            | ItemKind::Static {
                mutable: false,
                value: Some(value),
                ..
            } => Some((file, value.index())),
            _ => None,
        }
    }

    /// The associated constant uses and free constants the expression at
    /// `root` reads, in source order.
    fn eval_reads(&self, file: u32, root: NodeId) -> Vec<Read> {
        let ast = &self.k.files[file as usize].ast;
        let mut reads = Vec::new();
        let mut stack = vec![root];
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            if let Kind::Name | Kind::Path { .. } | Kind::Qualified { .. } = ast.node(node).kind {
                let key = node_key(file, node.index());
                if self.out.const_uses.contains_key(&key) {
                    reads.push(Read::Use(key));
                } else if let Some(def) = self.reference(file, node, Ns::Value)
                    && self.k.defs[def as usize].kind == DefKind::Const
                    && self.const_owner(def).is_none()
                    && self.primitive_const(def).is_none()
                    && !self.k.imported.contains(def)
                {
                    reads.push(Read::Free(def));
                }
            }
            children.clear();
            walk::children(ast, node, &mut children);
            // A nested item's body is not evaluated with the constant
            // (`const F: fn() -> usize = { fn inner() -> usize { .. } inner }`).
            stack.extend(
                children
                    .iter()
                    .rev()
                    .filter(|&&c| !matches!(ast.node(c).kind, Kind::Item(_))),
            );
        }
        reads
    }

    /// Whether use `key` is proved again at evaluation: a trait
    /// constant's, over concrete types, naming a region variable (any,
    /// in a trait impl header's argument).
    fn proves_again(&self, key: u64) -> Option<(u32, Vec<TyId>, Option<super::ty::List>)> {
        let &(def, args) = self.out.const_uses.get(&key)?;
        let &decl = self.out.traits.member_of.get(&def)?;
        let trait_def = self.out.traits.decls[decl as usize].def;
        let types = &self.out.types;
        let items: Vec<TyId> = types.list(args).to_vec();
        if items.iter().any(|&t| types.has_params(t)) {
            return None;
        }
        let regions = self.out.const_regions.get(&key).copied();
        if !self.eval_proofs.all {
            let mut found: Vec<Region> = regions.map_or_else(Vec::new, |l| {
                types.list(l).iter().map(|&r| Region::from_raw(r)).collect()
            });
            for &t in &items {
                super::semantic::regions_of(types, t, &mut found);
            }
            if !found.iter().any(|r| r.as_var().is_some()) {
                return None;
            }
        }
        Some((trait_def, items, regions))
    }

    /// Proves use `key`'s selection again in the body rooted at `body`,
    /// at node `source`, continuing the body's region numbering.
    fn eval_proof(&mut self, (file, root): (u32, u32), source: u32, key: u64) {
        let Some((trait_def, items, regions)) = self.proves_again(key) else {
            return;
        };
        let body_key = node_key(file, root);
        let Some(&next) = self.eval_proofs.next.get(&body_key) else {
            return;
        };
        let owner = self.k.root_def;
        let mut scratch = Scratch::default();
        let mut b = Body::new(self, &mut scratch, file, NodeId::from_index(root), None);
        b.def = owner;
        b.cx.next_region = next;
        let targs: Vec<T> = items.iter().map(|&t| T::canon(t)).collect();
        b.push_member_goal(NodeId::from_index(source), trait_def, targs, regions);
        let proved = b.process_goals().is_ok();
        let mut records: Vec<RegionRecord> = std::mem::take(&mut b.regions);
        drop(b);
        if proved {
            records.sort_by_key(RegionRecord::rank);
            self.out.regions.append(&mut records);
            self.eval_proofs.next.insert(body_key, self.next_region);
        }
    }

    /// Whether expression `expr` lies in a trait impl's header (its
    /// target, trait path, generics or where-clauses).
    fn in_trait_header(&mut self, file: u32, expr: NodeId) -> bool {
        if self.eval_proofs.headers.is_none() {
            let headers = self.trait_headers();
            self.eval_proofs.headers = Some(headers);
        }
        let lo = self.k.files[file as usize].ast.node(expr).span.lo;
        let headers = self.eval_proofs.headers.as_deref().unwrap_or(&[]);
        let end = headers.partition_point(|h| (h.0, h.1) <= (file, lo));
        let mut at = end.checked_sub(1).map(|i| i as u32);
        while let Some(i) = at {
            let h = headers[i as usize];
            if h.0 != file {
                return false;
            }
            if lo < h.3 {
                return lo < h.2;
            }
            at = (h.4 != u32::MAX).then_some(h.4);
        }
        false
    }

    /// The trait impls' header spans, sorted, each with its innermost
    /// enclosing impl.
    fn trait_headers(&self) -> Vec<(u32, u32, u32, u32, u32)> {
        let mut spans: Vec<(u32, u32, u32, u32, u32)> = Vec::new();
        for imp in &self.out.traits.impls {
            // A library impl stated without syntax has no header (PA26
            // audit: a const argument in a program publishing the slice
            // iterators panicked in the canonical typing).
            if self.k.defs[imp.self_def as usize].file == crate::names::NONE {
                continue;
            }
            let (file, node, item) = self.item_of(imp.self_def);
            let ast = &self.k.files[file as usize].ast;
            let span = ast.node(node).span;
            let ItemKind::Impl { items, .. } = item.kind else {
                continue;
            };
            let header_end = ast
                .list(items)
                .iter()
                .map(|&m| ast.node(NodeId::from_index(m)).span.lo)
                .min()
                .unwrap_or(span.hi);
            spans.push((file, span.lo, header_end, span.hi, u32::MAX));
        }
        spans.sort_unstable();
        let mut open: Vec<u32> = Vec::new();
        for i in 0..spans.len() {
            while let Some(&top) = open.last() {
                let t = spans[top as usize];
                if t.0 == spans[i].0 && spans[i].1 < t.3 {
                    break;
                }
                open.pop();
            }
            spans[i].4 = open.last().copied().unwrap_or(u32::MAX);
            open.push(i as u32);
        }
        spans
    }
}
