#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/resource_embedding.cpp.

use super::controlling_expression_h::{
    ControllingExpressionStatus, ExpressionTokenCursor, ExpressionTokenRecord,
};
use super::embedded_resource_h::{EmbeddedResource, EmbeddedResourceFailure};
use super::macro_expander_cpp::StableEmbedTokens;
use super::macro_expander_h::{ExpansionFailure, MacroExpander};
use super::pp_token_h::*;
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_cpp::EmbedDirective;
use super::preprocessor_h::PreprocessorCore;
use super::token_kind_h::TokenKind;
use crate::compat::byte_string::ByteString;
use crate::compat::file_input::{open_nonblocking_read, path_prefix, stat_path};
use crate::compat::owned::Owned;
use crate::compat::{BadAlloc, vector};
use std::io::{ErrorKind, Read};
use std::ops::Range;

fn IsPunctuatorToken(token: &StablePPToken<'_>, kind: TokenKind) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc && IsPunctuator(token.punctuator(), kind)
}

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Parameter {
    Limit,
    Prefix,
    Suffix,
    IfEmpty,
    Count,
}

#[derive(Clone, Copy, Default)]
struct TokenRange {
    first: usize,
    last: usize,
}

pub(super) struct LimitTokens<'s, 'tu> {
    tokens_: &'s [StablePPToken<'tu>],
    current_: usize,
    end_: usize,
    eof_: StablePPToken<'tu>,
}

impl<'s, 'tu> LimitTokens<'s, 'tu> {
    pub(super) fn new(tokens: &StableEmbedTokens<'s, 'tu>, range: Range<usize>) -> Self {
        Self {
            tokens_: tokens.records(),
            current_: range.start,
            end_: range.end,
            eof_: StablePPToken::end_of_file(0),
        }
    }
}

impl ExpressionTokenCursor<ExpansionFailure> for LimitTokens<'_, '_> {
    fn next_expression_token(&mut self) -> Result<&ExpressionTokenRecord<'_>, ExpansionFailure> {
        if self.current_ == self.end_ {
            return Ok(&self.eof_.record);
        }
        let index = self.current_;
        self.current_ += 1;
        Ok(&self.tokens_[index].record)
    }
}

fn ReadResourceName(
    tokens: &StableEmbedTokens<'_, '_>,
    i: &mut usize,
    angle: &mut bool,
    location: u32,
) -> Result<ByteString, ExpansionFailure> {
    if tokens.records().is_empty() {
        return Err(PreprocessError::new(location, c"expected an embed resource name")?.into());
    }
    let first_index = *i;
    let first = &tokens.records()[first_index];
    *i += 1;
    let spelling = tokens.spelling(first_index);
    if first.kind() == PPTokenKind::HeaderName
        || (first.kind() == PPTokenKind::StringLiteral && spelling.first() == Some(&b'"'))
    {
        *angle = spelling[0] == b'<';
        if first.len() > 2 {
            return Ok(ByteString::from_bytes(&spelling[1..spelling.len() - 1])?);
        }
    } else if IsPunctuatorToken(first, TokenKind::OP_LT) {
        *angle = true;
        let mut name = ByteString::new();
        while *i < tokens.records().len() {
            let index = *i;
            let token = &tokens.records()[index];
            *i += 1;
            if IsPunctuatorToken(token, TokenKind::OP_GT) {
                if !name.as_bytes().is_empty() && !name.as_bytes().contains(&b'>') {
                    return Ok(name);
                }
                break;
            }
            if token.flags() & kLeadingSpace != 0 {
                name.push_back(b' ')?;
            }
            if !token.is_empty() {
                name.append(tokens.spelling(index))?;
            }
        }
    }
    Err(PreprocessError::new(location, c"expected a nonempty embed resource name")?.into())
}

fn ReadParameterName(
    tokens: &StableEmbedTokens<'_, '_>,
    i: &mut usize,
    location: u32,
) -> Result<Parameter, ExpansionFailure> {
    let index = *i;
    let token = &tokens.records()[index];
    *i += 1;
    if token.kind() != PPTokenKind::Identifier {
        return Err(PreprocessError::new(location, c"expected an embed parameter")?.into());
    }
    if *i < tokens.records().len() && IsPunctuatorToken(&tokens.records()[*i], TokenKind::OP_COLON2)
    {
        *i += 1;
        if *i == tokens.records().len() {
            return Err(PreprocessError::new(
                location,
                c"expected a name after the embed parameter namespace",
            )?
            .into());
        }
        let namespaced = &tokens.records()[*i];
        *i += 1;
        if namespaced.kind() != PPTokenKind::Identifier {
            return Err(PreprocessError::new(
                location,
                c"expected a name after the embed parameter namespace",
            )?
            .into());
        }
        return Ok(Parameter::Count);
    }
    let mut name = tokens.spelling(index);
    if name.len() > 4 && name.starts_with(b"__") && name.ends_with(b"__") {
        name = &name[2..name.len() - 2];
    }
    Ok(match name {
        b"limit" => Parameter::Limit,
        b"prefix" => Parameter::Prefix,
        b"suffix" => Parameter::Suffix,
        b"if_empty" => Parameter::IfEmpty,
        _ => Parameter::Count,
    })
}

