//! Closure bodies and values.
//!
//! A closure's body is a body of its own after its enclosing one's:
//! local 0 is its environment receiver (`&Env` for `Fn`, `&mut Env` for
//! `FnMut`, the environment itself for `FnOnce`), then its inputs. Its
//! entry evaluates each capture's place once, in capture order (the
//! reference's prologue): the environment's referent, each field, and a
//! by-reference capture's referent. A use of an upvar starts a pending
//! place at its root binding whose projections accumulate until they
//! spell a captured path; it then continues from that capture's place.
//!
//! A closure expression evaluates its captures' operands in environment
//! order (a by-value capture reads its place, a by-reference one borrows
//! it) and aggregates them into the closure's value.

use super::build::Builder;
use super::{BodyKind, Place, ProjKind, Role, Rvalue};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId};
use crate::types::Fact;
use crate::types::closure::{CaptureMode, Step};
use crate::types::ty::{TyId, TyKind};

/// The tag of a pending upvar place's index ([`Place::Projection`]).
pub(super) const PENDING: u32 = 1 << 31;

/// The upvars of the closure body being built: the captured paths as a
/// trie whose nodes are the pending places (a root binding's node keyed
/// by `(NONE, def)`, a step's by `(parent, step key)`), so a use's step
/// is one lookup however many captures the closure has.
#[derive(Default)]
pub(super) struct Upvars {
    edges: FxMap<(u32, u64), u32>,
    /// Each node's capture place, evaluated at the body's entry, if a
    /// capture's path ends there.
    places: Vec<Option<Place>>,
}

impl Upvars {
    fn node(&mut self, parent: u32, key: u64) -> u32 {
        let places = &mut self.places;
        *self.edges.entry((parent, key)).or_insert_with(|| {
            places.push(None);
            places.len() as u32 - 1
        })
    }

    /// Node `at` as a place: its capture's, else pending.
    fn settle(&self, at: u32) -> Place {
        self.places[at as usize].unwrap_or(Place::Projection(PENDING | at))
    }

    fn captures_root(&self, def: u32) -> bool {
        self.edges.contains_key(&(NONE, u64::from(def)))
    }
}

