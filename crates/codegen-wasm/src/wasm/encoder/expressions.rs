//! Translation of dev/src/wasm/encoder.cpp.

use super::{
    lowir_types_h::{Type, TypeKind},
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, Function, Relocation, WasmError},
    wasm_model_h::{Immediate, Op, ValueType, immediate_form, wide_relocation},
};
use crate::compat::vector;

pub fn value_type(ty: Type) -> Result<ValueType, Error> {
    Ok(match ty.kind() {
        TypeKind::Void => ValueType::Void,
        TypeKind::I1
        | TypeKind::I8
        | TypeKind::U8
        | TypeKind::I16
        | TypeKind::U16
        | TypeKind::I32
        | TypeKind::U32 => ValueType::I32,
        TypeKind::Ptr => {
            if ty.pointer_bytes() == 8 {
                ValueType::I64
            } else {
                ValueType::I32
            }
        }
        TypeKind::I64 => ValueType::I64,
        TypeKind::F32 => ValueType::F32,
        TypeKind::F64 => ValueType::F64,
        TypeKind::V128 => ValueType::V128,
        _ => {
            return Err(WasmError::from_literal(
                b"Wasm value requires wide/aggregate legalization",
            )?
            .into());
        }
    })
}

fn encode_body(
    function: &Function,
    output: &mut Bytes,
    relocations: Option<&mut Vec<Relocation>>,
    expression: bool,
) -> Result<(), Error> {
    let mut body = Bytes::default();
    let mut groups = 0u32;
    let parameter_count = function.parameter_count as usize;
    for i in parameter_count..function.locals.len() {
        if i == parameter_count || function.locals[i] != function.locals[i - 1] {
            groups = groups.wrapping_add(1);
        }
    }
    if !expression {
        body.unsigned_leb(groups.into())?;
    }
    let mut i = parameter_count;
    while i < function.locals.len() {
        let first = i;
        while i < function.locals.len() && function.locals[i] == function.locals[first] {
            i += 1;
        }
        body.unsigned_leb((i - first) as u64)?;
        body.byte(function.locals[first].0)?;
    }
    let mut encoded = Vec::new();
    let mut next_relocation = 0;
    for inst in &function.instructions {
        let opcode = inst.op.0;
        if opcode > 0xff {
            body.byte((opcode >> 8) as u8)?;
            body.unsigned_leb(u64::from(opcode & 0xff))?;
        } else {
            body.byte(opcode as u8)?;
        }
        let form = immediate_form(inst.op);
        if form == Immediate::Table {
            body.unsigned_leb(inst.operands.count.wrapping_sub(1).into())?;
        } else if form == Immediate::Types {
            body.unsigned_leb(inst.operands.count.into())?;
        }
        for i in 0..inst.operands.count {
            let operand = inst.operands.first.wrapping_add(i);
            let value = function.operands[operand as usize];
            if relocations.is_some()
                && next_relocation < function.relocations.len()
                && function.relocations[next_relocation].offset == operand
            {
                let mut relocation = function.relocations[next_relocation];
                next_relocation += 1;
                relocation.offset = body.data.len() as u32;
                vector::push(&mut encoded, relocation)?;
                let width = if wide_relocation(relocation.kind) {
                    10
                } else {
                    5
                };
                let negative = inst.op == Op::I64Const && (value as i64) < 0;
                for part in 0..width {
                    let bits = if part == 9 && negative {
                        0x7f
                    } else {
                        ((value >> (7 * part)) & 0x7f) as u8
                    };
                    body.byte(bits | if part + 1 == width { 0 } else { 0x80 })?;
                }
            } else if form == Immediate::Signed
                || form == Immediate::BlockType
                || (form == Immediate::TryTable && i == 0)
            {
                body.signed_leb(value as i64)?;
            } else if form == Immediate::Float32 || form == Immediate::Float64 {
                body.fixed(value, if form == Immediate::Float32 { 4 } else { 8 })?;
            } else if form == Immediate::Bytes16
                || form == Immediate::Shuffle
                || form == Immediate::Lane
                || form == Immediate::Byte
                || (form == Immediate::MemoryLane && i == 2)
            {
                body.byte(value as u8)?;
            } else {
                body.unsigned_leb(value)?;
            }
        }
    }
    if relocations.is_some() && next_relocation != function.relocations.len() {
        return Err(WasmError::from_literal(
            b"Wasm relocation does not identify an encoded operand",
        )?
        .into());
    }

    if !expression {
        output.unsigned_leb(body.data.len() as u64)?;
    }
    if let Some(relocations) = relocations {
        for &relocation in &encoded {
            let mut relocation = relocation;
            relocation.offset = relocation.offset.wrapping_add(output.data.len() as u32);
            vector::push(relocations, relocation)?;
        }
    }
    output.append(&body)
}

pub fn encode_function(
    function: &Function,
    output: &mut Bytes,
    relocations: Option<&mut Vec<Relocation>>,
) -> Result<(), Error> {
    encode_body(function, output, relocations, false)
}

pub fn encode_expression(function: &Function, output: &mut Bytes) -> Result<(), Error> {
    encode_body(function, output, None, true)
}
