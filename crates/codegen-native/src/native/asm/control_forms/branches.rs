use super::asm_model_h::{Dialect, RegisterBank, kNoId};
use super::assembler_h::{Assembler, fits_i8, fits_operation};
use super::assembly_parser_h::{Instruction, Operand, OperandKind, Relocation};
use super::emitter_cpp::Error;
use super::native_asm_forms_h::{Encoding as E, Form, branch_condition};
use super::native_asm_operands_h::{fail, integer_width, operand_size_prefix, physical, rm};

fn stack_bits(inst: &Instruction) -> u32 {
    if inst.code16gcc {
        32
    } else {
        u32::from(inst.code_bits)
    }
}

fn legacy_width(inst: &Instruction, bits: u32) -> bool {
    inst.code_bits != 64 && matches!(bits, 16 | 32)
}

fn segment_stack(
    out: &mut Assembler,
    inst: &Instruction,
    prefix: u8,
    reg: u8,
    push: bool,
) -> Result<(), Error> {
    if reg >= 6 || (!push && reg == 1) || (inst.code_bits == 64 && reg < 4) {
        return fail(inst, b"segment is unavailable in this stack instruction");
    }
    if prefix != 0 {
        out.byte(prefix)?;
    }
    if reg >= 4 {
        out.byte(0x0f)?;
    }
    out.byte(
        (if reg < 4 {
            0x06 + 8 * reg
        } else {
            0xa0 + 8 * (reg - 4)
        }) + u8::from(!push),
    )?;
    Ok(())
}

fn return_form(
    out: &mut Assembler,
    inst: &Instruction,
    opcode: u8,
    suffix: u32,
) -> Result<(), Error> {
    let far = opcode == 0xcb;
    let bits = if suffix != 0 {
        suffix
    } else if far && inst.code_bits == 64 {
        32
    } else {
        stack_bits(inst)
    };
    if bits != u32::from(inst.code_bits)
        && !legacy_width(inst, bits)
        && !(far && matches!(bits, 16 | 32))
    {
        return fail(
            inst,
            b"return width is invalid for the current assembly mode",
        );
    }
    let prefix = operand_size_prefix(inst, bits);
    if prefix != 0 {
        out.byte(prefix)?;
    } else if far && bits == 64 {
        out.byte(0x48)?;
    }
    if inst.operands.is_empty() {
        out.byte(opcode)?;
    } else if inst.operands.len() == 1
        && inst.operands[0].kind == OperandKind::Immediate
        && inst.operands[0].immediate <= u64::from(u16::MAX)
    {
        out.byte(opcode - 1)?;
        out.imm(inst.operands[0].immediate as i64, 2)?;
    } else {
        return fail(
            inst,
            b"ret expects no operand or an unsigned 16-bit immediate",
        );
    }
    Ok(())
}

fn x87_word(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    if inst.operands.len() != 1 {
        return fail(
            inst,
            b"x87 control or status instruction requires one operand",
        );
    }
    let dst = &inst.operands[0];
    let memory = dst.kind == OperandKind::Memory && matches!(dst.bits, 0 | 16);
    let accumulator = !form.memory_only
        && dst.kind == OperandKind::Register
        && dst.reg.bank == RegisterBank::Gpr
        && dst.reg.number == 0
        && dst.bits == 16;
    if !memory && !accumulator {
        return fail(
            inst,
            b"x87 control or status instruction requires 16-bit memory or an allowed AX destination",
        );
    }
    if form.prefix != 0 {
        out.byte(form.prefix)?;
    }
    if memory {
        out.op(
            0,
            false,
            (form.opcode >> 8, 1),
            form.opcode & 255,
            &rm(dst, inst)?,
            (false, 0),
        )?;
    } else {
        out.byte(0xdf)?;
        out.byte(0xe0)?;
    }
    Ok(())
}

