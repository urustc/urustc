//! Machine vector operations for portable SIMD intrinsics. A `simd_*`
//! intrinsic over sixteen bytes of integer lanes is one SSE2 operation
//! (LowIR's `vector`) where the machine has one with the lanes' meaning
//! of [`super::simdintrinsic`]:
//!
//! - `simd_and`, `simd_or`, `simd_xor`: `pand`, `por`, `pxor`;
//! - `simd_add`, `simd_sub`: `padd` and `psub` of the lanes' size;
//! - `simd_eq` of lanes below eight bytes, into a mask of lanes the same
//!   size: `pcmpeq`;
//! - `simd_gt` and `simd_lt` of signed lanes below eight bytes: `pcmpgt`,
//!   `lt` with its operands exchanged;
//! - `simd_ne`, `simd_le` and `simd_ge` of the same lanes: the opposite
//!   comparison and `pxor` with ones;
//! - `simd_bitmask` of sixteen byte lanes into an integer: `pmovmskb`;
//! - `simd_splat`: the lane repeated over a word by a multiplication,
//!   the word in both halves (`fromi64`, `punpcklqdq`).
//!
//! An operand is loaded whole from its value's slot, which has the
//! vector's alignment, and a vector result is stored whole to a slot of
//! the result's type. Every other intrinsic and shape expands lane by
//! lane: hashbrown's group probe is three of these calls, and its
//! lanes' scalar code was half of a self-built compiler's instructions.

use super::Lower;
use super::aggr::Repr;
use crate::lowered::{BinOp, Inst, Operand, Ty, VecOp};
use crate::names::NONE;
use crate::types::ty::TyId;

/// A vector's bytes.
const BYTES: u64 = 16;

impl Lower<'_> {
    /// SIMD intrinsic `name` over `targs` with argument values `args` and
    /// result type `result` as one machine operation; `None` for a call
    /// that expands lane by lane.
    pub(super) fn simd_vector_call(
        &mut self,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
    ) -> Option<(Option<Operand>, u32)> {
        let t = *targs.first()?;
        let size = self.vector_lanes(t)?;
        let lanes = self.lanes(t)?;
        if args.iter().any(|&v| self.f.val_slots[v as usize] == NONE) {
            return None;
        }
        if let ("simd_bitmask", &[v]) = (name, args) {
            let Some(Repr::Scalar(to)) = self.repr(result) else {
                return None;
            };
            if size != 0 || !matches!(to, Ty::U16 | Ty::I16 | Ty::U32 | Ty::I32 | Ty::I64) {
                return None;
            }
            let a = self.vector_load(v);
            let bits = self.vector(VecOp::SignBits, a, Operand::Null);
            let bits = self.resize(Ty::I32, false, to, bits);
            return Some((Some(bits), NONE));
        }
        let &[a, b] = args else {
            return None;
        };
        let compared = size < 3 && self.vector_lanes(result) == Some(size);
        let (op, exchanged, opposite) = match name {
            "simd_and" => (VecOp::And, false, false),
            "simd_or" => (VecOp::Or, false, false),
            "simd_xor" => (VecOp::Xor, false, false),
            "simd_add" => (VecOp::Add(size), false, false),
            "simd_sub" => (VecOp::Sub(size), false, false),
            "simd_eq" if compared => (VecOp::Eq(size), false, false),
            "simd_ne" if compared => (VecOp::Eq(size), false, true),
            "simd_gt" if compared && lanes.signed => (VecOp::Gt(size), false, false),
            "simd_le" if compared && lanes.signed => (VecOp::Gt(size), false, true),
            "simd_lt" if compared && lanes.signed => (VecOp::Gt(size), true, false),
            "simd_ge" if compared && lanes.signed => (VecOp::Gt(size), true, true),
            _ => return None,
        };
        let Some(Repr::Obj { size, align, .. }) = self.repr(result) else {
            return None;
        };
        if size != BYTES {
            return None;
        }
        let (a, b) = if exchanged { (b, a) } else { (a, b) };
        let (a, b) = (self.vector_load(a), self.vector_load(b));
        let mut value = self.vector(op, a, b);
        if opposite {
            let ones = self.vector(VecOp::Eq(0), a, a);
            value = self.vector(VecOp::Xor, value, ones);
        }
        let slot = self.obj_slot(size, align);
        self.store(Ty::V128, value, slot);
        Some((None, slot))
    }

    fn vector(&mut self, op: VecOp, a: Operand, b: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::Vector { dst, op, a, b });
        Operand::Temp(dst)
    }

    /// The slot of a vector of type `t` with `x`, a scalar of type `ty`,
    /// in each lane; `None` when its lanes are not sixteen bytes of
    /// integers.
    pub(super) fn simd_vector_splat(&mut self, t: TyId, ty: Ty, x: Operand) -> Option<u32> {
        let lane = 8u32 << self.vector_lanes(t)?;
        let Repr::Obj { size, align, .. } = self.repr(t)? else {
            return None;
        };
        // Ones at each lane's low bit.
        let ones = u128::from(u64::MAX) / ((1u128 << lane) - 1);
        let word = match x {
            Operand::Int(x) => {
                let lane = u128::from(x) & ((1u128 << lane) - 1);
                self.p.int(lane * ones)
            }
            _ if lane == 64 => x,
            _ => {
                let word = self.zero_extended(ty, x);
                let ones = self.p.int(ones);
                self.bin(BinOp::Mul, Ty::I64, word, ones)
            }
        };
        let half = self.vector(VecOp::Word, word, Operand::Null);
        let whole = self.vector(VecOp::Halves, half, half);
        let slot = self.obj_slot(size, align);
        self.store(Ty::V128, whole, slot);
        Some(slot)
    }

    /// Integer `x` of type `ty`, narrower than a word, as the `i64` of
    /// its bits.
    fn zero_extended(&mut self, ty: Ty, x: Operand) -> Operand {
        let unsigned = match ty {
            Ty::I8 => Ty::U8,
            Ty::I16 => Ty::U16,
            Ty::I32 => Ty::U32,
            other => other,
        };
        let mut x = x;
        if unsigned != ty {
            let dst = self.temp();
            self.emit(Inst::Copy {
                dst,
                ty: unsigned,
                a: x,
            });
            x = Operand::Temp(dst);
        }
        self.resize(unsigned, false, Ty::I64, x)
    }

    /// The size, as a power of two bytes, of the integer lanes that fill
    /// the sixteen bytes of vector `t`.
    fn vector_lanes(&self, t: TyId) -> Option<u8> {
        let lanes = self.lanes(t)?;
        let size = match (lanes.ty, lanes.size) {
            (Ty::I8 | Ty::U8, 1) => 0,
            (Ty::I16 | Ty::U16, 2) => 1,
            (Ty::I32 | Ty::U32, 4) => 2,
            (Ty::I64, 8) => 3,
            _ => return None,
        };
        let whole = matches!(self.repr(t), Some(Repr::Obj { size: BYTES, .. }));
        (whole && lanes.size * lanes.count == BYTES).then_some(size)
    }

    /// The vector in value `v`'s slot.
    fn vector_load(&mut self, v: u32) -> Operand {
        self.load(Ty::V128, self.f.val_slots[v as usize])
    }
}
