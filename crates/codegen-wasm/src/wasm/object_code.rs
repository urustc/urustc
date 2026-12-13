//! Translation of dev/src/wasm/object_code.cpp.

use super::{
    lowir_instruction_h::kNoId,
    machine_model_h::Range,
    wasm_mir_h::{
        CatchKind, Error, ErrorKind, Function, Immediate, Instruction, Op, RelocationKind,
        ValueType, WasmError, immediate_form, spelling_value_type,
    },
    wasm_module_h::{Module, Signature},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectChunk},
    wasm_object_reader_h::validate_constant_function,
    wasm_validation_h::validate_function,
};
use crate::compat::{byte_string::ByteString, decimal, ordered_map::OrderedMap, vector};
use std::cmp::Ordering;

fn compatible(actual: RelocationKind, expected: RelocationKind) -> bool {
    if expected == RelocationKind::MemoryAddressSigned {
        return actual == expected
            || matches!(
                actual,
                RelocationKind::TableIndex
                    | RelocationKind::MemoryAddressRelative
                    | RelocationKind::TableIndexRelative
            );
    }
    actual == expected
}

#[derive(Clone, Copy)]
struct CodeField {
    kind: RelocationKind,
    operand: u32,
}

// std::pair orders by module first and destroys the name first.
#[derive(Eq, PartialEq)]
struct GlobalImportKey {
    name: ByteString,
    module: ByteString,
}

impl Ord for GlobalImportKey {
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.module, &self.name).cmp(&(&other.module, &other.name))
    }
}

impl PartialOrd for GlobalImportKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn global_indices(object: &Object) -> Result<Vec<u32>, Error> {
    let mut imports = OrderedMap::new();
    for (i, global) in object.global_imports.iter().enumerate() {
        let key = GlobalImportKey {
            module: ByteString::from_bytes(global.module.as_bytes())?,
            name: ByteString::from_bytes(global.name.as_bytes())?,
        };
        imports.emplace_owned(key, i as u32)?;
    }
    let mut indices = Vec::new();
    vector::assign(&mut indices, object.symbols.len(), kNoId)?;
    for (i, symbol) in object.symbols.iter().enumerate() {
        if symbol.kind == 2 {
            indices[i] = symbol.index;
        } else if symbol.kind <= 1 {
            let found = {
                let key = GlobalImportKey {
                    module: ByteString::from_bytes(if symbol.kind == 0 {
                        b"GOT.func"
                    } else {
                        b"GOT.mem"
                    })?,
                    name: ByteString::from_bytes(symbol.name.as_bytes())?,
                };
                imports.find(&key)
            };
            if let Some(found) = found {
                indices[i] = found;
            }
        }
    }
    Ok(indices)
}

