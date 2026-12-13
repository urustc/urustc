//! Translation of dev/src/wasm/select_vectors.cpp.
use super::{
    lowir_instruction_h::{Instruction, Literal},
    lowir_types_h::{
        Type, TypeKind, ValueKind, VectorOp, VectorShape, shape_of, spelling_VectorOp,
        vector_scalar_kind,
    },
    wasm_mir_h::{Error, Op, WasmError},
    wasm_selector_h::Selector,
};
use crate::compat::{BadAlloc, byte_string::ByteString};

fn primitive(op: VectorOp) -> Op {
    match op {
        VectorOp::Addps => Op::F32x4Add,
        VectorOp::Subps => Op::F32x4Sub,
        VectorOp::Mulps => Op::F32x4Mul,
        VectorOp::Divps => Op::F32x4Div,
        VectorOp::Andps => Op::V128And,
        VectorOp::Orps => Op::V128Or,
        VectorOp::Xorps => Op::V128Xor,
        VectorOp::Addpd => Op::F64x2Add,
        VectorOp::Subpd => Op::F64x2Sub,
        VectorOp::Mulpd => Op::F64x2Mul,
        VectorOp::Divpd => Op::F64x2Div,
        VectorOp::Andpd => Op::V128And,
        VectorOp::Orpd => Op::V128Or,
        VectorOp::Xorpd => Op::V128Xor,
        VectorOp::Paddb => Op::I8x16Add,
        VectorOp::Psubb => Op::I8x16Sub,
        VectorOp::Pcmpeqb => Op::I8x16Eq,
        VectorOp::Pcmpgtb => Op::I8x16GtS,
        VectorOp::Paddw => Op::I16x8Add,
        VectorOp::Psubw => Op::I16x8Sub,
        VectorOp::Pcmpeqw => Op::I16x8Eq,
        VectorOp::Pcmpgtw => Op::I16x8GtS,
        VectorOp::Paddd => Op::I32x4Add,
        VectorOp::Psubd => Op::I32x4Sub,
        VectorOp::Pcmpeqd => Op::I32x4Eq,
        VectorOp::Pcmpgtd => Op::I32x4GtS,
        VectorOp::Paddq => Op::I64x2Add,
        VectorOp::Psubq => Op::I64x2Sub,
        VectorOp::Pcmpeqq => Op::I64x2Eq,
        VectorOp::Pcmpgtq => Op::I64x2GtS,
        VectorOp::Paddsb => Op::I8x16AddSatS,
        VectorOp::Paddsw => Op::I16x8AddSatS,
        VectorOp::Paddusb => Op::I8x16AddSatU,
        VectorOp::Paddusw => Op::I16x8AddSatU,
        VectorOp::Psubsb => Op::I8x16SubSatS,
        VectorOp::Psubsw => Op::I16x8SubSatS,
        VectorOp::Psubusb => Op::I8x16SubSatU,
        VectorOp::Psubusw => Op::I16x8SubSatU,
        VectorOp::Pavgb => Op::I8x16AvgrU,
        VectorOp::Pavgw => Op::I16x8AvgrU,
        VectorOp::Pmullw => Op::I16x8Mul,
        VectorOp::Pmulld => Op::I32x4Mul,
        VectorOp::Pmaddwd => Op::I32x4DotI16x8S,
        VectorOp::Pand => Op::V128And,
        VectorOp::Por => Op::V128Or,
        VectorOp::Pxor => Op::V128Xor,
        VectorOp::Packsswb => Op::I8x16NarrowI16x8S,
        VectorOp::Packuswb => Op::I8x16NarrowI16x8U,
        VectorOp::Packssdw => Op::I16x8NarrowI32x4S,
        VectorOp::Packusdw => Op::I16x8NarrowI32x4U,
        VectorOp::Pmaxsb => Op::I8x16MaxS,
        VectorOp::Pmaxsw => Op::I16x8MaxS,
        VectorOp::Pmaxsd => Op::I32x4MaxS,
        VectorOp::Pmaxub => Op::I8x16MaxU,
        VectorOp::Pmaxuw => Op::I16x8MaxU,
        VectorOp::Pmaxud => Op::I32x4MaxU,
        VectorOp::Pminsb => Op::I8x16MinS,
        VectorOp::Pminsw => Op::I16x8MinS,
        VectorOp::Pminsd => Op::I32x4MinS,
        VectorOp::Pminub => Op::I8x16MinU,
        VectorOp::Pminuw => Op::I16x8MinU,
        VectorOp::Pminud => Op::I32x4MinU,
        VectorOp::Pabsb => Op::I8x16Abs,
        VectorOp::Pabsw => Op::I16x8Abs,
        VectorOp::Pabsd => Op::I32x4Abs,
        VectorOp::Sqrtps => Op::F32x4Sqrt,
        VectorOp::Sqrtpd => Op::F64x2Sqrt,
        VectorOp::Cvtdq2ps => Op::F32x4ConvertI32x4S,
        VectorOp::Cvtdq2pd => Op::F64x2ConvertLowI32x4S,
        VectorOp::Cvtps2pd => Op::F64x2PromoteLowF32x4,
        VectorOp::Cvtpd2ps => Op::F32x4DemoteF64x2Zero,
        VectorOp::Pmovsxbw => Op::I16x8ExtendLowI8x16S,
        VectorOp::Pmovsxwd => Op::I32x4ExtendLowI16x8S,
        VectorOp::Pmovsxdq => Op::I64x2ExtendLowI32x4S,
        VectorOp::Pmovzxbw => Op::I16x8ExtendLowI8x16U,
        VectorOp::Pmovzxwd => Op::I32x4ExtendLowI16x8U,
        VectorOp::Pmovzxdq => Op::I64x2ExtendLowI32x4U,
        _ => Op::Nop,
    }
}

