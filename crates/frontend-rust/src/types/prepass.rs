//! The semantic views' lowering of a body's written types ahead of their
//! use (PA20, PA21).
//!
//! The reference numbers a body's region variables as it types the body,
//! statement by statement (`let a: &u8 = &y; let b: &u8 = a;`: `a`'s `'1`,
//! the borrow's `'2` and `'3`, `b`'s `'4`), but
//!
//! - lists the `let` annotations' records, and those of the projections
//!   they name, ahead of every body's others ([`Body::let_annotation`]);
//! - lowers before any body the type arguments of paths to functions whose
//!   signature names a projection, and a generic function's arguments
//!   naming projections over its own parameters, their regions the body's
//!   first ([`annotation_pass`]).
//!
//! A step lowers the syntax as the body's typing would, in an inference
//! context of its own, and the typing then reuses its regions where it
//! lowers the same syntax ([`Cx::install_annotation_regions`]). Its types
//! are listed where the typing meets them ([`Cx::list_annotation`]).
//! Probes: `student.tests/pa21/annotation-proofs`.

use super::annotproof::AnnotationSite;
use super::body::Body;
use super::elab::{AliasSite, Lower, Mode};
use super::infer::T;
use super::ty::{Region, TyId, TyKind};
use super::{Cx, NONE, RegionRecord};
use crate::names::walk::{active, children};
use crate::names::{DefKind, FxMap};
use crate::syntax::{Kind, NodeId};

/// What an annotation query reads of the body's assumptions
/// ([`Cx::annotation_query`]): the distinct function lifetimes they name
/// and their associated equalities (a projection one decides is no
/// rigid one: `review85/a15`'s `T: A<'x, Out = &'x u8>`).
pub struct QueryEnv {
    pub regions: Vec<Region>,
    equalities: Vec<super::traits::TraitRef>,
    /// The assumptions as written.
    written: std::rc::Rc<[super::traits::TraitRef]>,
}

impl QueryEnv {
    /// Whether rigid projection `p` is one an assumed equality decides
    /// (its inputs equal up to regions).
    pub(super) fn decides(&self, types: &super::ty::Types, p: TyId) -> bool {
        let TyKind::Projection { def, targs, .. } = types.kind(p) else {
            return false;
        };
        let items = types.list(targs);
        self.equalities.iter().filter(|a| a.def == def).any(|a| {
            let x = types.list(a.targs);
            x.len() == items.len() + 1
                && x.iter()
                    .zip(items)
                    .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        })
    }
}

/// The annotation pass's regions: per body definition, its count and
/// each elided lifetime's region by node key; the body being typed's
/// regions; and, while a body's annotations lower, the regions they
/// create.
#[derive(Default)]
pub struct AnnotationRegions {
    pub(super) bodies: FxMap<u32, PassBody>,
    pub(super) assigned: FxMap<u64, u32>,
    /// The normal forms the pass proved of the body's annotation
    /// projections over its regions, by node key: the alias path's or
    /// the qualified path's ([`Body::settle_annotation_sites`]), each with
    /// the projection written there ([`NONE`] when no site proved it).
    pub(super) settled: FxMap<u64, (TyId, TyId)>,
    /// What those proofs left for the body's end ([`PassBody::carried`]).
    pub(super) carried: Carried,
    pub(super) recording: Option<Recording>,
    /// The body being typed had its annotations lowered by the pass:
    /// their one-time probes are not repeated
    /// ([`Cx::self_trait_probe`]).
    pub(super) active: bool,
    /// The traits whose result contracts the body's annotations probed
    /// ([`Cx::self_trait_probe`], once per trait and body).
    pub(super) probed: FxMap<u32, ()>,
    /// The type-relative trait member paths whose lexical probe the pass
    /// made, by node key ([`Body::prefix_probe`]).
    pub(super) probed_paths: FxMap<u64, ()>,
    /// The types each written type interned that the semantic view lists
    /// as its body is typed, by node key ([`Cx::list_annotation`]).
    pub(super) unlisted: FxMap<u64, Unlisted>,
    /// Those of [`Unlisted::checks`] of the annotation being lowered.
    checks: Vec<Check>,
    /// The `let` annotations' rows of every body
    /// ([`Body::let_annotation`]), listed after the pass's: those first
    /// `passed` of the crate's.
    lets: Vec<RegionRecord>,
    passed: usize,
    /// The highest region number recorded so far and the records it
    /// covers ([`Cx::region_high`]).
    high: (usize, u32),
}

/// The types a written type interned as it was lowered ahead of its body's
/// typing, listed as that comes to it ([`Cx::list_annotation`]).
pub(super) struct Unlisted {
    types: std::ops::Range<usize>,
    checks: Vec<Check>,
}

/// The types `made` by a check of whether implementation `imp` may apply
/// ([`Body::impl_may_apply`]), its where-clauses' instances: listed ahead
/// of type `place`, the definition the written type took from it, or, it
/// taking none, not for the check.
struct Check {
    imp: u32,
    made: std::ops::Range<usize>,
    place: usize,
}

/// The regions the annotation pass assigns while it lowers a body: the
/// first region of each node, by node key, and the insertions in order
/// (region ids increase along it), so that undoing a probe's or a failed
/// proof's regions costs what they recorded (a whole-map scan per
/// qualified path was quadratic in the body's annotations).
#[derive(Default)]
pub(super) struct Recording {
    map: FxMap<u64, u32>,
    log: Vec<(u64, u32)>,
}

impl Recording {
    /// Records `id` as `key`'s region unless it has one.
    fn record(&mut self, key: u64, id: u32) {
        if let std::collections::hash_map::Entry::Vacant(entry) = self.map.entry(key) {
            entry.insert(id);
            self.log.push((key, id));
        }
    }

    /// Forgets the regions numbered `next` and above.
    pub(super) fn forget_since(&mut self, next: u32) {
        while let Some(&(key, id)) = self.log.last()
            && id >= next
        {
            self.map.remove(&key);
            self.log.pop();
        }
    }
}

/// The annotation pass's record of one body: its region count, each
/// elided lifetime's region by node key, the normal forms it proved and
/// what those proofs left for the body's end.
pub(super) struct PassBody {
    count: u32,
    assigned: FxMap<u64, u32>,
    settled: FxMap<u64, (TyId, TyId)>,
    carried: Carried,
}

/// The requirements the pass's proofs deferred to the body's end, which
/// its typing adopts ([`Body::adopt_annotation_pass`]): type-outlives
/// rows `(node, type, shorter)` and the impls projections settled
/// through `(node, impl, arguments)`.
#[derive(Default)]
pub(super) struct Carried {
    outlives: Vec<(u32, TyId, super::ty::Region)>,
    picks: Vec<(u32, u32, Vec<TyId>)>,
    /// The pass proved a qualified path's `Self`
    /// ([`Body::qualified_self_proof`]): the universal aliases equal
    /// their lifetimes after the body's own rows (`loop102/r4`).
    selves: bool,
    /// The types of the projections proved over the body's lifetimes, each
    /// one's arguments, then its value ([`Body::proved_storage`]).
    pub(super) proved: Vec<TyId>,
}

/// A body's annotation state set aside while an early dependency is
/// typed: region numbering, assigned and recording maps, whether the
/// pass ran, probed traits, proved normal forms.
pub(super) type Suspended = (
    u32,
    FxMap<u64, u32>,
    Option<Recording>,
    bool,
    FxMap<u32, ()>,
    FxMap<u64, (TyId, TyId)>,
    Carried,
);

/// Which written types [`Body::prelower_type`] keeps lowered: every one,
/// one naming projections over the function's own parameters or that its
/// assumptions decide, or one naming closed projections over the body's
/// lifetimes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Keep {
    All,
    Open,
    Sites,
}

/// A step of the annotation walk: a syntax node to visit or a path's
/// written type argument to lower.
#[derive(Clone, Copy)]
enum Step {
    Visit(NodeId),
    Argument(NodeId),
    /// A qualified path's `Self` type, lowered then proved
    /// ([`Body::qualified_self_proof`]), with the path (`<S<'a>>::C`
    /// probes its member, [`Body::prefix_probe`]).
    LowerSelf(NodeId, Option<NodeId>, NodeId),
    /// A type-relative value path's prefix naming an aggregate or alias
    /// with lifetimes ([`Body::pass_prefix`]).
    Prefix(NodeId, u32),
}

