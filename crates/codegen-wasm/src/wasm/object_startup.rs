//! Translation of dev/src/wasm/object_startup.cpp.
use super::{
    lowir_program_h::Program,
    lowir_startup_sections_h::startup_functions,
    wasm_mir_h::{Error, Function, Op, Relocation, RelocationKind, ValueType, WasmError},
    wasm_module_h::Signature,
    wasm_object_h::{Object, ObjectFunction, ObjectSymbol, write_assembly_body},
};
use crate::compat::{byte_string::ByteString, vector};

pub fn append_startup_functions(
    program: &Program,
    symbols: &[u32],
    object: &mut Object,
) -> Result<(), Error> {
    let mut functions = Vec::new();
    let mut error = ByteString::new();
    if !startup_functions(program, &mut functions, &mut error, None)? {
        return Err(WasmError::new(&error)?.into());
    }
    for function in &functions {
        let id = function.symbol as usize;
        if id >= symbols.len()
            || symbols[id] as usize >= object.symbols.len()
            || object.symbols[symbols[id] as usize].kind != 0
        {
            return Err(WasmError::from_literal(
                b"an initialization function has no Wasm object identity",
            )?
            .into());
        }
        vector::push(&mut object.initializers, (function.priority, symbols[id]))?;
    }
    Ok(())
}

pub fn adapt_wasi_entry(object: &mut Object, index: u32) -> Result<(), Error> {
    let entry = &mut object.symbols[index as usize];
    let function = &mut object.functions[entry.index as usize];
    let ty = &object.types[function.r#type as usize];
    let arguments = ty.parameters.len() == 2;
    let incompatible = {
        let mut results = Vec::new();
        vector::assign_copy(&mut results, &[ValueType::I32])?;
        ty.results != results
            || (!arguments && !ty.parameters.is_empty())
            || (arguments && {
                let mut parameters = Vec::new();
                vector::assign_copy(&mut parameters, &[ValueType::I32, ValueType::I32])?;
                ty.parameters != parameters
            })
    };
    if incompatible {
        return Err(WasmError::from_literal(b"unsupported WASI main signature")?.into());
    }
    entry.name.assign(if arguments {
        b"__main_argc_argv"
    } else {
        b"__main_void"
    })?;
    entry.flags &= !0x20;
    function.name.assign(entry.name.as_bytes())?;
    if arguments || entry.undefined() {
        return Ok(());
    }
    let entry_function = entry.index;
    let mut alias = ObjectSymbol {
        kind: entry.kind,
        flags: entry.flags,
        name: ByteString::from_bytes(entry.name.as_bytes())?,
        index: entry.index,
        offset: entry.offset,
        size: entry.size,
    };
    alias.name.assign(b"__original_main")?;
    vector::push(&mut object.symbols, alias)?;
    let mut compatibility = ObjectFunction::default();
    compatibility.name.assign(b"main")?;
    compatibility.r#type = object.types.len() as u32;
    let mut signature = Signature::default();
    vector::assign_copy(&mut signature.parameters, &[ValueType::I32, ValueType::I32])?;
    vector::assign_copy(&mut signature.results, &[ValueType::I32])?;
    vector::push(&mut object.types, signature)?;
    if object.assembly_bodies.is_empty() {
        compatibility.code.bytes.byte(0)?;
        compatibility.code.bytes.byte(0x10)?;
        vector::push(
            &mut compatibility.code.relocations,
            Relocation {
                kind: RelocationKind::FunctionIndex,
                offset: 2,
                index,
                addend: 0,
            },
        )?;
        for byte in 0..5 {
            compatibility.code.bytes.byte(
                ((entry_function >> (7 * byte)) & 0x7f) as u8 | if byte == 4 { 0 } else { 0x80 },
            )?;
        }
        compatibility.code.bytes.byte(0x0b)?;
    } else {
        let defaults = Function::default();
        let mut body = Function {
            parameter_count: 2,
            ..defaults
        };
        vector::assign_copy(&mut body.locals, &[ValueType::I32, ValueType::I32])?;
        body.emit(Op::Call, &[entry_function.into()])?;
        body.relocate(RelocationKind::FunctionIndex, index, 0, 0)?;
        body.emit(Op::End, &[])?;
        vector::push(&mut object.assembly_bodies, ByteString::new())?;
        let at = object.assembly_bodies.len() - 1;
        let mut output = std::mem::take(&mut object.assembly_bodies[at]);
        let result = write_assembly_body(&body, object, &mut output);
        object.assembly_bodies[at] = output;
        result?;
    }
    let mut symbol = ObjectSymbol::default();
    symbol.name.assign(b"main")?;
    symbol.index = object.functions.len() as u32;
    vector::push(&mut object.functions, compatibility)?;
    vector::push(&mut object.symbols, symbol)?;
    Ok(())
}
