//! Object binding requirements in declarations (PA23
//! `lifetimes/supertrait-bindings`).
//!
//! An object keeps the equalities its principal's supertraits bind for
//! `Self` ([`ObjectClosure::fixed`]); their values' outlives requirements
//! are part of its well-formedness. Bodies read them in
//! `regions::bindings`; this is [`Cx::wf_pairs`]'s counterpart for the
//! declarations: an impl header or a signature naming the object implies
//! them, and an associated type, constant or family value or a bound's
//! argument naming it requires them (the reference's; probes
//! `student.tests/pa23/probes/review/h*`, `k*`).
//!
//! The walk is the bodies' narrow one: a reference's referent outlives
//! its region, through tuples, arrays, slices, aggregate arguments and
//! referents; a referent's parts are its regions and type parameters
//! through references, raw pointers, tuples, arrays, slices and
//! aggregate arguments, and an object's own lifetime. A function pointer
//! and a projection of the principal's value contribute nothing, nor
//! does a value naming a lifetime of the object's own binder.
//!
//! [`ObjectClosure::fixed`]: super::objcoerce::ObjectClosure

use super::Cx;
use super::declregions::{RNode, components, free};
use super::ty::{Region, TyId, TyKind, Types};

/// Where a type of a binding value is read: the principal's value (its
/// lifetimes and `Self` then type arguments are the object's), or an
/// object argument `depth` binders below the walk's root.
#[derive(Clone, Copy)]
enum At<'f> {
    Principal(&'f Frame),
    Arg(u32),
}

/// An object's arguments: its principal's lifetimes from the walk's root
/// (`None` for one its own binder or an inner one binds) and `Self` then
/// its type arguments, each with its depth below the root.
struct Frame {
    regions: Vec<Option<Region>>,
    types: Vec<(TyId, u32)>,
}

impl At<'_> {
    /// Region `r` of a type read here, from the walk's root.
    fn region(self, r: Region) -> Option<Region> {
        match self {
            At::Principal(f) => match r.as_bound() {
                Some((0, i)) => f.regions.get(i as usize).copied().flatten(),
                Some(_) => None,
                None => Some(r),
            },
            At::Arg(depth) => free(r, depth),
        }
    }
}

impl Cx<'_> {
    /// Pushes the binding requirements of object `ty` (`depth` binders
    /// down): those of the values its principal's supertraits fix that
    /// it does not write itself. The principal's closure is the one its
    /// object's lowering computed (`require_equalities`); none is
    /// computed here, so declaring nothing and interning nothing anew.
    pub(super) fn object_binding_pairs(&self, ty: TyId, depth: u32, out: &mut Vec<(RNode, RNode)>) {
        let TyKind::Dynamic {
            shape, args, targs, ..
        } = self.out.types.kind(ty)
        else {
            return;
        };
        let s = self.out.types.dyn_shape(shape);
        let (principal, written) = (s.principal, s.assoc.to_vec());
        let Some(closure) = self.out.object_closures.get(&principal).cloned() else {
            return;
        };
        let types = &self.out.types;
        if !closure
            .fixed
            .iter()
            .any(|&(d, _, v)| !written.contains(&d) && holds_reference(types, v))
        {
            return;
        }
        // The object's arguments lie under its own binder.
        let regions = types
            .list(args)
            .iter()
            .map(|&raw| match Region::from_raw(raw).as_bound() {
                Some((0, _)) => None,
                Some((d, i)) => free(Region::bound(d - 1, i), depth),
                None => Some(Region::from_raw(raw)),
            })
            .collect();
        let items = types.list(targs);
        let mut frame_types = vec![(ty, depth)];
        frame_types.extend(
            items[..items.len() - written.len()]
                .iter()
                .map(|&t| (t, depth + 1)),
        );
        let frame = Frame {
            regions,
            types: frame_types,
        };
        let start = out.len();
        for &(decl, _, value) in closure.fixed.iter() {
            if written.contains(&decl) || !holds_reference(types, value) {
                continue;
            }
            let own = principal_lifetimes(types, value)
                .iter()
                .any(|&i| frame.regions.get(i as usize).is_some_and(Option::is_none));
            if !own {
                binding_pairs(types, value, At::Principal(&frame), out);
            }
        }
        dedup_from(out, start);
    }
}

/// The outlives requirements of binding value `ty` read at `at`: each
/// reference's referent outlives its region ([`binding_parts`]).
fn binding_pairs(types: &Types, ty: TyId, at: At<'_>, out: &mut Vec<(RNode, RNode)>) {
    match types.kind(ty) {
        TyKind::Param { index, .. } => {
            if let At::Principal(f) = at
                && let Some(&(t, depth)) = f.types.get(index as usize)
            {
                binding_pairs(types, t, At::Arg(depth), out);
            }
        }
        TyKind::Reference {
            region, referent, ..
        } => {
            if let Some(short) = at.region(region) {
                binding_parts(types, referent, short, at, out);
            }
            binding_pairs(types, referent, at, out);
        }
        TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
            for &item in types.list(items) {
                binding_pairs(types, item, at, out);
            }
        }
        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
            binding_pairs(types, elem, at, out)
        }
        _ => {}
    }
}

