//! Translation of dev/src/lowir/assembly_functions.cpp.
use super::asm_model_h as model;
use super::lowir_assembly_h::{AssemblyFunction, AssemblyModule};
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_program_h::{Program, SymbolKind};
use super::lowir_types_h::{Opcode, ValueKind};
use crate::compat::{BadAlloc, bit_vector::BitVector, owned::Owned, vector};
use std::{ffi::CStr, ptr};

pub fn find_assembly_function(program: &Program, symbol: SymbolId) -> *const AssemblyFunction {
    if !program.assembly.is_null() {
        for function in &program.assembly.get().unwrap().functions {
            if function.symbol == symbol {
                return function;
            }
        }
    }
    ptr::null()
}
pub fn retain_assembly_function(
    program: &mut Program,
    symbol: SymbolId,
    unwind: model::FunctionUnwind,
) -> Result<(), BadAlloc> {
    if program.assembly.is_null() {
        program.assembly.reset(Some(Owned::try_new_with(|| {
            Ok::<_, BadAlloc>(AssemblyModule::default())
        })?));
    }
    let declaration = &mut program.symbols[symbol as usize];
    let function = AssemblyFunction {
        symbol,
        unwind,
        body: std::mem::take(&mut program.functions[declaration.detail as usize].body),
    };
    declaration.kind = SymbolKind::FunctionDeclaration;
    // Failure drops the moved body, as in C++.
    vector::push(&mut program.assembly.get_mut().unwrap().functions, function)?;
    Ok(())
}
pub fn validate_assembly_functions(
    program: &Program,
    error: &mut Option<&'static CStr>,
) -> Result<bool, crate::compat::byte_string::StringError> {
    if program.assembly.is_null() || program.assembly.get().unwrap().functions.is_empty() {
        return Ok(true);
    }
    let fail = |error: &mut Option<&'static CStr>, message| {
        *error = Some(message);
        Ok(false)
    };
    let mut seen = BitVector::new();
    seen.resize(program.symbols.len(), false)?;
    let module = program.assembly.get().unwrap();
    for function in &module.functions {
        if function.unwind.0 > model::FunctionUnwind::Initial.0 {
            return fail(error, c"invalid assembly function unwind mode");
        }
        if function.symbol as usize >= program.symbols.len() || seen.get(function.symbol as usize) {
            return fail(error, c"invalid or duplicate assembly function symbol");
        }
        seen.set(function.symbol as usize, true);
        let symbol = &program.symbols[function.symbol as usize];
        if symbol.kind != SymbolKind::FunctionDeclaration
            || symbol.detail as usize >= program.functions.len()
            || !program.functions[symbol.detail as usize].body.is_null()
            || function.body.is_null()
        {
            return fail(
                error,
                c"assembly function requires an opaque function declaration",
            );
        }
        let declaration = &program.functions[symbol.detail as usize];
        if declaration.signature as usize >= program.signatures.len() {
            return fail(error, c"invalid assembly function signature");
        }
        let signature = &program.signatures[declaration.signature as usize];
        let body = function.body.get().unwrap();
        if body.parameter_count != signature.parameter_count
            || signature.first_parameter as u64 + signature.parameter_count as u64
                > program.parameters.len() as u64
        {
            return fail(
                error,
                c"assembly function parameters must retain their declared ABI",
            );
        }
        if !body.slots.is_empty()
            || body.temps.len() != body.parameter_count as usize
            || body.blocks.len() != 1
            || body.layout.len() != 1
            || body.layout[0] != 0
            || body.instructions.len() < 2
            || body.blocks[0].first != 0
            || body.blocks[0].last as usize != body.instructions.len() - 1
        {
            return fail(error, c"assembly function requires one raw assembly block");
        }
        for id in 0..body.instructions.len() {
            let inst = &body.instructions[id];
            if inst.location as usize > body.locations.len()
                || inst.ops[0].kind != ValueKind::None
                || inst.ops[1].kind != ValueKind::None
                || inst.ops[2].kind != ValueKind::None
            {
                return fail(
                    error,
                    c"invalid assembly function instruction operands or location",
                );
            }
            let last = id + 1 == body.instructions.len();
            if inst.op
                != if last {
                    Opcode::Unreachable
                } else {
                    Opcode::Asm
                }
                || inst.result != kNoId
                || inst.next != if last { kNoId } else { (id + 1) as u32 }
                || !inst.r#type.is_void()
                || inst.extra_first as u64 + inst.extra_count as u64 > body.operands.len() as u64
            {
                return fail(
                    error,
                    c"assembly function permits only asm followed by unreachable",
                );
            }
            if last {
                continue;
            }
            if inst.immediate < 0 || inst.immediate as u64 >= module.templates.len() as u64 {
                return fail(error, c"invalid assembly function template");
            }
            let definition = &module.templates[inst.immediate as usize].base_;
            for i in 0..definition.operand_count {
                let operand =
                    &module.operands[definition.first_operand.wrapping_add(i) as usize].base_;
                if operand.flags != model::AO_READ
                    || operand.input_storage
                    || operand.output != kNoId
                {
                    return fail(
                        error,
                        c"assembly function operands must be constant or symbol inputs",
                    );
                }
                for j in 0..operand.alternative_count as u32 {
                    if module.alternatives[operand.first_alternative.wrapping_add(j) as usize]
                        .locations
                        & !(model::AL_IMMEDIATE | model::AL_SYMBOL)
                        != 0
                    {
                        return fail(
                            error,
                            c"assembly function cannot require compiler register setup",
                        );
                    }
                }
            }
            for i in 0..inst.extra_count {
                let value = body.operands[inst.extra_first.wrapping_add(i) as usize];
                if (!value.is_literal() && value.kind != ValueKind::Symbol)
                    || (value.is_literal() && value.index as usize >= body.literals.len())
                    || (value.kind == ValueKind::Symbol
                        && value.index as usize >= program.symbols.len())
                {
                    return fail(
                        error,
                        c"assembly function argument must be a constant or symbol",
                    );
                }
            }
        }
    }
    Ok(true)
}
