//! Translation of dev/src/wasm/module.cpp.
use super::{
    ir_symbol_model_h::{CAM_VARIADIC, SR_INIT},
    lowir_instruction_h::kNoId,
    lowir_program_cpp::object_alias_targets,
    lowir_program_h::{NonlocalFunction, Program, SymbolKind, is_function_kind},
    lowir_types_h::{ExceptionAbi, IF_SIGNATURE},
    machine_global_data_h::object_identities,
    wasm_abi_h::{Boundary, Passing, classify_value},
    wasm_mir_h::{Error, ValueType, WasmError, value_type},
    wasm_module_h::{Module, Signature},
};
use crate::compat::{BadAlloc, byte_string::ByteString, ordered_map::OrderedMap, vector};
use std::ffi::CStr;

fn type_key(signature: &Signature) -> Result<Vec<u8>, BadAlloc> {
    let mut key = Vec::new();
    for parameter in &signature.parameters {
        vector::push(&mut key, parameter.0)?;
    }
    vector::push(&mut key, 0)?;
    for returned in &signature.results {
        vector::push(&mut key, returned.0)?;
    }
    Ok(key)
}

fn function_types(program: &Program, module: &mut Module) -> Result<(), Error> {
    let mut types = Vec::new();
    vector::resize_default(&mut types, program.signatures.len())?;
    for (s, source) in program.signatures.iter().enumerate() {
        let signature: &mut Signature = &mut types[s];
        let mut boundary = Boundary {
            result: classify_value(
                source.result,
                source.boundary.result_shape,
                program.pointer_type(),
            )?,
            parameters: Vec::new(),
        };
        if boundary.result.passing == Passing::Expand {
            boundary.result.passing = Passing::Indirect;
        }
        if boundary.result.passing == Passing::Indirect {
            vector::push(&mut signature.parameters, module.address_type)?;
        }
        let first = source.first_parameter as usize;
        for i in 0..source.parameter_count {
            let parameter = &program.parameters[first + i as usize];
            let argument = classify_value(
                parameter.r#type,
                parameter.metadata.shape,
                program.pointer_type(),
            )?;
            vector::push(&mut boundary.parameters, argument)?;
            if argument.passing != Passing::Ignore {
                vector::push(&mut signature.parameters, value_type(argument.scalar)?)?;
            }
            if argument.passing == Passing::Expand {
                vector::push(&mut signature.parameters, value_type(argument.scalar)?)?;
            }
        }
        if source.boundary.arity == CAM_VARIADIC {
            vector::push(&mut signature.parameters, module.address_type)?;
        }
        let result = if boundary.result.passing == Passing::Indirect
            || boundary.result.passing == Passing::Ignore
        {
            ValueType::Void
        } else {
            value_type(boundary.result.scalar)?
        };
        if source.boundary.this_return {
            vector::push(&mut signature.results, module.address_type)?;
        } else if result != ValueType::Void {
            vector::push(&mut signature.results, result)?;
        }
        vector::push(&mut module.boundaries, boundary)?;
    }
    let mut known = OrderedMap::<Vec<u8>, u32>::new();
    vector::assign(&mut module.signature_types, types.len(), kNoId)?;
    let mut number = |id: u32| -> Result<(), BadAlloc> {
        if id == kNoId || module.signature_types[id as usize] != kNoId {
            return Ok(());
        }
        let ty = &types[id as usize];
        let (index, inserted) =
            known.emplace_owned_entry(type_key(ty)?, module.signatures.len() as u32)?;
        if inserted {
            vector::push_with(&mut module.signatures, || {
                let mut signature = Signature::default();
                vector::assign_copy(&mut signature.parameters, &ty.parameters)?;
                vector::assign_copy(&mut signature.results, &ty.results)?;
                Ok(signature)
            })?;
        }
        module.signature_types[id as usize] = *index;
        Ok(())
    };
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if is_function_kind(symbol.kind) {
            number(program.functions[symbol.detail as usize].signature)?;
        }
    }
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let body = program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("Wasm function types require a function definition");
        for &block in &body.layout {
            let mut inst = body.blocks[block as usize].first;
            while inst != kNoId {
                let instruction = &body.instructions[inst as usize];
                if instruction.flags & IF_SIGNATURE.0 != 0 {
                    number(instruction.immediate as u32)?;
                }
                inst = instruction.next;
            }
        }
    }
    Ok(())
}

