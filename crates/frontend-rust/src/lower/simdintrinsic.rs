//! Portable SIMD intrinsics at runtime (PA32): a source core's
//! `simd_*` declared intrinsics over `repr(simd)` vectors, expanded lane
//! by lane ([`super::declintrinsic`]). A vector is an object of `N` lanes
//! of its element (its one array field's, or its fields' common type);
//! lane `k` sits at `k` times the element's size.
//!
//! - `simd_and`, `simd_or`, `simd_xor`, `simd_add`, `simd_sub`,
//!   `simd_mul`: the lanes' wrapping integer operation;
//! - `simd_eq`, `simd_ne`, `simd_lt`, `simd_le`, `simd_gt`, `simd_ge::<T,
//!   M>`: each lane's comparison (signed as its element) as an all-ones or
//!   zero lane of mask `M`;
//! - `simd_bitmask::<T, U>`: each lane's sign bit as bit `k` of integer
//!   `U`;
//! - `simd_reduce_and`, `simd_reduce_or`, `simd_reduce_xor`,
//!   `simd_reduce_add_unordered`, `simd_reduce_any`, `simd_reduce_all`:
//!   the lanes folded (`any`/`all` of mask lanes as a `bool`);
//! - `simd_shuffle::<T, U, V>(x, y, idx)`: lane `k` of `V` is lane
//!   `idx[k]` of `x` followed by `y` (copied into one slot), the `u32`
//!   index read at runtime (`concat_swizzle`'s `const` block is a call in
//!   an instance; rustc's evaluation bounds it); a constant index vector
//!   with a lane past both inputs is refused as rustc's monomorphization
//!   ("invalid monomorphization of simd_shuffle: a shuffle index is out
//!   of bounds");
//! - `simd_shl`, `simd_shr` (PA35): each lane shifted by the other
//!   vector's lane (`simd_shr` arithmetic for a signed element);
//! - `simd_cast::<T, U>`: each lane converted as an `as` cast to `U`'s
//!   element;
//! - `simd_extract`, `simd_insert` (and their `_dyn` forms): lane `idx`
//!   read, or replaced in a copy, the index read at runtime; a constant
//!   index past the lanes of the non-`_dyn` forms is refused ("invalid
//!   monomorphization of a SIMD lane access: index is out of bounds").

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::literal::FloatTy;
use crate::lowir::{BinOp, ConvOp, Inst, Operand, Pred, Ty, UnOp};
use crate::names::NONE;
use crate::types::ty::{self, TyId, TyKind};

const SHUFFLE_INDEX: &str =
    "invalid monomorphization of simd_shuffle: a shuffle index is out of bounds";
const LANE_INDEX: &str = "invalid monomorphization of a SIMD lane access: index is out of bounds";

/// A vector's lanes: element LowIR type, element size, count, whether
/// the element is signed.
#[derive(Clone, Copy)]
pub(super) struct Lanes {
    pub(super) ty: Ty,
    pub(super) size: u64,
    pub(super) count: u64,
    pub(super) signed: bool,
}

