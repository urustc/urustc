//! Translation of dev/src/support/unicode/utf8.cpp.

use super::utf8_h::{Utf8DecodeStatus, Utf8Decoded};
use crate::compat::byte_string::{ByteString, StringError};
use std::ffi::CStr;

fn IsContinuationByte(byte: u8) -> bool {
    (byte & 0xC0) == 0x80
}

fn Failure(status: Utf8DecodeStatus) -> Utf8Decoded {
    Utf8Decoded {
        status,
        code_point: 0,
        length: 0,
    }
}

/// bytes must supply available readable bytes and available must be at least 1.
pub fn DecodeUtf8(bytes: &[u8], available: usize) -> Utf8Decoded {
    let lead = bytes[0];
    if lead < 0x80 {
        return Utf8Decoded {
            status: Utf8DecodeStatus::Ok,
            code_point: lead as u32,
            length: 1,
        };
    }

    let length: u32;
    let mut value: u32;
    if (0xC2..=0xDF).contains(&lead) {
        length = 2;
        value = (lead & 0x1F) as u32;
    } else if (0xE0..=0xEF).contains(&lead) {
        length = 3;
        value = (lead & 0x0F) as u32;
    } else if (0xF0..=0xF4).contains(&lead) {
        length = 4;
        value = (lead & 0x07) as u32;
    } else {
        return Failure(Utf8DecodeStatus::InvalidLeadingByte);
    }

    if available < length as usize {
        for byte_entry in bytes[..available].iter().skip(1) {
            if !IsContinuationByte(*byte_entry) {
                return Failure(Utf8DecodeStatus::InvalidContinuationByte);
            }
        }
        return Failure(Utf8DecodeStatus::Truncated);
    }

    for i in 1..length {
        if !IsContinuationByte(bytes[i as usize]) {
            return Failure(Utf8DecodeStatus::InvalidContinuationByte);
        }
        value = (value << 6) | (bytes[i as usize] & 0x3F) as u32;
    }

    const kMinimumForLength: [u32; 5] = [0, 0, 0x80, 0x800, 0x10000];
    if value < kMinimumForLength[length as usize]
        || value > 0x10FFFF
        || (0xD800..=0xDFFF).contains(&value)
    {
        return Failure(Utf8DecodeStatus::InvalidScalarValue);
    }

    Utf8Decoded {
        status: Utf8DecodeStatus::Ok,
        code_point: value,
        length,
    }
}

pub fn DescribeUtf8DecodeStatus(status: Utf8DecodeStatus) -> &'static CStr {
    match status {
        Utf8DecodeStatus::Ok => c"valid UTF-8",
        Utf8DecodeStatus::InvalidLeadingByte => c"invalid UTF-8 leading byte",
        Utf8DecodeStatus::InvalidContinuationByte => c"invalid UTF-8 continuation byte",
        Utf8DecodeStatus::Truncated => c"truncated UTF-8 character",
        Utf8DecodeStatus::InvalidScalarValue => c"invalid UTF-8 scalar value",
        _ => c"invalid UTF-8",
    }
}

pub fn AppendUtf8(out: &mut ByteString, code_point: u32) -> Result<(), StringError> {
    if code_point < 0x80 {
        crate::compat::cpp_try!(out.push_back(code_point as u8));
    } else if code_point < 0x800 {
        crate::compat::cpp_try!(out.push_back((0xC0 | (code_point >> 6)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | (code_point & 0x3F)) as u8));
    } else if code_point < 0x10000 {
        crate::compat::cpp_try!(out.push_back((0xE0 | (code_point >> 12)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | ((code_point >> 6) & 0x3F)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | (code_point & 0x3F)) as u8));
    } else {
        crate::compat::cpp_try!(out.push_back((0xF0 | (code_point >> 18)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | ((code_point >> 12) & 0x3F)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | ((code_point >> 6) & 0x3F)) as u8));
        crate::compat::cpp_try!(out.push_back((0x80 | (code_point & 0x3F)) as u8));
    }
    Ok(())
}
