//! The generic-semantics view's retained proofs (PA21): the quantified
//! proofs a body opens at its uses, each with its universal scopes, the
//! region intervals it owns, its restoration blocks and the relations
//! and type-outlives debts recorded in them.
//!
//! A proof opens where the reference proves a use's signature: a path or
//! method call whose callee's signature names a projection or a trait
//! method's opaque result proves each distinct one once, when its inputs
//! are known. Scope 1 is the callee's binder (its late-bound lifetimes
//! are its universals, `bound:0:k`); block 0 is the body root's, block 1
//! the scope's. Region numbers are the body's: a block spans the body
//! regions made while it was current (half-open), the proof owns those
//! it made. Only the semantic views record proofs.

use std::fmt::Write as _;
use std::io::{self, Write};

use super::body::Body;
use super::elab::signature_of;
use super::infer::{Projection, T, View};
use super::semantic::regions_of;
use super::ty::{List, ParamNames, Region, TyId, TyKind};
use crate::names::{DefKind, FxMap, NONE};
use crate::records::Records;
use crate::syntax::{Kind, NodeId};

/// A retained proof.
pub struct Proof {
    pub body: (u32, u32),
    pub source: (u32, u32),
    /// Further sources, referred to by blocks as `index + 1`.
    pub sources: Vec<(u32, u32)>,
    /// Scopes `1..`: `(parent, universal regions, depth)`.
    pub scopes: Vec<(u32, u32, u32)>,
    /// The half-open interval of body regions the proof made.
    pub owned: Option<(u32, u32)>,
    pub blocks: Vec<Block>,
}

/// A restoration block of a proof.
pub struct Block {
    pub scope: u32,
    pub aliases: bool,
    pub source: u32,
    pub start: u32,
    pub end: u32,
    /// `(outlives, left, right)`: an equality or `left: right`.
    pub relations: Vec<(bool, Region, Region)>,
    /// Type-outlives debts `(type, shorter)`.
    pub types: Vec<(TyId, Region)>,
}

/// What a use proves once: a projection's definition, lifetime
/// arguments, binder level and type arguments (each a canonical type or
/// a local variable's root), or a trait result's declaration
/// (`RESULT_KEY | id`).
pub type ProofKey = (u32, u32, u32, Vec<u32>);

/// The key space of trait result proofs.
pub const RESULT_KEY: u32 = 1 << 31;

/// A use's trait member signature: which of its projections the use
/// proves ([`Body::projection_due`]), those of its result only.
///
/// - Of a signature without lifetimes (`plain`) all; `a.n()` and
///   `A::n()` on a type parameter only a whole result (`-> Self::Item`)
///   without arguments of its own.
/// - Of another the whole result: with one of the signature's lifetimes
///   as argument (`-> Self::Out<'a>`); after a `&self` (`receiver`) also
///   one without arguments, or a method's of a quantified bound.
struct Output {
    result: T,
    /// Whether the result is a variable no input holds.
    apart: bool,
    /// The variables in the result.
    vars: Vec<u32>,
    plain: bool,
    receiver: bool,
}

/// A body's proof state.
#[derive(Default)]
pub struct BodyProofs {
    /// The open proofs (crate index, use), innermost last.
    pub(super) open: Vec<(usize, u32)>,
    /// The uses' callee binder counts by use node.
    binders: FxMap<u32, u32>,
    /// The results of the uses of trait members.
    outputs: FxMap<u32, Output>,
    /// The uses of functions that are no trait's, and with each the traits
    /// of the callee's quantified predicates, or of the quantified bound
    /// that a method was picked through ([`Body::projection_due`]).
    untraited: FxMap<u32, ()>,
    quantified: FxMap<(u32, u32), ()>,
    /// The trait-result variables a use brought, by variable.
    results: FxMap<T, u32>,
    /// What each use proved.
    proved: FxMap<(u32, ProofKey), ()>,
    /// The settled projections to prove again as their inputs progress.
    reprove: FxMap<u32, ()>,
    /// The settled trait results to prove again once their inputs are
    /// complete: `(use, declaration, arguments, lifetime arguments)`.
    results_open: Vec<(u32, u32, Vec<T>, List)>,
    /// The quantified goal being proved ([`Body::open_goal_proof`]).
    pub goal: Option<GoalProof>,
    /// The open projection proof's openings of its pointer binder's
    /// regions (`bound:0:k`, opening).
    openings: Vec<(Region, Region)>,
    /// The goals quantified assumptions proved outside proofs
    /// ([`Body::note_quantified_hit`]).
    pub hits: Vec<super::quantified::Hit>,
    /// The commit whose condition goal a pass is selecting (0: none), the
    /// one whose conditions it entered last, and the proof their
    /// quantified goals share ([`super::sharedproof`]); whether the goal
    /// proof closed last was a shared scope.
    pub visiting: u32,
    pub entered: u32,
    pub shared: Option<super::sharedproof::SharedProof>,
    pub closed_shared: bool,
    /// Quantified goals' projection subjects naming their binders, by
    /// variable ([`super::subjectproof`]), and whether such a goal's
    /// proof is open for its selection.
    pub subjects: FxMap<T, u32>,
    pub preopened: bool,
    /// The uses whose callable bounds' subjects were unknown at the use:
    /// `(use, callee, its variables, whether a goal of it committed)`
    /// ([`super::callview`]).
    pub callables: Vec<(u32, u32, Vec<T>, bool)>,
    /// Each such use's first entry in `callables`.
    pub callable_at: FxMap<u32, usize>,
    /// Those uses' bound projections `(subject, arguments tuple)` by use,
    /// interned as the writeback reaches the use ([`super::callview`]).
    pub callable_tails: FxMap<u32, Vec<(TyId, TyId)>>,
    /// The calls through the body's callable bounds
    /// ([`super::callview::CallableHit`]) and their callees' writeback
    /// records: `(callee, its borrow's type)`.
    pub callable_hits: Vec<super::callview::CallableHit>,
    pub callable_heads: FxMap<u32, std::collections::VecDeque<Option<T>>>,
    /// The uses whose own goals assumptions met for a rigid projection
    /// ([`Body::assumed_self_proof`]).
    pub assumed_selves: Vec<u32>,
}

/// A quantified goal's proof in progress: its binder's openings, and the
/// equalities (goal first) and outlives (`longer: shorter`) its
/// candidate's commit relates.
pub struct GoalProof {
    pub opened: Vec<Region>,
    pub pairs: Vec<(Region, Region)>,
    pub outlives: Vec<(Region, Region)>,
    /// Whether the candidate's conditions are being proved, and the
    /// equalities they relate (after the candidate's).
    pub conditions: bool,
    pub nested: Vec<(Region, Region)>,
    /// A value goal's proof ([`Body::open_goal_proof`]).
    pub value: bool,
}

