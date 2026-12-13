//! Translation of dev/src/aarch64/assembler_neon.cpp.
use super::{
    aarch64_assembler_h::{AssemblyFeatures, AssemblyWord},
    aarch64_mir_h::Op,
    asm_model_h::{Register, RegisterBank},
    asm_registers_cpp::parse_aarch64_register,
    assembly_module_expression_h::{ExpressionSymbols, assembly_module_expression},
    assembly_module_text_h::{ModuleCursor, ModuleError},
    assembly_parser_h::SymbolLookup,
};
use crate::compat::byte_string::ByteString;

struct Vector {
    number: u32,
    size: u32,
    lanes: u32,
    scalar: bool,
}

impl Vector {
    fn elements(&self) -> u32 {
        8 << self.size
    }

    fn wide(&self) -> u32 {
        if self.lanes * self.elements() == 128 {
            1 << 30
        } else {
            0
        }
    }
}

fn element_size(cursor: &ModuleCursor<'_>, suffix: u8) -> Result<u32, ModuleError> {
    match suffix {
        b'b' => Ok(0),
        b'h' => Ok(1),
        b's' => Ok(2),
        b'd' => Ok(3),
        b'q' => Ok(4),
        _ => Err(cursor.fail_literal(b"expected an AArch64 SIMD element width")),
    }
}

fn vector_register(
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<Vector, ModuleError> {
    let name = cursor.word()?;
    let name = name.as_bytes();
    let dot = name.iter().position(|&byte| byte == b'.');
    let mut reg = Register::default();
    let end = dot.unwrap_or(name.len());
    let physical = parse_aarch64_register(name, end, &mut reg);
    if (!physical && !symbols.register_alias(&ByteString::from_bytes(&name[..end])?, &mut reg))
        || reg.bank != RegisterBank::Vector
    {
        return Err(cursor.fail_literal(b"expected an AArch64 SIMD register"));
    }
    let number = u32::from(reg.number);
    if dot.is_none() && name[0] == b'd' {
        return Ok(Vector {
            number,
            size: 3,
            lanes: 1,
            scalar: true,
        });
    }
    let Some(dot) = dot else {
        return Err(cursor.fail_literal(b"expected an AArch64 SIMD arrangement"));
    };
    if (physical && name[0] != b'v') || dot + 1 == name.len() {
        return Err(cursor.fail_literal(b"expected an AArch64 SIMD arrangement"));
    }
    let size = element_size(cursor, name[name.len() - 1])?;
    let count = ByteString::from_bytes(&name[dot + 1..name.len() - 1])?;
    let count = count.as_bytes();
    if size == 4 {
        if count != b"1" {
            return Err(cursor.fail_literal(b"invalid AArch64 SIMD quadword arrangement"));
        }
        return Ok(Vector {
            number,
            size: 4,
            lanes: 1,
            scalar: false,
        });
    }
    const COUNTS: &[&[u8]] = &[b"1", b"2", b"4", b"8", b"16"];
    let narrow = (3 - size) as usize;
    if count.is_empty() {
        return Ok(Vector {
            number,
            size,
            lanes: 0,
            scalar: false,
        });
    }
    if count != COUNTS[narrow] && count != COUNTS[narrow + 1] {
        return Err(cursor.fail_literal(b"invalid AArch64 SIMD lane count"));
    }
    let index = if count == COUNTS[narrow] {
        narrow
    } else {
        narrow + 1
    };
    Ok(Vector {
        number,
        size,
        lanes: 1 << index,
        scalar: false,
    })
}

fn separator(cursor: &mut ModuleCursor<'_>, expected: u8) -> Result<(), ModuleError> {
    if !cursor.take(expected) {
        let mut message = ByteString::from_bytes(b"expected '")?;
        message.push_back(expected)?;
        message.append(b"' in AArch64 SIMD operand")?;
        return Err(cursor.fail(&message));
    }
    Ok(())
}

fn r#match(cursor: &ModuleCursor<'_>, dest: &Vector, src: &Vector) -> Result<(), ModuleError> {
    if dest.lanes == 0
        || dest.lanes != src.lanes
        || dest.size != src.size
        || dest.scalar != src.scalar
    {
        return Err(cursor.fail_literal(b"AArch64 SIMD operand arrangements differ"));
    }
    Ok(())
}

