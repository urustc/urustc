//! Translation of dev/src/opt/scalar_fold.h.
use super::lowir_instruction_h::{Constant, Value};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::Type;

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

// Rust has no free-function forward declarations. Each declaration retains its
// separate implementation body in the mapped scalar_fold_cpp module.
pub use super::scalar_fold_cpp::{
    fold_binary, fold_compare, fold_convert, fold_copy, fold_identical_phi, fold_numeric_index,
    fold_unary, integer_bits, integer_constant, integer_of, is_all_ones, is_integer,
    normalize_integer, same_constant, truth_constant,
};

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
