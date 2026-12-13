#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/macro/macro_definition.cpp.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::identifier_table_h::Identifier;
use super::macro_definition_h::*;
use super::pp_token_h::*;
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_names_h::{IdentifierRole, RoleOf};
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::{PackedBytes, PackedTokenRecord};
use crate::compat::output_stream::OutputStream;
use crate::compat::{BadAlloc, vector};
use std::cell::RefCell;

fn IsPunctuatorToken(token: &StablePPToken<'_>, kind: TokenKind) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc && IsPunctuator(token.punctuator(), kind)
}

fn SameSpelling(a: &StablePPToken<'_>, b: &StablePPToken<'_>) -> bool {
    a.kind() == b.kind() && a.spelling() == b.spelling()
}

struct ParameterSlotsGuard<'p, 'a> {
    parameters_: &'p RefCell<Vec<&'a Identifier>>,
}
impl<'p, 'a> ParameterSlotsGuard<'p, 'a> {
    fn new(parameters: &'p RefCell<Vec<&'a Identifier>>) -> Self {
        Self {
            parameters_: parameters,
        }
    }
}
impl Drop for ParameterSlotsGuard<'_, '_> {
    fn drop(&mut self) {
        // No vector borrow is retained by a parsing method on error return.
        for &parameter in self.parameters_.borrow().iter() {
            parameter.parameter_slot.set(0);
        }
    }
}

pub fn WriteMacroDefinition(out: &mut dyn OutputStream, definition: &MacroDefinition) {
    if definition.meta3.builtin != BuiltinMacro::None {
        return;
    }
    out.insert_bytes(b"#define ");
    out.insert_bytes(definition.name().spelling_cstr().to_bytes());
    if definition.meta3.function_like {
        out.insert_char(b'(');
        let parameters = definition.params();
        for (i, parameter_link) in parameters.iter().enumerate() {
            if i != 0 {
                out.insert_char(b',');
            }
            let parameter = parameter_link.get().spelling_cstr().to_bytes();
            if definition.meta3.variadic && i + 1 == parameters.len() {
                if parameter != b"__VA_ARGS__" {
                    out.insert_bytes(parameter);
                }
                out.insert_bytes(b"...");
            } else {
                out.insert_bytes(parameter);
            }
        }
        out.insert_char(b')');
    }
    for (i, replacement) in definition.body().iter().enumerate() {
        let token = macro_body_token(replacement);
        if i == 0 || (token.flags() & kLeadingSpace) != 0 {
            out.insert_char(b' ');
        }
        out.write(token.spelling());
    }
    out.insert_char(b'\n');
}

impl<'a> MacroDefinitionParser<'a> {
    pub fn same_definition(&self, a: &MacroDefinition, b: &MacroDefinition) -> bool {
        if a.meta3.builtin != b.meta3.builtin
            || a.meta3.function_like != b.meta3.function_like
            || a.meta3.variadic != b.meta3.variadic
            || a.param_len() != b.param_len()
            || a.body_len() != b.body_len()
            || a.meta2 != b.meta2
        {
            return false;
        }
        let written = self.written_.borrow();
        for i in 0..a.meta2 {
            let x = &written[a.meta1.written_first.wrapping_add(i) as usize];
            let y = &written[b.meta1.written_first.wrapping_add(i) as usize];
            if x.head != y.head || x.bytes() != y.bytes() {
                return false;
            }
        }
        for (x, y) in a.params().iter().zip(b.params().iter()) {
            if !std::ptr::eq(x.get(), y.get()) {
                return false;
            }
        }
        for (i, (x, y)) in a.body().iter().zip(b.body().iter()).enumerate() {
            let (x, y) = (macro_body_token(x), macro_body_token(y));
            if !SameSpelling(&x, &y) {
                return false;
            }
            if i != 0 && (x.flags() & kLeadingSpace) != (y.flags() & kLeadingSpace) {
                return false;
            }
        }
        true
    }
}

