//! Which trait impls a client may leave unstated until it states a type
//! that their header names.
//!
//! `impl From<Ipv4Addr> for u32` answers `u32: From<Ipv4Addr>`, which no
//! client asks before it states `Ipv4Addr`. Until then only an inference
//! variable can stand for the type, and `u32: From<_>` must stay ambiguous.
//! It does without this impl if two others answer it whatever the variable
//! turns out to be. So an impl waits for the one nominal type of its header
//! when two impls that never wait
//!
//! - match the header with types of their own in its place, of different
//!   heads, while the header's parameters may be any type: a goal that the
//!   header can meet, they can, and no shape is common to all its answers
//!   that this impl lacks;
//! - hold unconditionally: no condition drops one of them.
//!
//! An impl that overlaps a waiting one without naming its type overlaps
//! those two as well, so coherence misses nothing.

use super::Encoder;
use crate::metadata::index::ImplRow;
use crate::metadata::section;
use crate::names::{FxMap, NONE};
use crate::types::traits::head_key;
use crate::types::ty::{TyId, TyKind, Types};

/// How many impls of one trait and `Self` head are tried as the two.
const TRIED: usize = 64;
/// How many parts of a header are looked at: one with more never waits.
const PARTS: u32 = 256;

/// The impls that never wait and hold unconditionally, by the head of their
/// `Self` (all of one trait).
type Settled = FxMap<Option<u64>, Vec<u32>>;

impl Encoder<'_> {
    /// Sets the type that each impl of the sorted by-trait `rows` waits for.
    pub(super) fn waits(&self, rows: &mut [ImplRow]) {
        let traits = &self.typed.traits;
        for of in rows.chunk_by_mut(|a, b| a[..2] == b[..2]) {
            let mut open = Vec::new();
            let mut own = Vec::new();
            for row in of {
                let def = self.published.decls[row[4] as usize];
                let Some(&imp) = traits.impl_of.get(&def) else {
                    continue;
                };
                match self.nominal_in(imp) {
                    Some((ty, def)) => open.push((row, imp, ty, def)),
                    None => own.push(imp),
                }
            }
            let Some(&(_, imp, ..)) = open.first() else {
                continue;
            };
            let mut settled = Settled::default();
            self.settle_imported(&mut settled, traits.impls[imp as usize].tref.def);
            own.into_iter()
                .for_each(|imp| self.settle(&mut settled, imp));
            for (row, imp, ty, def) in open {
                let mut first = None;
                let others = [self.self_head(imp), None].map(|head| settled.get(&head));
                let two = (others.into_iter().flatten().flatten().take(TRIED))
                    .filter_map(|&other| self.stands_in(other, imp, ty))
                    .any(|head| *first.get_or_insert(head) != head);
                match self.identity_of(def).filter(|_| two) {
                    Some((krate, ordinal)) => (row[5], row[6]) = (krate, ordinal),
                    None => self.settle(&mut settled, imp),
                }
            }
        }
    }

    fn self_head(&self, imp: u32) -> Option<u64> {
        let types = &self.typed.types;
        let targs = self.typed.traits.impls[imp as usize].tref.targs;
        head_key(types, types.list(targs)[0])
    }

    /// Adds impl `imp`, which never waits, if it holds unconditionally.
    fn settle(&self, settled: &mut Settled, imp: u32) {
        let traits = &self.typed.traits;
        let def = traits.impls[imp as usize].self_def;
        let bounded = |def: u32| {
            let bits = self.typed.adts.param_bounds.get(&def);
            bits.is_some_and(|&bits| bits != 0)
        };
        let conditional = traits.negative.contains_key(&imp)
            || traits.reserved.contains_key(&imp)
            || !traits.preds_of(def).is_empty()
            || self.typed.params_of(def).iter().any(|p| bounded(p.def));
        if !conditional {
            settled.entry(self.self_head(imp)).or_default().push(imp);
        }
    }

    /// Adds the imported impls of `of` that no client leaves unstated.
    fn settle_imported(&self, settled: &mut Settled, of: u32) {
        let imported = &self.k.imported;
        let Some((home, ordinal)) = imported.origin(of) else {
            return;
        };
        for (c, artifact) in (0..).zip(&imported.graph.crates) {
            if !imported.is_linked(c) {
                continue;
            }
            let Some(krate) = imported
                .crate_in(c, home)
                .filter(|_| artifact.source.is_some())
            else {
                continue;
            };
            for row in artifact.impls_by(section::IMPLS_BY_TRAIT, krate, ordinal) {
                let def = imported.def_of(c, row.ordinal);
                if let (None, Some(&imp)) = (row.waits, self.typed.traits.impl_of.get(&def)) {
                    self.settle(settled, imp);
                }
            }
        }
    }

    /// The one nominal type in impl `imp`'s header besides its `Self`'s
    /// head, with its definition, if the impl may wait for it.
    fn nominal_in(&self, imp: u32) -> Option<(TyId, u32)> {
        let traits = &self.typed.traits;
        let types = &self.typed.types;
        if traits.negative.contains_key(&imp)
            || traits.reserved.contains_key(&imp)
            || traits.spec_parent.contains_key(&imp)
        {
            return None;
        }
        let mut parts = types.list(traits.impls[imp as usize].tref.targs).to_vec();
        let own = match types.kind(parts[0]) {
            TyKind::Adt { def, .. } => def,
            _ => NONE,
        };
        let mut found: Option<(TyId, u32)> = None;
        let mut left = PARTS;
        while let Some(t) = parts.pop() {
            left = left.checked_sub(1)?;
            let named = match types.kind(t) {
                TyKind::Adt { def, targs, .. } if def == own => {
                    parts.extend(types.list(targs));
                    continue;
                }
                TyKind::Adt { def, .. } => def,
                TyKind::Dynamic { shape, .. } => types.dyn_shape(shape).principal,
                TyKind::ConstValue { ty, .. } if !matches!(types.kind(ty), TyKind::Prim(_)) => {
                    return None;
                }
                TyKind::Prim(_)
                | TyKind::Never
                | TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::ConstValue { .. } => continue,
                _ => {
                    parts.extend(parts_of(types, t)?);
                    continue;
                }
            };
            if named == NONE || found.is_some_and(|(before, _)| before != t) {
                return None;
            }
            found = Some((t, named));
        }
        found
    }

    /// Whether impl `other` meets every goal without `ty` that impl `imp`
    /// can: its header is `imp`'s with a type of its own for `ty`, whose
    /// head is returned. (`impl<T> From<T> for T` stands in for every
    /// `From<ty> for u8` with `u8`.)
    fn stands_in(&self, other: u32, imp: u32, ty: TyId) -> Option<u64> {
        let traits = &self.typed.traits;
        let types = &self.typed.types;
        let [other, imp] = [other, imp].map(|at| &traits.impls[at as usize]);
        let is_const = |def| traits.const_items.contains_key(&def);
        if is_const(imp.self_def) && !is_const(other.self_def) {
            return None;
        }
        let pairs = types.list(other.tref.targs).iter().copied();
        let mut pairs: Vec<(TyId, TyId)> = pairs
            .zip(types.list(imp.tref.targs).iter().copied())
            .collect();
        let mut bound: Vec<(u32, TyId)> = Vec::new();
        let mut value = None;
        let mut left = PARTS;
        while let Some((own, of)) = pairs.pop() {
            left = left.checked_sub(1)?;
            if of == ty {
                if *value.get_or_insert(own) != own {
                    return None;
                }
                continue;
            }
            match types.kind(own) {
                TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => {
                    let known = bound.iter().find(|b| b.0 == def);
                    let sized = types.is_unsized_param(def) || types.is_sized(of);
                    if known.is_some_and(|b| b.1 != of) || !sized || mentions(types, of, ty) {
                        return None;
                    }
                    bound.push((def, of));
                }
                _ if own == of && !mentions(types, of, ty) => {}
                kind if same_form(types, kind, types.kind(of)) => {
                    let (own, of) = (parts_of(types, own)?, parts_of(types, of)?);
                    pairs.extend(own.into_iter().zip(of));
                }
                _ => return None,
            }
        }
        // A parameter's value is what the rest of the header makes it.
        let value = match types.kind(value?) {
            TyKind::Param { def, .. } => bound.iter().find(|b| b.0 == def)?.1,
            _ => value?,
        };
        (types.is_sized(value) || !types.is_sized(ty)).then(|| head_key(types, value))?
    }
}

