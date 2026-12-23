//! The types a body writes around its projections.
//!
//! The semantic view retains each source type naming a projection with
//! its normal form: the projection's own path ([`Cx::projection_type`],
//! [`Cx::body_alias_projection`]) and each type written around it
//! (`Packet<S::Item>` in `let _: Packet<S::Item> = ..`). A body types the
//! normal form at once, so the types around a projection are lowered a
//! second time as written, their lifetimes the first lowering's. A type
//! around a projection the body proves (one over lifetimes, or one over
//! its type parameters that an implementation decides) is not retained,
//! nor what a generic alias expands to; one with projections under
//! function pointers alone is when it normalizes to another.

use super::Cx;
use super::elab::{Lower, Mode};
use super::infer::T;
use super::ty::{TyId, TyKind};
use crate::names::FxMap;
use crate::syntax::{Kind, NodeId};

/// The projections written so far: all, those outside function pointers
/// and those the body proves.
#[derive(Clone, Copy, Default)]
pub struct Counts {
    written: u32,
    outside: u32,
    proved: u32,
}

/// The second lowering of a body's written type.
#[derive(Default)]
pub struct AsWritten {
    pub counts: Counts,
    /// The path just lowered names a generic alias.
    pub alias: bool,
    /// The first region the first lowering opened at each node.
    regions: FxMap<u32, u32>,
    /// The types to retain, by node, inner ones first, and whether each
    /// names a projection outside function pointers.
    types: Vec<(u32, TyId, bool)>,
}

impl AsWritten {
    /// The first lowering's first region at `node`.
    pub fn first_region(&self, node: NodeId) -> Option<u32> {
        self.regions.get(&node.index()).copied()
    }
}

/// What a lowering of a body's written types leaves for
/// [`super::body::Body::retain_written`].
pub(super) struct Lowered<'a> {
    /// The nodes, assoc rows and types ([`super::ty::Types::listing_mark`])
    /// recorded before it.
    pub nodes: usize,
    pub rows: usize,
    pub types: (usize, usize),
    /// The regions it opened, by node.
    pub fresh: &'a [(u32, u32)],
    pub annotation: bool,
}

impl Cx<'_> {
    /// Whether a body's alias path to `target`, which names projections,
    /// is retained with its normal form: the target is a projection or
    /// names no parameter of the alias (`written`), and the body proves
    /// nothing over lifetimes there; or its projections over a lifetime
    /// the body opened are a function pointer's (`F<'_, u8>`, `shorthand/
    /// alias-callable`).
    pub(super) fn retains_alias(&self, target: TyId, written: bool) -> bool {
        let types = &self.out.types;
        let own = matches!(types.kind(target), TyKind::Projection { .. });
        match names_lifetime(types, target, own) {
            true => {
                names_lifetime(types, target, false) && !types.projected_outside_pointers(target)
            }
            false => own || written,
        }
    }

    /// Whether projection `t`'s `Self` is itself a family's application
    /// over parameters: the view retains `<U::Array<T> as Items>::Item`
    /// no more than the types around it.
    fn over_family(&self, t: TyId) -> bool {
        let types = &self.out.types;
        let own = |t| match types.kind(t) {
            TyKind::Projection { def, targs, .. } => Some((def, types.list(targs)[0])),
            _ => None,
        };
        let family = own(t).and_then(|(_, own_type)| own(own_type));
        family.is_some_and(|(def, _)| self.out.traits.families.contains_key(&def))
            && types.has_params(t)
    }

    /// The type of an alias path to `target`, which names projections, in
    /// the lowering of a body's type as written: `target` when the path
    /// is `retained`, else its normal form.
    pub(super) fn alias_as_written(
        &mut self,
        lower: &mut Lower<'_>,
        target: TyId,
        retained: bool,
    ) -> Option<T> {
        let proved = names_lifetime(&self.out.types, target, false);
        let written = lower.as_written.as_mut()?;
        written.alias = !retained;
        written.counts.written += 1;
        written.counts.outside += 1;
        written.counts.proved += u32::from(proved);
        Some(match retained {
            true => T::canon(target),
            false => T::canon(self.normalize_in(target, None)),
        })
    }

    /// Counts projection `original` as written, in the lowering of a
    /// body's type as written: its type there.
    pub(super) fn as_written(&mut self, lower: &mut Lower<'_>, original: TyId) -> Option<T> {
        lower.as_written.as_ref()?;
        let proved = match self.out.types.has_params(original) {
            true => self.over_family(original) || self.normalize_in(original, None) != original,
            false => names_lifetime(&self.out.types, original, true),
        };
        let counts = &mut lower.as_written.as_mut()?.counts;
        counts.written += 1;
        counts.outside += 1;
        counts.proved += u32::from(proved);
        Some(T::canon(original))
    }

    /// Keeps type `t` written at `node` when a projection is written in
    /// it, none the body proves unless it is that one, `before` the
    /// counts as it began.
    pub(super) fn keep_written(&self, lower: &mut Lower<'_>, node: NodeId, t: T, before: Counts) {
        let ast = &self.k.files[lower.file as usize].ast;
        let Some(written) = lower.as_written.as_mut() else {
            return;
        };
        let counts = &mut written.counts;
        if std::mem::take(&mut written.alias) {
            counts.written = before.written;
            counts.outside = before.outside;
        }
        if matches!(ast.node(node).kind, Kind::FunctionType(_)) {
            counts.outside = before.outside;
        }
        let types = &self.out.types;
        if counts.written > before.written
            && let Some(t) = t.as_canon()
            && (counts.proved == before.proved
                || types.has_params(t)
                    && matches!(types.kind(t), TyKind::Projection { .. })
                    && !self.over_family(t))
        {
            let outside = counts.outside > before.outside;
            written.types.push((node.index(), t, outside));
        }
    }
}

