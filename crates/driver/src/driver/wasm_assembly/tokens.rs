//! Translation of dev/src/wasm/assembly_tokens.cpp.

use super::{
    pp_token_h::{PPTokenKind, kHashPunctuator, kLeadingSpace, kStartOfLine},
    wasm_assembly_parser_h::{AssemblyError, Line, LineToken, Parser},
    wasm_mir_h::{Error, WasmError},
};
use crate::compat::{byte_string::ByteString, vector};

impl<'a> Line<'a> {
    pub(super) fn token(&self) -> Result<&LineToken<'a>, Error> {
        if self.empty() {
            return Err(
                WasmError::from_literal(b"unexpected end of Wasm assembly statement")?.into(),
            );
        }
        Ok(&self.tokens[self.at])
    }

    pub(super) fn at(&self, spelling: &[u8]) -> Result<bool, Error> {
        Ok(!self.empty() && self.token()?.spelling() == spelling)
    }

    pub(super) fn accept(&mut self, spelling: &[u8]) -> Result<bool, Error> {
        if !self.at(spelling)? {
            return Ok(false);
        }
        self.at += 1;
        Ok(true)
    }

    pub(super) fn expect(&mut self, spelling: &[u8]) -> Result<(), Error> {
        if !self.accept(spelling)? {
            let mut message = ByteString::from_bytes(b"expected '")?;
            message.append(spelling)?;
            message.append(b"' in Wasm assembly")?;
            return Err(WasmError::new(&message)?.into());
        }
        Ok(())
    }

    pub(super) fn word(&mut self) -> Result<ByteString, Error> {
        if self.empty()
            || (self.token()?.record().kind != PPTokenKind::Identifier && !self.at(b".")?)
        {
            return Err(WasmError::from_literal(b"expected a Wasm assembly name")?.into());
        }
        let mut result = ByteString::new();
        loop {
            result.append(self.token()?.spelling())?;
            self.at += 1;
            if self.empty()
                || (self.token()?.record().flags & kLeadingSpace) != 0
                || !(self.token()?.record().kind == PPTokenKind::Identifier
                    || self.at(b".")?
                    || (self.token()?.record().kind == PPTokenKind::PPNumber
                        && self.token()?.spelling()[0] == b'.'))
            {
                break;
            }
        }
        Ok(result)
    }

    pub(super) fn integer(&mut self) -> Result<u64, Error> {
        let negative = self.accept(b"-")?;
        if !negative {
            self.accept(b"+")?;
        }
        let number = self.token()?;
        if number.record().kind != PPTokenKind::PPNumber {
            return Err(WasmError::from_literal(b"expected an integer in Wasm assembly")?.into());
        }
        let digits = number.spelling();
        let mut value = 0;
        let mut base = 10;
        let mut begin = 0;
        if digits.len() > 2 && digits[0] == b'0' && matches!(digits[1], b'x' | b'X') {
            base = 16;
            begin = 2;
        }
        for &c in &digits[begin..] {
            let digit = match c {
                b'0'..=b'9' => u64::from(c - b'0'),
                b'a'..=b'f' => u64::from(c - b'a' + 10),
                b'A'..=b'F' => u64::from(c - b'A' + 10),
                _ => base,
            };
            if digit >= base || value > (u64::MAX - digit) / base {
                return Err(WasmError::from_literal(
                    b"invalid or overflowing integer in Wasm assembly",
                )?
                .into());
            }
            value = value * base + digit;
        }
        self.at += 1;
        Ok(if negative {
            0u64.wrapping_sub(value)
        } else {
            value
        })
    }

    pub(super) fn string(&mut self) -> Result<ByteString, Error> {
        let literal = self.token()?;
        let spelling = literal.spelling();
        if literal.record().kind != PPTokenKind::StringLiteral
            || spelling.len() < 2
            || spelling[0] != b'"'
        {
            return Err(
                WasmError::from_literal(b"expected an ordinary string in Wasm assembly")?.into(),
            );
        }
        let mut result = ByteString::new();
        let mut i = 1;
        while i + 1 < spelling.len() {
            let mut c = spelling[i];
            if c == b'\\' {
                i += 1;
                c = spelling[i];
                match c {
                    b'n' => c = b'\n',
                    b'r' => c = b'\r',
                    b't' => c = b'\t',
                    b'0'..=b'7' => {
                        let mut byte = u32::from(c - b'0');
                        for _ in 1..3 {
                            if i + 2 >= spelling.len() || !matches!(spelling[i + 1], b'0'..=b'7') {
                                break;
                            }
                            i += 1;
                            byte = byte * 8 + u32::from(spelling[i] - b'0');
                        }
                        if byte > 255 {
                            return Err(WasmError::from_literal(
                                b"overflowing assembly string escape",
                            )?
                            .into());
                        }
                        c = byte as u8;
                    }
                    b'\\' | b'"' => {}
                    _ => {
                        return Err(WasmError::from_literal(
                            b"unsupported Wasm assembly string escape",
                        )?
                        .into());
                    }
                }
            }
            result.push_back(c)?;
            i += 1;
        }
        self.at += 1;
        Ok(result)
    }

    pub(super) fn done(&self) -> Result<(), Error> {
        if !self.empty() {
            return Err(
                WasmError::from_literal(b"unexpected operand in Wasm assembly statement")?.into(),
            );
        }
        Ok(())
    }
}

impl<'a> Parser<'a, '_> {
    pub(super) fn next_line(&mut self, line: &mut Line<'a>) -> Result<bool, AssemblyError> {
        *line = Line::default();
        if !self.started {
            self.next = Some(self.demand_token()?);
            self.started = true;
        }
        while let Some(next) = self.next {
            let record = next.record();
            if record.kind == PPTokenKind::EndOfFile {
                break;
            }
            if !line.tokens.is_empty() && (record.flags & kStartOfLine) != 0 {
                break;
            }
            if record.punctuator == kHashPunctuator {
                loop {
                    let next = self.demand_token()?;
                    self.next = Some(next);
                    if next.record().kind == PPTokenKind::EndOfFile
                        || (next.record().flags & kStartOfLine) != 0
                    {
                        break;
                    }
                }
                if !line.tokens.is_empty() {
                    break;
                }
                continue;
            }
            if record.kind != PPTokenKind::WhitespaceSequence && record.kind != PPTokenKind::NewLine
            {
                vector::push(&mut line.tokens, next)?;
            }
            self.next = Some(self.demand_token()?);
        }
        if line.tokens.is_empty() {
            return Ok(false);
        }
        *self.location = line.tokens[0].record().begin;
        Ok(true)
    }
}
