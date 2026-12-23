//! Aggregates' inferred outlives predicates in their PA15 contracts
//! (rustc's `inferred_outlives_of`; PA26 audit 164).
//!
//! PA9 infers only the predicates between an aggregate's lifetime
//! parameters that its field references and field aggregates' region
//! arguments give directly ([`crate::types::variance`]). rustc's also
//! make each type parameter and projection among a field reference's
//! referent outlive its region (`struct W<'a, T>(&'a T)` has `T: 'a`),
//! reach the regions inside type arguments (`&'a Option<&'b u8>` has
//! `'b: 'a`), and bring a field aggregate's predicates, explicit and
//! inferred, under its arguments. A body assumes them of its inputs'
//! aggregates (implied bounds) and requires them of each aggregate it
//! names, as the explicit ones.
//!
//! As in rustc only a parameter bound counts (`&'static T` infers
//! nothing: `infer_static_outlives_requirements` is a nightly feature),
//! a region bound by a function pointer inside the field is no
//! component, and a projection naming one is skipped. Course limits: a
//! field aggregate's type predicates and a projection component are
//! taken only outside function pointers, and the trait predicates of
//! trait objects and projections (rustc's `check_explicit_predicates`
//! of their traits) are not inferred. The predicates are a monotone
//! fixed point over the aggregates, run as a worklist from the
//! aggregates their fields name ([`dependency_worklist`]): an aggregate
//! is revisited only when one its fields name changed after it.
//!
//! [`dependency_worklist`]: crate::types::variance::dependency_worklist

use super::Rx;
use super::rty::RTy;
use crate::names::FxMap;
use crate::types::Subject;
use crate::types::ty::{Region, Subst, TyKind};

/// One predicate template `subject: bound(0, index)` over an
/// aggregate's own parameters.
pub(super) type Fact = (Result<Region, RTy>, u32);

/// One aggregate during inference.
struct Node {
    def: u32,
    fields: Vec<RTy>,
    /// Its explicit predicates whose bound is a parameter.
    explicit: Vec<Fact>,
    /// The aggregates whose fields name this one, and those this one's
    /// fields name.
    users: Vec<u32>,
    uses: Vec<u32>,
    facts: Vec<Fact>,
    known: FxMap<Fact, ()>,
}

/// The parameter index of region `r` met `depth` function binders down.
fn param(r: Region, depth: u32) -> Option<u32> {
    match r.as_bound() {
        Some((d, index)) if d == depth => Some(index),
        _ => None,
    }
}