pub fn decode_object_chunk(
    chunk: &ObjectChunk,
    signature: &Signature,
    object: &Object,
    globals: &[u32],
    function: &mut Function,
    expression: bool,
    declaration: bool,
) -> Result<(), Error> {
    let mut input = Cursor::from_bytes(&chunk.bytes);
    vector::assign_copy(&mut function.locals, &signature.parameters)?;
    function.parameter_count = function.locals.len() as u32;
    let groups = if expression { 0 } else { input.u32()? };
    for _ in 0..groups {
        let count = input.u32()? as usize;
        let ty = ValueType(input.byte()?);
        let length = function.locals.len();
        if ty == ValueType::Void
            || spelling_value_type(ty).is_empty()
            || length > 1_000_000
            || count > 1_000_000 - length
        {
            return Err(
                WasmError::from_literal(b"invalid or excessive Wasm local declarations")?.into(),
            );
        }
        vector::resize(&mut function.locals, length + count, ty)?;
    }
    // Each immediate is visited once in increasing byte-offset order.
    let mut fields = Vec::new();
    vector::reserve(&mut fields, chunk.relocations.len())?;
    while !input.empty() {
        let mut opcode = u32::from(input.byte()?);
        if matches!(opcode, 0xfc..=0xfe) {
            let suffix = input.u32()?;
            if suffix > 255 {
                return Err(WasmError::from_literal(b"unsupported Wasm extended opcode")?.into());
            }
            opcode = (opcode << 8) | suffix;
        }
        let op = Op(opcode as u16);
        if (opcode >> 8) == 0xfe {
            let atomic = (b'+', ByteString::from_bytes(b"atomics")?);
            if !object.features.contains(&atomic) {
                return Err(WasmError::from_literal(
                    b"Wasm atomic instructions require the atomics target feature",
                )?
                .into());
            }
        }
        let form = immediate_form(op);
        if form == Immediate::Invalid {
            let mut message = decimal::unsigned(u64::from(opcode))?;
            message.insert_prefix(b"unsupported opcode ")?;
            message.append(b" in Wasm object function")?;
            return Err(WasmError::new(&message)?.into());
        }
        let first = function.operands.len() as u32;
        if form == Immediate::TryTable {
            let offset = input.position();
            let ty = input.signed_leb(33)?;
            vector::push(&mut function.operands, ty as u64)?;
            if ty >= 0 {
                vector::push(
                    &mut fields,
                    (
                        offset,
                        CodeField {
                            kind: RelocationKind::TypeIndex,
                            operand: first,
                        },
                    ),
                )?;
            }
            let catches = input.u32()?;
            vector::push(&mut function.operands, u64::from(catches))?;
            for _ in 0..catches {
                let kind = input.byte()?;
                if kind > CatchKind::AllRef.0 {
                    return Err(
                        WasmError::from_literal(b"invalid Wasm try_table catch kind")?.into(),
                    );
                }
                vector::push(&mut function.operands, u64::from(kind))?;
                if kind <= CatchKind::TagRef.0 {
                    let field = input.position();
                    let operand = function.operands.len() as u32;
                    vector::push(&mut function.operands, u64::from(input.u32()?))?;
                    vector::push(
                        &mut fields,
                        (
                            field,
                            CodeField {
                                kind: RelocationKind::TagIndex,
                                operand,
                            },
                        ),
                    )?;
                }
                vector::push(&mut function.operands, u64::from(input.u32()?))?;
            }
            let count = (function.operands.len() as u32).wrapping_sub(first);
            vector::push(
                &mut function.instructions,
                Instruction {
                    op,
                    operands: Range { first, count },
                    location: 0,
                },
            )?;
            continue;
        }
        let count = match form {
            Immediate::Bytes16 | Immediate::Shuffle => 16,
            Immediate::MemoryLane => 3,
            Immediate::None => 0,
            Immediate::Indices | Immediate::Memory => 2,
            Immediate::Table => input.u32()?.wrapping_add(1),
            Immediate::Types => input.u32()?,
            _ => 1,
        };
        if form == Immediate::Table && count == 0 {
            return Err(WasmError::from_literal(b"Wasm branch table count overflow")?.into());
        }
        if form == Immediate::Types && count != 1 {
            return Err(
                WasmError::from_literal(b"Wasm typed select requires exactly one type")?.into(),
            );
        }
        for i in 0..count {
            let offset = input.position();
            let mut value = 0;
            if form == Immediate::Signed {
                value = input.signed_leb(if op == Op::I64Const {
                    64
                } else if op == Op::RefNull {
                    33
                } else {
                    32
                })? as u64;
            } else if matches!(form, Immediate::Float32 | Immediate::Float64) {
                for byte in 0..if form == Immediate::Float32 { 4 } else { 8 } {
                    value |= u64::from(input.byte()?) << (byte * 8);
                }
            } else if form == Immediate::BlockType {
                value = input.signed_leb(33)? as u64;
            } else if matches!(
                form,
                Immediate::Types
                    | Immediate::Bytes16
                    | Immediate::Shuffle
                    | Immediate::Lane
                    | Immediate::Byte
            ) || (form == Immediate::MemoryLane && i == 2)
            {
                value = u64::from(input.byte()?);
            } else {
                value = u64::from(input.u32()?);
            }
            let operand = function.operands.len() as u32;
            vector::push(&mut function.operands, value)?;
            let mut field = |kind| vector::push(&mut fields, (offset, CodeField { kind, operand }));
            if op == Op::I32Const {
                field(RelocationKind::MemoryAddressSigned)?;
            } else if matches!(form, Immediate::Memory | Immediate::MemoryLane) && i == 1 {
                field(RelocationKind::MemoryAddress)?;
            } else if matches!(op, Op::Call | Op::RefFunc) {
                field(RelocationKind::FunctionIndex)?;
            } else if matches!(op, Op::GlobalGet | Op::GlobalSet) {
                field(RelocationKind::GlobalIndex)?;
            } else if op == Op::Throw {
                field(RelocationKind::TagIndex)?;
            } else if matches!(
                op,
                Op::TableGet
                    | Op::TableSet
                    | Op::TableGrow
                    | Op::TableSize
                    | Op::TableFill
                    | Op::TableCopy
            ) {
                field(RelocationKind::TableNumber)?;
            } else if op == Op::CallIndirect || op == Op::ReturnCallIndirect {
                field(if i == 0 {
                    RelocationKind::TypeIndex
                } else {
                    RelocationKind::TableNumber
                })?;
            } else if form == Immediate::BlockType && value as i64 >= 0 {
                field(RelocationKind::TypeIndex)?;
            }
        }
        vector::push(
            &mut function.instructions,
            Instruction {
                op,
                operands: Range { first, count },
                location: 0,
            },
        )?;
    }
    resolve_code_relocations(chunk, object, globals, function, declaration, &mut fields)
}

