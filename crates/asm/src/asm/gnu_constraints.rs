use super::asm_model_h::*;
use super::asm_registers_h::parse_register;
use super::assembly_module_text_h::ModuleError;
use super::assembly_packet_h::{GnuOperand, PacketBuilder, fixed_bank};
use super::target_model_h::Architecture;
use super::x86_asm_model_h::gnu_integer_ranges;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

fn fail(message: &ByteString) -> ModuleError {
    ModuleError::assembly(message.as_bytes(), 1, 1)
}

fn registers(
    packet: &mut PacketBuilder,
    alt: &mut Alternative,
    bank: RegisterBank,
    mut mask: u32,
) -> Result<(), BadAlloc> {
    while mask != 0 {
        let r = mask.trailing_zeros();
        let group = RegisterGroup {
            first_register: packet.registers.len() as u32,
            register_count: 1,
        };
        vector::push(
            &mut packet.registers,
            Register {
                bank,
                number: r as u8,
                bits: 0,
                offset: 0,
            },
        )?;
        vector::push(&mut packet.groups, group)?;
        alt.group_count = alt.group_count.wrapping_add(1);
        mask &= mask - 1;
    }
    alt.locations |= AL_REGISTER;
    Ok(())
}

fn accumulator_pair(
    packet: &mut PacketBuilder,
    alternative: &mut Alternative,
    bits: u32,
) -> Result<(), ModuleError> {
    if bits <= 32 {
        registers(packet, alternative, RegisterBank::Gpr, 0x5)?;
        return Ok(());
    }
    if bits != 64 {
        return Err(fail(&ByteString::from_bytes(
            b"i386 A constraint requires an integer no wider than EDX:EAX",
        )?));
    }
    let group = RegisterGroup {
        first_register: packet.registers.len() as u32,
        register_count: 2,
    };
    vector::push(
        &mut packet.registers,
        Register {
            bank: RegisterBank::Gpr,
            number: 0,
            bits: 32,
            offset: 0,
        },
    )?;
    vector::push(
        &mut packet.registers,
        Register {
            bank: RegisterBank::Gpr,
            number: 2,
            bits: 32,
            offset: 0,
        },
    )?;
    vector::push(&mut packet.groups, group)?;
    alternative.group_count = alternative.group_count.wrapping_add(1);
    alternative.locations |= AL_REGISTER;
    Ok(())
}

fn range(
    packet: &mut PacketBuilder,
    alt: &mut Alternative,
    low: i64,
    high: i64,
) -> Result<(), BadAlloc> {
    let value = Immediate {
        kind: ImmediateKind::IntegerRange,
        is_signed: true,
        low: Bits {
            low: low as u64,
            high: if low < 0 { u64::MAX } else { 0 },
        },
        high: Bits {
            low: high as u64,
            high: if high < 0 { u64::MAX } else { 0 },
        },
    };
    vector::push(&mut packet.immediates, value)?;
    alt.immediate_count = alt.immediate_count.wrapping_add(1);
    alt.locations |= AL_IMMEDIATE;
    Ok(())
}

fn immediate(
    packet: &mut PacketBuilder,
    alt: &mut Alternative,
    code: u8,
) -> Result<bool, BadAlloc> {
    if matches!(code, b'i' | b'n' | b'g' | b'X') {
        let value = Immediate {
            kind: ImmediateKind::IntegerRange,
            is_signed: true,
            low: Bits {
                low: 0,
                high: 1 << 63,
            },
            high: Bits {
                low: u64::MAX,
                high: (1 << 63) - 1,
            },
        };
        vector::push(&mut packet.immediates, value)?;
        alt.immediate_count = alt.immediate_count.wrapping_add(1);
        alt.locations |= AL_IMMEDIATE;
        if code != b'n' {
            alt.locations |= AL_SYMBOL;
        }
        return Ok(true);
    }
    let mut found = false;
    for entry in gnu_integer_ranges() {
        if entry.constraint == code {
            range(packet, alt, entry.low, entry.high)?;
            found = true;
        }
    }
    Ok(found)
}

