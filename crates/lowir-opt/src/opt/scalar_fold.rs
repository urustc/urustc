use super::lowir_instruction_h::{Constant, Instruction, Value};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{ComparePredicate, Opcode, Type, ValueKind};
use crate::compat::BadAlloc;

pub fn literal_constant(body: &FunctionBody, value: Value, out: &mut Constant) -> bool {
    if !value.is_literal() {
        return false;
    }
    out.kind = value.kind;
    out.float_kind = value.float_kind;
    let index = value.index as usize;
    out.bits = body.literals[index];
    true
}

pub use super::scalar_fold_cpp::{
    fold_binary, fold_compare, fold_convert, fold_copy, fold_identical_phi, fold_numeric_index,
    fold_unary, integer_bits, integer_constant, integer_of, is_all_ones, is_integer,
    normalize_integer, same_constant, same_integer, truth_constant,
};

// A comparison can be constant even when the value at the join
// is not. Check each literal with the original predicate and width.
pub(super) fn fold_join_compare(
    body: &FunctionBody,
    def: &Instruction,
    ty: Type,
    pred: ComparePredicate,
    right: &Constant,
) -> Result<Option<Constant>, BadAlloc> {
    if def.r#type != ty {
        return Ok(None);
    }
    let inputs = match def.op {
        Opcode::Select => [def.ops[1], def.ops[2]],
        Opcode::Phi if def.extra_count == 4 => {
            let first = def.extra_first as usize;
            let pairs = &body.operands[first..first + 4];
            [pairs[1], pairs[3]]
        }
        _ => return Ok(None),
    };
    let mut value = *right;
    let mut a = *right;
    let mut b = *right;
    if inputs[1].is(ValueKind::Integer)
        && literal_constant(body, inputs[0], &mut value)
        && fold_compare(pred, ty, &value, right, &mut a)?
        && literal_constant(body, inputs[1], &mut value)
        && fold_compare(pred, ty, &value, right, &mut b)?
        && a.bits.low == b.bits.low
    {
        Ok(Some(a))
    } else {
        Ok(None)
    }
}

pub fn same_literal(body: &FunctionBody, r#type: Type, a: Value, b: Value) -> bool {
    let mut x = Constant {
        kind: super::lowir_types_h::ValueKind::None,
        float_kind: super::lowir_types_h::TypeKind::Void,
        bits: super::lowir_instruction_h::Literal { low: 0, high: 0 },
    };
    let mut y = Constant {
        kind: super::lowir_types_h::ValueKind::None,
        float_kind: super::lowir_types_h::TypeKind::Void,
        bits: super::lowir_instruction_h::Literal { low: 0, high: 0 },
    };
    literal_constant(body, a, &mut x)
        && literal_constant(body, b, &mut y)
        && x.kind == y.kind
        && same_constant(r#type, &x, &y)
}

pub use super::scalar_fold_cpp::{
    cheaper_float_arithmetic, float_multiply_addend, invert_float_predicate, magnitude_below_zero,
};
