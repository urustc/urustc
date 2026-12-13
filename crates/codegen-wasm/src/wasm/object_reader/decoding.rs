//! Translation of dev/src/wasm/object_reader.cpp.

use super::{
    lowir_instruction_h::kNoId,
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, ErrorKind, WasmError},
    wasm_module_h::Signature,
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{
        Object, ObjectData, ObjectExport, ObjectFunction, ObjectGlobal, ObjectTag, validate_object,
    },
    wasm_object_reader_h::{
        read_global_definitions, read_link_file, read_object_customs, read_object_elements,
        read_object_type, validate_object_code,
    },
};
use crate::compat::{byte_string::ByteString, vector};

fn types(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        if input.byte()? != 0x60 {
            return Err(
                WasmError::from_literal(b"Wasm object type is not a function signature")?.into(),
            );
        }
        let mut signature = Signature::default();
        let parameters = input.u32()?;
        for _ in 0..parameters {
            let parameter = read_object_type(input)?;
            vector::push(&mut signature.parameters, parameter)?;
        }
        let results = input.u32()?;
        for _ in 0..results {
            let result = read_object_type(input)?;
            vector::push(&mut signature.results, result)?;
        }
        vector::push(&mut object.types, signature)?;
    }
    Ok(())
}

fn limits(input: &mut Cursor<'_>, maximum: u32) -> Result<(), Error> {
    let flags = input.u32()?;
    let minimum = input.u32()?;
    if flags > 1 || minimum > maximum {
        return Err(WasmError::from_literal(b"unsupported Wasm memory/table limits")?.into());
    }
    if flags == 1 {
        let limit = input.u32()?;
        if limit < minimum || limit > maximum {
            return Err(
                WasmError::from_literal(b"invalid Wasm maximum memory/table limit")?.into(),
            );
        }
    }
    Ok(())
}

fn imports(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let module = input.string()?;
        let name = input.string()?;
        let kind = input.byte()?;
        if kind == 0 {
            let mut function = ObjectFunction {
                r#type: input.u32()?,
                ..ObjectFunction::default()
            };
            function.module.assign(module.as_bytes())?;
            function.name.assign(name.as_bytes())?;
            function.imported = true;
            vector::push(&mut object.functions, function)?;
        } else if kind == 1 {
            if module.as_bytes() != b"env"
                || name.as_bytes() != b"__indirect_function_table"
                || input.byte()? != 0x70
            {
                return Err(WasmError::from_literal(b"unsupported Wasm table import")?.into());
            }
            limits(input, u32::MAX)?;
            object.table_count = object.table_count.wrapping_add(1);
            if object.table_count != 1 {
                return Err(WasmError::from_literal(
                    b"multiple Wasm tables are outside the target profile",
                )?
                .into());
            }
        } else if kind == 2 {
            if module.as_bytes() != b"env" || name.as_bytes() != b"__linear_memory" {
                return Err(WasmError::from_literal(b"unsupported Wasm memory import")?.into());
            }
            limits(input, 65536)?;
            object.memory_count = object.memory_count.wrapping_add(1);
            if object.memory_count != 1 {
                return Err(WasmError::from_literal(
                    b"multiple Wasm memories are outside the target profile",
                )?
                .into());
            }
        } else if kind == 3 {
            let ty = read_object_type(input)?;
            let mutable_value = input.byte()?;
            if mutable_value > 1 {
                return Err(
                    WasmError::from_literal(b"invalid Wasm imported-global mutability")?.into(),
                );
            }
            let global = ObjectGlobal {
                module: ByteString::from_bytes(module.as_bytes())?,
                name: ByteString::from_bytes(name.as_bytes())?,
                r#type: ty,
                mutable_value: mutable_value != 0,
            };
            vector::push(&mut object.global_imports, global)?;
        } else if kind == 4 {
            if input.byte()? != 0 {
                return Err(
                    WasmError::from_literal(b"unsupported Wasm exception tag attribute")?.into(),
                );
            }
            let mut tag = ObjectTag {
                r#type: input.u32()?,
                ..ObjectTag::default()
            };
            tag.module.assign(module.as_bytes())?;
            tag.name.assign(name.as_bytes())?;
            tag.imported = true;
            vector::push(&mut object.tags, tag)?;
        } else {
            return Err(WasmError::from_literal(b"unsupported Wasm import kind")?.into());
        }
    }
    Ok(())
}

fn functions(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let function = ObjectFunction {
            r#type: input.u32()?,
            ..ObjectFunction::default()
        };
        vector::push(&mut object.functions, function)?;
    }
    Ok(())
}

fn tags(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        if input.byte()? != 0 {
            return Err(
                WasmError::from_literal(b"unsupported Wasm exception tag attribute")?.into(),
            );
        }
        let tag = ObjectTag {
            r#type: input.u32()?,
            ..ObjectTag::default()
        };
        vector::push(&mut object.tags, tag)?;
    }
    Ok(())
}

fn exports(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let name = input.string()?;
        let kind = input.byte()?;
        if kind != 0 && kind != 3 && kind != 4 {
            return Err(WasmError::from_literal(b"unsupported Wasm object export kind")?.into());
        }
        let entry = ObjectExport {
            name: ByteString::from_bytes(name.as_bytes())?,
            index: input.u32()?,
            kind,
        };
        vector::push(&mut object.exports, entry)?;
    }
    Ok(())
}