impl GoalProof {
    /// Records equality `pair` (goal first) of the candidate or its
    /// conditions.
    pub fn relate(&mut self, pair: (Region, Region)) {
        match self.conditions {
            true => self.nested.push(pair),
            false => self.pairs.push(pair),
        }
    }
}

impl GoalProof {
    /// `r` with the binder's own regions (`depth` function binders down)
    /// opened.
    pub fn open(&self, r: Region, depth: u32) -> Region {
        match super::quantified::local_slot(r, depth) {
            Some(i) => self.opened.get(i as usize).copied().unwrap_or(r),
            None => r,
        }
    }
}

impl BodyProofs {
    /// The use pending trait result variable `var` was brought by.
    pub fn result_use(&self, var: T) -> u32 {
        self.results.get(&var).copied().unwrap_or(NONE)
    }

    /// Forgets a settled trait result's use.
    pub fn take_result(&mut self, var: T) {
        self.results.remove(&var);
    }
}

impl Body<'_, '_> {
    /// Records the binder count of use `node`'s callee `def`'s signature
    /// `sig`, and the trait-result variables pushed since `from` as its
    /// own.
    pub(super) fn proof_use(&mut self, node: u32, def: u32, sig: T, from: usize) {
        if !self.cx.semantics {
            return;
        }
        let traits = &self.cx.out.traits;
        if traits.trait_of_member(def).is_none() && !traits.impl_member.contains_key(&def) {
            self.sem.proofs.untraited.insert(node, ());
            for p in self.cx.use_preds(def) {
                if self.cx.out.traits.quantified_refs.contains_key(&p) {
                    self.sem.proofs.quantified.insert((node, p.def), ());
                }
            }
        }
        let binders = self.inf.binders(sig, &self.cx.out.types);
        self.sem.proofs.binders.insert(node, binders);
        if !self.sem.proofs.untraited.contains_key(&node)
            && let Some(output) = self.output(def, sig)
        {
            self.sem.proofs.outputs.insert(node, output);
        }
        for k in from..self.inf.opaques.len() {
            let (var, id, ..) = self.inf.opaques[k];
            if self.cx.out.types.is_trait_result(id) {
                self.sem.proofs.results.entry(var).or_insert(node);
            }
        }
    }

    /// Whether use `node` proves its signature's applications.
    pub(super) fn proof_due(&mut self, node: u32) -> bool {
        self.cx.semantics
            && !self.inf.probing()
            && node != NONE
            && self.sem.proofs.binders.contains_key(&node)
    }

    /// Whether the use that brought projection `p` proves it: a trait
    /// member's as [`Output`] tells, another function's only where a
    /// quantified predicate of the callee is on the projection's trait
    /// (`student.tests/pa21/body-types/function-proofs.rs`).
    pub(super) fn projection_due(&mut self, p: &Projection) -> bool {
        if !self.proof_due(p.brought) {
            return false;
        }
        let proofs = &self.sem.proofs;
        if proofs.untraited.contains_key(&p.brought) {
            return proofs.quantified.contains_key(&(p.brought, p.owner));
        }
        let Some(output) = proofs.outputs.get(&p.brought) else {
            return false;
        };
        let var = self.inf.var_root(p.var);
        let whole = var.is_some() && var == self.inf.var_root(output.result);
        let subject = p.targs.first().map(|&t| self.inf.shallow(t));
        let types = &self.cx.out.types;
        let subject = (subject.and_then(|t| t.as_canon())).map(|t| types.kind(t));
        let site = self.ast.node(NodeId::from_index(p.brought)).kind;
        let args = types.list(p.args);
        if !args.is_empty() {
            let named = |&r: &u32| Region::from_raw(r).as_bound().is_some();
            let call = (p.brought, p.owner);
            return whole
                && (args.iter().any(named)
                    || output.receiver
                        && (proofs.quantified.contains_key(&call)
                            || matches!((site, subject),
                                (Kind::MethodCall { .. }, Some(TyKind::Opaque { id, .. }))
                                if self.cx.out.opaques.quantifies(id, p.owner))));
        }
        let family = p.targs.len() > self.trait_part(p);
        if !output.plain {
            return whole && !family && output.receiver;
        }
        // `a.n()` and `A::n()` on a type parameter meet its bound's.
        let bounded = matches!(subject, Some(TyKind::Param { .. } | TyKind::Opaque { .. }));
        match bounded && !matches!(site, Kind::Qualified { .. }) {
            true => whole && !family,
            false => whole || output.vars.iter().any(|&v| Some(self.inf.root(v)) == var),
        }
    }

    /// Whether projection `p` is only the whole result of a trait
    /// member's signature and its use does not prove it: its normal form
    /// maps its impl's lifetimes, where one in an input or inside the
    /// result is normalized under a quantified proof's regions.
    pub(super) fn projection_mapped(&mut self, p: &Projection) -> bool {
        let Some(output) = self.sem.proofs.outputs.get(&p.brought) else {
            return false;
        };
        let (result, apart) = (output.result, output.apart);
        let var = self.inf.var_root(p.var);
        apart && var.is_some() && var == self.inf.var_root(result) && !self.projection_due(p)
    }

    /// Records that method call `node` picked `def` through a quantified
    /// bound (`T: for<'a> A<'a>`).
    pub(super) fn quantified_use(&mut self, node: u32, def: u32) {
        if self.cx.semantics
            && let Some(owner) = self.cx.out.traits.trait_of_member(def).map(|t| t.def)
        {
            self.sem.proofs.quantified.insert((node, owner), ());
        }
    }

    /// What a use of trait member `def` proves of its signature `sig`.
    fn output(&mut self, def: u32, sig: T) -> Option<Output> {
        let types = &self.cx.out.types;
        let declared = signature_of(types, self.cx.out.def_ty[def as usize]);
        let TyKind::Function { params, .. } = types.kind(declared) else {
            return None;
        };
        let receiver = types.list(params).first().is_some_and(|&first| {
            matches!(types.kind(first), TyKind::Reference { region, referent, .. }
                if region.as_bound().is_some()
                    && matches!(types.kind(referent), TyKind::Param { index: 0, .. }))
        });
        let mut regions = Vec::new();
        regions_of(types, declared, &mut regions);
        let plain = regions.is_empty();
        let View::Function { params, result, .. } = self.view(sig) else {
            return None;
        };
        let mut inputs = Vec::new();
        let types = &self.cx.out.types;
        for at in 0..self.inf.child_count(params, types) {
            let input = self.inf.child(params, &self.cx.out.types, at);
            self.unbound_vars(input, &mut inputs);
        }
        let mut vars = Vec::new();
        self.unbound_vars(result, &mut vars);
        Some(Output {
            result,
            apart: vars.first().is_some_and(|var| !inputs.contains(var)),
            vars,
            plain,
            receiver,
        })
    }

