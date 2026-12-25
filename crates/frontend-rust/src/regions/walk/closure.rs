//! Closure values: a closure expression's environment keeps the regions
//! of its captures.
//!
//! The walk evaluates each capture's place from its root binding's
//! region type, in environment order: a by-value capture's field is the
//! place's type, a by-reference one's a reference to it of a borrow region
//! of its own, with the storage constraints of the captured place. The
//! closure's region type lists the regions of its fields in fold order as
//! its arguments, so a live closure keeps its captures' loans live. Until it
//! is made, one region that all of them outlive keeps them.
//!
//! The closure's body is walked in the enclosing body's graph, under a
//! scope region of its own ([`crate::regions::graph::Graph::scope`]):
//! rustc checks the body on its own, its signature's and captures'
//! regions free, so a borrow of the body's locals or of its by-value
//! captures may not flow into them (`output-interfaces/owned-outer`:
//! `move||&x`). A by-reference capture's root is a dereference of a
//! region of its own in the body, bounded by the captured places.

use super::{Place, Val, Walk};
use crate::names::node_key;
use crate::regions::graph::Rg;
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::closure::{Capture, CaptureMode, Step};
use crate::types::quantified::QDEPTH;
use crate::types::ty::{self, Region, TyKind};

impl Walk<'_, '_> {
    /// Closure expression `node`'s value.
    pub(super) fn closure_value(&mut self, node: NodeId) -> Val {
        let typed = self.rx.typed;
        let own = self.node_type(node);
        let Some(&id) = typed
            .closures
            .of_node
            .get(&node_key(self.file, node.index()))
        else {
            return Val {
                ty: own,
                place: Place::Local,
            };
        };
        let rec = &typed.closures.recs[id as usize];
        let mut borrow: Option<Rg> = None;
        let mut regions: Vec<u32> = Vec::new();
        let mut fields: Vec<RTy> = Vec::new();
        // Each by-reference capture's region in the body, which is its
        // loan's (rustc's per-upvar borrow region): bounded by the
        // captured place as the shared borrow is, and outliving it. Its
        // flows in the body extend its own loan, not another's
        // (`sibling-closure-inputs/mutable-slot`; `||(&s.x, s.y)` does
        // not hold `s.y` while the result lives), and a body result
        // borrowed through it keeps it (`receiver-adapters/
        // crossed-output`).
        let mut loans: Vec<Rg> = Vec::new();
        let mut behind = false;
        let mut declared = (self.declared.remove(&id))
            .map_or_else(Vec::new, |args| self.rx.region_args(args))
            .into_iter();
        if rec.captures.iter().any(|c| self.shares_part(c)) {
            self.rx.g.part_sharers.push(node.index());
        }
        for c in &rec.captures {
            let mut v = match self.locals.get(&c.root).copied() {
                Some(ty) => Val {
                    ty,
                    place: self.root_place(c.root),
                },
                None => Val {
                    ty: self.fresh_type(c.root_ty),
                    place: Place::Local,
                },
            };
            for (k, &step) in c.path.iter().enumerate() {
                v = match (step, self.rx.rt.kind(v.ty)) {
                    (
                        Step::Deref,
                        TyKind::Reference {
                            mutable,
                            region,
                            referent,
                        },
                    ) => Val {
                        ty: referent,
                        place: self.deref_place(v.place, region, mutable),
                    },
                    (Step::Field(f), _) => Val {
                        ty: self.capture_field(node, v.ty, f, c.tys[k]),
                        place: self.step_place(v.place, step),
                    },
                    _ => Val {
                        ty: self.fresh_type(c.tys[k]),
                        place: self.step_place(v.place, step),
                    },
                };
            }
            if self.rx.any_bindings {
                self.captured.push((v.ty, node.index()));
            }
            let field = match c.mode {
                CaptureMode::ByValue => v.ty,
                mode => {
                    let mutable = mode >= CaptureMode::Unique;
                    let place = self.borrowed(v.place, mutable, v.ty);
                    let held = match borrow {
                        Some(held) => held,
                        None => *borrow.insert(self.var()),
                    };
                    let own = self.var();
                    self.require(own, held, node);
                    self.constrain_borrow(own, node, place);
                    loans.push(own);
                    behind |= mutable;
                    self.rx.rt.t.intern(TyKind::Reference {
                        mutable,
                        region: rty::region(own),
                        referent: v.ty,
                    })
                }
            };
            // The environment's field takes fresh regions the captured
            // value's outlive at the closure (rustc's renumbered upvar
            // types): `'a` of a moved `x: &'a S<'b>` reaches a `'static`
            // hidden type through the closure (`formation-truncation/
            // whole-root`).
            let g = &mut self.rx.g;
            let fresh =
                (self.rx.rt).freshen(field, &mut || declared.next().unwrap_or_else(|| g.var()));
            self.rx.relate(
                field,
                fresh,
                crate::regions::relate::Variance::Co,
                node.index(),
            );
            self.rx
                .rt
                .visit(fresh, 0, &mut |r, depth| match r.as_bound() {
                    Some((d, _)) if d < depth => {}
                    _ => regions.push(r.raw()),
                });
            fields.push(fresh);
        }
        if let Some(r) = borrow
            && let Some(n) = self.note(node)
        {
            n.borrow = r;
        }
        if !loans.is_empty()
            && let Some(rec) = &mut self.rx.rec
        {
            let start = rec.capture_loans.len() as u32;
            rec.capture_loans.extend_from_slice(&loans);
            rec.capture_at
                .insert(node.index(), (start, rec.capture_loans.len() as u32));
        }
        let ty = match self.rx.rt.kind(own) {
            TyKind::Closure { targs, .. } => {
                let args = self.rx.rt.t.intern_list(&regions);
                self.rx.rt.closure_args.insert(id, args);
                if self.rx.rec.is_some() {
                    let fields = self.rx.rt.t.intern_list(&fields);
                    self.rx.rt.environments.insert(id, (args, fields));
                }
                self.rx.rt.t.intern(TyKind::Closure { id, args, targs })
            }
            _ => own,
        };
        self.closure_body(id, (&loans, behind), ty);
        // A closure capturing nothing is a constant (zero-sized) value,
        // promotable as a function pointer (`closure-pointers/promotion`).
        let place = if rec.captures.is_empty() {
            Place::Const
        } else {
            Place::Local
        };
        Val { ty, place }
    }

