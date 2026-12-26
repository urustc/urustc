//! Vectors of `f16` lanes. x86-64 computes no `f16`, so a lane is the
//! object of its two bytes, not a scalar ([`super::softfloat`]).
//!
//! - An intrinsic that only moves lanes (a shuffle, a selection, a masked
//!   load) moves them as the integers of their bits.
//! - A cast converts as the scalar cast does. Four or eight lanes to or from
//!   `f32` are one instruction in a function that enables `f16c`: it is what
//!   the function is written for (`_mm256_cvtph_ps`), and a runtime function
//!   would be called for each lane.
//! - An operator, comparison, function or ordered fold computes each lane as
//!   the scalar one computes an `f16`. A sum or product is rounded before
//!   the next lane joins it.

use super::aggr::Repr;
use super::func::Frame;
use super::simdintrinsic::Lanes;
use super::simdkernel::{Lowered, MATH};
use super::{LResult, Lower, UNSUPPORTED};
use crate::configuration::Platform;
use crate::literal::FloatTy;
use crate::lowered::{BinOp, Operand, Ty};
use crate::names::NONE;
use crate::syntax::BinOp as Op;
use crate::types::ty::{self, TyId};

/// `vcvtph2ps` and `vcvtps2ph` of four and of eight lanes, as
/// [`crate::isa::llvmx86`] writes a row. The immediate 4 rounds as `MXCSR`
/// says.
const CONVERSIONS: [(u64, bool, &str, &str); 4] = [
    (4, true, "c4e27913c1", "xmm0=o xmm1=i0"),
    (8, true, "c4e27d13c1", "xmm0=o xmm1=i0"),
    (4, false, "c4e3791dc804", "xmm0=o xmm1=i0"),
    (8, false, "c4e37d1dc804", "xmm0=o xmm1=i0"),
];

/// The operator that intrinsic `name` applies to each pair of lanes.
fn operator(name: &str) -> Option<Op> {
    Some(match name {
        "simd_add" => Op::Add,
        "simd_sub" => Op::Sub,
        "simd_mul" => Op::Mul,
        "simd_div" => Op::Div,
        "simd_rem" => Op::Rem,
        "simd_eq" => Op::Eq,
        "simd_ne" => Op::Ne,
        "simd_lt" => Op::Lt,
        "simd_le" => Op::Le,
        "simd_gt" => Op::Gt,
        "simd_ge" => Op::Ge,
        _ => return None,
    })
}

