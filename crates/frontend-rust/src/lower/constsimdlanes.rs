//! More SIMD kernels on the constant machine, past
//! [`super::constsimd`]'s lane operators, as the reference executes them
//! (`simd-arithmetic/arithmetic.rs`'s constants):
//!
//! - `simd_shuffle::<T, U, V>(x, y, idx)`: lane `k` of `V` is lane
//!   `idx[k]` of `x` followed by `y`; an index past both is the fault
//!   "invalid monomorphization of simd_shuffle: a shuffle index is out of
//!   bounds";
//! - `simd_bitmask::<T, U>`: lane `k`'s sign bit as bit `k` of `U` (an
//!   integer or a byte array), each lane zero or all ones ("source
//!   simd_bitmask lane must be zero or all ones");
//!   `simd_select_bitmask::<M, T>(mask, a, b)`: lane `k` of `a` where bit
//!   `k` of `mask` is set, else of `b`, for at most 64 lanes ("constant
//!   simd_select_bitmask supports up to 64 lanes", as rustc's evaluator);
//! - the folds `simd_reduce_and`, `_or`, `_xor`, `_min`, `_max`, `_any`,
//!   `_all` (mask lanes, each zero or all ones: "source SIMD mask
//!   reduction lane must be zero or all ones"), `_add_ordered` and
//!   `_mul_ordered` (from the seed, in lane order), `_add_unordered` and
//!   `_mul_unordered` (in lane order): integer lanes wrap, float lanes
//!   compute as the operators, a float minimum or maximum skips NaN
//!   lanes (rustc's `minnum`/`maxnum`);
//! - `simd_saturating_add` and `simd_saturating_sub` clamp each integer
//!   lane to its range (128-bit lanes too);
//! - `simd_ctlz`, `simd_cttz`, `simd_ctpop`, `simd_bswap` and
//!   `simd_bitreverse`: each lane's bit kernel at its width;
//! - `simd_funnel_shl` and `simd_funnel_shr`: each lane pair shifted by
//!   its count lane (a count at or past the width is the fault "constant
//!   shift amount is out of range");
//! - `simd_ceil`, `simd_floor`, `simd_round`, `simd_round_ties_even`,
//!   `simd_trunc`, `simd_fma`, `simd_relaxed_fma` (fused),
//!   `simd_minimum_number_nsz` and `simd_maximum_number_nsz`: each lane's
//!   scalar float kernel ([`crate::types::constintrinsic::float_kernel`]);
//! - `simd_gather` and `simd_scatter`: each lane whose mask is all ones
//!   reads (writes) through its pointer lane, which must be aligned to
//!   the element ("constant raw byte access is unaligned", as `ptr::read`
//!   and rustc's evaluator), a zero mask lane keeps the value's lane
//!   (writes nothing) and another is `simd_masked_load`'s fault;
//!   `simd_arith_offset` moves each pointer lane by its offset lane in
//!   pointee elements (wrapping); `simd_cast_ptr`,
//!   `simd_expose_provenance` and `simd_with_exposed_provenance` keep each
//!   lane's bytes.

use super::Lower;
use super::consteval::{EResult, Eval, Stop, Value, bits_of, mask, write};
use super::constsimd::{LaneView, MEMORY_MASK, Shape, moved_lanes};
use super::data::Write;
use crate::syntax::BinOp;
use crate::types::ty::{self, TyId, TyKind};

const SHUFFLE_INDEX: &str =
    "invalid monomorphization of simd_shuffle: a shuffle index is out of bounds";
const BITMASK_LANE: &str = "source simd_bitmask lane must be zero or all ones";
const REDUCTION_LANE: &str = "source SIMD mask reduction lane must be zero or all ones";
const SELECT_BITMASK_LANES: &str = "constant simd_select_bitmask supports up to 64 lanes";
const SHIFT_RANGE: &str = "constant shift amount is out of range";
const UNALIGNED: &str = "constant raw byte access is unaligned";

/// The scalar float kernels of the float lane maps: SIMD name and
/// kernel stem ([`crate::types::constintrinsic::float_kernel`]).
const FLOAT: [(&str, &str); 9] = [
    ("simd_ceil", "ceil"),
    ("simd_floor", "floor"),
    ("simd_round", "round"),
    ("simd_round_ties_even", "round_ties_even_"),
    ("simd_trunc", "trunc"),
    ("simd_fma", "fma"),
    ("simd_relaxed_fma", "fma"),
    ("simd_minimum_number_nsz", "minimum_number_nsz"),
    ("simd_maximum_number_nsz", "maximum_number_nsz"),
];

