//! Translation of dev/src/opt/integer_patterns.h.
use super::lowir_instruction_h::{SymbolId, Value};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::Type;

// The body is an explicit shared query argument so a facts facade cannot
// reborrow its caller's exclusive body through a retained C++ owner pointer.
pub trait IntegerPatternFacts {
    fn resolve(&mut self, value: Value) -> Value;
    fn possible_bits(&mut self, body: &FunctionBody, value: Value, r#type: Type, depth: u32)
    -> u64;
    fn returned_power_bits(&mut self, symbol: SymbolId, r#type: Type) -> u64;
    // The protected nonvirtual C++ destructor owns no state. Rust drops the
    // concrete borrowed facade; this hook records that empty base operation.
    fn destroy_base(self)
    where
        Self: Sized,
    {
        drop(self);
    }
}
pub use super::integer_patterns_cpp::{
    affine_difference, index_difference, infer_return_power_bits, merge_divisions,
    projected_or_input, simplify_exact_compare, simplify_field_step, simplify_floor_correction,
    simplify_integer_arithmetic, simplify_integer_compare, simplify_integer_conversion,
    simplify_packed_wide_part, simplify_pointer_distance, tested_not_negative,
    unsign_tested_division,
};