impl Selector<'_> {
    pub(super) fn vector_constant(&mut self, bits: Literal) -> Result<(), BadAlloc> {
        self.out_.emit(
            Op::V128Const,
            &[
                bits.low & 255,
                (bits.low >> 8) & 255,
                (bits.low >> 16) & 255,
                (bits.low >> 24) & 255,
                (bits.low >> 32) & 255,
                (bits.low >> 40) & 255,
                (bits.low >> 48) & 255,
                bits.low >> 56,
                bits.high & 255,
                (bits.high >> 8) & 255,
                (bits.high >> 16) & 255,
                (bits.high >> 24) & 255,
                (bits.high >> 32) & 255,
                (bits.high >> 40) & 255,
                (bits.high >> 48) & 255,
                bits.high >> 56,
            ],
        )
    }

    pub(super) fn vector_immediate(&self, inst: &Instruction) -> Result<u32, Error> {
        if !inst.ops[2].is(ValueKind::Integer)
            || self.body_.literals[inst.ops[2].index as usize].high != 0
            || self.body_.literals[inst.ops[2].index as usize].low > 255
        {
            return Err(WasmError::from_literal(
                b"Wasm vector operation needs an eight-bit literal control",
            )?
            .into());
        }
        Ok(self.body_.literals[inst.ops[2].index as usize].low as u32)
    }

    fn vector_scalar(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        let ty = Type::scalar(vector_scalar_kind(op));
        let extracts = [
            Op::F32x4ExtractLane,
            Op::F64x2ExtractLane,
            Op::I32x4ExtractLane,
            Op::I64x2ExtractLane,
        ];
        let replaces = [
            Op::F32x4ReplaceLane,
            Op::F64x2ReplaceLane,
            Op::I32x4ReplaceLane,
            Op::I64x2ReplaceLane,
        ];
        if shape == VectorShape::FromScalar {
            self.vector_constant(Literal { low: 0, high: 0 })?;
            self.value(inst.ops[0], ty)?;
            self.out_
                .emit(replaces[(op.0 - VectorOp::Fromf32.0) as usize], &[0])?;
        } else {
            self.value(inst.ops[0], Type::scalar(TypeKind::V128))?;
            self.out_
                .emit(extracts[(op.0 - VectorOp::Tof32.0) as usize], &[0])?;
        }
        Ok(())
    }

    pub(super) fn vector_instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        let vector = Type::scalar(TypeKind::V128);
        let direct = primitive(op);
        if shape == VectorShape::Zero {
            self.vector_constant(Literal { low: 0, high: 0 })?;
        } else if shape == VectorShape::FromScalar || shape == VectorShape::ToScalar {
            self.vector_scalar(inst)?;
        } else if direct != Op::Nop {
            self.value(inst.ops[0], vector)?;
            if shape == VectorShape::Binary {
                self.value(inst.ops[1], vector)?;
            }
            self.out_.emit(direct, &[])?;
        } else if op == VectorOp::Pandn || op == VectorOp::Andnps || op == VectorOp::Andnpd {
            self.value(inst.ops[1], vector)?;
            self.value(inst.ops[0], vector)?;
            self.out_.emit(Op::V128Andnot, &[])?;
        } else if op == VectorOp::Pshufb {
            self.value(inst.ops[0], vector)?;
            self.value(inst.ops[1], vector)?;
            self.vector_constant(Literal {
                low: 0x8f8f8f8f8f8f8f8f,
                high: 0x8f8f8f8f8f8f8f8f,
            })?;
            self.out_.emit(Op::V128And, &[])?;
            self.out_.emit(Op::I8x16Swizzle, &[])?;
        } else if op == VectorOp::Movmskps || op == VectorOp::Movmskpd || op == VectorOp::Pmovmskb {
            self.value(inst.ops[0], vector)?;
            self.out_.emit(
                if op == VectorOp::Movmskps {
                    Op::I32x4Bitmask
                } else if op == VectorOp::Movmskpd {
                    Op::I64x2Bitmask
                } else {
                    Op::I8x16Bitmask
                },
                &[],
            )?;
        } else if (VectorOp::Psllw..=VectorOp::Psrad).contains(&op)
            || (VectorOp::Psllwi..=VectorOp::Psradi).contains(&op)
        {
            self.vector_shift(inst)?;
        } else if (VectorOp::Movss..=VectorOp::Unpckhpd).contains(&op)
            || (VectorOp::Punpcklbw..=VectorOp::Punpckhqdq).contains(&op)
            || op == VectorOp::Pshufd
            || op == VectorOp::Pshuflw
            || op == VectorOp::Pshufhw
            || op == VectorOp::Shufps
            || op == VectorOp::Shufpd
            || op == VectorOp::Palignr
            || op == VectorOp::Movshdup
            || op == VectorOp::Movsldup
            || op == VectorOp::Movddup
            || op == VectorOp::Pslldq
            || op == VectorOp::Psrldq
            || op == VectorOp::Blendps
            || op == VectorOp::Blendpd
            || op == VectorOp::Pblendw
            || op == VectorOp::Insertps
        {
            self.vector_permute(inst)?;
        } else if (VectorOp::Cmpps..=VectorOp::Cmpsd).contains(&op) {
            self.vector_compare(inst)?;
        } else if shape == VectorShape::Blend || shape == VectorShape::Test {
            self.vector_blend_test(inst)?;
        } else if (VectorOp::Pmovsxbw..=VectorOp::Pmovzxdq).contains(&op)
            || op == VectorOp::Cvtps2dq
            || op == VectorOp::Cvttps2dq
            || op == VectorOp::Cvtpd2dq
            || op == VectorOp::Cvttpd2dq
            || (VectorOp::Roundps..=VectorOp::Roundsd).contains(&op)
        {
            self.vector_convert(inst)?;
        } else if (VectorOp::Addsubps..=VectorOp::Hsubpd).contains(&op)
            || (VectorOp::Phaddw..=VectorOp::Phsubsw).contains(&op)
        {
            self.vector_horizontal(inst)?;
        } else if op == VectorOp::Pmulhw
            || op == VectorOp::Pmulhuw
            || op == VectorOp::Pmulhrsw
            || op == VectorOp::Pmuludq
            || op == VectorOp::Pmuldq
            || op == VectorOp::Pmaddubsw
            || op == VectorOp::Psadbw
            || (VectorOp::Psignb..=VectorOp::Psignd).contains(&op)
        {
            self.vector_integer_math(inst)?;
        } else if op == VectorOp::Rcpss
            || op == VectorOp::Rsqrtss
            || op == VectorOp::Rcpps
            || op == VectorOp::Rsqrtps
        {
            self.vector_reciprocal(inst)?;
        } else if op == VectorOp::Phminposuw {
            self.vector_minpos(inst)?;
        } else if op == VectorOp::Pclmulqdq {
            self.vector_carryless(inst)?;
        } else if op == VectorOp::Dpps || op == VectorOp::Dppd {
            self.vector_dot(inst)?;
        } else if op <= VectorOp::Cvtsd2ss {
            self.vector_float(inst)?;
        } else {
            let mut message = ByteString::from_bytes(spelling_VectorOp(op).to_bytes())?;
            message.insert_prefix(b"Wasm vector operation requires legalization: ")?;
            return Err(WasmError::new(&message)?.into());
        }
        self.out_
            .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
        Ok(())
    }
}
