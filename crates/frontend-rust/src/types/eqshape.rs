//! The binder structure of an associated equality's value against the
//! definition that settles it (PA21 audit): `T: B<Out = fn(&'static
//! u8)>` is not met by `type Out = for<'z> fn(&'z u8)`, nor `for<'z>
//! fn(&'z u8, &'z u8)` by `for<'y, 'w> fn(&'y u8, &'w u8)`.
//!
//! Inference unifies types up to regions, and a normal form through an
//! impl without lifetimes is region-erased, which drops a fn pointer's
//! binder count. rustc relates two higher-ranked fn pointers as equal
//! only if each binder's regions correspond one to one (each side's
//! bound regions instantiated by the other's placeholders: a bound
//! region equal to a free one, or to two of the other side's, fails;
//! E0308/E0271 at the use, and the reference rejects there too). So the
//! value as written (its item's parameters the use's written type
//! arguments, where closed) meets the definition as written: the
//! selected impl's, or the value of the caller's assumed equality that
//! settles it. Where both write the same structure, a bound region of a
//! pointer meets a bound region of the corresponding pointer, the same
//! one each time, and a free region a free one (free regions are the
//! region check's); a subtree either side leaves to a parameter, a
//! projection or an opaque type is not compared. A declaration's
//! equality requirement (a supertrait's, an impl's trait's where-clause)
//! compares the two normal forms keeping the definitions' regions.

use super::body::Body;
use super::infer::{Projection, T};
use super::ty::{Region, TyId, TyKind, Types};
use crate::names::{FxMap, NONE};

/// One side's bound regions (pair and index), each to the other side's index.
type Matched = FxMap<(u32, u32), u32>;

impl Body<'_, '_> {
    /// Whether equality projection `p` (another holds; the body's
    /// projection `at`, else [`NONE`]) agrees in binder structure with
    /// the written definition that settles it: impl `imp`'s, else the
    /// assumed equality over its inputs (a caller's `T: B<Out = X>`).
    /// Its value's parameters are the use's written arguments
    /// ([`super::infer::Infer::equality_args`]).
    pub(super) fn equality_binders(
        &mut self,
        (p, at): (&Projection, u32),
        imp: Option<u32>,
    ) -> bool {
        if p.value == NONE {
            return true;
        }
        let traits = &self.cx.out.traits;
        let written = match imp {
            Some(imp) => traits.impls[imp as usize]
                .assoc
                .iter()
                .find(|m| m.0 == p.def)
                .and_then(|m| traits.assoc_ty.get(&m.1).copied()),
            None => self.assumed_value(p),
        };
        let args = self.inf.equality_args.get(&at).map_or(&[][..], |a| &a[..]);
        written.is_none_or(|w| same_binders_under(&self.cx.out.types, (p.value, args), w))
    }

    /// The written value of the first assumption that is an equality
    /// over `p`'s inputs (as [`Body::normalize_one`] meets them).
    fn assumed_value(&mut self, p: &Projection) -> Option<TyId> {
        let env = self.env();
        for a in env.iter().filter(|a| a.def == p.def) {
            let items = self.cx.out.types.list(a.targs);
            if items.len() != p.targs.len() + 1 {
                continue;
            }
            let (inputs, value) = (items[..p.targs.len()].to_vec(), items[p.targs.len()]);
            self.inf.probe();
            let ok = inputs
                .iter()
                .zip(&p.targs)
                .all(|(&x, &y)| self.inf.unify(T::canon(x), y, &self.cx.out.types).is_ok());
            self.inf.rollback();
            if ok {
                return Some(value);
            }
        }
        None
    }
}

impl super::Cx<'_> {
    /// Whether written equality value `value` meets the normal form of
    /// projection `proj` under assumptions `env` in binder structure,
    /// both normalized keeping the definitions' regions; only a value
    /// whose normal form `normal` names a fn pointer can differ.
    pub(super) fn equality_binders_hold(
        &mut self,
        (proj, value): (TyId, TyId),
        normal: TyId,
        env: &[super::traits::TraitRef],
    ) -> bool {
        if !super::prepass::has_fn_pointer(&self.out.types, normal) {
            return true;
        }
        // No region equation or selection of these is a use's.
        let quiet = (self.out.region_eqs.take(), self.out.selections.take());
        let a = self.normalize_keeping(proj, env);
        let b = self.normalize_keeping(value, env);
        (self.out.region_eqs, self.out.selections) = quiet;
        same_binders(&self.out.types, b, a)
    }
}

/// Whether `a` and `b`, an equality's written value and the definition
/// meeting it (either in its own item's form), agree in binder
/// structure wherever both write a type.
pub(super) fn same_binders(types: &Types, a: TyId, b: TyId) -> bool {
    same_binders_under(types, (a, &[]), b)
}

