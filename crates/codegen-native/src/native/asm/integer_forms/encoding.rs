//! Translation of dev/src/native/asm/integer_forms.cpp.
use super::asm_model_h::RegisterBank;
use super::assembler_h::{Assembler, fits_i8, fits_operation};
use super::assembly_parser_h::{Instruction, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_forms_h::{Encoding, Form};
use super::native_asm_operands_h::{byte_rex, fail, operand_size_prefix, physical, rm};
use super::registers_h::RAX;

fn multiply(out: &mut Assembler, inst: &Instruction, bits: u32) -> Result<(), Error> {
    let count = inst.operands.len();
    if count == 0 || count > 3 {
        return fail(inst, b"expected one to three multiply operands");
    }
    let dst = &inst.operands[0];
    if count == 1 {
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (if bits == 8 { 0xf6 } else { 0xf7 }, 1),
            5,
            &rm(dst, inst)?,
            (bits == 8 && byte_rex(inst), 0),
        )?;
        return Ok(());
    }
    if bits == 8 || dst.kind != OperandKind::Register {
        return fail(inst, b"multiply requires a non-byte destination register");
    }
    let immediate = inst.operands[count - 1].kind == OperandKind::Immediate;
    let src = if count == 2 && immediate {
        dst
    } else {
        &inst.operands[1]
    };
    if count == 3 && !immediate {
        return fail(inst, b"third multiply operand must be an immediate");
    }
    if immediate {
        let value = inst.operands[count - 1].immediate as i64;
        if !fits_operation(value, bits / 8) {
            return fail(inst, b"multiply immediate exceeds the encoding");
        }
        let bytes = if fits_i8(value) {
            1
        } else if bits == 16 {
            2
        } else {
            4
        };
        let src = rm(src, inst)?;
        let dst = physical(&dst.reg, inst)?;
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (if bytes == 1 { 0x6b } else { 0x69 }, 1),
            u32::from(dst),
            &src,
            (false, bytes),
        )?;
        out.imm(value, bytes)?;
    } else {
        let src = rm(src, inst)?;
        let dst = physical(&dst.reg, inst)?;
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (0x0faf, 2),
            u32::from(dst),
            &src,
            (false, 0),
        )?;
    }
    Ok(())
}

fn shift(out: &mut Assembler, inst: &Instruction, bits: u32, digit: u32) -> Result<(), Error> {
    if inst.operands.is_empty() || inst.operands.len() > 2 {
        return fail(inst, b"expected a shift target and optional count");
    }
    let dst = &inst.operands[0];
    let count = inst.operands.get(1);
    let immediate = count.is_none_or(|count| count.kind == OperandKind::Immediate);
    let amount = count.map_or(1, |count| count.immediate);
    if immediate && amount > 255 {
        return fail(inst, b"shift immediate exceeds 8 bits");
    }
    if !immediate {
        let count = count.unwrap();
        if count.kind != OperandKind::Register
            || count.reg.bank != RegisterBank::Gpr
            || count.reg.number != 1
            || count.reg.bits != 8
            || count.reg.offset != 0
        {
            return fail(inst, b"variable shift count requires CL");
        }
    }
    let one = immediate && amount == 1;
    let opcode = if immediate {
        if one { 0xd0 } else { 0xc0 }
    } else {
        0xd2
    };
    out.op(
        operand_size_prefix(inst, bits),
        bits == 64,
        (opcode + u32::from(bits != 8), 1),
        digit,
        &rm(dst, inst)?,
        (bits == 8 && byte_rex(inst), u32::from(immediate && !one)),
    )?;
    if immediate && !one {
        out.imm(amount as i64, 1)?;
    }
    Ok(())
}

fn test(out: &mut Assembler, inst: &Instruction, bits: u32) -> Result<(), Error> {
    if inst.operands.len() != 2 {
        return fail(inst, b"test requires two operands");
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    if src.kind == OperandKind::Immediate {
        let value = src.immediate as i64;
        if !fits_operation(value, bits / 8) {
            return fail(inst, b"test immediate exceeds the encoding");
        }
        let bytes = if bits == 64 { 4 } else { bits / 8 };
        if dst.kind == OperandKind::Register && dst.reg.number == 0 && dst.reg.offset == 0 {
            out.op_plus(
                operand_size_prefix(inst, bits),
                bits == 64,
                if bits == 8 { 0xa8 } else { 0xa9 },
                RAX,
            )?;
        } else {
            out.op(
                operand_size_prefix(inst, bits),
                bits == 64,
                (if bits == 8 { 0xf6 } else { 0xf7 }, 1),
                0,
                &rm(dst, inst)?,
                (bits == 8 && byte_rex(inst), bytes),
            )?;
        }
        out.imm(value, bytes)?;
        return Ok(());
    }
    let source_register = src.kind == OperandKind::Register;
    let reg = if source_register { src } else { dst };
    if reg.kind != OperandKind::Register {
        return fail(inst, b"test requires a register or immediate operand");
    }
    let other = rm(if source_register { dst } else { src }, inst)?;
    let reg = physical(&reg.reg, inst)?;
    out.op(
        operand_size_prefix(inst, bits),
        bits == 64,
        (if bits == 8 { 0x84 } else { 0x85 }, 1),
        u32::from(reg),
        &other,
        (bits == 8 && byte_rex(inst), 0),
    )?;
    Ok(())
}

pub fn encode_integer_form(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    bits: u32,
) -> Result<(), Error> {
    if inst.prefix != 0 {
        let lockable = form.encoding == Encoding::Atomic
            || (form.encoding == Encoding::Unary && form.opcode < 4);
        if inst.prefix != 0xf0
            || !lockable
            || inst.operands.is_empty()
            || inst.operands[0].kind != OperandKind::Memory
        {
            return fail(inst, b"invalid prefix for integer instruction");
        }
        out.byte(inst.prefix)?;
    }
    if form.encoding == Encoding::Multiply {
        multiply(out, inst, bits)?;
    } else if form.encoding == Encoding::Shift {
        shift(out, inst, bits, form.opcode)?;
    } else if form.encoding == Encoding::Test {
        test(out, inst, bits)?;
    } else if form.encoding == Encoding::Unary {
        if inst.operands.len() != 1 {
            return fail(inst, b"expected one integer operand");
        }
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (
                if form.opcode < 2 {
                    if bits == 8 { 0xfe } else { 0xff }
                } else if bits == 8 {
                    0xf6
                } else {
                    0xf7
                },
                1,
            ),
            form.opcode,
            &rm(&inst.operands[0], inst)?,
            (bits == 8 && byte_rex(inst), 0),
        )?;
    } else {
        if inst.operands.len() != 2 || inst.operands[1].kind != OperandKind::Register {
            return fail(inst, b"expected integer target and source register");
        }
        let dst = rm(&inst.operands[0], inst)?;
        let src = physical(&inst.operands[1].reg, inst)?;
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (form.opcode + u32::from(bits != 8), 2),
            u32::from(src),
            &dst,
            (bits == 8 && byte_rex(inst), 0),
        )?;
    }
    Ok(())
}
