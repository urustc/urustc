//! Calls of the LLVM intrinsics of WebAssembly: those behind
//! `core::arch::wasm32`, as LowIR's vector operations
//! ([`super::simdvector`]) and its operations on the module's memory.
//!
//! LowIR names its vector operations after x86's, which differ where an
//! operand is outside the usual range. The steps beside such an operation
//! make up for that. A `relaxed` intrinsic leaves those cases to the host, so
//! it is the shorter of the results that it allows.

use super::func::Frame;
use super::simdkernel::Lowered;
use super::{LResult, Lower};
use crate::lowered::{BinOp, Inst, Operand, Ty, VecOp};
use crate::names::NONE;
use crate::types::ty::TyId;
use urc_lowir::lowir_types_h::VectorOp;

/// A declaration that is not the intrinsic's.
const SIGNATURE: &str = "LLVM intrinsic declaration differs from its actual signature";
/// A memory other than the module's one.
const MEMORY: &str = "LLVM intrinsic names a memory that the module does not have";

/// The intrinsics that are lowered, without `llvm.`, and their arguments.
const NAMED: &[(&str, usize)] = &[
    ("maximum.v2f64", 2),
    ("maximum.v4f32", 2),
    ("minimum.v2f64", 2),
    ("minimum.v4f32", 2),
    ("nearbyint.v2f64", 1),
    ("nearbyint.v4f32", 1),
    ("wasm.alltrue.v16i8", 1),
    ("wasm.alltrue.v2i64", 1),
    ("wasm.alltrue.v4i32", 1),
    ("wasm.alltrue.v8i16", 1),
    ("wasm.anytrue.v16i8", 1),
    ("wasm.avgr.unsigned.v16i8", 2),
    ("wasm.avgr.unsigned.v8i16", 2),
    ("wasm.bitmask.v16i8", 1),
    ("wasm.bitmask.v2i64", 1),
    ("wasm.bitmask.v4i32", 1),
    ("wasm.bitmask.v8i16", 1),
    ("wasm.bitselect.v16i8", 3),
    ("wasm.dot", 2),
    ("wasm.extadd.pairwise.signed.v4i32", 1),
    ("wasm.extadd.pairwise.signed.v8i16", 1),
    ("wasm.extadd.pairwise.unsigned.v4i32", 1),
    ("wasm.extadd.pairwise.unsigned.v8i16", 1),
    ("wasm.memory.grow.i32", 2),
    ("wasm.memory.size.i32", 1),
    ("wasm.q15mulr.sat.signed", 2),
    ("wasm.relaxed.dot.i8x16.i7x16.add.signed", 3),
    ("wasm.relaxed.dot.i8x16.i7x16.signed", 2),
    ("wasm.relaxed.laneselect.v16i8", 3),
    ("wasm.relaxed.laneselect.v2i64", 3),
    ("wasm.relaxed.laneselect.v4i32", 3),
    ("wasm.relaxed.laneselect.v8i16", 3),
    ("wasm.relaxed.madd.v2f64", 3),
    ("wasm.relaxed.madd.v4f32", 3),
    ("wasm.relaxed.max.v2f64", 2),
    ("wasm.relaxed.max.v4f32", 2),
    ("wasm.relaxed.min.v2f64", 2),
    ("wasm.relaxed.min.v4f32", 2),
    ("wasm.relaxed.nmadd.v2f64", 3),
    ("wasm.relaxed.nmadd.v4f32", 3),
    ("wasm.relaxed.q15mulr.signed", 2),
    ("wasm.relaxed.swizzle", 2),
    ("wasm.relaxed.trunc.signed", 1),
    ("wasm.relaxed.trunc.signed.zero", 1),
    ("wasm.relaxed.trunc.unsigned", 1),
    ("wasm.relaxed.trunc.unsigned.zero", 1),
    ("wasm.swizzle", 2),
];

/// The arguments of LLVM intrinsic `name`, if it is lowered.
pub fn arguments(name: &str) -> Option<usize> {
    let name = name.strip_prefix("llvm.")?;
    let at = NAMED.binary_search_by(|named| named.0.cmp(name)).ok()?;
    Some(NAMED[at].1)
}

/// What an intrinsic computes: a vector for its result's place, or an `i32`.
enum Computed {
    Vector(Operand),
    Truth(Operand),
}

