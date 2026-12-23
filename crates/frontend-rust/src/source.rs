//! Source input: reading bytes, validating UTF-8 and normalizing newlines.

use std::fmt;
use std::io::{self, Read};
use std::path::PathBuf;

/// Where a source file comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Stdin,
    File(PathBuf),
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Input::Stdin => f.write_str("standard input"),
            Input::File(path) => write!(f, "{}", path.display()),
        }
    }
}

#[derive(Debug)]
pub enum LoadError {
    Read {
        input: String,
        error: io::Error,
    },
    /// The offset is in the original input bytes.
    InvalidUtf8 {
        offset: usize,
    },
    TooLarge {
        input: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Read { input, error } => write!(f, "cannot read {input}: {error}"),
            LoadError::InvalidUtf8 { offset } => write!(f, "invalid UTF-8 at byte {offset}"),
            LoadError::TooLarge { input } => {
                write!(f, "cannot read {input}: source exceeds {} bytes", u32::MAX)
            }
        }
    }
}

/// Reads `input` and returns its normalized text.
pub fn load(input: &Input) -> Result<String, LoadError> {
    let bytes = match input {
        Input::Stdin => {
            let mut bytes = Vec::new();
            io::stdin().lock().read_to_end(&mut bytes).map(|_| bytes)
        }
        Input::File(path) => std::fs::read(path),
    };
    text(input, bytes)
}

/// The normalized text of the `bytes` read from `input`.
pub fn text(input: &Input, bytes: io::Result<Vec<u8>>) -> Result<String, LoadError> {
    let bytes = bytes.map_err(|error| LoadError::Read {
        input: input.to_string(),
        error,
    })?;
    let text = normalize(bytes)?;
    if u32::try_from(text.len()).is_err() {
        return Err(LoadError::TooLarge {
            input: input.to_string(),
        });
    }
    Ok(text)
}

/// Validates UTF-8 and converts each CRLF pair to LF in a single pass. Lone
/// CR bytes are kept, so `\r\r\n` becomes `\r\n`. A BOM is kept; spans count
/// its bytes.
///
/// The input buffer is reused: LF-only text is validated once and not copied;
/// CRLF text is compacted in place and validated again, which avoids holding
/// a second copy of the source.
pub fn normalize(bytes: Vec<u8>) -> Result<String, LoadError> {
    let text = String::from_utf8(bytes).map_err(|error| LoadError::InvalidUtf8 {
        offset: error.utf8_error().valid_up_to(),
    })?;
    Ok(normalize_crlf(text))
}

/// The offset of the first `byte` of `bytes` at or after `at`, read
/// eight bytes at a step: a unit's text is scanned whole for its line
/// ends, and a byte at a time that scan costs as much as lexing it.
pub fn find_byte(bytes: &[u8], mut at: usize, byte: u8) -> Option<usize> {
    const LOW: u64 = 0x0101_0101_0101_0101;
    const HIGH: u64 = 0x8080_8080_8080_8080;
    let pattern = LOW * u64::from(byte);
    while let Some(chunk) = bytes.get(at..at + 8) {
        let mut word = [0; 8];
        word.copy_from_slice(chunk);
        // A zero byte of `word` is a match; the lowest flagged byte is
        // exact (a borrow can only flag bytes above a match).
        let word = u64::from_le_bytes(word) ^ pattern;
        let hit = word.wrapping_sub(LOW) & !word & HIGH;
        if hit != 0 {
            return Some(at + (hit.trailing_zeros() / 8) as usize);
        }
        at += 8;
    }
    let rest = bytes.get(at..)?;
    rest.iter().position(|&b| b == byte).map(|found| at + found)
}

