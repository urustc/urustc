//! Aggregate variance and inferred outlives predicates (PA15's nominal
//! facts), decided once every field type is known.
//!
//! Each lifetime parameter's variance is the greatest lower bound of its
//! uses in the field types (rustc's variance inference): a reference's
//! region and a shared referent are covariant, a `&mut` referent and a
//! `*mut` pointee invariant, a function pointer's parameters
//! contravariant, and an aggregate argument takes that aggregate's
//! parameter's variance through the context's (`xform`). Every parameter
//! starts bivariant; one still bivariant at the fixed point is unused or
//! used only recursively, an error at its aggregate. Type parameters
//! (PA18) take the same rule in a second table, used only for that
//! check, rustc's E0392 (a const parameter may be unused), and recorded
//! for PA15's relation of type arguments (PA22).
//!
//! Inferred outlives predicates follow rustc's `inferred_outlives_of`:
//! each reference `&'r T` of a field whose region is a parameter makes
//! every parameter among `T`'s outlives components outlive it, and an
//! aggregate field brings that aggregate's predicates under its
//! arguments. Both are monotone fixed points over the aggregates, run as
//! worklists: an aggregate is revisited only when one it names changed.

use super::ty::{Region, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::syntax::NodeId;

const UNUSED: &str = "nominal lifetime parameter is unused or only used recursively";
const UNUSED_TYPE: &str = "nominal type parameter is unused or only used recursively";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variance {
    Co,
    Contra,
    Inv,
    Bi,
}

impl Variance {
    /// The variance of a use of variance `inner` in a context of
    /// variance `self` (rustc's `xform`).
    pub fn xform(self, inner: Variance) -> Variance {
        match (self, inner) {
            (Variance::Inv, _) => Variance::Inv,
            (Variance::Bi, _) => Variance::Bi,
            (Variance::Co, v) => v,
            (Variance::Contra, Variance::Co) => Variance::Contra,
            (Variance::Contra, Variance::Contra) => Variance::Co,
            (Variance::Contra, v) => v,
        }
    }

    /// The greatest lower bound of two uses (`Bi` is no use).
    pub fn glb(self, other: Variance) -> Variance {
        match (self, other) {
            (Variance::Bi, v) | (v, Variance::Bi) => v,
            (a, b) if a == b => a,
            _ => Variance::Inv,
        }
    }
}

/// One aggregate during inference.
struct Node {
    def: u32,
    /// Its parameters' first index in the variance table.
    first: usize,
    count: usize,
    /// Its type and const parameters' first index in the type table, and
    /// which of them are type parameters.
    tfirst: usize,
    types: Vec<bool>,
    fields: Vec<TyId>,
    /// The aggregates whose fields name this one, and those this one's
    /// fields name.
    users: Vec<u32>,
    uses: Vec<u32>,
    /// Inferred predicates `(subject, bound)` as parameter indices.
    inferred: Vec<(u32, u32)>,
}

impl Cx<'_> {
    /// Decides every aggregate's variances and inferred predicates and
    /// rejects a bivariant parameter.
    pub fn infer_nominal(&mut self) -> TResult<()> {
        let mut nodes = self.nominal_nodes();
        if nodes.is_empty() {
            return Ok(());
        }
        let total: usize = nodes.iter().map(|n| n.count).sum();
        let mut variances = vec![Variance::Bi; total];
        let ttotal: usize = nodes.iter().map(|n| n.types.len()).sum();
        let mut tvariances = vec![Variance::Bi; ttotal];
        // A source core's `PhantomData` uses its parameter covariantly
        // (PA31 `loop171/probes/ph*`), an imported one too (its client's
        // `Location<'a>` field `PhantomData<&'a str>`); its `UnsafeCell`
        // is invariant (rustc's lang item variances): a shared borrow of
        // one writes its value.
        if self.k.no_core {
            let imported = self
                .k
                .imported
                .source_role(crate::metadata::LANG_ROLE, "phantom_data");
            for n in &nodes {
                let fixed = match n.def {
                    def if imported == Some(def)
                        || self.item_lang(def) == Some(super::traits::Lang::PhantomData) =>
                    {
                        Variance::Co
                    }
                    def if def == self.out.records.unsafe_cell => Variance::Inv,
                    _ => continue,
                };
                tvariances[n.tfirst..n.tfirst + n.types.len()].fill(fixed);
            }
        }
        let order = dependency_worklist(nodes.len(), |at| &nodes[at].uses);
        let mut queue = order.clone();
        let mut queued = vec![true; nodes.len()];
        while let Some(at) = queue.pop() {
            queued[at as usize] = false;
            if self.variance_pass(&nodes, at, (&mut variances, &mut tvariances)) {
                for &user in &nodes[at as usize].users {
                    if !queued[user as usize] {
                        queued[user as usize] = true;
                        queue.push(user);
                    }
                }
            }
        }
        for (at, n) in nodes.iter().enumerate() {
            let a = self.out.records.adts[at];
            // Its provider checked an imported aggregate's parameters.
            if a.node == crate::names::NONE {
                continue;
            }
            if variances[n.first..n.first + n.count].contains(&Variance::Bi) {
                return Err(self.error(a.file, NodeId::from_index(a.node), UNUSED));
            }
            let unused = n
                .types
                .iter()
                .enumerate()
                .any(|(i, &is_type)| is_type && tvariances[n.tfirst + i] == Variance::Bi);
            if unused
                && !self.equality_constrained(
                    n.def,
                    &n.types,
                    &tvariances[n.tfirst..n.tfirst + n.types.len()],
                )
            {
                return Err(self.error(a.file, NodeId::from_index(a.node), UNUSED_TYPE));
            }
        }
        let mut queue = order;
        let mut queued = vec![true; nodes.len()];
        while let Some(at) = queue.pop() {
            queued[at as usize] = false;
            if self.outlives_pass(&mut nodes, at) {
                for &user in &nodes[at as usize].users.clone() {
                    if !queued[user as usize] {
                        queued[user as usize] = true;
                        queue.push(user);
                    }
                }
            }
        }
        self.record_nominal(&nodes, &variances);
        for n in &nodes {
            if !n.types.is_empty() {
                let first = self.out.variances.len() as u32;
                self.out
                    .variances
                    .extend_from_slice(&tvariances[n.tfirst..n.tfirst + n.types.len()]);
                self.out
                    .type_variances
                    .insert(n.def, (first, self.out.variances.len() as u32));
            }
        }
        Ok(())
    }

    /// The aggregates in declaration order with their field types and
    /// users.
    fn nominal_nodes(&self) -> Vec<Node> {
        let types = &self.out.types;
        let mut nodes = Vec::with_capacity(self.out.records.adts.len());
        let mut first = 0;
        let mut tfirst = 0;
        for a in &self.out.records.adts {
            let TyKind::Adt { def, .. } = types.kind(a.ty) else {
                unreachable!("an aggregate type");
            };
            let count = self.out.generics_of(def).0.len();
            let tparams: Vec<bool> = self
                .out
                .params_of(def)
                .iter()
                .map(|p| matches!(types.kind(p.term), TyKind::Param { .. }))
                .collect();
            let fields = (a.first..a.first + a.count)
                .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
                .collect();
            let tcount = tparams.len();
            nodes.push(Node {
                def,
                first,
                count,
                tfirst,
                types: tparams,
                fields,
                users: Vec::new(),
                uses: Vec::new(),
                inferred: Vec::new(),
            });
            first += count;
            tfirst += tcount;
        }
        for at in 0..nodes.len() {
            let mut named = Vec::new();
            for &ty in &nodes[at].fields {
                self.named_aggregates(ty, &mut named);
            }
            named.sort_unstable();
            named.dedup();
            for &b in &named {
                nodes[b as usize].users.push(at as u32);
            }
            nodes[at].uses = named;
        }
        nodes
    }

    /// Whether aggregate `def`'s bivariant type parameters are all
    /// constrained by its equality bounds (rustc's
    /// `identify_constrained_generic_params` in
    /// `check_variances_for_type_defn`): a bound `X: Tr<Out = V>` whose
    /// inputs name only constrained parameters constrains those `V` names
    /// outside a projection, to a fixed point (alloc's `DedupSortedIter<K,
    /// V, I> where I: Iterator<Item = (K, V)>`). Its bounds are read only
    /// for an aggregate that would otherwise be rejected.
    fn equality_constrained(
        &mut self,
        def: u32,
        is_type: &[bool],
        tvariances: &[Variance],
    ) -> bool {
        let params: Vec<TyId> = self.out.params_of(def).iter().map(|p| p.term).collect();
        let mut constrained: Vec<bool> = tvariances
            .iter()
            .zip(is_type)
            .map(|(&v, &t)| !t || v != Variance::Bi)
            .collect();
        let mut equalities = Vec::new();
        for r in self.aggregate_trait_preds(def) {
            let targs = self.out.types.list(r.targs);
            if self.out.traits.is_equality(r.def) && !targs.is_empty() {
                equalities.push(targs.to_vec());
            }
        }
        let types = &self.out.types;
        let position = |ty: TyId| params.iter().position(|&p| p == ty);
        let mut changed = true;
        while changed {
            changed = false;
            for targs in &equalities {
                let (value, inputs) = targs.split_last().expect("an equality's value");
                let mut named = Vec::new();
                for &ty in inputs {
                    param_names(types, ty, true, &mut named);
                }
                if !named
                    .iter()
                    .all(|&t| position(t).is_none_or(|i| constrained[i]))
                {
                    continue;
                }
                named.clear();
                param_names(types, *value, false, &mut named);
                for t in named {
                    if let Some(i) = position(t).filter(|&i| !constrained[i]) {
                        constrained[i] = true;
                        changed = true;
                    }
                }
            }
        }
        constrained.iter().all(|&c| c)
    }

    /// The aggregates (by index) a type names, its arguments' too: an
    /// aggregate's variances read those of the aggregates in its
    /// arguments (PA32 `FlatMap`'s `FlattenCompat<Map<I, F>, ..>` reads
    /// `Map`'s).
    fn named_aggregates(&self, ty: TyId, out: &mut Vec<u32>) {
        let types = &self.out.types;
        let mut stack = vec![ty];
        while let Some(ty) = stack.pop() {
            let kind = types.kind(ty);
            if let TyKind::Adt { def, .. } = kind {
                out.extend(self.out.records.of_def.get(&def).copied());
            }
            push_children(types, kind, &mut stack);
        }
    }

    /// One aggregate's variances from its fields under the current
    /// values; whether any changed.
    fn variance_pass(
        &self,
        nodes: &[Node],
        at: u32,
        (variances, tvariances): (&mut [Variance], &mut [Variance]),
    ) -> bool {
        let types = &self.out.types;
        let n = &nodes[at as usize];
        let mut changed = false;
        // Each type with its context's variance and its binder depth.
        let mut stack: Vec<(TyId, Variance, u32)> =
            n.fields.iter().map(|&t| (t, Variance::Co, 0)).collect();
        // Lowers a slot to its greatest lower bound with `v`; whether it moved.
        let lower = |slot: &mut Variance, v: Variance| {
            let next = slot.glb(v);
            let moved = next != *slot;
            *slot = next;
            moved
        };
        let add = |region: Region, v: Variance, depth: u32, variances: &mut [Variance]| match region
            .as_bound()
        {
            Some((d, index)) if d == depth && (index as usize) < n.count => {
                lower(&mut variances[n.first + index as usize], v)
            }
            _ => false,
        };
        while let Some((ty, v, depth)) = stack.pop() {
            let behind = |mutable: bool| match mutable {
                true => v.xform(Variance::Inv),
                false => v,
            };
            match types.kind(ty) {
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                } => {
                    changed |= add(region, v, depth, variances);
                    stack.push((referent, behind(mutable), depth));
                }
                TyKind::Pointer { mutable, pointee } => {
                    stack.push((pointee, behind(mutable), depth));
                }
                TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().map(|&t| (t, v, depth)));
                }
                TyKind::Array { elem, .. }
                | TyKind::Slice(elem)
                | TyKind::ArrayN { elem, .. }
                | TyKind::Pattern { base: elem, .. } => stack.push((elem, v, depth)),
                TyKind::Function { params, result, .. } => {
                    let contra = v.xform(Variance::Contra);
                    stack.extend(types.list(params).iter().map(|&p| (p, contra, depth + 1)));
                    stack.push((result, v, depth + 1));
                }
                // A trait object's lifetime bound is covariant, its
                // principal's arguments invariant (PA23).
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                } => {
                    changed |= add(region, v, depth, variances);
                    let inv = v.xform(Variance::Inv);
                    let inner = depth + types.object_level(types.list(shape));
                    for &raw in types.list(args) {
                        changed |= add(Region::from_raw(raw), inv, inner, variances);
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, inv, inner)));
                }
                TyKind::Adt { def, args, targs } => {
                    let b = self
                        .out
                        .records
                        .of_def
                        .get(&def)
                        .map(|&b| &nodes[b as usize]);
                    for (i, &t) in types.list(targs).iter().enumerate() {
                        let param = match b {
                            Some(b) if i < b.types.len() => tvariances[b.tfirst + i],
                            _ => Variance::Inv,
                        };
                        stack.push((t, v.xform(param), depth));
                    }
                    let Some(b) = b else {
                        continue;
                    };
                    for (i, &raw) in types.list(args).iter().enumerate().take(b.count) {
                        let param = variances[b.first + i];
                        changed |= add(Region::from_raw(raw), v.xform(param), depth, variances);
                    }
                }
                // A projection's arguments are invariant (rustc's
                // variance of an alias type).
                TyKind::Projection { args, targs, .. }
                | TyKind::Opaque { args, targs, .. }
                | TyKind::Closure { args, targs, .. } => {
                    let inv = v.xform(Variance::Inv);
                    for &t in types.list(targs) {
                        stack.push((t, inv, depth));
                    }
                    for &raw in types.list(args) {
                        changed |= add(Region::from_raw(raw), inv, depth, variances);
                    }
                }
                TyKind::Param { index, .. } => {
                    if (index as usize) < n.types.len() {
                        changed |= lower(&mut tvariances[n.tfirst + index as usize], v);
                    }
                }
                TyKind::Never
                | TyKind::Foreign { .. }
                | TyKind::Prim(_)
                | TyKind::FnItem { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. } => {}
            }
        }
        changed
    }

    /// One aggregate's inferred predicates under the current ones of the
    /// aggregates it names; whether its set grew.
    fn outlives_pass(&self, nodes: &mut [Node], at: u32) -> bool {
        let types = &self.out.types;
        let mut found: Vec<(u32, u32)> = Vec::new();
        let mut stack: Vec<(TyId, u32)> =
            nodes[at as usize].fields.iter().map(|&t| (t, 0)).collect();
        let param = |region: Region, depth: u32| match region.as_bound() {
            Some((d, index)) if d == depth => Some(index),
            _ => None,
        };
        while let Some((ty, depth)) = stack.pop() {
            let kind = types.kind(ty);
            match kind {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    if let Some(bound) = param(region, depth) {
                        let mut parts = Vec::new();
                        self.components(referent, &mut parts);
                        for (r, d) in parts {
                            if let Some(subject) = param(r, depth + d) {
                                found.push((subject, bound));
                            }
                        }
                    }
                }
                TyKind::Adt { def, args, .. } => {
                    let Some(&b) = self.out.records.of_def.get(&def) else {
                        continue;
                    };
                    let args: Vec<Region> = types
                        .list(args)
                        .iter()
                        .map(|&raw| Region::from_raw(raw))
                        .collect();
                    let arg = |index: u32| args.get(index as usize).copied();
                    let (_, explicit) = self.out.generics_of(def);
                    let explicit = explicit.iter().filter_map(|p| match (p.subject, p.bound) {
                        (Subject::Region(s), b) => Some((s.as_bound()?.1, b.as_bound()?.1)),
                        _ => None,
                    });
                    let inferred = nodes[b as usize].inferred.iter().copied();
                    for (s, b) in explicit.chain(inferred) {
                        if let (Some(s), Some(b)) = (arg(s), arg(b))
                            && let (Some(s), Some(b)) = (param(s, depth), param(b, depth))
                        {
                            found.push((s, b));
                        }
                    }
                }
                _ => {}
            }
            match kind {
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Dynamic { shape, targs, .. } => {
                    let inner = depth + types.object_level(types.list(shape));
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                kind => {
                    let mut children = Vec::new();
                    push_children(types, kind, &mut children);
                    stack.extend(children.into_iter().map(|t| (t, depth)));
                }
            }
        }
        let set = &mut nodes[at as usize].inferred;
        let before = set.len();
        let mut known: crate::names::FxMap<(u32, u32), ()> = set.iter().map(|&p| (p, ())).collect();
        for pair in found {
            if pair.0 != pair.1 && known.insert(pair, ()).is_none() {
                set.push(pair);
            }
        }
        set.len() != before
    }

    /// A type's outlives component regions, each with its function-binder
    /// depth below the type (repeats are harmless: predicates are a set).
    fn components(&self, ty: TyId, out: &mut Vec<(Region, u32)>) {
        let types = &self.out.types;
        let mut stack = vec![(ty, 0u32)];
        while let Some((ty, depth)) = stack.pop() {
            match types.kind(ty) {
                TyKind::Reference {
                    region, referent, ..
                } => {
                    out.push((region, depth));
                    stack.push((referent, depth));
                }
                TyKind::Adt { args, .. } => {
                    out.extend(
                        types
                            .list(args)
                            .iter()
                            .map(|&raw| (Region::from_raw(raw), depth)),
                    );
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Dynamic {
                    shape,
                    args,
                    targs,
                    region,
                } => {
                    let inner = depth + types.object_level(types.list(shape));
                    out.push((region, depth));
                    let args = types.list(args).iter();
                    out.extend(args.map(|&raw| (Region::from_raw(raw), inner)));
                    stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
                }
                TyKind::FnItem { .. } => {}
                kind => {
                    let mut children = Vec::new();
                    push_children(types, kind, &mut children);
                    stack.extend(children.into_iter().map(|t| (t, depth)));
                }
            }
        }
    }

    /// Records each aggregate's variances and its predicates (explicit,
    /// then inferred), shared by its constructors.
    fn record_nominal(&mut self, nodes: &[Node], variances: &[Variance]) {
        for n in nodes {
            if n.count == 0 {
                continue;
            }
            let out = &mut self.out;
            let mut g = out.generics.get(&n.def).copied().unwrap_or_default();
            let first = out.variances.len() as u32;
            out.variances
                .extend_from_slice(&variances[n.first..n.first + n.count]);
            g.variances = (first, out.variances.len() as u32);
            if !n.inferred.is_empty() {
                let preds = out.predicates.len() as u32;
                let explicit =
                    out.predicates[g.predicates.0 as usize..g.predicates.1 as usize].to_vec();
                out.predicates.extend(explicit);
                out.predicates
                    .extend(n.inferred.iter().map(|&(s, b)| Predicate {
                        subject: Subject::Region(Region::bound(0, s)),
                        bound: Region::bound(0, b),
                    }));
                g.predicates = (preds, out.predicates.len() as u32);
            }
            out.generics.insert(n.def, g);
        }
        // Constructors share their aggregate's generics.
        for v in &self.out.records.variants {
            if v.ctor == crate::names::NONE {
                continue;
            }
            let a = self.out.records.adts[v.adt as usize];
            if let TyKind::Adt { def, .. } = self.out.types.kind(a.ty)
                && let Some(&g) = self.out.generics.get(&def)
            {
                self.out.generics.insert(v.ctor, g);
            }
        }
    }
}

