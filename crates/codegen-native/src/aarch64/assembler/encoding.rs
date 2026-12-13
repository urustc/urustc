//! Translation of dev/src/aarch64/assembler.cpp.
use super::{
    aarch64_assembler_h::{AssemblyFeatures, AssemblyWord, assemble_neon, extract_neon_lane},
    aarch64_error_h::AArch64Error,
    aarch64_link_h::*,
    aarch64_logical_immediate_h::logical_immediate,
    aarch64_mir_h::Op,
    allocation_cpp::Error,
    asm_model_h::{Register, RegisterBank, kNoId},
    asm_registers_cpp::parse_aarch64_register,
    assembly_module_expand_h::module_macro_name,
    assembly_module_expression_h::{ExpressionSymbols, ModuleValue, assembly_module_expression},
    assembly_module_text_h::{ModuleCursor, ModuleError},
    assembly_parser_h::SymbolLookup,
    object_file_h::{Binding, ObjectFile},
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

#[derive(Clone, Copy)]
struct Gpr {
    number: u32,
    wide: bool,
    stack: bool,
}

const fn bits(op: Op) -> u32 {
    op.0
}

fn gpr(cursor: &mut ModuleCursor<'_>, symbols: &dyn SymbolLookup) -> Result<Gpr, ModuleError> {
    let name = cursor.word()?;
    let spelling = name.as_bytes();
    if matches!(spelling, b"xzr" | b"wzr") {
        return Ok(Gpr {
            number: 31,
            wide: spelling[0] == b'x',
            stack: false,
        });
    }
    if spelling == b"wsp" {
        return Ok(Gpr {
            number: 31,
            wide: false,
            stack: true,
        });
    }
    let mut reg = Register::default();
    if (!parse_aarch64_register(spelling, spelling.len(), &mut reg)
        && !symbols.register_alias(&name, &mut reg))
        || reg.bank != RegisterBank::Gpr
        || !matches!(reg.bits, 32 | 64)
    {
        return Err(cursor.fail_literal(b"expected an AArch64 general-purpose register"));
    }
    Ok(Gpr {
        number: u32::from(reg.number),
        wide: reg.bits == 64,
        stack: reg.number == 31,
    })
}

fn register_spelling(cursor: &mut ModuleCursor<'_>, banks: &[u8], arrangement: bool) -> bool {
    cursor.space();
    let bank = cursor.current(0);
    if bank == 0 || !banks.contains(&bank) {
        return false;
    }
    let mut end = 1;
    while cursor.current(end).is_ascii_digit() {
        end += 1;
    }
    let suffix = cursor.current(end);
    end > 1 && (matches!(suffix, 0 | b' ' | b'\t' | b',') || (arrangement && suffix == b'.'))
}

fn comma(cursor: &mut ModuleCursor<'_>) -> Result<(), ModuleError> {
    if !cursor.take(b',') {
        return Err(cursor.fail_literal(b"expected an AArch64 operand separator"));
    }
    Ok(())
}

fn fit(cursor: &ModuleCursor<'_>, value: u64, maximum: u32) -> Result<u32, ModuleError> {
    if value > u64::from(maximum) {
        return Err(cursor.fail_literal(b"AArch64 immediate is out of range"));
    }
    Ok(value as u32)
}

fn immediate_start(cursor: &mut ModuleCursor<'_>) -> bool {
    cursor.space();
    cursor.current(0) == b'#' || cursor.numeric()
}

fn operand_expression(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<ModuleValue, ModuleError> {
    cursor.take(b'#');
    assembly_module_expression(cursor, expressions)
}

fn immediate(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<u64, ModuleError> {
    let value = operand_expression(cursor, expressions)?;
    if value.relocatable() {
        return Err(cursor.fail_literal(b"expected an absolute AArch64 immediate"));
    }
    Ok(value.bits)
}

fn relocated(
    cursor: &ModuleCursor<'_>,
    word: u32,
    relocation: u32,
    value: ModuleValue,
) -> Result<AssemblyWord, ModuleError> {
    if value.negative != kNoId {
        return Err(cursor.fail_literal(b"unsupported AArch64 relocation expression"));
    }
    if value.positive != kNoId && value.positive != 0 {
        return Ok(AssemblyWord::new(
            word,
            relocation,
            value.positive,
            value.bits as i64,
        ));
    }
    let mut field = word.to_le_bytes();
    let mut error = ByteString::new();
    if !apply_relocation(relocation, &mut field, 4, value.bits, 0, &mut error)? {
        return Err(cursor.fail(&error));
    }
    Ok(AssemblyWord::new(u32::from_le_bytes(field), 0, 0, 0))
}

fn condition_code(name: &[u8]) -> u32 {
    const NAMES: &[&[u8]] = &[
        b"eq", b"ne", b"cs", b"cc", b"mi", b"pl", b"vs", b"vc", b"hi", b"ls", b"ge", b"lt", b"gt",
        b"le", b"al", b"nv",
    ];
    if matches!(name, b"hs" | b"lo") {
        return if name == b"hs" { 2 } else { 3 };
    }
    for (i, spelling) in NAMES.iter().enumerate() {
        if name == *spelling {
            return i as u32;
        }
    }
    16
}

fn condition(cursor: &ModuleCursor<'_>, name: &[u8]) -> Result<u32, ModuleError> {
    let code = condition_code(name);
    if code == 16 {
        return Err(cursor.fail(&ByteString::concat(b"unknown AArch64 condition ", name)?));
    }
    Ok(code)
}

fn register_shift(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
    width: u32,
    kind: &[u8],
    rotate: bool,
) -> Result<u32, ModuleError> {
    if kind.is_empty() {
        return Ok(0);
    }
    let encoding = match kind {
        b"lsl" => 0,
        b"lsr" => 1,
        b"asr" => 2,
        b"ror" if rotate => 3,
        _ => return Err(cursor.fail_literal(b"invalid AArch64 register shift")),
    };
    let amount = immediate(cursor, expressions)?;
    Ok((encoding << 22) | (fit(cursor, amount, width - 1)? << 10))
}

fn add_sub(
    name: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let compare = matches!(name, b"cmp" | b"cmn");
    let subtract = matches!(name, b"sub" | b"subs" | b"cmp");
    let flags = compare || matches!(name, b"adds" | b"subs");
    let first = gpr(cursor, symbols)?;
    comma(cursor)?;
    let source = if compare {
        first
    } else {
        gpr(cursor, symbols)?
    };
    let dest = if compare {
        Gpr {
            number: 31,
            wide: first.wide,
            stack: false,
        }
    } else {
        first
    };
    if !compare {
        comma(cursor)?;
    }
    if dest.wide != source.wide {
        return Err(cursor.fail_literal(b"AArch64 arithmetic operand widths differ"));
    }
    let mut modifiers = (u32::from(dest.wide) << 31)
        | (u32::from(subtract) << 30)
        | (u32::from(flags) << 29)
        | dest.number
        | (source.number << 5);
    let explicit_immediate = cursor.take(b'#');
    if cursor.take(b':') {
        if cursor.word()?.as_bytes() != b"lo12" || !cursor.take(b':') || subtract || flags {
            return Err(cursor.fail_literal(b"unsupported AArch64 arithmetic relocation modifier"));
        }
        let value = operand_expression(cursor, symbols)?;
        let mut result = relocated(cursor, bits(Op::AddIW) | modifiers, AddLo12, value)?;
        if dest.stack {
            result.stack_change = i32::MIN;
        }
        return Ok(result);
    }
    if explicit_immediate || immediate_start(cursor) {
        if (source.number == 31 && !source.stack) || (dest.number == 31 && dest.stack == flags) {
            return Err(cursor
                .fail_literal(b"invalid stack or zero register for AArch64 immediate arithmetic"));
        }
        let mut value = immediate(cursor, symbols)?;
        if (value as i64) < 0 {
            value = value.wrapping_neg();
            modifiers ^= 1 << 30;
        }
        let mut shift = 0;
        if cursor.take(b',') {
            if cursor.word()?.as_bytes() != b"lsl" {
                return Err(cursor.fail_literal(b"expected lsl in AArch64 immediate arithmetic"));
            }
            shift = immediate(cursor, symbols)?;
            if !matches!(shift, 0 | 12) {
                return Err(cursor.fail_literal(b"invalid AArch64 add/sub immediate shift"));
            }
        } else if value > 4095 && value & 4095 == 0 {
            shift = 12;
            value >>= 12;
        }
        let mut result = AssemblyWord::new(
            bits(Op::AddIW)
                | modifiers
                | (fit(cursor, value, 4095)? << 10)
                | (u32::from(shift == 12) << 22),
            0,
            0,
            0,
        );
        if dest.stack {
            let amount = (value << shift) as i32;
            result.stack_change = if !source.stack || !dest.wide {
                i32::MIN
            } else if modifiers & (1 << 30) != 0 {
                amount
            } else {
                -amount
            };
        }
        return Ok(result);
    }
    let operand = gpr(cursor, symbols)?;
    let kind = if cursor.take(b',') {
        cursor.word()?
    } else {
        ByteString::new()
    };
    let kind = kind.as_bytes();
    let word = bits(Op::AddW) | modifiers | (operand.number << 16);
    const EXTENSIONS: &[&[u8]] = &[
        b"uxtb", b"uxth", b"uxtw", b"uxtx", b"sxtb", b"sxth", b"sxtw", b"sxtx",
    ];
    let extension = EXTENSIONS.iter().position(|&extension| extension == kind);
    if dest.stack || source.stack || extension.is_some() {
        if extension.is_none() && !kind.is_empty() && kind != b"lsl" {
            return Err(cursor.fail_literal(b"invalid AArch64 extended arithmetic modifier"));
        }
        let option = extension.map_or(if dest.wide { 3 } else { 2 }, |index| index as u32);
        let wide = option & 3 == 3 && dest.wide;
        if operand.stack
            || operand.wide != wide
            || (source.number == 31 && !source.stack)
            || (dest.number == 31 && dest.stack == flags)
        {
            return Err(cursor.fail_literal(b"invalid registers for AArch64 extended arithmetic"));
        }
        let shift = if cursor.end() {
            0
        } else {
            let value = immediate(cursor, symbols)?;
            fit(cursor, value, 4)?
        };
        let mut result =
            AssemblyWord::new(word | (1 << 21) | (option << 13) | (shift << 10), 0, 0, 0);
        if dest.stack {
            result.stack_change = i32::MIN;
        }
        return Ok(result);
    }
    if operand.wide != dest.wide || operand.stack {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 shifted arithmetic"));
    }
    let shift = register_shift(
        cursor,
        symbols,
        if dest.wide { 64 } else { 32 },
        kind,
        false,
    )?;
    Ok(AssemblyWord::new(word | shift, 0, 0, 0))
}

struct LogicalForm {
    mnemonic: &'static [u8],
    reg: Op,
    imm: Op,
    test: bool,
}

const kLogicalForms: &[LogicalForm] = &[
    LogicalForm {
        mnemonic: b"and",
        reg: Op::AndW,
        imm: Op::AndImmW,
        test: false,
    },
    LogicalForm {
        mnemonic: b"orr",
        reg: Op::OrrW,
        imm: Op::OrrImmW,
        test: false,
    },
    LogicalForm {
        mnemonic: b"eor",
        reg: Op::EorW,
        imm: Op::EorImmW,
        test: false,
    },
    LogicalForm {
        mnemonic: b"ands",
        reg: Op(0x6a000000),
        imm: Op(0x72000000),
        test: false,
    },
    LogicalForm {
        mnemonic: b"tst",
        reg: Op(0x6a000000),
        imm: Op(0x72000000),
        test: true,
    },
    LogicalForm {
        mnemonic: b"bic",
        reg: Op::BicW,
        imm: Op::AndImmW,
        test: false,
    },
    LogicalForm {
        mnemonic: b"bics",
        reg: Op(0x6a200000),
        imm: Op(0x72000000),
        test: false,
    },
    LogicalForm {
        mnemonic: b"orn",
        reg: Op::OrnW,
        imm: Op::OrrImmW,
        test: false,
    },
    LogicalForm {
        mnemonic: b"eon",
        reg: Op::EonW,
        imm: Op::EorImmW,
        test: false,
    },
];

fn logical_word(
    form: &LogicalForm,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let first = gpr(cursor, symbols)?;
    comma(cursor)?;
    let source = if form.test {
        first
    } else {
        gpr(cursor, symbols)?
    };
    let dest = if form.test {
        Gpr {
            number: 31,
            wide: source.wide,
            stack: false,
        }
    } else {
        first
    };
    if !form.test {
        comma(cursor)?;
    }
    if dest.wide != source.wide || source.stack {
        return Err(cursor.fail_literal(b"invalid AArch64 logical operand"));
    }
    let width = if dest.wide { 64 } else { 32 };
    let regs = dest.number | (source.number << 5) | (u32::from(dest.wide) << 31);
    if immediate_start(cursor) {
        let flags = bits(form.imm) == 0x72000000;
        if dest.number == 31 && flags == dest.stack {
            return Err(cursor.fail_literal(b"invalid AArch64 logical immediate destination"));
        }
        let mut value = immediate(cursor, symbols)?;
        if bits(form.reg) & (1 << 21) != 0 {
            value = !value;
        }
        let mut field = 0;
        if !logical_immediate(value, width, &mut field) {
            return Err(cursor.fail_literal(b"invalid AArch64 logical immediate"));
        }
        let mut result = AssemblyWord::new(bits(form.imm) | regs | field, 0, 0, 0);
        if dest.stack {
            result.stack_change = i32::MIN;
        }
        return Ok(result);
    }
    let operand = gpr(cursor, symbols)?;
    if operand.wide != dest.wide || operand.stack || dest.stack {
        return Err(cursor.fail_literal(b"invalid AArch64 logical register operand"));
    }
    let kind = if cursor.take(b',') {
        cursor.word()?
    } else {
        ByteString::new()
    };
    let shift = register_shift(cursor, symbols, width, kind.as_bytes(), true)?;
    Ok(AssemblyWord::new(
        bits(form.reg) | regs | (operand.number << 16) | shift,
        0,
        0,
        0,
    ))
}

fn wide_move_relocation(cursor: &mut ModuleCursor<'_>, op: Op) -> Result<u32, ModuleError> {
    const MODIFIERS: &[&[u8]] = &[
        b"abs_g0",
        b"abs_g0_nc",
        b"abs_g1",
        b"abs_g1_nc",
        b"abs_g2",
        b"abs_g2_nc",
        b"abs_g3",
        b"abs_g0_s",
        b"abs_g1_s",
        b"abs_g2_s",
    ];
    let name = cursor.word()?;
    let found = MODIFIERS
        .iter()
        .position(|&modifier| modifier == name.as_bytes());
    let Some(found) = found.filter(|_| cursor.take(b':')) else {
        return Err(cursor.fail_literal(b"unknown AArch64 wide move relocation modifier"));
    };
    let kind = MovwUabsG0 + found as u32;
    if if kind >= MovwSabsG0 {
        op == Op::MovK
    } else {
        op == Op::MovN
    } {
        return Err(cursor
            .fail_literal(b"AArch64 wide move relocation is incompatible with the instruction"));
    }
    Ok(kind)
}

fn move_wide(
    op: Op,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    if dest.stack {
        return Err(
            cursor.fail_literal(b"AArch64 wide move requires a general-purpose destination")
        );
    }
    comma(cursor)?;
    let word = (bits(op) & if dest.wide { u32::MAX } else { 0x7fffffff }) | dest.number;
    cursor.take(b'#');
    if cursor.take(b':') {
        let kind = wide_move_relocation(cursor, op)?;
        let chunk = wide_move_chunk(kind);
        if chunk > 1 && !dest.wide {
            return Err(
                cursor.fail_literal(b"AArch64 wide move relocation exceeds the destination width")
            );
        }
        let value = operand_expression(cursor, symbols)?;
        return relocated(cursor, word | (chunk << 21), kind, value);
    }
    let value = immediate(cursor, symbols)?;
    let value = fit(cursor, value, 65535)?;
    let mut shift = 0;
    if cursor.take(b',') {
        if cursor.word()?.as_bytes() != b"lsl" {
            return Err(cursor.fail_literal(b"expected lsl in AArch64 wide move"));
        }
        let amount = immediate(cursor, symbols)?;
        shift = fit(cursor, amount, if dest.wide { 48 } else { 16 })?;
        if shift & 15 != 0 {
            return Err(cursor.fail_literal(b"invalid AArch64 wide move shift"));
        }
    }
    Ok(AssemblyWord::new(
        word | (value << 5) | (shift << 17),
        0,
        0,
        0,
    ))
}

fn bit_operation(
    name: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let source = gpr(cursor, symbols)?;
    if source.wide != dest.wide || source.stack || dest.stack {
        return Err(cursor.fail_literal(b"invalid AArch64 bit operation registers"));
    }
    comma(cursor)?;
    let mask = if dest.wide { 63 } else { 31 };
    let regs = dest.number | (source.number << 5);
    let signed_bits = matches!(name, b"asr" | b"sbfm" | b"sbfx" | b"sbfiz");
    let explicit_fields = matches!(name, b"ubfm" | b"sbfm" | b"bfm");
    let extract = matches!(name, b"ubfx" | b"sbfx" | b"bfxil");
    let insert = matches!(name, b"ubfiz" | b"sbfiz" | b"bfi");
    if !explicit_fields && !extract && !insert && !immediate_start(cursor) {
        let shift = gpr(cursor, symbols)?;
        if shift.wide != dest.wide || shift.stack {
            return Err(cursor.fail_literal(b"invalid AArch64 shift register"));
        }
        let base = match name {
            b"lsl" => bits(Op::LslW),
            b"lsr" => bits(Op::LsrW),
            b"ror" => 0x1ac02c00,
            _ => bits(Op::AsrW),
        };
        return Ok(AssemblyWord::new(
            base | (u32::from(dest.wide) << 31) | regs | (shift.number << 16),
            0,
            0,
            0,
        ));
    }
    let amount = immediate(cursor, symbols)?;
    let amount = fit(cursor, amount, mask)?;
    if name == b"ror" {
        let op = if dest.wide { Op::Extr } else { Op::ExtrW };
        return Ok(AssemblyWord::new(
            bits(op) | regs | (source.number << 16) | (amount << 10),
            0,
            0,
            0,
        ));
    }
    let mut rotate = amount;
    let mut stop = mask;
    if explicit_fields {
        comma(cursor)?;
        let width = immediate(cursor, symbols)?;
        stop = fit(cursor, width, mask)?;
    } else if extract || insert {
        comma(cursor)?;
        let width = immediate(cursor, symbols)?;
        let width = fit(cursor, width, mask + 1 - amount)?;
        if width == 0 {
            return Err(cursor.fail_literal(b"AArch64 bit-field width must be nonzero"));
        }
        rotate = if insert {
            amount.wrapping_neg() & mask
        } else {
            amount
        };
        stop = (if insert { 0 } else { amount }) + width - 1;
    } else if name == b"lsl" {
        rotate = amount.wrapping_neg() & mask;
        stop -= amount;
    }
    let op = if matches!(name, b"bfm" | b"bfi" | b"bfxil") {
        if dest.wide { Op::Bfm } else { Op::BfmW }
    } else if signed_bits {
        if dest.wide { Op::Sbfm } else { Op::SbfmW }
    } else if dest.wide {
        Op::Ubfm
    } else {
        Op::UbfmW
    };
    Ok(AssemblyWord::new(
        bits(op) | regs | (rotate << 16) | (stop << 10),
        0,
        0,
        0,
    ))
}

fn move_immediate(
    cursor: &ModuleCursor<'_>,
    dest: Gpr,
    mut value: u64,
) -> Result<u32, ModuleError> {
    let mask = if dest.wide {
        u64::MAX
    } else {
        u64::from(u32::MAX)
    };
    let signed_value = value as i64;
    if !dest.wide && (signed_value < i64::from(i32::MIN) || signed_value > i64::from(u32::MAX)) {
        return Err(cursor.fail_literal(b"AArch64 move immediate exceeds the destination width"));
    }
    value &= mask;
    let width_bit = u32::from(dest.wide) << 31;
    for inverted in [false, true] {
        let candidate = if inverted { value ^ mask } else { value };
        let half = if candidate == 0 {
            0
        } else {
            candidate.trailing_zeros() / 16
        };
        if candidate >> (16 * half) <= u64::from(u16::MAX) {
            let op = if inverted {
                bits(Op::MovNW)
            } else {
                bits(Op::MovZ) & !(1 << 31)
            };
            return Ok(op
                | width_bit
                | (half << 21)
                | ((candidate >> (half * 16)) as u32) << 5
                | dest.number);
        }
    }
    let mut field = 0;
    if !logical_immediate(value, if dest.wide { 64 } else { 32 }, &mut field) {
        return Err(
            cursor.fail_literal(b"AArch64 move immediate is not encodable in one instruction")
        );
    }
    Ok(bits(Op::OrrImmW) | width_bit | (31 << 5) | field | dest.number)
}

fn r#move(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    if immediate_start(cursor) {
        if dest.stack {
            return Err(cursor
                .fail_literal(b"AArch64 move immediate requires a general-purpose destination"));
        }
        let value = immediate(cursor, symbols)?;
        return Ok(AssemblyWord::new(
            move_immediate(cursor, dest, value)?,
            0,
            0,
            0,
        ));
    }
    if register_spelling(cursor, b"v", true) {
        if dest.stack {
            return Err(cursor.fail_literal(
                b"AArch64 SIMD lane extraction requires a general-purpose destination",
            ));
        }
        return extract_neon_lane(cursor, symbols, dest.number, dest.wide);
    }
    let source = gpr(cursor, symbols)?;
    if source.wide != dest.wide
        || ((source.stack || dest.stack)
            && ((source.number == 31 && !source.stack) || (dest.number == 31 && !dest.stack)))
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 move"));
    }
    if source.stack || dest.stack {
        let op = if dest.wide { Op::AddI } else { Op::AddIW };
        let mut result = AssemblyWord::new(bits(op) | dest.number | (source.number << 5), 0, 0, 0);
        if dest.stack && (!source.stack || !dest.wide) {
            result.stack_change = i32::MIN;
        }
        return Ok(result);
    }
    let op = if dest.wide { Op::Orr } else { Op::OrrW };
    Ok(AssemblyWord::new(
        bits(op) | dest.number | (31 << 5) | (source.number << 16),
        0,
        0,
        0,
    ))
}

