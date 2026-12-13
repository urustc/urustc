//! Translation of dev/src/native/asm/exits.cpp.
use super::{
    allocation_cpp::Error,
    asm_model_h::{AL_LABEL, kNoId},
    assembly_module_text_h::{ModuleError, ModuleErrorKind},
    assembly_parser_h::{Instruction, Operand, OperandKind},
    backend_error_h::BackendError,
    lowir_assembly_h::AssemblyTemplate,
    native_asm_binding_h::AssemblyPlan,
};
use crate::compat::vector;

fn tag(instructions: &mut Vec<Instruction>, value: u32) -> Result<(), ModuleError> {
    let mut inst = Instruction::default();
    inst.is_exit = true;
    inst.exit_tag = value;
    vector::push_with(instructions, || inst.copy())
}

fn jump(instructions: &mut Vec<Instruction>) -> Result<(), ModuleError> {
    let mut inst = Instruction::default();
    inst.mnemonic.assign(b"jmp")?;
    let mut target = Operand::default();
    target.kind = OperandKind::Label;
    vector::push_with(&mut inst.operands, || target.copy())?;
    vector::push_with(instructions, || inst.copy())
}

fn label(instructions: &mut Vec<Instruction>) -> Result<(), ModuleError> {
    let mut inst = Instruction::default();
    inst.label = true;
    vector::push_with(instructions, || inst.copy())
}

pub fn append_assembly_exits(
    plan: &mut AssemblyPlan,
    definition: &AssemblyTemplate,
) -> Result<Vec<u32>, Error> {
    if plan.exit_operand == kNoId {
        return Ok(Vec::new());
    }
    let instructions = &mut plan.instructions;
    let mut targets = Vec::new();
    vector::assign(&mut targets, definition.base_.operand_count as usize, kNoId)?;
    let mut joins = Vec::new();
    tag(instructions, 0).map_err(plan_error)?;
    vector::push(&mut joins, instructions.len() as u32)?;
    jump(instructions).map_err(plan_error)?;
    for (i, target) in targets.iter_mut().enumerate() {
        if plan.base_.locations[i] == AL_LABEL {
            *target = instructions.len() as u32;
            label(instructions).map_err(plan_error)?;
            tag(instructions, plan.base_.constants[i].low as u32).map_err(plan_error)?;
            vector::push(&mut joins, instructions.len() as u32)?;
            jump(instructions).map_err(plan_error)?;
        }
    }
    let end = instructions.len() as u32;
    label(instructions).map_err(plan_error)?;
    for &join in &joins {
        instructions[join as usize].operands[0].label = end;
    }
    for inst in instructions {
        for operand in &mut inst.operands {
            if operand.external_label {
                if operand.label as usize >= targets.len()
                    || targets[operand.label as usize] == kNoId
                {
                    return Err(BackendError::from_cstr(
                        c"invalid outgoing assembly label reference",
                    )?
                    .into());
                }
                operand.label = targets[operand.label as usize];
                operand.external_label = false;
            }
        }
    }
    Ok(targets)
}

fn plan_error(error: ModuleError) -> Error {
    match error.into_kind() {
        ModuleErrorKind::Allocation(error) => error.into(),
        ModuleErrorKind::String(error) => error.into(),
        ModuleErrorKind::Native(error) => error,
        ModuleErrorKind::Assembly(_) => unreachable!("copy construction cannot reject assembly"),
    }
}