fn restrict_register(
    packet: &mut PacketBuilder,
    alt: &mut Alternative,
    first_register: usize,
    code: u8,
) -> Result<(), BadAlloc> {
    let (bank, reg) = fixed_bank(code);
    let mut allowed = alt.matching != kNoId;
    for i in 0..u32::from(alt.group_count) {
        let candidate = &packet.registers
            [packet.groups[(alt.first_group + i) as usize].first_register as usize];
        allowed = allowed || (candidate.bank == bank && candidate.number == reg);
    }
    packet.registers.truncate(first_register);
    packet.groups.truncate(alt.first_group as usize);
    packet.immediates.truncate(alt.first_immediate as usize);
    alt.group_count = 0;
    alt.immediate_count = 0;
    alt.locations = 0;
    if allowed {
        registers(packet, alt, bank, 1 << reg)?;
    }
    Ok(())
}

fn discard_unavailable_columns(packet: &mut PacketBuilder) -> Result<(), ModuleError> {
    let mut columns = 0;
    for op in &packet.operands {
        if op.alternative_count != 0 {
            columns = op.alternative_count as usize;
            break;
        }
    }
    let mut available = Vec::<u8>::new();
    vector::assign(&mut available, columns, 1)?;
    for op in &packet.operands {
        if op.alternative_count == 0 {
            continue;
        }
        if op.alternative_count as usize != columns {
            return Err(fail(&ByteString::from_bytes(
                b"assembly alternative columns disagree",
            )?));
        }
        for (i, available) in available.iter_mut().enumerate() {
            let candidate = &packet.alternatives[op.first_alternative as usize + i];
            *available &= u8::from(candidate.locations != 0 || candidate.matching != kNoId);
        }
    }
    let mut next = 0;
    for op in &mut packet.operands {
        if op.alternative_count == 0 {
            continue;
        }
        let old = op.first_alternative as usize;
        op.first_alternative = next as u32;
        for (i, &available) in available.iter().enumerate() {
            if available != 0 {
                packet.alternatives[next] = packet.alternatives[old + i];
                next += 1;
            }
        }
        op.alternative_count = (next as u32 - op.first_alternative) as u16;
    }
    if next == 0 {
        return Err(fail(&ByteString::from_bytes(
            b"local assembly register has no compatible constraint column",
        )?));
    }
    packet.alternatives.truncate(next);
    Ok(())
}

fn aarch64_constraint(
    packet: &mut PacketBuilder,
    alt: &mut Alternative,
    code: u8,
    link_register: bool,
) -> Result<bool, BadAlloc> {
    match code {
        b'r' | b'p' => registers(
            packet,
            alt,
            RegisterBank::Gpr,
            if link_register { 1 << 30 } else { 0x1fff_ffff },
        )?,
        b'w' | b'x' | b'y' => registers(
            packet,
            alt,
            RegisterBank::Vector,
            if code == b'y' {
                0xffff
            } else if code == b'x' {
                0xff
            } else {
                u32::MAX
            },
        )?,
        b'm' | b'o' | b'Q' => alt.locations |= AL_MEMORY,
        b'S' => alt.locations |= AL_SYMBOL,
        b'Z' => range(packet, alt, 0, 0)?,
        b'I' | b'J' | b'K' | b'L' => {
            let domain = Immediate {
                kind: if code == b'I' {
                    ImmediateKind::ArmAdd
                } else if code == b'J' {
                    ImmediateKind::ArmSub
                } else if code == b'K' {
                    ImmediateKind::ArmLogical32
                } else {
                    ImmediateKind::ArmLogical64
                },
                ..Immediate::default()
            };
            vector::push(&mut packet.immediates, domain)?;
            alt.immediate_count = alt.immediate_count.wrapping_add(1);
            alt.locations |= AL_IMMEDIATE;
        }
        b'g' | b'X' => {
            registers(
                packet,
                alt,
                RegisterBank::Gpr,
                if link_register { 1 << 30 } else { 0x1fff_ffff },
            )?;
            alt.locations |= AL_MEMORY;
            return immediate(packet, alt, code);
        }
        b'i' | b'n' => return immediate(packet, alt, code),
        _ => return Ok(false),
    }
    Ok(true)
}

