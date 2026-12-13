//! Translation of dev/src/asm/module_text.cpp.
use super::asm_model_h::{Bits, Dialect, SymbolReference};
use super::assembly_module_text_h::{ModuleCursor, ModuleError, ModuleLine};
use super::assembly_parser_h::{LabelUse, SymbolUse};
use crate::compat::{
    byte_string::{ByteString, StringError},
    vector,
};

pub fn append_symbol_use(
    source: &mut ByteString,
    symbols: &mut Vec<SymbolUse>,
    reference: SymbolReference,
) -> Result<(), StringError> {
    let marker = b"__cppgm_symbol";
    vector::push(
        symbols,
        SymbolUse {
            first: source.len() as u32,
            count: marker.len() as u32,
            reference,
        },
    )?;
    source.append(marker)?;
    Ok(())
}

fn identifier(text: &ByteString) -> bool {
    let mut seen = false;
    let mut trailing = false;
    for &c in text.as_bytes() {
        if matches!(c, b' ' | b'\t' | b'\r') {
            trailing = trailing || seen;
        } else if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'$' | b'\\' | b'@') {
            if trailing {
                return false;
            }
            seen = true;
        } else {
            return false;
        }
    }
    seen
}

fn digit(c: u8) -> u32 {
    u32::from(match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 16,
    })
}

fn named_escape(c: u8) -> u8 {
    match c {
        b'b' => 8,
        b'f' => 12,
        b'n' => b'\n',
        b'r' => b'\r',
        b't' => b'\t',
        _ => c,
    }
}

pub fn module_character(source: &[u8], position: &mut usize, value: &mut u8) -> bool {
    if *position + 1 >= source.len() || source[*position] != b'\'' {
        return false;
    }
    let mut end = *position + 1;
    let mut c = source[end];
    end += 1;
    if c == b'\\' {
        if end == source.len() {
            return false;
        }
        c = named_escape(source[end]);
        end += 1;
    }
    if source.get(end) == Some(&b'\'') {
        end += 1;
    }
    *position = end;
    *value = c;
    true
}

fn slice_spans<Use: Copy>(
    input: &[Use],
    first: u32,
    count: u32,
    line: u32,
    offsets: impl Fn(&mut Use) -> (&mut u32, u32),
) -> Result<Vec<Use>, ModuleError> {
    let end = u64::from(first) + u64::from(count);
    let begin = input.partition_point(|&span| *offsets(&mut { span }).0 < first);
    if begin != 0 {
        let mut span = input[begin - 1];
        let (at, size) = offsets(&mut span);
        if u64::from(*at) + u64::from(size) > u64::from(first) {
            return Err(ModuleError::assembly(
                b"assembly slice splits a typed operand",
                line,
                1,
            ));
        }
    }
    let mut output = Vec::new();
    for &mut_span in &input[begin..] {
        let mut span = mut_span;
        let (at, size) = offsets(&mut span);
        if u64::from(*at) >= end {
            break;
        }
        if u64::from(*at) + u64::from(size) > end {
            return Err(ModuleError::assembly(
                b"assembly slice splits a typed operand",
                line,
                1,
            ));
        }
        *at -= first;
        vector::push(&mut output, span)?;
    }
    Ok(output)
}

pub fn module_slice(line: &ModuleLine, first: u32, count: u32) -> Result<ModuleLine, ModuleError> {
    let mut result = ModuleLine::default();
    result.line = line.line;
    let start = first as usize;
    let end = start + (count as usize).min(line.text.len() - start);
    result.text = ByteString::from_bytes(&line.text.as_bytes()[start..end])?;
    result.symbols = slice_spans(&line.symbols, first, count, line.line, |span| {
        (&mut span.first, span.count)
    })?;
    result.labels = slice_spans(&line.labels, first, count, line.line, |span| {
        (&mut span.first, span.count)
    })?;
    Ok(result)
}

