//! Translation of dev/src/lowir/text_parser_debug_scopes.cpp.
use super::lowir_debug_info_h::*;
use super::lowir_instruction_h::*;
use super::lowir_text_lexer_h::TokenKind;
use super::lowir_text_parser_cpp::ParseResult;
use super::lowir_text_parser_h::Parse;
use crate::compat::byte_string::ByteString;
use crate::compat::owned::Owned;
use crate::compat::vector;

impl Parse<'_> {
    pub(super) fn parse_debug_scope(&mut self) -> ParseResult<()> {
        if self.program.debug.is_null() {
            self.program
                .debug
                .reset(Some(crate::compat::cpp_try!(Owned::try_new_with(
                    DebugInfo::new,
                ))));
        }
        let id = crate::compat::cpp_try!(self.parse_small_integer(b"debug scope id"));
        if id <= 0
            || (id as u64).wrapping_add(self.parser.scope_base_ as u64)
                != self.debug().scopes.len() as u64
        {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"debug scope ids must be consecutive from one",
                ))
                .as_bytes(),
            );
        }
        let owner =
            crate::compat::cpp_try!(self.expect_name(TokenKind::Global, b"debug scope owner"));
        let parent = crate::compat::cpp_try!(self.parse_small_integer(b"debug parent scope"));
        if parent < 0 || parent >= id {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"debug scope parent must precede child",
                ))
                .as_bytes(),
            );
        }
        let parent_id = if parent != 0 {
            (parent as u32).wrapping_add(self.parser.scope_base_)
        } else {
            0
        };
        if parent_id != 0 && self.debug().scopes[parent_id as usize].owner != owner {
            return self.fail(
                crate::compat::cpp_try!(ByteString::from_bytes(
                    b"debug scope parent belongs to another function",
                ))
                .as_bytes(),
            );
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.debug_mut().scopes,
            DebugLexicalScope {
                owner,
                parent: parent_id,
                next: 0,
            },
        ));
        Ok(())
    }
}
