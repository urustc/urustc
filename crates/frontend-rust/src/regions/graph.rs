//! One body's region graph: its regions, its requirements in creation
//! order, its assumptions, and the outlives check.
//!
//! A region is a tagged word ([`Rg`]): `'static` and the local region are
//! fixed, then the body's universals, its semantic variables and its
//! hidden regions (the placeholders and variables of higher-ranked
//! relations), each numbered in creation order. The text numbers them in
//! that class order, so a region's graph number needs only the class
//! counts. Requirements keep their source node for the error location;
//! reflexive requirements and requirements of `'static` are trivial and
//! never stored.
//!
//! The check walks breadth first from each rigid region (`'static` aside:
//! it outlives everything) over requirement edges in creation order and
//! reports the first rigid region it reaches but may not outlive: a
//! universal outlives the local region and what its assumptions' closure
//! gives it (computed per universal on first need); the local region and
//! a placeholder outlive only themselves. The error is at the source of
//! the first requirement in creation order that leaves a region the body
//! is given and may not hold what it leads to ([`Graph::first_failing`],
//! which states the exceptions). A body with closures is blamed on the
//! path a breadth-first search backwards from the region reached finds
//! ([`Graph::blame`]). The walks and closures are charged against a
//! per-body work budget ([`WORK`]); the blame runs once, for the reported
//! error.
//!
//! A type parameter's outlives tests use a rigid hidden region per
//! parameter ([`Graph::param`]): the parameter outlives the local region
//! (rustc's implicit body bound) and what its assumptions' closure gives
//! it, its declared and implied bounds. `T: 'r` is the requirement
//! `param(T): 'r`.

use crate::names::{FxMap, NONE};

/// A region of the body graph.
pub type Rg = u32;

pub const STATIC: Rg = 0;
pub const LOCAL: Rg = 1;

const TAG: u32 = 28;
const INDEX: u32 = (1 << TAG) - 1;
const UNIVERSAL: u32 = 1;
const VARIABLE: u32 = 2;
const HIDDEN: u32 = 3;

/// The per-body limit on regions and on requirements.
pub const LIMIT: u64 = 1_000_000;

/// The graph number of `rg` in a body of `universals` universals and
/// `vars` semantic variables.
pub fn number(universals: u32, vars: u32, rg: Rg) -> u32 {
    let index = rg & INDEX;
    match rg >> TAG {
        0 => rg,
        UNIVERSAL => 2 + index,
        VARIABLE => 2 + universals + index,
        _ => 2 + universals + vars + index,
    }
}

/// What a range of requirements moves ([`Graph::moves`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Moved {
    /// An aggregate into its binding, which takes its type arguments as
    /// they are.
    Types,
    /// One with lifetimes of its own.
    Lifetimes,
    /// The value of this node, related at the block it moves at.
    Value(u32),
}

/// What leads to a region of a closure's signature or captures
/// ([`Graph::sources_of`]).
#[derive(Default)]
pub struct Sources {
    /// Some region outside the closure's body.
    pub outside: bool,
    /// That region is one only the body gives (`let mut s = None;`).
    pub open: bool,
    /// How many lifetimes of the closure's inputs.
    pub inputs: usize,
}

/// Gives `visit` each region that leads to region `to` by requirements
/// `edges`; those it answers `true` for are followed. Nothing flows by a
/// [`Edge::quiet`] one.
fn leading_to(edges: &[Edge], to: Rg, mut visit: impl FnMut(Rg) -> bool) {
    let mut into: FxMap<Rg, Vec<Rg>> = FxMap::default();
    for e in edges.iter().filter(|e| !e.quiet) {
        into.entry(e.short).or_default().push(e.long);
    }
    let mut reached: FxMap<Rg, ()> = [(to, ())].into_iter().collect();
    let mut open = vec![to];
    while let Some(rg) = open.pop() {
        for &long in into.get(&rg).into_iter().flatten() {
            if reached.insert(long, ()).is_none() && visit(long) {
                open.push(long);
            }
        }
    }
}

/// The region `at` counts as in `of`, whose entries lead to it.
fn representative(of: &mut [u32], mut at: u32) -> u32 {
    while of[at as usize] != at {
        let next = of[of[at as usize] as usize];
        of[at as usize] = next;
        at = next;
    }
    at
}

pub fn universal(index: u32) -> Rg {
    UNIVERSAL << TAG | index
}

/// The parameter universal region `rg` is, if it is one.
pub fn universal_index(rg: Rg) -> Option<u32> {
    (rg >> TAG == UNIVERSAL).then_some(rg & INDEX)
}

/// A hidden region: its universe and whether it is a placeholder.
#[derive(Clone, Copy, Debug)]
pub struct Hidden {
    pub universe: u32,
    pub placeholder: bool,
    /// A type parameter's region (a placeholder of universe 0).
    pub param: bool,
    /// A closure body's scope or exterior region ([`Graph::scope`]).
    pub scope: Option<Scope>,
}

/// The regions of a closure body walked in its owner's graph: rustc
/// checks the body on its own, its signature's and captures' regions
/// free, so a borrow of the body's locals (its scope) may not outlive
/// them (its exterior).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The body's locals' scope, within the enclosing closure's scope
    /// (or [`NONE`] at the owner's level).
    Local { parent: Rg },
    /// What the body's free regions outlive: the scope `of` may not
    /// reach it, nor any scope within it.
    Exterior { of: Rg },
    /// A region of the body's own signature binder (scope `of`'s): it
    /// outlives the body, which may not reach it, and reaches no
    /// exterior of its own or an enclosing body. An `annotated` one (an
    /// elided lifetime of an input's annotation) reaching the exterior is
    /// blamed at the closure.
    /// An annotated one whose reference's referent names a type
    /// parameter is blamed at its annotation `at` instead.
    Placeholder { of: Rg, annotated: bool, at: u32 },
}

/// A closure body walked in the graph: its closure expression, the
/// requirements made while walking it (edge indices), and the first
/// variable and hidden region it made; earlier regions are its exterior's.
#[derive(Clone, Copy, Debug)]
pub struct BodyMark {
    pub node: u32,
    pub edges: (u32, u32),
    pub vars: u32,
    /// The hidden regions made from its start to its end (indices).
    pub hidden: (u32, u32),
    /// Whether its value is a tuple or an `if`'s.
    pub parts: bool,
    /// The region of its receiver when its by-value captures lie behind
    /// it, or [`NONE`].
    pub receiver: Rg,
    /// The region of its receiver when no borrow of its captures may leave
    /// the body, or [`NONE`].
    pub env: Rg,
}

/// A requirement `long: short`, created at `source` (a node of the body's
/// file, or [`NONE`]).
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub long: Rg,
    pub short: Rg,
    pub source: u32,
    /// An object's supertrait binding requires it
    /// ([`Graph::require_as`]): of parallel requirements the blame
    /// meets the latest.
    pub binding: bool,
    /// A well-formedness requirement the reference leaves out where a
    /// borrow or a call's formal states it: checked, but neither listed
    /// nor blamed before another ([`Graph::quiet`]).
    pub quiet: bool,
    /// What a use requires of a type argument that is a given region
    /// itself ([`Graph::goal`]).
    pub goal: bool,
}

#[derive(Default)]
pub struct Graph {
    pub universals: u32,
    pub vars: u32,
    pub hidden: Vec<Hidden>,
    pub edges: Vec<Edge>,
    /// `(long, short)` assumptions in creation order.
    pub assumptions: Vec<(Rg, Rg)>,
    /// What closures' inputs give of two regions around them, `(long,
    /// short)` ([`Graph::raised`]).
    orders: Vec<(Rg, Rg)>,
    /// The type parameters' regions by parameter type.
    params: FxMap<u32, Rg>,
    /// The components of each projection's region: it outlives what all
    /// of them do ([`Graph::alias`]).
    aliases: FxMap<Rg, Vec<Rg>>,
    /// Whether a limit was exceeded.
    pub overflow: bool,
    /// Whether the unit is a hosted one ([`crate::names::room`]).
    pub hosted: bool,
    /// The requirements (edge indices, increasing) a reborrow states
    /// directly between its source and target regions ([`Graph::weaken`]).
    weak: Vec<u32>,
    /// The requirements (edge indices, increasing) a borrow makes of the
    /// place it borrows ([`Graph::bound_from`]).
    bounds: Vec<u32>,
    /// The range of the universal aliases' equalities (edge indices).
    pub alias_edges: (u32, u32),
    /// The requirements (edge ranges, increasing) that equate one
    /// projection's arguments with another's ([`Graph::equates_from`]).
    projected: Vec<(u32, u32)>,
    /// The requirements (edge indices, increasing) a use's trait selection
    /// makes of an inferred type argument's region, which the blame moves
    /// to what flows into the region, and whether only to a lone flow
    /// ([`Graph::blame_flow`]).
    flows: Vec<(u32, bool)>,
    /// The closures that share a part of a variable which a closure around
    /// them captures mutably as a whole.
    pub part_sharers: Vec<u32>,
    /// The requirements (edge ranges, increasing) of a value related
    /// elsewhere than at its own node, or bound by its own type, for the
    /// blamed path to read ([`super::walk`]).
    pub moves: Vec<(u32, u32, Moved)>,
    /// The requirements (edge ranges, increasing) of what an opaque type
    /// states of its hidden type, with the `impl` type's node.
    pub stated: Vec<(u32, u32, u32)>,
    /// The requirements (edge indices, increasing) a closure makes of a
    /// region of its signature that nothing outside its body gives, with
    /// the closure.
    pub unnamed: Vec<(u32, u32)>,
    /// Each closure body's scope region and its closure expression.
    scope_nodes: FxMap<Rg, u32>,
    /// The closure bodies walked, innermost first.
    pub bodies: Vec<BodyMark>,
    /// The `long: short` requirements of projection type tests' component
    /// fallbacks (checked with their body's type tests).
    pub component_pairs: Vec<(Rg, Rg)>,
    /// The variables a region-insensitive typing shares with another
    /// region, their twin or [`NONE`] for the region the first
    /// requirement on them meets, in creation order
    /// ([`Graph::shared_var`]).
    shared: Vec<(Rg, Rg, Shared)>,
    /// The body's value when it is a call or a tuple, for the blame.
    pub result: Option<BodyValue>,
    /// Where each element of a [`BodyValue::Tuple`] starts, and their end.
    pub elements: Vec<u32>,
    /// The body's value a part of a call's result: each element moved in a
    /// tuple argument, with the one at the part's own position, by source.
    pub picks: Vec<(u32, u32)>,
}

/// Who counts a shared variable as its twin.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shared {
    Both,
    /// The view: the blame meets what flows into the variable, whose
    /// regions an expected type gave.
    View,
    /// The view too, of a variable only values flow into.
    Flow,
    /// The blame: the view lists the variable.
    Blame,
    /// Nobody: a value was copied into it.
    Own,
}

/// The kinds of requirements, in the order the blame meets them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Order {
    /// Of a type argument that is a given region ([`Graph::goal`]).
    Goal,
    /// An alias's equality, or of two projections' arguments.
    Alias,
    Plain,
    /// A borrowed place's ([`Graph::bound_from`]).
    Bound,
    /// Another requirement implies it ([`Edge::quiet`]).
    Quiet,
}

/// Where the requirements of a body's value start (edge indices).
#[derive(Clone, Copy)]
pub enum BodyValue {
    /// A call's.
    Call(u32),
    /// A tuple's, by element ([`Graph::elements`]).
    Tuple,
}

impl Graph {
    pub fn reset(&mut self, universals: u32) {
        self.universals = universals;
        self.vars = 0;
        self.hidden.clear();
        self.edges.clear();
        self.weak.clear();
        self.bounds.clear();
        self.alias_edges = (0, 0);
        self.projected.clear();
        self.flows.clear();
        self.part_sharers.clear();
        self.moves.clear();
        self.stated.clear();
        self.unnamed.clear();
        self.scope_nodes.clear();
        self.bodies.clear();
        self.component_pairs.clear();
        self.shared.clear();
        self.result = None;
        self.elements.clear();
        self.picks.clear();
        self.assumptions.clear();
        self.orders.clear();
        self.params.clear();
        self.aliases.clear();
        self.overflow = false;
    }

    /// Marks the requirements `long: short` from edge `from` on as a
    /// reborrow's direct ones: a reborrowed reference's region reaches
    /// the target through the borrow's own region too, and the blame
    /// search meets that path, or any other requirement into the target,
    /// first (`families/callable-formation/repeated-slot`: `x` in
    /// `F::get(x)` against the returned family's equality, while
    /// `return-static` still blames the argument).
    pub fn weaken(&mut self, from: usize, long: Rg, short: Rg) {
        for (index, e) in self.edges.iter().enumerate().skip(from) {
            if e.long == long && e.short == short {
                self.weak.push(index as u32);
            }
        }
    }

