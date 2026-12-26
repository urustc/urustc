//! A struct value's unsizing coercion (body IR's `CastKind::Unsize`;
//! rustc's `coerce_unsized_into`): a fresh object of the target type,
//! each field copied from the source's except the one whose type
//! changes, rebuilt in turn; a pointer field takes the source's address
//! and the unsizing's metadata (the object's vtable the monomorphizer
//! selected for the value, or the array's constant length); an object
//! pointer keeps its pair, its vtable the upcast table when the target
//! object differs.

use super::aggr::{Addr, At, Repr};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{Operand, Ty};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

impl Lower<'_> {
    /// Body value `value` of a struct type: operand `inner`'s value
    /// rebuilt at the target type.
    pub(super) fn struct_unsize(
        &mut self,
        frame: Frame,
        value: u32,
        inner: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let from = self.b.values[frame.values + inner as usize].ty;
        let to = self.b.values[frame.values + value as usize].ty;
        let Repr::Obj { size, align, .. } = self.repr_at(frame, to, node)? else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        // A scalar source (alloc's `NonNull<T>` inside `Box<T>`, a single
        // thin pointer) is spilled to a slot of its layout first.
        let (src, from_align) = match self.repr_at(frame, from, node)? {
            Repr::Obj { align, .. } => (self.f.val_slots[inner as usize], align),
            Repr::Scalar(ty) => {
                let l = *self.typed.layouts.get(from);
                let a = self.operand(frame, inner, node)?;
                let slot = self.obj_slot(l.size, l.align);
                self.store_scalar_at(
                    frame,
                    ty,
                    a,
                    At {
                        addr: Addr::Slot(slot),
                        align: l.align,
                    },
                );
                (slot, l.align)
            }
            Repr::Zero => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        if src == NONE {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let slot = self.obj_slot(size, align);
        let src = At {
            addr: Addr::Slot(src),
            align: from_align,
        };
        let dst = At {
            addr: Addr::Slot(slot),
            align,
        };
        self.unsize_into(frame, value, (from, src), (to, dst), node)?;
        self.f.val_slots[value as usize] = slot;
        Ok(None)
    }

    /// Stores the value of type `from` at `src` as type `to` at `dst`.
    fn unsize_into(
        &mut self,
        frame: Frame,
        value: u32,
        (from, src): (TyId, At),
        (to, dst): (TyId, At),
        node: u32,
    ) -> LResult<()> {
        let types = &self.typed.types;
        match (types.kind(from), types.kind(to)) {
            (TyKind::Adt { def, .. }, TyKind::Adt { def: d, .. }) if def == d => {
                let adts = &self.typed.adts;
                let Some(&adt) = adts.of_def.get(&def) else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                let a = adts.adts[adt as usize];
                let v = adts.variants[a.first as usize];
                if a.is_enum {
                    return Err(self.error(frame, node, UNSUPPORTED));
                }
                for at in 0..v.count {
                    let (Some(f), Some(g)) = (
                        adts.field_in(types, from, v.first + at),
                        adts.field_in(types, to, v.first + at),
                    ) else {
                        return Err(self.error(frame, node, UNSUPPORTED));
                    };
                    let (fo, go) = (
                        self.typed.layouts.offset(from, at),
                        self.typed.layouts.offset(to, at),
                    );
                    let s = self.offset_at(frame, src, fo);
                    let d = self.offset_at(frame, dst, go);
                    let same = f == g
                        || types
                            .find_erased(f)
                            .is_some_and(|e| Some(e) == types.find_erased(g));
                    match same {
                        true => self.copy_field(frame, f, s, d, node)?,
                        false => self.unsize_into(frame, value, (f, s), (g, d), node)?,
                    }
                }
                Ok(())
            }
            (
                TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. },
                TyKind::Reference { .. } | TyKind::Pointer { .. },
            ) if types.is_thin(x) => {
                let data = self.load_at(frame, Ty::Ptr, src);
                let (meta, ty) = match self.object_meta(frame, value) {
                    Some(table) => (table, Ty::Ptr),
                    None => match self.tail_len(x) {
                        Some(len) => (len, self.word),
                        None => return Err(self.error(frame, node, UNSUPPORTED)),
                    },
                };
                self.store_scalar_at(frame, Ty::Ptr, data, dst);
                let at = self.offset_at(frame, dst, self.word_size());
                self.store_scalar_at(frame, ty, meta, at);
                Ok(())
            }
            // A pointer to an object (or an object-tailed struct, alloc's
            // `RcInner<dyn Tr>`) to fewer auto traits' or a supertrait's
            // (alloc's `Box<dyn Error + Send + Sync>` to `Box<dyn Error>`):
            // the source's pair, its table the upcast's.
            (
                TyKind::Reference { referent: x, .. } | TyKind::Pointer { pointee: x, .. },
                TyKind::Reference { .. } | TyKind::Pointer { .. },
            ) if self.meta_ty(x) == Ty::Ptr => {
                let data = self.load_at(frame, Ty::Ptr, src);
                let at = self.offset_at(frame, src, self.word_size());
                let table = self.load_at(frame, Ty::Ptr, at);
                let table = self.struct_upcast_table(frame, value, table);
                self.store_scalar_at(frame, Ty::Ptr, data, dst);
                let at = self.offset_at(frame, dst, self.word_size());
                self.store_scalar_at(frame, Ty::Ptr, table, at);
                Ok(())
            }
            // A pattern type has its base's layout (core's `NonNull<T>`
            // field `pattern_type!(*const T is !null)`).
            (TyKind::Pattern { base: x, .. }, TyKind::Pattern { base: y, .. }) => {
                self.unsize_into(frame, value, (x, src), (y, dst), node)
            }
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// Copies the field of type `t` at `src` to `dst`.
    fn copy_field(&mut self, frame: Frame, t: TyId, src: At, dst: At, node: u32) -> LResult<()> {
        match self.repr_at(frame, t, node)? {
            Repr::Zero => {}
            Repr::Scalar(ty) => {
                let v = self.load_at(frame, ty, src);
                self.store_scalar_at(frame, ty, v, dst);
            }
            Repr::Obj { .. } => {
                let (s, d) = (self.copy_end(frame, src), self.copy_end(frame, dst));
                self.transfer(t, s, src.align, d, dst.align);
            }
        }
        Ok(())
    }
}
