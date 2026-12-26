use super::aarch64_logical_immediate_h::logical_immediate;
use super::allocation_cpp::Error;
use super::asm_model_h::*;
use super::backend_error_h::BackendError;
use super::known_integer_h::known_integer;
use super::lowir_assembly_h::{AssemblyModule, AssemblyOperand, AssemblyTemplate};
use super::lowir_instruction_h::{Literal, Value};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind, data_alignment, integer_bits};
use super::mir_h::*;
use super::native_asm_binding_h::{integer_assembly_object, wide_assembly_operand};
use super::native_asm_constraints_h::*;
use super::operands_cpp::host_symbol_access;
use crate::compat::vector;

fn width(ty: Type, bank: RegisterBank) -> u32 {
    if bank == RegisterBank::Vector {
        return if wide_assembly_operand(ty) {
            ty.bytes() as u32 * 8
        } else {
            128
        };
    }
    if ty.is_object() {
        return ty.bytes() as u32 * 8;
    }
    if ty.is_vector() {
        128
    } else if ty.kind() == TypeKind::F32 {
        32
    } else if ty.is_pointer() {
        8 * ty.pointer_bytes()
    } else if ty.kind() == TypeKind::F64 {
        64
    } else {
        8.max(integer_bits(ty.kind()))
    }
}

fn register_domain(
    module: &AssemblyModule,
    operand: &AssemblyOperand,
    alt: &Alternative,
    i386: bool,
    arm: bool,
    clobbers: u64,
    (primary, secondary): (&mut Reg, &mut Reg),
) -> u64 {
    let ty = operand.r#type;
    let integer_object = integer_assembly_object(ty) != TypeKind::Void;
    if (ty.is_object() && !wide_assembly_operand(ty) && !integer_object)
        || ty.is_void()
        || ty.kind() == TypeKind::I128
        || ty.kind() == TypeKind::F80
    {
        return 0;
    }
    if alt.matching != kNoId && alt.group_count == 0 {
        if arm {
            return u64::MAX;
        }
        if integer_object {
            return 0xffcf;
        }
        return (0xffff_ffffu64 << 16)
            | if ty.is_integer() { 0xffu64 << 48 } else { 0 }
            | if ty.is_vector() || wide_assembly_operand(ty) {
                0
            } else {
                0xffcf
            };
    }
    if alt.locations & AL_REGISTER == 0 {
        return 0;
    }
    let mut mask = 0;
    for i in 0..alt.group_count as u32 {
        let group = &module.groups[(alt.first_group + i) as usize];
        if i386 && group.register_count == 2 && ty.kind() == TypeKind::I64 {
            let low = assembly_register_key(&module.registers[group.first_register as usize]);
            let high = assembly_register_key(&module.registers[group.first_register as usize + 1]);
            if low < 8
                && high < 8
                && low != high
                && low != RSP
                && high != RSP
                && low != RBP
                && high != RBP
                && (clobbers & (assembly_register_bit(low) | assembly_register_bit(high))) == 0
            {
                *primary = low;
                *secondary = high;
                mask |= assembly_register_bit(low);
            }
            continue;
        }
        if group.register_count != 1 {
            continue;
        }
        let reg = &module.registers[group.first_register as usize];
        if arm {
            if reg.bank == RegisterBank::Gpr {
                mask |= 1u64 << reg.number;
            } else if reg.bank == RegisterBank::Vector {
                mask |= 1u64 << (32 + reg.number);
            }
            continue;
        }
        let r = assembly_register_key(reg);
        if reg.offset != 0
            || r == kNoReg
            || (reg.bank == RegisterBank::Gpr
                && (ty.is_vector()
                    || (i386 && ty.kind() == TypeKind::I64)
                    || (ty.is_object() && !integer_object)))
            || (reg.bank != RegisterBank::Gpr && integer_object)
            || (reg.bank == RegisterBank::Mask && !ty.is_integer())
            || (reg.bits != 0 && u32::from(reg.bits) != width(ty, reg.bank))
        {
            continue;
        }
        if r != RSP && r != RBP {
            mask |= assembly_register_bit(r);
        }
    }
    mask
}