/// The initial worklist of a monotone fixed point over aggregates (by
/// index) whose fields name `uses(at)`: popped from the end, each comes
/// after those it names (the post-order of an iterative depth-first
/// search from each in declaration order; a cycle's members in search
/// order). An acyclic graph then settles in one pass per aggregate
/// whatever the declaration order: a wide aggregate declared before its
/// 20000 field aggregates is not passed again on each one's change
/// (PA26 audit 164, `student.tests/pa26/audit164/perf`).
pub(crate) fn dependency_worklist<'a>(n: usize, uses: impl Fn(usize) -> &'a [u32]) -> Vec<u32> {
    let mut order = Vec::with_capacity(n);
    let mut state = vec![false; n];
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for root in 0..n {
        if state[root] {
            continue;
        }
        state[root] = true;
        stack.push((root as u32, 0));
        while let Some(&mut (at, ref mut next)) = stack.last_mut() {
            match uses(at as usize).get(*next) {
                Some(&b) => {
                    *next += 1;
                    if !state[b as usize] {
                        state[b as usize] = true;
                        stack.push((b, 0));
                    }
                }
                None => {
                    order.push(at);
                    stack.pop();
                }
            }
        }
    }
    order.reverse();
    order
}

/// Pushes the direct component types of a structure other than a
/// function pointer's.
/// The type parameters `ty` names, those under a projection only when
/// `projections` (rustc's `parameters_for` with
/// `include_nonconstraining`).
fn param_names(types: &super::ty::Types, ty: TyId, projections: bool, out: &mut Vec<TyId>) {
    let mut stack = vec![ty];
    while let Some(ty) = stack.pop() {
        let kind = types.kind(ty);
        match kind {
            TyKind::Param { .. } => out.push(ty),
            TyKind::Projection { .. } | TyKind::Opaque { .. } if !projections => {}
            _ => push_children(types, kind, &mut stack),
        }
    }
}