/// Computes the byte offsets of every line start (`0` followed by `pos + 1`
/// for each `b'\n'` in `src`) in one SWAR 8-byte-chunk pass.
pub fn line_starts(src: &[u8]) -> Vec<u32> {
    const LOW: u64 = 0x0101_0101_0101_0101;
    const HIGH: u64 = 0x8080_8080_8080_8080;
    const NL: u64 = LOW * (b'\n' as u64);
    let mut starts = Vec::with_capacity(src.len() / 32 + 2);
    starts.push(0);
    let (chunks, rem) = src.as_chunks::<8>();
    let mut base = 0u32;
    for &chunk in chunks {
        let word = u64::from_le_bytes(chunk) ^ NL;
        let mut hit = word.wrapping_sub(LOW) & !word & HIGH;
        while hit != 0 {
            let lane = hit.trailing_zeros() >> 3;
            starts.push(base + lane + 1);
            hit &= hit - 1;
        }
        base += 8;
    }
    for (i, &b) in rem.iter().enumerate() {
        if b == b'\n' {
            starts.push(base + i as u32 + 1);
        }
    }
    starts
}

pub fn normalize_crlf(text: String) -> String {
    let mut from = 0;
    let first = loop {
        let Some(found) = find_byte(text.as_bytes(), from, b'\r') else {
            return text;
        };
        if text.as_bytes().get(found + 1) == Some(&b'\n') {
            break found;
        }
        from = found + 1;
    };
    let mut bytes = text.into_bytes();
    let mut write = first;
    for read in first..bytes.len() {
        let byte = bytes[read];
        if byte == b'\r' && bytes.get(read + 1) == Some(&b'\n') {
            continue;
        }
        bytes[write] = byte;
        write += 1;
    }
    bytes.truncate(write);
    // Removing ASCII CR bytes keeps the text valid UTF-8.
    String::from_utf8(bytes).expect("CRLF normalization preserves UTF-8")
}

/// The end of the token at `lo` of `text`, or of the character there.
pub fn token_end(text: &str, lo: usize) -> usize {
    use crate::lexer::{Lexer, TokenKind};
    let next = text[lo..].chars().next().map_or(0, char::len_utf8);
    match Lexer::at(text, lo).next_token() {
        Some(Ok(token)) if token.kind != TokenKind::Whitespace => token.span.hi as usize,
        _ => lo + next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bytes_as_a_byte_scan_does() {
        // Every length around the step, every position of the byte, and
        // bytes that differ from it in one bit on either side.
        for len in 0..40 {
            for hit in 0..=len {
                for near in *b"\x0b\x8a\x00\xff" {
                    let mut text = vec![near; len];
                    if hit < len {
                        text[hit] = b'\n';
                    }
                    for from in 0..=len + 1 {
                        let expected = (text.iter().enumerate())
                            .find(|&(at, &b)| at >= from && b == b'\n')
                            .map(|(at, _)| at);
                        assert_eq!(find_byte(&text, from, b'\n'), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn normalizes_crlf_once() {
        assert_eq!(normalize(b"a\r\nb".to_vec()).unwrap(), "a\nb");
        assert_eq!(normalize(b"\r\r\n\n".to_vec()).unwrap(), "\r\n\n");
        assert_eq!(normalize(b"\r\n\r\n".to_vec()).unwrap(), "\n\n");
        assert_eq!(normalize(b"\r".to_vec()).unwrap(), "\r");
        assert_eq!(normalize(b"x\r\n".to_vec()).unwrap(), "x\n");
        assert_eq!(normalize(Vec::new()).unwrap(), "");
    }

    #[test]
    fn reports_invalid_utf8_in_original_offsets() {
        for (bytes, offset) in [
            (&b"a\r\n\xff"[..], 3),
            (b"\xc3", 0),
            (b"ab\xe2\x80", 2),
            (b"\xed\xa0\x80", 0),
        ] {
            match normalize(bytes.to_vec()) {
                Err(LoadError::InvalidUtf8 { offset: found }) => assert_eq!(found, offset),
                other => panic!("unexpected {other:?}"),
            }
        }
    }
}
