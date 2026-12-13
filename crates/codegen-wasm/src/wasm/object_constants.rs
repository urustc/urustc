//! Translation of dev/src/wasm/object_constants.cpp.

use super::{
    wasm_mir_h::{Error, Op, ValueType, WasmError, spelling_value_type},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectChunk, ObjectGlobalDefinition},
};
use crate::compat::vector;

pub fn global_type(object: &Object, index: u32) -> ValueType {
    let index = index as usize;
    if index < object.global_imports.len() {
        object.global_imports[index].r#type
    } else {
        object.global_definitions[index - object.global_imports.len()].r#type
    }
}

pub fn mutable_global(object: &Object, index: u32) -> bool {
    let index = index as usize;
    if index < object.global_imports.len() {
        object.global_imports[index].mutable_value
    } else {
        object.global_definitions[index - object.global_imports.len()].mutable_value
    }
}

pub fn read_object_type(input: &mut Cursor<'_>) -> Result<ValueType, Error> {
    let ty = ValueType(input.byte()?);
    if ty == ValueType::Void || spelling_value_type(ty).is_empty() {
        return Err(WasmError::from_literal(b"unsupported Wasm object value type")?.into());
    }
    Ok(ty)
}

pub fn read_constant_expression(input: &mut Cursor<'_>) -> Result<ObjectChunk, Error> {
    let mut chunk = ObjectChunk {
        section_offset: input.position(),
        ..ObjectChunk::default()
    };
    loop {
        let op = Op(u16::from(input.byte()?));
        match op {
            Op::End => {
                chunk.bytes = input.consumed(chunk.section_offset)?;
                return Ok(chunk);
            }
            Op::I32Const => {
                input.signed_leb(32)?;
            }
            Op::I64Const => {
                input.signed_leb(64)?;
            }
            Op::RefNull => {
                input.signed_leb(33)?;
            }
            Op::F32Const => {
                input.take(4)?;
            }
            Op::F64Const => {
                input.take(8)?;
            }
            Op::GlobalGet | Op::RefFunc => {
                input.u32()?;
            }
            Op::I32Add | Op::I32Sub | Op::I32Mul | Op::I64Add | Op::I64Sub | Op::I64Mul => {}
            _ => {
                if op.0 != 0xfd || input.u32()? != 12 {
                    return Err(WasmError::from_literal(
                        b"unsupported instruction in Wasm constant expression",
                    )?
                    .into());
                }
                input.take(16)?;
            }
        }
    }
}

pub fn read_global_definitions(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    let count = input.u32()?;
    for _ in 0..count {
        let ty = read_object_type(input)?;
        let mutability = input.byte()?;
        if mutability > 1 {
            return Err(WasmError::from_literal(b"invalid Wasm global mutability")?.into());
        }
        let global = ObjectGlobalDefinition {
            r#type: ty,
            mutable_value: mutability != 0,
            initializer: read_constant_expression(input)?,
        };
        vector::push(&mut object.global_definitions, global)?;
    }
    Ok(())
}
