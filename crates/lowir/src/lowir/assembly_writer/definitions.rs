//! Translation of dev/src/lowir/assembly_writer.cpp.
use super::asm_model_h as model;
use super::asm_registers_h::register_name;
use super::lowir_assembly_h::*;
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::Program;
use super::lowir_types_h::spelling_TypeKind;
use crate::compat::byte_string::{ByteString, StringError};
use std::ffi::CStr;
fn number(out: &mut ByteString, value: u64) -> Result<(), StringError> {
    out.append(crate::compat::decimal::unsigned(value)?.as_bytes())?;
    out.push_back(b' ')
}
fn index(out: &mut ByteString, value: u32) -> Result<(), StringError> {
    if value == kNoId {
        out.append(b"-1 ")
    } else {
        number(out, value as u64)
    }
}
fn quoted(out: &mut ByteString, text: &[u8], size: u32) -> Result<(), StringError> {
    out.push_back(b'"')?;
    for i in 0..size {
        let c = text[i as usize];
        if c == b'\n' {
            out.append(b"\\n")?;
        } else if c == b'\t' {
            out.append(b"\\t")?;
        } else if c == b'\r' {
            out.append(b"\\r")?;
        } else {
            if c == b'\\' || c == b'"' {
                out.push_back(b'\\')?;
            }
            out.push_back(c)?;
        }
    }
    out.push_back(b'"')
}
fn reg(out: &mut ByteString, mut value: AssemblyRegister) -> Result<(), StringError> {
    let name = register_name(&value)?;
    if !name.is_empty() {
        out.append(name.as_bytes())?;
        return Ok(());
    }
    let bits = value.bits;
    let offset = value.offset;
    value.bits = if value.bank == model::RegisterBank::Vector {
        128
    } else if value.bank == model::RegisterBank::X87 {
        80
    } else if value.bank == model::RegisterBank::Tile {
        8192
    } else if value.bank == model::RegisterBank::Segment {
        16
    } else {
        64
    };
    value.offset = 0;
    out.append(register_name(&value)?.as_bytes())?;
    out.push_back(b':')?;
    let mut digits = [0; 20];
    out.append(crate::compat::host_metrics::decimal_long(
        bits as i64,
        &mut digits,
    ))?;
    if offset != 0 {
        out.push_back(b':')?;
        out.append(crate::compat::host_metrics::decimal_long(
            offset as i64,
            &mut digits,
        ))?;
    }
    Ok(())
}
fn alternative(
    out: &mut ByteString,
    module: &AssemblyModule,
    alt: &AssemblyAlternative,
) -> Result<(), StringError> {
    out.append(b"    alternative ")?;
    number(out, alt.locations as u64)?;
    number(out, alt.early_write as u64)?;
    index(out, alt.matching)?;
    out.append(b"{\n")?;
    for i in 0..alt.group_count as u32 {
        let group = &module.groups[alt.first_group.wrapping_add(i) as usize];
        out.append(b"      group (")?;
        for j in 0..group.register_count as u32 {
            if j != 0 {
                out.append(b", ")?;
            }
            reg(
                out,
                module.registers[group.first_register.wrapping_add(j) as usize],
            )?;
        }
        out.append(b")\n")?;
    }
    for i in 0..alt.immediate_count as u32 {
        let value = &module.immediates[alt.first_immediate.wrapping_add(i) as usize];
        out.append(b"      range ")?;
        number(out, value.kind.0 as u64)?;
        number(out, value.is_signed as u64)?;
        number(out, value.low.low)?;
        number(out, value.low.high)?;
        number(out, value.high.low)?;
        number(out, value.high.high)?;
        out.push_back(b'\n')?;
    }
    out.append(b"    }\n")
}
pub fn append_assembly_reference(
    out: &mut ByteString,
    program: &Program,
    id: u32,
) -> Result<(), StringError> {
    out.push_back(b'@')?;
    let name = program.assembly.get().unwrap().templates[id as usize].name;
    if name != 0 {
        out.append(program.spelling_cstr(name).to_bytes())?;
    } else {
        let mut digits = [0; 20];
        out.append(crate::compat::host_metrics::decimal_long(
            id as i64,
            &mut digits,
        ))?;
    }
    Ok(())
}
pub fn append_assembly_definitions(
    out: &mut ByteString,
    program: &Program,
) -> Result<(), StringError> {
    if program.assembly.is_null() {
        return Ok(());
    }
    let module = { program.assembly.get().unwrap() };
    for id in 0..module.templates.len() as u32 {
        let definition = &module.templates[id as usize];
        out.append(b"assembly ")?;
        append_assembly_reference(out, program, id)?;
        out.push_back(b' ')?;
        out.append(model::spelling_Dialect(definition.base_.dialect).to_bytes())?;
        out.push_back(b' ')?;
        out.append(model::spelling_Memory(definition.base_.memory).to_bytes())?;
        out.push_back(b' ')?;
        number(out, definition.base_.properties as u64)?;
        number(out, definition.base_.state_read as u64)?;
        number(out, definition.base_.state_write as u64)?;
        number(out, definition.base_.argument_count as u64)?;
        if definition.base_.environment != 0 {
            out.append(b"environment ")?;
            number(out, definition.base_.environment as u64)?;
        }
        out.append(b"{\n")?;
        for i in 0..definition.base_.operand_count {
            let operand = &module.operands[definition.base_.first_operand.wrapping_add(i) as usize];
            out.append(b"  operand ")?;
            out.append(spelling_TypeKind(operand.r#type.kind()).to_bytes())?;
            if operand.r#type.is_object() {
                let mut text = crate::compat::decimal::unsigned(operand.r#type.bytes())?;
                text.insert_prefix(b"<")?;
                text.push_back(b'x')?;
                text.append(
                    crate::compat::decimal::unsigned((1u32 << operand.r#type.align_log2()) as u64)?
                        .as_bytes(),
                )?;
                text.push_back(b'>')?;
                out.append(text.as_bytes())?;
            }
            out.push_back(b' ')?;
            index(out, operand.base_.input)?;
            index(out, operand.base_.output)?;
            number(out, operand.base_.flags as u64)?;
            number(out, operand.base_.input_storage as u64)?;
            number(out, operand.base_.condition as u64)?;
            out.append(b"{\n")?;
            for j in 0..operand.base_.alternative_count as u32 {
                alternative(
                    out,
                    module,
                    &module.alternatives[operand.base_.first_alternative.wrapping_add(j) as usize],
                )?;
            }
            out.append(b"  }\n")?;
        }
        for i in 0..definition.base_.clobber_count {
            out.append(b"  clobber ")?;
            reg(
                out,
                module.clobbers[definition.base_.first_clobber.wrapping_add(i) as usize],
            )?;
            out.push_back(b'\n')?;
        }
        for i in 0..definition.base_.piece_count {
            let piece = &module.pieces[definition.base_.first_piece.wrapping_add(i) as usize];
            if piece.kind == model::PieceKind::Text {
                out.append(b"  text ")?;
                quoted(
                    out,
                    &module.text.as_bytes()[piece.first as usize..],
                    piece.count,
                )?;
            } else if piece.kind == model::PieceKind::Unique {
                out.append(b"  unique")?;
            } else {
                out.append(b"  use ")?;
                number(out, piece.operand as u64)?;
                number(out, piece.format.0 as u64)?;
                number(out, piece.bits as u64)?;
                number(out, piece.offset as u64)?;
            }
            out.push_back(b'\n')?;
        }
        out.push_back(b'}')?;
        if definition.location.present() {
            out.append(b" !dbg(")?;
            out.append(program.spelling_cstr(definition.location.file).to_bytes())?;
            let mut text = crate::compat::decimal::unsigned(definition.location.line as u64)?;
            text.insert_prefix(b", ")?;
            text.append(b", ")?;
            text.append(
                crate::compat::decimal::unsigned(definition.location.column as u64)?.as_bytes(),
            )?;
            out.append(text.as_bytes())?;
            if definition.location.scope != 0 {
                let mut text = crate::compat::decimal::unsigned(definition.location.scope as u64)?;
                text.insert_prefix(b", ")?;
                out.append(text.as_bytes())?;
            }
            out.push_back(b')')?;
        }
        out.append(b"\n\n")?;
    }
    Ok(())
}
