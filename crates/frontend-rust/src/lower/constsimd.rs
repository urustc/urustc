//! SIMD intrinsics on the constant machine (PA42): a source core's
//! `simd_*` declarations a constant calls, executed lane by lane over
//! `repr(simd)` vectors ([`Lower::vector_shape`]) as the reference
//! executes them (probes `student.tests/pa42/constsimd/`):
//!
//! - `simd_add`, `simd_sub`, `simd_mul` wrap on integer lanes; `simd_div`
//!   and `simd_rem` fault as the operators do (a zero divisor, `MIN /
//!   -1`, `MIN % -1`); `simd_shl` and `simd_shr` fault for a lane amount
//!   at or past the width, a negative one included; `simd_and`, `simd_or`
//!   and `simd_xor` combine integer lanes; float lanes compute as the
//!   operators (a computed NaN is canonical);
//! - `simd_neg` wraps (a float lane's sign flips) and `simd_fabs` clears
//!   a float lane's sign;
//! - `simd_eq`, `simd_ne`, `simd_lt`, `simd_le`, `simd_gt`, `simd_ge::<T,
//!   M>`: each comparison an all-ones or zero lane of `M`;
//! - `simd_cast::<T, U>` converts each lane as `as` does, except that a
//!   float lane that is NaN or whose truncation is outside the integer
//!   type's range is the fault "unchecked float-to-integer cast is
//!   outside the target range"; `simd_as` saturates as `as`;
//! - `simd_extract`, `simd_insert` and their `_dyn` forms: an index past
//!   the vector's lanes is the fault "invalid monomorphization of a SIMD
//!   lane access: index is out of bounds";
//! - `simd_select::<M, T>(mask, a, b)`: lane `k` of `a` for an all-ones
//!   mask lane, of `b` for a zero one; another mask lane is the fault
//!   "source simd_select mask lane must be zero or all ones";
//! - `simd_masked_load::<V, U, T, ALIGN>(mask, ptr, default)` and
//!   `simd_masked_store(mask, ptr, value)`: the pointer is first checked
//!   against `ALIGN` (`SimdAlign::Element`, the element's alignment;
//!   `Vector`, the vector's; `Unaligned`, none): "constant masked SIMD
//!   memory base is unaligned". Then each lane whose mask is all ones
//!   reads (writes) the element at its offset as `read_unaligned`
//!   (`write_unaligned`) does, a zero mask lane keeps `default`'s lane
//!   (writes nothing), and another mask lane is the fault "masked SIMD
//!   memory lane must be zero or all ones".
//!
//! - `simd_splat::<V, E>(x)`: `x`'s bytes in every lane.
//!
//! A result whose lane count differs from the operands' is the fault
//! "invalid monomorphization of a SIMD intrinsic: expected a return type
//! with the input's length". Lanes are read through a [`LaneView`]: each
//! operand's writes sorted once, so a lane costs a binary search plus its
//! own writes (a kernel is linear in its lanes, not quadratic: PA42
//! audit). A lane's bits read pointer bytes as the fault "constant numeric
//! read uses symbolic pointer bytes"; the kernels that move lanes
//! (`extract`, `insert`, `select`, `splat`, [`super::constsimdlanes`]'s
//! shuffles, bitmask selects and gathers) copy their bytes, so a pointer
//! lane keeps its relocation. [`super::constsimdlanes`] has the other
//! kernels.

use std::borrow::Cow;
use std::rc::Rc;

use super::Lower;
use super::consteval::{EResult, Eval, Stop, Value, bits_of, mask, write};
use super::data::Write;
use crate::literal::softfloat;
use crate::syntax::BinOp;
use crate::types::CastKind;
use crate::types::ty::{self, TyId, TyKind};

const LANE_INDEX: &str = "invalid monomorphization of a SIMD lane access: index is out of bounds";
const LENGTH: &str =
    "invalid monomorphization of a SIMD intrinsic: expected a return type with the input's length";
const FLOAT_RANGE: &str = "unchecked float-to-integer cast is outside the target range";
const SELECT_MASK: &str = "source simd_select mask lane must be zero or all ones";
pub(super) const MEMORY_MASK: &str = "masked SIMD memory lane must be zero or all ones";
const MEMORY_UNALIGNED: &str = "constant masked SIMD memory base is unaligned";

/// A vector type's lanes: element type, element size, count.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub(super) elem: TyId,
    pub(super) size: u64,
    pub(super) count: u64,
}

