//! Translation of dev/src/wasm/finalization.cpp.
use super::{
    ir_symbol_model_h::{CAM_FIXED, CUM_NO, LLM_C, SBM_INTERNAL, SR_FINI, SR_INIT},
    lowir_builder_cpp::make_instruction,
    lowir_instruction_h::{SymbolId, Value, kNoId},
    lowir_local_kinds_h::BlockKind,
    lowir_program_h::{Parameter, Program, Signature, SymbolKind, is_function_kind},
    lowir_types_h::{Opcode, Type, TypeKind},
    wasm_mir_h::{Error, WasmError},
};
use crate::body_loan::DetachedFunctionBody;
use crate::compat::vector;
use std::ffi::CStr;

fn require_void_entry(program: &Program, id: SymbolId) -> Result<(), Error> {
    let ty = &program.signatures
        [program.functions[program.symbols[id as usize].detail as usize].signature as usize];
    if !ty.result.is_void() || ty.parameter_count != 0 || ty.boundary.arity != CAM_FIXED {
        return Err(WasmError::from_literal(b"Wasm lifetime entry must have type void()")?.into());
    }
    Ok(())
}

fn registrar(program: &mut Program) -> Result<SymbolId, Error> {
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if !is_function_kind(symbol.kind) {
            continue;
        }
        let name = if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        };
        if program.spelling_cstr(name) != c"atexit" {
            continue;
        }
        let ty = &program.signatures[program.functions[symbol.detail as usize].signature as usize];
        if ty.result.kind() != TypeKind::I32
            || ty.parameter_count != 1
            || ty.boundary.arity != CAM_FIXED
            || program.parameter_list(ty)[0].r#type != program.pointer_type()
        {
            return Err(WasmError::from_literal(
                b"incompatible Wasm finalizer registration signature",
            )?
            .into());
        }
        return Ok(id);
    }
    let mut ty = Signature {
        first_parameter: program.parameters.len() as u32,
        parameter_count: 1,
        result: Type::scalar(TypeKind::I32),
        boundary: Default::default(),
    };
    ty.boundary.unwind = CUM_NO;
    let argument = Parameter {
        r#type: program.pointer_type(),
        name: 0,
        metadata: Default::default(),
    };
    vector::push(&mut program.parameters, argument)?;
    let name = program.intern_name(b"__cppgm_wasm_atexit")?;
    let id = program.symbol_for(name)?;
    if program.symbols[id as usize].kind != SymbolKind::Unresolved {
        return Err(
            WasmError::from_literal(b"conflicting Wasm finalizer registration identity")?.into(),
        );
    }
    let signature = program.add_signature(&ty)?;
    program.declare_function(id, SymbolKind::FunctionDeclaration, signature)?;
    program.symbols[id as usize].metadata.object = program.intern_name(b"atexit")?;
    program.symbols[id as usize].metadata.facts.linkage = LLM_C;
    Ok(id)
}

fn initializer(program: &mut Program) -> Result<SymbolId, Error> {
    let ty = Signature {
        result: Type::scalar(TypeKind::Void),
        first_parameter: 0,
        parameter_count: 0,
        boundary: Default::default(),
    };
    let name = b"__cppgm_wasm_register_finalizers";
    let name = program.intern_name(name)?;
    let id = program.symbol_for(name)?;
    if program.symbols[id as usize].kind != SymbolKind::Unresolved {
        return Err(
            WasmError::from_literal(b"conflicting Wasm finalizer initializer identity")?.into(),
        );
    }
    let signature = program.add_signature(&ty)?;
    program.declare_function(id, SymbolKind::FunctionDefinition, signature)?;
    program.symbols[id as usize].metadata.facts.role = SR_INIT;
    program.symbols[id as usize].metadata.facts.binding = SBM_INTERNAL;
    let mut detached = DetachedFunctionBody::open(program, id);
    let mut builder = detached.builder()?;
    let entry = builder.add_block(0, BlockKind::Plain)?;
    builder.place_block(entry)?;
    builder.set_insertion_block(entry);
    builder.ret(ty.result, Value::none())?;
    Ok(id)
}

pub fn prepare_finalizers(program: &mut Program) -> Result<(), Error> {
    let mut fini = kNoId;
    let mut init = kNoId;
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind == SymbolKind::FunctionDefinition {
            if symbol.metadata.facts.role == SR_FINI {
                fini = id;
            }
            if symbol.metadata.facts.role == SR_INIT {
                init = id;
            }
        }
    }
    if fini == kNoId {
        return Ok(());
    }
    require_void_entry(program, fini)?;
    if init == kNoId {
        init = initializer(program)?;
    }
    require_void_entry(program, init)?;
    let registration = registrar(program)?;
    let mut detached = DetachedFunctionBody::open(program, init);
    let mut builder = detached.builder()?;
    for index in 0..builder.body_ref().layout.len() {
        let block = builder.body_ref().layout[index];
        let mut previous = kNoId;
        let mut id = builder.body_ref().blocks[block as usize].first;
        while id != kNoId {
            if builder.body_ref().instructions[id as usize].op == Opcode::Return {
                let mut call = make_instruction(Opcode::Call, Type::scalar(TypeKind::I32));
                call.ops[0] = Value::symbol(registration);
                let callback = Value::symbol(fini);
                call.extra_first = builder.add_operands(std::slice::from_ref(&callback))?;
                call.extra_count = 1;
                call.location = builder.body_ref().instructions[id as usize].location;
                call.result = builder.add_temp(0)?;
                let inserted = builder.insert_after(block, previous, call)?;
                builder.bind(call.result, call.r#type, inserted);
            }
            previous = id;
            id = builder.body_ref().instructions[id as usize].next;
        }
    }
    builder.finish();
    Ok(())
}
