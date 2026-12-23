//! The generic-semantics view's proof of a use's where-clause goal whose
//! subject holds projections under fn pointers (PA21 `contracts/
//! callables`: `(for<'a> fn(&'a u8) -> <T as A<'a>>::Out): Accept` at
//! `f::<u8>()`).
//!
//! The reference normalizes such a subject as its goal is reached: it
//! interns the subject with every region `'static` (its key), then opens
//! one proof whose scopes are the subject's fn pointers holding
//! projections (each a child of its enclosing pointer's, in fold order:
//! a tuple's items, a pointer's parameters then its result). Entering a
//! pointer opens its binder by fresh `quantified-proof` regions; a
//! projection opens innermost binder first (each step interned), selects
//! its impl with a fresh region per impl lifetime (its candidate block)
//! and interns the impl's value under them. Closing, each scope with
//! relations gets a block: its projections' goal/impl region pairs, the
//! latest first, then each opening equal to its binder region. A block
//! starts where the last one ended unless that one is the same scope's
//! and empty. The selections record no implementation uses.

use super::body::Body;
use super::infer::{T, View};
use super::proofrows::{Block, Proof};
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::FxMap;
use crate::syntax::NodeId;

/// Whether `t` names a projection under a fn pointer.
pub(super) fn projected_under_pointer(types: &super::ty::Types, t: TyId) -> bool {
    let mut stack = vec![(t, false)];
    while let Some((t, under)) = stack.pop() {
        if !types.has_projections(t) {
            continue;
        }
        match types.kind(t) {
            TyKind::Projection { .. } if under => return true,
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&p| (p, true)));
                stack.push((result, true));
            }
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().map(|&p| (p, under)))
            }
            TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
                stack.push((elem, under))
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => stack.push((inner, under)),
            _ => {}
        }
    }
    false
}

/// A pointer goal proof in progress.
#[derive(Default)]
pub(super) struct Walk {
    blocks: Vec<Block>,
    /// Scopes `1..`: `(parent, regions, depth)`.
    scopes: Vec<(u32, u32, u32)>,
    /// Each scope's binder openings and its region pairs.
    openings: Vec<Vec<Region>>,
    pairs: Vec<Vec<(Region, Region)>>,
    /// The enclosing scopes, outermost first.
    chain: Vec<u32>,
    /// The parts folded, by scope depth: the fold meets an equal part
    /// once (`(F, F)` opens one scope); the projections normalized, by
    /// opened application.
    seen: FxMap<(u32, TyId), ()>,
    opened: FxMap<TyId, ()>,
    /// Normal forms under the projection's own binder regions.
    normals: FxMap<TyId, TyId>,
}

impl Body<'_, '_> {
    /// The semantic view interns a function's closed instantiated
    /// predicates before its item, as the reference adds a use's
    /// obligations first (`independent-assumptions/dispatch-run`).
    pub(super) fn closed_use_preds(&mut self, def: u32, targs: &[T]) {
        let closed: Vec<TyId> = targs.iter().map(|t| t.0).collect();
        let owner = self.cx.pred_owner(def);
        for p in self.cx.unopened_use_preds(owner) {
            let mut items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
            // An equality's projection precedes its value
            // (`equations/header-formed`).
            let value = match self.cx.out.traits.is_equality(p.def) {
                true => items.pop(),
                false => None,
            };
            if super::eqproof::interned_at_goal(
                &self.cx.out.types,
                &self.cx.out.traits,
                &p,
                &closed,
                (&items, value.is_some()),
            ) {
                continue;
            }
            let inputs: Vec<TyId> = items
                .into_iter()
                .map(|t| {
                    self.cx.out.types.subst_in_order(
                        t,
                        super::ty::Subst {
                            regions: None,
                            types: &closed,
                        },
                    )
                })
                .collect();
            if value.is_some() && self.cx.out.types.list(p.args).is_empty() {
                // Listed with the item ([`Body::list_use_equalities`]).
                continue;
            }
            if let Some(value) = value {
                let owner =
                    self.cx.out.traits.decls[self.cx.out.traits.assoc_of[&p.def] as usize].def;
                let targs = self.cx.out.types.intern_list(&inputs);
                self.cx.out.types.intern(super::ty::TyKind::Projection {
                    def: p.def,
                    owner,
                    args: p.args,
                    targs,
                });
                self.cx.out.types.subst(
                    value,
                    super::ty::Subst {
                        regions: None,
                        types: &closed,
                    },
                );
            }
        }
    }