fn crc32(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
    enabled: bool,
) -> Result<AssemblyWord, ModuleError> {
    if !enabled {
        return Err(cursor.fail_literal(b"AArch64 CRC instruction requires the crc extension"));
    }
    let castagnoli = mnemonic.len() == 7 && mnemonic[5] == b'c';
    let width = match mnemonic.last() {
        Some(b'b') => 0,
        Some(b'h') => 1,
        Some(b'w') => 2,
        Some(b'x') => 3,
        _ => 4,
    };
    if (!castagnoli && mnemonic.len() != 6) || width == 4 {
        return Err(cursor.fail(&ByteString::concat(
            b"unknown AArch64 CRC instruction ",
            mnemonic,
        )?));
    }
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let initial = gpr(cursor, symbols)?;
    comma(cursor)?;
    let source = gpr(cursor, symbols)?;
    if dest.wide
        || initial.wide
        || source.wide != (width == 3)
        || dest.stack
        || initial.stack
        || source.stack
    {
        return Err(cursor.fail_literal(b"invalid AArch64 CRC register width"));
    }
    Ok(AssemblyWord::new(
        0x1ac04000
            | (u32::from(source.wide) << 31)
            | (u32::from(castagnoli) << 12)
            | (width << 10)
            | (source.number << 16)
            | (initial.number << 5)
            | dest.number,
        0,
        0,
        0,
    ))
}

