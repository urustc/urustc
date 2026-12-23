//! Text adapter for `--emit-literals`: formats decoded literal values as
//! records.
//!
//! The view pulls the lexer tokens, decodes each literal token with the
//! typed decoder and formats the value. It never reparses another view's
//! text. Non-literal tokens are skipped. One scratch buffer, reused
//! across literals, holds text whose escapes change its bytes.

use std::io::{self, Write};

use crate::lexer::{Lexer, Span};
use crate::literal::{self, Literal};
use crate::records::{EmitError, Records};

/// Writes the records for every literal of `src` (normalized source text)
/// to `out`, which needs no buffering of its own. On a lexical or literal
/// error the records before the error are written; the failed literal and
/// the EOF record are omitted.
pub fn emit_literals(src: &str, out: &mut impl Write) -> Result<(), EmitError> {
    let mut records = Records::new(out);
    let mut scratch = Vec::new();
    for token in Lexer::new(src) {
        let (offset, message) = match token {
            Ok(token) => match literal::decode(src, token, &mut scratch) {
                Ok(None) => continue,
                Ok(Some(value)) => {
                    record(&mut records, token.span, value)?;
                    continue;
                }
                Err(error) => (error.offset, error.kind.message()),
            },
            Err(error) => (error.offset, error.kind.message()),
        };
        return Err(EmitError::Source {
            offset,
            message,
            written: records.flush(),
        });
    }
    records.finish(src.len() as u32)?;
    Ok(())
}

/// Appends the record of a decoded literal: `LABEL START END VALUE...`
/// and the line end. `--emit-ast` reuses it for its `value` records.
pub(crate) fn record<W: Write>(
    records: &mut Records<'_, W>,
    span: Span,
    value: Literal<'_>,
) -> io::Result<()> {
    let label: &[u8] = match value {
        Literal::Int(_) => b"integer",
        Literal::Float(_) => b"float",
        Literal::Bool(_) => b"boolean",
        Literal::Char(_) => b"character",
        Literal::Byte(_) => b"byte",
        Literal::Str(_) => b"string",
        Literal::ByteStr(_) => b"byte-string",
        Literal::CStr(_) => b"c-string",
    };
    records.push(label);
    records.field_u32(span.lo);
    records.field_u32(span.hi);
    match value {
        Literal::Int(int) => {
            records.push(b" ");
            records.push(int.ty.map_or("infer", |ty| ty.name()).as_bytes());
            records.field_u128(int.magnitude);
        }
        Literal::Float(float) => match float.ty {
            None => {
                records.push(b" infer");
                records.field_quoted(float.decimal.as_bytes())?;
            }
            Some(ty) => {
                records.push(b" ");
                records.push(ty.name().as_bytes());
                records.field_hex(float.bits(ty), ty.bits() / 4);
            }
        },
        Literal::Bool(value) => records.push(if value { b" true" } else { b" false" }),
        Literal::Char(c) => {
            records.push(b" U+");
            let code = u32::from(c);
            for shift in (0..6).rev() {
                records.push(&[b"0123456789ABCDEF"[(code >> (4 * shift) & 0xF) as usize]]);
            }
        }
        Literal::Byte(b) => records.field_hex(u128::from(b), 2),
        Literal::Str(text) => text_fields(records, text.as_bytes(), false)?,
        Literal::ByteStr(bytes) => text_fields(records, bytes, false)?,
        Literal::CStr(bytes) => text_fields(records, bytes, true)?,
    }
    records.end()
}

/// ` BYTE_COUNT "BYTES"`; a C string adds its implicit NUL to both.
fn text_fields<W: Write>(records: &mut Records<'_, W>, bytes: &[u8], nul: bool) -> io::Result<()> {
    // Literal contents are shorter than the source, which fits in u32.
    records.field_u32(bytes.len() as u32 + u32::from(nul));
    records.push(b" \"");
    records.quoted(bytes)?;
    if nul {
        records.push(b"\\x00");
    }
    records.push(b"\"");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::CHUNK;

    fn view(src: &str) -> (String, Option<(u32, &'static str)>) {
        let mut out = Vec::new();
        let error = match emit_literals(src, &mut out) {
            Ok(()) => None,
            Err(EmitError::Source {
                offset,
                message,
                written,
            }) => {
                written.unwrap();
                Some((offset, message))
            }
            Err(EmitError::Write(error)) => panic!("{error}"),
        };
        (String::from_utf8(out).unwrap(), error)
    }

    #[test]
    fn handout_example() {
        assert_eq!(
            view("42 0.1f32 \"é\" c\"x\"").0,
            "integer 0 2 infer 42\nfloat 3 9 f32 0x3dcccccd\nstring 10 14 2 \"\\xc3\\xa9\"\n\
             c-string 15 19 2 \"x\\x00\"\neof 19\n"
        );
    }

    #[test]
    fn formats_every_value_kind() {
        let (out, error) = view(
            "1u8 2.5 1e1_f16 1f64 1f128 true false r#true 'é' b'\\xff' \"\" b\"\\\\\" cr\"\" \
             18446744073709551616",
        );
        assert_eq!(error, None);
        assert_eq!(
            out,
            "integer 0 3 u8 1\nfloat 4 7 infer \"2.5\"\nfloat 8 15 f16 0x4900\n\
             float 16 20 f64 0x3ff0000000000000\n\
             float 21 26 f128 0x3fff0000000000000000000000000000\nboolean 27 31 true\n\
             boolean 32 37 false\ncharacter 45 49 U+0000E9\nbyte 50 57 0xff\n\
             string 58 60 0 \"\"\nbyte-string 61 66 1 \"\\\\\"\nc-string 67 71 1 \"\\x00\"\n\
             integer 72 92 infer 18446744073709551616\neof 92\n"
        );
    }

    #[test]
    fn keeps_records_before_an_error() {
        assert_eq!(
            view("42 \"ok\" \"\\q\" 99"),
            (
                "integer 0 2 infer 42\nstring 3 7 2 \"ok\"\n".to_string(),
                Some((8, "invalid escape"))
            )
        );
        // A lexical error reports the lexer's diagnostic.
        assert_eq!(
            view("1 \"open"),
            (
                "integer 0 1 infer 1\n".to_string(),
                Some((2, "unterminated quoted literal"))
            )
        );
        // Records spanning several chunks before the error are all kept.
        let src = format!("{}0x", "7 ".repeat(CHUNK));
        let (out, error) = view(&src);
        assert_eq!(
            error,
            Some((src.len() as u32 - 2, "numeric literal has no digits"))
        );
        assert_eq!(out.lines().count(), CHUNK);
    }

    #[test]
    fn long_strings_stay_chunked() {
        let src = format!(
            "\"{}\\n\" b\"{}\"",
            "é".repeat(CHUNK),
            "a".repeat(3 * CHUNK)
        );
        let mut sink = io::sink();
        let mut records = Records::new(&mut sink);
        let capacity = records.buf.capacity();
        let mut scratch = Vec::new();
        for token in Lexer::new(&src) {
            let token = token.unwrap();
            if let Some(value) = literal::decode(&src, token, &mut scratch).unwrap() {
                record(&mut records, token.span, value).unwrap();
            }
        }
        assert_eq!(records.buf.capacity(), capacity, "the buffer grew");
    }
}
