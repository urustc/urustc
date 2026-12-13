//! Translation of dev/src/native/asm/bit_forms.cpp.
use super::assembler_h::{Assembler, fits_operation};
use super::assembly_parser_h::{Instruction, OperandKind, Relocation};
use super::emitter_cpp::Error;
use super::native_asm_forms_h::{Encoding, Form};
use super::native_asm_operands_h::{byte_rex, fail, integer_width, physical, rm};

fn wide_atomic(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u32,
) -> Result<(), Error> {
    if suffix != 0
        || inst.operands.len() != 1
        || inst.operands[0].kind != OperandKind::Memory
        || (inst.operands[0].bits != 0 && inst.operands[0].bits != form.bits)
    {
        return fail(
            inst,
            b"wide compare/exchange requires its fixed-width memory operand",
        );
    }
    out.op(
        0,
        form.bits == 128,
        (form.opcode, 2),
        1,
        &rm(&inst.operands[0], inst)?,
        (false, 0),
    )?;
    Ok(())
}

fn bit_test(out: &mut Assembler, inst: &Instruction, form: &Form, bits: u32) -> Result<(), Error> {
    if inst.operands.len() != 2 {
        return fail(inst, b"bit test/update requires a target and bit index");
    }
    let target = &inst.operands[0];
    let index = &inst.operands[1];
    let prefix = if bits == 16 { 0x66 } else { 0 };
    if index.kind == OperandKind::Symbol && index.address.relocation == Relocation::Address {
        out.op(
            prefix,
            bits == 64,
            (0x0fba, 2),
            form.opcode,
            &rm(target, inst)?,
            (false, 1),
        )?;
        out.symbol_immediate(
            index.address.symbol.symbol,
            index.address.displacement,
            1,
            false,
            index.address.subtrahend,
        )?;
    } else if index.kind == OperandKind::Immediate {
        let value = index.immediate as i64;
        if !fits_operation(value, 1) {
            return fail(inst, b"bit index immediate exceeds eight bits");
        }
        out.op(
            prefix,
            bits == 64,
            (0x0fba, 2),
            form.opcode,
            &rm(target, inst)?,
            (false, 1),
        )?;
        out.imm(value, 1)?;
    } else if index.kind == OperandKind::Register {
        let target = rm(target, inst)?;
        let index = physical(&index.reg, inst)?;
        out.op(
            prefix,
            bits == 64,
            (0x0fa3 + (form.opcode - 4) * 8, 2),
            u32::from(index),
            &target,
            (false, 0),
        )?;
    } else {
        return fail(inst, b"bit index requires a register or immediate");
    }
    Ok(())
}

fn double_shift(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    bits: u32,
) -> Result<(), Error> {
    if inst.operands.len() != 3 || inst.operands[1].kind != OperandKind::Register {
        return fail(
            inst,
            b"double shift requires target, source register and count",
        );
    }
    let count = &inst.operands[2];
    let immediate = count.kind == OperandKind::Immediate;
    if if immediate {
        !fits_operation(count.immediate as i64, 1)
    } else {
        count.kind != OperandKind::Register
            || count.reg.number != 1
            || count.bits != 8
            || count.reg.offset != 0
    } {
        return fail(
            inst,
            b"double shift count requires an eight-bit immediate or CL",
        );
    }
    let target = rm(&inst.operands[0], inst)?;
    let source = physical(&inst.operands[1].reg, inst)?;
    out.op(
        if bits == 16 { 0x66 } else { 0 },
        bits == 64,
        (form.opcode + u32::from(!immediate), 2),
        u32::from(source),
        &target,
        (false, u32::from(immediate)),
    )?;
    if immediate {
        out.imm(count.immediate as i64, 1)?;
    }
    Ok(())
}

pub fn encode_bit_form(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u32,
) -> Result<(), Error> {
    let lockable = form.encoding == Encoding::WideAtomic
        || (form.encoding == Encoding::BitTest && form.opcode != 4);
    if inst.prefix != 0 {
        if inst.prefix != 0xf0
            || !lockable
            || inst.operands.is_empty()
            || inst.operands[0].kind != OperandKind::Memory
        {
            return fail(inst, b"invalid prefix for conditional/bit instruction");
        }
        out.byte(inst.prefix)?;
    }
    if form.encoding == Encoding::WideAtomic {
        return wide_atomic(out, inst, form, suffix);
    }
    let bits = integer_width(
        inst,
        if suffix != 0 {
            suffix as u16
        } else {
            form.bits
        },
        if form.encoding == Encoding::DoubleShift {
            2
        } else {
            5
        },
    )?;
    if form.encoding == Encoding::ConditionSet {
        if bits != 8 || inst.operands.len() != 1 {
            return fail(inst, b"setcc requires one byte register or memory operand");
        }
        out.op(
            0,
            false,
            (form.opcode, 2),
            0,
            &rm(&inst.operands[0], inst)?,
            (byte_rex(inst), 0),
        )?;
        return Ok(());
    }
    if bits == 8 {
        return fail(inst, b"instruction requires a 16, 32 or 64-bit operand");
    }
    if form.encoding == Encoding::BitTest {
        return bit_test(out, inst, form, bits);
    }
    if form.encoding == Encoding::DoubleShift {
        return double_shift(out, inst, form, bits);
    }
    if form.encoding == Encoding::BitSwap {
        if bits == 16 || inst.operands.len() != 1 || inst.operands[0].kind != OperandKind::Register
        {
            return fail(inst, b"bswap requires one 32 or 64-bit register");
        }
        out.bswap(physical(&inst.operands[0].reg, inst)?, bits == 64)?;
        return Ok(());
    }
    if inst.operands.len() != 2
        || inst.operands[0].kind != OperandKind::Register
        || (inst.operands[1].kind != OperandKind::Register
            && inst.operands[1].kind != OperandKind::Memory)
    {
        return fail(
            inst,
            b"instruction requires a destination register and register/memory source",
        );
    }
    if bits == 16 && form.prefix != 0 {
        out.byte(0x66)?;
    }
    let source = rm(&inst.operands[1], inst)?;
    let destination = physical(&inst.operands[0].reg, inst)?;
    out.op(
        if form.prefix != 0 {
            form.prefix
        } else if bits == 16 {
            0x66
        } else {
            0
        },
        bits == 64,
        (form.opcode, 2),
        u32::from(destination),
        &source,
        (false, 0),
    )?;
    Ok(())
}
