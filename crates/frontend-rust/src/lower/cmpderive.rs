//! Derived equality: a deriving aggregate's or a tuple's `PartialEq::eq`
//! ([`crate::types::CmpBody::Derived`]), rustc's derived `eq`
//! (`rustc_builtin_macros::deriving::partial_eq`), as the reference
//! lowers a struct's (fixture `comparison/derived-record-native`).
//!
//! Both pointer parameters are spilled and read back. A struct's or a
//! tuple's fields are compared in order, each by its type's `eq` over the
//! two fields' addresses (the first field's at the operands' own); the
//! first unequal pair returns `false`, else `true`. An enum compares its
//! discriminants first (as `discriminant_value` reads them, niche
//! encodings included); equal ones select the variant whose fields are
//! compared so. A packed aggregate's field below its type's alignment is
//! copied into aligned storage first (rustc's derive copies packed fields
//! out, `{ self.f }`).

use super::{LResult, Lower, LowerError, UNSUPPORTED};
use crate::lowered::{Operand, Pred, Term, Ty};
use crate::types::ty::{TyId, TyKind};

/// One variant's compared fields: its discriminant (an enum's) and each
/// field's offset and type.
struct Group {
    discr: Option<u128>,
    fields: Vec<(u64, TyId)>,
}

impl Lower<'_> {
    /// Lowers derived `eq` instance `i` of `t`, whose fields' `eq`
    /// procedures are `callees` in field order.
    pub(super) fn derived_eq(&mut self, i: u32, t: TyId, callees: &[u32]) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let (is_enum, packed, groups) = self.derived_groups(t).ok_or_else(unsupported)?;
        if groups.iter().map(|g| g.fields.len()).sum::<usize>() != callees.len() {
            return Err(unsupported());
        }
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let a_slot = self.slot(Ty::Ptr);
        let b_slot = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(0), a_slot);
        self.store(Ty::Ptr, Operand::Param(1), b_slot);
        let a = self.load(Ty::Ptr, a_slot);
        let b = self.load(Ty::Ptr, b_slot);
        let mut callees = callees.iter().copied();
        if !is_enum {
            let fields = groups.first().map_or(&[][..], |g| &g.fields[..]);
            self.struct_eq((a, b), (fields, packed), &mut callees);
            self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I1, false, false);
            return Ok(());
        }
        let differ = self.label();
        let (discr, da) = self.discr_at(t, a).ok_or_else(unsupported)?;
        let (_, db) = self.discr_at(t, b).ok_or_else(unsupported)?;
        let same = self.cmp(Pred::Eq, discr, da, db);
        let next = self.label();
        self.terminate(Term::Branch {
            cond: same,
            then: next,
            els: differ,
        });
        self.start(next);
        let mask = u128::MAX >> (128 - discr.bits(self.platform));
        for group in groups.iter().filter(|g| !g.fields.is_empty()) {
            let value = self.p.int(group.discr.unwrap_or(0) & mask);
            let is = self.cmp(Pred::Eq, discr, da, value);
            let (this, other) = (self.label(), self.label());
            self.terminate(Term::Branch {
                cond: is,
                then: this,
                els: other,
            });
            self.start(this);
            self.compare_fields((a, b), (&group.fields, packed), &mut callees, differ);
            self.return_bool(true);
            self.start(other);
        }
        self.return_bool(true);
        self.start(differ);
        self.return_bool(false);
        self.finish(crate::lowered::SYM_INST + i, first, 2, Ty::I1, false, false);
        Ok(())
    }

    /// `return i1 value`.
    fn return_bool(&mut self, value: bool) {
        self.terminate(Term::Return {
            ty: Ty::I1,
            value: Operand::Int(u32::from(value)),
        });
    }

    /// A struct's or tuple's `fields` compared in order, numbered and laid
    /// out as the reference's (`comparison/derived-record-native`): field
    /// k's comparison continues at block k + 1, the last continuation
    /// returns `true`, and the shared `false` exit, numbered after it, is
    /// laid out before it. No field returns `true` at once.
    fn struct_eq(
        &mut self,
        (a, b): (Operand, Operand),
        (fields, packed): (&[(u64, TyId)], u32),
        callees: &mut impl Iterator<Item = u32>,
    ) {
        let Some(last) = fields.len().checked_sub(1) else {
            return self.return_bool(true);
        };
        let next: Vec<u32> = fields.iter().map(|_| self.label()).collect();
        let differ = self.label();
        for (k, &field) in fields.iter().enumerate() {
            let equal = self.field_equal((a, b), field, packed, callees);
            self.terminate(Term::Branch {
                cond: equal,
                then: next[k],
                els: differ,
            });
            if k < last {
                self.start(next[k]);
            }
        }
        self.start(differ);
        self.return_bool(false);
        self.start(next[last]);
        self.return_bool(true);
    }

    /// Whether field `(offset, ty)` of the aggregates at `a` and `b` is
    /// equal: the next of `callees` over the two fields' addresses.
    fn field_equal(
        &mut self,
        (a, b): (Operand, Operand),
        field: (u64, TyId),
        packed: u32,
        callees: &mut impl Iterator<Item = u32>,
    ) -> Operand {
        let callee = callees.next().expect("a callee per field");
        let fa = self.derived_field(a, field, packed);
        let fb = self.derived_field(b, field, packed);
        self.lib_call(callee, &[fa, fb], Ty::I1)
    }

    /// Compares an enum variant's `fields` (at their offsets from `a` and
    /// `b`; `packed`, the aggregate's packed alignment or 0) with the next
    /// `callees`, branching to `differ` at the first unequal pair.
    fn compare_fields(
        &mut self,
        (a, b): (Operand, Operand),
        (fields, packed): (&[(u64, TyId)], u32),
        callees: &mut impl Iterator<Item = u32>,
        differ: u32,
    ) {
        for &field in fields {
            let equal = self.field_equal((a, b), field, packed, callees);
            let next = self.label();
            self.terminate(Term::Branch {
                cond: equal,
                then: next,
                els: differ,
            });
            self.start(next);
        }
    }

    /// The address of field `(offset, ty)` of the aggregate at `base`; a
    /// packed field below its type's alignment, copied to aligned storage.
    fn derived_field(&mut self, base: Operand, (offset, ty): (u64, TyId), packed: u32) -> Operand {
        let at = match offset {
            0 => base,
            offset => {
                let dst = self.temp();
                let offset = self.p.int(u128::from(offset));
                self.emit(crate::lowered::Inst::Index { dst, base, offset });
                Operand::Temp(dst)
            }
        };
        let layout = *self.typed.layouts.get(ty);
        if packed == 0 || layout.size == 0 || layout.align <= packed {
            return at;
        }
        let slot = self.obj_slot(layout.size, layout.align);
        let dst = self.slot_addr(slot);
        self.transfer(ty, at, packed, dst, layout.align);
        self.slot_addr(slot)
    }

    /// The compared groups of derived `eq`'s `t` (a tuple, a struct or an
    /// enum, its instance record laid out): whether it is an enum, its
    /// packed alignment (0 unpacked), and each variant's fields.
    fn derived_groups(&self, t: TyId) -> Option<(bool, u32, Vec<Group>)> {
        let types = &self.typed.types;
        let layouts = &self.typed.layouts;
        if let TyKind::Tuple(items) = types.kind(t) {
            let fields = (0..types.list(items).len() as u32)
                .map(|k| (layouts.offset(t, k), types.list(items)[k as usize]))
                .collect();
            return Some((
                false,
                0,
                vec![Group {
                    discr: None,
                    fields,
                }],
            ));
        }
        let adts = &self.typed.adts;
        let a = adts.adts[adts.of_ty(types, t)? as usize];
        if a.is_union {
            return None;
        }
        let base = adts.variants[a.first as usize].first;
        let groups = (a.first..a.first + a.count)
            .map(|v| {
                let variant = adts.variants[v as usize];
                let fields = adts
                    .variant_fields(v)
                    .iter()
                    .enumerate()
                    .map(|(k, f)| {
                        let at = variant.first - base + k as u32;
                        (layouts.offset(t, at), f.ty)
                    })
                    .collect();
                Group {
                    discr: a.is_enum.then(|| adts.discrs[v as usize]),
                    fields,
                }
            })
            .collect();
        let packed = a.repr.packed;
        Some((a.is_enum, packed, groups))
    }
}