/// [`same_binders`], each parameter of `a` (of its item, outside the
/// arguments) its argument in `args` where given: a type the use wrote
/// for it, whose own fn pointers bind from where it stands.
pub(super) fn same_binders_under(types: &Types, (a, args): (TyId, &[TyId]), b: TyId) -> bool {
    // Each fn pointer pair met: its parent pair (`u32::MAX` at the top).
    let mut parents: Vec<u32> = Vec::new();
    // A bound region of pair `n` by its index on one side, to the
    // other's: one to one both ways.
    let mut maps: (Matched, Matched) = Default::default();
    // Each pair to compare: its depth in pointers, the innermost pointer
    // pair, and the depth an argument of `a` stands at (`OUTSIDE` for
    // none).
    let mut stack: Vec<(TyId, TyId, u32, u32, u32)> = vec![(a, b, 0, u32::MAX, OUTSIDE)];
    while let Some((x, y, depth, at, base)) = stack.pop() {
        // An identical type outside every pointer names no binder of one.
        let open = !args.is_empty() && base == OUTSIDE && types.has_params(x);
        if (x == y && depth == 0 && !open)
            || !types.has_regions(x) && !types.has_regions(y) && !open
        {
            continue;
        }
        let own = depth - if base == OUTSIDE { 0 } else { base };
        match (types.kind(x), types.kind(y)) {
            (TyKind::Param { index, .. }, _) if base == OUTSIDE => {
                if let Some(&t) = args.get(index as usize) {
                    stack.push((t, y, depth, at, depth));
                }
            }
            (
                TyKind::Reference {
                    region: r,
                    referent: p,
                    ..
                },
                TyKind::Reference {
                    region: s,
                    referent: q,
                    ..
                },
            ) => {
                if !same_region((r, own), (s, depth), at, &parents, &mut maps) {
                    return false;
                }
                stack.push((p, q, depth, at, base));
            }
            (
                TyKind::Function {
                    params: p,
                    result: r,
                    ..
                },
                TyKind::Function {
                    params: q,
                    result: s,
                    ..
                },
            ) if types.list(p).len() == types.list(q).len() => {
                let pair = parents.len() as u32;
                parents.push(at);
                stack.push((r, s, depth + 1, pair, base));
                stack.extend(
                    types
                        .list(p)
                        .iter()
                        .zip(types.list(q))
                        .map(|(&p, &q)| (p, q, depth + 1, pair, base)),
                );
            }
            (TyKind::Tuple(p), TyKind::Tuple(q)) if types.list(p).len() == types.list(q).len() => {
                stack.extend(
                    types
                        .list(p)
                        .iter()
                        .zip(types.list(q))
                        .map(|(&p, &q)| (p, q, depth, at, base)),
                );
            }
            (
                TyKind::Adt {
                    def: d,
                    args: p,
                    targs: u,
                },
                TyKind::Adt {
                    def: e,
                    args: q,
                    targs: v,
                },
            ) if d == e
                && types.list(p).len() == types.list(q).len()
                && types.list(u).len() == types.list(v).len() =>
            {
                for (&r, &s) in types.list(p).iter().zip(types.list(q)) {
                    if !same_region(
                        (Region::from_raw(r), own),
                        (Region::from_raw(s), depth),
                        at,
                        &parents,
                        &mut maps,
                    ) {
                        return false;
                    }
                }
                stack.extend(
                    types
                        .list(u)
                        .iter()
                        .zip(types.list(v))
                        .map(|(&p, &q)| (p, q, depth, at, base)),
                );
            }
            (TyKind::Array { elem: p, .. }, TyKind::Array { elem: q, .. })
            | (TyKind::ArrayN { elem: p, .. }, TyKind::ArrayN { elem: q, .. })
            | (TyKind::Slice(p), TyKind::Slice(q))
            | (TyKind::Pointer { pointee: p, .. }, TyKind::Pointer { pointee: q, .. }) => {
                stack.push((p, q, depth, at, base))
            }
            _ => {}
        }
    }
    true
}

/// The argument depth of a written part of [`same_binders_under`]'s `a`.
const OUTSIDE: u32 = u32::MAX;

/// Whether regions `r` and `s` (each with the pointer depth its own
/// binders count from), under innermost pointer pair `at`, agree: both
/// free, or both bound by the same pointer pair and matched one to one.
fn same_region(
    (r, dr): (Region, u32),
    (s, ds): (Region, u32),
    at: u32,
    parents: &[u32],
    (there, back): &mut (Matched, Matched),
) -> bool {
    let bound = |r: Region, depth: u32| r.as_bound().filter(|&(k, _)| k < depth);
    match (bound(r, dr), bound(s, ds)) {
        (None, None) => true,
        (Some((k, i)), Some((l, j))) if k == l => {
            let mut pair = at;
            for _ in 0..k {
                pair = parents[pair as usize];
            }
            *there.entry((pair, i)).or_insert(j) == j && *back.entry((pair, j)).or_insert(i) == i
        }
        _ => false,
    }
}
