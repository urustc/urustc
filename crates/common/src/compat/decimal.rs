// SPDX-License-Identifier: Apache-2.0
//! `std::to_string` for 64-bit integers, and the decimal digit writer shared
//! by the stream and number-formatting helpers of this directory.
//!
//! The text is first written into a 20-byte stack scratch. The string is then
//! grown once, from empty, to exactly the final length with the string growth
//! rule, so a result of up to 15 characters makes no request and one of 16 to
//! 20 characters makes a single 31-byte request (capacity 30).

use super::byte_string::{ByteString, StringError};

/// The two-character spellings of 00 to 99, in order.
const PAIRS: &[u8; 200] = b"\
00010203040506070809\
10111213141516171819\
20212223242526272829\
30313233343536373839\
40414243444546474849\
50515253545556575859\
60616263646566676869\
70717273747576777879\
80818283848586878889\
90919293949596979899";

/// Writes the decimal digits of `value`, with no leading zeros and `0` for
/// zero, at the end of `scratch`, and returns the index of the first digit.
/// Twenty places hold every u64 (`u64::MAX` has 20 digits).
pub(super) fn write_digits(mut value: u64, scratch: &mut [u8; 20]) -> usize {
    let mut start = scratch.len();
    while value >= 100 {
        let pair = (value % 100) as usize * 2;
        value /= 100;
        start -= 2;
        scratch[start] = PAIRS[pair];
        scratch[start + 1] = PAIRS[pair + 1];
    }
    if value >= 10 {
        let pair = value as usize * 2;
        start -= 2;
        scratch[start] = PAIRS[pair];
        scratch[start + 1] = PAIRS[pair + 1];
    } else {
        start -= 1;
        scratch[start] = b'0' + value as u8;
    }
    start
}

/// Writes `value` as an optional `-` followed by the digits of its magnitude,
/// and returns the index of the first character. `i64::MIN` needs no
/// negation: its magnitude is taken as an unsigned value.
pub(super) fn write_signed(value: i64, scratch: &mut [u8; 20]) -> usize {
    let mut start = write_digits(value.unsigned_abs(), scratch);
    if value < 0 {
        // A magnitude of at most 2^63 has at most 19 digits, so start >= 1.
        start -= 1;
        scratch[start] = b'-';
    }
    start
}

/// A new string holding `characters`, grown once from empty.
fn text(characters: &[u8]) -> Result<ByteString, StringError> {
    let mut text = ByteString::new();
    text.append(characters)?;
    Ok(text)
}

pub fn signed(value: i64) -> Result<ByteString, StringError> {
    let mut scratch = [0; 20];
    let start = write_signed(value, &mut scratch);
    text(&scratch[start..])
}

pub fn unsigned(value: u64) -> Result<ByteString, StringError> {
    let mut scratch = [0; 20];
    let start = write_digits(value, &mut scratch);
    text(&scratch[start..])
}
