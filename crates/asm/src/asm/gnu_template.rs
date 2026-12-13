//! Translation of dev/src/asm/gnu_template.cpp.
use super::asm_model_h::*;
use super::asm_registers_h::{parse_aarch64_register, parse_register};
use super::assembly_gnu_constraints_cpp::gnu_constraints;
use super::assembly_module_text_h::ModuleError;
use super::assembly_packet_h::{GnuOperand, PacketBuilder};
use super::target_model_h::Architecture;
use crate::compat::{byte_string::ByteString, vector};

fn fail(message: &ByteString) -> ModuleError {
    ModuleError::assembly(message.as_bytes(), 1, 1)
}

fn text(packet: &mut PacketBuilder, value: &ByteString) -> Result<(), ModuleError> {
    if value.is_empty() {
        return Ok(());
    }
    let piece = Piece {
        first: packet.text.len() as u32,
        count: value.len() as u32,
        ..Piece::default()
    };
    packet.text.append(value.as_bytes())?;
    vector::push(&mut packet.pieces, piece)?;
    Ok(())
}

fn reference(
    source: &[u8],
    pos: &mut usize,
    operands: &[GnuOperand],
    label: bool,
) -> Result<u32, ModuleError> {
    if *pos == source.len() {
        return Err(fail(&ByteString::from_bytes(
            b"missing assembly operand reference",
        )?));
    }
    if source[*pos] == b'[' {
        *pos += 1;
        let first = *pos;
        while *pos < source.len() && source[*pos] != b']' {
            *pos += 1;
        }
        if *pos == source.len() {
            return Err(fail(&ByteString::from_bytes(
                b"unterminated named assembly operand",
            )?));
        }
        let name = ByteString::from_bytes(&source[first..*pos])?;
        *pos += 1;
        for (i, operand) in operands.iter().enumerate() {
            if !name.is_empty() && operand.name.as_bytes() == name.as_bytes() {
                return Ok(i as u32);
            }
        }
        let message = ByteString::concat(b"unknown named assembly operand: ", name.as_bytes())?;
        return Err(fail(&message));
    }
    let mut extra = 0u32;
    if label {
        for operand in operands {
            if operand.output && operand.constraint.as_bytes().starts_with(b"+") {
                extra = extra.wrapping_add(1);
            }
        }
    }
    let mut index = 0u64;
    let mut any = false;
    while *pos < source.len() && source[*pos].is_ascii_digit() {
        index = index
            .wrapping_mul(10)
            .wrapping_add(u64::from(source[*pos] - b'0'));
        *pos += 1;
        if index >= (operands.len() as u64).wrapping_add(u64::from(extra)) {
            return Err(fail(&ByteString::from_bytes(
                b"assembly operand reference is out of range",
            )?));
        }
        any = true;
    }
    if !any {
        return Err(fail(&ByteString::from_bytes(
            b"invalid assembly operand reference",
        )?));
    }
    if label {
        if index < u64::from(extra) {
            return Err(fail(&ByteString::from_bytes(
                b"assembly label reference is out of range",
            )?));
        }
        index -= u64::from(extra);
    }
    Ok(index as u32)
}

fn aarch64_modifier(piece: &mut Piece, code: u8) -> Result<bool, ModuleError> {
    match code {
        b'w' | b's' => piece.bits = 32,
        b'x' | b'd' => piece.bits = 64,
        b'q' => piece.bits = 128,
        b'b' => piece.bits = 8,
        b'h' => piece.bits = 16,
        b'c' | b'a' | b'n' | b'l' => return Ok(false),
        _ => {
            let mut message = ByteString::from_bytes(
                b"AArch64 assembly operand modifier is not implemented yet: ",
            )?;
            message.push_back(code)?;
            return Err(fail(&message));
        }
    }
    Ok(true)
}

