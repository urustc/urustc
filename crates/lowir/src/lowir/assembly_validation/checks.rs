//! Translation of dev/src/lowir/assembly_validation.cpp.
use super::asm_model_h::*;
use super::lowir_assembly_h::{AssemblyModule, AssemblyTemplate};
use super::lowir_types_h::{Type, TypeKind};
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;
fn invalid(message: &'static CStr, error: &mut Option<&'static CStr>) -> bool {
    *error = Some(message);
    false
}
fn slice(first: u32, count: u32, size: usize) -> bool {
    first as usize <= size && count as usize <= size - first as usize
}
fn register_view(reg: &Register) -> bool {
    let bank = reg.bank.0 as usize;
    let counts = [32, 32, 8, 8, 8, 8, 6, 16, 16];
    if bank >= counts.len() || reg.number >= counts[bank] {
        return false;
    }
    if reg.offset != 0 {
        return reg.bank == RegisterBank::Gpr && reg.number < 4 && reg.bits == 8 && reg.offset == 8;
    }
    if reg.bits == 0 {
        return true;
    }
    match reg.bank {
        RegisterBank::Gpr | RegisterBank::Mask => {
            reg.bits == 8 || reg.bits == 16 || reg.bits == 32 || reg.bits == 64
        }
        RegisterBank::Vector => reg.bits == 128 || reg.bits == 256 || reg.bits == 512,
        RegisterBank::X87 => reg.bits == 80,
        RegisterBank::Mmx | RegisterBank::Control | RegisterBank::Debug => reg.bits == 64,
        RegisterBank::Tile => reg.bits == 8192,
        RegisterBank::Segment => reg.bits == 16,
        _ => false,
    }
}
fn integer_range(value: &Immediate) -> bool {
    if value.low.high != value.high.high {
        let sign = if value.is_signed { 1u64 << 63 } else { 0 };
        return (value.low.high ^ sign) < (value.high.high ^ sign);
    }
    value.low.low <= value.high.low
}
fn register_units(reg: &Register) -> u16 {
    if reg.bits == 0 {
        return 0xffff;
    }
    if reg.bank == RegisterBank::Gpr || reg.bank == RegisterBank::Mask {
        return (((1u32 << (reg.bits / 8)) - 1) << (reg.offset / 8)) as u16;
    }
    if reg.bank == RegisterBank::Vector {
        return ((1u32 << (reg.bits / 128)) - 1) as u16;
    }
    1
}
fn register_group(module: &AssemblyModule, group: &RegisterGroup) -> bool {
    if group.register_count == 0
        || !slice(
            group.first_register,
            group.register_count as u32,
            module.registers.len(),
        )
    {
        return false;
    }
    let mut used = [0u16; 9 * 32];
    for i in 0..group.register_count as u32 {
        let reg = &module.registers[group.first_register.wrapping_add(i) as usize];
        if reg.bits == 0 && group.register_count != 1 {
            return false;
        }
        let unit = reg.bank.0 as usize * 32 + reg.number as usize;
        let mask = register_units(reg);
        if used[unit] & mask != 0 {
            return false;
        }
        used[unit] |= mask;
    }
    true
}
fn tables(module: &AssemblyModule, error: &mut Option<&'static CStr>) -> bool {
    for reg in &module.registers {
        if !register_view(reg) {
            return invalid(c"invalid assembly register view", error);
        }
    }
    for reg in &module.clobbers {
        if !register_view(reg) {
            return invalid(c"invalid assembly register clobber", error);
        }
    }
    for group in &module.groups {
        if !register_group(module, group) {
            return invalid(c"invalid assembly register group", error);
        }
    }
    for value in &module.immediates {
        if value.kind.0 > ImmediateKind::ArmLogical64.0 {
            return invalid(c"invalid assembly immediate domain", error);
        }
        if value.kind == ImmediateKind::IntegerRange && !integer_range(value) {
            return invalid(c"reversed assembly immediate range", error);
        }
    }
    for alt in &module.alternatives {
        if alt.locations & !(AL_REGISTER | AL_MEMORY | AL_IMMEDIATE | AL_SYMBOL | AL_LABEL) != 0
            || !slice(alt.first_group, alt.group_count as u32, module.groups.len())
            || !slice(
                alt.first_immediate,
                alt.immediate_count as u32,
                module.immediates.len(),
            )
        {
            return invalid(c"invalid assembly alternative", error);
        }
        if alt.matching == kNoId && alt.locations == 0 {
            return invalid(c"assembly alternative has no location", error);
        }
        if alt.locations & AL_REGISTER != 0 && alt.group_count == 0 && alt.matching == kNoId {
            return invalid(c"assembly register alternative has no domain", error);
        }
        if alt.group_count != 0 && alt.locations & AL_REGISTER == 0 {
            return invalid(
                c"assembly register domain without a register location",
                error,
            );
        }
        if alt.immediate_count != 0 && alt.locations & (AL_IMMEDIATE | AL_SYMBOL) == 0 {
            return invalid(
                c"assembly immediate domain without an immediate location",
                error,
            );
        }
    }
    true
}
#[derive(Clone, Copy)]
struct Argument {
    r#type: Type,
    present: bool,
}
fn argument(
    arguments: &mut [Argument],
    index: u32,
    r#type: Type,
    error: &mut Option<&'static CStr>,
) -> bool {
    if index == kNoId {
        return true;
    }
    let arg = &mut arguments[index as usize];
    if arg.present && arg.r#type != r#type {
        return invalid(c"inconsistent assembly argument types", error);
    }
    arg.r#type = r#type;
    arg.present = true;
    true
}
fn operand(
    module: &AssemblyModule,
    site: &AssemblyTemplate,
    index: u32,
    arguments: &mut [Argument],
    columns: &mut u32,
    error: &mut Option<&'static CStr>,
) -> bool {
    let op = &module.operands[site.base_.first_operand.wrapping_add(index) as usize];
    let base = &op.base_;
    if op.r#type.kind() > TypeKind::Obj
        || base.flags
            & !(AO_READ
                | AO_WRITE
                | AO_COMMUTATIVE
                | AO_FLAG
                | AO_VOLATILE
                | AO_NO_MEMORY
                | AO_EXIT_TAG)
            != 0
        || !slice(
            base.first_alternative,
            base.alternative_count as u32,
            module.alternatives.len(),
        )
        || (base.input != kNoId && base.input >= site.base_.argument_count)
        || (base.output != kNoId && base.output >= site.base_.argument_count)
    {
        return invalid(c"invalid assembly operand boundary", error);
    }
    if base.flags & (AO_READ | AO_WRITE) == 0
        || ((base.flags & AO_READ != 0) != (base.input != kNoId))
        || (base.output != kNoId && base.flags & AO_WRITE == 0)
        || (base.input_storage && base.flags & AO_READ == 0)
    {
        return invalid(c"inconsistent assembly operand access", error);
    }
    if base.flags & AO_FLAG != 0 {
        if base.flags & AO_EXIT_TAG != 0
            || base.flags & (AO_READ | AO_WRITE) != AO_WRITE
            || base.alternative_count != 0
            || base.condition >= 16
            || op.r#type.kind() < TypeKind::I1
            || op.r#type.kind() > TypeKind::I128
        {
            return invalid(c"invalid assembly flag output", error);
        }
    } else if base.flags & AO_EXIT_TAG != 0 {
        if base.flags != (AO_WRITE | AO_EXIT_TAG)
            || op.r#type.kind() != TypeKind::I32
            || base.output == kNoId
            || base.alternative_count != 0
            || base.input_storage
            || base.condition != 0
        {
            return invalid(c"invalid assembly exit-tag output", error);
        }
    } else if base.alternative_count == 0 {
        return invalid(c"assembly operand has no alternatives", error);
    }
    if base.alternative_count != 0 {
        if *columns != 0 && *columns != base.alternative_count as u32 {
            return invalid(c"assembly alternative columns disagree", error);
        }
        *columns = base.alternative_count as u32;
    }
    if base.flags & AO_COMMUTATIVE != 0
        && (index.wrapping_add(1) == site.base_.operand_count
            || base.flags & (AO_READ | AO_WRITE) != AO_READ
            || module.operands
                [site.base_.first_operand.wrapping_add(index).wrapping_add(1) as usize]
                .base_
                .flags
                & (AO_READ | AO_WRITE | AO_COMMUTATIVE)
                != AO_READ)
    {
        return invalid(c"invalid assembly commutative pair", error);
    }
    let ptr = Type::scalar(TypeKind::Ptr);
    if !argument(
        arguments,
        base.input,
        if base.input_storage { ptr } else { op.r#type },
        error,
    ) || !argument(arguments, base.output, ptr, error)
    {
        return false;
    }
    for i in 0..base.alternative_count as u32 {
        let alt = &module.alternatives[base.first_alternative.wrapping_add(i) as usize];
        if alt.locations & AL_LABEL != 0
            && (alt.locations != AL_LABEL
                || base.flags != AO_READ
                || op.r#type.kind() != TypeKind::I32
                || base.input_storage
                || alt.matching != kNoId
                || alt.early_write)
        {
            return invalid(c"invalid assembly label operand", error);
        }
        if alt.matching != kNoId
            && (alt.matching >= site.base_.operand_count
                || alt.matching == index
                || base.flags & (AO_READ | AO_WRITE) != AO_READ
                || module.operands[site.base_.first_operand.wrapping_add(alt.matching) as usize]
                    .base_
                    .flags
                    & AO_WRITE
                    == 0)
        {
            return invalid(c"invalid assembly matching operand", error);
        }
        if alt.early_write && base.flags & AO_WRITE == 0 {
            return invalid(c"early write on an assembly input", error);
        }
        if op.r#type.is_void() && alt.locations != AL_LABEL {
            return invalid(c"void assembly data operand", error);
        }
    }
    true
}
fn template_packet(
    module: &AssemblyModule,
    site: &AssemblyTemplate,
    error: &mut Option<&'static CStr>,
) -> Result<bool, BadAlloc> {
    let properties = AP_SIDE_EFFECT
        | AP_DUPLICABLE
        | AP_STACK
        | AP_RED_ZONE
        | AP_UNWIND
        | AP_NORETURN
        | AP_INLINE_COST_SMALL;
    let states = AS_CONDITION_FLAGS
        | AS_X87_STATUS
        | AS_MXCSR_STATUS
        | AS_X87_CONTROL
        | AS_MXCSR_CONTROL
        | AS_DIRECTION_FLAG;
    let base = &site.base_;
    if u32::from(base.dialect.0) >= kDialectCount
        || base.memory.0 > Memory::ReadWrite.0
        || base.environment as usize > module.globals.len()
        || base.properties & !properties != 0
        || (base.state_read | base.state_write) & !states != 0
        || !slice(
            base.first_operand,
            base.operand_count,
            module.operands.len(),
        )
        || !slice(base.first_piece, base.piece_count, module.pieces.len())
        || !slice(
            base.first_clobber,
            base.clobber_count,
            module.clobbers.len(),
        )
    {
        return Ok(invalid(c"invalid assembly template boundary", error));
    }
    if base.argument_count as u64 > base.operand_count as u64 * 2 {
        return Ok(invalid(
            c"assembly argument count exceeds its operands",
            error,
        ));
    }
    let mut arguments = Vec::new();
    vector::resize(
        &mut arguments,
        base.argument_count as usize,
        Argument {
            r#type: Type::scalar(TypeKind::Void),
            present: false,
        },
    )?;
    let mut columns = 0;
    for i in 0..base.operand_count {
        if !operand(module, site, i, &mut arguments, &mut columns, error) {
            return Ok(false);
        }
    }
    let mut labels = 0u32;
    let mut selectors = 0u32;
    for i in 0..base.operand_count {
        let op = &module.operands[base.first_operand.wrapping_add(i) as usize];
        let ob = &op.base_;
        if base.properties & AP_NORETURN != 0 && ob.flags & AO_WRITE != 0 {
            return Ok(invalid(c"nonreturning assembly cannot have outputs", error));
        }
        selectors = selectors.wrapping_add((ob.flags & AO_EXIT_TAG != 0) as u32);
        let mut label = false;
        let mut other = false;
        for a in 0..ob.alternative_count as u32 {
            let locations =
                module.alternatives[ob.first_alternative.wrapping_add(a) as usize].locations;
            label = label || locations == AL_LABEL;
            other = other || locations != AL_LABEL;
        }
        if label
            && (other
                || ob.flags & AO_COMMUTATIVE != 0
                || (i != 0
                    && module.operands
                        [base.first_operand.wrapping_add(i).wrapping_sub(1) as usize]
                        .base_
                        .flags
                        & AO_COMMUTATIVE
                        != 0))
        {
            return Ok(invalid(
                c"assembly labels cannot mix locations or commutative pairs",
                error,
            ));
        }
        labels = labels.wrapping_add(label as u32);
    }
    if labels != 0 && base.properties & AP_UNWIND != 0 {
        return Ok(invalid(
            c"unwinding assembly cannot have label operands",
            error,
        ));
    }
    if (labels != 0 && selectors != 1) || (labels == 0 && selectors != 0) {
        return Ok(invalid(
            c"assembly labels require exactly one exit-tag output",
            error,
        ));
    }
    for arg in &arguments {
        if !arg.present {
            return Ok(invalid(c"unreferenced assembly invocation argument", error));
        }
    }
    for i in 0..base.piece_count {
        let piece = &module.pieces[base.first_piece.wrapping_add(i) as usize];
        if piece.kind.0 > PieceKind::Unique.0 || piece.format.0 > Format::Address.0 {
            return Ok(invalid(c"invalid assembly template piece", error));
        }
        if piece.kind == PieceKind::Text && !slice(piece.first, piece.count, module.text.len()) {
            return Ok(invalid(c"assembly text piece is out of bounds", error));
        }
        if piece.kind == PieceKind::Operand
            && (piece.operand >= base.operand_count
                || module.operands[base.first_operand.wrapping_add(piece.operand) as usize]
                    .base_
                    .flags
                    & (AO_FLAG | AO_EXIT_TAG)
                    != 0)
        {
            return Ok(invalid(c"invalid assembly operand reference", error));
        }
        if piece.kind == PieceKind::Operand {
            let op = &module.operands[base.first_operand.wrapping_add(piece.operand) as usize];
            let label = op.base_.alternative_count != 0
                && module.alternatives[op.base_.first_alternative as usize].locations == AL_LABEL;
            if (piece.format == Format::Label && !label)
                || (label
                    && ((piece.format != Format::Default && piece.format != Format::Label)
                        || piece.bits != 0
                        || piece.offset != 0))
            {
                return Ok(invalid(c"invalid assembly label formatting", error));
            }
        }
    }
    Ok(true)
}
pub fn validate_assembly_module(
    module: &AssemblyModule,
    error: &mut Option<&'static CStr>,
) -> Result<bool, BadAlloc> {
    *error = None;
    if !tables(module, error) {
        return Ok(false);
    }
    for site in &module.templates {
        if !template_packet(module, site, error)? {
            return Ok(false);
        }
    }
    Ok(true)
}
