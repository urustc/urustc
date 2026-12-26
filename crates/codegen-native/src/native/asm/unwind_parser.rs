use super::{
    asm_model_h::{Register, RegisterBank},
    asm_registers_h::{parse_aarch64_register, parse_register},
    assembly_module_expression_h::module_expression_cursor,
    assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine},
    assembly_parser_h::SymbolLookup,
    host_unwind_cpp::unwind_pointer_bytes,
    native_asm_unwind_rules_h::{AssemblyCfiEvent, AssemblyCfiOp, CfiDebugFrame, CfiEhFrame},
    target_model_h::Architecture,
};
use crate::compat::{byte_string::ByteString, vector};

fn i386_register(name: &[u8], cursor: &mut ModuleCursor<'_>) -> Result<u32, ModuleError> {
    if name == b"eip" {
        return Ok(8);
    }
    if name == b"eflags" {
        return Ok(9);
    }
    let mut reg = Register::default();
    if !parse_register(name, name.len(), &mut reg) {
        return Err(cursor.fail_literal(b"unknown i386 CFI register"));
    }
    let number = u32::from(reg.number);
    match reg.bank {
        RegisterBank::Gpr if reg.bits == 32 && number < 8 => return Ok(number),
        RegisterBank::Segment => return Ok(40 + number),
        RegisterBank::X87 => return Ok(11 + number),
        RegisterBank::Vector if number < 8 => return Ok(21 + number),
        RegisterBank::Mmx => return Ok(29 + number),
        _ => {}
    }
    Err(cursor.fail_literal(b"CFI register name is not implemented for i386"))
}

/// The DWARF numbers of AArch64: `x0` to `x30`, `sp` 31 and `v0` 64.
fn aarch64_register(name: &[u8], cursor: &mut ModuleCursor<'_>) -> Result<u32, ModuleError> {
    let mut reg = Register::default();
    if !parse_aarch64_register(name, name.len(), &mut reg) {
        return Err(cursor.fail_literal(b"unknown AArch64 CFI register"));
    }
    let number = u32::from(reg.number);
    Ok(match reg.bank {
        RegisterBank::Vector => 64 + number,
        _ => number,
    })
}

fn reg(cursor: &mut ModuleCursor<'_>, architecture: Architecture) -> Result<u32, ModuleError> {
    let i386 = architecture == Architecture::I386;
    if cursor.numeric() {
        let value = cursor.number()?;
        if value > 255 {
            return Err(cursor.fail_literal(b"CFI register number exceeds supported range"));
        }
        return Ok(value as u32);
    }
    cursor.take(b'%');
    let mut name = cursor.word()?;
    name.as_mut_bytes().make_ascii_lowercase();
    let name = name.as_bytes();
    if architecture == Architecture::AArch64 {
        return aarch64_register(name, cursor);
    }
    if name == b"rip" && !i386 {
        return Ok(16);
    }
    if name == b"st" && cursor.take(b'(') {
        let index = cursor.number()?;
        if index >= 8 || !cursor.take(b')') {
            return Err(cursor.fail_literal(b"invalid x87 CFI register"));
        }
        return Ok(if i386 { 11 } else { 33 } + index as u32);
    }
    if i386 {
        return i386_register(name, cursor);
    }
    let special: [&[u8]; 7] = [
        b"eflags", b"rflags", b"mxcsr", b"fcw", b"fsw", b"fs.base", b"gs.base",
    ];
    let numbers = [49, 49, 64, 65, 66, 58, 59];
    for i in 0..7 {
        if name == special[i] {
            return Ok(numbers[i]);
        }
    }
    let mut reg = Register::default();
    if !parse_register(name, name.len(), &mut reg) {
        return Err(cursor.fail_literal(b"unknown CFI register"));
    }
    let number = u32::from(reg.number);
    if reg.bank == RegisterBank::Gpr && reg.bits == 64 && reg.offset == 0 && number < 16 {
        return Ok([0, 2, 1, 3, 7, 6, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15][number as usize]);
    }
    if reg.bank == RegisterBank::Vector && number < 32 {
        return Ok(if number < 16 {
            17 + number
        } else {
            67 + number - 16
        });
    }
    if reg.bank == RegisterBank::Mask && number < 8 {
        return Ok(118 + number);
    }
    if reg.bank == RegisterBank::X87 && number < 8 {
        return Ok(33 + number);
    }
    if reg.bank == RegisterBank::Mmx && number < 8 {
        return Ok(41 + number);
    }
    if reg.bank == RegisterBank::Segment && number < 6 {
        return Ok(50 + number);
    }
    Err(cursor.fail_literal(b"CFI register name is not implemented"))
}

fn comma(cursor: &mut ModuleCursor<'_>) -> Result<(), ModuleError> {
    if !cursor.take(b',') {
        return Err(cursor.fail_literal(b"expected comma in CFI directive"));
    }
    Ok(())
}

