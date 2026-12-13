//! Translation of dev/src/wasm/object_customs.cpp.

use super::{
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, WasmError},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::Object,
    wasm_object_reader_h::{read_linking, read_relocations},
};
use crate::compat::{byte_string::ByteString, vector};

pub fn read_object_customs(
    customs: &[(Bytes, ByteString)],
    sections: &[u8],
    object: &mut Object,
) -> Result<(), Error> {
    let mut linking = false;
    for (contents, name) in customs {
        let mut input = Cursor::from_bytes(contents);
        if name.as_bytes() == b"linking" {
            if linking {
                return Err(WasmError::from_literal(b"duplicate Wasm linking metadata")?.into());
            }
            linking = true;
            read_linking(&mut input, object)?;
        } else if name.as_bytes() == b"target_features" {
            let count = input.u32()?;
            for _ in 0..count {
                let prefix = input.byte()?;
                let feature = input.string()?;
                vector::push(&mut object.features, (prefix, feature))?;
            }
        } else {
            continue;
        }
        input.done()?;
    }
    if !linking {
        return Err(WasmError::from_literal(
            b"Wasm input lacks relocatable-object linking metadata",
        )?
        .into());
    }
    for (contents, name) in customs {
        if name.as_bytes().starts_with(b"reloc.") {
            let mut input = Cursor::from_bytes(contents);
            let target = input.u32()? as usize;
            if target >= sections.len() {
                return Err(
                    WasmError::from_literal(b"invalid Wasm relocation target section")?.into(),
                );
            }
            if sections[target] == 0 {
                input.bytes()?;
            } else {
                read_relocations(&mut input, object, sections[target])?;
            }
            input.done()?;
        }
    }
    Ok(())
}
