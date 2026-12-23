//! Guarded match arms: first-match and resume continuations, read-only
//! binding views, and the commit of captures after success.
//!
//! A guarded arm allocates its guard block (the decision's success), its
//! failure block, its start block (which the current block enters after
//! storing `0` in each or-pattern's selector) and its resume block (which
//! a failed guard enters to try the next matching alternative). Every
//! subtree of the pattern fills a `start` block that finds its first
//! match and a `resume` block that finds its next one, each continuing to
//! `succ` on a match, and on exhaustion to `ff` (no first match) or `fr`
//! (no further match):
//!
//! - a wildcard or plain binding matches once: `start` continues to
//!   `succ` and `resume` to `fr`; a scalar interval tests in `start`;
//! - a product allocates its fields' block, which `start` enters (after
//!   its variant test, failing to `ff`). Each field but the last
//!   allocates its resume block and its success block, which is the next
//!   field's start; the last field succeeds to the product's `succ` and
//!   the product's `resume` resumes it. A field that finds no further
//!   match resumes the field before it; one with no first match rejects
//!   the product (its `ff`);
//! - an or-pattern stores its alternatives' end in its selector and
//!   enters its first alternative's start block; it allocates its own
//!   failure block, then for each alternative a resume block, a success
//!   block (storing the alternative's identity, then continuing to
//!   `succ`), a failure block that is the next alternative's start (the
//!   last fails to the or-pattern's) and, except the last, the block its
//!   resume dispatch continues in. Resuming compares the selector with
//!   each identity in turn. The or-pattern's failure goes to `ff` while
//!   the selector still holds the end, else to `fr`.
//!
//! Places are formed again in each block that tests them, from the
//! match's place, so every address dominates its use after a resume.
//!
//! After the decision the arm allocates the block the next arm starts
//! in. The guard block creates a view local for each binding (in the
//! arm's binding order) holding the address of its matched place; the
//! guard reads bindings through their views. The guard is a condition
//! chain whose success block commits the bindings (their locals and
//! captures, as an unguarded arm's body block does) before the arm's
//! value, and whose failure block resumes the decision. The views and
//! the commit take a chain of `@` bindings inner first, so a `ref mut`
//! below `x @` holds its loan when `x` reads the place (rustc's
//! subpattern bindings first; only an unguarded arm without field,
//! element, variant or dereference steps captures outer first).

use super::build::{Builder, Task};
use super::{GuardRec, Place, ProjKind, Projection, Protect, Rvalue, StmtKind, Term};
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::select::{ArmRec, FieldSel, PatKind};
use crate::types::ty::{self, TyId, TyKind};

/// One selection from the match's place to a subpattern's.
#[derive(Clone, Copy, Debug)]
enum Step {
    Field {
        input: TyId,
        sel: FieldSel,
        ty: TyId,
    },
    Deref {
        input: TyId,
    },
}

/// A selection step's identity: its kind, input and field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepKey(pub TyId, pub Option<FieldSel>);

impl Step {
    fn key(self) -> StepKey {
        match self {
            Step::Field { input, sel, .. } => StepKey(input, Some(sel)),
            Step::Deref { input, .. } => StepKey(input, None),
        }
    }
}

/// A subtree's blocks and continuations.
#[derive(Clone, Copy, Debug)]
struct Cont {
    start: u32,
    resume: u32,
    succ: u32,
    /// Where exhaustion goes before any match.
    ff: u32,
    /// Where exhaustion goes after a match.
    fr: u32,
    /// The arm's guard block, which its last subtree succeeds to.
    guard: u32,
}

/// A guarded arm whose guard is being built.
#[derive(Clone, Copy, Debug)]
pub struct GuardState {
    /// The match node.
    pub node: NodeId,
    pub arm: ArmRec,
    pub place: Place,
    pub then: u32,
    pub els: u32,
    /// The decision's resume block.
    pub resume: u32,
    /// The selector count before the arm's.
    pub selectors: u32,
    /// The arm's [`GuardRec`], or [`NONE`].
    pub rec: u32,
    /// The arm's views: [`super::Bodies::view_binds`] `first..end`.
    pub views: (u32, u32),
    /// The storage depth its let chain's bindings start at, or [`NONE`]
    /// without `let` operands.
    pub chain: u32,
}