pub fn append_module_line(target: &mut ModuleLine, source: &ModuleLine) -> Result<(), ModuleError> {
    let offset = target.text.len() as u32;
    target.text.append(source.text.as_bytes())?;
    for mut span in source.symbols.iter().copied() {
        span.first = span.first.wrapping_add(offset);
        vector::push(&mut target.symbols, span)?;
    }
    for mut span in source.labels.iter().copied() {
        span.first = span.first.wrapping_add(offset);
        vector::push(&mut target.labels, span)?;
    }
    Ok(())
}

pub fn module_lines(
    text: &ByteString,
    symbols: &[SymbolUse],
    labels: &[LabelUse],
    dialect: Dialect,
) -> Result<Vec<ModuleLine>, ModuleError> {
    let text = text.as_bytes();
    let mut result = Vec::new();
    let mut uncommented = ByteString::new();
    let mut first = 0;
    let (mut line, mut first_line) = (1u32, 1u32);
    let (mut quote, mut escape) = (0, false);
    let mut append =
        |source: &[u8], first: usize, end: usize, first_line: u32| -> Result<(), ModuleError> {
            let mut entry = ModuleLine::default();
            entry.text = ByteString::from_bytes(&source[first..end])?;
            entry.line = first_line;
            entry.symbols = slice_spans(
                symbols,
                first as u32,
                (end - first) as u32,
                first_line,
                |span| (&mut span.first, span.count),
            )?;
            entry.labels = slice_spans(
                labels,
                first as u32,
                (end - first) as u32,
                first_line,
                |span| (&mut span.first, span.count),
            )?;
            if entry
                .text
                .as_bytes()
                .iter()
                .any(|&c| !matches!(c, b' ' | b'\t' | b'\r'))
            {
                vector::push(&mut result, entry)?;
            }
            Ok(())
        };
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == 0 {
            return Err(ModuleError::assembly(b"NUL in module assembly", line, 1));
        }
        let current = if uncommented.is_empty() {
            text
        } else {
            uncommented.as_bytes()
        };
        if quote != 0 {
            if !escape && c == quote {
                quote = 0;
            }
            escape = !escape && c == b'\\';
        } else if c == b'"' {
            quote = c;
        } else if c == b'\'' {
            let directive = current[first..]
                .iter()
                .position(|&c| !matches!(c, b' ' | b'\t' | b'\r'));
            if let Some(directive) = directive
                .map(|start| first + start)
                .filter(|&start| start < i)
                && [b".ifc ".as_slice(), b".ifnc ", b".ifc\t", b".ifnc\t"]
                    .iter()
                    .any(|prefix| current[directive..].starts_with(prefix))
            {
                quote = c;
            } else {
                let mut end = i;
                let mut value = 0;
                if !module_character(text, &mut end, &mut value) {
                    return Err(ModuleError::assembly(
                        b"incomplete assembly character constant",
                        line,
                        1,
                    ));
                }
                line =
                    line.wrapping_add(text[i..end].iter().filter(|&&c| c == b'\n').count() as u32);
                i = end - 1;
            }
        } else if c == b'/' && text.get(i + 1) == Some(&b'*') {
            let Some(end) = text[i + 2..].windows(2).position(|part| part == b"*/") else {
                return Err(ModuleError::assembly(
                    b"unterminated assembly block comment",
                    line,
                    1,
                ));
            };
            let end = i + 2 + end;
            if uncommented.is_empty() {
                uncommented = ByteString::from_bytes(text)?;
            }
            line = line.wrapping_add(text[i..end].iter().filter(|&&c| c == b'\n').count() as u32);
            uncommented.as_mut_bytes()[i..end + 2].fill(b' ');
            i = end + 1;
        } else if (c == b'/' && text.get(i + 1) == Some(&b'/'))
            || (c == b'#' && dialect != Dialect::AArch64)
        {
            append(current, first, i, first_line)?;
            while i < text.len() && text[i] != b'\n' {
                i += 1;
            }
            if i == text.len() {
                first = i;
                break;
            }
            first = i + 1;
            line = line.wrapping_add(1);
            first_line = line;
        } else if c == b'\n'
            || c == b';'
            || (c == b':' && identifier(&ByteString::from_bytes(&current[first..i])?))
        {
            append(current, first, i + usize::from(c == b':'), first_line)?;
            first = i + 1;
            first_line = line.wrapping_add(u32::from(c == b'\n'));
        }
        if c == b'\n' {
            line = line.wrapping_add(1);
        }
        i += 1;
    }
    if quote != 0 {
        return Err(ModuleError::assembly(
            b"unterminated module string",
            line,
            1,
        ));
    }
    let current = if uncommented.is_empty() {
        text
    } else {
        uncommented.as_bytes()
    };
    append(current, first, text.len(), first_line)?;
    Ok(result)
}