pub fn MakeBuiltinMacro<'a>(
    arena: MonotonicArena<'a>,
    name: ArenaNode<'a, Identifier>,
    builtin: BuiltinMacro,
) -> Result<ArenaNode<'a, MacroDefinition>, BadAlloc> {
    // allocate_array::<MacroDefinition>(1)'s request, with every member set.
    arena.alloc_erased(MacroDefinitionDraft::new(
        name.as_ref(),
        MacroOrigin {
            location: 0,
            written_first: 0,
        },
        &[],
        0,
        &[],
        &[],
        MacroFlags {
            function_like: false,
            variadic: false,
            has_va_opt: false,
            has_paste: false,
            builtin,
        },
    ))
}

impl<'a> MacroDefinitionParser<'a> {
    pub fn parse(
        &self,
        tokens: &mut dyn DefinitionTokens<'a>,
        name: &StablePPToken<'a>,
    ) -> Result<ArenaNode<'a, MacroDefinition>, DefinitionFailure> {
        self.body_.borrow_mut().clear();
        self.parameters_.borrow_mut().clear();
        self.variadic_.set(false);
        let written_first = self.written_.borrow().len() as u32;
        let _guard = ParameterSlotsGuard::new(&self.parameters_);
        let mut token = crate::compat::cpp_try!(tokens.next());
        let function_like =
            IsPunctuatorToken(&token, TokenKind::OP_LPAREN) && (token.flags() & kLeadingSpace) == 0;
        if function_like {
            crate::compat::cpp_try!(self.parse_parameters(tokens, &token));
            token = crate::compat::cpp_try!(tokens.next());
        } else if token.kind() != PPTokenKind::NewLine && (token.flags() & kLeadingSpace) == 0 {
            return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                PreprocessError::new(token.begin(), c"missing white space after the macro name")
            )));
        }
        crate::compat::cpp_try!(self.read_replacement_list(
            tokens,
            token,
            name.flags() & kQuietSystemMacro
        ));
        crate::compat::cpp_try!(tokens.allow_va_args(false));
        let has_va_opt = self.variadic_.get() && self.mark_va_opt(tokens)?;
        if function_like {
            crate::compat::cpp_try!(self.assign_function_like_roles());
        }
        crate::compat::cpp_try!(self.assign_paste_roles(function_like));
        self.finish(name, function_like, has_va_opt, written_first)
    }

    fn record_spelling(
        &self,
        tokens: &mut dyn DefinitionTokens<'a>,
        slot: u32,
    ) -> Result<(), DefinitionFailure> {
        let text = tokens.copy_written_macro_spelling(self.arena_)?;
        vector::push(
            &mut self.written_.borrow_mut(),
            PackedBytes::new(slot, text),
        )?;
        Ok(())
    }

    fn parse_parameters(
        &self,
        tokens: &mut dyn DefinitionTokens<'a>,
        open: &StablePPToken<'a>,
    ) -> Result<(), DefinitionFailure> {
        let mut token = crate::compat::cpp_try!(tokens.next());
        if IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
            return Ok(());
        }
        loop {
            if IsPunctuatorToken(&token, TokenKind::OP_DOTS) {
                self.variadic_.set(true);
                crate::compat::cpp_try!(vector::push(
                    &mut self.parameters_.borrow_mut(),
                    self.va_args_,
                ));
                // The push succeeded first.
                self.va_args_
                    .parameter_slot
                    .set(self.parameters_.borrow().len() as u16);
                crate::compat::cpp_try!(tokens.allow_va_args(true));
                token = crate::compat::cpp_try!(tokens.next());
                if !IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
                    return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                        PreprocessError::new(token.begin(), c"`...` must end the macro parameters",)
                    )));
                }
                return Ok(());
            }
            if token.kind() != PPTokenKind::Identifier {
                return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                    PreprocessError::new(
                        if token.kind() == PPTokenKind::NewLine {
                            open.begin()
                        } else {
                            token.begin()
                        },
                        c"expected a macro parameter name",
                    )
                )));
            }
            let identifier = token
                .identifier()
                .expect("identifier token carries an interned identifier");
            if identifier.parameter_slot.get() != 0 {
                return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                    PreprocessError::new(token.begin(), c"duplicate macro parameter name")
                )));
            }
            if self.parameters_.borrow().len() >= 0xFFFF {
                return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                    PreprocessError::new(token.begin(), c"too many macro parameters")
                )));
            }
            if token.spelling_flags() & kWrittenMacroSpelling != 0 {
                let slot = self.parameters_.borrow().len() as u32;
                self.record_spelling(tokens, slot)?;
            }
            crate::compat::cpp_try!(vector::push(&mut self.parameters_.borrow_mut(), identifier));
            // Update only after the successful push.
            identifier
                .parameter_slot
                .set(self.parameters_.borrow().len() as u16);
            token = crate::compat::cpp_try!(tokens.next());
            if IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
                return Ok(());
            }
            if self.hosted_ && IsPunctuatorToken(&token, TokenKind::OP_DOTS) {
                self.variadic_.set(true);
                tokens.allow_va_args(true)?;
                token = crate::compat::cpp_try!(tokens.next());
                if !IsPunctuatorToken(&token, TokenKind::OP_RPAREN) {
                    return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                        PreprocessError::new(token.begin(), c"`...` must end the macro parameters",)
                    )));
                }
                return Ok(());
            }
            if !IsPunctuatorToken(&token, TokenKind::OP_COMMA) {
                return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                    PreprocessError::new(
                        if token.kind() == PPTokenKind::NewLine {
                            open.begin()
                        } else {
                            token.begin()
                        },
                        c"expected `,` or `)` in the macro parameters",
                    )
                )));
            }
            token = crate::compat::cpp_try!(tokens.next());
        }
    }

    fn read_replacement_list(
        &self,
        tokens: &mut dyn DefinitionTokens<'a>,
        mut token: StablePPToken<'a>,
        flags: u8,
    ) -> Result<(), DefinitionFailure> {
        while token.kind() != PPTokenKind::NewLine {
            if token.spelling_flags() & kWrittenMacroSpelling != 0 {
                let slot = (self.parameters_.borrow().len() + self.body_.borrow().len()) as u32;
                self.record_spelling(tokens, slot)?;
                token.set_spelling_flags(token.spelling_flags() & !kWrittenMacroSpelling);
            }
            token.set_flags((token.flags() & kLeadingSpace) | flags);
            let replacement = PackedTokenRecord {
                span: token.record.span,
                identifier: token.record.identifier,
                tail: ReplacementTail {
                    hide_set: token.hide_set(),
                    origin: token.origin(),
                    role: ReplacementRole::Token,
                    parameter: 0,
                },
            };
            crate::compat::cpp_try!(vector::push(&mut self.body_.borrow_mut(), replacement));
            token = crate::compat::cpp_try!(tokens.next());
        }
        Ok(())
    }

    fn mark_va_opt(&self, tokens: &dyn DefinitionTokens<'a>) -> Result<bool, DefinitionFailure> {
        let mut body = self.body_.borrow_mut();
        let size = body.len();
        let mut depth = 0u32;
        let mut start = 0;
        let mut found = false;
        let mut i = 0;
        while i < size {
            let head = body[i].span.head;
            let ident = body[i].identifier;
            if head.kind == PPTokenKind::Identifier
                && ident.is_some_and(|id| std::ptr::eq(id, self.va_args_))
                && self.va_args_.parameter_slot.get() == 0
            {
                return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                    head.begin,
                    c"__VA_ARGS__ outside a variadic macro's replacement list",
                )?));
            }
            if head.kind == PPTokenKind::Identifier
                && ident.is_some_and(|id| RoleOf(id) == IdentifierRole::VaOpt)
            {
                if depth != 0 {
                    return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                        head.begin,
                        c"nested __VA_OPT__",
                    )?));
                }
                if i + 1 == size
                    || body[i + 1].span.head.kind != PPTokenKind::PreprocessingOpOrPunc
                    || !IsPunctuator(body[i + 1].span.head.punctuator, TokenKind::OP_LPAREN)
                {
                    return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                        head.begin,
                        c"__VA_OPT__ requires a parenthesized replacement list",
                    )?));
                }
                tokens.check_va_opt(head.begin)?;
                start = i;
                i += 1;
                depth = 1;
                found = true;
            } else if depth != 0
                && head.kind == PPTokenKind::PreprocessingOpOrPunc
                && IsPunctuator(head.punctuator, TokenKind::OP_LPAREN)
            {
                depth += 1;
            } else if depth != 0
                && head.kind == PPTokenKind::PreprocessingOpOrPunc
                && IsPunctuator(head.punctuator, TokenKind::OP_RPAREN)
            {
                depth -= 1;
                if depth == 0 {
                    if body[start + 2].span.head.punctuator == kHashHashPunctuator
                        || body[i - 1].span.head.punctuator == kHashHashPunctuator
                    {
                        return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                            body[start].span.head.begin,
                            c"`##` cannot begin or end a __VA_OPT__ operand",
                        )?));
                    }
                    body[start].tail.role = ReplacementRole::VaOpt;
                    body[start].tail.parameter = i as u32;
                }
            }
            i += 1;
        }
        if depth != 0 {
            return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                body[start].span.head.begin,
                c"unterminated __VA_OPT__",
            )?));
        }
        Ok(found)
    }

    fn assign_function_like_roles(&self) -> Result<(), DefinitionFailure> {
        let mut body = self.body_.borrow_mut();
        let mut i = 0;
        while i < body.len() {
            let head = body[i].span.head;
            if head.kind == PPTokenKind::Identifier
                && let Some(id) = body[i].identifier
                && id.parameter_slot.get() != 0
            {
                body[i].tail.role = ReplacementRole::Parameter;
                body[i].tail.parameter = u32::from(id.parameter_slot.get() - 1);
            } else if head.kind == PPTokenKind::PreprocessingOpOrPunc
                && head.punctuator == kHashPunctuator
            {
                if i + 1 != body.len() && body[i + 1].tail.role == ReplacementRole::VaOpt {
                    body[i].tail.role = ReplacementRole::StringizeVaOpt;
                    i += 1;
                    continue;
                }
                let next_slot = if i + 1 != body.len()
                    && body[i + 1].span.head.kind == PPTokenKind::Identifier
                {
                    body[i + 1]
                        .identifier
                        .map_or(0, |id| id.parameter_slot.get())
                } else {
                    0
                };
                if next_slot == 0 {
                    if self.assembler_ {
                        i += 1;
                        continue;
                    }
                    return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                        PreprocessError::new(
                            head.begin,
                            c"`#` is not followed by a macro parameter",
                        )
                    )));
                }
                body[i].tail.role = ReplacementRole::Stringize;
                body[i].tail.parameter = u32::from(next_slot - 1);
                body[i + 1].tail.role = ReplacementRole::StringizedParameter;
                body[i + 1].tail.parameter = body[i].tail.parameter;
                i += 1;
            }
            i += 1;
        }
        Ok(())
    }

    fn assign_paste_roles(&self, function_like: bool) -> Result<(), DefinitionFailure> {
        let mut body = self.body_.borrow_mut();
        for i in 0..body.len() {
            let head = body[i].span.head;
            if head.kind != PPTokenKind::PreprocessingOpOrPunc
                || head.punctuator != kHashHashPunctuator
            {
                continue;
            }
            if i == 0 || i + 1 == body.len() {
                return Err(DefinitionFailure::Preprocess(crate::compat::cpp_try!(
                    PreprocessError::new(
                        head.begin,
                        c"`##` cannot begin or end a replacement list",
                    )
                )));
            }
            if body[i - 1].tail.role == ReplacementRole::Paste
                || body[i - 1].tail.role == ReplacementRole::CommaPaste
            {
                continue;
            }
            body[i].tail.role = ReplacementRole::Paste;
            if !function_like {
                continue;
            }
            if body[i - 1].tail.role == ReplacementRole::Parameter {
                body[i - 1].tail.role = ReplacementRole::RawParameter;
            }
            if body[i + 1].tail.role == ReplacementRole::Parameter {
                body[i + 1].tail.role = ReplacementRole::RawParameter;
            }
            let left = body[i - 1];
            let right = body[i + 1];
            if self.variadic_.get()
                && right.tail.role == ReplacementRole::RawParameter
                && right.tail.parameter + 1 == self.parameters_.borrow().len() as u32
                && left.tail.role == ReplacementRole::Token
                && left.span.head.kind == PPTokenKind::PreprocessingOpOrPunc
                && IsPunctuator(left.span.head.punctuator, TokenKind::OP_COMMA)
            {
                body[i].tail.role = ReplacementRole::CommaPaste;
            }
        }
        Ok(())
    }

    fn finish(
        &self,
        name: &StablePPToken<'a>,
        function_like: bool,
        has_va_opt: bool,
        written_first: u32,
    ) -> Result<ArenaNode<'a, MacroDefinition>, DefinitionFailure> {
        let arena = self.arena_;
        // allocate_array::<MacroDefinition>(1)'s request, left uninitialized.
        let definition = crate::compat::cpp_try!(arena.allocate_uninit::<MacroDefinition>());
        let written_count = (self.written_.borrow().len() as u32).wrapping_sub(written_first);
        let body = self.body_.borrow();
        let body_copy = crate::compat::cpp_try!(arena.copy_erased_slice(&body));
        let parameters = self.parameters_.borrow();
        let parameter_copy = crate::compat::cpp_try!(arena.copy_erased_slice(&parameters));
        // allocate_array::<u8>(count)'s request (count bytes, one when
        // empty) and its zero fill.
        let count = parameters.len();
        let uses = crate::compat::cpp_try!(arena.alloc_slice_fill(count, 0u8));
        let mut has_paste = false;
        for replacement in body.iter() {
            if replacement.tail.role == ReplacementRole::Parameter {
                uses[replacement.tail.parameter as usize] |= kParameterExpanded;
            } else if replacement.tail.role == ReplacementRole::RawParameter
                || replacement.tail.role == ReplacementRole::Stringize
            {
                uses[replacement.tail.parameter as usize] |= kParameterRaw;
            } else if replacement.tail.role == ReplacementRole::Paste
                || replacement.tail.role == ReplacementRole::CommaPaste
            {
                has_paste = true;
            }
        }
        // The count is stored as static_cast<uint16_t>(parameters_.size()):
        // 65535 named parameters and `...` make 65536, recorded as 0. The two
        // arrays above keep every parameter, as the C++ copies do; the record
        // reads the prefix its stored count spans.
        let stored = usize::from(count as u16);
        let uses: &'a [u8] = uses;
        let name_ident = name
            .identifier()
            .expect("macro name token carries an interned identifier");
        Ok(definition.write_erased(MacroDefinitionDraft::new(
            name_ident,
            MacroOrigin {
                location: name.begin(),
                written_first,
            },
            body_copy,
            written_count,
            &parameter_copy[..stored],
            &uses[..stored],
            MacroFlags {
                function_like,
                variadic: self.variadic_.get(),
                has_va_opt,
                has_paste,
                builtin: BuiltinMacro::None,
            },
        )))
    }
}