/// The pairs `ty: short` needs of a binding value's referent `ty` read
/// at `at`; an object argument's other types are the general
/// components' ([`components`]).
fn binding_parts(
    types: &Types,
    ty: TyId,
    short: Region,
    at: At<'_>,
    out: &mut Vec<(RNode, RNode)>,
) {
    let bound = RNode::Region(short);
    match types.kind(ty) {
        TyKind::Param { index, .. } if matches!(at, At::Principal(_)) => {
            if let At::Principal(f) = at
                && let Some(&(t, depth)) = f.types.get(index as usize)
            {
                binding_parts(types, t, short, At::Arg(depth), out);
            }
        }
        TyKind::Reference {
            region, referent, ..
        } => {
            out.extend(at.region(region).map(|r| (RNode::Region(r), bound)));
            binding_parts(types, referent, short, at, out);
        }
        TyKind::Adt { args, targs, .. } => {
            for &raw in types.list(args) {
                out.extend(
                    at.region(Region::from_raw(raw))
                        .map(|r| (RNode::Region(r), bound)),
                );
            }
            for &item in types.list(targs) {
                binding_parts(types, item, short, at, out);
            }
        }
        TyKind::Tuple(items) => {
            for &item in types.list(items) {
                binding_parts(types, item, short, at, out);
            }
        }
        TyKind::Array { elem, .. }
        | TyKind::ArrayN { elem, .. }
        | TyKind::Slice(elem)
        | TyKind::Pointer { pointee: elem, .. } => binding_parts(types, elem, short, at, out),
        TyKind::Dynamic { region, .. } => {
            out.extend(at.region(region).map(|r| (RNode::Region(r), bound)))
        }
        TyKind::Function { .. } | TyKind::Prim(_) | TyKind::Never => {}
        _ => match at {
            At::Principal(_) => {}
            // A projection naming no bound region is a node of its own,
            // as at the root.
            At::Arg(depth) => {
                let depth = match types.kind(ty) {
                    TyKind::Projection { .. } if !names_bound(types, ty) => 0,
                    _ => depth,
                };
                components(types, ty, depth, bound, out);
            }
        },
    }
}

/// The indices of the principal's lifetimes binding value `ty` names
/// (bound at its own level, outside function pointers' binders).
fn principal_lifetimes(types: &Types, ty: TyId) -> Vec<u32> {
    let mut found = Vec::new();
    visit_regions(types, ty, &mut |r, depth| {
        if let Some((d, i)) = r.as_bound()
            && d == depth
            && !found.contains(&i)
        {
            found.push(i);
        }
    });
    found
}

/// Whether `ty` names a bound region.
fn names_bound(types: &Types, ty: TyId) -> bool {
    let mut any = false;
    visit_regions(types, ty, &mut |r, _| any |= r.as_bound().is_some());
    any
}

/// Visits each region of `ty` with its binder depth below `ty`.
pub(super) fn visit_regions(types: &Types, ty: TyId, f: &mut impl FnMut(Region, u32)) {
    let mut stack = vec![(ty, 0u32)];
    while let Some((t, depth)) = stack.pop() {
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                f(region, depth);
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                for &raw in types.list(args) {
                    f(Region::from_raw(raw), depth);
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Dynamic {
                shape,
                region,
                args,
                targs,
            } => {
                f(region, depth);
                let inner = depth + types.object_level(types.list(shape));
                for &raw in types.list(args) {
                    f(Region::from_raw(raw), inner);
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, inner)));
            }
            TyKind::Pointer { pointee: e, .. }
            | TyKind::Slice(e)
            | TyKind::Array { elem: e, .. }
            | TyKind::ArrayN { elem: e, .. } => stack.push((e, depth)),
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
            }
            _ => {}
        }
    }
}

/// Whether binding value `ty` holds a reference where the walk looks
/// (through tuples, arrays, slices and aggregate arguments): only such a
/// value requires anything.
pub fn holds_reference(types: &Types, ty: TyId) -> bool {
    match types.kind(ty) {
        TyKind::Reference { .. } => true,
        TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
            types.list(items).iter().any(|&t| holds_reference(types, t))
        }
        TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
            holds_reference(types, elem)
        }
        _ => false,
    }
}

/// Drops the repeats among `out[start..]`, keeping each pair's first
/// place: many bindings of one object often require the same pair
/// (`trait T<'a, X>: U0<I = &'a X> + U1<I = &'a X> ..`), and each use
/// of the object would otherwise add them all (`gen_objects.py manybind
/// 800` exceeded the graph's requirement limit).
pub fn dedup_from<P: Copy + Eq + std::hash::Hash>(out: &mut Vec<P>, start: usize) {
    if out.len() - start < 2 {
        return;
    }
    let mut seen = crate::names::FxSet::default();
    let mut kept = start;
    for at in start..out.len() {
        let p = out[at];
        if seen.insert(p) {
            out[kept] = p;
            kept += 1;
        }
    }
    out.truncate(kept);
}
