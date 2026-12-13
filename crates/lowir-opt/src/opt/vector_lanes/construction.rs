//! Translation of dev/src/opt/vector_lanes.cpp.
use super::function_ir_h::integer_value;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::{Instruction, Value};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{BinaryOp, Opcode, Type, TypeKind, VectorOp, vector_result_type};
use crate::compat::BadAlloc;

pub fn lane_bytes(r#type: Type) -> u32 {
    match r#type.kind() {
        TypeKind::I8 | TypeKind::U8 => 1,
        TypeKind::I16 | TypeKind::U16 => 2,
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32 => 4,
        TypeKind::I64 | TypeKind::F64 => 8,
        _ => 0,
    }
}

pub fn lane_read(from: VectorOp) -> VectorOp {
    match from {
        VectorOp::Fromf32 => VectorOp::Tof32,
        VectorOp::Fromf64 => VectorOp::Tof64,
        VectorOp::Fromi32 => VectorOp::Toi32,
        VectorOp::Fromi64 => VectorOp::Toi64,
        _ => from,
    }
}

pub fn lane_bytes_for_read(read: VectorOp) -> u32 {
    if read == VectorOp::Tof32 || read == VectorOp::Toi32 {
        4
    } else {
        8
    }
}

pub fn lane_operation(op: BinaryOp, r#type: Type, out: &mut VectorOp) -> bool {
    let bytes = lane_bytes(r#type);
    if r#type.is_float() {
        let wide_lanes = bytes == 8;
        *out = match op {
            BinaryOp::Add => {
                if wide_lanes {
                    VectorOp::Addpd
                } else {
                    VectorOp::Addps
                }
            }
            BinaryOp::Sub => {
                if wide_lanes {
                    VectorOp::Subpd
                } else {
                    VectorOp::Subps
                }
            }
            BinaryOp::Mul => {
                if wide_lanes {
                    VectorOp::Mulpd
                } else {
                    VectorOp::Mulps
                }
            }
            BinaryOp::Div => {
                if wide_lanes {
                    VectorOp::Divpd
                } else {
                    VectorOp::Divps
                }
            }
            _ => return false,
        };
        return true;
    }
    match op {
        BinaryOp::Add => {
            *out = if bytes == 1 {
                VectorOp::Paddb
            } else if bytes == 2 {
                VectorOp::Paddw
            } else if bytes == 4 {
                VectorOp::Paddd
            } else {
                VectorOp::Paddq
            }
        }
        BinaryOp::Sub => {
            *out = if bytes == 1 {
                VectorOp::Psubb
            } else if bytes == 2 {
                VectorOp::Psubw
            } else if bytes == 4 {
                VectorOp::Psubd
            } else {
                VectorOp::Psubq
            }
        }
        BinaryOp::And => *out = VectorOp::Pand,
        BinaryOp::Or => *out = VectorOp::Por,
        BinaryOp::Xor => *out = VectorOp::Pxor,
        BinaryOp::Mul => {
            *out = VectorOp::Pmullw;
            return bytes == 2;
        }
        _ => return false,
    }
    true
}

pub fn make_lane_instruction(
    body: &mut FunctionBody,
    op: VectorOp,
    a: Value,
    b: Value,
    immediate: i32,
) -> Result<Instruction, BadAlloc> {
    let mut inst = make_instruction(Opcode::Vector, vector_result_type(op));
    inst.sub = op.0;
    inst.ops[0] = a;
    inst.ops[1] = b;
    if immediate >= 0 {
        inst.ops[2] = integer_value(body, integer_literal(i64::from(immediate)))?;
    }
    Ok(inst)
}