fn resolve_code_relocations(
    chunk: &ObjectChunk,
    object: &Object,
    globals: &[u32],
    function: &mut Function,
    declaration: bool,
    fields: &mut [(u32, CodeField)],
) -> Result<(), Error> {
    for relocation in &chunk.relocations {
        let mut first = 0;
        let mut count = fields.len();
        while count != 0 {
            let step = count / 2;
            let middle = first + step;
            if fields[middle].0 < relocation.offset {
                first = middle + 1;
                count -= step + 1;
            } else {
                count = step;
            }
        }
        if first == fields.len()
            || fields[first].0 != relocation.offset
            || fields[first].1.operand == kNoId
            || !compatible(relocation.kind, fields[first].1.kind)
        {
            return Err(WasmError::from_literal(
                b"Wasm code relocation does not match an instruction operand",
            )?
            .into());
        }
        let found = &mut fields[first];
        let operand = &mut function.operands[found.1.operand as usize];
        if relocation.kind == RelocationKind::TypeIndex {
            *operand = u64::from(relocation.index);
        } else if relocation.kind == RelocationKind::FunctionIndex {
            *operand = u64::from(object.symbols[relocation.index as usize].index);
        } else if relocation.kind == RelocationKind::GlobalIndex {
            *operand = u64::from(globals[relocation.index as usize]);
            if *operand == u64::from(kNoId) {
                return Err(WasmError::from_literal(
                    b"Wasm global relocation has no typed global",
                )?
                .into());
            }
        } else if relocation.kind == RelocationKind::TableNumber {
            *operand = 0;
        } else if relocation.kind == RelocationKind::TagIndex {
            *operand = u64::from(object.symbols[relocation.index as usize].index);
        }
        found.1.operand = kNoId;
    }
    for (_, field) in fields.iter() {
        if !declaration
            && field.operand != kNoId
            && matches!(
                field.kind,
                RelocationKind::FunctionIndex
                    | RelocationKind::TypeIndex
                    | RelocationKind::GlobalIndex
                    | RelocationKind::TagIndex
            )
        {
            return Err(
                WasmError::from_literal(b"Wasm object index operand lacks a relocation")?.into(),
            );
        }
    }
    Ok(())
}