    /// Goal argument template `t` of predicate `p` instantiated under
    /// `targs`: in the semantic view, one of a closed use naming a
    /// projection under a fn pointer interns nothing now; its goal's visit
    /// interns it whole, in order ([`Body::pointer_goal_proof`]).
    /// A commit's condition's (not `top`) arguments are those its impl
    /// matched.
    pub(super) fn goal_item(
        &mut self,
        p: &super::traits::TraitRef,
        t: TyId,
        targs: &[T],
        top: bool,
    ) -> T {
        let closed: Option<Vec<TyId>> = match (
            self.cx.semantics && !self.inf.probing() && !self.cx.out.traits.is_equality(p.def),
            top,
        ) {
            (true, true) => targs.iter().map(|t| t.as_canon()).collect(),
            (true, false) if projected_under_pointer(&self.cx.out.types, t) => {
                targs.iter().map(|&t| self.complete(t)).collect()
            }
            _ => None,
        };
        let deferred = closed.filter(|c| {
            !c.iter().any(|&x| self.cx.out.types.has_params(x))
                && projected_under_pointer(&self.cx.out.types, t)
        });
        let Some(closed) = deferred else {
            // A projection naming a quantified goal's binder is interned
            // by its proof ([`super::subjectproof`]), never in this form.
            let quiet =
                self.cx.semantics && super::subjectproof::names_binder(&self.cx.out.types, t);
            self.inf.quiet_closed = quiet;
            let goal = self.inf.instantiate(&mut self.cx.out.types, t, targs);
            self.inf.quiet_closed = false;
            return goal;
        };
        self.inf.quiet_closed = true;
        let goal = self.inf.instantiate(&mut self.cx.out.types, t, targs);
        self.inf.quiet_closed = false;
        self.sem.pointer_templates.insert(goal, (t, closed));
        goal
    }

    /// Holds projections `nested` (each under a fn pointer, none a goal
    /// argument itself) under the goal argument of `targs` naming its
    /// variable, the first: its goal's visit proves them
    /// ([`Body::pointer_goal_proof`]). Each argument is walked once.
    pub(super) fn hold_pointer_subjects(&mut self, nested: &[usize], targs: &[T]) {
        let mut owner: FxMap<u32, T> = FxMap::default();
        let mut found = Vec::new();
        for &t in targs {
            found.clear();
            self.unbound_vars(t, &mut found);
            for &id in &found {
                owner.entry(id).or_insert(t);
            }
        }
        for &at in nested {
            // One over a parameter is the caller's assumption's: the
            // reference proves nothing at the use (a generic caller
            // forwarding its own where-clause).
            let var = self.inf.projections[at].var;
            let first = self.inf.projections[at].targs.first().copied();
            let rigid = first.is_some_and(|s| {
                self.inf
                    .shallow(s)
                    .as_canon()
                    .is_some_and(|c| self.cx.out.types.has_params(c))
            });
            let View::Var(id) = self.view(var) else {
                continue;
            };
            if rigid {
                continue;
            }
            if let Some(&t) = owner.get(&id) {
                self.inf.projections[at].equality = false;
                self.sem.held.entry(t).or_default().push(at as u32);
                self.sem.pointer_held.insert(at as u32, ());
            }
        }
    }

    /// Proves goal argument `t`'s held pointer projections `ats` (see the
    /// module documentation) and settles them; one the proof did not
    /// normalize settles as any held subject does.
    pub(super) fn pointer_goal_proof(&mut self, t: T, ats: Vec<u32>) -> super::TResult<()> {
        let node = NodeId::from_index(self.inf.projections[ats[0] as usize].goal_at);
        let mut w = Walk::default();
        let start = self.cx.next_region;
        w.blocks.push(super::sharedproof::empty_block(0, start));
        if self.walk_subject(&mut w, node, t) {
            self.close_pointer_proof(&mut w, node, start);
        }
        self.settle_pointers(&w, ats)
    }

    /// Folds goal argument `t`'s subject into `w`, keyed first (see the
    /// module documentation). Whether it had one.
    fn walk_subject(&mut self, w: &mut Walk, node: NodeId, t: T) -> bool {
        let subject = match self.sem.pointer_templates.remove(&t) {
            Some((template, closed)) => Some(self.cx.out.types.subst_in_order(
                template,
                Subst {
                    regions: None,
                    types: &closed,
                },
            )),
            None => self.subject_type(t),
        };
        let Some(subject) = subject else {
            return false;
        };
        if self.cx.out.types.has_regions(subject) {
            self.cx.out.types.static_regions(subject);
        }
        self.walk_pointers(w, node, subject);
        true
    }

