//! Value paths in the body walk: locals and upvars, constants, statics,
//! function items and constructors. An item path takes its early
//! arguments explicit (in declaration order) or fresh, requires its
//! predicates, use needs and impl `Self` well-formedness at the path, and
//! relates the written type arguments that name lifetimes.

use super::{NEVER, Place, Val, Walk, names_lifetime};
use crate::names::{DefKind, Ns, node_key};
use crate::regions::graph::{self, Moved, Rg, STATIC, Shared};
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::{Kind, ListId, NodeId};
use crate::types::ty::{self, Region, TyKind};
use crate::types::{NEED_IMPL, NEED_PLAIN, NEED_PREMISE, NEED_WRITTEN};

/// The written type arguments of the use being read, for the blame of what
/// the use requires of them ([`Walk::written_site`]).
#[derive(Default)]
pub(super) struct Written {
    /// The item used.
    pub(super) def: u32,
    /// The arguments of the call it is the callee of.
    pub(super) args: Option<ListId>,
    /// Whether that call is the body's value.
    pub(super) value: bool,
    /// Whether an aggregate's written field normalizes a projection.
    pub(super) projected: bool,
    /// The type arguments' regions and the parameter each is of.
    pub(super) vars: Vec<(Rg, ty::TyId)>,
}

impl Walk<'_, '_> {
    /// A value path.
    pub(super) fn path(&mut self, node: NodeId) -> Val {
        let typed = self.rx.typed;
        let local = |ty| Val {
            ty,
            place: Place::Local,
        };
        let Some(def) = typed.value_ref(self.file, node) else {
            return local(self.node_type(node));
        };
        self.written_path(node);
        match self.rx.k.defs[def as usize].kind {
            DefKind::Local | DefKind::Parameter if self.upvars.holds(def) => {
                let ty = self
                    .locals
                    .get(&def)
                    .copied()
                    .unwrap_or_else(|| self.node_type(node));
                Val {
                    ty,
                    place: self.root_place(def),
                }
            }
            DefKind::Local | DefKind::Parameter => match self.locals.get(&def).copied() {
                Some(ty) => local(ty),
                // A deferred binding used before an assignment takes its
                // type fresh at the use.
                None if self.take_deferred(node).is_some() => {
                    let ty = self.fresh_pattern_type(node);
                    self.locals.insert(def, ty);
                    local(ty)
                }
                None => local(self.node_type(node)),
            },
            // A const parameter is a constant operand. An associated
            // constant's type names the body's lifetimes through its
            // path ([`Walk::const_site`]).
            DefKind::Const | DefKind::Generic => {
                let mut ty = self.node_type(node);
                let key = node_key(self.file, node.index());
                if let Some(&(def, _)) = typed.const_uses.get(&key) {
                    if let Some(own) = self.own_const_type(node, def) {
                        ty = own;
                    } else {
                        ty = self.aliased_type(node, ty);
                        self.const_use(node, false);
                    }
                }
                Val {
                    ty,
                    place: Place::Const,
                }
            }
            DefKind::Static => Val {
                ty: self.node_type(node),
                place: match typed.is_threads_own(self.rx.k, def) {
                    true => Place::Local,
                    false => Place::Static,
                },
            },
            // A function item is a constant (zero-sized) value.
            DefKind::Function | DefKind::Constructor | DefKind::Variant
                if self.rx.item_declared(def) =>
            {
                Val {
                    ty: self.item_path(node, def),
                    place: Place::Const,
                }
            }
            DefKind::Constructor | DefKind::Variant => Val {
                ty: self.unit_path(node, def),
                place: Place::Const,
            },
            _ => local(self.node_type(node)),
        }
    }

