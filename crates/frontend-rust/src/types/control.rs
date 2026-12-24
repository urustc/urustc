//! Control flow and operator chains of a body.
//!
//! Loops, `while` loops and labeled blocks are frames that `break` and
//! `continue` target. A loop's result type is its expectation or, without
//! one, the type of its first `break`; later breaks coerce to it, so
//! different function items need an explicit function-pointer
//! expectation. An `if` joins its branches: `!` branches take the other
//! branch's type and different function items with one signature join at
//! the function-pointer type.
//!
//! Left-recursive chains (binary operators, casts, calls) and `else if`
//! chains are walked iteratively, so their length costs no host stack.

use super::body::{Body, Expect, Joined, OpClass, Operator, PFact};
use super::derefsource::Branch;
use super::infer::{Shape, T, VarKind, View};
use super::opcall::SOURCE_LANGS;
use super::semantic::Arguments;
use super::ty::{self, Region, TyId, TyKind};
use super::{AdjustKind, TResult, UNSUPPORTED};
use crate::names::{DefKind, NONE, Ns, walk};
use crate::syntax::{BinOp, Kind, ListId, NodeId, UnOp};

/// The arguments' expected types and object hints, and the call's result
/// with what is expected of it.
type Hints<'a> = (&'a [Option<T>], &'a [Option<T>], (T, Expect));

/// A match arm met without a recorded step ([`Body::join_arms`]), the
/// facts of its last step into the join and its own type.
pub(super) type PlainArm = (NodeId, std::ops::Range<usize>, T);

const OUTSIDE_LOOP: &str = "break or continue is outside a loop";
const NEEDS_LABEL: &str = "control transfer here requires an explicit loop label";
const CONTINUE_BLOCK: &str = "cannot continue a labeled block";
const WHILE_VALUE: &str = "while loops cannot break with a value";
const FOR_VALUE: &str = "for loops cannot break with a value";
const DEREF: &str = "dereference requires a reference";
const ARGUMENT_COUNT: &str = "call argument count mismatch";
/// A call of anything else that has no signature: an open type, a type
/// parameter, a tuple, an array, an object.
pub(super) const NO_SIGNATURE: &str = "call requires a known function signature";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    Loop,
    While,
    /// A `for` loop.
    For,
    Block,
    /// A `try` block: only its `?`s target it.
    Try,
}

/// A break target.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub node: NodeId,
    pub label: u32,
    pub kind: FrameKind,
    /// The result type once known.
    pub target: Option<T>,
    pub may_break: bool,
    /// Inside a `while` condition, where unlabeled transfers are errors.
    pub in_cond: bool,
}

/// One `if` of an `else if` chain while its parent is pending.
struct IfStep {
    node: NodeId,
    then: NodeId,
    then_ty: T,
    then_div: bool,
    cond_div: bool,
    outer_div: bool,
}

/// What a call's callee is beyond its signature ([`Body::callee_signature`]).
#[derive(Default)]
struct CalleeKind {
    /// A function item with type arguments.
    generic: bool,
    /// A struct's constructor.
    ctor: bool,
    /// A constructor's or variant's predicates, which the semantic view
    /// proves after its value's, with their key type.
    /// A trait member whose `Self` the arguments decide under an
    /// assumption of its trait.
    member_open: bool,
    /// The borrow, dereferences and subject of a callee called through a
    /// callable bound or object, or a reference to a function.
    callable: Option<(u8, u8, T)>,
    /// The callable bound or object such a call takes.
    callable_bound: Option<super::callable::Callable>,
    /// The closure a closure callee is, its signature and the references
    /// before it.
    closure: Option<(u32, T, u8)>,
    /// What the callee is after its overloaded steps
    /// ([`super::calleeplace`]), and whether it has any.
    place: Option<T>,
    stepped: bool,
    /// A constructor's own predicates, proved late
    /// ([`Body::constructor_wf`]).
    ctor_goals: Option<Vec<super::solve::Goal>>,
}

/// The operand class of builtin binary operator `op`, a shift aside.
pub(super) fn binary_class(op: BinOp) -> OpClass {
    match op {
        BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => OpClass::Logical,
        op if op.is_comparison() => OpClass::Comparable,
        _ => OpClass::Numeric,
    }
}

impl Body<'_, '_> {
    pub(super) fn push_frame(&mut self, node: NodeId, kind: FrameKind, target: Option<T>) {
        let label = self.pending_label.take().unwrap_or(NONE);
        self.frames.push(Frame {
            node,
            label,
            kind,
            target,
            may_break: false,
            in_cond: false,
        });
    }

    pub fn loop_expr(&mut self, node: NodeId, inner: NodeId, expect: Expect) -> TResult<T> {
        let target = match expect {
            Expect::Has(t) => Some(t),
            _ => None,
        };
        self.push_frame(node, FrameKind::Loop, target);
        let unit = T::canon(ty::UNIT);
        self.expr_coerce(inner, unit)?;
        let frame = self.frames.pop().expect("the loop frame");
        if frame.may_break {
            self.div = false;
            Ok(frame.target.expect("a break sets the target"))
        } else {
            self.div = true;
            Ok(T::canon(ty::NEVER))
        }
    }

    pub fn while_expr(&mut self, node: NodeId, cond: NodeId, inner: NodeId) -> TResult<T> {
        let unit = T::canon(ty::UNIT);
        self.push_frame(node, FrameKind::While, Some(unit));
        self.frames.last_mut().expect("the frame").in_cond = true;
        self.condition(cond)?;
        self.frames.last_mut().expect("the frame").in_cond = false;
        self.expr_coerce(inner, unit)?;
        self.frames.pop();
        self.div = false;
        Ok(unit)
    }

    /// A `for` loop, rustc's desugaring: `match
    /// IntoIterator::into_iter(iter) { mut it => loop { match
    /// Iterator::next(&mut it) { None => break, Some(pat) => body } } }`.
    /// The `into_iter` call's facts are the loop node's, owing
    /// `IntoIterator` there; the `next` call's (its receiver the hidden
    /// iterator, mutably borrowed) are the pattern node's. The pattern
    /// binds `Option`'s payload irrefutably; the loop is `()`.
    pub fn for_expr(
        &mut self,
        node: NodeId,
        pat: NodeId,
        iter: NodeId,
        inner: NodeId,
    ) -> TResult<T> {
        use crate::names::library::{ITER_INTO, ITER_ITERATOR};
        // The source first (the reference's order), then a source core's
        // protocol, else the library's.
        let source = self.expr(iter, Expect::None)?;
        let protocol = self.cx.iter_protocol();
        let (into, iterator, option) = match protocol {
            Some(p) => ((p.into_def, p.into_iter), (p.iter_def, p.next), p.option),
            None => {
                let lib = &self.cx.k.library;
                match (lib.iter_trait(ITER_INTO), lib.iter_trait(ITER_ITERATOR)) {
                    (Some(into), Some(iterator))
                        if self.cx.out.library_traits.contains_key(&into.def) =>
                    {
                        (
                            (into.def, into.method),
                            (iterator.def, iterator.method),
                            lib.option_enum,
                        )
                    }
                    _ => {
                        return Err(self.error(
                            node,
                            if self.cx.sourced() {
                                super::forsource::NO_PROTOCOL
                            } else {
                                UNSUPPORTED
                            },
                        ));
                    }
                }
            }
        };
        // A `const fn` the signature-time machine evaluates.
        if protocol.is_some() && self.cx.leaks.early.contains_key(&self.def) {
            return Err(self.error(node, super::forsource::EARLY));
        }
        // A source core's loop calls its members as rustc's desugaring
        // does: the `IntoIter` projection fails before the goal.
        let next = match self.cx.semantics && protocol.is_none() {
            true => {
                // The function's lifetimes are body regions from the loop
                // on (reference fixtures `slice-reborrow`,
                // `mutable-slice`: a `universal-alias` region at the loop
                // first).
                self.ensure_aliases(node);
                let it = self.for_call((node, node), into, &[source], (0, 0))?;
                let next = self.for_call((node, pat), iterator, &[it], (0, 2))?;
                self.for_source_unsize(source);
                next
            }
            false => {
                let it = self.trait_method_call(node, into, &[source], 0, 0)?;
                self.trait_method_call_at(pat, node, iterator, &[it], (0, 2))?
            }
        };
        let item = match self.view(next) {
            View::Adt(def, children) if def == option => {
                self.inf.child(children, &self.cx.out.types, 0)
            }
            _ => return Err(self.error(node, UNSUPPORTED)),
        };
        self.bind_pattern(pat, item, true, None)?;
        let unit = T::canon(ty::UNIT);
        self.push_frame(node, FrameKind::For, Some(unit));
        self.expr_coerce(inner, unit)?;
        self.frames.pop();
        self.div = false;
        Ok(unit)
    }

    /// A labeled loop, `while` or block: the label node has the body's
    /// type.
    pub fn label(&mut self, node: NodeId, body: NodeId, expect: Expect) -> TResult<T> {
        let key = crate::names::node_key(self.file, node.index());
        let Some(&def) = self.cx.def_at.get(&key) else {
            return Err(self.error(node, UNSUPPORTED));
        };
        self.fact(node, PFact::Binding(def));
        if !matches!(
            self.ast.node(body).kind,
            Kind::Loop(_) | Kind::While { .. } | Kind::For { .. } | Kind::Block { .. }
        ) {
            return Err(self.error(body, UNSUPPORTED));
        }
        self.pending_label = Some(def);
        self.expr(body, expect)
    }

    /// A labeled block: breaks and the block's own value coerce to its
    /// result type, which the block node records.
    pub fn labeled_block(
        &mut self,
        node: NodeId,
        label: u32,
        stmts: ListId,
        tail: Option<NodeId>,
        expect: Expect,
    ) -> TResult<T> {
        let target = match expect {
            Expect::Has(t) => Some(t),
            _ => None,
        };
        self.pending_label = Some(label);
        self.push_frame(node, FrameKind::Block, target);
        let natural = self.block(stmts, tail, expect)?;
        let frame = *self.frames.last().expect("the block frame");
        let t = match frame.target {
            Some(target) => {
                self.coerce(node, natural, target)?;
                target
            }
            None => natural,
        };
        let frame = self.frames.pop().expect("the block frame");
        if frame.may_break {
            self.div = false;
        }
        Ok(t)
    }

    /// The frame an unlabeled or labeled transfer targets.
    fn target_frame(&mut self, node: NodeId, labeled: bool) -> TResult<usize> {
        if labeled {
            let Some(def) = self.cx.reference(self.file, node, Ns::Label) else {
                return Err(self.error(node, UNSUPPORTED));
            };
            return match self.frames.iter().rposition(|frame| frame.label == def) {
                Some(at) => Ok(at),
                None => Err(self.error(node, UNSUPPORTED)),
            };
        }
        // A `try` block is no transfer's target.
        let Some(at) = self.frames.iter().rposition(|f| f.kind != FrameKind::Try) else {
            return Err(self.error(node, OUTSIDE_LOOP));
        };
        let frame = self.frames[at];
        if frame.kind == FrameKind::Block || frame.in_cond {
            return Err(self.error(node, NEEDS_LABEL));
        }
        Ok(at)
    }

    pub fn break_expr(&mut self, node: NodeId, value: Option<NodeId>) -> TResult<T> {
        let Kind::Break { label, .. } = self.ast.node(node).kind else {
            unreachable!("a break");
        };
        let at = self.target_frame(node, label.get().is_some())?;
        let frame = self.frames[at];
        self.fact(node, PFact::Control(frame.node.index()));
        if frame.kind == FrameKind::While && value.is_some() {
            return Err(self.error(node, WHILE_VALUE));
        }
        if frame.kind == FrameKind::For && value.is_some() {
            return Err(self.error(node, FOR_VALUE));
        }
        let target = match frame.target {
            Some(target) => target,
            None => {
                let var = self.inf.new_var(VarKind::General);
                self.frames[at].target = Some(var);
                var
            }
        };
        match value {
            Some(value) => self.expr_coerce(value, target)?,
            None => self.coerce(node, T::canon(ty::UNIT), target)?,
        }
        self.frames[at].may_break = true;
        Ok(T::canon(ty::NEVER))
    }

    pub fn continue_expr(&mut self, node: NodeId) -> TResult<T> {
        let Kind::Continue(label) = self.ast.node(node).kind else {
            unreachable!("a continue");
        };
        let at = self.target_frame(node, label.get().is_some())?;
        let frame = self.frames[at];
        if frame.kind == FrameKind::Block {
            return Err(self.error(node, CONTINUE_BLOCK));
        }
        self.fact(node, PFact::Control(frame.node.index()));
        Ok(T::canon(ty::NEVER))
    }

    pub fn return_expr(&mut self, node: NodeId, value: Option<NodeId>) -> TResult<T> {
        let Some(ret) = self.ret else {
            return Err(self.error(node, "return is outside a function"));
        };
        match value {
            Some(value) => self.expr_coerce(value, ret)?,
            None => self.coerce(node, T::canon(ty::UNIT), ret)?,
        }
        Ok(T::canon(ty::NEVER))
    }

    /// An `if` and its `else if` chain.
    pub fn if_chain(&mut self, node: NodeId, expect: Expect) -> TResult<T> {
        let expect = self.for_branches(expect);
        let mut steps: Vec<IfStep> = Vec::new();
        let mut current = node;
        // The value of the innermost `else` (none, or a non-`if` branch).
        let tail: Option<(NodeId, T, bool)> = loop {
            let Kind::If { cond, then, els } = self.ast.node(current).kind else {
                unreachable!("an if");
            };
            let outer_div = std::mem::replace(&mut self.div, false);
            self.condition(cond)?;
            let cond_div = self.div;
            self.div = false;
            let then_ty = self.expr(then, expect)?;
            if els.is_some() {
                self.settle_branch(then_ty, expect)?;
                self.settle_expected(then_ty, expect);
            }
            let then_div = self.div;
            steps.push(IfStep {
                node: current,
                then,
                then_ty,
                then_div,
                cond_div,
                outer_div,
            });
            match els {
                Some(els) if matches!(self.ast.node(els).kind, Kind::If { .. }) => current = els,
                Some(els) => {
                    self.div = false;
                    let t = self.expr(els, expect)?;
                    self.settle_branch(t, expect)?;
                    break Some((els, t, self.div));
                }
                None => break None,
            }
        };
        let mut below = tail;
        let mut result = T::canon(ty::UNIT);
        while let Some(step) = steps.pop() {
            let (t, div) = match below {
                Some((els, else_ty, else_div)) => {
                    let t = self.join(
                        step.node,
                        (step.then, step.then_ty),
                        (els, else_ty),
                        expect,
                        None,
                    )?;
                    (t, step.cond_div || (step.then_div && else_div))
                }
                None => {
                    let unit = T::canon(ty::UNIT);
                    self.coerce(step.then, step.then_ty, unit)?;
                    (unit, step.cond_div)
                }
            };
            let div = div || self.is_never(t);
            if !steps.is_empty() {
                self.record(step.node, t);
            }
            self.div = div | step.outer_div;
            below = Some((step.node, t, div));
            result = t;
        }
        Ok(result)
    }

    /// The expectation of `if` branches (rustc's `adjust_for_branches`):
    /// a coercion target unless it is an unresolved general variable, and
    /// never a cast hint, so `(if c { 1 } else { 2 }) as char` casts i32.
    pub(super) fn for_branches(&mut self, expect: Expect) -> Expect {
        match expect {
            Expect::Has(t) => match self.view(t) {
                View::Var(var) if self.inf.var_kind(var) == VarKind::General => Expect::None,
                _ => Expect::Has(t),
            },
            Expect::Cast(_) | Expect::None => Expect::None,
        }
    }

    /// Settles the open arguments of an expected nominal type by the
    /// first branch's value `t` of the same family, before the later
    /// branches are typed (rustc's `CoerceMany` coerces the first branch
    /// to the expectation: `state = match &state { Empty => Ready(next),
    /// Ready(old) => Ready(old.add(next)) }`). A mismatch is left to the
    /// join's own coercion.
    pub(super) fn settle_expected(&mut self, t: T, expect: Expect) {
        let Expect::Has(target) = expect else {
            return;
        };
        if let (View::Adt(want, _), View::Adt(got, _)) = (self.view(target), self.view(t))
            && want == got
            && self.has_vars(target)
        {
            self.inf.probe();
            let met = self.inf.unify(target, t, &self.cx.out.types).is_ok();
            self.inf.rollback();
            if met {
                let _ = self.inf.unify(target, t, &self.cx.out.types);
            }
        }
    }

    /// The common type of two `if` branches (or match arms) evaluated
    /// toward `expect`. The borrows its coercions defer are written back
    /// as the join's node ends, in their order (the `else` branch's
    /// first). A match passes its `plain` arms ([`Self::join_arms`]); an
    /// `if` joins once.
    pub(super) fn join(
        &mut self,
        node: NodeId,
        a: (NodeId, T),
        b: (NodeId, T),
        expect: Expect,
        plain: Option<&mut Vec<PlainArm>>,
    ) -> TResult<T> {
        let from = self.deferred_count();
        let earlier = self.joins.remove(&node.index());
        let start = self.facts.len();
        let joined = (self.join_types(node, a, b, expect))
            .map_err(|e| self.branch_error((node, expect), e, [a, b]))?;
        if let Some(plain) = plain {
            self.join_arms(node, (a, b, joined), earlier, start, plain)?;
        }
        if self.cx.semantics {
            for at in from..self.deferred_count() {
                self.sem.join_borrows.insert(at, node.index());
            }
        }
        Ok(joined)
    }

