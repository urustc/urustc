//! Translation of dev/src/wasm/vector_permute.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal, Value},
    lowir_types_h::{Type, TypeKind, ValueKind, VectorOp, VectorShape, shape_of},
    wasm_mir_h::{Error, Op, WasmError},
    wasm_selector_h::Selector,
};
use crate::compat::BadAlloc;

impl Selector<'_> {
    pub(super) fn vector_shuffle(
        &mut self,
        first: Value,
        second: Value,
        lanes: &[u8; 16],
    ) -> Result<(), Error> {
        for operand in [first, second] {
            if operand.is(ValueKind::None) {
                self.vector_constant(Literal { low: 0, high: 0 })?;
            } else {
                self.value(operand, Type::scalar(TypeKind::V128))?;
            }
        }
        self.vector_shuffle_stack(lanes)?;
        Ok(())
    }

    pub(super) fn vector_shuffle_stack(&mut self, lanes: &[u8; 16]) -> Result<(), BadAlloc> {
        self.out_.emit(Op::I8x16Shuffle, &lanes.map(u64::from))
    }

    pub(super) fn vector_permute(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        let imm = if shape == VectorShape::UnaryImmediate || shape == VectorShape::BinaryImmediate {
            self.vector_immediate(inst)? as usize
        } else {
            0
        };
        let mut a = inst.ops[0];
        let mut b = if shape == VectorShape::Unary || shape == VectorShape::UnaryImmediate {
            a
        } else {
            inst.ops[1]
        };
        let mut lanes = [0; 16];
        for (i, lane) in lanes.iter_mut().enumerate() {
            *lane = i as u8;
        }
        let mut width = 0;
        let mut start = 0;
        if (VectorOp::Punpcklbw..=VectorOp::Punpckhqdq).contains(&op) {
            let kind = op.0 - VectorOp::Punpcklbw.0;
            width = 1 << (kind & 3);
            start = if kind >= 4 { 8 } else { 0 };
        } else if (VectorOp::Unpcklps..=VectorOp::Unpckhpd).contains(&op) {
            let kind = op.0 - VectorOp::Unpcklps.0;
            width = if kind & 1 != 0 { 8 } else { 4 };
            start = if kind >= 2 { 8 } else { 0 };
        }
        if let Some(lanes_per_half) = 8usize.checked_div(width) {
            for i in 0..lanes_per_half {
                for byte in 0..width {
                    lanes[2 * i * width + byte] = (start + i * width + byte) as u8;
                    lanes[(2 * i + 1) * width + byte] = (16 + start + i * width + byte) as u8;
                }
            }
        } else if op == VectorOp::Pshufd
            || op == VectorOp::Pshuflw
            || op == VectorOp::Pshufhw
            || op == VectorOp::Shufps
            || op == VectorOp::Shufpd
        {
            width = if op == VectorOp::Shufpd {
                8
            } else if op == VectorOp::Pshuflw || op == VectorOp::Pshufhw {
                2
            } else {
                4
            };
            let count = if width == 8 { 2 } else { 4 };
            let base = if op == VectorOp::Pshufhw { 8 } else { 0 };
            for i in 0..count {
                let source =
                    (imm >> (i * if width == 8 { 1 } else { 2 })) & if width == 8 { 1 } else { 3 };
                let input =
                    if (op == VectorOp::Shufps && i >= 2) || (op == VectorOp::Shufpd && i == 1) {
                        16
                    } else {
                        0
                    };
                for byte in 0..width {
                    lanes[base + i * width + byte] = (input + base + source * width + byte) as u8;
                }
            }
        } else if op == VectorOp::Blendps || op == VectorOp::Blendpd || op == VectorOp::Pblendw {
            width = if op == VectorOp::Blendps {
                4
            } else if op == VectorOp::Blendpd {
                8
            } else {
                2
            };
            for (i, lane) in lanes.iter_mut().enumerate() {
                *lane = (i + if imm & (1 << (i / width)) != 0 { 16 } else { 0 }) as u8;
            }
        } else if op == VectorOp::Insertps {
            for i in 0..4 {
                lanes[4 * ((imm >> 4) & 3) + i] = (16 + 4 * (imm >> 6) + i) as u8;
            }
        } else if op == VectorOp::Palignr {
            if imm >= 32 {
                self.vector_constant(Literal { low: 0, high: 0 })?;
                return Ok(());
            }
            a = if imm < 16 { inst.ops[1] } else { inst.ops[0] };
            b = if imm < 16 { inst.ops[0] } else { Value::none() };
            for (i, lane) in lanes.iter_mut().enumerate() {
                *lane = ((imm & 15) + i) as u8;
            }
        } else if op == VectorOp::Pslldq || op == VectorOp::Psrldq {
            b = Value::none();
            for (i, lane) in lanes.iter_mut().enumerate() {
                let source = if op == VectorOp::Pslldq {
                    i as i32 - imm as i32
                } else {
                    (i + imm) as i32
                };
                *lane = if (0..16).contains(&source) {
                    source as u8
                } else {
                    16
                };
            }
        } else if op == VectorOp::Movss || op == VectorOp::Movsd {
            let count = if op == VectorOp::Movss { 4 } else { 8 };
            for (i, lane) in lanes[..count].iter_mut().enumerate() {
                *lane = (16 + i) as u8;
            }
        } else if op == VectorOp::Movhlps || op == VectorOp::Movlhps {
            for i in 0..8 {
                lanes[if op == VectorOp::Movhlps { i } else { 8 + i }] =
                    ((if op == VectorOp::Movhlps { 24 } else { 16 }) + i) as u8;
            }
        } else if op == VectorOp::Movshdup || op == VectorOp::Movsldup || op == VectorOp::Movddup {
            for (i, lane) in lanes.iter_mut().enumerate() {
                *lane = if op == VectorOp::Movddup {
                    i & 7
                } else {
                    (i & !7) + (if op == VectorOp::Movshdup { 4 } else { 0 }) + (i & 3)
                } as u8;
            }
        } else {
            return Err(WasmError::from_literal(b"unknown Wasm vector permutation")?.into());
        }
        self.vector_shuffle(a, b, &lanes)?;
        if op == VectorOp::Insertps {
            let mut mask = Literal { low: 0, high: 0 };
            for i in 0..16 {
                if imm & (1 << (i / 4)) == 0 {
                    let word = if i < 8 { &mut mask.low } else { &mut mask.high };
                    *word |= 255u64 << (8 * (i & 7));
                }
            }
            self.vector_constant(mask)?;
            self.out_.emit(Op::V128And, &[])?;
        }
        Ok(())
    }
}
