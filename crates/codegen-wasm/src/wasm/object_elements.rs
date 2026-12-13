//! Translation of dev/src/wasm/object_elements.cpp.

use super::{
    wasm_mir_h::{Error, ValueType, WasmError},
    wasm_object_cursor_h::Cursor,
    wasm_object_h::{Object, ObjectElement},
    wasm_object_reader_h::{read_constant_expression, read_object_type},
};
use crate::compat::vector;

pub fn read_object_elements(input: &mut Cursor<'_>, object: &mut Object) -> Result<(), Error> {
    vector::resize(&mut object.declared_functions, object.functions.len(), 0)?;
    let count = input.u32()?;
    for _ in 0..count {
        let flags = input.u32()?;
        if flags > 7 || (flags & 3) == 1 {
            return Err(WasmError::from_literal(b"unsupported Wasm element segment mode")?.into());
        }
        if (flags & 1) == 0 {
            if object.table_count != 1 || ((flags & 2) != 0 && input.u32()? != 0) {
                return Err(WasmError::from_literal(b"invalid Wasm element table index")?.into());
            }
            let offset = read_constant_expression(input)?;
            let mut expression = Cursor::from_bytes(&offset.bytes);
            if expression.byte()? != 0x41 {
                return Err(WasmError::from_literal(
                    b"Wasm C function-table declaration needs a constant offset",
                )?
                .into());
            }
            let base = expression.signed_leb(32)?;
            if (base != 0 && base != 1) || expression.byte()? != 0x0b {
                return Err(WasmError::from_literal(
                    b"independent Wasm table initialization is outside the static object convention",
                )?.into());
            }
            expression.done()?;
        }
        let mut element = ObjectElement {
            r#type: ValueType::FuncRef,
            declaration: (flags & 1) != 0,
            values: Vec::new(),
        };
        if (flags & 4) != 0 && flags != 4 {
            element.r#type = read_object_type(input)?;
        } else if flags != 0 && (flags & 4) == 0 && input.byte()? != 0 {
            return Err(WasmError::from_literal(b"invalid Wasm element kind")?.into());
        }
        if (element.r#type != ValueType::FuncRef && element.r#type != ValueType::ExternRef)
            || ((flags & 1) == 0 && element.r#type != ValueType::FuncRef)
        {
            return Err(WasmError::from_literal(b"invalid Wasm element reference type")?.into());
        }
        let values = input.u32()?;
        for _ in 0..values {
            if (flags & 4) != 0 {
                let value = read_constant_expression(input)?;
                vector::push(&mut element.values, value)?;
            } else {
                let function = input.u32()? as usize;
                if function >= object.functions.len() {
                    return Err(
                        WasmError::from_literal(b"invalid Wasm element function index")?.into(),
                    );
                }
                object.declared_functions[function] = 1;
            }
        }
        vector::push(&mut object.elements, element)?;
    }
    Ok(())
}