/// Whether types of the two forms are equal once their parts are.
fn same_form(types: &Types, a: TyKind, b: TyKind) -> bool {
    use TyKind::*;
    match (a, b) {
        (Tuple(a), Tuple(b)) => types.list(a).len() == types.list(b).len(),
        (Slice(_), Slice(_)) | (ArrayN { .. }, ArrayN { .. }) => true,
        (
            Array { len_lo, len_hi, .. },
            Array {
                len_lo: lo,
                len_hi: hi,
                ..
            },
        ) => (len_lo, len_hi) == (lo, hi),
        (Pointer { mutable: a, .. }, Pointer { mutable: b, .. })
        | (Reference { mutable: a, .. }, Reference { mutable: b, .. }) => a == b,
        (Adt { def: a, .. }, Adt { def: b, .. }) => a == b,
        _ => false,
    }
}

/// The types and const terms of a compound type `t`, regions apart; none of
/// a form that is only compared whole.
fn parts_of(types: &Types, t: TyId) -> Option<Vec<TyId>> {
    Some(match types.kind(t) {
        TyKind::Tuple(list) | TyKind::Adt { targs: list, .. } => types.list(list).to_vec(),
        TyKind::Slice(inner)
        | TyKind::Array { elem: inner, .. }
        | TyKind::Pointer { pointee: inner, .. }
        | TyKind::Reference {
            referent: inner, ..
        } => vec![inner],
        TyKind::ArrayN { elem, len } => vec![elem, len],
        _ => return None,
    })
}

/// Whether `ty` is `t` or a part of it, or may be.
fn mentions(types: &Types, t: TyId, ty: TyId) -> bool {
    let mut parts = vec![t];
    let mut left = PARTS;
    while let Some(t) = parts.pop() {
        if t == ty || left == 0 {
            return true;
        }
        left -= 1;
        parts.extend(parts_of(types, t).unwrap_or_default());
    }
    false
}
