//! Runtime SIMD lane kernels past [`super::simdintrinsic`]'s portable
//! lanes, expanded lane by lane as the reference expands them
//! (`simd-arithmetic/arithmetic.rs`):
//!
//! - `simd_neg` negates each lane (a float lane's sign flips);
//!   `simd_fabs` clears a float lane's sign bit through its bits;
//! - `simd_ctlz`, `simd_cttz`, `simd_ctpop`, `simd_bswap` and
//!   `simd_bitreverse`: each lane's scalar kernel ([`Lower::bit_count`]);
//! - the float rounding and math kernels (`simd_ceil`, `simd_floor`,
//!   `simd_round`, `simd_round_ties_even`, `simd_trunc`, `simd_fsqrt`,
//!   `simd_fsin`, `simd_fcos`, `simd_fexp`, `simd_fexp2`, `simd_flog`,
//!   `simd_flog2`, `simd_flog10`, `simd_fma`, `simd_relaxed_fma`) call
//!   each lane's C library function, as the scalar intrinsics do
//!   ([`super::floatintrinsic`]);
//! - `simd_div` and `simd_rem`: each lane's quotient or remainder (a
//!   float remainder calls `rg.rem.F`); `simd_saturating_add` and
//!   `simd_saturating_sub` clamp each integer lane at its bounds;
//! - `simd_minimum_number_nsz` and `simd_maximum_number_nsz`: a NaN lane
//!   gives the other operand's lane, equal lanes the union (minimum) or
//!   intersection (maximum) of their bits, others the lesser (greater);
//! - `simd_carryless_mul`: each lane's carry-less product, a loop over
//!   the right lane's bits;
//! - `simd_funnel_shl` and `simd_funnel_shr`: each high and low lane
//!   pair shifted by the count lane (below the width);
//! - `simd_select` takes lane `k` of `a` for a nonzero mask lane, of `b`
//!   for a zero one;
//!   `simd_select_bitmask` for bit `k` of its integer or byte array mask;
//! - `simd_bitmask` into a byte array: lane `k`'s sign bit is bit `k % 8`
//!   of byte `k / 8`;
//! - the folds `simd_reduce_add_ordered` and `simd_reduce_mul_ordered`
//!   (from the seed, in lane order), `simd_reduce_mul_unordered`,
//!   `simd_reduce_min` and `simd_reduce_max`;
//! - `simd_cast` from float to integer lanes converts each lane (its value
//!   is in range); `simd_as` casts as `as` does, a float saturating to an
//!   integer.
//!
//! The pointer and memory lanes are [`super::simdmemory`]'s.

use super::aggr::Repr;
use super::arith::Real;
use super::func::Frame;
use super::simdintrinsic::Lanes;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{BinOp, ConvOp, Operand, Pred, Term, Ty, UnOp};
use crate::names::NONE;
use crate::types::ty::{self, TyId};

/// A lowered call: its scalar operand, or the slot of its object.
pub(super) type Lowered = (Option<Operand>, u32);

/// The C library kernels of the float lane maps: SIMD name, `f32` and
/// `f64` kernel ([`crate::lowered::FLOAT_KERNELS`]).
pub(super) const MATH: [(&str, &str, &str); 15] = [
    ("simd_ceil", "ceilf32", "ceilf64"),
    ("simd_floor", "floorf32", "floorf64"),
    ("simd_round", "roundf32", "roundf64"),
    (
        "simd_round_ties_even",
        "round_ties_even_f32",
        "round_ties_even_f64",
    ),
    ("simd_trunc", "truncf32", "truncf64"),
    ("simd_fsqrt", "sqrtf32", "sqrtf64"),
    ("simd_fsin", "sinf32", "sinf64"),
    ("simd_fcos", "cosf32", "cosf64"),
    ("simd_fexp", "expf32", "expf64"),
    ("simd_fexp2", "exp2f32", "exp2f64"),
    ("simd_flog", "logf32", "logf64"),
    ("simd_flog2", "log2f32", "log2f64"),
    ("simd_flog10", "log10f32", "log10f64"),
    ("simd_fma", "fmaf32", "fmaf64"),
    ("simd_relaxed_fma", "fmaf32", "fmaf64"),
];