fn multiply(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let first = gpr(cursor, symbols)?;
    comma(cursor)?;
    let second = gpr(cursor, symbols)?;
    let mut addend = Gpr {
        number: 31,
        wide: dest.wide,
        stack: false,
    };
    if !matches!(mnemonic, b"mul" | b"mneg") {
        comma(cursor)?;
        addend = gpr(cursor, symbols)?;
    }
    if dest.wide != first.wide
        || dest.wide != second.wide
        || dest.wide != addend.wide
        || dest.stack
        || first.stack
        || second.stack
        || addend.stack
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 multiply"));
    }
    let base = bits(if matches!(mnemonic, b"msub" | b"mneg") {
        Op::MsubW
    } else {
        Op::MaddW
    });
    Ok(AssemblyWord::new(
        base | (u32::from(dest.wide) << 31)
            | (second.number << 16)
            | (addend.number << 10)
            | (first.number << 5)
            | dest.number,
        0,
        0,
        0,
    ))
}

struct BitRearrange {
    name: &'static [u8],
    word: u32,
}

const kBitRearrange: &[BitRearrange] = &[
    BitRearrange {
        name: b"rbit",
        word: 0x5ac00000,
    },
    BitRearrange {
        name: b"rev16",
        word: 0x5ac00400,
    },
    BitRearrange {
        name: b"rev",
        word: 0x5ac00800,
    },
    BitRearrange {
        name: b"rev32",
        word: 0x5ac00800,
    },
    BitRearrange {
        name: b"clz",
        word: 0x5ac01000,
    },
    BitRearrange {
        name: b"cls",
        word: 0x5ac01400,
    },
];

fn rearrange_bits(
    form: &BitRearrange,
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let source = gpr(cursor, symbols)?;
    if dest.wide != source.wide
        || dest.stack
        || source.stack
        || (!dest.wide && form.name == b"rev32")
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 bit rearrangement"));
    }
    let word = form.word
        | (u32::from(dest.wide) << 31)
        | if dest.wide && form.name == b"rev" {
            0x400
        } else {
            0
        };
    Ok(AssemblyWord::new(
        word | (source.number << 5) | dest.number,
        0,
        0,
        0,
    ))
}

fn compare_conditionally(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let first = gpr(cursor, symbols)?;
    if first.stack {
        return Err(
            cursor.fail_literal(b"AArch64 conditional compare requires a general-purpose register")
        );
    }
    comma(cursor)?;
    let use_immediate = immediate_start(cursor);
    let second = if use_immediate {
        let value = immediate(cursor, symbols)?;
        fit(cursor, value, 31)?
    } else {
        let reg = gpr(cursor, symbols)?;
        if reg.stack || reg.wide != first.wide {
            return Err(cursor.fail_literal(b"invalid AArch64 conditional compare registers"));
        }
        reg.number
    };
    comma(cursor)?;
    let flags = immediate(cursor, symbols)?;
    let flags = fit(cursor, flags, 15)?;
    comma(cursor)?;
    let name = cursor.word()?;
    let code = condition(cursor, name.as_bytes())?;
    let word = bits(if use_immediate { Op::CcmpIW } else { Op::CcmpW })
        ^ (u32::from(mnemonic == b"ccmn") << 30);
    Ok(AssemblyWord::new(
        word | (u32::from(first.wide) << 31)
            | (second << 16)
            | (code << 12)
            | (first.number << 5)
            | flags,
        0,
        0,
        0,
    ))
}

fn select_conditionally(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let set = matches!(mnemonic, b"cset" | b"csetm");
    let alias = set || matches!(mnemonic, b"cinc" | b"cinv" | b"cneg");
    let first = if set {
        Gpr {
            number: 31,
            wide: dest.wide,
            stack: false,
        }
    } else {
        gpr(cursor, symbols)?
    };
    if !set {
        comma(cursor)?;
    }
    let second = if alias { first } else { gpr(cursor, symbols)? };
    if !alias {
        comma(cursor)?;
    }
    if dest.wide != first.wide
        || dest.wide != second.wide
        || dest.stack
        || first.stack
        || second.stack
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 conditional select"));
    }
    let name = cursor.word()?;
    let mut code = condition(cursor, name.as_bytes())?;
    if alias {
        if code >= 14 {
            return Err(cursor.fail_literal(b"invalid AArch64 conditional select alias condition"));
        }
        code ^= 1;
    }
    let invert = matches!(mnemonic, b"csinv" | b"csetm" | b"cinv");
    let negate = matches!(mnemonic, b"csneg" | b"cneg");
    let increment = matches!(mnemonic, b"csinc" | b"cset" | b"cinc");
    Ok(AssemblyWord::new(
        bits(Op::CselW)
            | (u32::from(dest.wide) << 31)
            | (u32::from(invert || negate) << 30)
            | (second.number << 16)
            | (code << 12)
            | (u32::from(increment || negate) << 10)
            | (first.number << 5)
            | dest.number,
        0,
        0,
        0,
    ))
}

fn register_address_field(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    scale: u32,
) -> Result<u32, ModuleError> {
    let index = gpr(cursor, symbols)?;
    let kind = if cursor.take(b',') {
        cursor.word()?
    } else {
        ByteString::new()
    };
    let kind = kind.as_bytes();
    let option = match kind {
        b"uxtw" => 2,
        b"sxtw" => 6,
        b"sxtx" => 7,
        _ => 3,
    };
    if index.stack
        || index.wide != matches!(option, 3 | 7)
        || (option == 3 && !kind.is_empty() && kind != b"lsl")
    {
        return Err(cursor.fail_literal(b"invalid AArch64 register offset"));
    }
    cursor.space();
    let shift = if cursor.current(0) == b']' {
        0
    } else {
        immediate(cursor, symbols)?
    };
    if shift != 0 && shift != u64::from(scale) {
        return Err(
            cursor.fail_literal(b"AArch64 register offset shift differs from the access size")
        );
    }
    Ok((index.number << 16) | (option << 13) | (u32::from(shift != 0) << 12))
}

