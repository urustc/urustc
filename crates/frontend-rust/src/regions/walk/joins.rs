//! Joins in the body walk: labeled blocks, loops and their breaks, `if`
//! chains and `match` arms. Toward a reference target the branches' leaf
//! coercions are held and performed in branch order once the join's own
//! regions exist; without a target the branch types join in a fresh copy
//! of the hint or of the first branch's type.

use super::copies::Site;
use super::{Completed, Frame, NEVER, Place, UNIT, Val, Waiting, Walk};
use crate::names::{FxMap, NONE};
use crate::regions::dynobj::Unsized;
use crate::regions::graph;
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::{Kind, ListId, NodeId};
use crate::types::Fact;
use crate::types::ty::TyKind;

/// What tells a join that its first branch's type can be its own.
#[derive(Clone, Copy)]
struct Own<'c> {
    /// The type the join is coerced to as a whole.
    expected: Option<RTy>,
    /// The first variable the branches made.
    first: u32,
    /// An `if` chain's `if`s, each a join of its own that its first branch
    /// begins.
    chain: &'c [NodeId],
}

impl Walk<'_, '_> {
    pub(super) fn labeled_block(
        &mut self,
        node: NodeId,
        stmts: ListId,
        tail: Option<NodeId>,
        target: Option<RTy>,
        (ext, hint): (bool, Option<RTy>),
    ) -> Val {
        self.frames.push(Frame {
            node: node.index(),
            target,
            values: Vec::new(),
            broke: false,
            done: Completed::default(),
            leaves: None,
        });
        let v = self.block(node, stmts, tail, target, (ext, hint));
        let mut frame = self.frames.pop().expect("the block frame");
        let completes = self.reachable && v.ty != NEVER;
        let constant = self.constant_use(v.place);
        frame.done.add(constant, completes);
        if frame.broke {
            self.reachable = true;
        }
        // Without a target the breaks and a completing tail join like
        // branches (rustc's destination takes fresh regions each one
        // reaches).
        let ty = match target {
            None if !frame.values.is_empty() => {
                if completes {
                    frame.values.push((node, v.ty));
                }
                self.join(&frame.values, hint, (&[], false))
            }
            _ if v.ty == NEVER => target.unwrap_or(NEVER),
            _ => v.ty,
        };
        // BodyIR's merge local belongs to the block node, not the label.
        if let Some(n) = self.note(node)
            && n.value == NONE
        {
            n.value = ty;
        }
        Val {
            ty,
            place: frame.done.place(),
        }
    }

    pub(super) fn loop_expr(
        &mut self,
        node: NodeId,
        body: NodeId,
        target: Option<RTy>,
        hint: Option<RTy>,
    ) -> Val {
        // Outside the retained facts a loop's breaks meet its target
        // directly.
        let joins = target.filter(|&t| self.is_reference(t) && self.rx.rec.is_some());
        self.promotes_calls = false;
        self.frames.push(Frame {
            node: node.index(),
            target,
            values: Vec::new(),
            broke: false,
            done: Completed::default(),
            leaves: joins.map(|_| Box::default()),
        });
        // A break's value never waits for a join around the loop.
        let outer = self.waiting.take();
        self.expr(body, None);
        self.waiting = outer;
        let frame = self.frames.pop().expect("the loop frame");
        self.reachable = frame.broke;
        if let (Some(t), Some(leaves)) = (joins, frame.leaves)
            && frame.broke
        {
            self.loop_join(node, t, *leaves);
        }
        let ty = match target {
            _ if !frame.broke => NEVER,
            Some(target) => target,
            None if frame.values.is_empty() => UNIT,
            None => self.join(&frame.values, hint, (&[], false)),
        };
        Val {
            ty,
            place: frame.done.place(),
        }
    }

