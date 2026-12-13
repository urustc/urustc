//! Translation of dev/src/machine/builtin_contract.h.
use super::ir_symbol_model_h::CAM_FIXED;
use super::lowir_model_h::storage_bytes;
use super::lowir_program_h::{Parameter, Signature};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuiltinContract {
    Trap,
    StringLength,
    Copy,
    Move,
    Fill,
}

/// Whether signature, with its parameter list parameters, has the boundary the
/// selected builtin contract requires. Short circuits keep the C++ zero-read
/// paths and parameter access order.
pub fn valid_builtin_boundary(
    signature: &Signature,
    parameters: &[Parameter],
    arguments: u32,
    pointer_bytes: u32,
    kind: BuiltinContract,
) -> bool {
    if signature.boundary.arity != CAM_FIXED || signature.parameter_count != arguments {
        return false;
    }
    if kind == BuiltinContract::Trap {
        return arguments == 0 && signature.result.is_void();
    }
    let size_type = |ty: super::lowir_types_h::Type| {
        ty.is_integer() && storage_bytes(ty) == u64::from(pointer_bytes)
    };
    if kind == BuiltinContract::StringLength {
        return arguments == 1 && parameters[0].r#type.is_pointer() && size_type(signature.result);
    }
    arguments == 3
        && signature.result.is_pointer()
        && parameters[0].r#type.is_pointer()
        && (if kind == BuiltinContract::Fill {
            parameters[1].r#type.is_integer() && storage_bytes(parameters[1].r#type) == 4
        } else {
            parameters[1].r#type.is_pointer()
        })
        && size_type(parameters[2].r#type)
}
