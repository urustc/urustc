//! Hidden regions of opaque results: a defining body's view of its
//! `impl Trait` result is the hidden type, whose regions are fresh
//! variables ([`Rx::function_body`]). Each must equal one of its opaque
//! type's captured lifetimes or `'static` (rustc's member constraints):
//! once the body's requirements hold, [`Graph::choose`] picks the least
//! permitted choice per variable, and a variable without one is the
//! declaration's error, at its `impl` type.

use super::graph::{self, Rg, STATIC};
use super::rty::{self, RTy, Src};
use super::{CheckScratch, LIMIT, Rx};
use crate::syntax::NodeId;
use crate::types::RNode;
use crate::types::ty::{List, Region, TyId, TyKind};
use crate::types::{FnRecord, TResult, TypeError};

const NO_CHOICE: &str = "hidden lifetime has no unique permitted choice";

impl Rx<'_> {
    /// The declared result of defining body `f` and its normal form there,
    /// each opaque type it defines replaced by its hidden type. An `async
    /// fn`'s body gives its written result.
    pub(super) fn declared_result(&self, f: &FnRecord) -> Option<(TyId, TyId)> {
        let typed = self.typed;
        if let Some(future) = typed.async_fns.get(&f.def) {
            return Some((future.value, future.body_value));
        }
        let result = |signature| match typed.types.kind(signature) {
            TyKind::Function { result, .. } => Some(result),
            _ => None,
        };
        result(f.signature).zip(result(f.body_signature))
    }

    /// Defining body `f`'s view of its declared result: the signature's
    /// lifetimes are its universals, and any other region of a hidden
    /// type is a fresh variable.
    pub(super) fn defining_result(&mut self, f: &FnRecord) -> RTy {
        match self.declared_result(f) {
            Some((declared, view)) => self.defining_part(declared, view, 0),
            None => self.rt.hole,
        }
    }

    /// [`Self::defining_result`] of the part `view` of the body's view
    /// `declared` declares, through the types
    /// [`crate::types::Body::open_opaques`] opens, `within` binders of
    /// objects.
    fn defining_part(&mut self, declared: TyId, view: TyId, within: u32) -> RTy {
        let types = &self.typed.types;
        let mut universal = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth + within => rty::region(graph::universal(index)),
            _ => r,
        };
        let kind = match (types.kind(declared), types.kind(view)) {
            _ if !types.has_opaques(declared) => {
                return self.rt.import(types, view, &mut universal);
            }
            // Another body's.
            (TyKind::Opaque { id, .. }, TyKind::Opaque { id: same, .. }) if id == same => {
                return self.rt.import(types, view, &mut universal);
            }
            // (An object's view holds it as if outside the object's binder.)
            (TyKind::Opaque { id, .. }, _) if within > 0 => {
                return self.hidden_view(self.typed.opaques.decls[id as usize].bound_hidden);
            }
            (TyKind::Tuple(ds), TyKind::Tuple(vs)) => {
                TyKind::Tuple(self.defining_parts(ds, vs, within))
            }
            (TyKind::Adt { targs: ds, .. }, TyKind::Adt { def, args, targs }) => {
                let args: Vec<u32> = (types.list(args).iter())
                    .map(|&raw| universal(Region::from_raw(raw), 0).raw())
                    .collect();
                TyKind::Adt {
                    def,
                    args: self.rt.t.intern_list(&args),
                    targs: self.defining_parts(ds, targs, within),
                }
            }
            (
                TyKind::Dynamic { targs: ds, .. },
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                },
            ) => {
                let shape = types.list(shape);
                let level = types.object_level(shape);
                let args: Vec<u32> = (types.list(args).iter())
                    .map(|&raw| universal(Region::from_raw(raw), level).raw())
                    .collect();
                TyKind::Dynamic {
                    shape: self.rt.t.intern_list(shape),
                    args: self.rt.t.intern_list(&args),
                    targs: self.defining_parts(ds, targs, within + level),
                    region: universal(region, 0),
                }
            }
            (
                TyKind::Reference { referent: d, .. },
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                },
            ) => TyKind::Reference {
                mutable,
                region: universal(region, 0),
                referent: self.defining_part(d, referent, within),
            },
            (TyKind::Pointer { pointee: d, .. }, TyKind::Pointer { mutable, pointee }) => {
                TyKind::Pointer {
                    mutable,
                    pointee: self.defining_part(d, pointee, within),
                }
            }
            (TyKind::Slice(d), TyKind::Slice(v)) => TyKind::Slice(self.defining_part(d, v, within)),
            (
                TyKind::Array { elem: d, .. } | TyKind::ArrayN { elem: d, .. },
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                },
            ) => TyKind::Array {
                elem: self.defining_part(d, elem, within),
                len_lo,
                len_hi,
            },
            (TyKind::ArrayN { elem: d, .. }, TyKind::ArrayN { elem, len }) => {
                let len = self.rt.import(types, len, &mut universal);
                let elem = self.defining_part(d, elem, within);
                return self.rt.t.array_of(elem, len);
            }
            _ => return self.hidden_view(view),
        };
        self.rt.t.intern(kind)
    }

    /// Hidden type `view` at its defining body: the signature's lifetimes
    /// are its universals, any other region a fresh variable.
    fn hidden_view(&mut self, view: TyId) -> RTy {
        let g = &mut self.g;
        // Erasure dropped the lifetime arguments of a hidden type's
        // nominal types and items (`W<'x>` is recorded as `W`).
        (self.rt.fill, self.rt.fill_adts) = (true, true);
        let hidden = (self.rt).import(
            &self.typed.types,
            view,
            &mut |r, depth| match r.as_bound() {
                Some((d, index)) if d == depth => rty::region(graph::universal(index)),
                Some(_) => r,
                None => rty::region(g.var()),
            },
        );
        (self.rt.fill, self.rt.fill_adts) = (false, false);
        hidden
    }

    fn defining_parts(&mut self, declared: List, view: List, within: u32) -> List {
        let types = &self.typed.types;
        let pairs = types.list(declared).iter().zip(types.list(view));
        let parts: Vec<RTy> = pairs
            .map(|(&d, &v)| self.defining_part(d, v, within))
            .collect();
        self.rt.t.intern_list(&parts)
    }

    /// Records the variables of each opaque result position of `f`'s
    /// declared result in `result`, its defining body's view, left to
    /// right (through tuples, as [`crate::types::Body::open_opaques`]
    /// opens them).
    pub(super) fn hidden_members(&mut self, f: &FnRecord, result: RTy) {
        let future = self.typed.async_fns.get(&f.def).map(|f| f.opaque);
        self.defined.extend(future);
        // The bounds that name a nested one equate its regions with their
        // own type's ([`Self::hidden_bound_needs`]).
        let typed = self.typed;
        let mut open: Vec<u32> = (self.opaque_results(f, result).iter())
            .map(|r| r.0)
            .collect();
        while let Some(id) = open.pop() {
            for id in typed.nested_opaques(id) {
                let hidden = typed.opaques.decls[id as usize].bound_hidden;
                if hidden != crate::names::NONE && !self.nested.iter().any(|n| n.0 == id) {
                    let hidden = self.hidden_view(hidden);
                    self.nested.push((id, hidden));
                    open.push(id);
                }
            }
        }
        for (id, hidden) in self.opaque_results(f, result) {
            self.defined.push(id);
            let mut slots = Vec::new();
            self.rt
                .visit(hidden, 0, &mut |region, depth| match region.as_bound() {
                    Some((d, _)) if d < depth => {}
                    _ => slots.push(rty::rg(region).unwrap_or(STATIC)),
                });
            self.slots.push((id, slots));
            let members = &mut self.members;
            self.rt.fold(Src::Own, hidden, 0, &mut |region, _| {
                if let Some(rg) = rty::rg(region)
                    && graph::is_variable(rg)
                    && !members.iter().any(|m| m.0 == rg)
                {
                    members.push((rg, id));
                }
                region
            });
        }
    }

    /// The opaque types of `f`'s declared result, left to right, each with
    /// its hidden type there in `result`, the defining body's view; then
    /// the ones nested in their bounds.
    pub(super) fn opaque_results(&self, f: &FnRecord, result: RTy) -> Vec<(u32, RTy)> {
        let parts = self.result_parts(f, result).into_iter();
        let results = parts.filter_map(|(id, r)| Some((id?, r)));
        results.chain(self.nested.iter().copied()).collect()
    }

    /// The parts of `result`, `f`'s view of its declared result, left to
    /// right: each hidden type with its opaque type, and the types that
    /// name none as written (through the types
    /// [`crate::types::Body::open_opaques`] opens).
    pub(super) fn result_parts(&self, f: &FnRecord, result: RTy) -> Vec<(Option<u32>, RTy)> {
        let types = &self.typed.types;
        let Some((declared, _)) = self.declared_result(f) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut stack = vec![(declared, result)];
        while let Some((d, r)) = stack.pop() {
            if !types.has_opaques(d) {
                out.push((None, r));
                continue;
            }
            match (types.kind(d), self.rt.kind(r)) {
                // Another body's.
                (TyKind::Opaque { id, .. }, TyKind::Opaque { id: same, .. }) if id == same => {}
                (TyKind::Opaque { id, .. }, _) => out.push((Some(id), r)),
                (TyKind::Tuple(ds), TyKind::Tuple(rs))
                | (TyKind::Adt { targs: ds, .. }, TyKind::Adt { targs: rs, .. })
                | (TyKind::Dynamic { targs: ds, .. }, TyKind::Dynamic { targs: rs, .. }) => {
                    let (ds, rs) = (types.list(ds).iter(), self.rt.list(rs).iter());
                    stack.extend(ds.copied().zip(rs.copied()).rev());
                }
                (TyKind::Reference { referent: d, .. }, TyKind::Reference { referent: r, .. })
                | (TyKind::Pointer { pointee: d, .. }, TyKind::Pointer { pointee: r, .. })
                | (TyKind::Slice(d), TyKind::Slice(r))
                | (
                    TyKind::Array { elem: d, .. } | TyKind::ArrayN { elem: d, .. },
                    TyKind::Array { elem: r, .. } | TyKind::ArrayN { elem: r, .. },
                ) => stack.push((d, r)),
                _ => {}
            }
        }
        out
    }

    /// Requires at `f`'s body what its opaque results' trait bounds need
    /// of their hidden types' regions ([`Typed::hidden_needs`]): slot `k`
    /// is the `k`-th region of the hidden type `result` holds there not
    /// bound inside it, in preorder, then those of its nested ones;
    /// `bound(0, j)` the universal `j`.
    pub(super) fn hidden_bound_needs(&mut self, f: &FnRecord, result: RTy) {
        let typed = self.typed;
        if typed.hidden_needs.is_empty() {
            return;
        }
        for (id, hidden) in self.opaque_results(f, result).into_iter().rev() {
            let Some((count, needs)) = typed.hidden_needs.get(&id) else {
                continue;
            };
            let mut slots: Vec<Rg> = Vec::new();
            let nested = (typed.nested_opaques(id).into_iter())
                .filter_map(|id| self.nested.iter().find(|n| n.0 == id))
                .map(|&(_, hidden)| hidden);
            for hidden in std::iter::once(hidden).chain(nested) {
                self.rt
                    .visit_labeled(hidden, 0, &mut |region, depth| match region.as_bound() {
                        Some((d, _)) if d < depth => {}
                        _ => slots.push(rty::rg(region).unwrap_or(STATIC)),
                    });
            }
            if slots.len() != *count as usize {
                continue;
            }
            // A proof's own variables (an impl's private
            // lifetimes) are fresh ones.
            let mut existentials: Vec<(u32, Rg)> = Vec::new();
            for &(long, short) in needs.iter() {
                for r in [long, short] {
                    if let RNode::Region(r) = r
                        && let Some(n) = r.as_var()
                        && n > crate::types::quantified::EXISTENTIAL
                        && !existentials.iter().any(|&(m, _)| m == n)
                    {
                        existentials.push((n, self.g.var()));
                    }
                }
            }
            // A generated body's value's are its walk's.
            let mut values: Vec<(Region, Rg)> = Vec::new();
            for &(long, short) in needs.iter() {
                for r in [long, short] {
                    if let RNode::Region(r) = r
                        && !values.iter().any(|v| v.0 == r)
                        && let Some(rg) =
                            self.value_region(r, f.body.1, &mut |r, _| match r.as_var() {
                                Some(k) => slots.get((k as usize).checked_sub(1)?).copied(),
                                None => None,
                            })
                    {
                        values.push((r, rg));
                    }
                }
            }
            let region = |r: Region| -> Option<Rg> {
                if r == Region::STATIC {
                    return Some(STATIC);
                }
                if let Some(&(_, rg)) = values.iter().find(|v| v.0 == r) {
                    return Some(rg);
                }
                match (r.as_var(), r.as_bound()) {
                    (Some(n), _) if n > crate::types::quantified::EXISTENTIAL => existentials
                        .iter()
                        .find(|&&(m, _)| m == n)
                        .map(|&(_, rg)| rg),
                    (Some(k), _) => slots.get((k as usize).checked_sub(1)?).copied(),
                    (_, Some((0, j))) => Some(graph::universal(j)),
                    _ => None,
                }
            };
            // What outlives a quantified bound's own region outlives
            // every region; what that region outlives is the
            // quantified check's ([`crate::types::quantified`]).
            let outlived = |r: Region| match crate::types::quantified::is_local(r) {
                true => Some(STATIC),
                false => region(r),
            };
            // A region's at the body, a type's test at the `impl`
            // type (as [`Rx::hidden_outlives`]'s).
            let decl = &typed.opaques.decls[id as usize];
            let at = if decl.source.0 == f.body.0 {
                decl.source.1
            } else {
                f.body.1
            };
            // The hidden type's closures, whose values come later.
            let own = &mut self.rt.closure_args;
            own.clear();
            rty::visit_closures(&self.rt.t, hidden, &|_| false, &mut |id, args| {
                own.insert(id, args);
            });
            let (mut pairs, from) = (Vec::new(), self.g.edges.len() as u32);
            for &(long, short) in needs {
                match (long, short) {
                    (RNode::Held(t), RNode::Region(b)) => {
                        if let Some(b) = outlived(b) {
                            let ty = self.held_type(t, &mut |r, rx| {
                                region(r)
                                    .or_else(|| rx.value_region(r, f.body.1, &mut |r, _| region(r)))
                            });
                            self.outlives(ty, b, &mut pairs);
                        }
                    }
                    (RNode::Region(a), RNode::Region(b)) => {
                        if let (Some(a), Some(b)) = (region(a), outlived(b)) {
                            self.g.require(a, b, f.body.1);
                        }
                    }
                    (RNode::Param(t), RNode::Region(b)) => {
                        if let Some(b) = outlived(b) {
                            let ty = self.rt.import(&typed.types, t, &mut |r, depth| match r
                                .as_bound()
                            {
                                Some((d, index)) if d == depth => {
                                    rty::region(graph::universal(index))
                                }
                                _ => r,
                            });
                            self.outlives(ty, b, &mut pairs);
                        }
                    }
                    _ => {}
                }
                for (long, short) in pairs.drain(..) {
                    self.g.require(long, short, at);
                }
            }
            self.rt.closure_args.clear();
            self.g.stated.push((from, self.g.edges.len() as u32, at));
        }
    }

    /// Checks the recorded hidden regions' choices once the requirements
    /// of the body at `source` hold.
    pub(super) fn check_members(
        &mut self,
        source: (u32, u32),
        scratch: &mut CheckScratch,
    ) -> TResult<()> {
        if self.members.is_empty() {
            self.state_slots(&[]);
            return Ok(());
        }
        let typed = self.typed;
        // Each opaque type's choices: its captured lifetimes (the
        // owner's universals) and `'static`.
        let choices: Vec<Vec<Rg>> = self
            .members
            .iter()
            .map(|&(_, id)| {
                let TyKind::Opaque { args, .. } =
                    typed.types.kind(typed.opaques.decls[id as usize].app)
                else {
                    unreachable!("an opaque application");
                };
                let captured = typed.types.list(args).iter().filter_map(|&raw| {
                    match Region::from_raw(raw).as_bound() {
                        Some((0, index)) => Some(graph::universal(index)),
                        _ => None,
                    }
                });
                captured.chain([STATIC]).collect()
            })
            .collect();
        let members: Vec<(Rg, &[Rg])> = self
            .members
            .iter()
            .zip(&choices)
            .map(|(m, c)| (m.0, &c[..]))
            .collect();
        let at = match self.g.choose(&members, scratch) {
            Ok(least) => {
                let chosen: Vec<(Rg, Rg)> = (members.iter().zip(least))
                    .map(|(m, at)| (m.0, m.1[at]))
                    .collect();
                self.state_slots(&chosen);
                return Ok(());
            }
            Err(failed) => failed.unwrap_or(usize::MAX),
        };
        let ((file, node), message) = match self.members.get(at) {
            Some(&(_, id)) => (typed.opaques.decls[id as usize].source, NO_CHOICE),
            None => (source, LIMIT),
        };
        let span = self.k.files[file as usize]
            .ast
            .node(NodeId::from_index(node))
            .span;
        Err(TypeError::new(file, span.lo, message))
    }

    /// States the checked body's hidden regions over its owner's
    /// lifetimes, variables by their choices in `chosen`
    /// ([`super::published`]); an `async fn`'s own future is its
    /// parameters'.
    fn state_slots(&mut self, chosen: &[(Rg, Rg)]) {
        for (id, slots) in std::mem::take(&mut self.slots) {
            let regions: Option<Vec<Region>> = (slots.into_iter())
                .map(|rg| {
                    let rg = (chosen.iter().find(|c| c.0 == rg)).map_or(rg, |c| c.1);
                    match rg == STATIC {
                        true => Some(Region::STATIC),
                        false => graph::universal_index(rg).map(|k| Region::bound(0, k)),
                    }
                })
                .collect();
            if let Some(regions) = regions {
                self.chosen.push((id, regions));
            }
        }
    }
}
