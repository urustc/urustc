//! Assembles the instructions of the table, and those that copy or set
//! memory, whose names combine a few parts.

use super::{
    table::{Arg, ROWS, Row},
    *,
};

/// What the operands of one row fill in.
struct Fields {
    bits: u32,
    /// Whether the registers of a row that takes both widths are `x`.
    wide: Option<bool>,
    stack_change: i32,
}

/// `[x0`, and the offset that follows it or comes after the bracket.
struct Indexed {
    offset: i64,
    before: bool,
    after: bool,
}

pub(super) fn rows_named(name: &[u8]) -> &'static [Row] {
    let start = ROWS.partition_point(|row| row.name.as_bytes() < name);
    let end = ROWS.partition_point(|row| row.name.as_bytes() <= name);
    &ROWS[start..end]
}

/// The word of the first row for `mnemonic` that takes the operands, or
/// nothing if no row has this name.
pub(super) fn general_instruction(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    features: &AssemblyFeatures,
) -> Result<Option<AssemblyWord>, ModuleError> {
    let copies = memory_operation(mnemonic);
    let rows = match &copies {
        Some(row) => std::slice::from_ref(row),
        None => rows_named(mnemonic),
    };
    let start = *cursor;
    for row in rows {
        *cursor = start;
        let mut fields = Fields {
            bits: row.bits,
            wide: None,
            stack_change: 0,
        };
        match fields.read(row.args, cursor, symbols) {
            Ok(()) if cursor.end() => {
                if copies.is_some() {
                    let [a, b, c] = [0, 5, 16].map(|at| fields.bits >> at & 31);
                    if a == b || a == c || b == c {
                        let message = b"AArch64 memory operation names a register twice";
                        return Err(cursor.fail_literal(message));
                    }
                }
                if let Some(missing) = row.needs.missing(features.extensions) {
                    return Err(requires(cursor, mnemonic, missing.as_bytes()));
                }
                let mut word = AssemblyWord::new(fields.bits, 0, 0, 0);
                word.stack_change = fields.stack_change;
                return Ok(Some(word));
            }
            Err(error) if rows.len() == 1 => return Err(error),
            _ => {}
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    Err(cursor.fail(&ByteString::concat(
        b"invalid operands for AArch64 ",
        mnemonic,
    )?))
}

pub(super) fn requires(cursor: &ModuleCursor<'_>, name: &[u8], missing: &[u8]) -> ModuleError {
    let mut message = ByteString::new();
    for part in [b"AArch64 ", name, b" requires the ", missing, b" extension"] {
        if let Err(error) = message.append(part) {
            return error.into();
        }
    }
    cursor.fail(&message)
}

impl Fields {
    fn read(
        &mut self,
        args: &[Arg],
        cursor: &mut ModuleCursor<'_>,
        symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    ) -> Result<(), ModuleError> {
        for (index, arg) in args.iter().enumerate() {
            if matches!(arg, Arg::Shift) {
                if cursor.take(b',') {
                    let kind = cursor.word()?;
                    let width = if self.wide == Some(true) { 64 } else { 32 };
                    self.bits |= register_shift(cursor, symbols, width, kind.as_bytes(), true)?;
                }
                continue;
            }
            if index != 0 {
                comma(cursor)?;
            }
            self.operand(*arg, cursor, symbols)?;
        }
        Ok(())
    }

    fn operand(
        &mut self,
        arg: Arg,
        cursor: &mut ModuleCursor<'_>,
        symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    ) -> Result<(), ModuleError> {
        match arg {
            Arg::W(at) | Arg::X(at) => {
                let reg = gpr(cursor, symbols)?;
                if reg.stack || reg.wide != matches!(arg, Arg::X(_)) {
                    return Err(register_error(cursor));
                }
                self.bits |= reg.number << at;
            }
            Arg::P(at) => self.bits |= pointer(cursor, symbols)? << at,
            Arg::Eight(at) => {
                let reg = gpr(cursor, symbols)?;
                if !reg.wide || reg.number > 22 || reg.number % 2 != 0 {
                    return Err(
                        cursor.fail_literal(b"expected an even AArch64 x register from x0 to x22")
                    );
                }
                self.bits |= reg.number << at;
            }
            Arg::R(at) | Arg::N(at) | Arg::M(at) => {
                let reg = gpr(cursor, symbols)?;
                if reg.stack || self.wide.is_some_and(|wide| wide != reg.wide) {
                    return Err(register_error(cursor));
                }
                self.wide = Some(reg.wide);
                if reg.wide {
                    self.bits |= match arg {
                        Arg::R(_) => 1 << 31,
                        Arg::N(_) => 1 << 31 | 1 << 22,
                        _ => 1 << 30,
                    };
                }
                self.bits |= reg.number << at;
            }
            Arg::Shift => {}
            Arg::Word(word) => {
                if cursor.word()?.as_bytes() != word.as_bytes() {
                    return Err(cursor.fail(&ByteString::concat(
                        b"expected the AArch64 operand ",
                        word.as_bytes(),
                    )?));
                }
            }
            Arg::U(count, at) => {
                let value = immediate(cursor, symbols)?;
                self.bits |= fit(cursor, value, (1 << count) - 1)? << at;
            }
            Arg::I(count, at) => {
                let value = immediate(cursor, symbols)? as i64;
                self.bits |= multiple(cursor, value, 1, count)? << at;
            }
            Arg::Bit(at) => {
                let last = if self.wide == Some(true) { 63 } else { 31 };
                let value = immediate(cursor, symbols)?;
                self.bits |= fit(cursor, value, last)? << at;
            }
            Arg::Granules(at) => {
                let value = immediate(cursor, symbols)?;
                if value % 16 != 0 {
                    return Err(cursor.fail_literal(b"AArch64 immediate must be a multiple of 16"));
                }
                self.bits |= fit(cursor, value / 16, 63)? << at;
            }
            Arg::Through(at) | Arg::Up(at) => {
                let bracket = matches!(arg, Arg::Through(_));
                let open = !bracket || cursor.take(b'[');
                let reg = gpr(cursor, symbols)?;
                let closed = !bracket || cursor.take(b']');
                let moves = !reg.stack && (!bracket || reg.number != 31);
                if !open || !closed || !cursor.take(b'!') || !reg.wide || !moves {
                    return Err(
                        cursor.fail_literal(b"expected an AArch64 register that is updated")
                    );
                }
                self.bits |= reg.number << at;
            }
            _ => self.address(arg, cursor, symbols)?,
        }
        Ok(())
    }

    fn address(
        &mut self,
        arg: Arg,
        cursor: &mut ModuleCursor<'_>,
        symbols: &mut (impl SymbolLookup + ExpressionSymbols),
    ) -> Result<(), ModuleError> {
        if !cursor.take(b'[') {
            return Err(cursor.fail_literal(b"expected an AArch64 address"));
        }
        let base = pointer(cursor, symbols)?;
        self.bits |= base << 5;
        let Indexed {
            offset,
            before,
            after,
        } = indexed(cursor, symbols)?;
        let bytes = if self.wide == Some(true) { 2 } else { 1 };
        let allowed = match arg {
            Arg::Base => !before && !after && offset == 0,
            Arg::Before(size) => before && offset == -size * bytes,
            Arg::After(size) => after && offset == size * bytes,
            Arg::Signed => !after,
            Arg::TaggedStore => true,
            _ => !before && !after,
        };
        if !allowed {
            return Err(cursor.fail_literal(b"invalid offset in AArch64 address"));
        }
        self.bits |= match arg {
            Arg::Near => multiple(cursor, offset, 1, 9)? << 12,
            Arg::Signed => {
                let field = multiple(cursor, offset, 8, 10)?;
                (field >> 9) << 22 | (field & 511) << 12 | u32::from(before) << 11
            }
            Arg::Tagged => multiple(cursor, offset, 16, 9)? << 12,
            Arg::TaggedStore => {
                let mode = if after { 1 } else { 2 + u32::from(before) };
                multiple(cursor, offset, 16, 9)? << 12 | mode << 10
            }
            _ => 0,
        };
        if base == 31 && (before || after) {
            self.stack_change = -(offset as i32);
        }
        Ok(())
    }
}

fn register_error(cursor: &ModuleCursor<'_>) -> ModuleError {
    cursor.fail_literal(b"invalid AArch64 general-purpose register")
}

/// The number of an `x` register or `sp`.
fn pointer(cursor: &mut ModuleCursor<'_>, symbols: &dyn SymbolLookup) -> Result<u32, ModuleError> {
    let reg = gpr(cursor, symbols)?;
    if !reg.wide || (reg.number == 31 && !reg.stack) {
        return Err(cursor.fail_literal(b"expected an AArch64 x register or sp"));
    }
    Ok(reg.number)
}

/// The rest of an address after its base register.
fn indexed(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<Indexed, ModuleError> {
    let inside = cursor.take(b',');
    let mut offset = 0;
    if inside {
        offset = immediate(cursor, symbols)? as i64;
    }
    if !cursor.take(b']') {
        return Err(cursor.fail_literal(b"expected a closing AArch64 address bracket"));
    }
    let before = cursor.take(b'!');
    let after = !before && !inside && cursor.take(b',');
    if after {
        offset = immediate(cursor, symbols)? as i64;
    }
    Ok(Indexed {
        offset,
        before,
        after,
    })
}

/// The field of `count` bits for `value`, which counts `unit` bytes.
fn multiple(
    cursor: &ModuleCursor<'_>,
    value: i64,
    unit: i64,
    count: u32,
) -> Result<u32, ModuleError> {
    let limit = 1i64 << (count - 1);
    let steps = value / unit;
    if value % unit != 0 || !(-limit..limit).contains(&steps) {
        return Err(cursor.fail_literal(b"AArch64 immediate is out of range"));
    }
    Ok(steps as u32 & ((1 << count) - 1))
}

/// `cpyfp` and the others that copy or set memory in three steps. After the
/// letter of the step come options for the accesses.
fn memory_operation(name: &[u8]) -> Option<Row> {
    const COPY: &[Arg] = &[Arg::Through(0), Arg::Through(16), Arg::Up(5)];
    const SET: &[Arg] = &[Arg::Through(0), Arg::Up(5), Arg::X(16)];
    const COPIES: [&[u8]; 16] = [
        b"", b"wt", b"rt", b"t", b"wn", b"wtwn", b"rtwn", b"twn", b"rn", b"wtrn", b"rtrn", b"trn",
        b"n", b"wtn", b"rtn", b"tn",
    ];
    const SETS: [&[u8]; 4] = [b"", b"t", b"n", b"tn"];
    const KINDS: [(&[u8], u32, &[Arg]); 4] = [
        (b"cpyf", 0x1900_0400, COPY),
        (b"cpy", 0x1d00_0400, COPY),
        (b"setg", 0x1dc0_0400, SET),
        (b"set", 0x19c0_0400, SET),
    ];
    let (rest, bits, args) = (KINDS.iter())
        .find_map(|&(start, bits, args)| Some((name.strip_prefix(start)?, bits, args)))?;
    let (step, options) = rest.split_first()?;
    let step = b"pme".iter().position(|of| of == step)? as u32;
    let copies = args.len() == 3 && matches!(args[1], Arg::Through(_));
    let (options, step) = match copies {
        true => (
            COPIES.iter().position(|&of| of == options)? as u32,
            step << 22,
        ),
        false => (
            SETS.iter().position(|&of| of == options)? as u32,
            step << 14,
        ),
    };
    Some(Row {
        name: "",
        bits: bits | step | options << 12,
        args,
        needs: match bits {
            0x1dc0_0400 => Extension::MOPS.with(Extension::MEMTAG),
            _ => Extension::MOPS,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_sorted() {
        assert!(ROWS.is_sorted_by_key(|row| row.name));
        assert!(names::REGISTERS.is_sorted_by_key(|row| row.0));
        assert!(names::OPERATIONS.is_sorted_by_key(|row| (row.0, row.1)));
    }

    /// Names that vector instructions have too must be told apart.
    #[test]
    fn shared_names_need_a_vector() {
        for row in ROWS {
            let mut line = row.name.as_bytes().to_vec();
            line.extend(b" x0, x1");
            let mut cursor = ModuleCursor::from_source(&line, 0, 1, 1, None);
            assert!(cursor.word().is_ok());
            assert!(!uses_simd(row.name.as_bytes(), &cursor), "{}", row.name);
        }
    }

    #[test]
    fn fields_start_zero() {
        for row in ROWS {
            for arg in row.args {
                let mask = match *arg {
                    Arg::W(at) | Arg::X(at) | Arg::P(at) | Arg::Eight(at) => 31 << at,
                    Arg::R(at) | Arg::N(at) | Arg::M(at) => 31 << at,
                    Arg::U(count, at) | Arg::I(count, at) => ((1 << count) - 1) << at,
                    Arg::Bit(at) | Arg::Granules(at) => 63 << at,
                    Arg::Shift => 63 << 10,
                    Arg::Word(_) => 0,
                    Arg::Through(at) | Arg::Up(at) => 31 << at,
                    Arg::Near | Arg::Signed | Arg::Tagged | Arg::TaggedStore => 511 << 12 | 31 << 5,
                    Arg::Base | Arg::Before(_) | Arg::After(_) => 31 << 5,
                };
                assert_eq!(row.bits & mask, 0, "{}", row.name);
            }
        }
    }
}
