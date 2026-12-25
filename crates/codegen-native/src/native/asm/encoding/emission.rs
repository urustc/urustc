use super::asm_model_h::{RegisterBank, kNoId};
use super::assembler_h::{Assembler, FixupKind, RM, fits_i8, fits_i32, fits_operation, kNoLabel};
use super::assembly_module_text_h::ModuleErrorKind;
use super::assembly_parser_h::{Instruction, Operand, OperandKind, Relocation};
use super::emitter_cpp::Error;
use super::native_asm_bit_forms_h::encode_bit_form;
use super::native_asm_control_forms_h::{
    encode_assembly_branch, encode_control_form, encode_far_branch, encode_system_form,
    encode_system_register_move,
};
use super::native_asm_evex_forms_h::encode_evex_form;
use super::native_asm_extend_forms_h::encode_extend_form;
use super::native_asm_forms_h::{Encoding, Form, assembly_form};
use super::native_asm_integer_forms_h::encode_integer_form;
use super::native_asm_mask_forms_h::encode_mask_form;
use super::native_asm_operands_h::{
    byte_rex, fail, integer_width, operand_size_prefix, physical, rm,
};
use super::native_asm_vex_forms_h::{encode_bmi_form, encode_vex_form};
use crate::compat::vector;

fn symbol_immediate(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
    bits: u32,
) -> Result<(), Error> {
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    if src.address.relocation != Relocation::Address
        || !matches!(form.encoding, Encoding::Move | Encoding::Alu)
    {
        return fail(inst, b"this instruction cannot encode a symbol immediate");
    }
    let prefix = operand_size_prefix(inst, bits);
    let wide = bits == 64;
    let byte_regs = bits == 8 && byte_rex(inst);
    let mut bytes = if wide { 4 } else { bits / 8 };
    if form.encoding == Encoding::Move && dst.kind == OperandKind::Register {
        let reg = physical(&dst.reg, inst)?;
        if byte_regs && (4..8).contains(&reg) {
            out.byte(0x40)?;
        }
        out.op_plus(prefix, wide, if bits == 8 { 0xb0 } else { 0xb8 }, reg)?;
        bytes = bits / 8;
    } else {
        let is_move = form.encoding == Encoding::Move;
        let opcode = (if is_move { 0xc6 } else { 0x80 }) + u32::from(bits != 8);
        out.op(
            prefix,
            wide,
            (opcode, 1),
            if is_move { 0 } else { form.opcode },
            &rm(dst, inst)?,
            (byte_regs, bytes),
        )?;
    }
    out.symbol_immediate(
        src.address.symbol.symbol,
        src.address.displacement,
        bytes as u8,
        wide && bytes == 4,
        src.address.subtrahend,
    )?;
    Ok(())
}

