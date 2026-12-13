#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/preprocessor_directives.cpp.

use super::arena_h::ArenaNode;
use super::c_float_pragmas_h::{CFloatPragma, CPragmaSetting};
use super::controlling_expression_h::{
    ControllingExpressionStatus, ExpressionTokenCursor, ExpressionTokenRecord,
};
use super::identifier_table_h::Identifier;
use super::ir_symbol_model_h::{SV_DEFAULT, source_visibility};
use super::macro_definition_h::MacroDefinition;
use super::macro_expander_h::{ExpansionFailure, MacroExpander, MacroExpansionState};
use super::pp_token_h::*;
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_h::{
    Conditional, ExtensionWarnings, LineTokens, MacroPragma, PositionFields, PreprocessorCore,
    PreprocessorPositions, PreprocessorShared, SavedMacro, SavedMacroLink, SourcePositions,
};
use super::preprocessor_names_h::{IdentifierRole, RoleOf};
use super::source_files_h::{SourceFileHandle, SourceLineState};
use super::source_language_h::{CEdition, SourceLanguage};
use super::source_stack_h::{GuardState, SourceStack};
use super::string_concatenation_h::StringLiteralSequence;
use super::text_literal_h::{EncodingPrefix, SplitTextLiteral, TextLiteralParts};
use super::token_kind_h::TokenKind;
use crate::compat::arena_link::Link;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::vector;
use std::cell::Cell;
use std::ffi::CStr;

const kMaxIncludeDepth: usize = 200;
const kMaxLineNumber: u64 = 2147483647;

fn IsPunctuatorToken(token: &StablePPToken<'_>, kind: TokenKind) -> bool {
    token.kind() == PPTokenKind::PreprocessingOpOrPunc && IsPunctuator(token.punctuator(), kind)
}

fn IsElifMacro(role: IdentifierRole) -> bool {
    matches!(role, IdentifierRole::Elifdef | IdentifierRole::Elifndef)
}

fn DecodeOrdinaryString(
    token: &StablePPToken<'_>,
    text: &mut ByteString,
) -> Result<bool, StringError> {
    let mut parts = TextLiteralParts {
        prefix: EncodingPrefix::None,
        raw: false,
        quote: 0,
        body_begin: 0,
        body_end: 0,
        suffix_begin: 0,
    };
    if token.kind() != PPTokenKind::StringLiteral {
        return Ok(false);
    }
    let spelling = token.spelling();
    if !SplitTextLiteral(spelling, token.len(), &mut parts)
        || parts.prefix != EncodingPrefix::None
        || parts.raw
    {
        return Ok(false);
    }
    let mut sequence = StringLiteralSequence::new();
    sequence.clear();
    crate::compat::cpp_try!(sequence.add(spelling, token.len()));
    if !crate::compat::cpp_try!(sequence.concatenate()) {
        return Ok(false);
    }
    crate::compat::cpp_try!(text.assign(&sequence.bytes()[..sequence.size() as usize - 1]));
    Ok(true)
}

fn joined_path(directory: &ByteString, name: &ByteString) -> Result<ByteString, StringError> {
    if directory.as_bytes().is_empty() || directory.as_bytes()[directory.len() - 1] == b'/' {
        return ByteString::concat(directory.as_bytes(), name.as_bytes());
    }
    let mut path = crate::compat::cpp_try!(ByteString::concat(directory.as_bytes(), b"/"));
    crate::compat::cpp_try!(path.append(name.as_bytes()));
    Ok(path)
}

fn PragmaWord(token: &StablePPToken<'_>, word: &[u8]) -> bool {
    token.kind() == PPTokenKind::Identifier && token.spelling() == word
}

