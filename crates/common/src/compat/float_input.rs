// SPDX-License-Identifier: Apache-2.0
//! `std::istringstream(text) >> value` for float, double and long double, in
//! the classic locale.
//!
//! Each extraction reads from the start of the stored text. After leading
//! white space it finds the characters a number may contain: an optional
//! sign, digits, one point, and an exponent mark after a mantissa digit
//! with its optional sign. A conversion that does not use all of that text
//! gives zero, and an overflow gives the largest finite value of the
//! result's sign.
//!
//! Float and double use the standard library's correctly rounded `parse`,
//! which for every such text accepts exactly what the C library's `strtof`
//! and `strtod` consume completely, and gives the same value in the
//! default rounding mode the host never changes. Long double uses
//! `strtold` on a terminated copy of the text.

use super::byte_string::{ByteString, StringError};
use super::long_double::{self, LongDouble};
use std::ffi::CStr;

/// The largest finite long double's significand and biased exponent.
#[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
const LONG_DOUBLE_MAX_SIGNIFICAND: u64 = u64::MAX;
#[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
const LONG_DOUBLE_MAX_EXPONENT: u16 = 0x7ffe;

pub struct FloatInput {
    text: ByteString,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// The numeric text accepted from `input`, or None when the input is empty
/// or white space only (the extraction does not run).
fn accepted_text(input: &[u8]) -> Option<&str> {
    let start = input.iter().position(|&byte| !is_space(byte))?;
    let text = &input[start..];
    let mut end = 0;
    if let [b'+' | b'-', ..] = text {
        end = 1;
    }
    let mut mantissa = false;
    let mut point = false;
    let mut exponent = false;
    while let Some(&byte) = text.get(end) {
        match byte {
            b'0'..=b'9' => mantissa = true,
            b'.' if !point && !exponent => point = true,
            b'e' | b'E' if !exponent && mantissa => {
                exponent = true;
                if let Some(b'+' | b'-') = text.get(end + 1) {
                    end += 1;
                }
            }
            _ => break,
        }
        end += 1;
    }
    // Only ASCII bytes were accepted.
    std::str::from_utf8(&text[..end]).ok()
}

impl FloatInput {
    /// Copies `text`: no request up to 15 bytes, otherwise exactly
    /// length + 1 bytes.
    pub fn new(text: &[u8]) -> Result<Self, StringError> {
        Ok(Self {
            text: ByteString::from_bytes(text)?,
        })
    }

    pub fn extract_float(&mut self) -> Option<f32> {
        let text = accepted_text(self.text.as_bytes())?;
        Some(match text.parse::<f32>() {
            Err(_) => 0.0,
            Ok(value) if value.is_infinite() => f32::MAX.copysign(value),
            Ok(value) => value,
        })
    }

    pub fn extract_double(&mut self) -> Option<f64> {
        let text = accepted_text(self.text.as_bytes())?;
        Some(match text.parse::<f64>() {
            Err(_) => 0.0,
            Ok(value) if value.is_infinite() => f64::MAX.copysign(value),
            Ok(value) => value,
        })
    }

    /// None also when the terminated copy of the text cannot be made.
    pub fn extract_long_double(&mut self) -> Option<LongDouble> {
        let text = accepted_text(self.text.as_bytes())?;
        let copy = ByteString::from_bytes(text.as_bytes()).ok()?;
        // The text is ASCII digits, signs, '.' and 'e' or 'E': its only NUL
        // is the terminator.
        let terminated = CStr::from_bytes_until_nul(copy.as_bytes_with_nul()).ok()?;
        let (value, consumed) = long_double::scan_long_double(terminated);
        Some(if consumed == 0 || consumed != text.len() {
            LongDouble::ZERO
        } else if value.is_infinite() {
            #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
            {
                LongDouble::from_double(f64::MAX).copy_sign(value)
            }
            #[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
            {
                let sign = u16::from(value.is_sign_negative()) << 15;
                LongDouble::from_words(LONG_DOUBLE_MAX_SIGNIFICAND, LONG_DOUBLE_MAX_EXPONENT | sign)
            }
        } else {
            value
        })
    }
}