    /// Whether shared variable `var` counts as what flows into it: the
    /// first value gave it.
    pub fn is_inferred(&self, var: Rg) -> bool {
        (self.shared.binary_search_by_key(&var, |s| s.0))
            .is_ok_and(|at| self.shared[at].2 == Shared::Both)
    }

    /// Counts shared variable `var` as what flows into it for the blame
    /// too: a requirement of it is met before the move that gives it.
    pub fn see_through(&mut self, var: Rg) {
        if let Ok(at) = self.shared.binary_search_by_key(&var, |s| s.0) {
            self.shared[at].2 = Shared::Both;
        }
    }

    /// Lists shared variable `var`: the value that gives it is copied.
    pub fn list_copy(&mut self, var: Rg) {
        if let Ok(at) = self.shared.binary_search_by_key(&var, |s| s.0) {
            let by = &mut self.shared[at].2;
            *by = match by {
                Shared::Both | Shared::Blame => Shared::Blame,
                Shared::View | Shared::Flow | Shared::Own => Shared::Own,
            };
        }
    }

    /// Has the requirements from edge `from` on, of an inferred type
    /// argument's region, blamed where the region first flows in (the
    /// argument that gives it), or only where it alone does (`lone`).
    pub fn blame_flow(&mut self, from: usize, lone: bool) {
        (self.flows).extend((from as u32..self.edges.len() as u32).map(|index| (index, lone)));
    }

    /// The requirement blamed in place of `index` by [`Graph::blame_flow`].
    fn flow_of(&self, index: u32) -> Option<u32> {
        let at = self.flows.binary_search_by_key(&index, |f| f.0).ok()?;
        let own = self.edges[index as usize];
        let into = own.long;
        // Its own equality's other half is no flow.
        let mirrors = |e: Edge| (e.long, e.source) == (own.short, own.source);
        let mut flows = (0..self.edges.len() as u32).filter(|&k| {
            let e = self.edges[k as usize];
            e.short == into && e.long != into && self.blame_class(k) == Order::Plain && !mirrors(e)
        });
        let first = flows.next()?;
        (!self.flows[at].1 || flows.next().is_none()).then_some(first)
    }

    /// Records what the requirements from edge `from` on move.
    pub fn moves_from(&mut self, from: usize, what: Moved) {
        if from < self.edges.len() {
            (self.moves).push((from as u32, self.edges.len() as u32, what));
        }
    }

    /// Marks the requirements from edge `from` on as the equalities of a
    /// projection's arguments with those of the same associated type,
    /// which the blame meets as an alias's.
    pub fn equates_from(&mut self, from: usize) {
        if from < self.edges.len() {
            // Those of the projections among them are within.
            while self.projected.last().is_some_and(|r| r.0 as usize >= from) {
                self.projected.pop();
            }
            self.projected.push((from as u32, self.edges.len() as u32));
        }
    }

    fn equates_projections(&self, index: u32) -> bool {
        let at = self.projected.partition_point(|r| r.1 <= index);
        self.projected.get(at).is_some_and(|r| r.0 <= index)
    }

    /// Marks the requirements from edge `from` on as those of a region of
    /// `closure`'s signature that only its body gives ([`Graph::unnamed`]).
    pub fn unnamed_from(&mut self, from: usize, closure: u32) {
        (self.unnamed).extend((from as u32..self.edges.len() as u32).map(|k| (k, closure)));
    }

    /// The closure whose signature the failure along `path` leaves a
    /// region of its body in where nothing outside gives one, and whether
    /// that is a borrow of the body's own storage (not an input's
    /// lifetime).
    pub fn unnamed_at(&self, path: &[u32]) -> Option<(u32, bool)> {
        let (first, last) = (path.first()?, path.last()?);
        let at = (self.unnamed.binary_search_by_key(last, |u| u.0)).ok()?;
        let from = self.edges[*first as usize].long;
        let own = match self.scope_of(self.number(from))? {
            Scope::Local { .. } => true,
            Scope::Placeholder { annotated, .. } => {
                let captured = self.bodies.iter().any(|b| b.receiver == from);
                (captured || annotated).then_some(captured)?
            }
            Scope::Exterior { .. } => return None,
        };
        Some((self.unnamed[at].1, own))
    }

    /// The closure whose input's late-bound lifetime the failure along
    /// `path` leaves, blamed at no annotation, and the region outside it
    /// that lifetime reaches.
    pub fn late_escape(&self, path: &[u32]) -> Option<(u32, Rg)> {
        let (first, last) = (path.first()?, path.last()?);
        let (from, to) = (self.edges[*first as usize], self.edges[*last as usize]);
        let own = |rg: Rg| self.scope_of(self.number(rg));
        let late = matches!(own(from.long), Some(Scope::Placeholder { at: NONE, .. }))
            && !self.bodies.iter().any(|b| b.receiver == from.long);
        (late && matches!(own(to.short), Some(Scope::Exterior { .. })))
            .then_some((to.source, to.long))
    }

    /// What leads to region `to` by the requirements of closure body
    /// `closure`, along `path` at least.
    pub fn sources_of(&self, closure: u32, to: Rg, path: &[u32]) -> Sources {
        let mut found = Sources::default();
        let Some(body) = self.bodies.iter().find(|b| b.node == closure) else {
            return found;
        };
        let outer = |rg: Rg| match rg >> TAG {
            VARIABLE => (rg & INDEX) < body.vars,
            HIDDEN => (rg & INDEX) < body.hidden.0,
            _ => rg != LOCAL,
        };
        let (before, rest) = self.edges.split_at(body.edges.0 as usize);
        let made = &rest[..(body.edges.1 - body.edges.0) as usize];
        let through = path.iter().map(|&k| self.edges[k as usize].short);
        if let Some(rg) = through.take_while(|&rg| rg != to).find(|&rg| outer(rg)) {
            let mut given = false;
            leading_to(before, rg, |long| {
                let open = long >> TAG == VARIABLE;
                given |= !open;
                open
            });
            (found.outside, found.open) = (true, !given);
            return found;
        }
        leading_to(made, to, |long| match self.scope_of(self.number(long)) {
            Some(scope) => {
                found.inputs += usize::from(matches!(scope, Scope::Placeholder { .. }));
                false
            }
            None => {
                found.outside |= outer(long);
                true
            }
        });
        found
    }

    /// Marks the requirements from edge `from` on as a borrowed place's,
    /// which the blame meets after every other.
    pub fn bound_from(&mut self, from: usize) {
        self.bounds.extend(from as u32..self.edges.len() as u32);
    }

    /// A fresh semantic variable; it outlives the local region.
    pub fn var(&mut self) -> Rg {
        let var = VARIABLE << TAG | (self.vars & INDEX);
        self.vars += 1;
        self.require(var, LOCAL, NONE);
        self.limit();
        var
    }

    /// [`Graph::var`] for a region the typing shares with `twin` (or,
    /// when [`NONE`], with the first region a requirement relates it to):
    /// a use's type argument is the type its first value gave it, and a
    /// copied aggregate keeps its source's regions. The variable of its
    /// own keeps the check exact; the blame search and the view treat
    /// both as one region ([`Graph::merged`]).
    pub fn shared_var(&mut self, twin: Rg, by: Shared) -> Rg {
        let var = self.var();
        self.shared.push((var, twin, by));
        var
    }

    /// The region `rg` counts as in the listing.
    pub fn listed(&self, mut rg: Rg) -> Rg {
        while let Ok(at) = self.shared.binary_search_by_key(&rg, |s| s.0) {
            rg = self.shared[at].1;
        }
        rg
    }

    /// Makes shared variable `var` count as `twin`, the region its source
    /// writes for it.
    pub fn share(&mut self, var: Rg, twin: Rg) {
        if let Ok(at) = self.shared.binary_search_by_key(&var, |s| s.0) {
            self.shared[at] = (var, twin, Shared::Both);
        }
    }

    /// Makes shared variable `var` a region of its own.
    pub fn unshare(&mut self, var: Rg) {
        if let Ok(at) = self.shared.binary_search_by_key(&var, |s| s.0) {
            self.shared[at].2 = Shared::Own;
        }
    }

    /// The region each region counts as when shared variables count as
    /// their twins, by graph number (for the blame, only those it
    /// shares); empty without shared variables.
    pub fn merged(&self, blame: bool) -> Vec<u32> {
        if self.shared.is_empty() {
            return Vec::new();
        }
        let mut twins: Vec<Rg> = self.shared.iter().map(|s| s.1).collect();
        // Not another variable still waiting for its own.
        let waiting = |rg: Rg, twins: &[Rg]| {
            (self.shared.binary_search_by_key(&rg, |s| s.0)).is_ok_and(|at| twins[at] == NONE)
        };
        // What flows into a variable first gives it its region, before
        // anything a bound relates it to.
        for flows_in in [true, false] {
            for e in &self.edges {
                let (at, other) = match flows_in {
                    true => (e.short, e.long),
                    false => (e.long, e.short),
                };
                if other != LOCAL
                    && !(flows_in && e.goal)
                    && let Ok(at) = self.shared.binary_search_by_key(&at, |s| s.0)
                    && twins[at] == NONE
                    && !waiting(other, &twins)
                {
                    twins[at] = other;
                }
            }
        }
        let mut of: Vec<u32> = (0..self.count() as u32).collect();
        let counts = |by: Shared| match by {
            Shared::Both => true,
            Shared::View | Shared::Flow => !blame,
            Shared::Blame => blame,
            Shared::Own => false,
        };
        for (&(var, _, by), twin) in self.shared.iter().zip(twins) {
            if twin != NONE && counts(by) {
                let (var, twin) = (self.number(var), self.number(twin));
                let (var, twin) = (representative(&mut of, var), representative(&mut of, twin));
                of[var as usize] = twin;
            }
        }
        for at in 0..of.len() as u32 {
            of[at as usize] = representative(&mut of, at);
        }
        of
    }

    /// A placeholder or variable of a higher-ranked relation's universe.
    pub fn hidden(&mut self, universe: u32, placeholder: bool) -> Rg {
        let rg = HIDDEN << TAG | (self.hidden.len() as u32 & INDEX);
        self.hidden.push(Hidden {
            universe,
            placeholder,
            param: false,
            scope: None,
        });
        self.limit();
        rg
    }

    /// The region of type parameter `key` (its type), created on first
    /// need.
    pub fn param(&mut self, key: u32) -> Rg {
        if let Some(&rg) = self.params.get(&key) {
            return rg;
        }
        let rg = HIDDEN << TAG | (self.hidden.len() as u32 & INDEX);
        self.hidden.push(Hidden {
            universe: 0,
            placeholder: true,
            param: true,
            scope: None,
        });
        self.limit();
        self.params.insert(key, rg);
        rg
    }

    /// The region [`Graph::param`] gave type `key`, if it did.
    pub fn known_param(&self, key: u32) -> Option<Rg> {
        self.params.get(&key).copied()
    }

    /// Projection region `rg` outlives what all of `components` do.
    pub fn alias(&mut self, rg: Rg, components: Vec<Rg>) {
        self.aliases.insert(rg, components);
    }

    /// The parameters' and projections' regions, for
    /// [`Graph::restore_params`].
    pub fn saved_params(&self) -> FxMap<u32, Rg> {
        self.params.clone()
    }

    pub fn restore_params(&mut self, saved: FxMap<u32, Rg>) {
        self.params = saved;
    }

    /// Forgets the projections' regions: the next requirement of one
    /// makes it under the bounds known then.
    pub fn renew_aliases(&mut self) {
        let aliases = &self.aliases;
        self.params.retain(|_, rg| !aliases.contains_key(rg));
    }

    /// Gives the type parameter of region `outer` another, with the bounds
    /// of `outer`, for a body that knows more of it.
    pub fn renew_param(&mut self, outer: Rg) -> Rg {
        let Some((&key, _)) = self.params.iter().find(|&(_, &rg)| rg == outer) else {
            return outer;
        };
        self.params.remove(&key);
        let own = self.param(key);
        for at in 0..self.assumptions.len() {
            let (long, short) = self.assumptions[at];
            if long == outer {
                self.assumptions.push((own, short));
            }
        }
        own
    }

    /// Whether `rg` is a type parameter's region ([`Graph::param`]): a
    /// requirement from it is a type test (rustc's `T: 'a`).
    pub fn is_param(&self, rg: Rg) -> bool {
        rg >> TAG == HIDDEN
            && self
                .hidden
                .get((rg & INDEX) as usize)
                .is_some_and(|h| h.param)
    }

    /// Whether `rg` is a body's own scope: its locals' region.
    pub fn is_local(&self, rg: Rg) -> bool {
        let scope = (rg >> TAG == HIDDEN).then(|| self.hidden.get((rg & INDEX) as usize));
        let local = |h: &Hidden| matches!(h.scope, Some(Scope::Local { .. }));
        rg == LOCAL || scope.flatten().is_some_and(local)
    }

