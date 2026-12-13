//! Translation of dev/src/asm/module_substitution.cpp.
use super::assembly_module_expand_h::Bindings;
use super::assembly_module_text_h::{ModuleError, ModuleLine, append_module_line, module_slice};
use crate::compat::{byte_string::ByteString, decimal};

fn identifier(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'$')
}

fn append(to: &mut ModuleLine, from: &ModuleLine) -> Result<(), ModuleError> {
    if to.text.len() + from.text.len() > 64 * 1024 * 1024 {
        return Err(ModuleError::assembly(
            b"macro substitution exceeds byte limit",
            to.line,
            1,
        ));
    }
    append_module_line(to, from)
}

pub(super) fn substitute_module(
    line: &ModuleLine,
    bindings: &Bindings<'_>,
    unique: u64,
    iteration: u64,
) -> Result<ModuleLine, ModuleError> {
    let mut result = ModuleLine::default();
    result.line = line.line;
    let text = line.text.as_bytes();
    let (mut use_index, mut label) = (0, 0);
    let mut i = 0;
    while i < text.len() {
        if use_index < line.symbols.len() && line.symbols[use_index].first as usize == i {
            let symbol = &line.symbols[use_index];
            use_index += 1;
            append(&mut result, &module_slice(line, i as u32, symbol.count)?)?;
            i += symbol.count as usize;
            continue;
        }
        if label < line.labels.len() && line.labels[label].first as usize == i {
            let count = line.labels[label].count;
            label += 1;
            append(&mut result, &module_slice(line, i as u32, count)?)?;
            i += count as usize;
            continue;
        }
        if text[i] != b'\\' || i + 1 == text.len() {
            result.text.push_back(text[i])?;
            i += 1;
            continue;
        }
        let next = text[i + 1];
        if matches!(next, b'@' | b'+') {
            result.text.append(
                decimal::unsigned(if next == b'@' { unique } else { iteration })?.as_bytes(),
            )?;
            i += 2;
        } else if next == b'(' && i + 2 < text.len() && text[i + 2] == b')' {
            i += 3;
        } else {
            let mut end = i + 1;
            while end < text.len() && identifier(text[end]) {
                end += 1;
            }
            let key = ByteString::from_bytes(&text[i + 1..end])?;
            if let Some((value, _)) = bindings.find_ref_by(|stored| (*stored).cmp(key.as_bytes())) {
                append(&mut result, &value.borrow())?;
                i = end;
            } else {
                result.text.push_back(text[i])?;
                i += 1;
            }
        }
    }
    Ok(result)
}
