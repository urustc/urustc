//! The regions of a copied value: a `let` or an array element takes a
//! fresh copy of its value's type, which the value reaches. A reference's
//! own region and an aggregate's arguments are the copy's; the typing
//! gives a tuple's, an array's or a pointer's parts, and whatever a shared
//! reference refers to, no region of their own, so their variables count
//! as the value's regions wherever they are listed or blamed
//! ([`Graph::shared_var`](crate::regions::graph::Graph::shared_var)). A
//! mutable reference's referent is invariant: its copy is itself.

use super::{NEVER, Place, Val, Walk};
use crate::names::{DefKind, NONE};
use crate::regions::dynobj::Unsized;
use crate::regions::graph::{self, Shared};
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::{Ast, Kind, ListId, NodeId, UnOp};
use crate::types::Fact;
use crate::types::select::{Capture, PatKind};
use crate::types::ty::{self, TyKind};

/// Where a value moves when it is another's value: a block's, an `if`'s
/// or a `match`'s.
#[derive(Clone, Copy)]
pub(super) struct Site {
    /// The expression this is the site of.
    node: NodeId,
    /// The outermost expression it is the value of through blocks and
    /// `if`s.
    outer: NodeId,
    /// Where a raw pointer moves.
    pointer: NodeId,
    /// Whether `pointer` is an `if`.
    branched: bool,
    /// Whether `outer` is a call's argument.
    pub(super) argument: bool,
    /// Whether the value's type is known before it.
    pub(super) known: bool,
    /// Where an unsizing of it to an object is reported: the innermost
    /// `if` it is a branch's value of, else the outermost block or
    /// parentheses, or the assignment or cast of these.
    object: NodeId,
    /// Whether `object` is an `if`, which takes all of the unsizing: else
    /// only what the object's traits need is there.
    whole: bool,
    /// The innermost join around it that type checking coerced: it is
    /// its only value, unless coerced itself.
    join: Option<NodeId>,
}

impl Site {
    /// `node`'s on its own.
    pub(super) fn at(node: NodeId) -> Site {
        Site {
            node,
            outer: node,
            pointer: node,
            branched: false,
            argument: false,
            known: false,
            object: node,
            whole: false,
            join: None,
        }
    }

    /// The site of operand `value` of assignment or cast `node`.
    pub(super) fn operand(value: NodeId, node: NodeId) -> Site {
        Site {
            object: node,
            ..Site::at(value)
        }
    }

    /// The expression this is the site of.
    pub(super) fn node(self) -> NodeId {
        self.node
    }

    /// The join that type checking coerced for it.
    pub(super) fn join(self) -> Option<NodeId> {
        self.join
    }

    /// This as `node`'s.
    pub(super) fn of(self, node: NodeId) -> Site {
        Site {
            node,
            object: node,
            ..self
        }
    }

    /// The site of the value `inner` a block or parentheses have; what is
    /// only parenthesized moves on its own.
    pub(super) fn inner(self, ast: &Ast, inner: NodeId) -> Site {
        let own = |at: NodeId| match at == self.node && matches!(ast.node(at).kind, Kind::Group(_))
        {
            true => inner,
            false => at,
        };
        Site {
            node: inner,
            outer: own(self.outer),
            pointer: own(self.pointer),
            ..self
        }
    }

    /// The site of a branch of `if` `node`, or of the `else if` `own`.
    pub(super) fn branch(self, (node, own): (NodeId, NodeId), branch: NodeId) -> Site {
        Site {
            node: branch,
            object: own,
            whole: true,
            pointer: match self.branched {
                true => self.pointer,
                false => node,
            },
            branched: true,
            ..self
        }
    }

    /// The site of the arm `body` of `match` `node`.
    pub(super) fn arm(self, node: NodeId, body: NodeId) -> Site {
        Site {
            pointer: node,
            known: self.known,
            join: self.join,
            ..Site::at(body)
        }
    }

    /// Where an unsizing of the value to an object is reported.
    pub(super) fn unsized_at(self) -> Unsized {
        let object = self.object.index();
        Unsized {
            value: if self.whole {
                object
            } else {
                self.node.index()
            },
            object,
        }
    }
}

