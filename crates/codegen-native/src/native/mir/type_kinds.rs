//! Translation of dev/src/native/mir/type_kinds.h.

use crate::lowir_types_h::TypeKind;

pub fn register_bytes(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I1 | TypeKind::I8 | TypeKind::U8 => 1,
        TypeKind::I16 | TypeKind::U16 => 2,
        TypeKind::I32 | TypeKind::U32 | TypeKind::F32 => 4,
        _ => 8,
    }
}

pub fn signed_narrow(kind: TypeKind) -> bool {
    kind == TypeKind::I8 || kind == TypeKind::I16 || kind == TypeKind::I32
}

pub fn unsigned_narrow(kind: TypeKind) -> bool {
    kind == TypeKind::U8 || kind == TypeKind::U16 || kind == TypeKind::U32
}

pub fn narrow_integer(kind: TypeKind) -> bool {
    kind == TypeKind::I1 || signed_narrow(kind) || unsigned_narrow(kind)
}

pub fn signed_integer(kind: TypeKind) -> bool {
    signed_narrow(kind) || kind == TypeKind::I64 || kind == TypeKind::I128
}

pub fn canonical_bits(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I1 => 1,
        TypeKind::I8 => 7,
        TypeKind::U8 => 8,
        TypeKind::I16 => 15,
        TypeKind::U16 => 16,
        TypeKind::I32 => 31,
        TypeKind::U32 => 32,
        TypeKind::I64 => 63,
        _ => 0,
    }
}

pub fn power_of_two(value: u64) -> bool {
    value != 0 && (value & (value - 1)) == 0
}

pub fn log2_of(value: u64) -> u32 {
    if value == 0 {
        0
    } else {
        63 - value.leading_zeros()
    }
}

pub fn unsigned_of(kind: TypeKind) -> TypeKind {
    match kind {
        TypeKind::I8 => TypeKind::U8,
        TypeKind::I16 => TypeKind::U16,
        TypeKind::I32 => TypeKind::U32,
        _ => kind,
    }
}

pub fn signed_of(kind: TypeKind) -> TypeKind {
    match kind {
        TypeKind::U8 => TypeKind::I8,
        TypeKind::U16 => TypeKind::I16,
        TypeKind::U32 => TypeKind::I32,
        _ => kind,
    }
}