struct TransferRegister {
    number: u32,
    scale: u32,
    vector: bool,
    stack: bool,
}

fn transfer_register(
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<TransferRegister, ModuleError> {
    if register_spelling(cursor, b"bhsdq", false) {
        let bank = cursor.current(0);
        let name = cursor.word()?;
        let spelling = name.as_bytes();
        let mut reg = Register::default();
        if !parse_aarch64_register(spelling, spelling.len(), &mut reg)
            || reg.bank != RegisterBank::Vector
        {
            return Err(cursor.fail_literal(b"invalid AArch64 SIMD/FP register"));
        }
        let scale = match bank {
            b'b' => 0,
            b'h' => 1,
            b's' => 2,
            b'd' => 3,
            _ => 4,
        };
        return Ok(TransferRegister {
            number: u32::from(reg.number),
            scale,
            vector: true,
            stack: false,
        });
    }
    let reg = gpr(cursor, symbols)?;
    Ok(TransferRegister {
        number: reg.number,
        scale: if reg.wide { 3 } else { 2 },
        vector: false,
        stack: reg.stack,
    })
}

fn float_move(
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
    enabled: bool,
) -> Result<AssemblyWord, ModuleError> {
    if !enabled {
        return Err(cursor.fail_literal(b"AArch64 fmov requires the fp extension"));
    }
    let dest = transfer_register(cursor, symbols)?;
    comma(cursor)?;
    let source = transfer_register(cursor, symbols)?;
    if (!dest.vector && !source.vector)
        || dest.stack
        || source.stack
        || dest.scale != source.scale
        || !matches!(dest.scale, 2 | 3)
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 fmov"));
    }
    let wide = dest.scale == 3;
    let transfer = match (dest.vector, wide) {
        (true, true) => Op::FmovDX,
        (true, false) => Op::FmovSW,
        (false, true) => Op::FmovXD,
        (false, false) => Op::FmovWS,
    };
    let op = if dest.vector && source.vector {
        bits(Op::FmovFP) | (u32::from(wide) << 22)
    } else {
        bits(transfer)
    };
    Ok(AssemblyWord::new(
        op | (source.number << 5) | dest.number,
        0,
        0,
        0,
    ))
}

fn load_store(
    name: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    let load = name[0] == b'l';
    let unscaled = name[2] == b'u';
    let sign = name.len() > 3 && name[name.len() - 2] == b's';
    let narrow = match name.last() {
        Some(b'b') => 1,
        Some(b'h') => 2,
        Some(b'w') => 4,
        _ => 0,
    };
    let value = transfer_register(cursor, symbols)?;
    let wide = value.scale == 3;
    if value.stack
        || (value.vector && (narrow != 0 || !features.fp))
        || (narrow != 0 && !sign && wide)
        || (narrow == 4 && !wide)
    {
        return Err(cursor.fail_literal(b"invalid register width for AArch64 load or store"));
    }
    comma(cursor)?;
    if !cursor.take(b'[') {
        if !load || unscaled || (narrow != 0 && narrow != 4) || (value.vector && value.scale < 2) {
            return Err(cursor.fail_literal(b"expected an AArch64 base address"));
        }
        let kind = if value.vector {
            value.scale - 2
        } else if sign {
            2
        } else {
            u32::from(wide)
        };
        let word = 0x18000000 | (kind << 30) | (u32::from(value.vector) << 26) | value.number;
        let pooled = cursor.take(b'=');
        let expr = operand_expression(cursor, symbols)?;
        if !pooled {
            return relocated(cursor, word, LdPrelLo19, expr);
        }
        if sign || value.vector || expr.negative != kNoId {
            return Err(cursor.fail_literal(b"invalid AArch64 literal pool expression"));
        }
        let mut literal = AssemblyWord::new(word, LdPrelLo19, expr.positive, expr.bits as i64);
        literal.literal_width = if wide { 8 } else { 4 };
        return Ok(literal);
    }
    let base = gpr(cursor, symbols)?;
    if !base.wide || (base.number == 31 && !base.stack) {
        return Err(cursor.fail_literal(b"invalid AArch64 base register"));
    }
    let scale = match narrow {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => value.scale,
    };
    let mode = if scale == 4 {
        2 + u32::from(load)
    } else if !sign {
        u32::from(load)
    } else if wide {
        2
    } else {
        3
    };
    let fields = ((scale & 3) << 30)
        | (mode << 22)
        | (u32::from(value.vector) << 26)
        | (base.number << 5)
        | value.number;
    let mut offset = 0;
    let inside = cursor.take(b',');
    if inside {
        let hash = cursor.take(b'#');
        if !unscaled && cursor.take(b':') {
            if cursor.word()?.as_bytes() != b"lo12" || !cursor.take(b':') {
                return Err(cursor.fail_literal(b"unsupported AArch64 address relocation modifier"));
            }
            let relocations = [Ldst8Lo12, Ldst16Lo12, Ldst32Lo12, Ldst64Lo12, Ldst128Lo12];
            let expr = operand_expression(cursor, symbols)?;
            let result = relocated(
                cursor,
                0x39000000 | fields,
                relocations[scale as usize],
                expr,
            )?;
            if !cursor.take(b']') {
                return Err(cursor.fail_literal(b"expected a closing AArch64 address bracket"));
            }
            return Ok(result);
        }
        if !hash && !immediate_start(cursor) && !unscaled {
            let index = register_address_field(cursor, symbols, scale)?;
            if !cursor.take(b']') {
                return Err(cursor.fail_literal(b"expected a closing AArch64 address bracket"));
            }
            return Ok(AssemblyWord::new(0x38200800 | fields | index, 0, 0, 0));
        }
        offset = immediate(cursor, symbols)? as i64;
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 address bracket"));
    }
    let pre = cursor.take(b'!');
    let post = !pre && cursor.take(b',');
    if pre || post {
        if unscaled || (post && inside) {
            return Err(cursor.fail_literal(b"invalid AArch64 load or store writeback"));
        }
        if !value.vector && base.number != 31 && base.number == value.number {
            return Err(cursor
                .fail_literal(b"AArch64 load or store writeback overlaps the transfer register"));
        }
        if post {
            offset = immediate(cursor, symbols)? as i64;
        }
    }
    let unit = 1i64 << scale;
    if !unscaled && !pre && !post && offset >= 0 && offset % unit == 0 && offset / unit <= 4095 {
        return Ok(AssemblyWord::new(
            0x39000000 | fields | ((offset / unit) as u32) << 10,
            0,
            0,
            0,
        ));
    }
    if !(-256..=255).contains(&offset) {
        return Err(cursor.fail_literal(b"AArch64 signed load or store offset is out of range"));
    }
    let writeback = if pre {
        3 << 10
    } else if post {
        1 << 10
    } else {
        0
    };
    let mut result = AssemblyWord::new(
        0x38000000 | fields | writeback | ((offset as u32 & 511) << 12),
        0,
        0,
        0,
    );
    if base.stack && writeback != 0 {
        result.stack_change = -(offset as i32);
    }
    Ok(result)
}

fn prefetch_operation(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<u32, ModuleError> {
    if immediate_start(cursor) {
        let value = immediate(cursor, expressions)?;
        return fit(cursor, value, 31);
    }
    let name = cursor.word()?;
    let name = name.as_bytes();
    let operation = match name.get(..3) {
        Some(b"pld") => 0,
        Some(b"pli") => 1,
        Some(b"pst") => 2,
        _ => 3,
    };
    if operation == 3
        || name.len() != 9
        || name[3] != b'l'
        || !(b'1'..=b'3').contains(&name[4])
        || !matches!(&name[5..], b"keep" | b"strm")
    {
        return Err(cursor.fail(&ByteString::concat(
            b"unknown AArch64 prefetch operation ",
            name,
        )?));
    }
    Ok((operation << 3) | (u32::from(name[4] - b'1') << 1) | u32::from(name[5] == b's'))
}

fn prefetch(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let op = prefetch_operation(cursor, symbols)?;
    comma(cursor)?;
    if !cursor.take(b'[') {
        let value = operand_expression(cursor, symbols)?;
        return relocated(cursor, 0xd8000000 | op, LdPrelLo19, value);
    }
    let base = gpr(cursor, symbols)?;
    if !base.wide || (base.number == 31 && !base.stack) {
        return Err(cursor.fail_literal(b"invalid register for AArch64 prefetch address"));
    }
    let mut word = 0xf9800000 | (base.number << 5) | op;
    if cursor.take(b',') {
        if immediate_start(cursor) {
            let offset = immediate(cursor, symbols)?;
            if offset & 7 != 0 {
                return Err(cursor.fail_literal(b"misaligned AArch64 prefetch offset"));
            }
            word |= fit(cursor, offset >> 3, 4095)? << 10;
        } else {
            word =
                0xf8a00800 | register_address_field(cursor, symbols, 3)? | (base.number << 5) | op;
        }
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 prefetch address bracket"));
    }
    Ok(AssemblyWord::new(word, 0, 0, 0))
}

fn load_store_pair(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    let load = mnemonic[0] == b'l';
    let nontemporal = mnemonic[2] == b'n';
    let first = transfer_register(cursor, symbols)?;
    comma(cursor)?;
    let second = transfer_register(cursor, symbols)?;
    comma(cursor)?;
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 pair base address"));
    }
    let base = gpr(cursor, symbols)?;
    if !base.wide
        || (base.number == 31 && !base.stack)
        || first.scale != second.scale
        || first.vector != second.vector
        || first.stack
        || second.stack
        || (first.vector && (!features.fp || first.scale < 2))
    {
        return Err(cursor.fail_literal(b"invalid AArch64 pair registers"));
    }
    let inside = cursor.take(b',');
    let mut offset = if inside {
        immediate(cursor, symbols)? as i64
    } else {
        0
    };
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 address bracket"));
    }
    let pre = cursor.take(b'!');
    let post = !pre && cursor.take(b',');
    if post {
        if inside {
            return Err(cursor.fail_literal(b"two offsets in AArch64 pair address"));
        }
        offset = immediate(cursor, symbols)? as i64;
    }
    if nontemporal && (pre || post) {
        return Err(cursor.fail_literal(b"AArch64 non-temporal pair does not accept writeback"));
    }
    if !first.vector
        && (pre || post)
        && base.number != 31
        && (base.number == first.number || base.number == second.number)
    {
        return Err(cursor.fail_literal(b"AArch64 pair writeback overlaps a transfer register"));
    }
    if load && first.number == second.number {
        return Err(cursor.fail_literal(b"AArch64 pair load destinations overlap"));
    }
    let scale = 1_i64 << first.scale;
    if offset % scale != 0 || !(-64..=63).contains(&(offset / scale)) {
        return Err(cursor.fail_literal(b"AArch64 pair offset is out of range"));
    }
    let mode = if first.vector {
        first.scale - 2
    } else if first.scale == 3 {
        2
    } else {
        0
    };
    let op = 0x29000000 | (mode << 30) | (u32::from(first.vector) << 26) | (u32::from(load) << 22);
    let mut word = op
        | first.number
        | (base.number << 5)
        | (second.number << 10)
        | (((offset / scale) as u32 & 127) << 15);
    if nontemporal {
        word &= !(1 << 24);
    } else if pre {
        word |= 1 << 23;
    } else if post {
        word = (word & !(1 << 24)) | (1 << 23);
    }
    let mut result = AssemblyWord::new(word, 0, 0, 0);
    if base.stack && (pre || post) {
        result.stack_change = -(offset as i32);
    }
    Ok(result)
}