    /// Whether `rg` is a quantified obligation's placeholder.
    pub fn is_placeholder(&self, rg: Rg) -> bool {
        let hidden = (rg >> TAG == HIDDEN).then(|| self.hidden.get((rg & INDEX) as usize));
        (hidden.flatten()).is_some_and(|h| h.placeholder && !h.param && h.scope.is_none())
    }

    /// A closure body's scope region (within scope `parent`, or
    /// [`NONE`]) and its exterior region: rigid in the check only. The
    /// walk from the scope does not pass the local region (every
    /// variable outlives it), and reaches the exterior of its own or an
    /// enclosing closure only by an escape; nothing else may not outlive
    /// the exterior.
    pub fn scope(&mut self, parent: Rg, node: u32) -> (Rg, Rg) {
        let local = HIDDEN << TAG | (self.hidden.len() as u32 & INDEX);
        self.scope_nodes.insert(local, node);
        let exterior = local + 1;
        for scope in [Scope::Local { parent }, Scope::Exterior { of: local }] {
            self.hidden.push(Hidden {
                universe: 0,
                placeholder: true,
                param: false,
                scope: Some(scope),
            });
        }
        self.limit();
        (local, exterior)
    }

    /// A closure signature's own region in its body: a placeholder
    /// within scope `parent`, outliving the body's regions but not its
    /// exterior ([`Graph::walk`]).
    pub fn scoped_placeholder(&mut self, parent: Rg, annotated: bool, at: u32) -> Rg {
        let rg = HIDDEN << TAG | (self.hidden.len() as u32 & INDEX);
        self.hidden.push(Hidden {
            universe: 0,
            placeholder: true,
            param: false,
            scope: Some(Scope::Placeholder {
                of: parent,
                annotated,
                at,
            }),
        });
        self.limit();
        rg
    }

    /// Whether path `path` leads from one of the owner's lifetimes to
    /// another or `'static`.
    pub fn between_given(&self, path: &[u32]) -> bool {
        let given = |rg: Rg| rg == STATIC || rg >> TAG == UNIVERSAL;
        let edge = |k: Option<&u32>| k.map(|&k| self.edges[k as usize]);
        edge(path.first()).is_some_and(|e| given(e.long))
            && edge(path.last()).is_some_and(|e| given(e.short))
    }