    /// The proof key of projection `p` as its arguments stand.
    pub(super) fn projection_key(&mut self, p: &Projection) -> ProofKey {
        (p.def, p.args.0, p.binder, self.shallow_key(&p.targs))
    }

    /// The key words of arguments `targs` as they stand.
    fn shallow_key(&mut self, targs: &[T]) -> Vec<u32> {
        targs
            .iter()
            .map(|&t| {
                let t = self.inf.shallow(t);
                t.as_canon().unwrap_or(t.0 | RESULT_KEY)
            })
            .collect()
    }

    /// Opens use `node`'s proof: scope 1 is the callee's binder.
    pub(super) fn open_proof(&mut self, node: u32) {
        // A use's proof runs under the body's universal aliases, created
        // at the use first (PA21 `forwarding/method`: `F::get` in a body
        // with lifetimes, the aliases before the `quantified-proof`
        // region; probes `/tmp/l131/C/p/x*.rs`, `/tmp/l132/B/p/q3.rs`,
        // `q4.rs` an elided lifetime, `r1.rs`, `s7.rs`).
        self.ensure_aliases(NodeId::from_index(node));
        let regions = self.sem.proofs.binders.get(&node).copied().unwrap_or(0);
        self.push_proof(node, regions);
        self.sem
            .proofs
            .open
            .push((self.cx.out.proofs.len() - 1, node));
    }

    /// Adds use `node`'s empty proof whose callee's binder has `regions`.
    fn push_proof(&mut self, node: u32, regions: u32) {
        let start = self.cx.next_region;
        let block = |scope| Block {
            scope,
            aliases: false,
            source: 0,
            start,
            end: start,
            relations: Vec::new(),
            types: Vec::new(),
        };
        self.cx.out.proofs.push(Proof {
            body: (self.file, self.root.index()),
            source: (self.file, node),
            sources: Vec::new(),
            scopes: vec![(0, regions, 1)],
            owned: None,
            blocks: vec![block(0), block(1)],
        });
    }

    /// The proof of the qualified path `<P as Trait>::member` at goal
    /// `c`'s node whose `Self` is a rigid projection and whose goal an
    /// assumption meets: one per use, relating nothing and creating no
    /// universal alias, a constant's at its path and a function's as the
    /// body ends ([`Body::assumed_self_proofs`]; PA21 `projected-storage/
    /// nested-size`, `result-supertrait-equality`). None where an
    /// implementation decides the goal, for a trait with lifetime
    /// parameters (`results/cases/result-result-method`), or for a goal
    /// another path's bounds bring (`take::<N::Out>()`).
    pub(super) fn assumed_self_proof(
        &mut self,
        c: super::solve::Commit,
        trait_def: u32,
        targs: &[T],
    ) {
        if !c.top
            || self.cx.anon.depth > 0
            || !matches!(
                self.ast.node(c.node).kind,
                Kind::Qualified {
                    trait_path: Some(_),
                    ..
                }
            )
        {
            return;
        }
        let key = super::ref_key(self.file, c.node.index(), crate::names::Ns::Value);
        let Some(&def) = self.cx.refs.get(&key) else {
            return;
        };
        let traits = &self.cx.out.traits;
        let own = traits
            .trait_of_member(def)
            .is_some_and(|t| t.def == trait_def && t.lifetimes == 0);
        let rigid = targs
            .first()
            .and_then(|&t| self.complete(t))
            .is_some_and(|t| {
                let types = &self.cx.out.types;
                matches!(types.kind(t), TyKind::Projection { .. }) && !types.has_regions(t)
            });
        if !own || !rigid {
            return;
        }
        match self.cx.k.defs[def as usize].kind {
            DefKind::Const => self.push_proof(c.node.index(), 0),
            _ => self.sem.proofs.assumed_selves.push(c.node.index()),
        }
    }

    /// The proofs [`Body::assumed_self_proof`] left for the body's end.
    pub(super) fn assumed_self_proofs(&mut self) {
        for node in std::mem::take(&mut self.sem.proofs.assumed_selves) {
            self.push_proof(node, 0);
        }
    }

    /// Closes the innermost open proof of what `key` names; `None`, or
    /// what its use proved before, discards it.
    pub(super) fn close_proof(&mut self, key: Option<ProofKey>) {
        let Some((at, node)) = self.sem.proofs.open.pop() else {
            return;
        };
        self.sem.proofs.openings.clear();
        let kept = key.is_some_and(|k| self.sem.proofs.proved.insert((node, k), ()).is_none());
        if !kept {
            match at + 1 == self.cx.out.proofs.len() {
                true => drop(self.cx.out.proofs.pop()),
                false => self.cx.out.proofs[at].body = (NONE, NONE),
            }
            return;
        }
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        let start = proof.blocks[0].start;
        for b in &mut proof.blocks {
            b.end = end;
        }
        if end > start {
            proof.owned = Some((start, end));
        }
    }

    /// Records an equality (or `left: right` with `outlives`) in the
    /// innermost open proof's current block.
    pub(super) fn proof_relation(&mut self, outlives: bool, left: Region, right: Region) {
        if let Some(&(at, ..)) = self.sem.proofs.open.last()
            && let Some(b) = self.cx.out.proofs[at].blocks.last_mut()
        {
            b.relations.push((outlives, left, right));
        }
    }

    /// Records type-outlives debt `ty: shorter` in the innermost open
    /// proof's current block.
    pub(super) fn proof_type(&mut self, ty: TyId, shorter: Region) {
        if let Some(&(at, ..)) = self.sem.proofs.open.last()
            && let Some(b) = self.cx.out.proofs[at].blocks.last_mut()
        {
            b.types.push((ty, shorter));
        }
    }

    /// `r` as the open proof's openings name it.
    pub(super) fn opened(&self, r: Region) -> Region {
        self.sem
            .proofs
            .openings
            .iter()
            .find(|o| o.0 == r)
            .map_or(r, |o| o.1)
    }

