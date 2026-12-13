//! Translation of dev/src/wasm/object_lowering.cpp.
use super::{
    backend_options_h::Options,
    call_graph_h::prune_unreachable,
    ir_symbol_model_h::{
        GSM_READONLY, SBM_INTERNAL, SBM_WEAK, SF_OBJECT_ROOT, SF_REPLACEABLE, SR_ENTRY, SR_INIT,
        SV_HIDDEN, SV_INTERNAL,
    },
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_program_h::{
        FunctionBody, NonlocalFunction, Program, Symbol, SymbolKind, is_function_kind,
        is_global_kind,
    },
    lowir_types_h::{ExceptionAbi, GlobalInit, Opcode, ValueKind},
    machine_global_data_h::{global_is_zero, global_size, write_global},
    optimizer_h::OptimizerStats,
    target_model_h::Target,
    wasm_bytes_h::Bytes,
    wasm_encoder_h::encode_function,
    wasm_exceptions_h::{ExceptionPlan, prepare_exception_plan, prepare_exception_runtime},
    wasm_mir_h::{
        Error, ErrorKind, Function, Op, Relocation, RelocationKind, ValueType, WasmError,
        cleanup_locals,
    },
    wasm_module_h::{Module, Signature, dump_function, dump_module, prepare_module},
    wasm_nonlocal_jumps_h::append_nonlocal_objects,
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{
        Object, ObjectData, ObjectExport, ObjectGlobal, ObjectGroup, ObjectSymbol, ObjectTag,
    },
    wasm_object_h::{
        adapt_wasi_entry, append_object_aliases, append_startup_functions, write_assembly_body,
    },
    wasm_selector_h::Selector,
    wasm_source_assembly_h::{SourceAssembly, prepare_source_assembly},
    wasm_validation_h::validate_function,
};
use crate::compat::{byte_string::ByteString, vector};
use std::ffi::CStr;

fn set_object_features(
    object: &mut Object,
    module: &Module,
    uses_simd: bool,
    uses_tail_calls: bool,
) -> Result<(), Error> {
    {
        // Materialize the initializer-list strings before vector copy assignment.
        let mutable_globals = ByteString::from_bytes(b"mutable-globals")?;
        let sign_ext = ByteString::from_bytes(b"sign-ext")?;
        let bulk_memory = ByteString::from_bytes(b"bulk-memory")?;
        let nontrapping_fptoint = ByteString::from_bytes(b"nontrapping-fptoint")?;
        let reference_types = ByteString::from_bytes(b"reference-types")?;
        let features = [
            &mutable_globals,
            &sign_ext,
            &bulk_memory,
            &nontrapping_fptoint,
            &reference_types,
        ];
        if features.len() > object.features.capacity() {
            let mut replacement = Vec::new();
            vector::reserve_move(&mut replacement, features.len())?;
            for feature in features {
                replacement.push((b'+', ByteString::from_bytes(feature.as_bytes())?));
            }
            object.features = replacement;
        } else {
            let previous = object.features.len().min(features.len());
            for (destination, feature) in object.features[..previous].iter_mut().zip(features) {
                destination.0 = b'+';
                destination.1.assign(feature.as_bytes())?;
            }
            let copied = (|| -> Result<(), Error> {
                for feature in &features[previous..] {
                    object
                        .features
                        .push((b'+', ByteString::from_bytes(feature.as_bytes())?));
                }
                Ok(())
            })();
            object.features.truncate(if copied.is_ok() {
                features.len()
            } else {
                previous
            });
            copied?;
        }
    }
    if uses_simd {
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"simd128")?),
        )?;
    }
    if uses_tail_calls {
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"tail-call")?),
        )?;
    }
    if module.wide_addresses() {
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"memory64")?),
        )?;
    }
    if module.atomics {
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"atomics")?),
        )?;
    }
    if !module.tag_types.is_empty() {
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"exception-handling")?),
        )?;
        vector::push(
            &mut object.features,
            (b'+', ByteString::from_bytes(b"multivalue")?),
        )?;
    }
    Ok(())
}