fn code(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    let mut definitions = 0u32;
    for function in &mut object.functions {
        if !function.imported {
            definitions = definitions.wrapping_add(1);
            let size = input.u32()?;
            function.code.section_offset = input.position();
            function.code.bytes = input.take(size as usize)?.bytes()?;
        }
    }
    if count != definitions {
        return Err(WasmError::from_literal(b"Wasm object function/code count mismatch")?.into());
    }
    Ok(())
}

fn data(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let mut segment = ObjectData::default();
        let flags = input.u32()?;
        if flags != 0 {
            return Err(WasmError::from_literal(b"unsupported Wasm data segment mode")?.into());
        }
        if flags == 0 {
            if input.byte()? != 0x41 {
                return Err(WasmError::from_literal(
                    b"Wasm object data offset is not an i32 constant",
                )?
                .into());
            }
            input.signed_leb(32)?;
            if input.byte()? != 0x0b {
                return Err(
                    WasmError::from_literal(b"unterminated Wasm data-offset expression")?.into(),
                );
            }
        }
        let size = input.u32()?;
        segment.contents.section_offset = input.position();
        segment.contents.bytes = input.take(size as usize)?.bytes()?;
        vector::push(&mut object.data, segment)?;
    }
    Ok(())
}

pub fn read_object(path: &ByteString, object: &mut Object) -> Result<(), Error> {
    object.path.assign(path.as_bytes())?;
    read_object_bytes(&read_link_file(path)?, object)
}

fn parse_object_bytes(bytes: &Bytes, object: &mut Object) -> Result<(), Error> {
    let path = &object.path;
    let mut input = Cursor::from_bytes(bytes);
    let valid_magic = {
        // The pinned compiler constructs the right-hand vector before
        // asking the cursor for eight bytes, even for a short input.
        let mut expected = Vec::new();
        vector::assign_copy(&mut expected, b"\0asm\x01\0\0\0")?;
        input.take(8)?.bytes()?.data == expected
    };
    if !valid_magic {
        return Err(WasmError::new(&ByteString::concat(
            b"input is not a wasm32 object: ",
            path.as_bytes(),
        )?)?
        .into());
    }
    let mut sections = Vec::new();
    let mut seen = 0u32;
    let mut last = 0;
    let mut data_count = kNoId;
    let rank = [0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 12, 13, 11, 6];
    let mut customs = Vec::new();
    while !input.empty() {
        let kind = input.byte()?;
        let size = input.u32()?;
        let mut section = input.take(size as usize)?;
        if kind > 13 || (kind != 0 && (seen & (1 << kind)) != 0) {
            return Err(
                WasmError::from_literal(b"invalid or duplicate Wasm object section")?.into(),
            );
        }
        if kind != 0 {
            if rank[kind as usize] <= last {
                return Err(
                    WasmError::from_literal(b"Wasm object sections are out of order")?.into(),
                );
            }
            last = rank[kind as usize];
        }
        seen |= 1 << kind;
        match kind {
            0 => {
                let name = section.string()?;
                if matches!(name.as_bytes(), b"dylink" | b"dylink.0") {
                    return Err(WasmError::from_literal(
                        b"dynamic Wasm linking metadata is outside the target profile",
                    )?
                    .into());
                }
                if matches!(name.as_bytes(), b"linking" | b"target_features")
                    || name.as_bytes().starts_with(b"reloc.")
                {
                    // Materialize the body argument before the pair copies
                    // the name. The pair destroys its body before its name.
                    let contents = section.bytes()?;
                    let custom = (contents, ByteString::from_bytes(name.as_bytes())?);
                    vector::push(&mut customs, custom)?;
                } else {
                    section.bytes()?;
                }
            }
            1 => types(&mut section, object)?,
            2 => imports(&mut section, object)?,
            3 => functions(&mut section, object)?,
            13 => tags(&mut section, object)?,
            6 => read_global_definitions(&mut section, object)?,
            7 => exports(&mut section, object)?,
            9 => read_object_elements(&mut section, object)?,
            10 => code(&mut section, object)?,
            11 => data(&mut section, object)?,
            12 => data_count = section.u32()?,
            _ => {
                return Err(WasmError::from_literal(
                    b"unsupported section in Wasm relocatable object",
                )?
                .into());
            }
        }
        section.done()?;
        vector::push(&mut sections, kind)?;
    }
    if (seen & (1 << 12)) != 0 && data_count as usize != object.data.len() {
        return Err(WasmError::from_literal(
            b"Wasm object data-count section does not match data segments",
        )?
        .into());
    }
    read_object_customs(&customs, &sections, object)?;
    validate_object(object)?;
    if !object.archive_member {
        validate_object_code(object)?;
    }
    Ok(())
}

pub fn read_object_bytes(bytes: &Bytes, object: &mut Object) -> Result<(), Error> {
    match parse_object_bytes(bytes, object).map_err(Error::into_kind) {
        Err(ErrorKind::Wasm(failure)) => {
            let mut message = ByteString::concat(object.path.as_bytes(), b": ")?;
            message.append(failure.0.what().to_bytes())?;
            Err(WasmError::new(&message)?.into())
        }
        Err(other) => Err(Error::throw(other)),
        Ok(()) => Ok(()),
    }
}