    /// Whether `capture` shares a part of a variable that the closure
    /// around it captures mutably, not only that part.
    fn shares_part(&self, capture: &Capture) -> bool {
        if capture.mode != CaptureMode::Shared
            || !matches!(capture.path.last(), Some(Step::Field(_)))
        {
            return false;
        }
        let closures = &self.rx.typed.closures;
        let around = (self.rx.g.scope_node(self.scope.0))
            .and_then(|around| closures.of_node.get(&node_key(self.file, around)));
        around.is_some_and(|&id| {
            closures.recs[id as usize].captures.iter().any(|c| {
                c.root == capture.root
                    && matches!(c.mode, CaptureMode::Unique | CaptureMode::Mutable)
                    && c.path.len() < capture.path.len()
                    && capture.path.starts_with(&c.path)
            })
        })
    }

    /// Walks closure `id`'s body in the enclosing body's graph (its
    /// coercions, reborrows and borrows are retained as the enclosing
    /// body's): its inputs bound to its signature opened by fresh
    /// regions, its result coerced to the signature's, its upvars the
    /// enclosing bindings' types. The walk's control state is restored
    /// after.
    fn closure_body(&mut self, id: u32, (loans, mutates): (&[Rg], bool), closure_ty: RTy) {
        let typed = self.rx.typed;
        let rec = &typed.closures.recs[id as usize];
        let sig = typed.written_signature(id);
        if sig == crate::names::NONE {
            return;
        }
        let node = NodeId::from_index(rec.node);
        let parent = match self.scope.0 {
            crate::regions::graph::LOCAL => crate::names::NONE,
            scope => scope,
        };
        let imported = match rec.goal_sig {
            true => self.goal_sig_type(id, sig),
            false => self.closure_sig_type(sig, rec.bound_sig),
        };
        let imported = self.inferred_positions(id, imported);
        let calls = self.late_bound(id, imported);
        let returned = self.returned_closures(sig);
        let imported = self.rx.rt.with_environments(imported);
        let calls = self.rx.rt.with_environments(calls);
        self.closure_sigs.insert(id, calls);
        self.state_futures(id, closure_ty, calls);
        let item = self.generated_values(id, calls);
        self.record_sig_regions(id, &[calls, item.unwrap_or(ty::UNIT)]);
        self.pending_closure_bounds(id, calls);
        if rec.goal_sig && rec.expected != crate::names::NONE {
            self.check_goal_expected(node, rec.expected, calls);
        }
        // The signature's own binder opens; a function pointer input
        // keeps its own (`generic-receivers/nested-callable`). An
        // annotated closure's expectation's binder opens as rustc's
        // liberated expected signature (`|x: &u8| x` for `for<'a> Fn(&'a
        // u8) -> &'static u8` cannot return `x`).
        let imported = match rec.expected {
            crate::names::NONE => imported,
            _ => calls,
        };
        self.signature_static(node, imported);
        let TyKind::Function { binders, .. } = self.rx.rt.kind(imported) else {
            return;
        };
        // Its bound regions are placeholders within the body's scope
        // (rustc checks the body with them free and local to it): they
        // outlive the body but no exterior region
        // (`execution-self/parent-binder-collision`).
        let first_hidden = self.rx.g.hidden.len() as u32;
        let scope = self.rx.g.scope(parent, rec.node);
        let mut map: Vec<Option<Rg>> = (0..binders)
            .map(|_| {
                Some(
                    self.rx
                        .g
                        .scoped_placeholder(scope.0, false, crate::names::NONE),
                )
            })
            .collect();
        let opened = self.rx.rt.open(imported, &map);
        let TyKind::Function { params, result, .. } = self.rx.rt.kind(opened) else {
            return;
        };
        let mut inputs: Vec<RTy> = self.rx.rt.list(params).to_vec();
        use crate::syntax::Kind;
        // An async or `gen` block has no parameters.
        let own = NodeId::from_index(rec.node);
        let nodes = match self.ast.node(own).kind {
            Kind::Closure { params, .. } => Some(params),
            Kind::Block { .. } => None,
            _ => return,
        };
        // A coroutine is resumed with one type, whose elided lifetimes
        // are inferred: its body keeps an input across resumptions.
        let generated = typed.types.closures[id as usize].generated.is_some();
        if let Some(nodes) = nodes.filter(|_| rec.unexpected && !generated) {
            self.elided_placeholders(nodes, &mut inputs, &mut map, scope.0);
        }
        let result = match rec.open_result {
            true => self.inferred_view(result, node),
            false => result,
        };
        // The captures' and the signature's regions outlive the body; a
        // returned closure's captures are blamed at it, after the body.
        for &(_, args) in &returned {
            map.extend(self.rx.region_args(args).into_iter().map(Some));
        }
        let mut free = Vec::new();
        for ty in inputs.iter().copied().chain([result, closure_ty]) {
            self.rx.rt.visit(ty, 0, &mut |r, _| {
                free.extend(rty::rg(r).filter(|rg| !map.contains(&Some(*rg))))
            });
        }
        let mut items = inputs.clone();
        items.push(result);
        let outer = self.rx.enter_signature(&items, &map);
        let given = self.body_given(id, sig, &inputs);
        for rg in free {
            let from = self.rx.g.edges.len();
            self.require(rg, scope.1, node);
            if given.contains(&rg) {
                self.rx.g.unnamed_from(from, node.index());
            }
        }
        // A borrowed environment's captures lie behind its receiver, a
        // reference of the call's own region (a placeholder within the
        // scope). A borrow of a by-value capture reaches no exterior
        // region (`output-interfaces/mutable-receiver-escape`: `move || {
        // *r += 1; &mut *r }`); nor, through an `FnMut` receiver, does a
        // reborrow of a mutable or unique by-reference capture (rustc's
        // "captured variable cannot escape `FnMut` closure body": `||
        // &mut v`). A shared capture's dereference ends a reborrow's
        // path before the receiver.
        //
        // rustc fixes an expected `FnOnce` closure's kind to the
        // expectation's and checks its body with the environment by value:
        // its by-reference and by-value captures alike reach their own
        // regions (`callable-results/active-loan`: `move||(p,)` for `F:
        // FnOnce() -> (&'a mut u8,)` returns the reborrow, and the later
        // assignment conflicts with its loan; core's `fmt/builders.rs`
        // `PadAdapter::wrap` returns `slot.insert(..)` of a moved `slot`
        // through `F: FnOnce(..) -> &'c mut dyn Write`).
        let kind = typed.types.closures[id as usize].kind;
        let once = kind == 2;
        let by_value = !once && rec.captures.iter().any(|c| c.mode == CaptureMode::ByValue);
        let behind = kind == 1 && mutates;
        let env = match by_value || behind {
            true => self
                .rx
                .g
                .scoped_placeholder(scope.0, false, crate::names::NONE),
            false => crate::names::NONE,
        };
        let receiver = if behind { env } else { crate::names::NONE };
        let mut saved_roots = self.enter_upvars(node, &rec.captures, loans, receiver);
        if by_value {
            self.enter_owned_upvars(&rec.captures, (env, kind == 1), &mut saved_roots);
        }
        let saved_scope = std::mem::replace(&mut self.scope, scope);
        let (first_var, first_edge) = (self.rx.g.vars, self.rx.g.edges.len() as u32);
        let nodes = nodes.map_or(&[][..], |nodes| self.ast.list(nodes));
        for (at, &raw) in nodes.iter().enumerate() {
            let Kind::Parameter { pat, .. } = self.ast.node(NodeId::from_index(raw)).kind else {
                continue;
            };
            if let Some(&ty) = inputs.get(at) {
                self.bind_param(pat, ty);
            }
        }
        let saved_ret = self.ret.replace(result);
        let saved_frames = std::mem::take(&mut self.frames);
        let saved_reachable = self.reachable;
        let saved_extending = std::mem::replace(&mut self.extending, false);
        let saved_promotes = std::mem::replace(&mut self.promotes_calls, false);
        let saved_reads = std::mem::replace(&mut self.reads_statics, false);
        let saved_hint = self.hint.take();
        let saved_waiting = self.waiting.take();
        let saved_captured = std::mem::take(&mut self.captured);
        let saved_yields = self.enter_generated(id, item, &inputs);
        self.reachable = true;
        match self.ast.node(own).kind {
            Kind::Block { stmts, tail, .. } => {
                self.own_block(own, stmts, tail, result);
            }
            _ => {
                self.expr(NodeId::from_index(rec.body), Some(result));
            }
        }
        self.yields = saved_yields;
        let from = self.rx.g.edges.len();
        for (id, args) in returned {
            // Another crate's closure, in the hidden type of a function's
            // result, has no expression here.
            let blamed = match typed.closures.recs[id as usize].node {
                crate::names::NONE => node,
                own => NodeId::from_index(own),
            };
            for rg in self.rx.region_args(args) {
                self.require(rg, scope.1, blamed);
            }
        }
        self.rx.g.unnamed_from(from, node.index());
        self.rx.leave_signature(outer);
        self.release_captures();
        self.captured = saved_captured;
        self.rx.g.bodies.push(crate::regions::graph::BodyMark {
            node: rec.node,
            edges: (first_edge, self.rx.g.edges.len() as u32),
            vars: first_var,
            hidden: (first_hidden, self.rx.g.hidden.len() as u32),
            parts: self.has_parts(NodeId::from_index(rec.body)),
            receiver: if by_value { env } else { crate::names::NONE },
            env,
        });
        self.ret = saved_ret;
        self.promotes_calls = saved_promotes;
        self.reads_statics = saved_reads;
        self.frames = saved_frames;
        self.reachable = saved_reachable;
        self.extending = saved_extending;
        self.hint = saved_hint;
        self.waiting = saved_waiting;
        self.scope = saved_scope;
        self.upvars.restore(saved_roots);
    }