fn flags(symbol: &Symbol) -> u32 {
    if symbol.metadata.facts.binding == SBM_INTERNAL {
        2
    } else if symbol.metadata.facts.binding == SBM_WEAK {
        1
    } else {
        0
    }
}

fn relocate_symbols(
    relocations: &mut [Relocation],
    symbols: &[u32],
    uses_table: &mut bool,
) -> Result<(), Error> {
    for relocation in relocations {
        if relocation.kind != RelocationKind::TypeIndex {
            *uses_table = *uses_table
                || relocation.kind == RelocationKind::TableIndex
                || relocation.kind == RelocationKind::TableIndexI32
                || relocation.kind == RelocationKind::TableIndex64
                || relocation.kind == RelocationKind::TableIndexI64
                || relocation.kind == RelocationKind::TableIndexRelative
                || relocation.kind == RelocationKind::TableNumber;
            if relocation.index as usize >= symbols.len()
                || symbols[relocation.index as usize] == kNoId
            {
                return Err(WasmError::from_literal(
                    b"Wasm relocation refers to a symbol without an object identity",
                )?
                .into());
            }
            relocation.index = symbols[relocation.index as usize];
        }
    }
    Ok(())
}

fn imported_symbol(kind: u8, index: u32, name: &[u8]) -> Result<ObjectSymbol, Error> {
    let defaults = ObjectSymbol::default();
    let mut symbol = ObjectSymbol {
        kind,
        flags: 0x10,
        index,
        ..defaults
    };
    symbol.name.assign(name)?;
    Ok(symbol)
}

fn mark_instruction_symbols(body: &FunctionBody, inst: &Instruction, used: &mut [u8]) {
    let mut mark = |value: Value| {
        if value.kind == ValueKind::Symbol {
            used[value.index as usize] = 1;
        }
    };
    for value in inst.ops {
        mark(value);
    }
    for j in 0..inst.extra_count {
        mark(body.operands[inst.extra_first.wrapping_add(j) as usize]);
    }
}

struct SignatureFixup {
    block: usize,
    inst: u32,
    function: usize,
    signature: u32,
}

// Scan with one body borrow at a time. A forward call stops just before the
// signature write so the function table is free to mutate. Its operands are
// marked only afterward, as on the original path.
fn mark_body_symbols(
    program: &Program,
    body: &FunctionBody,
    used: &mut [u8],
    start: usize,
    mut next: Option<u32>,
) -> Option<SignatureFixup> {
    for (block, &id) in body.layout.iter().enumerate().skip(start) {
        let mut i = next
            .take()
            .unwrap_or_else(|| body.blocks[id as usize].first);
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Symbol) {
                let callee = &program.symbols[inst.ops[0].index as usize];
                if callee.kind == SymbolKind::FunctionDeclaration
                    && program.functions[callee.detail as usize].signature == kNoId
                    && let Some(boundary) = program.call_signature(inst)
                {
                    return Some(SignatureFixup {
                        block,
                        inst: i,
                        function: callee.detail as usize,
                        // The C++ subtracts the array base.
                        signature: program
                            .signatures
                            .element_offset(boundary)
                            .expect("call signature of this program")
                            as u32,
                    });
                }
            }
            mark_instruction_symbols(body, inst, used);
            i = inst.next;
        }
    }
    None
}

