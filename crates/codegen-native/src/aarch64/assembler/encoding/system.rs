use super::{
    names::{NUMBERED, OPERATIONS, REGISTERS},
    *,
};
/// `dc zva, x0` and the like, if `mnemonic` takes the name of an operation.
pub(super) fn system_operation(
    mnemonic: &[u8],
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<Option<AssemblyWord>, ModuleError> {
    let start = OPERATIONS.partition_point(|row| row.0.as_bytes() < mnemonic);
    let end = OPERATIONS.partition_point(|row| row.0.as_bytes() <= mnemonic);
    let operations = &OPERATIONS[start..end];
    if operations.is_empty() {
        return Ok(None);
    }
    let name = module_macro_name(cursor.word()?);
    let named = |name: &[u8]| (operations.iter()).find(|row| row.1.as_bytes() == name);
    let base = (name.as_bytes().strip_suffix(b"nxs")).filter(|_| mnemonic == b"tlbi");
    let found = match base {
        Some(base) => named(base).map(|row| (row.2 | 1 << 7, row.3)),
        None => named(name.as_bytes()).map(|row| (row.2, row.3)),
    };
    let Some((fields, takes_register)) = found else {
        return Err(cursor.fail(&ByteString::concat(
            b"unknown AArch64 system operation ",
            name.as_bytes(),
        )?));
    };
    let mut operand = 31;
    if takes_register {
        comma(cursor)?;
        let reg = gpr(cursor, symbols)?;
        if !reg.wide || reg.stack {
            return Err(cursor.fail_literal(b"AArch64 system operation requires an x register"));
        }
        operand = reg.number;
    }
    let bits = 0xd5080000 | u32::from(fields) << 5 | operand;
    Ok(Some(AssemblyWord::new(bits, 0, 0, 0)))
}
pub(super) fn system_instruction(
    read: bool,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    let mut reg = Gpr {
        number: 31,
        wide: true,
        stack: false,
    };
    if read {
        reg = gpr(cursor, symbols)?;
        comma(cursor)?;
    }
    let op1 = immediate(cursor, symbols)?;
    let op1 = fit(cursor, op1, 7)?;
    comma(cursor)?;
    if !cursor.take(b'c') && !cursor.take(b'C') {
        return Err(cursor.fail_literal(b"expected CRn in AArch64 system instruction"));
    }
    let crn = cursor.number()?;
    let crn = fit(cursor, crn, 15)?;
    comma(cursor)?;
    if !cursor.take(b'c') && !cursor.take(b'C') {
        return Err(cursor.fail_literal(b"expected CRm in AArch64 system instruction"));
    }
    let crm = cursor.number()?;
    let crm = fit(cursor, crm, 15)?;
    comma(cursor)?;
    let op2 = immediate(cursor, symbols)?;
    let op2 = fit(cursor, op2, 7)?;
    if !read && cursor.take(b',') {
        reg = gpr(cursor, symbols)?;
    }
    if !reg.wide || reg.stack {
        return Err(cursor.fail_literal(b"invalid AArch64 system instruction register"));
    }
    let base = if read { 0xd5280000 } else { 0xd5080000 };
    Ok(AssemblyWord::new(
        base | (op1 << 16) | (crn << 12) | (crm << 8) | (op2 << 5) | reg.number,
        0,
        0,
        0,
    ))
}

pub(super) fn system_register(cursor: &ModuleCursor<'_>, name: &[u8]) -> Result<u32, ModuleError> {
    if let Ok(at) = REGISTERS.binary_search_by(|row| row.0.as_bytes().cmp(name)) {
        return Ok(u32::from(REGISTERS[at].1));
    }
    for &(prefix, suffix, base, step, first, last) in NUMBERED {
        let digits = (name.strip_prefix(prefix.as_bytes()))
            .and_then(|rest| rest.strip_suffix(suffix.as_bytes()))
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .filter(|digits| !digits.starts_with(['+', '0']) || *digits == "0");
        if let Some(number) = digits.and_then(|digits| digits.parse().ok())
            && (first..=last).contains(&number)
        {
            return Ok(u32::from(base + step * number));
        }
    }
    if name.len() > 2 && name[0] == b's' && matches!(name[1], b'0'..=b'3') && name[2] == b'_' {
        let encoded = ModuleCursor::from_source(name, 1, cursor.line(), cursor.column(), None);
        let mut fields = encoded;
        let op0 = fit(cursor, fields.number()?, 3)?;
        if !fields.take(b'_') {
            return Err(cursor.fail_literal(b"invalid AArch64 system register encoding"));
        }
        let op1 = fit(cursor, fields.number()?, 7)?;
        if !fields.take(b'_') || !fields.take(b'c') {
            return Err(cursor.fail_literal(b"expected CRn in AArch64 system register"));
        }
        let crn = fit(cursor, fields.number()?, 15)?;
        if !fields.take(b'_') || !fields.take(b'c') {
            return Err(cursor.fail_literal(b"expected CRm in AArch64 system register"));
        }
        let crm = fit(cursor, fields.number()?, 15)?;
        if !fields.take(b'_') {
            return Err(cursor.fail_literal(b"expected op2 in AArch64 system register"));
        }
        let op2 = fit(cursor, fields.number()?, 7)?;
        fields.finish()?;
        return Ok((op0 << 14) | (op1 << 11) | (crn << 7) | (crm << 3) | op2);
    }
    Err(cursor.fail(&ByteString::concat(
        b"unknown AArch64 system register ",
        name,
    )?))
}
pub(super) fn system_move(
    read: bool,
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl SymbolLookup + ExpressionSymbols),
) -> Result<AssemblyWord, ModuleError> {
    if read {
        let dest = gpr(cursor, symbols)?;
        if !dest.wide || dest.stack {
            return Err(cursor.fail_literal(b"AArch64 system register read requires an x register"));
        }
        comma(cursor)?;
        let reg = {
            let name = module_macro_name(cursor.word()?);
            system_register(cursor, name.as_bytes())?
        };
        return Ok(AssemblyWord::new(
            0xd5200000 | (reg << 5) | dest.number,
            0,
            0,
            0,
        ));
    }
    let name = module_macro_name(cursor.word()?);
    comma(cursor)?;
    if immediate_start(cursor) {
        let field = match name.as_bytes() {
            b"daifset" => (3 << 16) | (6 << 5),
            b"daifclr" => (3 << 16) | (7 << 5),
            b"spsel" => 5 << 5,
            b"pan" => 4 << 5,
            b"uao" => 3 << 5,
            b"dit" => (3 << 16) | (2 << 5),
            b"ssbs" => (3 << 16) | (1 << 5),
            b"tco" => (3 << 16) | (4 << 5),
            b"allint" => 1 << 16,
            b"pm" => 1 << 16 | 1 << 9,
            name => {
                return Err(cursor.fail(&ByteString::concat(
                    b"unknown AArch64 immediate PSTATE field ",
                    name,
                )?));
            }
        };
        let value = immediate(cursor, symbols)?;
        return Ok(AssemblyWord::new(
            0xd500401f | field | (fit(cursor, value, 15)? << 8),
            0,
            0,
            0,
        ));
    }
    let source = gpr(cursor, symbols)?;
    if !source.wide || source.stack {
        return Err(cursor.fail_literal(b"AArch64 system register write requires an x register"));
    }
    Ok(AssemblyWord::new(
        0xd5000000 | (system_register(cursor, name.as_bytes())? << 5) | source.number,
        0,
        0,
        0,
    ))
}
pub(super) fn barrier_option(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<u32, ModuleError> {
    if cursor.end() {
        return Ok(15);
    }
    if immediate_start(cursor) {
        let value = immediate(cursor, expressions)?;
        return fit(cursor, value, 15);
    }
    let name = cursor.word()?;
    const OPTIONS: &[&[u8]] = &[
        b"", b"oshld", b"oshst", b"osh", b"", b"nshld", b"nshst", b"nsh", b"", b"ishld", b"ishst",
        b"ish", b"", b"ld", b"st", b"sy",
    ];
    for (i, option) in OPTIONS.iter().enumerate() {
        if name.as_bytes() == *option {
            return Ok(i as u32);
        }
    }
    Err(cursor.fail(&ByteString::concat(
        b"unknown AArch64 barrier option ",
        name.as_bytes(),
    )?))
}

/// `dsb ishnxs` and the like, or their numbers from 16. They do not wait
/// for accesses with the XS attribute.
pub(super) fn barrier_without_xs(
    cursor: &mut ModuleCursor<'_>,
    expressions: &mut dyn ExpressionSymbols,
) -> Result<Option<AssemblyWord>, ModuleError> {
    const DOMAINS: [&[u8]; 4] = [b"oshnxs", b"nshnxs", b"ishnxs", b"synxs"];
    let start = *cursor;
    let domain = if cursor.end() {
        None
    } else if immediate_start(cursor) {
        let value = immediate(cursor, expressions)?;
        (matches!(value, 16 | 20 | 24 | 28)).then(|| (value as u32 - 16) / 4)
    } else {
        let name = cursor.word()?;
        (DOMAINS.iter().position(|&of| of == name.as_bytes())).map(|at| at as u32)
    };
    let Some(domain) = domain else {
        *cursor = start;
        return Ok(None);
    };
    let bits = 0xd503_323f | domain << 10;
    Ok(Some(AssemblyWord::new(bits, 0, 0, 0)))
}
pub(super) fn assembly_extension(
    features: &mut AssemblyFeatures,
    cursor: &mut ModuleCursor<'_>,
) -> Result<(), ModuleError> {
    let name = module_macro_name(cursor.word()?);
    let name = name.as_bytes();
    match name {
        b"lse" | b"nolse" => features.lse = name[0] != b'n',
        b"simd" | b"nosimd" => {
            features.neon = name[0] != b'n';
            features.fp |= features.neon;
        }
        b"fp" | b"nofp" => {
            features.fp = name[0] != b'n';
            features.neon &= features.fp;
        }
        b"sve" | b"nosve" => {
            features.sve = name[0] != b'n';
            if features.sve {
                features.fp = true;
                features.neon = true;
            }
        }
        b"sme" | b"nosme" => {
            features.sme = name[0] != b'n';
            if features.sme {
                features.fp = true;
                features.neon = true;
                features.sve = true;
            }
        }
        b"lsui" | b"nolsui" => features.lsui = name[0] != b'n',
        b"crc" | b"nocrc" => features.crc = name[0] != b'n',
        _ => {
            let (base, on) = match name.strip_prefix(b"no") {
                Some(base) => (base, false),
                None => (name, true),
            };
            let Some(extension) = Extension::named(base) else {
                return Err(cursor.fail(&ByteString::concat(
                    b"unsupported AArch64 assembler extension ",
                    name,
                )?));
            };
            if on {
                features.extensions = features.extensions.with(extension);
                features.fp |= extension.uses_vectors();
                features.neon |= extension.uses_vectors();
            } else {
                features.extensions = features.extensions.without(extension);
            }
        }
    }
    Ok(())
}
pub fn set_assembly_features(
    features: &mut AssemblyFeatures,
    directive: &[u8],
    cursor: &mut ModuleCursor<'_>,
) -> Result<(), ModuleError> {
    if directive == b".arch_extension" {
        return assembly_extension(features, cursor);
    }
    *features = AssemblyFeatures::default();
    let profile = module_macro_name(cursor.word()?);
    let profile = profile.as_bytes();
    if directive == b".cpu" {
        if profile != b"generic" {
            return Err(cursor.fail(&ByteString::concat(
                b"unsupported AArch64 assembler CPU ",
                profile,
            )?));
        }
    } else {
        let known = matches!(profile, b"armv8" | b"armv9")
            || (profile.len() == 7
                && profile.starts_with(b"armv")
                && profile[5] == b'.'
                && ((profile[4] == b'8' && matches!(profile[6], b'1'..=b'9'))
                    || (profile[4] == b'9' && matches!(profile[6], b'1'..=b'7'))));
        if !known || !cursor.take(b'-') || cursor.word()?.as_bytes() != b"a" {
            return Err(cursor.fail(&ByteString::concat(
                b"unsupported AArch64 assembler architecture ",
                profile,
            )?));
        }
        features.lse = profile[4] == b'9' || (profile[4] == b'8' && profile.len() > 5);
        features.crc = features.lse;
        // Version 9.n has what 8.n+5 has.
        let minor = profile.get(6).map_or(0, |digit| digit - b'0');
        let minor = if profile[4] == b'9' { minor + 5 } else { minor };
        features.extensions = Extension::of_version(minor);
    }
    while cursor.take(b'+') {
        assembly_extension(features, cursor)?;
    }
    Ok(())
}