impl<'env, 'tu> PreprocessorCore<'env, 'tu> {
    pub(super) fn run_directive<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
    ) -> Result<(), ExpansionFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.shared_
                .directives_
                .set(self.shared_.directives_.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.shared_.directives_.get();
            counter.pre_increment();
            self.shared_.directives_.set(counter);
        }
        source.begin_directive();
        let directive = *crate::compat::cpp_try!(source.next_in_line());
        let role = if directive.kind() == PPTokenKind::Identifier {
            directive.identifier().map_or(IdentifierRole::None, RoleOf)
        } else {
            IdentifierRole::None
        };
        self.track_guard(source, role);
        if directive.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        match role {
            IdentifierRole::If | IdentifierRole::Ifdef | IdentifierRole::Ifndef => {
                self.run_conditional(source, expander, role, &directive)
            }
            IdentifierRole::Elif
            | IdentifierRole::Elifdef
            | IdentifierRole::Elifndef
            | IdentifierRole::Else
            | IdentifierRole::Endif => self.run_elif_else_endif(source, expander, role, &directive),
            IdentifierRole::Include => self.run_include(source, expander, &directive, false),
            IdentifierRole::Embed => self.run_embed(source, expander, &directive),
            IdentifierRole::IncludeNext => {
                if !self.shared_.hosted_ {
                    return Err(crate::compat::cpp_try!(PreprocessError::new(
                        directive.begin(),
                        c"invalid preprocessing directive",
                    ))
                    .into());
                }
                self.run_include(source, expander, &directive, true)
            }
            IdentifierRole::Warning => self.run_warning(source, &directive),
            IdentifierRole::Define => self.run_define(source, &directive),
            IdentifierRole::Undef => self.run_undef(source, &directive),
            IdentifierRole::Line => self.run_line(source, expander, &directive),
            IdentifierRole::Error => Self::run_error(source, &directive),
            IdentifierRole::Pragma => self.run_pragma_directive(source),
            _ => {
                if self.shared_.assembler_ {
                    source.skip_line()?;
                    return Ok(());
                }
                Err(crate::compat::cpp_try!(PreprocessError::new(
                    directive.begin(),
                    c"invalid preprocessing directive",
                ))
                .into())
            }
        }
    }

    fn run_error(
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let message = Self::diagnostic_directive_text(source, b"#error")?;
        Err(PreprocessError::new(
            directive.begin(),
            crate::compat::file_input::path_prefix(&message),
        )?
        .into())
    }

    fn run_warning(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        use std::io::Write;
        if self.shared_.modes_.language != 0 {
            if !self.shared_.hosted_ {
                return Err(PreprocessError::new(
                    directive.begin(),
                    c"invalid preprocessing directive",
                )?
                .into());
            }
            return source.skip_line();
        }
        if !PreprocessorShared::allow_c_extension(
            self.shared_.position_fields(),
            directive.begin(),
            CEdition::C23,
            c"#warning is a C23 extension",
        )? {
            return Err(PreprocessError::new(directive.begin(), c"#warning requires C23")?.into());
        }
        if self.shared_.suppress_warnings_ {
            return source.skip_line();
        }
        let message = Self::diagnostic_directive_text(source, b"#warning")?;
        if self.shared_.warnings_as_errors_ {
            return Err(PreprocessError::new(
                directive.begin(),
                crate::compat::file_input::path_prefix(&message),
            )?
            .into());
        }
        let warning = ByteString::concat(b"warning: ", message.as_bytes())?;
        let described = PreprocessorShared::describe(
            self.shared_.position_fields(),
            directive.begin(),
            crate::compat::file_input::path_prefix(&warning),
        )?;
        let mut err = std::io::stderr().lock();
        let _ = std::io::stdout().flush();
        let _ = err.write_all(described.as_bytes());
        let _ = std::io::stdout().flush();
        let _ = err.write_all(b"\n");
        Ok(())
    }

    fn diagnostic_directive_text(
        source: &mut SourceStack<'_, 'tu>,
        directive: &[u8],
    ) -> Result<ByteString, ExpansionFailure> {
        let mut message = ByteString::from_bytes(directive)?;
        let prefix = message.len();
        loop {
            let token = *source.next_in_line()?;
            if token.kind() == PPTokenKind::NewLine {
                break;
            }
            if message.len() == prefix || token.flags() & kLeadingSpace != 0 {
                message.push_back(b' ')?;
            }
            if !token.is_empty() {
                message.append(token.spelling())?;
            }
        }
        Ok(message)
    }

    fn run_conditional<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        role: IdentifierRole,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let taken;
        if role == IdentifierRole::If {
            taken = crate::compat::cpp_try!(self.evaluate_condition(source, expander, directive));
        } else {
            let name = Self::conditional_macro(
                source,
                directive,
                c"#ifdef and #ifndef require an identifier",
            )?;
            taken = !name.r#macro.is_null() == (role == IdentifierRole::Ifdef);
            let depth = self.shared_.conditionals_.borrow().len();
            let frame = source.current();
            if role == IdentifierRole::Ifndef && frame.guard_state.get() == GuardState::Start {
                frame.guard_state.set(GuardState::Open);
                frame.guard.set(Some(name));
                frame.guard_depth.set(depth);
            }
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.shared_.conditionals_.borrow_mut(),
            Conditional {
                location: directive.begin(),
                taken,
                in_else: false,
            },
        ));
        if !taken {
            crate::compat::cpp_try!(self.skip_group(source, expander));
        }
        Ok(())
    }

    fn conditional_macro(
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
        message: &CStr,
    ) -> Result<&'tu Identifier, ExpansionFailure> {
        let name = *source.next_in_line()?;
        if name.kind() != PPTokenKind::Identifier {
            return Err(PreprocessError::new(directive.begin(), message)?.into());
        }
        Self::expect_end_of_directive(source, directive)?;
        Ok(name
            .identifier()
            .expect("identifier token carries an interned identifier"))
    }

    fn check_elif_macro(
        this: PositionFields<'_, '_, '_>,
        role: IdentifierRole,
        directive: &StablePPToken<'_>,
    ) -> Result<(), ExpansionFailure> {
        if IsElifMacro(role)
            && !PreprocessorShared::allow_c_extension(
                this,
                directive.begin(),
                CEdition::C23,
                c"#elifdef and #elifndef are C23 extensions",
            )?
        {
            return Err(PreprocessError::new(
                directive.begin(),
                c"#elifdef and #elifndef require C23",
            )?
            .into());
        }
        Ok(())
    }

    fn run_elif_else_endif<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        role: IdentifierRole,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let in_else = {
            let conditionals = self.shared_.conditionals_.borrow();
            let depth = source.current().conditional_depth;
            if conditionals.len() <= depth {
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    directive.begin(),
                    c"#elif, #else or #endif without #if",
                ))
                .into());
            }
            conditionals.last().unwrap().in_else
        };
        Self::check_elif_macro(self.shared_.position_fields(), role, directive)?;
        if role == IdentifierRole::Endif {
            crate::compat::cpp_try!(Self::expect_end_of_directive(source, directive));
            self.shared_.conditionals_.borrow_mut().pop();
            return Ok(());
        }
        if in_else {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"#elif or #else after #else",
            ))
            .into());
        }
        if role == IdentifierRole::Else {
            self.shared_
                .conditionals_
                .borrow_mut()
                .last_mut()
                .unwrap()
                .in_else = true;
            crate::compat::cpp_try!(Self::expect_end_of_directive(source, directive));
        } else {
            crate::compat::cpp_try!(source.skip_line());
        }
        self.skip_group(source, expander)
    }

    fn skip_group<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
    ) -> Result<(), ExpansionFailure> {
        self.shared_.skipped_sections_.borrow_mut().clear();
        loop {
            if !crate::compat::cpp_try!(source.skip_to_directive()) {
                let location = self.shared_.conditionals_.borrow().last().unwrap().location;
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    location,
                    c"unterminated conditional directive",
                ))
                .into());
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.shared_
                    .skipped_directives_
                    .set(self.shared_.skipped_directives_.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.shared_.skipped_directives_.get();
                counter.pre_increment();
                self.shared_.skipped_directives_.set(counter);
            }
            source.allow_va_args(true);
            let name = *crate::compat::cpp_try!(source.next_in_line());
            source.allow_va_args(false);
            if name.kind() == PPTokenKind::NewLine {
                continue;
            }
            if name.kind() != PPTokenKind::Identifier {
                crate::compat::cpp_try!(source.skip_line());
                continue;
            }
            if crate::compat::cpp_try!(self.skip_group_directive(source, expander, &name)) {
                return Ok(());
            }
        }
    }

    fn skip_group_directive<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        name: &StablePPToken<'tu>,
    ) -> Result<bool, ExpansionFailure> {
        let role = RoleOf(
            name.identifier()
                .expect("identifier token carries an interned identifier"),
        );
        match role {
            IdentifierRole::If | IdentifierRole::Ifdef | IdentifierRole::Ifndef => {
                crate::compat::cpp_try!(self.shared_.skipped_sections_.borrow_mut().push(false));
            }
            IdentifierRole::Elif
            | IdentifierRole::Elifdef
            | IdentifierRole::Elifndef
            | IdentifierRole::Else => {
                let nested = {
                    let mut skipped = self.shared_.skipped_sections_.borrow_mut();
                    if !skipped.is_empty() {
                        if skipped.back() {
                            return Err(crate::compat::cpp_try!(PreprocessError::new(
                                name.begin(),
                                c"#elif or #else after #else",
                            ))
                            .into());
                        }
                        skipped.set_back(role == IdentifierRole::Else);
                        true
                    } else {
                        false
                    }
                };
                if nested {
                    crate::compat::cpp_try!(source.skip_line());
                    return Ok(false);
                }
            }
            IdentifierRole::Endif => {
                let nested = {
                    let mut skipped = self.shared_.skipped_sections_.borrow_mut();
                    if !skipped.is_empty() {
                        skipped.pop();
                        true
                    } else {
                        false
                    }
                };
                if nested {
                    crate::compat::cpp_try!(source.skip_line());
                    return Ok(false);
                }
            }
            IdentifierRole::Include | IdentifierRole::IncludeNext => {
                source.request_header_name();
                crate::compat::cpp_try!(source.skip_line());
                return Ok(false);
            }
            _ => {
                crate::compat::cpp_try!(source.skip_line());
                return Ok(false);
            }
        }
        if role == IdentifierRole::If
            || role == IdentifierRole::Ifdef
            || role == IdentifierRole::Ifndef
        {
            crate::compat::cpp_try!(source.skip_line());
            return Ok(false);
        }
        self.track_guard(source, role);
        Self::check_elif_macro(self.shared_.position_fields(), role, name)?;
        if role == IdentifierRole::Endif {
            crate::compat::cpp_try!(Self::expect_end_of_directive(source, name));
            self.shared_.conditionals_.borrow_mut().pop();
            return Ok(true);
        }
        let (in_else, taken) = {
            let conditionals = self.shared_.conditionals_.borrow();
            let top = conditionals.last().unwrap();
            (top.in_else, top.taken)
        };
        if in_else {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                name.begin(),
                c"#elif or #else after #else",
            ))
            .into());
        }
        if role == IdentifierRole::Else {
            self.shared_
                .conditionals_
                .borrow_mut()
                .last_mut()
                .unwrap()
                .in_else = true;
            crate::compat::cpp_try!(Self::expect_end_of_directive(source, name));
        } else if taken {
            crate::compat::cpp_try!(source.skip_line());
            return Ok(false);
        } else if IsElifMacro(role) {
            let binding = Self::conditional_macro(
                source,
                name,
                c"#elifdef and #elifndef require an identifier",
            )?;
            if !binding.r#macro.is_null() != (role == IdentifierRole::Elifdef) {
                return Ok(false);
            }
        } else if !crate::compat::cpp_try!(self.evaluate_condition(source, expander, name)) {
            return Ok(false);
        }
        let mut conditionals = self.shared_.conditionals_.borrow_mut();
        let conditional = conditionals.last_mut().unwrap();
        if conditional.taken {
            return Ok(false);
        }
        conditional.taken = true;
        Ok(true)
    }

    fn track_guard(&self, source: &SourceStack<'_, 'tu>, role: IdentifierRole) {
        let frame = source.current();
        match frame.guard_state.get() {
            GuardState::Start => {
                if role != IdentifierRole::Ifndef {
                    frame.guard_state.set(GuardState::None);
                }
            }
            GuardState::Open => {
                if self.shared_.conditionals_.borrow().len() == frame.guard_depth.get() + 1 {
                    if role == IdentifierRole::Endif {
                        frame.guard_state.set(GuardState::Closed);
                    } else if role == IdentifierRole::Elif
                        || IsElifMacro(role)
                        || role == IdentifierRole::Else
                    {
                        frame.guard_state.set(GuardState::None);
                    }
                }
            }
            GuardState::Closed => frame.guard_state.set(GuardState::None),
            GuardState::None => (),
            _ => unreachable!(),
        }
    }

    fn evaluate_condition<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<bool, ExpansionFailure> {
        struct ReplacedLine<'x, 'y, 's, 'e, 'env, 'tu> {
            source_: &'y mut SourceStack<'s, 'tu>,
            expander_: &'x mut MacroExpander<'e, 'tu>,
            positions_: &'env PreprocessorPositions<'env, 'tu>,
            end_: StablePPToken<'tu>,
        }
        impl ExpressionTokenCursor<ExpansionFailure> for ReplacedLine<'_, '_, '_, '_, '_, '_> {
            #[inline(always)]
            fn next_expression_token(
                &mut self,
            ) -> Result<&ExpressionTokenRecord<'_>, ExpansionFailure> {
                let token = crate::compat::cpp_try!(self.expander_.next_from(self.source_));
                if token.kind() != PPTokenKind::EndOfFile {
                    if token.spelling_flags() & kC23LiteralUcn != 0 {
                        std::hint::cold_path();
                        self.positions_.diagnose_c23_literal_ucn(token.begin())?;
                    }
                    return Ok(&token.record);
                }
                self.end_.set_kind(PPTokenKind::NewLine);
                Ok(&self.end_.record)
            }
        }
        source.begin_line_input(None);
        expander.set_controlling_expression(true);
        let result = {
            let mut line = ReplacedLine {
                source_: source,
                expander_: expander,
                positions_: self.positions_,
                end_: StablePPToken::new(
                    PPTokenHead {
                        kind: PPTokenKind::WhitespaceSequence,
                        flags: 0,
                        punctuator: 0,
                        spelling_flags: 0,
                        begin: 0,
                        end: 0,
                    },
                    b"",
                    None,
                    0,
                    0,
                ),
            };
            crate::compat::cpp_try!(self.evaluator_.evaluate_cursor(&mut line))
        };
        expander.set_controlling_expression(false);
        crate::compat::cpp_try!(source.end_line_input());
        if result.status == ControllingExpressionStatus::Empty {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"missing controlling expression",
            ))
            .into());
        }
        if result.status == ControllingExpressionStatus::Invalid {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"invalid controlling expression",
            ))
            .into());
        }
        Ok(result.value.bits != 0)
    }

    fn expect_end_of_directive(
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        if crate::compat::cpp_try!(source.next_in_line()).kind() != PPTokenKind::NewLine {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"extra tokens at the end of the directive",
            ))
            .into());
        }
        Ok(())
    }

    fn read_macro_name(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<ArenaNode<'tu, Identifier>, ExpansionFailure> {
        let name = *crate::compat::cpp_try!(source.next_in_line());
        let identifier = source.last_identifier();
        let is_predefined = Some(source.current().file) == self.shared_.predefined_.get();
        if name.kind() != PPTokenKind::Identifier {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"a macro name must be an identifier",
            ))
            .into());
        }
        let identifier = identifier.expect("identifier token carries an interned identifier node");
        let role = RoleOf(identifier.as_ref());
        if role == IdentifierRole::Defined
            || (role == IdentifierRole::ReservedMacroName && !is_predefined)
        {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                name.begin(),
                c"this name cannot be defined or undefined",
            ))
            .into());
        }
        Ok(identifier)
    }

    fn run_define(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let identifier = crate::compat::cpp_try!(self.read_macro_name(source, directive));
        let mut flags = 0u8;
        if self.shared_.modes_.language == 0
            && self.shared_.extension_warnings_ != ExtensionWarnings::Disabled
            && !self.shared_.warn_system_headers_
            && PreprocessorShared::in_system_header(
                self.shared_.position_fields(),
                directive.begin(),
            )
        {
            flags |= kQuietSystemMacro;
        }
        let name = StablePPToken::new(
            PPTokenHead {
                kind: PPTokenKind::Identifier,
                flags,
                punctuator: 0,
                spelling_flags: 0,
                begin: directive.begin(),
                end: 0,
            },
            identifier.as_ref().spelling_bytes(),
            Some(identifier.as_ref()),
            0,
            0,
        );
        let mut tokens = LineTokens::new(self, source);
        let r#macro = crate::compat::cpp_try!(self.definition_parser_.parse(&mut tokens, &name));
        if let Some(existing) = identifier.as_ref().r#macro.get() {
            let defined_at = existing.meta1.location;
            if (defined_at >= self.shared_.command_line_begin_.get()
                && defined_at < self.shared_.command_line_end_.get())
                || (defined_at >= self.shared_.host_predefines_begin_.get()
                    && defined_at < self.shared_.host_predefines_end_.get())
            {
                Self::bind_macro(&self.shared_.macro_state_, identifier, Some(r#macro));
                return Ok(());
            }
            if !self
                .definition_parser_
                .same_definition(existing, r#macro.as_ref())
            {
                if !self.shared_.hosted_
                    || !PreprocessorShared::in_system_header(
                        self.shared_.position_fields(),
                        directive.begin(),
                    )
                {
                    return Err(crate::compat::cpp_try!(PreprocessError::new(
                        directive.begin(),
                        c"macro redefined differently",
                    ))
                    .into());
                }
                Self::bind_macro(&self.shared_.macro_state_, identifier, Some(r#macro));
            }
            return Ok(());
        }
        Self::bind_macro(&self.shared_.macro_state_, identifier, Some(r#macro));
        Ok(())
    }

    fn run_undef(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let identifier = crate::compat::cpp_try!(self.read_macro_name(source, directive));
        crate::compat::cpp_try!(Self::expect_end_of_directive(source, directive));
        Self::bind_macro(&self.shared_.macro_state_, identifier, None);
        Ok(())
    }

    fn bind_macro(
        macro_state: &MacroExpansionState,
        name: ArenaNode<'tu, Identifier>,
        definition: Option<ArenaNode<'tu, MacroDefinition>>,
    ) {
        let target = definition.map_or(std::ptr::null_mut(), ArenaNode::as_ptr);
        if name.r#macro.ptr() == target {
            return;
        }
        name.set_link(|id| &id.r#macro, definition);
        macro_state
            .binding_revision
            .set(macro_state.binding_revision.get().wrapping_add(1));
    }

    fn run_include<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
        next: bool,
    ) -> Result<(), ExpansionFailure> {
        source.request_header_name();
        let first = *crate::compat::cpp_try!(source.next_in_line());
        let mut name = ByteString::new();
        let mut angle = false;
        if first.kind() == PPTokenKind::HeaderName {
            let after = *source.next_in_line()?;
            if after.kind() != PPTokenKind::NewLine {
                source.begin_line_input(Some(&after));
                self.read_replaced_line(source, expander)?;
                source.end_line_input()?;
                if !self.shared_.line_tokens_.borrow().is_empty() {
                    return Err(PreprocessError::new(
                        directive.begin(),
                        c"extra tokens at the end of the directive",
                    )?
                    .into());
                }
            }
            let spelling = first.spelling();
            crate::compat::cpp_try!(name.assign(&spelling[1..spelling.len() - 1]));
            angle = spelling[0] == b'<';
        } else if first.kind() == PPTokenKind::NewLine {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"#include requires a file name",
            ))
            .into());
        } else {
            name = crate::compat::cpp_try!(
                self.read_replaced_include_name(source, expander, directive, &first, &mut angle)
            );
        }
        self.include_file(source, directive, &name, angle, next)
    }

    fn read_replaced_include_name<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
        first: &StablePPToken<'tu>,
        angle: &mut bool,
    ) -> Result<ByteString, ExpansionFailure> {
        source.begin_line_input(Some(first));
        crate::compat::cpp_try!(self.read_replaced_line(source, expander));
        crate::compat::cpp_try!(source.end_line_input());
        let mut name = ByteString::new();
        let c_source = self.shared_.modes_.language == 0;
        let tokens = self.shared_.line_tokens_.borrow();
        if tokens.len() == 1 {
            let token = &tokens[0];
            if c_source {
                let spelling = token.spelling();
                if token.kind() == PPTokenKind::StringLiteral
                    && token.len() > 2
                    && spelling[0] == b'"'
                {
                    return Ok(ByteString::from_bytes(&spelling[1..spelling.len() - 1])?);
                }
            } else if DecodeOrdinaryString(token, &mut name)? {
                return Ok(name);
            }
        }
        if tokens.len() >= 3
            && IsPunctuatorToken(tokens.first().unwrap(), TokenKind::OP_LT)
            && IsPunctuatorToken(tokens.last().unwrap(), TokenKind::OP_GT)
        {
            for i in 1..tokens.len() - 1 {
                if (c_source || i != 1) && (tokens[i].flags() & kLeadingSpace) != 0 {
                    crate::compat::cpp_try!(name.push_back(b' '));
                }
                if !tokens[i].is_empty() {
                    crate::compat::cpp_try!(name.append(tokens[i].spelling()));
                }
            }
            if !name.as_bytes().contains(&b'>') {
                *angle = true;
                return Ok(name);
            }
        }
        Err(crate::compat::cpp_try!(PreprocessError::new(
            directive.begin(),
            c"#include requires a header name or string literal",
        ))
        .into())
    }

    fn find_include(
        &self,
        name: &ByteString,
        angle: bool,
        next: bool,
        path: &mut ByteString,
        index: &mut i32,
    ) -> Result<Option<SourceFileHandle<'tu>>, ExpansionFailure> {
        *index = -1;
        let start = if angle {
            self.shared_.angle_paths_.get()
        } else {
            0
        };
        let search = |first: usize,
                      path: &mut ByteString,
                      index: &mut i32|
         -> Result<Option<SourceFileHandle<'tu>>, ExpansionFailure> {
            let paths = self.shared_.include_paths_.borrow();
            for i in first..paths.len() {
                path.move_assign(crate::compat::cpp_try!(joined_path(&paths[i], name)));
                let found = crate::compat::cpp_try!(self.shared_.files_.open(path));
                if found.is_some() {
                    *index = i as i32;
                    return Ok(found);
                }
            }
            Ok(None)
        };
        if next {
            let found_in = self.shared_.current_search_index_.get();
            return search(
                if found_in < 0 {
                    start
                } else {
                    found_in as usize + 1
                },
                path,
                index,
            );
        }
        let c_source = self.shared_.modes_.language == 0;
        if c_source && name.as_bytes().first() == Some(&b'/') {
            crate::compat::cpp_try!(path.assign(name.as_bytes()));
            return Ok(crate::compat::cpp_try!(self.shared_.files_.open(path)));
        }
        if angle {
            let found = crate::compat::cpp_try!(search(start, path, index));
            if found.is_some() || c_source {
                return Ok(found);
            }
        }
        let slash = {
            let inclusion = self
                .shared_
                .files_
                .inclusion(self.shared_.current_inclusion_.get());
            let current = if c_source {
                inclusion.entry_name()
            } else {
                &inclusion.presumed_name
            };
            let slash = current.as_bytes().iter().rposition(|&c| c == b'/');
            crate::compat::cpp_try!(path.assign(&current.as_bytes()[..slash.map_or(0, |i| i + 1)]));
            slash
        };
        crate::compat::cpp_try!(path.append(name.as_bytes()));
        let found = crate::compat::cpp_try!(self.shared_.files_.open(path));
        if found.is_some() {
            return Ok(found);
        }
        if !angle {
            let found = crate::compat::cpp_try!(search(start, path, index));
            if found.is_some() {
                return Ok(found);
            }
        }
        if c_source || slash.is_none() {
            Ok(None)
        } else {
            crate::compat::cpp_try!(path.assign(name.as_bytes()));
            Ok(crate::compat::cpp_try!(self.shared_.files_.open(path)))
        }
    }

    pub(super) fn can_include(
        &self,
        name: &ByteString,
        angle: bool,
        next: bool,
    ) -> Result<bool, ExpansionFailure> {
        let mut path = ByteString::new();
        let mut index = 0;
        Ok(
            crate::compat::cpp_try!(self.find_include(name, angle, next, &mut path, &mut index))
                .is_some(),
        )
    }

    fn include_file(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        directive: &StablePPToken<'tu>,
        name: &ByteString,
        angle: bool,
        next: bool,
    ) -> Result<(), ExpansionFailure> {
        let mut path = ByteString::new();
        let mut index = 0;
        let file =
            crate::compat::cpp_try!(self.find_include(name, angle, next, &mut path, &mut index));
        let Some(file) = file else {
            if angle {
                let note = self.shared_.missing_headers_note_.borrow();
                if !note.as_bytes().is_empty() {
                    let message = ByteString::concat(b"include file not found\n", note.as_bytes())?;
                    return Err(PreprocessError::new(
                        directive.begin(),
                        CStr::from_bytes_until_nul(message.as_bytes_with_nul()).unwrap(),
                    )?
                    .into());
                }
            }
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"include file not found",
            ))
            .into());
        };
        if self
            .shared_
            .once_files_
            .borrow()
            .find(file.identity())
            .is_some()
        {
            return Ok(());
        }
        if let Some(guard) = file.guard()
            && !guard.r#macro.is_null()
        {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.shared_
                    .guarded_skips_
                    .set(self.shared_.guarded_skips_.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.shared_.guarded_skips_.get();
                counter.pre_increment();
                self.shared_.guarded_skips_.set(counter);
            }
            return Ok(());
        }
        if source.depth() > kMaxIncludeDepth {
            return Err(crate::compat::cpp_try!(PreprocessError::new(
                directive.begin(),
                c"#include nested too deeply",
            ))
            .into());
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.shared_
                .includes_
                .set(self.shared_.includes_.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.shared_.includes_.get();
            counter.pre_increment();
            self.shared_.includes_.set(counter);
        }
        let system = source.current_inclusion_view().is_system(directive.begin())
            || (index >= 0 && index as usize >= self.shared_.system_paths_.get());
        let conditional_depth = self.shared_.conditionals_.borrow().len();
        crate::compat::cpp_try!(source.enter_with_system(
            file,
            crate::compat::cpp_try!(ByteString::from_bytes(path.as_bytes())),
            conditional_depth,
            index,
            directive.begin(),
            system,
        ));
        let ignored = self.shared_.ignored_extension_groups_.get();
        if ignored != 0 {
            let frame = source.current();
            frame.extension_warnings_on_entry.set(ignored);
            let base = frame.base;
            self.shared_
                .extension_group_changes_
                .borrow_mut()
                .insert(base, ignored, true)?;
        }
        Ok(())
    }

    fn run_line<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
        directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        source.begin_line_input(None);
        crate::compat::cpp_try!(self.read_replaced_line(source, expander));
        crate::compat::cpp_try!(source.end_line_input());
        let new_line = source.directive_location();
        let (number, has_name, name) = {
            let tokens = self.shared_.line_tokens_.borrow();
            if tokens.is_empty() || tokens.len() > 2 || tokens[0].kind() != PPTokenKind::PPNumber {
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    directive.begin(),
                    c"#line requires a line number",
                ))
                .into());
            }
            let digits = tokens[0].spelling();
            let c23_separators =
                self.shared_.modes_.language == 0 && self.shared_.modes_.c_edition >= CEdition::C23;
            let mut number = 0u64;
            for i in 0..digits.len() {
                let c = digits[i];
                if c23_separators
                    && c == b'\''
                    && i != 0
                    && i + 1 < digits.len()
                    && digits[i - 1].is_ascii_digit()
                    && digits[i + 1].is_ascii_digit()
                {
                    continue;
                }
                if !c.is_ascii_digit() {
                    return Err(crate::compat::cpp_try!(PreprocessError::new(
                        directive.begin(),
                        c"#line requires a digit sequence",
                    ))
                    .into());
                }
                number = number.wrapping_mul(10).wrapping_add((c - b'0') as u64);
                if number > kMaxLineNumber {
                    return Err(crate::compat::cpp_try!(PreprocessError::new(
                        directive.begin(),
                        c"#line number out of range",
                    ))
                    .into());
                }
            }
            if number == 0 {
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    directive.begin(),
                    c"#line number out of range",
                ))
                .into());
            }
            let mut name = ByteString::new();
            let has_name = tokens.len() == 2;
            if has_name && !crate::compat::cpp_try!(DecodeOrdinaryString(&tokens[1], &mut name)) {
                return Err(crate::compat::cpp_try!(PreprocessError::new(
                    directive.begin(),
                    c"#line requires an ordinary string literal",
                ))
                .into());
            }
            (number, has_name, name)
        };
        let inclusion_index = source.current().inclusion;
        let mut inclusion = self.shared_.files_.inclusion_mut(inclusion_index);
        let next_physical = crate::compat::cpp_try!(
            inclusion
                .file()
                .physical_line(new_line.wrapping_sub(inclusion.base))
        )
        .wrapping_add(1) as i64;
        // The copied old name is constructed before vector allocation.
        let state = SourceLineState {
            until: new_line,
            line_delta: inclusion.line_delta,
            presumed_name: crate::compat::cpp_try!(ByteString::from_bytes(
                inclusion.presumed_name.as_bytes(),
            )),
        };
        crate::compat::cpp_try!(vector::push(&mut inclusion.earlier, state));
        inclusion.line_delta = number as i64 - next_physical;
        if has_name {
            crate::compat::cpp_try!(inclusion.presumed_name.assign(name.as_bytes()));
            inclusion.file_literal.set(None);
        }
        Ok(())
    }

    pub(super) fn language_pragma_family(token: &StablePPToken<'_>) -> bool {
        PragmaWord(token, b"GCC") || PragmaWord(token, b"clang")
    }

    fn run_language_pragma(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let name = *source.next_in_line()?;
        if name.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        if Self::visibility_pragma_name(&name) {
            let mut operands = [name; 5];
            let mut count = 0;
            while count < operands.len() {
                operands[count] = *source.next_in_line()?;
                if matches!(
                    operands[count].kind(),
                    PPTokenKind::NewLine | PPTokenKind::EndOfFile
                ) {
                    break;
                }
                count += 1;
            }
            if count == operands.len() {
                source.skip_line()?;
            }
            return self.apply_visibility_pragma(&operands[..count]);
        }
        let action = *source.next_in_line()?;
        if action.kind() == PPTokenKind::NewLine {
            return self.apply_language_pragma(source, location, &name, &action, &action);
        }
        let warning = *source.next_in_line()?;
        self.apply_language_pragma(source, location, &name, &action, &warning)?;
        if warning.kind() != PPTokenKind::NewLine {
            source.skip_line()?;
        }
        Ok(())
    }

    pub(super) fn visibility_pragma_name(token: &StablePPToken<'_>) -> bool {
        PragmaWord(token, b"visibility")
    }

    pub(super) fn apply_visibility_pragma(
        &self,
        operands: &[StablePPToken<'_>],
    ) -> Result<(), ExpansionFailure> {
        if operands.len() == 1 && PragmaWord(&operands[0], b"pop") {
            let mut stack = self.shared_.visibility_pragma_stack_.borrow_mut();
            let Some(saved) = stack.pop() else {
                return Ok(());
            };
            self.shared_.visibility_pragma_.set(saved);
        } else if operands.len() == 4
            && PragmaWord(&operands[0], b"push")
            && IsPunctuatorToken(&operands[1], TokenKind::OP_LPAREN)
            && operands[2].kind() == PPTokenKind::Identifier
            && IsPunctuatorToken(&operands[3], TokenKind::OP_RPAREN)
        {
            let mut value = SV_DEFAULT;
            let spelling = operands[2].spelling();
            if !source_visibility(spelling, spelling.len(), &mut value) {
                return Ok(());
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.shared_.visibility_pragma_stack_.borrow_mut(),
                self.shared_.visibility_pragma_.get(),
            ));
            let mut pragma = self.shared_.visibility_pragma_.get();
            pragma.specified = true;
            pragma.value = value;
            self.shared_.visibility_pragma_.set(pragma);
        } else {
            return Ok(());
        }
        let pragma = self.shared_.visibility_pragma_.get();
        if let Some(observer) = self.shared_.visibility_pragma_observer_.get() {
            crate::compat::cpp_try!(observer.note_visibility_pragma(pragma));
        }
        Ok(())
    }

    pub(super) fn apply_language_pragma(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        location: u32,
        name: &StablePPToken<'_>,
        action: &StablePPToken<'_>,
        warning: &StablePPToken<'_>,
    ) -> Result<(), ExpansionFailure> {
        if PragmaWord(name, b"system_header") {
            source.mark_system_header(location);
            return Ok(());
        }
        if self.shared_.extension_warnings_ == ExtensionWarnings::Disabled
            || !PragmaWord(name, b"diagnostic")
        {
            return Ok(());
        }
        let previous = self.shared_.ignored_extension_groups_.get();
        if PragmaWord(action, b"push") {
            vector::push(
                &mut self.shared_.saved_extension_groups_.borrow_mut(),
                previous,
            )?;
        } else if PragmaWord(action, b"pop") {
            if let Some(saved) = self.shared_.saved_extension_groups_.borrow_mut().pop() {
                self.shared_.ignored_extension_groups_.set(saved);
            }
        } else if PragmaWord(action, b"ignored") {
            let mut option = ByteString::new();
            if DecodeOrdinaryString(warning, &mut option)? {
                let edition = match option.as_bytes() {
                    b"-Wc++14-extensions" => Some(14),
                    b"-Wc++17-extensions" => Some(17),
                    b"-Wc++20-extensions" => Some(20),
                    b"-Wc++23-extensions" => Some(23),
                    _ => None,
                };
                if let Some(edition) = edition {
                    self.shared_.ignored_extension_groups_.set(
                        self.shared_.ignored_extension_groups_.get()
                            | PreprocessorShared::extension_group(edition),
                    );
                }
            }
        }
        let current = self.shared_.ignored_extension_groups_.get();
        if current != previous {
            self.shared_
                .extension_group_changes_
                .borrow_mut()
                .insert(location, current, true)?;
        }
        Ok(())
    }

    pub(super) fn c_stdc_pragma(&self, token: &StablePPToken<'_>) -> bool {
        self.shared_.identifiers_.language() == SourceLanguage::C && PragmaWord(token, b"STDC")
    }

    pub(super) fn c_float_pragma(token: &StablePPToken<'_>) -> CFloatPragma {
        if PragmaWord(token, b"FENV_ACCESS") {
            return CFloatPragma::FenvAccess;
        }
        if PragmaWord(token, b"FP_CONTRACT") {
            return CFloatPragma::FpContract;
        }
        if PragmaWord(token, b"CX_LIMITED_RANGE") {
            return CFloatPragma::CxLimitedRange;
        }
        CFloatPragma::None
    }

    pub(super) fn apply_c_float_pragma(
        &self,
        pragma: CFloatPragma,
        mode: &StablePPToken<'_>,
        complete: bool,
        location: u32,
    ) -> Result<(), ExpansionFailure> {
        let mut setting = CPragmaSetting::Unspecified;
        if PragmaWord(mode, b"ON") {
            setting = CPragmaSetting::On;
        } else if PragmaWord(mode, b"OFF") {
            setting = CPragmaSetting::Off;
        } else if PragmaWord(mode, b"DEFAULT") {
            setting = CPragmaSetting::Default;
        }
        if !complete || setting == CPragmaSetting::Unspecified {
            return Err(ExpansionFailure::Preprocess(crate::compat::cpp_try!(
                PreprocessError::new(
                    location,
                    match pragma {
                        CFloatPragma::FenvAccess => {
                            c"expected ON, OFF, or DEFAULT after STDC FENV_ACCESS"
                        }
                        CFloatPragma::FpContract => {
                            c"expected ON, OFF, or DEFAULT after STDC FP_CONTRACT"
                        }
                        _ => c"expected ON, OFF, or DEFAULT after STDC CX_LIMITED_RANGE",
                    },
                )
            )));
        }
        if let Some(observer) = self.shared_.float_pragma_observer_.get() {
            crate::compat::cpp_try!(observer.note_c_float_pragma(pragma, setting));
        }
        Ok(())
    }

    fn run_pragma_directive(
        &self,
        source: &mut SourceStack<'_, 'tu>,
    ) -> Result<(), ExpansionFailure> {
        let first = *crate::compat::cpp_try!(source.next_in_line());
        if first.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        if first.kind() == PPTokenKind::Identifier
            && first
                .identifier()
                .is_some_and(|id| RoleOf(id) == IdentifierRole::Once)
        {
            crate::compat::cpp_try!(Self::mark_once_file(
                source.current().file,
                &mut self.shared_.once_files_.borrow_mut(),
            ));
        } else if first.kind() == PPTokenKind::Identifier && first.spelling() == b"pack" {
            crate::compat::cpp_try!(self.run_pack_pragma(source, &first));
            return Ok(());
        } else if self.c_stdc_pragma(&first) {
            let location = first.begin();
            let name = *source.next_in_line()?;
            if name.kind() == PPTokenKind::NewLine {
                return Ok(());
            }
            let pragma = Self::c_float_pragma(&name);
            if pragma != CFloatPragma::None {
                let mode = *source.next_in_line()?;
                let complete = mode.kind() == PPTokenKind::NewLine
                    || source.next_in_line()?.kind() == PPTokenKind::NewLine;
                return self.apply_c_float_pragma(pragma, &mode, complete, location);
            }
        } else if Self::language_pragma_family(&first) {
            return self.run_language_pragma(source, first.begin());
        } else {
            let pragma = Self::macro_pragma(&first);
            if pragma != MacroPragma::None {
                return self.run_macro_pragma(source, pragma);
            }
        }
        source.skip_line()
    }

    pub(super) fn macro_pragma(token: &StablePPToken<'_>) -> MacroPragma {
        if token.kind() == PPTokenKind::Identifier {
            if token.spelling() == b"push_macro" {
                return MacroPragma::Push;
            }
            if token.spelling() == b"pop_macro" {
                return MacroPragma::Pop;
            }
        }
        MacroPragma::None
    }

    fn run_macro_pragma(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        pragma: MacroPragma,
    ) -> Result<(), ExpansionFailure> {
        let open = *source.next_in_line()?;
        if open.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        let name = *source.next_in_line()?;
        if name.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        let close = *source.next_in_line()?;
        if close.kind() == PPTokenKind::NewLine {
            return Ok(());
        }
        self.apply_macro_pragma(pragma, &open, &name, &close)?;
        source.skip_line()
    }

    pub(super) fn apply_macro_pragma(
        &self,
        pragma: MacroPragma,
        open: &StablePPToken<'_>,
        name: &StablePPToken<'_>,
        close: &StablePPToken<'_>,
    ) -> Result<(), ExpansionFailure> {
        if !IsPunctuatorToken(open, TokenKind::OP_LPAREN)
            || name.kind() != PPTokenKind::StringLiteral
            || !IsPunctuatorToken(close, TokenKind::OP_RPAREN)
        {
            return Ok(());
        }
        let mut parts = TextLiteralParts {
            prefix: EncodingPrefix::None,
            raw: false,
            quote: 0,
            body_begin: 0,
            body_end: 0,
            suffix_begin: 0,
        };
        let spelling = name.spelling();
        if !SplitTextLiteral(spelling, name.len(), &mut parts)
            || parts.prefix != EncodingPrefix::None
            || parts.raw
            || parts.suffix_begin != name.len()
            || parts.body_begin == parts.body_end
        {
            return Ok(());
        }
        let identifier = self
            .shared_
            .identifiers_
            .intern_node(&spelling[parts.body_begin as usize..parts.body_end as usize])
            .map_err(ExpansionFailure::Intern)?;
        let id = identifier.id();
        let mut saved_macros = self.shared_.saved_macros_.borrow_mut();
        if pragma == MacroPragma::Push {
            match saved_macros.find_mut(&id) {
                Some(top) => {
                    let next = top.0;
                    let saved = if let Some(node) = self.shared_.free_saved_macros_.get() {
                        self.shared_.free_saved_macros_.set(node.next.get());
                        node.next.set(next);
                        node
                    } else {
                        self.shared_.arena_.alloc_node(SavedMacro {
                            binding: Link::null(),
                            next: Cell::new(next),
                        })?
                    };
                    identifier.copy_link(|ident| &ident.r#macro, saved, |s| &s.binding);
                    top.0 = Some(saved);
                }
                None => {
                    let saved = if let Some(node) = self.shared_.free_saved_macros_.get() {
                        self.shared_.free_saved_macros_.set(node.next.get());
                        node.next.set(None);
                        node
                    } else {
                        self.shared_.arena_.alloc_node(SavedMacro {
                            binding: Link::null(),
                            next: Cell::new(None),
                        })?
                    };
                    identifier.copy_link(|ident| &ident.r#macro, saved, |s| &s.binding);
                    saved_macros.insert(&id, &SavedMacroLink(Some(saved)))?;
                }
            }
        } else if let Some(top) = saved_macros.find_mut(&id)
            && let Some(saved) = top.0
        {
            if !std::ptr::eq(identifier.r#macro.ptr(), saved.binding.ptr()) {
                saved.copy_link(|s| &s.binding, identifier, |ident| &ident.r#macro);
                self.shared_.macro_state_.binding_revision.set(
                    self.shared_
                        .macro_state_
                        .binding_revision
                        .get()
                        .wrapping_add(1),
                );
            }
            top.0 = saved.next.get();
            saved.next.set(self.shared_.free_saved_macros_.get());
            self.shared_.free_saved_macros_.set(Some(saved));
        }
        Ok(())
    }

    fn run_pack_pragma(
        &self,
        source: &mut SourceStack<'_, 'tu>,
        _directive: &StablePPToken<'tu>,
    ) -> Result<(), ExpansionFailure> {
        let mut operands = Vec::new();
        loop {
            let token = *crate::compat::cpp_try!(source.next_in_line());
            if token.kind() == PPTokenKind::NewLine || token.kind() == PPTokenKind::EndOfFile {
                break;
            }
            crate::compat::cpp_try!(vector::push(&mut operands, token));
        }
        self.apply_pack_pragma(&operands)
    }

    pub(super) fn apply_pack_pragma(
        &self,
        operands: &[StablePPToken<'_>],
    ) -> Result<(), ExpansionFailure> {
        let (mut push, mut pop, mut has_value) = (false, false, false);
        let mut value = 0u32;
        for token in operands {
            if token.kind() == PPTokenKind::Identifier && token.spelling() == b"push" {
                push = true;
            } else if token.kind() == PPTokenKind::Identifier && token.spelling() == b"pop" {
                pop = true;
            } else if token.kind() == PPTokenKind::Identifier && token.spelling() == b"show" {
                return Ok(());
            } else if token.kind() == PPTokenKind::PPNumber {
                value = 0;
                for &byte in token.spelling() {
                    if !byte.is_ascii_digit() {
                        break;
                    }
                    value = value.wrapping_mul(10).wrapping_add((byte - b'0') as u32);
                }
                has_value = true;
            }
        }
        if push {
            crate::compat::cpp_try!(vector::push(
                &mut self.shared_.pack_stack_.borrow_mut(),
                self.shared_.pack_.get(),
            ));
        }
        if pop {
            if let Some(saved) = self.shared_.pack_stack_.borrow_mut().pop() {
                self.shared_.pack_.set(saved);
            }
            if !has_value {
                return Ok(());
            }
        }
        if has_value && value != 0 && (value & value.wrapping_sub(1)) != 0 {
            return Ok(());
        }
        if has_value || (!push && !pop) {
            self.shared_.pack_.set(value);
        }
        Ok(())
    }

    pub(super) fn continue_macro_arguments_with(
        &self,
        source: &mut SourceStack<'_, 'tu>,
    ) -> Result<bool, ExpansionFailure> {
        if !self.shared_.hosted_ || !source.at_directive() {
            return Ok(false);
        }
        let mut directive = crate::compat::cpp_try!(MacroExpander::new(
            self.shared_.arena_,
            self.shared_.identifiers_,
            self.shared_.names_,
            self,
            &self.shared_.macro_state_,
        ));
        directive.set_binary_exponents(source.binary_exponents());
        directive.set_digit_separators(source.digit_separators());
        directive.set_c_edition(self.shared_.modes_.c_edition);
        directive.set_hosted_recursion(self.shared_.hosted_);
        crate::compat::cpp_try!(self.run_directive(source, &mut directive));
        Ok(true)
    }

    pub(super) fn read_replaced_line<'s, 'e>(
        &self,
        source: &mut SourceStack<'s, 'tu>,
        expander: &mut MacroExpander<'e, 'tu>,
    ) -> Result<(), ExpansionFailure> {
        self.shared_.line_tokens_.borrow_mut().clear();
        loop {
            let token = *crate::compat::cpp_try!(expander.next_from(source));
            if token.kind() == PPTokenKind::EndOfFile {
                return Ok(());
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.shared_.line_tokens_.borrow_mut(),
                token,
            ));
        }
    }
}