fn discard_unused_declarations(program: &mut Program, discard_external: bool) -> Result<(), Error> {
    let mut any = discard_external;
    for &id in &program.order {
        let s = &program.symbols[id as usize];
        any = any
            || (s.metadata.facts.binding == SBM_INTERNAL
                && (s.kind == SymbolKind::FunctionDeclaration
                    || s.kind == SymbolKind::GlobalDeclaration))
            || (s.kind == SymbolKind::FunctionDeclaration
                && program.functions[s.detail as usize].signature == kNoId);
    }
    if !any {
        return Ok(());
    }
    let mut used = Vec::new();
    vector::resize(&mut used, program.symbols.len(), 0u8)?;
    for &id in &program.order {
        let s = &program.symbols[id as usize];
        if s.kind == SymbolKind::FunctionDefinition {
            let definition = s.detail as usize;
            fn body_at(program: &Program, definition: usize) -> &FunctionBody {
                program.functions[definition]
                    .body
                    .get()
                    .expect("Wasm symbol scan requires a function definition")
            }
            let mut body = body_at(program, definition);
            let mut block = 0;
            let mut next = None;
            while let Some(fixup) = mark_body_symbols(program, body, &mut used, block, next) {
                program.functions[fixup.function].signature = fixup.signature;
                body = body_at(program, definition);
                let inst = &body.instructions[fixup.inst as usize];
                mark_instruction_symbols(body, inst, &mut used);
                block = fixup.block;
                next = Some(inst.next);
            }
        }
        if s.kind == SymbolKind::GlobalDefinition {
            let global = &program.globals[s.detail as usize];
            if global.init == GlobalInit::Address {
                used[global.address as usize] = 1;
            }
            let mut j = 0;
            while global.init == GlobalInit::Data && j < global.item_count {
                let item = &program.data_items[global.first_item.wrapping_add(j) as usize];
                if item.has_address() {
                    used[item.address as usize] = 1;
                }
                j += 1;
            }
        }
    }
    for alias in &program.aliases {
        used[alias.target as usize] = 1;
    }
    for binding in &program.function_bindings {
        used[binding.symbol as usize] = 1;
    }
    let mut count = 0;
    for i in 0..program.order.len() {
        let id = program.order[i];
        let s = &program.symbols[id as usize];
        if s.kind == SymbolKind::FunctionDeclaration
            && program.functions[s.detail as usize].signature == kNoId
            && used[id as usize] == 0
        {
            continue;
        }
        if used[id as usize] != 0
            || (!discard_external && s.metadata.facts.binding != SBM_INTERNAL)
            || (s.kind != SymbolKind::FunctionDeclaration
                && s.kind != SymbolKind::GlobalDeclaration)
        {
            program.order[count] = id;
            count += 1;
        }
    }
    program.order.truncate(count);
    Ok(())
}

fn bind_object_aliases(
    program: &Program,
    identities: &[u32],
    symbols: &mut [u32],
    groups: &mut [u32],
    object: &mut Object,
) {
    for &id in &program.order {
        let canonical = identities[id as usize];
        if canonical == kNoId || canonical == id {
            continue;
        }
        symbols[id as usize] = symbols[canonical as usize];
        groups[id as usize] = groups[canonical as usize];
        if program.symbols[id as usize].metadata.facts.flags & SF_OBJECT_ROOT.0 != 0 {
            object.symbols[symbols[id as usize] as usize].flags |= 0x80;
        }
    }
}

#[derive(Default)]
struct CodeFeatures {
    simd: bool,
    tail_calls: bool,
    table: bool,
}