fn pieces(
    packet: &mut PacketBuilder,
    source: &[u8],
    operands: &[GnuOperand],
    basic: bool,
) -> Result<(), ModuleError> {
    let mut literal = ByteString::new();
    let mut alternatives = false;
    let mut selected = true;
    let mut pos = 0;
    while pos < source.len() {
        let c = source[pos];
        pos += 1;
        if !basic && packet.definition.dialect != Dialect::AArch64 && c == b'{' {
            if alternatives {
                return Err(fail(&ByteString::from_bytes(
                    b"nested assembly dialect alternatives",
                )?));
            }
            alternatives = true;
            continue;
        }
        if alternatives && matches!(c, b'|' | b'}') {
            alternatives = c != b'}';
            selected = !alternatives;
            continue;
        }
        if !selected {
            if c == b'%' && pos < source.len() {
                pos += 1;
            }
            continue;
        }
        if c != b'%' || basic {
            literal.push_back(c)?;
            continue;
        }
        if pos == source.len() {
            return Err(fail(&ByteString::from_bytes(
                b"trailing percent in assembly template",
            )?));
        }
        let next = source[pos];
        if matches!(next, b'%' | b'{' | b'}' | b'|') {
            literal.push_back(next)?;
            pos += 1;
            continue;
        }
        text(packet, &literal)?;
        literal.erase_suffix(0);
        let mut piece = Piece {
            kind: PieceKind::Operand,
            ..Piece::default()
        };
        if next == b'=' {
            pos += 1;
            piece.kind = PieceKind::Unique;
        } else {
            if next.is_ascii_alphabetic() {
                pos += 1;
                if packet.definition.dialect != Dialect::AArch64
                    || !aarch64_modifier(&mut piece, next)?
                {
                    match next {
                        b'b' => piece.bits = 8,
                        b'h' => {
                            piece.bits = 8;
                            piece.offset = 8;
                        }
                        b'w' => piece.bits = 16,
                        b'k' => piece.bits = 32,
                        b'q' => piece.bits = 64,
                        b'x' => piece.bits = 128,
                        b't' => piece.bits = 256,
                        b'g' => piece.bits = 512,
                        b'P' | b'X' | b'c' => piece.format = Format::Bare,
                        b'a' => piece.format = Format::Address,
                        b'n' => piece.format = Format::Negated,
                        b'l' => piece.format = Format::Label,
                        b'z' => piece.format = Format::Suffix,
                        b'V' => {
                            piece.format = Format::Bare;
                            piece.bits = 64;
                        }
                        _ => {
                            let mut message = ByteString::from_bytes(
                                b"assembly operand modifier is not implemented yet: ",
                            )?;
                            message.push_back(next)?;
                            return Err(fail(&message));
                        }
                    }
                }
            }
            piece.operand = reference(source, &mut pos, operands, piece.format == Format::Label)?;
            if operands[piece.operand as usize].label != (piece.format == Format::Label) {
                return Err(fail(&ByteString::from_bytes(
                    b"assembly label references require the label modifier",
                )?));
            }
        }
        vector::push(&mut packet.pieces, piece)?;
    }
    if alternatives {
        return Err(fail(&ByteString::from_bytes(
            b"unterminated assembly dialect alternatives",
        )?));
    }
    text(packet, &literal)
}

pub fn gnu_packet(
    source: &ByteString,
    operands: &[GnuOperand],
    clobbers: &[ByteString],
    is_volatile: bool,
    basic: bool,
    architecture: Architecture,
) -> Result<PacketBuilder, ModuleError> {
    let mut packet = PacketBuilder::default();
    let arm = architecture == Architecture::AArch64;
    packet.definition.dialect = if arm { Dialect::AArch64 } else { Dialect::Att };
    packet.definition.memory = if basic {
        Memory::ReadWrite
    } else {
        Memory::None
    };
    let mut outputs = false;
    for operand in operands {
        outputs = outputs || operand.output;
    }
    packet.definition.properties = AP_STACK
        | AP_RED_ZONE
        | if is_volatile || basic || !outputs {
            AP_SIDE_EFFECT
        } else {
            AP_DUPLICABLE
        };
    packet.definition.state_write = AS_CONDITION_FLAGS
        | if arm {
            0
        } else {
            AS_X87_STATUS | AS_MXCSR_STATUS
        };
    gnu_constraints(&mut packet, operands, architecture)?;
    let mut columns = 0;
    for (i, operand) in packet.operands.iter().enumerate() {
        if operand.flags & AO_COMMUTATIVE != 0
            && (operand.flags & (AO_READ | AO_WRITE) != AO_READ
                || i + 1 == operands.len()
                || operands[i + 1].output
                || operands[i + 1].label)
        {
            return Err(fail(&ByteString::from_bytes(
                b"assembly commutative modifier requires two read-only inputs",
            )?));
        }
        if operand.alternative_count != 0 {
            if columns != 0 && columns != operand.alternative_count {
                return Err(fail(&ByteString::from_bytes(
                    b"assembly operands have different alternative counts",
                )?));
            }
            columns = operand.alternative_count;
        }
    }
    pieces(&mut packet, source.as_bytes(), operands, basic)?;
    for piece in &packet.pieces {
        if piece.kind == PieceKind::Operand
            && packet.operands[piece.operand as usize].flags & AO_FLAG != 0
        {
            return Err(fail(&ByteString::from_bytes(
                b"assembly flag output cannot appear in its template",
            )?));
        }
    }
    for name in clobbers {
        if name.as_bytes() == b"memory" {
            packet.definition.memory = Memory::ReadWrite;
        } else if matches!(name.as_bytes(), b"cc" | b"flags") {
            packet.definition.state_write |= AS_CONDITION_FLAGS;
        } else {
            let mut reg = Register::default();
            let valid = if arm {
                parse_aarch64_register(name.as_bytes(), name.len(), &mut reg)
            } else {
                parse_register(name.as_bytes(), name.len(), &mut reg)
            };
            if !valid {
                let message =
                    ByteString::concat(b"unknown assembly clobber register: ", name.as_bytes())?;
                return Err(fail(&message));
            }
            if reg.bank == RegisterBank::Gpr
                && if arm {
                    matches!(reg.number, 29 | 31)
                } else {
                    matches!(reg.number, 4 | 5)
                }
            {
                return Err(fail(&ByteString::from_bytes(
                    b"assembly cannot clobber the stack or frame register",
                )?));
            }
            vector::push(&mut packet.clobbers, reg)?;
        }
    }
    packet.definition.operand_count = packet.operands.len() as u32;
    packet.definition.piece_count = packet.pieces.len() as u32;
    packet.definition.clobber_count = packet.clobbers.len() as u32;
    Ok(packet)
}