fn constraints(
    packet: &mut PacketBuilder,
    source: &[GnuOperand],
    architecture: Architecture,
) -> Result<(), ModuleError> {
    let i386 = architecture == Architecture::I386;
    let arm = architecture == Architecture::AArch64;
    let mut unavailable = false;
    for input in source {
        if input.label {
            append_label_operand(packet)?;
            continue;
        }
        let (constraint, mut operand, mut pos) = begin_operand(packet, input)?;
        if input.output && constraint.starts_with(b"=@cc") {
            append_flag_output(packet, constraint, operand)?;
            continue;
        }
        loop {
            let mut early = false;
            let first_register = packet.registers.len();
            let mut alternative = Alternative {
                first_group: packet.groups.len() as u32,
                first_immediate: packet.immediates.len() as u32,
                ..Alternative::default()
            };
            while pos < constraint.len() && constraint[pos] != b',' {
                let c = constraint[pos];
                pos += 1;
                if c == b'&' {
                    if !input.output {
                        return Err(fail(&ByteString::from_bytes(
                            b"early-clobber modifier requires an output",
                        )?));
                    }
                    early = true;
                    continue;
                }
                if c == b'%' {
                    operand.flags |= AO_COMMUTATIVE;
                    continue;
                }
                if c == b'[' {
                    let first = pos;
                    while pos < constraint.len() && constraint[pos] != b']' {
                        pos += 1;
                    }
                    if pos == constraint.len() || input.output {
                        return Err(fail(&ByteString::from_bytes(
                            b"invalid named assembly matching constraint",
                        )?));
                    }
                    let name = ByteString::from_bytes(&constraint[first..pos])?;
                    pos += 1;
                    for (i, prior) in source.iter().enumerate() {
                        if prior.output
                            && !name.is_empty()
                            && prior.name.as_bytes() == name.as_bytes()
                        {
                            alternative.matching = i as u32;
                        }
                    }
                    if alternative.matching == kNoId {
                        return Err(fail(&ByteString::from_bytes(
                            b"named assembly matching constraint does not name an output",
                        )?));
                    }
                    continue;
                }
                if c.is_ascii_digit() {
                    if input.output {
                        return Err(fail(&ByteString::from_bytes(
                            b"assembly output cannot have a matching constraint",
                        )?));
                    }
                    pos -= 1;
                    let mut matching = 0u64;
                    while pos < constraint.len() && constraint[pos].is_ascii_digit() {
                        matching = matching
                            .wrapping_mul(10)
                            .wrapping_add(u64::from(constraint[pos] - b'0'));
                        if matching >= source.len() as u64 {
                            return Err(fail(&ByteString::from_bytes(
                                b"assembly matching operand is out of range",
                            )?));
                        }
                        pos += 1;
                    }
                    if !source[matching as usize].output {
                        return Err(fail(&ByteString::from_bytes(
                            b"assembly matching constraint does not name an output",
                        )?));
                    }
                    alternative.matching = matching as u32;
                    continue;
                }
                if matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'!' | b'?') {
                    continue;
                }
                if arm {
                    if !aarch64_constraint(packet, &mut alternative, c, input.fixed_register == 31)?
                    {
                        let mut message = ByteString::from_bytes(
                            b"AArch64 GNU assembly constraint is not implemented yet: ",
                        )?;
                        message.push_back(c)?;
                        return Err(fail(&message));
                    }
                    continue;
                }
                let fixed: Option<&[u8]> = match c {
                    b'a' => Some(b"rax"),
                    b'b' => Some(b"rbx"),
                    b'c' => Some(b"rcx"),
                    b'd' => Some(b"rdx"),
                    b'S' => Some(b"rsi"),
                    b'D' => Some(b"rdi"),
                    _ => None,
                };
                if let Some(fixed) = fixed {
                    let mut reg = Register::default();
                    parse_register(fixed, 3, &mut reg);
                    registers(packet, &mut alternative, RegisterBank::Gpr, 1 << reg.number)?;
                } else if matches!(c, b'r' | b'q') {
                    registers(
                        packet,
                        &mut alternative,
                        RegisterBank::Gpr,
                        if i386 {
                            if c == b'q' || input.bits == 8 {
                                0xf
                            } else {
                                0xef
                            }
                        } else {
                            0xffef
                        },
                    )?;
                } else if c == b'Q' {
                    registers(packet, &mut alternative, RegisterBank::Gpr, 0xf)?;
                } else if c == b'R' {
                    registers(packet, &mut alternative, RegisterBank::Gpr, 0xef)?;
                } else if c == b'A' && i386 {
                    accumulator_pair(packet, &mut alternative, input.bits)?;
                } else if matches!(c, b'x' | b'v') {
                    registers(
                        packet,
                        &mut alternative,
                        RegisterBank::Vector,
                        if i386 {
                            0xff
                        } else if c == b'v' {
                            u32::MAX
                        } else {
                            0xffff
                        },
                    )?;
                } else if c == b'k' {
                    registers(packet, &mut alternative, RegisterBank::Mask, 0xff)?;
                } else if c == b'Y' && pos < constraint.len() && constraint[pos] == b'k' {
                    pos += 1;
                    registers(packet, &mut alternative, RegisterBank::Mask, 0xfe)?;
                } else if matches!(c, b'm' | b'o') {
                    alternative.locations |= AL_MEMORY;
                } else if matches!(c, b'g' | b'X') {
                    registers(
                        packet,
                        &mut alternative,
                        RegisterBank::Gpr,
                        if i386 {
                            if input.bits == 8 { 0xf } else { 0xef }
                        } else {
                            0xffef
                        },
                    )?;
                    alternative.locations |= AL_MEMORY;
                    if !input.output {
                        immediate(packet, &mut alternative, c)?;
                    }
                } else if immediate(packet, &mut alternative, c)? {
                    continue;
                } else {
                    let mut message = ByteString::from_bytes(
                        b"GNU assembly constraint is not implemented yet: ",
                    )?;
                    message.push_back(c)?;
                    return Err(fail(&message));
                }
            }
            alternative.early_write = early;
            if input.output && alternative.locations & (AL_IMMEDIATE | AL_SYMBOL) != 0 {
                alternative.locations &= !(AL_IMMEDIATE | AL_SYMBOL);
                alternative.immediate_count = 0;
                if alternative.locations == 0 {
                    return Err(fail(&ByteString::from_bytes(
                        b"assembly output cannot use an immediate location",
                    )?));
                }
            }
            if alternative.locations == 0 && alternative.matching == kNoId {
                return Err(fail(&ByteString::from_bytes(
                    b"empty assembly constraint alternative",
                )?));
            }
            if input.fixed_register != 0 {
                restrict_register(
                    packet,
                    &mut alternative,
                    first_register,
                    input.fixed_register,
                )?;
                unavailable = unavailable || alternative.locations == 0;
                if alternative.locations != 0 && alternative.matching == kNoId {
                    alternative.matching = input.fixed_output;
                }
            }
            vector::push(&mut packet.alternatives, alternative)?;
            operand.alternative_count = operand.alternative_count.wrapping_add(1);
            if pos == constraint.len() {
                break;
            }
            pos += 1;
        }
        vector::push(&mut packet.operands, operand)?;
    }
    if unavailable {
        discard_unavailable_columns(packet)?;
    }
    Ok(())
}

