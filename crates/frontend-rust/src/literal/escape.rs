//! Character, byte, string, byte-string and C-string contents.
//!
//! The contents are the bytes between the quotes of a lexer token, after
//! the lexer normalized CRLF to LF, so every remaining CR is bare. Errors
//! follow the order of the Rust 1.98.0 escaper (`rustc-literal-escaper`
//! 0.0.8): units are decoded left to right and the first invalid one is
//! reported. Within a `\u{...}` escape, syntax errors come before value
//! errors.

use super::LiteralErrorKind as E;

/// The unit rules of a quoted literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Unicode text, `'c'` and `"s"`: `\x` escapes are ASCII.
    Text,
    /// Bytes, `b'c'` and `b"s"`: ASCII characters, any `\x` byte and no
    /// `\u` escapes.
    Bytes,
    /// C strings, `c"s"`: Unicode text and any `\x` byte, but no NUL.
    C,
}

/// One decoded escape.
enum Unit {
    Byte(u8),
    Char(char),
}

/// Whether a content byte needs more than copying in `mode`: an escape, a
/// bare CR, or a byte `mode` rejects.
#[inline]
fn special(b: u8, mode: Mode) -> bool {
    match mode {
        Mode::Text => matches!(b, b'\\' | b'\r'),
        Mode::Bytes => matches!(b, b'\\' | b'\r' | 0x80..),
        Mode::C => matches!(b, b'\\' | b'\r' | 0),
    }
}

/// The error for a special byte that is not a backslash.
fn reject(b: u8) -> E {
    match b {
        b'\r' => E::BareCarriageReturn,
        0 => E::NulInCStr,
        _ => E::NonAsciiInByte,
    }
}

/// The contents of a cooked string literal.
pub fn cooked_str<'a>(body: &'a str, scratch: &'a mut Vec<u8>) -> Result<&'a str, E> {
    let bytes = body.as_bytes();
    let Some(first) = bytes.iter().position(|&b| special(b, Mode::Text)) else {
        return Ok(body);
    };
    unescape(bytes, first, Mode::Text, scratch)?;
    // Plain runs end at ASCII bytes and escapes append whole scalars, so
    // the decoded bytes are UTF-8.
    Ok(std::str::from_utf8(scratch).expect("decoded text is UTF-8"))
}

/// The contents of a cooked byte-string or C-string literal (without the
/// C string's implicit NUL).
pub fn cooked<'a>(body: &'a str, mode: Mode, scratch: &'a mut Vec<u8>) -> Result<&'a [u8], E> {
    let bytes = body.as_bytes();
    let Some(first) = bytes.iter().position(|&b| special(b, mode)) else {
        return Ok(bytes);
    };
    unescape(bytes, first, mode, scratch)?;
    Ok(scratch)
}