impl ModuleCursor<'_> {
    pub fn space(&mut self) {
        while matches!(self.current(0), b' ' | b'\t' | b'\r') {
            self.advance(1);
        }
    }

    pub fn take(&mut self, c: u8) -> bool {
        self.space();
        let text = self.source_;
        if self.position_ == text.len() || text[self.position_] != c {
            return false;
        }
        self.advance(1);
        true
    }

    pub fn end(&mut self) -> bool {
        self.space();
        self.position_ == self.source_.len()
    }

    pub fn numeric(&mut self) -> bool {
        self.space();
        let text = self.source_;
        self.position_ < text.len()
            && (text[self.position_].is_ascii_digit()
                || matches!(text[self.position_], b'-' | b'+' | b'(' | b'~' | b'\''))
    }

    pub fn numbered_label(&mut self) -> bool {
        self.space();
        let text = self.source_;
        let mut end = self.position_;
        while text.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if end == self.position_ || !matches!(text.get(end), Some(b'f' | b'b')) {
            return false;
        }
        let next = text.get(end + 1).copied().unwrap_or(0);
        !next.is_ascii_alphanumeric() && !matches!(next, b'_' | b'.' | b'$')
    }

    pub fn quoted_start(&mut self) -> bool {
        self.space();
        let text = self.source_;
        self.position_ < text.len() && text[self.position_] == b'"'
    }

    pub fn word(&mut self) -> Result<ByteString, ModuleError> {
        self.space();
        let first = self.position_;
        let text = self.source_;
        while self.position_ < text.len() {
            let c = text[self.position_];
            if !c.is_ascii_alphanumeric() && !matches!(c, b'_' | b'.' | b'$') {
                break;
            }
            self.advance(1);
        }
        if first == self.position_ {
            return Err(self.fail_literal(b"expected module assembly identifier"));
        }
        Ok(ByteString::from_bytes(&text[first..self.position_])?)
    }

    fn number_as<const WIDE: bool>(&mut self) -> Result<u128, ModuleError> {
        self.space();
        let negative = self.take(b'-');
        if !negative {
            self.take(b'+');
        }
        let text = self.source_;
        if self.current(0) == b'\'' {
            let mut end = self.position_;
            let mut value = 0;
            if !module_character(text, &mut end, &mut value) {
                return Err(self.fail_literal(b"incomplete assembly character constant"));
            }
            self.position_ = end;
            let value = u128::from(value);
            return Ok(if negative {
                value.wrapping_neg()
            } else {
                value
            });
        }
        let mut base = 10;
        if self.position_ + 1 < text.len() && text[self.position_] == b'0' {
            base = match text[self.position_ + 1] {
                b'x' | b'X' => 16,
                b'b' | b'B' => 2,
                _ => 8,
            };
            if base != 8 {
                self.advance(2);
            }
        }
        let mut value = 0u128;
        let mut seen = false;
        while self.position_ < text.len() && digit(text[self.position_]) < base {
            let part = digit(text[self.position_]);
            self.advance(1);
            if WIDE {
                if value > (u128::MAX - u128::from(part)) / u128::from(base) {
                    return Err(self.fail_literal(b"module integer exceeds 128 bits"));
                }
            } else if value as u64 > (u64::MAX - u64::from(part)) / u64::from(base) {
                return Err(self.fail_literal(b"module integer exceeds 64 bits"));
            }
            value = value * u128::from(base) + u128::from(part);
            seen = true;
        }
        if !seen {
            return Err(self.fail_literal(b"expected module integer"));
        }
        let mut unsigned_suffix = false;
        let mut long_suffixes = 0;
        while self.position_ < text.len() {
            match text[self.position_] | 0x20 {
                b'u' if !unsigned_suffix => unsigned_suffix = true,
                b'l' if long_suffixes < 2 => long_suffixes += 1,
                _ => break,
            }
            self.advance(1);
        }
        Ok(if negative {
            value.wrapping_neg()
        } else {
            value
        })
    }

    pub fn number(&mut self) -> Result<u64, ModuleError> {
        Ok(self.number_as::<false>()? as u64)
    }

    pub fn wide_number(&mut self) -> Result<Bits, ModuleError> {
        let value = self.number_as::<true>()?;
        Ok(Bits {
            low: value as u64,
            high: (value >> 64) as u64,
        })
    }

    pub fn quoted(&mut self) -> Result<ByteString, ModuleError> {
        if !self.take(b'"') {
            return Err(self.fail_literal(b"expected module string"));
        }
        let text = self.source_;
        let mut result = ByteString::new();
        while self.position_ < text.len() {
            let mut c = text[self.position_];
            self.advance(1);
            if c == b'"' {
                return Ok(result);
            }
            if c == b'\\' {
                if self.position_ == text.len() {
                    return Err(self.fail_literal(b"unterminated module escape"));
                }
                c = text[self.position_];
                self.advance(1);
                c = match c {
                    b'0'..=b'7' => {
                        let mut value = c - b'0';
                        for _ in 1..3 {
                            if self.position_ == text.len()
                                || !matches!(text[self.position_], b'0'..=b'7')
                            {
                                break;
                            }
                            value = value
                                .wrapping_mul(8)
                                .wrapping_add(text[self.position_] - b'0');
                            self.advance(1);
                        }
                        value
                    }
                    b'x' => {
                        let first = self.position_;
                        let mut value = 0u8;
                        while self.position_ < text.len() && digit(text[self.position_]) < 16 {
                            value = value
                                .wrapping_mul(16)
                                .wrapping_add(digit(text[self.position_]) as u8);
                            self.advance(1);
                        }
                        if self.position_ == first {
                            return Err(
                                self.fail_literal(b"hexadecimal module escape requires a digit")
                            );
                        }
                        value
                    }
                    b'b' => 8,
                    b'f' => 12,
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'\\' | b'"' => c,
                    _ => return Err(self.fail_literal(b"unsupported module string escape")),
                };
            }
            result.push_back(c)?;
        }
        Err(self.fail_literal(b"unterminated module string"))
    }

    pub fn symbol_use(&self) -> Option<&SymbolUse> {
        self.symbols_?
            .iter()
            .find(|&span| span.first == self.position())
            .map(|v| v as _)
    }

    pub fn rest(&mut self) -> Result<ByteString, ModuleError> {
        self.space();
        let value = ByteString::from_bytes(&self.source_[self.position_..])?;
        self.position_ = self.source_.len();
        Ok(value)
    }

    pub fn finish(&mut self) -> Result<(), ModuleError> {
        if !self.end() {
            return Err(self.fail_literal(b"unexpected token in module directive"));
        }
        Ok(())
    }

    pub fn fail(&self, message: &ByteString) -> ModuleError {
        ModuleError::assembly(message.as_bytes(), self.line(), self.column())
    }

    pub fn fail_literal(&self, message: &[u8]) -> ModuleError {
        // An implicit temporary std::string is constructed for the call,
        // then the borrowed message is copied into the AssemblyError.
        match ByteString::from_bytes(message) {
            Ok(message) => self.fail(&message),
            Err(error) => error.into(),
        }
    }
}