fn ReadParameterTokens(
    tokens: &[StablePPToken<'_>],
    i: &mut usize,
    location: u32,
) -> Result<TokenRange, ExpansionFailure> {
    if *i == tokens.len() || !IsPunctuatorToken(&tokens[*i], TokenKind::OP_LPAREN) {
        return Ok(TokenRange {
            first: *i,
            last: *i,
        });
    }
    *i += 1;
    let start = *i;
    let mut closers = Vec::new();
    while *i < tokens.len() {
        let token = &tokens[*i];
        if IsPunctuatorToken(token, TokenKind::OP_LPAREN) {
            vector::push(&mut closers, TokenKind::OP_RPAREN)?;
        } else if IsPunctuatorToken(token, TokenKind::OP_LSQUARE) {
            vector::push(&mut closers, TokenKind::OP_RSQUARE)?;
        } else if IsPunctuatorToken(token, TokenKind::OP_LBRACE) {
            vector::push(&mut closers, TokenKind::OP_RBRACE)?;
        } else if IsPunctuatorToken(token, TokenKind::OP_RPAREN)
            || IsPunctuatorToken(token, TokenKind::OP_RSQUARE)
            || IsPunctuatorToken(token, TokenKind::OP_RBRACE)
        {
            if closers.is_empty() && IsPunctuatorToken(token, TokenKind::OP_RPAREN) {
                let last = *i;
                *i += 1;
                return Ok(TokenRange { first: start, last });
            }
            if !closers
                .last()
                .is_some_and(|&closer| IsPunctuatorToken(token, closer))
            {
                return Err(PreprocessError::new(
                    location,
                    c"unbalanced tokens in an embed parameter",
                )?
                .into());
            }
            closers.pop();
        }
        *i += 1;
    }
    Err(PreprocessError::new(location, c"missing closing delimiter in an embed parameter")?.into())
}

pub(super) fn CopyTokens<'tu>(
    tokens: &[StablePPToken<'tu>],
    range: Range<usize>,
) -> Result<Vec<StablePPToken<'tu>>, BadAlloc> {
    let slice = &tokens[range];
    let mut copy = Vec::new();
    copy.try_reserve_exact(slice.len()).map_err(|_| BadAlloc)?;
    copy.extend_from_slice(slice);
    Ok(copy)
}

fn ResourceSize(path: &ByteString, size: &mut u64) -> bool {
    let Some(info) = stat_path(path_prefix(path)) else {
        return false;
    };
    if info.mode & 0o170000 != 0o100000 {
        return false;
    }
    *size = info.size as u64;
    true
}

#[derive(Clone, Copy)]
struct DecimalByte {
    text: [u8; 4],
    length: u8,
}

fn DecimalBytes() -> [DecimalByte; 256] {
    let mut result = [DecimalByte {
        text: [0; 4],
        length: 0,
    }; 256];
    let mut i = 0;
    while i < result.len() {
        let byte = &mut result[i];
        if i >= 100 {
            byte.text[byte.length as usize] = b'0' + (i / 100) as u8;
            byte.length += 1;
        }
        if i >= 10 {
            byte.text[byte.length as usize] = b'0' + (i / 10 % 10) as u8;
            byte.length += 1;
        }
        byte.text[byte.length as usize] = b'0' + (i % 10) as u8;
        byte.length += 1;
        i += 1;
    }
    result
}

pub(super) struct EmbedOperand {
    name: ByteString,
    parameters: [TokenRange; Parameter::Count as usize],
    limit: u64,
    angle: bool,
    supported: bool,
}

impl EmbedOperand {
    fn range(&self, parameter: Parameter) -> TokenRange {
        self.parameters[parameter as usize]
    }
}