/// The offset in the contents `body` of a cooked string literal of what
/// it writes at byte `decoded` of its text.
pub fn written(body: &str, decoded: usize) -> usize {
    let bytes = body.as_bytes();
    let (mut i, mut len) = (0, 0);
    while i < bytes.len() {
        if bytes[i] == b'\\' && bytes.get(i + 1) == Some(&b'\n') {
            i += 2;
            while matches!(bytes.get(i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                i += 1;
            }
            continue;
        }
        if len >= decoded {
            break;
        }
        (len, i) = match bytes[i] {
            b'\\' => match escape(bytes, i, Mode::Text) {
                Ok((Unit::Char(c), next)) => (len + c.len_utf8(), next),
                Ok((Unit::Byte(_), next)) => (len + 1, next),
                Err(_) => break,
            },
            _ => (len + 1, i + 1),
        };
    }
    i
}

/// Decodes `bytes` into `scratch`, whose previous contents are discarded.
/// `first` is the first special byte. Decoding never lengthens the text, so
/// `scratch` grows at most once per literal.
fn unescape(bytes: &[u8], first: usize, mode: Mode, scratch: &mut Vec<u8>) -> Result<(), E> {
    scratch.clear();
    scratch.reserve(bytes.len());
    let mut plain = 0;
    let mut i = first;
    while i < bytes.len() {
        let b = bytes[i];
        if !special(b, mode) {
            i += 1;
            continue;
        }
        if b != b'\\' {
            return Err(reject(b));
        }
        scratch.extend_from_slice(&bytes[plain..i]);
        if bytes.get(i + 1) == Some(&b'\n') {
            // A string continuation skips the LF and the ASCII whitespace
            // after it; other whitespace (including form feed) is kept.
            i += 2;
            while matches!(bytes.get(i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                i += 1;
            }
        } else {
            let (unit, next) = escape(bytes, i, mode)?;
            match unit {
                Unit::Byte(b) => scratch.push(b),
                Unit::Char(c) => {
                    scratch.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
            }
            i = next;
        }
        plain = i;
    }
    scratch.extend_from_slice(&bytes[plain..]);
    Ok(())
}

/// Checks the contents of a raw literal, which has no escapes.
pub fn check_raw(body: &str, mode: Mode) -> Result<&str, E> {
    let rejected = |b: u8| match mode {
        Mode::Text => b == b'\r',
        Mode::Bytes => b == b'\r' || b >= 0x80,
        Mode::C => b == b'\r' || b == 0,
    };
    match body.bytes().find(|&b| rejected(b)) {
        Some(b) => Err(reject(b)),
        None => Ok(body),
    }
}

/// The scalar of a character literal's contents.
pub fn char_value(body: &str) -> Result<char, E> {
    let bytes = body.as_bytes();
    let (c, end) = match bytes.first() {
        None => return Err(E::CharCount),
        Some(b'\\') => match escape(bytes, 0, Mode::Text)? {
            // Text-mode `\x` escapes are ASCII.
            (Unit::Byte(b), end) => (char::from(b), end),
            (Unit::Char(c), end) => (c, end),
        },
        Some(&b) => {
            single_plain(b)?;
            let c = body.chars().next().expect("nonempty contents");
            (c, c.len_utf8())
        }
    };
    if end == bytes.len() {
        Ok(c)
    } else {
        Err(E::CharCount)
    }
}

/// The byte of a byte literal's contents.
pub fn byte_value(body: &str) -> Result<u8, E> {
    let bytes = body.as_bytes();
    let (b, end) = match bytes.first() {
        None => return Err(E::ByteCount),
        Some(b'\\') => match escape(bytes, 0, Mode::Bytes)? {
            (Unit::Byte(b), end) => (b, end),
            (Unit::Char(_), _) => unreachable!("byte mode rejects Unicode escapes"),
        },
        Some(&b) => {
            single_plain(b)?;
            if b >= 0x80 {
                return Err(E::NonAsciiInByte);
            }
            (b, 1)
        }
    };
    if end == bytes.len() {
        Ok(b)
    } else {
        Err(E::ByteCount)
    }
}

/// Checks the first unescaped character of a character or byte literal.
fn single_plain(b: u8) -> Result<(), E> {
    match b {
        b'\n' | b'\t' | b'\'' => Err(E::MustEscape),
        b'\r' => Err(E::BareCarriageReturn),
        _ => Ok(()),
    }
}

/// Decodes the escape whose backslash is at `i`. Returns the unit and the
/// index after the escape.
fn escape(bytes: &[u8], i: usize, mode: Mode) -> Result<(Unit, usize), E> {
    let byte = match bytes.get(i + 1) {
        // The lexer pairs every backslash with the character after it.
        None => return Err(E::InvalidEscape),
        Some(b'0') if mode == Mode::C => return Err(E::NulInCStr),
        Some(b'0') => 0,
        Some(b'n') => b'\n',
        Some(b'r') => b'\r',
        Some(b't') => b'\t',
        Some(b'\\') => b'\\',
        Some(b'\'') => b'\'',
        Some(b'"') => b'"',
        Some(b'x') => {
            let value = hex_digit(bytes.get(i + 2))? << 4 | hex_digit(bytes.get(i + 3))?;
            match mode {
                Mode::Text if value >= 0x80 => return Err(E::HexEscapeNotAscii),
                Mode::C if value == 0 => return Err(E::NulInCStr),
                _ => return Ok((Unit::Byte(value), i + 4)),
            }
        }
        Some(b'u') => {
            let (value, end) = unicode_escape(bytes, i + 2)?;
            if mode == Mode::Bytes {
                return Err(E::UnicodeEscapeInByte);
            }
            let c = char::from_u32(value).ok_or(E::UnicodeNotScalar)?;
            if mode == Mode::C && c == '\0' {
                return Err(E::NulInCStr);
            }
            return Ok((Unit::Char(c), end));
        }
        Some(_) => return Err(E::InvalidEscape),
    };
    Ok((Unit::Byte(byte), i + 2))
}

/// One digit of a `\x` escape.
fn hex_digit(b: Option<&u8>) -> Result<u8, E> {
    let b = *b.ok_or(E::ShortHexEscape)?;
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(E::InvalidHexDigit),
    }
}

/// The value of the `{...}` part of a `\u` escape that starts at `i`, and
/// the index after its `}`. Underscores may follow the first digit and do
/// not count toward the six-digit limit.
fn unicode_escape(bytes: &[u8], mut i: usize) -> Result<(u32, usize), E> {
    if bytes.get(i) != Some(&b'{') {
        return Err(E::UnicodeNoBrace);
    }
    i += 1;
    let mut value = match bytes.get(i) {
        None => return Err(E::UnterminatedUnicodeEscape),
        Some(b'_') => return Err(E::InvalidUnicodeDigit),
        Some(b'}') => return Err(E::EmptyUnicodeEscape),
        Some(&b) => unicode_digit(b)?,
    };
    let mut digits = 1;
    loop {
        i += 1;
        match bytes.get(i) {
            None => return Err(E::UnterminatedUnicodeEscape),
            Some(b'_') => {}
            Some(b'}') if digits > 6 => return Err(E::OverlongUnicodeEscape),
            Some(b'}') => return Ok((value, i + 1)),
            Some(&b) => {
                let digit = unicode_digit(b)?;
                digits += 1;
                if digits <= 6 {
                    value = value << 4 | digit;
                }
            }
        }
    }
}

fn unicode_digit(b: u8) -> Result<u32, E> {
    // Bytes from 0x80 map to U+0080..U+00FF, none of which is a digit.
    char::from(b).to_digit(16).ok_or(E::InvalidUnicodeDigit)
}
