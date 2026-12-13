//! Translation of dev/src/wasm/object_metadata.cpp.

use super::{
    wasm_mir_h::{Error, Relocation, RelocationKind, WasmError},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectChunk, ObjectGroup, ObjectSymbol, relocation_addend},
};
use crate::compat::{decimal, vector};

fn symbols(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    if !object.symbols.is_empty() {
        return Err(WasmError::from_literal(b"duplicate Wasm symbol table")?.into());
    }
    let count = input.u32()?;
    for _ in 0..count {
        let mut symbol = ObjectSymbol {
            kind: input.byte()?,
            flags: input.u32()?,
            ..ObjectSymbol::default()
        };
        if (symbol.flags & 0x103) == 3 || (symbol.flags & 0x100) != 0 {
            return Err(WasmError::from_literal(
                b"unsupported common or thread-local Wasm symbol",
            )?
            .into());
        }
        if symbol.kind == 1 {
            symbol.name = input.string()?;
            if !symbol.undefined() {
                symbol.index = input.u32()?;
                symbol.offset = input.u32()?;
                symbol.size = input.u32()?;
            }
        } else if matches!(symbol.kind, 0 | 2 | 4 | 5) {
            symbol.index = input.u32()?;
            let index = symbol.index as usize;
            if !symbol.undefined() || (symbol.flags & 0x40) != 0 {
                symbol.name = input.string()?;
            } else if symbol.kind == 0 && index < object.functions.len() {
                symbol
                    .name
                    .assign(object.functions[index].name.as_bytes())?;
            } else if symbol.kind == 2 && index < object.global_imports.len() {
                symbol
                    .name
                    .assign(object.global_imports[index].name.as_bytes())?;
            } else if symbol.kind == 4 && index < object.tags.len() {
                symbol.name.assign(object.tags[index].name.as_bytes())?;
            } else if symbol.kind == 5 && index == 0 {
                symbol.name.assign(b"__indirect_function_table")?;
            } else {
                return Err(WasmError::from_literal(b"invalid imported Wasm symbol index")?.into());
            }
        } else if symbol.kind == 3 {
            symbol.index = input.u32()?;
        } else {
            return Err(WasmError::from_literal(b"unsupported Wasm symbol kind")?.into());
        }
        vector::push(&mut object.symbols, symbol)?;
    }
    Ok(())
}

fn find_chunk(object: &mut Object, section: u8, offset: u32) -> Option<&mut ObjectChunk> {
    if section == 10 {
        for function in &mut object.functions {
            if !function.imported
                && offset >= function.code.section_offset
                && u64::from(offset)
                    < u64::from(function.code.section_offset)
                        + function.code.bytes.data.len() as u64
            {
                return Some(&mut function.code);
            }
        }
    } else if section == 11 {
        for data in &mut object.data {
            if offset >= data.contents.section_offset
                && u64::from(offset)
                    < u64::from(data.contents.section_offset)
                        + data.contents.bytes.data.len() as u64
            {
                return Some(&mut data.contents);
            }
        }
    } else if section == 6 {
        for global in &mut object.global_definitions {
            if offset >= global.initializer.section_offset
                && u64::from(offset)
                    < u64::from(global.initializer.section_offset)
                        + global.initializer.bytes.data.len() as u64
            {
                return Some(&mut global.initializer);
            }
        }
    }
    None
}

pub fn read_linking(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    if input.u32()? != 2 {
        return Err(WasmError::from_literal(b"unsupported Wasm linking metadata version")?.into());
    }
    while !input.empty() {
        let kind = input.byte()?;
        let size = input.u32()?;
        let mut subsection = input.take(size as usize)?;
        if kind == 8 {
            symbols(&mut subsection, object)?;
        } else if kind == 5 {
            let count = subsection.u32()?;
            if count as usize != object.data.len() {
                return Err(
                    WasmError::from_literal(b"Wasm segment metadata count mismatch")?.into(),
                );
            }
            for data in &mut object.data {
                data.name.move_assign(subsection.string()?);
                data.alignment = subsection.u32()?;
                data.flags = subsection.u32()?;
                if data.alignment > 30 || (data.flags & !5) != 0 {
                    return Err(WasmError::from_literal(
                        b"unsupported Wasm data-segment flags or alignment",
                    )?
                    .into());
                }
            }
        } else if kind == 6 {
            let count = subsection.u32()?;
            for _ in 0..count {
                let priority = subsection.u32()?;
                vector::push(&mut object.initializers, (priority, subsection.u32()?))?;
            }
        } else if kind == 7 {
            let count = subsection.u32()?;
            for _ in 0..count {
                let mut group = ObjectGroup {
                    name: subsection.string()?,
                    members: Vec::new(),
                };
                if subsection.u32()? != 0 {
                    return Err(WasmError::from_literal(b"unsupported Wasm COMDAT flags")?.into());
                }
                let members = subsection.u32()?;
                for _ in 0..members {
                    let ty = subsection.byte()?;
                    vector::push(&mut group.members, (ty, subsection.u32()?))?;
                }
                vector::push(&mut object.groups, group)?;
            }
        } else if kind == 9 {
            if subsection.string()?.as_bytes() != b"wasm32" {
                return Err(
                    WasmError::from_literal(b"Wasm object target architecture mismatch")?.into(),
                );
            }
        } else {
            return Err(WasmError::from_literal(b"unsupported Wasm linking subsection")?.into());
        }
        subsection.done()?;
    }
    Ok(())
}

pub fn read_relocations(
    input: &mut Cursor<'_>,
    object: &mut Object,
    section: u8,
) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let kind = RelocationKind(input.byte()?);
        let offset = input.u32()?;
        let index = input.u32()?;
        let addend = if relocation_addend(kind) {
            input.signed_leb(32)?
        } else {
            0
        };
        let value = kind.0;
        if value > 7 && !matches!(value, 10 | 11 | 12 | 13 | 20 | 26) {
            let text = decimal::unsigned(u64::from(value))?;
            let mut message = text;
            message.insert_prefix(b"unsupported Wasm relocation kind: ")?;
            return Err(WasmError::new(&message)?.into());
        }
        let Some(chunk) = find_chunk(object, section, offset) else {
            return Err(WasmError::from_literal(
                b"Wasm relocation does not lie within a retained section body",
            )?
            .into());
        };
        let relative = offset - chunk.section_offset;
        let width = if matches!(
            kind,
            RelocationKind::TableIndexI32
                | RelocationKind::MemoryAddressI32
                | RelocationKind::GlobalIndexI32
                | RelocationKind::FunctionIndexI32
        ) {
            4
        } else {
            5
        };
        let bytes = chunk.bytes.data.len();
        if relative as usize > bytes || width > bytes - relative as usize {
            return Err(
                WasmError::from_literal(b"Wasm relocation crosses a body boundary")?.into(),
            );
        }
        vector::push(
            &mut chunk.relocations,
            Relocation {
                kind,
                offset: relative,
                index,
                addend,
            },
        )?;
    }
    Ok(())
}
