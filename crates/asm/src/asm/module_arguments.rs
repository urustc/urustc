//! Translation of dev/src/asm/module_arguments.cpp.
use super::{
    asm_model_h::Dialect,
    assembly_module_text_h::{
        ModuleError, ModuleLine, append_module_line, is_space, module_character, module_slice,
    },
};
use crate::compat::{byte_string::ByteString, vector};

fn argument(
    line: &ModuleLine,
    mut first: usize,
    mut end: usize,
) -> Result<ModuleLine, ModuleError> {
    let text = line.text.as_bytes();
    while first < end && is_space(text[first]) {
        first += 1;
    }
    while end > first && is_space(text[end - 1]) {
        end -= 1;
    }
    let input = module_slice(line, first as u32, (end - first) as u32)?;
    let mut result = ModuleLine::default();
    result.line = line.line;
    let text = input.text.as_bytes();
    let mut quoted = false;
    let (mut use_index, mut label) = (0, 0);
    let mut i = 0;
    while i < text.len() {
        if use_index < input.symbols.len() && input.symbols[use_index].first as usize == i {
            let mut span = input.symbols[use_index];
            use_index += 1;
            let count = span.count as usize;
            span.first = result.text.len() as u32;
            vector::push(&mut result.symbols, span)?;
            result.text.append(&text[i..(i + count).min(text.len())])?;
            i += count;
            continue;
        } else if label < input.labels.len() && input.labels[label].first as usize == i {
            let count = input.labels[label].count;
            label += 1;
            append_module_line(&mut result, &module_slice(&input, i as u32, count)?)?;
            i += count as usize;
            continue;
        } else if text[i] == b'"' {
            if quoted && i + 1 < text.len() && text[i + 1] == b'"' {
                result.text.push_back(b'"')?;
                i += 1;
            } else {
                quoted = !quoted;
            }
        } else if quoted
            && text[i] == b'\\'
            && i + 1 < text.len()
            && matches!(text[i + 1], b'"' | b'\\')
        {
            i += 1;
            result.text.push_back(text[i])?;
        } else {
            result.text.push_back(text[i])?;
        }
        i += 1;
    }
    Ok(result)
}

pub fn module_arguments(
    line: &ModuleLine,
    first: u32,
    mut starts: Option<&mut Vec<u32>>,
    dialect: Dialect,
) -> Result<Vec<ModuleLine>, ModuleError> {
    let mut result = Vec::new();
    let text = line.text.as_bytes();
    let mut push = |mut begin: usize, end: usize| -> Result<(), ModuleError> {
        while begin < end && is_space(text[begin]) {
            begin += 1;
        }
        if let Some(starts) = starts.as_deref_mut() {
            vector::push(starts, begin as u32)?;
        }
        vector::push(&mut result, argument(line, begin, end)?)?;
        Ok(())
    };
    let mut begin = first as usize;
    let mut closing = Vec::new();
    let (mut quote, mut escape, mut emitted, mut trailing) = (false, false, false, false);
    let mut i = first as usize;
    while i < text.len() {
        let c = text[i];
        if quote {
            if !escape && c == b'"' {
                quote = false;
            }
            escape = !escape && c == b'\\';
        } else if c == b'"' {
            quote = true;
        } else if c == b'\'' {
            let mut end = i;
            let mut value = 0;
            if !module_character(text, &mut end, &mut value) {
                return Err(ModuleError::assembly(
                    b"incomplete assembly character constant",
                    line.line,
                    (i as u32).wrapping_add(1),
                ));
            }
            i = end - 1;
        } else if matches!(c, b'(' | b'[') {
            if closing.len() == 64 {
                return Err(ModuleError::assembly(
                    b"macro argument nesting exceeds limit",
                    line.line,
                    (i as u32).wrapping_add(1),
                ));
            }
            vector::push(&mut closing, if c == b'(' { b')' } else { b']' })?;
        } else if matches!(c, b')' | b']') {
            if closing.last() != Some(&c) {
                return Err(ModuleError::assembly(
                    b"unbalanced macro argument",
                    line.line,
                    (i as u32).wrapping_add(1),
                ));
            }
            closing.pop();
        } else if closing.is_empty() && (c == b',' || is_space(c)) {
            if c != b',' {
                let (mut next, mut previous) = (i + 1, i);
                while next < text.len() && is_space(text[next]) {
                    next += 1;
                }
                while previous > begin && is_space(text[previous - 1]) {
                    previous -= 1;
                }
                let continuation = if dialect == Dialect::AArch64 {
                    b"=:|&^*/\0".as_slice()
                } else {
                    b"=:|&^\0".as_slice()
                };
                if (next < text.len() && continuation.contains(&text[next]))
                    || (previous > begin && continuation.contains(&text[previous - 1]))
                {
                    i += 1;
                    continue;
                }
                if dialect == Dialect::AArch64
                    && ((next + 1 < text.len()
                        && matches!(text[next], b'+' | b'-')
                        && is_space(text[next + 1]))
                        || (previous > begin && matches!(text[previous - 1], b'+' | b'-')))
                {
                    i += 1;
                    continue;
                }
            }
            let part = ByteString::from_bytes(&text[begin..i])?;
            let present = part
                .as_bytes()
                .iter()
                .any(|&c| !matches!(c, b' ' | b'\t' | b'\r'));
            if present || (c == b',' && !emitted) {
                push(begin, i)?;
                emitted = true;
            }
            if c == b',' {
                emitted = false;
                trailing = true;
            } else if present {
                trailing = false;
            }
            begin = i + 1;
        }
        i += 1;
    }
    if quote || !closing.is_empty() {
        return Err(ModuleError::assembly(
            b"unbalanced macro argument",
            line.line,
            first.wrapping_add(1),
        ));
    }
    if ByteString::from_bytes(&text[begin..])?
        .as_bytes()
        .iter()
        .any(|&c| !matches!(c, b' ' | b'\t' | b'\r'))
        || trailing
    {
        push(begin, text.len())?;
    }
    Ok(result)
}
