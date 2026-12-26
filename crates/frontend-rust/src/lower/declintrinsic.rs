//! Declared intrinsics at runtime: a call of a source core's bodiless
//! `#[rustc_intrinsic]` function is expanded in place by kernel name over
//! the call's selected type arguments, as the reference does
//! (`declared-intrinsic-transport`). The call names no procedure and
//! numbers no instance ([`declared_intrinsic`] in mono).
//!
//! - `ctpop::<T>`: the SWAR population count over `T`'s unsigned width
//!   (a signed operand is first copied to its unsigned type), rounds of
//!   shift, mask and add, then extended or truncated to `u32`;
//! - `transmute_unchecked::<Src, Dst>` and `transmute`: an object slot
//!   of the common size at the larger alignment, written with the
//!   operand and read as the result;
//! - `black_box::<T>`: the operand in a fresh slot whose address the
//!   module's black-box assembly reads and writes (nothing for a
//!   zero-sized one);
//! - `unchecked_add`, `unchecked_sub`, `unchecked_mul`: the wrapping
//!   instruction;
//! - `sub_with_overflow::<T>`: the difference and its overflow (`cmp ult`,
//!   or the sign of `(x ^ d) & (x ^ y)` for a signed type) stored into the
//!   pair;
//! - `forget::<T>`: the operand's evaluation only;
//! - `ptr_metadata::<P, M>`: a wide pointer's second word, a thin
//!   pointer's `()`;
//! - `vtable_size` and `vtable_align`: the object table's words;
//! - `float_to_int_unchecked::<Float, Int>`: the bare conversion;
//! - `offset::<Ptr, Delta>`: the pointer `delta` times its pointee's
//!   size bytes on;
//! - `read_via_copy::<T>`: the pointee loaded or copied;
//! - `aggregate_raw_ptr::<P, D, M>`: a thin pointer's data, or a wide
//!   pointer's object of its data pointer and metadata word;
//! - `type_id::<T>`: `TypeId`'s words of `T`'s identity hash
//!   ([`super::typename`]);
//! - `discriminant_value::<T>` (derived comparisons of enums): the tag
//!   behind the pointer as the discriminant type
//!   ([`super::intintrinsic`]);
//! - `const_eval_select`: its runtime function's call
//!   ([`super::evalselect`]);
//! - `offset_of::<T>(variant, field)` (`builtin # offset_of`'s steps):
//!   the field's offset in `T`'s layout, its arguments constants;
//! - the atomic and volatile intrinsics: [`super::atomicintrinsic`]'s
//!   expansions;
//! - `va_arg::<T>`: the C argument list's next argument, a scalar of a
//!   `VaArgSafe` type;
//! - `abort` and `unreachable`: unreachable;
//! - the integer division, shift, rotation, count and three-way
//!   comparison intrinsics, the pointer distances and
//!   `assert_inhabited`: their in-place expansions
//!   ([`super::intintrinsic`]).
//!
//! Any other declared intrinsic, or an operand outside these shapes, is
//! outside the profile.

use super::aggr::Repr;
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::lowered::{Assembly, BinOp, ConvOp, Inst, Operand, Pred, Ty, UnOp};
use crate::names::{Crate, NONE};
use crate::types::ty::{TyId, TyKind};

/// A `transmute` of a value to a type of another size (rustc E0512).
const TRANSMUTE_SIZES: &str =
    "cannot transmute between types of different sizes, or dependently-sized types";

/// Whether function `def` is the declared intrinsic `caller_location`.
pub fn caller_location(k: &Crate, def: u32) -> bool {
    k.name(k.defs[def as usize].name) == "caller_location" && declared_intrinsic(k, def)
}

