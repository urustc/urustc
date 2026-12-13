//! Translation of dev/src/asm/module_conditions.cpp.
use super::assembly_module_expression_h::{ExpressionSymbols, module_expression};
use super::assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine};
use crate::compat::byte_string::ByteString;

fn trim(mut text: ByteString) -> Result<ByteString, ModuleError> {
    let bytes = text.as_bytes();
    let Some(first) = bytes
        .iter()
        .position(|&c| !matches!(c, b' ' | b'\t' | b'\r'))
    else {
        return Ok(ByteString::new());
    };
    let last = bytes
        .iter()
        .rposition(|&c| !matches!(c, b' ' | b'\t' | b'\r'))
        .unwrap();
    text.move_assign(ByteString::from_bytes(&bytes[first..=last])?);
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && matches!(bytes[0], b'\'' | b'"') && bytes[0] == bytes[bytes.len() - 1] {
        text.move_assign(ByteString::from_bytes(&bytes[1..bytes.len() - 1])?);
    }
    Ok(text)
}

fn strings(kind: &[u8], cursor: &mut ModuleCursor<'_>) -> Result<bool, ModuleError> {
    let a;
    let b;
    if matches!(kind, b".ifeqs" | b".ifnes") {
        a = cursor.quoted()?;
        if !cursor.take(b',') {
            return Err(cursor.fail_literal(b"string conditional requires a comma"));
        }
        b = cursor.quoted()?;
        cursor.finish()?;
    } else {
        let text = cursor.rest()?;
        let text = text.as_bytes();
        let mut comma = None;
        let mut quote = 0;
        let mut escape = false;
        for (i, &c) in text.iter().enumerate() {
            if quote != 0 {
                if c == quote && !escape {
                    quote = 0;
                }
                escape = c == b'\\' && !escape;
            } else if matches!(c, b'\'' | b'"') {
                quote = c;
            } else if c == b',' {
                comma = Some(i);
                break;
            }
        }
        let Some(comma) = comma else {
            return Err(cursor.fail_literal(b"string conditional requires two arguments"));
        };
        a = trim(ByteString::from_bytes(&text[..comma])?)?;
        b = trim(ByteString::from_bytes(&text[comma + 1..])?)?;
    }
    Ok((a.as_bytes() == b.as_bytes()) == matches!(kind, b".ifc" | b".ifeqs"))
}

pub fn module_text_condition(kind: &[u8]) -> bool {
    matches!(
        kind,
        b".ifb" | b".ifnb" | b".ifc" | b".ifnc" | b".ifeqs" | b".ifnes"
    )
}

pub fn module_condition(
    kind: &[u8],
    cursor: &mut ModuleCursor<'_>,
    line: &ModuleLine,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<bool, ModuleError> {
    if matches!(kind, b".ifb" | b".ifnb") {
        let blank = cursor.end();
        cursor.rest()?;
        return Ok(blank == (kind == b".ifb"));
    }
    if module_text_condition(kind) {
        if !line.symbols.is_empty() || !line.labels.is_empty() {
            return Err(cursor.fail_literal(b"typed symbol is not an absolute string expression"));
        }
        return strings(kind, cursor);
    }
    if !matches!(
        kind,
        b".if" | b".ifne" | b".ifeq" | b".ifge" | b".ifgt" | b".ifle" | b".iflt"
    ) {
        return Err(cursor.fail(&ByteString::concat(
            b"module conditional is not implemented: ",
            kind,
        )?));
    }
    let value = module_expression(line, cursor.position(), Some(symbols))? as i64;
    Ok(match kind {
        b".ifeq" => value == 0,
        b".ifge" => value >= 0,
        b".ifgt" => value > 0,
        b".ifle" => value <= 0,
        b".iflt" => value < 0,
        _ => value != 0,
    })
}