fn x87_register(operand: &Operand) -> bool {
    operand.kind == OperandKind::Register && operand.reg.bank == RegisterBank::X87
}

fn x87_memory_width(inst: &Instruction, form: &Form) -> Result<u16, Error> {
    let memory = &inst.operands[0];
    if memory.kind != OperandKind::Memory
        || (form.bits != 0 && memory.bits != 0 && memory.bits != form.bits)
    {
        return fail(inst, b"invalid x87 memory operand or width");
    }
    Ok(if form.bits != 0 {
        form.bits
    } else {
        memory.bits
    })
}

fn x87_stack(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    let operands = &inst.operands;
    if operands.len() > 1 || (!operands.is_empty() && !x87_register(&operands[0])) {
        return fail(inst, b"x87 stack instruction requires an ST register");
    }
    out.byte((form.opcode >> 8) as u8)?;
    let register = if operands.is_empty() {
        1
    } else {
        operands[0].reg.number
    };
    out.byte(form.opcode as u8 | register)?;
    Ok(())
}

fn x87_transfer(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    if inst.operands.len() != 1 {
        return fail(inst, b"x87 load or store requires one operand");
    }
    let operand = &inst.operands[0];
    if !form.memory_only && x87_register(operand) {
        return x87_stack(out, inst, form);
    }
    let bits = x87_memory_width(inst, form)?;
    if !matches!(bits, 32 | 64 | 80) {
        return fail(
            inst,
            b"x87 load or store requires a 32-, 64- or 80-bit memory operand",
        );
    }
    let store = form.opcode == 0xddd8;
    let opcode = match bits {
        32 => 0xd9,
        64 => 0xdd,
        _ => 0xdb,
    };
    let digit = if bits == 80 {
        if store { 7 } else { 5 }
    } else if store {
        3
    } else {
        0
    };
    out.op(
        0,
        false,
        (opcode, 1),
        digit,
        &rm(operand, inst)?,
        (false, 0),
    )
}

fn x87_binary(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    let operands = &inst.operands;
    if operands.len() == 1 && operands[0].kind == OperandKind::Memory {
        let bits = x87_memory_width(inst, form)?;
        if !matches!(bits, 32 | 64) {
            return fail(inst, b"x87 arithmetic requires 32- or 64-bit memory");
        }
        return out.op(
            0,
            false,
            (if bits == 32 { 0xd8 } else { 0xdc }, 1),
            form.opcode,
            &rm(&operands[0], inst)?,
            (false, 0),
        );
    }
    if form.memory_only
        || operands.is_empty()
        || operands.len() > 2
        || !x87_register(&operands[0])
        || (operands.len() == 2
            && (!x87_register(&operands[1])
                || (operands[0].reg.number != 0 && operands[1].reg.number != 0)))
    {
        return fail(
            inst,
            b"x87 arithmetic requires a stack operand paired with ST(0)",
        );
    }
    let dst = if operands.len() == 1 {
        0
    } else {
        operands[0].reg.number
    };
    let src = operands[operands.len() - 1].reg.number;
    // GNU AT&T uses reversed subtract names for instructions writing ST(i).
    let digit = form.opcode as u8
        + u8::from(dst != 0 && form.opcode == 4 && inst.dialect == Dialect::Intel);
    out.byte(if dst != 0 { 0xdc } else { 0xd8 })?;
    out.byte(0xc0 | (digit << 3) | if dst != 0 { dst } else { src })?;
    Ok(())
}

