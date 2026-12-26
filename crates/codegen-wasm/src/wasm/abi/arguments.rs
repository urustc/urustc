use super::{
    ir_symbol_model_h::{AggregateElement, AggregateShape},
    lowir_types_h::{Type, TypeKind, data_alignment, storage_bytes},
    wasm_abi_h::{AbiValue, Passing},
    wasm_mir_h::{Error, WasmError},
};

fn scalar_type(element: AggregateElement, pointer: Type) -> Result<Type, Error> {
    Ok(Type::scalar(match element {
        AggregateElement::I1 => TypeKind::I1,
        AggregateElement::I8 => TypeKind::I8,
        AggregateElement::U8 => TypeKind::U8,
        AggregateElement::I16 => TypeKind::I16,
        // A half passes as its bits, like in LLVM.
        AggregateElement::U16 | AggregateElement::F16 => TypeKind::U16,
        AggregateElement::I32 => TypeKind::I32,
        AggregateElement::U32 => TypeKind::U32,
        AggregateElement::I64 => TypeKind::I64,
        AggregateElement::F32 => TypeKind::F32,
        AggregateElement::F64 => TypeKind::F64,
        AggregateElement::Pointer => return Ok(pointer),
        AggregateElement::Vector128 => TypeKind::V128,
        _ => {
            return Err(WasmError::from_literal(
                b"aggregate scalar requires wide-value ABI legalization",
            )?
            .into());
        }
    }))
}

pub fn classify_value(ty: Type, shape: AggregateShape, pointer: Type) -> Result<AbiValue, Error> {
    if ty.kind() == TypeKind::I128 {
        return Ok(AbiValue {
            passing: Passing::Expand,
            scalar: Type::scalar(TypeKind::I64),
        });
    }
    if !ty.is_object() {
        return Ok(AbiValue {
            passing: Passing::Direct,
            scalar: ty,
        });
    }
    if shape.element == AggregateElement::None {
        return Err(WasmError::from_literal(
            b"Wasm object boundary requires an explicit aggregate shape",
        )?
        .into());
    }
    if shape.element == AggregateElement::Empty {
        return Ok(AbiValue {
            passing: Passing::Ignore,
            scalar: Type::scalar(TypeKind::Void),
        });
    }
    if shape.count == 1 {
        if (shape.element == AggregateElement::F128 || shape.element == AggregateElement::I128)
            && ty.bytes() == 16
            && data_alignment(ty) <= 16
        {
            return Ok(AbiValue {
                passing: Passing::Expand,
                scalar: Type::scalar(TypeKind::I64),
            });
        }
        let scalar = scalar_type(shape.element, pointer)?;
        if storage_bytes(scalar) == ty.bytes() && data_alignment(scalar) >= data_alignment(ty) {
            return Ok(AbiValue {
                passing: Passing::Coerce,
                scalar,
            });
        }
    }
    Ok(AbiValue {
        passing: Passing::Indirect,
        scalar: pointer,
    })
}

pub fn variadic_storage(mut ty: Type, passing: AbiValue) -> Result<Type, Error> {
    if passing.passing == Passing::Ignore {
        return Ok(Type::scalar(TypeKind::Void));
    }
    if passing.passing == Passing::Indirect || passing.passing == Passing::Coerce {
        ty = passing.scalar;
    }
    let bytes = 4u64.max(storage_bytes(ty));
    if bytes > u64::from(u32::MAX - 3) {
        return Err(WasmError::from_literal(
            b"Wasm variadic argument exceeds the 32-bit address range",
        )?
        .into());
    }
    let alignment = 4u32.max(data_alignment(ty));
    let mut log = 0u8;
    while (1u32 << log) < alignment {
        log += 1;
    }
    Ok(Type::object(
        u64::from(((bytes + 3) & !3u64) as u32),
        log.into(),
    ))
}