    /// Blamed path `path` without the requirements that name a lifetime of
    /// the owner by its alias, and whether one led in and one out.
    pub fn unaliased<'p>(&self, path: &'p [u32]) -> (&'p [u32], (bool, bool)) {
        let (from, to) = self.alias_edges;
        let named = |k: &u32| !(from <= *k && *k < to);
        match (path.iter().position(named), path.iter().rposition(named)) {
            (Some(first), Some(last)) => {
                let ends = (first > 0, last + 1 < path.len());
                (&path[first..=last], ends)
            }
            _ => (path, (false, false)),
        }
    }

    /// Whether blamed path `path` starts at a higher-ranked relation's
    /// placeholder.
    pub fn leaves_relation(&self, path: &[u32]) -> bool {
        path.first().is_some_and(|&first| {
            self.relation_placeholder(self.number(self.edges[first as usize].long))
        })
    }

    /// The source a blamed path `path` (requirement indices from the
    /// failing region `from` on) is blamed at when it leaves through closure
    /// bodies: per body, innermost first, of which the failing region is
    /// exterior, its closure expression when the path reaches an exterior
    /// region through the body's own requirements and regions (rustc
    /// propagates such a closure requirement to its owner, at the closure:
    /// `move||x` of `x: &'a T` called as `&'static T`; `|s| b.pay(s)`
    /// through the call's own variable), or leaves the body through a
    /// region of a closure it returns (`move |p| move || x`, whose result
    /// the exterior meets). `None` when it does not, nor for a `settled`
    /// path within one body: of the owner's own lifetimes, which the body
    /// is checked with; through closures in one it is the closure in the
    /// outermost, whose own body meets the lifetime there, but the
    /// outermost for what a closure in it requires of a `captured` value,
    /// when not to be `'static`.
    pub fn propagated_source(
        &self,
        from: Rg,
        path: &[u32],
        (settled, captured): (bool, bool),
    ) -> Option<u32> {
        let &first = path.first()?;
        let u = self.origin(from);
        let mut within: Vec<&BodyMark> = self
            .bodies
            .iter()
            .filter(|b| b.edges.0 <= first && first < b.edges.1)
            .collect();
        within.sort_by_key(|b| b.edges.1 - b.edges.0);
        let last = path.len() - 1;
        let outermost = within.last().map(|b| b.node);
        let (mut at, mut k, mut before) = (None, 0, (0, 0));
        for b in within {
            let inner = |rg: Rg| match rg >> TAG {
                VARIABLE => (rg & INDEX) >= b.vars,
                HIDDEN => (rg & INDEX) >= b.hidden.0,
                _ => false,
            };
            if inner(u) {
                break;
            }
            let mut found = None;
            for (j, &index) in path.iter().enumerate().skip(k) {
                let outside = !(b.edges.0 <= index && index < b.edges.1);
                if outside || !inner(self.edges[index as usize].short) {
                    found = Some(j);
                    break;
                }
            }
            let Some(j) = found else {
                break;
            };
            let inside = b.edges.0 <= path[j] && path[j] < b.edges.1;
            if settled && j == last && inside && outermost == Some(b.node) {
                let required = before.0 <= path[j] && path[j] < before.1;
                let to_static = self.edges[path[j] as usize].short == STATIC;
                return match captured && required && !to_static {
                    true => at.and(outermost),
                    false => at,
                };
            }
            (at, k, before) = (Some(b.node), j, b.edges);
        }
        at
    }

    /// The region shared variable `rg` counts as for the blame, `rg` of
    /// any other or one that waits for its value.
    fn origin(&self, mut rg: Rg) -> Rg {
        while let Ok(at) = self.shared.binary_search_by_key(&rg, |s| s.0)
            && matches!(self.shared[at].2, Shared::Both | Shared::Blame)
            && self.shared[at].1 != NONE
        {
            rg = self.shared[at].1;
        }
        rg
    }

    /// The hidden region numbered `number`.
    fn tagged(&self, number: u32) -> Option<Rg> {
        let at = number.checked_sub(2 + self.universals + self.vars)?;
        Some(HIDDEN << TAG | at & INDEX)
    }

    /// Whether `rg` is a late-bound lifetime of a closure's inputs.
    pub fn is_late(&self, rg: Rg) -> bool {
        matches!(
            self.scope_of(self.number(rg)),
            Some(Scope::Placeholder { .. })
        ) && !self.bodies.iter().any(|b| b.env == rg)
    }

    /// Whether region `rg` is a higher-ranked relation's placeholder.
    pub fn is_relation(&self, rg: Rg) -> bool {
        self.relation_placeholder(self.number(rg))
    }

    /// Whether a numbered region is a higher-ranked relation's
    /// placeholder.
    fn relation_placeholder(&self, number: u32) -> bool {
        let first_hidden = 2 + self.universals + self.vars;
        number.checked_sub(first_hidden).is_some_and(|at| {
            let h = &self.hidden[at as usize];
            h.placeholder && !h.param && h.scope.is_none() && h.universe > 0
        })
    }

    /// The closure expression of scope region `scope`.
    pub fn scope_node(&self, scope: Rg) -> Option<u32> {
        self.scope_nodes.get(&scope).copied()
    }

    /// The scope kind of a numbered region.
    fn scope_of(&self, number: u32) -> Option<Scope> {
        let first_hidden = 2 + self.universals + self.vars;
        let at = number.checked_sub(first_hidden)?;
        self.hidden[at as usize].scope
    }

    /// Whether scope `u` (a graph number) lies within scope `of` (a
    /// tagged region).
    fn within(&self, u: u32, of: Rg) -> bool {
        let mut at = u;
        loop {
            if at == self.number(of) {
                return true;
            }
            match self.scope_of(at) {
                Some(Scope::Local { parent: of } | Scope::Placeholder { of, .. }) if of != NONE => {
                    at = self.number(of)
                }
                _ => return false,
            }
        }
    }

    pub fn require(&mut self, long: Rg, short: Rg, source: u32) {
        self.require_as(long, short, source, false);
    }

    /// [`Graph::require`], marked as an object binding's requirement with
    /// `binding`.
    pub fn require_as(&mut self, long: Rg, short: Rg, source: u32, binding: bool) {
        if long == short || long == STATIC {
            return;
        }
        self.edges.push(Edge {
            long,
            short,
            source,
            binding,
            quiet: false,
            goal: false,
        });
        if self.exceeds(self.edges.len()) {
            self.overflow = true;
        }
    }

    /// Makes the requirements from edge `from` on [`Edge::quiet`], but an
    /// object binding's.
    pub fn quiet(&mut self, from: usize) {
        for e in &mut self.edges[from..] {
            e.quiet = !e.binding;
        }
    }

    /// Drops the [`Edge::quiet`] requirements of edges `made`, of code that
    /// is not reached.
    pub fn unreached(&mut self, made: std::ops::Range<usize>) {
        for e in self.edges[made].iter_mut().filter(|e| e.quiet) {
            e.long = e.short;
        }
    }

    /// Marks the requirements from edge `from` on as what a use requires
    /// of a type argument that is a given region itself (written, an
    /// expected type's, a constructor's operand): blamed before an alias's
    /// equality. Nothing flows by one, so it gives no shared variable its
    /// region.
    pub fn goal(&mut self, from: usize) {
        for e in &mut self.edges[from..] {
            e.goal = true;
        }
    }

    /// An assumption; an implied reflexive one, or one of `'static`, is
    /// trivial, an explicit one (`'a: 'a`) is kept.
    pub fn assume(&mut self, long: Rg, short: Rg, explicit: bool) {
        if (long == short || long == STATIC) && !explicit {
            return;
        }
        self.assumptions.push((long, short));
        if self.exceeds(self.assumptions.len()) {
            self.overflow = true;
        }
    }

    fn limit(&mut self) {
        if self.exceeds(self.count()) {
            self.overflow = true;
        }
    }

    /// Of two regions around a closure, `long` outlives `short` where its
    /// inputs are well formed: no assumption ([`Graph::raised`]).
    pub fn order(&mut self, long: Rg, short: Rg) {
        self.orders.push((long, short));
    }

    /// Whether `count` regions, requirements or assumptions are too many.
    fn exceeds(&self, count: usize) -> bool {
        count as u64 > crate::names::room(self.hosted, LIMIT)
    }

    /// Whether `work` is too much.
    fn exhausted(&self, work: u64) -> bool {
        work > crate::names::room(self.hosted, WORK)
    }

    /// The number of regions, `'static` and the local region included.
    pub fn count(&self) -> usize {
        2 + self.universals as usize + self.vars as usize + self.hidden.len()
    }

    /// The region's graph number.
    pub fn number(&self, rg: Rg) -> u32 {
        number(self.universals, self.vars, rg)
    }

    /// Whether a numbered region is rigid: `'static`, local, universal or
    /// a placeholder.
    fn rigid(&self, number: u32) -> bool {
        let first_var = 2 + self.universals;
        let first_hidden = first_var + self.vars;
        number < first_var
            || (number >= first_hidden && self.hidden[(number - first_hidden) as usize].placeholder)
    }

    /// Lists the requirements by their long region, in creation order (a
    /// counting sort), for the walks.
    fn leaving(&self, s: &mut CheckScratch) {
        let n = self.count();
        s.start.clear();
        s.start.resize(n + 1, 0);
        for e in &self.edges {
            s.start[self.number(e.long) as usize + 1] += 1;
        }
        for at in 0..n {
            s.start[at + 1] += s.start[at];
        }
        s.adjacent.clear();
        s.adjacent.resize(self.edges.len(), 0);
        s.fill.clear();
        s.fill.extend_from_slice(&s.start[..n]);
        for (index, e) in self.edges.iter().enumerate() {
            let long = self.number(e.long) as usize;
            s.adjacent[s.fill[long] as usize] = index as u32;
            s.fill[long] += 1;
        }
    }

    /// The blamed source of the first rigid region a rigid region must
    /// outlive but may not ([`Graph::blame`]; `Ok(None)` when every
    /// requirement holds), or `Err(())` when the walks exceed [`WORK`]
    /// steps.
    pub fn check(&self, scratch: &mut CheckScratch) -> Result<Option<u32>, ()> {
        let n = self.count();
        let universals = self.universals as usize;
        self.leaving(scratch);
        if scratch.seen.len() < n {
            scratch.seen.resize(n, 0);
        }
        scratch.work = 0;
        let mut closure = Closure::new(self);
        let first_hidden = 2 + universals + self.vars as usize;
        // A type parameter's outlives tests come first (rustc's
        // `check_type_tests` before `check_universal_regions`:
        // `required-results/escape`, `need(x)` before `&v: 'static`).
        let hidden = |param: bool| {
            (first_hidden..n).filter(move |&at| {
                let h = &self.hidden[at - first_hidden];
                h.placeholder && h.param == param
            })
        };
        let rigid_sources = hidden(true).chain(1..2 + universals).chain(hidden(false));
        let own_scope = |g: &Self, u: u32| {
            matches!(
                g.scope_of(u),
                Some(Scope::Local { .. } | Scope::Placeholder { .. })
            )
        };
        scratch.entered = None;
        (scratch.chosen, scratch.flow) = (NONE, NONE);
        scratch.hop = NONE;
        scratch.level = NONE;
        let mut found = None;
        for u in rigid_sources {
            if let Some(to) = self.walk(u as u32, &mut closure, scratch)? {
                found = Some((u as u32, to));
                break;
            }
        }
        // With closure bodies, the first failure in the reference's order
        // (each walk again, so only once one fails).
        if found.is_some() && !self.bodies.is_empty() {
            let spent = scratch.work;
            scratch.work = 0;
            match self.ordered_failure(&mut closure, scratch) {
                Ok(Some(f)) => found = Some(f),
                _ => (scratch.hop, scratch.level) = (NONE, NONE),
            }
            scratch.work = spent;
        }
        if let Some((u, to)) = found {
            let u = u as usize;
            {
                let first = match self.bodies.is_empty() {
                    true => self
                        .failing_test(scratch, &mut closure)
                        .or_else(|| self.first_failing(u as u32, scratch, &mut closure)),
                    false => None,
                };
                let (mut at, to) = match first {
                    Some((k, to)) => {
                        let led = scratch.flow == k && scratch.path.contains(&k);
                        if k != scratch.chosen && !led {
                            scratch.path.clear();
                            scratch.path.push(k);
                            scratch.chosen = NONE;
                        }
                        (self.edges[k as usize].source, to)
                    }
                    None => {
                        let mut at = self.blame(u as u32, to, scratch, &mut closure);
                        if let Some(own) =
                            self.closure_failure((u as u32, to), scratch, &mut closure)
                        {
                            at = self.blame(own, to, scratch, &mut closure);
                        }
                        (at, to)
                    }
                };
                if self.bodies.is_empty()
                    && let Some(k) = self.preferred_route(u as u32, to, scratch)
                {
                    scratch.path.clear();
                    scratch.path.push(k);
                    at = self.edges[k as usize].source;
                }
                (scratch.hop, scratch.level) = (NONE, NONE);
                // A region outside a closure reaching the closure's own
                // late-bound region: the reference blames the body's
                // requirement on the found path (the closure's own check,
                // its captures free), which the caller locates by span.
                scratch.entered = match self.scope_of(to) {
                    Some(Scope::Placeholder { of, .. })
                        if !(own_scope(self, u as u32) && self.within(u as u32, of)) =>
                    {
                        Some(of)
                    }
                    _ => None,
                };
                // A closure's annotated region reaching its exterior is
                // blamed at the requirement into the exterior, the
                // closure's (the reference's propagated requirement:
                // `generic-context/uncontextual-identity`; a binder's is
                // blamed in the body: `execution-self/input-escape`).
                scratch.into_relation = self.relation_placeholder(to);
                // One whose reference's referent names a type parameter
                // is blamed at its annotation (`|s: &T| s` at `&T`, the
                // reference's; `inherited-input-regions/generic-elided-escape`).
                if let (
                    Some(Scope::Placeholder {
                        annotated: true,
                        at: own,
                        ..
                    }),
                    Some(Scope::Exterior { .. }),
                    Some(&last),
                ) = (
                    self.scope_of(u as u32),
                    self.scope_of(to),
                    scratch.path.last(),
                ) {
                    return Ok(Some(if own != NONE {
                        own
                    } else {
                        self.edges[last as usize].source
                    }));
                }
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// The first failure `(start, reached)` in the reference's order over
    /// closure bodies, rustc's per-body borrow checks: the owner's own type
    /// tests, the universal regions (a closure's requirements between them
    /// propagate to its owner); then each closure body in completion order
    /// (innermost first, siblings in source order), its own type tests then
    /// its own scope regions and placeholders; then the owner's other
    /// placeholders (`a7`, `a8`, `b1`–`b7`, `fx1`;
    /// `projected-captures/nested-input-escape`). A type parameter's test
    /// belongs to its requirement's body; a closure body's projection
    /// component requirements ([`Graph::component_pairs`]) are walked only
    /// from that body's pass on, so a universal region failing through one
    /// fails with that body's type tests. The filters are left in the scratch
    /// for the blame. Only run once a failure is known; each pass's walks are
    /// [`Graph::check`]'s.
    fn ordered_failure(
        &self,
        closure: &mut Closure,
        s: &mut CheckScratch,
    ) -> Result<Option<(u32, u32)>, ()> {
        let n = self.count();
        let universals = 2 + self.universals as usize;
        let first_hidden = universals + self.vars as usize;
        // Innermost body per requirement: outer bodies (completed later)
        // first, inner ones overwrite their ranges.
        s.edge_body.clear();
        s.edge_body.resize(self.edges.len(), OWNER);
        for (b, mark) in self.bodies.iter().enumerate().rev() {
            for e in mark.edges.0..mark.edges.1.min(self.edges.len() as u32) {
                s.edge_body[e as usize] = b as u32;
            }
        }
        // Per requirement, the first pass that walks it: a closure body's
        // projection component requirement its body's, any other the
        // first.
        let pairs: FxMap<(Rg, Rg), ()> = self.component_pairs.iter().map(|&p| (p, ())).collect();
        let mut tested: Vec<bool> = vec![false; self.bodies.len()];
        s.edge_level.clear();
        s.edge_level
            .extend(self.edges.iter().enumerate().map(|(index, e)| {
                let b = s.edge_body[index];
                if b == OWNER || !pairs.contains_key(&(e.long, e.short)) {
                    return 0;
                }
                tested[b as usize] = true;
                b + 1
            }));
        // Innermost body per hidden region made while walking it.
        let mut hidden_body: Vec<u32> = vec![OWNER; self.hidden.len()];
        for (b, mark) in self.bodies.iter().enumerate().rev() {
            for h in mark.hidden.0..mark.hidden.1.min(self.hidden.len() as u32) {
                hidden_body[h as usize] = b as u32;
            }
        }
        let by_node: FxMap<u32, u32> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(b, m)| (m.node, b as u32))
            .collect();
        let body_of_scope = |scope: Rg| {
            self.scope_nodes
                .get(&scope)
                .and_then(|node| by_node.get(node))
                .copied()
        };
        // Each placeholder's body (kind 1) and each type parameter's per
        // body its tests are in (kind 0).
        let mut groups: Vec<(u32, u8, u32)> = Vec::new();
        for at in first_hidden..n {
            let h = &self.hidden[at - first_hidden];
            if !h.placeholder {
                continue;
            }
            if h.param {
                for k in s.start[at]..s.start[at + 1] {
                    groups.push((s.edge_body[s.adjacent[k as usize] as usize], 0, at as u32));
                }
                continue;
            }
            let tagged = HIDDEN << TAG | ((at - first_hidden) as u32 & INDEX);
            let b = match h.scope {
                Some(Scope::Local { .. }) => body_of_scope(tagged),
                Some(Scope::Exterior { of } | Scope::Placeholder { of, .. }) => body_of_scope(of),
                None => Some(hidden_body[at - first_hidden]),
            };
            groups.push((b.unwrap_or(OWNER), 1, at as u32));
        }
        let rank = |b: u32| if b == OWNER { 0 } else { b + 1 };
        groups.sort_unstable_by_key(|&(b, kind, at)| (rank(b), kind, at));
        groups.dedup();
        let mut pass = |s: &mut CheckScratch,
                        u: u32,
                        hop: u32,
                        level: u32|
         -> Result<Option<(u32, u32)>, ()> {
            s.hop = hop;
            s.level = level;
            Ok(self.walk(u, closure, s)?.map(|to| (u, to)))
        };
        let owner_end = groups.partition_point(|&(b, kind, _)| b == OWNER && kind == 0);
        for &(b, _, u) in &groups[..owner_end] {
            if let Some(f) = pass(s, u, b, 0)? {
                return Ok(Some(f));
            }
        }
        let mut failing: Vec<(u32, u32)> = Vec::new();
        for u in 1..universals as u32 {
            match pass(s, u, NONE, 0) {
                Ok(f) => failing.extend(f),
                Err(()) if failing.is_empty() => return Err(()),
                Err(()) => break,
            }
        }
        if !failing.is_empty() {
            return Ok(Some(self.earliest(&failing, s, closure)));
        }
        // Then in time: each closure body's group where it completed (its
        // type tests, its universal regions' paths through its projection
        // tests, its own regions), each owner placeholder where it was made
        // (`receiver-adapters/quantified-identity`: a call's higher-ranked
        // bound after the closure it relates).
        let rest = &mut groups[owner_end..];
        rest.sort_unstable_by_key(|&(b, kind, at)| match b {
            OWNER => (at - first_hidden as u32, 1, 0, kind, at),
            _ => (self.bodies[b as usize].hidden.1, 0, b, kind, at),
        });
        let (mut at, mut level) = (0, 0);
        while at < rest.len() {
            let b = rest[at].0;
            if b == OWNER {
                if let Some(f) = pass(s, rest[at].2, NONE, level)? {
                    return Ok(Some(f));
                }
                at += 1;
                continue;
            }
            level = rank(b);
            let end = at + rest[at..].partition_point(|g| g.0 == b);
            let tests = at + rest[at..end].partition_point(|g| g.1 == 0);
            for &(_, _, u) in &rest[at..tests] {
                if let Some(f) = pass(s, u, b, level)? {
                    return Ok(Some(f));
                }
            }
            if tested[b as usize] {
                for u in 1..universals as u32 {
                    if let Some(f) = pass(s, u, NONE, level)? {
                        return Ok(Some(f));
                    }
                }
            }
            for &(_, _, u) in &rest[tests..end] {
                if let Some(f) = pass(s, u, NONE, level)? {
                    return Ok(Some(f));
                }
            }
            at = end;
        }
        s.hop = NONE;
        s.level = NONE;
        Ok(None)
    }

    /// Of the owner's `failing` regions (not empty), each with the region it
    /// fails at, the one whose blamed requirement was made first: a failure
    /// within closure bodies alone, innermost first, after the owner's, whose
    /// lifetimes come before what it borrows of its locals. One that only
    /// leads to another of them is that one's. Blames as many as [`WORK`]
    /// allows, in the regions' order.
    fn earliest(
        &self,
        failing: &[(u32, u32)],
        s: &mut CheckScratch,
        closure: &mut Closure,
    ) -> (u32, u32) {
        let mut first = failing[0];
        if failing.len() == 1 {
            return first;
        }
        let (mut best, mut work) = ((u32::MAX, true, u32::MAX), 0);
        for &(u, to) in failing {
            self.blame(u, to, s, closure);
            let long = |k: &u32| self.number(self.edges[*k as usize].long);
            let fails = |k: &u32| failing.binary_search_by_key(&long(k), |f| f.0).is_ok();
            let body = |k: &u32| s.edge_body[*k as usize];
            if let Some((k, rest)) = s.path.split_first()
                && !rest.iter().any(fails)
            {
                let within = match s.path.iter().any(|k| body(k) == OWNER) {
                    true => 0,
                    false => 1 + body(k),
                };
                let made = (within, u == LOCAL, *k);
                if made < best {
                    (best, first) = (made, (u, to));
                }
            }
            work += (self.edges.len() + self.count()) as u64;
            if self.exhausted(work) {
                break;
            }
        }
        first
    }

    /// The region that fails toward `to` within a closure body the blamed
    /// path of `u`, the owner's region or one of its own, runs through: rustc
    /// checks that body
    /// first, its type tests, then for a captured local its receiver's
    /// region, which a mutable capture's reborrow and a moved one's borrow
    /// may not outlive. The
    /// test of an enclosing closure's own lifetime is that closure's,
    /// which meets it after `u`, unless this body fails itself. The
    /// filters for that region's blame are left in the scratch.
    fn closure_failure(
        &self,
        (u, to): (u32, u32),
        s: &mut CheckScratch,
        closure: &mut Closure,
    ) -> Option<u32> {
        let local = match self.scope_of(u) {
            Some(Scope::Local { .. }) => self.tagged(u).and_then(|u| self.scope_node(u)),
            _ => None,
        };
        let own = |body: &BodyMark| {
            body.env != NONE && (self.number(body.env) == u || local == Some(body.node))
        };
        let owner = u < 2 + self.universals;
        if !owner && !self.bodies.iter().any(own) || s.edge_body.is_empty() {
            return None;
        }
        let path = s.path.clone();
        let of = match self.scope_of(to) {
            Some(Scope::Placeholder { of, .. }) => self.scope_node(of),
            _ => None,
        };
        s.work = 0;
        self.leaving(s);
        for (b, body) in self.bodies.iter().enumerate() {
            let b = b as u32;
            let through = || path.iter().any(|&k| s.edge_body[k as usize] == b);
            if !(if owner { through() } else { own(body) }) {
                continue;
            }
            s.level = b + 1;
            s.hop = NONE;
            let env = ((u == LOCAL || !owner) && body.env != NONE).then(|| self.number(body.env));
            let env = env.filter(|&env| self.walk(env, closure, s) == Ok(Some(to)));
            // A borrow made through the receiver is met before the types'
            // tests, as is a closure's of a part of what lies there.
            let borrowed = env.is_some_and(|env| {
                self.blame(env, to, s, closure);
                self.leaving(s);
                let borrow = s.path.first().map(|&k| self.edges[k as usize].source);
                borrow.is_some_and(|at| {
                    self.part_sharers.contains(&at) || !self.bodies.iter().any(|b| b.node == at)
                })
            });
            let own = env.is_some() || of.is_none_or(|of| of == body.node);
            if own && !(borrowed && of.is_some()) {
                (s.level, s.hop) = (b + 1, b);
                let mut tested: Vec<Rg> = Vec::new();
                for k in body.edges.0..body.edges.1 {
                    let param = self.edges[k as usize].long;
                    if s.edge_body[k as usize] != b
                        || !self.is_param(param)
                        || tested.contains(&param)
                    {
                        continue;
                    }
                    tested.push(param);
                    let param = self.number(param);
                    let fails = self.walk(param, closure, s) == Ok(Some(to));
                    if fails || env.is_some() && s.seen[to as usize] == s.stamp {
                        return Some(param);
                    }
                }
                s.hop = NONE;
            }
            if env.is_some() {
                return env.filter(|_| local.is_none());
            }
        }
        None
    }

    /// The first declared type test ([`CheckScratch::tests`]) a rigid
    /// region reaches and may not hold, and the region it fails at: rustc
    /// checks a projection's test before the lifetimes
    /// (`result-contracts/header-wrong-lifetime`).
    fn failing_test(&self, s: &mut CheckScratch, closure: &mut Closure) -> Option<(u32, u32)> {
        if s.tests.is_empty() {
            return None;
        }
        let tests: Vec<u32> = (0..self.edges.len() as u32)
            .filter(|&k| {
                let e = self.edges[k as usize];
                s.tests.contains(&(e.long, e.short))
            })
            .collect();
        let mut best: Option<(u32, u32)> = None;
        s.work = 0;
        for u in 1..2 + self.universals {
            let mut reached = vec![false; self.count()];
            reached[u as usize] = true;
            let mut queue = vec![u];
            while let Some(at) = queue.pop() {
                let (lo, hi) = (s.start[at as usize], s.start[at as usize + 1]);
                s.work += u64::from(hi - lo) + 1;
                for k in lo..hi {
                    let e = self.edges[s.adjacent[k as usize] as usize];
                    let short = self.number(e.short);
                    if !std::mem::replace(&mut reached[short as usize], true) {
                        queue.push(short);
                    }
                }
            }
            for &k in &tests {
                if best.is_some_and(|(b, _)| b <= k) {
                    break;
                }
                if !reached[self.number(self.edges[k as usize].long) as usize] {
                    continue;
                }
                s.stamp += 1;
                match self.walk_on(u, k, closure, s) {
                    Ok(Some(to)) => best = Some((k, to)),
                    Ok(None) => {}
                    Err(()) => return best,
                }
            }
        }
        best
    }

    /// Of the requirements leaving a rigid region that may not hold what
    /// they lead to, the first in creation order, the aliases' equalities
    /// before every other, a borrowed place's after, then the quiet ones;
    /// and the region it fails at. `found` is the first failing rigid region: a
    /// type parameter's tests are blamed on their own.
    fn first_failing(
        &self,
        found: u32,
        s: &mut CheckScratch,
        closure: &mut Closure,
    ) -> Option<(u32, u32)> {
        let of = self.merged(true);
        let class_of = |number: u32| of.get(number as usize).copied().unwrap_or(number);
        // The members of each class, for the shared variables.
        let mut members: FxMap<u32, Vec<u32>> = FxMap::default();
        for (at, &class) in of.iter().enumerate() {
            if at as u32 != class {
                members.entry(class).or_default().push(at as u32);
            }
        }
        let known = self.known_goals();
        let first_hidden = 2 + self.universals + self.vars;
        let param = |u: u32| {
            u.checked_sub(first_hidden)
                .is_some_and(|at| self.hidden[at as usize].param)
        };
        let rigid = (1..2 + self.universals)
            .chain((first_hidden..self.count() as u32).filter(|&u| self.rigid(u)));
        let mut best: Option<((Order, u32), u32)> = None;
        let mut owner = found;
        // Which rigid region's class last reached each region.
        let mut reached: FxMap<u32, u32> = FxMap::default();
        s.work = 0;
        for u in rigid.filter(|&u| param(u) == param(found)) {
            // The requirements leaving `u`, or a shared variable of its
            // class it reaches within the class.
            let mut out: Vec<(Order, u32)> = (known.iter())
                .filter(|&&(of, _)| of == u)
                .map(|&(_, index)| (Order::Goal, index))
                .collect();
            let mut inside = vec![u];
            let mut at = 0;
            while at < inside.len() {
                let from = inside[at] as usize;
                at += 1;
                for k in s.start[from]..s.start[from + 1] {
                    let index = s.adjacent[k as usize];
                    let short = self.number(self.edges[index as usize].short);
                    if class_of(short) != class_of(u) || !members.contains_key(&class_of(u)) {
                        let order = match self.blame_class(index) {
                            Order::Goal if u >= 2 + self.universals => Order::Plain,
                            order => order,
                        };
                        out.push((order, index));
                    } else if short != u && reached.insert(short, u) != Some(u) {
                        inside.push(short);
                    }
                }
            }
            out.sort_unstable();
            // What leads back to the class fails, if at all, on its own.
            s.stamp += 1;
            for &member in members.get(&class_of(u)).into_iter().flatten() {
                s.seen[member as usize] = s.stamp;
            }
            s.seen[class_of(u) as usize] = s.stamp;
            for key in out {
                if best.is_some_and(|(b, _)| b <= key) {
                    break;
                }
                match self.walk_on(u, key.1, closure, s) {
                    Ok(Some(to)) => {
                        best = Some((key, to));
                        owner = u;
                        break;
                    }
                    Ok(None) => {}
                    Err(()) => return best.map(|(key, to)| (key.1, to)),
                }
            }
        }
        let ((_, k), to) = best?;
        s.chosen = k;
        self.route(owner, k, to, s);
        if let Some(flow) = self.flow_of(k) {
            s.flow = flow;
            return Some((flow, to));
        }
        self.in_result(k, to, (s, closure), &|number| {
            let u = class_of(number);
            let owned = u == 1 || (2..2 + self.universals).contains(&u) || self.rigid(u);
            (u, owned && param(u) == param(found))
        })
        .or_else(|| {
            // A parallel requirement takes its place on the path.
            let last = self.latest_binding(k);
            for at in &mut s.path {
                *at = if *at == k { last } else { *at };
            }
            s.chosen = last;
            Some((last, to))
        })
    }

    /// States the path of a failure from rigid region `u` through
    /// requirement `k` to `to`: what gives `u`'s region to the one `k`
    /// leaves, `k`, and the fewest requirements from there.
    fn route(&self, u: u32, k: u32, to: u32, s: &mut CheckScratch) {
        s.path.clear();
        let e = self.edges[k as usize];
        let mut into: FxMap<u32, Vec<u32>> = FxMap::default();
        for (index, e) in self.edges.iter().enumerate() {
            if !e.quiet {
                into.entry(self.number(e.short))
                    .or_default()
                    .push(index as u32);
            }
        }
        let lead = |from: u32, goal: u32, path: &mut Vec<u32>| {
            // Backwards from the goal, each region's requirement toward it.
            let mut toward: FxMap<u32, u32> = FxMap::default();
            let mut queue = vec![goal];
            let mut at = 0;
            while at < queue.len() && !toward.contains_key(&from) && from != goal {
                for &index in into.get(&queue[at]).map_or(&[][..], Vec::as_slice) {
                    let long = self.number(self.edges[index as usize].long);
                    if long != goal && !toward.contains_key(&long) {
                        toward.insert(long, index);
                        queue.push(long);
                    }
                }
                at += 1;
            }
            let mut from = from;
            while from != goal {
                let Some(&index) = toward.get(&from) else {
                    return;
                };
                path.push(index);
                from = self.number(self.edges[index as usize].short);
            }
        };
        lead(u, self.number(e.long), &mut s.path);
        s.path.push(k);
        lead(self.number(e.short), to, &mut s.path);
    }

    /// The requirement blamed in place of `k`, which fails at `to`, by the
    /// body's value: a returned call's own requirement of an alias before
    /// the alias's equality, the last failing element's of a returned
    /// tuple, and for a returned part of a call's result the element's at
    /// the same place in the tuple argument ([`Graph::picks`]). `class` is the region a region counts as and whether its
    /// requirements are blamed.
    fn in_result(
        &self,
        k: u32,
        to: u32,
        (s, closure): (&mut CheckScratch, &mut Closure),
        class: &dyn Fn(u32) -> (u32, bool),
    ) -> Option<(u32, u32)> {
        let plain = |index: u32| self.blame_class(index) == Order::Plain;
        // The search below meets again what the one that found `k` did.
        s.stamp += 1;
        let source = self.edges[k as usize].source;
        if let Some(&(_, pick)) = self.picks.iter().find(|p| p.0 == source) {
            let from = |index: u32| self.number(self.edges[index as usize].long);
            let same = |index: &u32| {
                self.edges[*index as usize].source == pick
                    && class(from(*index)).0 == class(from(k)).0
                    && plain(*index)
            };
            let index = (0..self.edges.len() as u32).find(same)?;
            let to = self.walk_on(from(index), index, closure, s).ok()??;
            return Some((index, to));
        }
        match self.result? {
            BodyValue::Call(start) => {
                let (lo, hi) = self.alias_edges;
                if !(lo..hi).contains(&k) {
                    return None;
                }
                let ends = |index: u32| {
                    let e = self.edges[index as usize];
                    (class(self.number(e.long)).0, e.short)
                };
                (start..self.edges.len() as u32)
                    .find(|&index| ends(index) == ends(k) && plain(index))
                    .map(|index| (index, to))
            }
            BodyValue::Tuple => {
                let starts = &self.elements;
                let (&first, &end) = (starts.first()?, starts.last()?);
                if !(first..end).contains(&k) {
                    return None;
                }
                for element in starts.windows(2).rev() {
                    for index in element[0]..element[1] {
                        let from = self.number(self.edges[index as usize].long);
                        // Each requirement's walk is its own.
                        s.stamp += 1;
                        if plain(index)
                            && class(from).1
                            && let Ok(Some(to)) = self.walk_on(from, index, closure, s)
                        {
                            return Some((index, to));
                        }
                    }
                }
                None
            }
        }
    }

    /// The goals of the type arguments an expected type gives (they share
    /// a variable in the view alone), each with the given region the
    /// argument has there.
    fn known_goals(&self) -> Vec<(u32, u32)> {
        let known = |rg: Rg| {
            (self.shared.binary_search_by_key(&rg, |s| s.0))
                .is_ok_and(|at| self.shared[at].2 == Shared::View)
        };
        let mut goals: Vec<(u32, u32)> = (self.edges.iter().enumerate())
            .filter(|(_, e)| e.goal && known(e.long))
            .map(|(index, e)| (self.number(e.long), index as u32))
            .collect();
        if !goals.is_empty() {
            let of = self.merged(false);
            goals.retain_mut(|(number, _)| {
                *number = of[*number as usize];
                (2..2 + self.universals).contains(number)
            });
        }
        goals
    }

    /// The kind of requirement `index` to the blame, in the order the
    /// blame meets them.
    fn blame_class(&self, index: u32) -> Order {
        let e = &self.edges[index as usize];
        if e.quiet {
            Order::Quiet
        } else if e.goal {
            Order::Goal
        } else if (self.alias_edges.0..self.alias_edges.1).contains(&index)
            || self.equates_projections(index)
        {
            Order::Alias
        } else if self.bounds.binary_search(&index).is_ok() {
            Order::Bound
        } else {
            Order::Plain
        }
    }

    /// The latest requirement parallel to `index` when one of them is an
    /// object binding's ([`Graph::latest_parallel`]), else `index`.
    fn latest_binding(&self, index: u32) -> u32 {
        let e = self.edges[index as usize];
        let class = self.blame_class(index);
        let (mut binding, mut last) = (e.binding, index);
        for (at, o) in self.edges.iter().enumerate().skip(index as usize + 1) {
            if (o.long, o.short) == (e.long, e.short) && self.blame_class(at as u32) == class {
                binding |= o.binding;
                last = at as u32;
            }
        }
        match binding {
            true => last,
            false => index,
        }
    }

    /// The source of the requirement leaving `u` on the path a breadth
    /// first search from `to` backwards finds, visiting the requirements
    /// into each region in creation order, a reborrow's direct ones
    /// ([`Graph::weaken`]) after the others and the aliases' equalities
    /// last (`to` is reachable from `u`); the path's requirements are
    /// left in [`CheckScratch::path`]. The search stops as well at a
    /// nearer local or universal region failing the same target
    /// ([`Graph::fails_toward`]).
    fn blame(&self, u: u32, to: u32, s: &mut CheckScratch, closure: &mut Closure) -> u32 {
        // A path through closure bodies is read requirement by
        // requirement ([`super::walk`]'s openings).
        let of = match self.bodies.is_empty() {
            true => self.merged(true),
            false => Vec::new(),
        };
        self.blame_among(false, (u, to), &of, s, closure)
            .or_else(|| self.blame_among(true, (u, to), &of, s, closure))
            .unwrap_or(NONE)
    }

    /// [`Graph::blame`] over the requirements but the quiet ones, or with
    /// them (`all`), regions counting as in `of`.
    fn blame_among(
        &self,
        all: bool,
        (u, to): (u32, u32),
        of: &[u32],
        s: &mut CheckScratch,
        closure: &mut Closure,
    ) -> Option<u32> {
        let n = self.count();
        let class_of = |rg: Rg| {
            let number = self.number(rg);
            of.get(number as usize).copied().unwrap_or(number)
        };
        s.path.clear();
        if s.parent.len() < n {
            s.parent.resize(n, NONE);
        }
        // Requirements by their short region, in creation order.
        s.start.clear();
        s.start.resize(n + 1, 0);
        for e in &self.edges {
            s.start[class_of(e.short) as usize + 1] += 1;
        }
        for at in 0..n {
            s.start[at + 1] += s.start[at];
        }
        s.fill.clear();
        s.fill.extend_from_slice(&s.start[..n]);
        let (alias_lo, alias_hi) = self.alias_edges;
        let class = |index: u32| match (alias_lo..alias_hi).contains(&index) {
            true => 2,
            false => u8::from(self.weak.binary_search(&index).is_ok()),
        };
        for pass in 0..3 {
            for (index, e) in self.edges.iter().enumerate() {
                if class(index as u32) != pass {
                    continue;
                }
                let short = class_of(e.short) as usize;
                s.adjacent[s.fill[short] as usize] = index as u32;
                s.fill[short] += 1;
            }
        }
        s.stamp += 1;
        let stamp = s.stamp;
        s.queue.clear();
        s.seen[to as usize] = stamp;
        s.queue.push(to);
        let mut head = 0;
        while head < s.queue.len() {
            let at = s.queue[head] as usize;
            head += 1;
            for k in s.start[at]..s.start[at + 1] {
                let index = s.adjacent[k as usize];
                let e = self.edges[index as usize];
                let from = class_of(e.long);
                if from == at as u32 || e.quiet && !all {
                    continue;
                }
                if s.level != NONE
                    && (s.edge_level[index as usize] > s.level
                        || (from == u && s.hop != NONE && s.edge_body[index as usize] != s.hop))
                {
                    continue;
                }
                if from == u || s.level == NONE && self.fails_toward(from, u, to, closure) {
                    let index = self.latest_parallel(s, (k, at), index, u);
                    let e = self.edges[index as usize];
                    s.path.push(index);
                    let mut next = at as u32;
                    while next != to {
                        let k = s.parent[next as usize];
                        s.path.push(k);
                        next = class_of(self.edges[k as usize].short);
                    }
                    return Some(e.source);
                }
                if s.seen[from as usize] != stamp {
                    s.seen[from as usize] = stamp;
                    s.parent[from as usize] = index;
                    s.queue.push(from);
                }
            }
        }
        None
    }

    /// A requirement of [`CheckScratch::prefer`] on some path from `u` to
    /// `to` when the blamed path has none: the reference blames a
    /// caller-input premise before an annotation failing the same pair
    /// (`caller-input-premises/body-debt`).
    fn preferred_route(&self, u: u32, to: u32, s: &CheckScratch) -> Option<u32> {
        let preferred = |k: u32| s.prefer.iter().any(|&(lo, hi)| (lo..hi).contains(&k));
        if s.prefer.is_empty() || s.path.iter().any(|&k| preferred(k)) {
            return None;
        }
        // The regions reachable from `from` along the requirements (long
        // to short, or back): one search over adjacency built once, linear
        // in the requirements (a fixpoint over them was quadratic in a
        // chain's length).
        let n = self.count();
        let reach = |from: u32, forward: bool| {
            let ends = |e: &Edge| {
                let (long, short) = (self.number(e.long), self.number(e.short));
                match forward {
                    true => (long, short),
                    false => (short, long),
                }
            };
            let mut start = vec![0u32; n + 1];
            for e in &self.edges {
                start[ends(e).0 as usize + 1] += 1;
            }
            for at in 0..n {
                start[at + 1] += start[at];
            }
            let mut fill = start[..n].to_vec();
            let mut next = vec![0u32; self.edges.len()];
            for e in &self.edges {
                let (a, b) = ends(e);
                next[fill[a as usize] as usize] = b;
                fill[a as usize] += 1;
            }
            let mut seen = vec![false; n];
            seen[from as usize] = true;
            let mut stack = vec![from];
            while let Some(at) = stack.pop() {
                for &b in &next[start[at as usize] as usize..start[at as usize + 1] as usize] {
                    if !std::mem::replace(&mut seen[b as usize], true) {
                        stack.push(b);
                    }
                }
            }
            seen
        };
        let (forward, back) = (reach(u, true), reach(to, false));
        s.prefer.iter().flat_map(|&(lo, hi)| lo..hi).find(|&k| {
            let e = self.edges[k as usize];
            forward[self.number(e.long) as usize] && back[self.number(e.short) as usize]
        })
    }

    /// Whether requirement `index` is made in a closure's body whose value
    /// is a tuple or an `if`'s: the last of its parts is blamed for the
    /// closure's own regions.
    fn in_parts(&self, index: u32) -> bool {
        let within = |b: &&BodyMark| b.edges.0 <= index && index < b.edges.1;
        self.bodies.iter().find(within).is_some_and(|b| b.parts)
    }

    /// Of the requirements parallel to edge `index` (the same regions and
    /// class, met later into `at`, from adjacency position `k`), the
    /// latest when one of them is an object binding's (the reference
    /// blames the latest: `supertrait-bindings/required-at-use`, a call's
    /// reborrow of the annotated object; `index` otherwise).
    fn latest_parallel(&self, s: &CheckScratch, (k, at): (u32, usize), index: u32, u: u32) -> u32 {
        let e = self.edges[index as usize];
        let class = |i: u32| {
            let (lo, hi) = self.alias_edges;
            ((lo..hi).contains(&i), self.weak.binary_search(&i).is_ok())
        };
        let own = self.scope_of(u).is_some() && self.in_parts(index);
        let mut binding = e.binding || own;
        let mut last = index;
        for j in k + 1..s.start[at + 1] {
            let other = s.adjacent[j as usize];
            let o = self.edges[other as usize];
            if o.long != e.long || class(other) != class(index) {
                continue;
            }
            if s.level != NONE
                && (s.edge_level[other as usize] > s.level
                    || (self.number(o.long) == u
                        && s.hop != NONE
                        && s.edge_body[other as usize] != s.hop))
            {
                continue;
            }
            binding |= o.binding;
            last = other;
        }
        match binding {
            true => last,
            false => index,
        }
    }

    /// Whether `from`, the local region or a universal other than the
    /// failing walk's start `u`, may not outlive `to`, itself `'static`,
    /// local or universal: the reference blames the failing region the
    /// backward search meets first (`(&l, a)` as `(&'static u8, &'static
    /// u8)` at `a`, `(&l, &*a)` at `&l`).
    fn fails_toward(&self, from: u32, u: u32, to: u32, closure: &mut Closure) -> bool {
        let rigid = 2 + self.universals;
        from != u && (1..rigid).contains(&from) && to < rigid && {
            let mut work = 0;
            !self.allowed(from, to, closure, &mut work)
        }
    }

    /// Whether rigid `u` may outlive rigid `w` (graph numbers).
    fn allowed(&self, u: u32, w: u32, closure: &mut Closure, work: &mut u64) -> bool {
        let universals = self.universals;
        if u == w || u == 0 {
            return true;
        }
        let row = if (2..2 + universals).contains(&u) {
            u - 2
        } else {
            match closure.param_rows.get(&u) {
                Some(&row) => row,
                None => return false,
            }
        };
        let set = closure.of(row, work);
        let has = |bit: u32| set[bit as usize / 64] & 1 << (bit % 64) != 0;
        if has(universals) {
            return true;
        }
        match w {
            0 => false,
            1 => true,
            w if w < 2 + universals => has(w - 2),
            _ => false,
        }
    }

    /// Whether rigid `u` outlives `to` (graph numbers) through the
    /// assumptions when a placeholder is assumed of: a closure body
    /// assumes its inputs' implied bounds over its late-bound regions, as
    /// rustc's closure implied bounds do (`|r: &mut Records<'_, W>|`
    /// assumes `W: '1` and `'1: '0`; `|it: &mut Iter<'_, u8>|` iterated
    /// by a `for` loop needs `'1: '0`).
    fn implied(&self, u: u32, to: u32, closure: &Closure, work: &mut u64) -> bool {
        if closure.assumed.is_empty() {
            return false;
        }
        // A projection outlives what every component does.
        let of = (u.checked_sub(2 + self.universals + self.vars))
            .and_then(|at| self.aliases.get(&(HIDDEN << TAG | at)));
        if let Some(components) = of
            && (components.iter()).all(|&c| match self.number(c) {
                0 => true,
                c => c == to || self.implied(c, to, closure, work),
            })
        {
            return true;
        }
        let mut seen = vec![u];
        let mut at = 0;
        while let Some(&x) = seen.get(at) {
            at += 1;
            for &s in closure.assumed.get(&x).into_iter().flatten() {
                *work += 1;
                if s == to || s == 0 {
                    return true;
                }
                if !seen.contains(&s) {
                    seen.push(s);
                }
            }
        }
        false
    }

    /// Per late-bound region of a closure body, the nearest regions
    /// outside the body that its inputs' implied bounds have outlive it
    /// (graph numbers), where one is: rustc's `non_local_upper_bounds`.
    /// What must outlive the late-bound region from outside must outlive
    /// them: `'env` for `'s` of `|s| { s.spawn(&v); }`, whose input is
    /// `&'s Scope<'s, 'env>`. One known to outlive another of them there is
    /// not among the nearest (`'a` of an input `Handle<'p, 's, &'a T>` whose
    /// `T: 's`).
    pub fn raised(&self) -> FxMap<u32, Vec<u32>> {
        if self.assumptions.is_empty() || self.hidden.is_empty() {
            return FxMap::default();
        }
        let mut longer: FxMap<u32, Vec<u32>> = FxMap::default();
        let first_hidden = 2 + self.universals + self.vars;
        // A type parameter's region is no bound among regions: `H: 'i`
        // of an input `Spec<'i, H>` is a type's outlives, and no
        // lifetime need outlive `H` (rustc's bounds are free regions).
        let param = |number: u32| {
            number
                .checked_sub(first_hidden)
                .is_some_and(|at| self.hidden[at as usize].param)
        };
        for &(long, short) in &self.assumptions {
            let (long, short) = (self.number(long), self.number(short));
            if matches!(self.scope_of(short), Some(Scope::Placeholder { .. })) && !param(long) {
                longer.entry(short).or_default().push(long);
            }
        }
        let mut raised = FxMap::default();
        for &late in longer.keys() {
            let Some(Scope::Placeholder { of, .. }) = self.scope_of(late) else {
                continue;
            };
            let (mut seen, mut at, mut above) = (vec![late], 0, Vec::new());
            while let Some(&short) = seen.get(at) {
                at += 1;
                for &long in longer.get(&short).into_iter().flatten() {
                    if seen.contains(&long) || above.contains(&long) {
                        continue;
                    }
                    match self.scope_of(long) {
                        Some(Scope::Local { .. } | Scope::Placeholder { .. })
                            if self.within(long, of) =>
                        {
                            seen.push(long)
                        }
                        _ => above.push(long),
                    }
                }
            }
            if !above.is_empty() {
                raised.insert(late, above);
            }
        }
        if raised.values().any(|above| above.len() > 1) {
            self.keep_nearest(&mut raised);
        }
        raised
    }

    /// Leaves of each region's bounds `raised` those that are not known to
    /// outlive another of them.
    fn keep_nearest(&self, raised: &mut FxMap<u32, Vec<u32>>) {
        let mut longer: FxMap<u32, Vec<u32>> = FxMap::default();
        for &(long, short) in self.orders.iter().chain(&self.assumptions) {
            let (long, short) = (self.number(long), self.number(short));
            longer.entry(short).or_default().push(long);
        }
        let mut seen: FxMap<u32, ()> = FxMap::default();
        for above in raised.values_mut().filter(|above| above.len() > 1) {
            let mut at = 0;
            while let Some(&near) = above.get(at) {
                at += 1;
                seen.clear();
                let mut stack = vec![near];
                while let Some(short) = stack.pop() {
                    if seen.insert(short, ()).is_none() {
                        stack.extend(longer.get(&short).into_iter().flatten());
                    }
                }
                let before = above[..at].iter().filter(|l| seen.contains_key(l)).count() - 1;
                above.retain(|&l| l == near || !seen.contains_key(&l));
                at -= before;
            }
        }
    }

    /// The universe of a hidden region by graph number (0 for the
    /// body's own regions).
    fn universe(&self, number: u32) -> u32 {
        let first_hidden = 2 + self.universals + self.vars;
        match number.checked_sub(first_hidden) {
            Some(at) => self.hidden[at as usize].universe,
            None => 0,
        }
    }

    /// Breadth first from rigid `u`; the first rigid region reached that
    /// `u` may not outlive, or, from a placeholder, the first variable of
    /// an older universe (the placeholder would escape its binder; rustc
    /// then requires `'static` of it).
    fn walk(&self, u: u32, closure: &mut Closure, s: &mut CheckScratch) -> Result<Option<u32>, ()> {
        s.stamp += 1;
        self.walk_on(u, NONE, closure, s)
    }

    /// [`Graph::walk`] over the regions its stamp has not reached, from
    /// requirement `first` of `u` when given, up to the rigid regions.
    fn walk_on(
        &self,
        u: u32,
        first: u32,
        closure: &mut Closure,
        s: &mut CheckScratch,
    ) -> Result<Option<u32>, ()> {
        let universe = self.universe(u);
        let first_hidden = 2 + self.universals + self.vars;
        let test = u >= first_hidden && self.hidden[(u - first_hidden) as usize].param;
        let scope = matches!(
            self.scope_of(u),
            Some(Scope::Local { .. } | Scope::Placeholder { .. })
        );
        let stamp = s.stamp;
        s.queue.clear();
        s.seen[u as usize] = stamp;
        let mut start = (first != NONE).then_some(first);
        if start.is_none() {
            s.queue.push(u);
        }
        // The late-bound region whose exterior bounds led to a region
        // ([`Closure::raised`]): what fails beyond one fails there.
        s.via.clear();
        s.targets.clear();
        let mut head = 0;
        while head < s.queue.len() || start.is_some() {
            let given = start.take();
            let (at, lo, hi) = match given {
                Some(_) => (u as usize, 0, 1),
                None => {
                    let at = s.queue[head] as usize;
                    head += 1;
                    (at, s.start[at], s.start[at + 1])
                }
            };
            let raised = match s.via.is_empty() {
                true => None,
                false => s.via.get(&(at as u32)).copied(),
            };
            s.work += u64::from(hi - lo) + 1;
            if self.exhausted(s.work) {
                return Err(());
            }
            for k in lo..hi {
                let index = given.unwrap_or_else(|| s.adjacent[k as usize]);
                if s.level != NONE
                    && (s.edge_level[index as usize] > s.level
                        || (s.hop != NONE
                            && at == u as usize
                            && s.edge_body[index as usize] != s.hop))
                {
                    continue;
                }
                let e = self.edges[index as usize];
                s.targets.push((self.number(e.short), raised));
                while let Some((to, raised)) = s.targets.pop() {
                    if s.seen[to as usize] == stamp {
                        continue;
                    }
                    let failed = Ok(Some(raised.unwrap_or(to)));
                    match self.scope_of(to) {
                        // Of the body's placeholders, what its implied bounds
                        // give ([`Graph::implied`]).
                        Some(Scope::Placeholder { .. })
                            if self.implied(u, to, closure, &mut s.work) =>
                        {
                            continue;
                        }
                        Some(Scope::Exterior { of } | Scope::Placeholder { of, .. })
                            if scope && self.within(u, of) =>
                        {
                            return failed;
                        }
                        // A region outside a closure's body reaching one of
                        // its own late-bound regions must outlive those
                        // outside it that its implied bounds put above
                        // ([`Closure::raised`]), `'static` without one
                        // (rustc propagates `'x: 'a` for local `'a` as `'x:
                        // 'static`: `infer(|_x| &n)` for `F: for<'a> Fn(&'a
                        // u8) -> &'a u8`, `generic-context/captured-escape`).
                        Some(Scope::Placeholder { .. })
                            if !self.allowed(u, 0, closure, &mut s.work) =>
                        {
                            let Some(above) = closure.raised.get(&to) else {
                                return failed;
                            };
                            s.seen[to as usize] = stamp;
                            // One of them on every way here is outlived
                            // already, and gives the rest.
                            if above.len() > 1 && !self.avoids(u, to, above, s)? {
                                continue;
                            }
                            let from = Some(raised.unwrap_or(to));
                            s.targets.extend(above.iter().rev().map(|&l| (l, from)));
                            continue;
                        }
                        Some(_) => continue,
                        None if scope && to == 1 => continue,
                        None => {}
                    }
                    let escapes = || {
                        let older = self.universe(to);
                        0 < older && older < universe
                    };
                    if (self.rigid(to)
                        && !self.allowed(u, to, closure, &mut s.work)
                        && !self.implied(u, to, closure, &mut s.work))
                        || escapes()
                    {
                        return failed;
                    }
                    s.seen[to as usize] = stamp;
                    // What a rigid region it may hold leads to is that
                    // region's own failure: from a failing requirement on,
                    // and past a type test's (`borrowed-header/escape`).
                    if (first != NONE || test) && self.rigid(to) {
                        continue;
                    }
                    s.queue.push(to);
                    if let Some(from) = raised {
                        s.via.insert(to, from);
                    }
                }
            }
        }
        Ok(None)
    }

    /// Whether some way from `u` to `to` over the walked requirements
    /// meets none of the regions `through`.
    fn avoids(&self, u: u32, to: u32, through: &[u32], s: &mut CheckScratch) -> Result<bool, ()> {
        let mut seen = vec![false; self.count()];
        for &at in through.iter().chain([&u]) {
            seen[at as usize] = true;
        }
        let mut stack = vec![u];
        while let Some(at) = stack.pop() {
            let (lo, hi) = (s.start[at as usize], s.start[at as usize + 1]);
            s.work += u64::from(hi - lo) + 1;
            if self.exhausted(s.work) {
                return Err(());
            }
            for &index in &s.adjacent[lo as usize..hi as usize] {
                if s.level != NONE
                    && (s.edge_level[index as usize] > s.level
                        || s.hop != NONE && at == u && s.edge_body[index as usize] != s.hop)
                {
                    continue;
                }
                let next = self.number(self.edges[index as usize].short);
                if next == to {
                    return Ok(true);
                }
                if !std::mem::replace(&mut seen[next as usize], true) {
                    stack.push(next);
                }
            }
        }
        Ok(false)
    }
}

impl Graph {
    /// The member constraints of a defining body's hidden regions
    /// (rustc's `apply_member_constraint`), each `(h, choices)` with its
    /// opaque type's captured universals and `'static`: a choice is
    /// permitted when every rigid region reaching `h` may outlive it and
    /// it may outlive every rigid region `h` reaches; the permitted
    /// choices comparable with all the others must have a least one.
    /// Each member's least choice, or the index of the first without one
    /// (`None` when the walks exceed [`WORK`] steps).
    pub fn choose(
        &self,
        members: &[(Rg, &[Rg])],
        s: &mut CheckScratch,
    ) -> Result<Vec<usize>, Option<usize>> {
        let n = self.count();
        // Requirements by their long region, then by their short one.
        let mut by_long: Vec<Vec<u32>> = vec![Vec::new(); n];
        let mut by_short: Vec<Vec<u32>> = vec![Vec::new(); n];
        for e in &self.edges {
            let (long, short) = (self.number(e.long), self.number(e.short));
            by_long[long as usize].push(short);
            by_short[short as usize].push(long);
        }
        if s.seen.len() < n {
            s.seen.resize(n, 0);
        }
        s.work = 0;
        let mut closure = Closure::new(self);
        let mut chosen = Vec::with_capacity(members.len());
        for (at, &(h, choices)) in members.iter().enumerate() {
            let start = self.number(h);
            let upper = self.rigid_reached(start, &by_short, s).map_err(|()| None)?;
            let lower = self.rigid_reached(start, &by_long, s).map_err(|()| None)?;
            let choices: Vec<u32> = choices.iter().map(|&c| self.number(c)).collect();
            let mut permitted = Vec::new();
            for &c in &choices {
                let above = upper
                    .iter()
                    .all(|&u| self.allowed(u, c, &mut closure, &mut s.work));
                if above
                    && lower
                        .iter()
                        .all(|&x| self.allowed(c, x, &mut closure, &mut s.work))
                {
                    permitted.push(c);
                }
            }
            let mut ordered = Vec::new();
            for &c in &permitted {
                let total = permitted.iter().all(|&d| {
                    self.allowed(c, d, &mut closure, &mut s.work)
                        || self.allowed(d, c, &mut closure, &mut s.work)
                });
                if total {
                    ordered.push(c);
                }
            }
            let least = ordered.iter().find(|&&c| {
                ordered
                    .iter()
                    .all(|&d| self.allowed(d, c, &mut closure, &mut s.work))
            });
            if self.exhausted(s.work) {
                return Err(None);
            }
            let least = least.ok_or(Some(at))?;
            chosen.extend(choices.iter().position(|c| c == least));
        }
        Ok(chosen)
    }

    /// The rigid regions (graph numbers) a walk from `start` over
    /// `adjacent` reaches, through any region.
    fn rigid_reached(
        &self,
        start: u32,
        adjacent: &[Vec<u32>],
        s: &mut CheckScratch,
    ) -> Result<Vec<u32>, ()> {
        s.stamp += 1;
        let stamp = s.stamp;
        s.queue.clear();
        s.queue.push(start);
        s.seen[start as usize] = stamp;
        let mut out = Vec::new();
        let mut head = 0;
        while head < s.queue.len() {
            let at = s.queue[head];
            head += 1;
            s.work += adjacent[at as usize].len() as u64 + 1;
            if self.exhausted(s.work) {
                return Err(());
            }
            for &to in &adjacent[at as usize] {
                if s.seen[to as usize] == stamp {
                    continue;
                }
                s.seen[to as usize] = stamp;
                s.queue.push(to);
                if self.rigid(to) && self.scope_of(to).is_none() {
                    out.push(to);
                }
            }
        }
        Ok(out)
    }
}

/// The semantic variable region `rg` is, if it is one.
pub fn variable_index(rg: Rg) -> Option<u32> {
    is_variable(rg).then_some(rg & INDEX)
}

/// Whether `rg` is one of a body's semantic variables.
pub fn is_variable(rg: Rg) -> bool {
    rg >> TAG == VARIABLE
}

/// The propagation work one body's check may spend (edge visits of its
/// walks and of its assumption closures).
pub const WORK: u64 = 64_000_000;

/// The universals' assumption closure, computed per universal on first
/// need: the bit set of the universals and `'static` (bit `universals`)
/// a universal outlives through the assumptions.
struct Closure {
    universals: usize,
    words: usize,
    /// The row of each type parameter's region (by graph number), after
    /// the universals' rows.
    param_rows: FxMap<u32, u32>,
    /// The rows of the components of each projection's row
    /// ([`Graph::alias`]).
    components: FxMap<u32, Vec<u32>>,
    /// Assumption edges to universals and `'static` by long row.
    start: Vec<u32>,
    adjacent: Vec<u32>,
    sets: Vec<Option<Vec<u64>>>,
    /// The assumptions between rigid regions by long region (graph
    /// numbers), when one assumes of a placeholder ([`Graph::implied`]);
    /// else empty.
    assumed: FxMap<u32, Vec<u32>>,
    /// [`Graph::raised`].
    raised: FxMap<u32, Vec<u32>>,
}

impl Closure {
    fn new(g: &Graph) -> Closure {
        let u = g.universals as usize;
        let bit = |number: u32| -> Option<usize> {
            match number {
                0 => Some(u),
                n if (2..2 + u as u32).contains(&n) => Some((n - 2) as usize),
                _ => None,
            }
        };
        let first_hidden = 2 + g.universals + g.vars;
        let mut param_rows = FxMap::default();
        for (at, h) in g.hidden.iter().enumerate() {
            if h.param {
                let row = (u + 1 + param_rows.len()) as u32;
                param_rows.insert(first_hidden + at as u32, row);
            }
        }
        // A row: a universal's bit, or a parameter's row; `'static` (row
        // `u`) has no edges.
        let row = |number: u32| -> Option<usize> {
            bit(number).or_else(|| param_rows.get(&number).map(|&r| r as usize))
        };
        let rows = u + 1 + param_rows.len();
        let pairs: Vec<(usize, usize)> = g
            .assumptions
            .iter()
            .filter_map(|&(l, s)| Some((row(g.number(l))?, bit(g.number(s))?)))
            .filter(|&(l, _)| l != u)
            .collect();
        let mut start = vec![0u32; rows + 1];
        for &(l, _) in &pairs {
            start[l + 1] += 1;
        }
        for at in 0..rows {
            start[at + 1] += start[at];
        }
        let mut fill = start.clone();
        let mut adjacent = vec![0u32; pairs.len()];
        for &(l, s) in &pairs {
            adjacent[fill[l] as usize] = s as u32;
            fill[l] += 1;
        }
        // A `'static` component (row `u`) bounds nothing; one no row holds
        // is known to outlive nothing.
        let components = (g.aliases.iter())
            .filter_map(|(&rg, of)| {
                let rows = of
                    .iter()
                    .map(|&c| row(g.number(c)).map_or(NONE, |r| r as u32));
                Some((row(g.number(rg))? as u32, rows.collect()))
            })
            .collect();
        Closure {
            universals: u,
            words: (u + 1).div_ceil(64),
            param_rows,
            components,
            start,
            adjacent,
            sets: vec![None; rows],
            assumed: Self::assumed(g),
            raised: g.raised(),
        }
    }

    /// [`Closure::assumed`]: the rigid assumptions by long region, when
    /// one's short region is a placeholder (a closure body's implied
    /// bounds of its inputs over its late-bound regions).
    fn assumed(g: &Graph) -> FxMap<u32, Vec<u32>> {
        let first_hidden = 2 + g.universals + g.vars;
        let mut assumed: FxMap<u32, Vec<u32>> = FxMap::default();
        if !g
            .assumptions
            .iter()
            .any(|&(_, s)| g.number(s) >= first_hidden)
        {
            return assumed;
        }
        for &(l, s) in &g.assumptions {
            let (l, s) = (g.number(l), g.number(s));
            if g.rigid(l) && g.rigid(s) {
                assumed.entry(l).or_default().push(s);
            }
        }
        assumed
    }

    /// The closure set of a universal's or parameter's row, by a walk
    /// over the assumptions (a parameter's row is only a start: no
    /// assumption ends at a parameter).
    fn of(&mut self, u: u32, work: &mut u64) -> &[u64] {
        let u = u as usize;
        if self.sets[u].is_none() {
            let mut set = vec![0u64; self.words];
            let mut stack = vec![u];
            while let Some(at) = stack.pop() {
                if at == self.universals {
                    continue;
                }
                let (lo, hi) = (self.start[at], self.start[at + 1]);
                *work += u64::from(hi - lo) + 1;
                for k in lo..hi {
                    let to = self.adjacent[k as usize] as usize;
                    if set[to / 64] & 1 << (to % 64) == 0 {
                        set[to / 64] |= 1 << (to % 64);
                        stack.push(to);
                    }
                }
            }
            // A projection outlives what every component does.
            if let Some(components) = self.components.remove(&(u as u32)) {
                let universals = self.universals as u32;
                let mut all = vec![u64::MAX; self.words];
                for &row in components.iter().filter(|&&row| row != universals) {
                    let given: &[u64] = match row {
                        NONE => &[],
                        row => self.of(row, work),
                    };
                    // (A universal outlives itself.)
                    let own = |at| match row < universals && row as usize / 64 == at {
                        true => 1 << (row % 64),
                        false => 0,
                    };
                    for (at, word) in all.iter_mut().enumerate() {
                        *word &= given.get(at).copied().unwrap_or(0) | own(at);
                    }
                }
                for (word, more) in set.iter_mut().zip(all) {
                    *word |= more;
                }
            }
            self.sets[u] = Some(set);
        }
        self.sets[u].as_deref().expect("computed")
    }
}

/// Buffers of [`Graph::check`], reused by every body.
#[derive(Default)]
pub struct CheckScratch {
    start: Vec<u32>,
    fill: Vec<u32>,
    /// The requirement of [`Self::path`] [`Graph::first_failing`] chose:
    /// those before it only give its region to the one it leaves.
    pub chosen: u32,
    /// The requirement blamed in its place by [`Graph::blame_flow`].
    pub flow: u32,
    adjacent: Vec<u32>,
    /// Per region, the walk that reached it last.
    seen: Vec<u32>,
    stamp: u32,
    queue: Vec<u32>,
    /// The propagation work spent by the current check.
    work: u64,
    /// Per region the blame search reached, the requirement it was
    /// reached through.
    parent: Vec<u32>,
    /// The requirements (edge indices) of the last blamed path, from the
    /// failing rigid region on.
    pub path: Vec<u32>,
    /// For a region outside a closure reaching one of its late-bound
    /// regions, the closure's scope region ([`Graph::scope_node`]).
    pub entered: Option<Rg>,
    /// Whether the reported region is a higher-ranked relation's
    /// placeholder.
    pub into_relation: bool,
    /// The ordered check's first-hop filter ([`Graph::ordered_failure`]):
    /// a walk or blame from its start leaves only by requirements of this
    /// body (an index into [`Graph::bodies`], [`OWNER`] for the owner's
    /// own; [`NONE`] for no filter).
    hop: u32,
    /// The ordered check's pass: a walk follows only requirements of
    /// [`CheckScratch::edge_level`] at most this ([`NONE`]: all).
    level: u32,
    /// Per requirement, the innermost closure body it was made in
    /// ([`OWNER`] outside every closure body).
    edge_body: Vec<u32>,
    /// Per requirement, the first ordered pass that may walk it.
    edge_level: Vec<u32>,
    /// Requirement ranges blamed before any other on a path of the same
    /// failure ([`Graph::preferred_route`]): the caller-input premises.
    pub prefer: Vec<(u32, u32)>,
    /// The regions `(long, short)` of the declared type tests, blamed
    /// before every other requirement ([`Graph::failing_test`]).
    pub tests: Vec<(Rg, Rg)>,
    /// [`Graph::walk`]'s (`via` is empty for most bodies).
    via: FxMap<u32, u32>,
    targets: Vec<(u32, Option<u32>)>,
}

/// The owner's own requirements in [`CheckScratch::edge_body`].
const OWNER: u32 = NONE - 1;

#[cfg(test)]
mod tests {
    use super::{CheckScratch, Graph, LOCAL, STATIC, universal};

    #[test]
    fn universal_needs_an_assumption_to_outlive_another() {
        let mut g = Graph::default();
        g.reset(2);
        let (a, b) = (universal(0), universal(1));
        let r = g.var();
        g.require(a, r, 10);
        g.require(r, b, 11);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(Some(10)));
        g.assume(a, b, true);
        assert_eq!(g.check(&mut scratch), Ok(None));
    }

    #[test]
    fn blame_meets_the_first_failing_requirement() {
        // `a` reaches `b` through `x` (10, 11) and through `z` (12, 13):
        // the first requirement leaving `a` that fails is blamed, whichever
        // path into `b` was created first.
        let mut g = Graph::default();
        g.reset(2);
        let (a, b) = (universal(0), universal(1));
        let (x, z) = (g.var(), g.var());
        g.require(a, x, 10);
        g.require(a, z, 12);
        g.require(z, b, 13);
        g.require(x, b, 11);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(Some(10)));
    }

    #[test]
    fn blame_meets_the_latest_parallel_binding() {
        // `'b: 'a` required by an annotated object's binding (40), then by
        // a call's reborrow of it (41): the latest is blamed
        // (`supertrait-bindings/required-at-use`); parallel requirements
        // none of which is a binding's keep the first.
        let (a, b) = (universal(0), universal(1));
        let mut g = Graph::default();
        g.reset(2);
        g.require_as(b, a, 40, true);
        g.require_as(b, a, 41, true);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(Some(41)));
        let mut g = Graph::default();
        g.reset(2);
        g.require(b, a, 40);
        g.require_as(b, a, 41, true);
        assert_eq!(g.check(&mut scratch), Ok(Some(41)));
        let mut g = Graph::default();
        g.reset(2);
        g.require(b, a, 40);
        g.require(b, a, 41);
        assert_eq!(g.check(&mut scratch), Ok(Some(40)));
    }

    #[test]
    fn blame_meets_a_borrowed_place_last() {
        // `(&l, a)` as `(&'static u8, &'static u8)`: the walks fail from
        // the local region first (`local: b`, `b: 'static`), but what a
        // borrow requires of its place is blamed after `a`'s requirement.
        let mut g = Graph::default();
        g.reset(1);
        let a = universal(0);
        let b = g.var();
        g.require(LOCAL, b, 20);
        g.bound_from(0);
        g.require(b, STATIC, 21);
        g.require(a, STATIC, 22);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(Some(22)));
        // `(&l, &*a)`: both are borrows, and the local one's comes first.
        let mut g = Graph::default();
        g.reset(1);
        let (b, c) = (g.var(), g.var());
        g.require(LOCAL, b, 30);
        g.require(a, c, 31);
        g.bound_from(0);
        g.require(b, STATIC, 32);
        g.require(c, STATIC, 33);
        assert_eq!(g.check(&mut scratch), Ok(Some(30)));
    }

    #[test]
    fn local_and_static_bounds() {
        let mut g = Graph::default();
        g.reset(1);
        let a = universal(0);
        let r = g.var();
        // A universal outlives the local region; the local region outlives
        // only itself.
        g.require(a, r, 1);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(None));
        g.require(LOCAL, a, 2);
        assert_eq!(g.check(&mut scratch), Ok(Some(2)));
        // `'static` requirements are trivial; requiring `'static` is not.
        let mut g = Graph::default();
        g.reset(1);
        g.require(STATIC, a, 3);
        g.require(a, STATIC, 4);
        assert_eq!(g.edges.len(), 1);
        assert_eq!(g.check(&mut scratch), Ok(Some(4)));
        g.assume(a, STATIC, false);
        assert_eq!(g.check(&mut scratch), Ok(None));
    }

    #[test]
    fn placeholder_may_not_reach_an_older_universe() {
        // `for<'a> fn(for<'b> fn(&'b u8) -> &'a u8)` as
        // `fn(for<'b> fn(&'b u8) -> &'b u8)`: the inner placeholder
        // reaches the outer binder's variable through the inner one.
        let mut g = Graph::default();
        g.reset(0);
        let outer = g.hidden(1, false);
        let placeholder = g.hidden(2, true);
        let inner = g.hidden(2, false);
        g.require(placeholder, inner, 5);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(None));
        g.require(inner, outer, 6);
        assert_eq!(g.check(&mut scratch), Ok(Some(5)));
    }

    #[test]
    fn parameter_regions_outlive_the_body_and_their_bounds() {
        let mut g = Graph::default();
        g.reset(1);
        let a = universal(0);
        let p = g.param(7);
        assert_eq!(g.param(7), p);
        let r = g.var();
        // `T: 'r` for a local `'r` holds by the body bound.
        g.require(p, r, 1);
        let mut scratch = CheckScratch::default();
        assert_eq!(g.check(&mut scratch), Ok(None));
        // A universal needs an assumption `T: 'a`.
        g.require(r, a, 2);
        assert_eq!(g.check(&mut scratch), Ok(Some(1)));
        g.assume(p, a, true);
        assert_eq!(g.check(&mut scratch), Ok(None));
        // `'static` needs `T: 'static` (or `'a: 'static`).
        g.require(r, STATIC, 3);
        assert_eq!(g.check(&mut scratch), Ok(Some(1)));
        g.assume(a, STATIC, true);
        assert_eq!(g.check(&mut scratch), Ok(None));
    }

    #[test]
    fn graph_numbers_follow_class_order() {
        let mut g = Graph::default();
        g.reset(2);
        let v = g.var();
        let h = g.hidden(1, true);
        assert_eq!(g.number(universal(1)), 3);
        assert_eq!(g.number(v), 4);
        assert_eq!(g.number(h), 5);
        assert_eq!(g.count(), 6);
    }
}