    /// rustc's `CoerceMany` over a match's arms: a later arm that moves
    /// the join (`a`, the earlier arms' join, to `joined`) moves every
    /// earlier arm with it, as `try_find_coercion_lub` adjusts every
    /// previous expression. Each arm is in the join's record (a reference
    /// join's, [`Joined`]: a coercion of the match re-coerces every arm
    /// from its own type, and withdraws each step into the joins) or
    /// `plain`, met without a step a record keeps (unified, an open join's
    /// reborrow, or a function pointer, unsizing or pointer step), with
    /// the facts of its last step. A move chains `a`'s step at each plain
    /// arm (`match b { 0 => f1, 1 => f1, _ => f2 }` reifies `f1` twice;
    /// `Box::new(1u8)` twice then `Box::new("x")` as `Box<dyn Debug>`
    /// unsizes both, where the first arm stayed thin and crashed), its
    /// own reborrow or same-shape step into the earlier join withdrawn
    /// first, as `a`'s is ([`Self::retract_join_steps`]): a reborrow has
    /// one target per node (`b"ab"`, `b"cd"`, then a `&[u8]`
    /// arm left `b"cd"` reborrowed as `&[u8; 2]`). One that changes the
    /// recorded arms' shape (`&[u8]` after `&[u8; 2]` arms) re-coerces
    /// them from their own types; one of fresh regions only keeps their
    /// steps, so many arms cost linear work.
    fn join_arms(
        &mut self,
        node: NodeId,
        ((a, ja), (b, tb), joined): ((NodeId, T), (NodeId, T), T),
        earlier: Option<Joined>,
        start: usize,
        plain: &mut Vec<PlainArm>,
    ) -> TResult<()> {
        let later = self.joins.remove(&node.index());
        let end = self.facts.len();
        let a_steps = match plain.last() {
            Some(&(arm, ref steps, own)) if arm == a => {
                let steps = steps.clone();
                plain.pop();
                Some((steps, own))
            }
            _ => None,
        };
        // Each plain arm's source, read before any step is withdrawn (the
        // arms of one join share its facts).
        let a_source = a_steps
            .clone()
            .map(|(steps, own)| self.plain_source(a, steps, own, ja));
        let moved = joined != ja;
        // A move of fresh regions only (a deferred or same-shape join)
        // keeps every earlier arm's step: `a`'s relates the joins.
        let reshaped = moved && !self.same_resolved_shape(ja, joined);
        // Only a move or a record reads them: each arm of a match that
        // needs neither costs the same.
        let read = if reshaped || later.is_some() {
            plain.len()
        } else {
            0
        };
        let sources: Vec<T> = (0..read)
            .map(|at| {
                let (arm, steps, own) = plain[at].clone();
                self.plain_source(arm, steps, own, ja)
            })
            .collect();
        let a_own = a_steps.as_ref().map_or(ja, |&(_, own)| own);
        let a_steps = a_steps.map(|(steps, _)| steps);
        if reshaped {
            if let Some(steps) = a_steps.clone() {
                self.retract_join_steps(steps);
            }
            for ((arm, steps, _), &source) in plain.iter_mut().zip(&sources) {
                self.retract_join_steps(steps.clone());
                let from = self.facts.len();
                self.coerce(*arm, source, joined)?;
                *steps = from..self.facts.len();
            }
        }
        match (earlier, later) {
            (earlier, Some(later)) => {
                let mut record = earlier.unwrap_or_else(|| Joined {
                    branches: Vec::new(),
                    facts: Vec::new(),
                });
                if reshaped {
                    self.recoerce_arms(&mut record, a, joined)?;
                }
                for ((arm, steps, _), source) in plain.drain(..).zip(sources) {
                    record.branches.push((arm, source));
                    record.facts.push(steps);
                }
                let mut pair = later.branches.into_iter();
                if let Some((first, t)) = pair.next()
                    && let Some(steps) = a_steps
                {
                    record.branches.push((first, a_source.unwrap_or(t)));
                    record.facts.push(steps);
                }
                record.branches.extend(pair);
                record.facts.extend(later.facts);
                self.joins.insert(node.index(), record);
            }
            // Met another way (an unsizing or expected join), the join
            // moved to a new type: each recorded arm coerces to it from its
            // own type, its step into the earlier join withdrawn, as the
            // last arm did (`named`'s `&[Lint; 1]` arms, then `"unused" =>
            // &[_; 3]`, as `&'static [Lint]` under a self build's stage 1).
            // No record survives: every arm is plain.
            (Some(mut record), None) if moved => {
                let steps = self.recoerce_arms(&mut record, a, joined)?;
                let a_own = match record.branches.iter().find(|&&(arm, _)| arm == a) {
                    Some(&(_, t)) => t,
                    None => a_own,
                };
                plain.extend(
                    record
                        .branches
                        .iter()
                        .filter(|&&(arm, _)| arm != a)
                        .map(|&(arm, t)| (arm, steps.clone(), t)),
                );
                plain.extend([(a, start..end, a_own), (b, start..end, tb)]);
            }
            // Met by unification: the record keeps the later arm too.
            (Some(mut record), None) => {
                let a_plain = a_steps.map(|steps| (a, steps, a_own));
                let sources = sources.into_iter().chain(a_source);
                for ((arm, steps, _), source) in plain.drain(..).chain(a_plain).zip(sources) {
                    record.branches.push((arm, source));
                    record.facts.push(steps);
                }
                record.branches.push((b, tb));
                record.facts.push(start..end);
                self.joins.insert(node.index(), record);
            }
            // `a` keeps its step unless this join made its first (the
            // first arm's same-shape step into an open join) or a new one.
            (None, None) => {
                let a_steps = match a_steps {
                    Some(steps) if !reshaped && !steps.is_empty() => steps,
                    _ => start..end,
                };
                plain.extend([(a, a_steps, a_own), (b, start..end, tb)]);
            }
        }
        Ok(())
    }

    /// The type plain arm `arm` (of type `own`, its last step into join
    /// `ja` among `steps`) is coerced from once that step is withdrawn:
    /// `ja`, after which its kept steps chain (a reification, a box's
    /// unsizing), unless a reborrow inside the arm changed its shape (a
    /// reference's unsizing or deref coercion), which only its own type
    /// redoes: a reborrow has one target per node, so `b"xy"`, `b"z"`, then
    /// `v` as an expected `&[u8]` re-coerced the first two from `&[u8]`
    /// and read them as thin pointers.
    fn plain_source(&mut self, arm: NodeId, steps: std::ops::Range<usize>, own: T, ja: T) -> T {
        if own == ja || self.same_resolved_shape(own, ja) {
            return ja;
        }
        let span = self.ast.node(arm).span;
        let reborrowed = self.facts[steps].iter().any(|&(at, ref fact)| {
            let inner = self.ast.node(NodeId::from_index(at)).span;
            span.lo <= inner.lo
                && inner.hi <= span.hi
                && matches!(
                    fact,
                    PFact::Reborrow { .. }
                        | PFact::CoerceStep { .. }
                        | PFact::Adjust {
                            kind: AdjustKind::Reborrow,
                            ..
                        }
                )
        });
        if reborrowed { own } else { ja }
    }

    /// Withdraws the steps of `record`'s arms into the earlier join and
    /// coerces each but the last (`a`, which [`Self::join_types`] moved)
    /// from its own type to `joined`; the facts of those coercions.
    fn recoerce_arms(
        &mut self,
        record: &mut Joined,
        a: NodeId,
        joined: T,
    ) -> TResult<std::ops::Range<usize>> {
        for facts in &record.facts {
            self.retract_reborrows(facts.clone());
        }
        let start = self.facts.len();
        for &(arm, t) in &record.branches {
            if arm != a {
                self.coerce(arm, t, joined)?;
            }
        }
        record.facts.push(start..self.facts.len());
        Ok(start..self.facts.len())
    }

    /// Withdraws a plain arm's reborrows and same-shape steps among
    /// `facts` (its last step into an open join); a pointer, unsizing or
    /// reification step stays, and the arm's next step chains after it.
    /// A block arm's next reborrow is its tail's, which its own
    /// same-shape step would follow (`{ b"cd" }`, `b"cd"`, then `s:
    /// &[u8]` constrained the block's unsized tail back to `&[u8; 2]`).
    fn retract_join_steps(&mut self, facts: std::ops::Range<usize>) {
        self.retract_reborrows(facts.clone());
        for (_, fact) in &mut self.facts[facts] {
            if matches!(
                fact,
                PFact::Adjust {
                    kind: AdjustKind::Equality,
                    ..
                }
            ) {
                *fact = PFact::Retracted;
            }
        }
    }

    /// Whether known types `a` and `b` agree up to regions.
    fn same_resolved_shape(&mut self, a: T, b: T) -> bool {
        let types = &mut self.cx.out.types;
        match (self.inf.resolve(a, types), self.inf.resolve(b, types)) {
            (Some(a), Some(b)) => self.same_shape(T::canon(a), T::canon(b)),
            _ => false,
        }
    }

