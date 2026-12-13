//! Translation of dev/src/wasm/select_wide_arithmetic.cpp.
use super::{
    lowir_instruction_h::{Instruction, Value},
    lowir_types_h::{BinaryOp, ComparePredicate},
    wasm_mir_h::{Error, Op, WasmError},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    pub(super) fn wide_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let operation = BinaryOp(inst.sub);
        if matches!(operation, BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr) {
            return self.wide_shift(inst);
        }
        let op = match operation {
            BinaryOp::Add => Op::I64Add,
            BinaryOp::Sub => Op::I64Sub,
            BinaryOp::And => Op::I64And,
            BinaryOp::Or => Op::I64Or,
            BinaryOp::Xor => Op::I64Xor,
            _ => {
                return Err(WasmError::from_literal(
                    b"wide integer operation requires runtime legalization",
                )?
                .into());
            }
        };
        for part in 0..2 {
            self.wide_part(inst.ops[0], part)?;
            self.wide_part(inst.ops[1], part)?;
            self.out_.emit(op, &[])?;
            if part == 1 && matches!(operation, BinaryOp::Add | BinaryOp::Sub) {
                if operation == BinaryOp::Add {
                    self.wide_part(inst.ops[0], 0)?;
                    self.wide_part(inst.ops[1], 0)?;
                    self.out_.emit(Op::I64Add, &[])?;
                    self.wide_part(inst.ops[0], 0)?;
                } else {
                    self.wide_part(inst.ops[0], 0)?;
                    self.wide_part(inst.ops[1], 0)?;
                }
                self.out_.emit(Op::I64LtU, &[])?;
                self.out_.emit(Op::I64ExtendI32U, &[])?;
                self.out_.emit(op, &[])?;
            }
        }
        self.store_wide(Value::temp(inst.result))
    }

    pub(super) fn wide_compare(&mut self, inst: &Instruction) -> Result<(), Error> {
        let predicate = ComparePredicate(inst.sub);
        if matches!(predicate, ComparePredicate::Eq | ComparePredicate::Ne) {
            for part in 0..2 {
                self.wide_part(inst.ops[0], part)?;
                self.wide_part(inst.ops[1], part)?;
                self.out_.emit(
                    if predicate == ComparePredicate::Eq {
                        Op::I64Eq
                    } else {
                        Op::I64Ne
                    },
                    &[],
                )?;
            }
            self.out_.emit(
                if predicate == ComparePredicate::Eq {
                    Op::I32And
                } else {
                    Op::I32Or
                },
                &[],
            )?;
            return Ok(());
        }
        let (high, low) = match predicate {
            ComparePredicate::Lt => (Op::I64LtS, Op::I64LtU),
            ComparePredicate::Le => (Op::I64LtS, Op::I64LeU),
            ComparePredicate::Gt => (Op::I64GtS, Op::I64GtU),
            ComparePredicate::Ge => (Op::I64GtS, Op::I64GeU),
            ComparePredicate::Ult => (Op::I64LtU, Op::I64LtU),
            ComparePredicate::Ule => (Op::I64LtU, Op::I64LeU),
            ComparePredicate::Ugt => (Op::I64GtU, Op::I64GtU),
            ComparePredicate::Uge => (Op::I64GtU, Op::I64GeU),
            _ => return Err(WasmError::from_literal(b"invalid wide integer predicate")?.into()),
        };
        self.wide_part(inst.ops[0], 1)?;
        self.wide_part(inst.ops[1], 1)?;
        self.out_.emit(high, &[])?;
        self.wide_part(inst.ops[0], 1)?;
        self.wide_part(inst.ops[1], 1)?;
        self.out_.emit(Op::I64Eq, &[])?;
        self.wide_part(inst.ops[0], 0)?;
        self.wide_part(inst.ops[1], 0)?;
        self.out_.emit(low, &[])?;
        self.out_.emit(Op::I32And, &[])?;
        self.out_.emit(Op::I32Or, &[])?;
        Ok(())
    }
}