fn pointer(
    cursor: &mut ModuleCursor<'_>,
    event: &mut AssemblyCfiEvent,
    symbols: Option<&mut dyn SymbolLookup>,
) -> Result<(), ModuleError> {
    let encoding = cursor.number()?;
    if encoding > 255 {
        return Err(cursor.fail_literal(b"CFI pointer encoding exceeds one byte"));
    }
    event.encoding = encoding as u8;
    if event.encoding == 0xff {
        return Ok(());
    }
    if unwind_pointer_bytes(event.encoding, 8) == 0
        || ((event.encoding & 0x70) != 0 && (event.encoding & 0x70) != 0x10)
    {
        return Err(cursor.fail_literal(b"CFI pointer encoding is not implemented"));
    }
    comma(cursor)?;
    cursor.space();
    if let Some(use_) = cursor.symbol_use().copied() {
        event.reference = use_.reference;
        cursor.advance(use_.count);
    } else {
        let Some(symbols) = symbols else {
            return Err(cursor.fail_literal(b"unknown CFI symbol"));
        };
        if !symbols.lookup(&cursor.word()?, &mut event.reference)? {
            return Err(cursor.fail_literal(b"unknown CFI symbol"));
        }
    }
    if cursor.take(b'+') {
        event.reference.addend = event.reference.addend.wrapping_add(cursor.number()? as i64);
    } else if cursor.take(b'-') {
        event.reference.addend = event.reference.addend.wrapping_sub(cursor.number()? as i64);
    }
    Ok(())
}

pub(super) fn parse_assembly_cfi(
    line: &ModuleLine,
    anchor: u32,
    symbols: Option<&mut dyn SymbolLookup>,
    architecture: Architecture,
) -> Result<AssemblyCfiEvent, ModuleError> {
    use AssemblyCfiOp::*;
    let mut cursor = ModuleCursor::new(line);
    let name = cursor.word()?;
    let mut event = AssemblyCfiEvent {
        anchor,
        line: line.line,
        ..AssemblyCfiEvent::default()
    };
    let name = name.as_bytes();
    match name {
        b".cfi_startproc" => {
            event.op = Start;
            if !cursor.end() {
                if cursor.word()?.as_bytes() != b"simple" {
                    return Err(cursor.fail_literal(b"unknown CFI procedure mode"));
                }
                event.simple = true;
            }
        }
        b".cfi_personality" | b".cfi_lsda" => {
            event.op = if name == b".cfi_personality" {
                Personality
            } else {
                Lsda
            };
            pointer(&mut cursor, &mut event, symbols)?;
        }
        b".cfi_sections" => {
            event.op = Sections;
            event.sections = 0;
            loop {
                let section = cursor.word()?;
                match section.as_bytes() {
                    b".eh_frame" => event.sections |= CfiEhFrame,
                    b".debug_frame" => event.sections |= CfiDebugFrame,
                    _ => {
                        return Err(cursor.fail(&ByteString::concat(
                            b"CFI section is not implemented: ",
                            section.as_bytes(),
                        )?));
                    }
                }
                if !cursor.take(b',') {
                    break;
                }
            }
        }
        b".cfi_escape" => {
            event.op = Escape;
            loop {
                let value = cursor.number()?;
                if value > 255 {
                    return Err(cursor.fail_literal(b"CFI escape byte exceeds 255"));
                }
                vector::push(&mut event.bytes, value as u8)?;
                if !cursor.take(b',') {
                    break;
                }
            }
        }
        // The return address is signed, or no longer.
        b".cfi_negate_ra_state" if architecture == Architecture::AArch64 => {
            event.op = Escape;
            vector::push(&mut event.bytes, 0x2d)?;
        }
        b".cfi_endproc" => event.op = End,
        b".cfi_signal_frame" => event.op = Signal,
        b".cfi_remember_state" => event.op = Remember,
        b".cfi_restore_state" => event.op = RestoreState,
        b".cfi_def_cfa" => {
            event.op = DefCfa;
            event.reg = reg(&mut cursor, architecture)?;
            comma(&mut cursor)?;
            event.value = module_expression_cursor(&mut cursor, None)? as i64;
        }
        b".cfi_def_cfa_register" => {
            event.op = DefRegister;
            event.reg = reg(&mut cursor, architecture)?;
        }
        b".cfi_def_cfa_offset" | b".cfi_adjust_cfa_offset" => {
            event.op = if name == b".cfi_def_cfa_offset" {
                DefOffset
            } else {
                Adjust
            };
            event.value = module_expression_cursor(&mut cursor, None)? as i64;
        }
        b".cfi_offset" | b".cfi_rel_offset" | b".cfi_val_offset" => {
            event.op = match name {
                b".cfi_offset" => Offset,
                b".cfi_rel_offset" => RelOffset,
                _ => ValOffset,
            };
            event.reg = reg(&mut cursor, architecture)?;
            comma(&mut cursor)?;
            event.value = module_expression_cursor(&mut cursor, None)? as i64;
        }
        b".cfi_register" => {
            event.op = Register;
            event.reg = reg(&mut cursor, architecture)?;
            comma(&mut cursor)?;
            event.second = reg(&mut cursor, architecture)?;
        }
        b".cfi_restore" | b".cfi_undefined" | b".cfi_same_value" | b".cfi_return_column" => {
            event.op = match name {
                b".cfi_restore" => Restore,
                b".cfi_undefined" => Undefined,
                b".cfi_same_value" => Same,
                _ => ReturnColumn,
            };
            event.reg = reg(&mut cursor, architecture)?;
        }
        _ => {
            return Err(cursor.fail(&ByteString::concat(
                b"CFI directive is not implemented: ",
                name,
            )?));
        }
    }
    cursor.finish()?;
    Ok(event)
}
