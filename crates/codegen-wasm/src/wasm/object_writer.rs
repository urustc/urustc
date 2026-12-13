//! Translation of dev/src/wasm/object_writer.cpp.

use super::{
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, Op, Relocation, RelocationKind},
    wasm_object_h::{Object, ObjectChunk},
};
use crate::compat::{byte_string::ByteString, vector};

pub fn relocation_addend(kind: RelocationKind) -> bool {
    kind == RelocationKind::MemoryAddress
        || kind == RelocationKind::MemoryAddressSigned
        || kind == RelocationKind::MemoryAddressI32
        || kind == RelocationKind::MemoryAddressRelative
        || kind == RelocationKind::MemoryAddress64
        || kind == RelocationKind::MemoryAddressSigned64
        || kind == RelocationKind::MemoryAddressI64
}

fn custom(output: &mut Bytes, name: &[u8], contents: &Bytes) -> Result<(), Error> {
    let mut section = Bytes::default();
    section.string(name)?;
    section.append(contents)?;
    output.section(0, &section)
}

fn relocation_section(
    output: &mut Bytes,
    name: &[u8],
    section_index: u32,
    relocations: &[Relocation],
) -> Result<(), Error> {
    if relocations.is_empty() {
        return Ok(());
    }
    let mut contents = Bytes::default();
    contents.unsigned_leb(section_index.into())?;
    contents.unsigned_leb(relocations.len() as u64)?;
    for relocation in relocations {
        contents.byte(relocation.kind.0)?;
        contents.unsigned_leb(relocation.offset.into())?;
        contents.unsigned_leb(relocation.index.into())?;
        if relocation_addend(relocation.kind) {
            contents.signed_leb(relocation.addend)?;
        }
    }
    custom(output, name, &contents)
}

fn append_chunk(
    chunk: &ObjectChunk,
    section: &mut Bytes,
    relocations: &mut Vec<Relocation>,
) -> Result<(), Error> {
    for &relocation in &chunk.relocations {
        let mut relocation = relocation;
        relocation.offset = relocation.offset.wrapping_add(section.data.len() as u32);
        vector::push(relocations, relocation)?;
    }
    section.append(&chunk.bytes)
}

