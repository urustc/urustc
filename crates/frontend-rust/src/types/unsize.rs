//! Struct unsizing over the actual final field (PA22).
//!
//! rustc's struct `Unsize` rule: struct `S`'s unsizing parameters are
//! the type and const parameters its last field names and no other field
//! does; `S<A>` unsizes to `S<B>` when the arguments outside them agree
//! (up to regions, which PA15 relates) and the last field instantiated
//! with `A` and normalized unsizes to it instantiated with `B` (an array
//! to a slice of its element, or again a struct). The last field may be
//! a projection (`tail: T::Out`): several parameters may change,
//! including marker types that only select a definition and need not
//! unsize themselves (`projected-marker-change`). A tail that is the
//! parameter itself keeps PA18's direct path ([`Adts::tail_param`]).
//!
//! The per-struct facts are computed once per definition
//! ([`Adts::unsizing`]); the instantiated tails are formed only at an
//! unsizing coercion. Lowering reads the source's actual final field
//! through the storage tail owner ([`super::tails`],
//! [`Adts::sized_tail`]), from its instance record, whose projection
//! fields are already normalized.

use super::adt::Adts;
use super::body::Body;
use super::infer::T;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};

/// A reference coercion whose referent only unsizes to the target's
/// after implicit dereferences (rustc: no coercion applies, E0308).
pub const UNSIZE_DEREF: &str = "unsizing cannot follow implicit reference dereferences";

/// How a struct unsizes: its last field's template type and its
/// unsizing parameters as argument positions (bit `i`: argument `i`).
#[derive(Clone, Copy, Debug)]
pub struct Unsizing {
    pub field: TyId,
    pub params: u64,
}

impl Adts {
    /// Struct `def`'s [`Unsizing`], memoized per definition; `None` for
    /// an enum, a struct without fields, one whose last field names no
    /// parameter of its own, or one past 64 type and const parameters.
    pub fn unsizing(&self, types: &Types, def: u32) -> Option<Unsizing> {
        if let Some(&known) = self.unsizings.borrow().get(&def) {
            return known;
        }
        let found = self.find_unsizing(types, def);
        self.unsizings.borrow_mut().insert(def, found);
        found
    }

    fn find_unsizing(&self, types: &Types, def: u32) -> Option<Unsizing> {
        let a = self.adts[*self.of_def.get(&def)? as usize];
        if a.is_enum {
            return None;
        }
        let (last, rest) = self.variant_fields(a.first).split_last()?;
        let mut others = 0;
        for f in rest {
            others |= params_named(types, f.ty)?;
        }
        let params = params_named(types, last.ty)? & !others;
        (params != 0).then_some(Unsizing {
            field: last.ty,
            params,
        })
    }
}

/// The type and const parameter positions `ty` names, as bits; `None`
/// past position 63.
fn params_named(types: &Types, ty: TyId) -> Option<u64> {
    let mut bits = 0u64;
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                if index >= 64 {
                    return None;
                }
                bits |= 1 << index;
            }
            TyKind::Tuple(list) => stack.extend_from_slice(types.list(list)),
            TyKind::Adt { targs, .. }
            | TyKind::FnItem { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. }
            | TyKind::Dynamic { targs, .. } => {
                stack.extend_from_slice(types.list(targs));
            }
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            TyKind::ArrayN { elem, len } => {
                stack.push(elem);
                stack.push(len);
            }
            TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. } => {
                stack.push(x)
            }
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(types.list(params));
                stack.push(result);
            }
            TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_)
            | TyKind::ConstValue { .. } => {}
        }
    }
    Some(bits)
}

impl Body<'_, '_> {
    /// The normalized last fields struct `def` instantiated by `(args,
    /// targs)` of the source and of the target compares when the
    /// arguments outside its unsizing parameters have the same shape;
    /// `None` when they differ or `def` does not unsize so.
    pub(super) fn struct_tails(
        &mut self,
        def: u32,
        (ra, a): (List, List),
        (rb, b): (List, List),
    ) -> Option<(TyId, TyId)> {
        let u = self.cx.out.records.unsizing(&self.cx.out.types, def)?;
        let types = &self.cx.out.types;
        let (x, y): (Vec<TyId>, Vec<TyId>) = (types.list(a).to_vec(), types.list(b).to_vec());
        if x.len() != y.len() {
            return None;
        }
        for (at, (&p, &q)) in x.iter().zip(&y).enumerate() {
            if at < 64 && u.params & 1 << at != 0 {
                continue;
            }
            if !self.same_shape(T::canon(p), T::canon(q)) {
                return None;
            }
        }
        let env = self.env();
        let mut tail = |regions: List, args: &[TyId]| {
            let types = &mut self.cx.out.types;
            let regions: Vec<Region> = types
                .list(regions)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            let t = types.subst(
                u.field,
                Subst {
                    regions: Some(&regions),
                    types: args,
                },
            );
            self.cx.normalize_assuming(t, &env)
        };
        Some((tail(ra, &x), tail(rb, &y)))
    }

    /// The semantic view's unsizing check of an autoref'd receiver
    /// `borrow` meeting its formal as the body ends: its referent's struct
    /// tail, as a reference argument's coercion interns it (PA26 loop 157
    /// `item-outlives-iterator`: `&'3 mut [V]` after `i.next()`'s `&'5 mut
    /// IterMut<'3, V>`).
    pub(super) fn receiver_tail(&mut self, borrow: TyId) {
        if borrow == crate::names::NONE {
            return;
        }
        let TyKind::Reference { referent, .. } = self.cx.out.types.kind(borrow) else {
            return;
        };
        if let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(referent)
            && args != List::EMPTY
        {
            let _ = self.struct_tails(def, (args, targs), (args, targs));
        }
    }

    /// Whether referent `x` reaches, through one or more references, a
    /// referent that unsizes to `y` (`&&[u8; 2]` as `&[u8]`: PA22
    /// `array-deref-unsize`, `struct-deref-unsize`).
    pub(super) fn deref_unsizes(&mut self, x: T, y: T) -> bool {
        let Some(mut x) = x.as_canon() else {
            return false;
        };
        while let TyKind::Reference { referent, .. } = self.cx.out.types.kind(x) {
            x = referent;
            if self.unsizes(T::canon(x), y) {
                return true;
            }
        }
        false
    }
}