fn emit_object_functions(
    program: &Program,
    options: &Options,
    module: &Module<'_>,
    object: &mut Object,
    dump: &mut ByteString,
    groups: &[u32],
    symbols: &mut Vec<u32>,
) -> Result<CodeFeatures, Error> {
    let minimize_size = options
        .optimizer
        .is_some_and(|options| options.minimize_size);
    let mut features = CodeFeatures::default();
    for ty in &module.signatures {
        for &value in &ty.parameters {
            features.simd = features.simd || value == ValueType::V128;
        }
        for &value in &ty.results {
            features.simd = features.simd || value == ValueType::V128;
        }
    }
    for &id in &module.definitions {
        let mut exceptions = ExceptionPlan::default();
        if module.exception_regions {
            prepare_exception_plan(
                program,
                id,
                object,
                symbols,
                groups[id as usize],
                &mut exceptions,
            )?;
        }
        let mut function = Function::default();
        Selector::new(
            program,
            module,
            id,
            &mut function,
            Some(&exceptions),
            minimize_size,
        )
        .run()?;
        cleanup_locals(
            &mut function,
            options.optimization_level != 0,
            minimize_size,
        )?;
        for &local in &function.locals {
            features.simd = features.simd || local == ValueType::V128;
        }
        for inst in &function.instructions {
            features.simd = features.simd || (inst.op.0 >> 8) == 0xfd;
            features.tail_calls = features.tail_calls || inst.op == Op::ReturnCallIndirect;
        }
        let index = module.function_indices[id as usize] as usize;
        let destination = &mut object.functions[index];
        match validate_function(
            &function,
            &object.types[destination.r#type as usize],
            module,
        )
        .map_err(Error::into_kind)
        {
            Err(ErrorKind::Wasm(failure)) => {
                let name = program.spelling_cstr(program.symbols[id as usize].name);
                let mut message = ByteString::from_bytes(name.to_bytes())?;
                message.append(b": ")?;
                message.append(failure.0.what().to_bytes())?;
                return Err(WasmError::new(&message)?.into());
            }
            Err(other) => return Err(Error::throw(other)),
            Ok(()) => {}
        }
        if !options.machine_ir.is_empty() {
            dump_function(&function, program, id, dump)?;
        }
        if options.assembly_text {
            relocate_symbols(&mut function.relocations, symbols, &mut features.table)?;
            let mut output = std::mem::take(&mut object.assembly_bodies[index]);
            let result = write_assembly_body(&function, object, &mut output);
            object.assembly_bodies[index] = output;
            result?;
            continue;
        }
        let mut encoded = Bytes::default();
        encode_function(
            &function,
            &mut encoded,
            Some(&mut destination.code.relocations),
        )?;
        let mut body = Cursor::from_bytes(&encoded);
        body.u32()?;
        let prefix = body.position();
        destination.code.bytes = body.bytes()?;
        for relocation in &mut destination.code.relocations {
            relocation.offset = relocation.offset.wrapping_sub(prefix);
        }
        relocate_symbols(
            &mut destination.code.relocations,
            symbols,
            &mut features.table,
        )?;
    }
    Ok(features)
}

pub fn make_object(
    program: &mut Program,
    options: &Options,
    object: &mut Object,
    dump: &mut ByteString,
) -> Result<(), Error> {
    let mut module = Module::new()?;
    let mut assembly = SourceAssembly::default();
    if !program.assembly.is_null() && (options.target == Target::Wasm64 || options.assembly_text) {
        prepare_source_assembly(program, &mut assembly, options.assembly_text)?;
        module.source_assembly = Some(&assembly);
        for global in &assembly.globals {
            vector::push(&mut module.global_types, global.r#type)?;
            module.mutable_globals.push(global.mutable_value)?;
        }
    }
    if options.target == Target::Wasm64 && options.optimization_level != 0 {
        let mut reachability = OptimizerStats::default();
        // Wasm module assembly contributes typed globals and aliases.
        prune_unreachable(program, &mut reachability, true, false)?;
    }
    discard_unused_declarations(program, options.target == Target::Wasm64)?;
    module.relocatable = true;
    module.atomics = options.wasm_atomics;
    prepare_exception_runtime(program, &mut module)?;
    prepare_module(program, &mut module)?;
    if !options.machine_ir.is_empty() {
        dump_module(program, &module, dump)?;
    }
    object.table_count = 1;
    object.memory_count = 1;
    object.wide_addresses = module.wide_addresses();
    if module.signatures.len() > object.types.capacity() {
        let mut types = Vec::new();
        vector::reserve_move(&mut types, module.signatures.len())?;
        for source in &module.signatures {
            let mut destination = Signature::default();
            vector::assign_copy(&mut destination.parameters, &source.parameters)?;
            vector::assign_copy(&mut destination.results, &source.results)?;
            types.push(destination);
        }
        object.types = types;
    } else {
        let previous = object.types.len().min(module.signatures.len());
        for (destination, source) in object.types[..previous].iter_mut().zip(&module.signatures) {
            vector::assign_copy(&mut destination.parameters, &source.parameters)?;
            vector::assign_copy(&mut destination.results, &source.results)?;
        }
        let result = (|| -> Result<(), Error> {
            for source in &module.signatures[previous..] {
                let mut destination = Signature::default();
                vector::assign_copy(&mut destination.parameters, &source.parameters)?;
                vector::assign_copy(&mut destination.results, &source.results)?;
                object.types.push(destination);
            }
            Ok(())
        })();
        object.types.truncate(if result.is_ok() {
            module.signatures.len()
        } else {
            previous
        });
        result?;
    }
    vector::resize_default(&mut object.functions, module.definition_types.len())?;
    if options.assembly_text {
        vector::resize_default(&mut object.assembly_bodies, object.functions.len())?;
    }
    let mut code_labels = Vec::new();
    append_code_labels(program, &module, object, &mut code_labels)?;
    let mut symbols = Vec::new();
    module.assembly_global_symbol = (program.symbols.len() + 3 + module.tag_types.len()) as u32;
    vector::resize(
        &mut symbols,
        module.assembly_global_symbol as usize + assembly.globals.len(),
        kNoId,
    )?;
    let mut groups = Vec::new();
    vector::resize(&mut groups, program.symbols.len(), kNoId)?;
    let stack_low_object = append_program_symbols(
        program,
        &module,
        object,
        &code_labels,
        &mut symbols,
        &mut groups,
    )?;
    append_object_aliases(program, &module, object, &mut symbols, &mut groups)?;
    bind_object_aliases(
        program,
        &module.object_symbols,
        &mut symbols,
        &mut groups,
        object,
    );
    append_startup_functions(program, &symbols, object)?;
    for binding in &program.function_bindings {
        let symbol = &mut object.symbols[symbols[binding.symbol as usize] as usize];
        let function = &mut object.functions[symbol.index as usize];
        let spelling = |name| program.spelling_cstr(name).to_bytes();
        if binding.imported {
            if !function.imported {
                continue;
            }
            if symbol.flags & 0x40 != 0
                && (function.module.as_bytes() != spelling(binding.module)
                    || function.name.as_bytes() != spelling(binding.name))
            {
                return Err(WasmError::from_literal(
                    b"conflicting Wasm imports for one object function",
                )?
                .into());
            }
            function.module.assign(spelling(binding.module))?;
            function.name.assign(spelling(binding.name))?;
            symbol.flags |= 0x40;
        } else {
            if symbol.local() {
                symbol.flags = (symbol.flags & !3) | 4;
                let mut name = ByteString::from_bytes(b"__cppgm_export.")?;
                name.append(spelling(binding.name))?;
                symbol.name.move_assign(name);
                function.name.assign(symbol.name.as_bytes())?;
            }
            symbol.flags |= 0xa0;
            vector::push(
                &mut object.exports,
                ObjectExport {
                    name: ByteString::from_bytes(spelling(binding.name))?,
                    index: symbol.index,
                    kind: 0,
                },
            )?;
        }
    }
    symbols[module.stack_symbol as usize] = object.symbols.len() as u32;
    vector::push(
        &mut object.symbols,
        imported_symbol(2, 0, b"__stack_pointer")?,
    )?;
    let global = ObjectGlobal {
        module: ByteString::from_bytes(b"env")?,
        name: ByteString::from_bytes(b"__stack_pointer")?,
        r#type: module.address_type,
        mutable_value: true,
    };
    vector::push(&mut object.global_imports, global)?;
    for (i, global) in assembly.globals.iter().enumerate() {
        symbols[module.assembly_global_symbol as usize + i] = object.symbols.len() as u32;
        vector::push(
            &mut object.symbols,
            imported_symbol(2, i as u32 + 1, global.name.as_bytes())?,
        )?;
        let imported = ObjectGlobal {
            module: ByteString::from_bytes(b"env")?,
            name: ByteString::from_bytes(global.name.as_bytes())?,
            r#type: global.r#type,
            mutable_value: global.mutable_value,
        };
        vector::push(&mut object.global_imports, imported)?;
    }
    if stack_low_object != kNoId {
        symbols[module.stack_low_symbol as usize] = stack_low_object;
    } else if !module.wide_addresses() {
        symbols[module.stack_low_symbol as usize] = object.symbols.len() as u32;
        vector::push(&mut object.symbols, imported_symbol(1, 0, b"__stack_low")?)?;
    }
    symbols[module.table_symbol as usize] = object.symbols.len() as u32;
    vector::push(
        &mut object.symbols,
        imported_symbol(5, 0, b"__indirect_function_table")?,
    )?;
    if module.exception_regions {
        symbols[module.exception_tag_symbol as usize] = object.symbols.len() as u32;
        let cxx = module.exception_abi == ExceptionAbi::Cxx;
        let defaults = ObjectTag::default();
        let mut tag = ObjectTag {
            r#type: module.tag_types[0],
            ..defaults
        };
        tag.module.assign(b"env")?;
        tag.name.assign(if cxx {
            b"__cpp_exception"
        } else {
            b"__cppgm_opaque_exception"
        })?;
        tag.imported = cxx;
        let mut identity = imported_symbol(4, 0, tag.name.as_bytes())?;
        if !cxx {
            identity.flags = 1;
        }
        vector::push(&mut object.symbols, identity)?;
        vector::push(&mut object.tags, tag)?;
    }
    append_nonlocal_objects(&module, object, &mut symbols)?;
    if options.assembly_text && options.target == Target::Wasi {
        for &id in &program.order {
            if program.symbols[id as usize].metadata.facts.role == SR_ENTRY {
                adapt_wasi_entry(object, symbols[id as usize])?;
            }
        }
    }
    let code_features = emit_object_functions(
        program,
        options,
        &module,
        object,
        dump,
        &groups,
        &mut symbols,
    )?;
    let mut uses_table = code_features.table;
    for data in &mut object.data {
        relocate_symbols(&mut data.contents.relocations, &symbols, &mut uses_table)?;
    }
    if uses_table {
        object.symbols[symbols[module.table_symbol as usize] as usize].flags |= 0x80;
    }
    if !options.assembly_text && options.target == Target::Wasi {
        for &id in &program.order {
            if program.symbols[id as usize].metadata.facts.role == SR_ENTRY {
                adapt_wasi_entry(object, symbols[id as usize])?;
            }
        }
    }
    set_object_features(
        object,
        &module,
        code_features.simd,
        code_features.tail_calls,
    )
}

fn append_program_symbols(
    program: &Program,
    module: &Module<'_>,
    object: &mut Object,
    code_labels: &[(u32, u32)],
    symbols: &mut [u32],
    groups: &mut [u32],
) -> Result<u32, Error> {
    let stack_low_name = program.names().find_bytes(b"__stack_low");
    let mut stack_low_object = kNoId;
    for &id in &program.order {
        let id = id as usize;
        let source = &program.symbols[id];
        if !is_function_kind(source.kind) && !is_global_kind(source.kind) {
            continue;
        }
        if module.object_symbols[id] != id as u32 || module.alias_targets[id] != kNoId {
            continue;
        }
        let mut symbol = ObjectSymbol::default();
        let object_name = if source.metadata.object != 0 {
            source.metadata.object
        } else {
            source.name
        };
        let name = program.spelling_cstr(object_name);
        symbol.name.assign(name.to_bytes())?;
        symbol.flags = flags(source);
        if source.metadata.facts.flags & SF_OBJECT_ROOT.0 != 0 {
            symbol.flags |= 0x80;
        }
        if source.metadata.facts.role == SR_ENTRY {
            symbol.flags |= 0x20;
        }
        if is_function_kind(source.kind) {
            symbol.index = module.function_indices[id];
            let function = &mut object.functions[symbol.index as usize];
            function.r#type = module.definition_types[symbol.index as usize];
            function.name.assign(symbol.name.as_bytes())?;
            function.imported = source.kind == SymbolKind::FunctionDeclaration
                && module.nonlocal_function(id as u32) != NonlocalFunction::Longjmp;
            if source.kind == SymbolKind::FunctionDeclaration && !function.imported {
                symbol.flags = 1;
            }
            if function.imported {
                function.module.assign(b"env")?;
                symbol.flags |= 0x10;
            }
        } else {
            symbol.kind = 1;
            let code_label = !code_labels.is_empty() && code_labels[id].0 != kNoId;
            if code_label {
                symbol.index = code_labels[id].0;
                symbol.offset = code_labels[id].1;
                symbol.size = 1;
            } else if source.kind == SymbolKind::GlobalDeclaration {
                symbol.flags |= 0x10;
            } else {
                let mut data = ObjectData::default();
                let global = &program.globals[source.detail as usize];
                if source.metadata.section != 0 {
                    let section = program.spelling_cstr(source.metadata.section);
                    data.name.assign(section.to_bytes())?;
                } else if object.wide_addresses {
                    let prefix: &[u8] = if source.metadata.facts.storage == GSM_READONLY {
                        b".rodata."
                    } else if global_is_zero(program, global)? {
                        b".bss."
                    } else {
                        b".data."
                    };
                    data.name
                        .move_assign(ByteString::concat(prefix, symbol.name.as_bytes())?);
                } else {
                    data.name.assign(symbol.name.as_bytes())?;
                }
                let mut alignment = 1;
                symbol.size = global_size(program, global, &mut alignment) as u32;
                while 1u32 << data.alignment < alignment {
                    data.alignment += 1;
                }
                vector::resize(&mut data.contents.bytes.data, symbol.size as usize, 0)?;
                let mut fixups = Vec::new();
                write_global(
                    program,
                    global,
                    &mut data.contents.bytes.data,
                    0,
                    &mut fixups,
                )?;
                for fixup in &fixups {
                    let function = is_function_kind(program.symbols[fixup.target as usize].kind);
                    let kind = match (object.wide_addresses, function) {
                        (true, true) => RelocationKind::TableIndexI64,
                        (true, false) => RelocationKind::MemoryAddressI64,
                        (false, true) => RelocationKind::TableIndexI32,
                        (false, false) => RelocationKind::MemoryAddressI32,
                    };
                    vector::push(
                        &mut data.contents.relocations,
                        Relocation {
                            kind,
                            offset: fixup.offset as u32,
                            index: fixup.target,
                            addend: fixup.addend,
                        },
                    )?;
                }
                symbol.index = object.data.len() as u32;
                // Allocation failure must unwind fixups before destroying data.
                vector::reserve_one(&mut object.data)?;
                object.data.push(data);
            }
        }
        if matches!(source.metadata.facts.visibility, SV_HIDDEN | SV_INTERNAL) {
            symbol.flags |= 4;
        }
        if symbol.weak()
            && !symbol.undefined()
            && source.metadata.facts.flags & SF_REPLACEABLE.0 == 0
        {
            let mut group = ObjectGroup {
                name: ByteString::new(),
                members: Vec::new(),
            };
            group.name.assign(symbol.name.as_bytes())?;
            vector::push(
                &mut group.members,
                (u8::from(symbol.kind == 0), symbol.index),
            )?;
            groups[id] = object.groups.len() as u32;
            vector::push(&mut object.groups, group)?;
        }
        symbols[id] = object.symbols.len() as u32;
        if symbol.kind == 1 && !symbol.local() && object_name == stack_low_name {
            stack_low_object = symbols[id];
        }
        vector::push(&mut object.symbols, symbol)?;
        if source.metadata.facts.role == SR_INIT {
            vector::push(&mut object.initializers, (65535, symbols[id]))?;
        }
    }

    Ok(stack_low_object)
}

fn append_code_labels(
    program: &Program,
    module: &Module<'_>,
    object: &mut Object,
    code_labels: &mut Vec<(u32, u32)>,
) -> Result<(), Error> {
    for &id in &module.definitions {
        let symbol = &program.symbols[id as usize];
        let labels = &program.functions[symbol.detail as usize]
            .body
            .get()
            .expect("Wasm code labels require a function definition")
            .code_labels;
        if labels.is_empty() {
            continue;
        }
        if code_labels.is_empty() {
            vector::resize(code_labels, program.symbols.len(), (kNoId, 0))?;
        }
        let segment = object.data.len() as u32;
        let mut tokens = ObjectData::default();
        let name = program.spelling_cstr(symbol.name);
        let mut label_name = ByteString::from_bytes(name.to_bytes())?;
        label_name.append(b".code_labels")?;
        tokens.name.move_assign(label_name);
        vector::resize(&mut tokens.contents.bytes.data, labels.len(), 0)?;
        vector::push(&mut object.data, tokens)?;
        for (i, label) in labels.iter().enumerate() {
            code_labels[label.symbol as usize] = (segment, i as u32);
        }
    }

    Ok(())
}
