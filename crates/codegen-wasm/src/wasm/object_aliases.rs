//! Translation of dev/src/wasm/object_aliases.cpp.
use super::{
    ir_symbol_model_h::{SBM_INTERNAL, SBM_WEAK, SF_OBJECT_ROOT},
    lowir_instruction_h::kNoId,
    lowir_program_h::Program,
    wasm_mir_h::{Error, WasmError},
    wasm_module_h::Module,
    wasm_object_h::{Object, ObjectSymbol},
};
use crate::compat::{byte_string::ByteString, vector};
use std::ffi::CStr;

pub fn append_object_aliases(
    program: &Program,
    module: &Module,
    object: &mut Object,
    symbols: &mut [u32],
    groups: &mut [u32],
) -> Result<(), Error> {
    if program.aliases.is_empty() {
        return Ok(());
    }
    let mut declarations = Vec::new();
    vector::resize(&mut declarations, program.names().size() as usize, kNoId)?;
    for &id in &program.order {
        if module.alias_targets[id as usize] == kNoId || module.object_symbols[id as usize] != id {
            continue;
        }
        let source = &program.symbols[id as usize];
        let name = if source.metadata.object != 0 {
            source.metadata.object
        } else {
            source.name
        };
        declarations[name as usize] = id;
    }
    for alias in &program.aliases {
        let declaration = declarations[alias.object as usize];
        let target = if declaration == kNoId {
            module.object_symbols[alias.target as usize]
        } else {
            module.alias_targets[declaration as usize]
        };
        if target == kNoId || symbols[target as usize] == kNoId {
            return Err(WasmError::from_literal(
                b"Wasm object alias requires an emitted definition",
            )?
            .into());
        }
        let source = &object.symbols[symbols[target as usize] as usize];
        let mut identity = ObjectSymbol {
            kind: source.kind,
            flags: source.flags,
            name: ByteString::from_bytes(source.name.as_bytes())?,
            index: source.index,
            offset: source.offset,
            size: source.size,
        };
        if identity.undefined() {
            return Err(WasmError::from_literal(b"Wasm object alias target is undefined")?.into());
        }
        let name = program.spelling_cstr(alias.object);
        identity.name.assign(name.to_bytes())?;
        if declaration != kNoId {
            let source = &program.symbols[declaration as usize];
            identity.flags = if source.metadata.facts.binding == SBM_INTERNAL {
                2
            } else if source.metadata.facts.binding == SBM_WEAK {
                1
            } else {
                0
            };
            if source.metadata.facts.flags & SF_OBJECT_ROOT.0 != 0 {
                identity.flags |= 0x80;
            }
            symbols[declaration as usize] = object.symbols.len() as u32;
            groups[declaration as usize] = groups[target as usize];
        }
        vector::push(&mut object.symbols, identity)?;
    }
    Ok(())
}
