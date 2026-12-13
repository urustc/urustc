//! Translation of dev/src/lowir/object_classes.h.
use super::ir_symbol_model_h::{
    EB_INTEGER, EB_NONE, EB_SSE, EB_SSEUP, OC_COMPLEX_X87, OC_MEMORY, OC_STATED, OC_X87,
    object_vector_bytes,
};

pub const AC_NO_CLASS: u8 = 0;
pub const AC_INTEGER: u8 = 1;
pub const AC_SSE: u8 = 2;
pub const AC_X87: u8 = 3;
pub const AC_X87UP: u8 = 4;
pub const AC_MEMORY: u8 = 5;
pub const AC_SSEUP: u8 = 6;

const _: () = assert!(AC_NO_CLASS == EB_NONE.0 && AC_INTEGER == EB_INTEGER.0 && AC_SSE == EB_SSE.0);

pub fn merged_class(mut a: u8, mut b: u8) -> u8 {
    if a == b || b == AC_NO_CLASS {
        return a;
    }
    if a == AC_NO_CLASS {
        return b;
    }
    if a == AC_SSEUP {
        a = AC_SSE;
    }
    if b == AC_SSEUP {
        b = AC_SSE;
    }
    if a == b {
        return a;
    }
    if a == AC_MEMORY || b == AC_MEMORY {
        return AC_MEMORY;
    }
    if a == AC_INTEGER || b == AC_INTEGER {
        return AC_INTEGER;
    }
    if a == AC_X87 || a == AC_X87UP || b == AC_X87 || b == AC_X87UP {
        return AC_MEMORY;
    }
    AC_SSE
}

pub fn object_classes_value(first: u8, mut second: u8) -> u8 {
    if second == AC_SSEUP && first != AC_SSE {
        second = AC_SSE;
    }
    if first == AC_X87 && second == AC_X87UP {
        return OC_STATED.0 | OC_X87.0;
    }
    if first <= AC_SSE && (second <= AC_SSE || second == AC_SSEUP) {
        return OC_STATED.0
            | first
            | ((if second == AC_SSEUP {
                EB_SSEUP.0
            } else {
                second
            }) << 2);
    }
    OC_STATED.0 | OC_MEMORY.0
}

pub fn sysv_object_result_in_memory(bytes: u64, classes: u8) -> bool {
    classes & OC_COMPLEX_X87.0 == 0
        && object_vector_bytes(classes) == 0
        && (bytes == 0 || bytes > 16 || classes & OC_MEMORY.0 != 0)
}
