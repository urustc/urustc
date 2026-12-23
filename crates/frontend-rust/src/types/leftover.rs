//! What inference leaves open in a body, and which of it is reported (PA19).
//!
//! A closure's typing completes with its body, so what it leaves open is
//! its own error, unless its type is still open there: a closure whose
//! signature, or a local it takes from outside, has an open type leaves
//! that to the body around it (`|n| Gather::gather(n)`,
//! `settled-closure-results/unfixed-element-type`). A use whose subject
//! names such a closure stays open with it, though its impl is known, and
//! is reported there; else the body misses an annotation.

use super::TypeError;
use super::assocconst::ConstOwner;
use super::body::Body;
use super::infer::{T, View};
use super::solve::Commit;
use crate::names::{FxMap, NONE, Ns};
use crate::syntax::NodeId;

/// What [`Body::first_unresolved`] found, in the order one body's are
/// reported.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Left {
    Projection,
    /// The projected type of a trait's constant.
    Constant,
    /// The trait goal of a use of the trait's own member.
    Member,
    /// Another goal.
    Goal,
    /// What a closure left to the body.
    Annotation,
}

/// A goal a selection committed to an impl before its types were complete.
pub struct Partial {
    pub node: NodeId,
    /// A use's own goal: its order and trait.
    pub own: Option<(u32, u32)>,
    pub targs: Vec<T>,
}

/// One closure of a body as its typing completes.
struct Completing {
    lo: u32,
    hi: u32,
    /// The variables created before it.
    vars: u32,
    /// Its type is open: what it leaves open is the body's around it.
    open: bool,
    body: NodeId,
}

/// The innermost of `closures` (by start, nested or disjoint) around
/// position `at` that reports what is left open there, and whether a
/// closure in it left that to it.
fn completing(closures: &[Completing], at: u32) -> (Option<&Completing>, bool) {
    let mut i = closures.partition_point(|c| c.lo <= at);
    let mut left = false;
    while i > 0 {
        i -= 1;
        let c = &closures[i];
        if at < c.hi {
            if !c.open {
                return (Some(c), left);
            }
            left = true;
        }
    }
    (None, left)
}

/// What inference left open in a body so far as it was visited.
struct Found {
    closures: Vec<Completing>,
    /// The first reported: when what reports it completes (a closure's
    /// span end, [`u32::MAX`] for the body), what it is and its order,
    /// where, and whether the arguments of a trait's member stay open.
    best: Option<((u32, Left, u32), NodeId, bool)>,
    /// The first use of a trait's function whose type nothing names in a
    /// closure that left it to the body that completes then: it comes
    /// before that body's own open inputs (`premise-results/two-gathers`:
    /// `Make::make(a)` in the closure before the enclosing
    /// `Gather::gather`).
    unnamed: Option<(u32, u32, NodeId)>,
    /// The uses of a trait's member with an open argument of the trait, and
    /// the associated type that is its result, if any.
    inputs: FxMap<u32, u32>,
}

impl Found {
    fn add(&mut self, body: &Body, node: NodeId, left: Left, serial: u32, open: bool) {
        let (closure, over) = completing(&self.closures, body.ast.node(node).span.lo);
        let end = closure.map_or(u32::MAX, |c| c.hi);
        let (left, at) = match over {
            true => (Left::Annotation, closure.map_or(body.root, |c| c.body)),
            false => (left, node),
        };
        let key = (end, left, serial);
        if self.best.is_none_or(|b| key < b.0) {
            self.best = Some((key, at, open));
        }
    }

    fn add_unnamed(&mut self, body: &Body, node: NodeId, serial: u32) {
        let (closure, over) = completing(&self.closures, body.ast.node(node).span.lo);
        let end = closure.map_or(u32::MAX, |c| c.hi);
        if over && self.unnamed.is_none_or(|u| (end, serial) < (u.0, u.1)) {
            self.unnamed = Some((end, serial, node));
        }
    }
}

impl Body<'_, '_> {
    /// Keeps the goal of `commit`, which `subject`'s opaque bounds met while
    /// a type it names stays open.
    pub(super) fn note_opaque_pick(&mut self, commit: Option<Commit>, subject: T) {
        if let Some(commit) = commit {
            self.open_opaque_picks
                .push((commit.serial, commit.node, subject));
        }
    }

    /// The body's closures by start.
    fn completing_closures(&mut self) -> Vec<Completing> {
        let mut closures = Vec::with_capacity(self.closures.len());
        for at in 0..self.closures.len() {
            let (id, sig, vars) = {
                let c = &self.closures[at];
                (c.id, c.sig, c.vars)
            };
            let rec = &self.cx.out.closures.recs[id as usize];
            let (node, body) = (NodeId::from_index(rec.node), NodeId::from_index(rec.body));
            let span = self.ast.node(node).span;
            closures.push(Completing {
                lo: span.lo,
                hi: span.hi,
                vars,
                open: self.has_vars(sig),
                body,
            });
        }
        closures.sort_unstable_by_key(|c| c.lo);
        closures
    }

