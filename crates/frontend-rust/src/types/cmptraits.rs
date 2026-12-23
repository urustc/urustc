//! The library comparison traits as built-in bounds (closure typing's
//! `Ord::cmp`, operator typing's comparisons): `PartialEq`, `Eq`,
//! `PartialOrd` and `Ord` of `cmp`.
//!
//! A bound naming one is a built-in bound like `Copy`: a type
//! parameter's ([`super::adt::Adts::param_bounds`]) or a composite
//! where-clause subject's ([`super::assume`]), recorded with the trait's
//! supertraits (`Ord` is also `Eq`, `PartialOrd` and `PartialEq`; `Eq`
//! and `PartialOrd` are also `PartialEq`). Inside the item it is an
//! assumption; at each use the arguments must meet it, else the use
//! fails as the reference's trait obligation, where a `Copy` bound's
//! use fails. `Ord::cmp`'s `Self` carries `Ord` so.
//!
//! The library's implementations are structural: every integer, `bool`,
//! `char`, `str`, `!`, raw and function pointer implements all four; a
//! float only `PartialEq` and `PartialOrd`; references, arrays, slices
//! and tuples as their components; an aggregate as its derives (the
//! library's `Option`, `Result` and `Ordering` derive all four), over
//! its type arguments. Closures, function items, trait objects, opaque
//! types and rigid projections implement none without an assumption.

use super::adt::{Adts, CMP_TRAITS, EQ, ORD, PARTIAL_EQ, PARTIAL_ORD};
use super::ty::{self, Region, TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{DefKind, NONE, Ns};
use crate::syntax::{Kind, NodeId};

impl Cx<'_> {
    /// The comparison trait bits a trait bound names with their
    /// supertraits', if it names one without an explicit `Rhs`.
    pub(super) fn cmp_bound(&self, file: u32, bound: NodeId) -> TResult<Option<u8>> {
        let ast = &self.k.files[file as usize].ast;
        let Kind::Bound {
            value,
            maybe: false,
            ..
        } = ast.node(bound).kind
        else {
            return Ok(None);
        };
        let Some(def) = self.reference(file, value, Ns::Type) else {
            return Ok(None);
        };
        let d = &self.k.defs[def as usize];
        if d.kind != DefKind::BuiltinTrait || d.file != NONE || !self.k.is_cmp_trait(def) {
            return Ok(None);
        }
        // A typed comparison trait's bound is a trait predicate
        // ([`super::cmplib`]).
        if self.out.library_traits.contains_key(&def) {
            return Ok(None);
        }
        let bits = match self.k.name(d.name) {
            "PartialEq" => PARTIAL_EQ,
            "Eq" => EQ | PARTIAL_EQ,
            "PartialOrd" => PARTIAL_ORD | PARTIAL_EQ,
            "Ord" => CMP_TRAITS,
            _ => return Ok(None),
        };
        // An explicit `Rhs` (`PartialEq<u8>`) is not modeled: such a bound
        // is not checked.
        Ok(self.path_args(file, value).is_empty().then_some(bits))
    }
}

impl Adts {
    /// Whether `ty` implements every comparison trait of `flag` under
    /// the declared bounds and assumptions (over a body's universal
    /// `aliases`, [`Adts::implements_aliased`]).
    pub fn implements_cmp(&self, types: &Types, ty: TyId, flag: u8, aliases: &[Region]) -> bool {
        self.implements_cmp_with(types, ty, flag, false, aliases)
    }

    /// [`Adts::implements_cmp`], with `erased` an assumption applying
    /// whatever its regions ([`Adts::implements_erased`]). Each part
    /// needs only the bits no assumption gave it.
    pub(super) fn implements_cmp_with(
        &self,
        types: &Types,
        ty: TyId,
        flag: u8,
        erased: bool,
        aliases: &[Region],
    ) -> bool {
        let mut stack = vec![(ty, flag & CMP_TRAITS)];
        while let Some((ty, need)) = stack.pop() {
            let mut flag = need;
            let mut bits = need;
            while bits != 0 {
                let bit = bits.isolate_lowest_one();
                if self.assumed(types, ty, bit, aliases)
                    || erased && self.assumed_erased(types, ty, bit)
                {
                    flag &= !bit;
                }
                bits &= !bit;
            }
            if flag == 0 {
                continue;
            }
            match types.kind(ty) {
                TyKind::Never
                | TyKind::Pointer { .. }
                | TyKind::Function { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. } => {}
                TyKind::Prim(_) => {
                    if ty::as_float(ty).is_some() && flag & (EQ | ORD) != 0 {
                        return false;
                    }
                }
                TyKind::Reference { referent, .. } => stack.push((referent, flag)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                    stack.push((elem, flag))
                }
                // A pattern type implements no comparison.
                TyKind::Pattern { .. } | TyKind::Foreign { .. } => return false,
                // The library implements them for tuples of at most
                // twelve elements (rustc rejects `T: PartialEq` of a
                // 13-tuple).
                TyKind::Tuple(list) => {
                    let items = types.list(list);
                    if items.len() > MAX_TUPLE {
                        return false;
                    }
                    stack.extend(items.iter().map(|&t| (t, flag)));
                }
                TyKind::Adt { def, targs, .. } => {
                    let derived = self
                        .of_def
                        .get(&def)
                        .is_some_and(|&a| self.adts[a as usize].derives & flag == flag);
                    if !derived {
                        return false;
                    }
                    stack.extend(types.list(targs).iter().map(|&t| (t, flag)));
                }
                TyKind::Param { def, .. } => {
                    if self.param_bound(def) & flag != flag {
                        return false;
                    }
                }
                TyKind::Projection { def, .. } => {
                    if self.projection_bits(def) & flag != flag {
                        return false;
                    }
                }
                TyKind::FnItem { .. }
                | TyKind::Closure { .. }
                | TyKind::Opaque { .. }
                | TyKind::Dynamic { .. } => return false,
            }
        }
        true
    }
}

/// The longest tuple the library's comparison implementations cover.
const MAX_TUPLE: usize = 12;