    /// Settles held pointer projections `ats` by the normal forms `w`
    /// found; one it did not normalize settles as any held subject does.
    fn settle_pointers(&mut self, w: &Walk, ats: Vec<u32>) -> super::TResult<()> {
        for at in ats {
            self.sem.pointer_held.remove(&at);
            let p = self.inf.projections[at as usize].clone();
            if p.done {
                continue;
            }
            let normal = self
                .subject_type(p.var)
                .and_then(|ty| w.normals.get(&ty).copied());
            match normal {
                Some(n) => {
                    self.inf.projections[at as usize].done = true;
                    self.sem.pointer_normal.insert(at, ());
                    if self
                        .inf
                        .unify(p.var, T::canon(n), &self.cx.out.types)
                        .is_err()
                    {
                        return Err(self.equality_mismatch(&p));
                    }
                }
                None => {
                    self.settle_projection(at, true)?;
                }
            }
        }
        Ok(())
    }

    /// Holds the projections from `first` on under fn pointers in the
    /// arguments of the condition goals from `goals` on, pushed by a
    /// commit at `node`: the conditions' proof normalizes them first
    /// ([`super::sharedproof`]).
    pub(super) fn hold_condition_pointers(&mut self, node: NodeId, first: usize, goals: usize) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        let nested: Vec<usize> = (first..self.inf.projections.len())
            .filter(|&at| self.inf.projections[at].pointers > 0)
            .collect();
        if nested.is_empty() {
            return;
        }
        for &at in &nested {
            self.inf.projections[at].goal_at = node.index();
        }
        let targs: Vec<T> = self.goals[goals.min(self.goals.len())..]
            .iter()
            .flat_map(|g| g.targs.iter().copied())
            .collect();
        self.hold_pointer_subjects(&nested, &targs);
    }

    /// Enters the goal at `read` of a pass: a goal of another commit's
    /// conditions than the last records the last's shared proof, and the
    /// new conditions' held pointer subjects open theirs (see
    /// [`super::sharedproof`]).
    pub(super) fn enter_conditions(&mut self, read: usize) -> super::TResult<()> {
        let group = self.goals[read].group;
        if group == self.sem.proofs.entered {
            return Ok(());
        }
        self.flush_shared_proof();
        self.sem.proofs.entered = group;
        if group == 0 || self.inf.probing() || self.sem.pointer_held.is_empty() {
            return Ok(());
        }
        // A commit's conditions are pushed together: they stay a run.
        let mut subjects: Vec<(T, Vec<u32>)> = Vec::new();
        for at in read..self.goals.len() {
            if self.goals[at].group != group {
                break;
            }
            for k in 0..self.goals[at].targs.len() {
                let t = self.goals[at].targs[k];
                let Some(ats) = self.sem.held.remove(&t) else {
                    continue;
                };
                let (under, plain): (Vec<u32>, Vec<u32>) = ats
                    .into_iter()
                    .partition(|at| self.sem.pointer_held.contains_key(at));
                if !plain.is_empty() {
                    self.sem.held.insert(t, plain);
                }
                if !under.is_empty() {
                    subjects.push((t, under));
                }
            }
        }
        let Some(first) = subjects.first() else {
            return Ok(());
        };
        let node = NodeId::from_index(self.inf.projections[first.1[0] as usize].goal_at);
        let mut w = Walk::default();
        let start = self.cx.next_region;
        w.blocks.push(super::sharedproof::empty_block(0, start));
        let mut walked = false;
        for &(t, _) in &subjects {
            walked |= self.walk_subject(&mut w, node, t);
        }
        if walked {
            let end = self.cx.next_region;
            if w.blocks.len() > 1 {
                w.blocks.last_mut().expect("a scope block").end = end;
            }
            let mut closing = Vec::new();
            for s in 0..w.scopes.len() {
                let mut b = super::sharedproof::empty_block(s as u32 + 1, end);
                b.relations = w.pairs[s]
                    .iter()
                    .rev()
                    .map(|&(g, c)| (false, g, c))
                    .collect();
                b.relations.extend(
                    w.openings[s]
                        .iter()
                        .enumerate()
                        .map(|(k, &q)| (false, q, Region::bound(0, k as u32))),
                );
                closing.push(b);
            }
            self.cx.out.proofs.push(Proof {
                body: (self.file, self.root.index()),
                source: (self.file, node.index()),
                sources: Vec::new(),
                scopes: std::mem::take(&mut w.scopes),
                owned: None,
                blocks: std::mem::take(&mut w.blocks),
            });
            let at = self.cx.out.proofs.len() - 1;
            self.sem.proofs.shared = Some(super::sharedproof::SharedProof {
                group,
                at,
                closing,
                end,
                quantified: Vec::new(),
            });
        }
        let mut result = Ok(());
        self.sem.goal_pass = true;
        for (_, ats) in subjects {
            if result.is_ok() {
                result = self.settle_pointers(&w, ats);
            }
        }
        self.sem.goal_pass = false;
        result
    }

    /// Records the proof [`Body::walk_pointers`] built.
    fn close_pointer_proof(&mut self, w: &mut Walk, node: NodeId, start: u32) {
        let end = self.cx.next_region;
        if w.blocks.len() > 1 {
            w.blocks.last_mut().expect("a scope block").end = end;
        }
        for s in 0..w.scopes.len() {
            let mut relations: Vec<(bool, Region, Region)> = w.pairs[s]
                .iter()
                .rev()
                .map(|&(g, c)| (false, g, c))
                .collect();
            relations.extend(
                w.openings[s]
                    .iter()
                    .enumerate()
                    .map(|(k, &q)| (false, q, Region::bound(0, k as u32))),
            );
            if relations.is_empty() {
                continue;
            }
            self.pointer_block(w, s as u32 + 1);
            w.blocks.last_mut().expect("a scope block").relations = relations;
        }
        w.blocks[0].end = end;
        self.cx.out.proofs.push(Proof {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            sources: Vec::new(),
            scopes: std::mem::take(&mut w.scopes),
            owned: (end > start).then_some((start, end)),
            blocks: std::mem::take(&mut w.blocks),
        });
    }

    /// Makes scope `scope`'s block current: the last block when it is the
    /// scope's and empty, else a new one where the last ends.
    fn pointer_block(&mut self, w: &mut Walk, scope: u32) {
        let at = self.cx.next_region;
        let n = w.blocks.len();
        let last = w.blocks.last_mut().expect("block 0");
        if n > 1 && last.scope == scope && last.start == at {
            return;
        }
        if n > 1 {
            last.end = at;
        }
        w.blocks.push(Block {
            scope,
            aliases: false,
            source: 0,
            start: at,
            end: at,
            relations: Vec::new(),
            types: Vec::new(),
        });
    }

    /// Folds subject part `ty` (see the module documentation).
    fn walk_pointers(&mut self, w: &mut Walk, node: NodeId, ty: TyId) {
        if !self.cx.out.types.has_projections(ty) {
            return;
        }
        let kind = self.cx.out.types.kind(ty);
        if !matches!(kind, TyKind::Projection { .. })
            && w.seen.insert((w.chain.len() as u32, ty), ()).is_some()
        {
            return;
        }
        match kind {
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                for t in self.cx.out.types.list(items).to_vec() {
                    self.walk_pointers(w, node, t);
                }
            }
            TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
                self.walk_pointers(w, node, elem)
            }
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => self.walk_pointers(w, node, inner),
            TyKind::Function {
                binders,
                params,
                result,
                ..
            } => {
                let id = w.scopes.len() as u32 + 1;
                let parent = w.chain.last().copied().unwrap_or(0);
                w.scopes
                    .push((parent, u32::from(binders), w.chain.len() as u32 + 1));
                self.pointer_block(w, id);
                let opened: Vec<Region> = (0..binders)
                    .map(|_| self.fresh_region(node, "quantified-proof"))
                    .collect();
                w.openings.push(opened);
                w.pairs.push(Vec::new());
                w.chain.push(id);
                for t in self.cx.out.types.list(params).to_vec() {
                    self.walk_pointers(w, node, t);
                }
                self.walk_pointers(w, node, result);
                w.chain.pop();
            }
            TyKind::Projection { .. } if !w.chain.is_empty() => {
                self.pointer_projection(w, node, ty)
            }
            _ => {}
        }
    }

    /// Normalizes projection `ty` met in the innermost scope of `w`'s
    /// chain (see the module documentation).
    fn pointer_projection(&mut self, w: &mut Walk, node: NodeId, ty: TyId) {
        let scope = *w.chain.last().expect("a scope");
        let mut opened = ty;
        for &s in w.chain.iter().rev() {
            let args = w.openings[s as usize - 1].clone();
            opened = self.cx.out.types.open_binder(opened, &args);
        }
        if w.opened.insert(opened, ()).is_some() {
            return;
        }
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.cx.out.types.kind(opened)
        else {
            return;
        };
        let goal: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let (_, own) = self.cx.out.types.family_counts(def);
        if own != 0 || goal.is_empty() {
            return;
        }
        let goal_t: Vec<T> = goal.iter().map(|&t| T::canon(t)).collect();
        let mut viable = Vec::new();
        for imp in self.goal_candidates(owner, Some(goal_t[0])) {
            self.inf.probe();
            let matched = self.match_impl(imp, &goal_t).is_some();
            self.inf.rollback();
            if matched && self.impl_may_apply(imp, &goal_t, true) {
                viable.push(imp);
            }
        }
        let &[imp] = viable.as_slice() else {
            return;
        };
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let Some(member) = self.cx.out.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == def)
            .map(|m| m.1)
        else {
            return;
        };
        let Some(&template) = self.cx.out.traits.assoc_ty.get(&member) else {
            return;
        };
        if self.cx.out.types.has_projections(template) {
            return;
        }
        // The candidate's regions.
        self.pointer_block(w, scope);
        let count = self.cx.impl_lifetime_count(self_def);
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        let Some(vars) = self.match_impl(imp, &goal_t) else {
            return;
        };
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(&goal) {
            let t = self.cx.out.types.subst(t, s);
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        pairs.extend(
            given
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
        );
        let v = self.cx.out.types.subst(template, s);
        let inst = self.inf.instantiate(&mut self.cx.out.types, v, &vars);
        let Some(under) = self.complete(inst) else {
            return;
        };
        // The value under the projection's own binder regions.
        let depth = w.chain.len();
        let (mut from, mut to) = (Vec::new(), Vec::new());
        for &(g, c) in &pairs {
            if c.as_var().is_none() || from.contains(&c) {
                continue;
            }
            let back = w.chain.iter().enumerate().find_map(|(j, &s)| {
                let k = w.openings[s as usize - 1].iter().position(|&q| q == g)?;
                Some(Region::bound((depth - 1 - j) as u32, k as u32))
            });
            from.push(c);
            to.push(back.unwrap_or(g));
        }
        let kept = pairs
            .into_iter()
            .filter(|&(g, c)| g != c && g.as_bound().is_none() && c.as_bound().is_none());
        w.pairs[scope as usize - 1].extend(kept);
        let normal = if from.is_empty() {
            under
        } else {
            self.cx.out.types.map_vars(under, &from, &to)
        };
        w.normals.entry(ty).or_insert(normal);
    }

    /// Goal argument `t` as a canonical type, its pending projections'
    /// variables as their applications (interned when the use's
    /// predicates were).
    fn subject_type(&mut self, t: T) -> Option<TyId> {
        let t = self.inf.shallow(t);
        if let Some(c) = t.as_canon() {
            return Some(c);
        }
        if let Some((at, false)) = self.inf.projection_state(t) {
            let p = self.inf.projections[at as usize].clone();
            let items: Vec<TyId> = p
                .targs
                .iter()
                .map(|&x| self.subject_type(x))
                .collect::<Option<_>>()?;
            let targs = self.cx.out.types.intern_list(&items);
            return Some(self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            }));
        }
        let children = |this: &mut Self, c| -> Option<Vec<TyId>> {
            let n = this.inf.child_count(c, &this.cx.out.types);
            (0..n)
                .map(|at| {
                    let x = this.inf.child(c, &this.cx.out.types, at);
                    this.subject_type(x)
                })
                .collect()
        };
        match self.view(t) {
            View::Tuple(c) => {
                let items = children(self, c)?;
                Some(self.cx.out.types.tuple(&items))
            }
            View::Function {
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let binders = self.inf.binders(t, &self.cx.out.types);
                let params = children(self, params)?;
                let result = self.subject_type(result)?;
                Some(
                    self.cx
                        .out
                        .types
                        .function_abi(binders, &params, result, is_unsafe, c_abi),
                )
            }
            View::Reference(mutable, region, referent) => {
                let referent = self.subject_type(referent)?;
                Some(self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                }))
            }
            View::Pointer(mutable, pointee) => {
                let pointee = self.subject_type(pointee)?;
                Some(
                    self.cx
                        .out
                        .types
                        .intern(TyKind::Pointer { mutable, pointee }),
                )
            }
            View::Slice(elem) => {
                let elem = self.subject_type(elem)?;
                Some(self.cx.out.types.intern(TyKind::Slice(elem)))
            }
            _ => None,
        }
    }
}
