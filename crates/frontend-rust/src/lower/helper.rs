//! The float remainder helpers `rg.rem.f32` and `rg.rem.f64`.
//!
//! The initial backend has no floating remainder, so `%` calls one shared
//! helper per width. It computes the truncating remainder exactly by
//! reducing binary significands (never through a rounded quotient):
//!
//! 1. NaN for a NaN or infinite dividend, a NaN divisor or a zero divisor;
//!    the dividend itself when its magnitude is below the divisor's.
//! 2. Both operands become normalized significands with the leading bit
//!    at the significand width (subnormals are normalized through
//!    `clz`) and unbiased exponents.
//! 3. Shift-subtract while the dividend exponent exceeds the divisor's.
//! 4. A zero remainder keeps the dividend's sign; otherwise it is
//!    renormalized and packed as a normal or subnormal value.
//!
//! Integer work is done in `i64` (an `f32` is widened from `u32`); results
//! are stored as bits in a float slot and loaded as the float. The CFG has
//! a fixed construction order.

use super::Lower;
use crate::lowered::{BinOp, ConvOp, Operand, Pred, SYM_REM_F32, SYM_REM_F64, Term, Ty, UnOp};
use crate::lowered::{Inst, LitKind};

/// The layout constants of one float width.
struct Layout {
    float: Ty,
    /// The raw bits' type (`u32` for f32, `i64` for f64).
    raw: Ty,
    sign: u128,
    exponent: u128,
    mantissa_bits: u32,
    /// `clz` of a normalized significand in 64 bits.
    leading: u32,
}

const F32: Layout = Layout {
    float: Ty::F32,
    raw: Ty::U32,
    sign: 1 << 31,
    exponent: 0x7f80_0000,
    mantissa_bits: 23,
    leading: 40,
};

const F64: Layout = Layout {
    float: Ty::F64,
    raw: Ty::I64,
    sign: 1 << 63,
    exponent: 0x7ff0_0000_0000_0000,
    mantissa_bits: 52,
    leading: 11,
};