    /// The use of the innermost open proof.
    pub(super) fn open_proof_use(&self) -> Option<NodeId> {
        self.sem.proofs.open.last().map(|o| NodeId::from_index(o.1))
    }

    /// Whether a proof is open.
    pub(super) fn proving(&self) -> bool {
        !self.sem.proofs.open.is_empty()
    }

    /// The innermost open proof's binder openings ([`Body::goal_relations`]):
    /// each callee binder region with its `quantified-proof` region.
    pub(super) fn proof_openings(&self) -> Vec<(Region, Region)> {
        let Some(&(at, ..)) = self.sem.proofs.open.last() else {
            return Vec::new();
        };
        let Some(b) = self.cx.out.proofs[at].blocks.last() else {
            return Vec::new();
        };
        b.relations
            .iter()
            .filter(|r| !r.0 && r.2.as_bound().is_some() && r.1.as_var().is_some())
            .map(|r| (r.2, r.1))
            .collect()
    }

    /// Opens use `p.brought`'s proof of projection `p`:
    /// with its goal complete, each body region of the goal (`Self`'s,
    /// its lifetime arguments, then its other inputs') equal to itself,
    /// in region order. Whether the goal was complete.
    pub(super) fn open_projection_proof(&mut self, p: &Projection) -> bool {
        self.open_proof(p.brought);
        // Under a fn pointer of the callee's signature (a binder inside
        // the signature's), the pointer's binder is a scope inside the
        // callee's (PA21 `nested-callable-projection`: `for<'a> fn(&'a
        // u8) -> <T as A<'a>>::Out`).
        if p.binder > 1
            && let Some(proof) = self.cx.out.proofs.last_mut()
        {
            proof.scopes.push((1, p.scope, 2));
            proof.blocks[1].scope = 2;
        }
        let key = self.projection_key(p);
        let fresh = !self.sem.proofs.proved.contains_key(&(p.brought, key));
        self.goal_relations(p.brought, &p.targs, p.args, (fresh, false))
    }

    /// Opens use `node`'s proof of its trait result `id` applied to
    /// `targs` and `args` ([`Body::goal_relations`]).
    /// Whether the goal was complete.
    pub(super) fn open_result_proof(
        &mut self,
        node: u32,
        id: u32,
        targs: &[T],
        args: List,
    ) -> bool {
        self.open_proof(node);
        let key = (RESULT_KEY | id, args.0, 0, self.shallow_key(targs));
        let fresh = !self.sem.proofs.proved.contains_key(&(node, key));
        self.goal_relations(node, targs, args, (fresh, true))
    }

    /// Closes the proof [`Body::open_result_proof`] opened (`settled`: the
    /// trait result settled): one over an incomplete goal is proved again
    /// once its inputs are complete (PA21 `infer-type-result`:
    /// `<u8 as Make>::make()` proves its result over `_`, then over
    /// `u16`).
    pub(super) fn close_result_proof(
        &mut self,
        node: u32,
        id: u32,
        (targs, args): (&[T], List),
        complete: bool,
        settled: bool,
    ) {
        let key = settled.then(|| (RESULT_KEY | id, args.0, 0, self.shallow_key(targs)));
        self.close_proof(key);
        if settled && !complete {
            self.sem
                .proofs
                .results_open
                .push((node, id, targs.to_vec(), args));
        }
    }

    /// Proves again each settled trait result whose inputs are now
    /// complete ([`Body::close_result_proof`]).
    pub(super) fn reprove_results(&mut self) {
        if self.sem.proofs.results_open.is_empty() || self.inf.probing() {
            return;
        }
        let open = std::mem::take(&mut self.sem.proofs.results_open);
        for (node, id, targs, args) in open {
            let types = &self.cx.out.types;
            let mut regions = Vec::new();
            if !targs
                .iter()
                .all(|&t| self.inf.regions_in(t, types, &mut regions))
            {
                self.sem.proofs.results_open.push((node, id, targs, args));
                continue;
            }
            // Its complete application is interned first, then the proof
            // normalizes it again ([`Body::reproved_result`]).
            let items = targs
                .iter()
                .map(|&t| self.complete(t))
                .collect::<Option<Vec<TyId>>>();
            if let Some(items) = &items {
                let list = self.cx.out.types.intern_list(items);
                self.cx.out.types.intern(super::ty::TyKind::Opaque {
                    id,
                    args,
                    targs: list,
                });
            }
            let complete = self.open_result_proof(node, id, &targs, args);
            if items.is_some() {
                self.reproved_result(id, &targs);
            }
            self.close_result_proof(node, id, (&targs, args), complete, true);
        }
    }

    /// The open proof's goal relations for use `node`'s application of
    /// `targs` (`Self` first) and lifetime arguments `args`, when the
    /// goal is complete (whether it is): each body region equal to
    /// itself, in region order; then, with `fresh`, each callee binder
    /// region the goal names opened by a fresh `quantified-proof` region
    /// equal to it, in binder order (PA21 `shorten`: `<S as
    /// F>::Out<'a>` at `S::make`, `3 = bound:0:0`).
    fn goal_relations(
        &mut self,
        node: u32,
        targs: &[T],
        args: List,
        (fresh, partial): (bool, bool),
    ) -> bool {
        let types = &self.cx.out.types;
        let mut own: Vec<Region> = Vec::new();
        let mut complete = true;
        if let Some(&first) = targs.first() {
            complete &= self.inf.regions_in(first, types, &mut own);
        }
        own.extend(types.list(args).iter().map(|&raw| Region::from_raw(raw)));
        for &t in targs.iter().skip(1) {
            complete &= self.inf.regions_in(t, types, &mut own);
        }
        let mut bound: Vec<u32> = own
            .iter()
            .filter_map(|r| r.as_bound())
            .filter(|b| b.0 == 0)
            .map(|b| b.1)
            .collect();
        // A trait result's proof over an open method argument opens its
        // binder all the same (`shared-method-input`: `<u8 as A>::f(&n)`
        // proves `opaque0<'^0, u8, ?T>` opening `'1`, then again over
        // `u8`), its own regions related once complete.
        if !complete && !(partial && !bound.is_empty()) {
            return false;
        }
        own.retain(|r| r.as_var().is_some());
        own.sort_by_key(|r| r.as_var());
        if complete {
            for r in own {
                self.proof_relation(false, r, r);
            }
        }
        // A goal's fn pointer binds regions of its own at depth 0.
        let pointer = targs.iter().any(|&t| {
            self.complete(t)
                .is_some_and(|t| super::prepass::has_fn_pointer(&self.cx.out.types, t))
        });
        if fresh && !pointer {
            bound.sort_unstable();
            bound.dedup();
            for k in bound {
                let q = self.fresh_region(NodeId::from_index(node), "quantified-proof");
                self.proof_relation(false, q, Region::bound(0, k));
                self.sem.proofs.openings.push((Region::bound(0, k), q));
            }
        }
        complete
    }