/// Whether `t` names a lifetime the body opened, or with `any` one of the
/// function's.
fn names_lifetime(types: &super::ty::Types, t: TyId, any: bool) -> bool {
    let mut regions = Vec::new();
    super::semantic::regions_of(types, t, &mut regions);
    (regions.iter()).any(|r| r.as_var().is_some() || any && r.as_bound().is_some())
}

impl super::body::Body<'_, '_> {
    /// Retains the types around the projections a lowering met. Its types
    /// are listed node by node, each normal form before what it is
    /// written as.
    pub(super) fn retain_written(&mut self, lowered: Lowered<'_>) {
        // The outermost nodes lowered: each comes after those it holds.
        let mut roots: Vec<u32> = Vec::new();
        let mut lo = u32::MAX;
        for &(node, _) in self.nodes[lowered.nodes..].iter().rev() {
            let span = self.ast.node(NodeId::from_index(node)).span;
            if span.hi <= lo || roots.is_empty() {
                roots.push(node);
                lo = span.lo;
            }
        }
        let mut regions = FxMap::default();
        for &(node, id) in lowered.fresh {
            regions.entry(node).or_insert(id);
        }
        let declared = self.declared();
        let mut nodes = Vec::new();
        self.inf.probe();
        let quiet = std::mem::replace(&mut self.cx.out.types.quiet, true);
        let mut lower = Lower::new(self.file, Mode::Body, Some(&mut *self.inf), &mut nodes);
        lower.owner = self.def;
        lower.annotation = lowered.annotation;
        lower.declare(declared);
        lower.as_written = Some(AsWritten {
            regions,
            ..AsWritten::default()
        });
        for &root in roots.iter().rev() {
            // (It lowered before; one that does not again is not listed.)
            let _ = self.cx.lower(&mut lower, NodeId::from_index(root));
        }
        let written = lower.as_written.take().unwrap_or_default();
        self.cx.out.types.quiet = quiet;
        self.inf.rollback();
        self.assumed_rows(lowered.rows);
        let mut kept: Vec<(u32, TyId, TyId)> = Vec::new();
        self.cx.out.types.quiet = true;
        for (node, original, outside) in written.types {
            let result = self.written_normal(original);
            if result != original || outside {
                kept.push((node, original, result));
            }
        }
        self.cx.out.types.quiet = quiet;
        self.list_by_node(&lowered, &kept);
        let file = self.file;
        let rows = kept.iter().map(|&(node, t, n)| ((file, node), t, n));
        self.cx.out.assoc.nodes.extend(rows);
    }

    /// Lists the types of the nodes `lowered` left node by node, from the
    /// first that `kept` names around a projection on.
    fn list_by_node(&mut self, lowered: &Lowered<'_>, kept: &[(u32, TyId, TyId)]) {
        let types = &self.cx.out.types;
        let around = |t| !matches!(types.kind(t), TyKind::Projection { .. });
        let Some(first) = kept.iter().find(|k| around(k.1)) else {
            let types = &mut self.cx.out.types;
            for &(_, original, result) in kept {
                types.reveal_parts(original);
                types.reveal_parts(result);
            }
            return;
        };
        let (mut before, mut order) = (Vec::new(), Vec::new());
        let mut kept = kept.iter().peekable();
        let mut met = false;
        for &(node, t) in &self.nodes[lowered.nodes..] {
            met |= node == first.0;
            let into = if met { &mut order } else { &mut before };
            match kept.next_if(|k| k.0 == node) {
                Some(&(_, original, result)) if around(original) => {
                    into.extend([result, original]);
                }
                Some(&(_, original, result)) => into.extend([original, result]),
                None => into.extend(t.as_canon()),
            }
        }
        self.cx.out.types.relist(lowered.types, &before, &order);
    }

    /// The normal form of a type this body writes, under the assumptions
    /// written for it.
    fn written_normal(&mut self, original: TyId) -> TyId {
        let assumed = self.assumed_as_written();
        match self.cx.out.types.has_params(original) && !assumed.is_empty() {
            true => self.cx.normalize_keeping(original, &assumed),
            false => self.cx.normalize_in(original, None),
        }
    }

    /// Gives each row since `rows` the normal form that this body's
    /// assumptions decide: an assumed equality's, or itself where an
    /// assumption of its trait comes before an implementation.
    pub(super) fn assumed_rows(&mut self, rows: usize) {
        if rows == self.cx.out.assoc.nodes.len() || self.assumed_as_written().is_empty() {
            return;
        }
        for at in rows..self.cx.out.assoc.nodes.len() {
            let (_, original, result) = self.cx.out.assoc.nodes[at];
            if self.cx.out.types.has_params(original)
                && (result == original || self.assumes_trait_of(original))
            {
                self.cx.out.assoc.nodes[at].2 = self.written_normal(original);
            }
        }
    }

    /// Whether an assumption written for the body gives projection `t` its
    /// trait, and none its value.
    fn assumes_trait_of(&mut self, t: TyId) -> bool {
        let assumed = self.assumed_as_written();
        let types = &self.cx.out.types;
        let TyKind::Projection {
            def, owner, targs, ..
        } = types.kind(t)
        else {
            return false;
        };
        let own = types.list(targs)[0];
        (assumed.iter()).any(|a| a.def == owner && types.list(a.targs)[0] == own)
            && !assumed.iter().any(|a| a.def == def)
    }
}
