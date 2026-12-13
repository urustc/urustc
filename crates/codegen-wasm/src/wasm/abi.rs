//! Translation of dev/src/wasm/abi.h.

use super::lowir_types_h::{Type, TypeKind};

pub use super::wasm_abi_cpp::{classify_value, variadic_storage};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passing {
    Direct,
    Ignore,
    Coerce,
    Expand,
    Indirect,
}

#[derive(Clone, Copy)]
pub struct AbiValue {
    pub passing: Passing,
    pub scalar: Type,
}

pub struct Boundary {
    pub result: AbiValue,
    pub parameters: Vec<AbiValue>,
}

#[derive(Clone, Copy)]
pub struct VariadicArgument {
    pub r#type: Type,
    pub passing: AbiValue,
    pub storage: Type,
}

pub struct VariadicPlan {
    pub arguments: Vec<VariadicArgument>,
    pub alignment_log: u32,
}
impl Default for VariadicPlan {
    fn default() -> Self {
        Self {
            arguments: Vec::new(),
            alignment_log: 2,
        }
    }
}

pub fn memory_value(ty: Type) -> bool {
    ty.is_object() || ty.kind() == TypeKind::I128
}