    /// Closes the proof [`Body::open_projection_proof`] opened (`settled`:
    /// its normalization settled): one over an incomplete goal is proved
    /// again as its inputs progress (PA21 `type-family`: `S::make(7u8)`
    /// proves `<S as F>::Out<_>`, then `<S as F>::Out<u8>`).
    pub(super) fn close_projection_proof(
        &mut self,
        at: u32,
        p: &Projection,
        complete: bool,
        settled: bool,
    ) {
        let key = settled.then(|| self.projection_key(p));
        self.close_proof(key);
        if settled && !complete {
            self.reprove_later(at, p);
        }
    }

    /// Whether projection `p`, its `Self` known and some input not,
    /// meets an assumption of its trait by its trait part: the rigid
    /// application settles for its use's proof, which is proved again as
    /// its inputs progress ([`Body::normalize_one`] waits for them). The
    /// reference: `T::wrap(v)` for `fn wrap<X>(x: X) -> Self::G<X>` under
    /// `T: F` proves `<T as F>::G<_>`, then `<T as F>::G<u8>`;
    /// `T::wrap(1u16, v)` under `T: F<u16>` proves `<T as F<_>>::G<_>`,
    /// `<T as F<u16>>::G<_>`, then `<T as F<u16>>::G<u8>`.
    pub(super) fn rigid_pending(&mut self, p: &Projection) -> bool {
        let Some(&first) = p.targs.first() else {
            return false;
        };
        if self.inf.shallow(first).as_canon().is_none()
            || !p.targs.iter().any(|&t| self.has_vars(t))
        {
            return false;
        }
        let nt = self.trait_part(p);
        let env = self.env();
        env.iter().filter(|a| a.def == p.owner).any(|a| {
            let items = self.cx.out.types.list(a.targs);
            if items.len() != nt {
                return false;
            }
            let items = items.to_vec();
            self.inf.probe();
            let ok = items
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
            self.inf.rollback();
            ok
        })
    }

    /// Watches the unbound variables of settled projection `p` (index
    /// `at`) to prove it again ([`Body::reprove`]).
    fn reprove_later(&mut self, at: u32, p: &Projection) {
        let mut vars = Vec::new();
        for &t in &p.targs {
            self.unbound_vars(t, &mut vars);
        }
        if vars.is_empty() {
            return;
        }
        self.sem.proofs.reprove.insert(at, ());
        for var in vars {
            self.inf.watch(var, at);
        }
    }

    /// Proves settled projection `at` again for its use once its inputs
    /// are complete (a partial binding waits), where they name no type
    /// parameter or lifetime: `S::make(7u8)` proves twice, `S::make(v)`
    /// for `v: T` once (`student.tests/pa21/body-types/family-proofs.rs`).
    pub(super) fn reprove(&mut self, at: u32) {
        if !self.sem.proofs.reprove.contains_key(&at) || self.inf.probing() {
            return;
        }
        let p = self.inf.projections[at as usize].clone();
        let types = &self.cx.out.types;
        let mut regions = Vec::new();
        if !p
            .targs
            .iter()
            .all(|&t| self.inf.regions_in(t, types, &mut regions))
        {
            self.reprove_later(at, &p);
            return;
        }
        self.sem.proofs.reprove.remove(&at);
        let global = p.targs.iter().all(|&t| {
            let t = self.complete(t);
            let types = &self.cx.out.types;
            t.is_some_and(|t| !types.has_params(t) && !types.has_regions(t))
        });
        if !global {
            return;
        }
        let complete = self.open_projection_proof(&p);
        self.close_projection_proof(at, &p, complete, true);
    }
}

