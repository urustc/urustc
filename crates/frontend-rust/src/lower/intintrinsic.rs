//! Integer intrinsics in the constant machine: a source core's `const
//! fn` arithmetic (`usize::repeat_u16`'s `wrapping_shl`, the
//! `unchecked_*` kernels of its precondition-checked methods) runs its
//! intrinsics over the operands' bits in their type's width, as rustc's
//! compile-time evaluation does: a case the intrinsic leaves undefined
//! (an overflowing `unchecked_add`, a shift past the width, a zero or
//! inexact divisor, overlapping `disjoint_bitor` operands, a zero
//! `ctlz_nonzero`) faults.
//!
//! - `wrapping_{add,sub,mul}`: modulo the width;
//! - `unchecked_{add,sub,mul,div,rem}` and `exact_div`: exact;
//! - `unchecked_{shl,shr}::<T, U>`: an amount below the width (an
//!   arithmetic right shift of a signed `T`);
//! - `{add,sub,mul}_with_overflow`: the wrapped value and whether the
//!   exact one is outside the type, as the `(T, bool)` result's fields;
//! - `saturating_{add,sub}`: clamped to the type's bounds;
//! - `rotate_{left,right}`: by the amount modulo the width;
//! - `bswap`, `bitreverse`, `ctlz_nonzero`, `cttz_nonzero`;
//! - `three_way_compare`: `Ordering`'s `-1`, `0` or `1` byte.
//!
//! At runtime a call expands in place ([`super::declintrinsic`]), an
//! undefined case unchecked: `unchecked_{div,rem}` and `exact_div` as
//! the signed or unsigned division (a narrow signed one in `i64`),
//! `unchecked_{shl,shr}` as the shift
//! by the amount resized to the operand's type, `rotate_{left,right}`
//! as two unsigned shifts by the amount modulo the width,
//! `disjoint_bitor` as `|`, `ctlz_nonzero` and `cttz_nonzero` as the
//! counts, `ptr_offset_from{,_unsigned}::<T>` as the addresses'
//! difference divided by `T`'s size, and `assert_inhabited::<T>` of an
//! inhabited `T` as nothing.

use super::Lower;
use super::aggr::Repr;
use super::consteval::{EResult, OVERFLOW, SHIFT, Stop, Value};
use super::data::Write;
use super::func::Frame;
use super::{LResult, UNSUPPORTED};
use crate::lowered::{BinOp, ConvOp, Operand, Ty};
use crate::types::compactlayout::Carrier;
use crate::types::layout::INHABITED;
use crate::types::ty::{self, TyId};

/// An `exact_div` whose division has a remainder.
const INEXACT: &str = "constant exact division has a remainder";
/// A `disjoint_bitor` whose operands share a bit.
const OVERLAP: &str = "constant disjoint bitor operands overlap";
/// A `ctlz_nonzero` or `cttz_nonzero` of zero.
const ZERO_COUNT: &str = "constant nonzero bit count of zero";

