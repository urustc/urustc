use super::asm_model_h::{Register, RegisterBank};
use super::assembler_h::{Assembler, RM, fits_operation};
use super::assembly_parser_h::{Instruction, OperandKind};
use super::backend_error_h::BackendError;
use super::emitter_cpp::Error;
use super::native_asm_evex_forms_h::encode_evex_vector_transfer;
use super::native_asm_operands_h::{fail, integer_width, physical, rm};
use super::native_asm_vector_operands_h::{VectorEncodingPlan, prepare_vector_encoding};
use super::registers_h::kNoReg;
use super::x86_asm_model_h::{VexForm, VexLayout as L, vex_fma_forms, vex_forms};

fn emit(
    out: &mut Assembler,
    (form, bits): (&VexForm<'_>, u32),
    reg: u32,
    source: u32,
    operand: &RM,
    opcode: u8,
    (has_immediate, control): (bool, u8),
) -> Result<(), Error> {
    let r = reg & 8 != 0;
    let x = !operand.is_reg && operand.index != kNoReg && operand.index & 8 != 0;
    let b = if operand.is_reg {
        operand.reg & 8 != 0
    } else {
        operand.base != kNoReg && operand.base & 8 != 0
    };
    let payload = ((!source & 15) << 3) as u8 | (if bits == 256 { 4 } else { 0 }) | form.pp;
    if form.map == 1 && form.w == 0 && !x && !b {
        out.byte(0xc5)?;
        out.byte((if r { 0 } else { 0x80 }) | payload)?;
    } else {
        out.byte(0xc4)?;
        out.byte(
            (if r { 0 } else { 0x80 })
                | (if x { 0 } else { 0x40 })
                | (if b { 0 } else { 0x20 })
                | form.map,
        )?;
        out.byte((form.w << 7) | payload)?;
    }
    // The VEX prefix supplies the extensions. ModRM/SIB emits only their low fields.
    let mut low = *operand;
    if low.is_reg {
        low.reg &= 7;
    } else {
        if low.base != kNoReg {
            low.base &= 7;
        }
        if low.index != kNoReg {
            low.index &= 7;
        }
    }
    out.op(
        0,
        false,
        (u32::from(opcode), 1),
        reg & 7,
        &low,
        (false, u32::from(has_immediate)),
    )?;
    if has_immediate {
        out.byte(control)?;
    }
    Ok(())
}

fn scalar_move(out: &mut Assembler, inst: &Instruction) -> Result<(), Error> {
    let bits = if inst.mnemonic.as_bytes() == b"vmovd" {
        32
    } else {
        64
    };
    if inst.prefix != 0 || inst.operands.len() != 2 {
        return fail(
            inst,
            b"scalar move requires two operands including an XMM register",
        );
    }
    let dst = &inst.operands[0];
    let src = &inst.operands[1];
    let load = dst.kind == OperandKind::Register && dst.reg.bank == RegisterBank::Vector;
    let reg = if load { dst } else { src };
    let scalar = if load { src } else { dst };
    let integer = scalar.kind == OperandKind::Register && scalar.reg.bank == RegisterBank::Gpr;
    let memory = scalar.kind == OperandKind::Memory;
    let vector = scalar.kind == OperandKind::Register
        && scalar.reg.bank == RegisterBank::Vector
        && scalar.bits == 128;
    if reg.kind != OperandKind::Register
        || reg.reg.bank != RegisterBank::Vector
        || reg.bits != 128
        || !(if integer {
            scalar.bits == bits
        } else if memory {
            scalar.bits == 0 || scalar.bits == bits
        } else {
            bits == 64 && vector
        })
    {
        return fail(inst, b"invalid VEX scalar move operand width");
    }
    let qword_vector = bits == 64 && !integer;
    let opcode = if qword_vector {
        if load { 0x7e } else { 0xd6 }
    } else if load {
        0x6e
    } else {
        0x7e
    };
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode,
        map: 1,
        pp: if qword_vector && load { 2 } else { 1 },
        w: u8::from(bits == 64 && integer),
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let scalar = rm(scalar, inst)?;
    let reg = physical(&reg.reg, inst)?;
    emit(
        out,
        (&form, 128),
        u32::from(reg),
        0,
        &scalar,
        opcode,
        (false, 0),
    )
}

fn rotate_immediate(out: &mut Assembler, inst: &Instruction, suffix: u16) -> Result<(), Error> {
    if inst.prefix != 0
        || inst.operands.len() != 3
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[2].kind != OperandKind::Immediate
        || !fits_operation(inst.operands[2].immediate as i64, 1)
    {
        return fail(
            inst,
            b"rorx requires a register destination, an integer source and a byte count",
        );
    }
    let bits = integer_width(inst, suffix, 5)?;
    if bits != 32 && bits != 64 {
        return fail(inst, b"rorx requires 32-bit or 64-bit operands");
    }
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode: 0xf0,
        map: 3,
        pp: 3,
        w: u8::from(bits == 64),
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let src = rm(&inst.operands[1], inst)?;
    let dst = physical(&inst.operands[0].reg, inst)?;
    emit(
        out,
        (&form, bits),
        u32::from(dst),
        0,
        &src,
        form.opcode,
        (true, inst.operands[2].immediate as u8),
    )
}

pub fn encode_bmi_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let name = inst.mnemonic.as_bytes();
    if matches!(name, b"rorx" | b"rorxl" | b"rorxq") {
        rotate_immediate(
            out,
            inst,
            if name.len() == 4 {
                0
            } else if name.last() == Some(&b'q') {
                64
            } else {
                32
            },
        )?;
        return Ok(true);
    }
    let prefix = if name.starts_with(b"shlx") {
        1
    } else if name.starts_with(b"sarx") {
        2
    } else if name.starts_with(b"shrx") {
        3
    } else {
        0
    };
    let andn = name.starts_with(b"andn");
    if (!andn && prefix == 0)
        || (name.len() != 4 && (name.len() != 5 || !matches!(name.last(), Some(b'l' | b'q'))))
    {
        return Ok(false);
    }
    let reg = if andn { 1 } else { 2 };
    let other = if andn { 2 } else { 1 };
    if inst.prefix != 0
        || inst.operands.len() != 3
        || inst.operands[0].kind != OperandKind::Register
        || inst.operands[reg].kind != OperandKind::Register
    {
        return fail(inst, b"BMI instruction requires a register destination, register source and register or memory source");
    }
    let suffix = if name.len() == 4 {
        0
    } else if name.last() == Some(&b'q') {
        64
    } else {
        32
    };
    let bits = integer_width(inst, suffix, 5)?;
    if bits != 32 && bits != 64 {
        return fail(inst, b"BMI instruction requires 32-bit or 64-bit operands");
    }
    let form = VexForm {
        mnemonic: b"",
        layout: L::Move,
        opcode: if andn { 0xf2 } else { 0xf7 },
        map: 2,
        pp: prefix,
        w: u8::from(bits == 64),
        lengths: 0,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let other = rm(&inst.operands[other], inst)?;
    let reg = physical(&inst.operands[reg].reg, inst)?;
    let dst = physical(&inst.operands[0].reg, inst)?;
    emit(
        out,
        (&form, bits),
        u32::from(dst),
        u32::from(reg),
        &other,
        form.opcode,
        (false, 0),
    )?;
    Ok(true)
}

pub fn encode_vex_plan(
    out: &mut Assembler,
    form: &VexForm<'_>,
    plan: &VectorEncodingPlan,
) -> Result<(), Error> {
    emit(
        out,
        (form, plan.bits),
        plan.reg,
        plan.source,
        &plan.other,
        plan.opcode,
        (plan.has_immediate, plan.control),
    )
}

pub fn encode_assembly_vector_transfer(
    out: &mut Assembler,
    reg: &Register,
    memory: &RM,
    store: bool,
    bytes: u32,
) -> Result<(), Error> {
    if reg.bits == 512 || reg.number >= 16 {
        encode_evex_vector_transfer(out, reg, memory, store, bytes)?;
        return Ok(());
    }
    if reg.bank != RegisterBank::Vector
        || reg.number >= 16
        || (reg.bits != 128 && reg.bits != 256)
        || reg.offset != 0
        || memory.is_reg
    {
        return Err(BackendError::from_cstr(c"invalid assembly vector transfer")?.into());
    }
    if !store && bytes == 32 {
        return load_halves(out, reg, memory);
    }
    let scalar = bytes < 16;
    let form = VexForm {
        mnemonic: b"transfer",
        layout: L::Move,
        opcode: if scalar { 0x10 } else { 0x6f },
        map: 1,
        pp: if bytes == 8 { 3 } else { 2 },
        w: 0,
        lengths: 3,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let opcode = if scalar {
        if store { 0x11 } else { 0x10 }
    } else if store {
        0x7f
    } else {
        0x6f
    };
    emit(
        out,
        (&form, u32::from(reg.bits)),
        u32::from(reg.number),
        0,
        memory,
        opcode,
        (false, 0),
    )
}

/// Loads 32 bytes as two halves, `vmovdqu` and `vinsertf128`. They were
/// written as halves in most cases, which one load would have to wait for
/// until both have left the store buffer.
fn load_halves(out: &mut Assembler, reg: &Register, memory: &RM) -> Result<(), Error> {
    let number = u32::from(reg.number);
    let form = |opcode, map, pp| VexForm {
        mnemonic: b"transfer",
        layout: L::Move,
        opcode,
        map,
        pp,
        w: 0,
        lengths: 3,
        memory_bits: 0,
        immediate_opcode: 0,
        group: 0,
    };
    let (low, high) = (form(0x6f, 1, 2), form(0x18, 3, 1));
    emit(out, (&low, 128), number, 0, memory, low.opcode, (false, 0))?;
    let mut upper = *memory;
    upper.disp += 16;
    emit(
        out,
        (&high, 256),
        number,
        number,
        &upper,
        high.opcode,
        (true, 1),
    )
}

pub fn encode_vex_form(out: &mut Assembler, inst: &Instruction) -> Result<bool, Error> {
    let mnemonic = inst.mnemonic.as_bytes();
    if matches!(mnemonic, b"vmovd" | b"vmovq") {
        scalar_move(out, inst)?;
        return Ok(true);
    }
    if mnemonic == b"vzeroupper" || mnemonic == b"vzeroall" {
        if !inst.operands.is_empty() || inst.prefix != 0 {
            return fail(inst, b"VEX zero operation takes no operands or prefixes");
        }
        out.byte(0xc5)?;
        out.byte(if mnemonic == b"vzeroupper" {
            0xf8
        } else {
            0xfc
        })?;
        out.byte(0x77)?;
        return Ok(true);
    }
    let mut forms = vex_forms();
    for _family in 0..2 {
        for form in forms {
            if mnemonic == form.mnemonic {
                if inst.prefix != 0 {
                    return fail(inst, b"legacy instruction prefix is invalid before VEX");
                }
                let plan = prepare_vector_encoding(inst, form, 16)?;
                // W selects whether ModRM names the multiplier or the addend.
                if form.layout == L::Fma4 && inst.operands[2].kind == OperandKind::Memory {
                    let mut multiplier = *form;
                    multiplier.w = 0;
                    encode_vex_plan(out, &multiplier, &plan)?;
                } else {
                    encode_vex_plan(out, form, &plan)?;
                }
                return Ok(true);
            }
        }
        forms = vex_fma_forms();
    }
    Ok(false)
}
