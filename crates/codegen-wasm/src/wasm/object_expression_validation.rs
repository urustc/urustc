//! Translation of dev/src/wasm/object_expression_validation.cpp.

use super::{
    wasm_mir_h::{Error, Function, Op, ValueType, WasmError},
    wasm_module_h::{Module, Signature},
    wasm_validation_h::validate_function,
};
use crate::compat::vector;

pub fn validate_constant_function(
    function: &Function,
    ty: ValueType,
    globals: u32,
    module: &Module,
) -> Result<(), Error> {
    for inst in &function.instructions {
        if inst.op == Op::GlobalGet {
            let index = function.operands[inst.operands.first as usize];
            if index >= u64::from(globals) || module.mutable_globals.get(index as usize) {
                return Err(WasmError::from_literal(
                    b"Wasm constant expression reads an absent, forward or mutable global",
                )?
                .into());
            }
        }
    }
    let mut signature = Signature::default();
    vector::assign(&mut signature.results, 1, ty)?;
    validate_function(function, &signature, module)
}
