use super::*;
pub(super) fn system_operation(
    operations: &[SystemOperation],
    cursor: &mut ModuleCursor<'_>,
    symbols: &dyn SymbolLookup,
) -> Result<AssemblyWord, ModuleError> {
    let name = module_macro_name(cursor.word()?);
    for operation in operations {
        if name.as_bytes() == operation.name {
            let mut operand = 31;
            if operation.register_operand {
                comma(cursor)?;
                let reg = gpr(cursor, symbols)?;
                if !reg.wide || reg.stack {
                    return Err(
                        cursor.fail_literal(b"AArch64 system operation requires an x register")
                    );
                }
                operand = reg.number;
            }
            return Ok(AssemblyWord::new(
                0xd5080000 | (u32::from(operation.fields) << 5) | operand,
                0,
                0,
                0,
            ));
        }
    }
    Err(cursor.fail(&ByteString::concat(
        b"unknown AArch64 system operation ",
        name.as_bytes(),
    )?))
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
struct NamedRegister {
    name: &'static [u8],
    fields: u16,
}
// op0, op1, CRn, CRm and op2 as one instruction field.
const NAMED_REGISTERS: &[NamedRegister] = &[
    NamedRegister {
        name: b"actlr_el1",
        fields: 0xc081,
    },
    NamedRegister {
        name: b"aidr_el1",
        fields: 0xc807,
    },
    NamedRegister {
        name: b"amair_el1",
        fields: 0xc518,
    },
    NamedRegister {
        name: b"clidr_el1",
        fields: 0xc801,
    },
    NamedRegister {
        name: b"cntfrq_el0",
        fields: 0xdf00,
    },
    NamedRegister {
        name: b"cnthctl_el2",
        fields: 0xe708,
    },
    NamedRegister {
        name: b"cntkctl_el1",
        fields: 0xc708,
    },
    NamedRegister {
        name: b"cntp_ctl_el0",
        fields: 0xdf11,
    },
    NamedRegister {
        name: b"cntp_cval_el0",
        fields: 0xdf12,
    },
    NamedRegister {
        name: b"cntp_tval_el0",
        fields: 0xdf10,
    },
    NamedRegister {
        name: b"cntpct_el0",
        fields: 0xdf01,
    },
    NamedRegister {
        name: b"cntv_ctl_el0",
        fields: 0xdf19,
    },
    NamedRegister {
        name: b"cntv_cval_el0",
        fields: 0xdf1a,
    },
    NamedRegister {
        name: b"cntv_tval_el0",
        fields: 0xdf18,
    },
    NamedRegister {
        name: b"cntvct_el0",
        fields: 0xdf02,
    },
    NamedRegister {
        name: b"cntvoff_el2",
        fields: 0xe703,
    },
    NamedRegister {
        name: b"contextidr_el1",
        fields: 0xc681,
    },
    NamedRegister {
        name: b"cpacr_el1",
        fields: 0xc082,
    },
    NamedRegister {
        name: b"cptr_el2",
        fields: 0xe08a,
    },
    NamedRegister {
        name: b"ctr_el0",
        fields: 0xd801,
    },
    NamedRegister {
        name: b"currentel",
        fields: 0xc212,
    },
    NamedRegister {
        name: b"dacr32_el2",
        fields: 0xe180,
    },
    NamedRegister {
        name: b"daif",
        fields: 0xda11,
    },
    NamedRegister {
        name: b"dbgauthstatus_el1",
        fields: 0x83f6,
    },
    NamedRegister {
        name: b"dbgvcr32_el2",
        fields: 0xa038,
    },
    NamedRegister {
        name: b"dczid_el0",
        fields: 0xd807,
    },
    NamedRegister {
        name: b"elr_el1",
        fields: 0xc201,
    },
    NamedRegister {
        name: b"elr_el2",
        fields: 0xe201,
    },
    NamedRegister {
        name: b"esr_el1",
        fields: 0xc290,
    },
    NamedRegister {
        name: b"esr_el2",
        fields: 0xe290,
    },
    NamedRegister {
        name: b"far_el1",
        fields: 0xc300,
    },
    NamedRegister {
        name: b"far_el2",
        fields: 0xe300,
    },
    NamedRegister {
        name: b"fpcr",
        fields: 0xda20,
    },
    NamedRegister {
        name: b"fpexc32_el2",
        fields: 0xe298,
    },
    NamedRegister {
        name: b"fpsr",
        fields: 0xda21,
    },
    NamedRegister {
        name: b"hcr_el2",
        fields: 0xe088,
    },
    NamedRegister {
        name: b"hpfar_el2",
        fields: 0xe304,
    },
    NamedRegister {
        name: b"hstr_el2",
        fields: 0xe08b,
    },
    NamedRegister {
        name: b"id_aa64dfr0_el1",
        fields: 0xc028,
    },
    NamedRegister {
        name: b"id_aa64mmfr0_el1",
        fields: 0xc038,
    },
    NamedRegister {
        name: b"id_aa64mmfr1_el1",
        fields: 0xc039,
    },
    NamedRegister {
        name: b"id_aa64pfr0_el1",
        fields: 0xc020,
    },
    NamedRegister {
        name: b"id_aa64pfr1_el1",
        fields: 0xc021,
    },
    NamedRegister {
        name: b"ifsr32_el2",
        fields: 0xe281,
    },
    NamedRegister {
        name: b"isr_el1",
        fields: 0xc608,
    },
    NamedRegister {
        name: b"mair_el1",
        fields: 0xc510,
    },
    NamedRegister {
        name: b"mdccint_el1",
        fields: 0x8010,
    },
    NamedRegister {
        name: b"mdcr_el2",
        fields: 0xe089,
    },
    NamedRegister {
        name: b"mdscr_el1",
        fields: 0x8012,
    },
    NamedRegister {
        name: b"midr_el1",
        fields: 0xc000,
    },
    NamedRegister {
        name: b"mpidr_el1",
        fields: 0xc005,
    },
    NamedRegister {
        name: b"nzcv",
        fields: 0xda10,
    },
    NamedRegister {
        name: b"osdlr_el1",
        fields: 0x809c,
    },
    NamedRegister {
        name: b"oslar_el1",
        fields: 0x8084,
    },
    NamedRegister {
        name: b"oslsr_el1",
        fields: 0x808c,
    },
    NamedRegister {
        name: b"par_el1",
        fields: 0xc3a0,
    },
    NamedRegister {
        name: b"pmccfiltr_el0",
        fields: 0xdf7f,
    },
    NamedRegister {
        name: b"pmccntr_el0",
        fields: 0xdce8,
    },
    NamedRegister {
        name: b"pmcntenclr_el0",
        fields: 0xdce2,
    },
    NamedRegister {
        name: b"pmcntenset_el0",
        fields: 0xdce1,
    },
    NamedRegister {
        name: b"pmcr_el0",
        fields: 0xdce0,
    },
    NamedRegister {
        name: b"pmevtyper0_el0",
        fields: 0xdf60,
    },
    NamedRegister {
        name: b"pmselr_el0",
        fields: 0xdce5,
    },
    NamedRegister {
        name: b"pmuserenr_el0",
        fields: 0xdcf0,
    },
    NamedRegister {
        name: b"revidr_el1",
        fields: 0xc006,
    },
    NamedRegister {
        name: b"sctlr_el1",
        fields: 0xc080,
    },
    NamedRegister {
        name: b"sctlr_el2",
        fields: 0xe080,
    },
    NamedRegister {
        name: b"sp_el0",
        fields: 0xc208,
    },
    NamedRegister {
        name: b"sp_el1",
        fields: 0xe208,
    },
    NamedRegister {
        name: b"spsel",
        fields: 0xc210,
    },
    NamedRegister {
        name: b"spsr_abt",
        fields: 0xe219,
    },
    NamedRegister {
        name: b"spsr_el1",
        fields: 0xc200,
    },
    NamedRegister {
        name: b"spsr_el2",
        fields: 0xe200,
    },
    NamedRegister {
        name: b"spsr_fiq",
        fields: 0xe21b,
    },
    NamedRegister {
        name: b"spsr_irq",
        fields: 0xe218,
    },
    NamedRegister {
        name: b"spsr_und",
        fields: 0xe21a,
    },
    NamedRegister {
        name: b"tcr_el1",
        fields: 0xc102,
    },
    NamedRegister {
        name: b"tpidr_el0",
        fields: 0xde82,
    },
    NamedRegister {
        name: b"tpidr_el1",
        fields: 0xc684,
    },
    NamedRegister {
        name: b"tpidr_el2",
        fields: 0xe682,
    },
    NamedRegister {
        name: b"tpidrro_el0",
        fields: 0xde83,
    },
    NamedRegister {
        name: b"ttbr0_el1",
        fields: 0xc100,
    },
    NamedRegister {
        name: b"ttbr1_el1",
        fields: 0xc101,
    },
    NamedRegister {
        name: b"vbar_el1",
        fields: 0xc600,
    },
    NamedRegister {
        name: b"vbar_el2",
        fields: 0xe600,
    },
    NamedRegister {
        name: b"vmpidr_el2",
        fields: 0xe005,
    },
    NamedRegister {
        name: b"vpidr_el2",
        fields: 0xe000,
    },
    NamedRegister {
        name: b"vtcr_el2",
        fields: 0xe10a,
    },
    NamedRegister {
        name: b"vttbr_el2",
        fields: 0xe108,
    },
];
struct IndexedRegister {
    prefix: &'static [u8],
    suffix: &'static [u8],
    base: u16,
    maximum: u32,
}
const INDEXED_REGISTERS: &[IndexedRegister] = &[
    IndexedRegister {
        prefix: b"dbgbvr",
        suffix: b"_el1",
        base: 0x8004,
        maximum: 15,
    },
    IndexedRegister {
        prefix: b"dbgbcr",
        suffix: b"_el1",
        base: 0x8005,
        maximum: 15,
    },
    IndexedRegister {
        prefix: b"dbgwvr",
        suffix: b"_el1",
        base: 0x8006,
        maximum: 15,
    },
    IndexedRegister {
        prefix: b"dbgwcr",
        suffix: b"_el1",
        base: 0x8007,
        maximum: 15,
    },
    IndexedRegister {
        prefix: b"pmevcntr",
        suffix: b"_el0",
        base: 0xdf40,
        maximum: 30,
    },
    IndexedRegister {
        prefix: b"pmevtyper",
        suffix: b"_el0",
        base: 0xdf60,
        maximum: 30,
    },
];

pub(super) fn system_register(cursor: &ModuleCursor<'_>, name: &[u8]) -> Result<u32, ModuleError> {
    for reg in NAMED_REGISTERS {
        if name == reg.name {
            return Ok(u32::from(reg.fields));
        }
    }
    for family in INDEXED_REGISTERS {
        let first = family.prefix.len();
        let last = name.len().saturating_sub(4);
        if first >= last || !name.starts_with(family.prefix) || &name[last..] != family.suffix {
            continue;
        }
        let mut fields =
            ModuleCursor::from_source(name, first as u32, cursor.line(), cursor.column(), None);
        let index = fit(cursor, fields.number()?, family.maximum)?;
        if fields.position() as usize != last {
            return Err(cursor.fail_literal(b"invalid AArch64 indexed system register number"));
        }
        return Ok(u32::from(family.base)
            + if family.maximum == 15 {
                index << 3
            } else {
                index
            });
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
                features.fp = true;
                features.neon = true;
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