    /// Requires at closure `node` what the inputs and result of its
    /// signature `sig` declare to outlive `'static` (`|_: Held<'a>|` of
    /// `struct Held<'a: 'static>`), though nothing calls it. A bound
    /// between two of the signature's lifetimes, or of a type parameter,
    /// is known within the body instead, and its calls' to prove (`|_:
    /// Pair<'a, 'b>|` alone does not need `'b: 'a`; rustc's body takes
    /// the lifetimes of its signature as its own).
    fn signature_static(&mut self, node: NodeId, sig: RTy) {
        if !self.rx.needs_static(sig) {
            return;
        }
        let (mut given, mut own) = (Vec::new(), Vec::new());
        let g = &mut self.rx.g;
        let separate = self.rx.rt.freshen(sig, &mut || g.var());
        for (ty, out) in [(sig, &mut given), (separate, &mut own)] {
            self.rx.rt.visit(ty, 0, &mut |r, _| out.push(rty::rg(r)));
        }
        let mut pairs = Vec::new();
        self.rx.wf(separate, &mut pairs);
        for (long, short) in pairs {
            let at = own.iter().position(|&rg| rg == Some(long));
            if short == crate::regions::graph::STATIC
                && let Some(Some(long)) = at.map(|at| given[at])
            {
                self.require(long, short, node);
            }
        }
    }

    /// The regions of closure `id`'s inputs `inputs`, of type checking's
    /// signature `sig`, that only its body gives: the unnamed ones of the
    /// parts its expectation left unknown
    /// ([`crate::types::closure::Closures:: open_inputs`]). A reference
    /// that is a whole input is coerced into it, with a region of its
    /// own.
    fn body_given(&self, id: u32, sig: ty::TyId, inputs: &[RTy]) -> Vec<Rg> {
        let mut given = Vec::new();
        let typed = self.rx.typed;
        let (Some(open), TyKind::Function { params, .. }) =
            (typed.closures.open_inputs.get(&id), typed.types.kind(sig))
        else {
            return given;
        };
        for path in open {
            let at = path[0] as usize;
            let (Some(&own), Some(&ty)) = (typed.types.list(params).get(at), inputs.get(at)) else {
                continue;
            };
            let (Some(own), Some(ty)) = (
                part_at(&typed.types, own, &path[1..]),
                part_at(&self.rx.rt.t, ty, &path[1..]),
            ) else {
                continue;
            };
            if path.len() == 1 && matches!(self.rx.rt.kind(ty), TyKind::Reference { .. }) {
                continue;
            }
            let mut unnamed = Vec::new();
            rty::visit_free(&typed.types, own, 0, &mut (1 << 16), &mut |r| {
                unnamed.push(r != Region::STATIC && r.as_bound().is_none())
            });
            let mut at = 0;
            self.rx.rt.visit(ty, 0, &mut |r, _| {
                if unnamed.get(at) == Some(&true) {
                    given.extend(rty::rg(r));
                }
                at += 1;
            });
        }
        given
    }