impl<'env, 'tu> PreprocessorCore<'env, 'tu> {
    pub(super) fn parse_embed(
        &self,
        tokens: &StableEmbedTokens<'_, 'tu>,
        location: u32,
    ) -> Result<EmbedOperand, ExpansionFailure> {
        let mut result = EmbedOperand {
            name: ByteString::new(),
            parameters: [TokenRange::default(); Parameter::Count as usize],
            limit: u64::MAX,
            angle: false,
            supported: true,
        };
        let mut i = 0;
        result.name = ReadResourceName(tokens, &mut i, &mut result.angle, location)?;
        let records = tokens.records();
        while i < records.len() {
            let parameter = ReadParameterName(tokens, &mut i, location)?;
            let has_arguments =
                i < records.len() && IsPunctuatorToken(&records[i], TokenKind::OP_LPAREN);
            let range = ReadParameterTokens(records, &mut i, location)?;
            if parameter == Parameter::Count {
                result.supported = false;
                continue;
            }
            if !has_arguments {
                return Err(PreprocessError::new(
                    location,
                    c"embed parameter requires parentheses",
                )?
                .into());
            }
            let slot = &mut result.parameters[parameter as usize];
            if slot.first != 0 {
                return Err(PreprocessError::new(location, c"duplicate embed parameter")?.into());
            }
            *slot = range;
        }
        let range = result.range(Parameter::Limit);
        if range.first != 0 {
            let bound = self.evaluate_stable_embed_limit(tokens, range.first..range.last)?;
            if bound.status != ControllingExpressionStatus::Valid
                || (!bound.value.is_unsigned && (bound.value.bits as i64) < 0)
            {
                return Err(PreprocessError::new(
                    location,
                    c"embed limit requires a nonnegative integer preprocessing expression",
                )?
                .into());
            }
            result.limit = bound.value.bits;
        }
        Ok(result)
    }

    fn find_embed(
        &self,
        operand: &EmbedOperand,
        path: &mut ByteString,
        size: &mut u64,
    ) -> Result<bool, ExpansionFailure> {
        let name = operand.name.as_bytes();
        if name.contains(&0) {
            return Ok(false);
        }
        if name[0] == b'/' {
            path.assign(name)?;
            return Ok(ResourceSize(path, size));
        }
        if !operand.angle {
            self.assign_embed_source_directory(path)?;
            path.append(name)?;
            if ResourceSize(path, size) {
                return Ok(true);
            }
        }
        for directory in self.shared_.embed_paths_.borrow().iter() {
            path.assign(directory.as_bytes())?;
            if !path.as_bytes().is_empty() && path.as_bytes().last() != Some(&b'/') {
                path.push_back(b'/')?;
            }
            path.append(name)?;
            if ResourceSize(path, size) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn check_embed(
        &self,
        tokens: &StableEmbedTokens<'_, 'tu>,
        location: u32,
    ) -> Result<u32, ExpansionFailure> {
        let operand = self.parse_embed(tokens, location)?;
        let mut path = ByteString::new();
        let mut size = 0;
        if !operand.supported || !self.find_embed(&operand, &mut path, &mut size)? {
            return Ok(0);
        }
        self.record_embed_dependency(path, location)?;
        Ok(if size.min(operand.limit) == 0 { 2 } else { 1 })
    }
}

impl<'env, 'tu> EmbedDirective<'_, '_, '_, 'env, 'tu> {
    pub(super) fn run<'e>(
        mut self,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        if !self.allow_embed_extension(directive.begin())? {
            return Err(PreprocessError::new(directive.begin(), c"#embed requires C23")?.into());
        }
        self.read_embed_operand(expander)?;
        let operand = self.parse_embed_line(directive.begin())?;
        if !operand.supported {
            return Err(
                PreprocessError::new(directive.begin(), c"unsupported embed parameter")?.into(),
            );
        }
        let mut path = ByteString::new();
        let mut size = 0;
        if !self.owner().find_embed(&operand, &mut path, &mut size)? {
            return Err(
                PreprocessError::new(directive.begin(), c"embed resource not found")?.into(),
            );
        }
        size = size.min(operand.limit);
        let range = operand.range(if size != 0 {
            Parameter::Prefix
        } else {
            Parameter::IfEmpty
        });
        let mut prefix = self.copy_embed_line_tokens(range.first..range.last)?;
        let mut suffix = Vec::new();
        if size != 0 {
            let range = operand.range(Parameter::Suffix);
            suffix = self.copy_embed_line_tokens(range.first..range.last)?;
        }
        if size != 0 || !prefix.is_empty() {
            // A failed new-expression allocation leaves both local
            // vectors in place for reverse-order unwinding.
            let resource = Owned::try_new_with(|| {
                EmbeddedResource::new(
                    &path,
                    size,
                    directive.begin(),
                    std::mem::take(&mut prefix),
                    std::mem::take(&mut suffix),
                )
            })?;
            self.install_embed_resource(resource);
        }
        self.owner()
            .record_embed_dependency(path, directive.begin())?;
        Ok(())
    }
}