impl Cx<'_> {
    /// Makes the annotation pass's regions of body `def` the ones its
    /// typing reuses, its other regions numbered after them.
    pub(super) fn install_annotation_regions(&mut self, def: u32) {
        self.annotation_regions.probed.clear();
        match self.annotation_regions.bodies.remove(&def) {
            Some(pass) => {
                self.next_region = pass.count + 1;
                self.annotation_regions.assigned = pass.assigned;
                self.annotation_regions.settled = pass.settled;
                self.annotation_regions.carried = pass.carried;
                self.annotation_regions.active = true;
            }
            None => {
                self.annotation_regions.assigned.clear();
                self.annotation_regions.settled.clear();
                self.annotation_regions.active = false;
            }
        }
    }

    /// Sets aside the typed body's annotation regions while another body
    /// (an early dependency) is typed, its region numbering too.
    pub(super) fn suspend_annotation_regions(&mut self) -> Suspended {
        let a = &mut self.annotation_regions;
        let (probed, settled, carried) = (
            std::mem::take(&mut a.probed),
            std::mem::take(&mut a.settled),
            std::mem::take(&mut a.carried),
        );
        (
            self.next_region,
            std::mem::take(&mut a.assigned),
            a.recording.take(),
            std::mem::replace(&mut a.active, false),
            probed,
            settled,
            carried,
        )
    }

    pub(super) fn resume_annotation_regions(
        &mut self,
        (next, assigned, recording, active, probed, settled, carried): Suspended,
    ) {
        self.next_region = next;
        let a = &mut self.annotation_regions;
        (
            a.assigned,
            a.recording,
            a.active,
            a.probed,
            a.settled,
            a.carried,
        ) = (assigned, recording, active, probed, settled, carried);
    }

    /// Ends a body's use of the annotation pass's regions.
    pub(super) fn end_annotation_regions(&mut self) {
        self.annotation_regions.assigned.clear();
        self.annotation_regions.settled.clear();
        self.annotation_regions.active = false;
    }

    /// The region an elided lifetime at `node` of a body annotation
    /// takes from the annotation pass, if any; while the pass lowers,
    /// records a fresh one.
    pub(super) fn assigned_region(&self, file: u32, node: NodeId) -> Option<u32> {
        self.annotation_regions
            .assigned
            .get(&super::node_key(file, node.index()))
            .copied()
    }

    pub(super) fn record_annotation_region(&mut self, file: u32, node: NodeId, id: u32) {
        if let Some(recording) = &mut self.annotation_regions.recording {
            // A node's regions are consecutive; the first is kept.
            recording.record(super::node_key(file, node.index()), id);
        }
    }
    /// The annotation pass's queries of rigid projections `projections`
    /// lowered at `node` (PA20 loop 120): each opens, in order, the
    /// distinct regions of the projection (the function's lifetimes) and
    /// then of the body's trait assumptions, an `inference` region each,
    /// equal to it, as the node lowers (`loop120/e9`: `T: A<'a>, U:
    /// A<'b>` opens `'b`, `'a` for `U::Out`; `h5`: in `S2<'_, T::Out>`
    /// the projection's before the elided lifetime's). The typing proves
    /// the projection again ([`Body::annotation_queries`]).
    pub(super) fn annotation_query(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        projections: &[TyId],
    ) {
        let Some(env) = lower.query_env.clone() else {
            return;
        };
        for &p in projections {
            if env.decides(&self.out.types, p) {
                continue;
            }
            for r in query_regions(&self.out.types, p, &env.regions) {
                let id = self.next_region;
                self.next_region += 1;
                lower.queries.push((node.index(), id, r, false));
            }
        }
    }

    /// The annotation pass's query of rigid projection `p` lowered at
    /// `node` that a quantified assumed equality decides (PA21
    /// `contracts/equalities/equality-search-input`: `<T as A<'x>>::Out`
    /// under `for<'a> T: A<'a, Out = &'a u8>`): its own lifetimes' query
    /// regions, then the equality's binder opened twice (its probe, then
    /// its match), each lifetime argument's query region equal to the
    /// opening it meets; the equality's projection and value are
    /// interned under the match (`<T as A<'3>>::Out`, `&'3 u8`). Returns
    /// the normal form, the value over `p`'s lifetimes (`&'x u8`).
    pub(super) fn quantified_query(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        p: TyId,
    ) -> Option<TyId> {
        let env = lower.query_env.clone()?;
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.out.types.kind(p)
        else {
            return None;
        };
        let types = &self.out.types;
        let items = types.list(targs);
        let a = *env.equalities.iter().find(|a| {
            let x = types.list(a.targs);
            a.def == def
                && super::quantified::ref_has_local(types, a)
                && x.len() == items.len() + 1
                && x.iter()
                    .zip(items)
                    .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        })?;
        let count = self
            .out
            .traits
            .quantified_refs
            .get(&a)
            .copied()
            .unwrap_or_else(|| super::quantified::local_count(types, &a));
        let given: Vec<Region> = types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let own: Vec<Region> = types
            .list(a.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let mut queried: Vec<(Region, Region)> = Vec::new();
        for r in query_regions(types, p, &[]) {
            let id = self.next_region;
            self.next_region += 1;
            lower.queries.push((node.index(), id, r, false));
            queried.push((r, Region::var(id)));
        }
        let mut opened: Vec<Region> = Vec::new();
        for _ in 0..2 {
            opened = (0..count)
                .map(|k| Region::var(self.next_region + k))
                .collect();
            self.next_region += count;
            for (j, &o) in own.iter().enumerate() {
                let (Some(i), Some(&g)) = (super::quantified::local_slot(o, 0), given.get(j))
                else {
                    continue;
                };
                let left = queried.iter().find(|q| q.0 == g).map_or(g, |q| q.1);
                if let Some(id) = opened.get(i as usize).and_then(|r| r.as_var()) {
                    lower.queries.push((node.index(), id, left, true));
                }
            }
        }
        // The slot each binder region takes: the match's, then `p`'s.
        let slot =
            |r: Region, depth: u32, to: &[Region]| match super::quantified::local_slot(r, depth) {
                Some(i) => to.get(i as usize).copied().unwrap_or(r),
                None => r,
            };
        let mut over: Vec<Region> = vec![Region::STATIC; count as usize];
        for (j, &o) in own.iter().enumerate() {
            if let (Some(i), Some(&g)) = (super::quantified::local_slot(o, 0), given.get(j)) {
                over[i as usize] = g;
            }
        }
        let x: Vec<TyId> = self.out.types.list(a.targs).to_vec();
        let (value, inputs) = x.split_last()?;
        let mut memo = FxMap::default();
        let open = |r: Region, depth: u32| slot(r, depth, &opened);
        let inputs: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                super::declproof::map_outer::<true, true>(
                    &mut self.out.types,
                    t,
                    0,
                    &open,
                    &mut memo,
                )
            })
            .collect();
        let raws: Vec<u32> = own.iter().map(|&r| slot(r, 0, &opened).raw()).collect();
        let (args, targs) = (
            self.out.types.intern_list(&raws),
            self.out.types.intern_list(&inputs),
        );
        self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        });
        super::declproof::map_outer::<true, true>(&mut self.out.types, *value, 0, &open, &mut memo);
        let item = |r: Region, depth: u32| match (
            super::quantified::local_slot(r, depth),
            slot(r, depth, &over).as_bound(),
        ) {
            (Some(_), Some((0, j))) => Region::bound(depth, j),
            _ => slot(r, depth, &over),
        };
        Some(super::declproof::map_outer::<true, true>(
            &mut self.out.types,
            *value,
            0,
            &item,
            &mut FxMap::default(),
        ))
    }

    /// The annotation pass's query at aggregate path `node` of the rigid
    /// projections its arguments lowered (`lower.queried[mark..]`):
    /// distinct, last first (`loop120/i1`: `S3<U::Out, T::Out>` queries
    /// `T::Out` then `U::Out`; `e2`: each enclosing aggregate again).
    pub(super) fn aggregate_query(&mut self, lower: &mut Lower<'_>, node: NodeId, mark: usize) {
        if lower.query_env.is_none() {
            return;
        }
        let mut projections: Vec<TyId> = Vec::new();
        for &(_, p) in lower.queried[mark..].iter().rev() {
            if !projections.contains(&p) {
                projections.push(p);
            }
        }
        self.annotation_query(lower, node, &projections);
    }
}

