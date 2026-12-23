//! Pattern decisions of a body (PA13): match arms, `let` patterns and
//! parameter patterns, built from PA9's selected-pattern records.
//!
//! A match creates its merge local and join block on entry, like `if`,
//! then forms its scrutinee's place: a place expression's own place or a
//! temporary of its value. Arms are built in order. Each allocates its
//! body block and its failure block, creates the selector local of each
//! composite or-pattern (preorder, each stored `0`), then decides its
//! pattern from the current block. On a constructor domain (an enum,
//! struct, tuple or array input) the arm then allocates the block the
//! next arm's decision starts in and sends the failure block there (a
//! reference input too); on a scalar input the next decision starts in
//! the failure block itself. A
//! non-final arm whose pattern alone is irrefutable but tested moves its
//! entry block's terminator to a fresh block, which the entry reaches by
//! a false edge whose imaginary successor is the failure block. The body
//! block creates the arm's binding locals, captures them, and evaluates
//! the arm's expression; the arm stores the merge, ends its bindings'
//! storage and joins. The block after the last arm is the no-match path
//! and ends in `unreachable`.
//!
//! A decision walks the pattern in arena (written) order:
//!
//! - a scalar interval reads its place and compares: `==` for a
//!   singleton, `>=` and `<=` joined by `&` otherwise, nothing for the
//!   whole domain; the branch continues to the success target directly;
//! - a constructor of a multi-variant enum tests `is-variant` and
//!   continues in a fresh success block; its fields follow, each at its
//!   projected place (a wildcard forms no place), and every field but the
//!   last continues in a fresh block;
//! - a binding decides its `@` subpattern at the same place;
//! - an or-pattern decides its alternatives in order, each failing to a
//!   fresh block where the next one starts (the last fails to the
//!   or-pattern's own failure). A composite or-pattern (alternatives whose
//!   captures differ, other than distinct variants of one enum) gives each
//!   alternative a success block that stores the alternative's identity in
//!   the selector before continuing.
//!
//! A decision that reaches the arm body without testing anything takes a
//! false edge whose imaginary successor is the failure block.
//!
//! Binding locals are created in capture order (an `@` binding after its
//! subpattern's, an or-pattern's from its first alternative). Captures
//! form each non-wildcard subpattern's place again and store each
//! binding's value (or borrow) into its local. A simple or-pattern
//! captures through its first alternative; a variant or-pattern re-tests
//! `is-variant` and a composite one compares its selector, each choosing
//! between per-alternative capture blocks that rejoin.

use super::build::{Builder, Task};
use super::guard::StepKey;
use super::{Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::literal::IntTy;
use crate::names::{NONE, node_key};
use crate::syntax::{BinOp, NodeId};
use crate::types::select::{Capture, FieldSel, PatKind, ScalarClass};
use crate::types::ty::{self, TyId, TyKind};
use crate::types::{Bits, Scalar};

/// A match under construction.
#[derive(Clone, Debug)]
pub struct MatchState {
    merge: u32,
    join: u32,
    pub place: Place,
    /// Whether the input is a scalar rather than a constructor domain.
    scalar: bool,
    /// The storage depth inside the match, which each arm ends down to.
    depth: u32,
    /// The arm records `next..end` remain to be built.
    next: u32,
    pub end: u32,
    /// The block the next arm's decision starts in.
    resume: u32,
    /// The first arm record.
    pub arms: u32,
    /// The guard protections of the places the arms test, once a guarded
    /// arm needs them ([`NONE`] before).
    pub shallow: (u32, u32),
    /// Whether the loans view's match has an arm that binds by reference
    /// ([`Builder::or_mode`]).
    refs: bool,
    /// Whether an arm has a guard.
    guarded: bool,
    /// The place whose tag each arm since the first guard of a run has
    /// tested first, and that guard ([`super::TagRun`]).
    run: Option<(Vec<StepKey>, u32)>,
}

/// What a pattern tests first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstTest {
    None,
    /// The tag of a place.
    Tag,
    Other,
}

/// A `let` with `else` under construction: the success block has
/// captured; the else block is being built.
#[derive(Clone, Debug)]
pub struct LetElse {
    cont: u32,
    /// Whether the success block was reachable.
    live: bool,
    /// The bindings' locals, live from the success block on.
    locals: Vec<(u32, NodeId)>,
}

/// How an or-pattern's alternatives capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OrMode {
    /// Every alternative captures the same bindings at the same places.
    Simple,
    /// Distinct variants of one enum: captures re-test the variant.
    Variant,
    /// A selector local records the matched alternative.
    Composite,
}

/// One decision's targets.
struct Decision {
    body: u32,
    fail: u32,
    /// Whether some test was emitted.
    tested: bool,
    /// Whether an untested decision reaches the body by a false edge to
    /// the failure: not in a match's final arm, which has no later arm to
    /// check (rustc's last candidate has no next pre-binding block).
    edge: bool,
    /// Whether the loans view lists the decision's statements as the
    /// reference makes them, which it does outside guarded arms: a scalar
    /// test is one, each field of a product forms its place, and a field's
    /// binding and a reference to a product without tests take one more.
    listed: bool,
    /// Whether the place decided is within an element of a slice.
    element: bool,
}

/// One step of a capture recipe: a binding or a place selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Bind(u32, Capture),
    Field(FieldSel),
    Deref,
    Enter,
    Leave,
    /// A scalar test.
    Test,
    /// A nested or-pattern: never equal to another.
    Opaque(u32),
}