impl Lower<'_> {
    /// The value of SIMD intrinsic `name` when it is one of this module's
    /// kernels; `None` for another.
    pub(super) fn ev_simd_kernel(
        &mut self,
        e: &Eval,
        name: &str,
        (targs, result): (&[TyId], TyId),
        vals: &[Value],
    ) -> EResult<Option<Value>> {
        if let ("simd_select_bitmask", &[_, t], [m, a, b]) = (name, targs, vals) {
            let x = self.shape(t).ok_or(Stop::Unsupported)?;
            if x.count > 64 {
                return Err(Stop::Fault(SELECT_BITMASK_LANES));
            }
            let bits = bits_of(m);
            let (a, b) = (LaneView::of(a), LaneView::of(b));
            let value = moved_lanes(x, x.count, |k| match bits >> k & 1 {
                1 => a.window(x, k),
                _ => b.window(x, k),
            })?;
            return Ok(Some(value));
        }
        let Some(x) = targs.first().and_then(|&t| self.shape(t)) else {
            return Ok(None);
        };
        if let Some(value) = self.ev_simd_memory(e, name, (targs, x), vals)? {
            return Ok(Some(value));
        }
        let value = match (name, vals) {
            ("simd_shuffle", [a, b, idx]) => {
                let (index, out) = (targs.get(1), self.shape(result));
                let (Some(index), Some(out)) = (index.and_then(|&u| self.shape(u)), out) else {
                    return Err(Stop::Unsupported);
                };
                let (a, b, idx) = (LaneView::of(a), LaneView::of(b), LaneView::of(idx));
                moved_lanes(x, out.count, |k| {
                    let i = u64::try_from(idx.bits(index, k)?).unwrap_or(u64::MAX);
                    match i {
                        i if i < x.count => a.window(x, i),
                        i if i - x.count < x.count => b.window(x, i - x.count),
                        _ => Err(Stop::Fault(SHUFFLE_INDEX)),
                    }
                })?
            }
            ("simd_bitmask", [v]) => {
                let bytes = self.typed.layouts.get(result).size;
                if x.count > 128 || bytes > 16 || bytes * 8 < x.count {
                    return Err(Stop::Unsupported);
                }
                let v = LaneView::of(v);
                let mut bits = 0u128;
                for k in 0..x.count {
                    bits |= u128::from(v.mask(x, k, BITMASK_LANE)?) << k;
                }
                Value::new(write(bits, bytes as u32))
            }
            (_, [v, seed]) if name.ends_with("_ordered") => {
                self.ev_fold(name, (x, result), v, Some(seed))?
            }
            (_, [v]) if name.starts_with("simd_reduce_") => {
                self.ev_fold(name, (x, result), v, None)?
            }
            _ => match self.ev_lane_kernel(name, x, vals)? {
                Some(value) => value,
                None => return Ok(None),
            },
        };
        Ok(Some(value))
    }

    /// Reduction `name` of vector `v` (of `x`'s lanes) into `result`, from
    /// `seed` when it has one.
    fn ev_fold(
        &mut self,
        name: &str,
        (x, result): (Shape, TyId),
        v: &[Write],
        seed: Option<&Value>,
    ) -> EResult<Value> {
        let op = match name {
            "simd_reduce_and" => BinOp::BitAnd,
            "simd_reduce_or" => BinOp::BitOr,
            "simd_reduce_xor" => BinOp::BitXor,
            "simd_reduce_add_ordered" | "simd_reduce_add_unordered" => BinOp::Add,
            "simd_reduce_mul_ordered" | "simd_reduce_mul_unordered" => BinOp::Mul,
            "simd_reduce_min" => BinOp::Lt,
            "simd_reduce_max" => BinOp::Gt,
            "simd_reduce_any" | "simd_reduce_all" => {
                let v = LaneView::of(v);
                let mut set = 0;
                for k in 0..x.count {
                    set += u64::from(v.mask(x, k, REDUCTION_LANE)?);
                }
                let all = name == "simd_reduce_all";
                let truth = if all { set == x.count } else { set != 0 };
                return Ok(Value::new(write(u128::from(truth), 1)));
            }
            _ => return Err(Stop::Unsupported),
        };
        let size = x.size as u32;
        let v = LaneView::of(v);
        let (mut acc, first) = match seed {
            Some(seed) => (bits_of(seed), 0),
            None => (v.bits(x, 0)?, 1),
        };
        let float = ty::as_float(x.elem);
        let nan = |bits: u128| float.is_some_and(|f| is_nan(bits, f));
        for k in first..x.count {
            let l = v.bits(x, k)?;
            let (a, b) = (write(acc, size), write(l, size));
            acc = match op {
                // A float extremum skips NaN lanes (`minnum`/`maxnum`).
                BinOp::Lt | BinOp::Gt if nan(l) => acc,
                BinOp::Lt | BinOp::Gt if nan(acc) => l,
                BinOp::Lt | BinOp::Gt => {
                    let past = self.ev_binary(op, (x.elem, ty::BOOL), &b, &a, false)?;
                    if bits_of(&past) != 0 { l } else { acc }
                }
                _ => bits_of(&self.ev_binary(op, (x.elem, x.elem), &a, &b, false)?),
            };
        }
        let bytes = self.typed.layouts.get(result).size as u32;
        Ok(Value::new(write(acc & mask(bytes), bytes)))
    }

    /// The lane maps over vectors of `x`'s lanes: saturation, bit kernels,
    /// funnel shifts and float kernels; `None` for another intrinsic.
    fn ev_lane_kernel(&mut self, name: &str, x: Shape, vals: &[Value]) -> EResult<Option<Value>> {
        let width = 8 * x.size as u32;
        let ones = mask(x.size as u32);
        let inputs: Vec<&Value> = vals.iter().collect();
        let int = self.int_shape(x.elem);
        let value = match (name, int, vals.len()) {
            ("simd_saturating_add" | "simd_saturating_sub", Some((_, signed)), 2) => {
                let add = name == "simd_saturating_add";
                self.map_lanes((x, x), &inputs, |_, _, l| {
                    Ok(saturate(add, signed, width, l[0], l[1]))
                })?
            }
            (
                "simd_ctlz" | "simd_cttz" | "simd_ctpop" | "simd_bswap" | "simd_bitreverse",
                Some(_),
                1,
            ) => self.map_lanes((x, x), &inputs, |_, _, l| {
                let v = l[0] & ones;
                let lost = 128 - width;
                Ok(match name {
                    "simd_ctlz" => u128::from(v.leading_zeros() - lost),
                    "simd_cttz" if v == 0 => u128::from(width),
                    "simd_cttz" => u128::from(v.trailing_zeros()),
                    "simd_ctpop" => u128::from(v.count_ones()),
                    "simd_bswap" => v.swap_bytes() >> lost,
                    _ => v.reverse_bits() >> lost,
                })
            })?,
            ("simd_funnel_shl" | "simd_funnel_shr", Some(_), 3) => {
                let left = name == "simd_funnel_shl";
                self.map_lanes((x, x), &inputs, |_, _, l| {
                    let (hi, lo, c) = (l[0] & ones, l[1] & ones, (l[2] & ones) as u32);
                    match (c, left) {
                        (c, _) if c >= width => Err(Stop::Fault(SHIFT_RANGE)),
                        (0, true) => Ok(hi),
                        (0, false) => Ok(lo),
                        (c, true) => Ok((hi << c | lo >> (width - c)) & ones),
                        (c, false) => Ok((hi << (width - c) | lo >> c) & ones),
                    }
                })?
            }
            _ => {
                let (Some(&(_, stem)), Some(float)) =
                    (FLOAT.iter().find(|f| f.0 == name), ty::as_float(x.elem))
                else {
                    return Ok(None);
                };
                let wide = float == crate::literal::FloatTy::F64;
                let kernel = format!("{stem}{}", if wide { "f64" } else { "f32" });
                if !matches!(
                    float,
                    crate::literal::FloatTy::F32 | crate::literal::FloatTy::F64
                ) {
                    return Err(Stop::Unsupported);
                }
                self.map_lanes((x, x), &inputs, |_, _, l| {
                    crate::types::constintrinsic::float_kernel(&kernel, wide, l)
                        .ok_or(Stop::Unsupported)
                })?
            }
        };
        Ok(Some(value))
    }

    /// The pointer and memory kernels over vectors whose first type
    /// argument has `x`'s lanes; `None` for another intrinsic.
    fn ev_simd_memory(
        &mut self,
        e: &Eval,
        name: &str,
        (targs, x): (&[TyId], Shape),
        vals: &[Value],
    ) -> EResult<Option<Value>> {
        let value = match (name, targs, vals) {
            ("simd_gather" | "simd_scatter", &[_, u, m], [values, pointers, masks]) => {
                let (Some(p), Some(m)) = (self.shape(u), self.shape(m)) else {
                    return Err(Stop::Unsupported);
                };
                let align = u64::from(self.typed.layouts.get(x.elem).align);
                let (masks, pointers) = (LaneView::of(masks), LaneView::of(pointers));
                let values = LaneView::of(values);
                let mut out = Vec::new();
                for k in 0..x.count {
                    let set = masks.mask(m, k, MEMORY_MASK)?;
                    let ptr = pointers.window(p, k)?;
                    let own = values.window(x, k)?;
                    if set {
                        self.check_pointer_align(&ptr, align, UNALIGNED)?;
                    }
                    let lane = match (set, name) {
                        (true, "simd_gather") => self.ev_read_lane(e, &ptr, 0, x.size)?,
                        (true, _) => {
                            self.ev_write_lane(&ptr, 0, x.size, own)?;
                            continue;
                        }
                        (false, _) => Value::new(own),
                    };
                    out.extend(lane.iter().map(|w| Write {
                        offset: w.offset + k * x.size,
                        ..*w
                    }));
                }
                match name {
                    "simd_gather" => Value::new(out),
                    _ => Value::default(),
                }
            }
            ("simd_arith_offset", &[t, u], [pointers, offsets]) => {
                let (elem, _) = self.vector_shape(t).ok_or(Stop::Unsupported)?;
                let TyKind::Pointer { pointee, .. } = self.typed.types.kind(elem) else {
                    return Err(Stop::Unsupported);
                };
                let o = self.shape(u).ok_or(Stop::Unsupported)?;
                let (pointers, offsets) = (LaneView::of(pointers), LaneView::of(offsets));
                let mut out = Vec::new();
                for k in 0..x.count {
                    let ptr = pointers.window(x, k)?;
                    let count = offsets.bits(o, k)? as u64;
                    let moved = self.ev_offset(pointee, &Value::new(ptr), count)?;
                    out.extend(moved.iter().map(|w| Write {
                        offset: w.offset + k * x.size,
                        ..*w
                    }));
                }
                Value::new(out)
            }
            (
                "simd_cast_ptr" | "simd_expose_provenance" | "simd_with_exposed_provenance",
                _,
                [v],
            ) => Value::clone(v),
            _ => return Ok(None),
        };
        Ok(Some(value))
    }
}

