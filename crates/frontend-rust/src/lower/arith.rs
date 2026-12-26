//! Scalar operators and casts with Rust's checked semantics.
//!
//! Integer `+ - *`, signed negation, `/ %` and shifts check at the operand
//! width and branch to the function's panic block on failure: overflow, a
//! zero divisor, signed minimum divided by -1, or a shift amount that is
//! negative or at least the left width (the amount's own type is compared
//! unsigned). A negated literal (the literal selection) is not checked. In
//! a unit without overflow checks (`--overflow-checks=no`,
//! [`super::Unit::overflow_checks`]) `+ - *` and negation wrap and a shift
//! amount wraps at the left width, as rustc compiles them when the checks
//! are off; a zero divisor and the minimum divided by -1 still panic.
//! Comparisons follow Rust signedness and materialize their `i64` truth
//! value as an `i1` bool. Casts truncate or extend by the source
//! signedness; float-to-integer casts saturate and map NaN to zero.

use super::func::Frame;
use super::runtime::{Check, Panic};
use super::{LResult, Lower, UNSUPPORTED};
use crate::literal::IntTy;
use crate::lowered::{
    BinOp, ConvOp, Inst, LitKind, Operand, Pred, SYM_REM_F32, SYM_REM_F64, Term, Ty,
};
use crate::syntax::BinOp as Op;
use crate::types::CastKind;
use crate::types::ty::{self, TyId};

/// The all-ones value of a width.
fn ones(width: u32) -> u128 {
    if width == 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    }
}

/// The double-width type a narrow checked multiplication widens to.
fn wide(ty: Ty) -> Ty {
    match ty {
        Ty::I1 | Ty::I8 | Ty::U8 => Ty::I16,
        Ty::I16 | Ty::U16 => Ty::I32,
        Ty::I32 | Ty::U32 => Ty::I64,
        _ => Ty::I128,
    }
}

/// A float operand: a native one's type and value, or an `f128`'s slot
/// ([`super::softfloat`]).
#[derive(Clone, Copy)]
pub(super) enum Real {
    Native(Ty, Operand),
    Quad(Operand),
}