/// Pushes the types `kind` is formed of, but a function item's.
pub(super) fn push_children(types: &super::ty::Types, kind: TyKind, out: &mut Vec<TyId>) {
    match kind {
        TyKind::Reference { referent: t, .. }
        | TyKind::Pointer { pointee: t, .. }
        | TyKind::Array { elem: t, .. }
        | TyKind::Pattern { base: t, .. }
        | TyKind::Slice(t) => out.push(t),
        TyKind::Tuple(items) => out.extend_from_slice(types.list(items)),
        TyKind::Function { params, result, .. } => {
            out.extend_from_slice(types.list(params));
            out.push(result);
        }
        TyKind::Adt { targs, .. }
        | TyKind::Projection { targs, .. }
        | TyKind::Opaque { targs, .. }
        | TyKind::Closure { targs, .. }
        | TyKind::Dynamic { targs, .. } => out.extend_from_slice(types.list(targs)),
        TyKind::ArrayN { elem, .. } => out.push(elem),
        TyKind::Never
        | TyKind::Foreign { .. }
        | TyKind::Prim(_)
        | TyKind::FnItem { .. }
        | TyKind::Param { .. }
        | TyKind::ConstParam { .. }
        | TyKind::ConstValue { .. } => {}
    }
}

#[cfg(test)]
mod tests {
    use super::Variance::{Bi, Co, Contra, Inv};

    #[test]
    fn xform_and_glb_follow_rustc() {
        let all = [Co, Contra, Inv, Bi];
        for v in all {
            assert_eq!(Co.xform(v), v);
            assert_eq!(Inv.xform(v), Inv);
            assert_eq!(Bi.xform(v), Bi);
            assert_eq!(v.glb(Bi), v);
            assert_eq!(v.glb(Inv), Inv);
        }
        assert_eq!(Contra.xform(Contra), Co);
        assert_eq!(Contra.xform(Co), Contra);
        assert_eq!(Contra.xform(Bi), Bi);
        assert_eq!(Co.glb(Contra), Inv);
    }
}
