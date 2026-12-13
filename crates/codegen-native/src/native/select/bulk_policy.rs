//! Translation of dev/src/native/select/bulk_policy.h.
pub fn direct_copy(bytes: u64, align: u64, wide: bool) -> bool {
    bytes <= 32 || (bytes <= 64 && align >= 8) || (wide && bytes <= 256)
}

pub fn always_direct_zero(bytes: u64, wide: bool) -> bool {
    bytes == 1 || bytes == 2 || bytes == 4 || bytes == 8 || bytes == 16 || (wide && bytes <= 256)
}