/// Whether function `def` is a source core's bodiless declared intrinsic:
/// an imported one by its record's flag, a local one by its item (a
/// bodiless module function of a `no_core` crate, which the parser admits
/// only as an intrinsic).
pub fn declared_intrinsic(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    if d.kind != crate::names::DefKind::Function {
        return false;
    }
    if k.imported.contains(def) {
        return k.imported.intrinsic(def);
    }
    if !k.no_core || d.file == NONE || k.foreign.contains_key(&def) || !super::module_level(k, def)
    {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    match ast.node(crate::syntax::NodeId::from_index(d.node)).kind {
        crate::syntax::Kind::Item(id) => {
            matches!(ast.item(id).kind, crate::syntax::ItemKind::Function(sig) if sig.body.is_none())
        }
        _ => false,
    }
}

/// Whether function `def` is a source core's declared intrinsic, bodiless
/// ([`declared_intrinsic`]) or written with a fallback body: the
/// typer's [`crate::types::traits::Traits::fallback_intrinsics`] for the
/// crate's own, an imported one's record flag. rustc selects such a
/// declaration by its intrinsic role (`tcx.is_intrinsic`), whatever its
/// body.
pub fn intrinsic_decl(k: &Crate, typed: &crate::types::Typed, def: u32) -> bool {
    if declared_intrinsic(k, def) {
        return true;
    }
    if k.imported.contains(def) {
        return matches!(
            k.imported.decl(def),
            Some((
                _,
                crate::metadata::Decl::Function {
                    fallback_intrinsic: true,
                    ..
                }
            ))
        );
    }
    typed.traits.fallback_intrinsics.contains_key(&def)
}

/// Whether `def` is the intrinsic `ptr_guaranteed_cmp`, whose fallback body
/// compares addresses: the constant machine knows some of them only
/// ([`super::constptr`]).
pub(super) fn is_guaranteed_cmp(k: &Crate, typed: &crate::types::Typed, def: u32) -> bool {
    k.name(k.defs[def as usize].name) == "ptr_guaranteed_cmp" && intrinsic_decl(k, typed, def)
}

/// Whether `def` is the intrinsic `overflow_checks`, whose fallback body
/// answers for a core built without checks: its arithmetic checks
/// overflow here as any does.
pub(super) fn is_overflow_checks(k: &Crate, typed: &crate::types::Typed, def: u32) -> bool {
    k.name(k.defs[def as usize].name) == "overflow_checks" && intrinsic_decl(k, typed, def)
}

impl Lower<'_> {
    /// A call of a declared intrinsic, expanded in place: its result
    /// operand or slot, or `None` for any other callee.
    pub(super) fn declared_intrinsic_call(
        &mut self,
        frame: Frame,
        (value, callee, result): (u32, TyId, TyId),
        args: u32,
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(callee) else {
            return Ok(None);
        };
        // The slice length language item reads the metadata of its already
        // evaluated receiver. Keep the ordinary body for indirect calls.
        if self.slice_len == Some(def)
            && self.whole_graph()
            && result == crate::types::ty::USIZE
            && self.b.args[args as usize] == 1
        {
            let arg = self.b.args[args as usize + 1];
            let types = &self.typed.types;
            if let TyKind::Reference { referent, .. } = types.kind(self.val(frame, arg).0)
                && matches!(types.kind(referent), TyKind::Slice(_))
            {
                let length = if let Some(pair) = self.in_register(arg) {
                    self.pair_length(pair)
                } else {
                    let address = self.object_address(frame, arg, node)?;
                    let at = self.offset_ptr(address, self.word_size());
                    self.load_ptr(self.word, at)
                };
                return Ok(Some((Some(length), NONE)));
            }
        }
        // Two are selected by their role, bodied or not.
        if !declared_intrinsic(self.k, def)
            && !super::evalselect::is_eval_select(self.k, self.typed, def)
            && !is_overflow_checks(self.k, self.typed, def)
        {
            return Ok(None);
        }
        let k = self.k;
        let name = k.name(k.defs[def as usize].name);
        let targs = self.typed.types.list(targs).to_vec();
        let count = self.b.args[args as usize] as usize;
        let arg = |at: usize| self.b.args[args as usize + 1 + at];
        let unsupported = |this: &Self| this.error(frame, node, UNSUPPORTED);
        // The integer intrinsics ([`super::intintrinsic`]).
        let values: Vec<u32> = (0..count).map(arg).collect();
        if let Some(value) = self.int_intrinsic_call(frame, name, &targs, &values, node)? {
            // A one-byte object result (`three_way_compare`'s `Ordering`)
            // is stored to its slot.
            if let (Some(v), Some(Repr::Obj { size: 1, align, .. })) = (value, self.repr(result)) {
                let slot = self.obj_slot(1, align);
                self.emit(Inst::Store {
                    ty: Ty::I8,
                    value: v,
                    slot,
                });
                return Ok(Some((None, slot)));
            }
            return Ok(Some((value, NONE)));
        }
        // The float math intrinsics ([`super::floatintrinsic`]).
        if let Some(lowered) = self.float_intrinsic_call(frame, (name, &targs), &values, node)? {
            return Ok(Some(lowered));
        }
        // The memory, bit and float intrinsics
        // ([`super::memintrinsic`]).
        if let Some(lowered) =
            self.mem_intrinsic_call(frame, name, (&targs, result), &values, node)?
        {
            return Ok(Some(lowered));
        }
        if let Some(lowered) =
            self.simd_intrinsic_call(frame, name, (&targs, result), &values, node)?
        {
            return Ok(Some(lowered));
        }
        // The atomic and volatile intrinsics
        // ([`super::atomicintrinsic`]).
        if let Some(lowered) =
            self.atomic_intrinsic_call(frame, name, (&targs, result), &values, node)?
        {
            return Ok(Some(lowered));
        }
        let lowered = match (name, targs.as_slice(), count) {
            ("ctpop" | "ctlz" | "cttz", &[t], 1) => {
                let x = self.operand(frame, arg(0), node)?;
                let value = self
                    .bit_count(name, t, x)
                    .ok_or_else(|| unsupported(self))?;
                (Some(value), NONE)
            }
            // `transmute`'s sizes are equal (the typer checked them).
            ("transmute_unchecked" | "transmute", &[src, dst], 1) => {
                self.transmute(frame, (src, dst), arg(0), node)?
            }
            ("black_box", &[t], 1) => self.black_box(frame, t, arg(0), node)?,
            ("catch_unwind", &[_], 3) => {
                self.catch_unwind(frame, [arg(0), arg(1), arg(2)], result, node)?
            }
            (
                "unchecked_add" | "unchecked_sub" | "unchecked_mul" | "wrapping_add"
                | "wrapping_sub" | "wrapping_mul",
                &[t],
                2,
            ) => {
                let (Some(Repr::Scalar(ty)), Some(int)) =
                    (self.repr(t), crate::types::ty::as_int(t))
                else {
                    return Err(unsupported(self));
                };
                let (a, b) = (
                    self.operand(frame, arg(0), node)?,
                    self.operand(frame, arg(1), node)?,
                );
                let mut op = arith_op(name);
                if name.starts_with("unchecked") && self.rich_lowering() {
                    op = fits(op, ty, int.is_signed());
                }
                (Some(self.bin(op, ty, a, b)), NONE)
            }
            ("add_with_overflow" | "sub_with_overflow" | "mul_with_overflow", &[t], 2) => {
                self.with_overflow(frame, arith_op(name), (t, result), (arg(0), arg(1)), node)?
            }
            ("size_of" | "align_of", &[t], 0) => {
                let layout = self.typed.layouts.get(t);
                if !layout.is_sized() {
                    return Err(unsupported(self));
                }
                let value = if name == "size_of" {
                    layout.size
                } else {
                    u64::from(layout.align)
                };
                (Some(self.p.int(u128::from(value))), NONE)
            }
            ("ptr_metadata", &[pointee, metadata], 1) => {
                self.ptr_metadata(frame, (pointee, metadata), arg(0), node)?
            }
            // An object table's second and third words.
            ("vtable_size" | "vtable_align", &[], 1) => {
                let table = self.operand(frame, arg(0), node)?;
                let at = if name == "vtable_size" { 1 } else { 2 };
                let ptr = self.offset_ptr(table, at * self.word_size());
                (Some(self.load_ptr(self.word, ptr)), NONE)
            }
            // The cast without its bounds: a value outside them, or a
            // NaN, is undefined.
            ("float_to_int_unchecked", &[from, to], 1) => {
                let Repr::Scalar(scalar) = self.repr_at(frame, to, node)? else {
                    return Err(unsupported(self));
                };
                let signed = crate::types::ty::as_int(to).is_some_and(|int| int.is_signed());
                let value = match self.repr_at(frame, from, node)? {
                    Repr::Scalar(from) => {
                        super::arith::Real::Native(from, self.operand(frame, arg(0), node)?)
                    }
                    _ => self.soft_real(frame, (from, arg(0)), node)?,
                };
                (Some(self.real_to_int(value, signed, scalar)), NONE)
            }
            ("discriminant_value", &[t], 1) => (
                self.discriminant_value(frame, t, arg(0), result, node)?,
                NONE,
            ),
            ("offset", &[ptr, _], 2) => match self.typed.types.kind(ptr) {
                TyKind::Pointer { pointee, .. } => {
                    self.offset(frame, pointee, (arg(0), arg(1)), true, node)?
                }
                _ => return Err(unsupported(self)),
            },
            // A wrapping offset's address is the same sum (core's
            // `wrapping_offset` in slice iteration).
            ("arith_offset", &[t], 2) => self.offset(frame, t, (arg(0), arg(1)), false, node)?,
            ("read_via_copy", &[t], 1) => self.read_via_copy(frame, t, arg(0), node)?,
            ("aggregate_raw_ptr", &[p, _, metadata], 2) => {
                self.aggregate_raw_ptr(frame, (p, metadata), (arg(0), arg(1)), node)?
            }
            ("type_id", &[t], 0) => self
                .type_id(frame.values as u32 + value, t, result)
                .ok_or_else(|| unsupported(self))?,
            // The runtime function's call ([`super::evalselect`]).
            ("const_eval_select", &[tuple, _, runtime, _], 3) => {
                self.const_eval_select(frame, (arg(0), tuple), (arg(2), runtime), result, node)?
            }
            // Its arguments are the expansion's constants.
            ("offset_of", &[t], 2) => {
                let constant =
                    |at: usize| match self.b.values[frame.values + arg(at) as usize].rvalue {
                        crate::bodies::Rvalue::Scalar(s) => match self.b.scalars[s as usize] {
                            crate::types::Scalar::Integer(bits) => Some(bits.get()),
                            _ => None,
                        },
                        _ => None,
                    };
                let (Some(variant), Some(field)) = (constant(0), constant(1)) else {
                    return Err(unsupported(self));
                };
                let offset = self
                    .field_offset(t, variant, field)
                    .map_err(|_| unsupported(self))?;
                (Some(self.p.int(u128::from(offset))), NONE)
            }
            ("forget", &[_], 1) => (None, NONE),
            ("type_name", &[t], 0) => self.type_name_value(frame, t, result)?,
            // The caller's location: the body's own, or its site's.
            ("caller_location", &[], 0) => (Some(self.location_operand(frame, node)?), NONE),
            ("overflow_checks", &[], 0) => (Some(Operand::Int(u32::from(!self.unchecked))), NONE),
            ("va_arg", &[t], 1) => {
                let Repr::Scalar(ty @ (Ty::I32 | Ty::U32 | Ty::I64 | Ty::F64 | Ty::Ptr)) =
                    self.repr_at(frame, t, node)?
                else {
                    return Err(unsupported(self));
                };
                let list = self.operand(frame, arg(0), node)?;
                let dst = self.temp();
                self.emit(Inst::VaArg { dst, ty, list });
                (Some(Operand::Temp(dst)), NONE)
            }
            // The diverging call's block ends unreachable.
            ("abort" | "unreachable", &[], 0) => (None, NONE),
            _ => return Err(unsupported(self)),
        };
        Ok(Some(lowered))
    }

    /// The zero bits above (`leading`) or below the set bits of `x`, an
    /// unsigned operand of type `ty` and `width` bits up to 64, as `u32`:
    /// the machine's bit scan (`unary clz`, `unary ctz`), which leaves a
    /// zero operand's count unspecified. A narrow operand is scanned
    /// widened with a marker bit past its own, which a zero operand's
    /// scan stops at; a 64-bit one with its low bit set when it is zero,
    /// the bits that hid then counted. An operand the caller promises
    /// `nonzero` is scanned as it is.
    fn bit_scan(
        &mut self,
        (leading, nonzero): (bool, bool),
        (ty, width): (Ty, u32),
        x: Operand,
    ) -> Operand {
        if width == 64 && nonzero {
            let op = if leading { UnOp::Clz } else { UnOp::Ctz };
            let count = self.unary_op(op, Ty::I64, x);
            return self.convert(ConvOp::Trunc, Ty::U32, Ty::I64, count);
        }
        if width == 64 {
            let zero = self.cmp(Pred::Eq, Ty::I64, x, Operand::Int(0));
            let marked = self.bin(BinOp::Or, Ty::I64, x, zero);
            let (op, hidden) = match leading {
                true => (UnOp::Clz, zero),
                false => (
                    UnOp::Ctz,
                    self.bin(BinOp::Shl, Ty::I64, zero, Operand::Int(6)),
                ),
            };
            let count = self.unary_op(op, Ty::I64, marked);
            let count = self.bin(BinOp::Add, Ty::I64, count, hidden);
            return self.convert(ConvOp::Trunc, Ty::U32, Ty::I64, count);
        }
        let (wide, bits) = if width < 32 {
            (Ty::U32, 32)
        } else {
            (Ty::I64, 64)
        };
        let x = self.resize(ty, false, wide, x);
        let count = match leading {
            _ if nonzero => {
                let op = if leading { UnOp::Clz } else { UnOp::Ctz };
                let count = self.unary_op(op, wide, x);
                match leading {
                    true => self.bin(BinOp::Sub, wide, count, Operand::Int(bits - width)),
                    false => count,
                }
            }
            true => {
                let shifted = self.bin(BinOp::Shl, wide, x, Operand::Int(1));
                let marked = self.bin(BinOp::Or, wide, shifted, Operand::Int(1));
                let count = self.unary_op(UnOp::Clz, wide, marked);
                self.bin(BinOp::Sub, wide, count, Operand::Int(bits - 1 - width))
            }
            false => {
                let marker = self.p.int(1u128 << width);
                let marked = self.bin(BinOp::Or, wide, x, marker);
                self.unary_op(UnOp::Ctz, wide, marked)
            }
        };
        match wide {
            Ty::U32 => count,
            _ => self.convert(ConvOp::Trunc, Ty::U32, Ty::I64, count),
        }
    }

    /// Bit count `name` (`ctpop`, `ctlz`, `cttz`, or a zero count's
    /// `_nonzero` form) of integer operand `x` of type `t` as `u32`: a
    /// leading- or trailing-zero count is the machine's bit scan
    /// ([`Lower::bit_scan`]), of 128 bits that of one half
    /// ([`Lower::halves`]), and a population count [`Lower::population`].
    pub(super) fn bit_count(&mut self, name: &str, t: TyId, x: Operand) -> Option<Operand> {
        let int = crate::types::ty::as_int(t)?;
        let Some(Repr::Scalar(ty)) = self.repr(t) else {
            return None;
        };
        // Its unsigned type: a signed narrow operand is copied first.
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
        let width = int.bits(self.platform);
        let nonzero = name.ends_with("_nonzero");
        let name = name.trim_end_matches("_nonzero");
        if name != "ctpop" && width <= 64 {
            return Some(self.bit_scan((name == "ctlz", nonzero), (unsigned, width), x));
        }
        if name == "ctpop" {
            return Some(self.population((unsigned, width), x));
        }
        // The half the scan ends in, the other half's bits passed when the
        // first it meets is zero.
        let halves = self.halves(x);
        let (first, second) = match name {
            "ctlz" => (halves[1], halves[0]),
            _ => (halves[0], halves[1]),
        };
        let empty = self.cmp(Pred::Eq, Ty::I64, first, Operand::Int(0));
        let mask = self.unary_op(UnOp::Neg, Ty::I64, empty);
        let rest = self.bin(BinOp::And, Ty::I64, second, mask);
        let half = self.bin(BinOp::Or, Ty::I64, first, rest);
        let count = self.bit_scan((name == "ctlz", nonzero), (Ty::I64, 64), half);
        let passed = self.bin(BinOp::Shl, Ty::I64, empty, Operand::Int(6));
        let passed = self.convert(ConvOp::Trunc, Ty::U32, Ty::I64, passed);
        Some(self.bin(BinOp::Add, Ty::U32, count, passed))
    }

    /// The low and high 64 bits of 128-bit operand `x`.
    pub(super) fn halves(&mut self, x: Operand) -> [Operand; 2] {
        let low = self.convert(ConvOp::Trunc, Ty::I64, Ty::I128, x);
        [low, self.high_word(x)]
    }

    /// The length in a slice reference `pair` that one integer holds.
    fn pair_length(&mut self, pair: Operand) -> Operand {
        if self.word == Ty::I64 {
            return self.high_word(pair);
        }
        let high = self.bin(BinOp::UShr, Ty::I64, pair, Operand::Int(32));
        self.convert(ConvOp::Trunc, self.word, Ty::I64, high)
    }

    fn high_word(&mut self, x: Operand) -> Operand {
        let high = self.bin(BinOp::UShr, Ty::I128, x, Operand::Int(64));
        self.convert(ConvOp::Trunc, Ty::I64, Ty::I128, high)
    }

    /// The set bits of `x`, an unsigned operand of type `ty` and `width`
    /// bits, as `u32`: the bit pairs', nibbles' and bytes' sums, then the
    /// bytes' own as the top byte of their product with `0x0101..`. Two
    /// halves' bytes are summed together (at most 16 each).
    fn population(&mut self, (ty, width): (Ty, u32), x: Operand) -> Operand {
        if width == 128 {
            let [low, high] = self.halves(x).map(|half| self.byte_counts(Ty::I64, half));
            let bytes = self.bin(BinOp::Add, Ty::I64, low, high);
            return self.byte_sum(Ty::I64, bytes);
        }
        let wide = if width <= 32 { Ty::U32 } else { Ty::I64 };
        let x = self.resize(ty, false, wide, x);
        let bytes = self.byte_counts(wide, x);
        match width {
            8 => bytes,
            _ => self.byte_sum(wide, bytes),
        }
    }

    /// Each byte of `x`, a `u32` or `i64` (`ty`), its set bits' count.
    fn byte_counts(&mut self, ty: Ty, x: Operand) -> Operand {
        let ones = u128::from(u64::MAX >> (64 - ty.bits(self.platform)));
        let [pairs, nibbles, bytes] = [3, 5, 17].map(|parts| self.p.int(ones / parts));
        // Each pair holds `2a + b` and takes `a`.
        let high = self.bin(BinOp::UShr, ty, x, Operand::Int(1));
        let high = self.bin(BinOp::And, ty, high, pairs);
        let x = self.bin(BinOp::Sub, ty, x, high);
        let high = self.bin(BinOp::UShr, ty, x, Operand::Int(2));
        let high = self.bin(BinOp::And, ty, high, nibbles);
        let low = self.bin(BinOp::And, ty, x, nibbles);
        let x = self.bin(BinOp::Add, ty, low, high);
        let high = self.bin(BinOp::UShr, ty, x, Operand::Int(4));
        let x = self.bin(BinOp::Add, ty, x, high);
        self.bin(BinOp::And, ty, x, bytes)
    }

    /// The sum, below 256, of the bytes of `x`, a `u32` or `i64` (`ty`),
    /// as `u32`.
    fn byte_sum(&mut self, ty: Ty, x: Operand) -> Operand {
        let ones = u128::from(u64::MAX >> (64 - ty.bits(self.platform))) / 255;
        let ones = self.p.int(ones);
        let product = self.bin(BinOp::Mul, ty, x, ones);
        let sum = self.bin(
            BinOp::UShr,
            ty,
            product,
            Operand::Int(ty.bits(self.platform) - 8),
        );
        self.resize(ty, false, Ty::U32, sum)
    }

    /// The argument that callee type `callee`, an intrinsic's, copies
    /// from wherever its value is, past the last for none; nothing for a
    /// procedure ([`super::direct`]).
    pub(super) fn copied_argument(&self, callee: TyId) -> Option<usize> {
        let TyKind::FnItem { def, .. } = self.typed.types.kind(callee) else {
            return None;
        };
        // Read a slice's length directly from its place when the argument
        // planner can prove nothing has written it since evaluation.
        if self.slice_len == Some(def) && self.whole_graph() {
            return Some(0);
        }
        if !declared_intrinsic(self.k, def)
            && !super::evalselect::is_eval_select(self.k, self.typed, def)
            && !is_overflow_checks(self.k, self.typed, def)
        {
            return None;
        }
        Some(match self.k.name(self.k.defs[def as usize].name) {
            "transmute" | "transmute_unchecked" => 0,
            "write_via_move" | "write_box_via_move" => 1,
            _ => usize::MAX,
        })
    }

    /// `transmute_unchecked::<Src, Dst>(arg)`: through an object slot of
    /// their common size, or the scalar both are in a whole graph.
    fn transmute(
        &mut self,
        frame: Frame,
        (src, dst): (TyId, TyId),
        arg: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let (from, to) = (self.repr(src), self.repr(dst));
        let (a, b) = (self.typed.layouts.get(src), self.typed.layouts.get(dst));
        if from.is_none() || to.is_none() {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        if a.size != b.size {
            return Err(self.error(frame, node, TRANSMUTE_SIZES));
        }
        if a.size == 0 {
            return Ok((None, NONE));
        }
        if let Some(value) = self.same_scalar(frame, (src, dst), arg, node)? {
            return Ok((Some(value), NONE));
        }
        let (size, align) = (b.size, a.align.max(b.align));
        let slot = match align == b.align && matches!(to, Some(Repr::Obj { .. })) {
            true => self.call_slot(size, align),
            false => self.obj_slot(size, align),
        };
        match from {
            Some(Repr::Scalar(ty)) => {
                let value = self.operand(frame, arg, node)?;
                self.emit(Inst::Store { ty, value, slot });
            }
            _ => {
                let from = self.object_address(frame, arg, node)?;
                let to = self.slot_addr(slot);
                self.copy_obj(a.size, a.align, from, to);
            }
        }
        Ok(match to {
            Some(Repr::Scalar(ty)) => (Some(self.load(ty, slot)), NONE),
            _ => (None, slot),
        })
    }

    /// `catch_unwind(try_fn, data, catch_fn)` under the abort strategy
    /// (std's `panicking::catch_unwind`): `try_fn(data)` through its
    /// `fn(*mut u8)` pointer, and a panic is never caught, so the
    /// result is `false`. Every operand is evaluated first (the catch
    /// function is reified too), as the reference's.
    fn catch_unwind(
        &mut self,
        frame: Frame,
        [f, data, catch]: [u32; 3],
        result: TyId,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let f = self.operand(frame, f, node)?;
        let data = self.operand(frame, data, node)?;
        let catch = self.operand(frame, catch, node)?;
        if self.unwind {
            return self.catch_unwind_handler([f, data, catch], result, frame, node);
        }
        self.p.args.push(data);
        let sig = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        let call = self.call_site(f, 1, sig, false);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        match self.repr(result) {
            Some(Repr::Scalar(_)) => Ok((Some(Operand::Int(0)), NONE)),
            _ => Err(self.error(frame, node, UNSUPPORTED)),
        }
    }

    /// `catch_unwind` under `--panic=unwind` (macro hosts, rustc's
    /// `codegen_gnu_try`): `try_fn(data)` inside a catch-all handler; on
    /// a panic the handler passes the exception to `catch_fn(data, ex)`
    /// and the result is 1, else 0. The operands live in slots, as a
    /// handler block reads no value of the protected block.
    fn catch_unwind_handler(
        &mut self,
        [f, data, catch]: [Operand; 3],
        result: TyId,
        frame: Frame,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let Some(Repr::Scalar(ty)) = self.repr(result) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let data_slot = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, data, data_slot);
        let catch_slot = self.slot(Ty::Ptr);
        self.store(Ty::Ptr, catch, catch_slot);
        let caught = self.slot(ty);
        let (handler, join) = (self.label(), self.label());
        self.emit(Inst::EhTry { handler });
        self.p.args.push(data);
        let sig = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        let call = self.call_site(f, 1, sig, false);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.emit(Inst::EhEnd);
        self.store(ty, Operand::Int(0), caught);
        self.terminate(crate::lowered::Term::Jump(join));
        self.start(handler);
        self.emit(Inst::EhCatchAll { selector: 1 });
        let exception = self.temp();
        self.emit(Inst::Exception {
            dst: exception,
            ty: Ty::Ptr,
        });
        let data = self.load(Ty::Ptr, data_slot);
        let catch = self.load(Ty::Ptr, catch_slot);
        self.p.args.push(data);
        self.p.args.push(Operand::Temp(exception));
        let sig = self.p.types.len() as u32;
        self.p.types.extend([Ty::Ptr, Ty::Ptr]);
        let call = self.call_site(catch, 2, sig, false);
        self.emit(Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call,
        });
        self.store(ty, Operand::Int(1), caught);
        self.terminate(crate::lowered::Term::Jump(join));
        self.start(join);
        Ok((Some(self.load(ty, caught)), NONE))
    }

    /// `ptr_metadata::<P, M>(ptr)`: a wide pointer's second word, its
    /// length or table, read from the operand's slot as an `M`; a thin
    /// pointer's `()` (its operand evaluated).
    fn ptr_metadata(
        &mut self,
        frame: Frame,
        (pointee, metadata): (TyId, TyId),
        arg: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let repr = self.repr_at(frame, metadata, node)?;
        if matches!(repr, Repr::Zero) {
            self.operand(frame, arg, node)?;
            return Ok((None, NONE));
        }
        let source = self.f.val_slots[arg as usize];
        let base = self.slot_addr(source);
        let at = self.offset_ptr(base, self.word_size());
        let ty = self.meta_ty(pointee);
        let word = self.load_ptr(ty, at);
        // An object's is a structure over its table's address.
        let Repr::Obj { size, align, .. } = repr else {
            return Ok((Some(word), NONE));
        };
        let slot = self.obj_slot(size, align);
        self.emit(Inst::Store {
            ty,
            value: word,
            slot,
        });
        Ok((None, slot))
    }

    /// `read_via_copy::<T>(p)`: the `T` behind thin pointer `p`, loaded
    /// or copied into a fresh slot.
    fn read_via_copy(
        &mut self,
        frame: Frame,
        t: TyId,
        p: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let ptr = self.operand(frame, p, node)?;
        Ok(
            match self
                .repr(t)
                .ok_or_else(|| self.error(frame, node, UNSUPPORTED))?
            {
                Repr::Zero => (None, NONE),
                Repr::Scalar(ty) => {
                    let dst = self.temp();
                    self.emit(Inst::LoadPtr { dst, ty, ptr });
                    (Some(Operand::Temp(dst)), NONE)
                }
                Repr::Obj { size, align, .. } => {
                    let slot = self.call_slot(size, align);
                    let at = self.slot_addr(slot);
                    self.copy_obj(size, align, ptr, at);
                    (None, slot)
                }
            },
        )
    }

    /// `aggregate_raw_ptr::<P, D, M>(data, meta)`: a thin pointer is its
    /// data pointer; a wide one the object of the pointer and the
    /// metadata's word.
    fn aggregate_raw_ptr(
        &mut self,
        frame: Frame,
        (p, metadata): (TyId, TyId),
        (data, meta): (u32, u32),
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let data = self.operand(frame, data, node)?;
        let (size, align) = match self.repr_at(frame, p, node)? {
            Repr::Obj { size, align, .. } => (size, align),
            _ => return Ok((Some(data), NONE)),
        };
        let (ty, word) = match self.repr_at(frame, metadata, node)? {
            Repr::Scalar(ty) => (ty, self.operand(frame, meta, node)?),
            // An object's is a structure over its table's address.
            _ => {
                let source = self.f.val_slots[meta as usize];
                let at = self.slot_addr(source);
                (Ty::Ptr, self.load_ptr(Ty::Ptr, at))
            }
        };
        let slot = self.obj_slot(size, align);
        self.emit(Inst::Store {
            ty: Ty::Ptr,
            value: data,
            slot,
        });
        let base = self.slot_addr(slot);
        let ptr = self.offset_ptr(base, self.word_size());
        self.emit(Inst::StorePtr {
            ty,
            value: word,
            ptr,
        });
        Ok((None, slot))
    }

    /// `type_id::<t>()` (core's `TypeId::of` in a client's instance) of
    /// callee value `callee`: `TypeId`'s two words of its identity hash
    /// ([`super::typename`]) stored to a slot.
    fn type_id(&mut self, callee: u32, t: TyId, result: TyId) -> Option<(Option<Operand>, u32)> {
        let Some(Repr::Obj {
            size: 16, align, ..
        }) = self.repr(result)
        else {
            return None;
        };
        let bits = self.type_id_bits(callee, t);
        let slot = self.obj_slot(16, align);
        let low = self.p.int(u128::from(bits as u64));
        self.emit(Inst::Store {
            ty: Ty::I64,
            value: low,
            slot,
        });
        let high = self.p.int(bits >> 64);
        let base = self.slot_addr(slot);
        let at = self.temp();
        self.emit(Inst::Index {
            dst: at,
            base,
            offset: Operand::Int(8),
        });
        self.emit(Inst::StorePtr {
            ty: Ty::I64,
            value: high,
            ptr: Operand::Temp(at),
        });
        Some((None, slot))
    }

    /// `offset::<Ptr, Delta>(p, n)` and `arith_offset::<T>(p, n)`: thin
    /// pointer `p` moved `n` pointees (`pointee`) on, as the reference
    /// computes it (`mul` by the pointee's size, then `index`); a
    /// zero-sized pointee's is `p`. The first promises to stay `inside` one
    /// allocation.
    fn offset(
        &mut self,
        frame: Frame,
        pointee: TyId,
        (p, n): (u32, u32),
        inside: bool,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let layout = *self.typed.layouts.get(pointee);
        if !layout.is_sized() {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let base = self.operand(frame, p, node)?;
        let n = self.operand(frame, n, node)?;
        if layout.size == 0 {
            return Ok((Some(base), NONE));
        }
        if inside {
            let offset = self.scaled(n, layout.size);
            return Ok((Some(self.inside(base, offset)), NONE));
        }
        let step = self.p.int(u128::from(layout.size));
        let offset = self.bin(BinOp::Mul, self.word, n, step);
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        Ok((Some(Operand::Temp(dst)), NONE))
    }

    /// `black_box::<T>(arg)`: the operand in a fresh slot whose address
    /// the module's black-box assembly takes.
    fn black_box(
        &mut self,
        frame: Frame,
        t: TyId,
        arg: u32,
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let repr = self
            .repr(t)
            .ok_or_else(|| self.error(frame, node, UNSUPPORTED))?;
        let slot = match repr {
            Repr::Zero => return Ok((None, NONE)),
            Repr::Scalar(ty) => {
                let value = self.operand(frame, arg, node)?;
                let slot = self.slot(ty);
                self.emit(Inst::Store { ty, value, slot });
                slot
            }
            Repr::Obj { size, align, .. } => {
                let source = self.f.val_slots[arg as usize];
                let slot = self.obj_slot(size, align);
                let (from, to) = (self.slot_addr(source), self.slot_addr(slot));
                self.copy_obj(size, align, from, to);
                slot
            }
        };
        let ptr = self.slot_addr(slot);
        let asm = self.assembly(Assembly::BlackBox);
        self.emit(Inst::Asm { asm, ptr });
        Ok(match repr {
            Repr::Scalar(ty) => (Some(self.load(ty, slot)), NONE),
            _ => (None, slot),
        })
    }

    /// The module's assembly block `asm`, added on its first use.
    pub(super) fn assembly(&mut self, asm: Assembly) -> u32 {
        match self.p.assemblies.iter().position(|&a| a == asm) {
            Some(at) => at as u32,
            None => {
                self.p.assemblies.push(asm);
                (self.p.assemblies.len() - 1) as u32
            }
        }
    }

    /// `add_with_overflow`, `sub_with_overflow` or `mul_with_overflow`
    /// (`op`) of `T`: the pair of the wrapping result and whether it
    /// overflowed. A sum or difference compares (`cmp ult` unsigned, the
    /// sign of `(x ^ d) & (d ^ y)` or `(x ^ d) & (x ^ y)` signed); a
    /// product is computed at twice the width ([`Lower::product`]).
    fn with_overflow(
        &mut self,
        frame: Frame,
        op: BinOp,
        (t, pair): (TyId, TyId),
        (x, y): (u32, u32),
        node: u32,
    ) -> LResult<(Option<Operand>, u32)> {
        let int = crate::types::ty::as_int(t);
        let (Some(int), Some(Repr::Scalar(ty))) = (int, self.repr(t)) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let signed = int.is_signed();
        let (a, b) = (self.operand(frame, x, node)?, self.operand(frame, y, node)?);
        let (value, overflow) = match (op, signed) {
            (BinOp::Mul, _) if int.bits(self.platform) == 128 => {
                self.mul_overflow_divided(ty, signed, a, b)
            }
            (BinOp::Mul, _) => self.product(ty, signed, a, b),
            (_, false) => {
                let value = self.bin(op, ty, a, b);
                let (l, r) = if op == BinOp::Add { (value, a) } else { (a, b) };
                (value, self.cmp(Pred::Ult, ty, l, r))
            }
            (_, true) => {
                let value = self.bin(op, ty, a, b);
                let left = self.bin(BinOp::Xor, ty, a, value);
                let right = match op {
                    BinOp::Add => self.bin(BinOp::Xor, ty, value, b),
                    _ => self.bin(BinOp::Xor, ty, a, b),
                };
                let both = self.bin(BinOp::And, ty, left, right);
                (value, self.cmp(Pred::Lt, ty, both, Operand::Int(0)))
            }
        };
        let Some((slot, flag)) = self.flagged_value(pair, ty, value) else {
            return Err(self.error(frame, node, UNSUPPORTED));
        };
        let truth = self.convert(ConvOp::Trunc, Ty::I1, Ty::I64, overflow);
        self.emit(Inst::StorePtr {
            ty: Ty::I1,
            value: truth,
            ptr: flag,
        });
        Ok((None, slot))
    }

    /// The slot of a `(T, bool)` pair of type `pair` whose value is
    /// `value`, a scalar of type `ty`, and the address of its flag, each
    /// where the pair's layout has it.
    pub(super) fn flagged_value(
        &mut self,
        pair: TyId,
        ty: Ty,
        value: Operand,
    ) -> Option<(u32, Operand)> {
        let Repr::Obj { size, align, .. } = self.repr(pair)? else {
            return None;
        };
        let slot = self.obj_slot(size, align);
        let [at, flag] = [0, 1].map(|field| self.typed.layouts.offset(pair, field));
        if at == 0 {
            self.emit(Inst::Store { ty, value, slot });
        } else {
            let base = self.slot_addr(slot);
            let ptr = self.offset_ptr(base, at);
            self.emit(Inst::StorePtr { ty, value, ptr });
        }
        let base = self.slot_addr(slot);
        let ptr = self.offset_ptr(base, flag);
        Some((slot, ptr))
    }
}