pub fn prepare_module(program: &Program, module: &mut Module) -> Result<(), Error> {
    module.address_type = value_type(program.pointer_type())?;
    module.global_types[0] = module.address_type;
    let conflict = object_identities(program, &mut module.object_symbols)?;
    if conflict != kNoId {
        let symbol = &program.symbols[conflict as usize];
        let name = if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        };
        let name = program.spelling_cstr(name);
        let mut message =
            ByteString::from_bytes(b"duplicate or incompatible Wasm object definition: ")?;
        message.append(name.to_bytes())?;
        return Err(WasmError::new(&message)?.into());
    }
    vector::assign(&mut module.function_indices, program.symbols.len(), kNoId)?;
    vector::assign(&mut module.addresses, program.symbols.len(), kNoId)?;
    if object_alias_targets(program, &module.object_symbols, &mut module.alias_targets)? != kNoId {
        return Err(WasmError::from_literal(b"invalid or cyclic Wasm object alias")?.into());
    }
    function_types(program, module)?;
    let mut signatures = Vec::new();
    vector::resize(&mut signatures, program.symbols.len(), kNoId)?;
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if !is_function_kind(symbol.kind) {
            continue;
        }
        let signature = program.functions[symbol.detail as usize].signature;
        if signature == kNoId {
            continue;
        }
        let prior = &mut signatures[module.object_symbols[id as usize] as usize];
        if *prior != kNoId
            && module.signature_types[signature as usize] != module.signature_types[*prior as usize]
        {
            return Err(WasmError::from_literal(
                b"incompatible Wasm declarations for one object function",
            )?
            .into());
        }
        *prior = signature;
    }
    module.stack_symbol = program.symbols.len() as u32;
    module.stack_low_symbol = module.stack_symbol.wrapping_add(1);
    module.table_symbol = module.stack_symbol.wrapping_add(2);
    if module.exception_regions {
        module.exception_tag_symbol = module.stack_symbol.wrapping_add(3);
        let mut tag = Signature::default();
        vector::assign_copy(
            &mut tag.parameters,
            if module.exception_abi == ExceptionAbi::Cxx {
                &[ValueType::I32]
            } else {
                &[ValueType::I64, ValueType::I64]
            },
        )?;
        vector::push(&mut module.tag_types, module.signatures.len() as u32)?;
        vector::push(&mut module.signatures, tag)?;
        let mut pair = Signature::default();
        vector::assign_copy(
            &mut pair.results,
            &module.signatures.last().unwrap().parameters,
        )?;
        vector::push(&mut pair.results, ValueType::ExnRef)?;
        module.exception_pair_type = module.signatures.len() as u32;
        vector::push(&mut module.signatures, pair)?;
    }
    for &id in &program.order {
        let kind = program.nonlocal_function(id);
        if kind != NonlocalFunction::Setjmp && kind != NonlocalFunction::Longjmp {
            continue;
        }
        if module.nonlocal_calls.is_empty() {
            vector::resize(
                &mut module.nonlocal_calls,
                program.symbols.len(),
                NonlocalFunction::None,
            )?;
        }
        module.nonlocal_calls[id as usize] = kind;
    }
    if !module.nonlocal_calls.is_empty() {
        module.nonlocal_tag_symbol = module
            .stack_symbol
            .wrapping_add(3)
            .wrapping_add(module.tag_types.len() as u32);
        module.nonlocal_tag_index = module.tag_types.len() as u32;
        let mut tag = Signature::default();
        vector::assign_copy(&mut tag.parameters, &[ValueType::I32])?;
        vector::push(&mut module.tag_types, module.signatures.len() as u32)?;
        vector::push(&mut module.signatures, tag)?;
        let mut pair = Signature::default();
        vector::assign_copy(&mut pair.results, &[ValueType::I32, ValueType::ExnRef])?;
        module.nonlocal_pair_type = module.signatures.len() as u32;
        vector::push(&mut module.signatures, pair)?;
    }
    let mut address_type = kNoId;
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind != SymbolKind::FunctionDeclaration
            || module.object_symbols[id as usize] != id
            || module.alias_targets[id as usize] != kNoId
        {
            continue;
        }
        if module.nonlocal_function(id) == NonlocalFunction::Longjmp {
            vector::push(&mut module.nonlocal_wrappers, id)?;
            continue;
        }
        let signature = signatures[id as usize];
        module.function_indices[id as usize] = module.definition_types.len() as u32;
        if signature == kNoId && address_type == kNoId {
            address_type = module.signatures.len() as u32;
            vector::push(&mut module.signatures, Signature::default())?;
        }
        vector::push(
            &mut module.definition_types,
            if signature == kNoId {
                address_type
            } else {
                module.signature_types[signature as usize]
            },
        )?;
    }
    for &id in &module.nonlocal_wrappers {
        let signature = program.functions[program.symbols[id as usize].detail as usize].signature;
        if signature == kNoId {
            return Err(WasmError::from_literal(
                b"a longjmp reference requires its typed C boundary",
            )?
            .into());
        }
        let ty = &module.signatures[module.signature_types[signature as usize] as usize];
        let incompatible = {
            let mut parameters = Vec::new();
            vector::assign_copy(&mut parameters, &[ValueType::I32, ValueType::I32])?;
            ty.parameters != parameters || !ty.results.is_empty()
        };
        if incompatible {
            return Err(WasmError::from_literal(
                b"longjmp requires the C pointer and int boundary",
            )?
            .into());
        }
        module.function_indices[id as usize] = module.definition_types.len() as u32;
        vector::push(
            &mut module.definition_types,
            module.signature_types[signature as usize],
        )?;
    }
    for &id in &program.order {
        if program.symbols[id as usize].kind == SymbolKind::FunctionDefinition
            && module.object_symbols[id as usize] == id
        {
            let symbol = &program.symbols[id as usize];
            let signature = program.functions[symbol.detail as usize].signature as usize;
            if symbol.metadata.facts.role == SR_INIT {
                let signature = &program.signatures[signature];
                if module.initializer != kNoId
                    || signature.parameter_count != 0
                    || !signature.result.is_void()
                {
                    return Err(
                        WasmError::from_literal(b"invalid or duplicate Wasm initializer")?.into(),
                    );
                }
                module.initializer = module.definition_types.len() as u32;
            }
            module.function_indices[id as usize] = module.definition_types.len() as u32;
            vector::push(&mut module.definitions, id)?;
            vector::push(
                &mut module.definition_types,
                module.signature_types[signature],
            )?;
        }
    }
    for &id in &program.order {
        let target = module.alias_targets[id as usize];
        if target == kNoId || !is_function_kind(program.symbols[id as usize].kind) {
            continue;
        }
        module.function_indices[id as usize] = module.function_indices[target as usize];
    }
    for &id in &program.order {
        if is_function_kind(program.symbols[id as usize].kind) {
            module.function_indices[id as usize] =
                module.function_indices[module.object_symbols[id as usize] as usize];
        }
    }
    Ok(())
}
