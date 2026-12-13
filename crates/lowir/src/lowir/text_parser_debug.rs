//! Translation of dev/src/lowir/text_parser_debug.cpp.
use super::lowir_debug_info_h::*;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{Program, SymbolKind};
use super::lowir_text_lexer_h::TokenKind;
use super::lowir_text_parser_cpp::ParseResult;
use super::lowir_text_parser_h::{Parse, Parser, Position};
use crate::compat::byte_string::ByteString;
use crate::compat::owned::Owned;
use crate::compat::vector;
use std::ptr;

impl Parse<'_> {
    pub(super) fn parse_debug_type(&mut self) -> ParseResult<()> {
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(
                    DebugInfo::new,
                ))));
        }
        let position = self.here();
        let id = crate::compat::cpp_try!(self.parse_small_integer(b"debug type id"));
        if id <= 0
            || (id as u64).wrapping_add(self.parser.debug_base_ as u64)
                != self.debug().types.len() as u64
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"debug type ids must be consecutive from one",
                ))
                .as_bytes(),
            );
        }
        let mut r#type = DebugType::default();
        let kind = crate::compat::cpp_try!(self.parse_small_integer(b"debug type kind"));
        let encoding = crate::compat::cpp_try!(self.parse_small_integer(b"debug base encoding"));
        if kind < 0
            || kind > DebugKind::Method.0 as i64
            || encoding < 0
            || encoding > DebugEncoding::Address.0 as i64
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"invalid debug type kind or encoding",
                ))
                .as_bytes(),
            );
        }
        r#type.kind = DebugKind(kind as u8);
        r#type.encoding = DebugEncoding(encoding as u8);
        let index = |this: &mut Self, what: &[u8], reference: bool| -> ParseResult<u32> {
            let value = crate::compat::cpp_try!(this.parse_small_integer(what));
            if value < 0
                || (value as u64).wrapping_add(if reference && value != 0 {
                    this.parser.debug_base_ as u64
                } else {
                    0
                }) > 0xffffffff
            {
                return this.fail(
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"debug index is out of range",)
                    )
                    .as_bytes(),
                );
            }
            Ok((value as u32).wrapping_add(if reference && value != 0 {
                this.parser.debug_base_
            } else {
                0
            }))
        };
        r#type.parent = crate::compat::cpp_try!(index(self, b"debug parent", true));
        r#type.r#type = crate::compat::cpp_try!(index(self, b"debug referenced type", true));
        r#type.flags = crate::compat::cpp_try!(index(self, b"debug flags", false));
        let nonnegative = |this: &mut Self, what: &[u8]| -> ParseResult<u64> {
            let value = crate::compat::cpp_try!(this.parse_small_integer(what));
            if value < 0 {
                return this.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"debug size or offset is negative",
                    ))
                    .as_bytes(),
                );
            }
            Ok(value as u64)
        };
        r#type.bytes = crate::compat::cpp_try!(nonnegative(self, b"debug byte size"));
        r#type.bit_offset = crate::compat::cpp_try!(nonnegative(self, b"debug bit offset"));
        r#type.count = crate::compat::cpp_try!(nonnegative(self, b"debug element or bit count"));
        r#type.constant =
            crate::compat::cpp_try!(self.parse_small_integer(b"debug constant bits")) as u64;
        if !self.at(TokenKind::String) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(b"expected quoted debug name",))
                    .as_bytes(),
            );
        }
        r#type.name = self.token().name;
        crate::compat::cpp_try!(self.advance());
        if self.parser.debug_positions_.is_empty() {
            let size = self.debug().types.len();
            crate::compat::cpp_try!(vector::resize(
                &mut self.parser.debug_positions_,
                size,
                Position {
                    source: self.parser.source_,
                    line: 1,
                },
            ));
        }
        crate::compat::cpp_try!(vector::push(&mut self.parser.debug_positions_, position));
        crate::compat::cpp_try!(vector::push(&mut self.debug_mut().types, r#type));
        Ok(())
    }
    pub(super) fn parse_debug_local(&mut self) -> ParseResult<()> {
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(
                    DebugInfo::new,
                ))));
        }
        let name = crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"debug function"));
        let function = crate::compat::cpp_try!(self.reference_symbol(name));
        let slot = crate::compat::cpp_try!(self.parse_small_integer(b"debug slot"));
        let r#type = crate::compat::cpp_try!(self.parse_small_integer(b"debug local type"));
        if slot < 0
            || slot as u64 >= kNoId as u64
            || r#type < 0
            || (r#type as u64).wrapping_add(self.parser.debug_base_ as u64) >= kNoId as u64
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"debug local index is out of range",
                ))
                .as_bytes(),
            );
        }
        let mut scope = 0;
        if !self.at(TokenKind::String) {
            let value = crate::compat::cpp_try!(self.parse_small_integer(b"debug local scope"));
            if value < 0 || (value as u64).wrapping_add(self.parser.scope_base_ as u64) > 0xffffffff
            {
                return self.fail(
                    crate::compat::cpp_try!(ByteString::from_bytes(
                        b"debug local scope is out of range",
                    ))
                    .as_bytes(),
                );
            }
            scope = if value != 0 {
                (value as u32).wrapping_add(self.parser.scope_base_)
            } else {
                0
            };
        }
        if !self.at(TokenKind::String) {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"expected quoted debug local name",
                ))
                .as_bytes(),
            );
        }
        let name = self.token().name;
        crate::compat::cpp_try!(self.advance());
        let location = if self.at(TokenKind::Debug) {
            crate::compat::cpp_try!(self.parse_debug_location())
        } else {
            DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            }
        };
        let debug = self.program.debug.get_mut().unwrap();
        if function as usize >= debug.functions.len() {
            crate::compat::cpp_try!(vector::resize_default(
                &mut debug.functions,
                function.wrapping_add(1) as usize,
            ));
        }
        crate::compat::cpp_try!(vector::push(
            &mut debug.functions[function as usize].locals,
            DebugLocal {
                slot: slot as SlotId,
                r#type: if r#type != 0 {
                    (r#type as u32).wrapping_add(self.parser.debug_base_)
                } else {
                    0
                },
                name,
                declaration: location,
                scope,
            },
        ));
        Ok(())
    }
}

impl Parser {
    pub(super) fn finish_debug(&mut self, program: &mut Program) -> ParseResult<()> {
        if program.debug.is_null() {
            return Ok(());
        }
        let linked = super::lowir_debug_validation_h::link_debug_scopes(program);
        crate::compat::cpp_try!(linked);
        let mut diagnostic = super::lowir_debug_validation_h::DebugDiagnostic::default();
        if !crate::compat::cpp_try!(super::lowir_debug_validation_h::validate_debug_info(
            program,
            &mut diagnostic
        )) {
            return self.fail_at(
                if diagnostic.r#type != 0 {
                    self.debug_positions_[diagnostic.r#type as usize]
                } else {
                    self.symbol_uses_[diagnostic.function as usize]
                },
                ByteString::from_bytes(diagnostic.message.unwrap().to_bytes())?.as_bytes(),
            );
        }
        Ok(())
    }
}