pub fn encode_control_form(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u32,
) -> Result<(), Error> {
    if inst.prefix != 0 {
        return fail(inst, b"invalid stack-control prefix");
    }
    if matches!(form.opcode, 0xc3 | 0xcb) {
        return return_form(out, inst, form.opcode as u8, suffix);
    }
    if inst.operands.len() != 1 {
        return fail(inst, b"push/pop expects one operand");
    }
    let operand = &inst.operands[0];
    let bits = if suffix != 0 {
        suffix
    } else if operand.bits != 0 {
        u32::from(operand.bits)
    } else {
        stack_bits(inst)
    };
    if (bits != 16 && bits != u32::from(inst.code_bits) && !legacy_width(inst, bits))
        || (operand.bits != 0 && u32::from(operand.bits) != bits)
    {
        return fail(
            inst,
            b"push/pop width is invalid for the current assembly mode",
        );
    }
    let prefix = operand_size_prefix(inst, bits);
    if operand.kind == OperandKind::Symbol
        && form.opcode == 0x50
        && operand.address.relocation == Relocation::Address
    {
        if prefix != 0 {
            out.byte(prefix)?;
        }
        out.byte(0x68)?;
        out.symbol_immediate(
            operand.address.symbol.symbol,
            operand.address.displacement,
            if bits == 16 { 2 } else { 4 },
            bits == 64,
            operand.address.subtrahend,
        )?;
    } else if operand.kind == OperandKind::Register {
        if operand.reg.bank == RegisterBank::Segment {
            return segment_stack(out, inst, prefix, operand.reg.number, form.opcode == 0x50);
        }
        if operand.reg.bank != RegisterBank::Gpr {
            return fail(inst, b"push/pop requires a general-purpose register");
        }
        out.op_plus(
            prefix,
            false,
            form.opcode as u8,
            physical(&operand.reg, inst)?,
        )?;
    } else if operand.kind == OperandKind::Memory {
        let push = form.opcode == 0x50;
        out.op(
            prefix,
            false,
            (if push { 0xff } else { 0x8f }, 1),
            if push { 6 } else { 0 },
            &rm(operand, inst)?,
            (false, 0),
        )?;
    } else if operand.kind == OperandKind::Immediate && form.opcode == 0x50 {
        let value = operand.immediate as i64;
        if !fits_operation(value, bits / 8) {
            return fail(inst, b"push immediate exceeds its signed encoding");
        }
        if prefix != 0 {
            out.byte(prefix)?;
        }
        let small = fits_i8(value);
        out.byte(if small { 0x6a } else { 0x68 })?;
        out.imm(
            value,
            if small {
                1
            } else if bits == 16 {
                2
            } else {
                4
            },
        )?;
    } else {
        return fail(inst, b"invalid push/pop operand");
    }
    Ok(())
}

pub fn encode_system_register_move(
    out: &mut Assembler,
    inst: &Instruction,
    suffix: u16,
) -> Result<bool, Error> {
    let is_system_register = |operand: &Operand| {
        operand.kind == OperandKind::Register
            && matches!(
                operand.reg.bank,
                RegisterBank::Segment | RegisterBank::Control | RegisterBank::Debug
            )
    };
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    let write = is_system_register(dst);
    if !write && !is_system_register(src) {
        return Ok(false);
    }
    let special = if write { dst } else { src };
    let ordinary = if write { src } else { dst };
    if inst.prefix != 0 || is_system_register(ordinary) {
        return fail(inst, b"invalid system-register move");
    }
    if special.reg.bank == RegisterBank::Segment {
        let gp = ordinary.kind == OperandKind::Register
            && ordinary.reg.bank == RegisterBank::Gpr
            && matches!(ordinary.reg.bits, 16 | 32 | 64);
        let memory = ordinary.kind == OperandKind::Memory && matches!(suffix, 0 | 16);
        if (!gp && !memory)
            || (gp && suffix != 0 && suffix != ordinary.reg.bits)
            || (write && special.reg.number == 1)
        {
            return fail(inst, b"invalid segment-register move");
        }
        let prefix = if !write && gp {
            operand_size_prefix(inst, u32::from(ordinary.reg.bits))
        } else {
            0
        };
        out.op(
            prefix,
            false,
            (if write { 0x8e } else { 0x8c }, 1),
            u32::from(special.reg.number),
            &rm(ordinary, inst)?,
            (false, 0),
        )?;
        return Ok(true);
    }
    let register_bits = if inst.code_bits == 64 { 64 } else { 32 };
    if ordinary.kind != OperandKind::Register
        || ordinary.reg.bank != RegisterBank::Gpr
        || ordinary.reg.bits != register_bits
        || (suffix != 0 && suffix != register_bits)
    {
        return fail(
            inst,
            b"control and debug moves require a general register of the current mode's width",
        );
    }
    let opcode =
        0x0f20 + u32::from(special.reg.bank == RegisterBank::Debug) + if write { 2 } else { 0 };
    out.op(
        0,
        false,
        (opcode, 2),
        u32::from(special.reg.number),
        &rm(ordinary, inst)?,
        (false, 0),
    )?;
    Ok(true)
}

