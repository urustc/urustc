// SPDX-License-Identifier: Apache-2.0
//! Compiler metric formatting; the underlying host services use the host leaf.

pub use urc_host::host_metrics::*;

/// `os << value` for a long: decimal digits with a leading `-` for negative
/// values. `i64::MIN` fills all 20 bytes. No request is made.
pub fn decimal_long(value: i64, buffer: &mut [u8; 20]) -> &[u8] {
    let start = super::decimal::write_signed(value, buffer);
    &buffer[start..]
}

/// The decimal digits of a value of the target, which a `usize` of the
/// compiler may not hold. No request is made.
pub fn decimal_unsigned(value: u64, buffer: &mut [u8; 20]) -> &[u8] {
    let start = super::decimal::write_digits(value, buffer);
    &buffer[start..]
}