    pub(super) fn break_expr(&mut self, node: NodeId, value: Option<NodeId>) {
        let target = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Control(target) => Some(target),
            _ => None,
        });
        let Some(at) = target.and_then(|t| self.frames.iter().rposition(|f| f.node == t)) else {
            if let Some(value) = value {
                self.expr(value, None);
            }
            return;
        };
        let reachable = self.reachable;
        // A valueless break gives the unit constant.
        let mut place = Place::Const;
        if let Some(value) = value {
            match self.frames[at].target {
                Some(t) if self.frames[at].leaves.is_some() => {
                    // The value's leaf coercions wait for the loop's join.
                    let saved = self.waiting.replace((t, Vec::new()));
                    self.leaf = None;
                    let v = self.eval(value, Some(t));
                    let leaf = self.leaf.take();
                    let held = std::mem::replace(&mut self.waiting, saved).map(|w| w.1);
                    let ty = leaf.map_or(v.ty, |leaf| leaf.ty);
                    if v.ty == NEVER {
                        self.reachable = false;
                    }
                    place = v.place;
                    if let Some(leaves) = &mut self.frames[at].leaves {
                        let ty = if v.ty == NEVER { NEVER } else { ty };
                        leaves.push((value, ty, held.unwrap_or_default()));
                    }
                }
                Some(t) => {
                    let v = self.eval(value, Some(t));
                    if v.ty == NEVER {
                        self.reachable = false;
                    }
                    place = v.place;
                }
                None => {
                    let v = self.eval(value, None);
                    if v.ty == NEVER {
                        self.reachable = false;
                    }
                    place = v.place;
                    if v.ty != NEVER {
                        self.frames[at].values.push((value, v.ty));
                    }
                }
            }
        }
        if reachable {
            self.frames[at].broke = true;
        }
        let completes = self.reachable;
        let constant = self.constant_use(place);
        self.frames[at].done.add(constant, completes);
    }

    pub(super) fn if_chain(
        &mut self,
        node: NodeId,
        target: Option<RTy>,
        ext: bool,
        (hint, expected): (Option<RTy>, Option<RTy>),
    ) -> Val {
        let saved = self.wait_for(target);
        let first = self.rx.g.vars;
        let mut chain = Vec::new();
        let site = self.site;
        // Where each `if`'s first held leaf is: an `else if` is a join of
        // its own, whose branches coerce before the outer one's.
        let mut starts = Vec::new();
        let mut branches: Vec<(NodeId, RTy)> = Vec::new();
        let mut reach_any = false;
        let mut current = node;
        let mut has_else = true;
        let mut leaves = Vec::new();
        let mut places = Vec::new();
        let mut done = Completed::default();
        while let Kind::If { cond, then, els } = self.ast.node(current).kind {
            chain.push(current);
            self.expr(cond, None);
            self.promotes_calls = false;
            if let Some((_, held)) = &self.waiting {
                starts.push(held.len());
            }
            let reach = self.reachable;
            let own = self.join_site(current, self.join_site(node, site));
            self.site = own.branch((node, current), then);
            let v = self.branch(then, target, (ext, hint));
            reach_any |= self.reachable;
            done.add(self.constant_use(v.place), self.reachable);
            branches.push((then, v.ty));
            places.push(v.place);
            leaves.push((then, v.ty, self.leaf.take()));
            self.reachable = reach;
            match els {
                Some(els) if matches!(self.ast.node(els).kind, Kind::If { .. }) => current = els,
                Some(els) => {
                    self.site = own.branch((node, current), els);
                    let v = self.branch(els, target, (ext, hint));
                    reach_any |= self.reachable;
                    done.add(self.constant_use(v.place), self.reachable);
                    branches.push((els, v.ty));
                    places.push(v.place);
                    leaves.push((els, v.ty, self.leaf.take()));
                    break;
                }
                None => {
                    has_else = false;
                    break;
                }
            }
        }
        if !has_else {
            self.reachable = true;
            self.release(saved);
            return Val {
                ty: target.unwrap_or(UNIT),
                place: Place::Local,
            };
        }
        self.reachable = reach_any;
        let own = Own {
            expected,
            first,
            chain: &chain,
        };
        let places = (&places[..], false);
        let v = self.joined(&branches, &leaves, target, (done, hint, places), own);
        if starts.len() > 1
            && let Some((_, held)) = &mut self.waiting
        {
            let mut leaves = Vec::with_capacity(held.len());
            for &start in starts.iter().rev() {
                leaves.extend(held.drain(start..));
            }
            *held = leaves;
        }
        self.release(saved);
        v
    }

    fn wait_for(&mut self, target: Option<RTy>) -> Option<Waiting> {
        let next = target
            .filter(|&t| self.is_reference(t))
            .map(|t| (t, Vec::new()));
        std::mem::replace(&mut self.waiting, next)
    }

    fn release(&mut self, saved: Option<Waiting>) {
        if let Some((target, waiting)) = std::mem::replace(&mut self.waiting, saved) {
            self.coerce_held(target, waiting);
        }
    }

    /// Performs held leaf coercions toward `target` in order.
    pub(super) fn coerce_held(&mut self, target: RTy, held: Vec<(Site, Val, bool)>) {
        let (reach, outer) = (self.reachable, self.site);
        for (site, v, reachable) in held {
            (self.reachable, self.site) = (reachable, site);
            self.coerced(site.node(), v, Some(target));
        }
        (self.reachable, self.site) = (reach, outer);
    }

    fn branch(
        &mut self,
        node: NodeId,
        target: Option<RTy>,
        (ext, hint): (bool, Option<RTy>),
    ) -> Val {
        self.leaf = None;
        self.extending = ext;
        self.hint = hint.filter(|_| target.is_none());
        let v = self.eval(node, target);
        if v.ty == NEVER {
            self.reachable = false;
        }
        v
    }

    fn joined(
        &mut self,
        branches: &[(NodeId, RTy)],
        leaves: &[(NodeId, RTy, Option<Val>)],
        target: Option<RTy>,
        (done, hint, (places, arms)): (Completed, Option<RTy>, (&[Place], bool)),
        own: Own<'_>,
    ) -> Val {
        let place = done.place();
        let ty = match target {
            Some(t) => {
                // Outside the regions view an `if` merges its branches in
                // a value of its own (a `match` has, [`Walk::own_join`]).
                if !arms && self.rx.rec.is_some() && self.is_reference(t) {
                    self.leaf_join(leaves);
                }
                t
            }
            None if hint.is_none() && self.joins_in_first(branches, own) => {
                self.join_in_first(branches, own, !arms)
            }
            None => self.join(branches, hint, (places, arms)),
        };
        Val { ty, place }
    }

    /// Whether the branches join in the first one's type: an aggregate's
    /// that the join is expected to have, or whose regions the branch made
    /// itself (no other value holds them, so what the later branches give
    /// them stays with the join).
    fn joins_in_first(&self, branches: &[(NodeId, RTy)], own: Own<'_>) -> bool {
        let Some(&(_, first)) = branches.iter().find(|b| b.1 != NEVER) else {
            return false;
        };
        matches!(self.rx.rt.kind(first), TyKind::Adt { .. })
            && (own.expected == Some(first) || self.made_since(first, own.first))
    }

    /// Whether each region of `ty` is a variable numbered from `first`.
    fn made_since(&self, ty: RTy, first: u32) -> bool {
        let mut made = true;
        self.rx.rt.visit(ty, 0, &mut |r, _| {
            made &= rty::rg(r).is_none_or(|rg| graph::variable_index(rg) >= Some(first));
        });
        made
    }

    /// The first branch's type, which each later one's flows into, an
    /// `else if` chain's (a join of its own) through the one before it.
    fn join_in_first(&mut self, branches: &[(NodeId, RTy)], own: Own<'_>, nested: bool) -> RTy {
        let live = branches.iter().enumerate().rev();
        let mut live = live.filter(|b| b.1.1 != NEVER).peekable();
        let mut first = NEVER;
        if let Some(b) = branches.iter().find(|b| b.1 != NEVER) {
            first = b.1;
        }
        while let Some((at, &(node, ty))) = live.next() {
            let Some(&(_, &(_, before))) = live.peek() else {
                break;
            };
            let into = match nested && self.made_since(before, own.first) {
                true => before,
                false => first,
            };
            if ty != into {
                let whole = match own.chain.get(at) {
                    Some(&nested) => nested,
                    None => self.tail_leaf(self.peeled(node)),
                };
                self.note_coerced(whole, into);
                if let Some(n) = self.note(whole) {
                    n.set_relate();
                }
                self.relate_joined(node, ty, into, nested);
            }
        }
        first
    }

    fn leaf_join(&mut self, leaves: &[(NodeId, RTy, Option<Val>)]) {
        let live: Vec<(NodeId, RTy)> = leaves
            .iter()
            .filter(|l| l.1 != NEVER)
            .filter_map(|&(node, _, leaf)| Some((node, leaf?.ty)))
            .collect();
        if live.len() < 2 || live.len() != leaves.iter().filter(|l| l.1 != NEVER).count() {
            return;
        }
        let joined = self.fresh_join(&live, None, None);
        let TyKind::Reference { region: y, .. } = self.rx.rt.kind(joined) else {
            return;
        };
        for &(node, ty) in &live {
            if let TyKind::Reference { region: x, .. } = self.rx.rt.kind(ty) {
                let r = self.var();
                if let (Some(x), Some(y)) = (rty::rg(x), rty::rg(y)) {
                    self.require(r, y, node);
                    self.require(x, y, node);
                }
            }
        }
    }

    /// A loop's breaks toward reference `t` merge in a value of its own,
    /// each meeting the join before its held coercion.
    fn loop_join(&mut self, node: NodeId, t: RTy, leaves: super::LoopLeaves) {
        let merge = self.fresh_reference(t);
        self.rx.relate(merge, t, Variance::Co, node.index());
        let joined = self.own_join(node, t);
        for (at, ty, held) in leaves {
            if ty != NEVER {
                self.meets_join(at, ty, joined);
            }
            self.coerce_held(t, held);
        }
    }

    /// The type of the value a `match` or a loop merges toward reference
    /// `t`, in a region of its own, made before what its leaves meet it
    /// with ([`Walk::meets_join`]).
    fn own_join(&mut self, node: NodeId, t: RTy) -> RTy {
        let joined = self.fresh_reference(t);
        self.rx.relate(t, joined, Variance::Co, node.index());
        joined
    }

    /// Reference type `t` with a fresh region.
    pub(super) fn fresh_reference(&mut self, t: RTy) -> RTy {
        let TyKind::Reference {
            mutable, referent, ..
        } = self.rx.rt.kind(t)
        else {
            return t;
        };
        let region = rty::region(self.var());
        self.rx.rt.t.intern(TyKind::Reference {
            mutable,
            region,
            referent,
        })
    }

    /// The leaf at `node`, of type `ty`, flows into `joined`, and so does
    /// the reborrow the join makes of it.
    fn meets_join(&mut self, node: NodeId, ty: RTy, joined: RTy) {
        let kinds = (self.rx.rt.kind(ty), self.rx.rt.kind(joined));
        let (TyKind::Reference { region: x, .. }, TyKind::Reference { region: y, .. }) = kinds
        else {
            return;
        };
        let (Some(x), Some(y)) = (rty::rg(x), rty::rg(y)) else {
            return;
        };
        // One of another shape coerces: only the borrow meets the join. An
        // object's lifetime may shorten on the way, also behind `&mut`.
        let source = node.index();
        match self.rx.differs_beyond_regions(ty, joined) {
            true => self.require(x, y, node),
            false => (self.rx).relate_coerced(ty, joined, source, Unsized::at(source)),
        }
        let r = self.var();
        self.require(r, y, node);
    }

    fn join(
        &mut self,
        branches: &[(NodeId, RTy)],
        hint: Option<RTy>,
        places: (&[Place], bool),
    ) -> RTy {
        let live: Vec<(NodeId, RTy)> = branches.iter().copied().filter(|b| b.1 != NEVER).collect();
        let Some(&(_, first)) = live.first() else {
            return NEVER;
        };
        // Branches of one type have it, but a function item's own.
        let item = matches!(self.rx.rt.kind(first), TyKind::FnItem { .. });
        match !item && live.iter().all(|b| b.1 == first) {
            true => first,
            false => self.fresh_join(branches, hint, Some(places)),
        }
    }

    /// The type of its own the live ones of `branches` join in. Given
    /// their places, one type checking coerced to another shape (`if c {
    /// slice } else { &vec }`, `Box::new(1)` beside a `Box<dyn Debug>`)
    /// coerces to it here, as every reference arm of a `match` does.
    fn fresh_join(
        &mut self,
        branches: &[(NodeId, RTy)],
        hint: Option<RTy>,
        places: Option<(&[Place], bool)>,
    ) -> RTy {
        let live: Vec<(NodeId, RTy)> = branches.iter().copied().filter(|b| b.1 != NEVER).collect();
        let Some(&(at, first)) = live.first() else {
            return NEVER;
        };
        let coerces = places.is_some();
        let (places, arms) = places.unwrap_or_default();
        let merged = match hint {
            None if coerces => self.element_reborrow(self.tail_leaf(at), first),
            _ => None,
        };
        let base = match self.rx.rt.kind(first) {
            _ if hint.is_some() => hint.expect("a hint"),
            TyKind::FnItem {
                def, args, targs, ..
            } if live.iter().any(|b| match self.rx.rt.kind(b.1) {
                TyKind::FnItem { def: d, .. } => d != def,
                _ => true,
            }) =>
            {
                let args = self.rx.region_args(args);
                self.rx.fn_view(def, &args, targs)
            }
            _ => first,
        };
        let joined = match self.rx.rt.kind(first) {
            TyKind::FnItem { .. } => {
                let g = &mut self.rx.g;
                self.rx.rt.freshen(base, &mut || g.var())
            }
            _ if let Some(merged) = merged => merged,
            _ => self.joined_copy(base),
        };
        // Each distinct type once, in branch order (a match or loop may
        // have very many branches, each with its own regions).
        let mut seen: FxMap<RTy, ()> = FxMap::default();
        seen.reserve(live.len());
        // A branch whose method leaves its associated result to a goal
        // waits for it: the next and last one, of the same region, meets
        // the join first.
        let outer = |ty: RTy| match self.rx.rt.kind(ty) {
            TyKind::Reference { region, .. } => Some(region),
            _ => None,
        };
        let last = match live[..] {
            [.., (node, ty), (_, next)]
                if coerces
                    && !arms
                    && outer(ty).is_some_and(|r| Some(r) == outer(next))
                    && self.leaves_result(self.tail_leaf(node)) =>
            {
                branches.iter().rposition(|b| b.1 != NEVER)
            }
            _ => None,
        };
        let others = (0..branches.len()).filter(|&at| Some(at) != last);
        for at in last.into_iter().chain(others) {
            let (node, ty) = branches[at];
            if ty == NEVER {
                continue;
            }
            let place = places.get(at).copied().unwrap_or(Place::Local);
            let leaf = self.tail_leaf(node);
            if coerces
                && self.rx.differs_beyond_regions(ty, joined)
                && !self.array_as_slice(ty, joined)
                && self.reshaped(leaf, ty).is_some()
            {
                self.coerce(leaf, Val { ty, place }, joined, false);
                continue;
            }
            if arms && self.is_reference(ty) && self.is_reference(joined) {
                self.coerce(node, Val { ty, place }, joined, false);
                continue;
            }
            if seen.insert(ty, ()).is_none() {
                match last == Some(at) {
                    true => self.rx.relate_value_coerced(ty, joined, node.index()),
                    false => self.relate_joined(node, ty, joined, coerces && !arms),
                }
            }
        }
        joined
    }

    /// Whether `node` is a method call on a value of a type parameter whose
    /// declared result is an associated type: a goal gives it.
    fn leaves_result(&self, node: NodeId) -> bool {
        let typed = self.rx.typed;
        matches!(self.ast.node(node).kind, Kind::MethodCall(_))
            && self.facts(node).iter().any(|&(_, f)| match f {
                Fact::Method { callee, .. } => match typed.types.kind(callee) {
                    TyKind::FnItem { def, targs, .. } => {
                        let of = typed.types.list(targs).first();
                        of.is_some_and(|&t| matches!(typed.types.kind(t), TyKind::Param { .. }))
                            && typed.returns_item(def)
                    }
                    _ => false,
                },
                _ => false,
            })
    }

    /// Whether `ty` refers to an array and `joined` to a slice, which
    /// relate by their elements.
    fn array_as_slice(&self, ty: RTy, joined: RTy) -> bool {
        let referent = |t: RTy| match self.rx.rt.kind(t) {
            TyKind::Reference { referent, .. } => Some(self.rx.rt.kind(referent)),
            _ => None,
        };
        let array = matches!(
            referent(ty),
            Some(TyKind::Array { .. } | TyKind::ArrayN { .. })
        );
        array && matches!(referent(joined), Some(TyKind::Slice(_)))
    }

    pub(super) fn match_expr(
        &mut self,
        node: NodeId,
        (scrutinee, arms): (NodeId, ListId),
        target: Option<RTy>,
        (ext, hint): (bool, Option<RTy>),
    ) -> Val {
        let site = self.site;
        let s = self.eval(scrutinee, None);
        let own = Own {
            expected: None,
            first: self.rx.g.vars,
            chain: &[],
        };
        let saved = self.wait_for(target);
        let reach = self.reachable;
        let mut reach_any = false;
        let mut branches: Vec<(NodeId, RTy)> = Vec::new();
        // An attributed arm is its owned arm when configured (alloc's
        // `#[cfg(not(no_global_oom_handling))]` arms borrow too).
        let arms: Vec<NodeId> = self
            .ast
            .list(arms)
            .iter()
            .filter_map(|&raw| {
                crate::names::walk::active(self.ast, self.configured, NodeId::from_index(raw))
            })
            .collect();
        let joined = match target {
            Some(t) if self.is_reference(t) => Some(self.own_join(node, t)),
            _ => None,
        };
        let mut places = Vec::new();
        let mut done = Completed::default();
        // A lone irrefutable arm is no branch.
        self.promotes_calls &= arms.len() == 1;
        for arm in arms {
            let Kind::Arm { pat, guard, body } = self.ast.node(arm).kind else {
                continue;
            };
            self.reachable = reach;
            self.bind_fresh(pat, s.ty, s.place);
            if let Some(guard) = guard {
                self.expr(guard, None);
            }
            self.site = self.join_site(node, site).arm(node, body);
            let v = self.branch(body, target, (ext, hint));
            reach_any |= self.reachable;
            done.add(self.constant_use(v.place), self.reachable);
            let leaf = self.leaf.take();
            if let Some(joined) = joined
                && v.ty != NEVER
            {
                self.meets_join(body, leaf.map_or(v.ty, |leaf| leaf.ty), joined);
            }
            branches.push((body, v.ty));
            places.push(v.place);
        }
        self.reachable = reach_any;
        let places = (&places[..], true);
        let v = self.joined(&branches, &[], target, (done, hint, places), own);
        self.release(saved);
        v
    }
}