fn append_flag_output(
    packet: &mut PacketBuilder,
    constraint: &[u8],
    mut operand: Operand,
) -> Result<(), ModuleError> {
    let conditions: [[&[u8]; 3]; 16] = [
        [b"o", b"o", b"o"],
        [b"no", b"no", b"no"],
        [b"b", b"c", b"nae"],
        [b"ae", b"nb", b"nc"],
        [b"e", b"z", b"e"],
        [b"ne", b"nz", b"ne"],
        [b"be", b"na", b"be"],
        [b"a", b"nbe", b"a"],
        [b"s", b"s", b"s"],
        [b"ns", b"ns", b"ns"],
        [b"p", b"pe", b"p"],
        [b"np", b"po", b"np"],
        [b"l", b"nge", b"l"],
        [b"ge", b"nl", b"ge"],
        [b"le", b"ng", b"le"],
        [b"g", b"nle", b"g"],
    ];
    let mut found = false;
    for (cc, names) in conditions.iter().enumerate() {
        for name in names {
            if ByteString::from_bytes(&constraint[4..])?.as_bytes() == *name {
                operand.condition = cc as u8;
                found = true;
            }
        }
    }
    if !found {
        return Err(fail(&ByteString::from_bytes(
            b"unknown assembly flag-output condition",
        )?));
    }
    operand.flags |= AO_FLAG;
    vector::push(&mut packet.operands, operand)?;

    Ok(())
}

