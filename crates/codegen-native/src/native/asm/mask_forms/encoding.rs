//! Translation of dev/src/native/asm/mask_forms.cpp.
use super::asm_model_h::{Register, RegisterBank};
use super::assembler_h::{Assembler, RM};
use super::assembly_parser_h::{Instruction, Operand, OperandKind};
use super::backend_error_h::BackendError;
use super::emitter_cpp::Error;
use super::native_asm_operands_h::{fail, rm};
use super::native_asm_vector_operands_h::VectorEncodingPlan;
use super::native_asm_vex_forms_h::encode_vex_plan;
use super::x86_asm_model_h::{VexForm, VexLayout, mask_move_forms};

fn mask(operand: &Operand, inst: &Instruction) -> Result<u32, Error> {
    if operand.kind != OperandKind::Register
        || operand.reg.bank != RegisterBank::Mask
        || operand.reg.number >= 8
    {
        return fail(inst, b"mask move requires k0..k7");
    }
    Ok(u32::from(operand.reg.number))
}

fn gpr(operand: &Operand) -> bool {
    operand.kind == OperandKind::Register && operand.reg.bank == RegisterBank::Gpr
}

fn general(operand: &Operand, bits: u32, inst: &Instruction) -> Result<u32, Error> {
    if !gpr(operand)
        || operand.reg.number >= 16
        || u32::from(operand.bits) != bits
        || operand.reg.offset != 0
    {
        return fail(
            inst,
            b"mask move requires a matching 32/64-bit general register",
        );
    }
    Ok(u32::from(operand.reg.number))
}

pub fn encode_assembly_mask_transfer(
    out: &mut Assembler,
    reg: &Register,
    memory: &RM,
    store: bool,
    bytes: u32,
) -> Result<(), Error> {
    if reg.bank != RegisterBank::Mask
        || reg.number >= 8
        || memory.is_reg
        || reg.offset != 0
        || u32::from(reg.bits) != bytes.wrapping_mul(8)
    {
        return Err(BackendError::from_cstr(c"invalid assembly mask transfer")?.into());
    }
    for f in mask_move_forms() {
        if u32::from(f.bits) == bytes.wrapping_mul(8) {
            let form = VexForm {
                mnemonic: b"transfer",
                layout: VexLayout::Move,
                opcode: 0x90,
                map: 1,
                pp: f.pp,
                w: f.w,
                lengths: 1,
                memory_bits: u16::from(f.bits),
                immediate_opcode: 0,
                group: 0,
            };
            let plan = VectorEncodingPlan {
                bits: 128,
                memory_bits: u32::from(f.bits),
                reg: u32::from(reg.number),
                source: 0,
                other: *memory,
                opcode: if store { 0x91 } else { 0x90 },
                control: 0,
                has_immediate: false,
            };
            encode_vex_plan(out, &form, &plan)?;
            return Ok(());
        }
    }
    Err(BackendError::from_cstr(c"unsupported assembly mask transfer width")?.into())
}

pub fn encode_mask_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    for f in mask_move_forms() {
        if inst.mnemonic.as_bytes() == f.mnemonic {
            if inst.prefix != 0 || inst.operands.len() != 2 {
                return fail(inst, b"mask move requires two operands and no prefix");
            }
            let dst = &inst.operands[0];
            let src = &inst.operands[1];
            let mut plan = VectorEncodingPlan {
                bits: 128,
                memory_bits: u32::from(f.bits),
                reg: 0,
                source: 0,
                other: RM::default(),
                opcode: 0x90,
                control: 0,
                has_immediate: false,
            };
            let mut form = VexForm {
                mnemonic: inst.mnemonic.as_bytes(),
                layout: VexLayout::Move,
                opcode: 0x90,
                map: 1,
                pp: f.pp,
                w: f.w,
                lengths: 1,
                memory_bits: u16::from(f.bits),
                immediate_opcode: 0,
                group: 0,
            };
            if gpr(dst) || gpr(src) {
                form.pp = f.gpr_pp;
                form.w = f.gpr_w;
                if gpr(dst) {
                    plan.reg = general(dst, if f.bits == 64 { 64 } else { 32 }, inst)?;
                    plan.other = RM::r(mask(src, inst)? as u8);
                    plan.opcode = 0x93;
                } else {
                    plan.reg = mask(dst, inst)?;
                    plan.other =
                        RM::r(general(src, if f.bits == 64 { 64 } else { 32 }, inst)? as u8);
                    plan.opcode = 0x92;
                }
            } else if dst.kind == OperandKind::Memory || src.kind == OperandKind::Memory {
                let store = dst.kind == OperandKind::Memory;
                let memory = if store { dst } else { src };
                if memory.bits != 0 && memory.bits != u16::from(f.bits) {
                    return fail(inst, b"mask memory width disagrees with mnemonic");
                }
                plan.reg = mask(if store { src } else { dst }, inst)?;
                plan.other = rm(memory, inst)?;
                plan.opcode = if store { 0x91 } else { 0x90 };
            } else {
                plan.reg = mask(dst, inst)?;
                plan.other = RM::r(mask(src, inst)? as u8);
            }
            encode_vex_plan(out, &form, &plan)?;
            return Ok(true);
        }
    }
    Ok(false)
}