impl Lower<'_> {
    /// The value of integer intrinsic `name` over `targs` and the
    /// operands' bits `args`, with result type `result`; `None` for
    /// another intrinsic or a non-integer `T`.
    pub(super) fn ev_int_intrinsic(
        &self,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u128],
    ) -> EResult<Option<Value>> {
        let Some((bytes, signed)) = targs.first().and_then(|&t| self.int_shape(t)) else {
            return Ok(None);
        };
        let int = Int::new(bytes, signed);
        let out = match (name, args) {
            ("wrapping_add", &[x, y]) => x.wrapping_add(y),
            ("wrapping_sub", &[x, y]) => x.wrapping_sub(y),
            ("wrapping_mul", &[x, y]) => x.wrapping_mul(y),
            ("unchecked_add" | "unchecked_sub" | "unchecked_mul", &[x, y]) => {
                let (value, overflows) = int.overflowing(name, x, y);
                if overflows {
                    return Err(Stop::Fault(OVERFLOW));
                }
                value
            }
            ("unchecked_div" | "unchecked_rem" | "exact_div", &[x, y]) => int.divide(name, x, y)?,
            ("add_with_overflow" | "sub_with_overflow" | "mul_with_overflow", &[x, y]) => {
                let (value, overflows) = int.overflowing(name, x, y);
                let mut out = Vec::new();
                let parts = [
                    Value::scalar(value & int.mask, bytes),
                    Value::scalar(u128::from(overflows), 1),
                ];
                for (field, part) in (0..).zip(parts) {
                    let offset = self.typed.layouts.offset(result, field);
                    out.extend(part.iter().map(|&w| Write { offset, ..w }));
                }
                return Ok(Some(Value::new(out)));
            }
            ("unchecked_shl" | "unchecked_shr", &[x, y]) => {
                let amount = match targs.get(1).and_then(|&u| self.int_shape(u)) {
                    Some((ubytes, true)) => Int::new(ubytes, true).signed(y),
                    _ => y as i128,
                };
                if !(0..i128::from(int.width)).contains(&amount) {
                    return Err(Stop::Fault(SHIFT));
                }
                match name {
                    "unchecked_shl" => x << amount,
                    _ if signed => (int.signed(x) >> amount) as u128,
                    _ => (x & int.mask) >> amount,
                }
            }
            ("rotate_left" | "rotate_right", &[x, s]) => {
                let width = u128::from(int.width);
                let s = if name == "rotate_left" {
                    s % width
                } else {
                    (width - s % width) % width
                };
                let x = x & int.mask;
                if s == 0 { x } else { x << s | x >> (width - s) }
            }
            ("saturating_add" | "saturating_sub", &[x, y]) => int.saturating(name, x, y),
            ("bswap", &[x]) => (x & int.mask).swap_bytes() >> (128 - int.width),
            ("bitreverse", &[x]) => (x & int.mask).reverse_bits() >> (128 - int.width),
            ("ctlz_nonzero" | "cttz_nonzero", &[x]) => {
                let x = x & int.mask;
                if x == 0 {
                    return Err(Stop::Fault(ZERO_COUNT));
                }
                let count = if name == "ctlz_nonzero" {
                    x.leading_zeros() - (128 - int.width)
                } else {
                    x.trailing_zeros()
                };
                return Ok(Some(Value::scalar(u128::from(count), 4)));
            }
            ("three_way_compare", &[x, y]) => {
                let order = if signed {
                    int.signed(x).cmp(&int.signed(y))
                } else {
                    (x & int.mask).cmp(&(y & int.mask))
                };
                return Ok(Some(Value::scalar(u128::from(order as i8 as u8), 1)));
            }
            ("disjoint_bitor", &[x, y]) => {
                if x & y & int.mask != 0 {
                    return Err(Stop::Fault(OVERLAP));
                }
                x | y
            }
            _ => return Ok(None),
        };
        Ok(Some(Value::scalar(out & int.mask, bytes)))
    }
}