fn sve_register(cursor: &mut ModuleCursor<'_>, bank: u8, bytes: bool) -> Result<u32, ModuleError> {
    let name = module_macro_name(cursor.word()?);
    if name.as_bytes().first() != Some(&bank) {
        return Err(cursor.fail_literal(b"incorrect AArch64 SVE register bank"));
    }
    let mut reg =
        ModuleCursor::from_source(name.as_bytes(), 1, cursor.line(), cursor.column(), None);
    let number = fit(cursor, reg.number()?, if bank == b'p' { 15 } else { 31 })?;
    if bytes && (!reg.take(b'.') || reg.word()?.as_bytes() != b"b") {
        return Err(cursor.fail_literal(b"AArch64 predicate requires a byte arrangement"));
    }
    reg.finish()?;
    Ok(number)
}

fn vector_length(
    streaming: bool,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    if !dest.wide || dest.stack {
        return Err(cursor.fail_literal(b"AArch64 vector length requires an x register"));
    }
    comma(cursor)?;
    let count = immediate(cursor, symbols)? as i64;
    if !(-32..=31).contains(&count) {
        return Err(cursor.fail_literal(b"AArch64 vector length multiplier is out of range"));
    }
    let op = if streaming { 0x04bf5800 } else { 0x04bf5000 };
    Ok(AssemblyWord::new(
        op | ((count as u32 & 63) << 5) | dest.number,
        0,
        0,
        0,
    ))
}

fn vector_address_offset(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<i64, ModuleError> {
    if !cursor.take(b',') {
        return Ok(0);
    }
    let offset = immediate(cursor, expressions)? as i64;
    comma(cursor)?;
    if module_macro_name(cursor.word()?).as_bytes() != b"mul"
        || module_macro_name(cursor.word()?).as_bytes() != b"vl"
    {
        return Err(cursor.fail_literal(b"expected mul vl in AArch64 vector address"));
    }
    Ok(offset)
}

fn sve_instruction(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    enabled: bool,
) -> Result<AssemblyWord, ModuleError> {
    if !enabled {
        return Err(cursor.fail_literal(b"AArch64 SVE instruction requires the sve extension"));
    }
    if mnemonic == b"rdvl" {
        return vector_length(false, cursor, symbols);
    }
    if matches!(mnemonic, b"pfalse" | b"rdffr" | b"wrffr") {
        let reg = sve_register(cursor, b'p', true)?;
        if mnemonic == b"wrffr" {
            return Ok(AssemblyWord::new(0x25289000 | (reg << 5), 0, 0, 0));
        }
        let op = if mnemonic == b"rdffr" {
            0x2519f000
        } else {
            0x2518e400
        };
        return Ok(AssemblyWord::new(op | reg, 0, 0, 0));
    }
    cursor.space();
    let vector = cursor.current(0) == b'z';
    let reg = sve_register(cursor, if vector { b'z' } else { b'p' }, false)?;
    comma(cursor)?;
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 SVE address"));
    }
    let base = gpr(cursor, symbols)?;
    if !base.wide || (base.number == 31 && !base.stack) {
        return Err(cursor.fail_literal(b"invalid AArch64 SVE base register"));
    }
    let offset = vector_address_offset(cursor, symbols)?;
    if !(-256..=255).contains(&offset) || !cursor.take(b']') {
        return Err(cursor.fail_literal(b"invalid AArch64 SVE address displacement"));
    }
    let field = offset as u32 & 511;
    let opcode = if mnemonic == b"ldr" {
        0x85800000
    } else {
        0xe5800000
    };
    Ok(AssemblyWord::new(
        opcode
            | (u32::from(vector) << 14)
            | ((field & 0x1f8) << 13)
            | ((field & 7) << 10)
            | (base.number << 5)
            | reg,
        0,
        0,
        0,
    ))
}

fn uses_sve(mnemonic: &[u8], cursor: &mut ModuleCursor<'_>) -> bool {
    if matches!(mnemonic, b"rdvl" | b"pfalse" | b"rdffr" | b"wrffr") {
        return true;
    }
    if !matches!(mnemonic, b"ldr" | b"str") {
        return false;
    }
    register_spelling(cursor, b"zp", false)
}

fn uses_sme(mnemonic: &[u8], cursor: &mut ModuleCursor<'_>) -> bool {
    if matches!(mnemonic, b"rdsvl" | b"smstart" | b"smstop") {
        return true;
    }
    if !matches!(mnemonic, b"ldr" | b"str") {
        return false;
    }
    cursor.space();
    cursor.starts_with(b"za[") || cursor.starts_with(b"za ")
}

fn sme_instruction(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    enabled: bool,
) -> Result<AssemblyWord, ModuleError> {
    if !enabled {
        return Err(cursor.fail_literal(b"AArch64 SME instruction requires the sme extension"));
    }
    if mnemonic == b"rdsvl" {
        return vector_length(true, cursor, symbols);
    }
    if matches!(mnemonic, b"smstart" | b"smstop") {
        let kind = if cursor.end() {
            ByteString::new()
        } else {
            module_macro_name(cursor.word()?)
        };
        let state = match kind.as_bytes() {
            b"sm" => 2,
            b"za" => 4,
            b"" => 6,
            _ => return Err(cursor.fail_literal(b"invalid AArch64 SME streaming state")),
        };
        return Ok(AssemblyWord::new(
            0xd503407f | ((state + u32::from(mnemonic == b"smstart")) << 8),
            0,
            0,
            0,
        ));
    }
    if module_macro_name(cursor.word()?).as_bytes() != b"za" || !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 SME array vector"));
    }
    let index = gpr(cursor, symbols)?;
    if index.wide || !(12..=15).contains(&index.number) {
        return Err(cursor.fail_literal(b"AArch64 SME array vector requires an index in w12-w15"));
    }
    comma(cursor)?;
    let lane = immediate(cursor, symbols)?;
    let lane = fit(cursor, lane, 15)?;
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 SME array bracket"));
    }
    comma(cursor)?;
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 SME array address"));
    }
    let base = gpr(cursor, symbols)?;
    let offset = vector_address_offset(cursor, symbols)?;
    if !base.wide
        || (base.number == 31 && !base.stack)
        || offset != i64::from(lane)
        || !cursor.take(b']')
    {
        return Err(cursor.fail_literal(b"invalid AArch64 SME array address"));
    }
    let op = if mnemonic == b"ldr" {
        0xe1000000
    } else {
        0xe1200000
    };
    Ok(AssemblyWord::new(
        op | ((index.number - 12) << 13) | (base.number << 5) | lane,
        0,
        0,
        0,
    ))
}

struct AtomicAccess {
    mnemonic: &'static [u8],
    opcode: u32,
    status: bool,
    pair: bool,
}

const kAtomicAccesses: &[AtomicAccess] = &[
    AtomicAccess {
        mnemonic: b"ldar",
        opcode: bits(Op::Ldar),
        status: false,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"stlr",
        opcode: bits(Op::Stlr),
        status: false,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"ldxr",
        opcode: bits(Op::Ldxr),
        status: false,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"ldaxr",
        opcode: bits(Op::Ldxr) | 0x8000,
        status: false,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"stxr",
        opcode: bits(Op::Stxr),
        status: true,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"stlxr",
        opcode: bits(Op::Stxr) | 0x8000,
        status: true,
        pair: false,
    },
    AtomicAccess {
        mnemonic: b"ldxp",
        opcode: 0x087f0000,
        status: false,
        pair: true,
    },
    AtomicAccess {
        mnemonic: b"ldaxp",
        opcode: 0x087f8000,
        status: false,
        pair: true,
    },
    AtomicAccess {
        mnemonic: b"stxp",
        opcode: 0x08200000,
        status: true,
        pair: true,
    },
    AtomicAccess {
        mnemonic: b"stlxp",
        opcode: 0x08208000,
        status: true,
        pair: true,
    },
];

