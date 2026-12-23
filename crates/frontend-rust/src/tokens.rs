//! Text adapter for `--emit-tokens`: formats typed tokens as records.
//!
//! Each token becomes `KIND START END "SPELLING"`; a successful run ends with
//! `eof LENGTH`. Records go to the shared chunked [`Records`] buffer as the
//! lexer produces tokens, so output memory stays bounded however long a
//! token is.

use std::io::Write;

use crate::lexer::{Lexer, Token, TokenKind};
use crate::records::{EmitError, Records};

/// Writes the records for every token of `src` (normalized source text) to
/// `out`, which needs no buffering of its own. On a lexical error the records
/// before the error are written and the EOF record is omitted.
pub fn emit_tokens(src: &str, out: &mut impl Write) -> Result<(), EmitError> {
    let mut records = Records::new(out);
    for token in Lexer::new(src) {
        match token {
            Ok(token) => record(&mut records, src.as_bytes(), token)?,
            Err(error) => {
                return Err(EmitError::Source {
                    offset: error.offset,
                    message: error.kind.message(),
                    written: records.flush(),
                });
            }
        }
    }
    records.finish(src.len() as u32)?;
    Ok(())
}

fn record<W: Write>(records: &mut Records<'_, W>, src: &[u8], token: Token) -> std::io::Result<()> {
    records.push(label(token.kind).as_bytes());
    records.field_u32(token.span.lo);
    records.field_u32(token.span.hi);
    records.field_quoted(&src[token.span.range()])?;
    records.end()
}

/// The record label for a token kind.
pub fn label(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Whitespace => "whitespace",
        TokenKind::LineComment => "line-comment",
        TokenKind::BlockComment => "block-comment",
        TokenKind::OuterLineDoc => "outer-line-doc",
        TokenKind::InnerLineDoc => "inner-line-doc",
        TokenKind::OuterBlockDoc => "outer-block-doc",
        TokenKind::InnerBlockDoc => "inner-block-doc",
        TokenKind::Ident => "identifier",
        TokenKind::RawIdent => "raw-identifier",
        TokenKind::Lifetime => "lifetime",
        TokenKind::RawLifetime => "raw-lifetime",
        TokenKind::UnknownPrefix | TokenKind::UnknownPrefixLifetime => "unknown-prefix",
        TokenKind::Opaque => "opaque",
        TokenKind::Integer => "integer",
        TokenKind::Float => "float",
        TokenKind::Char => "character",
        TokenKind::Byte => "byte",
        TokenKind::Str => "string",
        TokenKind::ByteStr => "byte-string",
        TokenKind::CStr => "c-string",
        TokenKind::RawStr => "raw-string",
        TokenKind::RawByteStr => "raw-byte-string",
        TokenKind::RawCStr => "raw-c-string",
        TokenKind::Punct(_) => "punctuation",
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;
    use crate::records::CHUNK;

    fn records(src: &str) -> String {
        let mut out = Vec::new();
        let result = emit_tokens(src, &mut out);
        assert!(result.is_ok());
        String::from_utf8(out).unwrap()
    }

    /// The records of `src`, formatted one byte at a time.
    fn reference(src: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for token in Lexer::new(src) {
            let Ok(token) = token else { return out };
            let (lo, hi) = (token.span.lo, token.span.hi);
            out.extend_from_slice(format!("{} {lo} {hi} \"", label(token.kind)).as_bytes());
            for &b in &src.as_bytes()[token.span.range()] {
                match b {
                    b'"' | b'\\' => out.extend_from_slice(&[b'\\', b]),
                    b'\n' => out.extend_from_slice(b"\\n"),
                    b'\r' => out.extend_from_slice(b"\\r"),
                    b'\t' => out.extend_from_slice(b"\\t"),
                    0x20..=0x7E => out.push(b),
                    _ => out.extend_from_slice(format!("\\x{b:02x}").as_bytes()),
                }
            }
            out.extend_from_slice(b"\"\n");
        }
        out.extend_from_slice(format!("eof {}\n", src.len()).as_bytes());
        out
    }

    #[test]
    fn formats_records_and_eof() {
        assert_eq!(records(""), "eof 0\n");
        assert_eq!(
            records("fn x()"),
            "identifier 0 2 \"fn\"\nwhitespace 2 3 \" \"\nidentifier 3 4 \"x\"\n\
             punctuation 4 5 \"(\"\npunctuation 5 6 \")\"\neof 6\n"
        );
    }

    #[test]
    fn chunks_long_output_and_long_tokens() {
        let plain = format!("// {}\n", "a".repeat(3 * CHUNK));
        let escaped = format!("/* {} */", "é\t".repeat(CHUNK));
        let mixed = format!("\"{}\"", "x\"".repeat(CHUNK));
        let many = "fn f(x: u8) -> &'static str { \"é\" }\n".repeat(10_000);
        for src in [&plain, &escaped, &mixed, &many] {
            let mut sink = io::sink();
            let mut records = Records::new(&mut sink);
            let capacity = records.buf.capacity();
            for token in Lexer::new(src) {
                record(&mut records, src.as_bytes(), token.unwrap()).unwrap();
            }
            assert_eq!(records.buf.capacity(), capacity, "the buffer grew");
            let mut out = Vec::new();
            assert!(emit_tokens(src, &mut out).is_ok());
            assert!(out == reference(src));
        }
    }

    #[test]
    fn keeps_records_before_a_lexical_error() {
        let mut out = Vec::new();
        let result = emit_tokens("a \\", &mut out);
        assert!(matches!(
            result,
            Err(EmitError::Source {
                offset: 2,
                written: Ok(()),
                ..
            })
        ));
        assert_eq!(out, b"identifier 0 1 \"a\"\nwhitespace 1 2 \" \"\n");
        // Records that span several chunks before the error are all kept.
        let src = format!("{}\\", "x ".repeat(CHUNK));
        let mut out = Vec::new();
        let result = emit_tokens(&src, &mut out);
        assert!(matches!(
            result,
            Err(EmitError::Source { offset, written: Ok(()), .. }) if offset as usize == src.len() - 1
        ));
        assert!(out == reference(&src));
    }

    #[test]
    fn reports_write_failures() {
        struct Full;
        impl Write for Full {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::StorageFull.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        // A lexical error is still reported when its records cannot be written.
        assert!(matches!(
            emit_tokens("a \"x", &mut Full),
            Err(EmitError::Source {
                offset: 2,
                written: Err(_),
                ..
            })
        ));
        // A failed chunk stops lexing.
        let src = format!("{}\\", "x ".repeat(CHUNK));
        assert!(matches!(
            emit_tokens(&src, &mut Full),
            Err(EmitError::Write(_))
        ));
        assert!(matches!(
            emit_tokens("", &mut Full),
            Err(EmitError::Write(_))
        ));
    }
}
