//! Translation of dev/src/wasm/select_wide.cpp.
use super::{
    lowir_instruction_h::{Instruction, Value, convert_source_type, kNoId},
    lowir_model_h::is_conversion,
    lowir_types_h::{ConvertOp, Opcode, TypeKind, UnaryOp, ValueKind},
    wasm_mir_h::{Error, Op, ValueType, WasmError, value_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn wide_part(&mut self, operand: Value, part: u32) -> Result<(), Error> {
        if operand.is(ValueKind::Temp) && self.wide_locals_[operand.index as usize] != kNoId {
            self.out_.emit(
                Op::LocalGet,
                &[(self.wide_locals_[operand.index as usize] + part).into()],
            )?;
            return Ok(());
        }
        if operand.is(ValueKind::Integer) {
            let bits = self.body_.literals[operand.index as usize];
            self.out_.emit(
                Op::I64Const,
                &[if part == 0 { bits.low } else { bits.high }],
            )?;
            return Ok(());
        }
        self.address(operand)?;
        self.out_.emit(Op::I64Load, &[0, (part * 8).into()])?;
        Ok(())
    }

    pub(super) fn store_wide(&mut self, destination: Value) -> Result<(), Error> {
        if destination.is(ValueKind::Temp) && self.wide_locals_[destination.index as usize] != kNoId
        {
            let first = self.wide_locals_[destination.index as usize];
            self.out_.emit(Op::LocalSet, &[(first + 1).into()])?;
            self.out_.emit(Op::LocalSet, &[first.into()])?;
            return Ok(());
        }
        if self.wide_low_ == kNoId {
            self.wide_low_ = self.add_local(ValueType::I64)?;
            self.wide_high_ = self.add_local(ValueType::I64)?;
        }
        self.out_.emit(Op::LocalSet, &[self.wide_high_.into()])?;
        self.out_.emit(Op::LocalSet, &[self.wide_low_.into()])?;
        for part in 0..2 {
            self.address(destination)?;
            self.out_.emit(
                Op::LocalGet,
                &[if part == 0 {
                    self.wide_low_
                } else {
                    self.wide_high_
                }
                .into()],
            )?;
            self.out_.emit(Op::I64Store, &[0, part * 8])?;
        }
        Ok(())
    }

    fn wide_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        let from = convert_source_type(inst);
        if from.kind() == TypeKind::I128 {
            if inst.r#type.kind() == TypeKind::I128 {
                self.wide_part(inst.ops[0], 0)?;
                self.wide_part(inst.ops[0], 1)?;
                self.store_wide(Value::temp(inst.result))?;
                return Ok(());
            }
            self.wide_part(inst.ops[0], 0)?;
            if value_type(inst.r#type)? == ValueType::I32 {
                self.out_.emit(Op::I32WrapI64, &[])?;
            }
            self.normalize(inst.r#type)?;
            self.out_
                .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
            return Ok(());
        }
        let sign = ConvertOp(inst.sub) == ConvertOp::SExt;
        self.value(inst.ops[0], from)?;
        self.integer_view(from, sign)?;
        if value_type(from)? == ValueType::I32 {
            self.out_.emit(
                if sign {
                    Op::I64ExtendI32S
                } else {
                    Op::I64ExtendI32U
                },
                &[],
            )?;
        }
        if sign {
            self.value(inst.ops[0], from)?;
            self.integer_view(from, true)?;
            if value_type(from)? == ValueType::I32 {
                self.out_.emit(Op::I64ExtendI32S, &[])?;
            }
            self.out_.emit(Op::I64Const, &[63])?;
            self.out_.emit(Op::I64ShrS, &[])?;
        } else {
            self.out_.emit(Op::I64Const, &[0])?;
        }
        self.store_wide(Value::temp(inst.result))
    }

    pub(super) fn wide_instruction(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let wide = inst.r#type.kind() == TypeKind::I128;
        if is_conversion(inst.op) && (wide || convert_source_type(inst).kind() == TypeKind::I128) {
            self.wide_convert(inst)?;
            return Ok(true);
        }
        if !wide {
            return Ok(false);
        }
        match inst.op {
            Opcode::Const | Opcode::Copy => {
                self.wide_part(inst.ops[0], 0)?;
                self.wide_part(inst.ops[0], 1)?;
                self.store_wide(Value::temp(inst.result))?;
            }
            Opcode::Binary => self.wide_binary(inst)?,
            Opcode::Unary => {
                match UnaryOp(inst.sub) {
                    UnaryOp::Not => {
                        self.wide_part(inst.ops[0], 0)?;
                        self.wide_part(inst.ops[0], 1)?;
                        self.out_.emit(Op::I64Or, &[])?;
                        self.out_.emit(Op::I64Eqz, &[])?;
                        self.out_.emit(Op::I64ExtendI32U, &[])?;
                        self.out_.emit(Op::I64Const, &[0])?;
                    }
                    UnaryOp::BitNot => {
                        for part in 0..2 {
                            self.wide_part(inst.ops[0], part)?;
                            self.out_.emit(Op::I64Const, &[u64::MAX])?;
                            self.out_.emit(Op::I64Xor, &[])?;
                        }
                    }
                    UnaryOp::Neg => {
                        self.out_.emit(Op::I64Const, &[0])?;
                        self.wide_part(inst.ops[0], 0)?;
                        self.out_.emit(Op::I64Sub, &[])?;
                        self.out_.emit(Op::I64Const, &[0])?;
                        self.wide_part(inst.ops[0], 1)?;
                        self.out_.emit(Op::I64Sub, &[])?;
                        self.wide_part(inst.ops[0], 0)?;
                        self.out_.emit(Op::I64Eqz, &[])?;
                        self.out_.emit(Op::I32Eqz, &[])?;
                        self.out_.emit(Op::I64ExtendI32U, &[])?;
                        self.out_.emit(Op::I64Sub, &[])?;
                    }
                    _ => {
                        return Err(WasmError::from_literal(
                            b"invalid wide integer unary operation",
                        )?
                        .into());
                    }
                }
                self.store_wide(Value::temp(inst.result))?;
            }
            Opcode::Compare => {
                self.wide_compare(inst)?;
                self.out_.emit(Op::I64ExtendI32U, &[])?;
                self.out_
                    .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