fn atomic_access(
    form: &AtomicAccess,
    narrow: u32,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let mut status = 0;
    if form.status {
        let result = gpr(cursor, symbols)?;
        if result.wide || result.stack {
            return Err(
                cursor.fail_literal(b"AArch64 store-exclusive status requires a w register")
            );
        }
        status = result.number;
        comma(cursor)?;
    }
    let value = gpr(cursor, symbols)?;
    comma(cursor)?;
    let mut pair = 0;
    if form.pair {
        let second = gpr(cursor, symbols)?;
        if narrow != 0
            || second.wide != value.wide
            || second.stack
            || (!form.status && second.number == value.number)
        {
            return Err(cursor.fail_literal(b"invalid AArch64 exclusive pair registers"));
        }
        pair = second.number << 10;
        comma(cursor)?;
    }
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 atomic address"));
    }
    let base = gpr(cursor, symbols)?;
    if value.stack
        || (narrow != 0 && value.wide)
        || !base.wide
        || (base.number == 31 && !base.stack)
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 atomic access"));
    }
    if cursor.take(b',') && immediate(cursor, symbols)? != 0 {
        return Err(cursor.fail_literal(b"AArch64 atomic access does not accept an offset"));
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 atomic address bracket"));
    }
    let size = if narrow != 0 {
        narrow - 1
    } else if value.wide {
        3
    } else {
        2
    };
    Ok(AssemblyWord::new(
        form.opcode | (size << 30) | (status << 16) | (base.number << 5) | value.number | pair,
        0,
        0,
        0,
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AtomicOperation {
    Rmw,
    Store,
    Swap,
    Compare,
    ComparePair,
}

struct LseForm {
    operation: AtomicOperation,
    code: u32,
    width: u32,
    acquire: bool,
    release: bool,
    unprivileged: bool,
}

fn lse_form(mnemonic: &[u8]) -> Option<LseForm> {
    let mut prefix = 0;
    let mut code = 0;
    let mut unprivileged = false;
    let mut operation = AtomicOperation::Rmw;
    if mnemonic.starts_with(b"casp") {
        prefix = 4;
        operation = AtomicOperation::ComparePair;
    } else if mnemonic.starts_with(b"cas") || mnemonic.starts_with(b"swp") {
        prefix = 3;
        operation = if mnemonic[0] == b'c' {
            AtomicOperation::Compare
        } else {
            AtomicOperation::Swap
        };
        if operation == AtomicOperation::Swap && mnemonic.get(3) == Some(&b't') {
            prefix += 1;
            unprivileged = true;
        }
    } else if mnemonic.starts_with(b"ld") || mnemonic.starts_with(b"st") {
        const OPS: &[&[u8]] = &[
            b"add", b"clr", b"eor", b"set", b"smax", b"smin", b"umax", b"umin",
        ];
        unprivileged = mnemonic.starts_with(b"ldt");
        let start = if unprivileged { 3 } else { 2 };
        for op in OPS {
            if mnemonic[start..].starts_with(op) {
                prefix = start + op.len();
                break;
            }
            code += 1;
        }
        operation = if mnemonic[0] == b's' {
            AtomicOperation::Store
        } else {
            AtomicOperation::Rmw
        };
    }
    if prefix == 0 {
        return None;
    }
    let acquire = mnemonic.get(prefix) == Some(&b'a');
    prefix += usize::from(acquire);
    let release = mnemonic.get(prefix) == Some(&b'l');
    prefix += usize::from(release);
    if operation == AtomicOperation::Compare && mnemonic.get(prefix) == Some(&b't') {
        prefix += 1;
        unprivileged = true;
    }
    let mut width = 0;
    if operation != AtomicOperation::ComparePair
        && mnemonic.len() > prefix
        && matches!(mnemonic[prefix], b'b' | b'h')
    {
        width = if mnemonic[prefix] == b'b' { 1 } else { 2 };
        prefix += 1;
    }
    if prefix != mnemonic.len()
        || (operation == AtomicOperation::Store && acquire)
        || (unprivileged && width != 0)
    {
        return None;
    }
    Some(LseForm {
        operation,
        code,
        width,
        acquire,
        release,
        unprivileged,
    })
}

fn pair_second(
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
    first: Gpr,
) -> Result<(), ModuleError> {
    comma(cursor)?;
    let second = gpr(cursor, symbols)?;
    if first.number & 1 != 0
        || second.number != first.number + 1
        || second.wide != first.wide
        || second.stack
    {
        return Err(cursor.fail_literal(b"AArch64 CASP requires an even-odd register pair"));
    }
    Ok(())
}

fn lse_access(
    form: &LseForm,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let pair = form.operation == AtomicOperation::ComparePair;
    let source = gpr(cursor, symbols)?;
    if pair {
        pair_second(cursor, symbols, source)?;
    }
    comma(cursor)?;
    let mut dest = Gpr {
        number: 31,
        wide: source.wide,
        stack: false,
    };
    if form.operation != AtomicOperation::Store {
        dest = gpr(cursor, symbols)?;
        if pair {
            pair_second(cursor, symbols, dest)?;
        }
        comma(cursor)?;
    }
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 LSE address"));
    }
    let base = gpr(cursor, symbols)?;
    if source.wide != dest.wide
        || source.stack
        || dest.stack
        || (form.width != 0 && source.wide)
        || !base.wide
        || (base.number == 31 && !base.stack)
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 LSE instruction"));
    }
    if cursor.take(b',') && immediate(cursor, symbols)? != 0 {
        return Err(cursor.fail_literal(b"AArch64 LSE instruction does not accept an offset"));
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 LSE address bracket"));
    }
    let regs = (source.number << 16) | (base.number << 5) | dest.number;
    let size = if pair {
        u32::from(source.wide)
    } else if form.width != 0 {
        form.width - 1
    } else if source.wide {
        3
    } else {
        2
    };
    if pair || form.operation == AtomicOperation::Compare {
        if form.unprivileged && !source.wide {
            return Err(
                cursor.fail_literal(b"AArch64 unprivileged compare-and-swap requires x registers")
            );
        }
        let base_word = if pair {
            0x08207c00
        } else if form.unprivileged {
            0x09807c00
        } else {
            0x08a07c00
        };
        return Ok(AssemblyWord::new(
            base_word
                | (size << 30)
                | (u32::from(form.acquire) << 22)
                | (u32::from(form.release) << 15)
                | regs,
            0,
            0,
            0,
        ));
    }
    let op = if form.operation == AtomicOperation::Swap {
        8
    } else {
        form.code
    };
    let base_word = if form.unprivileged {
        0x19200400 | (u32::from(source.wide) << 30)
    } else {
        0x38200000 | (size << 30)
    };
    Ok(AssemblyWord::new(
        base_word
            | (u32::from(form.acquire) << 23)
            | (u32::from(form.release) << 22)
            | (op << 12)
            | regs,
        0,
        0,
        0,
    ))
}

fn unprivileged_access(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let load = mnemonic[0] == b'l';
    let narrow = match mnemonic.last() {
        Some(b'b') => 1,
        Some(b'h') => 2,
        _ => 0,
    };
    let value = gpr(cursor, symbols)?;
    comma(cursor)?;
    if !cursor.take(b'[') {
        return Err(cursor.fail_literal(b"expected an AArch64 unprivileged address"));
    }
    let base = gpr(cursor, symbols)?;
    if value.stack
        || (narrow != 0 && value.wide)
        || !base.wide
        || (base.number == 31 && !base.stack)
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 unprivileged access"));
    }
    let mut displacement = 0;
    if cursor.take(b',') {
        displacement = immediate(cursor, symbols)? as i64;
    }
    if !(-256..=255).contains(&displacement) {
        return Err(cursor.fail_literal(b"AArch64 unprivileged displacement is out of range"));
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 unprivileged address bracket"));
    }
    let scale = if narrow != 0 {
        narrow - 1
    } else if value.wide {
        3
    } else {
        2
    };
    Ok(AssemblyWord::new(
        0x38000800
            | (u32::from(load) << 22)
            | (scale << 30)
            | ((displacement as u32 & 0x1ff) << 12)
            | (base.number << 5)
            | value.number,
        0,
        0,
        0,
    ))
}

fn carry_arithmetic(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let dest = gpr(cursor, symbols)?;
    comma(cursor)?;
    let negate = mnemonic[0] == b'n';
    let first = if negate {
        Gpr {
            number: 31,
            wide: dest.wide,
            stack: false,
        }
    } else {
        gpr(cursor, symbols)?
    };
    if !negate {
        comma(cursor)?;
    }
    let second = gpr(cursor, symbols)?;
    if dest.wide != first.wide
        || dest.wide != second.wide
        || dest.stack
        || first.stack
        || second.stack
    {
        return Err(cursor.fail_literal(b"invalid registers for AArch64 carry arithmetic"));
    }
    let flags = mnemonic.last() == Some(&b's');
    let subtract = mnemonic[0] != b'a';
    let mut opcode = 0x1a000000;
    let mut shift = 0;
    if matches!(mnemonic, b"neg" | b"negs") {
        opcode = bits(Op::AddW);
        let kind = if cursor.take(b',') {
            cursor.word()?
        } else {
            ByteString::new()
        };
        shift = register_shift(
            cursor,
            symbols,
            if dest.wide { 64 } else { 32 },
            kind.as_bytes(),
            false,
        )?;
    }
    Ok(AssemblyWord::new(
        opcode
            | (u32::from(dest.wide) << 31)
            | (u32::from(subtract) << 30)
            | (u32::from(flags) << 29)
            | (second.number << 16)
            | (first.number << 5)
            | dest.number
            | shift,
        0,
        0,
        0,
    ))
}

struct SystemOperation {
    name: &'static [u8],
    fields: u16,
    register_operand: bool,
}

const kCacheOperations: &[SystemOperation] = &[
    SystemOperation {
        name: b"zva",
        fields: 0x1ba1,
        register_operand: true,
    },
    SystemOperation {
        name: b"ivac",
        fields: 0x03b1,
        register_operand: true,
    },
    SystemOperation {
        name: b"isw",
        fields: 0x03b2,
        register_operand: true,
    },
    SystemOperation {
        name: b"csw",
        fields: 0x03d2,
        register_operand: true,
    },
    SystemOperation {
        name: b"cisw",
        fields: 0x03f2,
        register_operand: true,
    },
    SystemOperation {
        name: b"cvac",
        fields: 0x1bd1,
        register_operand: true,
    },
    SystemOperation {
        name: b"cvau",
        fields: 0x1bd9,
        register_operand: true,
    },
    SystemOperation {
        name: b"civac",
        fields: 0x1bf1,
        register_operand: true,
    },
];

