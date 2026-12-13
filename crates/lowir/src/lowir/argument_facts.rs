//! Translation of dev/src/lowir/argument_facts.h.
pub use super::lowir_argument_facts_cpp::{
    valid_aggregate_shape, valid_object_classes, valid_parameter_shape, valid_this_return,
    validate_argument_facts,
};
use super::lowir_types_h::{Type, TypeKind, integer_bits};
pub fn object_classes_bytes(r#type: Type) -> u64 {
    if r#type.is_object() {
        return r#type.bytes();
    }
    if r#type.kind() == TypeKind::I128 || r#type.kind() == TypeKind::F80 {
        16
    } else {
        integer_bits(r#type.kind()).div_ceil(8) as u64
    }
}
