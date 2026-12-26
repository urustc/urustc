//! The library slice iterators' procedures: an iterator's formation from
//! a slice or array reference, its `next` and `Iter`'s `clone`, as the
//! reference emits them (`iteration/shared-collections`,
//! `iteration/clone`). An iterator is its slice's wide reference: the
//! address, then the length at 8.

use super::cmplib::Held;
use super::{LResult, Lower, LowerError, UNSUPPORTED};
use crate::lowered::{BinOp, ConvOp, Inst, Operand, Pred, Term, Ty};
use crate::names::NONE;
use crate::types::CmpBody;
use crate::types::ty::{TyId, TyKind};

impl Lower<'_> {
    /// Lowers slice iterator instance `i` of body `body`.
    pub(super) fn slice_iter_instance(&mut self, i: u32, body: CmpBody) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let instance = self.mono.instances[i as usize];
        let types = &self.typed.types;
        let TyKind::FnItem { sig, .. } = types.kind(instance.item) else {
            return Err(unsupported());
        };
        let TyKind::Function { params, result, .. } = types.kind(sig) else {
            return Err(unsupported());
        };
        let input = types.list(params)[0];
        let TyKind::Reference { referent, .. } = types.kind(input) else {
            return Err(unsupported());
        };
        match body {
            CmpBody::SliceInto => self.slice_into(i),
            CmpBody::ArrayInto => {
                let TyKind::Array { len_lo, len_hi, .. } = types.kind(referent) else {
                    return Err(unsupported());
                };
                self.array_into(i, u64::from(len_hi) << 32 | u64::from(len_lo));
                Ok(())
            }
            CmpBody::SliceNext => self.slice_next(i, (referent, result)),
            CmpBody::IterClone => {
                self.iter_clone(i);
                Ok(())
            }
            CmpBody::CopyClone => self.copy_clone(i, referent),
            _ => Err(unsupported()),
        }
    }

    /// `into_iter` for `&[T]` or `iter`: the wide reference copied in,
    /// moved through two slots and copied out.
    fn slice_into(&mut self, i: u32) -> LResult<()> {
        let (size, align) = self.wide_shape();
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let slots = [
            self.obj_slot(size, align),
            self.obj_slot(size, align),
            self.obj_slot(size, align),
        ];
        let dst = self.slot_addr(slots[0]);
        self.copy_obj(size, align, Operand::Param(1), dst);
        for pair in slots.windows(2) {
            let src = self.slot_addr(pair[0]);
            let dst = self.slot_addr(pair[1]);
            self.copy_obj(size, align, src, dst);
        }
        let src = self.slot_addr(slots[2]);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            2,
            Ty::Void,
            false,
            false,
        );
        Ok(())
    }

    /// `into_iter` for `&[T; N]`: the address spilled and read back,
    /// stored with the length `len`, then copied out through a slot.
    fn array_into(&mut self, i: u32, len: u64) {
        let (size, align) = self.wide_shape();
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let spilled = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(1), spilled);
        let at = self.load(Ty::Ptr, spilled);
        let wide = self.obj_slot(size, align);
        self.store(Ty::Ptr, at, wide);
        let len = self.p.int(u128::from(len));
        self.store_at(wide, self.word_align(), self.word, len);
        let copy = self.obj_slot(size, align);
        let src = self.slot_addr(wide);
        let dst = self.slot_addr(copy);
        self.copy_obj(size, align, src, dst);
        let src = self.slot_addr(copy);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            2,
            Ty::Void,
            false,
            false,
        );
    }

    /// `Iter`'s `clone`: the receiver spilled and read back, the
    /// iterator copied through two slots to the result.
    fn iter_clone(&mut self, i: u32) {
        let (size, align) = self.wide_shape();
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let receiver = self.slot(Ty::Ptr);
        let slots = [self.obj_slot(size, align), self.obj_slot(size, align)];
        self.store(Ty::Ptr, Operand::Param(1), receiver);
        let at = self.load(Ty::Ptr, receiver);
        let dst = self.slot_addr(slots[0]);
        self.copy_obj(size, align, at, dst);
        let src = self.slot_addr(slots[0]);
        let dst = self.slot_addr(slots[1]);
        self.copy_obj(size, align, src, dst);
        let src = self.slot_addr(slots[1]);
        self.copy_obj(size, align, src, Operand::Param(0));
        self.terminate(Term::ReturnVoid);
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            2,
            Ty::Void,
            false,
            false,
        );
    }

    /// `Clone::clone` of `Copy` type `t`: the receiver spilled and read
    /// back, the referent copied into a slot and returned as `t` passes
    /// (a zero-sized one returns nothing).
    fn copy_clone(&mut self, i: u32, t: TyId) -> LResult<()> {
        if matches!(self.repr(t), Some(super::aggr::Repr::Zero)) {
            self.begin();
            let first = self.p.types.len() as u32;
            self.p.types.push(Ty::Ptr);
            self.terminate(Term::ReturnVoid);
            self.finish(
                crate::lowered::SYM_INST + i,
                first,
                1,
                Ty::Void,
                false,
                false,
            );
            return Ok(());
        }
        let held = self.held(t)?;
        let out = u32::from(matches!(held, Held::Obj(..)));
        self.begin();
        let first = self.p.types.len() as u32;
        if out == 1 {
            self.push_result_place();
        }
        self.p.types.push(Ty::Ptr);
        let receiver = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(out), receiver);
        let at = self.load(Ty::Ptr, receiver);
        let slot = match held {
            Held::Scalar(ty) => {
                let value = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: value,
                    ty,
                    ptr: at,
                });
                let slot = self.slot(ty);
                self.store(ty, Operand::Temp(value), slot);
                slot
            }
            Held::Abi(_, size, align) | Held::Obj(size, align) => {
                let slot = self.obj_slot(size, align);
                let dst = self.slot_addr(slot);
                self.copy_obj(size, align, at, dst);
                slot
            }
        };
        self.return_held(held, slot, (&[slot], NONE));
        let (params, ret) = match held {
            Held::Obj(..) => (2, Ty::Void),
            Held::Scalar(ty) | Held::Abi(ty, ..) => (1, ty),
        };
        self.finish(
            crate::lowered::SYM_INST + i,
            first,
            params,
            ret,
            false,
            false,
        );
        Ok(())
    }

    /// Fills object slot `copy` by `fill` (given its address), then copies
    /// it to slot `state`.
    fn copy_through(&mut self, copy: u32, state: u32, fill: impl FnOnce(&mut Self, Operand)) {
        let (size, align) = self.wide_shape();
        let dst = self.slot_addr(copy);
        fill(self, dst);
        let src = self.slot_addr(copy);
        let dst = self.slot_addr(state);
        self.copy_obj(size, align, src, dst);
    }

    /// A wide reference's length at `base` (its second word).
    fn length_at(&mut self, base: Operand) -> Operand {
        let len_at = self.temp();
        self.emit(Inst::Index {
            dst: len_at,
            base,
            offset: Operand::Int(self.word_align()),
        });
        let len = self.temp();
        self.emit(Inst::LoadPtr {
            dst: len,
            ty: self.word,
            ptr: Operand::Temp(len_at),
        });
        Operand::Temp(len)
    }

    /// `value` stored at byte `offset` of object slot `slot`.
    fn store_at(&mut self, slot: u32, offset: u32, ty: Ty, value: Operand) {
        let base = self.slot_addr(slot);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base,
            offset: Operand::Int(offset),
        });
        self.emit(Inst::StorePtr {
            ty,
            value,
            ptr: Operand::Temp(dst),
        });
    }

    /// An iterator's `next`: the iterator copied out of the receiver; an
    /// empty one returns `None` (the null address), else the rest (the
    /// address stepped by one element, the length less one) is stored
    /// back and the first element's address returned. `IterMut`'s checks
    /// the length in place and reads the slice through `ptr::read`'s
    /// intrinsic once it is not empty (`mutable-collections`).
    fn slice_next(&mut self, i: u32, (iter, result): (TyId, TyId)) -> LResult<()> {
        let unsupported = || LowerError::new(0, 0, UNSUPPORTED);
        let TyKind::Adt { targs, .. } = self.typed.types.kind(iter) else {
            return Err(unsupported());
        };
        let elem = self.typed.types.list(targs)[0];
        let stride = self.typed.layouts.get(elem).size;
        let Held::Abi(ret, rsize, ralign) = self.held(result)? else {
            return Err(unsupported());
        };
        let (size, align) = self.wide_shape();
        self.begin();
        let first = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        let receiver = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, Operand::Param(0), receiver);
        let at = self.load(Ty::Ptr, receiver);
        let (state, copy) = (self.obj_slot(size, align), self.obj_slot(size, align));
        let reads = self.is_iter_mut_next(i);
        let held = match reads {
            // The place `*self`: its address is read, its length checked.
            true => {
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: Ty::Ptr,
                    ptr: at,
                });
                None
            }
            false => {
                self.copy_through(copy, state, |l, dst| l.copy_obj(size, align, at, dst));
                Some(self.load(Ty::Ptr, state))
            }
        };
        let base = match reads {
            true => at,
            false => self.slot_addr(state),
        };
        let len = self.length_at(base);
        let zero = self.p.int(0);
        let empty = self.cmp(Pred::Eq, self.word, len, zero);
        let empty = self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, empty);
        let (none, some) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: empty,
            then: none,
            els: some,
        });
        self.start(some);
        let (head, len) = match held {
            Some(head) => (head, len),
            None => {
                self.copy_through(copy, state, |l, dst| {
                    l.read_intrinsic((size, align), elem, (dst, at))
                });
                let head = self.load(Ty::Ptr, state);
                let base = self.slot_addr(state);
                (head, self.length_at(base))
            }
        };
        let one = self.p.int(1);
        let rest_len = self.bin(BinOp::Sub, self.word, len, one);
        let rest = match stride {
            0 => head,
            _ => {
                let dst = self.temp();
                self.emit(Inst::Index {
                    dst,
                    base: head,
                    offset: Operand::Int(stride as u32),
                });
                Operand::Temp(dst)
            }
        };
        let rest_slot = self.obj_slot(size, align);
        self.store(Ty::Ptr, rest, rest_slot);
        self.store_at(rest_slot, self.word_align(), self.word, rest_len);
        let src = self.slot_addr(rest_slot);
        self.copy_obj(size, align, src, at);
        let some_slot = self.obj_slot(rsize, ralign);
        self.store(Ty::Ptr, head, some_slot);
        let value = self.load(ret, some_slot);
        self.terminate(Term::Return { ty: ret, value });
        self.start(none);
        let none_slot = self.obj_slot(rsize, ralign);
        self.store(Ty::Ptr, Operand::Null, none_slot);
        let value = self.load(ret, none_slot);
        self.terminate(Term::Return { ty: ret, value });
        self.finish(crate::lowered::SYM_INST + i, first, 1, ret, false, false);
        Ok(())
    }

    /// Whether instance `i` is `<slice::IterMut<'_, T> as Iterator>::next`.
    pub(super) fn is_iter_mut_next(&self, i: u32) -> bool {
        let Some(proc) = self.mono.lib_callees.get(&i) else {
            return false;
        };
        if !matches!(proc.body, crate::types::CmpBody::SliceNext) {
            return false;
        }
        let types = &self.typed.types;
        let TyKind::FnItem { sig, .. } = types.kind(self.mono.instances[i as usize].item) else {
            return false;
        };
        let TyKind::Function { params, .. } = types.kind(sig) else {
            return false;
        };
        let Some(&input) = types.list(params).first() else {
            return false;
        };
        let TyKind::Reference { referent, .. } = types.kind(input) else {
            return false;
        };
        matches!(types.kind(referent), TyKind::Adt { def, .. } if def == self.k.library.slice_iter_mut)
    }
}