impl Builder<'_> {
    /// Starts `match scrutinee { arms }`: the merge local, the join block,
    /// then the scrutinee's place.
    pub(super) fn match_start(&mut self, node: NodeId) {
        let crate::syntax::Kind::Match { scrutinee, .. } = self.ast.node(node).kind else {
            unreachable!("a match");
        };
        // The loans view's reference starts the merge local's storage
        // once the input is evaluated ([`Self::match_arms`]).
        let ty = self.ty(node);
        let merge = if self.loans_view() && ty != ty::UNIT && ty != ty::NEVER {
            self.local_storage(ty, Role::Merge, NONE, true, node).0
        } else {
            self.merge_local(ty, node)
        };
        let join = self.block_if_live();
        let key = node_key(self.file, node.index());
        let m = self.typed.patterns.match_of[&key];
        let rec = self.typed.patterns.matches[m as usize];
        // A reference input decides like a constructor domain (PA16
        // `thin-native/literal-reference`: a resume block per arm).
        // So does a slice place (PA22 `nominal-reference/shared`:
        // `match s.tail { [_, _] => .., _ => .. }`).
        let scalar = !matches!(
            self.typed.types.kind(self.ty(scrutinee)),
            TyKind::Adt { .. }
                | TyKind::Tuple(_)
                | TyKind::Array { .. }
                | TyKind::Reference { .. }
                | TyKind::Slice(_)
        );
        self.matches.push(MatchState {
            merge,
            join,
            place: Place::Temporary(NONE),
            scalar,
            depth: 0,
            next: rec.first,
            end: rec.end,
            resume: NONE,
            arms: rec.first,
            shallow: (NONE, NONE),
            refs: false,
            guarded: false,
            run: None,
        });
        self.push(Task::MatchArms(node));
        self.place(scrutinee);
    }

    pub(super) fn match_arms(&mut self, node: NodeId) {
        let place = self.pop_place();
        let depth = self.depth();
        let state = self.matches.last_mut().expect("the match");
        state.place = place;
        state.depth = depth;
        let (first, end, merge) = (state.arms, state.end, state.merge);
        if merge != NONE && self.loans_view() {
            self.emit(StmtKind::Live(merge), node);
        }
        for at in first..end {
            let pat = self.typed.patterns.arms[at as usize].pat;
            self.place_input(place, pat);
        }
        if self.loans_view() {
            let arms = &self.typed.patterns.arms[first as usize..end as usize];
            let refs = arms.iter().any(|arm| self.captures_by_reference(arm.pat));
            self.matches.last_mut().expect("the match").refs = refs;
        }
        self.guard_places(place, first, end);
        // A guard's views hold the address of a temporary input: its
        // storage ends with its scope's borrowed ones.
        let arms = &self.typed.patterns.arms[first as usize..end as usize];
        if arms.iter().any(|arm| arm.guard != NONE) {
            self.matches.last_mut().expect("the match").guarded = true;
            self.viewed_temporary(place);
        }
        self.next_arm(node);
    }

    /// Reads a scalar temporary input through its place when `pat`
    /// captures it by reference: the reference stores it once it is
    /// evaluated, and its tests and by-value captures read that storage,
    /// so a by-value capture after an inner `ref mut` conflicts with the
    /// loan (`student.tests/pa13/borrowed-scalar-input.rs`).
    pub(super) fn place_input(&mut self, place: Place, pat: u32) {
        let Place::Temporary(v) = place else {
            return;
        };
        if self.is_scalar_value(v) && self.captures_by_reference(pat) {
            let value = self.base_value + v;
            let at = self.out.placed.partition_point(|&p| p < value);
            self.out.placed.insert(at, value);
        }
    }

    /// Whether `pat` has a `ref` or `ref mut` binding.
    fn captures_by_reference(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match p.pats[at as usize].kind {
                PatKind::Bind { capture, sub, .. } => {
                    if capture != Capture::Value {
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

    /// Builds the next arm's decision and captures, then its expression;
    /// after the last arm, the no-match path and the join.
    fn next_arm(&mut self, node: NodeId) {
        self.ref_arms = self.matches.last().expect("the match").refs;
        self.build_arm(node);
        self.ref_arms = false;
    }

    fn build_arm(&mut self, node: NodeId) {
        let state = self.matches.last().expect("the match");
        if state.next == state.end {
            let (merge, join) = (state.merge, state.join);
            if state.arms == state.end {
                // An empty match checks that its input is a valid value.
                let place = state.place;
                self.value(ty::UNIT, Rvalue::Validate(place), node);
            }
            self.matches.pop();
            self.terminate(Term::Unreachable, node);
            self.switch_to(join, node);
            let v = self.joined(node, merge);
            self.finish(node, v);
            return;
        }
        let arm = self.typed.patterns.arms[state.next as usize];
        let final_arm = state.next + 1 == state.end;
        let (place, scalar) = (state.place, state.scalar);
        if arm.guard != NONE {
            let next = self.guarded_arm(node, arm, place);
            let state = self.matches.last_mut().expect("the match");
            state.next += 1;
            state.resume = next;
            return;
        }
        let arm_node = NodeId::from_index(arm.node);
        let live = self.live();
        // An arm's blocks exist even where no path reaches it.
        let mut d = Decision {
            body: self.alloc_block(),
            fail: self.alloc_block(),
            tested: false,
            edge: !final_arm,
            listed: self.loans_view(),
            element: false,
        };
        let entry = self.cursor;
        let decided = self.out.values.len() as u32;
        let selectors = self.selectors.len();
        let guarded = arm.guard != NONE;
        self.make_selectors(arm.pat, guarded);
        self.declared = self.declares_first(arm.pat, selectors, true);
        self.arm_root = arm.pat;
        // An arm before the last that cannot fail is not decided.
        if d.listed && d.edge && !self.emits_test(arm.pat) {
            let pat = self.typed.patterns.pats[arm.pat as usize].node;
            self.goto(d.body, NodeId::from_index(pat), &d);
        } else {
            self.decide(arm.pat, place, d.body, d.fail, &mut d, guarded);
        }
        self.arm_root = NONE;
        if !final_arm && arm.irrefutable && d.tested && entry != NONE {
            self.split_entry(entry, d.fail);
        }
        let resume = if scalar {
            d.fail
        } else {
            let resume = if live { self.alloc_block() } else { NONE };
            self.switch_to(d.fail, arm_node);
            self.jump(resume, arm_node);
            resume
        };
        self.switch_to(d.body, arm_node);
        if self.ref_arms && self.live() && self.match_is_guarded() {
            self.subpattern_places(arm.pat, place, true);
        }
        self.capture_root(arm.pat, place, guarded, true);
        self.tag_run(arm.pat, decided, NONE);
        self.selectors.truncate(selectors);
        let state = self.matches.last_mut().expect("the match");
        state.next += 1;
        state.resume = resume;
        self.push(Task::ArmEnd(node));
        self.push_branch(NodeId::from_index(arm.value));
    }

    /// Records the arm of `pat`, whose decision's values start at `first`,
    /// now captured, in the run of its match that it continues or, with
    /// guard `guard`, starts; returns the run's first guard.
    pub(super) fn tag_run(&mut self, pat: u32, first: u32, guard: u32) -> u32 {
        let state = self.matches.last().expect("the match");
        if guard == NONE && state.run.is_none() {
            return NONE;
        }
        let mut path = Vec::new();
        let tag = self.first_test(pat, false, &mut path) == FirstTest::Tag;
        let state = self.matches.last_mut().expect("the match");
        if !tag || state.run.as_ref().is_some_and(|(place, _)| *place != path) {
            state.run = None;
        }
        if tag && guard != NONE && state.run.is_none() {
            state.run = Some((path, guard));
        }
        let Some((_, guard)) = state.run else {
            return guard;
        };
        let values = (first, self.out.values.len() as u32);
        self.out.tag_runs.push(super::TagRun { values, guard });
        guard
    }

    /// The first test of `pat`, and in `path` the selections to a tag's
    /// place. An or-pattern has one when it is all that is matched (rustc
    /// tests those of a field after the others) and its alternatives agree.
    fn first_test(&self, pat: u32, field: bool, path: &mut Vec<StepKey>) -> FirstTest {
        let p = &self.typed.patterns;
        let r = p.pats[pat as usize];
        match r.kind {
            PatKind::Bind { sub: NONE, .. } | PatKind::Wildcard => FirstTest::None,
            PatKind::Bind { sub, .. } => self.first_test(sub, field, path),
            PatKind::Range(range) if self.full_range(r.input, range) => FirstTest::None,
            PatKind::Range(_) | PatKind::Text(_) | PatKind::Slice { .. } => FirstTest::Other,
            PatKind::Deref { pat, .. } => {
                path.push(StepKey(r.input, None));
                self.first_test(pat, field, path)
            }
            PatKind::Product { variant, .. } if self.tested_variant(variant) => FirstTest::Tag,
            PatKind::Product { first, end, .. } => {
                for f in p.fields_of(first, end) {
                    let mark = path.len();
                    path.push(StepKey(r.input, Some(f.sel)));
                    match self.first_test(f.pat, true, path) {
                        FirstTest::None => path.truncate(mark),
                        test => return test,
                    }
                }
                FirstTest::None
            }
            PatKind::Or { .. } if field => FirstTest::Other,
            PatKind::Or { first, end } => {
                let mark = path.len();
                let mut place: Option<Vec<StepKey>> = None;
                for &alt in p.alts_of(first, end) {
                    path.truncate(mark);
                    let test = self.first_test(alt, field, path);
                    let agrees = place.as_ref().is_none_or(|p| p[..] == path[mark..]);
                    if test != FirstTest::Tag || !agrees {
                        return FirstTest::Other;
                    }
                    place = Some(path[mark..].to_vec());
                }
                FirstTest::Tag
            }
        }
    }

    fn match_is_guarded(&self) -> bool {
        self.matches.last().expect("the match").guarded
    }

    pub(super) fn match_binds_by_reference(&self) -> bool {
        self.matches.last().expect("the match").refs
    }

    pub(super) fn arm_end(&mut self, node: NodeId) {
        let value = self.pop_result();
        let state = self.matches.last().expect("the match");
        let (depth, merge, join, resume) = (state.depth, state.merge, state.join, state.resume);
        self.leave_arm(node, depth, merge, value, join);
        self.switch_to(resume, node);
        self.next_arm(node);
    }

    pub(super) fn block_if_live(&mut self) -> u32 {
        if self.live() {
            self.alloc_block()
        } else {
            NONE
        }
    }

    // ----- `let` and parameter patterns -----

    /// Binds the rooted pattern `pat` of a `let` without `else` or a
    /// parameter, matched at `place`. A pattern with tests decides into a
    /// success block; its failure is unreachable.
    pub(super) fn bind_root(&mut self, pat: u32, place: Place, source: NodeId) {
        // An irrefutable binding never tries the alternatives after one
        // without tests (fixtures `bindings/alternatives` and
        // `constructors/first-alternative`).
        self.prune_alts = true;
        let selectors = self.selectors.len();
        if self.has_tests(pat) {
            let mut d = Decision {
                body: self.block_if_live(),
                fail: self.block_if_live(),
                tested: false,
                edge: true,
                listed: false,
                element: false,
            };
            self.make_selectors(pat, false);
            self.decide(pat, place, d.body, d.fail, &mut d, false);
            self.switch_to(d.fail, source);
            self.terminate(Term::Unreachable, source);
            self.switch_to(d.body, source);
        }
        self.lazy_locals = true;
        self.capture_root(pat, place, false, false);
        self.lazy_locals = false;
        self.selectors.truncate(selectors);
        self.prune_alts = false;
    }

    /// Starts `let pat = place else { els }`: decides into a success block
    /// and sends the failure to the else block's entry.
    pub(super) fn let_else_start(&mut self, pat: u32, place: Place, els: NodeId, node: NodeId) {
        let mut d = Decision {
            body: self.block_if_live(),
            fail: self.block_if_live(),
            tested: false,
            edge: true,
            listed: self.loans_view(),
            element: false,
        };
        let else_entry = self.block_if_live();
        let cont = self.block_if_live();
        let selectors = self.selectors.len();
        self.make_selectors(pat, false);
        // The bindings are declared before the else block is built; their
        // storage starts at the success block, so the failure path and
        // the else block do not hold it (the reference's layout).
        let outer = self.deferred_live.replace(Vec::new());
        self.binding_locals(pat, false);
        let locals = std::mem::replace(&mut self.deferred_live, outer).unwrap_or_default();
        let entry = self.cursor;
        self.decide(pat, place, d.body, d.fail, &mut d, false);
        if d.tested && entry != NONE && self.typed.patterns.else_irrefutable(pat) {
            self.split_entry(entry, d.fail);
        }
        self.switch_to(d.fail, node);
        self.let_else_failure(node);
        self.jump(else_entry, node);
        // The success block captures before the else block is built (the
        // reference's statement and value order); the bindings join the
        // storage stack only after the else block, which cannot see them.
        self.switch_to(d.body, node);
        let live = self.live();
        self.late_live = self.declares_at_capture(pat);
        if live && !self.late_live {
            for &(id, source) in &locals {
                self.emit(StmtKind::Live(id), source);
            }
        }
        if self.has_captures(pat) {
            self.passed_deref = false;
            self.capture(pat, place, false);
        }
        self.late_live = false;
        self.selectors.truncate(selectors);
        self.jump(cont, node);
        self.switch_to(else_entry, node);
        self.lets.push(LetElse { cont, live, locals });
        self.push(Task::LetElseEnd(node));
        self.push(Task::Discard);
        self.push(Task::Expr(els));
    }

    /// Ends a `let`-`else` once the diverging else block is built: the
    /// bindings' storage joins the stack and the statement continues.
    pub(super) fn let_else_end(&mut self, node: NodeId) {
        let state = self.lets.pop().expect("the let-else");
        // The else block diverges.
        self.terminate(Term::Unreachable, node);
        if state.live {
            for &(id, _) in &state.locals {
                self.push_local(id);
            }
        }
        self.switch_to(state.cont, node);
        self.unit(node);
    }

    /// A let operand of a condition chain at `place` (PA13): decides into
    /// a success block that captures and continues to `then`; the
    /// failure block ends the chain's bindings and continues to `els`.
    pub(super) fn chain_let(
        &mut self,
        pat: u32,
        place: Place,
        (then, els): (u32, u32),
        depth: u32,
        node: NodeId,
    ) {
        let mut d = Decision {
            body: self.block_if_live(),
            fail: self.block_if_live(),
            tested: false,
            edge: true,
            listed: self.loans_view(),
            element: false,
        };
        let selectors = self.selectors.len();
        self.make_selectors(pat, false);
        let declared = self.declares_first(pat, selectors, false);
        let entry = self.cursor;
        if d.listed && !self.emits_test(pat) && !self.has_deref(pat) {
            self.goto(d.body, node, &d);
        } else {
            self.decide(pat, place, d.body, d.fail, &mut d, false);
        }
        // A tested pattern that cannot fail still reaches the failure by
        // a false edge from its entry, as the else of rustc's two-arm
        // lowering is.
        if d.tested && entry != NONE && d.fail != NONE && !self.is_reached(d.fail) {
            self.split_entry(entry, d.fail);
        }
        self.switch_to(d.fail, node);
        self.chain_exit(depth, node);
        self.jump(els, node);
        // The bindings begin in the success block, after the tests (PA16
        // `pattern-loans/cases-003`: the entry holds only the length
        // test).
        self.switch_to(d.body, node);
        if !declared {
            self.late_live = self.declares_at_capture(pat);
            self.binding_locals(pat, false);
        }
        if self.has_captures(pat) {
            self.passed_deref = false;
            self.capture(pat, place, false);
        }
        self.late_live = false;
        self.selectors.truncate(selectors);
        self.jump(then, node);
    }

    // ----- decisions -----

    /// Whether `pat` has a refutable form (a scalar, variant, slice or
    /// or-pattern), so its `let` decides into success and failure blocks.
    fn has_tests(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            let r = p.pats[at as usize];
            match r.kind {
                PatKind::Wildcard => {}
                PatKind::Range(_) | PatKind::Slice { .. } | PatKind::Text(_) => return true,
                PatKind::Or { .. } => {
                    let (first, end) = self.live_alts(at);
                    if end - first > 1 {
                        return true;
                    }
                    stack.push(p.alts[first as usize]);
                }
                PatKind::Bind { sub, .. } => {
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product {
                    variant,
                    first,
                    end,
                } => {
                    if self.tested_variant(variant) {
                        return true;
                    }
                    stack.extend(p.fields_of(first, end).iter().map(|f| f.pat));
                }
            }
        }
        false
    }

    /// Whether a range covers its scalar input's whole domain.
    pub(super) fn full_range(&self, input: TyId, range: u32) -> bool {
        let r = self.typed.patterns.ranges[range as usize];
        ScalarClass::of(input).is_some_and(|class| {
            r.lo == 0 && r.hi == class.max_rank() && class.nan_rank().is_none()
        })
    }

    /// Whether a constructor of `variant` tests its enum's tag.
    pub(super) fn tested_variant(&self, variant: u32) -> bool {
        if variant == NONE {
            return false;
        }
        let adts = &self.typed.adts;
        let a = &adts.adts[adts.variants[variant as usize].adt as usize];
        a.is_enum && a.count > 1
    }

    /// Continues to `target`: a false edge into an untested arm's body.
    fn goto(&mut self, target: u32, node: NodeId, d: &Decision) {
        if target == d.body && !d.tested && d.edge && target != NONE {
            let edge = Term::FalseEdge {
                real: target,
                imaginary: d.fail,
            };
            self.terminate(edge, node);
        } else {
            self.jump(target, node);
        }
    }

    fn branch(&mut self, cond: u32, then: u32, els: u32, node: NodeId, d: &mut Decision) {
        if self.live() {
            d.tested = true;
        }
        self.terminate(Term::Branch { cond, then, els }, node);
    }

    /// Decides `pat` at `place` from the current block, continuing to
    /// `succ` on a match and to `fail` otherwise.
    fn decide(
        &mut self,
        pat: u32,
        place: Place,
        succ: u32,
        fail: u32,
        d: &mut Decision,
        guarded: bool,
    ) {
        let r = self.typed.patterns.pats[pat as usize];
        let node = NodeId::from_index(r.node);
        match r.kind {
            PatKind::Wildcard => self.goto(succ, node, d),
            PatKind::Range(range) => {
                if self.full_range(r.input, range) {
                    self.goto(succ, node, d);
                } else {
                    // (Of a boolean, the reference's three are ours.)
                    let test = match d.listed && r.input != ty::BOOL {
                        true => self.value(ty::BOOL, Rvalue::Read(place), node),
                        false => self.scalar_test(r.input, range, place, node),
                    };
                    self.branch(test, succ, fail, node, d);
                }
            }
            PatKind::Bind { sub, .. } => {
                if sub == NONE {
                    self.goto(succ, node, d);
                } else {
                    self.decide(sub, place, succ, fail, d, guarded);
                }
            }
            PatKind::Deref { pat: inner, .. } => {
                let inner_place = self.deref_place(place, r.input, node);
                let kind = self.typed.patterns.pats[inner as usize].kind;
                if d.listed && matches!(kind, PatKind::Product { .. }) && !self.emits_test(inner) {
                    self.emit(StmtKind::GuardStart, node);
                }
                let element = std::mem::replace(&mut d.element, false);
                self.decide(inner, inner_place, succ, fail, d, guarded);
                d.element = element;
            }
            PatKind::Product {
                variant,
                first,
                end,
            } => {
                if self.tested_variant(variant) {
                    let test = self.value(ty::BOOL, Rvalue::IsVariant { variant, place }, node);
                    let success = self.block_if_live();
                    self.branch(test, success, fail, node, d);
                    self.switch_to(success, node);
                }
                let fields = (first, end);
                self.decide_fields(r.input, fields, node, place, succ, fail, d, guarded);
            }
            PatKind::Slice {
                minimum,
                exact,
                first,
                end,
            } => {
                // The length test, even of a lone rest (PA16
                // `pattern-native/whole-rest`), before any element; but
                // a lone rest captures nothing in a closure (PA24).
                if !self.is_pending(place) && !self.uncaptured_root(place) {
                    let test = self.length_test(place, minimum, exact, node);
                    let success = self.block_if_live();
                    self.branch(test, success, fail, node, d);
                    self.switch_to(success, node);
                }
                let slice = matches!(self.typed.types.kind(r.input), TyKind::Slice(_));
                let element = d.element;
                d.element |= slice;
                self.decide_fields(r.input, (first, end), node, place, succ, fail, d, guarded);
                d.element = element;
            }
            PatKind::Text(text) => {
                let test = self.value(ty::BOOL, Rvalue::TextEq { place, text }, node);
                self.branch(test, succ, fail, node, d);
            }
            PatKind::Or { .. } => {
                let mode = self.or_mode(pat, guarded);
                let (first, end) = self.live_alts(pat);
                let alts = self.typed.patterns.alts_of(first, end);
                let selector = if mode == OrMode::Composite {
                    self.selector_of(pat)
                } else {
                    NONE
                };
                for (at, &alt) in alts.iter().enumerate() {
                    let last = at + 1 == alts.len();
                    if selector != NONE {
                        // Eager: the next alternative's block, then this
                        // one's success block.
                        let next = if last { fail } else { self.block_if_live() };
                        let matched = self.block_if_live();
                        self.decide(alt, place, matched, next, d, guarded);
                        self.switch_to(matched, node);
                        let id = self.u32_value(first + at as u32, node);
                        self.store(Place::Local(selector), id, node);
                        // An untested alternative reaches an arm's body
                        // by a false edge, as any untested pattern does.
                        self.goto(succ, node, d);
                        if !last {
                            self.switch_to(next, node);
                        }
                        continue;
                    }
                    if last {
                        self.decide(alt, place, succ, fail, d, guarded);
                        break;
                    }
                    // The next alternative's block comes before the
                    // alternative's own blocks; an alternative without a
                    // test ends the or-pattern (fixtures
                    // `product-constants/tuple-partition` and
                    // `scalars/unreachable-literal`) unless nested in a
                    // match arm (fixture `constructors/tuple-uninitialized`).
                    let nested = self.arm_root != NONE && self.arm_root != pat;
                    if !self.emits_test(alt) && !nested {
                        self.decide(alt, place, succ, fail, d, guarded);
                        break;
                    }
                    let next = self.block_if_live();
                    self.decide(alt, place, succ, next, d, guarded);
                    self.switch_to(next, node);
                }
            }
        }
    }

    /// Decides a product's fields in order; all but the last continue in
    /// fresh blocks.
    #[allow(clippy::too_many_arguments)]
    fn decide_fields(
        &mut self,
        input: TyId,
        (first, end): (u32, u32),
        node: NodeId,
        place: Place,
        succ: u32,
        fail: u32,
        d: &mut Decision,
        guarded: bool,
    ) {
        if first == end {
            self.goto(succ, node, d);
            return;
        }
        for at in first..end {
            let field = self.typed.patterns.fields[at as usize];
            let sub = self.typed.patterns.pats[field.pat as usize];
            let node = NodeId::from_index(sub.node);
            let next = if at + 1 < end {
                self.block_if_live()
            } else {
                succ
            };
            // A wildcard or an untested empty product reads nothing; a
            // slice pattern still selects the product's element (PA16
            // `pattern-native/zero-sized`: `[Z, .., Z]` forms the last).
            let slice = matches!(self.typed.types.kind(input), TyKind::Slice(_));
            let trivial = match sub.kind {
                _ if d.listed && !slice => false,
                PatKind::Wildcard => true,
                PatKind::Product {
                    variant,
                    first,
                    end,
                } => first == end && !self.tested_variant(variant) && !slice,
                _ => false,
            };
            let sub_place = if trivial {
                place
            } else {
                self.field_place(input, field.sel, sub.input, place, node)
            };
            if d.listed && !d.element && matches!(sub.kind, PatKind::Bind { .. }) {
                self.emit(StmtKind::GuardStart, node);
            }
            self.decide(field.pat, sub_place, next, fail, d, guarded);
            if at + 1 < end {
                self.switch_to(next, node);
            }
        }
    }

    /// Moves the entry block's terminator to a fresh block, which the
    /// entry reaches by a false edge whose imaginary successor is `fail`.
    fn split_entry(&mut self, entry: u32, fail: u32) {
        let fresh = self.alloc_block();
        self.move_terminator(entry, fresh, fail);
    }

    // ----- scalar tests and places -----

    /// The test of a scalar interval at `place`.
    pub(super) fn scalar_test(
        &mut self,
        input: TyId,
        range: u32,
        place: Place,
        node: NodeId,
    ) -> u32 {
        let r = self.typed.patterns.ranges[range as usize];
        let Some(class) = ScalarClass::of(input) else {
            return self.address_test(input, r.lo as u64, place, node);
        };
        let v = match place {
            Place::Temporary(v) if self.is_scalar_value(v) => v,
            _ => self.value(input, Rvalue::Read(place), node),
        };
        if r.lo == r.hi {
            let c = self.rank_value(input, class, r.lo, node);
            return self.compare(BinOp::Eq, v, c, node);
        }
        let lo = self.rank_value(input, class, r.lo, node);
        let above = self.compare(BinOp::Ge, v, lo, node);
        let hi = self.rank_value(input, class, r.hi, node);
        let below = self.compare(BinOp::Le, v, hi, node);
        self.compare(BinOp::BitAnd, above, below, node)
    }

    /// The test of a raw pointer at `place` against the address a
    /// constant pattern was made from (PA22), as `==` compares pointers.
    fn address_test(&mut self, input: TyId, address: u64, place: Place, node: NodeId) -> u32 {
        let v = self.value(input, Rvalue::Read(place), node);
        let usize_ty = ty::int_ty(IntTy::Usize);
        let bits = Bits::new(u128::from(address));
        let value = self.scalar_value(usize_ty, Scalar::Integer(bits), node);
        let kind = crate::types::CastKind::IntegerToPointer;
        let expected = self.value(input, Rvalue::Cast { kind, value }, node);
        self.compare(BinOp::Eq, v, expected, node)
    }

    /// Whether the slice at `place` has exactly (or at least) `minimum`
    /// elements: its length, the constant, then the comparison (rustc's
    /// `TestKind::SliceLen`).
    pub(super) fn length_test(
        &mut self,
        place: Place,
        minimum: u32,
        exact: bool,
        node: NodeId,
    ) -> u32 {
        let usize_ty = ty::int_ty(IntTy::Usize);
        let len = self.value(usize_ty, Rvalue::Len(place), node);
        let bits = Bits::new(u128::from(minimum));
        let expected = self.scalar_value(usize_ty, Scalar::Integer(bits), node);
        let op = if exact { BinOp::Eq } else { BinOp::Ge };
        self.compare(op, len, expected, node)
    }

    pub(super) fn compare(&mut self, op: BinOp, left: u32, right: u32, node: NodeId) -> u32 {
        self.value(ty::BOOL, Rvalue::Binary { op, left, right }, node)
    }

    /// Whether value `v` of the current body is a scalar, which a test or
    /// capture uses directly rather than through a temporary's storage
    /// (unless a capture borrows it, [`Builder::place_input`]).
    fn is_scalar_value(&self, v: u32) -> bool {
        v != NONE
            && ScalarClass::of(self.value_ty(v)).is_some()
            && self
                .out
                .placed
                .binary_search(&(self.base_value + v))
                .is_err()
    }

    /// The constant of a rank in `input`'s class.
    fn rank_value(&mut self, input: TyId, class: ScalarClass, rank: u128, node: NodeId) -> u32 {
        let bits = class.bits(rank);
        let scalar = match class {
            ScalarClass::Bool => Scalar::Bool(bits != 0),
            ScalarClass::Char => Scalar::Char(char::from_u32(bits as u32).unwrap_or('\0')),
            ScalarClass::Unsigned(_) | ScalarClass::Signed(_) => Scalar::Integer(Bits::new(bits)),
            ScalarClass::Float(..) => {
                let float = ty::as_float(input).expect("a float input");
                Scalar::Float(float, Bits::new(bits))
            }
        };
        self.scalar_value(input, scalar, node)
    }

    pub(super) fn u32_value(&mut self, value: u32, node: NodeId) -> u32 {
        let u32_ty = ty::int_ty(IntTy::U32);
        self.scalar_value(u32_ty, Scalar::Integer(Bits::new(u128::from(value))), node)
    }

    /// The place a field edge selects in a product at `place`.
    pub(super) fn field_place(
        &mut self,
        input: TyId,
        sel: FieldSel,
        ty: TyId,
        place: Place,
        node: NodeId,
    ) -> Place {
        let kind = self.field_kind(input, sel);
        Place::Projection(self.push_projection(ty, place, kind, node))
    }

    /// The projection a field edge selects in a product or slice of type
    /// `input`.
    pub(super) fn field_kind(&self, input: TyId, sel: FieldSel) -> ProjKind {
        match sel {
            FieldSel::Tuple(at) => ProjKind::Field(at),
            FieldSel::Nominal(field) => {
                let adts = &self.typed.adts;
                let first = adts
                    .template_of_ty(&self.typed.types, input)
                    .map_or(0, |adt| {
                        adts.variants[adts.adts[adt as usize].first as usize].first
                    });
                ProjKind::Field(field - first)
            }
            FieldSel::Index(at) | FieldSel::Subarray(at, _) => ProjKind::Element(at),
            FieldSel::FromEnd(offset, minimum) => ProjKind::FromEnd { offset, minimum },
            FieldSel::Subslice(prefix, suffix) => ProjKind::Subslice { prefix, suffix },
        }
    }

    /// The referent place of the reference at `place`, of type `input`.
    pub(super) fn deref_place(&mut self, place: Place, input: TyId, node: NodeId) -> Place {
        let TyKind::Reference {
            mutable,
            region,
            referent,
        } = self.typed.types.kind(input)
        else {
            return place;
        };
        let kind = ProjKind::Deref {
            region: region.raw(),
            mutable,
        };
        Place::Projection(self.push_projection(referent, place, kind, node))
    }

    // ----- or-patterns and selectors -----

    /// The alternatives of or-pattern `pat` a decision considers: in an
    /// irrefutable binding, those through the first that emits no test.
    fn live_alts(&self, pat: u32) -> (u32, u32) {
        let PatKind::Or { first, end } = self.typed.patterns.pats[pat as usize].kind else {
            unreachable!("an or-pattern");
        };
        let alts = self.typed.patterns.alts_of(first, end);
        if !self.prune_alts {
            return (first, end);
        }
        match alts.iter().position(|&alt| !self.emits_test(alt)) {
            Some(at) => (first, first + at as u32 + 1),
            None => (first, end),
        }
    }

    /// Whether deciding `pat` emits a test.
    pub(super) fn emits_test(&self, pat: u32) -> bool {
        let r = self.typed.patterns.pats[pat as usize];
        match r.kind {
            PatKind::Wildcard => false,
            PatKind::Range(range) => !self.full_range(r.input, range),
            PatKind::Bind { sub, .. } => sub != NONE && self.emits_test(sub),
            PatKind::Deref { pat, .. } => self.emits_test(pat),
            PatKind::Product {
                variant,
                first,
                end,
            } => {
                self.tested_variant(variant)
                    || self
                        .typed
                        .patterns
                        .fields_of(first, end)
                        .iter()
                        .any(|f| self.emits_test(f.pat))
            }
            PatKind::Slice { .. } | PatKind::Text(_) => true,
            PatKind::Or { first, .. } => self.emits_test(self.typed.patterns.alts[first as usize]),
        }
    }

    /// The capture mode of or-pattern `pat`: simple when no alternative
    /// binds or every alternative has the same recipe (bindings, the
    /// places reaching them and their tests; fixtures `scalars/or-binding`
    /// and `conditions/irrefutable-or-else`). The loans view forms the
    /// referents each alternative matches once the match binds something
    /// by reference (PA16 `guard-reborrow/shared-argument`).
    fn or_mode(&self, pat: u32, guarded: bool) -> OrMode {
        let (first, end) = self.live_alts(pat);
        let alts = self.typed.patterns.alts_of(first, end);
        // Without bindings nothing is captured.
        if !self.has_bindings(pat) {
            return match self.ref_arms && alts.len() > 1 && self.has_deref(pat) {
                true => OrMode::Composite,
                false => OrMode::Simple,
            };
        }
        // A guarded arm's selector chooses the captures (fixture
        // `nominal-constants/guard-retry`).
        if guarded {
            return OrMode::Composite;
        }
        let mut base = Vec::new();
        self.recipe(alts[0], &mut base);
        let mut other = Vec::new();
        let same = alts[1..].iter().all(|&alt| {
            other.clear();
            self.recipe(alt, &mut other);
            other == base
        });
        if same {
            return OrMode::Simple;
        }
        if !guarded && self.distinct_variants(alts) {
            return OrMode::Variant;
        }
        OrMode::Composite
    }

    /// Whether every alternative is a constructor of a distinct variant
    /// of one multi-variant enum.
    fn distinct_variants(&self, alts: &[u32]) -> bool {
        let p = &self.typed.patterns;
        let mut seen: Vec<u32> = Vec::with_capacity(alts.len());
        let mut adt = NONE;
        for &alt in alts {
            let PatKind::Product { variant, .. } = p.pats[alt as usize].kind else {
                return false;
            };
            if !self.tested_variant(variant) || seen.contains(&variant) {
                return false;
            }
            let owner = self.typed.adts.variants[variant as usize].adt;
            if adt != NONE && owner != adt {
                return false;
            }
            adt = owner;
            seen.push(variant);
        }
        true
    }

    /// The capture recipe of `pat`: its bindings and the selections that
    /// reach them, in capture order.
    fn recipe(&self, pat: u32, out: &mut Vec<Step>) {
        let p = &self.typed.patterns;
        match p.pats[pat as usize].kind {
            PatKind::Wildcard => {}
            PatKind::Range(_) | PatKind::Text(_) => out.push(Step::Test),
            PatKind::Bind {
                def, capture, sub, ..
            } => {
                if sub != NONE {
                    self.recipe(sub, out);
                }
                out.push(Step::Bind(def, capture));
            }
            PatKind::Deref { pat, .. } => {
                out.push(Step::Deref);
                self.recipe(pat, out);
                out.push(Step::Leave);
            }
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                for f in p.fields_of(first, end) {
                    let mark = out.len();
                    out.push(Step::Field(f.sel));
                    out.push(Step::Enter);
                    self.recipe(f.pat, out);
                    if out.len() == mark + 2 {
                        out.truncate(mark);
                    } else {
                        out.push(Step::Leave);
                    }
                }
            }
            // A nested or-pattern distinguishes its alternatives' recipes
            // (fixture `constructors/composite-irrefutable-or`).
            PatKind::Or { .. } => out.push(Step::Opaque(pat)),
        }
    }

    /// Creates the selector local of each composite or-pattern under
    /// `pat`, in preorder, each stored `0`.
    pub(super) fn make_selectors(&mut self, pat: u32, guarded: bool) {
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            let r = self.typed.patterns.pats[at as usize];
            let node = NodeId::from_index(r.node);
            match r.kind {
                PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
                PatKind::Bind { sub, .. } => {
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    let fields = self.typed.patterns.fields_of(first, end);
                    stack.extend(fields.iter().rev().map(|f| f.pat));
                }
                PatKind::Or { .. } => {
                    // A guarded arm's alternatives are retried by identity.
                    if guarded || self.or_mode(at, guarded) == OrMode::Composite {
                        let u32_ty = ty::int_ty(IntTy::U32);
                        let local = self.new_local(u32_ty, Role::Merge, NONE, true, node);
                        let zero = self.u32_value(0, node);
                        self.store(Place::Local(local), zero, node);
                        self.selectors.push((at, local));
                    }
                    let (first, end) = self.live_alts(at);
                    let alts = self.typed.patterns.alts_of(first, end);
                    stack.extend(alts.iter().rev());
                }
            }
        }
    }

    /// Declares the bindings of `pat` before its decision where the loans
    /// view's reference does: after the selectors made since `selectors`.
    fn declares_first(&mut self, pat: u32, selectors: usize, preorder: bool) -> bool {
        let first = self.selectors.len() > selectors && self.loans_view() && self.live();
        if first {
            self.binding_locals(pat, preorder);
        }
        first
    }

    /// Whether the bindings of tested pattern `pat` start their storage
    /// each once its place is formed, in the loans view: an or-pattern's
    /// start together, as several captures may store one.
    fn declares_at_capture(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            let r = p.pats[at as usize];
            match r.kind {
                PatKind::Bind { sub, .. } if sub != NONE => stack.push(sub),
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Slice { .. }
                    if matches!(self.typed.types.kind(r.input), TyKind::Slice(_)) =>
                {
                    return false;
                }
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend(p.fields_of(first, end).iter().map(|f| f.pat));
                }
                PatKind::Or { .. } if self.has_bindings(at) => return false,
                _ => {}
            }
        }
        self.loans_view()
    }

    pub(super) fn selector_of(&self, pat: u32) -> u32 {
        self.selectors
            .iter()
            .rev()
            .find(|&&(p, _)| p == pat)
            .map_or(NONE, |&(_, local)| local)
    }

    // ----- captures -----

    /// Creates the binding locals of `pat`, then captures them at
    /// `place`. A match arm declares an `@` binding before its
    /// subpattern's; a `let` or parameter after them, in capture order.
    /// Only an unguarded arm without steps captures in written order
    /// (`Builder::arm_capture`); a guarded arm's commit (`guarded`)
    /// captures as its views do.
    pub(super) fn capture_root(&mut self, pat: u32, place: Place, guarded: bool, arm: bool) {
        let kind = self.typed.patterns.pats[pat as usize].kind;
        let destructures = matches!(
            kind,
            PatKind::Product { .. } | PatKind::Slice { .. } | PatKind::Deref { .. }
        );
        self.lazy_locals &= destructures;
        self.let_declare = !arm;
        if !self.lazy_locals && !std::mem::take(&mut self.declared) {
            self.late_live = arm && self.declares_at_capture(pat);
            self.binding_locals(pat, arm);
        }
        if self.has_captures(pat) {
            self.passed_deref = false;
            self.arm_capture = arm && !guarded && !self.has_steps(pat);
            self.capture(pat, place, guarded);
            self.arm_capture = false;
        }
        self.late_live = false;
        self.let_declare = false;
        self.lazy_locals = false;
    }

    /// Whether `pat` has a product (a variant's included), slice or
    /// dereference pattern, below which bindings are at other places.
    fn has_steps(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match p.pats[at as usize].kind {
                PatKind::Product { .. } | PatKind::Slice { .. } | PatKind::Deref { .. } => {
                    return true;
                }
                PatKind::Bind { sub, .. } => {
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Or { first, end } => stack.extend_from_slice(p.alts_of(first, end)),
                PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
            }
        }
        false
    }

    /// Whether [`Builder::capture`] has anything to do for `pat`: the
    /// loans view also lists the referents that `pat` only matches.
    pub(super) fn has_captures(&self, pat: u32) -> bool {
        self.has_bindings(pat) || self.loans_view() && self.has_deref(pat)
    }

    /// Whether `pat` has a dereference pattern.
    fn has_deref(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match p.pats[at as usize].kind {
                PatKind::Deref { pat, .. } => {
                    // A text's bytes are compared where they are.
                    if !matches!(p.pats[pat as usize].kind, PatKind::Text(_)) {
                        return true;
                    }
                }
                PatKind::Bind { sub, .. } if sub != NONE => stack.push(sub),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend(p.fields_of(first, end).iter().map(|f| f.pat));
                }
                PatKind::Or { first, end } => stack.extend_from_slice(p.alts_of(first, end)),
                _ => {}
            }
        }
        false
    }

    /// Whether `pat` binds anything.
    pub(super) fn has_bindings(&self, pat: u32) -> bool {
        let p = &self.typed.patterns;
        let mut stack = vec![pat];
        while let Some(at) = stack.pop() {
            match p.pats[at as usize].kind {
                PatKind::Bind { .. } => return true,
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

    /// Creates the binding locals of `pat`: an `@` binding before
    /// (`preorder`) or after its subpattern's, an or-pattern's from its
    /// first alternative.
    pub(super) fn binding_locals(&mut self, pat: u32, preorder: bool) {
        let r = self.typed.patterns.pats[pat as usize];
        match r.kind {
            PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
            PatKind::Bind { .. } => {
                // A chain of `@` bindings at one place declares outer
                // first, except in a `let` or parameter (`let_declare`),
                // which declares in capture order, inner first (`let a @
                // b = x;` declares `b` first, as the reference does).
                let (mut chain, inner) = self.bind_chain(pat);
                if inner != NONE && !preorder {
                    self.binding_locals(inner, preorder);
                }
                if !preorder && self.let_declare {
                    chain.reverse();
                }
                for &bind in &chain {
                    let b = self.typed.patterns.pats[bind as usize];
                    let PatKind::Bind {
                        def,
                        local,
                        mutable,
                        capture,
                        ..
                    } = b.kind
                    else {
                        unreachable!("a binding");
                    };
                    let node = NodeId::from_index(b.node);
                    let early = self.binds_early(capture);
                    if self.view_mode {
                        if early {
                            self.new_local(local, Role::Binding, def, false, node);
                        }
                        let id = self.new_local(local, Role::View, def, false, node);
                        self.set_view_of(def, id);
                        if capture != Capture::Value && self.loans_view() {
                            self.ref_views.push(id);
                        }
                        continue;
                    }
                    // Bound before the guard that succeeded.
                    if early && self.view_of(def) != NONE {
                        self.set_local_of(def, self.view_of(def) - 1);
                        continue;
                    }
                    let id = self.new_local(local, Role::Binding, def, mutable, node);
                    self.set_local_of(def, id);
                }
                if inner != NONE && preorder {
                    self.binding_locals(inner, preorder);
                }
            }
            PatKind::Deref { pat, .. } => self.binding_locals(pat, preorder),
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                for at in first..end {
                    let field = self.typed.patterns.fields[at as usize];
                    self.binding_locals(field.pat, preorder);
                }
            }
            PatKind::Or { first, .. } => {
                let alt = self.typed.patterns.alts[first as usize];
                self.binding_locals(alt, preorder);
            }
        }
    }

    /// Whether a guarded arm's by-`capture` binding is made before its
    /// guard: a by-reference one, though the loans view lists that only of
    /// mutable ones.
    pub(super) fn binds_early(&self, capture: Capture) -> bool {
        match capture {
            Capture::Value => false,
            Capture::Ref => !self.loans_view(),
            Capture::RefMut => true,
        }
    }

    /// The chain of `@` bindings from `pat`, outer first, and the
    /// subpattern below the last one, or [`NONE`].
    fn bind_chain(&self, mut pat: u32) -> (Vec<u32>, u32) {
        let mut chain = Vec::new();
        while let PatKind::Bind { sub, .. } = self.typed.patterns.pats[pat as usize].kind {
            chain.push(pat);
            if sub == NONE {
                return (chain, NONE);
            }
            pat = sub;
        }
        (chain, pat)
    }

    /// Stores each binding of `pat`, matched at `place`, into its local;
    /// every non-wildcard subpattern forms its place again, but past a
    /// dereference the loans view lists only those that hold a binding or
    /// another one.
    pub(super) fn capture(&mut self, pat: u32, place: Place, guarded: bool) {
        let r = self.typed.patterns.pats[pat as usize];
        let node = NodeId::from_index(r.node);
        match r.kind {
            PatKind::Wildcard | PatKind::Range(_) | PatKind::Text(_) => {}
            PatKind::Bind { .. } => {
                // In written order (`arm_capture`, fixture
                // `scalars/nested-at`), the chain of `@` bindings outer
                // first and then its subpattern's. Otherwise as rustc
                // binds: the subpattern's places first, then the chain
                // inner first (fixture `scalars/reject-reject-03`), so an
                // inner `ref mut` holds its loan when an outer binding
                // reads the place (`student.tests/pa13/guarded-at-chain.rs`,
                // `student.tests/pa13/at-chain-steps.rs`).
                let (mut chain, inner) = self.bind_chain(pat);
                let written = self.arm_capture;
                if inner != NONE && !written {
                    self.capture(inner, place, guarded);
                }
                if !written {
                    chain.reverse();
                }
                for bind in chain {
                    let b = self.typed.patterns.pats[bind as usize];
                    let PatKind::Bind {
                        def,
                        local,
                        capture,
                        ..
                    } = b.kind
                    else {
                        unreachable!("a binding");
                    };
                    let node = NodeId::from_index(b.node);
                    if self.view_mode {
                        let view = self.view_of(def);
                        if view == NONE {
                            continue;
                        }
                        if !self.binds_early(capture) {
                            let binding = match capture {
                                Capture::Value => NONE,
                                _ => view,
                            };
                            self.bind_view(view, place, binding, node);
                            self.protect(place, &[], b.node);
                            continue;
                        }
                        // A by-reference binding's loan protects the place.
                        let binding = view - 1;
                        let value = self.capture_borrow(bind, local, place);
                        self.store(Place::Local(binding), value, node);
                        let seen = match self.loans_view() {
                            true => self.deref_place(Place::Local(binding), local, node),
                            false => Place::Local(binding),
                        };
                        self.bind_view(view, seen, binding, node);
                        continue;
                    }
                    if guarded && self.binds_early(capture) {
                        continue;
                    }
                    let target = self.local_of(def);
                    if self.late_live && target != NONE {
                        self.emit(StmtKind::Live(target), node);
                    }
                    let value = match (capture, place) {
                        // A scalar temporary's value is used, not read again.
                        (Capture::Value, Place::Temporary(v)) if self.is_scalar_value(v) => v,
                        (Capture::Value, _) => self.value(local, Rvalue::Read(place), node),
                        (Capture::Ref | Capture::RefMut, _) => {
                            self.capture_borrow(bind, local, place)
                        }
                    };
                    if target != NONE {
                        self.store(Place::Local(target), value, node);
                    }
                }
                if inner != NONE && written {
                    self.capture(inner, place, guarded);
                }
            }
            PatKind::Deref { pat: inner, .. } => {
                let declare = self.declare_lazily(inner);
                let inner_place = self.deref_place(place, r.input, node);
                self.passed_deref = self.loans_view();
                self.capture(inner, inner_place, guarded);
                self.lazy_locals |= declare;
            }
            PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                for at in first..end {
                    let field = self.typed.patterns.fields[at as usize];
                    let sub = self.typed.patterns.pats[field.pat as usize];
                    if matches!(sub.kind, PatKind::Wildcard)
                        || self.passed_deref && !self.has_captures(field.pat)
                    {
                        continue;
                    }
                    let sub_node = NodeId::from_index(sub.node);
                    let declare = self.declare_lazily(field.pat);
                    let formed = self.out.stmts.len();
                    let sub_place =
                        self.field_place(r.input, field.sel, sub.input, place, sub_node);
                    let used = self.out.stmts.len();
                    self.capture(field.pat, sub_place, guarded);
                    self.lazy_locals |= declare;
                    // Only its by-reference bindings needed the place, which
                    // the guard's block formed.
                    if guarded && !self.loans_view() && self.out.stmts.len() == used {
                        self.out.stmts.truncate(formed);
                    }
                }
            }
            PatKind::Or { .. } => match self.or_mode(pat, guarded) {
                _ if guarded && !self.view_mode && !self.binds_late(pat) => {}
                OrMode::Simple => {
                    let (first, _) = self.live_alts(pat);
                    let alt = self.typed.patterns.alts[first as usize];
                    self.capture(alt, place, guarded);
                }
                mode => {
                    let (first, end) = self.live_alts(pat);
                    self.capture_choice(pat, mode, first, end, place, guarded);
                }
            },
        }
    }

    /// The borrow by-reference binding `bind` of type `local` captures
    /// from `place`. A later or-alternative's borrow has its own capture
    /// region, constrained to the first alternative's (PA9's
    /// `region-equal`; the reference compiler's `constrain`).
    fn capture_borrow(&mut self, bind: u32, local: TyId, place: Place) -> u32 {
        let b = self.typed.patterns.pats[bind as usize];
        let node = NodeId::from_index(b.node);
        let PatKind::Bind {
            capture, region, ..
        } = b.kind
        else {
            return self.value(local, Rvalue::Borrow(place), node);
        };
        let own = match self.typed.types.kind(local) {
            // The loans view's borrows for the first alternative's.
            _ if self.loans_view() => None,
            ty::TyKind::Reference { region: r, .. } if r.raw() == region || region == NONE => None,
            ty::TyKind::Reference { referent, .. } => {
                self.typed.types.find(ty::TyKind::Reference {
                    mutable: capture == Capture::RefMut,
                    region: ty::Region::from_raw(region),
                    referent,
                })
            }
            _ => None,
        };
        match own {
            Some(own) => {
                let value = self.value(own, Rvalue::Borrow(place), node);
                self.value(local, Rvalue::Constrain(value), node)
            }
            None => self.value(local, Rvalue::Borrow(place), node),
        }
    }

    /// Lazily (a plain `let` or parameter destructuring), a field or
    /// dereferenced subpattern `sub` that is not destructured further
    /// declares its bindings before its place is formed, and the walk
    /// beneath it declares nothing more; the caller restores the lazy
    /// mode after capturing it when this returns true. A binding right
    /// under a reference pattern (`let &y = x`, `fn f(&y: &u8)`, `let
    /// (&y,) = t`) is declared here too.
    fn declare_lazily(&mut self, sub: u32) -> bool {
        let declare = self.lazy_locals
            && !matches!(
                self.typed.patterns.pats[sub as usize].kind,
                PatKind::Product { .. } | PatKind::Slice { .. } | PatKind::Deref { .. }
            );
        if declare {
            self.binding_locals(sub, false);
            self.lazy_locals = false;
        }
        declare
    }

    /// Captures through the alternative a variant or composite
    /// or-pattern matched: a chain of tests choosing capture blocks.
    fn capture_choice(
        &mut self,
        pat: u32,
        mode: OrMode,
        first: u32,
        end: u32,
        place: Place,
        guarded: bool,
    ) {
        let node = NodeId::from_index(self.typed.patterns.pats[pat as usize].node);
        let selector = self.selector_of(pat);
        let join = self.block_if_live();
        let count = end - first;
        for at in 0..count {
            let alt = self.typed.patterns.alts[(first + at) as usize];
            if at + 1 == count {
                self.capture(alt, place, guarded);
                self.jump(join, node);
                break;
            }
            let test = if mode == OrMode::Variant {
                let PatKind::Product { variant, .. } = self.typed.patterns.pats[alt as usize].kind
                else {
                    unreachable!("a variant alternative");
                };
                self.value(ty::BOOL, Rvalue::IsVariant { variant, place }, node)
            } else {
                let u32_ty = ty::int_ty(IntTy::U32);
                let chosen = self.value(u32_ty, Rvalue::Read(Place::Local(selector)), node);
                let id = self.u32_value(first + at, node);
                self.compare(BinOp::Eq, chosen, id, node)
            };
            let then = self.block_if_live();
            let els = self.block_if_live();
            self.terminate(
                Term::Branch {
                    cond: test,
                    then,
                    els,
                },
                node,
            );
            self.switch_to(then, node);
            self.capture(alt, place, guarded);
            self.jump(join, node);
            self.switch_to(els, node);
        }
        self.switch_to(join, node);
    }
}
