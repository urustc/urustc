//! Memory, bit and float intrinsics at runtime: a source core's declared
//! intrinsics its consumers' instances call, expanded in place
//! ([`super::declintrinsic`]). Only the run's behavior is observable, so
//! each is the plainest correct expansion:
//!
//! - `write_via_move::<T>(p, v)`: `v` stored or copied to `p`;
//!   `write_box_via_move::<T>(b, v)` to `b`'s pointer, `b` the result;
//! - `copy_nonoverlapping::<T>` of a constant count: one object's copy
//!   (`copyobj`) of the elements' bytes;
//! - `copy_nonoverlapping::<T>`, `copy::<T>` and `write_bytes::<T>`: a
//!   constant count of a few units (the widest `T`'s size and alignment
//!   allow) unrolled, else the C library's `memcpy`, `memmove` or
//!   `memset` of the bytes ([`super::memkernel`]); in a unit whose own
//!   definition has that name, a counted loop over the units (`copy`
//!   forward when the destination is below the source, else backward);
//! - `compare_bytes(a, b, n)`: `memcmp`, or there the first differing
//!   byte's unsigned order as `-1`/`1`, else `0`; `raw_eq::<T>(a, b)`:
//!   whether `T`'s bytes are equal, a small `T` unit by unit, a larger
//!   one by `memcmp`;
//! - `size_of_val::<T>`/`align_of_val::<T>`: `T`'s for a sized `T`, the
//!   length times the element's for a slice or `str`, the vtable's words
//!   for an object; `needs_drop::<T>` its layout's flag (an object's
//!   true, a slice's its element's; [`Lower::type_needs_drop`]);
//!   `assert_zero_valid::<T>` of an inhabited `T` nothing (the typer's
//!   machine refuses an invalid one in a constant; at runtime it is not
//!   checked);
//! - `saturating_add`/`saturating_sub::<T>`: the wrapped value, or the
//!   bound in the overflow's direction, selected by masks;
//! - `bswap::<T>`: the byte swap operation, of 128 bits one for each half;
//!   `bitreverse::<T>`: shifts and masks (bit pairs, then nibbles), then a
//!   byte swap; `three_way_compare` of `char` and `bool` as of their
//!   unsigned bits;
//! - `fabs::<F>`, `copysignf32`/`copysignf64`: the float's bits through
//!   a slot, the sign bit cleared or taken;
//! - `slice_get_unchecked::<P, S, T>(s, i)`: the slice pointer's data
//!   pointer `i` elements on; `simd_splat::<V, E>(x)`: `x` in each lane,
//!   stored lane by lane where no vector operation repeats it
//!   ([`super::simdvector`]).

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{
    BinOp, ConvOp, Inst, MEMCMP, MEMCPY, MEMMOVE, MEMSET, Operand, Pred, SYM_MEMORY, Term, Ty, UnOp,
};
use crate::names::NONE;
use crate::types::layout::INHABITED;
use crate::types::ty::{self, TyId, TyKind};

/// The largest constant count of units an overlapping copy, a fill or a
/// comparison unrolls: more bytes than these are the C library's call,
/// which the backend expands in place by its own measure.
const UNROLL: u64 = 4;

/// A lowered intrinsic's result: its operand or object slot.
type Lowered = (Option<Operand>, u32);