impl Lower<'_> {
    /// `discriminant_value::<T>(p)` (derived `PartialEq`, `Ord` and `Hash`
    /// of enums) as `result`: the enum behind `p`'s tag read and extended
    /// to its discriminant type, as [`Self::enum_cast`] reads a value's,
    /// or its single variant's discriminant; a non-enum's is 0. A
    /// niche-encoded enum's is its field-less variant's discriminant when
    /// the niche holds that variant's value, else the other's (selected
    /// arithmetically).
    pub(super) fn discriminant_value(
        &mut self,
        frame: Frame,
        t: TyId,
        p: u32,
        result: TyId,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let super::Native::Scalar(to) = self.native_of(result) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let ptr = self.operand(frame, p, node)?;
        let adts = &self.typed.adts;
        let Some(adt) = adts
            .of_ty(&self.typed.types, t)
            .filter(|&a| adts.adts[a as usize].is_enum)
        else {
            return Ok(Some(self.p.int(0)));
        };
        let signed = adts.discr_ty(adt).is_signed();
        let Some((discr, x)) = self.discr_at(t, ptr) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        Ok(Some(self.resize(discr, signed, to, x)))
    }

    /// The discriminant of the enum of type `t` at `ptr`, in its
    /// discriminant type's LowIR type ([`Self::discriminant_value`]'s
    /// reading; derived `eq`, [`super::cmpderive`]), or `None` for
    /// another type or an unsupported tag.
    pub(super) fn discr_at(&mut self, t: TyId, ptr: Operand) -> Option<(Ty, Operand)> {
        use crate::lowered::Inst;
        let adts = &self.typed.adts;
        let adt = adts
            .of_ty(&self.typed.types, t)
            .filter(|&a| adts.adts[a as usize].is_enum)?;
        let int = adts.discr_ty(adt);
        let first = adts.adts[adt as usize].first;
        let layout = *self.typed.layouts.get(t);
        let super::Native::Scalar(discr) = self.native_of(ty::int_ty(int)) else {
            return None;
        };
        let niche = (layout.flags & crate::types::layout::NULL_CARRIER != 0)
            .then(|| self.typed.layouts.carrier(t));
        let x = if let Some(only) = self.sole_variant(t) {
            self.p.int(self.typed.adts.discrs[only as usize])
        } else if let Some(niche) = niche {
            let (Some(carrier), super::Native::Scalar(tag)) = (niche, self.native_of(layout.tag))
            else {
                return None;
            };
            let at = match layout.tag_offset {
                0 => ptr,
                offset => {
                    let dst = self.temp();
                    let offset = self.p.int(u128::from(offset));
                    self.emit(Inst::Index {
                        dst,
                        base: ptr,
                        offset,
                    });
                    Operand::Temp(dst)
                }
            };
            let raw = self.temp();
            self.emit(Inst::LoadPtr {
                dst: raw,
                ty: tag,
                ptr: at,
            });
            if carrier.others > 1 {
                let x = self.carried_index(carrier, tag, Operand::Temp(raw));
                return Some((discr, self.resize(tag, false, discr, x)));
            }
            let expected = self.niche_operand(tag, carrier.start);
            let is_unit = self.cmp(crate::lowered::Pred::Eq, tag, Operand::Temp(raw), expected);
            // `payload + is_unit * (unit - payload)`, wrapping.
            let (unit, payload) = (first + (1 - carrier.payload), first + carrier.payload);
            let discrs = &self.typed.adts.discrs;
            let (u, d) = (discrs[unit as usize], discrs[payload as usize]);
            let mask = u128::MAX >> (128 - discr.bits(self.platform));
            let diff = self.p.int(u.wrapping_sub(d) & mask);
            let base = self.p.int(d & mask);
            let flag = self.resize(Ty::I64, false, discr, is_unit);
            let step = self.bin(BinOp::Mul, discr, flag, diff);
            self.bin(BinOp::Add, discr, base, step)
        } else if layout.tag != crate::names::NONE {
            let super::Native::Scalar(tag) = self.native_of(layout.tag) else {
                return None;
            };
            let at = match layout.tag_offset {
                0 => ptr,
                offset => {
                    let dst = self.temp();
                    let offset = self.p.int(u128::from(offset));
                    self.emit(Inst::Index {
                        dst,
                        base: ptr,
                        offset,
                    });
                    Operand::Temp(dst)
                }
            };
            let raw = self.temp();
            self.emit(Inst::LoadPtr {
                dst: raw,
                ty: tag,
                ptr: at,
            });
            let signed = ty::as_int(layout.tag).is_some_and(crate::literal::IntTy::is_signed);
            self.resize(tag, signed, discr, Operand::Temp(raw))
        } else {
            self.p.int(self.typed.adts.discrs[first as usize])
        };
        Some((discr, x))
    }

    /// The index of the variant niche `raw` of integer type `tag` holds in
    /// an enum of several niche values: its discriminant, as an enum
    /// whose variant has a field states none.
    fn carried_index(&mut self, carrier: Carrier, tag: Ty, raw: Operand) -> Operand {
        // The variants after the payload's are one value earlier.
        let at = self.niche_index(tag, raw, carrier.start);
        let payload = self.p.int(u128::from(carrier.payload));
        let index = match carrier.payload {
            // Every other one is.
            0 => self.bin(BinOp::Add, tag, at, Operand::Int(1)),
            p if p == carrier.others => at,
            _ => {
                let after = self.cmp(crate::lowered::Pred::Uge, tag, at, payload);
                let after = self.resize(Ty::I64, false, tag, after);
                self.bin(BinOp::Add, tag, at, after)
            }
        };
        // `payload ^ ((index ^ payload) & -(at < others))`.
        let others = self.p.int(u128::from(carrier.others));
        let holds = self.cmp(crate::lowered::Pred::Ult, tag, at, others);
        let holds = self.resize(Ty::I64, false, tag, holds);
        let every = self.bin(BinOp::Sub, tag, Operand::Int(0), holds);
        let apart = self.bin(BinOp::Xor, tag, index, payload);
        let apart = self.bin(BinOp::And, tag, apart, every);
        self.bin(BinOp::Xor, tag, apart, payload)
    }

    /// The runtime expansion of integer intrinsic `name` over `targs`
    /// and the call's argument values `args` ([`Lower::operand`]s), or
    /// `None` for another intrinsic; `Some(None)` for one without a
    /// value.
    pub(super) fn int_intrinsic_call(
        &mut self,
        frame: Frame,
        name: &str,
        targs: &[TyId],
        args: &[u32],
        node: u32,
    ) -> LResult<Option<Option<Operand>>> {
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        let Some(&t) = targs.first() else {
            return Ok(None);
        };
        match (name, args) {
            ("assert_inhabited", []) if self.typed.layouts.get(t).flags & INHABITED != 0 => {
                return Ok(Some(None));
            }
            ("ptr_offset_from" | "ptr_offset_from_unsigned", &[a, b]) => {
                // A zero-sized pointee breaks the intrinsic's precondition:
                // core reaches it only on paths dead for such types
                // (`array::Drain`'s drop of `[(); N]`), so its value is
                // the byte distance.
                let layout = *self.typed.layouts.get(t);
                if !layout.is_sized() {
                    return Err(unsupported(self));
                }
                let (a, b) = (self.operand(frame, a, node)?, self.operand(frame, b, node)?);
                // The distance is a whole number of elements, and at most
                // `isize::MAX` where it is unsigned.
                if self.rich_lowering() {
                    let bytes = self.bin(BinOp::Sub, Ty::Ptr, a, b);
                    let (op, by) = match layout.size.max(1) {
                        size if size.is_power_of_two() => (BinOp::ShrExact, size.ilog2().into()),
                        size => (BinOp::DivExact, size),
                    };
                    let by = self.p.int(u128::from(by));
                    return Ok(Some(Some(self.bin(op, self.word, bytes, by))));
                }
                let (a, b) = (self.copy(self.word, a), self.copy(self.word, b));
                let bytes = self.bin(BinOp::Sub, self.word, a, b);
                let op = if name == "ptr_offset_from" {
                    BinOp::Div
                } else {
                    BinOp::UDiv
                };
                let size = self.p.int(u128::from(layout.size.max(1)));
                return Ok(Some(Some(self.bin(op, self.word, bytes, size))));
            }
            _ => {}
        }
        let known = matches!(
            name,
            "unchecked_div"
                | "unchecked_rem"
                | "exact_div"
                | "unchecked_shl"
                | "unchecked_shr"
                | "rotate_left"
                | "rotate_right"
                | "disjoint_bitor"
                | "ctlz_nonzero"
                | "cttz_nonzero"
                | "three_way_compare"
        );
        let (true, Some(int), Some(Repr::Scalar(ty))) = (known, ty::as_int(t), self.repr(t)) else {
            return Ok(None);
        };
        let signed = int.is_signed();
        let values = args
            .iter()
            .map(|&a| self.operand(frame, a, node))
            .collect::<LResult<Vec<Operand>>>()?;
        let out = match (name, values.as_slice()) {
            ("ctlz_nonzero" | "cttz_nonzero", &[x]) => self
                .bit_count(name, t, x)
                .ok_or_else(|| unsupported(self))?,
            ("unchecked_div" | "exact_div" | "unchecked_rem", &[x, y]) => {
                self.divide(name == "unchecked_rem", (ty, signed), x, y)
            }
            ("disjoint_bitor", &[x, y]) => self.bin(BinOp::Or, ty, x, y),
            ("unchecked_shl" | "unchecked_shr", &[x, y]) => {
                let Some(Repr::Scalar(amount_ty)) = targs.get(1).and_then(|&u| self.repr(u)) else {
                    return Err(unsupported(self));
                };
                let amount = self.resize(amount_ty, false, ty, y);
                let op = match (name, signed) {
                    ("unchecked_shl", _) => BinOp::Shl,
                    (_, true) => BinOp::Shr,
                    _ => BinOp::UShr,
                };
                self.bin(op, ty, x, amount)
            }
            ("rotate_left" | "rotate_right", &[x, s]) => {
                self.rotate(name == "rotate_left", (ty, int.bits(self.platform)), x, s)
            }
            ("three_way_compare", &[x, y]) => self.ordering(ty, signed, x, y),
            _ => return Err(unsupported(self)),
        };
        Ok(Some(Some(out)))
    }

    /// `Ordering`'s `i8`: `(x > y) - (x < y)`, as the reference expands it
    /// (core's `PartialOrd`/`Ord` of the scalars). A whole graph subtracts
    /// the comparisons themselves, which are `i64` 0 or 1, and narrows the
    /// tag: the optimizer turns a test of that form (`Less`, `is_le`, the
    /// `Option`'s `None`) into one comparison of the operands.
    pub(super) fn ordering(&mut self, ty: Ty, signed: bool, x: Operand, y: Operand) -> Operand {
        use crate::lowered::Pred;
        let (lt, gt) = if signed {
            (Pred::Lt, Pred::Gt)
        } else {
            (Pred::Ult, Pred::Ugt)
        };
        let less = self.cmp(lt, ty, x, y);
        let greater = self.cmp(gt, ty, x, y);
        if self.rich_lowering() {
            let order = self.bin(BinOp::Sub, Ty::I64, greater, less);
            return self.resize(Ty::I64, false, Ty::I8, order);
        }
        let less = self.resize(Ty::I1, false, Ty::I8, less);
        let greater = self.resize(Ty::I1, false, Ty::I8, greater);
        self.bin(BinOp::Sub, Ty::I8, greater, less)
    }

    /// The quotient (or `remainder`) of `x` by `y` of LowIR type `ty`: a
    /// signed type narrower than 64 bits divides sign-extended to `i64`
    /// and truncates back, as the reference expands it.
    fn divide(
        &mut self,
        remainder: bool,
        (ty, signed): (Ty, bool),
        x: Operand,
        y: Operand,
    ) -> Operand {
        let op = match (remainder, signed) {
            (false, true) => BinOp::Div,
            (false, false) => BinOp::UDiv,
            (true, true) => BinOp::Mod,
            (true, false) => BinOp::UMod,
        };
        if !signed || ty.bits(self.platform) >= 64 {
            return self.bin(op, ty, x, y);
        }
        let x = self.convert(ConvOp::Sext, Ty::I64, ty, x);
        let y = self.convert(ConvOp::Sext, Ty::I64, ty, y);
        let out = self.bin(op, Ty::I64, x, y);
        self.convert(ConvOp::Trunc, ty, Ty::I64, out)
    }

    /// `x` of LowIR type `ty` (`width` bits) rotated `left` or right by
    /// the `u32` amount `s` modulo the width: two unsigned shifts, the
    /// second by the complement modulo the width (zero for a zero
    /// amount).
    fn rotate(&mut self, left: bool, (ty, width): (Ty, u32), x: Operand, s: Operand) -> Operand {
        let unsigned = match ty {
            Ty::I8 => Ty::U8,
            Ty::I16 => Ty::U16,
            Ty::I32 => Ty::U32,
            other => other,
        };
        let x = if unsigned == ty {
            x
        } else {
            self.copy(unsigned, x)
        };
        let s = self.resize(Ty::U32, false, unsigned, s);
        let low = self.p.int(u128::from(width - 1));
        let s = self.bin(BinOp::And, unsigned, s, low);
        let wide = self.p.int(u128::from(width));
        let rest = self.bin(BinOp::Sub, unsigned, wide, s);
        let rest = self.bin(BinOp::And, unsigned, rest, low);
        let (first, second) = if left {
            (BinOp::Shl, BinOp::UShr)
        } else {
            (BinOp::UShr, BinOp::Shl)
        };
        let a = self.bin(first, unsigned, x, s);
        let b = self.bin(second, unsigned, x, rest);
        let out = self.bin(BinOp::Or, unsigned, a, b);
        if unsigned == ty {
            out
        } else {
            self.copy(ty, out)
        }
    }
}

