//! Translation of dev/src/wasm/object_validation.cpp.

use super::{
    wasm_mir_h::{Error, ValueType, WasmError, wide_relocation},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectChunk},
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, sort::sort, vector};

fn validate_chunk(chunk: &ObjectChunk, object: &Object) -> Result<(), Error> {
    let mut ranges = Vec::new();
    for relocation in &chunk.relocations {
        let kind = relocation.kind.0;
        let fixed = matches!(kind, 2 | 5 | 13 | 16 | 19 | 26);
        let wide = wide_relocation(relocation.kind);
        if wide && !object.wide_addresses {
            return Err(WasmError::from_literal(
                b"64-bit address relocation requires a Wasm64 object",
            )?
            .into());
        }
        let width = if fixed {
            if wide { 8 } else { 4 }
        } else if wide {
            10
        } else {
            5
        };
        let offset = relocation.offset as usize;
        if offset > chunk.bytes.data.len() || width > chunk.bytes.data.len() - offset {
            return Err(
                WasmError::from_literal(b"Wasm relocation exceeds its code/data body")?.into(),
            );
        }
        if !fixed {
            let mut value = Cursor::new(&chunk.bytes.data[offset..offset + width]);
            if matches!(kind, 1 | 4 | 11 | 12 | 15 | 18) {
                value.signed_leb(if wide { 64 } else { 32 })?;
            } else {
                value.unsigned_leb(if wide { 64 } else { 32 })?;
            }
            value.done()?;
        }
        vector::push(
            &mut ranges,
            (
                relocation.offset,
                relocation.offset.wrapping_add(width as u32),
            ),
        )?;
        let index = relocation.index as usize;
        if kind == 6 {
            if index >= object.types.len() {
                return Err(WasmError::from_literal(b"invalid Wasm type relocation index")?.into());
            }
            continue;
        }
        if index >= object.symbols.len() {
            return Err(WasmError::from_literal(b"invalid Wasm symbol relocation index")?.into());
        }
        let expected = if kind <= 2 || matches!(kind, 12 | 18 | 19 | 26) {
            0
        } else if kind <= 5 || kind == 11 || (14..=16).contains(&kind) {
            1
        } else if kind == 7 || kind == 13 {
            2
        } else if kind == 10 {
            4
        } else {
            5
        };
        let symbol = &object.symbols[index];
        if (kind == 7 || kind == 13) && symbol.kind <= 1 {
            let mut matched = false;
            for global in &object.global_imports {
                matched = matched
                    || (global.module.as_bytes()
                        == if symbol.kind == 0 {
                            &b"GOT.func"[..]
                        } else {
                            &b"GOT.mem"[..]
                        }
                        && global.name == symbol.name
                        && global.r#type == ValueType::I32);
            }
            if !matched {
                return Err(WasmError::from_literal(
                    b"Wasm address-global relocation lacks its typed GOT import",
                )?
                .into());
            }
        } else if symbol.kind != expected {
            return Err(WasmError::from_literal(
                b"Wasm relocation kind does not match its symbol",
            )?
            .into());
        }
    }
    sort(&mut ranges, |left, right| left < right);
    for i in 1..ranges.len() {
        if ranges[i - 1].1 > ranges[i].0 {
            return Err(WasmError::from_literal(b"overlapping Wasm relocations")?.into());
        }
    }
    Ok(())
}

pub fn validate_object(object: &Object) -> Result<(), Error> {
    let supported = {
        // The initializer list is constructed left to right and destroyed
        // right to left, after any partially constructed set is cleaned up.
        let mutable_globals = ByteString::from_bytes(b"mutable-globals")?;
        let sign_ext = ByteString::from_bytes(b"sign-ext")?;
        let nontrapping = ByteString::from_bytes(b"nontrapping-fptoint")?;
        let bulk_memory = ByteString::from_bytes(b"bulk-memory")?;
        let bulk_memory_opt = ByteString::from_bytes(b"bulk-memory-opt")?;
        let extended_const = ByteString::from_bytes(b"extended-const")?;
        let multivalue = ByteString::from_bytes(b"multivalue")?;
        let reference_types = ByteString::from_bytes(b"reference-types")?;
        let call_indirect = ByteString::from_bytes(b"call-indirect-overlong")?;
        let simd = ByteString::from_bytes(b"simd128")?;
        let exceptions = ByteString::from_bytes(b"exception-handling")?;
        let tail_call = ByteString::from_bytes(b"tail-call")?;
        let atomics = ByteString::from_bytes(b"atomics")?;
        let memory64 = ByteString::from_bytes(b"memory64")?;
        let entries = [
            &mutable_globals,
            &sign_ext,
            &nontrapping,
            &bulk_memory,
            &bulk_memory_opt,
            &extended_const,
            &multivalue,
            &reference_types,
            &call_indirect,
            &simd,
            &exceptions,
            &tail_call,
            &atomics,
            &memory64,
        ];
        let mut supported = OrderedMap::<ByteString, ()>::new();
        for entry in entries {
            supported.insert_set_copy(
                entry.as_bytes(),
                || ByteString::from_bytes(entry.as_bytes()),
                true,
            )?;
        }
        supported
    };
    let mut feature_names = OrderedMap::<ByteString, ()>::new();
    for (prefix, name) in &object.features {
        if !feature_names.insert_set_copy(
            name.as_bytes(),
            || ByteString::from_bytes(name.as_bytes()),
            false,
        )? || (*prefix != b'+' && *prefix != b'-')
            || (*prefix != b'-' && supported.find_ref(name).is_none())
        {
            return Err(WasmError::new(&ByteString::concat(
                b"unsupported Wasm object feature: ",
                name.as_bytes(),
            )?)?
            .into());
        }
    }
    for function in &object.functions {
        if function.r#type as usize >= object.types.len() {
            return Err(
                WasmError::from_literal(b"Wasm function references an invalid signature")?.into(),
            );
        }
        if !function.imported
            && (function.code.bytes.data.is_empty()
                || function.code.bytes.data.last() != Some(&0x0b))
        {
            return Err(
                WasmError::from_literal(b"Wasm function body is empty or unterminated")?.into(),
            );
        }
        validate_chunk(&function.code, object)?;
    }
    let mut defined_tag = false;
    for tag in &object.tags {
        if tag.r#type as usize >= object.types.len()
            || !object.types[tag.r#type as usize].results.is_empty()
        {
            return Err(WasmError::from_literal(
                b"Wasm exception tag requires a result-free function type",
            )?
            .into());
        }
        if defined_tag && tag.imported {
            return Err(
                WasmError::from_literal(b"Wasm tag imports must precede definitions")?.into(),
            );
        }
        defined_tag = defined_tag || !tag.imported;
    }
    for data in &object.data {
        validate_chunk(&data.contents, object)?;
    }
    for global in &object.global_definitions {
        validate_chunk(&global.initializer, object)?;
    }
    let mut names = OrderedMap::<ByteString, ()>::new();
    for entry in &object.exports {
        let index = entry.index as usize;
        if !names.insert_set_copy(
            entry.name.as_bytes(),
            || ByteString::from_bytes(entry.name.as_bytes()),
            false,
        )? || if entry.kind == 0 {
            index >= object.functions.len()
        } else if entry.kind == 3 {
            index >= object.global_imports.len() + object.global_definitions.len()
        } else {
            entry.kind != 4 || index >= object.tags.len()
        } {
            return Err(
                WasmError::from_literal(b"duplicate or invalid Wasm object export")?.into(),
            );
        }
        let mut found = false;
        for symbol in &object.symbols {
            found = found
                || (symbol.kind == if entry.kind == 3 { 2 } else { entry.kind }
                    && symbol.index == entry.index);
        }
        if !found {
            return Err(
                WasmError::from_literal(b"Wasm exported entry has no linking symbol")?.into(),
            );
        }
    }
    names.clear();
    for symbol in &object.symbols {
        let name = symbol.name.as_bytes();
        let index = symbol.index as usize;
        if !symbol.local()
            && symbol.kind != 3
            && !names.insert_set_copy(name, || ByteString::from_bytes(name), false)?
        {
            return Err(WasmError::new(&ByteString::concat(
                b"duplicate name in Wasm object symbol table: ",
                name,
            )?)?
            .into());
        }
        if symbol.local() && symbol.undefined() {
            return Err(WasmError::new(&ByteString::concat(
                b"local Wasm symbol cannot be undefined: ",
                name,
            )?)?
            .into());
        }
        if symbol.kind == 0 {
            if index >= object.functions.len()
                || object.functions[index].imported != symbol.undefined()
            {
                return Err(
                    WasmError::from_literal(b"Wasm function symbol/import mismatch")?.into(),
                );
            }
        } else if symbol.kind == 1 && !symbol.undefined() {
            if index >= object.data.len() {
                return Err(WasmError::from_literal(b"invalid Wasm data symbol segment")?.into());
            }
            let size = object.data[index].contents.bytes.data.len() as u64;
            if u64::from(symbol.offset) > size
                || u64::from(symbol.size) > size - u64::from(symbol.offset)
            {
                return Err(
                    WasmError::from_literal(b"Wasm data symbol exceeds its segment")?.into(),
                );
            }
        } else if symbol.kind == 2
            && (index >= object.global_imports.len() + object.global_definitions.len()
                || (index < object.global_imports.len()) != symbol.undefined())
        {
            return Err(WasmError::from_literal(b"invalid Wasm global symbol")?.into());
        } else if symbol.kind == 4
            && (index >= object.tags.len() || object.tags[index].imported != symbol.undefined())
        {
            return Err(WasmError::from_literal(b"Wasm tag symbol/import mismatch")?.into());
        } else if symbol.kind == 5
            && (object.table_count != 1 || symbol.index != 0 || !symbol.undefined())
        {
            return Err(WasmError::from_literal(b"invalid Wasm table symbol")?.into());
        }
    }
    for &initializer in &object.initializers {
        let index = initializer.1 as usize;
        if index >= object.symbols.len() {
            return Err(WasmError::from_literal(b"invalid Wasm initializer symbol")?.into());
        }
        let symbol = &object.symbols[index];
        if symbol.kind != 0 || symbol.undefined() {
            return Err(
                WasmError::from_literal(b"Wasm initializer is not a defined function")?.into(),
            );
        }
        let ty = &object.types[object.functions[symbol.index as usize].r#type as usize];
        if !ty.parameters.is_empty() || !ty.results.is_empty() {
            return Err(
                WasmError::from_literal(b"Wasm initializer signature is not void()")?.into(),
            );
        }
    }
    Ok(())
}
