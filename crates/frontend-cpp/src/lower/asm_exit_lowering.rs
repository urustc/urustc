//! Translation of dev/src/lower/asm_exit_lowering.cpp.
#![forbid(unsafe_code)]
use super::ast_statements_h::AsmStmt;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::Value;
use super::lowir_local_model_h::{BlockKind, SlotKind};
use super::lowir_types_h::{Opcode, Type, TypeKind};
use crate::compat::{node::Must as _, vector};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn asm_exit_arguments(
        &self,
        stmt: &AsmStmt,
        operands: &[super::asm_model_h::Operand],
        types: &mut Vec<Type>,
        values: &mut [Value],
    ) -> Result<Value, EmissionFailure> {
        let ty = Type::scalar(TypeKind::I32);
        let first = stmt.outputs.len().wrapping_add(stmt.inputs.len());
        for i in 0..stmt.labels.len() {
            vector::push(types, ty)?;
            let input = operands[first.wrapping_add(i) as usize].input;
            values[input as usize] = self.integer(ty, u64::from(i.wrapping_add(1)))?.value;
        }
        vector::push(types, ty)?;
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(self.generated_slot(SlotKind::Asm, ty)?);
        let output = operands[first.wrapping_add(stmt.labels.len()) as usize].output;
        values[output as usize] = self.address_of(&result)?;
        Ok(result.storage)
    }

    #[inline(never)]
    pub(super) fn branch_asm_exits(
        &self,
        stmt: &'u AsmStmt,
        selector: Value,
    ) -> Result<(), EmissionFailure> {
        let ty = Type::scalar(TypeKind::I32);
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = selector;
        let selected = self.load(ty, &result)?;
        let end = self.new_block(BlockKind::CondEnd)?;
        let mut blocks = Vec::new();
        let mut cases = Vec::new();
        for i in 0..stmt.labels.len() {
            let block = self.new_block(BlockKind::SwitchCase)?;
            vector::push(&mut blocks, block)?;
            let ordinal = self.integer(ty, u64::from(i.wrapping_add(1)))?.value;
            vector::push(&mut cases, ordinal)?;
            vector::push(&mut cases, Value::block(block))?;
        }
        let mut dispatch = make_instruction(Opcode::Switch, Type::scalar(TypeKind::Void));
        dispatch.ops[0] = selected.value;
        dispatch.ops[1] = Value::block(end);
        dispatch.extra_first = self.builder_.add_operands(&cases)?;
        dispatch.extra_count = cases.len() as u32;
        self.terminate(&dispatch)?;
        for i in 0..stmt.labels.len() {
            self.place(blocks[i as usize])?;
            self.goto_statement(stmt.labels.as_slice()[i as usize].get().must())?;
        }
        self.place(end)
    }
}
