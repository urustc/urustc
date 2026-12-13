//! Translation of dev/src/wasm/assembly_object.cpp.

use super::{
    lowir_instruction_h::kNoId,
    wasm_assembly_parser_h::{Kind, Parser},
    wasm_bytes_h::Bytes,
    wasm_encoder_h::{encode_expression, encode_function},
    wasm_mir_h::{Error, Function, Op, RelocationKind, ValueType, WasmError},
    wasm_module_h::{Module, Signature},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectFunction, ObjectGlobal, ObjectGlobalDefinition},
    wasm_validation_h::validate_function,
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};
use std::ffi::CStr;

impl Parser<'_, '_> {
    pub(super) fn emit(&mut self, object: &mut Object) -> Result<(), Error> {
        let mut module = Module::new()?;
        module.relocatable = true;
        module.address_type = if self.wide_addresses {
            ValueType::I64
        } else {
            ValueType::I32
        };
        object.wide_addresses = self.wide_addresses;
        module.memory_count = u32::from(self.memory);
        module.table_count = 0;
        module.global_types.clear();
        module.mutable_globals.clear();
        let mut indices = Vec::new();
        vector::assign(&mut indices, self.symbols.len(), kNoId)?;
        vector::resize_default(&mut object.symbols, self.symbols.len())?;
        for id in 0..self.symbols.len() {
            let source = &mut self.symbols[id];
            let identity = &mut object.symbols[id];
            let spelling = self.names.spelling_cstr(source.name);
            identity.name.assign(spelling.to_bytes())?;
            identity.flags = if source.defined {
                source.flags
            } else {
                (source.flags & !2) | 0x10
            };
            identity.kind = if source.kind == Kind::Function {
                0
            } else if source.kind == Kind::Global {
                2
            } else {
                1
            };
            if source.kind == Kind::Unknown {
                source.kind = Kind::Data;
            }
            if source.kind == Kind::Data && source.defined {
                identity.index = source.detail;
                identity.offset = source.offset;
                identity.size = source.size;
            }
        }
        let copy_signature = |source: &Signature| -> Result<Signature, BadAlloc> {
            let mut signature = Signature::default();
            vector::assign_copy(&mut signature.parameters, &source.parameters)?;
            vector::assign_copy(&mut signature.results, &source.results)?;
            Ok(signature)
        };
        // Keep parse-time symbol IDs and assign each Wasm index space with
        // imports before definitions.
        for definitions in [false, true] {
            for function in &self.functions {
                let id = function.symbol as usize;
                if !function.typed {
                    return Err(WasmError::new(&ByteString::concat(
                        b"Wasm assembly function requires .functype: ",
                        object.symbols[id].name.as_bytes(),
                    )?)?
                    .into());
                }
                if self.symbols[id].defined != definitions {
                    continue;
                }
                let found = match object.types.iter().position(|ty| *ty == function.signature) {
                    Some(index) => index,
                    None => {
                        vector::push_with(&mut object.types, || {
                            copy_signature(&function.signature)
                        })?;
                        object.types.len() - 1
                    }
                };
                let defaults = ObjectFunction::default();
                let mut output = ObjectFunction {
                    r#type: found as u32,
                    imported: !definitions,
                    ..defaults
                };
                output.name.assign(object.symbols[id].name.as_bytes())?;
                if definitions && (function.explicit_module || function.explicit_name) {
                    return Err(WasmError::new(&ByteString::concat(
                        b"Wasm assembly import names a defined function: ",
                        output.name.as_bytes(),
                    )?)?
                    .into());
                }
                if output.imported {
                    let module = ByteString::from_bytes(if function.explicit_module {
                        function.import_module.as_bytes()
                    } else {
                        b"env"
                    })?;
                    output.module.move_assign(module);
                    if function.explicit_name {
                        output.name.assign(function.import_name.as_bytes())?;
                    }
                    if function.explicit_module || function.explicit_name {
                        object.symbols[id].flags |= 0x40;
                    }
                }
                indices[id] = object.functions.len() as u32;
                object.symbols[id].index = indices[id];
                vector::push(&mut module.definition_types, output.r#type)?;
                vector::push(&mut object.functions, output)?;
            }
            for global in &self.globals {
                let id = global.symbol as usize;
                if !global.typed {
                    return Err(WasmError::new(&ByteString::concat(
                        b"Wasm assembly global requires .globaltype: ",
                        object.symbols[id].name.as_bytes(),
                    )?)?
                    .into());
                }
                if self.symbols[id].defined != definitions {
                    continue;
                }
                indices[id] = module.global_types.len() as u32;
                object.symbols[id].index = indices[id];
                vector::push(&mut module.global_types, global.r#type)?;
                module.mutable_globals.push(global.mutable_value)?;
                if !definitions {
                    let module = ByteString::from_bytes(b"env")?;
                    let name = ByteString::from_bytes(object.symbols[id].name.as_bytes())?;
                    vector::push(
                        &mut object.global_imports,
                        ObjectGlobal {
                            mutable_value: global.mutable_value,
                            r#type: global.r#type,
                            name,
                            module,
                        },
                    )?;
                } else {
                    let mut output = ObjectGlobalDefinition {
                        initializer: Default::default(),
                        r#type: global.r#type,
                        mutable_value: global.mutable_value,
                    };
                    let mut initializer = Function::default();
                    let zero = if global.r#type == ValueType::I32 {
                        Op::I32Const
                    } else if global.r#type == ValueType::I64 {
                        Op::I64Const
                    } else if global.r#type == ValueType::F32 {
                        Op::F32Const
                    } else {
                        Op::F64Const
                    };
                    if !matches!(
                        global.r#type,
                        ValueType::I32 | ValueType::I64 | ValueType::F32 | ValueType::F64
                    ) {
                        return Err(WasmError::from_literal(
                            b"unsupported Wasm assembly global initializer type",
                        )?
                        .into());
                    }
                    initializer.emit(zero, &[0])?;
                    initializer.emit(Op::End, &[])?;
                    encode_expression(&initializer, &mut output.initializer.bytes)?;
                    vector::push(&mut object.global_definitions, output)?;
                }
            }
        }
        // Copy assignment into the fresh module allocates the full type range
        // before individually copying the signature vectors.
        vector::reserve_move(&mut module.signatures, object.types.len())?;
        for signature in &object.types {
            module.signatures.push(copy_signature(signature)?);
        }
        for record in &mut self.functions {
            if !self.symbols[record.symbol as usize].defined {
                continue;
            }
            let body = &mut record.body;
            vector::insert_copy(&mut body.locals, &record.signature.parameters)?;
            body.locals.rotate_right(record.signature.parameters.len());
            for relocation in &mut body.relocations {
                let target = relocation.index as usize;
                if relocation.kind == RelocationKind::GlobalIndex
                    || relocation.kind == RelocationKind::FunctionIndex
                {
                    body.operands[relocation.offset as usize] = u64::from(indices[target]);
                } else if self.symbols[target].kind == Kind::Global {
                    return Err(WasmError::from_literal(
                        b"Wasm global has no linear-memory address",
                    )?
                    .into());
                } else if self.symbols[target].kind == Kind::Function {
                    if relocation.addend != 0 {
                        return Err(WasmError::from_literal(
                            b"a Wasm function address cannot have an addend",
                        )?
                        .into());
                    }
                    relocation.kind = if self.wide_addresses {
                        RelocationKind::TableIndex64
                    } else {
                        RelocationKind::TableIndex
                    };
                }
            }
            validate_function(body, &record.signature, &module)?;
            let output = &mut object.functions[indices[record.symbol as usize] as usize].code;
            let mut encoded = Bytes::default();
            encode_function(body, &mut encoded, Some(&mut output.relocations))?;
            let mut cursor = Cursor::from_bytes(&encoded);
            cursor.u32()?;
            let prefix = cursor.position();
            output.bytes = cursor.bytes()?;
            for relocation in &mut output.relocations {
                relocation.offset = relocation.offset.wrapping_sub(prefix);
            }
        }
        self.finish_assembly_object(object, &module)
    }

    fn finish_assembly_object(
        &mut self,
        object: &mut Object,
        module: &Module<'_>,
    ) -> Result<(), Error> {
        for &initializer in &self.initializers {
            let source = &self.symbols[initializer.1 as usize];
            if !source.defined
                || !self.functions[source.detail as usize]
                    .signature
                    .parameters
                    .is_empty()
                || !self.functions[source.detail as usize]
                    .signature
                    .results
                    .is_empty()
            {
                return Err(WasmError::from_literal(
                    b"Wasm assembly constructor requires a defined void() function",
                )?
                .into());
            }
            vector::push(&mut object.initializers, initializer)?;
        }
        for segment in &mut self.data {
            for relocation in &mut segment.contents.relocations {
                let kind = self.symbols[relocation.index as usize].kind;
                if kind == Kind::Global {
                    return Err(WasmError::from_literal(
                        b"Wasm global has no linear-memory address",
                    )?
                    .into());
                }
                if kind == Kind::Function {
                    if relocation.addend != 0 {
                        return Err(WasmError::from_literal(
                            b"a Wasm function address cannot have an addend",
                        )?
                        .into());
                    }
                    relocation.kind = if self.wide_addresses {
                        RelocationKind::TableIndexI64
                    } else {
                        RelocationKind::TableIndexI32
                    };
                }
            }
        }
        object.data = std::mem::take(&mut self.data);
        object.memory_count = module.memory_count;
        if !self.features.data.is_empty() {
            let mut cursor = Cursor::from_bytes(&self.features);
            let count = cursor.u32()?;
            for _ in 0..count {
                let prefix = cursor.byte()?;
                if prefix != b'+' && prefix != b'-' {
                    return Err(WasmError::from_literal(b"invalid target feature prefix")?.into());
                }
                let name = cursor.string()?;
                vector::push(&mut object.features, (prefix, name))?;
            }
            cursor.done()?;
        }
        let mut feature = |name: &[u8]| -> Result<(), Error> {
            for present in &object.features {
                if present.1.as_bytes() == name {
                    if present.0 == b'-' {
                        let mut message =
                            ByteString::from_bytes(b"assembly uses a disabled feature: ")?;
                        message.append(name)?;
                        return Err(WasmError::new(&message)?.into());
                    }
                    return Ok(());
                }
            }
            vector::push(&mut object.features, (b'+', ByteString::from_bytes(name)?))?;
            Ok(())
        };
        if self.wide_addresses {
            feature(b"memory64")?;
        }
        if self.bulk {
            feature(b"bulk-memory")?;
        }
        if !self.globals.is_empty() {
            feature(b"mutable-globals")?;
        }
        Ok(())
    }
}