impl Builder<'_> {
    /// Builds a guarded arm's decision, its views and its guard chain;
    /// returns the block the next arm starts in.
    pub(super) fn guarded_arm(&mut self, node: NodeId, arm: ArmRec, place: Place) -> u32 {
        let arm_node = NodeId::from_index(arm.node);
        let live = self.live();
        let body = self.alloc_block();
        let fail = self.alloc_block();
        let start = self.alloc_block();
        let resume = self.alloc_block();
        let selectors = self.selectors.len() as u32;
        let outer = self.depth();
        self.make_selectors(arm.pat, true);
        let decided = self.out.values.len() as u32;
        // The arm's entry is a false edge whose imaginary successor is
        // its failure, as if the arm were bypassed (the reference's
        // `false-edge real=START imaginary=FAIL`).
        if live {
            let edge = Term::FalseEdge {
                real: start,
                imaginary: fail,
            };
            self.terminate(edge, arm_node);
            self.reach(start);
            self.reach(resume);
            let mut path = Vec::new();
            self.selections.clear();
            let c = Cont {
                start,
                resume,
                succ: body,
                ff: fail,
                fr: fail,
                guard: body,
            };
            self.retry(arm.pat, place, &mut path, c);
            self.selections.clear();
        }
        let next = self.block_if_live_or(live);
        // A failed arm ends its selectors' storage before the next arm.
        self.switch_to(fail, arm_node);
        self.end_storage(outer, arm_node);
        self.jump(next, arm_node);
        self.switch_to(body, arm_node);
        let guard = NodeId::from_index(arm.guard);
        let depth = self.depth();
        let shallow = self.shallow_protections();
        // The tested places' protection begins (`loans/guards-...-010`:
        // one statement before the guard); the reference marks every
        // guard's start, tested places or not
        // (`loans/guard-field-pass`). The loans view's follows its
        // views' binding.
        if !self.loans_view() {
            self.emit(StmtKind::GuardStart, guard);
        }
        let deep = self.out.protects.len() as u32;
        let first_view = self.out.view_binds.len() as u32;
        let bound = self.out.values.len() as u32;
        self.views(arm.pat, place);
        let bound = (bound, self.out.values.len() as u32);
        if self.loans_view() {
            self.emit(StmtKind::GuardStart, guard);
        }
        let deep = (deep, self.out.protects.len() as u32);
        let views = (first_view, self.out.view_binds.len() as u32);
        let then = self.block_if_live();
        let els = self.block_if_live();
        let rec = if then != NONE {
            self.out.guards.len() as u32
        } else {
            NONE
        };
        if then != NONE {
            let run = self.tag_run(arm.pat, decided, rec);
            self.out.guards.push(GuardRec {
                body: self.out.bodies.len() as u32 - 1,
                run,
                start: body,
                then,
                els,
                shallow,
                deep,
                bound,
                commit: (0, 0),
            });
        }
        self.guards.push(GuardState {
            node,
            arm,
            place,
            then,
            els,
            resume,
            selectors,
            rec,
            views,
            chain: match self.is_chain(guard) {
                true => self.depth(),
                false => NONE,
            },
        });
        self.push(Task::GuardEnd);
        // The guard's temporaries end on its failure and at the arm's end.
        self.open_chain(node);
        if self.is_chain(guard) {
            self.push(Task::Chain {
                node: guard,
                then,
                els,
                depth,
            });
        } else {
            // A guard without let operands is one boolean value, as an
            // `if` condition is (`pattern-native/mutable-guard`: a `&&`
            // guard joins in a merge local), its temporaries in their own
            // operand scope inside the chain's (the scrutinee's temporary
            // stays pending in the enclosing statement's).
            let operand = self.depth();
            self.push(Task::ChainBool {
                node: guard,
                then,
                els,
                depth,
                operand,
            });
            self.open_owned(Some(guard));
            self.push(Task::Expr(guard));
        }
        next
    }

    /// A fresh block when the arm is reachable.
    fn block_if_live_or(&mut self, live: bool) -> u32 {
        if live { self.alloc_block() } else { NONE }
    }

    /// The end of a guard chain: its failure resumes the decision, its
    /// success commits the bindings and builds the arm's value.
    pub(super) fn guard_end(&mut self) {
        let g = self.guards.pop().expect("the guarded arm");
        let node = NodeId::from_index(g.arm.node);
        self.switch_to(g.els, node);
        self.jump(g.resume, node);
        self.switch_to(g.then, node);
        // The success ends the guard's protections before the commit
        // (`loans/guards-...-001`: the views' places are interned here,
        // before the bindings').
        let (first, end) = g.views;
        self.emit(
            StmtKind::GuardSuccess { first, end },
            NodeId::from_index(g.arm.guard),
        );
        let first = self.out.stmts.len() as u32;
        let chain = (g.chain, self.depth());
        self.ref_arms = self.match_binds_by_reference();
        self.capture_root(g.arm.pat, g.place, true, true);
        self.ref_arms = false;
        if g.chain != NONE {
            self.sink_storage(chain);
        }
        if g.rec != NONE {
            let end = self.out.stmts.len() as u32;
            self.out.guards[g.rec as usize].commit = (first, end);
        }
        self.selectors.truncate(g.selectors as usize);
        self.push(Task::ArmEnd(g.node));
        self.push_branch(NodeId::from_index(g.arm.value));
    }

    /// Creates a view local for each binding of `pat` and stores the
    /// address of its matched place.
    fn views(&mut self, pat: u32, place: Place) {
        // A by-reference binding is made before the guard, in the local
        // before its view (rustc's `bind_matched_candidate_for_guard`).
        self.view_mode = true;
        self.binding_locals(pat, true);
        if self.has_captures(pat) {
            self.passed_deref = false;
            self.capture(pat, place, true);
        }
        self.view_mode = false;
    }

    /// Whether `pat` has a binding that a guarded arm makes once its guard
    /// succeeds.
    pub(super) fn binds_late(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match p.pats[at as usize].kind {
                PatKind::Bind { capture, sub, .. } => {
                    if !self.binds_early(capture) {
                        return true;
                    }
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend(p.fields_of(first, end).iter().map(|f| f.pat));
                }
                PatKind::Or { first, end } => stack.extend_from_slice(p.alts_of(first, end)),
            }
        }
        false
    }

    /// Forms, with no statements, the place of every subpattern of every arm
    /// of a match with a guard, each arm's in preorder and wildcards (but a
    /// slice's) included: the places its guards protect. The reference forms
    /// them before any decision (`match x { (_, 1) if g => .. }` forms `x.0`
    /// before the tested `x.1`), so the ownership check's paths and the loan
    /// check's places include them. A closure's pending upvar place forms
    /// none. Where an arm binds by reference the loans view forms only the
    /// tested places first, and an unguarded arm's others with the arm.
    pub(super) fn guard_places(&mut self, place: Place, first: u32, end: u32) {
        let arms = &self.typed.patterns.arms[first as usize..end as usize];
        if !self.live() || arms.iter().all(|arm| arm.guard == NONE) {
            return;
        }
        for at in first..end {
            let pat = self.typed.patterns.arms[at as usize].pat;
            self.subpattern_places(pat, place, !self.match_binds_by_reference());
        }
    }

    /// Forms the places of `pat`'s subpatterns, or without `all` only of
    /// those with a test; returns whether `pat` has one.
    pub(super) fn subpattern_places(&mut self, pat: u32, place: Place, all: bool) -> bool {
        if self.uncaptured_root(place) {
            return false;
        }
        let r = self.typed.patterns.pats[pat as usize];
        let silent = |b: &mut Self, ty, kind| {
            // (Below a capture's own place, an upvar's is any other.)
            if let Some(place) = b.pending_projection(place, kind) {
                return place;
            }
            let id = b.out.projections.len() as u32 - b.base_projection;
            b.out.projections.push(Projection {
                ty,
                base: place,
                kind,
            });
            Place::Projection(id)
        };
        match r.kind {
            PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => self.emits_test(pat),
            PatKind::Bind { sub, .. } => sub != NONE && self.subpattern_places(sub, place, all),
            PatKind::Deref { pat: inner, .. } => {
                let ty::TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } = self.typed.types.kind(r.input)
                else {
                    return false;
                };
                let kind = ProjKind::Deref {
                    region: region.raw(),
                    mutable,
                };
                let formed = self.out.projections.len();
                let at = silent(self, referent, kind);
                let tested = self.subpattern_places(inner, at, all);
                if !all && !tested {
                    self.out.projections.truncate(formed);
                }
                tested
            }
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                let mut tested = match r.kind {
                    PatKind::Product { variant, .. } => self.tested_variant(variant),
                    _ => true,
                };
                for at in first..end {
                    let field = self.typed.patterns.fields[at as usize];
                    let sub = self.typed.patterns.pats[field.pat as usize];
                    let slice = matches!(self.typed.types.kind(r.input), ty::TyKind::Slice(_));
                    if slice && matches!(sub.kind, PatKind::Wildcard) {
                        continue;
                    }
                    let ty = sub.input;
                    let kind = self.field_kind(r.input, field.sel);
                    let formed = self.out.projections.len();
                    let sub = silent(self, ty, kind);
                    let own = self.subpattern_places(field.pat, sub, all);
                    if !all && !own {
                        self.out.projections.truncate(formed);
                    }
                    tested |= own;
                }
                tested
            }
            PatKind::Or { first, end } => {
                let mut tested = false;
                for at in first..end {
                    let alt = self.typed.patterns.alts[at as usize];
                    tested |= self.subpattern_places(alt, place, all);
                }
                tested
            }
        }
    }

    /// Records a protection of `base` and then `steps`. A temporary
    /// input is protected too: the guarded arm's own `ref mut` captures
    /// can modify it.
    pub(super) fn protect(&mut self, mut base: Place, mut steps: &[(ProjKind, TyId)], source: u32) {
        // A closure's capture is a place of its own; what it does not
        // capture has none.
        while let [(kind, _), rest @ ..] = steps
            && let Some(at) = self.pending_projection(base, *kind)
        {
            (base, steps) = (at, rest);
        }
        if matches!(base, Place::Static(_)) || self.is_pending(base) || self.uncaptured_root(base) {
            return;
        }
        let first = self.out.protect_steps.len() as u32;
        self.out.protect_steps.extend_from_slice(steps);
        let end = self.out.protect_steps.len() as u32;
        self.out.protects.push(Protect {
            base,
            first,
            end,
            source,
        });
    }

    /// The shallow protections of the innermost match: every distinct
    /// place one of its arms tests, recorded at its first guarded arm.
    fn shallow_protections(&mut self) -> (u32, u32) {
        let state = self.matches.last().expect("the match");
        if state.shallow.0 != NONE {
            return state.shallow;
        }
        let (place, arms, end) = (state.place, state.arms, state.end);
        let first = self.out.protects.len();
        let steps_first = self.out.protect_steps.len();
        let mut steps = Vec::new();
        for arm in arms..end {
            let pat = self.typed.patterns.arms[arm as usize].pat;
            self.tested_places(pat, place, &mut steps);
        }
        self.dedup_protects(first, steps_first);
        let range = (first as u32, self.out.protects.len() as u32);
        self.matches.last_mut().expect("the match").shallow = range;
        range
    }

    /// Keeps the first of the protections from `first` on that select
    /// each place (every arm testing `x` records it again; each guard
    /// checks the list), compacting their steps from `steps_first`.
    fn dedup_protects(&mut self, first: usize, steps_first: usize) {
        let out = &mut self.out;
        let mut seen: crate::names::FxMap<(Place, Vec<(ProjKind, TyId)>), ()> = Default::default();
        let (mut kept, mut steps_at) = (first, steps_first);
        for at in first..out.protects.len() {
            let p = out.protects[at];
            let (lo, hi) = (p.first as usize, p.end as usize);
            if seen
                .insert((p.base, out.protect_steps[lo..hi].to_vec()), ())
                .is_some()
            {
                continue;
            }
            out.protect_steps.copy_within(lo..hi, steps_at);
            out.protects[kept] = Protect {
                first: steps_at as u32,
                end: (steps_at + hi - lo) as u32,
                ..p
            };
            kept += 1;
            steps_at += hi - lo;
        }
        out.protects.truncate(kept);
        out.protect_steps.truncate(steps_at);
    }

    /// Records the places `pat` tests below `base` and `steps`.
    fn tested_places(&mut self, pat: u32, base: Place, steps: &mut Vec<(ProjKind, TyId)>) {
        let r = self.typed.patterns.pats[pat as usize];
        match r.kind {
            PatKind::Wildcard => {}
            PatKind::Range(range) => {
                if !self.full_range(r.input, range) {
                    self.protect(base, steps, NONE);
                }
            }
            PatKind::Text(_) => self.protect(base, steps, NONE),
            PatKind::Bind { sub, .. } => {
                if sub != NONE {
                    self.tested_places(sub, base, steps);
                }
            }
            PatKind::Deref { pat: inner, .. } => {
                let kind = match self.typed.types.kind(r.input) {
                    ty::TyKind::Reference {
                        mutable, region, ..
                    } => ProjKind::Deref {
                        region: region.raw(),
                        mutable,
                    },
                    _ => return,
                };
                // The pattern reads the reference to reach its referent, so
                // the reference itself is tested (explicit or implicit,
                // whatever the referent's pattern): the reference compiler
                // records `guard-place shallow=x.1` for `(_,&_) if ..` and
                // rejects `x.1 = &z` in such a guard, which rustc accepts
                // (its fake borrows skip an irrefutable `&_`).
                self.protect(base, steps, NONE);
                let referent = self.typed.patterns.pats[inner as usize].input;
                steps.push((kind, referent));
                self.tested_places(inner, base, steps);
                steps.pop();
            }
            PatKind::Product {
                variant,
                first,
                end,
            }
            | PatKind::Slice {
                minimum: variant,
                first,
                end,
                ..
            } => {
                let slice = matches!(r.kind, PatKind::Slice { .. });
                if slice || self.tested_variant(variant) {
                    self.protect(base, steps, NONE);
                }
                for at in first..end {
                    let field = self.typed.patterns.fields[at as usize];
                    let sub = self.typed.patterns.pats[field.pat as usize];
                    let kind = self.field_kind(r.input, field.sel);
                    steps.push((kind, sub.input));
                    self.tested_places(field.pat, base, steps);
                    steps.pop();
                }
            }
            PatKind::Or { first, end } => {
                for at in first..end {
                    let alt = self.typed.patterns.alts[at as usize];
                    self.tested_places(alt, base, steps);
                }
            }
        }
    }

    /// The projection `step` is and the type of the place it selects.
    fn step_projection(&self, step: Step) -> Option<(TyId, ProjKind)> {
        match step {
            Step::Field { input, sel, ty, .. } => Some((ty, self.field_kind(input, sel))),
            Step::Deref { input, .. } => match self.typed.types.kind(input) {
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } => {
                    let region = region.raw();
                    Some((referent, ProjKind::Deref { region, mutable }))
                }
                _ => None,
            },
        }
    }

    /// The place `path` selects from `root`, formed in the current block
    /// by one `select` statement at `node` (a static retry path's cached
    /// recipe, not a `project` per step). A path selected before in the
    /// arm reuses its projections.
    fn select(&mut self, mut root: Place, mut path: &[Step], node: NodeId) -> Place {
        if path.is_empty() || !self.live() {
            return root;
        }
        let key: Vec<StepKey> = path.iter().map(|s| s.key()).collect();
        // A closure's capture is a place formed at its entry.
        while let [step, rest @ ..] = path
            && let Some((_, kind)) = self.step_projection(*step)
            && let Some(at) = self.pending_projection(root, kind)
        {
            (root, path) = (at, rest);
        }
        if path.is_empty() || self.is_pending(root) {
            return root;
        }
        let cached = self.selections.iter().find(|(k, _)| *k == key);
        let proj = match cached {
            Some(&(_, proj)) => proj,
            None => {
                let mut place = root;
                for &step in path {
                    let Some((ty, kind)) = self.step_projection(step) else {
                        continue;
                    };
                    let p = self.select_projection(ty, place, kind);
                    if p == NONE {
                        return root;
                    }
                    place = Place::Projection(p);
                }
                let Place::Projection(proj) = place else {
                    return root;
                };
                self.selections.push((key, proj));
                proj
            }
        };
        let mut steps = 0;
        let mut at = Place::Projection(proj);
        while at != root
            && let Place::Projection(p) = at
        {
            steps += 1;
            at = self.out.projections[(self.base_projection + p) as usize].base;
        }
        self.emit(StmtKind::Select { proj, steps }, node);
        Place::Projection(proj)
    }

    /// Fills `c.start` and `c.resume` for `pat` at `path` from `root`.
    fn retry(&mut self, pat: u32, root: Place, path: &mut Vec<Step>, c: Cont) {
        let r = self.typed.patterns.pats[pat as usize];
        let node = NodeId::from_index(r.node);
        match r.kind {
            // A binding's subpattern has blocks of its own.
            PatKind::Bind { sub, .. } if sub != NONE => {
                let inner = Cont {
                    start: self.reached_block(),
                    resume: self.reached_block(),
                    ..c
                };
                self.switch_to(c.start, node);
                self.jump(inner.start, node);
                self.switch_to(c.resume, node);
                self.jump(inner.resume, node);
                self.retry(sub, root, path, inner);
            }
            PatKind::Wildcard | PatKind::Bind { .. } => {
                self.switch_to(c.start, node);
                self.succeed(c, node);
                self.switch_to(c.resume, node);
                self.jump(c.fr, node);
            }
            PatKind::Range(range) => {
                self.switch_to(c.start, node);
                if self.full_range(r.input, range) {
                    self.succeed(c, node);
                } else {
                    let place = self.select(root, path, node);
                    let test = self.scalar_test(r.input, range, place, node);
                    self.test(test, c.succ, c.ff, node);
                }
                self.switch_to(c.resume, node);
                self.jump(c.fr, node);
            }
            // A dereference's subpattern has blocks of its own too
            // (`thin-native/guard-zero-field`).
            PatKind::Deref { pat: inner, .. } => {
                let inner_c = Cont {
                    start: self.reached_block(),
                    resume: self.reached_block(),
                    ..c
                };
                self.switch_to(c.start, node);
                self.jump(inner_c.start, node);
                self.switch_to(c.resume, node);
                self.jump(inner_c.resume, node);
                path.push(Step::Deref { input: r.input });
                self.retry(inner, root, path, inner_c);
                path.pop();
            }
            PatKind::Product {
                variant,
                first,
                end,
            } => self.retry_product(r.input, (variant, first, end), None, node, root, path, c),
            PatKind::Slice {
                minimum,
                exact,
                first,
                end,
            } => {
                let length = Some((minimum, exact));
                self.retry_product(r.input, (NONE, first, end), length, node, root, path, c);
            }
            PatKind::Or { .. } => self.retry_or(pat, node, root, path, c),
            PatKind::Text(text) => {
                self.switch_to(c.start, node);
                let place = self.select(root, path, node);
                let test = self.value(ty::BOOL, Rvalue::TextEq { place, text }, node);
                self.test(test, c.succ, c.ff, node);
                self.switch_to(c.resume, node);
                self.jump(c.fr, node);
            }
        }
    }

    /// Continues to the subtree's success. The arm's entry and its
    /// or-alternatives' successes carry the imaginary edges, but the loans
    /// view also lists one from a match without a test to the arm's
    /// failure, as if the guard were bypassed (`guard-reborrow/saved-disjoint`:
    /// what a later arm reads is live up to the guard that assigns it).
    fn succeed(&mut self, c: Cont, node: NodeId) {
        if self.loans_view() && c.succ == c.guard {
            let edge = Term::FalseEdge {
                real: c.succ,
                imaginary: c.ff,
            };
            return self.terminate(edge, node);
        }
        self.jump(c.succ, node);
    }

    fn test(&mut self, cond: u32, then: u32, els: u32, node: NodeId) {
        self.terminate(Term::Branch { cond, then, els }, node);
    }

    /// Retries a product's or slice's fields in order after its variant
    /// or `length` test.
    #[allow(clippy::too_many_arguments)]
    fn retry_product(
        &mut self,
        input: TyId,
        (variant, first, end): (u32, u32, u32),
        length: Option<(u32, bool)>,
        node: NodeId,
        root: Place,
        path: &mut Vec<Step>,
        c: Cont,
    ) {
        let fields = self.reached_block();
        self.switch_to(c.start, node);
        if let Some((minimum, exact)) = length {
            let place = self.select(root, path, node);
            let test = self.length_test(place, minimum, exact, node);
            self.test(test, fields, c.ff, node);
        } else if self.tested_variant(variant) {
            let place = self.select(root, path, node);
            let test = self.value(ty::BOOL, Rvalue::IsVariant { variant, place }, node);
            self.test(test, fields, c.ff, node);
        } else {
            // The loans view lists the place of a product without a test
            // too, below the match's own (`guard-reborrow/dead-binding`).
            if self.loans_view() {
                self.select(root, path, node);
            }
            self.jump(fields, node);
        }
        let mut start = fields;
        let mut fr = c.fr;
        for at in first..end {
            let field = self.typed.patterns.fields[at as usize];
            let sub = self.typed.patterns.pats[field.pat as usize];
            let resume = self.reached_block();
            let succ = if at + 1 < end {
                self.reached_block()
            } else {
                c.succ
            };
            path.push(Step::Field {
                input,
                sel: field.sel,
                ty: sub.input,
            });
            let fc = Cont {
                start,
                resume,
                succ,
                ff: c.ff,
                fr,
                guard: c.guard,
            };
            self.retry(field.pat, root, path, fc);
            path.pop();
            start = succ;
            fr = resume;
        }
        if first == end {
            self.switch_to(fields, node);
            self.succeed(c, node);
        }
        self.switch_to(c.resume, node);
        self.jump(fr, node);
    }

    fn retry_or(&mut self, pat: u32, node: NodeId, root: Place, path: &mut Vec<Step>, c: Cont) {
        let PatKind::Or { first, end } = self.typed.patterns.pats[pat as usize].kind else {
            unreachable!("an or-pattern");
        };
        let alts = self.typed.patterns.alts_of(first, end).to_vec();
        let selector = Place::Local(self.selector_of(pat));
        let first_start = self.reached_block();
        self.switch_to(c.start, node);
        let none = self.u32_value(end, node);
        self.store(selector, none, node);
        self.jump(first_start, node);
        // The reference's build order (its value numbering): the failure
        // after the start, then per alternative its resume dispatch, its
        // success and its own tests.
        let fail = self.reached_block();
        self.switch_to(fail, node);
        if c.ff == c.fr {
            self.jump(c.ff, node);
        } else {
            let test = self.selected(selector, end, node);
            self.test(test, c.ff, c.fr, node);
        }
        let mut start = first_start;
        let mut dispatch = c.resume;
        for (at, &alt) in alts.iter().enumerate() {
            let last = at + 1 == alts.len();
            let resume = self.reached_block();
            let succ = self.reached_block();
            let alt_fail = if last { fail } else { self.reached_block() };
            let next_dispatch = if last { NONE } else { self.reached_block() };
            let id = first + at as u32;
            self.switch_to(dispatch, node);
            if last {
                self.jump(resume, node);
            } else {
                let test = self.selected(selector, id, node);
                self.test(test, resume, next_dispatch, node);
            }
            // A success but the last continues by a false edge whose
            // imaginary successor tries the later alternatives.
            self.switch_to(succ, node);
            let value = self.u32_value(id, node);
            self.store(selector, value, node);
            if last {
                self.jump(c.succ, node);
            } else {
                let edge = Term::FalseEdge {
                    real: c.succ,
                    imaginary: alt_fail,
                };
                self.terminate(edge, node);
            }
            let ac = Cont {
                start,
                resume,
                succ,
                ff: alt_fail,
                fr: alt_fail,
                guard: c.guard,
            };
            self.retry(alt, root, path, ac);
            dispatch = next_dispatch;
            start = alt_fail;
        }
    }

    /// Whether the selector holds `id`.
    fn selected(&mut self, selector: Place, id: u32, node: NodeId) -> u32 {
        let u32_ty = ty::int_ty(crate::literal::IntTy::U32);
        let chosen = self.value(u32_ty, Rvalue::Read(selector), node);
        let id = self.u32_value(id, node);
        self.compare(crate::syntax::BinOp::Eq, chosen, id, node)
    }

    /// A block a retry path enters, built whether or not an earlier path
    /// reaches it yet.
    fn reached_block(&mut self) -> u32 {
        let block = self.alloc_block();
        self.reach(block);
        block
    }
}