    fn join_types(
        &mut self,
        node: NodeId,
        (a, ta): (NodeId, T),
        (b, tb): (NodeId, T),
        expect: Expect,
    ) -> TResult<T> {
        // A branch whose type is a pending projection with a known
        // `Self` normalizes first (rustc normalizes a call's result at
        // once): its normal form joins (`pending-joins`). So does a
        // reference to one (`&v[..]` with `&[2, 3]`, `v` a vector of
        // integers).
        let pending = |this: &mut Self, t: T| match this.view(t) {
            View::Reference(_, _, r) => this.pending_projection(r),
            view => matches!(view, View::Var(_)),
        };
        if (pending(self, ta) || pending(self, tb)) && self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        let never_a = self.is_never(ta);
        let never_b = self.is_never(tb);
        if never_a || never_b {
            let t = match (never_a, never_b) {
                (true, true) => T::canon(ty::NEVER),
                (true, false) => tb,
                _ => ta,
            };
            if never_a {
                self.adjust(a, AdjustKind::Never, t);
            }
            if never_b {
                self.adjust(b, AdjustKind::Never, t);
            }
            return Ok(t);
        }
        // The expected pointer can hold what neither branch's own can: a
        // closure takes its safety with its signature (`if c { || {} } else
        // { f }` as `unsafe fn()`), and a safe pointer and an unsafe
        // function are both unsafe ones.
        if let Expect::Has(target) = expect
            && matches!(self.view(target), View::Function { .. })
            && match (self.view(ta), self.view(tb)) {
                (View::Closure(_), other) | (other, View::Closure(_)) => matches!(
                    other,
                    View::Closure(_) | View::FnItem(..) | View::Function { .. }
                ),
                (
                    View::Function {
                        is_unsafe: false, ..
                    },
                    View::FnItem(_, sig, _),
                )
                | (
                    View::FnItem(_, sig, _),
                    View::Function {
                        is_unsafe: false, ..
                    },
                ) => matches!(
                    self.view(sig),
                    View::Function {
                        is_unsafe: true,
                        ..
                    }
                ),
                _ => false,
            }
        {
            return self.meet_pointer(node, [(a, ta), (b, tb)], target);
        }
        if let Some(target) = self.safety_join(ta, tb) {
            return self.meet_pointer(node, [(a, ta), (b, tb)], target);
        }
        match (self.view(ta), self.view(tb)) {
            (View::FnItem(d1, s1, _), View::FnItem(d2, s2, _)) if d1 != d2 => {
                self.unify(node, s1, s2)?;
                let sig = s1;
                self.adjust(a, AdjustKind::FunctionPointer, sig);
                self.adjust(b, AdjustKind::FunctionPointer, sig);
                Ok(sig)
            }
            (View::FnItem(_, sig, _), View::Function { .. }) => {
                self.unify(node, sig, tb)?;
                self.adjust(a, AdjustKind::FunctionPointer, tb);
                Ok(tb)
            }
            (View::Function { .. }, View::FnItem(_, sig, _)) => {
                self.unify(node, sig, ta)?;
                self.adjust(b, AdjustKind::FunctionPointer, ta);
                Ok(ta)
            }
            // Closures join a function pointer, a function item or each
            // other as pointers (rustc's coercion LUB: `if c { || 1 }
            // else { || 2 }` as `fn() -> u8`).
            (View::Closure(id), View::Function { .. }) => {
                self.pointer_join(node, &[(a, id, ta)], tb)?;
                Ok(tb)
            }
            (View::Function { .. }, View::Closure(id)) => {
                self.pointer_join(node, &[(b, id, tb)], ta)?;
                Ok(ta)
            }
            (View::Closure(i1), View::Closure(i2)) if i1 != i2 => {
                let sig = self.closure_sig_of(i1, ta);
                let sig = self.instantiate_call(a, sig);
                self.pointer_join(node, &[(a, i1, ta), (b, i2, tb)], sig)?;
                Ok(sig)
            }
            (View::FnItem(_, sig, _), View::Closure(id)) => {
                self.pointer_join(node, &[(b, id, tb)], sig)?;
                self.adjust(a, AdjustKind::FunctionPointer, sig);
                Ok(sig)
            }
            (View::Closure(id), View::FnItem(_, sig, _)) => {
                self.pointer_join(node, &[(a, id, ta)], sig)?;
                self.adjust(b, AdjustKind::FunctionPointer, sig);
                Ok(sig)
            }
            _ => {
                if self.cx.semantics {
                    self.defining_branch(b, ta, tb)?;
                }
                // Address branches each coerce to an expected raw pointer
                // first, unsizing apart (`contextual-join`: `&[u8; 2]`
                // and `&[u8; 3]` as `*const [u8]`).
                if let Expect::Has(t) = expect
                    && self.is_raw_pointer(t)
                    && let Some(target) = self.deref_join(ta, tb, expect)
                {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                if let Some(joined) = self.reference_join(node, (a, ta), (b, tb), expect)? {
                    return Ok(joined);
                }
                if let Some(joined) = self.mixed_join(node, (a, ta), (b, tb))? {
                    return Ok(joined);
                }
                if let Some(target) = self.deref_join(ta, tb, expect) {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                if let Some(joined) = self.unsizing_join(node, (a, ta), (b, tb))? {
                    return Ok(joined);
                }
                if let Some(target) = self.expected_adt_join(ta, tb, expect) {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                if let Some(target) = self.struct_join((ta, tb), expect)? {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                if let Some(target) = self.expected_pointer_join(ta, tb, expect) {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                if let Some(target) = self.expected_reference_join(ta, tb, expect) {
                    self.coerce(a, ta, target)?;
                    self.coerce(b, tb, target)?;
                    return Ok(target);
                }
                self.unify(node, ta, tb)?;
                Ok(ta)
            }
        }
    }

    /// Closure branches `branches` (each its node, closure and type) meet
    /// function pointer `to` at join `node`: the signatures first, then
    /// each is reified, but for a capturing closure. Any mismatch is the
    /// join's.
    pub(super) fn pointer_join(
        &mut self,
        node: NodeId,
        branches: &[(NodeId, u32, T)],
        to: T,
    ) -> TResult<()> {
        for &(branch, id, t) in branches {
            let own = self.closure_sig_of(id, t);
            let opened = self.instantiate_call(branch, own);
            self.unify(node, opened, to)?;
        }
        for &(branch, id, _) in branches {
            if self.closure_mentions_upvar(id) {
                return Err(self.error(node, super::INCOMPATIBLE));
            }
            self.adjust(branch, AdjustKind::FunctionPointer, to);
        }
        Ok(())
    }

    /// The expected reference type that branches of different reference
    /// shapes each coerce to (rustc's `CoerceMany` coerces every branch
    /// to the expectation: `if c { &&x } else { &&&y }` as `&u8` deref
    /// coerces both), when the expectation is a determined reference.
    fn deref_join(&mut self, ta: T, tb: T, expect: Expect) -> Option<T> {
        let Expect::Has(target) = expect else {
            return None;
        };
        let types = &mut self.cx.out.types;
        let target = self.inf.resolve(target, types)?;
        let (xa, xb) = (self.inf.resolve(ta, types), self.inf.resolve(tb, types));
        let (Some(xa), Some(xb)) = (xa, xb) else {
            return self.open_address_join(ta, tb, target);
        };
        let types = &self.cx.out.types;
        // Reference or raw pointer branches each coerce to an expected
        // raw pointer (`if k { a } else { b }` as `*const u8`).
        let addresses = [xa, xb].iter().all(|&t| {
            matches!(
                types.kind(t),
                TyKind::Reference { .. } | TyKind::Pointer { .. }
            )
        });
        if matches!(types.kind(target), TyKind::Pointer { .. })
            && addresses
            && (xa != target || xb != target)
        {
            return Some(T::canon(target));
        }
        let all_references = [target, xa, xb]
            .iter()
            .all(|&t| matches!(types.kind(t), TyKind::Reference { .. }));
        (all_references && !self.same_shape(T::canon(xa), T::canon(xb))).then_some(T::canon(target))
    }

    /// The expected raw pointer `target` that a reference or a pointer of
    /// the other mutability, and a pointer or a branch still being inferred
    /// each coerce to (`if c { r } else { null() }` as `*const u8`).
    fn open_address_join(&mut self, ta: T, tb: T, target: TyId) -> Option<T> {
        let TyKind::Pointer { mutable, .. } = self.cx.out.types.kind(target) else {
            return None;
        };
        let mut coerced = false;
        for t in [ta, tb] {
            match self.view(t) {
                View::Reference(..) => coerced = true,
                View::Pointer(m, _) => coerced |= m != mutable,
                View::Var(var) if self.inf.var_kind(var) == VarKind::General => {}
                _ => return None,
            }
        }
        coerced.then_some(T::canon(target))
    }

    /// The expected type that known branches of its own struct, with
    /// arguments of their own that cannot unify, each coerce to (rustc's
    /// `CoerceMany` coerces every arm to the expectation: std's
    /// `Hook::into_box` joins `Box::new(default_hook)` and a `Box<dyn
    /// Fn(..)>` at its result, the first unsizing).
    fn expected_adt_join(&mut self, ta: T, tb: T, expect: Expect) -> Option<T> {
        let Expect::Has(target) = expect else {
            return None;
        };
        let target = self.inf.resolve(target, &mut self.cx.out.types)?;
        // A branch still being inferred (`Box::new(x) as _`) takes the
        // expectation, not the other branch's application.
        let general = |this: &mut Self, t: T| matches!(this.view(t), View::Var(var) if this.inf.var_kind(var) == VarKind::General);
        let known = match (general(self, ta), general(self, tb)) {
            (true, false) => Some(tb),
            (false, true) => Some(ta),
            _ => None,
        };
        let types = &mut self.cx.out.types;
        let (xa, xb) = match known {
            Some(t) => (self.inf.resolve(t, types)?, target),
            None => (self.inf.resolve(ta, types)?, self.inf.resolve(tb, types)?),
        };
        let types = &self.cx.out.types;
        let head = |t: TyId| match types.kind(t) {
            TyKind::Adt { def, .. } => Some(def),
            _ => None,
        };
        let def = head(target)?;
        let differ = head(xa) == Some(def)
            && head(xb) == Some(def)
            && !super::assoc::same_erased(types, xa, xb);
        differ.then_some(T::canon(target))
    }

    /// The expected function pointer that a function item or closure
    /// branch and a branch still being inferred each coerce to (rustc's
    /// `CoerceMany` starts from the expectation: std's `alloc::rust_oom`
    /// joins `default_alloc_error_hook` and `mem::transmute(hook)` as
    /// `fn(Layout)`, so the transmute's result is the pointer, not the
    /// item; an upstream graph probe `pointer-joins/a.rs`).
    fn expected_pointer_join(&mut self, ta: T, tb: T, expect: Expect) -> Option<T> {
        let Expect::Has(target) = expect else {
            return None;
        };
        let target = self.inf.resolve(target, &mut self.cx.out.types)?;
        if !matches!(self.cx.out.types.kind(target), TyKind::Function { .. }) {
            return None;
        }
        let callable = |v: View| matches!(v, View::FnItem(..) | View::Closure(_));
        let (va, vb) = (self.view(ta), self.view(tb));
        let open = |v: &View| matches!(v, View::Var(_));
        ((callable(va) && open(&vb)) || (open(&va) && callable(vb))).then_some(T::canon(target))
    }

    /// The expected reference that a reference branch of another shape
    /// and a branch still being inferred each coerce to (rustc's
    /// `CoerceMany` starts from the expectation: `let b: &[Inst] = if c {
    /// &[] } else { s.get(a..b).must() }` makes the generic result
    /// `&[Inst]`, not the first branch's `&[Inst; 0]`).
    fn expected_reference_join(&mut self, ta: T, tb: T, expect: Expect) -> Option<T> {
        let Expect::Has(target) = expect else {
            return None;
        };
        let target = self.inf.resolve(target, &mut self.cx.out.types)?;
        if !matches!(self.cx.out.types.kind(target), TyKind::Reference { .. }) {
            return None;
        }
        let target = T::canon(target);
        let known = match (self.view(ta), self.view(tb)) {
            (View::Reference(..), View::Var(var)) | (View::Var(var), View::Reference(..))
                if self.inf.var_kind(var) == VarKind::General =>
            {
                if matches!(self.view(ta), View::Var(_)) {
                    tb
                } else {
                    ta
                }
            }
            _ => return None,
        };
        (!self.same_resolved_shape(known, target)).then_some(target)
    }

    /// Reference branches of one shape join at a type with fresh regions,
    /// which each branch reaches by a reborrow. Other shapes holding
    /// references unify, as a coercion of theirs cannot relate regions
    /// (`if c { (a, true) } else { (a, false) }`).
    fn reference_join(
        &mut self,
        node: NodeId,
        (a, ta): (NodeId, T),
        (b, tb): (NodeId, T),
        expect: Expect,
    ) -> TResult<Option<T>> {
        // Referents still being inferred meet first, unless their known
        // reference layers differ (branches that deref coerce, `&&x` and
        // `&&&y`, meet only at an expected reference).
        if let (View::Reference(m1, r1, x), View::Reference(m2, r2, y)) =
            (self.view(ta), self.view(tb))
            && m1 == m2
            && r1 != r2
        {
            let ((dx, open_x), (dy, open_y)) = (self.reference_layers(x), self.reference_layers(y));
            // Known referents that unsize to an expected reference's each
            // coerce to it instead ([`Self::deref_join`]; unsizing mapped
            // tails `branch`: `&S<u8>` and `&S<u16>` as `&S<u32>`).
            let expected = match expect {
                Expect::Has(t) => match self.view(t) {
                    View::Reference(_, _, r) => self.resolve(r),
                    _ => None,
                },
                _ => None,
            };
            // A borrow branch's referent is read resolved (`&a` and `&b`
            // as `&[u8]`). Known referents one of which unsizes to the
            // other meet at the unsized one ([`Self::unsizing_join`]).
            let (rx, ry) = (
                self.resolve(x).map_or(x, T::canon),
                self.resolve(y).map_or(y, T::canon),
            );
            // Known referents of different shapes, one of which derefs
            // toward an expected reference's, each coerce to it (rustc's
            // `CoerceMany` coerces every arm to the expectation: std
            // `LazyLock::force_mut`'s `&mut this.data.get_mut().value` and
            // `really_init_mut(this)` as `&mut T`).
            if let (Some(r), Expect::Has(target)) = (expected, expect)
                && rx.as_canon().is_some()
                && ry.as_canon().is_some()
                && !self.same_shape(rx, ry)
                && (self.derefs_toward(rx, T::canon(r)) || self.derefs_toward(ry, T::canon(r)))
            {
                self.coerce(a, ta, target)?;
                self.coerce(b, tb, target)?;
                return Ok(Some(target));
            }
            let unsizing = match expected {
                Some(r) => self.unsizes(rx, T::canon(r)) || self.unsizes(ry, T::canon(r)),
                None => false,
            } || self.unsizes(rx, ry)
                || self.unsizes(ry, rx)
                || self.inferred_array_slice(ta, tb).is_some();
            if (dx == dy || open_x || open_y)
                && !unsizing
                && (self.referents_unify(x, y)
                    || (self.deref_target_branch((m1, rx), (m2, ry))?).is_none())
            {
                self.unify(node, x, y)?;
            }
        }
        if matches!(expect, Expect::None)
            && let Some(joined) = self.deferred_join(node, (a, ta), (b, tb))
        {
            return Ok(Some(joined));
        }
        let extent = self.cx.out.types.len();
        let types = &mut self.cx.out.types;
        let (Some(xa), Some(xb)) = (self.inf.resolve(ta, types), self.inf.resolve(tb, types))
        else {
            return Ok(None);
        };
        if self.cx.patterns_view {
            self.cx.out.types.hide_since(extent);
        }
        let reference = matches!(self.cx.out.types.kind(xa), TyKind::Reference { .. });
        if !reference || !self.same_shape(T::canon(xa), T::canon(xb)) {
            return Ok(None);
        }
        // The join resolves its branches' types ([`Body::borrow`]).
        if self.cx.patterns_view {
            self.cx.out.types.reveal(xa);
            self.cx.out.types.reveal(xb);
        }
        if !self.cx.semantics && matches!(expect, Expect::None) {
            return self.open_join(node, (a, xa), (b, xb));
        }
        let Some(joined) = self.fresh_shape(node, xa) else {
            return Ok(None);
        };
        let joined = T::canon(joined);
        let start = self.facts.len();
        self.coerce(a, T::canon(xa), joined)?;
        let middle = self.facts.len();
        self.coerce(b, T::canon(xb), joined)?;
        let end = self.facts.len();
        self.joins.insert(
            node.index(),
            Joined::pair((a, T::canon(xa)), (b, T::canon(xb)), (start, middle, end)),
        );
        Ok(Some(joined))
    }

    /// The join of reference branches `a` and `b` of one shape toward no
    /// expectation (rustc's `CoerceMany` into a fresh variable): a fresh
    /// type of the first's shape. An `if`'s branches meet it by same-shape
    /// coercions, without reborrows, so `if c { a } else { b }` of `&mut`
    /// locals moves both (rustc rejects a later use of `b`). A match's
    /// first arm meets it likewise, and each later arm reborrows into it,
    /// so `match c { true => a, false => b }` moves `a` and reborrows `b`
    /// (rustc accepts a later use of `b`). The reference's LowIR agrees:
    /// a reborrowed borrow expression is spilled, a same-shape one is not
    /// (`output-interfaces/joined-borrows`). A later coercion of the join
    /// is the join's own: its branches stay as coerced.
    fn open_join(
        &mut self,
        node: NodeId,
        (a, xa): (NodeId, TyId),
        (b, xb): (NodeId, TyId),
    ) -> TResult<Option<T>> {
        let arms = matches!(self.ast.node(node).kind, Kind::Match { .. });
        // A later arm of a match whose earlier arms are joined.
        if arms && self.open_joins.get(&node.index()) == Some(&xa) {
            self.coerce(b, T::canon(xb), T::canon(xa))?;
            return Ok(Some(T::canon(xa)));
        }
        let Some(joined) = self.fresh_shape(node, xa) else {
            return Ok(None);
        };
        self.same_shape_coercion(a, xa, joined);
        match arms {
            true => {
                self.coerce(b, T::canon(xb), T::canon(joined))?;
                self.open_joins.insert(node.index(), joined);
            }
            false => self.same_shape_coercion(b, xb, joined),
        }
        Ok(Some(T::canon(joined)))
    }

    /// The value of `node`, of known type `actual`, meets `expected` of its
    /// shape without a reborrow: a same-shape region coercion and the
    /// value's constraint to `expected`.
    pub(super) fn same_shape_coercion(&mut self, node: NodeId, actual: TyId, expected: TyId) {
        if actual == expected {
            return;
        }
        self.regions.push(super::RegionRecord::Coercion {
            body: (self.file, self.root.index()),
            source: (self.file, node.index()),
            actual,
            expected,
            kind: "same-shape",
        });
        self.adjust(node, AdjustKind::Equality, T::canon(expected));
    }

    /// Branches `&mut X` and `&X` join at the shared one, the mutable
    /// branch reborrowed (rustc's coercion least upper bound:
    /// `pending-joins/reference-join`).
    fn mixed_join(
        &mut self,
        node: NodeId,
        (a, ta): (NodeId, T),
        (b, tb): (NodeId, T),
    ) -> TResult<Option<T>> {
        let types = &mut self.cx.out.types;
        let (Some(xa), Some(xb)) = (self.inf.resolve(ta, types), self.inf.resolve(tb, types))
        else {
            // So do raw pointers whose pointee is still inferred (core's
            // `if T::IS_ZST { without_provenance(len) } else {
            // ptr.as_ptr().add(len) }`, `*const ?T` and `*mut T`).
            if let (View::Pointer(m1, _), View::Pointer(m2, _)) = (self.view(ta), self.view(tb))
                && m1 != m2
            {
                let target = if m1 { tb } else { ta };
                self.coerce(a, ta, target)?;
                self.coerce(b, tb, target)?;
                return Ok(Some(target));
            }
            // And a reference with such a pointer (`r` and `null()`).
            if let (View::Reference(m1, ..), View::Pointer(m2, _))
            | (View::Pointer(m2, _), View::Reference(m1, ..)) = (self.view(ta), self.view(tb))
                && (m1 || !m2)
            {
                let target = match self.view(ta) {
                    View::Pointer(..) => ta,
                    _ => tb,
                };
                self.coerce(a, ta, target)?;
                self.coerce(b, tb, target)?;
                return Ok(Some(target));
            }
            // And references (`&2` and `&mut v` of integers no use has
            // decided).
            if let (View::Reference(m1, _, x), View::Reference(m2, _, y)) =
                (self.view(ta), self.view(tb))
                && m1 != m2
                && self.referents_unify(x, y)
            {
                let target = if m1 { tb } else { ta };
                self.coerce(a, ta, target)?;
                self.coerce(b, tb, target)?;
                return Ok(Some(target));
            }
            return Ok(None);
        };
        let types = &self.cx.out.types;
        let shared = match (types.kind(xa), types.kind(xb)) {
            (TyKind::Reference { mutable: m1, .. }, TyKind::Reference { mutable: m2, .. })
                if m1 != m2 =>
            {
                if m1 {
                    xb
                } else {
                    xa
                }
            }
            // Raw pointers join as the const one, the mutable one
            // weakened, and a reference with a raw pointer as the pointer
            // (rustc's coercion LUB; `pointer-join`).
            (TyKind::Pointer { mutable: m1, .. }, TyKind::Pointer { mutable: m2, .. })
                if m1 != m2 =>
            {
                let target = T::canon(if m1 { xb } else { xa });
                self.coerce(a, T::canon(xa), target)?;
                self.coerce(b, T::canon(xb), target)?;
                return Ok(Some(target));
            }
            (TyKind::Reference { mutable: m1, .. }, TyKind::Pointer { mutable: m2, .. })
            | (TyKind::Pointer { mutable: m2, .. }, TyKind::Reference { mutable: m1, .. })
                if m1 || !m2 =>
            {
                let target = T::canon(if matches!(types.kind(xa), TyKind::Pointer { .. }) {
                    xa
                } else {
                    xb
                });
                self.coerce(a, T::canon(xa), target)?;
                self.coerce(b, T::canon(xb), target)?;
                return Ok(Some(target));
            }
            _ => return Ok(None),
        };
        let Some(joined) = self.fresh_shape(node, shared) else {
            return Ok(None);
        };
        let joined = T::canon(joined);
        let start = self.facts.len();
        self.coerce(a, T::canon(xa), joined)?;
        let middle = self.facts.len();
        self.coerce(b, T::canon(xb), joined)?;
        let end = self.facts.len();
        self.joins.insert(
            node.index(),
            Joined::pair((a, T::canon(xa)), (b, T::canon(xb)), (start, middle, end)),
        );
        Ok(Some(joined))
    }

    /// rustc's coercion least upper bound of reference (or raw pointer)
    /// branches one of whose referents unsizes to the other's or derefs
    /// to it ([`Self::deref_target_branch`]) (`try_find_coercion_lub`):
    /// the later branch coerces to the earlier's type, else the earlier to
    /// the later's, never strengthening mutability (`if c { s } else { &a
    /// }` and `if c { &a } else { s }` with `s: &[u8]`, `a: [u8; 3]`, are
    /// `&[u8]`). Both meet at a fresh shape of the unsized type, a join an
    /// outer coercion re-coerces branch by branch.
    fn unsizing_join(
        &mut self,
        node: NodeId,
        (a, ta): (NodeId, T),
        (b, tb): (NodeId, T),
    ) -> TResult<Option<T>> {
        // An array branch whose element is still inferred meets a slice
        // branch's element first (`if c { &[] } else { v }`, core's
        // `SplitInclusive::next_back`): the array's `Unsize` to the slice
        // fixes it.
        let elements = self.inferred_array_slice(ta, tb);
        if let Some((x, y)) = elements {
            self.unify(node, x, y)?;
        }
        let types = &mut self.cx.out.types;
        let (Some(xa), Some(xb)) = (self.inf.resolve(ta, types), self.inf.resolve(tb, types))
        else {
            // A referent still inferred unsizes or derefs the same way
            // (`&v[..]` of a vector of integers with `&[2, 3]` or `&v`).
            let (View::Reference(m1, _, x), View::Reference(m2, _, y)) =
                (self.view(ta), self.view(tb))
            else {
                return Ok(None);
            };
            let first = match elements {
                Some(_) if matches!(self.view(x), View::Slice(_)) => (m2 || !m1).then_some(true),
                Some(_) => (m1 || !m2).then_some(false),
                None => (self.deref_target_branch((m1, x), (m2, y))?).map(|b| b == Branch::First),
            };
            let Some(first) = first else {
                return Ok(None);
            };
            let target = if first { ta } else { tb };
            self.coerce(a, ta, target)?;
            self.coerce(b, tb, target)?;
            return Ok(Some(target));
        };
        let ((m1, ra), (m2, rb), pointers) =
            match (self.cx.out.types.kind(xa), self.cx.out.types.kind(xb)) {
                (
                    TyKind::Reference {
                        mutable: m1,
                        referent: ra,
                        ..
                    },
                    TyKind::Reference {
                        mutable: m2,
                        referent: rb,
                        ..
                    },
                ) => ((m1, ra), (m2, rb), false),
                (
                    TyKind::Pointer {
                        mutable: m1,
                        pointee: ra,
                    },
                    TyKind::Pointer {
                        mutable: m2,
                        pointee: rb,
                    },
                ) => ((m1, ra), (m2, rb), true),
                _ => return Ok(None),
            };
        let target = if (m2 || !m1) && self.unsizes(T::canon(rb), T::canon(ra)) {
            xa
        } else if (m1 || !m2) && self.unsizes(T::canon(ra), T::canon(rb)) {
            xb
        } else if !pointers
            && let Some(branch) =
                self.deref_target_branch((m1, T::canon(ra)), (m2, T::canon(rb)))?
        {
            if branch == Branch::First { xa } else { xb }
        } else {
            return Ok(None);
        };
        // Raw pointers carry no regions to join.
        if pointers {
            let target = T::canon(target);
            self.coerce(a, T::canon(xa), target)?;
            self.coerce(b, T::canon(xb), target)?;
            return Ok(Some(target));
        }
        let Some(joined) = self.fresh_shape(node, target) else {
            return Ok(None);
        };
        let joined = T::canon(joined);
        let start = self.facts.len();
        self.coerce(a, T::canon(xa), joined)?;
        let middle = self.facts.len();
        self.coerce(b, T::canon(xb), joined)?;
        let end = self.facts.len();
        self.joins.insert(
            node.index(),
            Joined::pair((a, T::canon(xa)), (b, T::canon(xb)), (start, middle, end)),
        );
        Ok(Some(joined))
    }

    /// The element types of reference (or raw pointer) branches `ta` and
    /// `tb` one of whose referents is an array and the other a slice,
    /// when one of them is still inferred ([`Body::unsizing_join`]).
    pub(super) fn inferred_array_slice(&mut self, ta: T, tb: T) -> Option<(T, T)> {
        let referent = |this: &mut Self, t: T| match this.view(t) {
            View::Reference(_, _, r) | View::Pointer(_, r) => Some(r),
            _ => None,
        };
        let (ra, rb) = (referent(self, ta)?, referent(self, tb)?);
        let (x, y) = match (self.view(ra), self.view(rb)) {
            (View::Array(x, _) | View::ArrayN(x, _), View::Slice(y))
            | (View::Slice(x), View::Array(y, _) | View::ArrayN(y, _)) => (x, y),
            _ => return None,
        };
        let types = &mut self.cx.out.types;
        (self.inf.resolve(x, types).is_none() || self.inf.resolve(y, types).is_none())
            .then_some((x, y))
    }

    pub fn unary(&mut self, node: NodeId, op: UnOp, operand: NodeId, expect: Expect) -> TResult<T> {
        let (negate, class) = match op {
            UnOp::Negate => (true, OpClass::Signed),
            UnOp::Not => (false, OpClass::Logical),
            UnOp::Deref => return self.deref(node, operand),
            UnOp::Borrow => return self.borrow(node, false, operand, expect),
            UnOp::BorrowMut => return self.borrow(node, true, operand, expect),
            UnOp::RawConst => return self.raw_borrow(node, false, operand, expect),
            UnOp::RawMut => return self.raw_borrow(node, true, operand, expect),
            UnOp::Try => {
                let t = self.expr(operand, Expect::None)?;
                return self.try_step(node, t);
            }
            UnOp::Await => {
                let t = self.expr(operand, Expect::None)?;
                return self.await_step(node, t);
            }
        };
        // rustc's `check_expr_unop` gives `!` and `-` operands the whole
        // expectation, cast hints included: `(-700) as u16` negates a u16.
        // It is only a hint: an aggregate operand (`-W { v: 3 }`, `!()`,
        // which no operator accepts) is not checked against it.
        let mut inner = operand;
        while let Kind::Group(g) = self.ast.node(inner).kind {
            inner = g;
        }
        let aggregate = matches!(
            self.ast.node(inner).kind,
            Kind::Tuple(_) | Kind::Array(_) | Kind::Repeat { .. } | Kind::Struct { .. }
        );
        // A block-like operand (`?` and `.await` match on theirs) coerces
        // its result to the expected type, an unannotated local's variable
        // included, before the operator is selected; another operand takes
        // only the hint (`operators/unary-expected-operand`).
        let result = matches!(
            self.ast.node(inner).kind,
            Kind::Block {
                flavor: crate::syntax::BlockFlavor::Plain | crate::syntax::BlockFlavor::Unsafe,
                ..
            } | Kind::If { .. }
                | Kind::Match { .. }
                | Kind::Loop(_)
                | Kind::Label { .. }
                | Kind::Unary {
                    op: UnOp::Try | UnOp::Await,
                    ..
                }
        );
        let t = match expect {
            Expect::Has(target) if result => {
                self.expr_coerce(operand, target)?;
                target
            }
            _ if aggregate => self.expr(operand, Expect::None)?,
            _ => self.expr(operand, expect)?,
        };
        // An operand a published `Neg` or `Not` overloads calls its
        // method by value. So does a source core's own `neg` or `not`
        // first. An operand of unknown type stays a builtin one's.
        let lang = match negate {
            true => super::opcall::LANG_NEG,
            false => super::opcall::LANG_NOT,
        };
        let open = self.is_type_var(t) && !self.inf.pending_projection_var(t);
        if !open && let Some(member) = self.source_overload(lang, &[t])? {
            return self.trait_method_call(node, member, &[t], 0, 0);
        }
        if let Some(lt) = self.overloaded_unop(negate, t) {
            return self.operator_call(node, lt, &[t], 0);
        }
        let literal = if negate {
            self.negate_literal(operand)
        } else {
            let mut inner = operand;
            while let Kind::Group(g) = self.ast.node(inner).kind {
                inner = g;
            }
            matches!(self.ast.node(inner).kind, Kind::Literal(_))
        };
        self.source_operator(node, lang)?;
        self.check_class(node, t, class, Operator::Unary)?;
        let operator = match negate {
            true => (super::opcall::LANG_NEG, "neg"),
            false => (super::opcall::LANG_NOT, "not"),
        };
        self.view_operator(node, operator, &[t], &[]);
        self.fact(
            node,
            PFact::Unary {
                negate,
                operand: t,
                literal,
            },
        );
        Ok(t)
    }

    /// `*operand`: the referent of a reference. Raw pointers wait for
    /// unsafe access; the operand has no expectation.
    fn deref(&mut self, node: NodeId, operand: NodeId) -> TResult<T> {
        let t = self.expr(operand, Expect::None)?;
        // Pending trait goals (or projections) may determine an unknown
        // operand.
        if matches!(self.view(t), View::Var(_)) && self.has_pending_work() {
            self.progress_pending()?;
        }
        let t = self.inf.shallow(t);
        match self.view(t) {
            View::Reference(_, _, referent) => Ok(referent),
            View::Var(_) => Err(self.open_use(node, t, DEREF)),
            // A raw pointer's pointee, in an unsafe context (rustc's
            // `check_unsafety` reports after typing, as for calls); a raw
            // address operator's own operand reads nothing.
            View::Pointer(_, pointee) => {
                if self.cx.unsafety.raw_deref != node.index() {
                    self.unsafe_op(node, super::foreign::RAW_DEREF);
                }
                Ok(pointee)
            }
            // alloc's `Box` dereferences to its pointee as a builtin
            // place (rustc's `builtin_deref`): its own `Deref` impl is
            // `&**self`.
            View::Adt(def, targs)
                if def == self.cx.k.owned_box_def()
                    && self.inf.child_count(targs, &self.cx.out.types) > 0 =>
            {
                Ok(self.inf.child(targs, &self.cx.out.types, 0))
            }
            // A source core's `Deref` ([`super::derefsource`]).
            _ if self.cx.sourced() => match self.source_deref(node, t, 0)? {
                Some(referent) => Ok(referent),
                None => Err(self.error(node, DEREF)),
            },
            _ => Err(self.error(node, DEREF)),
        }
    }

    /// Whether `operand` (parentheses aside) is a call or method call.
    fn call_operand(&self, mut operand: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(operand).kind {
            operand = inner;
        }
        matches!(
            self.ast.node(operand).kind,
            Kind::Call { .. } | Kind::MethodCall(_) | Kind::GenericMethodCall { .. }
        )
    }

    /// `&operand` or `&mut operand`: a reference through a fresh region.
    /// An expected reference gives the operand its referent, as rustc's
    /// `check_expr_addr_of` does for sized referents.
    fn borrow(
        &mut self,
        node: NodeId,
        mutable: bool,
        operand: NodeId,
        expect: Expect,
    ) -> TResult<T> {
        let hint = match expect {
            Expect::Has(t) => {
                let t = self.inf.shallow(t);
                match self.view(t) {
                    // A struct whose tail is an object is no operand's
                    // type: the operand unsizes to it (rustc's
                    // `ExpectRvalueLikeUnsized`, `storage/tails`).
                    View::Reference(_, _, referent) if self.object_tailed(referent) => Expect::None,
                    // So is an unsized referent of a call's value (rustc's
                    // `ExpectRvalueLikeUnsized` has no type for a call's
                    // expected output; core's `.field(&self.as_slice())` for
                    // `&dyn Debug`).
                    View::Reference(_, _, referent)
                        if self.call_operand(operand) && self.unsized_tail(referent) =>
                    {
                        Expect::None
                    }
                    View::Reference(_, _, referent) => Expect::Has(referent),
                    _ => Expect::None,
                }
            }
            _ => Expect::None,
        };
        // A types view `let`'s borrow chain stays lazy ([`Body::let_borrow`]).
        let lazy_let = self.let_borrow == node.index();
        if lazy_let {
            self.let_borrow = self.ungrouped(operand).index();
        }
        if self.cx.semantics {
            self.sem.borrowed_tuple = Some(self.ungrouped(operand).index());
        }
        let t = self.expr(operand, hint);
        if lazy_let {
            self.let_borrow = NONE;
        }
        let t = t?;
        if mutable && !self.place_calls_empty() {
            self.index_mutably(operand)?;
        }
        // A place whose type is a pending projection (a field declared
        // `T::Out`, `&s.0`) settles first: the semantic view's borrow of
        // its normal form is generalized as any known borrow.
        if self.cx.semantics && self.inf.is_var(t) && self.pending_projection(t) {
            self.normalize_projections()?;
        }
        let t = self.inf.shallow(t);
        // A field or element place may lie in packed storage: checked in
        // every body, evaluated or not, once layouts are known.
        let mut place = operand;
        while let Kind::Group(inner) = self.ast.node(place).kind {
            place = inner;
        }
        if matches!(
            self.ast.node(place).kind,
            Kind::Field { .. } | Kind::Index { .. }
        ) {
            let record = super::layout::PlaceBorrow {
                file: self.file,
                node: node.index(),
                place: place.index(),
                function: self.packed_reference_site(place),
                binding: false,
                pattern: 0,
            };
            self.cx.place_borrows.push(record);
        }
        let region = self.fresh_region(node, "expression-borrow");
        // The semantic view interns a known borrow's type as the body
        // ends (`dispatch-late-lifetimes`).
        // A numeric variable's too, which its target decides
        // (`qualified-existential-captures`: `&x` of `let x=7`), and a
        // referent its inference already resolved
        // (`written-self/impl-parameter`: `need(&Wrap(1u8))`).
        let numeric = matches!(self.view(t), View::Var(v) if self.inf.var_kind(v) != super::infer::VarKind::General);
        let known = t.as_canon().is_some();
        let (t, known) = match !known && self.sem.arguments.picked && !self.has_vars(t) {
            true => self.complete(t).map_or((t, false), |c| (T::canon(c), true)),
            false => (t, known),
        };
        let at_once = known && self.lists_borrow(node);
        let lazy = (self.cx.semantics || lazy_let) && !at_once;
        // (So does one of a call or struct literal its operands leave
        // open: `&A([1, 2])` for `struct A<T, N: Z>(N::S<T>)`.)
        let open = self.cx.semantics
            && matches!(
                self.ast.node(self.ungrouped(operand)).kind,
                Kind::Call { .. } | Kind::Struct { .. }
            );
        if lazy && (known || numeric || open || !self.has_vars(t)) {
            let shape = self.inf.shape(Shape::Reference(mutable, region, t));
            self.lazy_borrows.insert(shape, ());
            return Ok(shape);
        }
        let Some(referent) = t.as_canon() else {
            return Ok(self.inf.shape(Shape::Reference(mutable, region, t)));
        };
        let types = &mut self.cx.out.types;
        let extent = types.len();
        let borrow = types.intern(TyKind::Reference {
            mutable,
            region,
            referent,
        });
        // The patterns view lists a borrow whose referent waits for a
        // literal's type after the body's known types
        // (`text/accept-byte-literal-classes`: `f(&[3]) + g(b"ab")`).
        if self.cx.patterns_view
            && (self.cx.out.types.is_hidden(referent) || self.literal_typed(operand))
        {
            self.cx.out.types.hide_since(extent);
        }
        Ok(T::canon(borrow))
    }

    /// A left-recursive chain of binary operators, casts and calls.
    pub fn chain(&mut self, node: NodeId, expect: Expect) -> TResult<T> {
        let ast = self.ast;
        // A destructuring assignment types its assignee's leaves.
        if let Some((left, right)) = super::destructure::destructures(ast, node) {
            return self.destructure(node, left, right);
        }
        let mut spine = vec![node];
        let mut cast_targets: Vec<(NodeId, T)> = Vec::new();
        let mut base = node;
        while let Some(head) = walk::chain_head(ast, base) {
            if let Kind::Cast { ty: ty_node, .. } = ast.node(base).kind {
                let target = self.annotation(ty_node)?;
                cast_targets.push((base, target));
            }
            match ast.node(base).kind {
                Kind::Binary { .. }
                | Kind::Cast { .. }
                | Kind::Call { .. }
                | Kind::Field { .. }
                | Kind::Index { .. }
                | Kind::MethodCall(_)
                | Kind::GenericMethodCall { .. }
                | Kind::Unary {
                    op: UnOp::Try | UnOp::Await,
                    ..
                } => {}
                _ => return Err(self.error(base, UNSUPPORTED)),
            }
            spine.push(head);
            base = head;
        }
        let base = spine.pop().expect("the chain's head");
        let innermost = *spine.last().expect("a chain node");
        let base_expect = match ast.node(innermost).kind {
            Kind::Binary {
                op: BinOp::And | BinOp::Or,
                ..
            } => Expect::Has(T::canon(ty::BOOL)),
            Kind::Cast { .. } => Expect::Cast(cast_targets.last().expect("a cast target").1),
            _ => Expect::None,
        };
        let old = std::mem::replace(&mut self.div, false);
        let outer_dead = self.dead;
        self.dead |= old;
        // A call's goals start with its callee's (or receiver's) typing.
        let mut head_mark = self.inf.goal_serial;
        let mut head_projections = self.inf.projections.len();
        // The semantic view's callee path ([`Body::listed_value`]).
        let callee =
            match self.cx.semantics && matches!(ast.node(innermost).kind, Kind::Call { .. }) {
                true => {
                    let mut path = base;
                    while let Kind::Group(inner) = ast.node(path).kind {
                        path = inner;
                    }
                    Some(path.index() as u32)
                }
                false => None,
            };
        let outer = std::mem::replace(&mut self.sem.callee, callee);
        let typed = self.expr(base, base_expect);
        self.sem.callee = outer;
        let mut t = typed?;
        let mut head = base;
        // Union field accesses waiting for the steps above them.
        let mut unions: Vec<NodeId> = Vec::new();
        while let Some(step) = spine.pop() {
            let step_mark = self.inf.goal_serial;
            let step_projections = self.inf.projections.len();
            let cast = match ast.node(step).kind {
                Kind::Cast { .. } => {
                    let (at, target) = cast_targets.pop().expect("the step's target");
                    debug_assert_eq!(at, step);
                    target
                }
                _ => t,
            };
            let expect = if step == node { expect } else { Expect::None };
            let outer = std::mem::replace(&mut self.arg_mark, head_mark);
            self.head_projections = head_projections;
            self.places.field_step = (false, false);
            let stepped = self.chain_step(step, head, t, expect, cast);
            self.arg_mark = outer;
            t = stepped?;
            let field_step = std::mem::take(&mut self.places.field_step);
            if field_step.0 || !unions.is_empty() {
                self.union_step(node, step, &spine, field_step, &mut unions);
            }
            head_mark = step_mark;
            head_projections = step_projections;
            self.record(step, t);
            if self.is_never(t) {
                self.div = true;
            }
            head = step;
        }
        // Accesses through union fields to the top of a raw address
        // operand read nothing.
        if self.place_context(node, &[]) != PlaceContext::Raw {
            for access in unions {
                self.unsafe_op(access, super::foreign::UNION_FIELD);
            }
        }
        self.div |= old;
        self.dead = outer_dead;
        Ok(t)
    }

    /// Decides the union field accesses of a chain at typed `step`, whose
    /// outer steps are `outer` (rustc's THIR `check_unsafety`): a union
    /// field access reads unless it is part of an assignment's place
    /// reached through fields only (`assignment_info`: `u.s.x = 7`, not
    /// `u.a[0] = 7`, `u.r.x = 7` through a reference, or `u.x += 7`), or
    /// of a raw address operand reached through union fields only (`&raw
    /// const u.x`, not `&raw const u.s.x`). Pending accesses below a step
    /// that reads its base are reported; an assignment's place's are
    /// permitted.
    fn union_step(
        &mut self,
        top: NodeId,
        step: NodeId,
        outer: &[NodeId],
        (union, derefed): (bool, bool),
        unions: &mut Vec<NodeId>,
    ) {
        let context = self.place_context(top, outer);
        let keeps = match self.ast.node(step).kind {
            Kind::Binary {
                op: BinOp::Assign, ..
            } => {
                unions.clear();
                return;
            }
            Kind::Field { .. } => {
                !derefed
                    && match context {
                        PlaceContext::Write => true,
                        PlaceContext::Raw => union,
                        PlaceContext::Read => false,
                    }
            }
            _ => false,
        };
        if !keeps {
            for access in std::mem::take(unions) {
                self.unsafe_op(access, super::foreign::UNION_FIELD);
            }
        }
        if union {
            match context {
                PlaceContext::Read => self.unsafe_op(step, super::foreign::UNION_FIELD),
                _ => unions.push(step),
            }
        }
    }

    /// How the value of the chain step under the steps `outer` (of the
    /// chain topped by `top`) is used: as the place an assignment writes
    /// through fields, as a raw address operand through fields, or read.
    fn place_context(&self, top: NodeId, outer: &[NodeId]) -> PlaceContext {
        for &parent in outer.iter().rev() {
            match self.ast.node(parent).kind {
                Kind::Field { .. } => continue,
                Kind::Binary {
                    op: BinOp::Assign, ..
                } => return PlaceContext::Write,
                _ => return PlaceContext::Read,
            }
        }
        if self.places.raw_place == top.index() {
            PlaceContext::Raw
        } else {
            PlaceContext::Read
        }
    }

    /// One step of [`Body::chain`] over its typed `head` (`cast` is a
    /// cast step's target). The outermost call sees the chain's
    /// expectation (`expect`); a call's arguments see the goals from its
    /// callee's on ([`Body::arg_mark`]).
    fn chain_step(
        &mut self,
        step: NodeId,
        head: NodeId,
        t: T,
        expect: Expect,
        cast: T,
    ) -> TResult<T> {
        let ast = self.ast;
        let result = match ast.node(step).kind {
            Kind::Binary { op, right, .. } => return self.binary(step, op, head, t, right),
            Kind::Cast { .. } => return self.cast(step, head, t, cast),
            Kind::Call { args, .. } => self.call(step, head, t, args, expect)?,
            Kind::Field { name, .. } => return self.field(step, t, name),
            Kind::Index { index, .. } => return self.index(step, t, index),
            Kind::Unary {
                op: UnOp::Await, ..
            } => return self.await_step(step, t),
            Kind::Unary { .. } => return self.try_step(step, t),
            Kind::MethodCall(id) => {
                let m = *ast.method(id);
                self.call_expect = match expect {
                    Expect::Has(e) => Some(e),
                    _ => None,
                };
                self.method_call(step, t, m.name, None, m.args)?
            }
            Kind::GenericMethodCall { method, args, .. } => {
                // `method` is the applied name `f::<..>`.
                let base = match ast.node(method).kind {
                    Kind::Applied { base, .. } => base,
                    _ => method,
                };
                let name = match ast.node(base).kind {
                    Kind::MethodName { name } => name,
                    _ => ast.node(base).span,
                };
                self.call_expect = match expect {
                    Expect::Has(e) => Some(e),
                    _ => None,
                };
                self.method_call(step, t, name, Some(method), args)?
            }
            _ => unreachable!("chain steps are checked above"),
        };
        // A call's own pending projection result fails before a goal of its
        // pass ([`Body::failed_projection`]).
        if let Some(at) = self.own_projection(result) {
            self.result_projections.push(at);
        }
        Ok(result)
    }

    fn binary(
        &mut self,
        node: NodeId,
        op: BinOp,
        left: NodeId,
        tl: T,
        right: NodeId,
    ) -> TResult<T> {
        use BinOp::*;
        let bool_t = T::canon(ty::BOOL);
        match op {
            Assign => self.assign(node, left, tl, right),
            AddAssign | SubAssign | MulAssign | DivAssign | RemAssign | BitXorAssign
            | BitAndAssign | BitOrAssign | ShlAssign | ShrAssign => {
                self.compound(node, op, left, tl, right)
            }
            And | Or => {
                self.coerce(left, tl, bool_t)?;
                let left_div = self.div;
                self.expr_coerce(right, bool_t)?;
                self.div = left_div;
                self.fact(
                    node,
                    PFact::Binary {
                        op,
                        left: bool_t,
                        right: bool_t,
                    },
                );
                Ok(bool_t)
            }
            // An operand that is not a primitive calls its published
            // operator trait's method ([`super::opcall`]). A source core's
            // own operator trait first ([`Body::source_overload`]; a path
            // naming `Div` publishes the library's in a `no_core` crate
            // too).
            _ if let Some(lang) = crate::names::library::op_index(op)
                && let Some(member) = self.source_overload(lang, &[tl])? =>
            {
                let (tr, result) = self.source_operator_call(node, member, tl, right, 0)?;
                self.relate_numbers(node, op, (tl, tr), Some(result))?;
                Ok(result)
            }
            _ if let Some(t) = self.overloaded_binop(op, tl) => {
                self.overloaded_binary(node, t, tl, right)
            }
            // A comparison of a non-primitive operand calls its comparison
            // trait's method; the builtin one's right operand is typed
            // already.
            _ if op.is_comparison() && !self.is_raw_pointer(tl) => {
                match self.comparison(node, op, tl, right)? {
                    Some(t) => Ok(t),
                    None => {
                        self.check_class(node, tl, OpClass::Comparable, Operator::Binary)?;
                        let tr = tl;
                        let operator = super::opcall::comparison_method(op);
                        self.view_operator(node, operator, &[tl, tr], &[false; 2]);
                        self.fact(
                            node,
                            PFact::Binary {
                                op,
                                left: tl,
                                right: tr,
                            },
                        );
                        Ok(bool_t)
                    }
                }
            }
            Shl | Shr => {
                let tr = self.expr(right, Expect::None)?;
                let lang = crate::names::library::op_index(op).unwrap_or(0);
                if let Some(member) = self.source_overload(lang, &[tl, tr])? {
                    return self.source_operator_over(node, op, member, (tl, tr));
                }
                if let Some(t) = self.overloaded_right(op, tr) {
                    return self.primitive_binary(node, op, t, (tl, tr));
                }
                self.source_operator(node, lang)?;
                self.shift_operands(node, tl, tr)?;
                self.view_operator(node, (lang, SOURCE_LANGS[lang]), &[tl, tr], &[]);
                self.fact(
                    node,
                    PFact::Binary {
                        op,
                        left: tl,
                        right: tr,
                    },
                );
                Ok(tl)
            }
            // A raw pointer's comparison coerces its right operand to the
            // left's type ([`Body::raw_coercion`]).
            _ if op.is_comparison() && self.is_raw_pointer(tl) => {
                self.expr_coerce(right, tl)?;
                self.source_operator(node, super::opcall::comparison_lang(op))?;
                self.fact(
                    node,
                    PFact::Binary {
                        op,
                        left: tl,
                        right: tl,
                    },
                );
                Ok(bool_t)
            }
            _ => {
                let tr = self.expr(right, Expect::None)?;
                if let Some(lang) = crate::names::library::op_index(op) {
                    // A source core's right operand a primitive's impl
                    // takes (`a + b` for `b: &u32`).
                    if let Some(member) = self.source_overload(lang, &[tl, tr])? {
                        return self.source_operator_over(node, op, member, (tl, tr));
                    }
                    if let Some(t) = self.overloaded_right(op, tr) {
                        return self.primitive_binary(node, op, t, (tl, tr));
                    }
                    self.source_operator(node, lang)?;
                }
                if let Err(e) = self.meet_operands(node, tl, tr) {
                    let lang = crate::names::library::op_index(op).unwrap_or(0);
                    return Err(self.unmet_operands(e, (lang, SOURCE_LANGS[lang]), &[tl, tr]));
                }
                if matches!(op, Div | Rem) {
                    self.note_operand_constant(left);
                    self.note_operand_constant(right);
                }
                self.check_class(node, tl, binary_class(op), Operator::Binary)?;
                if let Some(lang) = crate::names::library::op_index(op) {
                    self.view_operator(node, (lang, SOURCE_LANGS[lang]), &[tl, tr], &[]);
                }
                self.fact(
                    node,
                    PFact::Binary {
                        op,
                        left: tl,
                        right: tr,
                    },
                );
                Ok(if op.is_comparison() { bool_t } else { tl })
            }
        }
    }

    fn shift_operands(&mut self, node: NodeId, tl: T, tr: T) -> TResult<()> {
        // A left operand no builtin shift takes is not a scalar
        // ([`Body::check_class`]).
        if !matches!(
            self.view(tl),
            View::Prim | View::Never | View::Var(_) | View::Pointer(..)
        ) {
            return Err(self.error(node, super::refcast::NOT_SCALAR));
        }
        let left = self.inf.new_var(VarKind::Int);
        self.unify(node, tl, left)?;
        let right = self.inf.new_var(VarKind::Int);
        self.unify(node, tr, right)
    }

    fn assign(&mut self, node: NodeId, place: NodeId, tp: T, value: NodeId) -> TResult<T> {
        let def = self.local_place(place)?;
        if !self.place_calls_empty() {
            self.index_mutably(place)?;
        }
        let known = matches!(self.view(tp), View::Adt(..)).then(|| self.ungrouped(value));
        let goals = self.inf.goal_serial;
        let outer = std::mem::replace(&mut self.sem.assigned, known);
        let tv = self.expr(value, Expect::Has(tp));
        self.sem.assigned = outer;
        let tv = tv.map_err(|e| self.assignment_error(e, (node, place), (value, tp), true))?;
        let never = self.is_never(tv);
        self.sem.argument = self.cx.semantics.then(|| Arguments {
            assigned: true,
            ..Arguments::default()
        });
        let coerced = self.coerce(value, tv, tp);
        self.sem.argument = None;
        coerced.map_err(|e| self.assignment_error(e, (node, place), (value, tp), false))?;
        self.decide_stored(tp, goals)?;
        self.fact(
            node,
            PFact::Assign {
                def,
                op: None,
                left: tp,
                right: tp,
            },
        );
        Ok(T::canon(if never { ty::NEVER } else { ty::UNIT }))
    }

    fn compound(
        &mut self,
        node: NodeId,
        op: BinOp,
        place: NodeId,
        tp: T,
        value: NodeId,
    ) -> TResult<T> {
        let def = self.local_place(place)?;
        if !self.place_calls_empty() {
            self.index_mutably(place)?;
        }
        // A source core's place that is not a primitive selects its
        // method before its value is typed
        // ([`Body::source_operator_call`]).
        let lang = crate::names::library::assign_index(op);
        if let Some(lang) = lang
            && let Some(member) = self.source_overload(super::opcall::LANG_ASSIGN + lang, &[tp])?
        {
            self.source_operator(node, super::opcall::LANG_ASSIGN + lang)?;
            let (tv, _) = self.source_operator_call(node, member, tp, value, 2)?;
            self.fact(
                node,
                PFact::Assign {
                    def,
                    op: op.compound_base(),
                    left: tp,
                    right: tv,
                },
            );
            return Ok(T::canon(ty::UNIT));
        }
        let tv = self.expr(value, Expect::None)?;
        let mut member = None;
        if let Some(lang) = lang {
            self.source_operator(node, super::opcall::LANG_ASSIGN + lang)?;
            // A source core's operands either of which is not a primitive
            // ([`Body::source_overload`]).
            member = self.source_overload(super::opcall::LANG_ASSIGN + lang, &[tp, tv])?;
        }
        // A place of a type an operator trait overloads calls the
        // trait's method on its mutable autoref.
        if member.is_none() {
            member = self
                .overloaded_assign(node, op, tp, tv)?
                .map(|t| (t.def, t.method));
        }
        if let Some(member) = member {
            self.push_member_goal(node, member.0, vec![tp, tv], None);
            self.source_operator_result(node, member.1, (tp, tv), 2)?;
            self.relate_numbers(node, op, (tp, tv), None)?;
            self.fact(
                node,
                PFact::Assign {
                    def,
                    op: op.compound_base(),
                    left: tp,
                    right: tv,
                },
            );
            return Ok(T::canon(ty::UNIT));
        }
        // rustc's `check_binop_assign`: an operand still a type variable
        // (not an integer or float one) keeps the overloaded call of the
        // operator trait's method, which the reference lowers as the
        // library method's instance (`erased-callables/borrowed-fn-mut`:
        // `sum += value` for a closure input inferred later). A pending
        // projection's variable normalizes first, as rustc's
        // `resolve_vars_with_obligations` does
        // (`premise-results/filter-map-struct`: `t += x` for `x:
        // S::Item`, `S: Source<Item = i64>`, is builtin).
        let projected = |b: &mut Self, t: T| b.is_type_var(t) && b.inf.pending_projection_var(t);
        if (projected(self, tp) || projected(self, tv)) && self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        // So is one whose right operand is a reference (`s += &v` is
        // `<u8 as AddAssign<&u8>>::add_assign`, the reference's; `s +=
        // &mut v` has no implementation).
        let by_ref = matches!(self.view(tv), View::Reference(..));
        if self.is_type_var(tp) || self.is_type_var(tv) || by_ref {
            // Its operands meet as typing ends (rustc's `u32:
            // SubAssign<?R>` stays ambiguous between two impls), so a
            // later compound assignment of the same operand is overloaded
            // too (`s -= v; s *= v`).
            self.compounds.push((node, op, tp, tv));
            self.assign_method(node, op, tp, tv);
        } else {
            self.compound_operands(node, op, tp, tv)?;
            if let Some(lang) = lang {
                let lang = super::opcall::LANG_ASSIGN + lang;
                self.view_operator(node, (lang, SOURCE_LANGS[lang]), &[tp, tv], &[true]);
            }
        }
        self.fact(
            node,
            PFact::Assign {
                def,
                op: op.compound_base(),
                left: tp,
                right: tv,
            },
        );
        Ok(T::canon(ty::UNIT))
    }

    /// Meets the deferred operands of overloaded compound assignments.
    /// Operands the builtin rule rejects (`u8 += u16`, `bool += bool`)
    /// have no `XAssign` implementation: the reference's trait obligation
    /// at the operator (rustc E0277, E0368). A shared reference right
    /// operand meets the rule as its referent (the library's `impl
    /// AddAssign<&u8> for u8`).
    pub(super) fn settle_compounds(&mut self) -> TResult<()> {
        for (node, op, tp, tv) in std::mem::take(&mut self.compounds) {
            let tv = match self.view(tv) {
                View::Reference(false, _, referent) => referent,
                _ => tv,
            };
            if self.compound_operands(node, op, tp, tv).is_err() {
                return Err(self.error(node, super::solve::UNPROVED));
            }
        }
        Ok(())
    }

    /// The builtin operator's operand rules of compound assignment
    /// `node`: a shift's operands are integers, another's are one type of
    /// the operator's class.
    fn compound_operands(&mut self, node: NodeId, op: BinOp, tp: T, tv: T) -> TResult<()> {
        use BinOp::*;
        let base = op.compound_base().unwrap_or(op);
        match base {
            Shl | Shr => self.shift_operands(node, tp, tv),
            _ => {
                self.meet_operands(node, tp, tv)?;
                let class = match base {
                    BitAnd | BitOr | BitXor => OpClass::Logical,
                    _ => OpClass::Numeric,
                };
                self.check_class(node, tp, class, Operator::Compound)
            }
        }
    }

    /// Equates the operands of a builtin operator, a guess where one is
    /// still unknown.
    pub(super) fn meet_operands(&mut self, node: NodeId, left: T, right: T) -> TResult<()> {
        let open = self.is_type_var(left) || self.is_type_var(right);
        self.unify(node, left, right)?;
        if open {
            self.inf.guess(left);
        }
        Ok(())
    }

    /// Whether `t` is still a general type variable.
    pub(super) fn is_type_var(&mut self, t: T) -> bool {
        matches!(self.view(t), View::Var(var) if self.inf.var_kind(var) == VarKind::General)
    }

    /// Records overloaded compound assignment `node` as the call of its
    /// operator trait's method `x_assign(&mut left, right)`: the callee
    /// (a function item over `[left, right]`, its signature's receiver
    /// lifetime late-bound) and the call's signature, its receiver an
    /// autoref of the left operand (the reference's types view: `call`).
    fn assign_method(&mut self, node: NodeId, op: BinOp, left: T, right: T) {
        let Some(index) = crate::names::library::assign_index(op) else {
            return;
        };
        let method = self.cx.k.library.assign_method(index);
        if method == crate::names::NONE {
            return;
        }
        let unit = T::canon(ty::UNIT);
        let declared = self.reference(true, super::ty::Region::bound(0, 0), left);
        let sig = self.inf.function(1, &[declared, right], unit, false);
        let callee = self
            .inf
            .fn_item(method, sig, super::ty::List::EMPTY, &[left, right]);
        let region = self.fresh_region(node, "call-argument");
        let receiver = self.reference(true, region, left);
        let signature = self.inf.function(0, &[receiver, right], unit, false);
        self.fact(node, PFact::Call { signature });
        self.fact(
            node,
            PFact::Method {
                callee,
                derefs: 0,
                borrow: 2,
                unsize: false,
            },
        );
    }

    fn cast(&mut self, node: NodeId, value: NodeId, tv: T, target: T) -> TResult<T> {
        // A `!null` pattern type casts as its base, which stores it (the
        // reference's; `c3`, `e3`); a range one is no scalar (`r15`).
        let tv = match self.view(tv) {
            View::Pattern(base, super::ty::NOT_NULL) => base,
            _ => tv,
        };
        // An operand that is a pending projection's own value (a call's
        // `I::Output`, a binding annotated with one; not a `let` copy,
        // tuple field or argument) is checked as typing ends
        // ([`Body::projection_casts`]).
        if let Some(at) = self.own_projection(tv) {
            self.projection_casts.push((node, at, tv));
        }
        match self.is_open_cast(tv, target) {
            true => self.open_casts.push((node, value, tv, target)),
            false => self.check_cast(node, value, tv, target)?,
        }
        self.fact(node, PFact::Cast { source: tv, target });
        Ok(target)
    }

    /// Checks the cast `node` of operand `value`, a `tv`, to `target`, and
    /// selects the coercion it is.
    pub(super) fn check_cast(
        &mut self,
        node: NodeId,
        value: NodeId,
        tv: T,
        target: T,
    ) -> TResult<()> {
        // A function item cast to another target than a function pointer
        // is classified with the other pointer casts
        // ([`super::ptrcast`]). A C-ABI item casts only to a pointer of
        // its own convention, variadic or not, and an unsafe one only to
        // an unsafe pointer; a safe item casts to an `unsafe` pointer as
        // rustc's reification does (the reference rejects that cast).
        if let View::FnItem(def, sig, _) = self.view(tv)
            && matches!(self.view(target), View::Function { .. })
        {
            if self.cx.c_abi.contains_key(&def)
                && let (
                    View::Function {
                        c_abi: from,
                        is_unsafe: from_unsafe,
                        ..
                    },
                    View::Function {
                        c_abi: to,
                        is_unsafe: to_unsafe,
                        ..
                    },
                ) = (self.view(sig), self.view(target))
                && (from != to || from_unsafe && !to_unsafe)
            {
                return Err(self.error(node, super::INCOMPATIBLE));
            }
            let sig = match self.view(target) {
                View::Function {
                    is_unsafe: true, ..
                } => self.inf.as_unsafe(sig, &mut self.cx.out.types),
                _ => sig,
            };
            self.unify(value, sig, target)?;
            if self.cx.semantics {
                self.sem.casts.push((node, tv, sig));
            }
        }
        // A reference or raw pointer cast to a raw pointer is that
        // coercion's ([`Body::pointer_coercion`]).
        if let (View::Reference(m1, _, x) | View::Pointer(m1, x), View::Pointer(m2, y)) =
            (self.view(tv), self.view(target))
        {
            let reference = matches!(self.view(tv), View::Reference(..));
            if reference {
                self.pointer_borrow(tv);
            }
            if self.has_vars(y) {
                self.coercion_casts.push((value, x, y));
            }
            let unsize = self.unsizes(x, y) || self.tail_unsizing(x, y).is_some();
            self.pointer_coercion(
                self.ungrouped(value),
                tv,
                (reference, reference && m1, unsize),
                ((m2, x), target),
            );
        }
        // A closure cast to a function pointer is its coercion.
        if let (View::Closure(id), View::Function { is_unsafe, .. }) =
            (self.view(tv), self.view(target))
        {
            self.closure_pointer(value, (id, tv), target, is_unsafe)?;
        }
        // A function pointer as another is the operand's coercion: the same
        // signature, by subtyping, or a safe pointer as an `unsafe` one.
        if let (View::Function { .. }, View::Function { is_unsafe, .. }) =
            (self.view(tv), self.view(target))
        {
            let from = match is_unsafe {
                true => self.inf.as_unsafe(tv, &mut self.cx.out.types),
                false => tv,
            };
            if !self.referents_unify(from, target) {
                return Err(self.error(node, super::body::CAST));
            }
            return self.coerce(super::refcast::cast_operand(self.ast, value), tv, target);
        }
        // An array as its own type is the coercion of the operand
        // (`arrays/array-identity-cast`).
        let array = |view| matches!(view, View::Array(..) | View::ArrayN(..));
        if array(self.view(tv)) && array(self.view(target)) {
            if !self.referents_unify(tv, target) {
                return Err(self.error(node, super::body::CAST));
            }
            return self.coerce(super::refcast::cast_operand(self.ast, value), tv, target);
        }
        // A value as its own type is that coercion, which decides what
        // either leaves open.
        if self.same_structure(tv, target) {
            return self.unify(value, tv, target);
        }
        // A reference as a reference is a selected coercion of the
        // operand (`casts/reference-unsizing`, `nominal-reference`).
        if let (View::Reference(..), View::Reference(..)) = (self.view(tv), self.view(target)) {
            self.reference_cast(node, value, tv, target)?;
        } else if !self.struct_cast(value, tv, target)? {
            self.object_cast(value, tv, target)?;
        }
        Ok(())
    }

    /// Notes argument type `value` of a call of a `generic` item: in a
    /// body whose function binds late-bound regions the reference interns
    /// a known one without references as it types it (`fn t(a: &u32)`
    /// lists `g((1u8, 2u16))`'s tuple before the body's earlier array,
    /// `write(&raw mut *b, read(&raw const *a))` both pointers before
    /// `write`'s item; `fn t(a: u32)` and `&'static u32` in writeback
    /// order). An instance's typing keeps writeback order, so the table
    /// does; the view lists it earlier ([`Body::list_eager_args`]).
    fn note_eager_arg(&mut self, generic: bool, value: T) {
        if generic
            && self.cx.semantics
            && value.as_canon().is_none()
            && self.binds_late_regions()
            && !self.inf.holds_reference(value, &self.cx.out.types)
            && !self.has_vars(value)
        {
            self.sem
                .eager_args
                .push((self.cx.out.types.len() as u32, value));
        }
    }

    /// Whether the first argument of a call of item `callee`, of type
    /// `value`, selects it: the semantic view interns the callee there,
    /// before the later arguments and what its predicates' impls open. It
    /// does for a borrowed instance of a generic aggregate that decides
    /// every argument of an item with a trait predicate (`need(a)` for `fn
    /// need<T: P>(x: T)` and `a: &G<u8>`, not `&u8` nor `T: Copy`).
    fn commits_callee(&mut self, callee: T, value: T) -> bool {
        let (View::FnItem(def, ..), View::Reference(_, _, referent)) =
            (self.view(callee), self.view(value))
        else {
            return false;
        };
        let instance = match self.view(referent) {
            View::Adt(adt, _) => !self.cx.params_of(adt).is_empty(),
            _ => false,
        };
        instance
            && self.cx.k.defs[def as usize].kind == DefKind::Function
            && (self.cx.out.traits.member_of.contains_key(&def) || self.cx.has_use_preds(def))
            && !self.has_vars(callee)
    }

    /// Whether the body's own function binds late-bound regions (`fn
    /// t(a: &u32)`).
    fn binds_late_regions(&self) -> bool {
        let types = &self.cx.out.types;
        // A constant's body may be typed before its item has a type.
        let ty = self.cx.out.def_ty.get(self.def as usize).copied();
        match ty.filter(|&t| t != NONE).map(|t| types.kind(t)) {
            Some(TyKind::FnItem { sig, .. }) => {
                matches!(types.kind(sig), TyKind::Function { binders: 1.., .. })
            }
            _ => false,
        }
    }

    /// Records item call `node` (callee `head`) as late when its
    /// instantiated `signature`'s result names a region its call created
    /// (from `first`): its node resolves after the callee's
    /// ([`Body::write_nodes`]).
    fn note_late_call(&mut self, node: NodeId, head: NodeId, signature: T, first: u32) {
        let View::Function { result, .. } = self.view(signature) else {
            return;
        };
        let mut regions = Vec::new();
        self.inf
            .regions_in(result, &self.cx.out.types, &mut regions);
        // A pending opaque application the instantiation made names them
        // in its lifetime arguments (`shared-method-input`: `<u8 as
        // A>::f(&n)`'s `opaque2<'3, ?T>`).
        let types = &self.cx.out.types;
        for e in &self.inf.opaques {
            regions.extend(
                types
                    .list(e.2)
                    .iter()
                    .map(|&raw| super::ty::Region::from_raw(raw)),
            );
        }
        // A parked one only when its regions may be the call's.
        if self.inf.parked_region >= first {
            for e in self.inf.parked.values() {
                regions.extend(
                    types
                        .list(e.2)
                        .iter()
                        .map(|&raw| super::ty::Region::from_raw(raw)),
                );
            }
        }
        let last = self.cx.next_region;
        if regions
            .iter()
            .any(|r| r.as_var().is_some_and(|v| v >= first && v < last))
        {
            self.sem.late_calls.insert(node.index(), head.index());
        }
    }

    /// Settles callee `callee` of call `node` before its signature is
    /// read: its pending projection normalized, the pending goals
    /// progressed while it is unknown.
    fn settle_callee(&mut self, node: NodeId, callee: T) -> TResult<()> {
        // A callee of a pending projection type (a field `T::Out` that is
        // a function pointer) normalizes first (`function-pointer`). So
        // does one behind references (`let f = &t.g(); f(2)`), and an
        // object whose signature has one (a field `Box<dyn Fn(&u8,
        // T::Out)>`).
        if self.inf.has_projection_work() {
            let behind = self.behind_callee(callee).map_or(callee, |(t, _)| t);
            let open = match self.view(behind) {
                View::Var(_) => true,
                _ => {
                    let behind = self.inf.shallow(behind);
                    matches!(self.inf.local_shape(behind), Some(Shape::Dynamic { .. }))
                }
            };
            if open {
                self.normalize_projections()?;
            }
        }
        // A callee still unknown progresses the pending goals and
        // where-clause picks, as a structural base does (rustc resolves
        // it structurally; `let v = t.value(); v(&3)` for `T:
        // Read<fn(&u8)->u8>`). So does an opaque result over pending
        // arguments (`callable-results/direct-opaque`: `wrap(f)()`'s `T`
        // from `F`'s callable output).
        let open = match self.inf.local_opaque(callee) {
            Some((_, _, targs)) => targs.into_iter().any(|t| self.has_vars(t)),
            None => false,
        };
        if (open || matches!(self.view(callee), View::Var(_))) && self.has_pending_work() {
            self.progress_pending()?;
        }
        // A callee whose projection is still pending, even one a
        // coercion bound, has no known signature.
        if self.inf.is_var(callee) && self.pending_projection(callee) {
            self.normalize_projections()?;
            if self.pending_projection(callee) {
                return Err(self.open_use(node, callee, NO_SIGNATURE));
            }
        }
        // A comptime function's runtime call.
        if let View::FnItem(def, ..) = self.view(callee) {
            self.check_comptime_call(node, def);
        }
        Ok(())
    }

    fn call(
        &mut self,
        node: NodeId,
        head: NodeId,
        callee: T,
        args: ListId,
        expect: Expect,
    ) -> TResult<T> {
        let head_projections = self.head_projections;
        let given = self.projecting_arguments(callee);
        self.settle_callee(node, callee)?;
        // A parenthesized callee's path keys the proofs its use left
        // pending (`(f::<u8>)(&x)` proves `f`'s listed predicates as
        // `f::<u8>(&x)` does).
        let mut path = head;
        while let Kind::Group(inner) = self.ast.node(path).kind {
            path = inner;
        }
        let (signature, kind) = self.callee_signature((node, head, path), callee, args)?;
        let CalleeKind {
            generic,
            ctor,
            member_open,
            callable,
            callable_bound,
            closure,
            place,
            stepped,
            ctor_goals,
        } = kind;
        let place = place.unwrap_or(callee);
        let declared = signature;
        // The projections a path's instantiation brought normalize at the
        // path, before the call's late-bound regions are created
        // (`specialization/semantics/late-before-early`: the quantified
        // proof's regions, then the `call-argument` one). So are the callee's
        // listed predicates then ([`Body::listed_proofs`]: `<u8 as
        // A<'1>>::Out`'s `inference` region before the `call-argument` one).
        if self.cx.semantics && self.inf.binders(signature, &self.cx.out.types) > 0 {
            if self.inf.has_projection_work() && self.sem.proof_sigs.contains_key(&path.index()) {
                self.normalize_projections()?;
            }
            self.listed_proofs(path, false)?;
        }
        let first = self.cx.next_region;
        let expected = match self.trait_member_callee(callee) {
            true => self.expected_late(signature, expect),
            false => None,
        };
        // A callable bound's call is the view's overloaded call
        // ([`Body::callable_open`]).
        let opened = callable_bound.and_then(|c| self.callable_open(node, head, c));
        let receiver_view = opened.and_then(|o| o.1);
        let signature = match opened {
            Some((sig, _)) => sig,
            None => expected.unwrap_or_else(|| self.instantiate_call(node, signature)),
        };
        if self.cx.semantics
            && self.cx.next_region > first
            && matches!(self.view(callee), View::FnItem(..))
        {
            self.note_late_call(node, head, signature, first);
            self.open_template(callee, first);
        }
        let item = self.open_call_item((node, path), head_projections, callee, signature);
        self.call_family_proofs(node, declared, signature);
        let (callee, declared) = item.map_or((callee, declared), |item| (item, signature));
        // Projections the instantiation closed normalize before the
        // arguments coerce (rustc normalizes a value path's signature when
        // its inputs are known: `f::<u8>(&x)` for `x: <T as A>::Out`
        // reborrows into the normal form), the callee's listed
        // predicates are proved after them.
        let work = self.inf.has_projection_work();
        if work {
            // (The view lists an earlier expression's as the body ends.)
            self.sem.earlier = head_projections as u32;
            let settled = self.normalize_projections();
            self.sem.earlier = 0;
            settled?;
        }
        self.listed_proofs(path, false)?;
        if work {
            // The semantic view interns a signature they closed then
            // (`inspection/members`: `f::<U>`'s `fn(u16) -> u16` before
            // the items' writeback), its late-bound form first
            // (`overrides/late-reference`: `for<'a> fn(&'a u16) -> &'a
            // u16`, then `fn(&'1 u16) -> &'1 u16`).
            if self.cx.semantics {
                if declared != signature {
                    let _ = self.complete(declared);
                }
                let _ = self.complete(signature);
            }
        }
        // The pending where-clause picks' aliases; a path's callee
        // interns with its node, after what later statements intern
        // (`let v = T::value(t); v(&3)` interns `fn(&'4 u8) -> u8`
        // before `<T as Read<_>>::value`).
        let expected = if let (Expect::Has(e), View::Function { result, .. }) =
            (expect, self.view(signature))
        {
            Some((result, e))
        } else {
            None
        };
        let probed = self.probe_pins(node, expected);
        self.sem.picks.clear();
        if probed {
            self.inf.rollback();
        }
        let View::Function {
            params,
            result,
            is_unsafe,
            c_abi,
            ..
        } = self.view(signature)
        else {
            unreachable!("a signature");
        };
        // `ffi_unwind_calls` sees the callee before the arguments; the
        // call's unsafety follows them (reference order).
        self.ffi_unwind_call(node, callee, c_abi);
        if let Some((_, _, derefs)) = closure
            && self.cx.types_view
        {
            self.closure_borrow(node, derefs, place);
        }
        // A defining body's own opaque results.
        let result = self.defining_result(result, node);
        // A callable object's output is its binding's: the lifetimes it
        // names from outside the signature move out of its binder
        // (`erased-callables/captured-output`: `f()` for `f: &dyn Fn() ->
        // &'a u8` is the `&'a u8` the tail returns unreborrowed), and its
        // binder's own are the call's.
        let result = match (callable_bound, result.as_canon()) {
            (Some(c), Some(r)) if c.bound == u64::MAX => {
                let types = &mut self.cx.out.types;
                let count = match types.kind(c.sig) {
                    TyKind::Function { binders, .. } => usize::from(binders),
                    _ => 0,
                };
                let own = vec![super::ty::Region::AUTOREF; count];
                T::canon(types.open_binder(r, &own))
            }
            _ => result,
        };
        let types = &self.cx.out.types;
        let count = self.inf.child_count(params, types);
        let param_types: Vec<T> = (0..count)
            .map(|at| self.inf.child(params, types, at))
            .collect();
        let ast = self.ast;
        let args = ast.list(args);
        self.call_arity(node, c_abi, args.len(), param_types.len())?;
        if ctor && generic {
            self.ctor_aliases(node, expect);
        }
        let pointer = matches!(self.view(callee), View::Function { .. });
        let through = (pointer || callable.is_some()).then_some(result);
        let wf = self.begin_call_wf((node, head), (ctor_goals, given), expect, through);
        let mut expect = expect;
        match (expect, result.as_canon()) {
            // A trait member's only: a constructor, free function or
            // inherent method relates nothing so (`o12.rs` a trait
            // method; `dropck/gat-values/owned-drop`).
            (Expect::Has(e), Some(r)) if self.trait_member_callee(callee) => {
                let at = args.first().map_or(node, |&raw| NodeId::from_index(raw));
                self.alias_expectation(at, r, e);
            }
            // A generic constructor's inputs take the expectation under
            // the universal aliases.
            (Expect::Has(e), None) if ctor => {
                expect = Expect::Has(self.alias_inferred_expectation(node, result, e))
            }
            _ => {}
        }
        let (expected, object_hints) = match expect {
            Expect::Has(e) if generic || self.opens_inputs(result, closure.is_some()) => (
                self.decided_inputs((result, e), &param_types)?,
                std::mem::take(&mut self.object_hints),
            ),
            _ => (Vec::new(), Vec::new()),
        };
        self.list_expected_inputs((node, callee), ctor, expect);
        self.note_inputs((node, callee), &param_types, &expected);
        let brought = head_projections.min(self.inf.projections.len())..self.inf.projections.len();
        let own_projections = self.projections_in(brought.clone(), signature);
        let known = self.known_projections(&own_projections);
        let assumed_open = self.assumed_callee_goal(head) && self.has_vars(signature);
        let declared = match ctor {
            false => self.declared_projections(callee),
            true => (Vec::new(), false, false),
        };
        let projected = self.projects_result(callee);
        self.call_arguments(
            (node, path, (callee, signature)),
            args,
            &param_types,
            (&expected, &object_hints, (result, expect)),
            generic,
            &declared,
        )?;
        self.sem.projected_result = projected.then_some(node);
        self.note_open_result(path, result);
        let item = self.called_item(place);
        self.call_permitted(node, is_unsafe, item);
        if self.cx.semantics
            && !self.sem.site.paths.is_empty()
            && self.sem.site.paths.remove(&path.index()).is_some()
        {
            self.sem.site.results.insert(head.index(), callee);
        }
        // An ambiguous callable bound's goal the arguments decided
        // selects the signature now (rustc's `check_argument_types`
        // resolves the call's obligations before its result is used).
        if !self.ambiguous_calls.is_empty() && self.ambiguous_calls.contains_key(&node.index()) {
            self.progress_goals_for(result)?;
        }
        // Those the arguments decided, then a source negative impl's
        // refutation the reference reports now.
        self.listed_proofs(path, true)
            .and_then(|()| self.call_negative_evidence(self.arg_mark))?;
        // An item's declared result projections at the call (`q1`; a function
        // pointer's are proved as it opens). Each projection once per body.
        // Open applications the arguments closed first
        // ([`Body::closed_applications`]).
        let _ =
            (declared.1 && declared.2 && !self.sem.open_apps.is_empty() && !self.has_vars(result))
                .then(|| self.closed_applications());
        if declared.1
            && declared.2
            && let Some(result) = self.complete_known(result)
        {
            let mut once = std::mem::take(&mut self.sem.result_proofs);
            self.projection_rows_in(result, Some(&mut once));
            self.sem.result_proofs = once;
            self.note_normal_forms(result);
        }
        // The callee's projections the arguments completed are well
        // formed (`wrong-trait-argument`).
        if !own_projections.is_empty() {
            self.refuse_projections((&own_projections, &known), node)?;
        }
        let expected = match expect {
            Expect::Has(e) => Some((result, e)),
            _ => None,
        };
        self.note_open_projections(brought, &own_projections, expected);
        // A function pointer's signature was not checked well formed
        // under its own binder.
        if pointer
            && let Some(sig) = callee.as_canon()
            && !self.cx.pointer_wf(self.def, sig, self.file, node)?
        {
            return Err(self.error(node, super::declproof::NOMINAL_BODY));
        }
        self.end_call_wf(wf, (node, callee, signature), args, &param_types);
        // The semantic view interns a call's signature with its callee's
        // node type; a trait member's that the arguments decided under an
        // assumption, with its callee, here (the where-clause pick's
        // commit, `dispatch-borrowed-generic-self`: `A::f(x)` under `T: A`);
        // another callee's that they decided while its own goal of an
        // assumed trait waits, here without the callee, whose item follows
        // the goal's types (`trait-binder-prebound-outer`).
        let mut call_sig = signature;
        if member_open && !self.has_vars(callee) {
            let _ = self.complete(callee);
            let _ = self.complete(signature);
        } else if assumed_open && let Some(sig) = self.complete(signature) {
            call_sig = T::canon(sig);
        }
        if self.cx.semantics {
            self.sem.call_sigs.insert(head.index(), call_sig);
        }
        // A where-clause pick's trait arguments are its assumption's as
        // the call ends, as at a method call's ([`Body::call_pins`];
        // `let v = T::value();` for `T: Read<&'static u8>` meets `v`'s
        // `&'1 u8` there).
        self.call_pins()?;
        // A projected result its arguments decided.
        if self.inf.has_projection_work() {
            self.normalize_projections()?;
        }
        self.list_member_result(callee, result);
        // The callee's borrow: shared for `Fn`, mutable for `FnMut`, a
        // move for `FnOnce`.
        if let Some(callable) = callable {
            self.callable_fact(node, callable, receiver_view);
        }
        if let Some((id, _, derefs)) = closure {
            self.closure_call(node, id, derefs, place);
            self.placed_call(node, id, stepped);
        }
        // A pending opaque result over the arguments' types is now their
        // application, or a defining body's hidden variable, before the
        // call's consumer meets it (the reference: `f(n - 1, true)` in
        // `f<T>` is `f::<bool>`'s opaque type at the `if`,
        // `recursive-results/changed`; `f(n - 1, x)` is the hidden type).
        if self.inf.has_opaques() {
            self.settle_opaques()?;
        }
        self.fact(node, PFact::Call { signature });
        Ok(result)
    }

    /// The declared signature of call `node`'s `callee` (head `head`, the
    /// path `path` inside its parentheses): a function item's, a function
    /// pointer's, a closure's, or a callable bound's or object's through
    /// the callee's dereferences, with what the rest of the call needs of
    /// its kind ([`Body::call`]).
    fn callee_signature(
        &mut self,
        (node, head, path): (NodeId, NodeId, NodeId),
        callee: T,
        args: ListId,
    ) -> TResult<(T, CalleeKind)> {
        // An aggregate callee autoderefs through `Deref`.
        let (stepped, steps, implements) = self.callee_steps(node, callee)?;
        let mut kind = CalleeKind {
            closure: self.closure_callee(stepped),
            place: Some(stepped),
            stepped: !steps.is_empty(),
            ..CalleeKind::default()
        };
        let signature = match self.view(stepped) {
            _ if let Some((_, sig, _)) = kind.closure => sig,
            // A reference to a function item or pointer is dereferenced
            // to it (rustc's callee autoderef; `adjusted-places/
            // call-function`: `r()` for `r: &fn() -> u8`), as is an
            // aggregate's referent (`f(1)` for `f: Rc<fn(u8) -> u8>`).
            _ if let Some((sig, derefs, subject)) = self.pointer_callee(stepped, kind.stepped) => {
                kind.callable = Some((2, derefs, subject));
                if let View::FnItem(def, ..) = self.view(subject) {
                    self.held_signature(path, (def, subject));
                }
                sig
            }
            View::FnItem(def, sig, targs) => {
                kind.generic = self.inf.child_count(targs, &self.cx.out.types) != 0;
                if self.cx.out.value_ref(self.file, path) != Some(def) {
                    self.held_signature(path, (def, callee));
                }
                // A trait member whose `Self` the arguments decide under an
                // assumption of its trait ([`Body::call`]'s end).
                let assumed = match self.cx.out.traits.trait_of_member(def).map(|t| t.def) {
                    Some(t) if self.cx.semantics => self.env().iter().any(|a| a.def == t),
                    _ => false,
                };
                kind.member_open = assumed && self.has_vars(callee);
                kind.ctor = self.cx.k.defs[def as usize].kind == DefKind::Constructor;
                // The semantic view proves a constructor's predicates late
                // ([`Body::constructor_wf`]).
                if self.cx.semantics
                    && matches!(
                        self.cx.k.defs[def as usize].kind,
                        DefKind::Constructor | DefKind::Variant
                    )
                {
                    let own = (self.goals.iter().rev())
                        .take_while(|g| g.node == head)
                        .count();
                    kind.ctor_goals = Some(self.goals.split_off(self.goals.len() - own));
                }
                sig
            }
            View::Function { .. } => callee,
            // A value of a type parameter a callable bound of the body's
            // function makes callable (closure typing's `Fn` family). A
            // reference to one is dereferenced first (rustc skips a
            // reference callee's own step: `f: &mut F` calls `&mut *f`).
            View::Rigid | View::Reference(..) | View::Adt(..)
                if implements || !self.unboxed_adt(stepped) =>
            {
                let (sig, call, bound) =
                    self.value_callee(node, stepped, &steps, self.ast.list(args).len())?;
                (kind.callable, kind.callable_bound) = (Some(call), bound);
                sig
            }
            _ => return Err(self.not_callable(node, callee)),
        };
        Ok((signature, kind))
    }

    /// A callee `path` that does not name function item `def` (a local
    /// holding it, or a reference to it) has the signature of `item`
    /// normalized at the call for the region check; the item's path
    /// recorded its own.
    fn held_signature(&mut self, path: NodeId, (def, item): (u32, T)) {
        let ty = self.cx.out.def_ty[def as usize];
        let types = &self.cx.out.types;
        if !self.cx.semantics && (types.has_projections(ty) || types.has_trait_results(ty)) {
            self.region_signature(path, item);
        }
    }

    /// Checks the arguments of call `node` (its callee's path `path`)
    /// against the formal inputs `param_types`: each coerces to its
    /// `expected` input when the call's expectation gave one, else is
    /// hinted by its object, and the semantic view proves a formal input's
    /// `declared` projections as an argument meets it; then the variadic
    /// rest ([`Body::call`]). A closure's result may be stated by the
    /// call's own ([`Body::states_result`]), unless that is a projection,
    /// which relates no input to it.
    fn call_arguments(
        &mut self,
        (node, path, (callee, signature)): (NodeId, NodeId, (T, T)),
        args: &[u32],
        param_types: &[T],
        (expected, object_hints, (result, expect)): Hints<'_>,
        generic: bool,
        declared: &(Vec<bool>, bool, bool),
    ) -> TResult<()> {
        let ast = self.ast;
        let stated = match expect {
            Expect::Has(e)
                if result.as_canon().is_none() && !self.inf.is_own_projection_var(result) =>
            {
                Some((result, e))
            }
            _ => None,
        };
        let outer = std::mem::replace(&mut self.expected_result, stated);
        let arguments = self.sem.arguments;
        // A constructor called as an argument takes that call's side
        // (`impl-selection-recursive-siblings`: `S(x, y)` of `g(S(x, y))`).
        let constructs = matches!(self.view(callee), View::FnItem(def, ..)
            if self.cx.k.defs[def as usize].kind != DefKind::Function);
        let of = match self.sem.argument_of.take() {
            _ if !constructs => self.arguments_of(callee),
            Some((at, of)) if at == node => Arguments {
                receiver: false,
                ..of
            },
            _ => Arguments::default(),
        };
        // Closure arguments are checked after the others (rustc's
        // `check_argument_types`: `app(|h| h("xy"), &g)` knows `T` from
        // `&g` first).
        let member = self.trait_method_callee(callee);
        let open = self.cx.semantics && self.has_vars(callee);
        for at in argument_order(ast, &args[..args.len().min(param_types.len())]) {
            let (raw, param) = (args[at], param_types[at]);
            self.bound_inputs(member, param)?;
            self.called_member = member;
            let arg = self.site_item_argument(node, NodeId::from_index(raw));
            // A reference argument's reborrow knows its call
            // ([`Body::reborrow`]).
            let outer = std::mem::replace(
                &mut self.sem.site.arg_call,
                self.cx.semantics.then_some((node, path.index())),
            );
            self.sem.arguments = Arguments {
                receiver: at == 0 && of.receiver,
                ..of
            };
            let value = match expected.get(at).copied().flatten() {
                // The argument coerces to the expected input, which the
                // formal then equals (rustc's `check_argument_types`).
                Some(input) => {
                    self.note_open_referent(arg, input);
                    self.arg_coerce(arg, input, None)
                        .and_then(|value| self.unify(arg, param, input).map(|_| value))
                }
                None => {
                    self.hinted_arg((node, arg), param, object_hints.get(at).copied().flatten())
                }
            };
            self.sem.site.arg_call = outer;
            self.sem.arguments = arguments;
            let value = value?;
            if let Some((at, source)) = self.sem.proved_source.take()
                && at == arg
                && !declared.2
            {
                self.note_normal_forms(source);
            }
            self.note_eager_arg(generic, value);
            if at == 0 && open && self.commits_callee(callee, value) {
                let _ = self.complete(callee);
                let _ = self.complete(signature);
            }
            // The semantic view proves a formal input's declared
            // projections as an argument value meets it (none for `loop
            // {}`; `captured-result-generic`: none for a `Self` input).
            // An item's input a rigid same-shape coercion proved is not
            // proved again; a function pointer's is
            // (`callable-projections/free-function`).
            let proved = std::mem::take(&mut self.sem.formal_proved) && declared.2;
            if declared.0.get(at) == Some(&true)
                && !proved
                && !self.is_never(value)
                && let Some(formal) = self.complete_known(param)
            {
                self.projection_rows(formal);
            }
        }
        self.expected_result = outer;
        for &raw in &args[param_types.len()..] {
            self.variadic_arg(NodeId::from_index(raw))?;
        }
        Ok(())
    }

    /// Whether a callee that is a value has inputs its call's expected type
    /// may decide: its result `result` is open, a closure's a variable.
    fn opens_inputs(&mut self, result: T, closure: bool) -> bool {
        match closure {
            true => matches!(self.view(result), View::Var(_)),
            false => result.as_canon().is_none(),
        }
    }

    /// The callable bound a call of a `callee` value takes and the
    /// dereferences before it: a type parameter of the body's function,
    /// or references to one (rustc's callee autoderef; the reference
    /// calls `f: &&F` as `(**f)()`, like `pointer_callee`'s).
    pub(super) fn callable_callee(
        &mut self,
        callee: T,
        arity: usize,
    ) -> Option<(super::callable::Callable, u8)> {
        let (ty, derefs) = self.callee_subject(callee)?;
        // So is an opaque result's.
        if let Some(c) = self
            .cx
            .callable_bound(self.def, ty, arity)
            .or_else(|| self.opaque_callable(ty))
        {
            return Some((self.decided_callable(c), derefs));
        }
        // A callable object's strongest kind ([`super::callobj`]).
        let (kind, sig) = self.cx.object_callable(ty)?;
        Some((
            super::callable::Callable {
                subject: ty,
                kind,
                sig,
                bound: u64::MAX,
            },
            derefs,
        ))
    }

    /// Checks a call's argument count: a variadic signature takes more
    /// arguments than its fixed parameters.
    pub(super) fn call_arity(
        &self,
        node: NodeId,
        conv: ty::Conv,
        args: usize,
        fixed: usize,
    ) -> TResult<()> {
        match args == fixed || conv.is_variadic() && args > fixed {
            true => Ok(()),
            false => Err(self.error(node, ARGUMENT_COUNT)),
        }
    }

    /// A variadic tail's argument, after the fixed ones: typed as
    /// written and checked as rustc's `check_argument_types` checks it.
    /// A type C would promote (`bool`, `i8`, `i16`, `u8`, `u16`, `f32`)
    /// or a function item needs an explicit cast; an integer or float
    /// variable falls back later (to `i32` and `f64`), and a type
    /// parameter is passed as its instance is.
    pub(super) fn variadic_arg(&mut self, arg: NodeId) -> TResult<()> {
        let t = self.expr(arg, Expect::None)?;
        let t = self.inf.shallow(t);
        if matches!(self.view(t), View::FnItem(..)) {
            return Err(self.error(arg, super::foreign::VARIADIC_ITEM));
        }
        // `bool`, `i8`, `i16`, `u8`, `u16` and `f32`.
        if matches!(t.as_canon(), Some(ty::BOOL | 5 | 6 | ty::U8 | 12 | 17)) {
            return Err(self.error(arg, super::foreign::VARIADIC_PROMOTION));
        }
        Ok(())
    }

    /// Sites the own goals of argument `arg` of call `node` at the call
    /// when it is a path to a function item, not let-bound, whose
    /// declared output names a projection and whose arguments the call
    /// infers (the reference: `x.map(IntoIterator::into_iter)` and `ap(x,
    /// conv)` for `conv<T: IntoIterator>(t: T) -> T::IntoIter` fail `A:
    /// IntoIterator` at the call, also through parentheses or a block;
    /// `conv2 -> u8`, `Tr::m` and `let f = conv;` at the path; `<A as
    /// IntoIterator>::into_iter` and `conv::<A>` at their own
    /// projection). Returns `arg`.
    pub(super) fn site_item_argument(&mut self, node: NodeId, arg: NodeId) -> NodeId {
        let mut path = arg;
        loop {
            match self.ast.node(path).kind {
                Kind::Group(inner) => path = inner,
                Kind::Block {
                    stmts,
                    tail: Some(tail),
                    flavor: crate::syntax::BlockFlavor::Plain,
                } if self.ast.list(stmts).is_empty() => path = tail,
                Kind::Name => break,
                Kind::Path { segments, .. }
                    if self.ast.list(segments).iter().all(|&s| {
                        !matches!(
                            self.ast.node(NodeId::from_index(s)).kind,
                            Kind::Applied { .. }
                        )
                    }) =>
                {
                    break;
                }
                _ => return arg,
            }
        }
        let Some(def) = self.cx.reference(self.file, path, Ns::Value) else {
            return arg;
        };
        let item = self.cx.out.def_ty[def as usize];
        if self.cx.k.defs[def as usize].kind != DefKind::Function || item == NONE {
            return arg;
        }
        let types = &self.cx.out.types;
        if let TyKind::FnItem { sig, .. } = types.kind(item)
            && let TyKind::Function { result, .. } = types.kind(sig)
            && types.has_projections(result)
        {
            self.goal_sites.insert(path.index(), node);
        }
        arg
    }

    /// Argument `arg`'s coercion to its formal `param` with no expected
    /// input: a closure an expected object hints (`object`) deduces its
    /// signature from it ([`Body::expected_inputs`]).
    fn hinted_arg(
        &mut self,
        (call, arg): (NodeId, NodeId),
        param: T,
        object: Option<T>,
    ) -> TResult<T> {
        match object {
            Some(object) if matches!(self.ast.node(arg).kind, Kind::Closure { .. }) => self
                .expr(arg, Expect::Has(object))
                .and_then(|value| self.coerce(arg, value, param).map(|_| value)),
            _ => self.arg_coerce(arg, param, Some(call)),
        }
    }

    /// Records an argument whose expected input's referent is still open
    /// ([`super::Fact::OpenReferent`]).
    pub(super) fn note_open_referent(&mut self, arg: NodeId, input: T) {
        if let View::Reference(false, _, referent) = self.view(input)
            && referent.as_canon().is_none()
        {
            self.fact(arg, PFact::OpenReferent);
        }
    }

    /// [`Body::expected_inputs`] once the callee's own goals decided the
    /// inputs its result does not name: `E::from(p)` for `E<dyn Tr>` with
    /// `impl<'a, T: ?Sized> From<&'a T> for E<T>` alone takes `&dyn Tr`
    /// (rustc resolves the callee's obligations before it reads the
    /// expectation). A method's are read again as its arguments' goals
    /// decide them ([`Body::method_arguments`]).
    fn decided_inputs(
        &mut self,
        (result, expected): (T, T),
        params: &[T],
    ) -> TResult<Vec<Option<T>>> {
        let inputs = self.expected_inputs(result, expected, params);
        // (A result still a projection relates no input to it.)
        if self.goals.is_empty()
            || inputs.len() != params.len()
            || result.as_canon().is_some()
            || self.inf.is_own_projection_var(result)
            || !self.guides_coercion(expected)
        {
            return Ok(inputs);
        }
        let mut tried = false;
        for (at, &param) in params.iter().enumerate() {
            if inputs[at].is_none() && matches!(self.view(param), View::Var(_)) {
                self.progress_goals_for(param)?;
                tried = true;
            }
        }
        Ok(match tried {
            true => self.expected_inputs(result, expected, params),
            false => inputs,
        })
    }

    /// Whether expectation `expected` holds a type an argument coerces to:
    /// a pointer, a function pointer or an unsized type. Any other says of
    /// an input what unifying the result with it does.
    fn guides_coercion(&mut self, expected: T) -> bool {
        let mut stack = vec![expected];
        while let Some(t) = stack.pop() {
            let t = self.inf.shallow(t);
            let view = self.view(t);
            let types = &self.cx.out.types;
            match view {
                View::Reference(..)
                | View::Pointer(..)
                | View::Function { .. }
                | View::Slice(_) => return true,
                View::Tuple(children) | View::Adt(_, children) => {
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n).map(|at| self.inf.child(children, types, at)));
                }
                View::Array(elem, _) | View::ArrayN(elem, _) => stack.push(elem),
                _ if t.as_canon() == Some(ty::STR) || self.inf.object_targs(t, types).is_some() => {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// The expected inputs of a generic call under the expectation of its
    /// result (rustc's `expected_inputs_for_expected_output`): each
    /// formal with the parts of `expected` that the formal result's
    /// unbound variables meet structurally in their places
    /// ([`Body::bind_formal`]).
    pub(super) fn expected_inputs(
        &mut self,
        result: T,
        expected: T,
        params: &[T],
    ) -> Vec<Option<T>> {
        let mut binds: Vec<(u32, T)> = Vec::new();
        let mut objects: Vec<(u32, T)> = Vec::new();
        // The variables an unsized type decides.
        let mut unsized_vars: Vec<u32> = Vec::new();
        let mut stack = vec![(result, expected)];
        // Signatures nest at most the expression parser's nesting
        // budget.
        let mut budget = 4096u32;
        while let Some((f, e)) = stack.pop() {
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
            let pair = (self.view(f), self.view(e));
            // So is an object (alloc's `Box::new(err)` for `Box<dyn Error
            // + 'a>`: the argument keeps its type and the result unsizes),
            // one whose arguments are pending too.
            let object = matches!(pair.0, View::Var(_)) && {
                let e = self.inf.shallow(e);
                self.inf.object_targs(e, &self.cx.out.types).is_some()
            };
            // So is a struct whose tail is unsized (rustc's `rvalue_hint`
            // reads the struct tail: alloc's `Rc::new(RefCell::new(f))`
            // for `Rc<RefCell<dyn FnMut()>>`).
            let tailed = matches!(pair, (View::Var(_), View::Adt(..))) && self.unsized_tail(e);
            let types = &self.cx.out.types;
            match pair {
                (View::Var(_), View::Var(_)) => {}
                (View::Var(var), other) => {
                    if binds.iter().any(|b| b.0 == var) {
                        continue;
                    }
                    binds.push((var, e));
                    // A closure argument still deduces its signature from
                    // the object (rustc's `deduce_closure_signature`:
                    // `Box::new(|a, b| a + b)` under `Box<dyn Fn(i32, i32)
                    // -> i32>`).
                    if object {
                        objects.push((var, e));
                    }
                    if object
                        || tailed
                        || matches!(other, View::Slice(_))
                        || e.as_canon() == Some(ty::STR)
                    {
                        unsized_vars.push(var);
                    }
                }
                (View::Adt(a, fa), View::Adt(b, ea)) if a == b => {
                    let n = self.inf.child_count(fa, types);
                    for at in 0..n.min(self.inf.child_count(ea, types)) {
                        stack.push((self.inf.child(fa, types, at), self.inf.child(ea, types, at)));
                    }
                }
                (View::Tuple(fa), View::Tuple(ea)) => {
                    let n = self.inf.child_count(fa, types);
                    if n == self.inf.child_count(ea, types) {
                        for at in 0..n {
                            stack.push((
                                self.inf.child(fa, types, at),
                                self.inf.child(ea, types, at),
                            ));
                        }
                    }
                }
                (View::Reference(m, _, a), View::Reference(n, _, b)) if m == n => {
                    stack.push((a, b))
                }
                (View::Pointer(m, a), View::Pointer(n, b)) if m == n => stack.push((a, b)),
                (View::Slice(a), View::Slice(b)) => stack.push((a, b)),
                (
                    View::Function {
                        is_unsafe: ua,
                        c_abi: ca,
                        params: fa,
                        result: ra,
                    },
                    View::Function {
                        is_unsafe: ub,
                        c_abi: cb,
                        params: ea,
                        result: rb,
                    },
                ) if ua == ub && ca == cb => {
                    let n = self.inf.child_count(fa, types);
                    if n == self.inf.child_count(ea, types) {
                        let child = |list, at| self.inf.child(list, types, at);
                        stack.extend((0..n).map(|at| (child(fa, at), child(ea, at))));
                        stack.push((ra, rb));
                    }
                }
                (View::Array(a, n), View::Array(b, m)) if n == m => stack.push((a, b)),
                // A const-generic length meets the expected one
                // (`vec![..]` under `Vec<Box<dyn Shape>>` is
                // `box_assume_init_into_vec_unsafe::<T, N>`'s `[T; N]`).
                (View::ArrayN(a, n), View::Array(b, m)) => {
                    let len = T::canon(self.cx.out.types.const_value(ty::USIZE, u128::from(m)));
                    stack.extend([(a, b), (n, len)]);
                }
                (View::ArrayN(a, n), View::ArrayN(b, m)) => stack.extend([(a, b), (n, m)]),
                (View::Array(a, _), View::ArrayN(b, _)) => stack.push((a, b)),
                _ => {}
            }
        }
        // rustc relates the expectation to the formal result by
        // subtyping, which generalizes its regions into fresh variables:
        // an input reference's region is no argument's own, so a
        // reference argument reborrows (`method-result-slice`: `x` as
        // `&'a [u8]` for `U` is `&*x`). The reference keeps a `'static`
        // one, so a `&'static` argument is copied (`captured-callback-
        // reference/payment`: `Outcome::Error("exhausted")` under
        // `Outcome<(), &'static str>`). The semantic view keeps its
        // records' regions.
        if !self.cx.semantics {
            for b in &mut binds {
                if let Some(t) = b.1.as_canon()
                    && let TyKind::Reference {
                        mutable,
                        referent,
                        region,
                    } = self.cx.out.types.kind(t)
                    && region != Region::STATIC
                {
                    let region = Region::AUTOREF;
                    b.1 = T::canon(self.cx.out.types.intern(TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    }));
                }
            }
        }
        self.object_hints = params
            .iter()
            .map(|&p| match self.view(p) {
                View::Var(var) => objects.iter().find(|o| o.0 == var).map(|o| o.1),
                _ => None,
            })
            .collect();
        // Expected inputs that are ill formed guide nothing (rustc's
        // `check_argument_types` discards the expectation).
        if !unsized_vars.is_empty() && params.iter().any(|&p| self.sizes_any(p, &unsized_vars)) {
            return Vec::new();
        }
        let mut inputs = Vec::with_capacity(params.len());
        for &p in params {
            // An unsized expectation is no argument hint (rustc's
            // `ExpectRvalueLikeUnsized`: `Box::new(x)` for `Box<dyn Tr>`);
            // a pointer to one is (`V(&x)` for `V<dyn Tr>`).
            let input = self.bind_formal(p, &binds, 0);
            inputs
                .push(input.filter(|&input| unsized_vars.is_empty() || !self.unsized_tail(input)));
        }
        inputs
    }

    /// Whether the type expected of the call a closure is an argument of
    /// states `result`, the closure's, or a part of it: its own call
    /// ([`Body::expected_result`]) has the pair.
    pub(super) fn states_result(&mut self, result: T) -> bool {
        let Some((formal, expected)) = self.expected_result.take() else {
            return false;
        };
        let hints = std::mem::take(&mut self.object_hints);
        let inputs = self.expected_inputs(formal, expected, &[result]);
        self.object_hints = hints;
        inputs.iter().any(Option::is_some)
    }

    /// Whether formal `formal` places one of `vars` where a type must be
    /// sized.
    fn sizes_any(&mut self, formal: T, vars: &[u32]) -> bool {
        let mut stack = vec![(formal, false)];
        while let Some((t, sized)) = stack.pop() {
            if t.as_canon().is_some() {
                continue;
            }
            match self.view(t) {
                View::Var(var) if sized && vars.contains(&var) => return true,
                View::Reference(_, _, inner) | View::Pointer(_, inner) => {
                    stack.push((inner, false))
                }
                View::Array(e, _) | View::ArrayN(e, _) | View::Slice(e) => stack.push((e, true)),
                View::Tuple(children) => {
                    let types = &self.cx.out.types;
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n).map(|at| (self.inf.child(children, types, at), true)));
                }
                View::Adt(def, children) => {
                    let params: Vec<u32> = self.cx.params_of(def).iter().map(|p| p.def).collect();
                    let (types, adts) = (&self.cx.out.types, &self.cx.out.records);
                    let n = self.inf.child_count(children, types);
                    stack.extend((0..n.min(params.len())).map(|at| {
                        let sized = super::tails::sized_param(types, adts, params[at]);
                        (self.inf.child(children, types, at), sized)
                    }));
                }
                _ => {}
            }
        }
        false
    }

    /// Formal input `formal` with the variables the expectation decided
    /// (`binds`) replaced, as local shapes, when it names one: rustc
    /// resolves every formal under the expected result, so a nested
    /// formal's argument sees its expectation too (`V(Some(&mut n))`
    /// under `V<&u8>` checks `Some(&mut n)` against `Option<&u8>`, and
    /// `&mut n` coerces to `&u8`). `None` when nothing is replaced.
    fn bind_formal(&mut self, formal: T, binds: &[(u32, T)], depth: u32) -> Option<T> {
        // A canonical formal names no variable; signatures nest at most
        // a few levels deep where an expectation can still help.
        if formal.as_canon().is_some() || binds.is_empty() || depth > 64 {
            return None;
        }
        match self.view(formal) {
            View::Var(var) => binds.iter().find(|b| b.0 == var).map(|b| b.1),
            View::Tuple(children) => {
                let items = self.bind_children(children, binds, depth)?;
                Some(self.inf.tuple(&items))
            }
            View::Adt(def, children) => {
                let args = self.inf.adt_args(formal, &self.cx.out.types)?;
                let items = self.bind_children(children, binds, depth)?;
                Some(self.inf.adt(def, args, &items))
            }
            View::Reference(mutable, region, referent) => {
                let referent = self.bind_formal(referent, binds, depth + 1)?;
                Some(self.inf.shape(Shape::Reference(mutable, region, referent)))
            }
            View::Pointer(mutable, pointee) => {
                let pointee = self.bind_formal(pointee, binds, depth + 1)?;
                Some(self.inf.shape(Shape::Pointer(mutable, pointee)))
            }
            View::Array(element, n) => {
                let element = self.bind_formal(element, binds, depth + 1)?;
                Some(self.inf.shape(Shape::Array(element, n)))
            }
            View::Slice(element) => {
                let element = self.bind_formal(element, binds, depth + 1)?;
                Some(self.inf.shape(Shape::Slice(element)))
            }
            // A const-generic array's element and length (`vec![..]`
            // elements under `Vec<Box<dyn Shape>>` coerce to the object).
            View::ArrayN(element, len) => {
                let (e, n) = (
                    self.bind_formal(element, binds, depth + 1),
                    self.bind_formal(len, binds, depth + 1),
                );
                if e.is_none() && n.is_none() {
                    return None;
                }
                let (element, len) = (e.unwrap_or(element), n.unwrap_or(len));
                Some(match self.view(len) {
                    View::Len(n) => self.inf.shape(Shape::Array(element, n)),
                    _ => self.inf.shape(Shape::ArrayN(element, len)),
                })
            }
            View::Function {
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let inputs = self.bind_children(params, binds, depth);
                let output = self.bind_formal(result, binds, depth + 1);
                if inputs.is_none() && output.is_none() {
                    return None;
                }
                let inputs = inputs.unwrap_or_else(|| {
                    let types = &self.cx.out.types;
                    let count = self.inf.child_count(params, types);
                    (0..count)
                        .map(|at| self.inf.child(params, types, at))
                        .collect()
                });
                let binders = self.inf.binders(formal, &self.cx.out.types);
                let output = output.unwrap_or(result);
                Some((self.inf).function_abi(binders, &inputs, output, is_unsafe, c_abi))
            }
            _ => None,
        }
    }

    /// The children of a formal with [`Body::bind_formal`] applied to
    /// each, when it replaces any.
    fn bind_children(
        &mut self,
        children: super::infer::Children,
        binds: &[(u32, T)],
        depth: u32,
    ) -> Option<Vec<T>> {
        let types = &self.cx.out.types;
        let items: Vec<T> = (0..self.inf.child_count(children, types))
            .map(|at| self.inf.child(children, types, at))
            .collect();
        let mut changed = false;
        let mut out = Vec::with_capacity(items.len());
        for t in items {
            match self.bind_formal(t, binds, depth + 1) {
                Some(b) => {
                    changed = true;
                    out.push(b);
                }
                None => out.push(t),
            }
        }
        changed.then_some(out)
    }

    /// Whether callee `callee` is a trait method or a trait impl's.
    pub(super) fn trait_member_callee(&mut self, callee: T) -> bool {
        let View::FnItem(def, ..) = self.view(callee) else {
            return false;
        };
        let traits = &self.cx.out.traits;
        traits.member_of.contains_key(&def) || traits.impl_member.contains_key(&def)
    }

    /// Whether an unaligned borrow of `place` reports as a reference
    /// rather than a constant one: every function body's, and a
    /// constant body's whose place roots at a local or a dereference;
    /// a promoted temporary's root is the constant's storage.
    pub(super) fn packed_reference_site(&self, mut place: NodeId) -> bool {
        if self.cx.k.defs[self.def as usize].kind == DefKind::Function {
            return true;
        }
        loop {
            match self.ast.node(place).kind {
                Kind::Group(value) | Kind::Field { value, .. } | Kind::Index { value, .. } => {
                    place = value
                }
                Kind::Unary {
                    op: UnOp::Deref, ..
                } => return true,
                _ => return self.local_path(place),
            }
        }
    }
}

/// How a chain step's value is used ([`Body::place_context`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaceContext {
    Read,
    Write,
    Raw,
}

/// The indices of call arguments `args` in checking order: rustc's
/// `check_argument_types` checks closures after the others.
pub(super) fn argument_order<'a>(
    ast: &'a crate::syntax::Ast,
    args: &'a [u32],
) -> impl Iterator<Item = usize> + 'a {
    let count = args.len();
    (0..2 * count)
        .filter(move |&step| {
            closure_argument(ast, NodeId::from_index(args[step % count])) == (step >= count)
        })
        .map(move |step| step % count)
}

/// Whether call argument `arg` is a closure (parentheses are
/// transparent; an `async` block is not a closure).
pub(super) fn closure_argument(ast: &crate::syntax::Ast, mut arg: NodeId) -> bool {
    loop {
        match ast.node(arg).kind {
            Kind::Group(inner) => arg = inner,
            Kind::Closure { .. } | Kind::ConstClosure(_) => return true,
            _ => return false,
        }
    }
}
