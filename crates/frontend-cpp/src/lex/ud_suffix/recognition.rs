//! Translation of dev/src/lex/ud_suffix.cpp.

use super::char_classes_h::{IsIdentifierContinue, IsIdentifierStart};
use super::utf8_h::{DecodeUtf8, Utf8DecodeStatus};

/// text supplies length readable bytes. A zero length reads nothing.
pub fn IsUserDefinedSuffix(text: &[u8], length: u32, reserved: bool) -> bool {
    if length == 0 || (text[0] != b'_' && !(reserved && IsIdentifierStart(text[0] as i32, false))) {
        return false;
    }
    let bytes = text;
    let mut i = 1u32;
    while i < length {
        if bytes[i as usize] < 0x80 {
            if !IsIdentifierContinue(bytes[i as usize] as i32, false) {
                return false;
            }
            i += 1;
            continue;
        }
        let c = DecodeUtf8(&bytes[i as usize..], (length - i) as usize);
        if c.status != Utf8DecodeStatus::Ok || !IsIdentifierContinue(c.code_point as i32, false) {
            return false;
        }
        i += c.length;
    }
    true
}