    pub(super) fn explicit_args(&self, node: NodeId) -> Option<Vec<NodeId>> {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return None;
        };
        let text = &self.rx.k.files[self.file as usize].text;
        let mut found = None;
        for &raw in self.ast.list(segments) {
            // (An alias's are not the item's.)
            if let Kind::Applied { args, .. } = self.ast.node(NodeId::from_index(raw)).kind
                && !self.is_aliased(NodeId::from_index(raw))
            {
                let args: Vec<NodeId> = self
                    .ast
                    .list(args)
                    .iter()
                    .map(|&a| NodeId::from_index(a))
                    .filter(|&a| text[self.ast.node(a).span.range()].starts_with('\''))
                    .collect();
                if !args.is_empty() {
                    found = Some(args);
                }
            }
        }
        found
    }

    /// The region of an explicit lifetime argument.
    fn lifetime_arg(&mut self, arg: NodeId) -> Rg {
        let k = self.rx.k;
        let text = &k.files[self.file as usize].text;
        let span = self.ast.node(arg).span;
        match &text[span.range()] {
            "'static" => STATIC,
            "'_" => self.var(),
            _ => {
                let def = self.rx.typed.ref_of(self.file, arg, Ns::Lifetime);
                let index = def.and_then(|def| self.universal_of(def));
                match index {
                    Some(index) => self.aliases()[index],
                    None => self.var(),
                }
            }
        }
    }

    pub(super) fn universal_of(&self, def: u32) -> Option<usize> {
        let typed = self.rx.typed;
        let (params, _) = typed.generics_of(self.owner?);
        params.iter().position(|p| p.def == def)
    }

    /// Requires what the recorded proofs of the use at `node` need of its
    /// item regions `full` and its type arguments `targs`' regions.
    pub(super) fn use_needs(&mut self, node: NodeId, full: &[Rg], targs: ty::List) {
        let typed = self.rx.typed;
        let key = node_key(self.file, node.index()) | self.use_step;
        if let Some(needs) = typed.use_needs.get(&key) {
            let mut slots = full.to_vec();
            self.targ_slots(targs, &mut slots);
            self.replay_needs(node, needs, targs, |n| slots.get(n).copied());
        }
        self.written.vars.clear();
    }

    /// Pushes the regions of type arguments `targs` that the typer labels
    /// as a use's slots: a closure's environment and `'static` are none.
    pub(super) fn targ_slots(&self, targs: ty::List, slots: &mut Vec<Rg>) {
        for &t in self.rx.rt.list(targs) {
            (self.rx.rt).visit_labeled(t, 0, &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d < depth => {}
                _ if r == Region::STATIC => {}
                _ => slots.extend(rty::rg(r)),
            });
        }
    }

    /// Requires what the unsizing of a value of type `actual` to type
    /// `target` at `node`, or at the join it is the only value of, needs of
    /// their regions ([`crate::types::Typed::object_needs`]).
    pub(super) fn object_needs(&mut self, node: NodeId, actual: RTy, target: RTy) {
        let (typed, site) = (self.rx.typed, self.site_of(node));
        let needs = |at: NodeId| typed.object_needs.get(&node_key(self.file, at.index()));
        let Some(needs) = needs(node).or_else(|| site.join().and_then(needs)) else {
            return;
        };
        let node = NodeId::from_index(site.unsized_at().object);
        // The value unsizes at a supertype of its own type (`&'b S<'a>` as
        // `&'b dyn Tr<'b>` through `&'b S<'b>`).
        let g = &mut self.rx.g;
        let from = self.rx.rt.freshen(actual, &mut || g.var());
        let Some((x, y)) = self.rx.unsized_pair(from, target) else {
            return;
        };
        self.rx.relate(actual, from, Variance::Co, node.index());
        let mut slots: Vec<Rg> = Vec::new();
        for ty in [x, y] {
            (self.rx.rt).visit_labeled(ty, 0, &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d < depth => {}
                _ => slots.push(rty::rg(r).unwrap_or(STATIC)),
            });
        }
        debug_assert_eq!(slots.len(), needs.slots as usize);
        self.replay_needs(node, &needs.needs, ty::List::EMPTY, |n| {
            slots.get(n).copied()
        });
    }

    /// Requires what copying the value of type `ty` that place `node`
    /// holds needs of its regions ([`crate::types::Typed::copy_needs`]).
    pub(super) fn copy_needs(&mut self, node: NodeId, ty: RTy) {
        let typed = self.rx.typed;
        let Some(needs) = typed.copy_needs.get(&node_key(self.file, node.index())) else {
            return;
        };
        let mut slots: Vec<Rg> = Vec::new();
        (self.rx.rt).visit_labeled(ty, 0, &mut |r, depth| match r.as_bound() {
            Some((d, _)) if d < depth => {}
            _ => slots.push(rty::rg(r).unwrap_or(STATIC)),
        });
        debug_assert_eq!(slots.len(), needs.slots as usize);
        let first = self.rx.g.edges.len() as u32;
        self.replay_needs(node, &needs.needs, ty::List::EMPTY, |n| {
            slots.get(n).copied()
        });
        let end = self.rx.g.edges.len() as u32;
        self.rx.copy_tests.push((first, end, node.index()));
    }

    /// Requires at `node` the recorded `needs` of a use of type arguments
    /// `targs`, whose slot `1 + n` is region `slots(n)`.
    fn replay_needs(
        &mut self,
        node: NodeId,
        needs: &[(crate::types::RNode, crate::types::RNode, u8)],
        targs: ty::List,
        slots: impl Fn(usize) -> Option<Rg>,
    ) {
        let typed = self.rx.typed;
        let universals = self.rx.g.universals;
        // The selection's equalities relate the universals' aliases (the
        // reference proves a use's goal under its aliased assumptions).
        let universal = |n: crate::types::RNode| match n {
            crate::types::RNode::Region(r) => {
                matches!(r.as_bound(), Some((0, j)) if j < universals)
            }
            crate::types::RNode::Param(_) => false,
            crate::types::RNode::Held(_) => universals > 0,
        };
        // An equality the caller assumes relates the universals themselves
        // at the use (`equality-arguments/borrowed-result`).
        let kind_of = |kind: u8| kind & !crate::types::NEED_DISPATCH;
        let itself = |kind: u8| matches!(kind_of(kind), NEED_PREMISE | NEED_WRITTEN);
        let names_universal = needs
            .iter()
            .any(|&(long, short, kind)| !itself(kind) && (universal(long) || universal(short)));
        let aliases = match names_universal {
            true => self.aliases(),
            false => Vec::new(),
        };
        // A constant's use has its own regions for the lifetimes.
        let mut renamed = match names_universal {
            true => self.constant_aliases(node, &aliases, &slots),
            false => None,
        };
        let slot = |r: Region| -> Option<Rg> {
            if r == Region::STATIC {
                return Some(STATIC);
            }
            if let Some(n) = r.as_var() {
                return slots((n as usize).checked_sub(1)?);
            }
            match r.as_bound() {
                Some((0, j)) if j < universals => Some(aliases[j as usize]),
                _ => None,
            }
        };
        // A quantified obligation's own regions are placeholders of the
        // use ([`crate::types::quantified`]), and its proof's own
        // variables (an impl's private lifetimes) are of their universe;
        // else they are fresh variables.
        let local = |n: &crate::types::RNode| matches!(n, crate::types::RNode::Region(r) if crate::types::quantified::is_local(*r));
        let quantified = needs
            .iter()
            .any(|(long, short, _)| local(long) || local(short));
        let mut locals: Vec<(u32, Rg)> = Vec::new();
        let mut existentials: Vec<(u32, Rg)> = Vec::new();
        let mut slot = |r: Region, rx: &mut crate::regions::Rx<'_>| -> Option<Rg> {
            if let Some(i) = crate::types::quantified::local_slot(r, 0) {
                return Some(rx.local(i, &mut locals, true));
            }
            if let Some(n) = r.as_var()
                && n > crate::types::quantified::EXISTENTIAL
            {
                if let Some(&(_, rg)) = existentials.iter().find(|(m, _)| *m == n) {
                    return Some(rg);
                }
                let rg = match quantified {
                    true => {
                        rx.local(0, &mut locals, true);
                        rx.g.hidden(rx.universe, false)
                    }
                    false => rx.g.var(),
                };
                existentials.push((n, rg));
                return Some(rg);
            }
            if rx.typed.value_regions.of(r).is_some() {
                return rx.value_region(r, node.index(), &mut |r, _| slot(r));
            }
            slot(r)
        };
        let mut pairs = Vec::new();
        let mut kinds: Vec<u8> = Vec::new();
        for &(long, short, kind) in needs {
            let selected = kind & crate::types::NEED_DISPATCH != 0;
            let kind = kind_of(kind);
            let before = pairs.len();
            let mut slot = |r: Region, rx: &mut crate::regions::Rx<'_>| match r.as_bound() {
                Some((0, j)) if itself(kind) && j < universals => Some(graph::universal(j)),
                _ => slot(r, rx),
            };
            match (long, short) {
                (crate::types::RNode::Region(a), crate::types::RNode::Region(b)) => {
                    if let (Some(x), Some(y)) = (slot(a, self.rx), slot(b, self.rx)) {
                        // An assumption that proves a goal of a written
                        // argument relates the lifetime itself.
                        let own = |n: Region, rg: Rg, other: Rg| match n.as_bound() {
                            Some((0, j)) if j < universals && self.is_written(other) => {
                                graph::universal(j)
                            }
                            _ => rg,
                        };
                        pairs.push((own(a, x, y), own(b, y, x)));
                    }
                }
                (crate::types::RNode::Param(t), crate::types::RNode::Region(b)) => {
                    if let Some(b) = slot(b, self.rx) {
                        let ty = self.rx.rt.import_same(&typed.types, t);
                        self.rx.outlives(ty, b, &mut pairs);
                    }
                }
                (crate::types::RNode::Held(t), crate::types::RNode::Region(b)) => {
                    self.declare_held(t);
                    if let Some(b) = slot(b, self.rx) {
                        let ty = self.rx.held_type(t, &mut slot);
                        self.rx.outlives(ty, b, &mut pairs);
                    }
                }
                _ => {}
            }
            if let Some(renamed) = &mut renamed {
                for pair in &mut pairs[before..] {
                    *pair = renamed.given(&mut self.rx.g, *pair);
                }
            }
            if kind == crate::types::NEED_ALIAS {
                self.rx.alias_tests.extend_from_slice(&pairs[before..]);
            }
            if selected {
                let made = pairs[before..].iter();
                (self.rx.dispatch_tests).extend(made.map(|&(l, s)| (l, s, node.index())));
            }
            if kind == crate::types::NEED_CLOSED {
                self.rx.closed_tests.extend_from_slice(&pairs[before..]);
            }
            kinds.resize(pairs.len(), kind);
        }
        let placeholders: Vec<Rg> = locals.iter().map(|&(_, rg)| rg).collect();
        for ((long, short), kind) in pairs.into_iter().zip(kinds) {
            let quantified = placeholders.contains(&long) || placeholders.contains(&short);
            self.require_of(node, (long, short), targs, (kind, quantified));
        }
    }

    /// Requires `long: short`, which the use at `node` of type arguments
    /// `targs` needs. One naming a placeholder (`quantified`) is the use's
    /// own (the reference blames a quantified obligation at its use), but a
    /// closed dispatch condition's. So is what a type parameter outlives
    /// (rustc's type tests). One of a type argument's region is the
    /// argument's that gives the type.
    fn require_of(
        &mut self,
        node: NodeId,
        (long, short): (Rg, Rg),
        targs: ty::List,
        (kind, quantified): (u8, bool),
    ) {
        let closed = kind == crate::types::NEED_CLOSED;
        let quantified = quantified && !closed;
        let from = self.rx.g.edges.len();
        let (mut given, mut goal) = (false, false);
        let at = if matches!(kind, crate::types::NEED_USE | NEED_PREMISE | NEED_WRITTEN)
            || !closed && self.rx.g.is_param(long)
        {
            node
        } else if let Some(site) = self.written_site(node, (long, short), (kind, quantified)) {
            goal = true;
            site
        } else if kind == crate::types::NEED_AUTO
            && let Some(argument) = self.argument_of(node, targs, long)
        {
            self.rx.g.see_through(long);
            argument
        } else if matches!(kind, NEED_PLAIN | NEED_IMPL)
            && !quantified
            && let Some(site) = self.selection_site(node, targs, (long, short), kind)
        {
            goal = true;
            site
        } else {
            // An alias's equation reports at the body whatever flows in.
            given = !closed && kind != crate::types::NEED_ALIAS && self.type_argument(targs, long);
            // A function's argument its values give is not the region itself.
            let itself = |rg: Rg| self.uses_constructor() || !self.rx.g.is_inferred(rg);
            goal = given && itself(long)
                || !closed && itself(short) && self.type_argument(targs, short);
            match quantified && !given {
                true => node,
                false => self.root,
            }
        };
        self.require(long, short, at);
        if goal {
            self.rx.g.goal(from);
        }
        if given {
            self.rx.g.blame_flow(from, quantified);
        }
        if kind == NEED_WRITTEN {
            self.rx.g.bound_from(from);
        }
    }

    /// Where `long: short` is blamed when the implementation of the trait
    /// member the use at `node` names needs it of the use's `Self` type: at
    /// the body, which selects the implementation. A method call of a
    /// member with type parameters or another `Self` operand is blamed
    /// itself unless `Self` is a reference; such a path's reference flows
    /// into the `Self` it leaves out, and a receiver taken by value is
    /// moved as another function's argument is (`None`). What the
    /// implementation's own outlives predicate needs ([`NEED_IMPL`]) is the
    /// use's: at the operand of type `Self`, or at the use.
    fn selection_site(
        &self,
        node: NodeId,
        targs: ty::List,
        (long, short): (Rg, Rg),
        kind: u8,
    ) -> Option<NodeId> {
        let typed = self.rx.typed;
        let types = &typed.types;
        let def = self.written.def;
        let of = typed.traits.trait_of_member(def)?;
        let &own = self.rx.rt.list(targs).first()?;
        // An equality with what the trait's inputs infer decides neither.
        if graph::is_variable(long) && graph::is_variable(short) {
            return None;
        }
        let mut names = false;
        self.rx.rt.visit(own, 0, &mut |r, _| {
            names |= rty::rg(r).is_some_and(|r| r == long || r == short);
        });
        let TyKind::Function { params, .. } = types.kind(self.declared_signature(def)?) else {
            return None;
        };
        let dot = matches!(
            self.ast.node(node).kind,
            Kind::MethodCall(_) | Kind::GenericMethodCall { .. }
        );
        let params = types.list(params);
        // A callable's type is open until its inputs decide it.
        let callable = matches!(
            self.rx.rt.kind(own),
            TyKind::FnItem { .. } | TyKind::Closure { .. }
        );
        if !names || callable || dot && params.first() == Some(&of.self_term) {
            return None;
        }
        let again =
            (params.iter().skip(1)).any(|&p| crate::types::names_param(types, p, of.self_term));
        let generic = typed.params_of(def).len() > typed.params_of(of.def).len();
        let written = matches!(self.ast.node(node).kind, Kind::Qualified { .. });
        let reference = matches!(self.rx.rt.kind(own), TyKind::Reference { .. });
        match (dot, reference) {
            (true, false) if generic || again => Some(node),
            (false, true) if (generic || again) && !written => None,
            _ if kind != NEED_IMPL => Some(self.root),
            // An operand of type `Self` gives it.
            _ if !dot && params.contains(&of.self_term) => {
                self.argument_of(node, targs, long).or(Some(node))
            }
            _ => Some(node),
        }
    }

    /// Whether the use is a constructor's.
    fn uses_constructor(&self) -> bool {
        self.rx
            .k
            .defs
            .get(self.written.def as usize)
            .is_some_and(|d| matches!(d.kind, DefKind::Constructor | DefKind::Variant))
    }

    /// Whether `rg` is a region of a written type argument of the use.
    fn is_written(&self, rg: Rg) -> bool {
        self.written.vars.iter().any(|w| w.0 == rg)
    }

    /// Whether region `rg` is one of type arguments `targs`' own, outside
    /// an aggregate's arguments (the value a moved aggregate is shares its
    /// regions, so nothing flows into them).
    fn type_argument(&self, targs: ty::List, rg: Rg) -> bool {
        let rt = &self.rx.rt;
        let mut stack: Vec<RTy> = rt.list(targs).to_vec();
        while let Some(t) = stack.pop() {
            match rt.kind(t) {
                TyKind::Reference {
                    referent, region, ..
                } => {
                    if rty::rg(region) == Some(rg) {
                        return true;
                    }
                    stack.push(referent);
                }
                TyKind::Pointer { pointee: t, .. }
                | TyKind::Slice(t)
                | TyKind::Array { elem: t, .. }
                | TyKind::ArrayN { elem: t, .. } => stack.push(t),
                TyKind::Tuple(items) => stack.extend_from_slice(rt.list(items)),
                _ => {}
            }
        }
        false
    }

    /// Where a requirement `long: short` is blamed when one is a region of
    /// a written type argument of the use at `node`: the one argument whose
    /// formal is the bare type parameter, else the use; a `quantified`
    /// one's the one argument that mentions the parameter, else the body.
    /// The body's value, a call whose signature normalizes a projection,
    /// is blamed at the body too, and so is an aggregate of such a field.
    fn written_site(
        &self,
        node: NodeId,
        (long, short): (Rg, Rg),
        (kind, quantified): (u8, bool),
    ) -> Option<NodeId> {
        let &(_, term) = (self.written.vars.iter()).find(|w| w.0 == long || w.0 == short)?;
        let mentions = quantified || kind == crate::types::NEED_QUANTIFIED;
        if let Some(argument) = self.argument_for(node, term, mentions) {
            return Some(argument);
        }
        let types = &self.rx.typed.types;
        let projected = self.written.projected
            || self.written.value
                && (self.declared_signature(self.written.def))
                    .is_some_and(|sig| types.has_projections(sig));
        Some(match quantified || projected {
            true => self.root,
            false => node,
        })
    }

    /// The one argument of the call of the use at `node` whose formal is
    /// type parameter `term`, or only `mentions` it.
    fn argument_for(&self, node: NodeId, term: ty::TyId, mentions: bool) -> Option<NodeId> {
        let types = &self.rx.typed.types;
        let args = match self.ast.node(node).kind {
            Kind::MethodCall(id) => self.ast.method(id).args,
            Kind::GenericMethodCall { args, .. } => args,
            _ => self.written.args?,
        };
        let args = self.ast.list(args);
        let sig = self.declared_signature(self.written.def)?;
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return None;
        };
        let formals = types.list(params);
        let mut own = (formals.iter().enumerate()).filter(|&(_, &f)| match mentions {
            true => crate::types::names_param(types, f, term),
            false => f == term,
        });
        let (at, _) = own.next()?;
        if own.next().is_some() {
            return None;
        }
        // A method's receiver is no argument of the list.
        let at = (at + args.len()).checked_sub(formals.len())?;
        args.get(at).map(|&raw| NodeId::from_index(raw))
    }

    /// The argument that gives the inferred type argument among `targs`
    /// that holds region `rg` ([`Walk::argument_for`]).
    fn argument_of(&self, node: NodeId, targs: ty::List, rg: Rg) -> Option<NodeId> {
        let rt = &self.rx.rt;
        let at = (rt.list(targs).iter()).position(|&t| {
            let mut names = false;
            rt.visit(t, 0, &mut |r, _| names |= rty::rg(r) == Some(rg));
            names
        })?;
        let term = self.rx.typed.params_of(self.written.def).get(at)?.term;
        self.argument_for(node, term, false)
    }

    /// Type checking's signature of function item `def`.
    fn declared_signature(&self, def: u32) -> Option<ty::TyId> {
        let typed = self.rx.typed;
        let at = (typed.def_types)
            .binary_search_by_key(&def, |&(d, _)| d)
            .ok()?;
        match typed.types.kind(typed.def_types[at].1) {
            TyKind::FnItem { sig, .. } => Some(sig),
            _ => None,
        }
    }

    fn item_path(&mut self, node: NodeId, def: u32) -> RTy {
        let item = self.rx.item(def);
        let early: Vec<bool> = self.rx.decls.early(item).to_vec();
        let count = early.iter().filter(|&&e| e).count();
        let args: Vec<Rg> = match self.item_lifetimes(node) {
            Some((outer, own)) => self.written_early(def, &early, outer, &own),
            None => {
                let written = self.trait_lifetimes(node);
                let g = &mut self.rx.g;
                let args: Vec<Rg> = (0..count)
                    .map(|at| match written.get(at).copied().flatten() {
                        Some(universal) => g.shared_var(universal, Shared::Blame),
                        None => g.var(),
                    })
                    .collect();
                if let Some(rec) = self.rx.rec.as_mut() {
                    rec.per_use.extend_from_slice(&args);
                }
                args
            }
        };
        let mut next = args.iter();
        let full: Vec<Rg> = early
            .iter()
            .map(|&e| {
                if e {
                    *next.next().unwrap_or(&STATIC)
                } else {
                    STATIC
                }
            })
            .collect();
        // Its predicates under the use's type arguments too (a type
        // parameter's outlives requirement), required at the path (the
        // reference's `type-outlives` source).
        let targs = self.fresh_targs(node);
        self.written_targs(node, def, targs);
        let mut pairs = Vec::new();
        self.use_pred_pairs(node, item.preds, &full, targs, &mut pairs);
        // The reference blames a written argument's own outlives predicate
        // at the body once a program names an object type.
        let objects = !self.written.vars.is_empty() && self.rx.typed.types.objects;
        for (long, short) in pairs {
            if self.rx.g.is_placeholder(short) && !self.rx.g.is_param(long) {
                self.require_of(node, (long, short), targs, (NEED_PLAIN, true));
            } else if objects && self.is_written(long) {
                self.require(long, short, self.root);
            } else {
                self.require(long, short, node);
            }
        }
        // (A call requires it of its callee where it calls it.)
        if self.reachable && self.written.args.is_none() {
            self.arguments_wf(node, def, targs);
        }
        self.callable_uses(node, def, &full, targs);
        self.use_needs(node, &full, targs);
        self.local_needs(node);
        self.header_wf(node, def, &full, targs);
        self.user_types((node, node), def, &full, targs);
        let raws: Vec<u32> = args.iter().map(|&a| rty::region(a).raw()).collect();
        let args = self.rx.rt.t.intern_list(&raws);
        self.rx.rt.t.intern(TyKind::FnItem {
            def,
            sig: NEVER,
            args,
            targs,
        })
    }

    /// The body's lifetimes that qualified path `node` writes for its
    /// trait, by position: the item's regions there count as them for the
    /// blame, unless the call takes a normalized signature, whose slots
    /// meet them after its arguments ([`NEED_WRITTEN`]).
    fn trait_lifetimes(&self, node: NodeId) -> Vec<Option<Rg>> {
        let Kind::Qualified {
            trait_path: Some(path),
            ..
        } = self.ast.node(node).kind
        else {
            return Vec::new();
        };
        let key = node_key(self.file, node.index()) | self.use_step;
        if self.rx.typed.use_sigs.contains_key(&key) {
            return Vec::new();
        }
        let args = self.explicit_args(path).unwrap_or_default();
        args.into_iter()
            .map(|arg| {
                let def = self.rx.typed.ref_of(self.file, arg, Ns::Lifetime)?;
                let index = self.universal_of(def)?;
                Some(graph::universal(index as u32))
            })
            .collect()
    }

    /// Requires the type arguments `targs` of the function `def` used at
    /// `node` well formed, the inferred ones too: `register(|_:
    /// Forever<T>| {})` for `fn register<X, F: Fn(X)>(_: F)` takes
    /// `Forever<T>` for `X`, which its signature need not name. (rustc
    /// proves it of each function's use, not of an aggregate's.)
    pub(super) fn arguments_wf(&mut self, node: NodeId, def: u32, targs: ty::List) {
        if self.rx.k.defs[def as usize].kind != DefKind::Function {
            return;
        }
        for item in self.rx.rt.list(targs).to_vec() {
            self.rx.require_known_wf(item, node.index());
        }
    }

    pub(super) fn header_wf(&mut self, node: NodeId, def: u32, full: &[Rg], targs: ty::List) {
        let Some(ty) = self.header_type(def, full, targs) else {
            return;
        };
        let mut pairs = Vec::new();
        self.rx.wf(ty, &mut pairs);
        for (long, short) in pairs {
            self.require(long, short, node);
        }
    }

    /// Relates the type arguments that path `node` writes on its last
    /// segment for item `def` to `targs`, those of its use.
    pub(super) fn written_targs(&mut self, node: NodeId, def: u32, targs: ty::List) {
        self.written.def = def;
        if targs != ty::List::EMPTY {
            let written = self.written_types(node);
            self.own_arguments(node, def, targs, &written);
        }
    }

    /// The types that the last segment of path or method call `node` writes
    /// for its item, not an alias of it.
    fn written_types(&self, node: NodeId) -> Vec<NodeId> {
        let mut at = node;
        loop {
            at = match self.ast.node(at).kind {
                Kind::GenericMethodCall { method, .. } => method,
                Kind::Qualified { rest, .. } => rest,
                Kind::Path { segments, .. } => match self.ast.list(segments).last() {
                    Some(&last) => NodeId::from_index(last),
                    None => return Vec::new(),
                },
                Kind::Applied { .. } if self.is_aliased(at) => return Vec::new(),
                Kind::Applied { args, .. } => {
                    let args = self.ast.list(args).iter().map(|&a| NodeId::from_index(a));
                    return args.filter(|&a| !self.is_lifetime_arg(a)).collect();
                }
                _ => return Vec::new(),
            };
        }
    }

    /// Relates `written`, the types the use of `def` at `node` is given for
    /// its own parameters, to those of `targs`: its owner's come first, and
    /// last those of its `impl` inputs, which none is written for.
    fn own_arguments(&mut self, node: NodeId, def: u32, targs: ty::List, written: &[NodeId]) {
        if written.is_empty() {
            return;
        }
        let typed = self.rx.typed;
        let own = typed.written_params(self.rx.k, def);
        let params = typed.params_of(def);
        let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
        if written.len() > own.len() || params.len() != items.len() {
            return;
        }
        for (&arg, at) in written.iter().zip(own) {
            let term = params[at].term;
            if matches!(typed.types.kind(term), TyKind::Param { .. }) {
                self.written_arg(node, (arg, term), items[at]);
            }
        }
    }

    /// Requires the types path `node` writes, its type arguments and a
    /// qualified path's own, well formed at each (rustc's `WellFormed` of
    /// a user type; `implied-result-missing`: `Slot::<&'a M::Out>::Empty`
    /// needs `M::Out: 'a`).
    pub(super) fn written_path(&mut self, node: NodeId) {
        match self.ast.node(node).kind {
            Kind::Path { segments, .. } => {
                let ast = self.ast;
                for &raw in ast.list(segments) {
                    if let Kind::Applied { args, .. } = ast.node(NodeId::from_index(raw)).kind {
                        self.written_args(args);
                    }
                }
            }
            Kind::Qualified {
                ty,
                trait_path,
                rest,
            } => {
                self.written_wf(ty);
                for path in trait_path.into_iter().chain([rest]) {
                    self.written_path(path);
                }
            }
            Kind::Applied { args, .. } => self.written_args(args),
            _ => {}
        }
    }

    fn written_args(&mut self, args: crate::syntax::ListId) {
        let ast = self.ast;
        for &raw in ast.list(args) {
            self.written_wf(NodeId::from_index(raw));
        }
    }

    /// Requires written type `arg` well formed at its node when it names
    /// the body's parameters: an elided lifetime is the body's to choose,
    /// so a type with one requires nothing of its own. The lifetimes of its
    /// `_` parts are inferred too ([`Walk::fresh_holes`]).
    pub(super) fn written_wf(&mut self, arg: NodeId) {
        let typed = self.rx.typed;
        let Some(t) = crate::regions::node_type(typed, self.file, arg) else {
            return;
        };
        let types = &typed.types;
        if !types.has_regions(t) && !types.has_params(t) || !self.rx.may_require(t) {
            return;
        }
        let mut pending = false;
        let ty = self.import_type(t, &mut pending);
        if !pending {
            let ty = self.fresh_holes(arg, ty, 0);
            self.rx.require_wf(ty, arg.index());
        }
    }

    /// Relates type argument `item` for parameter `term` of the use at
    /// `node` to the type `arg` it is written as.
    ///
    /// The parameter is that type, so its regions count as the written
    /// ones, for what the use requires of them ([`Walk::written_site`]).
    fn written_arg(&mut self, node: NodeId, (arg, term): (NodeId, ty::TyId), item: RTy) {
        self.wrote |= !matches!(self.ast.node(arg).kind, Kind::InferType);
        let typed = self.rx.typed;
        let Some(t) = crate::regions::node_type(typed, self.file, arg) else {
            return;
        };
        let span = self.ast.node(arg).span;
        let names = names_lifetime(&self.rx.k.files[self.file as usize].text[span.range()])
            || (typed.types.has_projections(t) && typed.types.has_regions(t));
        if !names {
            return;
        }
        let user = self.written_type(arg, item);
        for var in self.give_argument(node, item, user) {
            self.written.vars.push((var, term));
        }
    }

    /// Relates type argument `item` of the use at `node` to the type `user`
    /// it is given, whose regions its own count as; returns those.
    pub(super) fn give_argument(&mut self, node: NodeId, item: RTy, user: RTy) -> Vec<Rg> {
        let from = self.rx.g.edges.len();
        self.rx.relate(item, user, Variance::Inv, node.index());
        self.rx.g.moves_from(from, Moved::Types);
        let (mut own, mut stated) = (Vec::new(), Vec::new());
        for (ty, out) in [(item, &mut own), (user, &mut stated)] {
            self.rx.rt.visit(ty, 0, &mut |r, _| out.push(rty::rg(r)));
        }
        if own.len() != stated.len() {
            return Vec::new();
        }
        let mut given = Vec::new();
        for (var, region) in own.into_iter().zip(stated) {
            if let (Some(var), Some(region)) = (var, region)
                && var != region
            {
                self.rx.g.share(var, region);
                given.push(var);
            }
        }
        given
    }

    fn is_lifetime_arg(&self, a: NodeId) -> bool {
        let node = self.ast.node(a);
        matches!(node.kind, Kind::Name)
            && self.rx.k.files[self.file as usize].text[node.span.range()].starts_with('\'')
    }

    /// [`Walk::written_targs`] of method call `node`, whose written types
    /// are well formed at each.
    pub(super) fn written_method_targs(&mut self, node: NodeId, def: u32, targs: ty::List) {
        if !matches!(self.ast.node(node).kind, Kind::GenericMethodCall { .. }) {
            return;
        }
        let written = self.written_types(node);
        for &arg in &written {
            self.written_wf(arg);
        }
        self.own_arguments(node, def, targs, &written);
    }

    /// The lifetime arguments that a use `node` of an item writes: those
    /// for the impl or trait around it, then its own, which its last
    /// segment has. `None` when it writes none, but for a trait's in a
    /// qualified path ([`Walk::trait_lifetimes`]).
    fn item_lifetimes(&mut self, node: NodeId) -> Option<(Vec<Option<Rg>>, Vec<NodeId>)> {
        let (path, qualified) = match self.ast.node(node).kind {
            Kind::GenericMethodCall { method, .. } => {
                let own = self.segment_lifetimes(method);
                return (!own.is_empty()).then(|| (Vec::new(), own));
            }
            Kind::Qualified { rest, .. } => (rest, true),
            _ => (node, false),
        };
        let Kind::Path { segments, .. } = self.ast.node(path).kind else {
            return None;
        };
        let (&last, before) = self.ast.list(segments).split_last()?;
        let own = self.segment_lifetimes(NodeId::from_index(last));
        let outer = (before.iter().rev())
            .map(|&raw| self.segment_lifetimes(NodeId::from_index(raw)))
            .find(|written| !written.is_empty())
            .unwrap_or_default();
        if own.is_empty() && outer.is_empty() {
            return None;
        }
        if qualified {
            let shared = self.trait_lifetimes(node).into_iter();
            let shared = shared.map(|r| r.map(|r| self.rx.g.shared_var(r, Shared::Blame)));
            return Some((shared.collect(), own));
        }
        let named = |&a: &NodeId| {
            let span = self.ast.node(a).span;
            &self.rx.k.files[self.file as usize].text[span.range()] != "'static"
        };
        if own.iter().chain(&outer).any(named) {
            self.aliases();
        }
        let outer = outer.into_iter().map(|a| Some(self.lifetime_arg(a)));
        Some((outer.collect(), own))
    }

    /// Method `def`'s early lifetimes at call `node` when the call writes
    /// lifetime arguments ([`Walk::written_early`]).
    pub(super) fn written_lifetimes(
        &mut self,
        node: NodeId,
        def: u32,
        early: &[bool],
    ) -> Option<Vec<Rg>> {
        if self.use_step != 0 || !matches!(self.ast.node(node).kind, Kind::GenericMethodCall { .. })
        {
            return None;
        }
        let (outer, own) = self.item_lifetimes(node)?;
        Some(self.written_early(def, early, outer, &own))
    }

    /// The lifetime arguments of path segment `segment` (none for an
    /// alias's, which are not the item's).
    fn segment_lifetimes(&self, segment: NodeId) -> Vec<NodeId> {
        match self.ast.node(segment).kind {
            Kind::Applied { args, .. } if !self.is_aliased(segment) => {
                let args = self.ast.list(args).iter().map(|&a| NodeId::from_index(a));
                args.filter(|&a| self.is_lifetime_arg(a)).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Function `def`'s early lifetimes (`early` flags all of its
    /// lifetimes) at a use that writes `own` for those it declares itself,
    /// in declaration order, and `outer` for its impl's or trait's. One
    /// without an argument is inferred.
    fn written_early(
        &mut self,
        def: u32,
        early: &[bool],
        outer: Vec<Option<Rg>>,
        own: &[NodeId],
    ) -> Vec<Rg> {
        let mut args: Vec<Option<Rg>> = vec![None; early.len()];
        for (slot, given) in args.iter_mut().zip(outer) {
            *slot = given;
        }
        for (&at, &arg) in self.rx.typed.own_early(def).iter().zip(own) {
            if let Some(slot) = args.get_mut(at as usize) {
                *slot = Some(self.lifetime_arg(arg));
            }
        }
        (args.into_iter().zip(early).filter(|&(_, &early)| early))
            .map(|(given, _)| given.unwrap_or_else(|| self.var()))
            .collect()
    }

    /// The type of unit struct or variant path `node`, whose written type
    /// arguments, the variant's or its enum's, keep their lifetimes.
    fn unit_path(&mut self, node: NodeId, variant: u32) -> RTy {
        let ty = self.node_type(node);
        let TyKind::Adt { def, .. } = self.rx.rt.kind(ty) else {
            return ty;
        };
        let args = self.path_lifetimes(node, def);
        let targs = self.fresh_targs(node);
        self.local_needs(node);
        self.written_aggregate(node, (def, variant), &args, targs)
    }

    /// Aggregate `def`'s lifetimes at path `path`: those it writes, an
    /// impl's `Self`'s, or inferred.
    pub(super) fn path_lifetimes(&mut self, path: NodeId, def: u32) -> Vec<Rg> {
        if let Some(explicit) = self.explicit_args(path) {
            return explicit.iter().map(|&a| self.explicit_direct(a)).collect();
        }
        if let Some(args) = self.self_struct_args(path, def) {
            return args;
        }
        let count = self.rx.typed.generics_of(def).0.len();
        (0..count).map(|_| self.var()).collect()
    }

    /// Aggregate `def` of lifetimes `args` and type arguments `targs`, those
    /// that path `path` writes for it (or for `member`, its own or a
    /// variant), for its enum or for an alias of it related.
    pub(super) fn written_aggregate(
        &mut self,
        path: NodeId,
        (def, member): (u32, u32),
        args: &[Rg],
        targs: ty::List,
    ) -> RTy {
        let ty = self.adt(def, args, targs);
        self.written_targs(path, def, targs);
        self.prefix_args((path, path), member, ty);
        self.aliased_args(path, ty);
        ty
    }

    /// The type that constructor pattern `pat` writes, when that names a
    /// lifetime (`S::<&'a u8>(t)`): its bindings' own. The matched value's,
    /// `own`, is a subtype (rustc's ascription of a pattern).
    pub(super) fn written_pattern(&mut self, pat: NodeId, own: RTy) -> Option<RTy> {
        let path = match self.ast.node(pat).kind {
            Kind::Pattern {
                path: Some(path), ..
            }
            | Kind::StructPattern { path, .. } => path,
            _ => pat,
        };
        if !self.writes_lifetime(path) {
            return None;
        }
        let TyKind::Adt { def, .. } = self.rx.rt.kind(own) else {
            return None;
        };
        let g = &mut self.rx.g;
        let fresh = self.rx.rt.freshen(own, &mut || g.var());
        let TyKind::Adt { targs, .. } = self.rx.rt.kind(fresh) else {
            return None;
        };
        let args = self.path_lifetimes(path, def);
        let written = std::mem::take(&mut self.written);
        let user = self.written_aggregate(path, (def, def), &args, targs);
        self.written = written;
        self.rx.relate(own, user, Variance::Co, pat.index());
        Some(user)
    }

    pub(super) fn explicit_direct(&mut self, arg: NodeId) -> Rg {
        let k = self.rx.k;
        let text = &k.files[self.file as usize].text;
        let span = self.ast.node(arg).span;
        match &text[span.range()] {
            "'static" => STATIC,
            "'_" => self.var(),
            _ => {
                let def = self.rx.typed.ref_of(self.file, arg, Ns::Lifetime);
                match def.and_then(|def| self.universal_of(def)) {
                    Some(index) => graph::universal(index as u32),
                    None => self.var(),
                }
            }
        }
    }
}
