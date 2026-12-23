//! Region folds over type checking's types in region-slot order.
//!
//! The region checker numbers a type's regions by its preorder visit
//! ([`crate::regions::rty::RTypes::visit`]): a reference's before its
//! referent's, an object's bound before its arguments', an aggregate's
//! lifetime arguments before its type arguments'. A fold here meets a
//! type checking type's regions in that order, so the n-th one it maps
//! is the n-th one the checker's copy of the type has.

use super::ty::{List, Region, TyId, TyKind, Types};

/// What a fold makes of a type's regions.
pub trait RegionFold {
    /// The region `r`, `depth` binders down, becomes.
    fn region(&mut self, r: Region, depth: u32) -> Region;

    /// The lifetime arguments to fold for aggregate, closure or item
    /// `kind` whose own are `args`.
    fn named(&self, _types: &mut Types, _kind: TyKind, args: List) -> List {
        args
    }

    /// An item's signature `sig`, `depth` binders down: its arguments
    /// state its regions, so a fold of a type's own leaves it.
    fn item_signature(&self, _types: &mut Types, sig: TyId, _depth: u32) -> TyId {
        sig
    }
}

/// `ty`, `depth` binders down, with each region as `f` maps it.
pub fn fold_regions(
    types: &mut Types,
    ty: TyId,
    depth: u32,
    f: &mut (impl RegionFold + ?Sized),
) -> TyId {
    let kind = types.kind(ty);
    let kind = match kind {
        TyKind::Tuple(items) => TyKind::Tuple(fold_list(types, items, depth, f)),
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: fold_regions(types, elem, depth, f),
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => TyKind::ArrayN {
            elem: fold_regions(types, elem, depth, f),
            len,
        },
        TyKind::Slice(elem) => TyKind::Slice(fold_regions(types, elem, depth, f)),
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: fold_regions(types, base, depth, f),
            pat,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: fold_regions(types, pointee, depth, f),
        },
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => TyKind::Reference {
            mutable,
            region: f.region(region, depth),
            referent: fold_regions(types, referent, depth, f),
        },
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params: fold_list(types, params, depth + 1, f),
            result: fold_regions(types, result, depth + 1, f),
        },
        TyKind::FnItem {
            def,
            sig,
            args,
            targs,
        } => {
            let args = f.named(types, kind, args);
            TyKind::FnItem {
                def,
                sig: f.item_signature(types, sig, depth),
                args: fold_args(types, args, depth, f),
                targs: fold_list(types, targs, depth, f),
            }
        }
        TyKind::Adt { def, args, targs } => {
            let args = f.named(types, kind, args);
            TyKind::Adt {
                def,
                args: fold_args(types, args, depth, f),
                targs: fold_list(types, targs, depth, f),
            }
        }
        TyKind::Closure { id, args, targs } => {
            let args = f.named(types, kind, args);
            TyKind::Closure {
                id,
                args: fold_args(types, args, depth, f),
                targs: fold_list(types, targs, depth, f),
            }
        }
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } => TyKind::Projection {
            def,
            owner,
            args: fold_args(types, args, depth, f),
            targs: fold_list(types, targs, depth, f),
        },
        TyKind::Opaque { id, args, targs } => TyKind::Opaque {
            id,
            args: fold_args(types, args, depth, f),
            targs: fold_list(types, targs, depth, f),
        },
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        } => {
            let inner = depth + types.object_level(types.list(shape));
            TyKind::Dynamic {
                shape,
                region: f.region(region, depth),
                args: fold_args(types, args, inner, f),
                targs: fold_list(types, targs, inner, f),
            }
        }
        _ => return ty,
    };
    types.intern(kind)
}

fn fold_args(
    types: &mut Types,
    list: List,
    depth: u32,
    f: &mut (impl RegionFold + ?Sized),
) -> List {
    let raws: Vec<u32> = types.list(list).to_vec();
    let raws: Vec<u32> = (raws.into_iter())
        .map(|raw| f.region(Region::from_raw(raw), depth).raw())
        .collect();
    types.intern_list(&raws)
}

fn fold_list(
    types: &mut Types,
    list: List,
    depth: u32,
    f: &mut (impl RegionFold + ?Sized),
) -> List {
    let items: Vec<TyId> = types.list(list).to_vec();
    let items: Vec<TyId> = (items.into_iter())
        .map(|t| fold_regions(types, t, depth, f))
        .collect();
    types.intern_list(&items)
}
