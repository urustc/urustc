use super::asm_model_h::{Register, RegisterBank, kNoId};
use super::assembler_h::RM;
use super::assembly_parser_h::{Instruction, Operand, OperandKind, Relocation};
use super::backend_error_h::BackendError;
use super::emitter_cpp::Error;
use super::registers_h::{Reg, kNoReg};
use crate::compat::decimal;

pub fn fail<T>(inst: &Instruction, why: &[u8]) -> Result<T, Error> {
    let mut message = decimal::unsigned(u64::from(inst.line))?;
    message.insert_prefix(b"assembly line ")?;
    message.append(b": ")?;
    message.append(inst.mnemonic.as_bytes())?;
    message.append(b": ")?;
    message.append(why)?;
    Err(BackendError::from_string(message.as_bytes())?.into())
}

pub fn mask_register(operand: &Operand, inst: &Instruction) -> Result<u32, Error> {
    if operand.kind != OperandKind::Register
        || operand.reg.bank != RegisterBank::Mask
        || operand.reg.number >= 8
    {
        return fail(inst, b"expected mask register k0..k7");
    }
    Ok(u32::from(operand.reg.number))
}

pub fn physical(reg: &Register, inst: &Instruction) -> Result<Reg, Error> {
    if reg.number >= 16
        || (reg.bank != RegisterBank::Gpr && reg.bank != RegisterBank::Vector)
        || (reg.bank == RegisterBank::Vector && reg.bits != 128)
    {
        return fail(
            inst,
            b"register requires an instruction encoding capability not implemented yet",
        );
    }
    if reg.offset != 0 {
        return Ok(reg.number + 4); // validated high-byte alias
    }
    Ok(reg.number
        + if reg.bank == RegisterBank::Vector {
            16
        } else {
            0
        })
}

pub fn rm(op: &Operand, inst: &Instruction) -> Result<RM, Error> {
    if op.kind == OperandKind::Register {
        return Ok(RM::r(physical(&op.reg, inst)?));
    }
    if op.kind != OperandKind::Memory {
        return fail(inst, b"expected register or memory operand");
    }
    let address = &op.address;
    if address.relocation == Relocation::Plt {
        return fail(inst, b"PLT relocation requires a direct branch target");
    }
    if address.label != kNoId {
        if !address.rip || address.has_base || address.has_index {
            return fail(
                inst,
                b"local code address requires unindexed RIP-relative memory",
            );
        }
        let mut memory = RM::m(kNoReg, address.displacement, kNoReg, 1);
        memory.label = address.label;
        return Ok(memory);
    }
    if address.rip {
        if address.has_base || address.has_index {
            return fail(
                inst,
                b"RIP-relative memory cannot use a base or index register",
            );
        }
        if address.subtrahend != kNoId {
            return fail(
                inst,
                b"RIP-relative memory does not support an unresolved symbol difference",
            );
        }
        return Ok(RM::rip(address.symbol.symbol, address.displacement));
    }
    // The pinned host evaluates the index argument before the base argument.
    let index = if address.has_index {
        physical(&address.index, inst)?
    } else {
        kNoReg
    };
    let base = if address.has_base {
        physical(&address.base, inst)?
    } else {
        kNoReg
    };
    let mut memory = RM::m(base, address.displacement, index, address.scale);
    let address_bits = if address.has_base {
        address.base.bits
    } else if address.has_index {
        address.index.bits
    } else {
        u16::from(inst.code_bits)
    };
    memory.address16 = address_bits == 16;
    if address.symbol.symbol != kNoId {
        if address.relocation != Relocation::Address {
            return fail(
                inst,
                b"this assembly relocation requires RIP-relative memory",
            );
        }
        memory.symbol = address.symbol.symbol;
        memory.subtrahend = address.subtrahend;
        memory.absolute_symbol = true;
        memory.address32 = address_bits == 32;
    }
    Ok(memory)
}

fn rex_required(op: &Operand) -> bool {
    if op.kind == OperandKind::Register {
        return op.reg.number >= 8
            || (op.reg.bank == RegisterBank::Gpr
                && op.reg.offset == 0
                && op.bits == 8
                && op.reg.number >= 4);
    }
    op.kind == OperandKind::Memory
        && ((op.address.has_base && op.address.base.number >= 8)
            || (op.address.has_index && op.address.index.number >= 8))
}

pub fn integer_width(inst: &Instruction, suffix: u16, operands: usize) -> Result<u32, Error> {
    let mut bits = u32::from(suffix);
    let mut high = false;
    let mut rex = suffix == 64;
    for (i, operand) in inst.operands.iter().enumerate() {
        if operand.kind == OperandKind::Register && operand.reg.bank != RegisterBank::Gpr {
            return fail(inst, b"expected general register");
        }
        if i < operands && operand.kind != OperandKind::Immediate && operand.bits != 0 {
            if bits != 0 && bits != u32::from(operand.bits) {
                return fail(inst, b"operand widths disagree");
            }
            bits = u32::from(operand.bits);
        }
        high |= operand.kind == OperandKind::Register && operand.reg.offset != 0;
        rex |= rex_required(operand);
    }
    if !matches!(bits, 8 | 16 | 32 | 64) {
        return fail(inst, b"integer operand width is absent or unsupported");
    }
    if high && (rex || bits == 64) {
        return fail(
            inst,
            b"high-byte registers cannot be encoded with a REX prefix",
        );
    }
    Ok(bits)
}

pub fn byte_rex(inst: &Instruction) -> bool {
    for operand in &inst.operands {
        if operand.kind == OperandKind::Register && operand.reg.offset != 0 {
            return false;
        }
    }
    true
}
