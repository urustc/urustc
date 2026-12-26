//! Constant offsets of `index` on a target whose pointers have 32 bits.
//!
//! Address arithmetic wraps, so 4294967280 and -16 are one offset there. The
//! passes compare offsets and add them as 64-bit numbers, which only holds if
//! each offset has one spelling: the signed number of bytes that a pointer
//! moves. Frontends write either one, and folding `0 - 16` in `u32` makes the
//! other.

use super::function_ir_cpp::integer_value;
use super::lowir_instruction_h::{InstId, Literal};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind, storage_bytes};
use crate::compat::BadAlloc;

/// Whether the constant offsets of `body` have two spellings.
#[inline]
pub fn wrap(body: &FunctionBody) -> bool {
    body.pointer_bytes == 4
}

/// Spells the constant offset of instruction `id`, if it has one.
pub fn sign_offset(body: &mut FunctionBody, id: InstId) -> Result<(), BadAlloc> {
    let inst = &body.instructions[id as usize];
    let size = storage_bytes(inst.r#type) as i64;
    if inst.op != Opcode::Index || !inst.ops[1].is(ValueKind::Integer) || size == 0 {
        return Ok(());
    }
    let stated = body.literals[inst.ops[1].index as usize];
    let bytes = i64::from((stated.low as i64).wrapping_mul(size) as i32);
    let whole = bytes % size == 0;
    let offset = if whole { bytes / size } else { bytes };
    if whole && stated.low == offset as u64 && stated.high == (offset >> 63) as u64 {
        return Ok(());
    }
    let value = integer_value(
        body,
        Literal {
            low: offset as u64,
            high: (offset >> 63) as u64,
        },
    )?;
    let inst = &mut body.instructions[id as usize];
    inst.ops[1] = value;
    if !whole {
        inst.r#type = Type::scalar(TypeKind::I8);
    }
    Ok(())
}

/// Spells every constant offset of `body`.
pub fn sign_offsets(body: &mut FunctionBody) -> Result<(), BadAlloc> {
    if wrap(body) {
        for id in 0..body.instructions.len() as InstId {
            sign_offset(body, id)?;
        }
    }
    Ok(())
}