impl Builder<'_> {
    /// Builds closure `id`'s body. An async closure's written body is the
    /// body of two futures: its lints are the first's.
    pub(super) fn maker_closure(&mut self, id: u32) {
        let lints = (self.lints.scopes.len(), self.lints.discards.len());
        self.closure_body(id);
        if self.typed.owns_closure(id) {
            self.lints.scopes.truncate(lints.0);
            self.lints.discards.truncate(lints.1);
        }
    }

    /// Builds closure `id`'s body.
    pub(super) fn closure_body(&mut self, id: u32) {
        let typed = self.typed;
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        if shape.generated.is_some() {
            return self.generated_body(id);
        }
        if let Some(futures) = shape.futures {
            return self.future_call(id, futures.called);
        }
        let TyKind::Function { params, result, .. } = typed.types.kind(shape.call) else {
            return;
        };
        let file = rec.file;
        let root = NodeId::from_index(rec.body);
        let signature = BodyKind::Function {
            signature: shape.call,
        };
        self.begin(file, root, signature, rec.def, result);
        if let Some(last) = self.out.bodies.last_mut() {
            last.closure = id;
        }
        let ast = self.ast;
        let inputs: Vec<_> = typed.types.list(params).to_vec();
        let receiver = inputs[0];
        let env = self.new_local(receiver, Role::Parameter(0), NONE, false, root);
        let Kind::Closure { params: nodes, .. } = ast.node(NodeId::from_index(rec.node)).kind
        else {
            unreachable!("a closure");
        };
        let mut rooted = Vec::new();
        for (index, &raw) in ast.list(nodes).iter().enumerate() {
            let param = NodeId::from_index(raw);
            let Kind::Parameter { pat, .. } = ast.node(param).kind else {
                unreachable!("closure parameters");
            };
            let ty = inputs[index + 1];
            let role = Role::Parameter(index as u32 + 1);
            match typed.patterns.root(file, pat.index()) {
                Some(r) if self.drops => {
                    let local = self.new_local(ty, role, NONE, false, pat);
                    self.bind_root(r, Place::Local(local), pat);
                }
                Some(r) => {
                    let local = self.new_local(ty, role, NONE, false, pat);
                    rooted.push((r, local, pat));
                }
                None => {
                    self.bind(pat, ty, role);
                }
            }
        }
        for (r, local, pat) in rooted {
            self.bind_root(r, Place::Local(local), pat);
        }
        self.upvars = Some(self.capture_places(id, Place::Local(env), root));
        self.fn_body = Some(root);
        self.run(root);
        self.upvars = None;
    }

    /// The async callable member call `node` is of and its signature
    /// ([`Fact::AsyncCall`]).
    pub(super) fn async_member(&self, node: NodeId) -> Option<(TyId, TyId)> {
        self.facts(node).iter().find_map(|&(_, fact)| match fact {
            Fact::AsyncCall { callee, signature } => Some((callee, signature)),
            _ => None,
        })
    }

    /// The call of async callable member `member` on callee value
    /// `receiver` and the tuple of `inputs`.
    pub(super) fn async_call(
        &mut self,
        (member, signature): (TyId, TyId),
        receiver: u32,
        inputs: &[u32],
        node: NodeId,
    ) -> u32 {
        let types = &self.typed.types;
        let (TyKind::FnItem { def, .. }, TyKind::Function { params, .. }) =
            (types.kind(member), types.kind(signature))
        else {
            unreachable!("type checking selected the member");
        };
        let tuple = types.list(params)[1];
        let tuple = self.made(tuple, NONE, inputs, node);
        let callee = self.value(member, Rvalue::Function(def), node);
        let result = self.ty(node);
        self.call_values(result, signature, callee, &[receiver, tuple], node)
    }

    /// Closure `id`'s prologue: the place of each of its captures, in the
    /// fields of the environment `held` holds, by value or by reference.
    pub(super) fn capture_places(&mut self, id: u32, held: Place, root: NodeId) -> Box<Upvars> {
        let typed = self.typed;
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        let mut upvars = Upvars::default();
        if rec.captures.is_empty() {
            return Box::new(upvars);
        }
        let fields = typed.types.list(shape.fields);
        let receiver = self.place_ty(held);
        let base = match typed.types.kind(receiver) {
            TyKind::Reference { .. } => Place::Projection(self.project(receiver, held, root)),
            _ => held,
        };
        for (i, c) in rec.captures.iter().enumerate() {
            let field_ty = fields[i];
            let f = self.push_projection(field_ty, base, ProjKind::Field(i as u32), root);
            let place = match c.mode {
                CaptureMode::ByValue => Place::Projection(f),
                _ => Place::Projection(self.project(field_ty, Place::Projection(f), root)),
            };
            let mut at = upvars.node(NONE, u64::from(c.root));
            for &step in c.path.iter() {
                at = upvars.node(at, step.key());
            }
            upvars.places[at as usize] = Some(place);
        }
        Box::new(upvars)
    }

    /// The borrow (1 shared, 2 mutable) with which method call `node` of
    /// a closure body reborrows its by-value reference receiver place
    /// after its dereferences: rustc's `pick_by_value_method` inserts
    /// `&*` or `&mut *`, so the closure captures the referent
    /// (`adjusted-places/method-deep`).
    pub(super) fn closure_receiver_reborrow(&self, node: NodeId, receiver: NodeId) -> Option<u8> {
        if self.upvars.is_none()
            || !self.is_direct_place(receiver)
            || self.extra_adjust(receiver).is_some()
        {
            return None;
        }
        let (_, derefs, borrow, _) = self.method_fact(node);
        if borrow != 0 {
            return None;
        }
        let types = &self.typed.types;
        let mut ty = self.ty(receiver);
        for _ in 0..derefs {
            let TyKind::Reference { referent, .. } = types.kind(ty) else {
                return None;
            };
            ty = referent;
        }
        match types.kind(ty) {
            TyKind::Reference { mutable, .. } => Some(if mutable { 2 } else { 1 }),
            _ => None,
        }
    }

    /// Whether place expression `node` of a closure body is rooted in an
    /// enclosing binding the closure does not capture (a wildcard's
    /// place, which the closure only fake-reads where it is formed).
    pub(super) fn uncaptured_place(&self, mut node: NodeId) -> bool {
        let Some(upvars) = self.upvars.as_ref() else {
            return false;
        };
        loop {
            match self.ast.node(node).kind {
                crate::syntax::Kind::Group(inner)
                | crate::syntax::Kind::Field { value: inner, .. } => node = inner,
                crate::syntax::Kind::Unary {
                    op: crate::syntax::UnOp::Deref,
                    operand,
                } => node = operand,
                crate::syntax::Kind::Name | crate::syntax::Kind::Path { .. } => break,
                _ => return false,
            }
        }
        let Some(def) = self.typed.value_ref(self.file, node) else {
            return false;
        };
        self.local_of(def) == NONE && !upvars.captures_root(def)
    }

    /// Whether `base` is, in a closure body, a place under an enclosing
    /// binding the closure does not capture (no local): a wildcard-only
    /// pattern's scrutinee, which the closure only fake-reads where it
    /// is formed (`match x.0 { _ => {} }`). Its projections are formed
    /// nowhere.
    pub(super) fn uncaptured_root(&self, base: Place) -> bool {
        self.upvars.is_some() && matches!(base, Place::Local(NONE) | Place::Projection(NONE))
    }

    /// The place of upvar `def`'s root, if `def` is one of the closure
    /// body's upvars: a pending place, or its capture's.
    pub(super) fn upvar_root(&mut self, def: u32) -> Option<Place> {
        let upvars = self.upvars.as_ref()?;
        let &at = upvars.edges.get(&(NONE, u64::from(def)))?;
        Some(upvars.settle(at))
    }

    /// Whether `place` is an upvar's whose path no capture spells yet.
    pub(super) fn is_pending(&self, place: Place) -> bool {
        matches!(place, Place::Projection(p) if p != NONE && p & PENDING != 0)
    }

    /// Extends pending place `base` by `step`, if it is one.
    pub(super) fn pending_step(&mut self, base: Place, step: Step) -> Option<Place> {
        let Place::Projection(p) = base else {
            return None;
        };
        if !self.is_pending(base) {
            return None;
        }
        let upvars = self
            .upvars
            .as_mut()
            .expect("a pending upvar place in a closure body");
        let next = upvars.node(p & !PENDING, step.key());
        Some(upvars.settle(next))
    }

    /// Closure expression `node`'s value: its captures' operands
    /// aggregated.
    pub(super) fn closure_value(&mut self, node: NodeId) {
        let typed = self.typed;
        let key = node_key(self.file, node.index());
        let Some(&id) = typed.closures.of_node.get(&key) else {
            unreachable!("type checking reached the closure");
        };
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        let fields = typed.types.list(shape.fields);
        // The places the closure only inspects are read where it is
        // formed (`captures/wildcard-moved`).
        for c in &rec.fake_reads {
            if !self.reachable_place(c) {
                continue;
            }
            let place = self.capture_place(c, node);
            self.emit(super::StmtKind::FakeRead(place), node);
        }
        let mut values = Vec::with_capacity(rec.captures.len());
        for (i, c) in rec.captures.iter().enumerate() {
            let place = self.capture_place(c, node);
            let rvalue = match c.mode {
                CaptureMode::ByValue => Rvalue::Read(place),
                _ => Rvalue::Borrow(place),
            };
            values.push(self.value(fields[i], rvalue, node));
        }
        let mut v = self.aggregate_value(node, NONE, &values);
        // What type checking recorded at an async or `gen` block is its
        // own value's adjustment.
        v = match rec.body == rec.node {
            true => self.adjust_regions(node, v),
            false => self.adjust(node, v),
        };
        self.push_result(v);
    }

    /// Whether captured (or fake-read) place `c` exists in this body: a
    /// local's, or in a closure body one of its captures' places or a
    /// place under one. An enclosing closure fake-reads a nested one's
    /// places itself; one it does not capture is not in its body
    /// (`nested-captures/wildcard-disjoint`).
    fn reachable_place(&self, c: &crate::types::closure::Capture) -> bool {
        let Some(upvars) = self.upvars.as_ref() else {
            return true;
        };
        if self.local_of(c.root) != NONE {
            return true;
        }
        let Some(&root) = upvars.edges.get(&(NONE, u64::from(c.root))) else {
            return false;
        };
        let mut at = root;
        for &step in c.path.iter() {
            if upvars.places[at as usize].is_some() {
                return true;
            }
            match upvars.edges.get(&(at, step.key())) {
                Some(&next) => at = next,
                None => return false,
            }
        }
        upvars.places[at as usize].is_some()
    }

    /// The place of captured (or fake-read) place `c` where closure
    /// `node` is formed.
    fn capture_place(&mut self, c: &crate::types::closure::Capture, node: NodeId) -> Place {
        let mut place = self.local_place(c.root, node);
        let mut ty = c.root_ty;
        for (k, &step) in c.path.iter().enumerate() {
            let p = match step {
                Step::Deref => self.project(ty, place, node),
                Step::Field(f) => self.push_projection(c.tys[k], place, ProjKind::Field(f), node),
                Step::Index => unreachable!("a capture stops before an index"),
            };
            if p != NONE {
                place = Place::Projection(p);
            }
            ty = c.tys[k];
        }
        place
    }
}
