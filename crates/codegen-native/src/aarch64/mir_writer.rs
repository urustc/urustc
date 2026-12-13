//! Translation of dev/src/aarch64/mir_writer.cpp.
use super::aarch64_mir_h::{Fixup, Function};
use super::lowir_program_h::Program;
use crate::compat::{
    byte_string::{ByteString, StringError},
    decimal,
};
use std::ffi::CStr;

pub fn dump_function(
    function: &Function,
    program: &Program,
    name: &CStr,
    dump: &mut ByteString,
) -> Result<(), StringError> {
    dump.append(b"function ")?;
    dump.append(name.to_bytes())?;
    dump.push_back(b'\n')?;
    for (i, inst) in function.code.iter().enumerate() {
        let mut line = decimal::unsigned(i as u64)?;
        line.insert_prefix(b"  ")?;
        line.push_back(b' ')?;
        line.append(inst.op.name())?;
        line.append(b" rd=")?;
        line.append(decimal::unsigned(u64::from(inst.rd))?.as_bytes())?;
        line.append(b" rn=")?;
        line.append(decimal::unsigned(u64::from(inst.rn))?.as_bytes())?;
        line.append(b" rm=")?;
        line.append(decimal::unsigned(u64::from(inst.rm))?.as_bytes())?;
        line.append(b" bits=")?;
        line.append(decimal::unsigned(u64::from(inst.field))?.as_bytes())?;
        dump.append(line.as_bytes())?;
        if inst.fixup == Fixup::Block {
            let mut target = decimal::unsigned(u64::from(function.labels[inst.target as usize]))?;
            target.insert_prefix(b" target=")?;
            dump.append(target.as_bytes())?;
        } else if inst.fixup == Fixup::Resume {
            dump.append(b" @_Unwind_Resume")?;
        } else if inst.fixup != Fixup::None {
            let symbol = &program.symbols[inst.target as usize];
            dump.append(b" @")?;
            let name = if symbol.metadata.object != 0 {
                symbol.metadata.object
            } else {
                symbol.name
            };
            dump.append(program.spelling_cstr(name).to_bytes())?;
            if inst.addend != 0 {
                let mut addend = decimal::signed(i64::from(inst.addend))?;
                addend.insert_prefix(b"+")?;
                dump.append(addend.as_bytes())?;
            }
        }
        dump.push_back(b'\n')?;
    }
    Ok(())
}