    /// The closures that the result of closure signature `sig` holds, with
    /// their environments' regions: those of a value the walk has met, else
    /// fresh ones the value will take ([`Walk::declared`]), so that a call's
    /// result keeps what the returned closure captured (`let h = f(1);` for
    /// `f: |p| move || *r`).
    pub(super) fn returned_closures(&mut self, sig: ty::TyId) -> Vec<(u32, ty::List)> {
        let typed = self.rx.typed;
        if sig == crate::names::NONE {
            return Vec::new();
        }
        let TyKind::Function { result, .. } = typed.types.kind(sig) else {
            return Vec::new();
        };
        let mut held = Vec::new();
        rty::held_closures(&typed.types, result, &mut held, &|_| false);
        (held.into_iter())
            .map(|id| (id, self.declare_closure(id)))
            .collect()
    }

    /// The regions of closure `id`'s environment: its value's, or fresh
    /// ones the value will take ([`Walk::declared`]).
    pub(super) fn declare_closure(&mut self, id: u32) -> ty::List {
        if let Some(&args) = self.rx.rt.closure_args.get(&id) {
            return args;
        }
        let regions: Vec<u32> = (0..rty::env_regions(&self.rx.typed.types, id))
            .map(|_| rty::region(self.var()).raw())
            .collect();
        let args = self.rx.rt.t.intern_list(&regions);
        self.rx.rt.closure_args.insert(id, args);
        self.declared.insert(id, args);
        args
    }

    /// States the environments of the closures type `ty` holds, and of
    /// those its futures borrow ([`Self::declare_closure`]). An imported
    /// closure's type names its own.
    pub(super) fn declare_held(&mut self, ty: ty::TyId) {
        let typed = self.rx.typed;
        let mut held = Vec::new();
        rty::held_closures(&typed.types, ty, &mut held, &|_| false);
        for id in held {
            match self.rx.rt.futures.get(&id).cloned() {
                Some(origins) => {
                    for origin in origins {
                        if let rty::Origin::Held(holder, _) = origin {
                            self.declare_closure(holder);
                        }
                    }
                }
                None if self.rx.rt.imported_closures.contains_key(&id) => {}
                None => {
                    self.declare_closure(id);
                }
            }
        }
    }

    /// Records, while facts are retained, the inferred regions of closure
    /// `id`'s signature types `sigs`, its calls' and the type a generated
    /// body yields (their free regions but `'static` and the item's
    /// lifetimes), which a live value of the closure's type
    /// keeps live ([`crate::regions::facts::BodyFacts::closure_sigs`]).
    /// A captured closure's are its holder's too: rustc's closure type
    /// names its upvars' types (`let d = move || c(&2)` keeps `c(&v)`'s
    /// loan while `d` is live).
    fn record_sig_regions(&mut self, id: u32, sigs: &[RTy]) {
        let typed = self.rx.typed;
        let Some(rec) = &mut self.rx.rec else {
            return;
        };
        let mut regions: Vec<Rg> = Vec::new();
        for &sig in sigs {
            self.rx.rt.visit(sig, 0, &mut |r, _| {
                if let Some(rg) = rty::rg(r)
                    && rg != crate::regions::graph::STATIC
                    && !super::is_universal(rg)
                    && !regions.contains(&rg)
                {
                    regions.push(rg);
                }
            });
        }
        if !rec.closure_sigs.is_empty() {
            let mut held = Vec::new();
            for c in &typed.closures.recs[id as usize].captures {
                rty::held_closures(&typed.types, c.ty, &mut held, &|_| false);
            }
            for inner in held.into_iter().filter(|&inner| inner != id) {
                for &rg in rec.closure_sigs.get(&inner).into_iter().flatten() {
                    if !regions.contains(&rg) {
                        regions.push(rg);
                    }
                }
            }
        }
        if !regions.is_empty() {
            rec.closure_sigs.insert(id, regions);
        }
    }

    /// Replaces the regions of elided reference lifetimes in annotated
    /// closure inputs `inputs` (parameters `nodes`) by placeholders within
    /// the body's scope `scope`, added to `map`: without an expectation they are
    /// the closure's own late-bound regions (`|x: &u8| x` returns a
    /// region no exterior one outlives: `generic-context/uncontextual-identity`).
    fn elided_placeholders(
        &mut self,
        nodes: crate::syntax::ListId,
        inputs: &mut [RTy],
        map: &mut Vec<Option<Rg>>,
        scope: Rg,
    ) {
        let mut elided = Vec::new();
        for (at, &raw) in self.ast.list(nodes).iter().enumerate() {
            let crate::syntax::Kind::Parameter {
                ty: Some(ty_node), ..
            } = self.ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if let Some(&input) = inputs.get(at) {
                self.elided_regions(ty_node, input, &mut elided, 0);
            }
        }
        if elided.is_empty() {
            return;
        }
        let mut pairs: Vec<(Rg, Rg)> = Vec::new();
        for (rg, at, same) in elided {
            if rg == crate::regions::graph::STATIC || pairs.iter().any(|&(r, _)| r == rg) {
                continue;
            }
            let p = match pairs.iter().find(|&&(r, _)| r == same) {
                Some(&(_, p)) => p,
                None => {
                    let p = self.rx.g.scoped_placeholder(scope, true, at);
                    map.push(Some(p));
                    p
                }
            };
            pairs.push((rg, p));
        }
        for input in inputs.iter_mut() {
            *input = self
                .rx
                .rt
                .fold(rty::Src::Own, *input, 0, &mut |r, _| match rty::rg(r) {
                    Some(rg) => pairs
                        .iter()
                        .find(|&&(x, _)| x == rg)
                        .map_or(r, |&(_, p)| rty::region(p)),
                    None => r,
                });
        }
    }

