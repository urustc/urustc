//! Translation of dev/src/machine/exact_division.h.

pub fn odd_inverse(odd: u64) -> u64 {
    let mut x = odd;
    for _k in 0..5 {
        x = x.wrapping_mul(2u64.wrapping_sub(odd.wrapping_mul(x)));
    }
    x
}