/// An integer type's shape: its width in bits, signedness and mask.
struct Int {
    width: u32,
    signed: bool,
    mask: u128,
}

impl Int {
    fn new(bytes: u32, signed: bool) -> Int {
        let width = 8 * bytes.clamp(1, 16);
        Int {
            width,
            signed,
            mask: u128::MAX >> (128 - width),
        }
    }

    /// `x`'s value as a signed integer of the width.
    fn signed(&self, x: u128) -> i128 {
        let shift = 128 - self.width;
        ((x << shift) as i128) >> shift
    }

    /// A signed type's bounds; an unsigned type's minimum is 0.
    fn bounds(&self) -> (i128, i128) {
        match self.signed {
            true => (
                i128::MIN >> (128 - self.width),
                i128::MAX >> (128 - self.width),
            ),
            false => (0, (self.mask >> 1) as i128),
        }
    }

    /// The exact value of `x OP y` ([`operation`]): a signed type's, or
    /// an unsigned type's (`Ok(-1)` below zero); `None` past `i128` or
    /// `u128`.
    fn exact(&self, name: &str, x: u128, y: u128) -> Option<Result<i128, u128>> {
        if self.signed {
            let (x, y) = (self.signed(x), self.signed(y));
            let v = match operation(name) {
                "add" => x.checked_add(y),
                "sub" => x.checked_sub(y),
                _ => x.checked_mul(y),
            };
            return v.map(Ok);
        }
        let (x, y) = (x & self.mask, y & self.mask);
        match operation(name) {
            "add" => x.checked_add(y).map(Err),
            "sub" => Some(match x.checked_sub(y) {
                Some(v) => Err(v),
                None => Ok(-1),
            }),
            _ => x.checked_mul(y).map(Err),
        }
    }

