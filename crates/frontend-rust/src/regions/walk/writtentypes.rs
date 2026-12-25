//! What a closure's written types leave out of their lifetimes, read
//! through aliases by the parts of their targets.
//!
//! Type checking resolves a `_` to the type it met, whose lifetimes it
//! states as that value's or as `'static`; rustc's borrow check infers
//! them, so each is a fresh variable here. An elided lifetime of an input
//! is the closure's own late-bound one ([`Walk::elided_regions`]).

use super::Walk;
use crate::names::{DefKind, FxMap, NONE, Ns};
use crate::regions::graph::Rg;
use crate::regions::rty::{self, RTy};
use crate::syntax::{Kind, NodeId, TyFlavor};
use crate::types::ty::{Region, TyId, TyKind, Types};

/// How deep written types are read.
const DEPTH: u32 = 64;

/// The parts of an alias's target already read, by the target's: a
/// parameter is one type wherever it stands.
type Read = FxMap<TyId, RTy>;

impl Walk<'_, '_> {
    /// `ty` with each item lifetime, `'static` among them (`|| { if c {
    /// return "a"; } s.as_str() }`), and each missing aggregate lifetime
    /// argument (an unannotated struct expression inside a closure), a fresh
    /// inferred variable.
    pub(super) fn fresh_universals(&mut self, ty: RTy) -> RTy {
        let inferred = &mut self.inferred;
        let g = &mut self.rx.g;
        let fill_adts = std::mem::replace(&mut self.rx.rt.fill_adts, true);
        let ty = self.rx.rt.fold(rty::Src::Own, ty, 0, &mut |r, _| {
            if r == Region::AUTOREF {
                let v = g.var();
                inferred.insert(v, ());
                return rty::region(v);
            }
            match rty::rg(r) {
                Some(rg) if rg == crate::regions::graph::STATIC || super::is_universal(rg) => {
                    let v = g.var();
                    inferred.insert(v, ());
                    rty::region(v)
                }
                _ => r,
            }
        });
        self.rx.rt.fill_adts = fill_adts;
        ty
    }

    /// Type `ty` of annotation `node` with the item lifetimes of its `_`
    /// parts fresh ([`Walk::fresh_universals`]): rustc infers them
    /// (`|pair: (&T, _)|` called with `(x, y)` relates `y` at the call,
    /// `inherited-input-regions/late-private-unrelated-result`).
    pub(super) fn fresh_holes(&mut self, node: NodeId, ty: RTy, depth: u32) -> RTy {
        if depth > DEPTH {
            return ty;
        }
        let nodes = |list| (self.ast.list(list).iter()).map(|&raw| NodeId::from_index(raw));
        let written: Vec<NodeId> = match self.ast.node(node).kind {
            Kind::InferType => return self.fresh_universals(ty),
            Kind::Group(inner) => return self.fresh_holes(inner, ty, depth + 1),
            Kind::Path { .. } | Kind::Applied { .. } => {
                return self.fresh_argument_holes(node, ty, depth);
            }
            Kind::Type { flavor, children } => match flavor {
                TyFlavor::Tuple => nodes(children).collect(),
                TyFlavor::Slice | TyFlavor::Array => nodes(children).take(1).collect(),
                TyFlavor::Ref
                | TyFlavor::RefMut
                | TyFlavor::PointerConst
                | TyFlavor::PointerMut => nodes(children).next_back().into_iter().collect(),
                _ => return ty,
            },
            _ => return ty,
        };
        self.fresh_parts(ty, written.len(), |walk, at, part| {
            walk.fresh_holes(written[at], part, depth + 1)
        })
    }