fn integer(out: &mut Assembler, inst: &Instruction, form: &Form, suffix: u16) -> Result<(), Error> {
    if inst.operands.len() != 2 {
        return fail(inst, b"expected two operands");
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    if form.encoding == Encoding::Move && encode_system_register_move(out, inst, suffix)? {
        return Ok(());
    }
    let bits = integer_width(inst, suffix, 5)?;
    if form.bits != 0
        && (bits != u32::from(form.bits)
            || dst.kind != OperandKind::Register
            || (src.kind != OperandKind::Immediate && src.kind != OperandKind::Symbol))
    {
        return fail(
            inst,
            b"this absolute move form requires a 64-bit register and immediate",
        );
    }
    let bytes = bits / 8;
    let prefix = operand_size_prefix(inst, bits);
    let byte_regs = bits == 8 && byte_rex(inst);
    let wide = bits == 64;
    if (dst.kind != OperandKind::Register && dst.kind != OperandKind::Memory)
        || (dst.kind == OperandKind::Memory && src.kind == OperandKind::Memory)
    {
        return fail(inst, b"invalid integer destination or two memory operands");
    }
    if src.kind == OperandKind::Symbol {
        return symbol_immediate(out, inst, form, bits);
    }
    if form.encoding == Encoding::Move {
        if src.kind == OperandKind::Immediate {
            let value = src.immediate as i64;
            if dst.kind == OperandKind::Register {
                if bits != 64 && !fits_operation(value, bytes) {
                    return fail(inst, b"immediate exceeds the destination width");
                }
                let reg = physical(&dst.reg, inst)?;
                if wide && form.bits == 0 && fits_i32(value) {
                    out.op(0, true, (0xc7, 1), 0, &RM::r(reg), (false, 4))?;
                    out.imm(value, 4)?;
                    return Ok(());
                }
                // Byte B0+r needs the same low-byte REX rule as ModRM.
                if byte_regs && (4..8).contains(&reg) {
                    out.byte(0x40)?;
                }
                out.op_plus(prefix, wide, if bits == 8 { 0xb0 } else { 0xb8 }, reg)?;
                out.imm(value, bytes)?;
            } else {
                if !fits_operation(value, bytes) {
                    return fail(inst, b"immediate exceeds the memory form's encoding");
                }
                let immediate = if bits == 64 { 4 } else { bytes };
                out.op(
                    prefix,
                    wide,
                    (if bits == 8 { 0xc6 } else { 0xc7 }, 1),
                    0,
                    &rm(dst, inst)?,
                    (false, immediate),
                )?;
                out.imm(value, immediate)?;
            }
        } else if dst.kind == OperandKind::Register && src.kind != OperandKind::Register {
            let src = rm(src, inst)?;
            let dst = physical(&dst.reg, inst)?;
            out.op(
                prefix,
                wide,
                (if bits == 8 { 0x8a } else { 0x8b }, 1),
                u32::from(dst),
                &src,
                (byte_regs, 0),
            )?;
        } else {
            let dst = rm(dst, inst)?;
            let src = physical(&src.reg, inst)?;
            out.op(
                prefix,
                wide,
                (if bits == 8 { 0x88 } else { 0x89 }, 1),
                u32::from(src),
                &dst,
                (byte_regs, 0),
            )?;
        }
    } else if form.encoding == Encoding::Lea {
        if bits == 8 || dst.kind != OperandKind::Register || src.kind != OperandKind::Memory {
            return fail(inst, b"lea requires a non-byte register and memory address");
        }
        let src = rm(src, inst)?;
        let dst = physical(&dst.reg, inst)?;
        out.op(prefix, wide, (0x8d, 1), u32::from(dst), &src, (false, 0))?;
    } else if form.encoding == Encoding::Exchange {
        if src.kind == OperandKind::Immediate
            || (dst.kind != OperandKind::Register && src.kind != OperandKind::Register)
        {
            return fail(inst, b"xchg requires a register operand");
        }
        let dst_reg = dst.kind == OperandKind::Register;
        let other = rm(if dst_reg { src } else { dst }, inst)?;
        let reg = physical(if dst_reg { &dst.reg } else { &src.reg }, inst)?;
        out.op(
            prefix,
            wide,
            (if bits == 8 { 0x86 } else { 0x87 }, 1),
            u32::from(reg),
            &other,
            (byte_regs, 0),
        )?;
    } else {
        let digit = form.opcode;
        if src.kind == OperandKind::Immediate {
            let value = src.immediate as i64;
            let bitwise = matches!(digit, 1 | 4 | 6);
            let extended_mask =
                bits < 64 && bitwise && (src.immediate >> bits) == (u64::MAX >> bits);
            if !fits_operation(value, bytes) && !extended_mask {
                return fail(inst, b"ALU immediate exceeds the instruction encoding");
            }
            let small = bits != 8 && fits_i8(value);
            let immediate = if small || bits == 8 {
                1
            } else if bits == 64 {
                4
            } else {
                bytes
            };
            out.op(
                prefix,
                wide,
                (
                    if bits == 8 {
                        0x80
                    } else if small {
                        0x83
                    } else {
                        0x81
                    },
                    1,
                ),
                digit,
                &rm(dst, inst)?,
                (byte_regs, immediate),
            )?;
            out.imm(value, immediate)?;
        } else if dst.kind == OperandKind::Register {
            let src = rm(src, inst)?;
            let dst = physical(&dst.reg, inst)?;
            out.op(
                prefix,
                wide,
                (digit * 8 + if bits == 8 { 2 } else { 3 }, 1),
                u32::from(dst),
                &src,
                (byte_regs, 0),
            )?;
        } else {
            let dst = rm(dst, inst)?;
            let src = physical(&src.reg, inst)?;
            out.op(
                prefix,
                wide,
                (digit * 8 + if bits == 8 { 0 } else { 1 }, 1),
                u32::from(src),
                &dst,
                (byte_regs, 0),
            )?;
        }
    }
    Ok(())
}

fn vector_immediate(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    if inst.prefix != 0 || inst.operands.len() != 3 {
        return fail(
            inst,
            b"expected a vector register, register or memory operand, and lane index",
        );
    }
    let extract = form.encoding == Encoding::VectorExtractImmediate;
    let reg = &inst.operands[usize::from(extract)];
    let other = &inst.operands[usize::from(!extract)];
    let lane = &inst.operands[2];
    if reg.kind != OperandKind::Register
        || reg.reg.bank != RegisterBank::Vector
        || reg.bits != 128
        || (if other.kind == OperandKind::Register {
            other.reg.bank
                != if form.bits == 128 {
                    RegisterBank::Vector
                } else {
                    RegisterBank::Gpr
                }
                || other.bits != form.bits
        } else {
            other.kind != OperandKind::Memory || (other.bits != 0 && other.bits != form.bits)
        })
        || lane.kind != OperandKind::Immediate
        || !fits_operation(lane.immediate as i64, 1)
    {
        return fail(inst, b"invalid immediate-control vector instruction");
    }
    let other = rm(other, inst)?;
    let reg = physical(&reg.reg, inst)?;
    out.op(
        form.prefix,
        form.bits == 64,
        (form.opcode, if form.opcode > 65535 { 3 } else { 2 }),
        u32::from(reg),
        &other,
        (false, 1),
    )?;
    out.byte(lane.immediate as u8)?;
    Ok(())
}

fn xmm(operand: &Operand) -> bool {
    operand.kind == OperandKind::Register
        && operand.reg.bank == RegisterBank::Vector
        && operand.bits == 128
}

fn packed_shift(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    if inst.prefix != 0 || inst.operands.len() != 2 || !xmm(&inst.operands[0]) {
        return fail(
            inst,
            b"packed shift requires an XMM destination and a count",
        );
    }
    let dst = &inst.operands[0];
    let count = &inst.operands[1];
    if count.kind == OperandKind::Immediate {
        if !fits_operation(count.immediate as i64, 1) {
            return fail(inst, b"packed shift count exceeds one byte");
        }
        out.op(
            form.prefix,
            false,
            (0x0f00 | (form.opcode >> 16), 2),
            form.opcode & 255,
            &rm(dst, inst)?,
            (false, 1),
        )?;
        out.byte(count.immediate as u8)?;
    } else {
        if form.opcode & 0xff00 == 0 {
            return fail(inst, b"this packed shift requires an immediate count");
        }
        if !xmm(count) && (count.kind != OperandKind::Memory || !matches!(count.bits, 0 | 128)) {
            return fail(
                inst,
                b"packed shift count requires an XMM register, memory or an immediate",
            );
        }
        let count = rm(count, inst)?;
        let dst = physical(&dst.reg, inst)?;
        out.op(
            form.prefix,
            false,
            (0x0f00 | ((form.opcode >> 8) & 255), 2),
            u32::from(dst),
            &count,
            (false, 0),
        )?;
    }
    Ok(())
}

fn scalar_vector_move(out: &mut Assembler, inst: &Instruction, bits: u16) -> Result<(), Error> {
    if inst.prefix != 0 || inst.operands.len() != 2 || !matches!(bits, 32 | 64) {
        return fail(inst, b"invalid scalar/vector move");
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    let to_vector = xmm(dst);
    let reg = if to_vector { dst } else { src };
    let other = if to_vector { src } else { dst };
    if !xmm(reg) {
        return fail(inst, b"scalar/vector move requires an XMM register");
    }
    let mut prefix = 0x66;
    let mut opcode = if to_vector { 0x0f6e } else { 0x0f7e };
    let mut rex_w = bits == 64;
    if other.kind == OperandKind::Register && other.reg.bank == RegisterBank::Gpr {
        if other.bits != bits {
            return fail(
                inst,
                b"scalar/vector register move has the wrong integer width",
            );
        }
    } else {
        if !(other.kind == OperandKind::Memory && (other.bits == 0 || other.bits == bits))
            && !(bits == 64 && xmm(other))
        {
            return fail(
                inst,
                b"invalid source or destination for scalar/vector move",
            );
        }
        if bits == 64 {
            prefix = if to_vector { 0xf3 } else { 0x66 };
            opcode = if to_vector { 0x0f7e } else { 0x0fd6 };
            rex_w = false;
        }
    }
    let other = rm(other, inst)?;
    let reg = physical(&reg.reg, inst)?;
    out.op(
        prefix,
        rex_w,
        (opcode, 2),
        u32::from(reg),
        &other,
        (false, 0),
    )?;
    Ok(())
}

fn vector_mask(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    if inst.prefix != 0 || inst.operands.len() != 2 {
        return fail(
            inst,
            b"vector mask extraction requires a general register and an XMM register",
        );
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    if dst.kind != OperandKind::Register
        || dst.reg.bank != RegisterBank::Gpr
        || dst.reg.offset != 0
        || !matches!(dst.bits, 32 | 64)
        || !xmm(src)
    {
        return fail(
            inst,
            b"vector mask extraction requires a 32- or 64-bit general register and an XMM register",
        );
    }
    let src = rm(src, inst)?;
    let dst = physical(&dst.reg, inst)?;
    out.op(
        form.prefix,
        false,
        (form.opcode, 2),
        u32::from(dst),
        &src,
        (false, 0),
    )?;
    Ok(())
}

fn vector(out: &mut Assembler, inst: &Instruction, form: &Form) -> Result<(), Error> {
    let explicit_xmm0 = matches!(form.opcode, 0x0f38cb | 0x0f3810)
        && inst.operands.len() == 3
        && xmm(&inst.operands[2])
        && inst.operands[2].reg.number == 0;
    if inst.operands.len() != 2 && !explicit_xmm0 {
        return fail(inst, b"expected two vector operands");
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    let mut store = form.encoding == Encoding::VectorMR;
    let mut opcode = form.opcode;
    if !store
        && dst.kind == OperandKind::Memory
        && (opcode == 0x0f28 || opcode == 0x0f10 || opcode == 0x0f6f)
    {
        store = true;
        opcode += if opcode == 0x0f6f { 0x10 } else { 1 };
    }
    let reg = if store { src } else { dst };
    let other = if store { dst } else { src };
    if reg.kind != OperandKind::Register
        || reg.reg.bank != RegisterBank::Vector
        || reg.bits != 128
        || other.kind == OperandKind::Immediate
        || (form.memory_only && other.kind != OperandKind::Memory)
        || (other.kind == OperandKind::Register
            && (other.reg.bank != RegisterBank::Vector || other.bits != 128))
        || (other.kind == OperandKind::Memory && other.bits != 0 && other.bits != form.bits)
    {
        return fail(inst, b"invalid vector register or memory form");
    }
    let other = rm(other, inst)?;
    let reg = physical(&reg.reg, inst)?;
    out.op(
        form.prefix,
        false,
        (opcode, if opcode > 65535 { 3 } else { 2 }),
        u32::from(reg),
        &other,
        (false, 0),
    )?;
    Ok(())
}

fn integer_system_binary(
    out: &mut Assembler,
    inst: &Instruction,
    form: &Form,
) -> Result<(), Error> {
    if inst.prefix != 0
        || inst.operands.len() != 2
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[0].reg.bank != RegisterBank::Gpr
    {
        return fail(
            inst,
            b"expected a general register and a register or memory operand",
        );
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    if form.encoding == Encoding::UndefinedOperands {
        let bits = integer_width(inst, 0, 5)?;
        if bits == 8 {
            return fail(inst, b"undefined instruction requires a word operand");
        }
        let src = rm(src, inst)?;
        let dst = physical(&dst.reg, inst)?;
        out.op(
            operand_size_prefix(inst, bits),
            bits == 64,
            (form.opcode, 2),
            u32::from(dst),
            &src,
            (false, 0),
        )?;
        return Ok(());
    }
    let bits = if form.bits != 0 {
        form.bits
    } else if src.bits != 0 {
        src.bits
    } else {
        dst.bits
    };
    let wide = dst.bits == 64;
    if !matches!(bits, 8 | 16 | 32 | 64)
        || (dst.bits != 32 && !wide)
        || (bits != 8 && wide != (bits == 64))
        || (if src.kind == OperandKind::Register {
            src.reg.bank != RegisterBank::Gpr
                || src.bits != bits
                || (src.reg.offset != 0 && (wide || dst.reg.number >= 8))
        } else {
            src.kind != OperandKind::Memory || (src.bits != 0 && src.bits != bits)
        })
    {
        return fail(inst, b"invalid CRC32 operand widths");
    }
    let prefix = operand_size_prefix(inst, u32::from(bits));
    if prefix != 0 {
        out.byte(prefix)?;
    }
    let opcode = if form.bits == 0 {
        form.opcode + u32::from(bits != 8)
    } else {
        form.opcode
    };
    let byte_regs = bits == 8 && byte_rex(inst);
    let src = rm(src, inst)?;
    let dst = physical(&dst.reg, inst)?;
    out.op(
        form.prefix,
        wide,
        (opcode, 3),
        u32::from(dst),
        &src,
        (byte_regs, 0),
    )?;
    Ok(())
}

fn string_memory(operand: &Operand, index: u8, bits: u16) -> bool {
    let address = &operand.address;
    operand.kind == OperandKind::Memory
        && (operand.bits == 0 || operand.bits == bits)
        && address.has_base
        && address.base.bank == RegisterBank::Gpr
        && address.base.number == index
        && !address.has_index
        && !address.rip
        && address.displacement == 0
        && address.symbol.symbol == kNoId
        && address.local.is_empty()
        && address.label == kNoId
}

fn check_string_operands(inst: &Instruction, form: &Form) -> Result<(), Error> {
    let operands = &inst.operands;
    let opcode = form.opcode & 0xfe;
    if operands.len() != 2 || (opcode != 0xa4 && opcode != 0xaa) {
        return fail(inst, b"invalid explicit string instruction operands");
    }
    let dst = &operands[0];
    let src = &operands[1];
    if !string_memory(dst, 7, form.bits) || dst.address.segment != 0 {
        return fail(inst, b"string destination must address memory through DI");
    }
    if opcode == 0xa4 {
        if !string_memory(src, 6, form.bits) || src.address.base.bits != dst.address.base.bits {
            return fail(
                inst,
                b"string copy source must address memory through the matching SI view",
            );
        }
    } else if src.kind != OperandKind::Register
        || src.reg.bank != RegisterBank::Gpr
        || src.reg.number != 0
        || src.reg.offset != 0
        || src.bits != form.bits
        || inst.segment != 0
    {
        return fail(
            inst,
            b"string store requires the matching accumulator source",
        );
    }
    Ok(())
}

pub fn encode_instruction(out: &mut Assembler, inst: &Instruction) -> Result<(), Error> {
    let mnemonic = inst.mnemonic.as_bytes();
    if mnemonic.first() == Some(&b'v')
        && (encode_evex_form(out, inst)? || encode_vex_form(out, inst)?)
    {
        return Ok(());
    }
    if mnemonic.first() == Some(&b'k') && encode_mask_form(out, inst)? {
        return Ok(());
    }
    let mut suffix = 0;
    let Some(form) = assembly_form(inst, &mut suffix)? else {
        if encode_bmi_form(out, inst)? {
            return Ok(());
        }
        return fail(inst, b"instruction form is not implemented");
    };
    if inst.code_bits != 64
        && (suffix == 64
            || (form.bits == 64
                && matches!(
                    form.encoding,
                    Encoding::Zero | Encoding::ControlMemory | Encoding::String
                )))
    {
        return fail(inst, b"64-bit instruction in a legacy code sequence");
    }
    if form.encoding == Encoding::FarBranch {
        return encode_far_branch(out, inst, form, suffix);
    }
    if form.encoding == Encoding::Control {
        encode_control_form(out, inst, form, u32::from(suffix))?;
        return Ok(());
    }
    if form.encoding == Encoding::Interrupt {
        if inst.prefix != 0
            || inst.operands.len() != 1
            || inst.operands[0].kind != OperandKind::Immediate
            || inst.operands[0].immediate > 255
        {
            return fail(
                inst,
                b"interrupt requires an unsigned byte immediate and no prefix",
            );
        }
        let vector = inst.operands[0].immediate as u8;
        out.byte(if vector == 3 { 0xcc } else { 0xcd })?;
        if vector != 3 {
            out.byte(vector)?;
        }
        return Ok(());
    }
    if form.encoding == Encoding::ExtendMove {
        encode_extend_form(out, inst, form)?;
        return Ok(());
    }
    if matches!(
        form.encoding,
        Encoding::VectorImmediate | Encoding::VectorExtractImmediate
    ) {
        return vector_immediate(out, inst, form);
    }
    if form.encoding == Encoding::PackedShift {
        return packed_shift(out, inst, form);
    }
    if form.encoding == Encoding::VectorScalarMove
        || (form.encoding == Encoding::Move
            && suffix == 64
            && inst.operands.len() == 2
            && (xmm(&inst.operands[0]) || xmm(&inst.operands[1])))
    {
        return scalar_vector_move(out, inst, if suffix != 0 { suffix } else { form.bits });
    }
    if form.encoding == Encoding::VectorMask {
        return vector_mask(out, inst, form);
    }
    if matches!(form.encoding, Encoding::UndefinedOperands | Encoding::Crc32) {
        return integer_system_binary(out, inst, form);
    }
    if form.encoding >= Encoding::ControlMemory {
        return encode_system_form(out, inst, form, suffix);
    }
    if form.encoding >= Encoding::ConditionMove {
        encode_bit_form(out, inst, form, u32::from(suffix))?;
        return Ok(());
    }
    if form.encoding >= Encoding::Unary && form.encoding != Encoding::String {
        let bits = integer_width(
            inst,
            suffix,
            if form.encoding == Encoding::Shift {
                1
            } else {
                5
            },
        )?;
        encode_integer_form(out, inst, form, bits)?;
        return Ok(());
    }
    if form.encoding == Encoding::String
        && (inst.prefix == 0xf0
            || (inst.prefix == 0xf2 && form.opcode & 0xfe != 0xa6 && form.opcode & 0xfe != 0xae))
    {
        return fail(inst, b"prefix is invalid for this string instruction");
    }
    if inst.prefix != 0
        && form.encoding != Encoding::String
        && !(inst.prefix == 0xf3 && mnemonic == b"nop")
        && !(inst.prefix == 0xf0
            && (form.encoding == Encoding::Exchange
                || (form.encoding == Encoding::Alu && form.opcode != 7))
            && !inst.operands.is_empty()
            && inst.operands[0].kind == OperandKind::Memory)
    {
        return fail(inst, b"prefix is invalid for this instruction form");
    }
    if inst.prefix != 0 {
        out.byte(inst.prefix)?;
    }
    if form.encoding == Encoding::Zero || form.encoding == Encoding::String {
        if form.encoding == Encoding::String {
            if !inst.operands.is_empty() {
                check_string_operands(inst, form)?;
            }
            let prefix = if form.bits == 64 {
                0x48
            } else {
                operand_size_prefix(inst, u32::from(form.bits))
            };
            if prefix != 0 {
                out.byte(prefix)?;
            }
        } else {
            if !inst.operands.is_empty() {
                return fail(inst, b"instruction takes no operands");
            }
            let opcode = form.opcode;
            if matches!(opcode, 0x60 | 0x61) && inst.code_bits == 64 {
                return fail(
                    inst,
                    b"all-register stack instructions require a legacy code mode",
                );
            }
            let mut bits = form.bits;
            if bits == 0 && inst.code16gcc && matches!(opcode, 0x60 | 0x61 | 0x9c | 0x9d | 0xc9) {
                bits = 32;
            }
            let prefix = operand_size_prefix(inst, u32::from(bits));
            if prefix != 0 {
                out.byte(prefix)?;
            }
        }
        let bytes = if form.opcode > 0xffffff {
            4
        } else if form.opcode > 0xffff {
            3
        } else if form.opcode > 0xff {
            2
        } else {
            1
        };
        for i in (1..=bytes).rev() {
            out.byte((form.opcode >> ((i - 1) * 8)) as u8)?;
        }
    } else if form.encoding == Encoding::VectorRM || form.encoding == Encoding::VectorMR {
        vector(out, inst, form)?;
    } else {
        integer(out, inst, form, suffix)?;
    }
    Ok(())
}

fn check_legacy_operand(inst: &Instruction, operand: &Operand) -> Result<(), Error> {
    if operand.kind == OperandKind::Register
        && (operand.reg.number >= 8
            || (operand.reg.bank == RegisterBank::Gpr
                && (operand.reg.bits == 64
                    || (operand.reg.bits == 8
                        && operand.reg.offset == 0
                        && operand.reg.number >= 4))))
    {
        return fail(inst, b"register requires 64-bit code mode");
    }
    if operand.kind == OperandKind::Memory
        && (operand.address.rip
            || (operand.address.has_base
                && (operand.address.base.bits > 32 || operand.address.base.number >= 8))
            || (operand.address.has_index
                && (operand.address.index.bits > 32 || operand.address.index.number >= 8)))
    {
        return fail(inst, b"legacy code requires a legacy address register");
    }
    Ok(())
}

pub fn encode_assembly(
    out: &mut Assembler,
    instructions: &[Instruction],
    exit_frame: &RM,
    mut positions: Option<&mut Vec<u32>>,
) -> Result<(), Error> {
    if let Some(positions) = positions.as_deref_mut() {
        positions.clear();
    }
    let mut labels = Vec::new();
    vector::assign(&mut labels, instructions.len(), kNoLabel)?;
    for (i, instruction) in instructions.iter().enumerate() {
        if instruction.label {
            labels[i] = out.new_label()?;
        }
    }
    for (index, original) in instructions.iter().enumerate() {
        let mut inst = original.copy().map_err(|error| match error.into_kind() {
            ModuleErrorKind::Allocation(error) => Error::from(error),
            ModuleErrorKind::String(error) => Error::from(error),
            ModuleErrorKind::Native(_) | ModuleErrorKind::Assembly(_) => {
                unreachable!("instruction copy can only fail while copying storage")
            }
        })?;
        let mut segment = inst.segment;
        let mut address_override = false;
        for operand in &mut inst.operands {
            if inst.code_bits != 64 {
                // Operand remapping touches only the current operand and cannot affect the diagnostic.
                check_legacy_operand(original, operand)?;
            }
            if operand.kind != OperandKind::Memory {
                continue;
            }
            if operand.address.label != kNoId {
                operand.address.label = labels[operand.address.label as usize];
            }
            if operand.address.segment != 0 {
                if segment != 0 && segment != operand.address.segment {
                    return fail(original, b"conflicting assembly segment overrides");
                }
                segment = operand.address.segment;
            }
            address_override |= (operand.address.has_base
                && operand.address.base.bits != u16::from(inst.code_bits))
                || (operand.address.has_index
                    && operand.address.index.bits != u16::from(inst.code_bits));
        }
        if let Some(positions) = positions.as_deref_mut() {
            vector::push(positions, out.size())?;
        }
        if inst.alignment != 0 {
            let count = out.size().wrapping_neg() & (inst.alignment - 1);
            if count <= inst.max_padding {
                if inst.fill < 0 && inst.code_bits != 16 {
                    out.nops(count)?;
                } else {
                    for _ in 0..count {
                        out.byte(if inst.fill < 0 { 0x90 } else { inst.fill as u8 })?;
                    }
                }
            }
            continue;
        }
        if inst.data {
            if inst.string_data {
                out.append_string(&inst.bytes)?;
            } else {
                vector::insert_copy(out.code(), &inst.bytes)?;
            }
            continue;
        }
        if inst.is_exit {
            out.mov_store_imm(exit_frame, i64::from(inst.exit_tag), 4)?;
            continue;
        }
        if inst.label {
            out.bind(labels[index]);
            continue;
        }
        if inst.mnemonic.as_bytes().first() != Some(&b'v') {
            for operand in &inst.operands {
                if operand.mask != 0 || operand.zero || operand.broadcast != 0 {
                    return fail(&inst, b"decorator requires an EVEX instruction form");
                }
            }
        }
        if segment != 0 {
            for _ in 0..inst.segment_count.max(1) {
                out.byte(segment)?;
            }
        }
        if address_override {
            out.byte(0x67)?;
        }
        if !encode_assembly_branch(out, &inst, &labels)? {
            let first = out.fixups().len();
            encode_instruction(out, &inst)?;
            for operand in &inst.operands {
                if operand.kind == OperandKind::Memory
                    && operand.address.relocation != Relocation::Address
                {
                    for fixup in &mut out.fixups()[first..] {
                        fixup.kind = if operand.address.relocation == Relocation::Got {
                            FixupKind::Got
                        } else if operand.address.relocation == Relocation::GotTpOff {
                            FixupKind::GotTpOff
                        } else {
                            FixupKind::Tlv
                        };
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::asm_model_h::{Register, RegisterBank};
    use super::super::assembler_h::Assembler;
    use super::super::assembly_parser_h::{Instruction, Operand, OperandKind};
    use super::encode_instruction;
    use crate::compat::byte_string::ByteString;

    fn gpr(number: u8, bits: u16) -> Operand {
        let mut op = Operand::default();
        op.kind = OperandKind::Register;
        op.reg = Register {
            bank: RegisterBank::Gpr,
            number,
            bits,
            offset: 0,
        };
        op.bits = bits;
        op
    }

    fn xmm_reg(number: u8, bits: u16) -> Operand {
        let mut op = Operand::default();
        op.kind = OperandKind::Register;
        op.reg = Register {
            bank: RegisterBank::Vector,
            number,
            bits,
            offset: 0,
        };
        op.bits = bits;
        op
    }

    fn encode(mnemonic: &[u8], operands: Vec<Operand>) -> Result<Vec<u8>, String> {
        let mut inst = Instruction::default();
        inst.code_bits = 64;
        inst.mnemonic = ByteString::from_bytes(mnemonic).expect("mnemonic");
        inst.operands = operands;
        let mut code = Vec::new();
        {
            let mut asm = Assembler::over(&mut code);
            encode_instruction(&mut asm, &inst).map_err(|e| format!("{e:?}"))?;
        }
        Ok(code)
    }

    #[test]
    fn encode_sse_vector_mask_instructions() {
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(0, 32), xmm_reg(0, 128)]).unwrap(),
            [0x66, 0x0f, 0xd7, 0xc0]
        );
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(0, 32), xmm_reg(8, 128)]).unwrap(),
            [0x66, 0x41, 0x0f, 0xd7, 0xc0]
        );
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(8, 32), xmm_reg(0, 128)]).unwrap(),
            [0x66, 0x44, 0x0f, 0xd7, 0xc0]
        );
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(8, 32), xmm_reg(15, 128)]).unwrap(),
            [0x66, 0x45, 0x0f, 0xd7, 0xc7]
        );
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(0, 64), xmm_reg(0, 128)]).unwrap(),
            [0x66, 0x0f, 0xd7, 0xc0]
        );
        assert_eq!(
            encode(b"pmovmskb", vec![gpr(8, 64), xmm_reg(15, 128)]).unwrap(),
            [0x66, 0x45, 0x0f, 0xd7, 0xc7]
        );
        assert_eq!(
            encode(b"movmskps", vec![gpr(0, 32), xmm_reg(0, 128)]).unwrap(),
            [0x0f, 0x50, 0xc0]
        );
        assert_eq!(
            encode(b"movmskps", vec![gpr(8, 32), xmm_reg(15, 128)]).unwrap(),
            [0x45, 0x0f, 0x50, 0xc7]
        );
        assert_eq!(
            encode(b"movmskpd", vec![gpr(0, 32), xmm_reg(0, 128)]).unwrap(),
            [0x66, 0x0f, 0x50, 0xc0]
        );
        assert_eq!(
            encode(b"movmskpd", vec![gpr(8, 32), xmm_reg(15, 128)]).unwrap(),
            [0x66, 0x45, 0x0f, 0x50, 0xc7]
        );
    }

    #[test]
    fn reject_invalid_sse_vector_mask_operands() {
        let mut mem = Operand::default();
        mem.kind = OperandKind::Memory;
        mem.bits = 128;
        assert!(encode(b"pmovmskb", vec![gpr(0, 32), mem]).is_err());
        assert!(encode(b"pmovmskb", vec![gpr(0, 16), xmm_reg(0, 128)]).is_err());
        assert!(encode(b"pmovmskb", vec![gpr(0, 32), xmm_reg(0, 256)]).is_err());
        assert!(encode(b"pmovmskb", vec![xmm_reg(0, 128), xmm_reg(1, 128)]).is_err());
    }
}