/// The regions a query of rigid projection `p` opens: its own function
/// lifetimes, then the trait assumptions' (`env`), each once.
fn query_regions(types: &super::ty::Types, p: TyId, env: &[Region]) -> Vec<Region> {
    let mut own = Vec::new();
    super::semantic::regions_of(types, p, &mut own);
    let mut out: Vec<Region> = Vec::new();
    for r in own
        .into_iter()
        .filter(|r| r.as_bound().is_some_and(|(d, _)| d == 0))
        .chain(env.iter().copied())
    {
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out
}

impl Body<'_, '_> {
    /// The annotation pass over the body rooted at [`Body::root`]: each
    /// written type lowered in source order, nested items and repeat
    /// counts (bodies of their own) skipped. A type that fails to lower
    /// is left to the body's typing, its interning undone.
    pub(super) fn prelower(&mut self) {
        let ast = self.ast;
        self.cx.annotation_regions.recording = Some(Recording::default());
        self.cx.annotation_regions.probed.clear();
        self.cx.annotation_regions.settled.clear();
        self.cx.annotation_regions.carried = Carried::default();
        let mut stack = vec![Step::Visit(self.root)];
        let mut kids: Vec<NodeId> = Vec::new();
        let mut steps: Vec<Step> = Vec::new();
        // The type arguments of the path last visited, when its item's
        // signature names projections.
        let mut projected: Vec<u32> = Vec::new();
        let open = !self.cx.params_of(self.def).is_empty();
        while let Some(step) = stack.pop() {
            let node = match step {
                Step::Argument(node) => {
                    let whole = projected.contains(&node.index());
                    if !whole && !open {
                        continue;
                    }
                    let next = self.cx.next_region;
                    let key = super::node_key(self.file, node.index());
                    let keep = if whole { Keep::All } else { Keep::Open };
                    if let Some(lowered) = self.prelower_quiet(node, keep)
                        && whole
                        && self.cx.next_region != next
                    {
                        self.cx.list_annotation(key);
                        if let Some(t) = self.complete(lowered) {
                            self.cx.out.types.reveal_parts(t);
                        }
                    }
                    continue;
                }
                Step::LowerSelf(node, path, qualified) => {
                    let first = self.inf.projections.len();
                    if let Some(lowered) = self.prelower_type(node, false, Keep::All) {
                        let own = self.regions.len();
                        let goal = path
                            .and_then(|p| self.cx.reference(self.file, p, crate::names::Ns::Type));
                        self.qualified_self_proof(node, first, Some(goal));
                        self.cx.annotation_regions.carried.selves |= self.regions.len() > own;
                        let proved: Vec<RegionRecord> = self.regions.drain(own..).collect();
                        self.cx.out.regions.extend(proved);
                        if path.is_none() {
                            self.qualified_probe(qualified, lowered);
                        }
                    }
                    continue;
                }
                Step::Prefix(node, base) => {
                    if let Some(prefix) = self.prelower_prefix(node, base)
                        && let Kind::Path { segments, .. } = self.ast.node(node).kind
                        && let Some(&last) = self.ast.list(segments).last()
                    {
                        self.prefix_probe(node, NodeId::from_index(last), base, prefix);
                    }
                    continue;
                }
                Step::Visit(node) => node,
            };
            let Some(node) = active(ast, self.configured, node) else {
                continue;
            };
            steps.clear();
            match ast.node(node).kind {
                Kind::Item(_) | Kind::Macro { .. } => {}
                // Written types outside paths are lowered as their
                // expression or statement is typed.
                Kind::Let(id) => {
                    let s = *ast.let_stmt(id);
                    steps.push(Step::Visit(s.pat));
                    steps.extend(s.init.map(Step::Visit));
                    steps.extend(s.els.map(Step::Visit));
                }
                Kind::Cast { value, .. } => steps.push(Step::Visit(value)),
                // An `offset_of` path names fields, not values (PA32).
                Kind::OffsetOf { .. } => {}
                Kind::Parameter { pat, .. } => steps.push(Step::Visit(pat)),
                Kind::Closure { params, body, .. } => {
                    steps.extend(
                        ast.list(params)
                            .iter()
                            .map(|&raw| Step::Visit(NodeId::from_index(raw))),
                    );
                    steps.push(Step::Visit(body));
                }
                Kind::Repeat { value, .. } => steps.push(Step::Visit(value)),
                Kind::Applied { base, args, .. } => {
                    steps.push(Step::Visit(base));
                    for &raw in ast.list(args) {
                        let arg = NodeId::from_index(raw);
                        if self.written_type(arg) {
                            steps.push(Step::Argument(arg));
                        }
                    }
                }
                Kind::Qualified {
                    ty,
                    trait_path,
                    rest,
                } => {
                    steps.push(Step::LowerSelf(ty, trait_path, node));
                    steps.extend(trait_path.map(Step::Visit));
                    steps.push(Step::Visit(rest));
                }
                // Its prefix lowers after the prefix segment's written
                // types, before the member's (`loop110/prefix_n1`, `n3`).
                // The prefix segment's written types are the prefix's own.
                Kind::Path { segments, .. } if let Some(base) = self.pass_prefix(node) => {
                    let segs = ast.list(segments);
                    let (first, last) = segs.split_at(segs.len() - 1);
                    for (at, &raw) in first.iter().enumerate() {
                        let seg = NodeId::from_index(raw);
                        steps.push(match ast.node(seg).kind {
                            Kind::Applied { base, .. } if at + 1 == first.len() => {
                                Step::Visit(base)
                            }
                            _ => Step::Visit(seg),
                        });
                    }
                    steps.push(Step::Prefix(node, base));
                    steps.extend(last.iter().map(|&raw| Step::Visit(NodeId::from_index(raw))));
                }
                kind => {
                    if self.cx.semantics && matches!(kind, Kind::Path { .. }) {
                        projected = self.projected_args(node);
                    }
                    kids.clear();
                    children(ast, node, &mut kids);
                    steps.extend(kids.iter().map(|&k| Step::Visit(k)));
                }
            }
            stack.extend(steps.iter().rev().copied());
        }
        let recorded = self
            .cx
            .annotation_regions
            .recording
            .take()
            .unwrap_or_default()
            .map;
        let settled = std::mem::take(&mut self.cx.annotation_regions.settled);
        let carried = std::mem::take(&mut self.cx.annotation_regions.carried);
        let count = self.cx.next_region - 1;
        self.cx.annotation_regions.bodies.insert(
            self.def,
            PassBody {
                count,
                assigned: recorded,
                settled,
                carried,
            },
        );
    }

    /// The arguments of path `node` to a function whose signature names
    /// projections: the reference normalizes it over those that open a
    /// lifetime before it types a body (`use_it::<&u8>(7)` with `fn
    /// use_it<T: A>(x: T::Out)`, `listing-rows/annotations.txt`).
    fn projected_args(&self, node: NodeId) -> Vec<u32> {
        match self.cx.reference(self.file, node, crate::names::Ns::Value) {
            Some(def) if self.projects_signature(def) => {
                let args = self.selected_args(node, def);
                args.iter().map(|a| a.index()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Whether `def` is a function whose written signature names a
    /// projection.
    fn projects_signature(&self, def: u32) -> bool {
        let out = &self.cx.out;
        self.cx.k.defs[def as usize].kind == DefKind::Function
            && (out.assoc.declared_fns.contains_key(&def)
                || (out.def_ty.get(def as usize))
                    .is_some_and(|&t| t != NONE && out.types.has_projections(t)))
    }

    /// Whether generic argument `arg` is a written type: not a lifetime,
    /// a literal, a block or an associated item constraint.
    fn written_type(&self, arg: NodeId) -> bool {
        let ast = self.ast;
        match ast.node(arg).kind {
            Kind::Literal(_)
            | Kind::DeferredLiteral(_)
            | Kind::Block { .. }
            | Kind::Unary { .. }
            | Kind::Constraint { .. } => false,
            Kind::Name => self.source_text(arg).as_bytes().first() != Some(&b'\''),
            _ => true,
        }
    }

    fn source_text(&self, node: NodeId) -> &str {
        &self.cx.k.files[self.file as usize].text[self.ast.node(node).span.range()]
    }

    /// The aggregate or alias a type-relative value path `node` names
    /// in its prefix, when its lifetimes are the pass's: the reference
    /// lowers `S::f`'s prefix with the body's annotations (`loop110/prefix_m1`,
    /// `m2`, `m3`: an inherent or trait member), except an inherent
    /// member's of an aggregate with type or const parameters, whose
    /// lifetimes follow its item ([`Body::inherent_path_item`]: `i2`, `m4`).
    fn pass_prefix(&self, node: NodeId) -> Option<u32> {
        let base = *self
            .cx
            .drops
            .associated
            .get(&super::node_key(self.file, node.index()))?;
        let kind = self.cx.k.defs[base as usize].kind;
        let aggregate = matches!(kind, DefKind::Struct | DefKind::Enum);
        if !aggregate && kind != DefKind::Alias
            || self.cx.out.generics_of(base).0.is_empty()
            || self.cx.multi_associated(self.file, node)
        {
            return None;
        }
        if aggregate && !self.cx.params_of(base).is_empty() {
            let Kind::Path { segments, .. } = self.ast.node(node).kind else {
                return None;
            };
            let last = NodeId::from_index(*self.ast.list(segments).last()?);
            let name = match self.ast.node(last).kind {
                Kind::Applied { base, .. } => base,
                _ => last,
            };
            let text = self.source_text(name);
            if !self
                .cx
                .inherent_members(base, text.strip_prefix("r#").unwrap_or(text))
                .is_empty()
            {
                return None;
            }
        }
        Some(base)
    }

    /// The function's declared parameters, for a lowering in its body.
    pub(super) fn declared(&self) -> Vec<(u32, u32)> {
        let (params, _) = self.cx.out.generics_of(self.def);
        params
            .iter()
            .enumerate()
            .filter(|(_, p)| p.def != NONE)
            .map(|(index, p)| (p.def, index as u32))
            .collect()
    }

    /// Lowers the prefix of value path `node` naming `base` as the body's
    /// typing will ([`Cx::alias_prefix`]), its fresh regions `annotation`
    /// records the typing reuses; a failure undoes it. The prefix, when
    /// lowered.
    fn prelower_prefix(&mut self, node: NodeId, base: u32) -> Option<T> {
        let declared = self.declared();
        let mark = self.cx.out.types.mark();
        let next = self.cx.next_region;
        let (lowered, fresh) = {
            let mut lower = Lower::new(self.file, Mode::Body, Some(&mut *self.inf), self.nodes);
            lower.declare(declared);
            lower.nominal = Some(Vec::new());
            let lowered = self.cx.alias_prefix(&mut lower, node, (base, 2)).ok();
            (lowered, std::mem::take(&mut lower.fresh))
        };
        if lowered.is_none() {
            self.cx.out.types.rollback(mark);
            self.cx.next_region = next;
            if let Some(recording) = &mut self.cx.annotation_regions.recording {
                recording.forget_since(next);
            }
            return None;
        }
        for (source, id) in fresh {
            self.cx.out.regions.push(RegionRecord::Var {
                id,
                body: (self.file, self.root.index()),
                source: (self.file, source),
                origin: "annotation",
            });
        }
        lowered
    }

    /// [`Body::prefix_probe`] of qualified path `node` without a trait
    /// (`<S<'a>>::C`, `trait-caller-lifetime-qualified`) whose `Self`
    /// lowered to an aggregate with generics.
    fn qualified_probe(&mut self, node: NodeId, lowered: T) {
        let Kind::Qualified { rest, .. } = self.ast.node(node).kind else {
            return;
        };
        let Some(TyKind::Adt { def, .. }) = lowered.as_canon().map(|t| self.cx.out.types.kind(t))
        else {
            return;
        };
        if self.cx.out.generics_of(def).0.is_empty() {
            return;
        }
        let last = match self.ast.node(rest).kind {
            Kind::Name => rest,
            Kind::Path { segments, .. } if self.ast.list(segments).len() == 1 => {
                NodeId::from_index(self.ast.list(segments)[0])
            }
            _ => return,
        };
        self.prefix_probe(node, last, def, lowered);
    }

    /// The lexical probe of type-relative value path `node`, whose
    /// aggregate prefix `base` the pass lowered to `prefix`, for a trait
    /// member: each selected impl's header is interned over the regions
    /// after the highest one numbered so far in any body (PA20 loop 111,
    /// `trait-caller-lifetime`: `S::<'a>::C` in `read` interns `S<'5>`
    /// after the impl header argument's `'1`–`'4`; `loop111/f6`: `S<'7>`
    /// after another body's six annotations). The typing does not probe
    /// again ([`AnnotationRegions::probed_paths`]).
    fn prefix_probe(&mut self, node: NodeId, last: NodeId, base: u32, prefix: T) {
        if !matches!(
            self.cx.k.defs[base as usize].kind,
            DefKind::Struct | DefKind::Enum
        ) {
            return;
        }
        let name_node = match self.ast.node(last).kind {
            Kind::Applied { base, .. } => base,
            _ => last,
        };
        let text = self.source_text(name_node);
        let name = text.strip_prefix("r#").unwrap_or(text).to_owned();
        if !self.cx.inherent_members(base, &name).is_empty()
            || self.names_variant_pub(prefix, name_node)
        {
            return;
        }
        let key = super::node_key(self.file, node.index());
        self.cx.annotation_regions.probed_paths.insert(key, ());
        let high = self.cx.region_high() + 1;
        for (trait_def, method) in self.lexical_members(&name, true) {
            let n = self.cx.trait_param_count(method);
            self.inf.probe();
            let mut targs = vec![prefix];
            targs.extend((1..n).map(|_| self.inf.new_var(super::infer::VarKind::General)));
            self.sem.selected = NONE;
            let outcome = self.select_goal(trait_def, &targs, 0, None);
            if outcome.is_ok_and(|o| o != super::solve::Outcome::Failed)
                && self.sem.selected != NONE
            {
                self.probe_instance_at(self.sem.selected, &targs, high);
            }
            self.inf.rollback();
        }
    }

    /// Lowers the annotation at `node` of the `let` being typed as the
    /// pass would ([`Body::prelower_type`]), its regions the body's next:
    /// its typing reuses them. The rows are listed ahead of every body's.
    /// (A placeholder's variables are the step's own.) Returns the types
    /// its queries' proofs open, which the caller lists after the
    /// annotation's own (`<u8 as Y<T4>>::Q` before `<T4 as D<T2>>::O` for
    /// an impl `where N::O: Z`).
    pub(super) fn let_annotation(&mut self, node: NodeId) -> Vec<TyId> {
        let rows = self.step_annotation(node, Keep::All);
        self.cx.annotation_regions.lets.extend(rows);
        // Its queries' proofs come before the aliases' equalities.
        if self.cx.annotation_regions.carried.selves
            && self
                .sem
                .aliases_end
                .is_some_and(|end| end == self.regions.len())
        {
            self.regions
                .truncate(self.regions.len() - self.aliases.len());
            self.sem.aliases_end = None;
        } else {
            self.cx.annotation_regions.carried.selves = false;
        }
        let mark = self.cx.out.types.listing_mark();
        self.adopt_annotation_pass();
        self.cx.out.types.set_aside(mark)
    }

    /// Proves the closed projections that the type arguments `written` of
    /// a path to `def` name, ahead of its typing, in the body's order,
    /// but those the pass proved.
    pub(super) fn argument_annotations(&mut self, def: u32, written: &[NodeId]) {
        if !self.cx.semantics || self.projects_signature(def) {
            return;
        }
        for &arg in written {
            let key = super::node_key(self.file, arg.index());
            if self.written_type(arg) && !self.cx.annotation_regions.unlisted.contains_key(&key) {
                for row in self.step_annotation(arg, Keep::Sites) {
                    match row {
                        RegionRecord::Var { .. } => self.push_var(row),
                        _ => self.push_region(row),
                    }
                }
                self.adopt_annotation_pass();
            }
        }
    }

    /// Lowers written type `node` of the body being typed as the pass
    /// would, and returns its rows.
    fn step_annotation(&mut self, node: NodeId, keep: Keep) -> Vec<RegionRecord> {
        let from = self.cx.out.regions.len();
        let outer = (self.cx.annotation_regions.recording).replace(Recording::default());
        let next = self.cx.next_region;
        let mut scratch = super::body::Scratch::default();
        let mut step = Body::new(self.cx, &mut scratch, self.file, self.root, None);
        (step.def, step.module, step.cx.next_region) = (self.def, self.module, next);
        (step.env, step.sem.query_env) = (self.env.take(), self.sem.query_env.take());
        step.prelower_quiet(node, keep);
        (self.env, self.sem.query_env) = (step.env.take(), step.sem.query_env.take());
        let regions = &mut self.cx.annotation_regions;
        let recorded = std::mem::replace(&mut regions.recording, outer);
        regions.assigned.extend(recorded.unwrap_or_default().map);
        self.cx.out.regions.drain(from..).collect()
    }

    /// [`Body::prelower_type`] with queries, its types listed as the body
    /// comes to lower the same syntax ([`Cx::list_annotation`]).
    fn prelower_quiet(&mut self, node: NodeId, keep: Keep) -> Option<T> {
        let extent = self.cx.out.types.len();
        self.cx.out.types.quiet = true;
        let lowered = self.prelower_type(node, true, keep);
        self.cx.out.types.quiet = false;
        if lowered.is_some() {
            let key = super::node_key(self.file, node.index());
            let types = extent..self.cx.out.types.len();
            let regions = &mut self.cx.annotation_regions;
            let checks = std::mem::take(&mut regions.checks);
            (regions.unlisted).insert(key, Unlisted { types, checks });
        }
        self.cx.annotation_regions.checks.clear();
        lowered
    }

    /// Lowers written type `node` as the body's typing would, keeping its
    /// interned types and recording its fresh regions as `annotation`
    /// records, and (with `query`) its rigid projections' query regions
    /// as `inference` ones ([`Cx::annotation_query`]); a failure undoes
    /// them, as does a type not one to `keep`.
    fn prelower_type(&mut self, node: NodeId, query: bool, keep: Keep) -> Option<T> {
        let declared = self.declared();
        let mark = self.cx.out.types.mark();
        let next = self.cx.next_region;
        let env = query.then(|| self.query_env());
        let first = self.inf.projections.len();
        let rows = self.cx.out.assoc.nodes.len();
        let (lowered, fresh, sites, alias, queries) = {
            let mut lower = Lower::new(self.file, Mode::Body, Some(&mut *self.inf), self.nodes);
            lower.annotation = true;
            lower.query_env = env;
            lower.declare(declared);
            lower.nominal = Some(Vec::new());
            let lowered = self.cx.lower(&mut lower, node).ok();
            let sites = (
                std::mem::take(&mut lower.sites),
                std::mem::take(&mut lower.alias_sites),
            );
            (
                lowered,
                std::mem::take(&mut lower.fresh),
                sites.0,
                sites.1,
                std::mem::take(&mut lower.queries),
            )
        };
        self.assumed_rows(rows);
        let (records, nodes) = (self.cx.out.regions.len(), self.cx.out.assoc.nodes.len());
        let opened = self.cx.next_region - next > fresh.len() as u32;
        let kept = match keep {
            Keep::All => true,
            // (One that elides a lifetime but opens none is numbered as
            // its path is typed: `q::<(T::O, &u8)>()`.)
            Keep::Open => opened || fresh.is_empty() && self.names_rigid(first),
            Keep::Sites => !sites.is_empty() || !alias.is_empty(),
        };
        let mut ok = lowered.is_some() && kept;
        if ok {
            // Its queries' typing proofs come before the universal
            // aliases' equalities (`loop120/b7`).
            self.cx.annotation_regions.carried.selves |= !queries.is_empty();
            self.push_pass_regions(fresh, &queries);
            // Its projections over the body's regions are proved here, in
            // the pass (PA20 loop 94: `fn f(..) {..} fn g(x: &u16) { let
            // p: <W<u8> as A<'_>>::Out = x; }` proves `g`'s before typing
            // `f`).
            let own = self.regions.len();
            let (outlives, picks, goals) = (
                self.sem.outlives.len(),
                self.parent_picks.len(),
                self.goals.len(),
            );
            ok = self.settle_annotation_sites(&sites, &alias).is_ok()
                && self.carry(outlives, picks, goals);
            let proved: Vec<RegionRecord> = self.regions.drain(own..).collect();
            self.cx.out.regions.extend(proved);
        }
        if !ok {
            self.cx.out.types.rollback(mark);
            self.cx.next_region = next;
            self.cx.out.regions.truncate(records);
            self.cx.out.assoc.nodes.truncate(nodes);
            if let Some(recording) = &mut self.cx.annotation_regions.recording {
                recording.forget_since(next);
            }
            let settled = &mut self.cx.annotation_regions.settled;
            for n in sites
                .iter()
                .map(|s| s.0)
                .chain(alias.iter().map(|a| a.node))
                .chain(queries.iter().map(|q| q.0))
            {
                settled.remove(&super::node_key(self.file, n));
            }
        }
        lowered.filter(|_| ok)
    }

    /// Whether a projection lowered since `first` is over the function's
    /// own type parameters.
    fn names_rigid(&mut self, first: usize) -> bool {
        (first..self.inf.projections.len()).any(|at| {
            let targs = self.inf.projections[at].targs.clone();
            (targs.iter())
                .any(|&t| (self.complete(t)).is_some_and(|t| self.cx.out.types.has_params(t)))
        })
    }

    /// Lists the trait applications the written type arguments of path
    /// `node` name by a qualified path: PA21's view proves them before it
    /// lists the path's item (`need::<'static, <T as Family>::Item>()`,
    /// `listing-rows/annotations.txt`).
    pub(super) fn list_qualified_args(&mut self, node: NodeId, def: u32) {
        if !self.cx.generic_semantics || self.cx.annotation_regions.unlisted.is_empty() {
            return;
        }
        for arg in self.selected_args(node, def) {
            let key = super::node_key(self.file, arg.index());
            if matches!(self.ast.node(arg).kind, Kind::Qualified { .. }) {
                self.cx.list_annotation(key);
            }
        }
    }

    /// Records an annotation's pass regions in creation order: its
    /// elided lifetimes' (`fresh`) and its queries' (`queries`), then
    /// each query region's equality to the region it opened.
    fn push_pass_regions(&mut self, fresh: Vec<(u32, u32)>, queries: &[(u32, u32, Region, bool)]) {
        let body = (self.file, self.root.index());
        let mut vars: Vec<(u32, u32, &'static str)> = fresh
            .into_iter()
            .map(|(source, id)| (id, source, "annotation"))
            .collect();
        vars.extend(
            queries
                .iter()
                .map(|&(source, id, ..)| (id, source, "inference")),
        );
        vars.sort_unstable_by_key(|v| v.0);
        for (id, source, origin) in vars {
            self.cx.out.regions.push(RegionRecord::Var {
                id,
                body,
                source: (self.file, source),
                origin,
            });
        }
        for &(_, id, r, opened) in queries {
            let (left, right) = if opened {
                (r, Region::var(id))
            } else {
                (Region::var(id), r)
            };
            self.cx.out.regions.push(RegionRecord::Equal {
                body,
                left: left.raw(),
                right: right.raw(),
            });
        }
    }

    /// The assumptions written for the body.
    pub(super) fn assumed_as_written(&mut self) -> std::rc::Rc<[super::traits::TraitRef]> {
        self.query_env().written.clone()
    }

    /// The distinct function lifetimes the body's trait assumptions name
    /// (their arguments, then their types'), in assumption order: those
    /// written (a supertrait's or result's name no others), so that the
    /// pass interns none of the assumptions (`loop101/f5`: `Flat<I>`
    /// before `I: It<Item: IntoIt>`'s projections).
    fn query_env(&mut self) -> std::rc::Rc<QueryEnv> {
        if let Some(env) = &self.sem.query_env {
            return env.clone();
        }
        let env = self.cx.written_assumptions(self.def);
        let types = &self.cx.out.types;
        let mut out: Vec<Region> = Vec::new();
        let equalities = env
            .iter()
            .filter(|a| self.cx.out.traits.is_equality(a.def))
            .copied()
            .collect();
        for a in env.iter() {
            let mut found: Vec<Region> = types
                .list(a.args)
                .iter()
                .map(|&raw| Region::from_raw(raw))
                .collect();
            for &t in types.list(a.targs) {
                super::semantic::regions_of(types, t, &mut found);
            }
            for r in found {
                if r.as_bound().is_some_and(|(d, _)| d == 0) && !out.contains(&r) {
                    out.push(r);
                }
            }
        }
        let env = std::rc::Rc::new(QueryEnv {
            regions: out,
            equalities,
            written: env.into(),
        });
        self.sem.query_env = Some(env.clone());
        env
    }

    /// The typing's proofs at annotation `node` of the rigid projections
    /// its lowering queried ([`Cx::annotation_query`]), each the first
    /// time in the body (PA20 loop 120; `loop120/c3`: a second `let z:
    /// T::Out` proves nothing): one naming the function's lifetimes
    /// opens its query's regions again at the annotation (`b7`: `let y:
    /// T::Out` makes `'3 = 'a` after the pass's `'1 = 'a` and the
    /// universal alias `'2`; `e9`: per projection, in order), one naming
    /// none is proved under the universal aliases (`h1`: `<T as C>::Out`
    /// with `T: A<'a>` proves `'2 = '2`).
    pub(super) fn annotation_queries(&mut self, node: NodeId) {
        let queried = std::mem::take(&mut self.sem.last_queried);
        // Only the semantic view's lowering queries; other modes, and an
        // annotation naming no rigid projection, read no assumptions.
        if queried.is_empty() {
            return;
        }
        self.sem.item_uses = true;
        self.typing_queries(node, queried.iter().map(|q| q.1), false);
    }

    /// [`Body::annotation_queries`] of written type `node`'s rigid
    /// projections `queried`. A value path's written argument
    /// (`turbofish`) proves each under the universal aliases around its
    /// query, as a qualified path's `Self` does
    /// ([`Body::qualified_self_proof`]), and once more when met again
    /// (`loop120/tf_b4`: `id::<T::Out>(); id::<T::Out>();` proves `'3 =
    /// '3`, opens `'4 = 'a`, then proves twice).
    fn typing_queries(
        &mut self,
        node: NodeId,
        queried: impl Iterator<Item = TyId>,
        turbofish: bool,
    ) {
        let env = self.query_env();
        let body = (self.file, self.root.index());
        for p in queried {
            if env.decides(&self.cx.out.types, p) {
                continue;
            }
            // A value path's argument proves the projection first, once
            // per body (`loop120/tc_f5`: after `let _y: T::Out` queried it).
            let before = turbofish && self.sem.written.insert(p, ()).is_none();
            if self.sem.queried.insert(p, ()).is_some() {
                if before {
                    self.projection_rows(p);
                }
                if turbofish {
                    self.projection_rows(p);
                }
                continue;
            }
            let regions = query_regions(&self.cx.out.types, p, &[]);
            if regions.is_empty() {
                self.projection_rows(p);
                continue;
            }
            if before {
                self.projection_rows(p);
            }
            for r in query_regions(&self.cx.out.types, p, &env.regions) {
                let var = self.fresh_region(node, "inference");
                self.push_region(RegionRecord::Equal {
                    body,
                    left: var.raw(),
                    right: r.raw(),
                });
            }
            if turbofish {
                self.projection_rows(p);
            }
        }
    }

    /// A value path's written type arguments `targs` (lowered from
    /// `written`, their projections from `first`) in the semantic view:
    /// each rigid projection over the function's lifetimes is that
    /// projection under the universal aliases, proved at its argument
    /// as an annotation is ([`Body::annotation_queries`]; PA20 loop 120,
    /// `contracts/result-contracts/member-indirect-lifetime`:
    /// `require::<'a, T::Out>` instantiates `X` as `<T as A<'2>>::Out`).
    ///
    /// The other arguments are so too where the instance normalizes: a
    /// function `def` whose signature has no projection keeps those that
    /// write no projection or lifetime argument (`nn::<Y<'a>>()` for `fn
    /// nn<T: B>()`) but in a tuple of callables
    /// ([`Pending::callable_tuple`](super::semantic::Pending)).
    pub(super) fn written_targs(
        &mut self,
        node: NodeId,
        def: u32,
        written: &[NodeId],
        targs: Vec<T>,
        first: usize,
    ) -> Vec<T> {
        let queried = std::mem::take(&mut self.sem.last_queried);
        if !self.cx.semantics {
            return targs;
        }
        let types = &self.cx.out.types;
        let normalizes = match self.cx.out.def_ty[def as usize] {
            NONE => true,
            ty => match types.kind(ty) {
                TyKind::FnItem { sig, .. } => types.has_projections(sig),
                _ => true,
            },
        };
        if queried.is_empty() {
            let ast = self.ast;
            let projects = self.inf.projections.len() > first
                || written.iter().any(|&arg| {
                    matches!(ast.node(arg).kind, Kind::Qualified { .. })
                        || self.cx.is_lifetime(self.file, arg)
                });
            let at = match self.sem.callable_tuple {
                _ if normalizes || projects => node,
                Some(tuple) => tuple,
                None => return targs,
            };
            return targs
                .into_iter()
                .map(|t| self.aliased_written(at, t))
                .collect();
        }
        let env = self.query_env();
        // An argument naming the lowering's rigid projections over the
        // function's lifetimes is interned, then taken under the universal
        // aliases as a whole (a projection's lifetimes are not
        // [`escapes`]' own; `loop120/tf_a9`: `id::<(T::Out, u8)>`
        // instantiates `X` as `(<T as A<'2>>::Out, u8)` after `(<T as
        // A<'a>>::Out, u8)`).
        let mut rigid: Vec<(T, TyId)> = Vec::new();
        for k in first..self.inf.projections.len() {
            let p = &self.inf.projections[k];
            let (var, def, owner, args) = (p.var, p.def, p.owner, p.args);
            let Some(items) = p
                .targs
                .iter()
                .map(|t| t.as_canon())
                .collect::<Option<Vec<TyId>>>()
            else {
                continue;
            };
            if self.inf.shallow(var).as_canon().is_some() {
                continue;
            }
            let list = self.cx.out.types.intern_list(&items);
            let p = self.cx.out.types.intern(TyKind::Projection {
                def,
                owner,
                args,
                targs: list,
            });
            if queried.iter().any(|q| q.1 == p) && !env.decides(&self.cx.out.types, p) {
                rigid.push((var, p));
            }
        }
        if rigid.is_empty() {
            let out = targs
                .into_iter()
                .map(|t| self.aliased_written(node, t))
                .collect();
            return self.written_queries(written, &queried, out);
        }
        // The written arguments as lowered, then their variables under
        // the aliases.
        self.inf.probe();
        for &(var, p) in &rigid {
            let _ = self.inf.unify(var, T::canon(p), &self.cx.out.types);
        }
        let lowered: Vec<Option<TyId>> = targs
            .iter()
            .map(|&t| {
                if t.as_canon().is_none() {
                    self.complete(t)
                } else {
                    None
                }
            })
            .collect();
        self.inf.rollback();
        self.ensure_aliases(node);
        let aliases = std::mem::take(&mut self.aliases);
        for &(var, p) in &rigid {
            let t = self.cx.out.types.substitute(p, &aliases);
            self.sem.written_aliased.insert(t, ());
            self.sem.normal_forms.insert(t, ());
            let _ = self.inf.unify(var, T::canon(t), &self.cx.out.types);
        }
        let mut out = Vec::with_capacity(targs.len());
        for (t, lowered) in targs.into_iter().zip(lowered) {
            let names = |c: &TyId| {
                rigid
                    .iter()
                    .any(|&(_, p)| super::generalize::occurs(&self.cx.out.types, *c, p))
            };
            match lowered.filter(names) {
                Some(c) => out.push(T::canon(self.cx.out.types.substitute(c, &aliases))),
                None => out.push(t),
            }
        }
        self.aliases = aliases;
        let out = out
            .into_iter()
            .map(|t| self.aliased_written(node, t))
            .collect();
        self.written_queries(written, &queried, out)
    }

    /// [`Body::written_targs`]' proofs at each written argument of the
    /// rigid projections it queried.
    fn written_queries(
        &mut self,
        written: &[NodeId],
        queried: &[(u32, TyId)],
        out: Vec<T>,
    ) -> Vec<T> {
        let ast = self.ast;
        for &arg in written {
            let span = ast.node(arg).span;
            let within = |q: &(u32, TyId)| {
                let s = ast.node(NodeId::from_index(q.0)).span;
                span.lo <= s.lo && s.hi <= span.hi
            };
            // A projection written twice in one argument is proved once
            // (`loop120/tf_b5`: `id::<(T::Out, T::Out)>`).
            let mut inside: Vec<TyId> = Vec::new();
            for q in queried.iter().filter(|q| within(q)) {
                if !inside.contains(&q.1) {
                    inside.push(q.1);
                }
            }
            if !inside.is_empty() {
                self.typing_queries(arg, inside.into_iter(), true);
            }
        }
        out
    }

    /// The proof of a qualified path's `Self` written at `node`, which
    /// lowered (projections from `first`) to a rigid projection over the
    /// function's lifetimes (PA20 loop 102: `header-projections/
    /// captured-result-*`, probes `loop102/q2`, `q7`, `r4`, `r5`;
    /// `<T::Out as Need>::value(x)` and `<<T as A<'a>>::Out as
    /// Need>::value(x)` agree): an `inference` region at `node` per
    /// distinct lifetime, equal to it. The annotation pass (`pass`: the
    /// path's trait) interns the application under them when an
    /// assumption decides the path's goal (`r12`: none for `impl<X> Need
    /// for X`); the body's typing first proves the `Self` under the
    /// universal aliases (`'2 = '2`), which it returns, and interns the
    /// application under its regions only when the trait's header lists
    /// a where-clause ([`Cx::header_listed`]: `<T as A<'4>>::Out` for
    /// `where Self::Out: Need`, nothing without).
    pub(super) fn qualified_self_proof(
        &mut self,
        node: NodeId,
        first: usize,
        pass: Option<Option<u32>>,
    ) -> Option<TyId> {
        let typing = pass.is_none();
        if !self.cx.semantics {
            return None;
        }
        let mut inner = node;
        while let Kind::Group(g) = self.ast.node(inner).kind {
            inner = g;
        }
        let p = self
            .inf
            .projections
            .get(first..)?
            .iter()
            .find(|p| p.node == inner.index())?;
        let items: Vec<TyId> = p
            .targs
            .iter()
            .map(|t| t.as_canon())
            .collect::<Option<_>>()?;
        let (def, owner, args, var) = (p.def, p.owner, p.args, p.var);
        if !items.iter().any(|&t| self.cx.out.types.has_params(t)) {
            return None;
        }
        // One an assumed equality decides (or one already normalized) is
        // no rigid `Self` (seventh audit `review104/qself_equality*`:
        // `<T::Out as Need>::make()` with `T: A<'a, Out = u8>` selects
        // `u8`'s impl).
        if self
            .complete(var)
            .is_some_and(|c| !matches!(self.cx.out.types.kind(c), TyKind::Projection { .. }))
            || self.assumed_equality(def, &items)
        {
            return None;
        }
        let mut from: Vec<Region> = Vec::new();
        for &raw in self.cx.out.types.list(args) {
            let r = Region::from_raw(raw);
            if r.as_bound().is_some_and(|(d, _)| d == 0) && !from.contains(&r) {
                from.push(r);
            }
        }
        if from.is_empty() {
            return None;
        }
        let targs = self.cx.out.types.intern_list(&items);
        let ty = self.cx.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        });
        // A projection is proved once per body (`r10`: the second
        // `<T::Out as Need>::value()` proves nothing new; the pass gives
        // it a region but interns nothing).
        let first = self.sem.selves.insert(ty, ()).is_none();
        let mut aliased = None;
        if typing {
            self.ensure_aliases(node);
            if self.aliases.is_empty() {
                return None;
            }
            let aliases = std::mem::take(&mut self.aliases);
            let t = self.cx.out.types.substitute(ty, &aliases);
            self.aliases = aliases;
            aliased = Some(t);
            if !first {
                // Its path's own proof (`'2 = '2`).
                self.projection_rows(t);
                return aliased;
            }
            self.projection_rows(t);
        }
        let body = (self.file, self.root.index());
        let mut to: Vec<Region> = Vec::with_capacity(from.len());
        for &r in &from {
            let var = self.fresh_region(node, "inference");
            self.push_region(RegionRecord::Equal {
                body,
                left: var.raw(),
                right: r.raw(),
            });
            to.push(var);
        }
        let intern = match pass {
            None => self.cx.header_listed(owner),
            Some(goal) => goal.is_some_and(|d| self.assumed_goal(d, ty)),
        };
        if first && intern {
            self.cx.out.types.map_vars(ty, &from, &to);
        }
        // Its path's own proof (`r4`: one more `'2 = '2`).
        if let Some(t) = aliased {
            self.projection_rows(t);
        }
        aliased
    }

    /// Open alias site projection `p` under the body's universal aliases,
    /// its closed application interned, for its second proof (PA20 loop
    /// 110: `P<'a, _>`'s `<W<u8> as A<'1>>::Out`, then `1 = 1`, `1 = 4`,
    /// `loop94/v1`; `caller-bound-matches`). `p` itself without aliases
    /// or function lifetimes, and under a fn pointer (its bound regions
    /// are the pointer's: `review85/a07_hole_outer_valid`).
    fn aliased_projection(&mut self, mut p: super::infer::Projection) -> super::infer::Projection {
        if self.aliases.is_empty() {
            return p;
        }
        if p.binder > 0 && p.binder == p.pointers {
            return self.aliased_under_pointer(p);
        }
        if p.binder > 0 || p.pointers > 0 {
            return p;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let raws: Vec<u32> = self.cx.out.types.list(p.args).to_vec();
        let mut changed = false;
        let args: Vec<u32> = raws
            .iter()
            .map(|&raw| match Region::from_raw(raw).as_bound() {
                Some((0, k)) if (k as usize) < aliases.len() => {
                    changed = true;
                    aliases[k as usize].raw()
                }
                _ => raw,
            })
            .collect();
        let mut items: Option<Vec<TyId>> = Some(Vec::with_capacity(p.targs.len()));
        for &t in &p.targs {
            match (self.complete(t), &mut items) {
                (Some(c), Some(items)) => {
                    if super::declproof::escapes(&self.cx.out.types, c, 1) {
                        changed = true;
                    }
                    items.push(c);
                }
                _ => items = None,
            }
        }
        if changed && let Some(items) = items {
            let items: Vec<TyId> = items
                .into_iter()
                .map(|c| self.cx.out.types.substitute(c, &aliases))
                .collect();
            p.args = self.cx.out.types.intern_list(&args);
            p.targs = items.iter().map(|&c| T::canon(c)).collect();
            let targs = self.cx.out.types.intern_list(&items);
            self.cx.out.types.intern(TyKind::Projection {
                def: p.def,
                owner: p.owner,
                args: p.args,
                targs,
            });
        }
        self.aliases = aliases;
        p
    }

    /// [`Body::aliased_projection`] of a projection under fn pointer
    /// binders naming only the function's lifetimes: the application as
    /// it sits there (its variables' values shifted under the binders),
    /// then opened out of them under the universal aliases (PA20 loop 126
    /// `captured-outer-input`: `<W<&^1:0 u8> as A<^1:0>>::Out`, then
    /// `<W<&'1 u8> as A<'1>>::Out`). One naming a pointer's own region
    /// stays.
    fn aliased_under_pointer(
        &mut self,
        mut p: super::infer::Projection,
    ) -> super::infer::Projection {
        let depth = p.binder;
        let mut items: Vec<TyId> = Vec::with_capacity(p.targs.len());
        for &t in &p.targs {
            match self.inf.resolve_shifted(t, depth, &mut self.cx.out.types) {
                Some(c) => items.push(c),
                None => return p,
            }
        }
        let targs = self.cx.out.types.intern_list(&items);
        let under = self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        });
        let mut own: Vec<Region> = Vec::new();
        super::semantic::regions_of(&self.cx.out.types, under, &mut own);
        if own
            .iter()
            .any(|r| r.as_bound().is_some_and(|(d, _)| d < depth))
        {
            return p;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let opened = self.cx.out.types.subst_below(
            under,
            super::ty::Subst {
                regions: Some(&aliases),
                types: &[],
            },
            depth,
        );
        self.aliases = aliases;
        if let TyKind::Projection { args, targs, .. } = self.cx.out.types.kind(opened) {
            p.args = args;
            p.targs = self
                .cx
                .out
                .types
                .list(targs)
                .iter()
                .map(|&c| T::canon(c))
                .collect();
        }
        p
    }

    /// Whether an assumed equality of associated type `def` has the
    /// inputs `items` (up to regions).
    fn assumed_equality(&mut self, def: u32, items: &[TyId]) -> bool {
        let env = self.env();
        let types = &self.cx.out.types;
        env.iter().filter(|a| a.def == def).any(|a| {
            let x = types.list(a.targs);
            x.len() == items.len() + 1
                && x.iter()
                    .zip(items)
                    .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        })
    }

    /// Whether an assumption of trait `def` has `Self` `ty` (up to
    /// regions).
    fn assumed_goal(&mut self, def: u32, ty: TyId) -> bool {
        let env = self.env();
        let types = &self.cx.out.types;
        env.iter().filter(|a| a.def == def).any(|a| {
            types
                .list(a.targs)
                .first()
                .is_some_and(|&s| super::assoc::same_erased(types, s, ty))
        })
    }

    /// Lowers a body annotation: concrete annotations are canonical and
    /// must be well-formed; placeholders become inference variables.
    pub fn annotation(&mut self, node: NodeId) -> super::TResult<T> {
        self.annotation_as(node, true, false)
    }

    /// [`Body::annotation`] of a closure's parameter or result: its
    /// aggregates' built-in bounds fail as it is typed (the reference:
    /// `let f = |x: S<E>| 1; h::<E>();` at `S<E>`).
    pub fn closure_annotation(&mut self, node: NodeId) -> super::TResult<T> {
        self.annotation_as(node, false, false)
    }

    /// [`Body::closure_annotation`] of a closure's result, which may be
    /// `!` as a function's may.
    pub fn closure_result(&mut self, node: NodeId) -> super::TResult<T> {
        self.annotation_as(node, false, true)
    }

    /// [`Body::annotation`], its aggregates' built-in failures reported
    /// late or, unless `late`, at once ([`super::builtinwf`]).
    fn annotation_as(&mut self, node: NodeId, late: bool, result: bool) -> super::TResult<T> {
        // The function's lifetime parameters are in scope; an elided
        // lifetime is a fresh region.
        let (params, _) = self.cx.out.generics_of(self.def);
        let declared = params
            .iter()
            .enumerate()
            .filter(|(_, p)| p.def != NONE)
            .map(|(index, p)| (p.def, index as u32))
            .collect();
        let first = self.inf.projections.len() as u32;
        let (written, rows) = (self.nodes.len(), self.cx.out.assoc.nodes.len());
        let types = self.cx.out.types.listing_mark();
        let (t, fresh, uses, sites, open_uses, projected) = {
            let mut lower = Lower::new(self.file, Mode::Body, Some(&mut *self.inf), self.nodes);
            lower.annotation = true;
            lower.result = result.then_some(node);
            lower.declare(declared);
            lower.nominal = Some(Vec::new());
            let t = self.cx.lower(&mut lower, node)?;
            let uses: Vec<super::semantic::Use> = match &lower.nominal {
                Some(uses) if !self.aliases.is_empty() => uses
                    .iter()
                    .filter(|u| u.binders == 0)
                    .map(|u| (u.def, u.targs.clone(), u.regions.clone()))
                    .collect(),
                _ => Vec::new(),
            };
            // Its aggregate uses meet their bounds (rustc's
            // well-formedness of a user type).
            let late = self
                .cx
                .check_body_uses_late(self.def, &mut lower, (self.file, node))?;
            let sites = (
                std::mem::take(&mut lower.sites),
                std::mem::take(&mut lower.alias_sites),
            );
            self.sem.last_queried = std::mem::take(&mut lower.queried);
            let open_uses = std::mem::take(&mut lower.open_uses);
            let fresh = std::mem::take(&mut lower.fresh);
            let projected = lower.projected;
            (t, fresh, uses, (sites, late), open_uses, projected)
        };
        if projected {
            self.retain_written(super::writtennode::Lowered {
                nodes: written,
                rows,
                types,
                fresh: &fresh,
                annotation: true,
            });
        }
        let (t, fresh, uses, ((sites, alias), found)) = (t, fresh, uses, sites);
        let first_builtin = found.iter().find(|f| super::builtinwf::late_message(f.1));
        if let Some(&(_, message)) = first_builtin.filter(|_| !late) {
            return Err(self.error(node, message));
        }
        self.defer_written(node, found, false);
        self.defer_open(node, false, (first as usize, open_uses));
        self.written_wf(written, &sites);
        self.use_equalities(&uses, true);
        for (source, id) in fresh {
            self.regions.push(RegionRecord::Var {
                id,
                body: (self.file, self.root.index()),
                source: (self.file, source),
                origin: "annotation",
            });
        }
        self.settle_annotation_sites(&sites, &alias)?;
        if let Some(ty) = t.as_canon()
            && (!self.cx.out.types.is_well_formed(ty) || !self.cx.tail_formed(ty))
        {
            return Err(self.error(node, super::body::ILL_FORMED_BODY));
        }
        if let (Some(ty), true) = (t.as_canon(), sites.is_empty() && alias.is_empty()) {
            self.quantified_annotation_rows(node, ty);
        }
        self.record_user_type(node, t, first);
        Ok(t)
    }

    /// Moves what the pass's proofs since `outlives`, `picks` and `goals`
    /// left for the body's end into its record, closed; `false` (the
    /// proofs are undone, the body's typing proves them) when one is not.
    fn carry(&mut self, outlives: usize, picks: usize, goals: usize) -> bool {
        let mut carried = Carried::default();
        for (node, t, shorter) in std::mem::take(&mut self.sem.outlives)
            .into_iter()
            .skip(outlives)
        {
            match self.complete(t) {
                Some(t) => carried.outlives.push((node.index(), t, shorter)),
                None => return false,
            }
        }
        for (node, imp, vars) in std::mem::take(&mut self.parent_picks)
            .into_iter()
            .skip(picks)
        {
            match vars
                .iter()
                .map(|&v| self.complete(v))
                .collect::<Option<Vec<TyId>>>()
            {
                Some(vars) => carried.picks.push((node.index(), imp, vars)),
                None => return false,
            }
        }
        // The picks' where-clause goals are pushed again as the body
        // adopts them.
        self.goals.truncate(goals);
        let into = &mut self.cx.annotation_regions.carried;
        into.outlives.append(&mut carried.outlives);
        into.picks.append(&mut carried.picks);
        true
    }

    /// The typed body's adoption of its annotation pass's deferred
    /// requirements, before its own: the type-outlives rows its proofs
    /// recorded and the impls they settled through (their where-clauses
    /// become goals at the projection's node).
    pub(super) fn adopt_annotation_pass(&mut self) {
        let carried = std::mem::take(&mut self.cx.annotation_regions.carried);
        // Read by [`Body::universal_aliases`], which runs next.
        self.lazy_aliases |= carried.selves;
        self.sem.proved.extend(carried.proved);
        for (node, t, shorter) in carried.outlives {
            self.sem
                .outlives
                .push((NodeId::from_index(node), T::canon(t), shorter));
        }
        for (node, imp, vars) in carried.picks {
            self.parent_requirements(
                NodeId::from_index(node),
                imp,
                vars.into_iter().map(T::canon).collect(),
            );
        }
    }

    /// The semantic view's normalization of a body annotation's closed
    /// projections over body regions (`sites`, [`Lower::sites`]): each in
    /// a proof at its node ([`Body::site_proof`]: identity rows, the
    /// impl's `inference` regions, header equalities and outlives), its
    /// normal form recorded for the node (`result-contracts/
    /// member-same-lifetime`: `&'2 u8`, then `&'1 u8`).
    pub(super) fn annotation_sites(&mut self, sites: &[(u32, TyId, u32)]) -> super::TResult<()> {
        for &(node, original, at) in sites {
            let site = NodeId::from_index(node);
            let outer = self.sem.proof_site.replace(site);
            // One naming a region is proved at each site (its rows); a
            // regionless one reuses an earlier site's proof.
            let mut regions = Vec::new();
            super::semantic::regions_of(&self.cx.out.types, original, &mut regions);
            self.sem.annotation_site = Some(AnnotationSite::Path);
            let settled = self.settle_site(at, !regions.is_empty());
            self.sem.annotation_site = None;
            self.sem.proof_site = outer;
            settled?;
            let var = self.inf.projections[at as usize].var;
            let result = self.complete(var).unwrap_or(original);
            self.cx
                .out
                .assoc
                .nodes
                .push(((self.file, node), original, result));
        }
        Ok(())
    }

    /// Settles annotation projection `at` at the proof site with the
    /// projections its normal form names, in creation order
    /// (`recursion/headers/recursive-associated-base`: `<W<W<u8>> as
    /// A>::Out` is `<W<u8> as A>::Out`, then `u8`). With `each`, `at` is
    /// proved even when an earlier site proved the same application
    /// (`loop106/b7`); the projections its definition names reuse earlier
    /// proofs (`sitescale.py nested`: N annotations over a 20-deep chain
    /// prove the chain once; re-proving each site's regionless
    /// application solved its impl's 19-deep where-clause again: 3.5×
    /// the time, 2× the memory at N = 4000).
    pub(super) fn settle_site(&mut self, at: u32, each: bool) -> super::TResult<bool> {
        let mark = self.inf.projections.len();
        self.sem.site_each = each;
        let settled = self.settle_projection(at, true);
        self.sem.site_each = false;
        let settled = settled?;
        let mut next = mark;
        while next < self.inf.projections.len() {
            self.settle_projection(next as u32, true)?;
            next += 1;
        }
        Ok(settled)
    }

    /// Proves body annotation projections over the body's regions at
    /// their sites, recording each normal form for the body's typing to
    /// reuse: a qualified path's projection at its node; a closed alias's
    /// target at the alias path, each projection proved once to its
    /// normal form and once more as the alias's written use (PA20 loop
    /// 94 `k4`: `let p: Q<'_, u8>` proves `<W<u8> as A<'1>>::Out` with
    /// `'2`, then `'3`).
    pub(super) fn settle_annotation_sites(
        &mut self,
        sites: &[(u32, TyId, u32)],
        alias: &[AliasSite],
    ) -> super::TResult<()> {
        self.annotation_sites(sites)?;
        for &(node, original, at) in sites {
            let var = self.inf.projections[at as usize].var;
            let result = self.complete(var).unwrap_or(original);
            self.cx
                .annotation_regions
                .settled
                .insert(super::node_key(self.file, node), (result, original));
        }
        for a in alias {
            let site = NodeId::from_index(a.node);
            // An open target is proved as the body types it, under the
            // body's universal aliases (created here), and its closed
            // application once more.
            let open = a.original == NONE;
            if open && self.cx.annotation_regions.recording.is_some() {
                // Its proofs in the typing come before the universal
                // aliases' equalities (PA20 loop 110 `caller-bound-
                // matches`).
                self.cx.annotation_regions.carried.selves = true;
                continue;
            }
            if open {
                self.ensure_aliases(site);
                self.sem.aliased_lets = true;
            }
            let outer = self.sem.proof_site.replace(site);
            let mut settled = Ok(true);
            if a.single {
                self.sem.alias_site = Some(
                    self.cx
                        .out
                        .types
                        .list(a.lifetimes)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect(),
                );
            }
            let applied = !open && !a.written;
            self.sem.annotation_site = Some(match applied {
                true => AnnotationSite::Applied,
                false => AnnotationSite::Alias,
            });
            for at in a.projections.0..a.projections.1 {
                settled = match a.single {
                    true => self.settle_site(at, false),
                    false => self.settle_projection(at, true),
                };
                if settled.is_err() {
                    break;
                }
            }
            self.sem.annotation_site = None;
            self.sem.alias_site = None;
            // (An open target's type interns as the body records it,
            // after the second proofs.)
            let normal = match settled {
                Ok(_) if !open => self.complete(a.ty),
                _ => None,
            };
            if open {
                if settled.is_ok() {
                    for at in a.projections.0..a.projections.1 {
                        let p = self.inf.projections[at as usize].clone();
                        let p = self.aliased_projection(p);
                        let _ = self.normalize_one(&p);
                        self.projection_pick = None;
                    }
                }
            } else if let Some(normal) = normal {
                if a.retained {
                    let row = ((self.file, a.node), a.original, normal);
                    self.cx.out.assoc.nodes.push(row);
                }
                for at in (a.projections.0..a.projections.1).filter(|_| !a.single) {
                    let p = self.inf.projections[at as usize].clone();
                    if applied && p.binder == 0 {
                        continue;
                    }
                    let _ = self.normalize_one(&p);
                    self.projection_pick = None;
                }
                self.cx
                    .annotation_regions
                    .settled
                    .insert(super::node_key(self.file, a.node), (normal, a.original));
            }
            self.sem.proof_site = outer;
            settled?;
        }
        Ok(())
    }
}

/// The bodies the annotation pass lowers, in definition order: each
/// function's and each constant or static initializer not yet typed by
/// an early evaluation, `(definition, file, root)`.
pub fn annotated_bodies(cx: &Cx<'_>) -> Vec<(u32, u32, NodeId)> {
    use crate::names::DefKind;
    use crate::syntax::ItemKind;
    let k = cx.k;
    let mut out = Vec::new();
    for def in k.own_defs() {
        if k.defs[def as usize].file == NONE {
            continue;
        }
        let root = match k.defs[def as usize].kind {
            DefKind::Function if k.foreign.contains_key(&def) => continue,
            DefKind::Function
                if cx.out.traits.member_of.contains_key(&def) && !cx.has_body(def) =>
            {
                continue;
            }
            DefKind::Function if cx.bodiless_intrinsic(def) => continue,
            DefKind::Function => match cx.item_of(def).2.kind {
                ItemKind::Function(sig) => sig.body,
                _ => None,
            },
            DefKind::Const | DefKind::Static
                if !cx.anon.checked.contains_key(&def)
                    && !(cx.out.traits.member_of.contains_key(&def)
                        && !cx.const_has_value(def)) =>
            {
                match cx.item_of(def).2.kind {
                    ItemKind::Const { value, .. } | ItemKind::Static { value, .. } => value,
                    _ => None,
                }
            }
            _ => continue,
        };
        if let Some(root) = root {
            out.push((def, k.defs[def as usize].file, root));
        }
    }
    out
}

impl Cx<'_> {
    /// Notes that the crate's rows so far are the annotation pass's.
    pub(super) fn end_annotation_pass(&mut self) {
        self.annotation_regions.passed = self.out.regions.len();
    }

    /// Moves the `let` annotations' rows of every body after the pass's.
    pub(super) fn place_let_rows(&mut self) {
        let at = self.annotation_regions.passed;
        let lets = std::mem::take(&mut self.annotation_regions.lets);
        self.out.regions.splice(at..at, lets);
    }

    /// Lists what the annotation pass interned for the written type of
    /// node key `key`, once: its body's typing lowers it now.
    pub(super) fn list_annotation(&mut self, key: u64) {
        let Some(Unlisted { types, checks }) = self.annotation_regions.unlisted.remove(&key) else {
            return;
        };
        let mut placed: Vec<&Check> = checks.iter().filter(|c| c.place != usize::MAX).collect();
        placed.sort_by_key(|c| c.place);
        let mut placed = placed.into_iter().peekable();
        // In the order they were made.
        let mut made = checks.iter().map(|c| c.made.clone()).peekable();
        let mut families = FxMap::default();
        for next in types.start..=types.end {
            while let Some(check) = placed.next_if(|c| c.place <= next) {
                for t in check.made.clone() {
                    self.out.types.reveal(t as TyId);
                }
            }
            while made.next_if(|m| m.end <= next).is_some() {}
            if next < types.end && made.peek().is_none_or(|m| next < m.start) {
                self.out.types.reveal(next as TyId);
                self.projection_equalities(next as TyId, &mut families);
            }
        }
    }

    /// Notes the types a check of whether implementation `imp` may apply
    /// interned since the table's extent was `from`, while a written type
    /// is lowered ahead of its body's typing.
    pub(super) fn checked_impl(&mut self, imp: u32, from: usize) {
        let end = self.out.types.len();
        if self.out.types.quiet && end > from {
            self.annotation_regions.checks.push(Check {
                imp,
                made: from..end,
                place: usize::MAX,
            });
        }
    }

    /// Places what the last check of implementation `imp` interned here,
    /// where a written type takes its definition from it.
    pub(super) fn place_check(&mut self, imp: u32) {
        let place = self.out.types.len();
        let mut checks = self.annotation_regions.checks.iter_mut().rev();
        if let Some(check) = checks.find(|c| c.imp == imp)
            && check.place == usize::MAX
        {
            check.place = place;
        }
    }

    /// The highest region number recorded so far in any body, scanning
    /// only the records since the last demand (a probe failure's
    /// truncation scans again).
    pub(super) fn region_high(&mut self) -> u32 {
        let (mut at, mut high) = self.annotation_regions.high;
        let records = &self.out.regions;
        if at > records.len() {
            (at, high) = (0, 0);
        }
        for r in &records[at..] {
            if let RegionRecord::Var { id, .. } = *r {
                high = high.max(id);
            }
        }
        self.annotation_regions.high = (records.len(), high);
        high
    }
}

/// Runs the annotation pass over the bodies of `defs` in order.
pub fn annotation_pass(
    cx: &mut Cx<'_>,
    scratch: &mut super::body::Scratch,
    defs: &[(u32, u32, NodeId)],
) {
    for &(def, file, root) in defs {
        let module = cx.def_module(def);
        let mut body = Body::new(cx, scratch, file, root, None);
        body.def = def;
        body.module = module;
        body.prelower();
    }
}

/// Whether a closed body type `t` is proved at its site by the
/// annotation pass ([`Body::annotation_sites`]) and its binding typed by
/// the normal form: it names a body region, or, in an `annotation`
/// written outside fn pointers ([`Lower::annotation`]; an expression
/// path's normalizes at its node), names neither its function's type
/// parameters (a rigid projection,
/// [`Body::qualified_self_proof`]) nor a fn pointer. `let
/// x: <S as A<'static>>::Out` proves the impl's `'a` equal to `'static`
/// at the annotation (PA20 `inspection/mixed`), `<S as A<'a>>::Out` the
/// impl's `'a` equal to `'a`'s opened region ([`Body::site_proof_at`]),
/// `<S as A>::Out` defined as `&'static u8` types the binding `&'static
/// u8` (`loop106/f1`).
pub(super) fn is_site(types: &super::ty::Types, t: TyId, annotation: bool) -> bool {
    let mut regions = Vec::new();
    super::semantic::regions_of(types, t, &mut regions);
    if regions.iter().any(|r| r.as_var().is_some()) {
        return true;
    }
    annotation && !types.has_params(t) && !has_fn_pointer(types, t)
}

/// Whether `t` contains a fn pointer type: its bound regions are not the
/// function's, and the function's lifetimes appear shifted under it
/// (`review87/fnptr_f03`: `'x` is `bound:1:0` in `W<fn(&'x u8)>`).
pub(super) fn has_fn_pointer(types: &super::ty::Types, t: TyId) -> bool {
    let mut stack = vec![t];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Function { .. } => return true,
            TyKind::Reference { referent: e, .. }
            | TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e) => stack.push(e),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Adt { targs: l, .. }
            | TyKind::Projection { targs: l, .. }
            | TyKind::Tuple(l) => stack.extend_from_slice(types.list(l)),
            _ => {}
        }
    }
    false
}