    /// Opens each of `closures` in which a pending goal has an open type
    /// from outside it: a captured local's.
    fn open_captures(&mut self, closures: &mut [Completing]) {
        // Per variable's representative, the first of those unified.
        let mut first: FxMap<u32, u32> = FxMap::default();
        for var in 0..self.inf.var_count() {
            first.entry(self.inf.root(var)).or_insert(var);
        }
        let mut vars = Vec::new();
        for at in 0..self.goals.len() {
            let lo = self.ast.node(self.goals[at].node).span.lo;
            vars.clear();
            for t in self.goals[at].targs.clone() {
                self.unbound_vars(t, &mut vars);
            }
            let oldest = (vars.iter()).filter_map(|v| first.get(v).copied()).min();
            let Some(oldest) = oldest else { continue };
            let mut i = closures.partition_point(|c| c.lo <= lo);
            while i > 0 {
                i -= 1;
                let c = &mut closures[i];
                c.open |= lo < c.hi && oldest < c.vars;
            }
        }
    }

    /// The span end of the innermost closure of the body around `node`
    /// (the order closures complete in), or `u32::MAX` for the body's own.
    pub(super) fn completing_closure(&self, node: NodeId) -> u32 {
        let lo = self.ast.node(node).span.lo;
        (self.closures.iter())
            .map(|c| self.cx.out.closures.recs[c.id as usize].node)
            .map(|node| self.ast.node(NodeId::from_index(node)).span)
            .filter(|span| span.lo <= lo && lo < span.hi)
            .map(|span| span.hi)
            .min()
            .unwrap_or(u32::MAX)
    }

    /// The error of what [`Body::first_unresolved`] gives.
    pub(super) fn unresolved(&self, node: NodeId, left: Left) -> TypeError {
        let message = match left {
            Left::Projection => super::projnorm::UNRESOLVED,
            Left::Constant if self.cx.anon.depth > 0 => super::solve::NEEDS_NORMALIZATION,
            Left::Constant => super::solve::UNPROVED,
            Left::Member | Left::Goal => super::solve::UNPROVED,
            Left::Annotation => super::ANNOTATIONS_NEEDED,
        };
        self.error(node, message)
    }

    /// The unresolved projection or ambiguous goal reported first, and
    /// what it is: a closure's as its typing completes, so the innermost
    /// earliest-completed closure's first and the body's own last; of one
    /// body, the projections, the goals of trait members' uses and the
    /// other goals, each in order, then what its closures left to it.
    pub(super) fn first_unresolved(&mut self) -> Option<(NodeId, Left)> {
        let mut closures = Vec::new();
        if !self.closures.is_empty() {
            closures = self.completing_closures();
            self.open_captures(&mut closures);
        }
        let mut found = Found {
            closures,
            best: None,
            unnamed: None,
            inputs: FxMap::default(),
        };
        // Goals are pending in order; those an opaque type's bounds met
        // while its arguments stay open are among them. A hidden type
        // still open is the body's, not its bounds'.
        for at in 0..self.goals.len() {
            let (node, serial) = (self.goals[at].node, self.goals[at].serial);
            let (def, targs) = (self.goals[at].def, self.goals[at].targs.clone());
            if self.opaque_nodes.contains_key(&node.index()) && self.has_vars(targs[0]) {
                continue;
            }
            self.found_goal(&mut found, node, (serial, def), &targs);
        }
        for at in 0..self.open_opaque_picks.len() {
            let (serial, node, subject) = self.open_opaque_picks[at];
            if self.opaque_nodes.contains_key(&node.index()) || !self.has_vars(subject) {
                continue;
            }
            // (A closure's calls on one are left to the body's goals.)
            if self.is_method_call(node) && self.completing_closure(node) != u32::MAX {
                continue;
            }
            let left = match self.names_projections(node) {
                true => Left::Projection,
                false => Left::Goal,
            };
            found.add(self, node, left, serial, false);
        }
        self.found_projections(&mut found, false);
        // A use's own goal and projections are open with its subject,
        // though its impl is known, while anything else is.
        if found.best.is_some() {
            for at in 0..self.partial.len() {
                let (node, own) = (self.partial[at].node, self.partial[at].own);
                let targs = self.partial[at].targs.clone();
                if let Some(own) = own
                    && self.open_subject(targs[0])
                {
                    self.found_goal(&mut found, node, own, &targs);
                }
            }
            self.found_projections(&mut found, true);
        }
        let ((end, left, _), node, open) = found.best?;
        match found.unnamed {
            Some((level, _, first))
                if open && left < Left::Goal && level == end && self.takes_open_closure(node) =>
            {
                Some((first, Left::Goal))
            }
            _ => Some((node, left)),
        }
    }

