//! Type lengths (PA45): a type's nodes written out, as rustc's
//! `type_length_limit` counts them.
//!
//! Types are interned, so `(T, T)` nested `n` deep is `n` types of `2^n`
//! nodes, and what walks one (a substitution, an erasure) visits the
//! nodes. An instance over a longer type than [`MAX_LENGTH`] is refused
//! before any walk.

use super::ty::{List, TyId, TyKind, Types};

/// The most nodes of an instance's type arguments: a sixteenth of rustc's
/// default, since a type is walked here for each of its uses.
pub const MAX_LENGTH: u32 = 1 << 20;

impl Types {
    /// Adds the types `t` is made of to `out`, but a fn item's arguments.
    pub fn parts(&self, t: TyId, out: &mut Vec<TyId>) {
        match self.kind(t) {
            TyKind::Adt { targs: list, .. }
            | TyKind::Projection { targs: list, .. }
            | TyKind::Opaque { targs: list, .. }
            | TyKind::Closure { targs: list, .. }
            | TyKind::Dynamic { targs: list, .. }
            | TyKind::Tuple(list) => {
                out.extend_from_slice(self.list(list));
            }
            TyKind::ArrayN { elem, len } => out.extend([elem, len]),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => out.push(elem),
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => out.push(inner),
            TyKind::Function { params, result, .. } => {
                out.extend_from_slice(self.list(params));
                out.push(result);
            }
            TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::FnItem { .. }
            | TyKind::ConstValue { .. }
            | TyKind::Never
            | TyKind::Foreign { .. }
            | TyKind::Prim(_) => {}
        }
    }
}

/// The length of each type so far, at most [`u32::MAX`].
#[derive(Default)]
pub struct Lengths(Vec<u32>);

impl Lengths {
    /// Whether the arguments `targs` are longer than [`MAX_LENGTH`]. A
    /// type is made of earlier ones.
    pub fn exceeded(&mut self, types: &Types, targs: List) -> bool {
        let targs = types.list(targs);
        let mut parts = Vec::new();
        let end = targs.iter().max().map_or(0, |&t| t as usize + 1);
        for t in self.0.len()..end {
            types.parts(t as TyId, &mut parts);
            if let TyKind::FnItem { targs, .. } = types.kind(t as TyId) {
                parts.extend_from_slice(types.list(targs));
            }
            let length = self.total(&parts).saturating_add(1);
            self.0.push(length);
            parts.clear();
        }
        self.total(targs) > MAX_LENGTH
    }

    fn total(&self, types: &[TyId]) -> u32 {
        let of = |&t: &TyId| self.0.get(t as usize).copied().unwrap_or(1);
        types.iter().map(of).fold(0, u32::saturating_add)
    }
}