impl Walk<'_, '_> {
    /// A fresh copy of `ty`.
    pub(super) fn copied(&mut self, ty: RTy) -> RTy {
        match self.rx.rt.kind(ty) {
            TyKind::Reference {
                mutable,
                region: _,
                referent,
            } => {
                let region = rty::region(self.var());
                let referent = match self.rx.rt.kind(referent) {
                    _ if mutable => referent,
                    // A slice's references are its own as well.
                    TyKind::Slice(elem) if self.is_reference(elem) => {
                        let elem = self.copied(elem);
                        self.rx.rt.t.intern(TyKind::Slice(elem))
                    }
                    _ => self.copied_part(referent),
                };
                self.rx.rt.t.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            TyKind::Tuple(_)
            | TyKind::Array { .. }
            | TyKind::ArrayN { .. }
            | TyKind::Pointer { .. }
            | TyKind::Function { .. } => self.copied_part(ty),
            TyKind::Adt { def, args, targs } => {
                let args: Vec<u32> = self
                    .rx
                    .rt
                    .list(args)
                    .to_vec()
                    .into_iter()
                    .map(|_| rty::region(self.var()).raw())
                    .collect();
                let args = self.rx.rt.t.intern_list(&args);
                let targs = self.copied_parts(targs);
                self.rx.rt.t.intern(TyKind::Adt { def, args, targs })
            }
            _ => {
                let g = &mut self.rx.g;
                self.rx.rt.freshen(ty, &mut || g.var())
            }
        }
    }

    /// The fresh type branches join in, of the first one's `ty`: its copy,
    /// a shared slice's elements first and with regions of their own (the
    /// branches unsize to one element type).
    pub(super) fn joined_copy(&mut self, ty: RTy) -> RTy {
        let TyKind::Reference {
            mutable: false,
            referent,
            ..
        } = self.rx.rt.kind(ty)
        else {
            return self.copied(ty);
        };
        let TyKind::Slice(elem) = self.rx.rt.kind(referent) else {
            return self.copied(ty);
        };
        let g = &mut self.rx.g;
        let elem = self.rx.rt.freshen(elem, &mut || g.var());
        let region = rty::region(self.var());
        let referent = self.rx.rt.t.intern(TyKind::Slice(elem));
        self.rx.rt.t.intern(TyKind::Reference {
            mutable: false,
            region,
            referent,
        })
    }

    /// The copy an unannotated `let` of `pat` takes of its initializer's
    /// type `ty`, and where the value reaches it: a pattern that takes a
    /// tuple or array apart gives each part's bindings regions of their
    /// own, a tuple's from the initializer.
    pub(super) fn let_copy(&mut self, pat: NodeId, init: NodeId, ty: RTy) -> (RTy, NodeId) {
        let at = self.moved_at(init, ty);
        let own = self.ast.node(self.peeled(init)).kind;
        let parts = match self.rx.rt.kind(ty) {
            // A function item with written lifetimes is its path's,
            // another path's its own, a cast's pointer the binding's.
            TyKind::FnItem { .. }
                if matches!(own, Kind::Path { .. })
                    && !self.mutable_binding(pat)
                    && self.explicit_args(self.peeled(init)).is_some() =>
            {
                return (self.copied_part(ty), at);
            }
            TyKind::FnItem { .. }
                if matches!(own, Kind::Name | Kind::Path { .. }) && !self.mutable_binding(pat) =>
            {
                return (ty, at);
            }
            TyKind::Function { .. } => matches!(own, Kind::Cast { .. }),
            TyKind::Tuple(_)
            | TyKind::Array { .. }
            | TyKind::ArrayN { .. }
            | TyKind::Reference { .. } => {
                let patterns = &self.rx.typed.patterns;
                let mut root = patterns.root(self.file, pat.index());
                loop {
                    match root.map(|root| patterns.pats[root as usize].kind) {
                        Some(PatKind::Deref { pat, .. }) => root = Some(pat),
                        Some(
                            PatKind::Product { .. } | PatKind::Slice { .. } | PatKind::Or { .. },
                        ) => break true,
                        Some(PatKind::Bind { capture, sub, .. }) => {
                            break capture != Capture::Value || sub != NONE;
                        }
                        _ => break false,
                    }
                }
            }
            _ => false,
        };
        // Outside the view a copied tuple's regions are its own.
        let tuple = matches!(self.rx.rt.kind(ty), TyKind::Tuple(_));
        if !parts && !(tuple && self.rx.rec.is_some()) {
            return (self.copied(ty), at);
        }
        // The blame meets the borrows a pattern makes of what a reference
        // refers to, not the reference's copy.
        let borrowed = match self.rx.rt.kind(ty) {
            TyKind::Reference { region, .. } => rty::rg(region),
            _ => None,
        };
        let g = &mut self.rx.g;
        let mut first = borrowed;
        let fresh = (self.rx.rt).freshen(ty, &mut || match first.take() {
            Some(twin) => g.shared_var(twin, Shared::Blame),
            None => g.var(),
        });
        (fresh, if tuple { init } else { at })
    }

    /// Whether nominal value `init` of type `ty` keeps its type where it is
    /// bound, outside the view: a `_` pattern moves nothing, and a type
    /// with type arguments is the one its construction or call inferred,
    /// where a type with lifetimes alone is stated anew. A place's value
    /// or a caller's lifetime stays a copy, as the binding may later hold
    /// a shorter one.
    pub(super) fn shares_type(&self, pat: Option<NodeId>, init: NodeId, ty: RTy) -> bool {
        let TyKind::Adt { targs, .. } = self.rx.rt.kind(ty) else {
            return false;
        };
        if self.rx.rec.is_none() {
            return false;
        }
        if let Some(pat) = pat
            && matches!(self.ast.node(self.peeled(pat)).kind, Kind::Wildcard)
        {
            return true;
        }
        targs != ty::List::EMPTY
            && matches!(
                self.ast.node(self.tail_leaf(self.peeled(init))).kind,
                Kind::Struct { .. } | Kind::Call { .. }
            )
            && self.inferred(ty)
    }

    /// Whether every region of `ty` not bound inside it is a variable.
    fn inferred(&self, ty: RTy) -> bool {
        let mut inferred = true;
        self.rx.rt.visit(ty, 0, &mut |r, depth| {
            inferred &= match r.as_bound() {
                Some((d, _)) => d < depth,
                None => rty::rg(r).is_some_and(graph::is_variable),
            };
        });
        inferred
    }

    /// Whether `pat` (groups peeled) is a `mut` binding.
    pub(super) fn mutable_binding(&self, pat: NodeId) -> bool {
        let kind = self.ast.node(self.peeled(pat)).kind;
        matches!(kind, Kind::Binding { mutable: true, .. })
    }

    /// Whether a value of type `ty` holds an aggregate's region argument
    /// outside a reference: under tuples, arrays and slices.
    pub(super) fn holds_arguments(&self, ty: RTy) -> bool {
        match self.rx.rt.kind(ty) {
            TyKind::Adt { .. } => {
                let mut any = false;
                self.rx
                    .rt
                    .visit(ty, 0, &mut |r, _| any |= r.as_bound().is_none());
                any
            }
            TyKind::Tuple(items) => self
                .rx
                .rt
                .list(items)
                .iter()
                .any(|&t| self.holds_arguments(t)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                self.holds_arguments(elem)
            }
            _ => false,
        }
    }

    /// Whether `init` builds a nonempty tuple or array (whose elements
    /// were generalized), through parentheses and plain block tails: a
    /// `let` keeps its type.
    pub(super) fn built_aggregate(&self, mut init: NodeId) -> bool {
        loop {
            match self.ast.node(init).kind {
                Kind::Group(inner) => init = inner,
                Kind::Block {
                    flavor: crate::syntax::BlockFlavor::Plain | crate::syntax::BlockFlavor::Unsafe,
                    tail: Some(tail),
                    ..
                } => init = tail,
                Kind::Tuple(items) | Kind::Array(items) => {
                    return !self.ast.list(items).is_empty();
                }
                _ => return false,
            }
        }
    }

    /// Whether `node`'s value was built with regions of its own: a borrow
    /// or an aggregate ([`Walk::built_aggregate`]).
    pub(super) fn built_value(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(
            self.ast.node(node).kind,
            Kind::Struct { .. }
                | Kind::Unary {
                    op: UnOp::Borrow | UnOp::BorrowMut,
                    ..
                }
        ) || self.built_aggregate(node)
    }

    fn copied_parts(&mut self, list: ty::List) -> ty::List {
        let items: Vec<RTy> = self.rx.rt.list(list).to_vec();
        let items: Vec<RTy> = items.into_iter().map(|t| self.copied_part(t)).collect();
        self.rx.rt.t.intern_list(&items)
    }

    /// Whether argument `arg`, of value `v`, is an aggregate read from a
    /// place or passed on by a generic function (`id(w)`): the view gives
    /// the parameter whose type it is regions of its own, where a built
    /// value gives it the value's.
    pub(super) fn copies_aggregate(&self, arg: NodeId, v: Val) -> bool {
        self.rx.rec.is_none()
            && matches!(v.place, Place::Local | Place::Static | Place::StaticBase)
            && matches!(
                self.rx.rt.kind(v.ty),
                TyKind::Adt { .. }
                    | TyKind::Tuple(_)
                    | TyKind::Array { .. }
                    | TyKind::ArrayN { .. }
            )
            && !self.dereferences(arg)
            && (self.is_place_expr(arg) || self.returns_parameter(arg))
    }

    /// Whether `node` is a dereference.
    fn dereferences(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        matches!(
            self.ast.node(node).kind,
            Kind::Unary {
                op: UnOp::Deref,
                ..
            }
        )
    }

    /// Whether `node` calls a function whose result is a type parameter.
    fn returns_parameter(&self, mut node: NodeId) -> bool {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        let Kind::Call { callee, .. } = self.ast.node(node).kind else {
            return false;
        };
        let typed = self.rx.typed;
        typed.value_ref(self.file, callee).is_some_and(|def| {
            let types = &typed.types;
            let TyKind::FnItem { sig, .. } = types.kind(typed.def_ty[def as usize]) else {
                return false;
            };
            matches!(types.kind(sig), TyKind::Function { result, .. }
                if matches!(types.kind(result), TyKind::Param { .. }))
        })
    }

    /// Lists the variables of parameter type `ty`, which a value is copied
    /// into.
    pub(super) fn list_copy(&mut self, ty: RTy) {
        let g = &mut self.rx.g;
        self.rx.rt.visit(ty, 0, &mut |r, _| {
            if let Some(rg) = rty::rg(r) {
                g.list_copy(rg);
            }
        });
    }

    /// [`Walk::copied`] of a part without regions of its own.
    pub(super) fn copied_part(&mut self, ty: RTy) -> RTy {
        let g = &mut self.rx.g;
        self.rx
            .rt
            .fold(rty::Src::Own, ty, 0, &mut |r, _| match rty::rg(r) {
                Some(rg) => rty::region(g.shared_var(rg, Shared::Both)),
                None => r,
            })
    }

    /// The source of the relation of a value of type `ty` moved at
    /// `node`: a nominal value's is the body block (the reference relates
    /// its regions where the body's own requirements are), but a call's
    /// argument itself; a tuple's or array's the outermost block or `if`
    /// it is the value of, the body's for the body's own value; a
    /// function pointer's the innermost, a raw pointer's an enclosing
    /// `if` or `match` before a block.
    pub(super) fn moved_at(&self, node: NodeId, ty: RTy) -> NodeId {
        let site = self.site_of(node);
        match self.rx.rt.kind(ty) {
            TyKind::Adt { .. } if !site.argument => self.body_site(node),
            TyKind::Adt { .. }
            | TyKind::Tuple(_)
            | TyKind::Array { .. }
            | TyKind::ArrayN { .. } => site.outer,
            TyKind::Pointer { .. } if self.rx.rec.is_some() => site.pointer,
            TyKind::Pointer { .. } | TyKind::Function { .. } if node == self.root => {
                match self.ast.node(node).kind {
                    Kind::Block {
                        tail: Some(tail), ..
                    } => self.peeled(tail),
                    _ => node,
                }
            }
            _ => node,
        }
    }

    /// [`Walk::moved_at`] of branch `node` of a join of its own.
    fn joined_at(&self, node: NodeId, ty: RTy) -> NodeId {
        match self.rx.rt.kind(ty) {
            TyKind::Adt { .. }
            | TyKind::Tuple(_)
            | TyKind::Array { .. }
            | TyKind::ArrayN { .. } => self.body_site(node),
            TyKind::Pointer { .. } | TyKind::Function { .. } => node,
            _ => self.tail_leaf(node),
        }
    }

    /// Relates the value of type `ty` of branch `node` to its join's type
    /// `joined`. A mutable reference is reborrowed at its leaf, and what it
    /// refers to is the join's as a `whole` branch, an `if`'s block, moves
    /// (outside the views).
    pub(super) fn relate_joined(&mut self, node: NodeId, ty: RTy, joined: RTy, whole: bool) {
        let at = self.joined_at(node, ty);
        if let (
            TyKind::Reference {
                mutable: true,
                region: x,
                referent: a,
            },
            TyKind::Reference {
                region: y,
                referent: b,
                ..
            },
        ) = (self.rx.rt.kind(ty), self.rx.rt.kind(joined))
            && whole
            && ty != joined
            && self.rx.rec.is_some()
            && !self.rx.view
            && let (Some(x), Some(y)) = (rty::rg(x), rty::rg(y))
        {
            self.require(x, y, at);
            self.rx.relate(a, b, Variance::Inv, node.index());
            return;
        }
        self.rx.relate_value_coerced(ty, joined, at.index());
    }

    /// `site` for the values of join `node`: type checking coerces an only
    /// one at the join, whose facts are then the value's.
    pub(super) fn join_site(&self, node: NodeId, site: Site) -> Site {
        let key = crate::names::node_key(self.file, node.index());
        let coerced = self.coerces(node) || self.rx.typed.object_needs.contains_key(&key);
        Site {
            join: if coerced { Some(node) } else { site.join },
            ..site
        }
    }

    /// Whether type checking recorded a reference coercion at `node`.
    fn coerces(&self, node: NodeId) -> bool {
        (self.facts(node).iter())
            .any(|&(_, f)| matches!(f, Fact::Reborrow { .. } | Fact::CoerceStep { .. }))
    }

    /// Where type checking recorded the reference coercion of the value
    /// of `node`: there, or at the join it is the only value of.
    pub(super) fn coerced_at(&self, node: NodeId) -> NodeId {
        match self.site_of(node).join {
            Some(join) if !self.coerces(node) => join,
            _ => node,
        }
    }

    /// Where the value of `node` moves: as part of the value it is
    /// evaluated for, or on its own.
    pub(super) fn site_of(&self, node: NodeId) -> Site {
        match self.site.node == node {
            true => self.site,
            false => Site::at(node),
        }
    }

    /// Whether the place of `node`, `at` derefs or not, keeps its value: one
    /// behind a reference, an array's element and a union's field do not
    /// move, so a mutable reference there reborrows even into a target of
    /// its own region.
    pub(super) fn keeps_value(&self, node: NodeId, at: Place) -> bool {
        let typed = self.rx.typed;
        let mut node = self.peeled(node);
        let mut kept = matches!(at, Place::Derefs(..) | Place::Upvar(_));
        while !kept {
            match self.ast.node(node).kind {
                Kind::Index { .. } => kept = true,
                Kind::Field { value, .. } => {
                    kept = crate::regions::node_type(typed, self.file, value)
                        .and_then(|of| typed.adts.of_ty(&typed.types, of))
                        .is_some_and(|adt| typed.adts.adts[adt as usize].is_union);
                    node = self.peeled(value);
                }
                _ => break,
            }
        }
        kept
    }

    /// Notes the elements of the tuple arguments of the call whose
    /// result's part is the body's value `node` (`f((x, y)).1`), for the
    /// blame ([`graph::Graph::picks`]).
    pub(super) fn pick_elements(&mut self, mut node: NodeId) {
        let mut fields = Vec::new();
        while let Kind::Field { value, .. } = self.ast.node(node).kind {
            let of = crate::regions::node_type(self.rx.typed, self.file, value);
            let field = self.facts(node).iter().find_map(|&(_, f)| match f {
                Fact::Field(at) => Some(at),
                _ => None,
            });
            match (of.map(|of| self.rx.typed.types.kind(of)), field) {
                (Some(TyKind::Tuple(_)), Some(at)) => fields.push(at),
                _ => return,
            }
            node = self.peeled(value);
        }
        if let Kind::Call { args, .. } = self.ast.node(node).kind
            && !fields.is_empty()
        {
            self.note_picks(args, &fields);
        }
    }

    /// [`Walk::pick_elements`] of call arguments `args`, the part's
    /// `fields` innermost last.
    fn note_picks(&mut self, args: ListId, fields: &[u32]) {
        for &arg in self.ast.list(args) {
            let tuple = self.tail_leaf(self.peeled(NodeId::from_index(arg)));
            let mut picked = Some(tuple);
            for &at in fields.iter().rev() {
                picked = picked.and_then(|node| match self.ast.node(node).kind {
                    Kind::Tuple(items) => (self.ast.list(items).get(at as usize))
                        .map(|&item| self.peeled(NodeId::from_index(item))),
                    _ => None,
                });
            }
            let Some(picked) = picked.filter(|&node| self.is_place_expr(node)) else {
                continue;
            };
            let mut stack = vec![tuple];
            while let Some(node) = stack.pop() {
                match self.ast.node(node).kind {
                    Kind::Tuple(items) => stack.extend(
                        (self.ast.list(items).iter())
                            .map(|&item| self.peeled(NodeId::from_index(item))),
                    ),
                    _ => self.rx.g.picks.push((node.index(), picked.index())),
                }
            }
        }
    }

    /// The expression whose value is body `root`'s, through its blocks
    /// and a final `return`.
    pub(super) fn result_node(&self, root: NodeId) -> Option<NodeId> {
        let mut node = root;
        loop {
            node = match self.ast.node(node).kind {
                Kind::Block {
                    tail: Some(tail),
                    flavor,
                    ..
                } if !flavor.is_coroutine() => tail,
                // A tuple's elements too when a last statement returns it.
                Kind::Block { stmts, .. } => {
                    let last = self.ast.list(stmts).last().map(|&s| NodeId::from_index(s));
                    let returned = last.and_then(|s| match self.ast.node(s).kind {
                        Kind::Statement { expr, .. } => match self.ast.node(expr).kind {
                            Kind::Return(value) => value,
                            _ => None,
                        },
                        _ => None,
                    });
                    let value = returned.map(|value| self.peeled(value));
                    return value.filter(|&v| matches!(self.ast.node(v).kind, Kind::Tuple(_)));
                }
                Kind::Group(inner) | Kind::Return(Some(inner)) => inner,
                _ => return Some(node),
            };
        }
    }

    /// The expression whose value block `node` has, or `node`.
    pub(super) fn tail_leaf(&self, mut node: NodeId) -> NodeId {
        while let Kind::Block {
            tail: Some(tail), ..
        } = self.ast.node(node).kind
        {
            node = self.peeled(tail);
        }
        node
    }

    /// The body block, or `node` within a closure's body.
    pub(super) fn body_site(&self, node: NodeId) -> NodeId {
        match self.scope.1 {
            NONE => self.root,
            _ => node,
        }
    }

    /// A reference element type checking reborrows that its array holds
    /// in region `ty`'s: the reborrow's region is that one.
    pub(super) fn moved_reborrow(&mut self, item: NodeId, ty: RTy) {
        let reborrows = (self.facts(item).iter()).any(|&(_, f)| matches!(f, Fact::Reborrow { .. }));
        if reborrows
            && let TyKind::Reference { region, .. } = self.rx.rt.kind(ty)
            && let Some(region) = rty::rg(region)
            && let Some(n) = self.note(item)
            && n.reborrow == NONE
        {
            n.reborrow = region;
        }
    }

    /// Whether array or repeat literal `node`'s elements have type `elem`
    /// but for its regions.
    pub(super) fn built_as(&mut self, node: NodeId, elem: RTy) -> bool {
        let items: Vec<NodeId> = match self.ast.node(self.peeled(node)).kind {
            Kind::Array(items) => self.arg_nodes(items),
            _ => return false,
        };
        items.into_iter().all(|item| {
            let ty = self.node_type(item);
            ty != NEVER && !self.rx.differs_beyond_regions(ty, elem)
        })
    }

    /// Whether `node` (groups peeled) calls a tuple struct's or variant's
    /// constructor.
    pub(super) fn constructs(&self, node: NodeId) -> bool {
        let Kind::Call { callee, .. } = self.ast.node(self.peeled(node)).kind else {
            return false;
        };
        let def = self.rx.typed.value_ref(self.file, self.peeled(callee));
        def.is_some_and(|def| {
            matches!(
                self.rx.k.defs[def as usize].kind,
                DefKind::Constructor | DefKind::Variant
            )
        })
    }

    /// `node` without its parentheses.
    pub(super) fn peeled(&self, mut node: NodeId) -> NodeId {
        while let Kind::Group(inner) = self.ast.node(node).kind {
            node = inner;
        }
        node
    }

    /// Binds a syntax pattern's bindings to the parts of `ty`, a value at
    /// `place`, through pattern checking's selected pattern.
    pub fn bind(&mut self, pat: NodeId, ty: RTy, place: Place) {
        self.bind_mode(pat, ty, ty, place, false);
    }

    /// Binds a function or closure parameter pattern `pat` of type `ty`:
    /// a direct binding keeps the signature's regions (rustc reuses the
    /// argument local), whereas a destructuring pattern moves each
    /// mutable by-value binding into a fresh local whose regions the
    /// matched value outlives.
    pub fn bind_param(&mut self, pat: NodeId, ty: RTy) {
        self.bind_mode(pat, ty, ty, Place::Local, !self.takes_whole(pat));
    }

    /// Binds a pattern match without a user type annotation (`match` arm,
    /// `if let`, `while let`): each mutable by-value binding receives
    /// fresh regions the matched value outlives.
    pub fn bind_fresh(&mut self, pat: NodeId, ty: RTy, place: Place) {
        self.bind_mode(pat, ty, ty, place, true);
    }

    /// [`Walk::bind`] where the matched value's own type `own` is not
    /// `ty`: a `let` binds its initializer's fresh type, but a pattern
    /// matching a place initializer dereferences the place itself
    /// (rustc's MIR matches a place without copying it), so a reference
    /// the pattern dereferences gives its own region to the borrows of
    /// the bindings beneath it, and a `ref mut` binding's referent is the
    /// place's own type (`y = &mut place`: `let ref mut y = *z` with `z:
    /// &mut &'static u8` cannot return `&mut &'a u8`, as rustc rejects).
    pub(super) fn bind_own(&mut self, pat: NodeId, ty: RTy, own: RTy, place: Place) {
        self.bind_mode(pat, ty, own, place, false);
    }

    fn bind_mode(&mut self, pat: NodeId, ty: RTy, own: RTy, place: Place, fresh: bool) {
        if let Some(root) = self.rx.typed.patterns.root(self.file, pat.index()) {
            return self.bind_pat(root, ty, own, place, fresh);
        }
        if let Some(def) = self.direct_binding(pat) {
            let local = if fresh && self.mutable_binding(pat) {
                self.fresh_binding(ty, pat.index())
            } else {
                ty
            };
            self.locals.insert(def, local);
        }
    }

    /// Fresh region copy for a mutable by-value pattern binding moved out
    /// of a matched value (destructured parameter, `match`, `if let`,
    /// `for`), related covariantly from `ty` at `node`. Uses shared
    /// variables so `--emit-regions` listings stay unchanged while keeping
    /// the region and loan checks exact.
    pub(super) fn fresh_binding(&mut self, ty: RTy, node: u32) -> RTy {
        if !self.rx.rt.t.has_regions(ty) {
            return ty;
        }
        let fresh = self.copied_part(ty);
        if fresh == ty {
            return ty;
        }
        self.relate_binding(ty, fresh, NodeId::from_index(node));
        if let TyKind::Closure { id, args, .. } = self.rx.rt.kind(fresh)
            && !self.rx.typed.types.closures[id as usize].is_call_future()
        {
            self.rx.rt.closure_args.insert(id, args);
        }
        if !self.is_reference(fresh) {
            self.rx.require_known_wf(fresh, node);
        }
        fresh
    }

    /// The bindings of selected pattern `pat` (an or-pattern's through its
    /// first alternative's): each definition, binding node, bound type,
    /// whether it captures by reference and whether it is `mut`.
    pub(super) fn pattern_defs(&self, pat: u32, out: &mut Vec<(u32, u32, RTy, bool, bool)>) {
        let patterns = &self.rx.typed.patterns;
        let mut stack = vec![pat];
        while let Some(pat) = stack.pop() {
            let p = patterns.pats[pat as usize];
            match p.kind {
                PatKind::Bind {
                    def,
                    mutable,
                    sub,
                    capture,
                    ..
                } => {
                    if let Some(&ty) = self.locals.get(&def) {
                        out.push((def, p.node, ty, capture != Capture::Value, mutable));
                    }
                    if sub != NONE {
                        stack.push(sub);
                    }
                }
                PatKind::Deref { pat, .. } => stack.push(pat),
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    stack.extend((first..end).map(|at| patterns.fields[at as usize].pat))
                }
                PatKind::Or { first, end } if first < end => {
                    stack.push(patterns.alts[first as usize])
                }
                _ => {}
            }
        }
    }
}