fn constant(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
    maximum: u32,
) -> Result<u32, ModuleError> {
    cursor.take(b'#');
    let value = assembly_module_expression(cursor, expressions)?;
    if value.relocatable() || value.bits > u64::from(maximum) {
        return Err(cursor.fail_literal(b"AArch64 SIMD immediate is out of range"));
    }
    Ok(value.bits as u32)
}

fn general_register(
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
    width: u32,
    address: bool,
) -> Result<u32, ModuleError> {
    let name = cursor.word()?;
    let spelling = name.as_bytes();
    if !address
        && matches!(spelling, b"xzr" | b"wzr")
        && width == if spelling[0] == b'x' { 64 } else { 32 }
    {
        return Ok(31);
    }
    let mut reg = Register::default();
    if (!parse_aarch64_register(spelling, spelling.len(), &mut reg)
        && !symbols.register_alias(&name, &mut reg))
        || reg.bank != RegisterBank::Gpr
        || u32::from(reg.bits) != width
        || (!address && reg.number == 31)
    {
        return Err(
            cursor.fail_literal(b"invalid AArch64 general-purpose register for SIMD operand")
        );
    }
    Ok(u32::from(reg.number))
}

fn lane_field(
    cursor: &mut ModuleCursor<'_>,
    view: &Vector,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<u32, ModuleError> {
    if view.lanes != 0 || view.size >= 4 {
        return Err(cursor.fail_literal(b"AArch64 lane operand requires an element selection"));
    }
    let lane = constant(cursor, expressions, (16 >> view.size) - 1)?;
    separator(cursor, b']')?;
    Ok((2 * lane + 1) << view.size)
}

fn r#move(
    cursor: &mut ModuleCursor<'_>,
    dest: &Vector,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<u32, ModuleError> {
    if cursor.take(b'[') {
        let field = lane_field(cursor, dest, symbols)?;
        separator(cursor, b',')?;
        let src = general_register(cursor, symbols, if dest.size == 3 { 64 } else { 32 }, false)?;
        return Ok(0x4e001c00 | (field << 16) | (src << 5) | dest.number);
    }
    separator(cursor, b',')?;
    let src = vector_register(cursor, symbols)?;
    if dest.scalar && cursor.take(b'[') {
        if dest.size != src.size {
            return Err(cursor.fail_literal(b"AArch64 SIMD move element widths differ"));
        }
        let field = lane_field(cursor, &src, symbols)?;
        return Ok(0x5e000400 | (field << 16) | (src.number << 5) | dest.number);
    }
    r#match(cursor, dest, &src)?;
    if dest.size != 0 {
        return Err(cursor.fail_literal(b"AArch64 SIMD register move requires a byte arrangement"));
    }
    let op = Op::VOrr.0 & !(1 << 30);
    Ok(op | dest.wide() | (src.number << 16) | (src.number << 5) | dest.number)
}

fn structure_access(
    cursor: &mut ModuleCursor<'_>,
    load: bool,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<AssemblyWord, ModuleError> {
    separator(cursor, b'{')?;
    let first = vector_register(cursor, symbols)?;
    if first.scalar || first.lanes == 0 {
        return Err(cursor.fail_literal(b"expected an AArch64 SIMD structure arrangement"));
    }
    let mut count = 1;
    if cursor.take(b'-') {
        let end = vector_register(cursor, symbols)?;
        r#match(cursor, &first, &end)?;
        count = ((end.number.wrapping_sub(first.number)) & 31) + 1;
    } else {
        while cursor.take(b',') {
            let next = vector_register(cursor, symbols)?;
            r#match(cursor, &first, &next)?;
            if next.number != (first.number + count) & 31 {
                return Err(
                    cursor.fail_literal(b"AArch64 SIMD structure registers must be consecutive")
                );
            }
            count += 1;
        }
    }
    if count > 4 {
        return Err(
            cursor.fail_literal(b"AArch64 SIMD structure list has more than four registers")
        );
    }
    separator(cursor, b'}')?;
    separator(cursor, b',')?;
    separator(cursor, b'[')?;
    let base = general_register(cursor, symbols, 64, true)?;
    separator(cursor, b']')?;
    const LISTS: [u32; 4] = [7, 10, 6, 2];
    let mut result = AssemblyWord::new(
        0x0c000000
            | (u32::from(load) << 22)
            | first.wide()
            | (LISTS[(count - 1) as usize] << 12)
            | (first.size << 10)
            | (base << 5)
            | first.number,
        0,
        0,
        0,
    );
    if cursor.take(b',') {
        cursor.space();
        let offset = if cursor.current(0) == b'#' || cursor.numeric() {
            let bytes = count * first.lanes * (1 << first.size);
            if base == 31 {
                result.stack_change = -(bytes as i32);
            }
            if constant(cursor, symbols, bytes)? != bytes {
                return Err(
                    cursor.fail_literal(b"incorrect AArch64 SIMD structure post-index byte count")
                );
            }
            31
        } else {
            let offset = general_register(cursor, symbols, 64, false)?;
            if base == 31 {
                result.stack_change = i32::MIN;
            }
            if offset == 31 {
                return Err(cursor
                    .fail_literal(b"AArch64 SIMD structure post-index requires an x register"));
            }
            offset
        };
        result.bits |= (1 << 23) | (offset << 16);
    }
    Ok(result)
}

fn immediate_move(
    cursor: &mut ModuleCursor<'_>,
    dest: &Vector,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<u32, ModuleError> {
    if dest.lanes == 0 || dest.scalar || dest.size == 3 {
        return Err(cursor.fail_literal(b"unsupported AArch64 SIMD immediate move arrangement"));
    }
    let byte = constant(cursor, expressions, 255)?;
    let mut shift = 0;
    if cursor.take(b',') {
        if cursor.word()?.as_bytes() != b"lsl" {
            return Err(cursor.fail_literal(b"expected lsl in AArch64 SIMD immediate move"));
        }
        shift = constant(cursor, expressions, dest.elements() - 8)?;
        if shift & 7 != 0 {
            return Err(cursor
                .fail_literal(b"AArch64 SIMD immediate move shift must be a multiple of eight"));
        }
    }
    let mode = match dest.size {
        0 => 14,
        1 => 8 + shift / 4,
        _ => shift / 4,
    };
    Ok(Op::VMovIS.0
        | dest.wide()
        | (mode << 12)
        | ((byte & 0xe0) << 11)
        | ((byte & 31) << 5)
        | dest.number)
}

fn three_registers(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    dest: &Vector,
    first: &Vector,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<u32, ModuleError> {
    separator(cursor, b',')?;
    let second = vector_register(cursor, symbols)?;
    r#match(cursor, dest, &second)?;
    let regs = (second.number << 16) | (first.number << 5) | dest.number;
    if matches!(mnemonic, b"add" | b"sub") {
        let mode = if dest.scalar {
            0x5e000000
        } else {
            0x0e000000 | dest.wide()
        };
        if dest.size == 3 && !dest.scalar && dest.wide() == 0 {
            return Err(cursor
                .fail_literal(b"AArch64 SIMD arithmetic requires two lanes for 64-bit elements"));
        }
        return Ok(mode
            | (u32::from(mnemonic == b"sub") << 29)
            | 0x00208400
            | (dest.size << 22)
            | regs);
    }
    if dest.scalar {
        return Err(cursor.fail_literal(b"AArch64 SIMD instruction requires a vector arrangement"));
    }
    if matches!(mnemonic, b"uzp1" | b"uzp2") {
        if dest.lanes < 2 {
            return Err(cursor.fail_literal(b"AArch64 SIMD unzip requires multiple lanes"));
        }
        let op = if mnemonic == b"uzp1" {
            0x0e001800
        } else {
            0x0e005800
        };
        return Ok(op | dest.wide() | (dest.size << 22) | regs);
    }
    if dest.size != 0 {
        return Err(cursor.fail_literal(b"AArch64 SIMD instruction requires a byte arrangement"));
    }
    if mnemonic == b"ext" {
        separator(cursor, b',')?;
        let at = constant(cursor, symbols, dest.lanes - 1)?;
        return Ok(0x2e000000 | dest.wide() | (at << 11) | regs);
    }
    let op = match mnemonic {
        b"eor" => Op::VEor,
        b"orr" => Op::VOrr,
        _ => Op::VAnd,
    };
    Ok((op.0 & !(1 << 30)) | dest.wide() | regs)
}

pub fn extract_neon_lane(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
    destination: u32,
    wide: bool,
) -> Result<AssemblyWord, ModuleError> {
    let source = vector_register(cursor, symbols)?;
    if (source.size == 3) != wide {
        return Err(
            cursor.fail_literal(b"AArch64 SIMD extraction register and element widths differ")
        );
    }
    separator(cursor, b'[')?;
    let field = lane_field(cursor, &source, symbols)?;
    Ok(AssemblyWord::new(
        0x0e003c00 | (u32::from(wide) << 30) | (field << 16) | (source.number << 5) | destination,
        0,
        0,
        0,
    ))
}

pub fn assemble_neon(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    if matches!(mnemonic, b"ld1" | b"st1") {
        return structure_access(cursor, mnemonic == b"ld1", symbols);
    }
    let dest = vector_register(cursor, symbols)?;
    if mnemonic == b"mov" {
        return Ok(AssemblyWord::new(r#move(cursor, &dest, symbols)?, 0, 0, 0));
    }
    separator(cursor, b',')?;
    if mnemonic == b"movi" {
        return Ok(AssemblyWord::new(
            immediate_move(cursor, &dest, symbols)?,
            0,
            0,
            0,
        ));
    }
    let source = vector_register(cursor, symbols)?;
    if matches!(mnemonic, b"pmull" | b"pmull2") {
        let high = mnemonic == b"pmull2";
        separator(cursor, b',')?;
        let second = vector_register(cursor, symbols)?;
        r#match(cursor, &source, &second)?;
        let lanes = if source.size == 3 { 1 } else { 8 };
        if dest.scalar
            || source.scalar
            || dest.size != source.size + 1
            || !matches!(source.size, 0 | 3)
            || dest.lanes != lanes
            || source.lanes != lanes * if high { 2 } else { 1 }
        {
            return Err(cursor.fail_literal(b"invalid AArch64 polynomial multiply arrangement"));
        }
        if source.size == 3 && !features.crypto {
            return Err(cursor.fail_literal(b"AArch64 64-bit polynomial multiply requires crypto"));
        }
        return Ok(AssemblyWord::new(
            0x0e20e000
                | (u32::from(high) << 30)
                | (source.size << 22)
                | (second.number << 16)
                | (source.number << 5)
                | dest.number,
            0,
            0,
            0,
        ));
    }
    r#match(cursor, &dest, &source)?;
    let regs = (source.number << 5) | dest.number;
    if mnemonic == b"rev32" {
        if dest.scalar || dest.size > 1 {
            return Err(cursor.fail_literal(b"AArch64 rev32 requires byte or halfword lanes"));
        }
        return Ok(AssemblyWord::new(
            0x2e200800 | dest.wide() | (dest.size << 22) | regs,
            0,
            0,
            0,
        ));
    }
    if matches!(mnemonic, b"shl" | b"sri") {
        separator(cursor, b',')?;
        let right = mnemonic == b"sri";
        let width = dest.elements();
        let shift = constant(cursor, symbols, if right { width } else { width - 1 })?;
        if (right && shift == 0) || (dest.size == 3 && !dest.scalar && dest.wide() == 0) {
            return Err(cursor.fail_literal(b"invalid AArch64 SIMD shift form"));
        }
        let immediate = if right {
            2 * width - shift
        } else {
            width + shift
        };
        let op = if right { 0x2f004400 } else { 0x0f005400 };
        let mode = if dest.scalar { 0x50000000 } else { dest.wide() };
        return Ok(AssemblyWord::new(
            op | mode | (immediate << 16) | regs,
            0,
            0,
            0,
        ));
    }
    Ok(AssemblyWord::new(
        three_registers(mnemonic, cursor, &dest, &source, symbols)?,
        0,
        0,
        0,
    ))
}