pub fn validate_object_code(object: &Object) -> Result<(), Error> {
    let globals = global_indices(object)?;
    let mut module = Module::new()?;
    let mut signatures = Vec::new();
    vector::reserve_move(&mut signatures, object.types.len())?;
    for ty in &object.types {
        let mut signature = Signature::default();
        vector::assign_copy(&mut signature.parameters, &ty.parameters)?;
        vector::assign_copy(&mut signature.results, &ty.results)?;
        vector::push(&mut signatures, signature)?;
    }
    module.signatures = signatures;
    module.memory_count = object.memory_count;
    module.table_count = object.table_count;
    vector::assign_copy(&mut module.declared_functions, &object.declared_functions)?;
    vector::resize(&mut module.declared_functions, object.functions.len(), 0)?;
    for entry in &object.exports {
        if entry.kind == 0 {
            module.declared_functions[entry.index as usize] = 1;
        }
    }
    module.global_types.clear();
    module.mutable_globals.clear();
    for global in &object.global_imports {
        vector::push(&mut module.global_types, global.r#type)?;
        module.mutable_globals.push(global.mutable_value)?;
    }
    for global in &object.global_definitions {
        vector::push(&mut module.global_types, global.r#type)?;
        module.mutable_globals.push(global.mutable_value)?;
    }
    for function in &object.functions {
        vector::push(&mut module.definition_types, function.r#type)?;
    }
    for tag in &object.tags {
        vector::push(&mut module.tag_types, tag.r#type)?;
    }
    let mut expressions = Vec::new();
    let decode_expression = |expressions: &mut Vec<Function>,
                             module: &mut Module,
                             chunk,
                             ty,
                             declaration|
     -> Result<(), Error> {
        vector::push(expressions, Function::default())?;
        let function = expressions.last_mut().unwrap();
        let mut signature = Signature::default();
        vector::assign(&mut signature.results, 1, ty)?;
        decode_object_chunk(
            chunk,
            &signature,
            object,
            &globals,
            function,
            true,
            declaration,
        )?;
        drop(signature);
        for inst in &function.instructions {
            if inst.op == Op::RefFunc {
                let index = function.operands[inst.operands.first as usize];
                if index >= module.declared_functions.len() as u64 {
                    return Err(
                        WasmError::from_literal(b"invalid constant function reference")?.into(),
                    );
                }
                module.declared_functions[index as usize] = 1;
            }
        }
        Ok(())
    };
    for global in &object.global_definitions {
        decode_expression(
            &mut expressions,
            &mut module,
            &global.initializer,
            global.r#type,
            false,
        )?;
    }
    for element in &object.elements {
        for value in &element.values {
            decode_expression(&mut expressions, &mut module, value, element.r#type, true)?;
            let function = expressions.last().unwrap();
            if !element.declaration
                && (function.instructions.len() != 2 || function.instructions[0].op != Op::RefFunc)
            {
                return Err(WasmError::from_literal(
                    b"independent Wasm table initialization is outside the static object convention",
                )?.into());
            }
        }
    }
    let mut expression = 0u32;
    for global in &object.global_definitions {
        validate_constant_function(
            &expressions[expression as usize],
            global.r#type,
            (object.global_imports.len() as u32).wrapping_add(expression),
            &module,
        )?;
        expression = expression.wrapping_add(1);
    }
    for element in &object.elements {
        for _ in &element.values {
            let current = expression;
            expression = expression.wrapping_add(1);
            validate_constant_function(
                &expressions[current as usize],
                element.r#type,
                module.global_types.len() as u32,
                &module,
            )?;
        }
    }
    for source in &object.functions {
        if !source.imported {
            let mut function = Function::default();
            let ty = &object.types[source.r#type as usize];
            let result = (|| {
                decode_object_chunk(
                    &source.code,
                    ty,
                    object,
                    &globals,
                    &mut function,
                    false,
                    false,
                )?;
                validate_function(&function, ty, &module)
            })();
            match result.map_err(Error::into_kind) {
                Err(ErrorKind::Wasm(failure)) => {
                    let mut message = ByteString::concat(object.path.as_bytes(), b" (")?;
                    message.append(source.name.as_bytes())?;
                    message.append(b"): ")?;
                    message.append(failure.0.what().to_bytes())?;
                    return Err(WasmError::new(&message)?.into());
                }
                Err(other) => return Err(Error::throw(other)),
                Ok(()) => {}
            }
        }
    }
    Ok(())
}