impl Lower<'_> {
    /// The value of SIMD intrinsic `name` over `targs` with argument
    /// values `args` and result type `result`; `None` for a declaration
    /// the machine does not execute.
    pub(super) fn ev_simd_intrinsic(
        &mut self,
        e: &Eval,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
    ) -> EResult<Option<Value>> {
        let vals: Vec<Value> = (args.iter())
            .map(|a| e.vals.get(a).cloned().ok_or(Stop::Unsupported))
            .collect::<EResult<_>>()?;
        if let Some(value) = self.ev_simd_kernel(e, name, (targs, result), &vals)? {
            return Ok(Some(value));
        }
        let Some(x) = targs.first().and_then(|&t| self.shape(t)) else {
            return Ok(None);
        };
        let out = self.shape(result);
        let value = match (name, vals.as_slice(), out) {
            ("simd_masked_load" | "simd_masked_store", [m, p, v], _) => {
                return self.ev_masked(e, name, targs, [m, p, v]).map(Some);
            }
            ("simd_extract" | "simd_extract_dyn", [v, i], _) => {
                let k = lane_index(x, i)?;
                Rc::new(LaneView::of(v).window(x, k)?)
            }
            ("simd_insert" | "simd_insert_dyn", [v, i, lane], _) => {
                let k = lane_index(x, i)?;
                let (v, lane) = (LaneView::of(v), LaneView::of(lane));
                moved_lanes(x, x.count, |j| match j == k {
                    true => lane.window(x, 0),
                    false => v.window(x, j),
                })?
            }
            ("simd_select", [m, a, b], Some(out)) => {
                let t = targs.get(1).and_then(|&t| self.shape(t));
                let t = t.ok_or(Stop::Unsupported)?;
                if t.count != x.count || t.count != out.count {
                    return Err(Stop::Fault(LENGTH));
                }
                let (m, a, b) = (LaneView::of(m), LaneView::of(a), LaneView::of(b));
                moved_lanes(t, t.count, |k| match m.mask(x, k, SELECT_MASK)? {
                    true => a.window(t, k),
                    false => b.window(t, k),
                })?
            }
            ("simd_splat", [lane], _) => {
                let lane = LaneView::of(lane);
                moved_lanes(x, x.count, |_| lane.window(x, 0))?
            }
            ("simd_cast" | "simd_as", [v], Some(out)) => {
                let kind = self.lane_cast_kind(x.elem, out.elem)?;
                let checked = name == "simd_cast" && kind == CastKind::FloatToInteger;
                self.map_lanes((x, out), &[v], |this, _, l| {
                    if checked && !this.float_fits(l[0], x.elem, out.elem) {
                        return Err(Stop::Fault(FLOAT_RANGE));
                    }
                    let lane = write(l[0], x.size as u32);
                    Ok(bits_of(&this.ev_cast(
                        kind,
                        (0, x.elem),
                        out.elem,
                        &lane,
                    )?))
                })?
            }
            ("simd_neg", [v], Some(out)) => self.map_lanes((x, out), &[v], |this, _, l| {
                let lane = write(l[0], x.size as u32);
                Ok(bits_of(&this.ev_unary(x.elem, true, false, &lane)?))
            })?,
            ("simd_fabs", [v], Some(out)) if ty::as_float(x.elem).is_some() => {
                let sign = 1u128 << (8 * x.size - 1);
                self.map_lanes((x, out), &[v], |_, _, l| Ok(l[0] & !sign))?
            }
            (_, [a, b], Some(out)) => {
                let Some(op) = lane_op(name) else {
                    return Ok(None);
                };
                let compare = matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt)
                    || matches!(op, BinOp::Le | BinOp::Gt | BinOp::Ge);
                let checked = matches!(op, BinOp::Div | BinOp::Rem | BinOp::Shl | BinOp::Shr);
                let to = if compare { ty::BOOL } else { x.elem };
                self.map_lanes((x, out), &[a, b], |this, _, l| {
                    let size = x.size as u32;
                    let (l, r) = (write(l[0], size), write(l[1], size));
                    let bits = bits_of(&this.ev_binary(op, (x.elem, to), &l, &r, checked)?);
                    Ok(match compare {
                        true if bits != 0 => u128::MAX,
                        true => 0,
                        false => bits,
                    })
                })?
            }
            _ => return Ok(None),
        };
        Ok(Some(value))
    }

    /// `simd_masked_load` or `simd_masked_store` over `[mask, ptr,
    /// value]` (the base's alignment, then each lane in order).
    fn ev_masked(
        &mut self,
        e: &Eval,
        name: &str,
        targs: &[TyId],
        [m, p, v]: [&Value; 3],
    ) -> EResult<Value> {
        let &[mask_ty, _, t, align] = targs else {
            return Err(Stop::Unsupported);
        };
        let (Some(x), Some(t_shape)) = (self.shape(mask_ty), self.shape(t)) else {
            return Err(Stop::Unsupported);
        };
        let need = match self.simd_align(align)? {
            0 => 1,
            1 => u64::from(self.typed.layouts.get(t_shape.elem).align),
            _ => u64::from(self.typed.layouts.get(t).align),
        };
        self.check_pointer_align(p, need, MEMORY_UNALIGNED)?;
        let size = t_shape.size;
        let (m, v) = (LaneView::of(m), LaneView::of(v));
        if name == "simd_masked_store" {
            for k in 0..x.count.min(t_shape.count) {
                if m.mask(x, k, MEMORY_MASK)? {
                    self.ev_write_lane(p, k * size, size, &v.window(t_shape, k)?)?;
                }
            }
            return Ok(Rc::default());
        }
        let mut out = Vec::new();
        for k in 0..t_shape.count {
            let lane = match k < x.count && m.mask(x, k, MEMORY_MASK)? {
                true => self.ev_read_lane(e, p, k * size, size)?,
                false => Rc::new(v.window(t_shape, k)?),
            };
            out.extend(lane.iter().map(|w| Write {
                offset: w.offset + k * size,
                ..*w
            }));
        }
        Ok(Rc::new(out))
    }

    /// The discriminant of constant `SimdAlign` argument `t`.
    fn simd_align(&self, t: TyId) -> EResult<u128> {
        let types = &self.typed.types;
        let TyKind::ConstValue { ty, value } = types.kind(t) else {
            return Err(Stop::Unsupported);
        };
        if !matches!(types.kind(ty), TyKind::Adt { .. }) {
            return Err(Stop::Unsupported);
        }
        let index = u32::try_from(types.value(value)).map_err(|_| Stop::Unsupported)?;
        let (variant, _) = types.aggregate(index);
        let discr = self.typed.adts.discrs.get(variant as usize);
        discr.copied().ok_or(Stop::Unsupported)
    }

    /// Vector type `t`'s lanes.
    pub(super) fn shape(&self, t: TyId) -> Option<Shape> {
        let (elem, count) = self.vector_shape(t)?;
        let size = self.typed.layouts.get(elem).size;
        (1..=16)
            .contains(&size)
            .then_some(Shape { elem, size, count })
    }

    /// The vector of `to` lanes whose lane `k` is `f` of lane `k` of each
    /// of `inputs` (of `from` lanes).
    pub(super) fn map_lanes(
        &mut self,
        (from, to): (Shape, Shape),
        inputs: &[&Value],
        mut f: impl FnMut(&mut Self, u64, &[u128]) -> EResult<u128>,
    ) -> EResult<Value> {
        if from.count != to.count {
            return Err(Stop::Fault(LENGTH));
        }
        let views: Vec<LaneView<'_>> = inputs.iter().map(|v| LaneView::of(v)).collect();
        let mut out = Vec::new();
        let mut lanes = Vec::with_capacity(inputs.len());
        for k in 0..from.count {
            lanes.clear();
            for v in &views {
                lanes.push(v.bits(from, k)?);
            }
            let bits = f(self, k, &lanes)? & mask(to.size as u32);
            if bits != 0 {
                out.push(Write {
                    offset: k * to.size,
                    bytes: to.size as u8,
                    bits,
                });
            }
        }
        Ok(Rc::new(out))
    }

    /// The `as` cast kind between lane types `from` and `to`.
    fn lane_cast_kind(&self, from: TyId, to: TyId) -> EResult<CastKind> {
        let float = |t: TyId| ty::as_float(t).is_some();
        let int = |t: TyId| ty::as_int(t).is_some();
        Ok(match (float(from), float(to)) {
            (true, true) => CastKind::FloatToFloat,
            (true, false) if int(to) => CastKind::FloatToInteger,
            (false, true) if int(from) => CastKind::IntegerToFloat,
            (false, false) if int(from) && int(to) => CastKind::IntegerToInteger,
            _ => return Err(Stop::Unsupported),
        })
    }

    /// Whether float bits `bits` of type `from` truncate to a value of
    /// integer type `to`.
    fn float_fits(&self, bits: u128, from: TyId, to: TyId) -> bool {
        let (Some(float), Some((bytes, signed))) = (ty::as_float(from), self.int_shape(to)) else {
            return false;
        };
        let half = 1u128 << (8 * bytes - 1);
        match softfloat::to_int(bits, float) {
            None => false,
            Some((m, true)) if signed => m <= half,
            Some((m, true)) => m == 0,
            Some((m, false)) if signed => m < half,
            Some((m, false)) => m < u128::MAX && m <= mask(bytes),
        }
    }
}