fn tag_section(object: &Object, imported: u32, output: &mut Bytes) -> Result<bool, Error> {
    if object.tags.len() == imported as usize {
        return Ok(false);
    }
    let mut tags = Bytes::default();
    tags.unsigned_leb((object.tags.len() - imported as usize) as u64)?;
    for tag in &object.tags {
        if !tag.imported {
            tags.byte(0)?;
            tags.unsigned_leb(tag.r#type.into())?;
        }
    }
    output.section(13, &tags)?;
    Ok(true)
}

fn linking_section(object: &Object, output: &mut Bytes) -> Result<(), Error> {
    let mut linking = Bytes::default();
    linking.unsigned_leb(2)?;
    let mut segments = Bytes::default();
    segments.unsigned_leb(object.data.len() as u64)?;
    for data in &object.data {
        segments.string(data.name.as_bytes())?;
        segments.unsigned_leb(data.alignment.into())?;
        segments.unsigned_leb(data.flags.into())?;
    }
    linking.section(5, &segments)?;
    let mut symbols = Bytes::default();
    symbols.unsigned_leb(object.symbols.len() as u64)?;
    for symbol in &object.symbols {
        symbols.byte(symbol.kind)?;
        symbols.unsigned_leb(symbol.flags.into())?;
        if symbol.kind == 1 {
            symbols.string(symbol.name.as_bytes())?;
            if !symbol.undefined() {
                symbols.unsigned_leb(symbol.index.into())?;
                symbols.unsigned_leb(symbol.offset.into())?;
                symbols.unsigned_leb(symbol.size.into())?;
            }
        } else {
            symbols.unsigned_leb(symbol.index.into())?;
            if !symbol.undefined() || (symbol.flags & 0x40) != 0 {
                symbols.string(symbol.name.as_bytes())?;
            }
        }
    }
    linking.section(8, &symbols)?;
    if !object.groups.is_empty() {
        let mut groups = Bytes::default();
        groups.unsigned_leb(object.groups.len() as u64)?;
        for group in &object.groups {
            groups.string(group.name.as_bytes())?;
            groups.unsigned_leb(0)?;
            groups.unsigned_leb(group.members.len() as u64)?;
            for member in &group.members {
                groups.byte(member.0)?;
                groups.unsigned_leb(member.1.into())?;
            }
        }
        linking.section(7, &groups)?;
    }
    if !object.initializers.is_empty() {
        let mut init = Bytes::default();
        init.unsigned_leb(object.initializers.len() as u64)?;
        for function in &object.initializers {
            init.unsigned_leb(function.0.into())?;
            init.unsigned_leb(function.1.into())?;
        }
        linking.section(6, &init)?;
    }
    custom(output, b"linking", &linking)
}

pub fn write_object(object: &Object, output: &mut Bytes) -> Result<(), Error> {
    output.fixed(0x6d736100, 4)?;
    output.fixed(1, 4)?;
    let mut types = Bytes::default();
    types.unsigned_leb(object.types.len() as u64)?;
    for signature in &object.types {
        types.byte(0x60)?;
        types.unsigned_leb(signature.parameters.len() as u64)?;
        for ty in &signature.parameters {
            types.byte(ty.0)?;
        }
        types.unsigned_leb(signature.results.len() as u64)?;
        for ty in &signature.results {
            types.byte(ty.0)?;
        }
    }
    output.section(1, &types)?;
    let mut imports = Bytes::default();
    let mut imported_functions = 0u32;
    for function in &object.functions {
        imported_functions = imported_functions.wrapping_add(u32::from(function.imported));
    }
    let mut imported_tags = 0u32;
    for tag in &object.tags {
        imported_tags = imported_tags.wrapping_add(u32::from(tag.imported));
    }
    imports.unsigned_leb(
        u64::from(imported_functions.wrapping_add(imported_tags))
            + object.global_imports.len() as u64
            + 2,
    )?;
    imports.string(b"env")?;
    imports.string(b"__linear_memory")?;
    imports.byte(2)?;
    imports.byte(if object.wide_addresses { 4 } else { 0 })?;
    imports.unsigned_leb(0)?;
    for function in &object.functions {
        if function.imported {
            imports.string(function.module.as_bytes())?;
            imports.string(function.name.as_bytes())?;
            imports.byte(0)?;
            imports.unsigned_leb(function.r#type.into())?;
        }
    }
    for global in &object.global_imports {
        imports.string(global.module.as_bytes())?;
        imports.string(global.name.as_bytes())?;
        imports.byte(3)?;
        imports.byte(global.r#type.0)?;
        imports.byte(u8::from(global.mutable_value))?;
    }
    for tag in &object.tags {
        if tag.imported {
            imports.string(tag.module.as_bytes())?;
            imports.string(tag.name.as_bytes())?;
            imports.byte(4)?;
            imports.byte(0)?;
            imports.unsigned_leb(tag.r#type.into())?;
        }
    }
    imports.string(b"env")?;
    imports.string(ByteString::from_bytes(b"__indirect_function_table")?.as_bytes())?;
    imports.byte(1)?;
    imports.byte(0x70)?;
    imports.byte(if object.wide_addresses { 4 } else { 0 })?;
    imports.unsigned_leb(object.functions.len() as u64 + 1)?;
    output.section(2, &imports)?;
    let mut functions = Bytes::default();
    functions.unsigned_leb((object.functions.len() - imported_functions as usize) as u64)?;
    for function in &object.functions {
        if !function.imported {
            functions.unsigned_leb(function.r#type.into())?;
        }
    }
    output.section(3, &functions)?;
    let defined_tags = tag_section(object, imported_tags, output)?;
    let mut global_relocations = Vec::new();
    let defined_globals = !object.global_definitions.is_empty();
    if defined_globals {
        let mut globals = Bytes::default();
        globals.unsigned_leb(object.global_definitions.len() as u64)?;
        for global in &object.global_definitions {
            globals.byte(global.r#type.0)?;
            globals.byte(u8::from(global.mutable_value))?;
            append_chunk(&global.initializer, &mut globals, &mut global_relocations)?;
        }
        output.section(6, &globals)?;
    }

    if !object.exports.is_empty() {
        let mut exports = Bytes::default();
        exports.unsigned_leb(object.exports.len() as u64)?;
        for entry in &object.exports {
            exports.string(entry.name.as_bytes())?;
            exports.byte(entry.kind)?;
            exports.unsigned_leb(entry.index.into())?;
        }
        output.section(7, &exports)?;
    }
    let mut elements = Bytes::default();
    elements.unsigned_leb(1)?;
    elements.byte(0)?;
    elements.byte(
        if object.wide_addresses {
            Op::I64Const
        } else {
            Op::I32Const
        }
        .0 as u8,
    )?;
    elements.signed_leb(1)?;
    elements.byte(0x0b)?;
    elements.unsigned_leb(object.functions.len() as u64)?;
    for i in 0..object.functions.len() {
        elements.unsigned_leb(i as u64)?;
    }
    output.section(9, &elements)?;
    let mut code = Bytes::default();
    let mut code_relocations = Vec::new();
    code.unsigned_leb((object.functions.len() - imported_functions as usize) as u64)?;
    for function in &object.functions {
        if !function.imported {
            code.unsigned_leb(function.code.bytes.data.len() as u64)?;
            append_chunk(&function.code, &mut code, &mut code_relocations)?;
        }
    }
    output.section(10, &code)?;
    let mut data = Bytes::default();
    let mut data_relocations = Vec::new();
    data.unsigned_leb(object.data.len() as u64)?;
    for segment in &object.data {
        data.byte(0)?;
        data.byte(
            if object.wide_addresses {
                Op::I64Const
            } else {
                Op::I32Const
            }
            .0 as u8,
        )?;
        data.signed_leb(0)?;
        data.byte(0x0b)?;
        data.unsigned_leb(segment.contents.bytes.data.len() as u64)?;
        append_chunk(&segment.contents, &mut data, &mut data_relocations)?;
    }
    output.section(11, &data)?;
    linking_section(object, output)?;
    relocation_section(
        output,
        b"reloc.GLOBAL",
        3 + u32::from(defined_tags),
        &global_relocations,
    )?;
    relocation_section(
        output,
        b"reloc.CODE",
        4 + u32::from(!object.exports.is_empty())
            + u32::from(defined_tags)
            + u32::from(defined_globals),
        &code_relocations,
    )?;
    relocation_section(
        output,
        b"reloc.DATA",
        5 + u32::from(!object.exports.is_empty())
            + u32::from(defined_tags)
            + u32::from(defined_globals),
        &data_relocations,
    )?;
    let mut features = Bytes::default();
    features.unsigned_leb(object.features.len() as u64)?;
    for feature in &object.features {
        features.byte(feature.0)?;
        features.string(feature.1.as_bytes())?;
    }
    custom(output, b"target_features", &features)
}
