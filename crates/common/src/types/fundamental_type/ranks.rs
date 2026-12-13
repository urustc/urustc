//! Translation of dev/src/types/fundamental_type.cpp.

use super::fundamental_type_h::FundamentalType;
use super::target_model_h::{self as target_model, Target};
use std::ffi::CStr;

pub fn FundamentalTypeName(r#type: FundamentalType) -> &'static CStr {
    match r#type {
        FundamentalType::SignedChar => c"signed char",
        FundamentalType::ShortInt => c"short int",
        FundamentalType::Int => c"int",
        FundamentalType::LongInt => c"long int",
        FundamentalType::LongLongInt => c"long long int",
        FundamentalType::UnsignedChar => c"unsigned char",
        FundamentalType::UnsignedShortInt => c"unsigned short int",
        FundamentalType::UnsignedInt => c"unsigned int",
        FundamentalType::UnsignedLongInt => c"unsigned long int",
        FundamentalType::UnsignedLongLongInt => c"unsigned long long int",
        FundamentalType::WcharT => c"wchar_t",
        FundamentalType::Char => c"char",
        FundamentalType::Char8T => c"char8_t",
        FundamentalType::Char16T => c"char16_t",
        FundamentalType::Char32T => c"char32_t",
        FundamentalType::Bool => c"bool",
        FundamentalType::Float => c"float",
        FundamentalType::Double => c"double",
        FundamentalType::LongDouble => c"long double",
        FundamentalType::Void => c"void",
        FundamentalType::NullptrT => c"nullptr_t",
        FundamentalType::Int128 => c"__int128",
        FundamentalType::UnsignedInt128 => c"unsigned __int128",
        FundamentalType::Float16 => c"_Float16",
        FundamentalType::Float32 => c"_Float32",
        FundamentalType::Float64 => c"_Float64",
        FundamentalType::Float128 => c"_Float128",
        FundamentalType::Float32x => c"_Float32x",
        FundamentalType::Float64x => c"_Float64x",
        FundamentalType::GnuFloat128 => c"__float128",
        FundamentalType::BFloat16 => c"__bf16",
        FundamentalType::StorageHalf => c"__fp16",
        _ => c"?",
    }
}

pub fn FundamentalTypeSize(r#type: FundamentalType) -> u32 {
    match r#type {
        FundamentalType::SignedChar
        | FundamentalType::UnsignedChar
        | FundamentalType::Char8T
        | FundamentalType::Char
        | FundamentalType::Bool => 1,
        FundamentalType::ShortInt
        | FundamentalType::UnsignedShortInt
        | FundamentalType::Char16T
        | FundamentalType::Float16
        | FundamentalType::BFloat16
        | FundamentalType::StorageHalf => 2,
        FundamentalType::Int
        | FundamentalType::UnsignedInt
        | FundamentalType::WcharT
        | FundamentalType::Char32T
        | FundamentalType::Float
        | FundamentalType::Float32 => 4,
        FundamentalType::LongInt
        | FundamentalType::LongLongInt
        | FundamentalType::UnsignedLongInt
        | FundamentalType::UnsignedLongLongInt
        | FundamentalType::Double
        | FundamentalType::NullptrT
        | FundamentalType::Float64
        | FundamentalType::Float32x => 8,
        FundamentalType::LongDouble
        | FundamentalType::Int128
        | FundamentalType::UnsignedInt128
        | FundamentalType::Float128
        | FundamentalType::Float64x
        | FundamentalType::GnuFloat128 => 16,
        FundamentalType::Void => 0,
        _ => 0,
    }
}

pub fn FundamentalTypeSizeForTarget(r#type: FundamentalType, target: Target) -> u32 {
    let layout = target_model::data_layout(target);
    if r#type == FundamentalType::LongInt || r#type == FundamentalType::UnsignedLongInt {
        return layout.long_bytes as u32;
    }
    if r#type == FundamentalType::NullptrT {
        return layout.pointer_bytes as u32;
    }
    if r#type == FundamentalType::LongDouble || r#type == FundamentalType::Float64x {
        return layout.long_double_bytes as u32;
    }
    FundamentalTypeSize(r#type)
}

pub fn FloatingRepresentationForTarget(r#type: FundamentalType, target: Target) -> FundamentalType {
    let representation = FloatingRepresentation(r#type);
    if representation == FundamentalType::LongDouble
        && target_model::data_layout(target).long_double_format
            == target_model::ExtendedFloat::Binary64
    {
        return FundamentalType::Double;
    }
    if representation == FundamentalType::LongDouble
        && target_model::data_layout(target).long_double_format
            == target_model::ExtendedFloat::Binary128
    {
        return FundamentalType::Float128;
    }
    representation
}

pub fn IsFloatingFundamental(r#type: FundamentalType) -> bool {
    FloatingRank(r#type) != 0
}

pub fn FloatingRepresentation(r#type: FundamentalType) -> FundamentalType {
    match r#type {
        FundamentalType::StorageHalf => FundamentalType::Float16,
        FundamentalType::Float32 => FundamentalType::Float,
        FundamentalType::Float64 | FundamentalType::Float32x => FundamentalType::Double,
        FundamentalType::Float64x => FundamentalType::LongDouble,
        FundamentalType::GnuFloat128 => FundamentalType::Float128,
        _ => r#type,
    }
}

pub fn FloatingRank(r#type: FundamentalType) -> u32 {
    match r#type {
        FundamentalType::BFloat16 => 1,
        FundamentalType::Float16 | FundamentalType::StorageHalf => 2,
        FundamentalType::Float | FundamentalType::Float32 => 3,
        FundamentalType::Double | FundamentalType::Float64 | FundamentalType::Float32x => 4,
        FundamentalType::LongDouble | FundamentalType::Float64x => 5,
        FundamentalType::Float128 | FundamentalType::GnuFloat128 => 6,
        _ => 0,
    }
}