/// The lane operator of binary SIMD intrinsic `name`.
fn lane_op(name: &str) -> Option<BinOp> {
    use BinOp::*;
    Some(match name {
        "simd_add" => Add,
        "simd_sub" => Sub,
        "simd_mul" => Mul,
        "simd_div" => Div,
        "simd_rem" => Rem,
        "simd_shl" => Shl,
        "simd_shr" => Shr,
        "simd_and" => BitAnd,
        "simd_or" => BitOr,
        "simd_xor" => BitXor,
        "simd_eq" => Eq,
        "simd_ne" => Ne,
        "simd_lt" => Lt,
        "simd_le" => Le,
        "simd_gt" => Gt,
        "simd_ge" => Ge,
        _ => return None,
    })
}

/// A vector value's lanes: its writes, which are disjoint, sorted by
/// offset (borrowed when they already are).
pub(super) struct LaneView<'v>(Cow<'v, [Write]>);

impl<'v> LaneView<'v> {
    pub(super) fn of(v: &'v [Write]) -> LaneView<'v> {
        if v.windows(2).all(|pair| pair[0].offset < pair[1].offset) {
            return LaneView(Cow::Borrowed(v));
        }
        let mut sorted = v.to_vec();
        sorted.sort_unstable_by_key(|w| w.offset);
        LaneView(Cow::Owned(sorted))
    }

    /// The bytes of lane `k` of `shape`'s lanes, relative to the lane (a
    /// pointer lane's relocation kept).
    pub(super) fn window(&self, shape: Shape, k: u64) -> EResult<Vec<Write>> {
        let read = super::image::window(&self.0, true, k * shape.size, shape.size);
        read.ok_or(Stop::Unsupported)
    }

    /// The bits of lane `k` of `shape`'s lanes; pointer bytes are the
    /// fault.
    pub(super) fn bits(&self, shape: Shape, k: u64) -> EResult<u128> {
        let read = super::image::window(&self.0, true, k * shape.size, shape.size);
        let pointer = Stop::Fault(super::consteval::POINTER_BYTES);
        let read = read.ok_or(pointer)?;
        if read.iter().any(|w| w.pointer_bytes().is_some()) {
            return Err(Stop::Fault(super::consteval::POINTER_BYTES));
        }
        Ok(bits_of(&read))
    }

    /// Whether mask lane `k` is all ones (`false` for zero); another lane
    /// is the fault `message`.
    pub(super) fn mask(&self, shape: Shape, k: u64, message: &'static str) -> EResult<bool> {
        match self.bits(shape, k)? {
            0 => Ok(false),
            bits if bits == mask(shape.size as u32) => Ok(true),
            _ => Err(Stop::Fault(message)),
        }
    }
}

/// The vector of `count` lanes of `shape`'s size whose lane `k` holds the
/// bytes `pick(k)` gives (a lane's window).
pub(super) fn moved_lanes(
    shape: Shape,
    count: u64,
    mut pick: impl FnMut(u64) -> EResult<Vec<Write>>,
) -> EResult<Value> {
    let mut out = Vec::new();
    for k in 0..count {
        out.extend(pick(k)?.into_iter().map(|w| Write {
            offset: w.offset + k * shape.size,
            ..w
        }));
    }
    Ok(Rc::new(out))
}

/// The lane index value `i` of a vector of `shape`'s lanes, or the
/// fault for one past them.
fn lane_index(shape: Shape, i: &[Write]) -> EResult<u64> {
    let k = bits_of(i);
    match u64::try_from(k) {
        Ok(k) if k < shape.count => Ok(k),
        _ => Err(Stop::Fault(LANE_INDEX)),
    }
}
