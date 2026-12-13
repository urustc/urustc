//! Translation of dev/src/opt/target_cost.cpp.
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, stable_sort, vector};

fn vector_cost(op: VectorOp) -> u32 {
    match op {
        VectorOp::Pclmulqdq | VectorOp::Phminposuw => return u32::MAX,
        VectorOp::Rcpps | VectorOp::Rcpss | VectorOp::Rsqrtps | VectorOp::Rsqrtss => return 32,
        VectorOp::Dpps | VectorOp::Dppd => return 16,
        VectorOp::Cvtps2dq | VectorOp::Cvtpd2dq | VectorOp::Cvttps2dq | VectorOp::Cvttpd2dq => {
            return 12;
        }
        _ => {}
    }
    if op.0 >= VectorOp::Addss.0 && op.0 <= VectorOp::Cvtsd2ss.0 {
        return 6;
    }
    match shape_of(op) {
        VectorShape::Zero | VectorShape::FromScalar | VectorShape::ToScalar | VectorShape::Mask => {
            2
        }
        VectorShape::Unary | VectorShape::Binary => 3,
        VectorShape::UnaryImmediate
        | VectorShape::BinaryImmediate
        | VectorShape::Blend
        | VectorShape::Test => 8,
        _ => u32::MAX,
    }
}

fn wide_cost(inst: &Instruction) -> u32 {
    if inst.r#type.kind() == TypeKind::F80
        || (inst.op == Opcode::Convert && convert_source_type(inst).kind() == TypeKind::F80)
    {
        if matches!(
            inst.op,
            Opcode::Const | Opcode::Load | Opcode::Store | Opcode::Copy
        ) {
            return 4;
        }
        return if inst.op == Opcode::Select { 8 } else { 16 };
    }
    if matches!(inst.op, Opcode::Const | Opcode::Load | Opcode::Store) {
        return 4;
    }
    if inst.op == Opcode::Binary {
        return match BinaryOp(inst.sub) {
            BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => 2,
            BinaryOp::Add | BinaryOp::Sub => 6,
            BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => 16,
            _ => 24,
        };
    }
    if inst.op == Opcode::Compare { 8 } else { 6 }
}

pub fn switch_runs(body: &FunctionBody, inst: &Instruction) -> Result<u32, BadAlloc> {
    let count = inst.extra_count / 2;
    let mut cases: Vec<(i64, u32)> = Vec::new();
    vector::reserve(&mut cases, count as usize)?;
    let mut rising = true;
    let mut k = 0u32;
    while k.wrapping_add(1) < inst.extra_count {
        let value = body.operands[inst.extra_first.wrapping_add(k) as usize];
        if !value.is(ValueKind::Integer) {
            return Ok(count);
        }
        let v = body.literals[value.index as usize].low as i64;
        rising = rising && (cases.is_empty() || cases.last().unwrap().0 < v);
        vector::push(
            &mut cases,
            (
                v,
                body.operands[inst.extra_first.wrapping_add(k).wrapping_add(1) as usize].index,
            ),
        )?;
        k = k.wrapping_add(2);
    }
    if !rising {
        stable_sort::stable_sort(&mut cases, |a, b| a.0 < b.0);
    }
    let mut runs = 0u32;
    for k in 0..cases.len() {
        runs = runs.wrapping_add(u32::from(
            k == 0 || cases[k].1 != cases[k - 1].1 || cases[k].0.wrapping_sub(1) != cases[k - 1].0,
        ));
    }
    Ok(runs)
}

pub fn wasm_inline_instruction_cost(
    body: &FunctionBody,
    inst: &Instruction,
) -> Result<u32, BadAlloc> {
    match inst.op {
        Opcode::Return | Opcode::Unreachable | Opcode::Copy => return Ok(0),
        Opcode::Call => return Ok(6u32.wrapping_add(inst.extra_count)),
        Opcode::Index => return Ok(2),
        Opcode::Switch => return Ok(2u32.wrapping_add(2u32.wrapping_mul(switch_runs(body, inst)?))),
        Opcode::Vector => return Ok(vector_cost(VectorOp(inst.sub))),
        Opcode::CopyObject | Opcode::ZeroInit => {
            return Ok(if inst.immediate < 0 { u32::MAX } else { 4 });
        }
        Opcode::EhTry => return Ok(12),
        Opcode::EhCleanup
        | Opcode::EhCatch
        | Opcode::EhFilter
        | Opcode::EhCatchAll
        | Opcode::EhEnd
        | Opcode::Exception
        | Opcode::ExceptionSelector
        | Opcode::Resume
        | Opcode::Throw => return Ok(4),
        Opcode::Jump | Opcode::Branch | Opcode::Phi => return Ok(1),
        _ => {}
    }
    let source = if inst.op == Opcode::Convert {
        convert_source_type(inst)
    } else {
        inst.r#type
    };
    if inst.r#type.is_object() {
        return Ok(if inst.op == Opcode::Load || inst.op == Opcode::Store {
            4
        } else {
            u32::MAX
        });
    }
    if inst.r#type.kind() == TypeKind::F80
        || source.kind() == TypeKind::F80
        || inst.r#type.kind() == TypeKind::I128
        || source.kind() == TypeKind::I128
    {
        return Ok(wide_cost(inst));
    }
    Ok(match inst.op {
        Opcode::Const
        | Opcode::Addr
        | Opcode::Load
        | Opcode::Store
        | Opcode::Compare
        | Opcode::Select => 1,
        Opcode::Unary => {
            if UnaryOp(inst.sub) == UnaryOp::ByteSwap {
                4u64.wrapping_mul(storage_bytes(inst.r#type)) as u32
            } else {
                1
            }
        }
        Opcode::Binary => {
            if storage_bytes(inst.r#type) < 4 {
                3
            } else {
                1
            }
        }
        Opcode::Convert => 1,
        _ => u32::MAX,
    })
}