impl Lower<'_> {
    /// A call of LLVM intrinsic `name` with call arguments `args` and result
    /// type `result`; `None` for a name that [`NAMED`] does not have.
    pub(super) fn llvm_wasm_call(
        &mut self,
        frame: Frame,
        name: &str,
        (args, result): (u32, TyId),
        node: u32,
    ) -> LResult<Option<Lowered>> {
        let Some(expected) = arguments(name) else {
            return Ok(None);
        };
        let first = args as usize + 1;
        let count = self.b.args[args as usize] as usize;
        let values = self.b.args[first..first + count].to_vec();
        if count != expected {
            return Err(self.error(frame, node, SIGNATURE));
        }
        if name.starts_with("llvm.wasm.memory.") {
            return self.wasm_pages((frame, node), &values, result).map(Some);
        }
        let mut vectors = [Operand::Null; 3];
        for (vector, &v) in vectors.iter_mut().zip(&values) {
            let t = self.val(frame, v).0;
            if self.pieces(t).is_none_or(|of| of.count != 1) {
                return Err(self.error(frame, node, SIGNATURE));
            }
            let base = self.object_address(frame, v, node)?;
            *vector = self.piece_at(base, 0);
        }
        let name = name.trim_start_matches("llvm.");
        let computed = match name.strip_prefix("wasm.") {
            Some(name) => self.wasm_vector(name, vectors),
            None => self.wasm_float(name, vectors),
        };
        match (computed, self.pieces(result)) {
            (Computed::Vector(value), Some(of)) if of.count == 1 => {
                Ok(Some(self.vector_map(of, |_, _| value)))
            }
            (Computed::Truth(value), None) => Ok(Some((Some(value), NONE))),
            _ => Err(self.error(frame, node, SIGNATURE)),
        }
    }

    /// The pages of the module's memory, `values[0]`, after it grows by
    /// `values[1]` if there is one: what it had before, or -1 if it cannot.
    fn wasm_pages(
        &mut self,
        (frame, node): (Frame, u32),
        values: &[u32],
        result: TyId,
    ) -> LResult<Lowered> {
        if self.constant_arg(frame, values[0], node)? != Some(0) {
            return Err(self.error(frame, node, MEMORY));
        }
        let more = match values.get(1) {
            Some(&pages) => Some(self.operand(frame, pages, node)?),
            None => None,
        };
        let word = |t| self.typed.layouts.get(t).size == 4;
        if !word(result) {
            return Err(self.error(frame, node, SIGNATURE));
        }
        let dst = self.temp();
        self.emit(Inst::Pages { dst, more });
        Ok((Some(Operand::Temp(dst)), NONE))
    }

    /// Intrinsic `llvm.NAME`, which other targets have too, of floats.
    fn wasm_float(&mut self, name: &str, [a, b, _]: [Operand; 3]) -> Computed {
        let double = u8::from(name.ends_with("f64"));
        let of = |first: VectorOp| VecOp::new(VectorOp(first.0 + double));
        if name.starts_with("nearbyint") {
            const NEAREST: u8 = 8;
            let round = VecOp::with(of(VectorOp::Roundps).op, NEAREST);
            return Computed::Vector(self.vector_of(round, a));
        }
        // An operation of x86 returns its second operand for two zeros or a
        // NaN. Both orders together have the bits of either zero.
        let (order, join) = match name.starts_with("minimum") {
            true => (of(VectorOp::Minps), VectorOp::Por),
            false => (of(VectorOp::Maxps), VectorOp::Pand),
        };
        let (x, y) = (self.vector(order, a, b), self.vector(order, b, a));
        let value = self.vector(VecOp::new(join), x, y);
        // The quiet NaN without a payload where the operands have no order.
        const UNORDERED: u8 = 3;
        let unordered = VecOp::with(of(VectorOp::Cmpps).op, UNORDERED);
        let unordered = self.vector(unordered, a, b);
        let value = self.vector(VecOp::new(VectorOp::Por), value, unordered);
        let payload = match double {
            0 => VecOp::with(VectorOp::Psrldi, 10),
            _ => VecOp::with(VectorOp::Psrlqi, 13),
        };
        let payload = self.vector_of(payload, unordered);
        Computed::Vector(self.vector(VecOp::new(VectorOp::Pandn), payload, value))
    }

    /// Intrinsic `llvm.wasm.NAME` of vectors.
    fn wasm_vector(&mut self, name: &str, [a, b, c]: [Operand; 3]) -> Computed {
        let op = VecOp::new;
        let double = u8::from(name.ends_with("f64"));
        let float = |first: VectorOp| VecOp::new(VectorOp(first.0 + double));
        let (family, shape) = name.rsplit_once('.').unwrap_or((name, ""));
        Computed::Vector(match family {
            "alltrue" => {
                let equal = match shape {
                    "v16i8" => VectorOp::Pcmpeqb,
                    "v8i16" => VectorOp::Pcmpeqw,
                    "v4i32" => VectorOp::Pcmpeqd,
                    _ => VectorOp::Pcmpeqq,
                };
                let zero = self.vector_of(op(VectorOp::Pzero), Operand::Null);
                let zeros = self.vector(op(equal), a, zero);
                return Computed::Truth(self.vector(op(VectorOp::Ptestz), zeros, zeros));
            }
            "anytrue" => {
                let none = self.vector(op(VectorOp::Ptestz), a, a);
                return Computed::Truth(self.bin(BinOp::Xor, Ty::I32, none, Operand::Int(1)));
            }
            "bitmask" => {
                let (signs, a) = match shape {
                    "v4i32" => (VectorOp::Movmskps, a),
                    "v2i64" => (VectorOp::Movmskpd, a),
                    "v8i16" => {
                        let zero = self.vector_of(op(VectorOp::Pzero), Operand::Null);
                        let bytes = self.vector(op(VectorOp::Packsswb), a, zero);
                        (VectorOp::Pmovmskb, bytes)
                    }
                    _ => (VectorOp::Pmovmskb, a),
                };
                return Computed::Truth(self.vector_of(op(signs), a));
            }
            "avgr.unsigned" if shape == "v16i8" => self.vector(op(VectorOp::Pavgb), a, b),
            "avgr.unsigned" => self.vector(op(VectorOp::Pavgw), a, b),
            "bitselect" | "relaxed.laneselect" => self.vector_choice(c, a, b),
            "extadd.pairwise.signed" if shape == "v4i32" => {
                let ones = self.vector_constant(1, 1);
                self.vector(op(VectorOp::Pmaddwd), a, ones)
            }
            "extadd.pairwise.signed" => {
                let up = self.vector_of(VecOp::with(VectorOp::Psllwi, 8), a);
                let even = self.vector_of(VecOp::with(VectorOp::Psrawi, 8), up);
                let odd = self.vector_of(VecOp::with(VectorOp::Psrawi, 8), a);
                self.vector(op(VectorOp::Paddw), even, odd)
            }
            "extadd.pairwise.unsigned" => {
                let (size, down, add) = match shape {
                    "v4i32" => (2, VectorOp::Psrldi, VectorOp::Paddd),
                    _ => (1, VectorOp::Psrlwi, VectorOp::Paddw),
                };
                let bits = 4u8 << size;
                let low = self.vector_constant(size, (1 << bits) - 1);
                let even = self.vector(op(VectorOp::Pand), a, low);
                let odd = self.vector_of(VecOp::with(down, bits), a);
                self.vector(op(add), even, odd)
            }
            "relaxed.madd" => {
                let product = self.vector(float(VectorOp::Mulps), a, b);
                self.vector(float(VectorOp::Addps), product, c)
            }
            "relaxed.nmadd" => {
                let product = self.vector(float(VectorOp::Mulps), a, b);
                self.vector(float(VectorOp::Subps), c, product)
            }
            "relaxed.min" => self.vector(float(VectorOp::Minps), a, b),
            "relaxed.max" => self.vector(float(VectorOp::Maxps), a, b),
            // The product of two smallest numbers is past the largest one.
            "q15mulr.sat" => {
                let product = self.vector(op(VectorOp::Pmulhrsw), a, b);
                let smallest = self.vector_constant(1, 1 << 15);
                let past = self.vector(op(VectorOp::Pcmpeqw), product, smallest);
                self.vector(op(VectorOp::Pxor), product, past)
            }
            "relaxed.q15mulr" => self.vector(op(VectorOp::Pmulhrsw), a, b),
            // x86 multiplies the first operand's bytes as unsigned.
            "relaxed.dot.i8x16.i7x16" => self.vector(op(VectorOp::Pmaddubsw), b, a),
            "relaxed.dot.i8x16.i7x16.add" => {
                let pairs = self.vector(op(VectorOp::Pmaddubsw), b, a);
                let ones = self.vector_constant(1, 1);
                let sums = self.vector(op(VectorOp::Pmaddwd), pairs, ones);
                self.vector(op(VectorOp::Paddd), sums, c)
            }
            _ if name == "relaxed.trunc.signed" => self.vector_of(op(VectorOp::Cvttps2dq), a),
            _ if name == "relaxed.trunc.signed.zero" => self.vector_of(op(VectorOp::Cvttpd2dq), a),
            _ if name == "relaxed.trunc.unsigned" => self.wasm_unsigned(a),
            _ if name == "relaxed.trunc.unsigned.zero" => self.wasm_unsigned_low(a),
            // x86 looks at an index's top bit and its low four: an index past
            // the vector gets the top bit.
            _ if name == "swizzle" => {
                let up = self.vector_constant(0, 0x70);
                let index = self.vector(op(VectorOp::Paddusb), b, up);
                self.vector(op(VectorOp::Pshufb), a, index)
            }
            _ if name == "relaxed.swizzle" => self.vector(op(VectorOp::Pshufb), a, b),
            _ => self.vector(op(VectorOp::Pmaddwd), a, b),
        })
    }

    /// The four floats of `a` as unsigned integers, the nearest one for a
    /// number past them.
    fn wasm_unsigned(&mut self, a: Operand) -> Operand {
        let op = VecOp::new;
        const LESS_OR_EQUAL: u8 = 2;
        let past = VecOp::with(VectorOp::Cmpps, LESS_OR_EQUAL);
        let zero = self.vector_of(op(VectorOp::Pzero), Operand::Null);
        let a = self.vector(op(VectorOp::Maxps), a, zero);
        // The conversion is of signed numbers: a large one is less by its top
        // bit then.
        let top = self.vector_constant(2, u64::from(2f32.powi(31).to_bits()));
        let large = self.vector(past, top, a);
        let less = self.vector(op(VectorOp::Pand), large, top);
        let a_less = self.vector(op(VectorOp::Subps), a, less);
        let low = self.vector_of(op(VectorOp::Cvttps2dq), a_less);
        let bit = self.vector_of(VecOp::with(VectorOp::Pslldi, 31), large);
        let value = self.vector(op(VectorOp::Pxor), low, bit);
        let end = self.vector_constant(2, u64::from(2f32.powi(32).to_bits()));
        let largest = self.vector(past, end, a);
        self.vector(op(VectorOp::Por), value, largest)
    }

    /// [`Lower::wasm_unsigned`] of two `f64`, then two zeros.
    fn wasm_unsigned_low(&mut self, a: Operand) -> Operand {
        let op = VecOp::new;
        let zero = self.vector_of(op(VectorOp::Pzero), Operand::Null);
        let a = self.vector(op(VectorOp::Maxpd), a, zero);
        let largest = self.vector_constant(3, f64::from(u32::MAX).to_bits());
        let a = self.vector(op(VectorOp::Minpd), a, largest);
        const TOWARD_ZERO: u8 = 11;
        let whole = self.vector_of(VecOp::with(VectorOp::Roundpd, TOWARD_ZERO), a);
        // From here on, one is the last bit of an `f64`.
        let units = self.vector_constant(3, 2f64.powi(52).to_bits());
        let bits = self.vector(op(VectorOp::Addpd), whole, units);
        let low = self.vector_of(VecOp::with(VectorOp::Pshufd, 0b10_00), bits);
        let first = self.vector_bits(u128::from(u64::MAX));
        self.vector(op(VectorOp::Pand), low, first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_sorted() {
        assert!(NAMED.is_sorted());
        assert_eq!(arguments("llvm.wasm.swizzle"), Some(2));
        assert_eq!(arguments("llvm.wasm.throw"), None);
        assert_eq!(arguments("wasm.swizzle"), None);
    }
}