    /// `x OP y` wrapped to the width, and whether the exact value is
    /// outside the type.
    fn overflowing(&self, name: &str, x: u128, y: u128) -> (u128, bool) {
        let wrapped = match operation(name) {
            "add" => x.wrapping_add(y),
            "sub" => x.wrapping_sub(y),
            _ => x.wrapping_mul(y),
        } & self.mask;
        let inside = match self.exact(name, x, y) {
            Some(Ok(v)) => {
                let (min, max) = self.bounds();
                self.signed && (min..=max).contains(&v)
            }
            Some(Err(v)) => !self.signed && v <= self.mask,
            None => false,
        };
        (wrapped, !inside)
    }

    /// `x OP y` clamped to the type's bounds.
    fn saturating(&self, name: &str, x: u128, y: u128) -> u128 {
        let (value, overflows) = self.overflowing(name, x, y);
        if !overflows {
            return value;
        }
        let (min, max) = self.bounds();
        let low = match self.signed {
            // A signed overflow's direction is the second operand's sign
            // (added) or its opposite (subtracted).
            true => (self.signed(y) < 0) == name.ends_with("add"),
            false => name.ends_with("sub"),
        };
        match (low, self.signed) {
            (true, _) => min as u128,
            (false, true) => max as u128,
            (false, false) => self.mask,
        }
    }

    /// `unchecked_div`, `unchecked_rem` or `exact_div`.
    fn divide(&self, name: &str, x: u128, y: u128) -> EResult<u128> {
        let (quotient, remainder) = if self.signed {
            let (x, y) = (self.signed(x), self.signed(y));
            let (min, _) = self.bounds();
            if y == 0 || x == min && y == -1 {
                return Err(Stop::Fault(OVERFLOW));
            }
            ((x / y) as u128, (x % y) as u128)
        } else {
            let (x, y) = (x & self.mask, y & self.mask);
            if y == 0 {
                return Err(Stop::Fault(OVERFLOW));
            }
            (x / y, x % y)
        };
        match name {
            "unchecked_rem" => Ok(remainder),
            "exact_div" if remainder & self.mask != 0 => Err(Stop::Fault(INEXACT)),
            _ => Ok(quotient),
        }
    }
}

/// The operation (`add`, `sub` or `mul`) of intrinsic `name`
/// (`unchecked_add`, `saturating_sub`, `mul_with_overflow`).
fn operation(name: &str) -> &str {
    let op = name
        .trim_start_matches("unchecked_")
        .trim_start_matches("saturating_");
    op.get(..3).unwrap_or(op)
}