    /// [`Walk::fresh_holes`] of a path annotation: the holes of its written
    /// type arguments (`row: &mut Vec<_>` pushed a `ValidIdx<'id>` takes the
    /// element's lifetime from the body, not the function's lifetime of the
    /// index type checking left there), an alias's where its target names
    /// them.
    fn fresh_argument_holes(&mut self, node: NodeId, ty: RTy, depth: u32) -> RTy {
        let typed = self.rx.typed;
        let mut names = vec![node];
        if let Kind::Path { segments, .. } = self.ast.node(node).kind {
            names.extend((self.ast.list(segments).last()).map(|&raw| NodeId::from_index(raw)));
        }
        if let Kind::Applied { base, .. } = self.ast.node(names[names.len() - 1]).kind {
            names.push(base);
        }
        let named = (names.iter()).find_map(|&n| typed.ref_of(self.file, n, Ns::Type));
        let Some(named) = named else {
            return ty;
        };
        let (_, written) = self.written_arguments(node);
        if (written.iter()).any(|&a| matches!(self.ast.node(a).kind, Kind::Constraint { .. })) {
            return ty;
        }
        if self.rx.k.defs[named as usize].kind == DefKind::Alias {
            let (target, given) = self.alias_arguments(named, written);
            return self.fresh_target(target, ty, &given, (depth + 1, &mut Read::default()));
        }
        match self.rx.rt.kind(ty) {
            TyKind::Adt { def, .. } if def == named => {
                self.fresh_parts(ty, written.len(), |walk, at, part| {
                    walk.fresh_holes(written[at], part, depth + 1)
                })
            }
            _ => ty,
        }
    }

    /// Type `ty` of an alias's `target`, or of a part of it, with the holes
    /// of the arguments `given` for the alias's parameters fresh: for
    /// `|v: View<_>|` of `type View<'a, T> = Row<&'a mut T>`, the lifetimes
    /// of what `&mut` refers to. A normal form does not tell its arguments.
    fn fresh_target(
        &mut self,
        target: TyId,
        ty: RTy,
        given: &[(TyId, NodeId)],
        (depth, read): (u32, &mut Read),
    ) -> RTy {
        let types = &self.rx.typed.types;
        if depth > DEPTH || !types.has_params(target) {
            return ty;
        }
        if let Some(&fresh) = read.get(&target) {
            return fresh;
        }
        let fresh = match given.iter().find(|&&(term, _)| term == target) {
            Some(&(_, node)) => self.fresh_holes(node, ty, depth + 1),
            None if alike(types.kind(target), self.rx.rt.kind(ty)) => {
                let targets = parts(types, target);
                self.fresh_parts(ty, targets.len(), |walk, at, part| {
                    walk.fresh_target(targets[at], part, given, (depth + 1, &mut *read))
                })
            }
            None => ty,
        };
        read.insert(target, fresh);
        fresh
    }

    /// The lifetime arguments written on path `node`'s last segment, then
    /// its type and const arguments.
    pub(super) fn written_arguments(&self, node: NodeId) -> (Vec<NodeId>, Vec<NodeId>) {
        let last = match self.ast.node(node).kind {
            Kind::Path { segments, .. } => self.ast.list(segments).last().copied(),
            _ => Some(node.index()),
        };
        let written = match last.map(|raw| self.ast.node(NodeId::from_index(raw)).kind) {
            Some(Kind::Applied {
                args, paren: false, ..
            }) => self.ast.list(args),
            _ => &[],
        };
        let text = &self.rx.k.files[self.file as usize].text;
        (written.iter().map(|&a| NodeId::from_index(a)))
            .partition(|&a| text[self.ast.node(a).span.range()].starts_with('\''))
    }

    /// The target of alias `def`, and which of its parameters the type and
    /// const arguments `written` are for.
    fn alias_arguments(&self, def: u32, written: Vec<NodeId>) -> (TyId, Vec<(TyId, NodeId)>) {
        let typed = self.rx.typed;
        let terms = typed.params_of(def).iter().map(|p| p.term);
        (typed.def_ty[def as usize], terms.zip(written).collect())
    }

