//! Translation of dev/src/wasm/exception_runtime.cpp.
use super::{
    function_ir_h::is_eh_instruction,
    ir_symbol_model_h::{CUM_NO, LLM_C},
    lowir_instruction_h::{SymbolId, kNoId},
    lowir_program_h::{Global, Parameter, Program, Signature, SymbolKind},
    lowir_types_h::{ExceptionAbi, Type, TypeKind},
    wasm_mir_h::{Error, WasmError},
    wasm_module_h::Module,
};
use crate::compat::vector;

fn needs_regions(program: &Program) -> bool {
    for &id in &program.order {
        let symbol = &program.symbols[id as usize];
        if symbol.kind == SymbolKind::FunctionDefinition {
            let body = program.functions[symbol.detail as usize]
                .body
                .get()
                .expect("Wasm exception runtime requires a function definition");
            for &block in &body.layout {
                let mut inst = body.blocks[block as usize].first;
                while inst != kNoId {
                    if is_eh_instruction(body.instructions[inst as usize].op) {
                        return true;
                    }
                    inst = body.instructions[inst as usize].next;
                }
            }
        }
    }
    false
}

fn runtime_symbol(program: &mut Program, name: &[u8], object: &[u8]) -> Result<SymbolId, Error> {
    let name = program.intern_name(name)?;
    let id = program.symbol_for(name)?;
    if program.symbols[id as usize].kind != SymbolKind::Unresolved {
        return Err(
            WasmError::from_literal(b"conflicting Wasm exception-runtime identity")?.into(),
        );
    }
    program.symbols[id as usize].metadata.object = program.intern_name(object)?;
    program.symbols[id as usize].metadata.facts.linkage = LLM_C;
    Ok(id)
}

pub fn prepare_exception_runtime(program: &mut Program, module: &mut Module) -> Result<(), Error> {
    module.exception_abi = program.exception_abi;
    module.exception_regions = needs_regions(program);
    if !module.exception_regions || module.exception_abi != ExceptionAbi::Cxx {
        return Ok(());
    }
    let mut ty = Signature {
        result: Type::scalar(TypeKind::I32),
        parameter_count: 1,
        first_parameter: program.parameters.len() as u32,
        boundary: Default::default(),
    };
    ty.boundary.unwind = CUM_NO;
    let argument = Parameter {
        r#type: program.pointer_type(),
        name: 0,
        metadata: Default::default(),
    };
    vector::push(&mut program.parameters, argument)?;
    module.personality_symbol = runtime_symbol(
        program,
        b"__cppgm_wasm_personality",
        b"_Unwind_CallPersonality",
    )?;
    let signature = program.add_signature(&ty)?;
    program.declare_function(
        module.personality_symbol,
        SymbolKind::FunctionDeclaration,
        signature,
    )?;
    module.exception_context = runtime_symbol(
        program,
        b"__cppgm_wasm_exception_context",
        b"__wasm_lpad_context",
    )?;
    let context = Global {
        typed: true,
        r#type: Type::object(12, 2),
        init: super::lowir_types_h::GlobalInit::None,
        constant: super::lowir_instruction_h::Constant {
            kind: super::lowir_types_h::ValueKind::None,
            float_kind: TypeKind::Void,
            bits: super::lowir_instruction_h::Literal { low: 0, high: 0 },
        },
        address: 0,
        addend: 0,
        first_item: 0,
        item_count: 0,
    };
    program.declare_global(
        module.exception_context,
        SymbolKind::GlobalDeclaration,
        &context,
    )?;
    Ok(())
}