impl Body<'_, '_> {
    /// Opens use `node`'s proof of a goal of a quantified predicate whose
    /// binder has `count` regions (the reference's leak-check scope):
    /// scope 1 is the binder, block 1 its openings (a fresh
    /// `quantified-proof` region each, in binder order), block 2 the
    /// candidate's regions (an impl's lifetimes, a quantified
    /// assumption's instance) as its commit makes them (PA21
    /// `higher-ranked-source/unused-local`).
    /// A value goal's proof (`value`) is the body's, the goal's node its
    /// source: its binder block has the aliases, every block past the
    /// first that source (PA21 `nominal-bound`: `let s = S { x: 7u8 }`
    /// for `struct S<T> where for<'a> T: A<'a>`).
    pub(super) fn open_goal_proof(&mut self, node: u32, count: u32, value: bool) {
        if !value && self.sem.proofs.visiting != 0 {
            self.open_shared_scope(node, count);
            return;
        }
        let start = self.cx.next_region;
        let source = u32::from(value);
        let block = |scope| Block {
            scope,
            aliases: value && scope == 1,
            source: source.min(scope),
            start,
            end: start,
            relations: Vec::new(),
            types: Vec::new(),
        };
        let root = self.root.index();
        self.cx.out.proofs.push(Proof {
            body: (self.file, root),
            source: (self.file, if value { root } else { node }),
            sources: if value {
                vec![(self.file, node)]
            } else {
                Vec::new()
            },
            scopes: vec![(0, count, 1)],
            owned: None,
            blocks: vec![block(0), block(1)],
        });
        let at = self.cx.out.proofs.len() - 1;
        self.sem.proofs.open.push((at, node));
        let opened: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(NodeId::from_index(node), "quantified-proof"))
            .collect();
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        proof.blocks[1].end = end;
        proof.blocks.push(Block {
            scope: 1,
            aliases: false,
            source,
            start: end,
            end,
            relations: Vec::new(),
            types: Vec::new(),
        });
        self.sem.proofs.goal = Some(GoalProof {
            opened,
            pairs: Vec::new(),
            outlives: Vec::new(),
            conditions: false,
            nested: Vec::new(),
            value,
        });
    }

    /// Closes the proof [`Body::open_goal_proof`] opened: its last block
    /// (after the candidate's, which is dropped when it made none)
    /// relates the goal to the candidate, then each opening to its
    /// binder region (`bound:0:k`), then the candidate's outlives.
    pub(super) fn close_goal_proof(&mut self) {
        let Some(mut goal) = self.sem.proofs.goal.take() else {
            return;
        };
        let Some((at, _)) = self.sem.proofs.open.pop() else {
            return;
        };
        self.sem.proofs.closed_shared = self.close_shared_scope(at, &mut goal);
        if self.sem.proofs.closed_shared {
            return;
        }
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        let start = proof.blocks[0].start;
        proof.blocks[0].end = end;
        if end > start {
            proof.owned = Some((start, end));
        }
        let candidate = proof
            .blocks
            .last_mut()
            .expect("a goal proof's candidate block");
        candidate.end = end;
        let source = candidate.source;
        // A value goal's candidate relates the goal; its last block
        // follows, empty.
        if goal.value {
            let pairs = goal.pairs.into_iter().chain(goal.nested);
            candidate
                .relations
                .extend(pairs.filter(|(g, c)| g != c).map(|(g, c)| (false, g, c)));
            candidate
                .relations
                .extend(goal.outlives.into_iter().map(|(l, s)| (true, l, s)));
            proof.blocks.push(Block {
                scope: 1,
                aliases: false,
                source,
                start: end,
                end,
                relations: Vec::new(),
                types: Vec::new(),
            });
            return;
        }
        if candidate.start != end {
            proof.blocks.push(Block {
                scope: 1,
                aliases: false,
                source,
                start: end,
                end,
                relations: Vec::new(),
                types: Vec::new(),
            });
        }
        let last = proof.blocks.last_mut().expect("a goal proof's last block");
        let pairs = goal.pairs.into_iter().chain(goal.nested);
        last.relations
            .extend(pairs.filter(|(g, c)| g != c).map(|(g, c)| (false, g, c)));
        last.relations.extend(
            goal.opened
                .iter()
                .enumerate()
                .map(|(k, &q)| (false, q, Region::bound(0, k as u32))),
        );
        last.relations
            .extend(goal.outlives.into_iter().map(|(l, s)| (true, l, s)));
    }

    /// The proof of quantified goal `targs` (`c`'s) that assumption `a`
    /// meets: the assumption's own regions are instantiated by fresh
    /// `quantified-proof` regions (its candidate block), the goal's types
    /// and lifetime arguments equal to its (PA21 `universal-inherent/
    /// assumed-concrete`: `where u8: for<'r> Tr<'r>` proves `for<'r> u8:
    /// Tr<'r>` as `1 = 2`, `1 = bound:0:0`).
    pub(super) fn assumption_goal_proof(
        &mut self,
        c: super::solve::Commit,
        targs: &[T],
        a: super::traits::TraitRef,
    ) {
        let count = self
            .cx
            .out
            .traits
            .quantified_refs
            .get(&a)
            .copied()
            .unwrap_or(0);
        self.counted_goal_proof(c, targs, (a, count));
    }

    /// [`Body::assumption_goal_proof`] by an assumption `a.0` with `a.1`
    /// own regions (an opaque type's quantified bound, PA21
    /// `inherited-universal`: `take(f())` for `take<T: for<'b> Read<'b>>`
    /// and `f() -> impl All`, `trait All: for<'a> Read<'a>`).
    pub(super) fn counted_goal_proof(
        &mut self,
        c: super::solve::Commit,
        targs: &[T],
        (a, count): (super::traits::TraitRef, u32),
    ) {
        self.open_goal_proof(c.node.index(), c.binder, false);
        let inst: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(c.node, "quantified-proof"))
            .collect();
        let open = |r: Region, d: u32| match super::quantified::local_slot(r, d) {
            Some(i) => inst.get(i as usize).copied().unwrap_or(r),
            None => r,
        };
        // Own regions inside function pointers relate at their depth
        // (PA21 `nested-callable`: `take(f())` for `take<T: for<'a>
        // Read<fn(&'a u8)>>` relates the opening to the bound's instance).
        let mut pairs: Vec<(Region, Region, u32)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
        for (&g, &t) in targs.iter().zip(&items) {
            if let Some(g) = self.resolve(g) {
                super::quantified::depth_pairs(&self.cx.out.types, g, t, &mut pairs);
            }
        }
        let goal: Vec<Region> = c.regions.map_or(Vec::new(), |l| {
            self.cx
                .out
                .types
                .list(l)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect()
        });
        let own: Vec<Region> = self
            .cx
            .out
            .types
            .list(a.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        pairs.extend(goal.into_iter().zip(own).map(|(g, r)| (g, r, 0)));
        let aliases = std::mem::take(&mut self.aliases);
        if let Some(proof) = &mut self.sem.proofs.goal {
            for (g, r, d) in pairs {
                let (g, r) = (
                    super::semantic::alias(&aliases, proof.open(g, d)),
                    super::semantic::alias(&aliases, open(r, d)),
                );
                if g.as_bound().is_none() && r.as_bound().is_none() {
                    proof.relate((g, r));
                }
            }
        }
        self.aliases = aliases;
        self.close_goal_proof();
    }

    /// Records an impl condition's quantified goal `trait_def` over
    /// `targs` and lifetime arguments `regions` (its own regions the
    /// binder's) as a quantifier instance, once its types are known (PA21
    /// `implementation-bound`: `impl<T> B for T where for<'a> T: A<'a>`
    /// at `f::<u8>()` lists `for<'a> u8: A<'a>`).
    pub(super) fn condition_instance(
        &mut self,
        binder: u32,
        trait_def: u32,
        targs: &[T],
        regions: Option<List>,
    ) {
        let Some(items) = targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let types = &mut self.cx.out.types;
        let targs = types.intern_list(&items);
        let r = super::traits::TraitRef {
            def: trait_def,
            args: regions.unwrap_or(List::EMPTY),
            targs,
        };
        let subject = types.list(targs)[0];
        self.cx
            .out
            .quantified_instances
            .push((binder, subject, super::semantic::Bound::Trait(r)));
    }

    /// The body's quantified assumptions with their binders' region
    /// counts (none without quantified predicates in the crate).
    pub(super) fn quantified_env(&mut self) -> Vec<(super::traits::TraitRef, u32)> {
        if self.cx.out.traits.quantified_refs.is_empty() || !self.cx.semantics {
            return Vec::new();
        }
        let env = self.env();
        let refs = &self.cx.out.traits.quantified_refs;
        env.iter()
            .filter_map(|a| refs.get(a).map(|&n| (*a, n)))
            .collect()
    }

    /// Opens use `node`'s proof under the function pointer binders
    /// `scopes` (outermost first): scope `d` is the `d`th pointer's,
    /// block 1 the innermost's.
    pub(super) fn open_scoped_proof(&mut self, node: u32, scopes: &[u32]) {
        let start = self.cx.next_region;
        let block = |scope| Block {
            scope,
            aliases: false,
            source: 0,
            start,
            end: start,
            relations: Vec::new(),
            types: Vec::new(),
        };
        let depth = scopes.len() as u32;
        self.cx.out.proofs.push(Proof {
            body: (self.file, self.root.index()),
            source: (self.file, node),
            sources: Vec::new(),
            scopes: scopes
                .iter()
                .enumerate()
                .map(|(d, &n)| (d as u32, n, d as u32 + 1))
                .collect(),
            owned: None,
            blocks: vec![block(0), block(depth)],
        });
        self.sem
            .proofs
            .open
            .push((self.cx.out.proofs.len() - 1, node));
    }

    /// Closes the innermost open proof, kept: its blocks span the regions
    /// made since it opened.
    pub(super) fn finish_proof(&mut self) {
        let Some((at, _)) = self.sem.proofs.open.pop() else {
            return;
        };
        let end = self.cx.next_region;
        let proof = &mut self.cx.out.proofs[at];
        let start = proof.blocks[0].start;
        for b in &mut proof.blocks {
            b.end = end;
        }
        if end > start {
            proof.owned = Some((start, end));
        }
    }

    /// A signature proof's instance of the quantified assumption `a`
    /// (`a.1` binder regions) that proves `projection`: a fresh region
    /// per binder region at `node` (`origin`'s), the projection's lifetime
    /// arguments (`regions` as their proof's `vars`) equal to the binder
    /// regions they meet, as region equalities at depth 0, else relations
    /// of the open proof (PA21 `higher-ranked-source/blanket-projection`:
    /// `<T as A<'static>>::Out` under `for<'a> T: A<'a>` is `'static =
    /// 1`; `nested-callable-projection` under a pointer's binder).
    pub(super) fn assumption_instance(
        &mut self,
        node: NodeId,
        (depth, origin): (u32, &'static str),
        (regions, vars): (&[Region], &[Region]),
        projection: TyId,
        a: (super::traits::TraitRef, u32),
    ) {
        let inst: Vec<Region> = (0..a.1).map(|_| self.fresh_region(node, origin)).collect();
        let super::ty::TyKind::Projection { args, .. } = self.cx.out.types.kind(projection) else {
            return;
        };
        let types = &self.cx.out.types;
        let pairs: Vec<(Region, Region)> = types
            .list(args)
            .iter()
            .zip(types.list(a.0.args))
            .filter_map(|(&g, &l)| {
                let g = Region::from_raw(g);
                let i = super::quantified::local_slot(Region::from_raw(l), 0)?;
                let g = regions.iter().position(|&r| r == g).map_or(g, |k| vars[k]);
                Some((g, *inst.get(i as usize)?))
            })
            .collect();
        let body = (self.file, self.root.index());
        for (g, q) in pairs {
            match depth {
                0 => self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: q.raw(),
                }),
                _ => self.proof_relation(false, g, q),
            }
        }
        if depth == 0 && self.cx.semantics {
            self.assumption_goal(regions, vars, projection, a);
        }
    }

    /// The semantic view's rows of a depth-0 signature proof of
    /// `projection` by quantified assumption `a`: the projection in its
    /// body form (an item lifetime its universal alias, else the first
    /// signature proof region of it: `<T as A<'1>>::Out` for both sites
    /// of `fn f<'b, T>(x: <T as A<'b>>::Out) -> <T as A<'b>>::Out`,
    /// `higher-ranked-source/captured-static`) and the goal's quantifier instance (the assumption's own
    /// lifetimes kept, the others the goal's: `for<> T: A<'2>` under
    /// `for<> T: A<'x>`; PA21 `equality-empty-binder`, probes
    /// `/tmp/l130/C/probes/eb{1,2,5,6}`).
    fn assumption_goal(
        &mut self,
        regions: &[Region],
        vars: &[Region],
        projection: TyId,
        a: (super::traits::TraitRef, u32),
    ) {
        let body_form: Vec<Region> = regions
            .iter()
            .zip(vars)
            .map(|(&r, &v)| {
                match r
                    .as_bound()
                    .and_then(|(d, j)| self.aliases.get(j as usize).filter(|_| d == 0))
                {
                    Some(&alias) => alias,
                    None => self
                        .sem
                        .sig_opened
                        .iter()
                        .flat_map(|s| s.2.iter())
                        .find(|p| p.0 == r)
                        .map_or(v, |p| p.1),
                }
            })
            .collect();
        self.cx.out.types.map_vars(projection, regions, &body_form);
        let super::ty::TyKind::Projection { args, .. } = self.cx.out.types.kind(projection) else {
            return;
        };
        let types = &mut self.cx.out.types;
        let raws: Vec<u32> = types
            .list(args)
            .iter()
            .zip(types.list(a.0.args))
            .map(
                |(&g, &l)| match super::quantified::is_local(Region::from_raw(l)) {
                    true => l,
                    false => regions
                        .iter()
                        .position(|&r| r.raw() == g)
                        .map_or(g, |k| vars[k].raw()),
                },
            )
            .collect();
        let r = super::traits::TraitRef {
            def: a.0.def,
            args: types.intern_list(&raws),
            targs: a.0.targs,
        };
        let subject = types.list(r.targs)[0];
        self.cx
            .out
            .quantified_instances
            .push((a.1, subject, super::semantic::Bound::Trait(r)));
    }

    /// Records quantified goal `p`'s type templates (under the use's
    /// early lifetimes `given`) and arguments `targs` at `node` when they
    /// name its binder's regions ([`Body::opened_goal_types`]).
    pub(super) fn note_goal_template(
        &mut self,
        node: NodeId,
        p: &super::traits::TraitRef,
        given: bool,
        targs: &[T],
    ) {
        let types = &self.cx.out.types;
        let items: Vec<TyId> = types.list(p.targs).to_vec();
        if given
            || !items
                .iter()
                .any(|&t| super::quantified::has_local(types, t))
        {
            return;
        }
        self.sem
            .goal_templates
            .entry((node.index(), p.def))
            .or_insert_with(|| (items, targs.to_vec()));
    }

    /// The types of the quantified goal of `trait_def` at `node` being
    /// proved, its binder's regions opened, interned at once from its
    /// templates (PA21 `higher-ranked-source/reference-subject`: `for<'a>
    /// &'a T: A<'a>` at `f::<u8>()` is `&'1 u8`, never `&'a u8`). `None`
    /// outside a goal proof, or for templates naming other bound regions.
    pub(super) fn opened_goal_types(&mut self, node: NodeId, trait_def: u32) -> Option<Vec<TyId>> {
        let opened = self.sem.proofs.goal.as_ref()?.opened.clone();
        let (templates, targs) = self.sem.goal_templates.remove(&(node.index(), trait_def))?;
        let closed: Vec<TyId> = targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let types = &mut self.cx.out.types;
        // The binder's own regions as `bound(0, _)` (the predicate's
        // canonical form), then the openings and arguments for them.
        if templates
            .iter()
            .any(|&t| super::declproof::escapes(types, t, super::quantified::QDEPTH))
        {
            return None;
        }
        let canonical = |r: Region, depth: u32| match super::quantified::local_slot(r, depth) {
            Some(i) => Region::bound(depth, i),
            None => r,
        };
        let mut memo = FxMap::default();
        let out = templates
            .into_iter()
            .map(|t| {
                let c =
                    super::declproof::map_outer::<true, true>(types, t, 0, &canonical, &mut memo);
                types.subst(
                    c,
                    super::ty::Subst {
                        regions: Some(&opened),
                        types: &closed,
                    },
                )
            })
            .collect();
        Some(out)
    }

    /// The types of goal `targs` of `trait_def` an impl commit at `node`
    /// relates: opened ([`Body::opened_goal_types`]) or complete.
    pub(super) fn commit_goal_types(
        &mut self,
        node: NodeId,
        trait_def: u32,
        targs: &[T],
    ) -> Vec<Option<TyId>> {
        match self.opened_goal_types(node, trait_def) {
            Some(items) => items.into_iter().map(Some).collect(),
            None => targs.iter().map(|&t| self.complete(t)).collect(),
        }
    }

    /// Whether a committed goal over binder `binder` is proved under it.
    pub(super) fn goal_proof_due(&self, binder: u32) -> bool {
        binder > 0 && self.cx.semantics && !self.inf.probing() && self.sem.proofs.goal.is_none()
    }
}