fn segment_selector(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u16,
) -> Result<(), Error> {
    let query = form.encoding == E::DescriptorQuery;
    if inst.operands.len() != if query { 2 } else { 1 } {
        return fail(inst, b"incorrect selector operand count");
    }
    let source = &inst.operands[inst.operands.len() - 1];
    let source_bits = source.bits;
    if if source.kind == OperandKind::Register {
        source.reg.bank != RegisterBank::Gpr || !matches!(source_bits, 16 | 32 | 64)
    } else {
        source.kind != OperandKind::Memory || !matches!(source_bits, 0 | 16)
    } {
        return fail(inst, b"invalid selector register or memory width");
    }
    let first = &inst.operands[0];
    let bits = if suffix != 0 {
        suffix
    } else if first.bits != 0 {
        first.bits
    } else {
        16
    };
    if !matches!(bits, 16 | 32 | 64) {
        return fail(inst, b"invalid selector instruction width");
    }
    if query {
        if first.kind != OperandKind::Register
            || first.reg.bank != RegisterBank::Gpr
            || first.bits != bits
        {
            return fail(
                inst,
                b"selector query requires a general register destination",
            );
        }
        let source = rm(source, inst)?;
        let first = physical(&first.reg, inst)?;
        out.op(
            if bits == 16 { 0x66 } else { 0 },
            false,
            (form.opcode, 2),
            u32::from(first),
            &source,
            (false, 0),
        )?;
    } else {
        if (form.bits != 0 && bits != form.bits) || (source_bits != 0 && source_bits != bits) {
            return fail(inst, b"invalid selector instruction width");
        }
        let prefix = if form.bits == 0 && source.kind == OperandKind::Register && bits == 16 {
            0x66
        } else {
            0
        };
        out.op(
            prefix,
            false,
            (form.opcode >> 8, 2),
            form.opcode & 255,
            &rm(source, inst)?,
            (false, 0),
        )?;
    }
    Ok(())
}

