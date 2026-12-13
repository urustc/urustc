//! Translation of dev/src/wasm/select_assembly.cpp.
use super::{
    asm_model_h::{AL_REGISTER, AO_EXIT_TAG, AO_FLAG, AP_NORETURN},
    lowir_assembly_h::{AssemblyAlternative, AssemblyModule, AssemblyOperand},
    lowir_instruction_h::{Instruction, Literal, Value, kNoId},
    lowir_program_h::FunctionBody,
    lowir_types_h::{ValueKind, is_unsigned, storage_bytes},
    wasm_mir_h::{Error, Op, RelocationKind, WasmError, value_type},
    wasm_selector_h::Selector,
    wasm_source_assembly_h::InlineTemplate,
};
use crate::compat::{byte_string::ByteString, decimal, vector};

struct InlineLocal {
    local: u32,
    owner: u32,
    initialized: bool,
}

impl Default for InlineLocal {
    fn default() -> Self {
        Self {
            local: kNoId,
            owner: kNoId,
            initialized: false,
        }
    }
}

fn local_constraint<'a>(
    assembly: &'a AssemblyModule,
    operand: &AssemblyOperand,
) -> Result<&'a AssemblyAlternative, Error> {
    let base = &operand.base_;
    if base.alternative_count != 1
        || base.input_storage
        || base.flags & (AO_FLAG | AO_EXIT_TAG) != 0
        || storage_bytes(operand.r#type) > 8
    {
        return Err(WasmError::from_literal(
            b"Wasm inline assembly requires one scalar local constraint",
        )?
        .into());
    }
    let alternative = &assembly.alternatives[base.first_alternative as usize];
    if alternative.locations != AL_REGISTER && alternative.matching == kNoId {
        return Err(WasmError::from_literal(
            b"Wasm inline assembly requires register constraints",
        )?
        .into());
    }
    Ok(alternative)
}

fn marker(
    plan: &InlineTemplate,
    operands: &[AssemblyOperand],
    values: &[Value],
    body: &FunctionBody,
) -> Result<ByteString, Error> {
    let mut result = ByteString::from_bytes(plan.directive.as_bytes())?;
    if plan.immediate_operand != kNoId {
        let operand = &operands[plan.immediate_operand as usize];
        if operand.base_.input == kNoId {
            return Err(WasmError::from_literal(
                b"Wasm assembly .ascii requires an integer constant",
            )?
            .into());
        }
        let value = values[operand.base_.input as usize];
        if !value.is(ValueKind::Integer) {
            return Err(WasmError::from_literal(
                b"Wasm assembly .ascii requires an integer constant",
            )?
            .into());
        }
        let bits = body.literals[value.index as usize].low;
        let number = if is_unsigned(operand.r#type.kind()) {
            decimal::unsigned(bits)?
        } else {
            decimal::signed(bits as i64)?
        };
        let first = result
            .as_bytes()
            .iter()
            .position(|&byte| byte == 1)
            .unwrap();
        let length = result.len();
        result.resize(length + number.len() - 1, 0)?;
        let bytes = result.as_mut_bytes();
        bytes.copy_within(first + 1..length, first + number.len());
        bytes[first..first + number.len()].copy_from_slice(number.as_bytes());
    }
    Ok(result)
}

impl Selector<'_> {
    pub(super) fn inline_assembly(&mut self, inst: &Instruction) -> Result<(), Error> {
        let assembly = self.program_.assembly.get().unwrap();
        let definition = &assembly.templates[inst.immediate as usize].base_;
        let plan = &self.module_.source_assembly.unwrap().templates[inst.immediate as usize];
        let first = definition.first_operand as usize;
        let operands = &assembly.operands[first..first + definition.operand_count as usize];
        let arguments = &self.body_.operands[inst.extra_first as usize..];
        if definition.clobber_count != 0 || definition.properties & AP_NORETURN != 0 {
            return Err(WasmError::from_literal(
                b"unsupported Wasm inline assembly clobber or control flow",
            )?
            .into());
        }
        if !plan.directive.is_empty() {
            self.out_
                .assembly_directives
                .append(marker(plan, operands, arguments, self.body_)?.as_bytes())?;
            self.out_.assembly_directives.push_back(b'\n')?;
            return Ok(());
        }
        let mut bindings = Vec::<InlineLocal>::new();
        vector::resize_default(&mut bindings, operands.len())?;
        for (i, operand) in operands.iter().enumerate() {
            let base = &operand.base_;
            if plan.statements.is_empty()
                && (base.input_storage
                    || (base.output == kNoId
                        && (base.alternative_count == 0
                            || assembly.alternatives[base.first_alternative as usize].matching
                                == kNoId)))
            {
                continue;
            }
            let alternative = local_constraint(assembly, operand)?;
            if alternative.matching == kNoId {
                bindings[i].local = self.add_local(value_type(operand.r#type)?)?;
                bindings[i].owner = i as u32;
            } else {
                bindings[i].owner = alternative.matching;
            }
        }
        for (i, operand) in operands.iter().enumerate() {
            let owner = bindings[i].owner as usize;
            let input = operand.base_.input;
            if owner == kNoId as usize || input == kNoId {
                continue;
            }
            let binding = &mut bindings[owner];
            if binding.local == kNoId
                || binding.initialized
                || value_type(operands[owner].r#type)? != value_type(operand.r#type)?
            {
                return Err(
                    WasmError::from_literal(b"incompatible tied Wasm assembly operands")?.into(),
                );
            }
            self.value(arguments[input as usize], operand.r#type)?;
            self.out_.emit(Op::LocalSet, &[binding.local.into()])?;
            binding.initialized = true;
        }
        for statement in &plan.statements {
            let op = statement.op;
            let index = statement.index;
            if op == Op::GlobalGet || op == Op::GlobalSet {
                self.out_.emit(op, &[index.into()])?;
                let symbol = if index == 0 {
                    self.module_.stack_symbol
                } else {
                    self.module_.assembly_global_symbol.wrapping_add(index - 1)
                };
                self.out_
                    .relocate(RelocationKind::GlobalIndex, symbol, 0, 0)?;
            } else if op == Op::LocalGet || op == Op::LocalSet || op == Op::LocalTee {
                let owner = bindings[index as usize].owner as usize;
                let binding = &mut bindings[owner];
                if (op == Op::LocalGet && !binding.initialized)
                    || (op != Op::LocalGet && operands[owner].base_.output == kNoId)
                {
                    return Err(WasmError::from_literal(
                        b"Wasm inline assembly local use conflicts with its operand direction",
                    )?
                    .into());
                }
                self.out_.emit(op, &[binding.local.into()])?;
                binding.initialized = true;
            } else {
                self.out_.emit(op, &[])?;
            }
        }
        for (operand, binding) in operands.iter().zip(&bindings) {
            if operand.base_.output == kNoId || binding.local == kNoId {
                continue;
            }
            if !binding.initialized
                && (!plan.statements.is_empty() || !self.module_.wide_addresses())
            {
                return Err(WasmError::from_literal(
                    b"Wasm inline assembly has an uninitialized output",
                )?
                .into());
            }
            let place = self.memory_access(arguments[operand.base_.output as usize])?;
            if binding.initialized {
                self.out_.emit(Op::LocalGet, &[binding.local.into()])?;
            } else {
                self.constant(Literal { low: 0, high: 0 }, operand.r#type)?;
            }
            self.access(self.memory_op(operand.r#type, true)?, &place)?;
        }
        Ok(())
    }
}