impl Lower<'_> {
    /// `a * b` of a `ty` without a wider type (128 bits) and whether it
    /// overflowed: the wrapping product divided back by `a` differs from
    /// `b`. A zero `a` never overflows; a signed `-1` overflows only times
    /// `MIN` (each divides by 1 instead, so `MIN / -1` never runs).
    fn mul_overflow_divided(
        &mut self,
        ty: Ty,
        signed: bool,
        a: Operand,
        b: Operand,
    ) -> (Operand, Operand) {
        let product = self.bin(BinOp::Mul, ty, a, b);
        let zero = self.cmp(Pred::Eq, ty, a, Operand::Int(0));
        let minus_one = match signed {
            true => {
                let all = self.p.int(u128::MAX);
                self.cmp(Pred::Eq, ty, a, all)
            }
            false => Operand::Int(0),
        };
        // `a`, or 1 for a zero or a signed `-1`: `a + zero + 2 * minus_one`.
        let twice = self.bin(BinOp::Shl, Ty::I64, minus_one, Operand::Int(1));
        let bump = self.bin(BinOp::Add, Ty::I64, zero, twice);
        let bump = self.convert(ConvOp::Zext, ty, Ty::I64, bump);
        let divisor = self.bin(BinOp::Add, ty, a, bump);
        let div = if signed { BinOp::Div } else { BinOp::UDiv };
        let back = self.bin(div, ty, product, divisor);
        let differs = self.cmp(Pred::Ne, ty, back, b);
        let special = self.bin(BinOp::Or, Ty::I64, zero, minus_one);
        let ordinary = self.bin(BinOp::Xor, Ty::I64, special, Operand::Int(1));
        let mut overflow = self.bin(BinOp::And, Ty::I64, differs, ordinary);
        if signed {
            let min = self.p.int(1 << 127);
            let b_min = self.cmp(Pred::Eq, ty, b, min);
            let negated_min = self.bin(BinOp::And, Ty::I64, minus_one, b_min);
            overflow = self.bin(BinOp::Or, Ty::I64, overflow, negated_min);
        }
        (product, overflow)
    }
}

/// The operation that states that the result of `op` on integers of LowIR
/// type `ty` fits the source's type. An `i64` is signed in that statement,
/// so there is none for a `u64` or `usize`.
fn fits(op: BinOp, ty: Ty, signed: bool) -> BinOp {
    let stated = match ty {
        Ty::I8 | Ty::I16 | Ty::I32 | Ty::I64 | Ty::I128 => signed,
        Ty::U8 | Ty::U16 | Ty::U32 => !signed,
        _ => false,
    };
    match op {
        BinOp::Add if stated => BinOp::AddNoWrap,
        BinOp::Sub if stated => BinOp::SubNoWrap,
        BinOp::Mul if stated => BinOp::MulNoWrap,
        _ => op,
    }
}

/// The wrapping instruction of arithmetic intrinsic `name`.
fn arith_op(name: &str) -> BinOp {
    match name.split('_').next() {
        Some("add") => BinOp::Add,
        Some("sub") => BinOp::Sub,
        Some("mul") => BinOp::Mul,
        _ => match name.rsplit('_').next() {
            Some("add") => BinOp::Add,
            Some("sub") => BinOp::Sub,
            _ => BinOp::Mul,
        },
    }
}
