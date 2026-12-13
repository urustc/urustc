//! Translation of dev/src/aarch64/logical_immediate.h.

// A logical immediate is a rotated run of ones repeated across the register.
pub fn logical_immediate(mut bits: u64, width: u32, field: &mut u32) -> bool {
    if width == 32 {
        bits = u64::from(bits as u32);
    }
    if bits == 0 || bits == (u64::MAX >> (64 - width)) {
        return false;
    }
    let mut size = width;
    while size > 2 {
        let half = (1u64 << (size / 2)) - 1;
        if (bits & half) != (bits >> (size / 2)) {
            break;
        }
        bits &= half;
        size /= 2;
    }
    let starts = bits & !((bits << 1) | (bits >> (size - 1)));
    if starts == 0 || (starts & (starts - 1)) != 0 {
        return false;
    }
    let rotation = (size - starts.trailing_zeros()) & (size - 1);
    let imms = (size.wrapping_mul(2).wrapping_neg() & 63) | (bits.count_ones() - 1);
    *field = (u32::from(size == 64) << 22) | (rotation << 16) | (imms << 10);
    true
}