    /// [`Walk::elided_regions`] of path annotation `node` naming alias
    /// `def`: the lifetime arguments it leaves out (`|v: Shared<u32>|` of
    /// `type Shared<'a, T> = &'a T`) or writes `'_`, where the target names
    /// them, and those of its type arguments.
    pub(super) fn alias_elided(
        &self,
        (node, def): (NodeId, u32),
        ty: RTy,
        out: &mut Vec<(Rg, u32, Rg)>,
        depth: u32,
    ) {
        let (lifetimes, written) = self.written_arguments(node);
        let (target, given) = self.alias_arguments(def, written);
        let hidden = |at: u32| match lifetimes.get(at as usize) {
            Some(&written) => self.anonymous(written),
            None => lifetimes.is_empty(),
        };
        // The first region met for each lifetime: every other is that one.
        let mut first: FxMap<u32, Rg> = FxMap::default();
        let types = &self.rx.typed.types;
        let mut read: FxMap<(TyId, RTy), ()> = FxMap::default();
        let mut stack = vec![(target, ty)];
        while let Some((target, ty)) = stack.pop() {
            let states = types.has_regions(target) || types.has_params(target);
            if !states || read.insert((target, ty), ()).is_some() {
                continue;
            }
            if let Some(&(_, written)) = given.iter().find(|&&(term, _)| term == target) {
                self.elided_regions(written, ty, out, depth + 1);
                continue;
            }
            let own = self.rx.rt.kind(ty);
            let mut push = |stated: Region, region: Region, at: u32| {
                if let Some((0, stated)) = stated.as_bound()
                    && hidden(stated)
                    && let Some(rg) = rty::rg(region)
                    && !super::is_universal(rg)
                {
                    let same = *first.entry(stated).or_insert(rg);
                    out.push((rg, at, if same == rg { NONE } else { same }));
                }
            };
            match (types.kind(target), own) {
                (
                    TyKind::Reference { region: stated, .. },
                    TyKind::Reference {
                        region, referent, ..
                    },
                ) => {
                    let generic = self.rx.rt.t.has_params(referent);
                    push(stated, region, if generic { node.index() } else { NONE });
                }
                (TyKind::Dynamic { region: stated, .. }, TyKind::Dynamic { region, .. }) => {
                    push(stated, region, NONE);
                }
                (TyKind::Adt { args: stated, .. }, TyKind::Adt { args, .. }) => {
                    let stated = types.list(stated).iter().map(|&r| Region::from_raw(r));
                    let own = self.rx.rt.list(args).iter().map(|&r| Region::from_raw(r));
                    stated.zip(own).for_each(|(s, r)| push(s, r, NONE));
                }
                _ => {}
            }
            if alike(types.kind(target), own) {
                let targets = parts(types, target).into_iter();
                stack.extend(targets.zip(parts(&self.rx.rt.t, ty)).rev());
            }
        }
    }

    /// `ty` with its first `count` [`parts`] as `fresh` gives them by
    /// position; `ty` itself when it has fewer.
    fn fresh_parts(
        &mut self,
        ty: RTy,
        count: usize,
        mut fresh: impl FnMut(&mut Self, usize, RTy) -> RTy,
    ) -> RTy {
        let mut items = parts(&self.rx.rt.t, ty);
        if items.len() < count || count == 0 {
            return ty;
        }
        for (at, item) in items.iter_mut().enumerate().take(count) {
            *item = fresh(self, at, *item);
        }
        let types = &mut self.rx.rt.t;
        let mut kind = types.kind(ty);
        match &mut kind {
            TyKind::Reference { referent: part, .. }
            | TyKind::Pointer { pointee: part, .. }
            | TyKind::Slice(part)
            | TyKind::Array { elem: part, .. }
            | TyKind::ArrayN { elem: part, .. } => *part = items[0],
            TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => {
                *list = types.intern_list(&items);
            }
            _ => return ty,
        }
        types.intern(kind)
    }
}

/// Whether two types are of one kind, as an alias's target and its use are
/// but where a normal form stands for a projection.
fn alike(a: TyKind, b: TyKind) -> bool {
    std::mem::discriminant(&a) == std::mem::discriminant(&b)
}

/// The types written within `ty`, in order.
fn parts(types: &Types, ty: TyId) -> Vec<TyId> {
    match types.kind(ty) {
        TyKind::Reference { referent: part, .. }
        | TyKind::Pointer { pointee: part, .. }
        | TyKind::Slice(part)
        | TyKind::Array { elem: part, .. }
        | TyKind::ArrayN { elem: part, .. } => vec![part],
        TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => types.list(list).to_vec(),
        _ => Vec::new(),
    }
}