    /// The regions of the elided lifetimes of annotation `node` in its
    /// type `ty`, rustc's anonymous late-bound regions of a closure input
    /// (an elided or `'_` reference lifetime; a nominal type's `'_` or
    /// hidden lifetime arguments, and those of its type arguments;
    /// [`Walk::object_bound`]'s trait object bounds), each with its
    /// reference's annotation when the referent names a type parameter
    /// (else [`crate::names::NONE`]) and the listed region whose
    /// late-bound region it shares (else [`crate::names::NONE`]).
    pub(super) fn elided_regions(
        &self,
        node: NodeId,
        ty: RTy,
        out: &mut Vec<(Rg, u32, Rg)>,
        depth: u32,
    ) {
        use crate::syntax::{Kind, TyFlavor};
        if depth > 64 {
            return;
        }
        let (flavor, children) = match self.ast.node(node).kind {
            Kind::Type { flavor, children } => (flavor, children),
            Kind::Group(inner) => return self.elided_regions(inner, ty, out, depth + 1),
            Kind::Name | Kind::Path { .. } => return self.path_elided(node, ty, out, depth),
            _ => return,
        };
        let children = self.ast.list(children);
        match (flavor, self.rx.rt.kind(ty)) {
            (
                TyFlavor::Ref | TyFlavor::RefMut,
                TyKind::Reference {
                    region, referent, ..
                },
            ) => {
                let mut elided = crate::names::NONE;
                let anonymous = match children.len() {
                    1 => true,
                    _ => self.anonymous(NodeId::from_index(children[0])),
                };
                if anonymous && let Some(rg) = rty::rg(region) {
                    let generic = self.rx.rt.t.has_params(referent);
                    out.push((
                        rg,
                        if generic {
                            node.index()
                        } else {
                            crate::names::NONE
                        },
                        crate::names::NONE,
                    ));
                    elided = rg;
                }
                if let Some(&last) = children.last() {
                    let last = NodeId::from_index(last);
                    if let Some((bound, same)) = self.object_bound(last, referent, elided) {
                        out.push((bound, crate::names::NONE, same));
                    }
                    self.elided_regions(last, referent, out, depth + 1);
                }
            }
            (TyFlavor::Tuple, TyKind::Tuple(items)) => {
                for (&c, &item) in children.iter().zip(self.rx.rt.list(items)) {
                    self.elided_regions(NodeId::from_index(c), item, out, depth + 1);
                }
            }
            (
                TyFlavor::Slice | TyFlavor::Array,
                TyKind::Slice(elem) | TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. },
            ) => {
                if let Some(&first) = children.first() {
                    self.elided_regions(NodeId::from_index(first), elem, out, depth + 1);
                }
            }
            _ => {}
        }
    }

    /// Whether lifetime `node` is `'_`.
    pub(super) fn anonymous(&self, node: NodeId) -> bool {
        let text = &self.rx.k.files[self.file as usize].text;
        matches!(self.ast.node(node).kind, crate::syntax::Kind::Name)
            && &text[self.ast.node(node).span.range()] == "'_"
    }

    /// [`Walk::elided_regions`] of a path annotation naming a struct or
    /// an enum: its lifetime arguments when it writes none (rustc's
    /// hidden ones; `|e: &mut E|`), else its `'_` ones (`|e: E<'a, '_>|`),
    /// then each written type argument's (`|x: Option<&u8>|`). A closure
    /// type's inferred signature regions live with its value
    /// ([`Walk::record_sig_regions`]), so a late-bound one keeps no call's
    /// loans past it.
    fn path_elided(&self, node: NodeId, ty: RTy, out: &mut Vec<(Rg, u32, Rg)>, depth: u32) {
        let Some(def) = self
            .rx
            .typed
            .ref_of(self.file, node, crate::names::Ns::Type)
        else {
            return;
        };
        if self.rx.k.defs[def as usize].kind == crate::names::DefKind::Alias {
            return self.alias_elided((node, def), ty, out, depth);
        }
        let TyKind::Adt {
            def: adt,
            args,
            targs,
        } = self.rx.rt.kind(ty)
        else {
            return;
        };
        if adt != def
            || !matches!(
                self.rx.k.defs[def as usize].kind,
                crate::names::DefKind::Struct | crate::names::DefKind::Enum
            )
        {
            return;
        }
        // A bare name writes no arguments.
        let (lifetimes, types) = self.written_arguments(node);
        let regions: Vec<Region> = self
            .rx
            .rt
            .list(args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        for (at, region) in regions.into_iter().enumerate() {
            let anonymous = match lifetimes.get(at) {
                Some(&l) => self.anonymous(l),
                None => lifetimes.is_empty(),
            };
            if anonymous
                && let Some(rg) = rty::rg(region)
                && !super::is_universal(rg)
            {
                out.push((rg, crate::names::NONE, crate::names::NONE));
            }
        }
        for (&arg, &t) in types.iter().zip(self.rx.rt.list(targs)) {
            if let Some((bound, same)) = self.object_bound(arg, t, crate::names::NONE) {
                out.push((bound, crate::names::NONE, same));
            }
            self.elided_regions(arg, t, out, depth + 1);
        }
    }

    /// The lifetime bound of trait object annotation `node` (its type
    /// `ty`) behind a reference, when it is one of the closure's
    /// late-bound regions, with the region whose late-bound region it
    /// shares: without a written bound, the object lifetime default is
    /// the reference's lifetime, `elided` when the reference elides it
    /// (rustc binds a closure input's elided lifetime late, so
    /// `|it: &mut dyn Iterator<Item = u64>|` is `for<'a> fn(&'a mut (dyn
    /// Iterator<Item = u64> + 'a))`, and a `for` loop over `it` needs
    /// nothing of its caller); a written `'_` is a late-bound region of
    /// its own.
    fn object_bound(&self, node: NodeId, ty: RTy, elided: Rg) -> Option<(Rg, Rg)> {
        use crate::syntax::Kind;
        let mut node = node;
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let Kind::TraitType {
            is_impl: false,
            bounds,
        } = self.ast.node(node).kind
        else {
            return None;
        };
        let TyKind::Dynamic { region, .. } = self.rx.rt.kind(ty) else {
            return None;
        };
        let bound = rty::rg(region)?;
        let text = &self.rx.k.files[self.file as usize].text;
        let written = self.ast.list(bounds).iter().find_map(|&raw| {
            let Kind::Bound { value, .. } = self.ast.node(NodeId::from_index(raw)).kind else {
                return None;
            };
            let name = &text[self.ast.node(value).span.range()];
            (matches!(self.ast.node(value).kind, Kind::Name) && name.starts_with('\''))
                .then_some(name)
        });
        match written {
            None if elided != crate::names::NONE => Some((bound, elided)),
            Some("'_") => Some((bound, crate::names::NONE)),
            _ => None,
        }
    }

    /// Field ordinal `f` of a captured place of region type `base`
    /// (type `pa9` when the base is not an aggregate).
    fn capture_field(&mut self, node: NodeId, base: RTy, f: u32, pa9: ty::TyId) -> RTy {
        match self.rx.rt.kind(base) {
            TyKind::Tuple(items) => match self.rx.rt.list(items).get(f as usize) {
                Some(&t) => t,
                None => self.fresh_type(pa9),
            },
            TyKind::Adt { def, args, targs } => {
                let adts = &self.rx.typed.adts;
                let Some(&a) = adts.of_def.get(&def) else {
                    return self.fresh_type(pa9);
                };
                let first = adts.variants[adts.adts[a as usize].first as usize].first;
                let args = self.rx.region_args(args);
                self.field_at(node, first + f, &args, targs)
            }
            _ => self.fresh_type(pa9),
        }
    }

    /// Checks that an annotated closure's own signature `calls` satisfies
    /// the higher-ranked binder positions of its selected callable goal
    /// expectation `expected` (e.g. `|_b| -> <Y as Yokeable<'x>>::Output`
    /// against `for<'de> FnOnce(&'de T) -> <Y as Yokeable<'de>>::Output`).
    /// Non-bound regions of `expected` stay fresh so inferred type parameters
    /// never inject spurious `'static` constraints.
    fn check_goal_expected(&mut self, node: NodeId, expected: ty::TyId, calls: RTy) {
        let typed = self.rx.typed;
        let TyKind::Function { binders, .. } = typed.types.kind(expected) else {
            return;
        };
        let binders = u32::from(binders);
        let mut count = binders;
        let g = &mut self.rx.g;
        let rt = &mut self.rx.rt;
        let filled = std::mem::replace(&mut rt.fill_adts, true);
        rt.keep_unbound = true;
        let ty = rt.import(&typed.types, expected, &mut |r, depth| match r.as_bound() {
            Some((d, index)) if d >= QDEPTH => {
                count = count.max(binders + index + 1);
                Region::bound(depth - 1, binders + index)
            }
            Some((d, index)) if d + 1 == depth && index < binders => r,
            Some((d, _)) if d < depth.saturating_sub(1) => r,
            _ => rty::region(g.var()),
        });
        (self.rx.rt.fill_adts, self.rx.rt.keep_unbound) = (filled, false);
        if count == 0 {
            return;
        }
        let expected_rt = match self.rx.rt.kind(ty) {
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } if count > binders => {
                let params = self.rx.rt.list(params).to_vec();
                self.rx
                    .rt
                    .t
                    .function_abi(count, &params, result, is_unsafe, c_abi)
            }
            _ => ty,
        };
        let aliased = self.alias_universals(calls);
        self.rx.callable_eq(aliased, expected_rt, node.index());
    }

    /// The signature of annotated closure `id` whose other positions a
    /// use's callable bound gave ([`crate::types::closure::ClosureRec::
    /// goal_sig`]): an annotation names the body's lifetimes but in its `_`
    /// parts, any other position the bound's item's, fresh as a deduced
    /// signature's are (`apply(b, |r| -> u8 { *r })` for `F: FnOnce(&'a
    /// u8) -> u8`: `'a` is `apply`'s, not the caller's lifetime of its
    /// index).
    fn goal_sig_type(&mut self, id: u32, sig: ty::TyId) -> RTy {
        use crate::syntax::Kind;
        let rec = &self.rx.typed.closures.recs[id as usize];
        let (nodes, ret) = match self.ast.node(NodeId::from_index(rec.node)).kind {
            Kind::Closure { params, ret, .. } => (self.ast.list(params), ret),
            _ => (&[][..], None),
        };
        let own = self.closure_sig_type(sig, false);
        let given = self.closure_sig_type(sig, true);
        let (
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            },
            TyKind::Function {
                params: given_params,
                result: given_result,
                ..
            },
        ) = (self.rx.rt.kind(own), self.rx.rt.kind(given))
        else {
            return own;
        };
        let given_params = self.rx.rt.list(given_params).to_vec();
        let mut params: Vec<RTy> = self.rx.rt.list(params).to_vec();
        for (at, (own, given)) in params.iter_mut().zip(given_params).enumerate() {
            let param = nodes
                .get(at)
                .map(|&n| self.ast.node(NodeId::from_index(n)).kind);
            *own = match param {
                Some(Kind::Parameter {
                    ty: Some(written), ..
                }) => self.fresh_holes(written, *own, 0),
                _ => given,
            };
        }
        let result = match ret {
            Some(written) => self.fresh_holes(written, result, 0),
            None => given_result,
        };
        let binders = u32::from(binders);
        (self.rx.rt.t).function_abi(binders, &params, result, is_unsafe, c_abi)
    }

    /// Whether a closure's `body` has a tuple's or an `if`'s value.
    fn has_parts(&self, mut body: NodeId) -> bool {
        use crate::syntax::Kind;
        loop {
            body = match self.ast.node(body).kind {
                Kind::Tuple(_) | Kind::If { .. } => return true,
                Kind::Group(inner) => inner,
                Kind::Block {
                    tail: Some(tail),
                    flavor,
                    ..
                } if !flavor.is_coroutine() => tail,
                _ => return false,
            };
        }
    }

    /// Closure signature `sig` at a call: its own binder's regions kept, the
    /// enclosing item's lifetimes its universals, every other region but
    /// `'static` fresh. The fresh regions are inferred: a reference coerced
    /// to one moves unless type checking reborrowed it (rustc coerces to the
    /// signature's unresolved variable: `output-interfaces/explicit-return`,
    /// `nested-captures/inferred-input-port`).
    ///
    /// Type checking states an inferred signature's item lifetimes as it
    /// met them, unshifted: `bound(0, i)` directly under the signature's
    /// binder (`inherited-input-regions/borrowed-to-static`:
    /// `(|&s|s)(x)` of `x: &'c &'b u8` is `fn(&'r &'b u8) -> &'b u8`
    /// with `'b` at the binder's level). A region of that level the
    /// binder does not bind is the item's lifetime.
    ///
    /// A `deduced` signature (a use's callable bound's, [`crate::types::
    /// closure::ClosureRec::bound_sig`]) states its outer lifetimes in the
    /// bound's item's numbering: each is fresh, as rustc renumbers the
    /// closure's signature in the enclosing body, and the use relates them
    /// ([`Walk::callable_uses`]: `fmt.wrap_buf(|buf| ..)` for `F:
    /// FnOnce(&'b mut dyn Write) -> &'c mut dyn Write` where `'b: 'c`).
    ///
    /// A quantified bound's own lifetimes ([`QDEPTH`]) are the signature's
    /// late-bound ones, after its binder's: the body takes any.
    ///
    /// A struct expression type checking typed without region arguments
    /// has fresh ones there (`|| U { d: o }` returns a `U<'_>` that `o`
    /// outlives).
    pub(super) fn closure_sig_type(&mut self, sig: ty::TyId, deduced: bool) -> RTy {
        let typed = self.rx.typed;
        let universals = if deduced { 0 } else { self.rx.g.universals };
        let (function, binders) = match typed.types.kind(sig) {
            TyKind::Function { binders, .. } => (true, u32::from(binders)),
            _ => (false, 0),
        };
        let mut count = binders;
        let g = &mut self.rx.g;
        let inferred = &mut self.inferred;
        let rt = &mut self.rx.rt;
        let filled = std::mem::replace(&mut rt.fill_adts, true);
        rt.keep_unbound = true;
        let mut fresh = || {
            let v = g.var();
            inferred.insert(v, ());
            rty::region(v)
        };
        let ty = self
            .rx
            .rt
            .import(&typed.types, sig, &mut |r, depth| match r.as_bound() {
                Some((d, index)) if function && d >= QDEPTH => {
                    count = count.max(binders + index + 1);
                    Region::bound(depth - 1, binders + index)
                }
                Some((d, index))
                    if (d == depth || d + 1 == depth && index >= binders) && index < universals =>
                {
                    rty::region(crate::regions::graph::universal(index))
                }
                // A lifetime a deduced signature brought from another item's
                // bound is the call's to infer.
                Some((d, index)) if d >= depth || d + 1 == depth && index >= binders => fresh(),
                Some(_) => r,
                None if r == Region::STATIC => r,
                None => fresh(),
            });
        (self.rx.rt.fill_adts, self.rx.rt.keep_unbound) = (filled, false);
        match self.rx.rt.kind(ty) {
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } if count > binders => {
                let params = self.rx.rt.list(params).to_vec();
                self.rx
                    .rt
                    .t
                    .function_abi(count, &params, result, is_unsafe, c_abi)
            }
            _ => ty,
        }
    }

    /// Signature `sig` of closure `id` with each region of an inferred
    /// position fresh: an input without an annotation, and without an
    /// expectation an unannotated result, with one a result it does not state
    /// (`R` of `F: FnMut(T) -> R` in `.map(|_| "Today")`, no `&'static str`
    /// where the use wants a shorter one, though an earlier argument decided
    /// it: `o.map_or("a", |i| &names[i])`). An expected input meets the
    /// bound's at the use ([`Walk::callable_uses`]), which alone knows whether
    /// its lifetime is `'static` (`F: Fn(&'static str)`) or only the first of
    /// several (`v.iter().any(|w| ..)` of `vec!["a", name]`). Type checking
    /// resolves them to what they met (an item lifetime among them), where rustc's borrow
    /// check renumbers the closure's inferred signature: the body's
    /// requirements relate them (`move||x` returned as `&'static T` needs
    /// `x`'s region through the body, blamed at the closure; `(|&s|s)(x)`
    /// relates `x`'s regions at the argument,
    /// `inherited-input-regions/borrowed-to-static`).
    fn inferred_positions(&mut self, id: u32, sig: RTy) -> RTy {
        let typed = self.rx.typed;
        let rec = &typed.closures.recs[id as usize];
        // An async or `gen` block's value is inferred, an `async fn`'s
        // is written.
        let (nodes, ret) = match self.ast.node(NodeId::from_index(rec.node)).kind {
            crate::syntax::Kind::Closure { params, ret, .. } => (self.ast.list(params), ret),
            _ if rec.of_fn => return sig,
            _ => (&[][..], None),
        };
        let TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.rx.rt.kind(sig)
        else {
            return sig;
        };
        let annotations: Vec<Option<NodeId>> = nodes
            .iter()
            .map(|&raw| match self.ast.node(NodeId::from_index(raw)).kind {
                crate::syntax::Kind::Parameter { ty, .. } => ty,
                _ => None,
            })
            .collect();
        let mut items: Vec<RTy> = self.rx.rt.list(params).to_vec();
        if !rec.unexpected {
            for (at, item) in items.iter_mut().enumerate() {
                if annotations.get(at).copied().flatten().is_none() {
                    *item = self.fresh_universals(*item);
                }
            }
            let result = match rec.inferred_result {
                true => self.fresh_universals(result),
                false => result,
            };
            return (self.rx.rt.t).function_abi(
                u32::from(binders),
                &items,
                result,
                is_unsafe,
                c_abi,
            );
        }
        for (at, item) in items.iter_mut().enumerate() {
            *item = match annotations.get(at).copied().flatten() {
                None => self.fresh_universals(*item),
                Some(ty_node) => self.fresh_holes(ty_node, *item, 0),
            };
        }
        let result = match ret {
            None => self.fresh_universals(result),
            Some(ty_node) => self.fresh_holes(ty_node, result, 0),
        };
        self.rx
            .rt
            .t
            .function_abi(u32::from(binders), &items, result, is_unsafe, c_abi)
    }

    /// Signature `sig` of closure `id` as its calls and callable bounds
    /// meet it, with rustc's late-bound regions bound in its binder where
    /// type checking states them free: an annotated closure's
    /// expectation's own regions, by the expectation's positions and
    /// indices (`infer(|x: &u8| x)` for `F: for<'a> Fn(&'a u8) -> &'a u8`
    /// is `for<'a> fn(&'a u8) -> &'a u8`,
    /// `generic-context/explicit-identity`); without an expectation, its
    /// inputs' elided annotation lifetimes (rustc's anonymous late-bound
    /// regions). Only inferred regions rebind.
    fn late_bound(&mut self, id: u32, sig: RTy) -> RTy {
        let typed = self.rx.typed;
        let rec = &typed.closures.recs[id as usize];
        let TyKind::Function {
            binders: stated,
            is_unsafe,
            c_abi,
            params,
            result,
        } = self.rx.rt.kind(sig)
        else {
            return sig;
        };
        let stated = u32::from(stated);
        if stated > 0 && rec.expected == crate::names::NONE {
            return sig;
        }
        let mut marked: Vec<(Rg, u32)> = Vec::new();
        let mut count = 0u32;
        let free = |w: &Self, r: Region| {
            rty::rg(r)
                .filter(|&rg| rg != crate::regions::graph::STATIC && w.inferred.contains_key(&rg))
        };
        if rec.expected != crate::names::NONE {
            let expected = self.rx.rt.import_same(&typed.types, rec.expected);
            let TyKind::Function {
                binders,
                params: p2,
                result: r2,
                ..
            } = self.rx.rt.kind(expected)
            else {
                return sig;
            };
            // A written part may state the expectation's lifetimes already
            // (`|n| -> Result<_, ()>`'s `_`): the other parts join them, as
            // those of a signature that keeps the expectation's binder do.
            let binders = u32::from(binders);
            if stated > 0 && binders > 0 && !rec.bound_sig {
                return sig;
            }
            count = binders.max(stated);
            let roots = |rt: &crate::regions::rty::RTypes, params, result| -> Vec<(Region, u32)> {
                let mut out = Vec::new();
                for &ty in rt.list(params).iter().chain([&result]) {
                    rt.visit(ty, 0, &mut |r, depth| out.push((r, depth)));
                }
                out
            };
            let (xs, ys) = (
                roots(&self.rx.rt, params, result),
                roots(&self.rx.rt, p2, r2),
            );
            if xs.len() != ys.len() || xs.iter().zip(&ys).any(|(x, y)| x.1 != y.1) {
                return sig;
            }
            for (&(x, _), &(y, depth)) in xs.iter().zip(&ys) {
                let (Some((d, index)), Some(rg)) = (y.as_bound(), free(self, x)) else {
                    continue;
                };
                let late = match d {
                    d if d == depth && index < binders => index,
                    d if d >= QDEPTH => binders + index,
                    _ => continue,
                };
                if !marked.iter().any(|&(m, _)| m == rg) {
                    marked.push((rg, late));
                    count = count.max(late + 1);
                }
            }
        } else if rec.unexpected && typed.types.closures[id as usize].generated.is_none() {
            let crate::syntax::Kind::Closure { params: nodes, .. } =
                self.ast.node(NodeId::from_index(rec.node)).kind
            else {
                return sig;
            };
            let inputs: Vec<RTy> = self.rx.rt.list(params).to_vec();
            let mut elided = Vec::new();
            for (at, &raw) in self.ast.list(nodes).iter().enumerate() {
                if let crate::syntax::Kind::Parameter {
                    ty: Some(ty_node), ..
                } = self.ast.node(NodeId::from_index(raw)).kind
                    && let Some(&input) = inputs.get(at)
                {
                    self.elided_regions(ty_node, input, &mut elided, 0);
                }
            }
            for (rg, _, same) in elided {
                if free(self, rty::region(rg)).is_none() || marked.iter().any(|&(m, _)| m == rg) {
                    continue;
                }
                match marked.iter().find(|&&(m, _)| m == same) {
                    Some(&(_, index)) => marked.push((rg, index)),
                    None => {
                        marked.push((rg, count));
                        count += 1;
                    }
                }
            }
        }
        if marked.is_empty() {
            return sig;
        }
        let mut f = |r: Region, depth: u32| match rty::rg(r)
            .and_then(|rg| marked.iter().find(|&&(m, _)| m == rg))
        {
            Some(&(_, index)) => Region::bound(depth, index),
            None => r,
        };
        let items: Vec<RTy> = self.rx.rt.list(params).to_vec();
        let items: Vec<RTy> = items
            .into_iter()
            .map(|p| self.rx.rt.fold(rty::Src::Own, p, 0, &mut f))
            .collect();
        let result = self.rx.rt.fold(rty::Src::Own, result, 0, &mut f);
        self.rx
            .rt
            .t
            .function_abi(count, &items, result, is_unsafe, c_abi)
    }

    /// Result type `ty` as the closure body's returns meet it: each region
    /// but `'static` an inferred variable equal to it. rustc checks the body
    /// against an unresolved return variable, so a returned reference moves
    /// unless type checking reborrowed it, even where type checking resolved
    /// the result to an item lifetime
    /// (`inherited-input-regions/nested-return`).
    fn inferred_view(&mut self, ty: RTy, node: NodeId) -> RTy {
        let mut pairs: Vec<(Rg, Rg)> = Vec::new();
        let g = &mut self.rx.g;
        let inferred = &mut self.inferred;
        let view = self
            .rx
            .rt
            .fold(rty::Src::Own, ty, 0, &mut |r, _| match rty::rg(r) {
                Some(rg) if rg != crate::regions::graph::STATIC && !inferred.contains_key(&rg) => {
                    let v = g.var();
                    inferred.insert(v, ());
                    pairs.push((v, rg));
                    rty::region(v)
                }
                _ => r,
            });
        for (v, rg) in pairs {
            self.require(v, rg, node);
            self.require(rg, v, node);
        }
        view
    }

    /// Type checking type `ty` with each free region but `'static`
    /// fresh.
    pub(super) fn fresh_type(&mut self, ty: ty::TyId) -> RTy {
        let typed = self.rx.typed;
        let g = &mut self.rx.g;
        self.rx.rt.fold(
            rty::Src::Typer(&typed.types),
            ty,
            0,
            &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d >= depth => rty::region(g.var()),
                Some(_) => r,
                None if r == Region::STATIC => r,
                None => rty::region(g.var()),
            },
        )
    }
}

/// The part of `ty` at child positions `path`.
fn part_at(types: &ty::Types, ty: ty::TyId, path: &[u32]) -> Option<ty::TyId> {
    path.iter().try_fold(ty, |ty, &step| match types.kind(ty) {
        TyKind::Adt { targs, .. } | TyKind::Tuple(targs) => {
            types.list(targs).get(step as usize).copied()
        }
        TyKind::Slice(part)
        | TyKind::Array { elem: part, .. }
        | TyKind::ArrayN { elem: part, .. }
        | TyKind::Pointer { pointee: part, .. }
        | TyKind::Reference { referent: part, .. } => Some(part),
        _ => None,
    })
}
