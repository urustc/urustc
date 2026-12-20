use super::asm_model_h::RegisterBank;
use super::assembler_h::RM;
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, mask_register, rm};
use super::native_asm_vector_operands_h::VectorEncodingPlan;
use super::x86_asm_model_h::{VexForm, VexLayout as L};

fn vector(
    operand: &Operand,
    bits: u32,
    inst: &Instruction,
    register_count: u32,
) -> Result<u32, Error> {
    if operand.kind != OperandKind::Register
        || operand.reg.bank != RegisterBank::Vector
        || u32::from(operand.reg.number) >= register_count
        || u32::from(operand.bits) != bits
    {
        return fail(
            inst,
            b"vector register view is incompatible with this instruction form",
        );
    }
    Ok(u32::from(operand.reg.number))
}

fn location(
    operand: &Operand,
    register_bits: u32,
    memory_bits: u32,
    inst: &Instruction,
    register_count: u32,
) -> Result<RM, Error> {
    if operand.kind == OperandKind::Register {
        return Ok(RM::r(
            vector(operand, register_bits, inst, register_count)? as u8
        ));
    }
    if operand.kind != OperandKind::Memory
        || (operand.bits != 0 && u32::from(operand.bits) != memory_bits)
    {
        return fail(inst, b"invalid VEX memory operand or explicit width");
    }
    rm(operand, inst)
}

fn immediate(operand: &Operand, inst: &Instruction) -> Result<u8, Error> {
    let value = operand.immediate as i64;
    if operand.kind != OperandKind::Immediate || !(-128..=255).contains(&value) {
        return fail(inst, b"VEX control immediate must fit one byte");
    }
    Ok(value as u8)
}

fn width(inst: &Instruction, form: &VexForm<'_>) -> Result<u32, Error> {
    if inst.operands.len() < 2 {
        return fail(inst, b"VEX instruction requires operands");
    }
    let operand = if form.layout == L::Extract
        || form.layout == L::ExtractInteger
        || form.layout == L::Mask
        || form.layout == L::CompareMask
        || inst.operands[0].kind == OperandKind::Memory
    {
        &inst.operands[1]
    } else {
        &inst.operands[0]
    };
    let bits = u32::from(operand.bits);
    if !matches!(bits, 128 | 256 | 512)
        || form.lengths
            & (if bits == 128 {
                1
            } else if bits == 256 {
                2
            } else {
                4
            })
            == 0
    {
        return fail(inst, b"unsupported vector width for this VEX instruction");
    }
    Ok(bits)
}