impl Lower<'_> {
    /// SIMD intrinsic `name` over `targs` with argument values `args` and
    /// result type `result`; `None` for another.
    pub(super) fn simd_intrinsic_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        if !name.starts_with("simd_") {
            return Ok(None);
        }
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        if let Some(lowered) = self.simd_vector_call(name, (targs, result), args) {
            return Ok(Some(lowered));
        }
        if let Some(lowered) = self.simd_kernel_call(frame, name, (targs, result), args, node)? {
            return Ok(Some(lowered));
        }
        if let Some(lowered) = self.simd_lane_call(frame, name, (targs, result), args, node)? {
            return Ok(Some(lowered));
        }
        let Some(&t) = targs.first() else {
            return Ok(None);
        };
        let Some(lanes) = self.lanes(t) else {
            return Ok(None);
        };
        let addr = |this: &mut Self, v: u32| -> LResult<Operand> {
            let slot = this.f.val_slots[v as usize];
            if slot == NONE {
                return Err(this.error(frame, node, UNSUPPORTED));
            }
            Ok(this.slot_addr(slot))
        };
        if let ("simd_shuffle", &[_, u, v], &[x, y, idx]) = (name, targs, args) {
            let (Some(index), Some(out_lanes), Some(Repr::Obj { size, align, .. })) =
                (self.lanes(u), self.lanes(v), self.repr(v))
            else {
                return Err(unsupported(self));
            };
            if out_lanes.ty != lanes.ty || index.size != 4 || index.count < out_lanes.count {
                return Err(unsupported(self));
            }
            let Some(Repr::Obj { align: input, .. }) = self.repr(t) else {
                return Err(unsupported(self));
            };
            let known = self.known_lanes(frame, idx, index.count)?;
            if known
                .iter()
                .flatten()
                .any(|&i| i >= u128::from(2 * lanes.count))
            {
                return Err(self.error(frame, node, SHUFFLE_INDEX));
            }
            let (x, y, idx) = (addr(self, x)?, addr(self, y)?, addr(self, idx)?);
            let picks: Vec<u64> = (known.iter().flatten())
                .take(out_lanes.count as usize)
                .map(|&i| i as u64)
                .collect();
            if picks.len() as u64 == out_lanes.count && known.iter().all(Option::is_some) {
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                self.picked_lanes((x, y, out), lanes, &picks);
                return Ok(Some((None, slot)));
            }
            let both = self.obj_slot(2 * lanes.count * lanes.size, input);
            let base = self.slot_addr(both);
            for k in 0..2 * lanes.count {
                let (src, j) = if k < lanes.count {
                    (x, k)
                } else {
                    (y, k - lanes.count)
                };
                let value = self.lane(src, lanes, j);
                self.set_lane(base, lanes, k, value);
            }
            let slot = self.obj_slot(size, align);
            let out = self.slot_addr(slot);
            for k in 0..out_lanes.count {
                let i = self.lane(idx, index, k);
                let i = self.resize(index.ty, false, Ty::I64, i);
                let step = self.p.int(u128::from(lanes.size));
                let offset = self.bin(BinOp::Mul, Ty::I64, i, step);
                let dst = self.temp();
                self.emit(Inst::Index { dst, base, offset });
                let value = self.temp();
                self.emit(Inst::LoadPtr {
                    dst: value,
                    ty: lanes.ty,
                    ptr: Operand::Temp(dst),
                });
                self.set_lane(out, out_lanes, k, Operand::Temp(value));
            }
            return Ok(Some((None, slot)));
        }
        let op = match name {
            "simd_and" => Some(BinOp::And),
            "simd_or" => Some(BinOp::Or),
            "simd_xor" => Some(BinOp::Xor),
            "simd_add" => Some(BinOp::Add),
            "simd_sub" => Some(BinOp::Sub),
            "simd_mul" => Some(BinOp::Mul),
            _ => None,
        };
        // A float lane compares ordered (`ne` unordered), as the
        // operators do.
        let ordered = lanes.signed || matches!(lanes.ty, Ty::F32 | Ty::F64);
        let pred = match (name, ordered) {
            ("simd_eq", _) => Some(Pred::Eq),
            ("simd_ne", _) => Some(Pred::Ne),
            ("simd_lt", true) => Some(Pred::Lt),
            ("simd_lt", false) => Some(Pred::Ult),
            ("simd_le", true) => Some(Pred::Le),
            ("simd_le", false) => Some(Pred::Ule),
            ("simd_gt", true) => Some(Pred::Gt),
            ("simd_gt", false) => Some(Pred::Ugt),
            ("simd_ge", true) => Some(Pred::Ge),
            ("simd_ge", false) => Some(Pred::Uge),
            _ => None,
        };
        let out = match (op, pred, args) {
            (Some(op), _, &[a, b]) => {
                let (a, b) = (addr(self, a)?, addr(self, b)?);
                let Some(Repr::Obj { size, align, .. }) = self.repr(t) else {
                    return Err(unsupported(self));
                };
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                for k in 0..lanes.count {
                    let (x, y) = (self.lane(a, lanes, k), self.lane(b, lanes, k));
                    let value = self.bin(op, lanes.ty, x, y);
                    self.set_lane(out, lanes, k, value);
                }
                (None, slot)
            }
            (_, Some(pred), &[a, b]) => {
                let (a, b) = (addr(self, a)?, addr(self, b)?);
                let (Some(mask), Some(Repr::Obj { size, align, .. })) =
                    (self.lanes(result), self.repr(result))
                else {
                    return Err(unsupported(self));
                };
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                for k in 0..lanes.count.min(mask.count) {
                    let (x, y) = (self.lane(a, lanes, k), self.lane(b, lanes, k));
                    let flag = self.cmp(pred, lanes.ty, x, y);
                    let ones = self.unary_op(UnOp::Neg, Ty::I64, flag);
                    let value = self.resize(Ty::I64, true, mask.ty, ones);
                    self.set_lane(out, mask, k, value);
                }
                (None, slot)
            }
            _ => match (name, args) {
                ("simd_bitmask", &[v]) => {
                    let v = addr(self, v)?;
                    let Some(Repr::Scalar(to)) = self.repr(result) else {
                        return Err(unsupported(self));
                    };
                    if lanes.count > 64 {
                        return Err(unsupported(self));
                    }
                    let mut acc = Operand::Int(0);
                    for k in 0..lanes.count {
                        let x = self.lane(v, lanes, k);
                        let signed = signed_ty(lanes.ty);
                        let x = self.resize(lanes.ty, false, signed, x);
                        let negative = self.cmp(Pred::Lt, signed, x, Operand::Int(0));
                        let bit = match k {
                            0 => negative,
                            _ => self.bin(BinOp::Shl, Ty::I64, negative, Operand::Int(k as u32)),
                        };
                        acc = self.bin(BinOp::Or, Ty::I64, acc, bit);
                    }
                    (Some(self.resize(Ty::I64, false, to, acc)), NONE)
                }
                (
                    "simd_reduce_and"
                    | "simd_reduce_or"
                    | "simd_reduce_xor"
                    | "simd_reduce_add_unordered"
                    | "simd_reduce_any"
                    | "simd_reduce_all",
                    &[v],
                ) => {
                    let v = addr(self, v)?;
                    let Some(Repr::Scalar(to)) = self.repr(result) else {
                        return Err(unsupported(self));
                    };
                    let op = match name {
                        "simd_reduce_and" | "simd_reduce_all" => BinOp::And,
                        "simd_reduce_xor" => BinOp::Xor,
                        "simd_reduce_add_unordered" => BinOp::Add,
                        _ => BinOp::Or,
                    };
                    let mut acc = self.lane(v, lanes, 0);
                    for k in 1..lanes.count {
                        let x = self.lane(v, lanes, k);
                        acc = self.bin(op, lanes.ty, acc, x);
                    }
                    let value = match name {
                        // A mask's lanes are all ones or zero.
                        "simd_reduce_any" | "simd_reduce_all" => {
                            let set = self.cmp(Pred::Ne, lanes.ty, acc, Operand::Int(0));
                            self.resize(Ty::I64, false, to, set)
                        }
                        _ => self.resize(lanes.ty, lanes.signed, to, acc),
                    };
                    (Some(value), NONE)
                }
                _ => return Ok(None),
            },
        };
        Ok(Some(out))
    }

    /// The lane-wise shifts and casts and the lane reads and writes of
    /// vector type `targs[0]`; `None` for another intrinsic.
    fn simd_lane_call(
        &mut self,
        frame: Frame,
        name: &str,
        (targs, result): (&[TyId], TyId),
        args: &[u32],
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        let (Some(&t), Some(Repr::Obj { size, align, .. })) =
            (targs.first(), targs.first().and_then(|&t| self.repr(t)))
        else {
            return Ok(None);
        };
        // `f16` lanes move as their 16 bits (extract and insert only).
        let (lanes, half) = match self.lanes(t) {
            Some(lanes) => (lanes, false),
            None => match self.vector_shape(t) {
                Some((elem, count)) if super::wide_float_ty(elem) == Some(FloatTy::F16) => {
                    let lanes = Lanes {
                        ty: Ty::U16,
                        size: 2,
                        count,
                        signed: false,
                    };
                    (lanes, true)
                }
                _ => return Ok(None),
            },
        };
        if half && !name.starts_with("simd_extract") && !name.starts_with("simd_insert") {
            return Ok(None);
        }
        let addr = |this: &mut Self, v: u32| -> LResult<Operand> {
            let slot = this.f.val_slots[v as usize];
            if slot == NONE {
                return Err(this.error(frame, node, UNSUPPORTED));
            }
            Ok(this.slot_addr(slot))
        };
        let lowered = match (name, args) {
            ("simd_shl" | "simd_shr", &[a, b]) => {
                let op = match (name, lanes.signed) {
                    ("simd_shl", _) => BinOp::Shl,
                    (_, true) => BinOp::Shr,
                    _ => BinOp::UShr,
                };
                let (a, b) = (addr(self, a)?, addr(self, b)?);
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                for k in 0..lanes.count {
                    let (x, y) = (self.lane(a, lanes, k), self.lane(b, lanes, k));
                    let value = self.bin(op, lanes.ty, x, y);
                    self.set_lane(out, lanes, k, value);
                }
                (None, slot)
            }
            ("simd_cast", &[v]) => {
                let (Some(to), Some(Repr::Obj { size, align, .. })) =
                    (self.lanes(result), self.repr(result))
                else {
                    return Err(unsupported(self));
                };
                if to.count != lanes.count {
                    return Err(unsupported(self));
                }
                let v = addr(self, v)?;
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                let float = |ty: Ty| matches!(ty, Ty::F32 | Ty::F64);
                if to.size == lanes.size && float(to.ty) == float(lanes.ty) {
                    self.copy_obj(size, align, v, out);
                    return Ok(Some((None, slot)));
                }
                for k in 0..lanes.count {
                    let x = self.lane(v, lanes, k);
                    let value = self
                        .lane_cast(lanes, to, x)
                        .ok_or_else(|| unsupported(self))?;
                    self.set_lane(out, to, k, value);
                }
                (None, slot)
            }
            ("simd_extract" | "simd_extract_dyn", &[v, idx]) => {
                let v = addr(self, v)?;
                let idx = self.operand(frame, idx, node)?;
                self.check_lane_index(frame, (name, node), lanes, idx)?;
                let ptr = self.lane_at(v, lanes, idx);
                let dst = self.temp();
                self.emit(Inst::LoadPtr {
                    dst,
                    ty: lanes.ty,
                    ptr,
                });
                let value = Operand::Temp(dst);
                match half {
                    false => (Some(value), NONE),
                    true => {
                        let slot = self.obj_slot(2, 2);
                        self.emit(Inst::Store {
                            ty: Ty::U16,
                            value,
                            slot,
                        });
                        (None, slot)
                    }
                }
            }
            ("simd_insert" | "simd_insert_dyn", &[v, idx, value]) => {
                let v = addr(self, v)?;
                let idx = self.operand(frame, idx, node)?;
                self.check_lane_index(frame, (name, node), lanes, idx)?;
                let value = match half {
                    false => self.operand(frame, value, node)?,
                    true => {
                        let bits = addr(self, value)?;
                        let dst = self.temp();
                        self.emit(Inst::LoadPtr {
                            dst,
                            ty: Ty::U16,
                            ptr: bits,
                        });
                        Operand::Temp(dst)
                    }
                };
                let slot = self.obj_slot(size, align);
                let out = self.slot_addr(slot);
                for k in 0..lanes.count {
                    let x = self.lane(v, lanes, k);
                    self.set_lane(out, lanes, k, x);
                }
                let ptr = self.lane_at(out, lanes, idx);
                self.emit(Inst::StorePtr {
                    ty: lanes.ty,
                    value,
                    ptr,
                });
                (None, slot)
            }
            _ => return Ok(None),
        };
        Ok(Some(lowered))
    }

    /// Lane value `x` of `from` converted to `to`'s element as an `as`
    /// cast; `None` for a conversion outside the scalar casts.
    pub(super) fn lane_cast(&mut self, from: Lanes, to: Lanes, x: Operand) -> Option<Operand> {
        let float = |ty: Ty| matches!(ty, Ty::F32 | Ty::F64);
        let value = match (float(from.ty), float(to.ty)) {
            (false, false) => self.resize(from.ty, from.signed, to.ty, x),
            (true, true) if from.ty == to.ty => x,
            (true, true) => {
                let op = match to.ty {
                    Ty::F64 => ConvOp::FpExt,
                    _ => ConvOp::FpTrunc,
                };
                self.convert(op, to.ty, from.ty, x)
            }
            (false, true) => {
                let op = match from.signed {
                    true => ConvOp::SiToFp,
                    false => ConvOp::UiToFp,
                };
                self.convert(op, to.ty, from.ty, x)
            }
            // Float-to-int lanes truncate (UB out of range): unlowered.
            (true, false) => return None,
        };
        Some(value)
    }

    /// Refuses a constant lane index `idx` past `lanes` of a non-`_dyn`
    /// lane access (rustc's monomorphization bound).
    fn check_lane_index(
        &self,
        frame: Frame,
        (name, node): (&str, u32),
        lanes: Lanes,
        idx: Operand,
    ) -> LResult<()> {
        match idx {
            Operand::Int(i) if !name.ends_with("_dyn") && u64::from(i) >= lanes.count => {
                Err(self.error(frame, node, LANE_INDEX))
            }
            _ => Ok(()),
        }
    }

    /// Writes a shuffle of known indices `picks` of inputs `x` and `y` to
    /// `out`: lanes that follow each other in one input as one object, so
    /// that a vector taken whole (portable SIMD's `resize` to its own
    /// length) is one copy.
    fn picked_lanes(
        &mut self,
        (x, y, out): (Operand, Operand, Operand),
        lanes: Lanes,
        picks: &[u64],
    ) {
        let mut at = 0;
        while at < picks.len() {
            let first = picks[at];
            let (base, from, end) = match first < lanes.count {
                true => (x, first, lanes.count),
                false => (y, first - lanes.count, 2 * lanes.count),
            };
            let run = (picks[at..].iter().zip(first..end))
                .take_while(|&(&pick, next)| pick == next)
                .count();
            if run == 1 {
                let value = self.lane(base, lanes, from);
                self.set_lane(out, lanes, at as u64, value);
            } else {
                let src = self.lane_addr(base, lanes, from);
                let dst = self.lane_addr(out, lanes, at as u64);
                self.copy_obj(run as u64 * lanes.size, lanes.size as u32, src, dst);
            }
            at += run;
        }
    }

    /// The `u32` lanes of index vector value `value` known while
    /// lowering: a named or inline constant's evaluated lanes, or the
    /// literal lanes of an aggregate (through a one-field constructor
    /// call and retypings); `None` for a lane computed at runtime.
    fn known_lanes(&mut self, frame: Frame, value: u32, count: u64) -> LResult<Vec<Option<u128>>> {
        use crate::bodies::Rvalue;
        let mut at = value;
        for _ in 0..8 {
            match self.b.values[frame.values + at as usize].rvalue {
                Rvalue::Constrain(inner) => at = inner,
                Rvalue::Call { callee, args, .. }
                    if self.b.args[args as usize] == 1
                        && matches!(self.b.values[frame.values + callee as usize].rvalue,
                            Rvalue::Function(def) if self.is_ctor(def)) =>
                {
                    at = self.b.args[args as usize + 1];
                }
                Rvalue::Aggregate { args, .. } => {
                    let n = self.b.args[args as usize] as usize;
                    let lanes = &self.b.args[args as usize + 1..args as usize + 1 + n];
                    return Ok(lanes
                        .iter()
                        .map(|&lane| match self.f.vals[lane as usize] {
                            Some(Operand::Int(i)) => Some(u128::from(i)),
                            _ => None,
                        })
                        .collect());
                }
                Rvalue::Constant(def) if !self.suppressed_inline(def) => {
                    self.evaluate(def)?;
                    let value = std::rc::Rc::clone(&self.data.values[&def]);
                    let view = super::constsimd::LaneView::of(&value);
                    let shape = super::constsimd::Shape {
                        elem: ty::U32,
                        size: 4,
                        count,
                    };
                    return Ok((0..count).map(|k| view.bits(shape, k).ok()).collect());
                }
                _ => break,
            }
        }
        Ok(Vec::new())
    }

    /// The address of lane `idx` (a `u32` operand) of the vector at `base`.
    fn lane_at(&mut self, base: Operand, lanes: Lanes, idx: Operand) -> Operand {
        let i = self.resize(Ty::U32, false, Ty::I64, idx);
        let step = self.p.int(u128::from(lanes.size));
        let offset = self.bin(BinOp::Mul, Ty::I64, i, step);
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// A `repr(simd)` vector type's element type and lane count: its one
    /// array field's, or its fields' common type (also the constant
    /// machine's, [`super::constsimd`]).
    pub(super) fn vector_shape(&self, t: TyId) -> Option<(TyId, u64)> {
        let adts = &self.typed.adts;
        let adt = adts.of_ty(&self.typed.types, t)?;
        let a = &adts.adts[adt as usize];
        if !a.repr.simd || a.is_enum {
            return None;
        }
        let fields = adts.variant_fields(a.first);
        match fields {
            [f] => match self.typed.types.kind(f.ty) {
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                } => Some((elem, u64::from(len_lo) | u64::from(len_hi) << 32)),
                _ => Some((f.ty, 1)),
            },
            [f, ..] if fields.iter().all(|g| g.ty == f.ty) => Some((f.ty, fields.len() as u64)),
            _ => None,
        }
    }

    /// The lanes of vector type `t`: its one array field's elements, or
    /// its fields' common scalar type.
    pub(super) fn lanes(&self, t: TyId) -> Option<Lanes> {
        let (elem, count) = self.vector_shape(t)?;
        let Some(Repr::Scalar(ty)) = self.repr(elem) else {
            return None;
        };
        let signed = ty::as_int(elem).is_some_and(crate::literal::IntTy::is_signed);
        Some(Lanes {
            ty,
            size: self.typed.layouts.get(elem).size,
            count,
            signed,
        })
    }

    /// Lane `k` of the vector at `base`.
    pub(super) fn lane(&mut self, base: Operand, lanes: Lanes, k: u64) -> Operand {
        let ptr = self.lane_addr(base, lanes, k);
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: lanes.ty,
            ptr,
        });
        Operand::Temp(dst)
    }

    /// Stores `value` as lane `k` of the vector at `base`.
    pub(super) fn set_lane(&mut self, base: Operand, lanes: Lanes, k: u64, value: Operand) {
        let ptr = self.lane_addr(base, lanes, k);
        self.emit(Inst::StorePtr {
            ty: lanes.ty,
            value,
            ptr,
        });
    }

    pub(super) fn lane_addr(&mut self, base: Operand, lanes: Lanes, k: u64) -> Operand {
        if k == 0 {
            return base;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(k * lanes.size));
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }
}

/// The signed LowIR type of `ty`'s width (a lane's sign bit test).
fn signed_ty(ty: Ty) -> Ty {
    match ty {
        Ty::U8 => Ty::I8,
        Ty::U16 => Ty::I16,
        Ty::U32 => Ty::I32,
        other => other,
    }
}