const kInstructionCacheOperations: &[SystemOperation] = &[
    SystemOperation {
        name: b"iallu",
        fields: 0x03a8,
        register_operand: false,
    },
    SystemOperation {
        name: b"ialluis",
        fields: 0x0388,
        register_operand: false,
    },
    SystemOperation {
        name: b"ivau",
        fields: 0x1ba9,
        register_operand: true,
    },
];

const kTranslationOperations: &[SystemOperation] = &[
    SystemOperation {
        name: b"alle1",
        fields: 0x243c,
        register_operand: false,
    },
    SystemOperation {
        name: b"alle1is",
        fields: 0x241c,
        register_operand: false,
    },
    SystemOperation {
        name: b"alle2",
        fields: 0x2438,
        register_operand: false,
    },
    SystemOperation {
        name: b"alle2is",
        fields: 0x2418,
        register_operand: false,
    },
    SystemOperation {
        name: b"aside1",
        fields: 0x043a,
        register_operand: true,
    },
    SystemOperation {
        name: b"aside1is",
        fields: 0x041a,
        register_operand: true,
    },
    SystemOperation {
        name: b"ipas2e1",
        fields: 0x2421,
        register_operand: true,
    },
    SystemOperation {
        name: b"ipas2e1is",
        fields: 0x2401,
        register_operand: true,
    },
    SystemOperation {
        name: b"ipas2le1",
        fields: 0x2425,
        register_operand: true,
    },
    SystemOperation {
        name: b"ipas2le1is",
        fields: 0x2405,
        register_operand: true,
    },
    SystemOperation {
        name: b"ripas2e1",
        fields: 0x2422,
        register_operand: true,
    },
    SystemOperation {
        name: b"ripas2e1is",
        fields: 0x2402,
        register_operand: true,
    },
    SystemOperation {
        name: b"ripas2le1",
        fields: 0x2426,
        register_operand: true,
    },
    SystemOperation {
        name: b"ripas2le1is",
        fields: 0x2406,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvaae1",
        fields: 0x0433,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvaae1is",
        fields: 0x0413,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvaale1",
        fields: 0x0437,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvaale1is",
        fields: 0x0417,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvae1",
        fields: 0x0431,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvae1is",
        fields: 0x0411,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvae2",
        fields: 0x2431,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvae2is",
        fields: 0x2411,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvale1",
        fields: 0x0435,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvale1is",
        fields: 0x0415,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvale2",
        fields: 0x2435,
        register_operand: true,
    },
    SystemOperation {
        name: b"rvale2is",
        fields: 0x2415,
        register_operand: true,
    },
    SystemOperation {
        name: b"vaae1",
        fields: 0x043b,
        register_operand: true,
    },
    SystemOperation {
        name: b"vaae1is",
        fields: 0x041b,
        register_operand: true,
    },
    SystemOperation {
        name: b"vaale1",
        fields: 0x043f,
        register_operand: true,
    },
    SystemOperation {
        name: b"vaale1is",
        fields: 0x041f,
        register_operand: true,
    },
    SystemOperation {
        name: b"vae1",
        fields: 0x0439,
        register_operand: true,
    },
    SystemOperation {
        name: b"vae1is",
        fields: 0x0419,
        register_operand: true,
    },
    SystemOperation {
        name: b"vae2",
        fields: 0x2439,
        register_operand: true,
    },
    SystemOperation {
        name: b"vae2is",
        fields: 0x2419,
        register_operand: true,
    },
    SystemOperation {
        name: b"vae2os",
        fields: 0x2409,
        register_operand: true,
    },
    SystemOperation {
        name: b"vale1",
        fields: 0x043d,
        register_operand: true,
    },
    SystemOperation {
        name: b"vale1is",
        fields: 0x041d,
        register_operand: true,
    },
    SystemOperation {
        name: b"vale2",
        fields: 0x243d,
        register_operand: true,
    },
    SystemOperation {
        name: b"vale2is",
        fields: 0x241d,
        register_operand: true,
    },
    SystemOperation {
        name: b"vale2os",
        fields: 0x240d,
        register_operand: true,
    },
    SystemOperation {
        name: b"vmalle1",
        fields: 0x0438,
        register_operand: false,
    },
    SystemOperation {
        name: b"vmalle1is",
        fields: 0x0418,
        register_operand: false,
    },
    SystemOperation {
        name: b"vmalls12e1",
        fields: 0x243e,
        register_operand: false,
    },
    SystemOperation {
        name: b"vmalls12e1is",
        fields: 0x241e,
        register_operand: false,
    },
    SystemOperation {
        name: b"vmalls12e1os",
        fields: 0x240e,
        register_operand: false,
    },
];

const kAddressTranslations: &[SystemOperation] = &[
    SystemOperation {
        name: b"s12e0r",
        fields: 0x23c6,
        register_operand: true,
    },
    SystemOperation {
        name: b"s12e0w",
        fields: 0x23c7,
        register_operand: true,
    },
    SystemOperation {
        name: b"s12e1r",
        fields: 0x23c4,
        register_operand: true,
    },
    SystemOperation {
        name: b"s12e1w",
        fields: 0x23c5,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e0r",
        fields: 0x03c2,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e0w",
        fields: 0x03c3,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e1r",
        fields: 0x03c0,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e1w",
        fields: 0x03c1,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e2r",
        fields: 0x23c0,
        register_operand: true,
    },
    SystemOperation {
        name: b"s1e2w",
        fields: 0x23c1,
        register_operand: true,
    },
];

fn uses_neon(mnemonic: &[u8], cursor: &mut ModuleCursor<'_>) -> bool {
    if matches!(
        mnemonic,
        b"ld1"
            | b"st1"
            | b"movi"
            | b"uzp1"
            | b"uzp2"
            | b"shl"
            | b"sri"
            | b"ext"
            | b"pmull"
            | b"pmull2"
    ) {
        return true;
    }
    if !matches!(
        mnemonic,
        b"mov" | b"add" | b"sub" | b"and" | b"orr" | b"eor" | b"rev32"
    ) {
        return false;
    }
    register_spelling(cursor, b"vd", true)
}

pub fn assemble_word(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    if uses_sve(mnemonic, cursor) {
        return sve_instruction(mnemonic, cursor, symbols, features.sve);
    }
    if uses_sme(mnemonic, cursor) {
        return sme_instruction(mnemonic, cursor, symbols, features.sme);
    }
    if uses_neon(mnemonic, cursor) {
        if !features.neon {
            return Err(
                cursor.fail_literal(b"AArch64 SIMD instructions require the simd extension")
            );
        }
        return assemble_neon(mnemonic, cursor, symbols, features);
    }
    if mnemonic == b".inst" {
        let value = immediate(cursor, symbols)?;
        return Ok(AssemblyWord::new(fit(cursor, value, u32::MAX)?, 0, 0, 0));
    }
    const HINTS: &[&[u8]] = &[b"nop", b"yield", b"wfe", b"wfi", b"sev", b"sevl"];
    if let Some(hint) = HINTS.iter().position(|&hint| hint == mnemonic) {
        return Ok(AssemblyWord::new(
            bits(Op::Nop) | ((hint as u32) << 5),
            0,
            0,
            0,
        ));
    }
    if mnemonic == b"eret" {
        return Ok(AssemblyWord::new(0xd69f03e0, 0, 0, 0));
    }
    if mnemonic == b"clrex" {
        let option = if cursor.end() {
            15
        } else {
            let value = immediate(cursor, symbols)?;
            fit(cursor, value, 15)?
        };
        return Ok(AssemblyWord::new(
            (bits(Op::Clrex) & !(15 << 8)) | (option << 8),
            0,
            0,
            0,
        ));
    }
    if mnemonic == b"hint" {
        let value = immediate(cursor, symbols)?;
        return Ok(AssemblyWord::new(
            bits(Op::Nop) | (fit(cursor, value, 127)? << 5),
            0,
            0,
            0,
        ));
    }
    if mnemonic == b"bti" {
        let kind = if cursor.end() {
            ByteString::new()
        } else {
            cursor.word()?
        };
        let hint = 32
            + match kind.as_bytes() {
                b"" => 0,
                b"c" => 2,
                b"j" => 4,
                b"jc" => 6,
                _ => return Err(cursor.fail_literal(b"unknown AArch64 BTI target kind")),
            };
        return Ok(AssemblyWord::new(bits(Op::Nop) | (hint << 5), 0, 0, 0));
    }
    if matches!(mnemonic, b"svc" | b"hvc" | b"smc" | b"brk") {
        let op = match mnemonic {
            b"svc" => bits(Op::Svc),
            b"hvc" => 0xd4000002,
            b"smc" => 0xd4000003,
            _ => 0xd4200000,
        };
        let value = immediate(cursor, symbols)?;
        return Ok(AssemblyWord::new(
            op | (fit(cursor, value, 65535)? << 5),
            0,
            0,
            0,
        ));
    }
    if matches!(mnemonic, b"mrs" | b"msr") {
        return system_move(mnemonic == b"mrs", cursor, symbols);
    }
    if mnemonic == b"dc" {
        return system_operation(kCacheOperations, cursor, symbols);
    }
    if mnemonic == b"ic" {
        return system_operation(kInstructionCacheOperations, cursor, symbols);
    }
    if mnemonic == b"tlbi" {
        return system_operation(kTranslationOperations, cursor, symbols);
    }
    if mnemonic == b"at" {
        return system_operation(kAddressTranslations, cursor, symbols);
    }
    if matches!(mnemonic, b"sys" | b"sysl") {
        return system_instruction(mnemonic == b"sysl", cursor, symbols);
    }
    if mnemonic == b"prfm" {
        return prefetch(cursor, symbols);
    }
    if matches!(mnemonic, b"dmb" | b"dsb" | b"isb") {
        let op = match mnemonic {
            b"dmb" => 0xd50330bf,
            b"dsb" => 0xd503309f,
            _ => 0xd50330df,
        };
        return Ok(AssemblyWord::new(
            op | (barrier_option(cursor, symbols)? << 8),
            0,
            0,
            0,
        ));
    }
    if matches!(mnemonic, b"ret" | b"br" | b"blr") {
        let reg = if mnemonic == b"ret" && cursor.end() {
            Gpr {
                number: 30,
                wide: true,
                stack: false,
            }
        } else {
            gpr(cursor, symbols)?
        };
        if !reg.wide || reg.number == 31 {
            return Err(cursor.fail_literal(b"invalid AArch64 indirect branch register"));
        }
        let op = match mnemonic {
            b"ret" => Op::Ret,
            b"br" => Op::Br,
            _ => Op::Blr,
        };
        return Ok(AssemblyWord::new(bits(op) | (reg.number << 5), 0, 0, 0));
    }
    if matches!(mnemonic, b"b" | b"bl") {
        let (op, relocation) = if mnemonic == b"b" {
            (Op::B, Jump26)
        } else {
            (Op::Bl, Call26)
        };
        let expr = operand_expression(cursor, symbols)?;
        return relocated(cursor, bits(op), relocation, expr);
    }
    if mnemonic.starts_with(b"b.")
        || (mnemonic.len() == 3 && mnemonic[0] == b'b' && condition_code(&mnemonic[1..]) != 16)
    {
        let code = condition(cursor, &mnemonic[if mnemonic[1] == b'.' { 2 } else { 1 }..])?;
        let expr = operand_expression(cursor, symbols)?;
        return relocated(cursor, bits(Op::BCond) | code, CondBranch19, expr);
    }
    if matches!(mnemonic, b"cbz" | b"cbnz" | b"tbz" | b"tbnz") {
        let reg = gpr(cursor, symbols)?;
        if reg.stack {
            return Err(
                cursor.fail_literal(b"AArch64 test branch requires a general-purpose register")
            );
        }
        comma(cursor)?;
        let test = mnemonic[0] == b't';
        let nonzero = mnemonic[2] == b'n';
        let mut word =
            bits(if test { Op::Tbz } else { Op::CbzW }) | (u32::from(nonzero) << 24) | reg.number;
        if test {
            let bit = immediate(cursor, symbols)?;
            let bit = fit(cursor, bit, if reg.wide { 63 } else { 31 })?;
            word |= (bit & 31) << 19 | (bit & 32) << 26;
            comma(cursor)?;
        } else if reg.wide {
            word |= 1 << 31;
        }
        let expr = operand_expression(cursor, symbols)?;
        return relocated(
            cursor,
            word,
            if test { TestBranch14 } else { CondBranch19 },
            expr,
        );
    }
    if matches!(mnemonic, b"adr" | b"adrp") {
        let reg = gpr(cursor, symbols)?;
        if !reg.wide || reg.stack {
            return Err(
                cursor.fail_literal(b"AArch64 address materialization requires an x register")
            );
        }
        comma(cursor)?;
        let (op, relocation) = if mnemonic == b"adr" {
            (Op::Adr, AdrPrelLo21)
        } else {
            (Op::Adrp, AdrPrelPage21)
        };
        let expr = operand_expression(cursor, symbols)?;
        return relocated(cursor, bits(op) | reg.number, relocation, expr);
    }
    if matches!(
        mnemonic,
        b"add" | b"sub" | b"adds" | b"subs" | b"cmp" | b"cmn"
    ) {
        return add_sub(mnemonic, cursor, symbols);
    }
    assemble_data_instruction(mnemonic, cursor, symbols, features)
}