pub fn prepare_vector_encoding(
    inst: &Instruction,
    form: &VexForm<'_>,
    register_count: u32,
) -> Result<VectorEncodingPlan, Error> {
    let bits = width(inst, form)?;
    let memory_bits = if form.layout == L::Widen {
        u32::from(form.memory_bits) * (bits / 128)
    } else if form.memory_bits != 0 {
        u32::from(form.memory_bits)
    } else {
        bits
    };
    let operands = &inst.operands;
    let dst = &operands[0];
    let src = &operands[1];
    let mut reg;
    let mut source = 0;
    let mut other;
    let mut opcode = form.opcode;
    let mut control = 0;
    let mut has_immediate = false;
    let scalar_merge = form.layout == L::ScalarMove && operands.len() == 3;
    if form.layout == L::Nds
        || form.layout == L::NdsImm
        || form.layout == L::CompareMask
        || form.layout == L::NdsMask
        || form.layout == L::Insert
        || scalar_merge
    {
        has_immediate = matches!(
            form.layout,
            L::NdsImm | L::NdsMask | L::Insert | L::CompareMask
        );
        if operands.len() != if has_immediate { 4 } else { 3 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        reg = if form.layout == L::CompareMask {
            mask_register(dst, inst)?
        } else {
            vector(dst, bits, inst, register_count)?
        };
        source = vector(src, bits, inst, register_count)?;
        let other_bits = if form.layout == L::Insert { 128 } else { bits };
        other = location(&operands[2], other_bits, memory_bits, inst, register_count)?;
        if scalar_merge && operands[2].kind != OperandKind::Register {
            return fail(inst, b"three-operand scalar move requires registers");
        }
        if form.layout == L::NdsMask {
            control = (vector(&operands[3], bits, inst, register_count)? << 4) as u8;
        } else if has_immediate {
            control = immediate(&operands[3], inst)?;
        }
    } else if form.layout == L::BroadcastGpr {
        if operands.len() != 2
            || src.kind != OperandKind::Register
            || src.reg.bank != RegisterBank::Gpr
            || src.reg.number >= 16
            || src.bits != 32
            || src.reg.offset != 0
        {
            return fail(inst, b"EVEX broadcast requires a 32-bit general register");
        }
        reg = vector(dst, bits, inst, register_count)?;
        other = rm(src, inst)?;
    } else if form.layout == L::Fma4 {
        if operands.len() != 4 {
            return fail(inst, b"FMA4 requires four operands");
        }
        reg = vector(dst, bits, inst, register_count)?;
        source = vector(src, bits, inst, register_count)?;
        let memory_multiplier = operands[2].kind == OperandKind::Memory;
        other = location(
            &operands[if memory_multiplier { 2 } else { 3 }],
            bits,
            memory_bits,
            inst,
            register_count,
        )?;
        control = (vector(
            &operands[if memory_multiplier { 3 } else { 2 }],
            bits,
            inst,
            register_count,
        )? << 4) as u8;
        has_immediate = true;
    } else if form.layout == L::Shift {
        if operands.len() != 3 {
            return fail(inst, b"packed VEX shift requires three operands");
        }
        vector(dst, bits, inst, register_count)?;
        if operands[2].kind == OperandKind::Immediate {
            if register_count == 16 && src.kind != OperandKind::Register {
                return fail(inst, b"VEX immediate shift requires a register source");
            }
            reg = u32::from(form.group);
            source = u32::from(dst.reg.number);
            other = location(src, bits, bits, inst, register_count)?;
            opcode = form.immediate_opcode;
            has_immediate = true;
            control = immediate(&operands[2], inst)?;
        } else {
            if opcode == 0 {
                return fail(inst, b"this packed shift requires an immediate");
            }
            vector(src, bits, inst, register_count)?;
            reg = u32::from(dst.reg.number);
            source = u32::from(src.reg.number);
            other = location(&operands[2], 128, 128, inst, register_count)?;
        }
    } else if matches!(form.layout, L::Extract | L::ExtractInteger) {
        if operands.len() != 3 {
            return fail(inst, b"vector extraction requires three operands");
        }
        reg = vector(src, bits, inst, register_count)?;
        if form.layout == L::ExtractInteger {
            if if dst.kind == OperandKind::Register {
                dst.reg.bank != RegisterBank::Gpr || u32::from(dst.bits) != memory_bits
            } else {
                dst.kind != OperandKind::Memory
                    || (dst.bits != 0 && u32::from(dst.bits) != memory_bits)
            } {
                return fail(
                    inst,
                    b"vector extraction requires an integer register or memory destination",
                );
            }
            other = rm(dst, inst)?;
        } else {
            other = location(dst, memory_bits, memory_bits, inst, register_count)?;
        }
        has_immediate = true;
        control = immediate(&operands[2], inst)?;
    } else if matches!(form.layout, L::Move | L::ScalarMove | L::Load | L::Store) {
        if operands.len() != 2 {
            return fail(inst, b"VEX move requires two operands");
        }
        let store = dst.kind == OperandKind::Memory;
        if form.layout == L::Store && !store {
            return fail(inst, b"non-temporal VEX store requires memory");
        }
        if form.layout == L::Load && (store || src.kind != OperandKind::Memory) {
            return fail(inst, b"non-temporal vector load requires a memory source");
        }
        reg = vector(if store { src } else { dst }, bits, inst, register_count)?;
        other = location(
            if store { dst } else { src },
            bits,
            memory_bits,
            inst,
            register_count,
        )?;
        if form.layout == L::ScalarMove && other.is_reg {
            return fail(inst, b"two-operand scalar VEX move requires memory");
        }
        if store && form.layout != L::Store {
            opcode = opcode.wrapping_add(if opcode == 0x6f { 0x10 } else { 1 });
        }
    } else {
        has_immediate = form.layout == L::UnaryImm;
        if operands.len() != if has_immediate { 3 } else { 2 } {
            return fail(inst, b"incorrect VEX operand count");
        }
        if form.layout == L::Mask {
            if dst.kind != OperandKind::Register
                || dst.reg.bank != RegisterBank::Gpr
                || dst.bits != 32
                || dst.reg.number >= 16
            {
                return fail(
                    inst,
                    b"VEX mask extraction requires a 32-bit general register",
                );
            }
            reg = u32::from(dst.reg.number);
            vector(src, bits, inst, register_count)?;
        } else {
            reg = vector(dst, bits, inst, register_count)?;
        }
        other = location(
            src,
            if matches!(form.layout, L::Broadcast | L::Widen) {
                128
            } else {
                bits
            },
            memory_bits,
            inst,
            register_count,
        )?;
        if form.layout == L::Broadcast && memory_bits == 128 && src.kind != OperandKind::Memory {
            return fail(inst, b"128-bit lane broadcast requires memory");
        }
        if has_immediate {
            control = immediate(&operands[2], inst)?;
        }
    }
    // Bidirectional moves can put an extended source in ModRM.reg, keeping
    // the equivalent two-byte VEX prefix when the destination is low.
    if register_count == 16
        && (form.layout == L::Move || form.layout == L::ScalarMove)
        && other.is_reg
        && reg < 8
        && other.reg >= 8
    {
        let previous = reg;
        reg = u32::from(other.reg);
        other.reg = previous as u8;
        opcode = opcode.wrapping_add(if opcode == 0x6f { 0x10 } else { 1 });
    }
    Ok(VectorEncodingPlan {
        bits,
        memory_bits,
        reg,
        source,
        other,
        opcode,
        control,
        has_immediate,
    })
}