impl Lower<'_> {
    /// Memory, bit or float intrinsic `name` over `targs` with argument
    /// values `args` and result type `result`; `None` for another.
    pub(super) fn mem_intrinsic_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<Lowered>> {
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        let out = match (name, targs, args) {
            ("write_via_move", &[t], &[p, v]) => {
                let ptr = self.operand(frame, p, node)?;
                self.move_to(frame, t, v, ptr, node)?;
                (None, NONE)
            }
            // alloc's `vec!`: `x` stored through the box's pointer (its
            // `Box<MaybeUninit<T>>` is one pointer, in a word's object or
            // a scalar), the box returned.
            ("write_box_via_move", &[t], &[b, x]) => match self.repr(result) {
                Some(Repr::Scalar(Ty::Ptr)) => {
                    let ptr = self.operand(frame, b, node)?;
                    self.move_to(frame, t, x, ptr, node)?;
                    (Some(ptr), NONE)
                }
                Some(Repr::Obj { size, .. })
                    if size == self.word_size() && self.f.val_slots[b as usize] != NONE =>
                {
                    let slot = self.f.val_slots[b as usize];
                    let ptr = self.load(Ty::Ptr, slot);
                    self.move_to(frame, t, x, ptr, node)?;
                    (None, slot)
                }
                _ => return Err(unsupported(self)),
            },
            ("copy_nonoverlapping" | "copy", &[t], &[src, dst, count]) => {
                let (src, dst, count) = (
                    self.operand(frame, src, node)?,
                    self.operand(frame, dst, node)?,
                    self.operand(frame, count, node)?,
                );
                self.copy_units(name == "copy", t, (src, dst), count)
                    .ok_or_else(|| unsupported(self))?;
                (None, NONE)
            }
            ("write_bytes", &[t], &[dst, byte, count]) => {
                let (dst, byte, count) = (
                    self.operand(frame, dst, node)?,
                    self.operand(frame, byte, node)?,
                    self.operand(frame, count, node)?,
                );
                self.fill_units(t, dst, byte, count)
                    .ok_or_else(|| unsupported(self))?;
                (None, NONE)
            }
            ("compare_bytes", &[], &[a, b, n]) => {
                let (a, b, n) = (
                    self.operand(frame, a, node)?,
                    self.operand(frame, b, node)?,
                    self.operand(frame, n, node)?,
                );
                (Some(self.compare_bytes(a, b, n)), NONE)
            }
            ("raw_eq", &[t], &[a, b]) => {
                let (a, b) = (self.operand(frame, a, node)?, self.operand(frame, b, node)?);
                let equal = self.raw_eq(t, a, b).ok_or_else(|| unsupported(self))?;
                let Some(Repr::Scalar(ty)) = self.repr(result) else {
                    return Err(unsupported(self));
                };
                (Some(self.resize(Ty::I64, false, ty, equal)), NONE)
            }
            ("size_of_val" | "align_of_val", &[t], &[p]) => (
                Some(self.size_of_val(frame, name == "size_of_val", t, p, node)?),
                NONE,
            ),
            ("needs_drop", &[t], &[]) => (
                Some(Operand::Int(u32::from(
                    self.type_needs_drop(t).ok_or_else(|| unsupported(self))?,
                ))),
                NONE,
            ),
            ("assert_zero_valid" | "assert_mem_uninitialized_valid", &[t], &[])
                if self.typed.layouts.get(t).flags & INHABITED != 0 =>
            {
                (None, NONE)
            }
            ("saturating_add" | "saturating_sub", &[t], &[x, y]) => {
                let (x, y) = (self.operand(frame, x, node)?, self.operand(frame, y, node)?);
                (
                    Some(
                        self.saturating(name == "saturating_add", t, x, y)
                            .ok_or_else(|| unsupported(self))?,
                    ),
                    NONE,
                )
            }
            ("bswap" | "bitreverse", &[t], &[x]) => {
                let x = self.operand(frame, x, node)?;
                let (Some(int), Some(Repr::Scalar(ty))) = (ty::as_int(t), self.repr(t)) else {
                    return Err(unsupported(self));
                };
                let x = match name {
                    "bitreverse" => self.reverse_bits(ty, int.bits(self.platform), x),
                    _ => x,
                };
                (Some(self.swap_bytes(ty, int.bits(self.platform), x)), NONE)
            }
            ("three_way_compare", &[t], &[x, y]) if t == ty::CHAR || t == ty::BOOL => {
                let Some(Repr::Scalar(ty)) = self.repr(t) else {
                    return Err(unsupported(self));
                };
                let (x, y) = (self.operand(frame, x, node)?, self.operand(frame, y, node)?);
                let order = self.ordering(ty, false, x, y);
                // `Ordering` is a one-byte object, stored to its slot as
                // the integers' is ([`super::declintrinsic`]).
                match self.repr(result) {
                    Some(Repr::Obj { size: 1, align, .. }) => {
                        let slot = self.obj_slot(1, align);
                        self.emit(Inst::Store {
                            ty: Ty::I8,
                            value: order,
                            slot,
                        });
                        (None, slot)
                    }
                    _ => (Some(order), NONE),
                }
            }
            ("fabs", &[t], &[x]) => {
                let x = self.operand(frame, x, node)?;
                let Some(Repr::Scalar(ty)) = self.repr(t) else {
                    return Err(unsupported(self));
                };
                (
                    Some(
                        self.float_sign(ty, x, None)
                            .ok_or_else(|| unsupported(self))?,
                    ),
                    NONE,
                )
            }
            ("copysignf32" | "copysignf64", &[], &[x, y]) => {
                let ty = if name == "copysignf32" {
                    Ty::F32
                } else {
                    Ty::F64
                };
                let (x, y) = (self.operand(frame, x, node)?, self.operand(frame, y, node)?);
                (
                    Some(
                        self.float_sign(ty, x, Some(y))
                            .ok_or_else(|| unsupported(self))?,
                    ),
                    NONE,
                )
            }
            ("slice_get_unchecked", &[_, _, t], &[s, i]) => {
                let source = self.f.val_slots[s as usize];
                if source == NONE {
                    return Err(unsupported(self));
                }
                let index = self.operand(frame, i, node)?;
                let base = self.slot_addr(source);
                let data = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: data,
                    ty: Ty::Ptr,
                    ptr: base,
                });
                let size = self.typed.layouts.get(t).size;
                (
                    Some(self.element_at(Operand::Temp(data), index, size)),
                    NONE,
                )
            }
            ("simd_splat", &[v, e], &[x]) => {
                let Some(Repr::Obj { size, align, .. }) = self.repr(v) else {
                    return Err(unsupported(self));
                };
                let (ty, x) = match (self.half_lanes(v), self.repr(e)) {
                    (Some(lanes), _) => (lanes.ty, self.half_bits((frame, node), x)?),
                    (None, Some(Repr::Scalar(ty))) => (ty, self.operand(frame, x, node)?),
                    _ => return Err(unsupported(self)),
                };
                if let Some(slot) = self.simd_vector_splat(v, ty, x) {
                    return Ok(Some((None, slot)));
                }
                let lane = self.typed.layouts.get(e).size;
                let slot = self.obj_slot(size, align);
                let base = self.slot_addr(slot);
                for k in 0..size / lane.max(1) {
                    let at = self.addr_at(base, k * lane);
                    self.emit(Inst::StorePtr {
                        ty,
                        value: x,
                        ptr: at,
                    });
                }
                (None, slot)
            }
            _ => return Ok(None),
        };
        Ok(Some(out))
    }

    /// Stores value `v` of type `t` to address `ptr`: a scalar stored, an
    /// object copied from its slot.
    fn move_to(&mut self, frame: Frame, t: TyId, v: u32, ptr: Operand, node: u32) -> LResult<()> {
        match self
            .repr(t)
            .ok_or_else(|| self.error(frame, node, UNSUPPORTED))?
        {
            Repr::Zero => {}
            Repr::Scalar(ty) => {
                let value = self.operand(frame, v, node)?;
                self.emit(Inst::StorePtr { ty, value, ptr });
            }
            Repr::Obj { size, align, .. } => {
                let from = self.object_address(frame, v, node)?;
                self.copy_obj(size, align, from, ptr);
            }
        }
        Ok(())
    }

    /// The address `offset` constant bytes past `base`.
    fn addr_at(&mut self, base: Operand, offset: u64) -> Operand {
        if offset == 0 {
            return base;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// The address of element `index` (an `i64` operand) of `size`
    /// bytes from `base`.
    fn element_at(&mut self, base: Operand, index: Operand, size: u64) -> Operand {
        if size == 0 {
            return base;
        }
        let offset = match size {
            1 => index,
            _ => {
                let size = self.p.int(u128::from(size));
                self.bin(BinOp::Mul, self.word, index, size)
            }
        };
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// The widest unit (bytes, scalar type) dividing `t`'s size and its
    /// alignment, with `t`'s size; `None` for an unsized `t`.
    fn unit_of(&self, t: TyId) -> Option<(u64, Ty, u64)> {
        let layout = self.typed.layouts.get(t);
        if !layout.is_sized() {
            return None;
        }
        let (size, align) = (layout.size, u64::from(layout.align.max(1)));
        let (unit, ty) = [(8, Ty::I64), (4, Ty::U32), (2, Ty::U16), (1, Ty::U8)]
            .into_iter()
            .find(|&(u, _)| size % u == 0 && align >= u)
            .unwrap_or((1, Ty::U8));
        Some((unit, ty, size))
    }

    /// `count` elements of `t` from `src` to `dst` (`overlap`: as
    /// `memmove`).
    fn copy_units(
        &mut self,
        overlap: bool,
        t: TyId,
        (src, dst): (Operand, Operand),
        count: Operand,
    ) -> Option<()> {
        let (unit, ty, size) = self.unit_of(t)?;
        if size == 0 {
            return Some(());
        }
        let per = size / unit;
        // Disjoint elements of a known count are one object's copy.
        if let (Operand::Int(n), false) = (count, overlap) {
            if n != 0 {
                let align = self.typed.layouts.get(t).align;
                self.copy_obj(u64::from(n) * size, align, src, dst);
            }
            return Some(());
        }
        if let Operand::Int(n) = count
            && u64::from(n) * per <= UNROLL
        {
            // Every unit is loaded before any is stored: overlap-safe.
            let units = u64::from(n) * per;
            let values: Vec<Operand> = (0..units)
                .map(|k| {
                    let at = self.addr_at(src, k * unit);
                    let v = self.temp();
                    self.emit(Inst::LoadPtr {
                        dst: v,
                        ty,
                        ptr: at,
                    });
                    Operand::Temp(v)
                })
                .collect();
            for (k, value) in values.into_iter().enumerate() {
                let at = self.addr_at(dst, k as u64 * unit);
                self.emit(Inst::StorePtr { ty, value, ptr: at });
            }
            return Some(());
        }
        let kernel = if overlap { MEMMOVE } else { MEMCPY };
        if self.demand_memory(SYM_MEMORY + kernel as u32) {
            let bytes = self.units(count, size);
            self.memory_kernel_call(kernel, [dst, src, bytes]);
            return Some(());
        }
        let n = self.units(count, per);
        self.copy_loop((overlap, false), (unit, ty), (src, dst), n);
        Some(())
    }

    /// `n` units of `unit` bytes, `ty`s, copied from `src` to `dst` one by
    /// one, each access volatile when `volatile`.
    fn copy_loop(
        &mut self,
        (overlap, volatile): (bool, bool),
        (unit, ty): (u64, Ty),
        (src, dst): (Operand, Operand),
        n: Operand,
    ) {
        let step = |this: &mut Self, k: Operand| {
            let ptr = this.element_at(src, k, unit);
            let dst_value = this.temp();
            this.emit(match volatile {
                true => Inst::LoadVolatile {
                    dst: dst_value,
                    ty,
                    ptr,
                },
                false => Inst::LoadPtr {
                    dst: dst_value,
                    ty,
                    ptr,
                },
            });
            let ptr = this.element_at(dst, k, unit);
            let value = Operand::Temp(dst_value);
            this.emit(match volatile {
                true => Inst::StoreVolatile { ty, value, ptr },
                false => Inst::StorePtr { ty, value, ptr },
            });
        };
        if !overlap {
            return self.counted_loop(n, false, &step);
        }
        // Forward when the destination is below the source.
        let below = self.cmp(Pred::Ult, Ty::Ptr, dst, src);
        let (forward, backward, join) = (self.label(), self.label(), self.label());
        self.terminate(Term::Branch {
            cond: below,
            then: forward,
            els: backward,
        });
        self.start(forward);
        self.counted_loop(n, false, &step);
        self.terminate(Term::Jump(join));
        self.start(backward);
        self.counted_loop(n, true, &step);
        self.terminate(Term::Jump(join));
        self.start(join);
    }

    /// `volatile_copy_memory` (`overlap`) and
    /// `volatile_copy_nonoverlapping_memory`: `count` elements of `t`, no
    /// access of which may be left out, merged or made by the C library.
    pub(super) fn volatile_copy(
        &mut self,
        overlap: bool,
        t: TyId,
        (src, dst): (Operand, Operand),
        count: Operand,
    ) -> Option<()> {
        let (unit, ty, size) = self.unit_of(t)?;
        if size != 0 {
            let n = self.units(count, size / unit);
            self.copy_loop((overlap, true), (unit, ty), (src, dst), n);
        }
        Some(())
    }

    /// `volatile_set_memory`: `count` elements of `t` at `dst` filled with
    /// byte `byte`.
    pub(super) fn volatile_fill(
        &mut self,
        t: TyId,
        dst: Operand,
        byte: Operand,
        count: Operand,
    ) -> Option<()> {
        let (unit, ty, size) = self.unit_of(t)?;
        if size != 0 {
            let value = self.repeated_byte(byte, unit, ty);
            let n = self.units(count, size / unit);
            self.counted_loop(n, false, &|this: &mut Self, k: Operand| {
                let ptr = this.element_at(dst, k, unit);
                this.emit(Inst::StoreVolatile { ty, value, ptr });
            });
        }
        Some(())
    }

    /// Byte `byte` repeated over a unit of `unit` bytes, a `ty`.
    fn repeated_byte(&mut self, byte: Operand, unit: u64, ty: Ty) -> Operand {
        if unit == 1 {
            return byte;
        }
        let wide = self.resize(Ty::U8, false, Ty::I64, byte);
        let ones = self
            .p
            .int(u128::from(u64::MAX / 0xff) & ((1u128 << (8 * unit)) - 1));
        let repeated = self.bin(BinOp::Mul, Ty::I64, wide, ones);
        self.resize(Ty::I64, false, ty, repeated)
    }

    /// `count` elements of `t` at `dst` filled with byte `byte`.
    fn fill_units(&mut self, t: TyId, dst: Operand, byte: Operand, count: Operand) -> Option<()> {
        let (unit, ty, size) = self.unit_of(t)?;
        if size == 0 {
            return Some(());
        }
        let per = size / unit;
        let unrolled = matches!(count, Operand::Int(n) if u64::from(n) * per <= UNROLL);
        if !unrolled && self.demand_memory(SYM_MEMORY + MEMSET as u32) {
            let bytes = self.units(count, size);
            let value = self.resize(Ty::U8, false, Ty::I32, byte);
            self.memory_kernel_call(MEMSET, [dst, value, bytes]);
            return Some(());
        }
        let pattern = self.repeated_byte(byte, unit, ty);
        if let Operand::Int(n) = count
            && u64::from(n) * per <= UNROLL
        {
            for k in 0..u64::from(n) * per {
                let at = self.addr_at(dst, k * unit);
                self.emit(Inst::StorePtr {
                    ty,
                    value: pattern,
                    ptr: at,
                });
            }
            return Some(());
        }
        let n = self.units(count, per);
        self.counted_loop(n, false, &|this: &mut Self, k: Operand| {
            let to = this.element_at(dst, k, unit);
            this.emit(Inst::StorePtr {
                ty,
                value: pattern,
                ptr: to,
            });
        });
        Some(())
    }

    /// `count` elements of `per` units each as a unit count.
    fn units(&mut self, count: Operand, per: u64) -> Operand {
        match (per, count) {
            (1, _) => count,
            (_, Operand::Int(n)) => self.p.int(u128::from(n) * u128::from(per)),
            _ => {
                let per = self.p.int(u128::from(per));
                self.bin(BinOp::Mul, self.word, count, per)
            }
        }
    }

    /// Emits `body(k)` for each `k` in `0..n` (`i64`), the last first when
    /// `backward`; continues after the loop.
    fn counted_loop(&mut self, n: Operand, backward: bool, body: &dyn Fn(&mut Self, Operand)) {
        let slot = self.slot(self.word);
        self.store(self.word, Operand::Int(0), slot);
        let (head, step, done) = (self.label(), self.label(), self.label());
        self.terminate(Term::Jump(head));
        self.start(head);
        let i = self.load(self.word, slot);
        let more = self.cmp(Pred::Ult, self.word, i, n);
        self.terminate(Term::Branch {
            cond: more,
            then: step,
            els: done,
        });
        self.start(step);
        let k = match backward {
            true => {
                let last = self.bin(BinOp::Sub, self.word, n, Operand::Int(1));
                self.bin(BinOp::Sub, self.word, last, i)
            }
            false => i,
        };
        body(self, k);
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, slot);
        self.terminate(Term::Jump(head));
        self.start(done);
    }

    /// `compare_bytes(a, b, n)` as an `i32`: the first differing byte's
    /// unsigned order, else zero.
    fn compare_bytes(&mut self, a: Operand, b: Operand, n: Operand) -> Operand {
        if let Some(order) = self.memory_kernel_call(MEMCMP, [a, b, n]) {
            return order;
        }
        let (result, index) = (self.slot(Ty::I32), self.slot(self.word));
        self.store(Ty::I32, Operand::Int(0), result);
        self.store(self.word, Operand::Int(0), index);
        let (head, body, differ, step, done) = (
            self.label(),
            self.label(),
            self.label(),
            self.label(),
            self.label(),
        );
        self.terminate(Term::Jump(head));
        self.start(head);
        let i = self.load(self.word, index);
        let more = self.cmp(Pred::Ult, self.word, i, n);
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: done,
        });
        self.start(body);
        let (pa, pb) = (self.element_at(a, i, 1), self.element_at(b, i, 1));
        let (x, y) = (self.temp(), self.temp());
        self.emit(Inst::LoadPtr {
            dst: x,
            ty: Ty::U8,
            ptr: pa,
        });
        self.emit(Inst::LoadPtr {
            dst: y,
            ty: Ty::U8,
            ptr: pb,
        });
        let (x, y) = (Operand::Temp(x), Operand::Temp(y));
        let ne = self.cmp(Pred::Ne, Ty::U8, x, y);
        self.terminate(Term::Branch {
            cond: ne,
            then: differ,
            els: step,
        });
        self.start(differ);
        let less = self.cmp(Pred::Ult, Ty::U8, x, y);
        let greater = self.cmp(Pred::Ugt, Ty::U8, x, y);
        let order = self.bin(BinOp::Sub, Ty::I64, greater, less);
        let order = self.convert(ConvOp::Trunc, Ty::I32, Ty::I64, order);
        self.store(Ty::I32, order, result);
        self.terminate(Term::Jump(done));
        self.start(step);
        let next = self.bin(BinOp::Add, self.word, i, Operand::Int(1));
        self.store(self.word, next, index);
        self.terminate(Term::Jump(head));
        self.start(done);
        self.load(Ty::I32, result)
    }

    /// Whether the `t`s at `a` and `b` have equal bytes, as an `i64`
    /// truth value: the units' differences or-ed.
    fn raw_eq(&mut self, t: TyId, a: Operand, b: Operand) -> Option<Operand> {
        let (unit, ty, size) = self.unit_of(t)?;
        let n = size / unit;
        let diff = |this: &mut Self, k: Operand| {
            let (pa, pb) = (this.element_at(a, k, unit), this.element_at(b, k, unit));
            let (x, y) = (this.temp(), this.temp());
            this.emit(Inst::LoadPtr {
                dst: x,
                ty,
                ptr: pa,
            });
            this.emit(Inst::LoadPtr {
                dst: y,
                ty,
                ptr: pb,
            });
            let d = this.bin(BinOp::Xor, ty, Operand::Temp(x), Operand::Temp(y));
            this.resize(ty, false, Ty::I64, d)
        };
        if n <= UNROLL {
            let mut acc = Operand::Int(0);
            for k in 0..n {
                let k = self.p.int(u128::from(k));
                let d = diff(self, k);
                acc = self.bin(BinOp::Or, Ty::I64, acc, d);
            }
            return Some(self.cmp(Pred::Eq, Ty::I64, acc, Operand::Int(0)));
        }
        if self.demand_memory(SYM_MEMORY + MEMCMP as u32) {
            let bytes = self.p.int(u128::from(size));
            let order = self.memory_kernel_call(MEMCMP, [a, b, bytes])?;
            return Some(self.cmp(Pred::Eq, Ty::I32, order, Operand::Int(0)));
        }
        let acc = self.slot(Ty::I64);
        self.store(Ty::I64, Operand::Int(0), acc);
        let count = self.p.int(u128::from(n));
        self.counted_loop(count, false, &|this: &mut Self, k: Operand| {
            let d = diff(this, k);
            let old = this.load(Ty::I64, acc);
            let new = this.bin(BinOp::Or, Ty::I64, old, d);
            this.store(Ty::I64, new, acc);
        });
        let acc = self.load(Ty::I64, acc);
        Some(self.cmp(Pred::Eq, Ty::I64, acc, Operand::Int(0)))
    }

    /// `size_of_val::<T>(p)` (`size`) or `align_of_val::<T>(p)`.
    fn size_of_val(
        &mut self,
        frame: Frame,
        size: bool,
        t: TyId,
        p: u32,
        node: u32,
    ) -> LResult<Operand> {
        let layout = *self.typed.layouts.get(t);
        if layout.is_sized() {
            let value = if size {
                layout.size
            } else {
                u64::from(layout.align)
            };
            return Ok(self.p.int(u128::from(value)));
        }
        let source = self.f.val_slots[p as usize];
        if source == NONE {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let base = self.slot_addr(source);
        let meta = self.addr_at(base, self.word_size());
        let (bytes, align) = self.dst_size_align(frame, t, meta, node)?;
        Ok(if size { bytes } else { align })
    }

    /// Unsized type `t`'s size and alignment from its metadata at `meta`
    /// (rustc's `size_and_align_of_dst`): a slice's or `str`'s length
    /// times its element, an object's vtable entries (size at 8,
    /// alignment at 16), or a struct's unsized tail after its sized
    /// prefix (`RcInner<dyn Fn(u32) -> u32>`), the prefix's offset plus
    /// the tail's size rounded up to the larger alignment.
    fn dst_size_align(
        &mut self,
        frame: Frame,
        t: TyId,
        meta: Operand,
        node: u32,
    ) -> LResult<(Operand, Operand)> {
        let (layers, tail) = self.tail_layers(t);
        let elem = match self.typed.types.kind(tail) {
            TyKind::Slice(e) => Some(e),
            _ if tail == ty::STR => Some(ty::U8),
            TyKind::Dynamic { .. } => None,
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let (mut bytes, mut align) = match elem {
            Some(e) => {
                let e = *self.typed.layouts.get(e);
                let len = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: len,
                    ty: self.word,
                    ptr: meta,
                });
                let size = self.p.int(u128::from(e.size));
                (
                    self.bin(BinOp::Mul, self.word, Operand::Temp(len), size),
                    self.p.int(u128::from(e.align.max(1))),
                )
            }
            None => {
                let table = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: table,
                    ty: Ty::Ptr,
                    ptr: meta,
                });
                let entry = |this: &mut Self, at: u64| {
                    let ptr = this.addr_at(Operand::Temp(table), at);
                    let dst = this.temp();
                    this.emit(Inst::LoadPtr {
                        dst,
                        ty: this.word,
                        ptr,
                    });
                    Operand::Temp(dst)
                };
                (
                    entry(self, self.word_size()),
                    entry(self, 2 * self.word_size()),
                )
            }
        };
        // The tail's size is a multiple of its alignment, so the
        // unadjusted offset rounds up alike.
        for l in layers.into_iter().rev() {
            align = self.layer_align(align, l.packed, l.align);
            let offset = self.p.int(u128::from(l.offset));
            let end = self.bin(BinOp::Add, self.word, offset, bytes);
            let one = self.p.int(1);
            let less = self.bin(BinOp::Sub, self.word, align, one);
            let up = self.bin(BinOp::Add, self.word, end, less);
            let mask = self.unary_op(UnOp::Neg, self.word, align);
            bytes = self.bin(BinOp::And, self.word, up, mask);
        }
        Ok((bytes, align))
    }

    /// A struct's alignment from its unsized tail's, `align`, its packing
    /// (0 for none) and its own static alignment.
    pub(super) fn layer_align(&mut self, align: Operand, packed: u32, own: u32) -> Operand {
        let tail = match packed {
            0 => align,
            _ => self.bound_align(align, packed, Pred::Ugt),
        };
        self.bound_align(tail, own, Pred::Ult)
    }

    /// Alignment `align` (a dynamic one or a constant), or the
    /// static `bound` when it is `past` that: the larger of the two for
    /// `Pred::Ult`, the smaller for `Pred::Ugt` (a packed struct's tail).
    fn bound_align(&mut self, align: Operand, bound: u32, past: Pred) -> Operand {
        if let Operand::Int(a) = align {
            return Operand::Int(match past {
                Pred::Ult => a.max(bound),
                _ => a.min(bound),
            });
        }
        let bound = self.p.int(u128::from(bound));
        let past = self.cmp(past, self.word, align, bound);
        let flag = self.resize(Ty::I1, false, self.word, past);
        let mask = self.unary_op(UnOp::Neg, self.word, flag);
        let keep = self.unary_op(UnOp::BitNot, self.word, mask);
        let a = self.bin(BinOp::And, self.word, bound, mask);
        let b = self.bin(BinOp::And, self.word, align, keep);
        self.bin(BinOp::Or, self.word, a, b)
    }

    /// `saturating_add` (`add`) or `saturating_sub` of integer type `t`:
    /// the wrapped value unless it overflowed, else the bound past which
    /// it went (selected by an all-ones mask of the overflow).
    pub(super) fn saturating(
        &mut self,
        add: bool,
        t: TyId,
        x: Operand,
        y: Operand,
    ) -> Option<Operand> {
        let int = ty::as_int(t)?;
        let Some(Repr::Scalar(ty)) = self.repr(t) else {
            return None;
        };
        let op = if add { BinOp::Add } else { BinOp::Sub };
        let value = self.bin(op, ty, x, y);
        let (overflow, bound) = match int.is_signed() {
            false => {
                let (l, r) = if add { (value, x) } else { (x, y) };
                let overflow = self.cmp(Pred::Ult, ty, l, r);
                let bound = if add {
                    self.p.int(int_mask(int.bits(self.platform)))
                } else {
                    Operand::Int(0)
                };
                (overflow, bound)
            }
            true => {
                let left = self.bin(BinOp::Xor, ty, x, value);
                let right = match add {
                    true => self.bin(BinOp::Xor, ty, value, y),
                    false => self.bin(BinOp::Xor, ty, x, y),
                };
                let both = self.bin(BinOp::And, ty, left, right);
                let overflow = self.cmp(Pred::Lt, ty, both, Operand::Int(0));
                // `MAX ^ (x >> (w - 1))`: `MAX` for a non-negative `x`,
                // `MIN` for a negative one.
                let sign = self.bin(BinOp::Shr, ty, x, Operand::Int(int.bits(self.platform) - 1));
                let max = self.p.int(int_mask(int.bits(self.platform)) >> 1);
                (overflow, self.bin(BinOp::Xor, ty, sign, max))
            }
        };
        let flag = self.resize(Ty::I64, false, ty, overflow);
        let mask = self.unary_op(UnOp::Neg, ty, flag);
        let keep = self.unary_op(UnOp::BitNot, ty, mask);
        let a = self.bin(BinOp::And, ty, bound, mask);
        let b = self.bin(BinOp::And, ty, value, keep);
        Some(self.bin(BinOp::Or, ty, a, b))
    }

    /// `x` (LowIR type `ty`, `width` bits) with its bytes reversed.
    pub(super) fn swap_bytes(&mut self, ty: Ty, width: u32, x: Operand) -> Operand {
        match width {
            8 => x,
            128 => {
                let [low, high] = self.halves(x);
                let high = self.unary_op(UnOp::Bswap, Ty::I64, high);
                let low = self.unary_op(UnOp::Bswap, Ty::I64, low);
                let below = self.convert(ConvOp::Zext, ty, Ty::I64, high);
                let above = self.convert(ConvOp::Zext, ty, Ty::I64, low);
                let above = self.bin(BinOp::Shl, ty, above, Operand::Int(64));
                self.bin(BinOp::Or, ty, below, above)
            }
            _ => self.unary_op(UnOp::Bswap, ty, x),
        }
    }

    /// `x` with the bits of each byte reversed (adjacent bits, pairs,
    /// then nibbles exchanged); [`Self::swap_bytes`] completes the
    /// reversal.
    pub(super) fn reverse_bits(&mut self, ty: Ty, width: u32, x: Operand) -> Operand {
        let mut x = x;
        for (shift, pattern) in [(1u32, 0x55u8), (2, 0x33), (4, 0x0f)] {
            let mask = (0..width / 8).fold(0u128, |m, i| m | (u128::from(pattern) << (8 * i)));
            let mask = self.p.int(mask);
            let high = self.bin(BinOp::UShr, ty, x, Operand::Int(shift));
            let high = self.bin(BinOp::And, ty, high, mask);
            let low = self.bin(BinOp::And, ty, x, mask);
            let low = self.bin(BinOp::Shl, ty, low, Operand::Int(shift));
            x = self.bin(BinOp::Or, ty, high, low);
        }
        x
    }

    /// Float `x` (`F32` or `F64`) with its sign cleared, or taken from
    /// `sign`'s: through its bits in a slot.
    fn float_sign(&mut self, ty: Ty, x: Operand, sign: Option<Operand>) -> Option<Operand> {
        let (bits, width) = match ty {
            Ty::F32 => (Ty::U32, 32),
            Ty::F64 => (Ty::I64, 64),
            _ => return None,
        };
        let top = 1u128 << (width - 1);
        let bytes = width / 8;
        let as_bits = |this: &mut Self, v: Operand| {
            let slot = this.obj_slot(u64::from(bytes), bytes);
            this.store(ty, v, slot);
            this.load(bits, slot)
        };
        let xb = as_bits(self, x);
        let magnitude = self.p.int(top - 1);
        let mut out = self.bin(BinOp::And, bits, xb, magnitude);
        if let Some(s) = sign {
            let sb = as_bits(self, s);
            let top = self.p.int(top);
            let s = self.bin(BinOp::And, bits, sb, top);
            out = self.bin(BinOp::Or, bits, out, s);
        }
        let slot = self.obj_slot(u64::from(bytes), bytes);
        self.store(bits, out, slot);
        Some(self.load(ty, slot))
    }
}

/// The all-ones value of `bits` bits.
fn int_mask(bits: u32) -> u128 {
    match bits {
        128 => u128::MAX,
        b => (1u128 << b) - 1,
    }
}
