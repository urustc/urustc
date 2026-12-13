//! Translation of dev/src/machine/call_arguments.cpp.
use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_instruction_h::Instruction;
use super::lowir_program_h::{FunctionBody, Parameter, Signature};
use super::lowir_types_h::{Type, TypeKind, ValueKind};
use crate::compat::{BadAlloc, vector};

pub fn argument_shape(
    body: &FunctionBody,
    instruction: &Instruction,
    argument: u32,
) -> AggregateShape {
    // As in C++, instruction belongs to this body's instruction vector. An
    // address difference needs no pointer dereference or retained Rust borrow.
    let id = ((instruction as *const Instruction as usize)
        .wrapping_sub(body.instructions.as_ptr() as usize)
        / std::mem::size_of::<Instruction>()) as u32;
    let mut first = 0usize;
    let mut count = body.argument_facts.len();
    while count > 0 {
        let step = count / 2;
        let it = first + step;
        if body.argument_facts[it].call < id {
            first = it + 1;
            count -= step + 1;
        } else {
            count = step;
        }
    }
    while first != body.argument_facts.len() && body.argument_facts[first].call == id {
        let fact = &body.argument_facts[first];
        if fact.argument == argument && fact.shape().element != AggregateElement::None {
            return fact.shape();
        }
        first += 1;
    }
    AggregateShape::default()
}

pub fn call_argument_types(
    body: &FunctionBody,
    inst: &Instruction,
    sig: &Signature,
    params: &[Parameter],
    out: &mut Vec<Type>,
) -> Result<(), BadAlloc> {
    out.clear();
    for a in 0..inst.extra_count {
        let v = body.operands[inst.extra_first.wrapping_add(a) as usize];
        let mut t = if v.kind == ValueKind::Temp {
            body.temps[v.index as usize].r#type
        } else {
            body.pointer_type()
        };
        if a < sig.parameter_count {
            t = params[a as usize].r#type;
        } else if v.kind == ValueKind::Float {
            t = Type::scalar(if v.float_kind == TypeKind::F80 {
                TypeKind::F80
            } else {
                TypeKind::F64
            });
        } else if v.kind == ValueKind::Integer {
            t = Type::scalar(TypeKind::I64);
        } else if v.kind == ValueKind::Slot {
            t = body.slots[v.index as usize].r#type;
        }
        crate::compat::cpp_try!(vector::push(out, t));
    }
    apply_argument_types(body, inst, out);
    Ok(())
}

pub fn apply_argument_types(body: &FunctionBody, inst: &Instruction, output: &mut [Type]) {
    if body.argument_facts.is_empty() {
        return;
    }
    let id = ((inst as *const Instruction as usize)
        .wrapping_sub(body.instructions.as_ptr() as usize)
        / std::mem::size_of::<Instruction>()) as u32;
    let mut first = 0usize;
    let mut count = body.argument_facts.len();
    while count > 0 {
        let step = count / 2;
        let it = first + step;
        if body.argument_facts[it].call < id {
            first = it + 1;
            count -= step + 1;
        } else {
            count = step;
        }
    }
    while first != body.argument_facts.len() && body.argument_facts[first].call == id {
        let fact = &body.argument_facts[first];
        if fact.r#type() != TypeKind::Void && (fact.argument as usize) < output.len() {
            output[fact.argument as usize] = if fact.r#type() == TypeKind::Ptr {
                body.pointer_type()
            } else {
                Type::scalar(fact.r#type())
            };
        }
        first += 1;
    }
}