pub fn encode_system_form(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u16,
) -> Result<(), Error> {
    if inst.prefix != 0 {
        return fail(inst, b"invalid system instruction prefix");
    }
    if matches!(form.encoding, E::SystemWord | E::DescriptorQuery) {
        return segment_selector(out, inst, form, suffix);
    }
    if form.encoding == E::X87Word {
        return x87_word(out, inst, form);
    }
    if form.encoding == E::X87Integer {
        if inst.operands.len() != 1 {
            return fail(inst, b"x87 integer transfer requires one memory operand");
        }
        let (opcode, digit) = match (x87_memory_width(inst, form)?, form.opcode) {
            (16, digit) => (0xdf, digit),
            (32, digit) => (0xdb, digit),
            (64, 0) => (0xdf, 5),
            (64, 1) => (0xdd, 1),
            _ => {
                return fail(
                    inst,
                    b"x87 integer transfer requires 16-, 32- or 64-bit memory",
                );
            }
        };
        return out.op(
            0,
            false,
            (opcode, 1),
            digit,
            &rm(&inst.operands[0], inst)?,
            (false, 0),
        );
    }
    if form.encoding == E::X87ComparePop {
        let source = match inst.operands.as_slice() {
            [source] => source,
            [top, source] if x87_register(top) && top.reg.number == 0 => source,
            _ => {
                return fail(
                    inst,
                    b"x87 compare/pop requires ST(0) and an x87 stack source",
                );
            }
        };
        if !x87_register(source) {
            return fail(inst, b"x87 compare/pop requires an x87 stack source");
        }
        out.byte((form.opcode >> 8) as u8)?;
        out.byte(form.opcode as u8 | source.reg.number)?;
        return Ok(());
    }
    if form.encoding == E::X87Transfer {
        return x87_transfer(out, inst, form);
    }
    if form.encoding == E::X87Stack {
        return x87_stack(out, inst, form);
    }
    if form.encoding == E::X87Binary {
        return x87_binary(out, inst, form);
    }
    if form.encoding == E::X87StackPop {
        let operands = &inst.operands;
        if operands.len() != 2
            || !x87_register(&operands[0])
            || !x87_register(&operands[1])
            || operands[1].reg.number != 0
        {
            return fail(
                inst,
                b"x87 arithmetic/pop requires an x87 stack destination and ST(0) source",
            );
        }
        // Intel and AT&T reverse the sub/div pop mnemonics only.
        let reverse = inst.dialect == Dialect::Intel && form.opcode >= 0xe0;
        let opcode = form.opcode as u8 ^ if reverse { 8 } else { 0 };
        out.byte(0xde)?;
        out.byte(opcode | operands[0].reg.number)?;
        return Ok(());
    }
    if form.encoding == E::SystemRegister {
        if inst.operands.len() != 1 || inst.operands[0].kind != OperandKind::Register {
            return fail(inst, b"system instruction requires a general register");
        }
        let required = if form.bits == 64 && inst.code_bits != 64 {
            32
        } else {
            form.bits
        };
        let bits = integer_width(inst, if suffix != 0 { suffix } else { required }, 5)?;
        if (required != 0 && bits != u32::from(required))
            || (bits != 32 && bits != 64 && (bits != 16 || form.prefix != 0))
        {
            return fail(inst, b"invalid system instruction register width");
        }
        out.op(
            if bits == 16 { 0x66 } else { form.prefix },
            form.bits == 0 && bits == 64,
            (form.opcode >> 8, 2),
            form.opcode & 255,
            &rm(&inst.operands[0], inst)?,
            (false, 0),
        )?;
        return Ok(());
    }
    if form.encoding == E::InvalidateContext {
        if inst.operands.len() != 2
            || inst.operands[0].kind != OperandKind::Register
            || inst.operands[0].reg.bank != RegisterBank::Gpr
            || inst.operands[0].bits != u16::from(inst.code_bits)
            || inst.operands[1].kind != OperandKind::Memory
            || !matches!(inst.operands[1].bits, 0 | 128)
        {
            return fail(
                inst,
                b"context invalidation requires a mode-width general register and 128-bit memory",
            );
        }
        let memory = rm(&inst.operands[1], inst)?;
        let reg = physical(&inst.operands[0].reg, inst)?;
        out.op(
            form.prefix,
            false,
            (form.opcode, 3),
            u32::from(reg),
            &memory,
            (false, 0),
        )?;
        return Ok(());
    }
    if form.encoding == E::ControlMemory {
        if inst.operands.len() != 1 || inst.operands[0].kind != OperandKind::Memory {
            return fail(inst, b"expected one memory operand");
        }
        if suffix != 0
            && suffix != u16::from(inst.code_bits)
            && !legacy_width(inst, u32::from(suffix))
        {
            return fail(
                inst,
                b"descriptor operand width is unavailable in this code mode",
            );
        }
        let opcode = form.opcode >> 8;
        let prefix = operand_size_prefix(inst, u32::from(suffix));
        out.op(
            if prefix == 0 { form.prefix } else { prefix },
            form.bits == 64,
            (opcode, if opcode <= 255 { 1 } else { 2 }),
            form.opcode & 255,
            &rm(&inst.operands[0], inst)?,
            (false, 0),
        )?;
        return Ok(());
    }
    if form.encoding == E::NonTemporalStore {
        if inst.operands.len() != 2
            || inst.operands[0].kind != OperandKind::Memory
            || inst.operands[1].kind != OperandKind::Register
        {
            return fail(
                inst,
                b"non-temporal integer store requires a register and a memory operand",
            );
        }
        let bits = integer_width(inst, suffix, 5)?;
        if bits != 32 && bits != 64 {
            return fail(
                inst,
                b"non-temporal integer store requires a 32-bit or 64-bit operand",
            );
        }
        let dst = rm(&inst.operands[0], inst)?;
        let src = physical(&inst.operands[1].reg, inst)?;
        out.op(
            0,
            bits == 64,
            (form.opcode, 2),
            u32::from(src),
            &dst,
            (false, 0),
        )?;
        return Ok(());
    }
    if inst.operands.len() != 2 {
        return fail(inst, b"port I/O requires an accumulator and a port");
    }
    let write = form.opcode == 0xe6;
    let accumulator = &inst.operands[usize::from(write)];
    let port = &inst.operands[usize::from(!write)];
    let bits = if suffix != 0 {
        suffix
    } else {
        accumulator.reg.bits
    };
    if accumulator.kind != OperandKind::Register
        || accumulator.reg.bank != RegisterBank::Gpr
        || accumulator.reg.number != 0
        || accumulator.reg.offset != 0
        || accumulator.reg.bits != bits
        || !matches!(bits, 8 | 16 | 32)
    {
        return fail(inst, b"port I/O requires AL, AX or EAX");
    }
    let immediate = port.kind == OperandKind::Immediate && port.immediate <= 255;
    if !immediate
        && (port.kind != OperandKind::Register
            || port.reg.bank != RegisterBank::Gpr
            || port.reg.number != 2
            || port.reg.bits != 16
            || port.reg.offset != 0)
    {
        return fail(inst, b"port I/O requires DX or an unsigned byte port");
    }
    let prefix = operand_size_prefix(inst, u32::from(bits));
    if prefix != 0 {
        out.byte(prefix)?;
    }
    out.byte(form.opcode as u8 + if immediate { 0 } else { 8 } + u8::from(bits != 8))?;
    if immediate {
        out.byte(port.immediate as u8)?;
    }
    Ok(())
}

