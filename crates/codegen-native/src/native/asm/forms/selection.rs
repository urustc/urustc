//! Translation of dev/src/native/asm/forms.cpp.
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::native_asm_forms_h::{Encoding as E, Form};
use super::x86_asm_model_h;
use crate::compat::byte_string::{ByteString, StringError};

pub fn branch_condition(mnemonic: &[u8]) -> i32 {
    for branch in x86_asm_model_h::branches {
        if mnemonic == branch.name {
            return i32::from(branch.condition);
        }
    }
    -1
}

fn find(mnemonic: &[u8], operands: &[Operand]) -> Option<&'static Form> {
    for form in x86_asm_model_h::forms() {
        if mnemonic != form.mnemonic {
            continue;
        }
        // Explicit string MOVSD uses two memory operands. Scalar MOVSD uses an XMM operand.
        if form.encoding != E::String
            || mnemonic != b"movsd"
            || operands.is_empty()
            || (operands.len() == 2
                && operands[0].kind == OperandKind::Memory
                && operands[1].kind == OperandKind::Memory)
        {
            return Some(form);
        }
    }
    None
}

pub fn assembly_form(
    inst: &Instruction,
    suffix: &mut u16,
) -> Result<Option<&'static Form>, StringError> {
    let mnemonic = inst.mnemonic.as_bytes();
    *suffix = 0;
    if let Some(form) = find(mnemonic, &inst.operands) {
        return Ok(Some(form));
    }
    if mnemonic.len() < 2 {
        return Ok(None);
    }
    *suffix = match mnemonic[mnemonic.len() - 1] {
        b'b' => 8,
        b'w' => 16,
        b'l' => 32,
        b'q' => 64,
        _ => 0,
    };
    if *suffix == 0 {
        return Ok(None);
    }
    let stem = ByteString::from_bytes(&mnemonic[..mnemonic.len() - 1])?;
    let form = find(stem.as_bytes(), &inst.operands);
    drop(stem);
    Ok(form.filter(|form| {
        form.encoding >= E::Move
            && (form.encoding <= E::Alu
                || (form.encoding >= E::Unary && form.encoding <= E::Atomic)
                || form.encoding == E::Control
                || (form.encoding == E::ControlMemory
                    && (0x0f0100..=0x0f0103).contains(&form.opcode))
                || matches!(
                    form.encoding,
                    E::Port
                        | E::NonTemporalStore
                        | E::DescriptorQuery
                        | E::SystemWord
                        | E::FarBranch
                        | E::SystemRegister
                )
                || (form.encoding >= E::ConditionMove && form.encoding <= E::DoubleShift))
    }))
}
