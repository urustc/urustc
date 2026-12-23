//! Range indexes of arrays and slices (PA26): `a[r]` for a `Range<usize>`
//! `r` is the place `*index(&a, r)` of rustc's `Index<Range<usize>>` for
//! `[T]` (`index_mut(&mut a, r)` where it is used mutably), so the base
//! is borrowed before the index is evaluated and no constant context
//! allows it.
//!
//! The implementation is the compiler's own: the call's facts are an
//! overloaded index's, but the callee is the function type `for<'a>
//! fn(&'a Base, Range<usize>) -> &'a [T]` and no item, so no trait has to
//! be published and no obligation is owed. BodyIR projects the subslice
//! ([`crate::bodies::ProjKind::Range`]), which checks the bounds.

use super::TResult;
use super::body::{Body, PFact};
use super::infer::{Shape, T, View};
use super::ty::{self, List, Region, TyId, TyKind, Types};
use crate::literal::IntTy;
use crate::names::NONE;
use crate::syntax::NodeId;

/// Whether index callee `callee` is the builtin range index.
pub fn is_builtin(types: &Types, callee: TyId) -> bool {
    matches!(types.kind(callee), TyKind::Function { .. })
}

impl Body<'_, '_> {
    /// Whether index type `t` is the library's `Range`.
    pub(super) fn is_range(&mut self, t: T) -> bool {
        let range = self.cx.k.library.range;
        range != NONE && matches!(self.view(t), View::Adt(def, _) if def == range)
    }

    /// Types index `node` of `base`, an array or slice of `elem`, by
    /// `index`, a range of type `ti`: the subslice. `auto` is the
    /// position after the base's facts, the last of which is its
    /// `AutoDeref` when `derefs` references were dereferenced; that
    /// becomes the call's fact, so no recorded position moves.
    pub(super) fn range_index(
        &mut self,
        node: NodeId,
        (base, elem): (T, T),
        (auto, derefs): (usize, u8),
        (index, ti): (NodeId, T),
    ) -> TResult<T> {
        let usize = T::canon(ty::int_ty(IntTy::Usize));
        let range = self.cx.k.library.range;
        let want = self.inf.adt(range, List::EMPTY, &[usize]);
        self.coerce(index, ti, want)?;
        let result = self.inf.shape(Shape::Slice(elem));
        let [call, method] = self.range_facts(node, (base, want, result), derefs, 1);
        let at = match derefs {
            0 => {
                self.fact(node, call);
                self.facts.len() - 1
            }
            _ => {
                self.facts[auto - 1].1 = call;
                auto - 1
            }
        };
        self.fact(node, method);
        let uses = self.region_uses.len();
        self.index_calls
            .insert(node.index(), (base, want, derefs, (at, uses)));
        Ok(result)
    }

    /// The `Call` and `Method` facts of the builtin index `node` of a
    /// `base` below `derefs` references by `range`, whose place is a
    /// `slice`, borrowing by `borrow` (1 shared, 2 mutable).
    fn range_facts(
        &mut self,
        node: NodeId,
        (base, range, slice): (T, T, T),
        derefs: u8,
        borrow: u8,
    ) -> [PFact; 2] {
        let mutable = borrow == 2;
        let call = |b: &mut Self, binders, region| {
            let receiver = b.reference(mutable, region, base);
            let result = b.reference(mutable, region, slice);
            b.inf.function(binders, &[receiver, range], result, false)
        };
        let callee = call(self, 1, Region::bound(0, 0));
        let region = self.fresh_region(node, "call-argument");
        let signature = call(self, 0, region);
        [
            PFact::Call { signature },
            PFact::Method {
                callee,
                derefs,
                borrow,
                unsize: false,
            },
        ]
    }

    /// Makes the builtin index `node`, recorded as `(base, range, derefs,
    /// positions)`, the mutable one.
    pub(super) fn mutable_range(
        &mut self,
        node: NodeId,
        (base, range, derefs, (at, _)): (T, T, u8, (usize, usize)),
    ) {
        let elem = match self.view(base) {
            View::Array(elem, _) | View::ArrayN(elem, _) | View::Slice(elem) => elem,
            _ => unreachable!("a range index's base"),
        };
        let slice = self.inf.shape(Shape::Slice(elem));
        let [call, method] = self.range_facts(node, (base, range, slice), derefs, 2);
        self.facts[at].1 = call;
        // The `Method` fact is after the index's own.
        let found = self.facts[at..]
            .iter()
            .position(|f| f.0 == node.index() && matches!(f.1, PFact::Method { .. }));
        let method_at = found.expect("a range index's callee");
        self.facts[at + method_at].1 = method;
    }
}
