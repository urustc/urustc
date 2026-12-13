//! Translation of dev/src/wasm/mir_writer.cpp.
use super::{
    lowir_instruction_h::SymbolId,
    lowir_program_h::{Program, is_function_kind},
    machine_model_h,
    wasm_mir_h::{Function, ValueType, effects, spelling, spelling_value_type},
    wasm_model_h::{Immediate, immediate_form},
    wasm_module_h::Module,
};
use crate::compat::{
    byte_string::{ByteString, StringError},
    stream::DiagnosticStream,
};
use std::ffi::CStr;

fn types(stream: &mut DiagnosticStream, values: &[ValueType]) {
    for &ty in values {
        stream.insert(b" ");
        stream.insert(spelling_value_type(ty));
    }
}

pub fn dump_module(
    program: &Program,
    module: &Module,
    output: &mut ByteString,
) -> Result<(), StringError> {
    let mut stream = DiagnosticStream::new();
    for (i, signature) in module.signatures.iter().enumerate() {
        stream.insert(b"type ");
        stream.insert_size(i);
        stream.insert(b" params");
        types(&mut stream, &signature.parameters);
        stream.insert(b" results");
        types(&mut stream, &signature.results);
        stream.insert(b"\n");
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if is_function_kind(symbol.kind) {
            let index = module.function_indices[id as usize];
            stream.insert(b"function_index ");
            stream.insert_size(index as usize);
            stream.insert(b" ");
            stream.insert(program.spelling_cstr(symbol.name).to_bytes());
            stream.insert(b" type ");
            stream.insert_size(module.definition_types[index as usize] as usize);
            stream.insert(b"\n");
        }
    }
    for (i, &ty) in module.global_types.iter().enumerate() {
        stream.insert(b"global ");
        stream.insert_size(i);
        stream.insert(b" ");
        stream.insert(spelling_value_type(ty));
        stream.insert(b" mutable ");
        stream.insert(if module.mutable_globals.get(i) {
            b"1\n"
        } else {
            b"0\n"
        });
    }
    for (i, &index) in module.tag_types.iter().enumerate() {
        stream.insert(b"tag ");
        stream.insert_size(i);
        stream.insert(b" type ");
        stream.insert_size(index as usize);
        stream.insert(b"\n");
    }
    output.append(stream.str()?.as_bytes())
}

pub fn dump_function(
    function: &Function,
    program: &Program,
    symbol: SymbolId,
    output: &mut ByteString,
) -> Result<(), StringError> {
    let symbol = &program.symbols[symbol as usize];
    let body = program.functions[symbol.detail as usize]
        .body
        .get()
        .unwrap();
    let mut stream = DiagnosticStream::new();
    stream.insert(b"function ");
    stream.insert(program.spelling_cstr(symbol.name).to_bytes());
    stream.insert(b" frame_bytes ");
    stream.insert_size(function.frame_bytes as usize);
    stream.insert(b" params ");
    stream.insert_size(function.parameter_count as usize);
    stream.insert(b"\n");
    for object in &function.frame_objects {
        stream.insert(b"  frame_object ");
        stream.insert_size(object.storage.identity as usize);
        stream.insert(b" offset ");
        stream.insert_size(object.offset as usize);
        stream.insert(b" bytes ");
        stream.insert_size(object.storage.bytes as usize);
        stream.insert(b" align ");
        stream.insert_size(object.storage.alignment as usize);
        stream.insert(b"\n");
    }
    for (i, &ty) in function.locals.iter().enumerate() {
        stream.insert(b"  local ");
        stream.insert_size(i);
        stream.insert(b" ");
        stream.insert(spelling_value_type(ty));
        stream.insert(b"\n");
    }
    for inst in &function.instructions {
        stream.insert(b"  ");
        stream.insert(spelling(inst.op));
        for i in 0..inst.operands.count {
            let value = function.operands[inst.operands.first.wrapping_add(i) as usize];
            stream.insert(b" ");
            if (immediate_form(inst.op) == Immediate::BlockType
                || (immediate_form(inst.op) == Immediate::TryTable && i == 0))
                && (value as i64) < 0
            {
                stream.insert(spelling_value_type(
                    ValueType(value.wrapping_add(128) as u8),
                ));
            } else {
                stream.insert_size(value as usize);
            }
        }
        stream.insert(b" ; effects");
        let mask = effects(inst.op);
        let mut bit = 1;
        while bit <= machine_model_h::MayThrow {
            if mask & bit != 0 {
                stream.insert(b" ");
                stream.insert(machine_model_h::spelling(bit));
            }
            bit <<= 1;
        }
        if inst.location != 0 {
            let location = &body.locations[(inst.location - 1) as usize];
            stream.insert(b" ; dbg ");
            stream.insert(program.spelling_cstr(location.file).to_bytes());
            stream.insert(b" ");
            stream.insert_size(location.line as usize);
            stream.insert(b" ");
            stream.insert_size(location.column as usize);
            stream.insert(b" scope ");
            stream.insert_size(location.scope as usize);
        }
        stream.insert(b"\n");
    }
    stream.insert(b"end_function\n");
    output.append(stream.str()?.as_bytes())
}