impl Rx<'_> {
    /// Each aggregate's inferred predicates (module docs) beyond those
    /// PA9 recorded, by definition.
    pub(super) fn inferred_outlives(&mut self) -> FxMap<u32, Vec<Fact>> {
        let typed = self.typed;
        let adts = &typed.adts;
        let mut index: FxMap<u32, u32> = FxMap::default();
        let mut nodes: Vec<Node> = Vec::with_capacity(adts.adts.len());
        for (at, a) in adts.adts.iter().enumerate() {
            // One without lifetime parameters has no bound to infer; an
            // instance's record (PA33: laid out for mono) is no
            // declaration.
            let TyKind::Adt { def, .. } = typed.types.kind(a.ty) else {
                continue;
            };
            if typed.generics_of(def).0.is_empty()
                || adts.of_def.get(&def).is_some_and(|&t| t != at as u32)
            {
                continue;
            }
            let mut fields = Vec::new();
            for v in a.first..a.first + a.count {
                for f in adts.variant_fields(v) {
                    fields.push(self.rt.import(&typed.types, f.ty, &mut |r, _| r));
                }
            }
            let mut explicit = Vec::new();
            for p in typed.generics_of(def).1 {
                let Some(k) = param(p.bound, 0) else {
                    continue;
                };
                let subject = match p.subject {
                    Subject::Region(r) => Ok(r),
                    Subject::Type(t) => Err(self.rt.import(&typed.types, t, &mut |r, _| r)),
                };
                explicit.push((subject, k));
            }
            index.insert(def, nodes.len() as u32);
            let known = explicit.iter().map(|&f| (f, ())).collect();
            nodes.push(Node {
                def,
                fields,
                explicit,
                users: Vec::new(),
                uses: Vec::new(),
                facts: Vec::new(),
                known,
            });
        }
        for at in 0..nodes.len() {
            let mut named = Vec::new();
            for &f in &nodes[at].fields {
                self.named_aggregates(f, &index, &mut named);
            }
            named.sort_unstable();
            named.dedup();
            for &b in &named {
                nodes[b as usize].users.push(at as u32);
            }
            nodes[at].uses = named;
        }
        let mut queue =
            crate::types::variance::dependency_worklist(nodes.len(), |at| &nodes[at].uses);
        let mut queued = vec![true; nodes.len()];
        while let Some(at) = queue.pop() {
            queued[at as usize] = false;
            if self.infer_pass(&mut nodes, &index, at) {
                for i in 0..nodes[at as usize].users.len() {
                    let user = nodes[at as usize].users[i];
                    if !queued[user as usize] {
                        queued[user as usize] = true;
                        queue.push(user);
                    }
                }
            }
        }
        nodes
            .into_iter()
            .filter(|n| !n.facts.is_empty())
            .map(|n| (n.def, n.facts))
            .collect()
    }

    /// The aggregates (by index) `ty` names.
    fn named_aggregates(&self, ty: RTy, index: &FxMap<u32, u32>, out: &mut Vec<u32>) {
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            if let TyKind::Adt { def, .. } = self.rt.kind(ty) {
                out.extend(index.get(&def).copied());
            }
            self.children(ty, 0, &mut |t, _| stack.push(t));
        }
    }

    /// Pushes `ty`'s direct component types with their binder depths
    /// (`depth` for `ty`).
    fn children(&self, ty: RTy, depth: u32, push: &mut dyn FnMut(RTy, u32)) {
        match self.rt.kind(ty) {
            TyKind::Tuple(items) => self.rt.list(items).iter().for_each(|&t| push(t, depth)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                push(elem, depth)
            }
            TyKind::Pointer { pointee, .. } => push(pointee, depth),
            TyKind::Reference { referent, .. } => push(referent, depth),
            TyKind::Function { params, result, .. } => {
                self.rt
                    .list(params)
                    .iter()
                    .for_each(|&t| push(t, depth + 1));
                push(result, depth + 1);
            }
            TyKind::Adt { targs, .. }
            | TyKind::FnItem { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. } => {
                self.rt.list(targs).iter().for_each(|&t| push(t, depth))
            }
            // An object's arguments lie under its binder.
            TyKind::Dynamic { shape, targs, .. } => {
                let inner = depth + self.rt.t.object_level(self.rt.list(shape));
                self.rt.list(targs).iter().for_each(|&t| push(t, inner))
            }
            _ => {}
        }
    }

    /// One aggregate's predicates from its fields under the current
    /// values (rustc's `insert_required_predicates_to_be_wf`); whether
    /// any were added.
    fn infer_pass(&mut self, nodes: &mut [Node], index: &FxMap<u32, u32>, at: u32) -> bool {
        let mut found: Vec<Fact> = Vec::new();
        let mut stack: Vec<(RTy, u32)> =
            nodes[at as usize].fields.iter().map(|&t| (t, 0)).collect();
        while let Some((ty, depth)) = stack.pop() {
            match self.rt.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if let Some(k) = param(region, depth) {
                        self.fact_components(referent, depth, k, &mut found);
                    }
                }
                TyKind::Adt { def, args, targs } => {
                    if let Some(&b) = index.get(&def) {
                        let regions: Vec<Region> = self
                            .rt
                            .list(args)
                            .iter()
                            .map(|&raw| Region::from_raw(raw))
                            .collect();
                        let node = &nodes[b as usize];
                        let preds: Vec<Fact> =
                            node.explicit.iter().chain(&node.facts).copied().collect();
                        self.applied_facts(&preds, (&regions, targs), depth, &mut found);
                    }
                }
                _ => {}
            }
            self.children(ty, depth, &mut |t, d| stack.push((t, d)));
        }
        let node = &mut nodes[at as usize];
        let before = node.facts.len();
        for fact in found {
            if node.known.insert(fact, ()).is_none() {
                node.facts.push(fact);
            }
        }
        node.facts.len() != before
    }

    /// Pushes a field aggregate's predicates `preds` under its arguments
    /// (`depth` binders down) as facts of the enclosing aggregate.
    fn applied_facts(
        &mut self,
        preds: &[Fact],
        (regions, targs): (&[Region], crate::types::ty::List),
        depth: u32,
        out: &mut Vec<Fact>,
    ) {
        for &(subject, bound) in preds {
            let Some(k) = regions.get(bound as usize).and_then(|&r| param(r, depth)) else {
                continue;
            };
            match subject {
                Ok(r) => {
                    let r = r
                        .as_bound()
                        .filter(|&(d, _)| d == 0)
                        .and_then(|(_, j)| regions.get(j as usize).copied());
                    if let Some(j) = r.and_then(|r| param(r, depth))
                        && j != k
                    {
                        out.push((Ok(Region::bound(0, j)), k));
                    }
                }
                Err(t) if depth == 0 => {
                    let items: Vec<RTy> = self.rt.list(targs).to_vec();
                    let t = self.rt.t.subst(
                        t,
                        Subst {
                            regions: Some(regions),
                            types: &items,
                        },
                    );
                    self.fact_components(t, 0, k, out);
                }
                Err(_) => {}
            }
        }
    }

    /// Pushes `ty: bound(0, k)`'s outlives components (`ty` met `depth`
    /// binders down) as facts (rustc's `insert_outlives_predicate`).
    fn fact_components(&self, ty: RTy, depth: u32, k: u32, out: &mut Vec<Fact>) {
        let mut stack = vec![(ty, depth)];
        let region = |r: Region, d: u32, out: &mut Vec<Fact>| {
            if let Some(j) = param(r, d)
                && j != k
            {
                out.push((Ok(Region::bound(0, j)), k));
            }
        };
        while let Some((ty, d)) = stack.pop() {
            match self.rt.kind(ty) {
                TyKind::Param { .. } => out.push((Err(ty), k)),
                TyKind::Projection { .. } => {
                    if d == 0 && !self.names_binder(ty) {
                        out.push((Err(ty), k));
                    }
                    continue;
                }
                TyKind::Reference { region: r, .. } => region(r, d, out),
                TyKind::Dynamic {
                    shape,
                    region: r,
                    args,
                    ..
                } => {
                    region(r, d, out);
                    let inner = d + self.rt.t.object_level(self.rt.list(shape));
                    self.rt
                        .list(args)
                        .iter()
                        .for_each(|&raw| region(Region::from_raw(raw), inner, out));
                }
                TyKind::Adt { args, .. }
                | TyKind::Opaque { args, .. }
                | TyKind::Closure { args, .. } => {
                    self.rt
                        .list(args)
                        .iter()
                        .for_each(|&raw| region(Region::from_raw(raw), d, out));
                }
                _ => {}
            }
            self.children(ty, d, &mut |t, d| stack.push((t, d)));
        }
    }

    /// Whether `ty` (at the aggregate's level) names a region bound
    /// outside it other than the aggregate's parameters (rustc's escaping
    /// bound variables).
    fn names_binder(&self, ty: RTy) -> bool {
        let mut found = false;
        self.rt.visit(ty, 0, &mut |r, depth| {
            found |= r.as_bound().is_some_and(|(d, _)| d > depth);
        });
        found
    }
}