/// The saturating sum (`add`) or difference of lanes `x` and `y` of
/// `width` bits.
/// Whether float bits `bits` of `f` are a NaN.
fn is_nan(bits: u128, f: crate::literal::FloatTy) -> bool {
    use crate::literal::FloatTy;
    let (exp, mant) = match f {
        FloatTy::F16 => (5, 10),
        FloatTy::F32 => (8, 23),
        FloatTy::F64 => (11, 52),
        FloatTy::F128 => (15, 112),
    };
    let exp_mask = ((1u128 << exp) - 1) << mant;
    bits & exp_mask == exp_mask && bits & ((1u128 << mant) - 1) != 0
}

fn saturate(add: bool, signed: bool, width: u32, x: u128, y: u128) -> u128 {
    let ones = mask(width / 8);
    if signed {
        let shift = 128 - width;
        let (a, b) = (
            ((x << shift) as i128) >> shift,
            ((y << shift) as i128) >> shift,
        );
        let (min, max) = (i128::MIN >> shift, i128::MAX >> shift);
        let r = if add {
            a.saturating_add(b)
        } else {
            a.saturating_sub(b)
        };
        return (r.clamp(min, max) as u128) & ones;
    }
    let (a, b) = (x & ones, y & ones);
    match add {
        true => a.saturating_add(b).min(ones),
        false => a.saturating_sub(b),
    }
}