fn less_equal(a: &Literal, b: &Bits, is_signed: bool) -> bool {
    let sign = if is_signed { 1u64 << 63 } else { 0 };
    if a.high == b.high {
        a.low <= b.low
    } else {
        (a.high ^ sign) < (b.high ^ sign)
    }
}

fn immediate_domain(
    module: &AssemblyModule,
    alt: &Alternative,
    body: &FunctionBody,
    value: Value,
    ty: Type,
    arm: bool,
    bits: &mut Literal,
) -> Result<bool, Error> {
    if alt.locations & AL_IMMEDIATE == 0 {
        return Ok(false);
    }
    if value.kind == ValueKind::Integer {
        *bits = body.literals[value.index as usize];
    } else if !arm || !known_integer(body, value, ty, bits)? {
        return Ok(false);
    }
    if alt.immediate_count == 0 {
        return Ok(true);
    }
    for i in 0..alt.immediate_count as u32 {
        let domain = &module.immediates[(alt.first_immediate + i) as usize];
        let low = Literal {
            low: domain.low.low,
            high: domain.low.high,
        };
        if domain.kind == ImmediateKind::IntegerRange
            && less_equal(
                &low,
                &Bits {
                    low: bits.low,
                    high: bits.high,
                },
                domain.is_signed,
            )
            && less_equal(bits, &domain.high, domain.is_signed)
        {
            return Ok(true);
        }
        if domain.kind == ImmediateKind::ArmAdd || domain.kind == ImmediateKind::ArmSub {
            let negative = domain.kind == ImmediateKind::ArmSub && bits.low != 0;
            let magnitude = if negative {
                bits.low.wrapping_neg()
            } else {
                bits.low
            };
            if bits.high == if negative { u64::MAX } else { 0 }
                && (magnitude <= 4095 || ((magnitude & 4095) == 0 && magnitude >> 12 <= 4095))
            {
                return Ok(true);
            }
        }
        if domain.kind == ImmediateKind::ArmLogical32 || domain.kind == ImmediateKind::ArmLogical64
        {
            let mut field = 0;
            if logical_immediate(
                bits.low,
                if domain.kind == ImmediateKind::ArmLogical32 {
                    32
                } else {
                    64
                },
                &mut field,
            ) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn symbol_value(
    body: &FunctionBody,
    value: Value,
    result: &mut SymbolReference,
    depth: u32,
) -> bool {
    if value.kind == ValueKind::Symbol {
        result.symbol = value.index;
        return true;
    }
    if value.kind != ValueKind::Temp || depth == 64 {
        return false;
    }
    let def = body.temps[value.index as usize].def;
    if def == kNoId {
        return false;
    }
    let inst = &body.instructions[def as usize];
    if inst.op == Opcode::Addr || inst.op == Opcode::Copy {
        return symbol_value(body, inst.ops[0], result, depth + 1);
    }
    if inst.op != Opcode::Index
        || inst.ops[1].kind != ValueKind::Integer
        || !symbol_value(body, inst.ops[0], result, depth + 1)
    {
        return false;
    }
    let bits = &body.literals[inst.ops[1].index as usize];
    let index = bits.low as i64;
    let scale = if inst.r#type.is_object() {
        inst.r#type.bytes()
    } else {
        u64::from(data_alignment(inst.r#type))
    };
    if scale == 0
        || scale > i32::MAX as u64
        || bits.high != if index < 0 { u64::MAX } else { 0 }
        || index < i32::MIN as i64 / scale as i64
        || index > i32::MAX as i64 / scale as i64
    {
        return false;
    }
    result.addend += index * scale as i64;
    result.addend >= i32::MIN as i64 && result.addend <= i32::MAX as i64
}

struct Group {
    registers: u64,
    addresses: u64,
    access: u8,
    early: bool,
    immediate: bool,
    symbol: bool,
    symbol_memory: bool,
    label: bool,
    location: u8,
    assigned: Reg,
    pair_low: Reg,
    pair_high: Reg,
}

impl Default for Group {
    fn default() -> Self {
        Self {
            registers: u64::MAX,
            addresses: 0,
            access: 0,
            early: false,
            immediate: false,
            symbol: false,
            symbol_memory: false,
            label: false,
            location: 0,
            assigned: kNoReg,
            pair_low: kNoReg,
            pair_high: kNoReg,
        }
    }
}

fn assigned_units(group: &Group) -> u64 {
    let mut units = assembly_register_bit(group.assigned);
    if group.location == AL_REGISTER && group.assigned == group.pair_low {
        units |= assembly_register_bit(group.pair_high);
    }
    units
}

fn access(group: &Group) -> u8 {
    if group.location == AL_MEMORY {
        AO_READ
    } else {
        group.access
    }
}

fn conflict(a: &Group, b: &Group) -> bool {
    let aa = access(a);
    let ba = access(b);
    aa & ba & (AO_READ | AO_WRITE) != 0
        || (a.location == AL_REGISTER && a.early && ba & AO_READ != 0)
        || (b.location == AL_REGISTER && b.early && aa & AO_READ != 0)
}

fn available(groups: &[Group], index: usize, mut mask: u64) -> u64 {
    let candidate = &groups[index];
    let mut used = 0;
    for group in groups {
        if group.assigned != kNoReg && conflict(candidate, group) {
            used |= assigned_units(group);
        }
    }
    mask &= !used;
    if candidate.location == AL_REGISTER
        && candidate.pair_high != kNoReg
        && (used & assembly_register_bit(candidate.pair_high)) != 0
    {
        mask &= !assembly_register_bit(candidate.pair_low);
    }
    mask
}

const kPreference: [Reg; 54] = [
    R10, R11, XMM14, XMM15, RAX, RCX, RDX, RSI, RDI, R8, R9, XMM0, XMM1, XMM2, XMM3, XMM4, XMM5,
    XMM6, XMM7, XMM8, XMM9, XMM10, XMM11, XMM12, XMM13, RBX, R12, R13, R14, R15, 32, 33, 34, 35,
    36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55,
];

// Location and physical register are one joint choice.
fn search(groups: &mut [Group], left: u32, work: &mut u32, arm: bool) -> Result<bool, Error> {
    if left == 0 {
        return Ok(true);
    }
    *work += 1;
    if *work > 100000 {
        return Err(BackendError::from_cstr(
            c"assembly constraint search exceeded its work limit",
        )?
        .into());
    }
    let mut selected = 0;
    let mut count = 65;
    for i in 0..groups.len() {
        if groups[i].location != 0 {
            continue;
        }
        groups[i].location = AL_REGISTER;
        let mut n = available(groups, i, groups[i].registers).count_ones();
        groups[i].location = AL_MEMORY;
        n += available(groups, i, groups[i].addresses).count_ones();
        groups[i].location = 0;
        if n == 0 {
            return Ok(false);
        }
        if n < count {
            selected = i;
            count = n;
        }
    }
    for location in [AL_REGISTER, AL_MEMORY] {
        groups[selected].location = location;
        let mask = available(
            groups,
            selected,
            if location == AL_REGISTER {
                groups[selected].registers
            } else {
                groups[selected].addresses
            },
        );
        let candidates = if arm { 64 } else { kPreference.len() };
        let preferred = (0..candidates).map(|i| if arm { i as Reg } else { kPreference[i] });
        for r in preferred {
            if (mask & assembly_register_bit(r)) == 0 {
                continue;
            }
            groups[selected].assigned = r;
            if search(groups, left - 1, work, arm)? {
                return Ok(true);
            }
            groups[selected].assigned = kNoReg;
        }
    }
    groups[selected].location = 0;
    Ok(false)
}

fn column(
    (module, definition, column): (&AssemblyModule, &AssemblyTemplate, u32),
    clobbers: u64,
    body: &FunctionBody,
    arguments: &[Value],
    kernel_memory: Option<&Program>,
    (result, sources): (&mut AssemblyBinding, &[u32]),
    work: &mut u32,
) -> Result<bool, Error> {
    let definition = &definition.base_;
    let arm = definition.dialect == Dialect::AArch64;
    let usable = if arm {
        kAArch64FixedRegisters
    } else if body.pointer_bytes == 4 {
        (0xffu64 << XMM0) | 0xcf
    } else {
        u64::MAX
    };
    let count = definition.operand_count as usize;
    let mut roots = Vec::new();
    vector::assign(&mut roots, count, 0u32)?;
    let mut vertices = Vec::new();
    vector::assign(&mut vertices, count, kNoId)?;
    let mut matched = Vec::new();
    vector::assign(&mut matched, count, 0u8)?;
    vector::assign(&mut result.constants, count, Literal { low: 0, high: 0 })?;
    vector::assign(&mut result.symbols, count, SymbolReference::default())?;
    for i in 0..count {
        let op = &module.operands[definition.first_operand as usize + i].base_;
        roots[i] = if op.flags & (AO_FLAG | AO_EXIT_TAG) != 0 {
            i as u32
        } else {
            module.alternatives[(op.first_alternative + column) as usize].matching
        };
        if roots[i] == kNoId {
            roots[i] = i as u32;
        } else if roots[i] != i as u32 {
            matched[roots[i] as usize] = 1;
        }
    }
    let mut groups = Vec::new();
    for i in 0..count {
        let operand = &module.operands[definition.first_operand as usize + i];
        let op = &operand.base_;
        if op.flags & (AO_FLAG | AO_EXIT_TAG) != 0 {
            continue;
        }
        let alt = &module.alternatives[(op.first_alternative + column) as usize];
        let root = roots[i] as usize;
        let vertex = &mut vertices[root];
        if *vertex == kNoId {
            *vertex = groups.len() as u32;
            vector::push(&mut groups, Group::default())?;
        }
        let group = &mut groups[*vertex as usize];
        if alt.locations == AL_LABEL {
            let value = arguments[op.input as usize];
            if value.kind != ValueKind::Integer
                || body.literals[value.index as usize].high != 0
                || body.literals[value.index as usize].low == 0
                || body.literals[value.index as usize].low > i32::MAX as u64
            {
                return Err(BackendError::from_cstr(
                    c"assembly label requires a positive i32 exit tag",
                )?
                .into());
            }
            result.constants[i] = body.literals[value.index as usize];
            group.registers = 0;
            group.label = true;
            continue;
        }
        group.registers &= register_domain(
            module,
            operand,
            alt,
            body.pointer_bytes == 4,
            arm,
            clobbers,
            (&mut group.pair_low, &mut group.pair_high),
        ) & usable
            & !clobbers;
        if arm && alt.group_count > 1 {
            group.registers &= kAArch64BindingRegisters;
        }
        group.access |= op.flags & (AO_READ | AO_WRITE);
        group.early |= alt.early_write;
        if matched[root] == 0 {
            let source_operand = &module.operands[(definition.first_operand + sources[i]) as usize];
            let source = &source_operand.base_;
            let shared_storage = op.output == kNoId
                || (op.input != kNoId
                    && arguments[source.input as usize] == arguments[op.output as usize]);
            let address = (source.input_storage && source.input != kNoId && shared_storage)
                || (op.flags & AO_READ == 0 && op.output != kNoId);
            if alt.locations & AL_MEMORY != 0 && op.flags & AO_NO_MEMORY == 0 && address {
                let addresses = if arm {
                    0x1fffffff & kAArch64BindingRegisters
                } else {
                    0xffcf & usable
                };
                group.addresses = addresses & !clobbers;
                if let Some(program) = kernel_memory {
                    let input = if source.input_storage {
                        source.input
                    } else {
                        op.output
                    };
                    let mut reference = SymbolReference::default();
                    if symbol_value(body, arguments[input as usize], &mut reference, 0)
                        && host_symbol_access(program, reference.symbol, false, true)
                            == SymbolAccess::Direct
                    {
                        result.symbols[i] = reference;
                        group.symbol_memory = true;
                    }
                }
            }
            if op.flags & (AO_READ | AO_WRITE) == AO_READ && !source.input_storage {
                group.immediate = immediate_domain(
                    module,
                    alt,
                    body,
                    arguments[source.input as usize],
                    source_operand.r#type,
                    arm,
                    &mut result.constants[i],
                )?;
                group.symbol = alt.locations & AL_SYMBOL != 0
                    && symbol_value(
                        body,
                        arguments[source.input as usize],
                        &mut result.symbols[i],
                        0,
                    );
            }
        }
    }
    let mut pending = 0;
    for group in &mut groups {
        if group.immediate || group.symbol || group.label {
            group.location = if group.label {
                AL_LABEL
            } else if group.symbol {
                AL_SYMBOL
            } else {
                AL_IMMEDIATE
            };
        } else if group.symbol_memory {
            group.location = AL_MEMORY;
        } else {
            pending += 1;
        }
    }
    if !search(&mut groups, pending, work, arm)? {
        return Ok(false);
    }
    vector::assign(&mut result.registers, count, kNoReg)?;
    result.second_registers.clear();
    vector::assign(&mut result.locations, count, 0)?;
    for (i, &root) in roots.iter().enumerate() {
        if vertices[root as usize] != kNoId {
            let group = &groups[vertices[root as usize] as usize];
            result.registers[i] = group.assigned;
            result.locations[i] = group.location;
            if group.location == AL_REGISTER
                && group.pair_high != kNoReg
                && group.assigned == group.pair_low
            {
                if result.second_registers.is_empty() {
                    vector::assign(&mut result.second_registers, count, kNoReg)?;
                }
                result.second_registers[i] = group.pair_high;
            }
        }
    }
    vector::assign_copy(&mut result.sources, sources)?;
    Ok(true)
}

pub fn assign_assembly_operands(
    module: &AssemblyModule,
    definition: &AssemblyTemplate,
    clobbers: u64,
    body: &FunctionBody,
    arguments: &[Value],
    kernel_memory: Option<&Program>,
) -> Result<AssemblyBinding, Error> {
    let mut columns = 1;
    for i in 0..definition.base_.operand_count {
        let operand = &module.operands[(definition.base_.first_operand + i) as usize].base_;
        if operand.flags & (AO_FLAG | AO_EXIT_TAG) == 0 {
            columns = u32::from(operand.alternative_count);
        }
    }
    let mut work = 0;
    let mut result = AssemblyBinding::default();
    let mut sources = Vec::new();
    vector::assign(&mut sources, definition.base_.operand_count as usize, 0u32)?;
    let mut pairs = Vec::new();
    for i in 0..definition.base_.operand_count {
        sources[i as usize] = i;
        let operand = &module.operands[(definition.base_.first_operand + i) as usize];
        if operand.base_.flags & AO_COMMUTATIVE != 0 {
            let other = &module.operands[(definition.base_.first_operand + i + 1) as usize];
            if operand.r#type == other.r#type {
                vector::push(&mut pairs, i)?;
            }
        }
    }
    let mut swapped = Vec::new();
    vector::assign(&mut swapped, pairs.len().div_ceil(64), 0u64)?;
    loop {
        for c in 0..columns {
            work += 1;
            if work > 100000 {
                return Err(BackendError::from_cstr(
                    c"assembly constraint search exceeded its work limit",
                )?
                .into());
            }
            if column(
                (module, definition, c),
                clobbers,
                body,
                arguments,
                kernel_memory,
                (&mut result, &sources),
                &mut work,
            )? {
                return Ok(result);
            }
        }
        let mut pair = 0;
        while pair < pairs.len() {
            let i = pairs[pair] as usize;
            sources.swap(i, i + 1);
            let bit = 1u64 << (pair % 64);
            swapped[pair / 64] ^= bit;
            if swapped[pair / 64] & bit != 0 {
                break;
            }
            pair += 1;
        }
        if pair == pairs.len() {
            break;
        }
    }
    Err(BackendError::from_cstr(
        c"assembly constraints are unsupported or have no valid joint assignment",
    )?
    .into())
}
