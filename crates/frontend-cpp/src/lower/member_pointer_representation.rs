//! Translation of lower/member_pointer_representation.cpp.
#![forbid(unsafe_code)]
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{Type, TypeKind};
use super::target_model_h::{Target, cxx_abi};

pub fn AbiTableHeaderBytes(target: Target) -> u32 {
    2 * u32::from(cxx_abi(target).word_bytes)
}

pub fn AbiWordType(target: Target) -> Type {
    Type::scalar(if cxx_abi(target).word_bytes == 4 {
        TypeKind::I32
    } else {
        TypeKind::I64
    })
}

pub fn MemberFunctionBitsType(target: Target) -> Type {
    Type::scalar(if cxx_abi(target).word_bytes == 4 {
        TypeKind::I64
    } else {
        TypeKind::I128
    })
}

pub fn MemberFunctionStorageType(target: Target) -> Type {
    let abi = cxx_abi(target);
    if abi.indirect_member_function {
        Type::object(
            2 * u64::from(abi.word_bytes),
            if abi.word_bytes == 4 { 2 } else { 3 },
        )
    } else {
        MemberFunctionBitsType(target)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn member_function_bits(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        if !value.r#type.is_object() {
            return Ok(*value);
        }
        let mut representation: Place = crate::compat::zeroed::zeroed();
        representation.storage = value.value;
        let target = self.program_.target();
        self.load(MemberFunctionBitsType(target), &representation)
    }

    pub fn member_function_object(&self, bits: &RValue) -> Result<RValue, EmissionFailure> {
        let target = self.program_.target();
        if !cxx_abi(target).indirect_member_function {
            return Ok(*bits);
        }
        let ty = MemberFunctionStorageType(target);
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Bits, ty)
        ));
        crate::compat::cpp_try!(self.store(bits.r#type, bits, &object));
        self.load(ty, &object)
    }
}
