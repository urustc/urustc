//! The user `Self` type and written trait arguments of value paths
//! (rustc's `UserSelfTy` and user type annotations).
//!
//! A value path to an item states parts of its arguments that inference
//! must keep exactly: a qualified path's written type (`<&'a u8 as
//! Tr>::f`, `<W<'a>>::h`), the enclosing impl's `Self` for a path rooted at
//! `Self` in a member of that impl (`Self::h`, `Self(..)`, `Self::V(..)`,
//! `Self { .. }`, the impl's lifetimes being the body's universals), the
//! type arguments written on a trait segment (`Tr::<&'a u8>::f`, `<Q as
//! Tr<&'a u8>>::f`) and on a type-relative prefix (`V::<&'a u8>::h`,
//! `W::<'a>::f`). Each is related invariantly to the part the use's
//! arguments make, at the path.

use super::{Walk, map_region, names_lifetime};
use crate::names::{DefKind, node_key};
use crate::regions::graph::{self, Rg, STATIC};
use crate::regions::relate::Variance;
use crate::regions::rty::{self, RTy};
use crate::syntax::{Kind, NodeId};
use crate::types::ty::{self, Region, TyKind};

impl Walk<'_, '_> {
    /// Relates the user `Self` type and written trait or prefix arguments
    /// of value path `node` to item `def` used under early regions `full`
    /// and type arguments `targs`, at `site` (the path, or the body block
    /// for an associated constant's use).
    pub(super) fn user_types(
        &mut self,
        (node, site): (NodeId, NodeId),
        def: u32,
        full: &[Rg],
        targs: ty::List,
    ) {
        let user = match self.ast.node(node).kind {
            Kind::Qualified { ty, .. } if self.names_region(ty) => Some(self.annotation(ty, 0)),
            Kind::Qualified { .. } => None,
            _ if self.rooted_at_self(node) => self.impl_self(),
            _ => match self.aliased_segment(node) {
                Some(segment) => Some(self.annotation(segment, 0)),
                None => self.projected_self(node, def),
            },
        };
        // The `Self` the arguments make, only when something relates it.
        let prefixed = self.applied_prefix(node).is_some();
        let actual = match user.is_some() || prefixed {
            true => self.path_self(def, full, targs),
            false => None,
        };
        if let (Some(user), Some(actual)) = (user, actual) {
            let user = self.rx.rt.fill(user, actual);
            match self.rx.k.defs[def as usize].kind {
                DefKind::Const => self.constant_self((node, site), def, actual, user),
                _ => self.rx.relate(actual, user, Variance::Inv, site.index()),
            }
        }
        self.trait_segment_args((node, site), def, targs);
        if let Some(actual) = actual
            && prefixed
        {
            self.prefix_args((node, site), def, actual);
        }
    }