/// The quantified assumption among `quantified` that proves projection
/// `projection`: one of its trait over its `Self`.
pub fn quantifying(
    types: &super::ty::Types,
    quantified: &[(super::traits::TraitRef, u32)],
    projection: TyId,
) -> Option<(super::traits::TraitRef, u32)> {
    if quantified.is_empty() {
        return None;
    }
    let super::ty::TyKind::Projection { owner, targs, .. } = types.kind(projection) else {
        return None;
    };
    let subject = types.list(targs).first()?;
    quantified
        .iter()
        .find(|(a, _)| a.def == owner && types.list(a.targs).first() == Some(subject))
        .copied()
}

/// The row counts: proofs, scopes, blocks, sources, owned, relations,
/// types.
#[derive(Default)]
pub struct ProofCounts {
    pub proofs: usize,
    pub scopes: usize,
    pub blocks: usize,
    pub sources: usize,
    pub owned: usize,
    pub relations: usize,
    pub types: usize,
}

fn region(line: &mut String, r: Region) {
    let _ = r.write(line);
}

/// Writes the proof rows in insertion order.
pub fn write_proofs(
    proofs: &[Proof],
    names: &ParamNames,
    records: &mut Records<'_, impl Write>,
    line: &mut String,
) -> io::Result<ProofCounts> {
    let mut c = ProofCounts::default();
    let row = |records: &mut Records<'_, _>, line: &String| -> io::Result<()> {
        records.push(line.as_bytes());
        records.end()
    };
    let live = proofs.iter().filter(|p| p.body.0 != NONE);
    for (id, p) in live.enumerate() {
        line.clear();
        let _ = write!(
            line,
            "proof {id} body={}:{} source={}:{} pending",
            p.body.0, p.body.1, p.source.0, p.source.1
        );
        row(records, line)?;
        c.proofs += 1;
        for (index, s) in p.sources.iter().enumerate() {
            line.clear();
            let _ = write!(
                line,
                "proof-source proof={id} index={index} source={}:{}",
                s.0, s.1
            );
            row(records, line)?;
            c.sources += 1;
        }
        for (k, &(parent, regions, depth)) in p.scopes.iter().enumerate() {
            line.clear();
            let _ = write!(
                line,
                "proof-scope proof={id} scope={} parent={parent} regions={regions} depth={depth}",
                k + 1
            );
            row(records, line)?;
            c.scopes += 1;
        }
        if let Some((start, end)) = p.owned {
            line.clear();
            let _ = write!(line, "proof-owned proof={id} start={start} end={end}");
            row(records, line)?;
            c.owned += 1;
        }
        for (index, b) in p.blocks.iter().enumerate() {
            line.clear();
            let _ = write!(
                line,
                "proof-block proof={id} index={index} scope={} aliases={} source={} start={} end={}",
                b.scope, b.aliases, b.source, b.start, b.end
            );
            row(records, line)?;
            c.blocks += 1;
            for &(outlives, left, right) in &b.relations {
                line.clear();
                let kind = if outlives { "outlives" } else { "equal" };
                let _ = write!(
                    line,
                    "proof-relation proof={id} block={index} kind={kind} left="
                );
                region(line, left);
                line.push_str(" right=");
                region(line, right);
                row(records, line)?;
                c.relations += 1;
            }
            for &(ty, shorter) in &b.types {
                line.clear();
                let _ = write!(
                    line,
                    "proof-type proof={id} block={index} type={} shorter=",
                    names.id(ty)
                );
                region(line, shorter);
                row(records, line)?;
                c.types += 1;
            }
        }
    }
    Ok(c)
}

/// Pushes `ty`'s component types (a projection's inputs, a function's
/// inputs then result).
pub(super) fn type_children(types: &super::ty::Types, ty: TyId, out: &mut Vec<TyId>) {
    use super::ty::TyKind;
    match types.kind(ty) {
        TyKind::Reference { referent: e, .. }
        | TyKind::Pointer { pointee: e, .. }
        | TyKind::Slice(e)
        | TyKind::Array { elem: e, .. }
        | TyKind::ArrayN { elem: e, .. } => out.push(e),
        TyKind::Tuple(items)
        | TyKind::Adt { targs: items, .. }
        | TyKind::Projection { targs: items, .. }
        | TyKind::Opaque { targs: items, .. } => out.extend_from_slice(types.list(items)),
        TyKind::Function { params, result, .. } => {
            out.extend_from_slice(types.list(params));
            out.push(result);
        }
        _ => {}
    }
}