impl Lower<'_> {
    /// SIMD intrinsic `name` over `targs` with argument values `args` and
    /// result type `result` when it is one of this module's (or
    /// [`super::simdmemory`]'s) kernels; `None` for another.
    pub(super) fn simd_kernel_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<Lowered>> {
        let at = (frame, node);
        if let ("simd_select_bitmask", &[m, t], &[mask, a, b]) = (name, targs, args) {
            return self.select_bitmask(at, (m, t), [mask, a, b]).map(Some);
        }
        if let Some(lowered) = self.simd_memory_call(at, name, (targs, result), args)? {
            return Ok(Some(lowered));
        }
        let Some(&t) = targs.first() else {
            return Ok(None);
        };
        if let ("simd_cast" | "simd_as", &[v]) = (name, args)
            && let Some(lowered) = self.half_cast(at, name == "simd_as", (t, result), v)?
        {
            return Ok(Some(lowered));
        }
        let Some(lanes) = self.lanes(t) else {
            return self.half_kernel(at, name, (t, result), args);
        };
        if let Some(lowered) = self.simd_fold(at, name, (lanes, result), args)? {
            return Ok(Some(lowered));
        }
        if let Some(lowered) = self.simd_cast_kernel(at, name, (t, result), args)? {
            return Ok(Some(lowered));
        }
        let float = matches!(lanes.ty, Ty::F32 | Ty::F64);
        let wide = lanes.ty == Ty::F64;
        let inputs: Vec<(u32, Lanes)> = args.iter().map(|&v| (v, lanes)).collect();
        let lowered = match name {
            "simd_neg" => self.lane_map(at, (lanes, t), &inputs, |this, l| {
                Some(this.unary_op(UnOp::Neg, lanes.ty, l[0]))
            })?,
            "simd_fabs" if float => {
                let bits = Lanes {
                    ty: bits_ty(lanes.ty),
                    ..lanes
                };
                let magnitude = self.p.int((1u128 << (bits.ty.bits(self.platform) - 1)) - 1);
                let inputs = [(args[0], bits)];
                self.lane_map(at, (bits, t), &inputs, |this, l| {
                    Some(this.bin(BinOp::And, bits.ty, l[0], magnitude))
                })?
            }
            "simd_ctlz" | "simd_cttz" | "simd_ctpop" if !float => {
                let (elem, _) = self
                    .vector_shape(t)
                    .ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
                let kernel = &name["simd_".len()..];
                self.lane_map(at, (lanes, t), &inputs, |this, l| {
                    let count = this.bit_count(kernel, elem, l[0])?;
                    Some(this.resize(Ty::U32, false, lanes.ty, count))
                })?
            }
            "simd_bswap" | "simd_bitreverse" if !float => {
                let width = lanes.ty.bits(self.platform);
                self.lane_map(at, (lanes, t), &inputs, |this, l| {
                    let x = match name {
                        "simd_bitreverse" => this.reverse_bits(lanes.ty, width, l[0]),
                        _ => l[0],
                    };
                    Some(this.swap_bytes(lanes.ty, width, x))
                })?
            }
            _ if float && MATH.iter().any(|m| m.0 == name) => {
                let m = MATH.iter().find(|m| m.0 == name).expect("a math kernel");
                let kernel = if wide { m.2 } else { m.1 };
                self.lane_map(at, (lanes, t), &inputs, |this, l| {
                    this.float_kernel_call(kernel, l)
                })?
            }
            _ => return self.simd_binary_kernel(at, name, (lanes, t), &inputs),
        };
        Ok(Some(lowered))
    }

    /// The two- and three-operand lane maps: division, saturation, float
    /// extrema, carry-less products and funnel shifts.
    fn simd_binary_kernel(
        &mut self,
        at: (Frame, u32),
        name: &str,
        (lanes, t): (Lanes, TyId),
        inputs: &[(u32, Lanes)],
    ) -> LResult<Option<Lowered>> {
        let float = matches!(lanes.ty, Ty::F32 | Ty::F64);
        let ty = lanes.ty;
        let lowered = match (name, inputs.len()) {
            ("simd_div" | "simd_rem", 2) => {
                let rem = name == "simd_rem";
                self.lane_map(at, (lanes, t), inputs, |this, l| {
                    Some(match (float, rem, lanes.signed) {
                        (true, false, _) => this.bin(BinOp::Div, ty, l[0], l[1]),
                        (true, true, _) => {
                            this.float_arith(crate::syntax::BinOp::Rem, ty, l[0], l[1])
                        }
                        (false, false, true) => this.bin(BinOp::Div, ty, l[0], l[1]),
                        (false, false, false) => this.bin(BinOp::UDiv, ty, l[0], l[1]),
                        (false, true, true) => this.bin(BinOp::Mod, ty, l[0], l[1]),
                        (false, true, false) => this.bin(BinOp::UMod, ty, l[0], l[1]),
                    })
                })?
            }
            ("simd_saturating_add" | "simd_saturating_sub", 2) if !float => {
                let (elem, _) = self
                    .vector_shape(t)
                    .ok_or_else(|| self.error(at.0, at.1, UNSUPPORTED))?;
                let add = name == "simd_saturating_add";
                self.lane_map(at, (lanes, t), inputs, |this, l| {
                    this.saturating(add, elem, l[0], l[1])
                })?
            }
            ("simd_minimum_number_nsz" | "simd_maximum_number_nsz", 2) if float => {
                let min = name == "simd_minimum_number_nsz";
                self.lane_map(at, (lanes, t), inputs, |this, l| {
                    Some(this.float_extremum(min, ty, l[0], l[1]))
                })?
            }
            ("simd_carryless_mul", 2) if !float => {
                self.lane_map(at, (lanes, t), inputs, |this, l| {
                    Some(this.carryless(ty, l[0], l[1]))
                })?
            }
            ("simd_funnel_shl" | "simd_funnel_shr", 3) if !float => {
                let left = name == "simd_funnel_shl";
                self.lane_map(at, (lanes, t), inputs, |this, l| {
                    Some(this.funnel(left, ty, [l[0], l[1], l[2]]))
                })?
            }
            _ => return Ok(None),
        };
        Ok(Some(lowered))
    }

    /// The folds, `simd_select` and `simd_bitmask` into a byte array over
    /// a vector of `lanes`; `None` for another intrinsic.
    fn simd_fold(
        &mut self,
        (frame, node): (Frame, u32),
        name: &str,
        (lanes, result): (Lanes, TyId),
        args: &[u32],
    ) -> LResult<Option<Lowered>> {
        let ty = lanes.ty;
        let float = matches!(ty, Ty::F32 | Ty::F64);
        let value = match (name, args) {
            ("simd_reduce_add_ordered" | "simd_reduce_mul_ordered", &[v, seed]) => {
                let op = match name {
                    "simd_reduce_add_ordered" => BinOp::Add,
                    _ => BinOp::Mul,
                };
                let base = self.vector_addr(frame, v, node)?;
                let mut acc = self.operand(frame, seed, node)?;
                for k in 0..lanes.count {
                    let x = self.lane(base, lanes, k);
                    acc = self.bin(op, ty, acc, x);
                }
                acc
            }
            ("simd_reduce_mul_unordered" | "simd_reduce_min" | "simd_reduce_max", &[v]) => {
                let base = self.vector_addr(frame, v, node)?;
                let mut acc = self.lane(base, lanes, 0);
                for k in 1..lanes.count {
                    let x = self.lane(base, lanes, k);
                    acc = match name {
                        "simd_reduce_mul_unordered" => self.bin(BinOp::Mul, ty, acc, x),
                        _ if float => self.float_extremum(name == "simd_reduce_min", ty, acc, x),
                        _ => self.int_extremum(name == "simd_reduce_min", lanes, acc, x),
                    };
                }
                acc
            }
            ("simd_select", &[mask, a, b]) => {
                return self.select(frame, node, lanes, [mask, a, b]).map(Some);
            }
            ("simd_bitmask", &[v]) if matches!(self.repr(result), Some(Repr::Obj { .. })) => {
                return self
                    .bitmask_bytes(frame, node, (lanes, result), v)
                    .map(Some);
            }
            _ => return Ok(None),
        };
        Ok(Some((Some(value), NONE)))
    }

    /// `simd_cast` from float to integer lanes and `simd_as`; `None` for
    /// another (an exact cast stays [`Lower::lane_cast`]'s caller's).
    fn simd_cast_kernel(
        &mut self,
        at: (Frame, u32),
        name: &str,
        (t, result): (TyId, TyId),
        args: &[u32],
    ) -> LResult<Option<Lowered>> {
        let (&[v], true) = (args, matches!(name, "simd_cast" | "simd_as")) else {
            return Ok(None);
        };
        let (Some(from), Some(to), Some((elem, _))) =
            (self.lanes(t), self.lanes(result), self.vector_shape(result))
        else {
            return Ok(None);
        };
        let float = |ty: Ty| matches!(ty, Ty::F32 | Ty::F64);
        let to_int = float(from.ty) && !float(to.ty);
        if !to_int && name == "simd_cast" {
            return Ok(None);
        }
        let saturating = name == "simd_as";
        self.lane_map(at, (to, result), &[(v, from)], |this, l| {
            this.converted_lane(saturating, (from, to), elem, l[0])
        })
        .map(Some)
    }

    /// `x`, a lane of `from`, converted to a lane of `to`, whose type is
    /// `elem`: `simd_as` (`saturating`) bounds a float for an integer.
    pub(super) fn converted_lane(
        &mut self,
        saturating: bool,
        (from, to): (Lanes, Lanes),
        elem: TyId,
        x: Operand,
    ) -> Option<Operand> {
        let float = |ty: Ty| matches!(ty, Ty::F32 | Ty::F64);
        if !float(from.ty) || float(to.ty) {
            return self.lane_cast(from, to, x);
        }
        if saturating {
            let int = ty::as_int(elem)?;
            return Some(self.saturate(Real::Native(from.ty, x), int, to.ty));
        }
        let op = match to.signed {
            true => ConvOp::FpToSi,
            false => ConvOp::FpToUi,
        };
        Some(self.convert(op, to.ty, from.ty, x))
    }

    /// A vector of type `t` (of `out` lanes) whose lane `k` is `f` of lane
    /// `k` of each input vector, read as its view's lanes.
    pub(super) fn lane_map(
        &mut self,
        (frame, node): (Frame, u32),
        (out, t): (Lanes, TyId),
        inputs: &[(u32, Lanes)],
        mut f: impl FnMut(&mut Self, &[Operand]) -> Option<Operand>,
    ) -> LResult<Lowered> {
        let mut bases = Vec::with_capacity(inputs.len());
        for &(v, view) in inputs {
            if view.count != out.count {
                return Err(self.error(frame, node, UNSUPPORTED));
            }
            bases.push((self.vector_addr(frame, v, node)?, view));
        }
        let Some(Repr::Obj { size, align, .. }) = self.repr(t) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let slot = self.obj_slot(size, align);
        let mut lanes = Vec::with_capacity(bases.len());
        for k in 0..out.count {
            lanes.clear();
            for &(base, view) in &bases {
                lanes.push(self.lane(base, view, k));
            }
            let value = f(self, &lanes).ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
            let base = self.slot_addr(slot);
            self.set_lane(base, out, k, value);
        }
        Ok((None, slot))
    }

    /// The address of vector value `v`'s slot.
    pub(super) fn vector_addr(&mut self, frame: Frame, v: u32, node: u32) -> LResult<Operand> {
        let slot = self.f.val_slots[v as usize];
        if slot == NONE {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        Ok(self.slot_addr(slot))
    }

    /// All ones of `ty` for a set truth value `flag`, else zero.
    pub(super) fn all_ones(&mut self, ty: Ty, flag: Operand) -> Operand {
        let flag = self.resize(Ty::I64, false, ty, flag);
        self.unary_op(UnOp::Neg, ty, flag)
    }

    /// `simd_select::<M, T>(mask, a, b)` over mask `lanes`: lane `k` of
    /// `a` where mask lane `k` is nonzero, else of `b`, through the lanes'
    /// bits.
    fn select(
        &mut self,
        frame: Frame,
        node: u32,
        lanes: Lanes,
        [mask, a, b]: [u32; 3],
    ) -> LResult<Lowered> {
        let t = self.b.values[frame.values + a as usize].ty;
        let Some(values) = self.moved_lanes(t) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let bits = Lanes {
            ty: bits_ty(values.ty),
            ..values
        };
        let inputs = [(mask, lanes), (a, bits), (b, bits)];
        self.lane_map((frame, node), (bits, t), &inputs, |this, l| {
            let set = this.cmp(Pred::Ne, lanes.ty, l[0], Operand::Int(0));
            Some(this.blend(bits.ty, set, l[1], l[2]))
        })
    }

    /// `b ^ ((a ^ b) & m)` of type `ty`: `a` for a set `flag`, else `b`.
    fn blend(&mut self, ty: Ty, flag: Operand, a: Operand, b: Operand) -> Operand {
        let m = self.all_ones(ty, flag);
        let d = self.bin(BinOp::Xor, ty, a, b);
        let d = self.bin(BinOp::And, ty, d, m);
        self.bin(BinOp::Xor, ty, b, d)
    }

    /// `simd_select_bitmask::<M, T>(mask, a, b)`: lane `k` of `a` where
    /// bit `k` of the integer (or byte array) mask is set, else of `b`.
    fn select_bitmask(
        &mut self,
        (frame, node): (Frame, u32),
        (m, t): (TyId, TyId),
        [mask, a, b]: [u32; 3],
    ) -> LResult<Lowered> {
        let (Some(values), Some(Repr::Obj { size, align, .. })) =
            (self.moved_lanes(t), self.repr(t))
        else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let bits = Lanes {
            ty: bits_ty(values.ty),
            ..values
        };
        let scalar = match self.repr(m) {
            Some(Repr::Scalar(ty)) => Some((ty, self.operand(frame, mask, node)?)),
            Some(Repr::Obj { .. }) => None,
            _ => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        let bytes = match scalar {
            None => Some(self.vector_addr(frame, mask, node)?),
            Some(_) => None,
        };
        let (a, b) = (
            self.vector_addr(frame, a, node)?,
            self.vector_addr(frame, b, node)?,
        );
        let slot = self.obj_slot(size, align);
        for k in 0..values.count {
            let (ty, word, bit) = match (scalar, bytes) {
                (Some((ty, word)), _) => (ty, word, k),
                (None, Some(base)) => {
                    let byte = Lanes {
                        ty: Ty::U8,
                        size: 1,
                        count: 0,
                        signed: false,
                    };
                    (Ty::U8, self.lane(base, byte, k / 8), k % 8)
                }
                (None, None) => return Err(self.error(frame, node, UNSUPPORTED)),
            };
            let one = self.p.int(1u128 << bit);
            let picked = self.bin(BinOp::And, ty, word, one);
            let set = self.cmp(Pred::Ne, ty, picked, Operand::Int(0));
            let (x, y) = (self.lane(a, bits, k), self.lane(b, bits, k));
            let value = self.blend(bits.ty, set, x, y);
            let out = self.slot_addr(slot);
            self.set_lane(out, bits, k, value);
        }
        Ok((None, slot))
    }

    /// `simd_bitmask` into byte array `result`: lane `k`'s sign bit as bit
    /// `k % 8` of byte `k / 8`.
    fn bitmask_bytes(
        &mut self,
        frame: Frame,
        node: u32,
        (lanes, result): (Lanes, TyId),
        v: u32,
    ) -> LResult<Lowered> {
        let Some(Repr::Obj { size, align, .. }) = self.repr(result) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        if size * 8 < lanes.count {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let signed = Lanes {
            ty: signed_ty(lanes.ty),
            ..lanes
        };
        let base = self.vector_addr(frame, v, node)?;
        let slot = self.obj_slot(size, align);
        let byte = Lanes {
            ty: Ty::U8,
            size: 1,
            count: size,
            signed: false,
        };
        for j in 0..size {
            let mut acc = Operand::Int(0);
            for k in j * 8..(j * 8 + 8).min(lanes.count) {
                let x = self.lane(base, signed, k);
                let negative = self.cmp(Pred::Lt, signed.ty, x, Operand::Int(0));
                let bit = match k % 8 {
                    0 => negative,
                    s => self.bin(BinOp::Shl, Ty::I64, negative, Operand::Int(s as u32)),
                };
                acc = self.bin(BinOp::Or, Ty::I64, acc, bit);
            }
            let value = self.resize(Ty::I64, false, Ty::U8, acc);
            let out = self.slot_addr(slot);
            self.set_lane(out, byte, j, value);
        }
        Ok((None, slot))
    }

    /// The lesser (`min`) or greater of integer lanes `acc` and `x`: `x`
    /// when it compares past `acc`.
    fn int_extremum(&mut self, min: bool, lanes: Lanes, acc: Operand, x: Operand) -> Operand {
        let pred = match (min, lanes.signed) {
            (true, true) => Pred::Lt,
            (true, false) => Pred::Ult,
            (false, true) => Pred::Gt,
            (false, false) => Pred::Ugt,
        };
        let past = self.cmp(pred, lanes.ty, x, acc);
        self.blend(lanes.ty, past, x, acc)
    }

    /// `minimum_number_nsz` (`min`) or `maximum_number_nsz` of float lanes
    /// `x` and `y` of `ty`: the other for a NaN, the bits' union (minimum)
    /// or intersection for equal lanes, else the lesser (greater).
    fn float_extremum(&mut self, min: bool, ty: Ty, x: Operand, y: Operand) -> Operand {
        let bits = bits_ty(ty);
        let bytes = ty.bits(self.platform) / 8;
        let (out, other) = (
            self.obj_slot(u64::from(bytes), bytes),
            self.obj_slot(u64::from(bytes), bytes),
        );
        let [y_check, ordered, equal, compare, take_x, take_y, join] =
            [(); 7].map(|()| self.label());
        let x_nan = self.cmp(Pred::Ne, ty, x, x);
        let y_nan = self.cmp(Pred::Ne, ty, y, y);
        self.branch(x_nan, take_y, y_check);
        self.start(y_check);
        self.branch(y_nan, take_x, ordered);
        self.start(ordered);
        let same = self.cmp(Pred::Eq, ty, x, y);
        self.branch(same, equal, compare);
        self.start(equal);
        self.store(ty, x, out);
        self.store(ty, y, other);
        let (xb, yb) = (self.load(bits, out), self.load(bits, other));
        let op = if min { BinOp::Or } else { BinOp::And };
        let joined = self.bin(op, bits, xb, yb);
        self.store(bits, joined, out);
        self.terminate(Term::Jump(join));
        self.start(compare);
        let pred = if min { Pred::Lt } else { Pred::Gt };
        let first = self.cmp(pred, ty, x, y);
        self.branch(first, take_x, take_y);
        for (label, value) in [(take_x, x), (take_y, y)] {
            self.start(label);
            self.store(ty, value, out);
            self.terminate(Term::Jump(join));
        }
        self.start(join);
        self.load(ty, out)
    }

    /// Ends the block branching on `cond`.
    fn branch(&mut self, cond: Operand, then: u32, els: u32) {
        self.terminate(Term::Branch { cond, then, els });
    }

    /// The carry-less product of lanes `x` and `y` of `ty`: `x` shifted
    /// left and `y` right per step, `x` added (xor) for each set low bit.
    fn carryless(&mut self, ty: Ty, x: Operand, y: Operand) -> Operand {
        let (a, b, acc) = (self.slot(ty), self.slot(ty), self.slot(ty));
        self.store(ty, x, a);
        self.store(ty, y, b);
        self.store(ty, Operand::Int(0), acc);
        let (head, body, exit) = (self.label(), self.label(), self.label());
        self.terminate(Term::Jump(head));
        self.start(head);
        let bv = self.load(ty, b);
        let more = self.cmp(Pred::Ne, ty, bv, Operand::Int(0));
        self.branch(more, body, exit);
        self.start(body);
        let low = self.bin(BinOp::And, ty, bv, Operand::Int(1));
        let m = self.unary_op(UnOp::Neg, ty, low);
        let av = self.load(ty, a);
        let term = self.bin(BinOp::And, ty, av, m);
        let sum = self.load(ty, acc);
        let sum = self.bin(BinOp::Xor, ty, sum, term);
        self.store(ty, sum, acc);
        let shifted = self.bin(BinOp::Shl, ty, av, Operand::Int(1));
        self.store(ty, shifted, a);
        let rest = self.bin(BinOp::UShr, ty, bv, Operand::Int(1));
        self.store(ty, rest, b);
        self.terminate(Term::Jump(head));
        self.start(exit);
        self.load(ty, acc)
    }

    /// The funnel shift of high and low lanes by count lane `c` (below the
    /// width): `hi << c | lo >> (w - c)` (`left`), else `hi << (w - c) |
    /// lo >> c`, the complementary shift dropped for a zero count.
    fn funnel(&mut self, left: bool, ty: Ty, [hi, lo, c]: [Operand; 3]) -> Operand {
        let negated = self.unary_op(UnOp::Neg, ty, c);
        let inverse = self.bin(
            BinOp::And,
            ty,
            negated,
            Operand::Int(ty.bits(self.platform) - 1),
        );
        let nonzero = self.cmp(Pred::Ne, ty, c, Operand::Int(0));
        let keep = self.all_ones(ty, nonzero);
        let (a, b) = match left {
            true => {
                let a = self.bin(BinOp::Shl, ty, hi, c);
                let b = self.bin(BinOp::UShr, ty, lo, inverse);
                (a, self.bin(BinOp::And, ty, b, keep))
            }
            false => {
                let a = self.bin(BinOp::Shl, ty, hi, inverse);
                let a = self.bin(BinOp::And, ty, a, keep);
                (a, self.bin(BinOp::UShr, ty, lo, c))
            }
        };
        self.bin(BinOp::Or, ty, a, b)
    }
}

/// The integer type of float lane type `ty`'s bits (`ty` itself for
/// another).
pub(super) fn bits_ty(ty: Ty) -> Ty {
    match ty {
        Ty::F32 => Ty::U32,
        Ty::F64 => Ty::I64,
        other => other,
    }
}

/// The signed integer type of `ty`'s width (a lane's sign bit test).
fn signed_ty(ty: Ty) -> Ty {
    match ty {
        Ty::U8 => Ty::I8,
        Ty::U16 => Ty::I16,
        Ty::U32 | Ty::F32 => Ty::I32,
        Ty::F64 => Ty::I64,
        other => other,
    }
}