    /// Adds to `found` the projections left open, those settled while
    /// their subject is if `settled`.
    fn found_projections(&mut self, found: &mut Found, settled: bool) {
        for at in 0..self.inf.projections.len() {
            let Some(node) = self.unresolved_projection(at, settled) else {
                continue;
            };
            let (brought, owner) = {
                let p = &self.inf.projections[at];
                (p.brought == node.index(), p.owner)
            };
            // An equality of a trait with arguments is its bound's while
            // the subject is open.
            let p = &self.inf.projections[at];
            if p.equality && self.trait_part(p) > 1 {
                let subject = p.targs[0];
                if self.has_vars(subject) || self.holds_open_closure(subject) {
                    continue;
                }
            }
            // (A closure's calls on an opaque type still open are left to
            // the body's goals, and what its uses of a trait's member name
            // of that trait to the member's own.)
            if brought && self.completing_closure(node) != u32::MAX {
                let subject = self.inf.projections[at].targs[0];
                if self.open_opaque(subject) || self.uses_member_of(node, owner) {
                    continue;
                }
            }
            // One that is itself the member's result waits for the
            // arguments of the member's own trait.
            if found.inputs.get(&node.index()) != Some(&self.inf.projections[at].def) {
                let left = match brought && self.names_constant(node) {
                    true => Left::Constant,
                    false => Left::Projection,
                };
                found.add(self, node, left, 0, true);
            }
        }
    }

    /// Whether path `node` names a trait's constant.
    fn names_constant(&self, node: NodeId) -> bool {
        let def = self.cx.reference(self.file, node, Ns::Value);
        let owner = def.and_then(|def| self.cx.const_owner(def));
        matches!(owner, Some(ConstOwner::Trait(_)))
    }

    /// The error of a use at `node` of a value whose type `t` is not
    /// known yet, which `words` name, unless its projection's own impl
    /// definition is under elaboration or a value met the projection,
    /// which then must be normalized. A trait's constant whose impl is not
    /// known is reported itself.
    pub(super) fn open_use(&mut self, node: NodeId, t: T, words: &'static str) -> TypeError {
        let pending = self.inf.pending_projection_at(t);
        // What met it is its value, which the semantic view keeps aside.
        let met = !matches!(self.view(t), View::Var(_))
            || pending.is_some_and(|at| self.inf.waiting_values(at));
        if met || self.open_definition.is_some() {
            return self.unnormalized(node);
        }
        let brought = pending.map_or(NONE, |at| self.inf.projections[at].brought);
        if brought != NONE && self.names_constant(NodeId::from_index(brought)) {
            return self.unresolved(NodeId::from_index(brought), Left::Constant);
        }
        self.error(node, words)
    }

    /// Whether a use's subject `t` stays open: it holds a variable, but an
    /// opaque type's, or names a closure whose signature does.
    pub(super) fn open_subject(&mut self, t: T) -> bool {
        (self.has_vars(t) || self.holds_open_closure(t)) && !self.holds_open_opaque(t)
    }

    /// Whether the function or method used at `node` takes a type that
    /// names a closure whose signature is open.
    fn takes_open_closure(&mut self, node: NodeId) -> bool {
        let Some(View::FnItem(_, _, targs)) = self.used_item(node.index()) else {
            return false;
        };
        (0..self.inf.child_count(targs, &self.cx.out.types)).any(|at| {
            let t = self.inf.child(targs, &self.cx.out.types, at);
            self.holds_open_closure(t)
        })
    }

    /// Adds to `found` the goal of order `serial` and trait `def` over
    /// `targs` left open at `node`.
    fn found_goal(
        &mut self,
        found: &mut Found,
        node: NodeId,
        (serial, def): (u32, u32),
        targs: &[T],
    ) {
        if !self.uses_member_of(node, def) {
            return found.add(self, node, Left::Goal, serial, false);
        }
        let open = targs[1..].iter().any(|&t| self.has_vars(t));
        found.add(self, node, Left::Member, serial, open);
        if open && let Some(member) = self.used_member(node.index()) {
            let result = self.member_result(member).unwrap_or(NONE);
            found.inputs.insert(node.index(), result);
        }
        if !self.is_method_call(node) && matches!(self.view(targs[0]), View::Var(_)) {
            found.add_unnamed(self, node, serial);
        }
    }

    /// Whether the path or method call `node` names a member of trait
    /// `def`.
    fn uses_member_of(&mut self, node: NodeId, def: u32) -> bool {
        let member = self.used_member(node.index());
        member
            .and_then(|m| self.cx.out.traits.trait_of_member(m))
            .is_some_and(|owner| owner.def == def)
    }
}