fn begin_operand<'a>(
    packet: &mut PacketBuilder,
    input: &'a GnuOperand,
) -> Result<(&'a [u8], Operand, usize), ModuleError> {
    let constraint = input.constraint.as_bytes();
    let mut operand = Operand {
        flags: if input.output { AO_WRITE } else { AO_READ },
        ..Operand::default()
    };
    if input.is_volatile {
        operand.flags |= AO_VOLATILE;
    }
    let mut pos = 0;
    if input.output {
        if constraint.is_empty() || !matches!(constraint[0], b'=' | b'+') {
            return Err(fail(&ByteString::from_bytes(
                b"assembly output requires = or + constraint",
            )?));
        }
        if constraint[0] == b'+' {
            operand.flags |= AO_READ;
        }
        pos += 1;
    }
    if operand.flags & AO_READ != 0 {
        if input.fixed_output != kNoId {
            operand.input = packet.operands[input.fixed_output as usize].input;
        }
        if operand.input == kNoId {
            operand.input = packet.definition.argument_count;
            packet.definition.argument_count = packet.definition.argument_count.wrapping_add(1);
        }
    }
    if operand.flags & AO_WRITE != 0 {
        operand.output = packet.definition.argument_count;
        packet.definition.argument_count = packet.definition.argument_count.wrapping_add(1);
    }
    operand.first_alternative = packet.alternatives.len() as u32;

    Ok((constraint, operand, pos))
}

fn append_label_operand(packet: &mut PacketBuilder) -> Result<(), ModuleError> {
    let mut label = Operand {
        input: packet.definition.argument_count,
        flags: AO_READ,
        first_alternative: packet.alternatives.len() as u32,
        alternative_count: 1,
        ..Operand::default()
    };
    packet.definition.argument_count = packet.definition.argument_count.wrapping_add(1);
    for prior in &packet.operands {
        if prior.alternative_count != 0 {
            label.alternative_count = prior.alternative_count;
            break;
        }
    }
    for _ in 0..label.alternative_count {
        vector::push(
            &mut packet.alternatives,
            Alternative {
                locations: AL_LABEL,
                ..Alternative::default()
            },
        )?;
    }
    vector::push(&mut packet.operands, label)?;

    Ok(())
}

pub(super) fn gnu_constraints(
    packet: &mut PacketBuilder,
    operands: &[GnuOperand],
    architecture: Architecture,
) -> Result<(), ModuleError> {
    constraints(packet, operands, architecture)?;
    for i in 1..operands.len() {
        if operands[i - 1].fixed_register != 0 || operands[i].fixed_register != 0 {
            packet.operands[i - 1].flags &= !AO_COMMUTATIVE;
        }
    }
    let mut labels = false;
    for operand in operands {
        labels = labels || operand.label;
    }
    if labels {
        let selector = Operand {
            flags: AO_WRITE | AO_EXIT_TAG,
            output: packet.definition.argument_count,
            ..Operand::default()
        };
        packet.definition.argument_count = packet.definition.argument_count.wrapping_add(1);
        vector::push(&mut packet.operands, selector)?;
    }
    Ok(())
}