fn assemble_data_instruction(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    features: &AssemblyFeatures,
) -> Result<AssemblyWord, ModuleError> {
    for form in kLogicalForms {
        if mnemonic == form.mnemonic {
            return logical_word(form, cursor, symbols);
        }
    }
    const BIT_OPERATIONS: &[&[u8]] = &[
        b"lsl", b"lsr", b"asr", b"ror", b"ubfm", b"sbfm", b"bfm", b"ubfx", b"sbfx", b"ubfiz",
        b"sbfiz", b"bfi", b"bfxil",
    ];
    if BIT_OPERATIONS.contains(&mnemonic) {
        return bit_operation(mnemonic, cursor, symbols);
    }
    for form in kBitRearrange {
        if mnemonic == form.name {
            return rearrange_bits(form, cursor, symbols);
        }
    }
    if mnemonic.starts_with(b"crc32") {
        return crc32(mnemonic, cursor, symbols, features.crc);
    }
    if matches!(mnemonic, b"mul" | b"madd" | b"msub" | b"mneg") {
        return multiply(mnemonic, cursor, symbols);
    }
    if matches!(mnemonic, b"ccmp" | b"ccmn") {
        return compare_conditionally(mnemonic, cursor, symbols);
    }
    const SELECTS: &[&[u8]] = &[
        b"csel", b"csinc", b"csinv", b"csneg", b"cset", b"csetm", b"cinc", b"cinv", b"cneg",
    ];
    if SELECTS.contains(&mnemonic) {
        return select_conditionally(mnemonic, cursor, symbols);
    }
    if matches!(
        mnemonic,
        b"neg" | b"negs" | b"ngc" | b"ngcs" | b"adc" | b"adcs" | b"sbc" | b"sbcs"
    ) {
        return carry_arithmetic(mnemonic, cursor, symbols);
    }
    if mnemonic == b"mov" {
        return r#move(cursor, symbols);
    }
    if mnemonic == b"fmov" {
        return float_move(cursor, symbols, features.fp);
    }
    if mnemonic == b"umov" {
        if !features.neon {
            return Err(cursor.fail_literal(b"AArch64 umov requires the simd extension"));
        }
        let dest = gpr(cursor, symbols)?;
        if dest.stack {
            return Err(cursor.fail_literal(b"AArch64 umov requires a general-purpose destination"));
        }
        comma(cursor)?;
        return extract_neon_lane(cursor, symbols, dest.number, dest.wide);
    }
    if matches!(mnemonic, b"movz" | b"movk" | b"movn") {
        let op = match mnemonic {
            b"movz" => Op::MovZ,
            b"movk" => Op::MovK,
            _ => Op::MovN,
        };
        return move_wide(op, cursor, symbols);
    }
    if matches!(
        mnemonic,
        b"ldtr" | b"sttr" | b"ldtrb" | b"sttrb" | b"ldtrh" | b"sttrh"
    ) {
        return unprivileged_access(mnemonic, cursor, symbols);
    }
    if let Some(form) = lse_form(mnemonic) {
        if if form.unprivileged {
            !features.lsui
        } else {
            !features.lse
        } {
            return Err(cursor.fail_literal(if form.unprivileged {
                b"AArch64 LSUI instruction requires the lsui extension"
            } else {
                b"AArch64 LSE instruction requires the lse extension"
            }));
        }
        return lse_access(&form, cursor, symbols);
    }
    let narrow = match mnemonic.last() {
        Some(b'b') => 1,
        Some(b'h') => 2,
        _ => 0,
    };
    let base_length = mnemonic.len() - usize::from(narrow != 0);
    for form in kAtomicAccesses {
        if &mnemonic[..base_length] == form.mnemonic {
            return atomic_access(form, narrow, cursor, symbols);
        }
    }
    if matches!(mnemonic, b"ldp" | b"stp" | b"ldnp" | b"stnp") {
        return load_store_pair(mnemonic, cursor, symbols, features);
    }
    if matches!(
        mnemonic,
        b"ldr"
            | b"str"
            | b"ldrb"
            | b"strb"
            | b"ldrh"
            | b"strh"
            | b"ldrsb"
            | b"ldrsh"
            | b"ldrsw"
            | b"ldur"
            | b"stur"
            | b"ldurb"
            | b"sturb"
            | b"ldurh"
            | b"sturh"
            | b"ldursb"
            | b"ldursh"
            | b"ldursw"
    ) {
        return load_store(mnemonic, cursor, symbols, features);
    }
    Err(cursor.fail(&ByteString::concat(
        b"unsupported AArch64 instruction ",
        mnemonic,
    )?))
}

pub fn finish_assembly_branches(object: &mut ObjectFile) -> Result<(), Error> {
    for id in 1..object.sections.len() {
        let section = &mut object.sections[id];
        let mut retained = 0;
        for index in 0..section.relocations.len() {
            let relocation = section.relocations[index];
            let target = &object.symbols[relocation.symbol as usize];
            let relative = matches!(
                relocation.r#type,
                Call26 | Jump26 | TestBranch14 | CondBranch19 | AdrPrelLo21 | LdPrelLo19
            );
            if relative && target.section == id as u32 && target.binding == Binding::Local {
                let mut error = ByteString::new();
                let offset = relocation.offset as usize;
                let room = (section.bytes.len() - offset) as u64;
                if !apply_relocation(
                    relocation.r#type,
                    &mut section.bytes[offset..],
                    room,
                    target.value.wrapping_add(relocation.addend as u64),
                    relocation.offset,
                    &mut error,
                )? {
                    return Err(AArch64Error::new(&error)?.into());
                }
            } else {
                section.relocations[retained] = relocation;
                retained += 1;
            }
        }
        section.relocations.truncate(retained);
    }
    Ok(())
}

pub fn append_code_padding(bytes: &mut Vec<u8>, count: u64) -> Result<(), BadAlloc> {
    vector::resize(bytes, bytes.len() + (count & 3) as usize, 0)?;
    let nop = bits(Op::Nop);
    for _ in 0..count / 4 {
        for byte in 0..4 {
            vector::push(bytes, (nop >> (8 * byte)) as u8)?;
        }
    }
    Ok(())
}

#[path = "encoding/system.rs"]
mod system;
pub use system::set_assembly_features;
use system::{
    assembly_extension, barrier_option, system_instruction, system_move, system_operation,
    system_register,
};