impl Lower<'_> {
    /// The lanes of vector type `t` for an intrinsic that only moves them.
    pub(super) fn moved_lanes(&self, t: TyId) -> Option<Lanes> {
        self.lanes(t).or_else(|| self.half_lanes(t))
    }

    /// The bits of the lanes of `t`, a vector of `f16`.
    pub(super) fn half_lanes(&self, t: TyId) -> Option<Lanes> {
        let (elem, count) = self.vector_shape(t)?;
        (super::wide_float_ty(elem) == Some(FloatTy::F16)).then_some(Lanes {
            ty: Ty::U16,
            size: 2,
            count,
            signed: false,
        })
    }

    /// `simd_cast` and `simd_as` (`saturating`) of vector `v` of type `t`
    /// to `result`, when either has `f16` lanes.
    pub(super) fn half_cast(
        &mut self,
        at: (Frame, u32),
        saturating: bool,
        (t, result): (TyId, TyId),
        v: u32,
    ) -> LResult<Option<Lowered>> {
        let (from_half, to_half) = (self.half_lanes(t), self.half_lanes(result));
        let (Some(from), Some(to)) = (from_half.or(self.lanes(t)), to_half.or(self.lanes(result)))
        else {
            return Ok(None);
        };
        match (from_half, to_half) {
            (None, None) => return Ok(None),
            (Some(_), Some(_)) => {
                return self
                    .lane_map(at, (to, result), &[(v, from)], |_, l| Some(l[0]))
                    .map(Some);
            }
            _ => {}
        }
        let other = if from_half.is_some() { to.ty } else { from.ty };
        if other == Ty::F32
            && let Some(row) = CONVERSIONS
                .iter()
                .find(|row| (row.0, row.1) == (from.count, from_half.is_some()))
            && self.enables("f16c")
        {
            return self.x86_code(at, (row.2, row.3), &[v], result).map(Some);
        }
        let elem = self.vector_shape(result).map_or(result, |shape| shape.0);
        // Arm's own conversions to 16 bits are written as `simd_cast`, and
        // saturate.
        let saturating = saturating || self.platform == Platform::AArch64Linux;
        let single = Lanes {
            ty: Ty::F32,
            size: 4,
            ..from
        };
        self.lane_map(at, (to, result), &[(v, from)], |this, l| {
            if to_half.is_some() {
                return this.lane_to_half(from, single, l[0]);
            }
            let slot = this.half_slot(l[0]);
            let x = this.half_to_single(Operand::Slot(slot));
            this.converted_lane(saturating, (single, to), elem, x)
        })
        .map(Some)
    }

    /// Intrinsic `name` when it computes with the `f16` lanes of its
    /// arguments `args`, the first of type `t`; `None` for another.
    pub(super) fn half_kernel(
        &mut self,
        at: (Frame, u32),
        name: &str,
        (t, result): (TyId, TyId),
        args: &[u32],
    ) -> LResult<Option<Lowered>> {
        let Some(lanes) = self.half_lanes(t) else {
            return Ok(None);
        };
        if let ("simd_neg" | "simd_fabs", &[v]) = (name, args) {
            let (op, with) = match name {
                "simd_neg" => (BinOp::Xor, 0x8000),
                _ => (BinOp::And, 0x7fff),
            };
            return self
                .lane_map(at, (lanes, t), &[(v, lanes)], |this, l| {
                    Some(this.bin(op, Ty::U16, l[0], Operand::Int(with)))
                })
                .map(Some);
        }
        let fold = match name {
            "simd_reduce_add_ordered" | "simd_reduce_add_unordered" => Some(Op::Add),
            "simd_reduce_mul_ordered" | "simd_reduce_mul_unordered" => Some(Op::Mul),
            _ => None,
        };
        if let (Some(op), &[v, ref seed @ ..]) = (fold, args) {
            return self.half_fold(at, op, (v, lanes), seed.first().copied());
        }
        let inputs: Vec<(u32, Lanes)> = args.iter().map(|&v| (v, lanes)).collect();
        if let Some(op) = operator(name) {
            let out = match op.is_comparison() {
                true => self.lanes(result),
                false => Some(lanes),
            };
            let out = out.ok_or_else(|| self.error(at.0, at.1, UNSUPPORTED))?;
            return self
                .lane_map(at, (out, result), &inputs, |this, l| {
                    let (a, b) = (this.half_slot(l[0]), this.half_slot(l[1]));
                    let computed =
                        this.soft_binary(ty::F16, op, Operand::Slot(a), Operand::Slot(b))?;
                    Some(match computed {
                        (Some(truth), _) => {
                            let truth = this.resize(Ty::I1, false, Ty::I64, truth);
                            this.all_ones(out.ty, truth)
                        }
                        (None, slot) => this.load(Ty::U16, slot),
                    })
                })
                .map(Some);
        }
        let Some(kernel) = MATH.iter().find(|m| m.0 == name) else {
            return Ok(None);
        };
        let stem = kernel.1.strip_suffix("f32").expect("a kernel of `f32`");
        self.lane_map(at, (lanes, t), &inputs, |this, l| {
            let halves = (l.iter().map(|&bits| Operand::Slot(this.half_slot(bits)))).collect();
            let (_, slot) = this.half_function(stem, halves, None)?;
            Some(this.load(Ty::U16, slot))
        })
        .map(Some)
    }

    /// The lanes of vector `v` folded with `op` in order, from `seed` or the
    /// first lane.
    fn half_fold(
        &mut self,
        at: (Frame, u32),
        op: Op,
        (v, lanes): (u32, Lanes),
        seed: Option<u32>,
    ) -> LResult<Option<Lowered>> {
        let base = self.vector_addr(at.0, v, at.1)?;
        let mut acc = match seed {
            Some(seed) => Some(self.soft_argument(at.0, seed, at.1)?),
            None => None,
        };
        let mut slot = NONE;
        for k in 0..lanes.count {
            let bits = self.lane(base, lanes, k);
            slot = self.half_slot(bits);
            if let Some(acc) = acc {
                let step = self.soft_binary(ty::F16, op, acc, Operand::Slot(slot));
                slot = step.ok_or_else(|| self.error(at.0, at.1, UNSUPPORTED))?.1;
            }
            acc = Some(Operand::Slot(slot));
        }
        Ok((slot != NONE).then_some((None, slot)))
    }

    /// The bits of `x`, a lane of `from`, converted to `f16`. An integer
    /// goes through `f32`, as in a scalar cast.
    fn lane_to_half(&mut self, from: Lanes, single: Lanes, x: Operand) -> Option<Operand> {
        let (_, slot) = match from.ty {
            Ty::F64 => self.soft_call("__truncdfhf2", &[x]),
            _ => {
                let x = self.lane_cast(from, single, x)?;
                self.soft_call("__truncsfhf2", &[x])
            }
        };
        let ptr = self.slot_addr(slot);
        Some(self.load_ptr(Ty::U16, ptr))
    }

    /// The `f16` of `bits` as a function's argument.
    fn half_slot(&mut self, bits: Operand) -> u32 {
        let (_, slot) = self.soft_store(ty::F16, bits);
        self.plain_slot(ty::F16, slot)
    }

    /// The bits of `f16` value `v`, which `simd_splat` or `simd_insert`
    /// puts in a lane.
    pub(super) fn half_bits(&mut self, at: (Frame, u32), v: u32) -> LResult<Operand> {
        let ptr = self.vector_addr(at.0, v, at.1)?;
        Ok(self.load_ptr(Ty::U16, ptr))
    }

    /// Whether the function whose body this is enables target feature
    /// `name` for itself.
    pub(super) fn enables(&self, name: &str) -> bool {
        let def = self.b.bodies[self.f.body].def;
        let features = match self.typed.fn_features.get(&def) {
            Some(&features) => Some(features),
            // A library's inline function is compiled here as well.
            None if self.k.imported.contains(def) => match self.k.imported.decl(def) {
                Some((_, crate::metadata::Decl::Function { features, .. })) => features,
                _ => None,
            },
            None => None,
        };
        let table = crate::isa::features::Table::of(self.platform);
        features.is_some_and(|f| table.has(f.set, name))
    }

    /// The integer that carries a small object to or from a vector
    /// register: an `f16`, or four lanes, which are half a register.
    pub(super) fn carried(repr: Repr) -> Option<Ty> {
        match repr {
            Repr::Obj { size: 2, .. } => Some(Ty::U16),
            Repr::Obj { size: 8, .. } => Some(Ty::I64),
            _ => None,
        }
    }
}
