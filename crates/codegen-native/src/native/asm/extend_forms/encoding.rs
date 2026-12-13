//! Translation of dev/src/native/asm/extend_forms.cpp.
use super::asm_model_h::RegisterBank;
use super::assembler_h::Assembler;
use super::assembly_parser_h::{Instruction, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_forms_h::Form;
use super::native_asm_operands_h::operand_size_prefix;
use super::native_asm_operands_h::{fail, physical, rm};

pub fn encode_extend_form(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
) -> Result<(), Error> {
    if inst.prefix != 0
        || inst.operands.len() != 2
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[0].reg.bank != RegisterBank::Gpr
        || (inst.operands[1].kind != OperandKind::Register
            && inst.operands[1].kind != OperandKind::Memory)
    {
        return fail(
            inst,
            b"extension move requires a destination GPR and register/memory source",
        );
    }
    let destination = &inst.operands[0];
    let source = &inst.operands[1];
    let bits = destination.bits;
    let source_bits = if form.source_bits != 0 {
        form.source_bits
    } else {
        source.bits
    };
    if !matches!(bits, 16 | 32 | 64)
        || (form.bits != 0 && form.bits != bits)
        || (source.bits != 0 && source.bits != source_bits)
        || (source.kind == OperandKind::Register && source.reg.bank != RegisterBank::Gpr)
    {
        return fail(inst, b"invalid extension move register widths");
    }
    let mut opcode = form.opcode;
    if opcode == 0x63 {
        if bits != 64 || source_bits != 32 {
            return fail(inst, b"movsxd source width differs from its encoding");
        }
    } else {
        if !matches!(source_bits, 8 | 16 | 32) || source_bits >= bits {
            return fail(
                inst,
                b"extension move source must have a smaller encodable width",
            );
        }
        if source_bits == 32 {
            if opcode != 0x0fbe || bits != 64 {
                return fail(inst, b"zero-extension from 32 bits has no movzx encoding");
            }
            opcode = 0x63;
        } else {
            opcode = (opcode & !1) + u32::from(source_bits == 16);
        }
    }
    let high = source.kind == OperandKind::Register && source.reg.offset != 0;
    if high && (bits == 64 || destination.reg.number >= 8) {
        return fail(
            inst,
            b"high-byte source cannot be encoded with a REX destination",
        );
    }
    let byte_rex = source.kind == OperandKind::Register
        && source_bits == 8
        && !high
        && source.reg.number >= 4
        && source.reg.number < 8;
    let source = rm(source, inst)?;
    let destination = physical(&destination.reg, inst)?;
    out.op(
        operand_size_prefix(inst, u32::from(bits)),
        bits == 64,
        (opcode, if opcode > 0xff { 2 } else { 1 }),
        u32::from(destination),
        &source,
        (byte_rex, 0),
    )?;
    Ok(())
}