pub fn encode_far_branch(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    suffix: u16,
) -> Result<(), Error> {
    let bits = if suffix != 0 {
        u32::from(suffix)
    } else if inst.code_bits == 16 {
        16
    } else {
        32
    };
    if inst.prefix != 0 || (bits != 16 && bits != 32 && (bits != 64 || inst.code_bits != 64)) {
        return fail(inst, b"invalid far branch width or prefix");
    }
    let call = form.opcode == 0x9a;
    if inst.operands.len() == 1 && inst.operands[0].kind == OperandKind::Memory {
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (0xff, 1),
            if call { 3 } else { 5 },
            &rm(&inst.operands[0], inst)?,
            (false, 0),
        )?;
        return Ok(());
    }
    if inst.code_bits == 64
        || inst.operands.len() != 2
        || inst.operands[1].kind != OperandKind::Immediate
        || inst.operands[1].immediate > u64::from(u16::MAX)
    {
        return fail(
            inst,
            b"far branch requires a memory pointer, or a segment and offset in legacy code",
        );
    }
    let address = &inst.operands[0];
    let prefix = operand_size_prefix(inst, bits);
    if prefix != 0 {
        out.byte(prefix)?;
    }
    out.byte(form.opcode as u8)?;
    if address.kind == OperandKind::Symbol && address.address.relocation == Relocation::Address {
        out.symbol_immediate(
            address.address.symbol.symbol,
            address.address.displacement,
            (bits / 8) as u8,
            false,
            address.address.subtrahend,
        )?;
    } else if address.kind == OperandKind::Immediate
        && fits_operation(address.immediate as i64, bits / 8)
    {
        out.imm(address.immediate as i64, bits / 8)?;
    } else {
        return fail(inst, b"invalid far branch offset");
    }
    out.imm(inst.operands[1].immediate as i64, 2)?;
    Ok(())
}