impl Lower<'_> {
    pub(super) fn unary_op(&mut self, op: crate::lowered::UnOp, ty: Ty, a: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Unary { dst, op, ty, a });
        Operand::Temp(dst)
    }

    pub(super) fn bin(&mut self, op: BinOp, ty: Ty, a: Operand, b: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Binary { dst, op, ty, a, b });
        Operand::Temp(dst)
    }

    /// The bytes that element `index` of `size` bytes is into its array,
    /// for [`Lower::inside`].
    pub(super) fn scaled(&mut self, index: Operand, size: u64) -> Operand {
        let size = self.p.int(u128::from(size));
        let op = match self.rich_lowering() {
            true => BinOp::MulNoWrap,
            false => BinOp::Mul,
        };
        self.bin(op, self.word, index, size)
    }

    /// The address `offset` bytes from `base`, which the program promises is
    /// in one allocation with it.
    pub(super) fn inside(&mut self, base: Operand, offset: Operand) -> Operand {
        let dst = self.temp();
        self.emit(match self.rich_lowering() {
            true => Inst::Element { dst, base, offset },
            false => Inst::Index { dst, base, offset },
        });
        Operand::Temp(dst)
    }

    pub(super) fn cmp(&mut self, pred: Pred, ty: Ty, a: Operand, b: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Cmp {
            dst,
            pred,
            ty,
            a,
            b,
        });
        Operand::Temp(dst)
    }

    pub(super) fn convert(&mut self, op: ConvOp, to: Ty, from: Ty, a: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Convert {
            dst,
            op,
            to,
            from,
            a,
        });
        Operand::Temp(dst)
    }

    pub(super) fn copy(&mut self, ty: Ty, a: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Copy { dst, ty, a });
        Operand::Temp(dst)
    }

    pub(super) fn store(&mut self, ty: Ty, value: Operand, slot: u32) {
        self.emit(Inst::Store { ty, value, slot });
    }

    /// The scalar type and operand of an operator's input value.
    fn input(&self, frame: Frame, value: u32, node: u32) -> LResult<(TyId, Ty, Operand)> {
        let (t, operand) = self.val(frame, value);
        let ty = self.scalar_ty(frame, t, node)?;
        match (ty, operand) {
            (Some(ty), Some(operand)) => Ok((t, ty, operand)),
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// The builtin unary operator on scalar `a` of type `t` (native
    /// `ty`): `-a` (with a signed integer's minimum check) or `!a`.
    pub(super) fn unary_scalar(&mut self, t: TyId, ty: Ty, a: Operand, negate: bool) -> Operand {
        use crate::lowered::UnOp;
        match (negate, ty::as_int(t)) {
            (true, Some(int)) => {
                if int.is_signed() && !self.wrapping {
                    let min = self.p.int(1u128 << (int.bits(self.platform) - 1));
                    let overflow = self.cmp(Pred::Eq, ty, a, min);
                    self.guard(overflow, Check::Panic(Panic::Neg));
                }
                self.unary_op(UnOp::Neg, ty, a)
            }
            (true, None) => self.unary_op(UnOp::Neg, ty, a),
            (false, Some(_)) => self.unary_op(UnOp::BitNot, ty, a),
            (false, None) => self.unary_op(UnOp::Not, ty, a),
        }
    }

    pub(super) fn unary(
        &mut self,
        frame: Frame,
        t: TyId,
        negate: bool,
        literal: bool,
        operand: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        use crate::lowered::UnOp;
        let (_, ty, a) = self.input(frame, operand, node)?;
        let int = ty::as_int(t);
        Ok(Some(match (negate, int) {
            (true, Some(int)) => {
                if !literal && int.is_signed() && !self.wrapping {
                    let min = self.p.int(1u128 << (int.bits(self.platform) - 1));
                    let overflow = self.cmp(Pred::Eq, ty, a, min);
                    self.guard(overflow, Check::Panic(Panic::Neg));
                }
                self.unary_op(UnOp::Neg, ty, a)
            }
            (true, None) => self.unary_op(UnOp::Neg, ty, a),
            (false, Some(_)) => self.unary_op(UnOp::BitNot, ty, a),
            (false, None) => self.unary_op(UnOp::Not, ty, a),
        }))
    }

    pub(super) fn binary(
        &mut self,
        frame: Frame,
        t: TyId,
        op: Op,
        left: u32,
        right: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        if self.is_wide(self.val(frame, left).0) {
            return self.wide_compare(frame, op, (left, right), node).map(Some);
        }
        let left = self.input(frame, left, node)?;
        let right = self.input(frame, right, node)?;
        match self.scalar_op(op, left, right) {
            Some(result) => {
                debug_assert!(self.native_of(t) != super::Native::Other);
                Ok(Some(result))
            }
            None => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// Builtin operator `op` of scalar operands (each its type, LowIR
    /// type and operand): `None` outside the profile.
    pub(super) fn scalar_op(
        &mut self,
        op: Op,
        (lt, ty, a): (TyId, Ty, Operand),
        (rt, rty, b): (TyId, Ty, Operand),
    ) -> Option<Operand> {
        let int = ty::as_int(lt);
        let float = ty::as_float(lt).is_some();
        let result = match op {
            Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let signed = float || int.is_some_and(IntTy::is_signed);
                let pred = match (op, signed) {
                    (Op::Eq, _) => Pred::Eq,
                    (Op::Ne, _) => Pred::Ne,
                    (Op::Lt, true) => Pred::Lt,
                    (Op::Le, true) => Pred::Le,
                    (Op::Gt, true) => Pred::Gt,
                    (Op::Ge, true) => Pred::Ge,
                    (Op::Lt, false) => Pred::Ult,
                    (Op::Le, false) => Pred::Ule,
                    (Op::Gt, false) => Pred::Ugt,
                    _ => Pred::Uge,
                };
                let truth = self.cmp(pred, ty, a, b);
                self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, truth)
            }
            Op::BitAnd => self.bin(BinOp::And, ty, a, b),
            Op::BitOr => self.bin(BinOp::Or, ty, a, b),
            Op::BitXor => self.bin(BinOp::Xor, ty, a, b),
            Op::Shl | Op::Shr => {
                let int = int?;
                ty::as_int(rt)?;
                let amount = if self.wrapping {
                    // The amount wraps at the left width, a power of two
                    // that every amount type holds: the masked amount
                    // needs no extension of its own.
                    let mask = self.p.int(u128::from(int.bits(self.platform) - 1));
                    let amount = self.bin(BinOp::And, rty, b, mask);
                    self.resize(rty, false, ty, amount)
                } else {
                    let width = self.p.int(u128::from(int.bits(self.platform)));
                    let wide = self.cmp(Pred::Uge, rty, b, width);
                    let panic = match op {
                        Op::Shl => Panic::Shl,
                        _ => Panic::Shr,
                    };
                    self.guard(wide, Check::Panic(panic));
                    self.resize(rty, false, ty, b)
                };
                let op = match (op, int.is_signed()) {
                    (Op::Shl, _) => BinOp::Shl,
                    (_, true) => BinOp::Shr,
                    _ => BinOp::UShr,
                };
                self.bin(op, ty, a, amount)
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Rem if float => {
                self.float_arith(op, ty, a, b)
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Rem => self.checked(op, int?, ty, a, b),
            _ => return None,
        };
        Some(result)
    }

    pub(super) fn float_arith(&mut self, op: Op, ty: Ty, a: Operand, b: Operand) -> Operand {
        let op = match op {
            Op::Add => BinOp::Add,
            Op::Sub => BinOp::Sub,
            Op::Mul => BinOp::Mul,
            Op::Div => BinOp::Div,
            _ => {
                let helper = if ty == Ty::F32 {
                    SYM_REM_F32
                } else {
                    SYM_REM_F64
                };
                self.demand_special(helper);
                self.p.args.extend_from_slice(&[a, b]);
                let call = self.call_site(Operand::Sym(helper), 2, u32::MAX, false);
                let dst = self.temp();
                self.emit(Inst::Call { dst, ret: ty, call });
                return Operand::Temp(dst);
            }
        };
        self.bin(op, ty, a, b)
    }

    /// Checked integer `+ - * / %` at the operand width.
    fn checked(&mut self, op: Op, int: IntTy, ty: Ty, a: Operand, b: Operand) -> Operand {
        let signed = int.is_signed();
        let width = int.bits(self.platform);
        match op {
            Op::Add | Op::Sub => {
                let add = op == Op::Add;
                let r = self.bin(if add { BinOp::Add } else { BinOp::Sub }, ty, a, b);
                if self.wrapping {
                    return r;
                }
                let overflow = if signed {
                    let x = self.bin(BinOp::Xor, ty, a, r);
                    let y = if add {
                        self.bin(BinOp::Xor, ty, r, b)
                    } else {
                        self.bin(BinOp::Xor, ty, a, b)
                    };
                    let both = self.bin(BinOp::And, ty, x, y);
                    self.cmp(Pred::Lt, ty, both, Operand::Int(0))
                } else if add {
                    self.cmp(Pred::Ult, ty, r, a)
                } else {
                    self.cmp(Pred::Ult, ty, a, b)
                };
                let panic = if add { Panic::Add } else { Panic::Sub };
                self.guard(overflow, Check::Panic(panic));
                r
            }
            Op::Mul if self.wrapping => self.bin(BinOp::Mul, ty, a, b),
            Op::Mul if self.rich_lowering() && !signed && width == 64 => {
                let wa = self.convert(ConvOp::Zext, Ty::I128, ty, a);
                let wb = self.convert(ConvOp::Zext, Ty::I128, ty, b);
                let product = self.bin(BinOp::Mul, Ty::I128, wa, wb);
                let r = self.convert(ConvOp::Trunc, ty, Ty::I128, product);
                let hi = self.bin(BinOp::UShr, Ty::I128, product, Operand::Int(64));
                let hi64 = self.convert(ConvOp::Trunc, Ty::I64, Ty::I128, hi);
                let overflow = self.cmp(Pred::Ne, Ty::I64, hi64, Operand::Int(0));
                self.guard(overflow, Check::Panic(Panic::Mul));
                r
            }
            Op::Mul if width < 128 => {
                let (r, overflow) = self.product(ty, signed, a, b);
                self.guard(overflow, Check::Panic(Panic::Mul));
                r
            }
            Op::Mul => self.checked_mul128(signed, a, b),
            _ => {
                let zero = self.cmp(Pred::Eq, ty, b, Operand::Int(0));
                let (by_zero, overflow) = match op {
                    Op::Div => (Panic::DivZero, Panic::DivOverflow),
                    _ => (Panic::RemZero, Panic::RemOverflow),
                };
                self.guard(zero, Check::Panic(by_zero));
                if signed {
                    self.min_by_minus_one(ty, width, a, b, overflow);
                }
                let op = match (op, signed) {
                    (Op::Div, true) => BinOp::Div,
                    (Op::Div, false) => BinOp::UDiv,
                    (_, true) => BinOp::Mod,
                    _ => BinOp::UMod,
                };
                self.bin(op, ty, a, b)
            }
        }
    }

    /// `a * b` of a `ty` below 128 bits and whether it overflowed: the
    /// product at twice the width differs from its truncation extended
    /// back, or has an unsigned 64-bit product's high half, which the
    /// machine already holds in a register of its own.
    pub(super) fn product(
        &mut self,
        ty: Ty,
        signed: bool,
        a: Operand,
        b: Operand,
    ) -> (Operand, Operand) {
        let wide = wide(ty);
        let ext = if signed { ConvOp::Sext } else { ConvOp::Zext };
        let wa = self.convert(ext, wide, ty, a);
        let wb = self.convert(ext, wide, ty, b);
        let product = self.bin(BinOp::Mul, wide, wa, wb);
        let r = self.convert(ConvOp::Trunc, ty, wide, product);
        let overflow = if wide == Ty::I128 && !signed {
            let high = self.bin(BinOp::UShr, wide, product, Operand::Int(64));
            self.cmp(Pred::Ne, wide, high, Operand::Int(0))
        } else {
            let back = self.convert(ext, wide, ty, r);
            self.cmp(Pred::Ne, wide, product, back)
        };
        (r, overflow)
    }

    /// Guards against `x == MIN && y == -1`, which panics with `panic`.
    fn min_by_minus_one(&mut self, ty: Ty, width: u32, x: Operand, y: Operand, panic: Panic) {
        let min = self.p.int(1u128 << (width - 1));
        let minus_one = self.p.int(ones(width));
        let is_min = self.cmp(Pred::Eq, ty, x, min);
        let is_minus_one = self.cmp(Pred::Eq, ty, y, minus_one);
        let both = self.bin(BinOp::And, Ty::I64, is_min, is_minus_one);
        self.guard(both, Check::Panic(panic));
    }

    /// A 128-bit checked product: a nonzero right operand must divide the
    /// wrapped product back to the left operand.
    fn checked_mul128(&mut self, signed: bool, a: Operand, b: Operand) -> Operand {
        let ty = Ty::I128;
        let r = self.bin(BinOp::Mul, ty, a, b);
        if signed {
            self.min_by_minus_one(ty, 128, a, b, Panic::Mul);
        }
        let nonzero = self.cmp(Pred::Ne, ty, b, Operand::Int(0));
        let divide = self.label();
        let join = self.label();
        self.terminate(Term::Branch {
            cond: nonzero,
            then: divide,
            els: join,
        });
        self.start(divide);
        if signed {
            self.min_by_minus_one(ty, 128, b, a, Panic::Mul);
        }
        let op = if signed { BinOp::Div } else { BinOp::UDiv };
        let q = self.bin(op, ty, r, b);
        let overflow = self.cmp(Pred::Ne, ty, q, a);
        self.guard(overflow, Check::Panic(Panic::Mul));
        self.terminate(Term::Jump(join));
        self.start(join);
        r
    }

    /// Converts an integer between widths: equal spellings pass through,
    /// equal widths copy, and the source signedness picks the extension.
    pub(super) fn resize(&mut self, from: Ty, signed: bool, to: Ty, a: Operand) -> Operand {
        if from == to {
            a
        } else if from.bits(self.platform) == to.bits(self.platform) {
            self.copy(to, a)
        } else if to.bits(self.platform) > from.bits(self.platform) {
            let op = if signed { ConvOp::Sext } else { ConvOp::Zext };
            self.convert(op, to, from, a)
        } else {
            self.convert(ConvOp::Trunc, to, from, a)
        }
    }

    pub(super) fn cast(
        &mut self,
        frame: Frame,
        t: TyId,
        kind: CastKind,
        value: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        if kind == CastKind::FunctionPointer {
            if let Some(address) = self.virtual_address(frame, value, t) {
                return Ok(Some(address));
            }
            return self.reify(frame, value, node).map(Some);
        }
        let (st, from, a) = self.input(frame, value, node)?;
        // The same address (the pointer casts).
        if kind == CastKind::PointerToPointer {
            return Ok(Some(a));
        }
        let Some(to) = self.scalar_ty(frame, t, node)? else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let signed = ty::as_int(st).is_some_and(IntTy::is_signed);
        Ok(Some(match kind {
            CastKind::IntegerToFloat => {
                let op = if signed {
                    ConvOp::SiToFp
                } else {
                    ConvOp::UiToFp
                };
                self.convert(op, to, from, a)
            }
            // The operand's own value, with no instruction.
            CastKind::Identity => a,
            CastKind::FloatToFloat if from == to => a,
            CastKind::FloatToFloat => {
                let op = if to == Ty::F64 {
                    ConvOp::FpExt
                } else {
                    ConvOp::FpTrunc
                };
                self.convert(op, to, from, a)
            }
            CastKind::FloatToInteger => {
                let Some(int) = ty::as_int(t) else {
                    return Err(self.error(frame, node, UNSUPPORTED));
                };
                self.saturate(Real::Native(from, a), int, to)
            }
            _ => self.resize(from, signed, to, a),
        }))
    }

    /// A float literal of `value` at the float type.
    fn float_lit(&mut self, ty: Ty, value: f64) -> Operand {
        if ty == Ty::F32 {
            self.p
                .lit(u128::from((value as f32).to_bits()), LitKind::F32)
        } else {
            self.p.lit(u128::from(value.to_bits()), LitKind::F64)
        }
    }

    /// Whether `pred` holds of `a` and `b`, two of a type, in a word.
    fn real_compare(&mut self, pred: Pred, a: Real, b: Real) -> Operand {
        match (a, b) {
            (Real::Native(ty, a), Real::Native(_, b)) => self.cmp(pred, ty, a, b),
            (Real::Quad(a), Real::Quad(b)) => self.quad_compare(pred, a, b),
            _ => unreachable!("the operands of a comparison have one type"),
        }
    }

    /// Zero, or plus or minus `2^power`, of `like`'s type.
    fn real_bound(&mut self, like: Real, power: Option<u32>, negative: bool) -> Real {
        match like {
            Real::Native(ty, _) => {
                let bound = power.map_or(0.0, |power| 2f64.powi(power as i32));
                let bound = if negative { -bound } else { bound };
                Real::Native(ty, self.float_lit(ty, bound))
            }
            Real::Quad(_) => Real::Quad(self.quad_bound(power, negative)),
        }
    }

    /// A saturating float-to-integer cast through a result slot: NaN is
    /// zero, values at or beyond a bound take the bound.
    pub(super) fn saturate(&mut self, a: Real, int: IntTy, to: Ty) -> Operand {
        let width = int.bits(self.platform);
        let signed = int.is_signed();
        let slot = self.slot(to);
        let [nan, number, high, below, low, convert, join] = [(); 7].map(|()| self.label());
        let unordered = self.real_compare(Pred::Ne, a, a);
        self.terminate(Term::Branch {
            cond: unordered,
            then: nan,
            els: number,
        });
        self.start(nan);
        self.store(to, Operand::Int(0), slot);
        self.terminate(Term::Jump(join));
        self.start(number);
        let power = if signed { width - 1 } else { width };
        let upper = self.real_bound(a, Some(power), false);
        let at_upper = self.real_compare(Pred::Ge, a, upper);
        self.terminate(Term::Branch {
            cond: at_upper,
            then: high,
            els: below,
        });
        self.start(high);
        let max = self.p.int(ones(power));
        self.store(to, max, slot);
        self.terminate(Term::Jump(join));
        self.start(below);
        let lower = self.real_bound(a, signed.then_some(power), signed);
        let at_lower = self.real_compare(Pred::Le, a, lower);
        self.terminate(Term::Branch {
            cond: at_lower,
            then: low,
            els: convert,
        });
        self.start(low);
        let min = if signed {
            self.p.int(1u128 << (width - 1))
        } else {
            Operand::Int(0)
        };
        self.store(to, min, slot);
        self.terminate(Term::Jump(join));
        self.start(convert);
        let converted = self.real_to_int(a, signed, to);
        self.store(to, converted, slot);
        self.terminate(Term::Jump(join));
        self.start(join);
        self.load(to, slot)
    }

    /// `a` as an integer that holds it.
    pub(super) fn real_to_int(&mut self, a: Real, signed: bool, to: Ty) -> Operand {
        match a {
            Real::Native(from, a) => {
                let op = if signed {
                    ConvOp::FpToSi
                } else {
                    ConvOp::FpToUi
                };
                self.convert(op, to, from, a)
            }
            Real::Quad(a) => self.quad_to_int(signed, to, a),
        }
    }
}