impl<'a> EmbeddedResource<'a> {
    fn new(
        path: &ByteString,
        size: u64,
        location: u32,
        prefix: Vec<StablePPToken<'a>>,
        suffix: Vec<StablePPToken<'a>>,
    ) -> Result<Self, EmbeddedResourceFailure> {
        let fd = if size == 0 {
            None
        } else {
            let Some(file) = open_nonblocking_read(path_prefix(path)) else {
                return Err(PreprocessError::new(location, c"cannot open embed resource")?.into());
            };
            Some(file)
        };
        Ok(Self {
            prefix_: prefix,
            suffix_: suffix,
            fd_: fd,
            unread_: size,
            location_: location,
            parameter_cursor_: 0,
            byte_cursor_: 0,
            bytes_buffered_: 0,
            bytes_: [0; 4096],
            needs_comma_: false,
            first_: true,
        })
    }

    fn read_byte(&mut self) -> Result<u8, EmbeddedResourceFailure> {
        if self.byte_cursor_ == self.bytes_buffered_ {
            let count = (self.bytes_.len() as u64).min(self.unread_) as usize;
            let received = loop {
                match self.fd_.as_mut().unwrap().read(&mut self.bytes_[..count]) {
                    Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                    Ok(received) if received != 0 => break received,
                    _ => {
                        return Err(PreprocessError::new(
                            self.location_,
                            c"cannot read embed resource",
                        )?
                        .into());
                    }
                }
            };
            self.bytes_buffered_ = received;
            self.unread_ -= received as u64;
            self.byte_cursor_ = 0;
        }
        let byte = self.bytes_[self.byte_cursor_];
        self.byte_cursor_ += 1;
        Ok(byte)
    }

    fn take_token(
        &mut self,
        token: &mut StablePPToken<'a>,
    ) -> Result<bool, EmbeddedResourceFailure> {
        if self.parameter_cursor_ < self.prefix_.len() {
            *token = self.prefix_[self.parameter_cursor_];
            self.parameter_cursor_ += 1;
            return Ok(true);
        }
        if self.unread_ == 0 && self.byte_cursor_ == self.bytes_buffered_ {
            let i = self.parameter_cursor_ - self.prefix_.len();
            if i == self.suffix_.len() {
                return Ok(false);
            }
            *token = self.suffix_[i];
            self.parameter_cursor_ += 1;
            return Ok(true);
        }
        if self.needs_comma_ {
            *token = StablePPToken::new(
                PPTokenHead {
                    kind: PPTokenKind::PreprocessingOpOrPunc,
                    flags: 0,
                    punctuator: PunctuatorOf(TokenKind::OP_COMMA),
                    spelling_flags: 0,
                    begin: self.location_,
                    end: self.location_,
                },
                b",",
                None,
                0,
                0,
            );
        } else {
            static DECIMAL_BYTES: std::sync::LazyLock<[DecimalByte; 256]> =
                std::sync::LazyLock::new(DecimalBytes);
            let decimal_bytes = std::sync::LazyLock::force(&DECIMAL_BYTES);
            let byte = &decimal_bytes[self.read_byte()? as usize];
            *token = StablePPToken::new(
                PPTokenHead {
                    kind: PPTokenKind::PPNumber,
                    flags: 0,
                    punctuator: 0,
                    spelling_flags: 0,
                    begin: self.location_,
                    end: self.location_,
                },
                &byte.text[..usize::from(byte.length)],
                None,
                0,
                0,
            );
        }
        self.needs_comma_ = !self.needs_comma_;
        Ok(true)
    }

    pub fn next(&mut self, token: &mut StablePPToken<'a>) -> Result<bool, EmbeddedResourceFailure> {
        if !self.take_token(token)? {
            return Ok(false);
        }
        if self.first_ {
            self.first_ = false;
            *token.flags_mut() |= kStartOfLine | kLeadingSpace;
        }
        Ok(true)
    }
}

impl Drop for EmbeddedResource<'_> {
    fn drop(&mut self) {
        drop(self.fd_.take());
    }
}