pub fn encode_assembly_branch(
    out: &mut Assembler,
    inst: &Instruction,
    labels: &[u32],
) -> Result<bool, Error> {
    let mnemonic = inst.mnemonic.as_bytes();
    let condition = branch_condition(mnemonic);
    let call = matches!(mnemonic, b"call" | b"callq" | b"calll" | b"callw");
    let jump = matches!(mnemonic, b"jmp" | b"jmpq" | b"jmpl" | b"jmpw");
    let loop_opcode = match mnemonic {
        b"loop" => 0xe2,
        b"loope" | b"loopz" => 0xe1,
        b"loopne" | b"loopnz" => 0xe0,
        _ => 0,
    };
    if !call && !jump && condition < 0 && loop_opcode == 0 {
        return Ok(false);
    }
    if inst.prefix != 0 || inst.operands.len() != 1 {
        return fail(inst, b"expected one branch target matching the code mode");
    }
    let target = &inst.operands[0];
    let indirect = matches!(target.kind, OperandKind::Register | OperandKind::Memory);
    let mut bits = if call {
        stack_bits(inst)
    } else {
        u32::from(inst.code_bits)
    };
    if (call && mnemonic.len() == 5) || (jump && mnemonic.len() == 4) {
        bits = match mnemonic.last() {
            Some(b'q') => 64,
            Some(b'l') => 32,
            _ => 16,
        };
    } else if indirect && target.bits != 0 {
        bits = u32::from(target.bits);
    }
    if (bits != u32::from(inst.code_bits) && !legacy_width(inst, bits))
        || (indirect && target.bits != 0 && u32::from(target.bits) != bits)
    {
        return fail(inst, b"branch target width does not match the code mode");
    }
    if loop_opcode != 0 {
        if target.kind != OperandKind::Label {
            return fail(
                inst,
                b"loop requires a local label within its signed byte displacement",
            );
        }
        out.branch_short(loop_opcode, labels[target.label as usize])?;
        return Ok(true);
    }
    let prefix = operand_size_prefix(inst, bits);
    if indirect {
        if condition >= 0 {
            return fail(
                inst,
                b"conditional branch requires a direct label or symbol",
            );
        }
        out.op(
            prefix,
            false,
            (0xff, 1),
            if call { 2 } else { 4 },
            &rm(target, inst)?,
            (false, 0),
        )?;
        return Ok(true);
    }
    if prefix != 0 {
        out.byte(prefix)?;
    }
    if condition >= 0 {
        out.byte(0x0f)?;
    }
    out.byte(if condition >= 0 {
        0x80 + condition as u8
    } else if call {
        0xe8
    } else {
        0xe9
    })?;
    let bytes = if bits == 16 { 2 } else { 4 };
    if target.kind == OperandKind::Label {
        out.relative_label(labels[target.label as usize], bytes)?;
    } else if target.kind == OperandKind::Symbol
        && matches!(
            target.address.relocation,
            Relocation::Address | Relocation::Plt
        )
    {
        if target.address.subtrahend != kNoId {
            return fail(inst, b"direct branch does not support a symbol difference");
        }
        out.relative_symbol(target.address.symbol.symbol, bytes)?;
        out.fixups().last_mut().unwrap().addend = target.address.displacement;
    } else {
        return fail(inst, b"invalid direct or indirect branch target");
    }
    Ok(true)
}