    /// The `Self` of path `node` to trait member `def` that names it by an
    /// associated type of a parameter (`T::Out::f`): the projection of the
    /// trait the parameter's bounds state, at their lifetimes.
    fn projected_self(&mut self, node: NodeId, def: u32) -> Option<RTy> {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return None;
        };
        let typed = self.rx.typed;
        if self.ast.list(segments).len() < 3 || !typed.traits.member_of.contains_key(&def) {
            return None;
        }
        let key = node_key(self.file, node.index());
        let targs = match typed.const_uses.get(&key) {
            Some(&(_, args)) => args,
            None => match typed
                .types
                .kind(super::super::node_type(typed, self.file, node)?)
            {
                TyKind::FnItem { targs, .. } => targs,
                _ => return None,
            },
        };
        let &of = typed.types.list(targs).first()?;
        if !matches!(typed.types.kind(of), TyKind::Projection { .. }) {
            return None;
        }
        // Keep universal lifetimes that belong to this body's originating
        // numbering owner (`self.owner`) and `'static`, while freshening
        // regions from foreign numbering units, higher-ranked binders
        // (`K: for<'b> ZeroMapKV<'b>` in `K::Container::f`), or inference.
        let owner_universals = self.projected_self_universals(of);
        let g = &mut self.rx.g;
        let user = self
            .rx
            .rt
            .import(&typed.types, of, &mut |r, depth| match r.as_bound() {
                Some((d, index))
                    if d == depth
                        && d < crate::types::quantified::QDEPTH
                        && index < owner_universals =>
                {
                    rty::region(graph::universal(index))
                }
                Some((d, _)) if d >= depth => rty::region(g.var()),
                Some(_) => r,
                None if r == Region::STATIC => Region::STATIC,
                None => rty::region(g.var()),
            });
        Some(match self.rx.k.defs[def as usize].kind {
            DefKind::Const => user,
            _ => self.alias_universals(user),
        })
    }

    /// The universal lifetime count owned by `self.owner`'s numbering unit
    /// when projection `of` belongs to that unit, or `0` if this body has no
    /// generic owner or `of`'s subject parameter belongs to another item.
    fn projected_self_universals(&self, of: ty::TyId) -> u32 {
        let Some(owner) = self.owner else {
            return 0;
        };
        let typed = self.rx.typed;
        if let TyKind::Projection { targs, .. } = typed.types.kind(of)
            && let Some(&subject) = typed.types.list(targs).first()
            && let TyKind::Param { def: param_def, .. } = typed.types.kind(subject)
            && !typed.params_of(owner).iter().any(|p| p.def == param_def)
        {
            return 0;
        }
        match self.rx.k.defs[owner as usize].kind {
            DefKind::Function => {
                (typed.generics_of(owner).0.len() as u32).min(self.rx.g.universals)
            }
            _ => self.rx.g.universals,
        }
    }

    /// Relates the user `Self` type `user` of a use of constant
    /// `def` to `actual`: an inherent impl's aggregate has the
    /// lifetimes it is given at `site`, but a type argument, as a trait's
    /// `Self`, is the type it is given, as a function's is.
    fn constant_self(&mut self, (node, site): (NodeId, NodeId), def: u32, actual: RTy, user: RTy) {
        if !self.rx.typed.traits.member_of.contains_key(&def)
            && let TyKind::Adt {
                def: own,
                args,
                targs,
            } = self.rx.rt.kind(actual)
            && let TyKind::Adt {
                def: given,
                args: user_args,
                targs: user_targs,
            } = self.rx.rt.kind(user)
            && own == given
        {
            let (have, given) = (self.rx.region_args(args), self.rx.region_args(user_args));
            for (own, given) in have.into_iter().zip(given) {
                self.require(own, given, site);
                self.require(given, own, site);
            }
            let types = self.rx.rt.list(targs).to_vec();
            let given = self.rx.rt.list(user_targs).to_vec();
            for (own, given) in types.into_iter().zip(given) {
                self.constant_argument((node, site), own, given);
            }
            return;
        }
        self.constant_argument((node, site), actual, user);
    }

    /// Relates type argument `item` of the use at `node` of a constant to
    /// the type `user` it is given: that type at the path, as a function's
    /// is, else equal to it at `site`.
    fn constant_argument(&mut self, (node, site): (NodeId, NodeId), item: RTy, user: RTy) {
        match site == node {
            true => drop(self.give_argument(node, item, user)),
            false => self.rx.relate(item, user, Variance::Inv, site.index()),
        }
    }

    /// The segment of path `node` that is a type alias with written
    /// arguments, the item itself or what it is a member of, when those
    /// name a lifetime.
    fn aliased_segment(&self, node: NodeId) -> Option<NodeId> {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return None;
        };
        let last = self.ast.list(segments).iter().rev().take(2);
        let segment = (last.map(|&raw| NodeId::from_index(raw))).find(|&s| self.is_aliased(s))?;
        let text = &self.rx.k.files[self.file as usize].text;
        names_lifetime(&text[self.ast.node(segment).span.range()]).then_some(segment)
    }

    /// Whether a segment of path `node` writes arguments with a lifetime.
    pub(super) fn writes_lifetime(&self, node: NodeId) -> bool {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return false;
        };
        let text = &self.rx.k.files[self.file as usize].text;
        self.ast.list(segments).iter().any(|&raw| {
            let segment = self.ast.node(NodeId::from_index(raw));
            matches!(segment.kind, Kind::Applied { .. })
                && names_lifetime(&text[segment.span.range()])
        })
    }

    /// Whether path segment `segment` is a type alias with written
    /// arguments, whose type type checking records there.
    pub(super) fn is_aliased(&self, segment: NodeId) -> bool {
        matches!(self.ast.node(segment).kind, Kind::Applied { .. })
            && super::super::node_type(self.rx.typed, self.file, segment).is_some()
    }

    /// Relates `ty`, the aggregate that path `node` builds, to the type of
    /// the alias it names it by.
    pub(super) fn aliased_args(&mut self, node: NodeId, ty: RTy) {
        if let Some(segment) = self.aliased_segment(node) {
            let user = self.annotation(segment, 0);
            self.rx.relate(ty, user, Variance::Inv, node.index());
        }
    }

    /// The prefix segment of path `node` when it writes generic
    /// arguments (`V::<A>::h`).
    fn applied_prefix(&self, node: NodeId) -> Option<NodeId> {
        let Kind::Path { segments, .. } = self.ast.node(node).kind else {
            return None;
        };
        let segs = self.ast.list(segments);
        let seg = NodeId::from_index(*segs.get(segs.len().checked_sub(2)?)?);
        matches!(self.ast.node(seg).kind, Kind::Applied { .. }).then_some(seg)
    }

    /// Whether type `ty` written in a path is a user type to keep: it
    /// names a lifetime or `Self`.
    fn names_region(&self, ty: NodeId) -> bool {
        let text = &self.rx.k.files[self.file as usize].text[self.ast.node(ty).span.range()];
        (names_lifetime(text) || names_self(text))
            && super::super::node_type(self.rx.typed, self.file, ty).is_some()
    }

    /// The type written at `node` for type `item` of a use, whose parts its
    /// `_` parts are: `id::<&'a _>(x)` needs `x` to be a `&'a`.
    pub(super) fn written_type(&mut self, node: NodeId, item: RTy) -> RTy {
        let user = self.annotation(node, 0);
        self.rx.rt.fill(user, item)
    }

    /// Whether path `node` starts with the `Self` keyword.
    pub(super) fn rooted_at_self(&self, node: NodeId) -> bool {
        let first = match self.ast.node(node).kind {
            Kind::Name => node,
            Kind::Path { segments, .. } => match self.ast.list(segments).first() {
                Some(&raw) => NodeId::from_index(raw),
                None => return false,
            },
            _ => return false,
        };
        let first = match self.ast.node(first).kind {
            Kind::Applied { base, .. } => base,
            _ => first,
        };
        matches!(self.ast.node(first).kind, Kind::Name)
            && &self.rx.k.files[self.file as usize].text[self.ast.node(first).span.range()]
                == "Self"
    }

    /// The `Self` type of the impl whose member this body is, its
    /// lifetimes the body's universals.
    pub(super) fn impl_self(&mut self) -> Option<RTy> {
        let typed = self.rx.typed;
        let owner = self.owner?;
        let template = match typed.inherent_headers.get(&owner) {
            Some(&header) => header,
            None => {
                let &at = typed.traits.impl_member.get(&owner)?;
                *typed
                    .types
                    .list(typed.traits.impls[at as usize].tref.targs)
                    .first()?
            }
        };
        let annotated = &mut self.annotated;
        let g = &mut self.rx.g;
        Some(self.rx.rt.import(&typed.types, template, &mut |r, d| {
            map_region(r, d, annotated, g)
        }))
    }

    /// The `Self` the use's arguments make of item `def`: a trait
    /// member's first argument, an inherent member's impl header, a
    /// constructor's aggregate.
    fn path_self(&mut self, def: u32, full: &[Rg], targs: ty::List) -> Option<RTy> {
        let typed = self.rx.typed;
        if typed.traits.member_of.contains_key(&def) {
            return self.rx.rt.list(targs).first().copied();
        }
        if typed.inherent_headers.contains_key(&def) {
            return self.header_type(def, full, targs);
        }
        if !matches!(
            self.rx.k.defs[def as usize].kind,
            DefKind::Constructor | DefKind::Variant
        ) {
            return None;
        }
        let item = self.rx.item(def);
        let map: Vec<Option<Rg>> = full.iter().map(|&r| Some(r)).collect();
        let mut opened = self.rx.rt.open(item.sig, &map);
        if targs != ty::List::EMPTY {
            let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
            opened = self.rx.rt.t.subst(
                opened,
                ty::Subst {
                    regions: None,
                    types: &items,
                },
            );
        }
        match self.rx.rt.kind(opened) {
            TyKind::Function { result, .. } => Some(result),
            _ => None,
        }
    }

    /// Relates the type arguments written on the trait segment of a trait
    /// member path (`Tr::<&'a u8>::f`, `<Q as Tr<&'a u8>>::f`) to the
    /// trait's arguments of the use, a written lifetime the alias of the
    /// body's universal.
    fn trait_segment_args(&mut self, (node, site): (NodeId, NodeId), def: u32, targs: ty::List) {
        let typed = self.rx.typed;
        if !typed.traits.member_of.contains_key(&def) {
            return;
        }
        let segment = match self.ast.node(node).kind {
            Kind::Qualified {
                trait_path: Some(path),
                ..
            } => match self.ast.node(path).kind {
                Kind::Path { segments, .. } => self
                    .ast
                    .list(segments)
                    .last()
                    .map(|&raw| NodeId::from_index(raw)),
                _ => Some(path),
            },
            Kind::Path { .. } => typed
                .trait_segments
                .get(&node_key(self.file, node.index()))
                .map(|&raw| NodeId::from_index(raw)),
            _ => None,
        };
        let Some(Kind::Applied { args, .. }) = segment.map(|s| self.ast.node(s).kind) else {
            return;
        };
        let text = &self.rx.k.files[self.file as usize].text;
        let written: Vec<NodeId> = self
            .ast
            .list(args)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .filter(|&a| !text[self.ast.node(a).span.range()].starts_with('\''))
            .collect();
        let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
        for (at, arg) in written.into_iter().enumerate() {
            if let Some(&item) = items.get(1 + at)
                && self.names_region(arg)
            {
                let user = self.written_type(arg, item);
                match self.rx.k.defs[def as usize].kind {
                    DefKind::Const => self.constant_argument((node, site), item, user),
                    _ => {
                        let user = self.alias_universals(user);
                        self.rx.relate(item, user, Variance::Inv, site.index());
                    }
                }
            }
        }
    }

    /// Relates the arguments written on a type-relative path's prefix
    /// segment naming aggregate `actual`'s definition (`V::<&'a u8>::h`,
    /// `W::<'a>::f`) to `actual`'s: its type arguments, and for a trait
    /// member or a constant its lifetimes (an inherent function's are its
    /// impl's early arguments already; a constant's are fresh).
    pub(super) fn prefix_args(&mut self, (node, site): (NodeId, NodeId), def: u32, actual: RTy) {
        let Some(seg) = self.applied_prefix(node) else {
            return;
        };
        if self.is_aliased(seg) {
            return;
        }
        let Kind::Applied { base, args, .. } = self.ast.node(seg).kind else {
            return;
        };
        let TyKind::Adt {
            def: adt,
            args: regions,
            targs,
        } = self.rx.rt.kind(actual)
        else {
            return;
        };
        let k = self.rx.k;
        let text = &k.files[self.file as usize].text;
        if !matches!(self.ast.node(base).kind, Kind::Name)
            || k.names.get(k.defs[adt as usize].name) != &text[self.ast.node(base).span.range()]
        {
            return;
        }
        let written: Vec<NodeId> = self
            .ast
            .list(args)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        let (lifetimes, types): (Vec<NodeId>, Vec<NodeId>) = written
            .into_iter()
            .partition(|&a| text[self.ast.node(a).span.range()].starts_with('\''));
        let items: Vec<RTy> = self.rx.rt.list(targs).to_vec();
        for (at, arg) in types.into_iter().enumerate() {
            if let Some(&item) = items.get(at)
                && self.names_region(arg)
            {
                let user = self.written_type(arg, item);
                // (As a function's: [`Walk::constant_self`].)
                match self.rx.k.defs[def as usize].kind {
                    DefKind::Const => self.constant_argument((node, site), item, user),
                    _ => self.rx.relate(item, user, Variance::Inv, site.index()),
                }
            }
        }
        if !self.rx.typed.traits.member_of.contains_key(&def)
            && self.rx.k.defs[def as usize].kind != DefKind::Const
        {
            return;
        }
        let have = self.rx.region_args(regions);
        if have.len() != lifetimes.len() {
            return;
        }
        for (&rg, arg) in have.iter().zip(lifetimes) {
            let written = self.explicit_direct(arg);
            if written != STATIC || rg != STATIC {
                self.require(rg, written, site);
                self.require(written, rg, site);
            }
        }
    }

    /// The impl header of inherent member `def` under the use's early
    /// regions `full` and type arguments `targs`.
    pub(super) fn header_type(&mut self, def: u32, full: &[Rg], targs: ty::List) -> Option<RTy> {
        let typed = self.rx.typed;
        let &header = typed.inherent_headers.get(&def)?;
        // A written lifetime of the body's function is its universal
        // there, not the universal's alias.
        let aliases = self.aliases.clone().unwrap_or_default();
        let universal = |rg: Rg| match aliases.iter().position(|&a| a == rg) {
            Some(i) => graph::universal(i as u32),
            None => rg,
        };
        let mut region = |r: Region, depth: u32| match r.as_bound() {
            Some((d, j)) if d == depth => full
                .get(j as usize)
                .map_or(r, |&rg| rty::region(universal(rg))),
            _ => r,
        };
        let mut ty = self.rx.rt.import(&typed.types, header, &mut region);
        if targs != ty::List::EMPTY {
            let items: Vec<RTy> = self.rx.rt.t.list(targs).to_vec();
            ty = self.rx.rt.t.subst(
                ty,
                ty::Subst {
                    regions: None,
                    types: &items,
                },
            );
        }
        Some(ty)
    }

    /// The region arguments of a struct expression rooted at `Self` in a
    /// member of an impl of aggregate `def`: the impl's, as the body's
    /// universals.
    pub(super) fn self_struct_args(&mut self, path: NodeId, def: u32) -> Option<Vec<Rg>> {
        if !self.rooted_at_self(path) {
            return None;
        }
        let user = self.impl_self()?;
        match self.rx.rt.kind(user) {
            TyKind::Adt { def: d, args, .. } if d == def => Some(self.rx.region_args(args)),
            _ => None,
        }
    }
}

/// Whether type text names `Self` (a word of its own).
fn names_self(text: &str) -> bool {
    let bytes = text.as_bytes();
    let ident = |b: u8| b == b'_' || b.is_ascii_alphanumeric();
    let mut at = 0;
    while let Some(off) = text[at..].find("Self") {
        let start = at + off;
        let end = start + 4;
        let before = start == 0 || !ident(bytes[start - 1]);
        let after = end == bytes.len() || !ident(bytes[end]);
        if before && after {
            return true;
        }
        at = end;
    }
    false
}