impl Lower<'_> {
    fn i64_op(&mut self, op: BinOp, a: Operand, b: Operand) -> Operand {
        self.bin(op, Ty::I64, a, b)
    }

    /// A magnitude's normalized significand and exponent.
    fn normalize(&mut self, l: &Layout, magnitude: Operand) -> (Operand, Operand) {
        let bits = Operand::Int(l.mantissa_bits);
        let biased = self.i64_op(BinOp::UShr, magnitude, bits);
        let normal = self.cmp(Pred::Ne, Ty::I64, biased, Operand::Int(0));
        let subnormal = self.cmp(Pred::Eq, Ty::I64, biased, Operand::Int(0));
        let hidden = self.i64_op(BinOp::Shl, normal, bits);
        let mask = self.p.int((1u128 << l.mantissa_bits) - 1);
        let fraction = self.i64_op(BinOp::And, magnitude, mask);
        let significand = self.i64_op(BinOp::Or, fraction, hidden);
        let exponent = self.i64_op(BinOp::Add, biased, subnormal);
        let (significand, shift) = self.renormalize(l, significand);
        let exponent = self.i64_op(BinOp::Sub, exponent, shift);
        (significand, exponent)
    }

    /// Shifts a nonzero significand's leading bit to the significand
    /// width: the shifted significand and the shift.
    fn renormalize(&mut self, l: &Layout, significand: Operand) -> (Operand, Operand) {
        let dst = self.temp();
        self.emit(Inst::Unary {
            dst,
            op: UnOp::Clz,
            ty: Ty::I64,
            a: significand,
        });
        let shift = self.i64_op(BinOp::Sub, Operand::Temp(dst), Operand::Int(l.leading));
        let shifted = self.i64_op(BinOp::Shl, significand, shift);
        (shifted, shift)
    }

    /// Stores raw `bits` into a new float slot and returns the float.
    fn return_bits(&mut self, l: &Layout, bits: Operand) {
        let slot = self.slot(l.float);
        if l.raw == Ty::U32 {
            let narrow = self.convert(ConvOp::Trunc, Ty::U32, Ty::I64, bits);
            self.store(Ty::U32, narrow, slot);
        } else {
            self.store(Ty::I64, bits, slot);
        }
        let value = self.load(l.float, slot);
        self.terminate(Term::Return { ty: l.float, value });
    }

    /// Builds the remainder helper of one float width.
    pub(super) fn remainder(&mut self, float: Ty) {
        let l = if float == Ty::F32 { &F32 } else { &F64 };
        self.begin();
        let params = self.p.types.len() as u32;
        self.p.types.extend_from_slice(&[float, float]);
        let mx_slot = self.slot(Ty::I64);
        let ex_slot = self.slot(Ty::I64);
        let [
            nan,
            check,
            dividend,
            reduce,
            head,
            step,
            done,
            zero,
            packed,
            normal,
            subnormal,
        ] = [(); 11].map(|()| self.label());
        let raw = |this: &mut Self, param: u32| {
            let bits = this.copy(l.raw, Operand::Param(param));
            if l.raw == Ty::U32 {
                this.convert(ConvOp::Zext, Ty::I64, Ty::U32, bits)
            } else {
                bits
            }
        };
        let ux = raw(self, 0);
        let uy = raw(self, 1);
        let sign = self.p.int(l.sign);
        let sx = self.i64_op(BinOp::And, ux, sign);
        let abs = self.p.int(l.sign - 1);
        let ax = self.i64_op(BinOp::And, ux, abs);
        let ay = self.i64_op(BinOp::And, uy, abs);
        let exponent = self.p.int(l.exponent);
        let x_special = self.cmp(Pred::Uge, Ty::I64, ax, exponent);
        let y_nan = self.cmp(Pred::Ugt, Ty::I64, ay, exponent);
        let y_zero = self.cmp(Pred::Eq, Ty::I64, ay, Operand::Int(0));
        let either = self.i64_op(BinOp::Or, x_special, y_nan);
        let invalid = self.i64_op(BinOp::Or, either, y_zero);
        self.terminate(Term::Branch {
            cond: invalid,
            then: nan,
            els: check,
        });
        self.start(nan);
        let quiet = self.p.lit(
            // A literal, not `f32::NAN.to_bits()`: the pinned backend's
            // `-O1` folds an `f32` constant's bits to the low word of its
            // `f64` form (the stage 1 returned `f32 0.0`).
            if float == Ty::F32 {
                u128::from(crate::types::F32_QUIET_NAN)
            } else {
                u128::from(f64::NAN.to_bits())
            },
            if float == Ty::F32 {
                LitKind::F32
            } else {
                LitKind::F64
            },
        );
        self.terminate(Term::Return {
            ty: float,
            value: quiet,
        });
        self.start(check);
        let smaller = self.cmp(Pred::Ult, Ty::I64, ax, ay);
        self.terminate(Term::Branch {
            cond: smaller,
            then: dividend,
            els: reduce,
        });
        self.start(dividend);
        self.terminate(Term::Return {
            ty: float,
            value: Operand::Param(0),
        });
        self.start(reduce);
        let (mx, ex) = self.normalize(l, ax);
        let (my, ey) = self.normalize(l, ay);
        self.store(Ty::I64, mx, mx_slot);
        self.store(Ty::I64, ex, ex_slot);
        self.terminate(Term::Jump(head));
        self.start(head);
        let mx = self.load(Ty::I64, mx_slot);
        let ex = self.load(Ty::I64, ex_slot);
        let more = self.cmp(Pred::Gt, Ty::I64, ex, ey);
        self.terminate(Term::Branch {
            cond: more,
            then: step,
            els: done,
        });
        self.start(step);
        let fits = self.cmp(Pred::Uge, Ty::I64, mx, my);
        let taken = self.i64_op(BinOp::Mul, my, fits);
        let rest = self.i64_op(BinOp::Sub, mx, taken);
        let doubled = self.i64_op(BinOp::Shl, rest, Operand::Int(1));
        let lower = self.i64_op(BinOp::Sub, ex, Operand::Int(1));
        self.store(Ty::I64, doubled, mx_slot);
        self.store(Ty::I64, lower, ex_slot);
        self.terminate(Term::Jump(head));
        self.start(done);
        let fits = self.cmp(Pred::Uge, Ty::I64, mx, my);
        let taken = self.i64_op(BinOp::Mul, my, fits);
        let rest = self.i64_op(BinOp::Sub, mx, taken);
        let exact = self.cmp(Pred::Eq, Ty::I64, rest, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: exact,
            then: zero,
            els: packed,
        });
        self.start(zero);
        self.return_bits(l, sx);
        self.start(packed);
        let (rn, shift) = self.renormalize(l, rest);
        let er = self.i64_op(BinOp::Sub, ex, shift);
        let positive = self.cmp(Pred::Gt, Ty::I64, er, Operand::Int(0));
        self.terminate(Term::Branch {
            cond: positive,
            then: normal,
            els: subnormal,
        });
        self.start(normal);
        let mask = self.p.int((1u128 << l.mantissa_bits) - 1);
        let fraction = self.i64_op(BinOp::And, rn, mask);
        let biased = self.i64_op(BinOp::Shl, er, Operand::Int(l.mantissa_bits));
        let value = self.i64_op(BinOp::Or, fraction, biased);
        let signed = self.i64_op(BinOp::Or, value, sx);
        self.return_bits(l, signed);
        self.start(subnormal);
        let count = self.i64_op(BinOp::Sub, Operand::Int(1), er);
        let shifted = self.i64_op(BinOp::UShr, rn, count);
        let signed = self.i64_op(BinOp::Or, shifted, sx);
        self.return_bits(l, signed);
        let sym = if float == Ty::F32 {
            SYM_REM_F32
        } else {
            SYM_REM_F64
        };
        self.finish(sym, params, 2, float, false, false);
    }
}
