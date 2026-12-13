#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/source/source_stack.cpp.

use super::arena_h::MonotonicArena;
use super::embedded_resource_h::{EmbeddedResource, EmbeddedResourceFailure};
use super::identifier_table_h::{Identifier, IdentifierTable};
use super::macro_expander_h::{
    ExpansionEnvironment, ExpansionFailure, ExpansionInput, ExpansionInputBase,
};
use super::pp_lexer_h::{PPLexer, PPLexerOptions};
use super::pp_token_cursor_h::PPTokenCursor;
use super::pp_token_h::*;
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_names_h::{PreprocessorNames, VariadicMacroName};
use super::source_files_h::{SourceFileHandle, SourceFiles, kNoInclusion, kNoLocation};
use super::source_stack_h::{
    GuardState, SourceFrameLexer, SourceFrameObserver, SourceStack, TextState,
};
use crate::compat::byte_string::ByteString;
use crate::compat::owned::Owned;
use crate::compat::vector;
use crate::source_frames::{SourceFrameBuild, source_frame_lex};

#[inline(always)]
fn EndToken<'a>(location: u32) -> StablePPToken<'a> {
    StablePPToken::end_of_file(location)
}

/// Why a text lexing pass left its frame's lexer loan: a finished token in
/// the output slot (with its variadic macro name, if it is one), a directive's
/// `#` at line start, or the end of the file.
enum SourceTextExit<'tu> {
    Token,
    VariadicName(&'tu Identifier),
    Directive(u32),
    EndOfFile(u32),
}

#[inline(always)]
fn bump_tokens_read(tokens_read: &mut super::telemetry_h::Counter) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        *tokens_read = tokens_read.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        tokens_read.pre_increment();
    }
}

impl<'env, 'tu> SourceStack<'env, 'tu> {
    pub fn new(
        files: &'env SourceFiles<'tu>,
        identifiers: &'env IdentifierTable<'tu>,
        arena: MonotonicArena<'tu>,
        names: &'env PreprocessorNames<'tu>,
        observer: &'env dyn SourceFrameObserver<'tu>,
    ) -> Self {
        Self {
            files_: files,
            identifiers_: identifiers,
            arena_: arena,
            names_: names,
            observer_: observer,
            frames_: Vec::new(),
            resource_: None,
            token_: EndToken(0),
            peeked_: EndToken(0),
            last_identifier_: None,
            has_peeked_: false,
            line_mode_: false,
            line_ended_: false,
            text_state_: TextState::Source,
            allow_va_args_: false,
            hosted_: false,
            keep_comments_: false,
            report_splices_: false,
            conditional_escapes_: false,
            cxx_edition_: 11,
            assembler_: false,
            unicode_literal_prefixes_: true,
            c_edition_: super::source_language_h::CEdition::C17,
            line_comments_: true,
            digraphs_: true,
            digit_separators_: false,
            binary_exponents_: false,
            directive_location_: 0,
            #[cfg(not(feature = "telemetry-off"))]
            tokens_read_: 0,
            #[cfg(feature = "telemetry-off")]
            tokens_read_: super::telemetry_h::Counter::from_value(0),
            input_base_: ExpansionInputBase,
        }
    }
}

impl<'env, 'tu> SourceStack<'env, 'tu> {
    pub(super) fn embed(&mut self, resource: Owned<EmbeddedResource<'tu>>) {
        drop(self.resource_.replace(resource));
        self.text_state_ = TextState::Embed;
    }

    pub fn enter(
        &mut self,
        file: SourceFileHandle<'tu>,
        presumed_name: ByteString,
        conditional_depth: usize,
        search_index: i32,
        included_at: u32,
    ) -> Result<(), ExpansionFailure> {
        self.enter_with_system(
            file,
            presumed_name,
            conditional_depth,
            search_index,
            included_at,
            false,
        )
    }

    pub fn enter_with_system(
        &mut self,
        file: SourceFileHandle<'tu>,
        presumed_name: ByteString,
        conditional_depth: usize,
        search_index: i32,
        included_at: u32,
        system: bool,
    ) -> Result<(), ExpansionFailure> {
        let parent = if included_at != kNoLocation {
            self.current().inclusion
        } else {
            kNoInclusion
        };
        let frame = SourceFrameBuild::<
            SourceFileHandle<'tu>,
            SourceFrameLexer<'tu>,
            Option<&'tu Identifier>,
            _,
        >::new::<ExpansionFailure>(file, || {
            crate::compat::reentrant::Slot::new(Vec::new())
        })?;
        let inclusion = self
            .files_
            .enter(file, presumed_name, parent, included_at)
            .map_err(ExpansionFailure::Files)?;
        let frame = frame.in_inclusion(inclusion);
        let (base, frame) = self
            .files_
            .publish_entry_base(inclusion, system, |base| frame.at_base(base));
        let c_source = self.identifiers_.language() == super::source_language_h::SourceLanguage::C;
        // The lexer is built in the frame's lexer allocation; when splices are
        // reported, its options carry the frame's own splice sink.
        let frame = frame.finish(
            c_source && self.report_splices_,
            conditional_depth,
            search_index,
            GuardState::Start,
            |file, spaced_splice_offsets| {
                let options = PPLexerOptions {
                    location_base: base,
                    header_names_on_request: true,
                    c_source,
                    conditional_escapes: self.conditional_escapes_,
                    cxx_edition: self.cxx_edition_,
                    assembler: self.assembler_,
                    unicode_literal_prefixes: self.unicode_literal_prefixes_,
                    c_edition: self.c_edition_,
                    line_comments: self.line_comments_ || system,
                    digraphs: self.digraphs_,
                    binary_exponents: self.binary_exponents_,
                    digit_separators: self.digit_separators_,
                    gnu_escapes: self.hosted_,
                    keyword_macros: self.hosted_,
                    dollar_identifiers: self.hosted_ && !self.assembler_,
                    legacy_comment_bytes: self.hosted_,
                    lone_quotes: self.hosted_,
                    crlf_splices: c_source || self.hosted_,
                    spaced_splice_offsets,
                    ..PPLexerOptions::default()
                };
                PPLexer::new(file.data().buffer(), &options).map_err(ExpansionFailure::Source)
            },
        )?;
        vector::push(&mut self.frames_, frame).map_err(ExpansionFailure::Allocation)?;
        self.observer_.current_frame_changed(Some(self.current()));
        Ok(())
    }

    pub fn mark_system_header(&mut self, location: u32) {
        let base = {
            let mut inclusion = self.files_.inclusion_at_mut_view(location);
            if inclusion.parent == kNoInclusion {
                return;
            }
            inclusion.system_from = inclusion.system_from.min(location);
            inclusion.base
        };
        if self.line_comments_ {
            return;
        }
        for frame in self.frames_.iter_mut().rev() {
            if frame.get().base == base {
                source_frame_lex(frame, |lexer, _| lexer.allow_line_comments());
                return;
            }
        }
    }
}

impl<'env, 'tu> ExpansionInput<'tu> for SourceStack<'env, 'tu> {
    fn next(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        if self.has_peeked_ {
            self.has_peeked_ = false;
            self.token_ = self.peeked_;
            return Ok(&self.token_);
        }
        if self.line_mode_ {
            return self.lex_line_into(false);
        }
        self.lex_text_into(false)
    }

    fn next_header_operand(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        if !self.has_peeked_ && (!self.line_mode_ || !self.line_ended_) {
            self.request_header_name();
        }
        self.next()
    }

    fn peek(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        if !self.has_peeked_ {
            if self.line_mode_ {
                crate::compat::cpp_try!(self.lex_line_into(true));
            } else {
                crate::compat::cpp_try!(self.lex_text_into(true));
            }
            self.has_peeked_ = true;
        }
        Ok(&self.peeked_)
    }

    fn continue_macro_arguments(
        &mut self,
        _environment: &dyn ExpansionEnvironment<'tu>,
    ) -> Result<bool, ExpansionFailure> {
        let observer = self.observer_;
        observer.continue_macro_arguments(self)
    }
}

impl<'env, 'tu> SourceStack<'env, 'tu> {
    #[inline(always)]
    fn output_token(&mut self, peek: bool) -> &mut StablePPToken<'tu> {
        if peek {
            &mut self.peeked_
        } else {
            &mut self.token_
        }
    }

    #[inline(always)]
    fn token_ref(&self, peek: bool) -> &StablePPToken<'tu> {
        if peek { &self.peeked_ } else { &self.token_ }
    }

    #[cold]
    #[inline(never)]
    fn lex_non_source_text(&mut self, peek: bool) -> Result<bool, ExpansionFailure> {
        if !matches!(self.text_state_, TextState::Embed) {
            *self.output_token(peek) = EndToken(self.directive_location_);
            return Ok(true);
        }
        let resource = self.resource_.as_mut().unwrap().get_mut();
        let token = if peek {
            &mut self.peeked_
        } else {
            &mut self.token_
        };
        if resource.next(token)? {
            bump_tokens_read(&mut self.tokens_read_);
            return Ok(true);
        }
        drop(self.resource_.take());
        self.text_state_ = TextState::Source;
        Ok(false)
    }

    #[cold]
    #[inline(never)]
    fn handle_text_eof(&mut self, begin: u32, peek: bool) -> Result<bool, ExpansionFailure> {
        if self.frames_.len() == 1 {
            self.text_state_ = TextState::End;
            self.directive_location_ = begin;
            *self.output_token(peek) = EndToken(begin);
            return Ok(true);
        }
        crate::compat::cpp_try!(self.leave_file());
        Ok(false)
    }

    #[cold]
    #[inline(never)]
    fn handle_directive_start(&mut self, begin: u32, peek: bool) -> &StablePPToken<'tu> {
        self.text_state_ = TextState::Directive;
        self.directive_location_ = begin;
        let out = self.output_token(peek);
        *out = EndToken(begin);
        out
    }

    #[cold]
    #[inline(never)]
    fn variadic_macro_name_error(
        names: &'env PreprocessorNames<'tu>,
        ident_ref: &'tu Identifier,
        location: u32,
    ) -> ExpansionFailure {
        let va_args = names.va_args.as_ref();
        let message = if std::ptr::eq(ident_ref, va_args) {
            c"__VA_ARGS__ outside a variadic macro's replacement list"
        } else {
            c"__VA_OPT__ outside a variadic macro's replacement list"
        };
        match PreprocessError::new(location, message) {
            Ok(error) => ExpansionFailure::Preprocess(error),
            Err(error) => ExpansionFailure::Allocation(error),
        }
    }

    #[cold]
    #[inline(never)]
    fn lex_text_retaining_comments(
        &mut self,
        peek: bool,
    ) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        let mut flags = if self.current().at_line_start.get() {
            kStartOfLine | kLeadingSpace
        } else {
            0
        };
        loop {
            let exit = source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, frame| {
                loop {
                    let lexed = crate::compat::cpp_try!(
                        lexer
                            .next_retaining_comments()
                            .map_err(ExpansionFailure::Source)
                    );
                    match lexed.kind {
                        PPTokenKind::WhitespaceSequence => {
                            flags |= kLeadingSpace;
                            continue;
                        }
                        PPTokenKind::NewLine => {
                            flags |= kLeadingSpace | kStartOfLine;
                            frame.at_line_start().set(true);
                            continue;
                        }
                        PPTokenKind::EndOfFile => {
                            return Ok(SourceTextExit::EndOfFile(lexed.begin));
                        }
                        _ => (),
                    }
                    if (flags & kStartOfLine) != 0 {
                        frame.at_line_start().set(false);
                        if lexed.punctuator == kHashPunctuator {
                            return Ok(SourceTextExit::Directive(lexed.begin));
                        }
                    }
                    let guard = frame.guard_state().get();
                    if guard != GuardState::Open && guard != GuardState::None {
                        frame.guard_state().set(GuardState::None);
                    }
                    bump_tokens_read(&mut self.tokens_read_);
                    let token = if peek {
                        &mut self.peeked_
                    } else {
                        &mut self.token_
                    };
                    if lexed.kind == PPTokenKind::Identifier {
                        token.record.write_lexed_head(&lexed, flags);
                        let identifier = crate::compat::cpp_try!(
                            self.identifiers_
                                .intern_node(lexed.bytes())
                                .map_err(ExpansionFailure::Intern)
                        );
                        let ident_ref = identifier.as_ref();
                        token.set_spelling(ident_ref.spelling_bytes());
                        token.set_identifier(Some(ident_ref));
                        if VariadicMacroName(ident_ref) {
                            ::std::hint::cold_path();
                            return Ok(SourceTextExit::VariadicName(ident_ref));
                        }
                        return Ok(SourceTextExit::Token);
                    }
                    let data = frame.file().data().buffer().data();
                    let arena = &self.arena_;
                    match token
                        .record
                        .write_lexed_token_in_source(lexed, flags, data, |bytes| {
                            arena
                                .copy_bytes_slice(bytes)
                                .map_err(ExpansionFailure::Allocation)
                        }) {
                        ::std::result::Result::Ok(()) => return Ok(SourceTextExit::Token),
                        ::std::result::Result::Err(__cppgm_error) => {
                            ::std::hint::cold_path();
                            return ::std::result::Result::Err(__cppgm_error);
                        }
                    }
                }
            });
            match crate::compat::cpp_try!(exit) {
                SourceTextExit::Token => return Ok(self.token_ref(peek)),
                SourceTextExit::VariadicName(ident_ref) => {
                    return Self::variadic_name_token(
                        self.token_ref(peek),
                        self.allow_va_args_,
                        self.names_,
                        ident_ref,
                    );
                }
                SourceTextExit::Directive(begin) => {
                    return Ok(self.handle_directive_start(begin, peek));
                }
                SourceTextExit::EndOfFile(begin) => {
                    if crate::compat::cpp_try!(self.handle_text_eof(begin, peek)) {
                        return Ok(self.token_ref(peek));
                    }
                    flags |= kLeadingSpace | kStartOfLine;
                }
            }
        }
    }

    #[inline(never)]
    fn lex_text_into(&mut self, peek: bool) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        if !matches!(self.text_state_, TextState::Source)
            && crate::compat::cpp_try!(self.lex_non_source_text(peek))
        {
            return Ok(self.token_ref(peek));
        }
        if self.keep_comments_ {
            return self.lex_text_retaining_comments(peek);
        }
        let mut owner = self.frames_.last_mut().unwrap();
        let mut flags = if owner.get().at_line_start.get() {
            kStartOfLine | kLeadingSpace
        } else {
            0
        };
        loop {
            let exit = source_frame_lex(&mut *owner, |lexer, frame| {
                loop {
                    let space = crate::compat::cpp_try!(
                        lexer.skip_space().map_err(ExpansionFailure::Source)
                    );
                    flags |= space;
                    if (space & kStartOfLine) != 0 {
                        frame.at_line_start().set(true);
                    }
                    let lexed = crate::compat::cpp_try!(
                        lexer.next_lexed().map_err(ExpansionFailure::Source)
                    );
                    if lexed.kind.0.wrapping_sub(2) >= 9 {
                        ::std::hint::cold_path();
                        match lexed.kind {
                            PPTokenKind::WhitespaceSequence => {
                                flags |= kLeadingSpace;
                                continue;
                            }
                            PPTokenKind::NewLine => {
                                flags |= kLeadingSpace | kStartOfLine;
                                frame.at_line_start().set(true);
                                continue;
                            }
                            PPTokenKind::EndOfFile => {
                                return Ok(SourceTextExit::EndOfFile(lexed.begin));
                            }
                            _ => (),
                        }
                    }
                    if (flags & kStartOfLine) != 0 {
                        frame.at_line_start().set(false);
                        if lexed.punctuator == kHashPunctuator {
                            return Ok(SourceTextExit::Directive(lexed.begin));
                        }
                    }
                    let guard = frame.guard_state().get();
                    if guard != GuardState::Open && guard != GuardState::None {
                        ::std::hint::cold_path();
                        frame.guard_state().set(GuardState::None);
                    }
                    bump_tokens_read(&mut self.tokens_read_);
                    let token = if peek {
                        &mut self.peeked_
                    } else {
                        &mut self.token_
                    };
                    if lexed.kind == PPTokenKind::Identifier {
                        // Write the 12-byte header and tail before calling `intern_node`
                        // so none of the header fields need to be spilled across the call.
                        token.record.write_lexed_head(&lexed, flags);
                        // Read the table from its field here: a copy captures the field,
                        // not the table, so the loan keeps nothing extra live across the
                        // loop.
                        let identifiers = self.identifiers_;
                        let identifier = crate::compat::cpp_try!(
                            identifiers
                                .intern_node(lexed.bytes())
                                .map_err(ExpansionFailure::Intern)
                        );
                        let ident_ref = identifier.as_ref();
                        token.set_spelling(ident_ref.spelling_bytes());
                        token.set_identifier(Some(ident_ref));
                        if VariadicMacroName(ident_ref) {
                            ::std::hint::cold_path();
                            return Ok(SourceTextExit::VariadicName(ident_ref));
                        }
                        return Ok(SourceTextExit::Token);
                    }
                    let data = frame.file().data().buffer().data();
                    let arena = &self.arena_;
                    match token
                        .record
                        .write_lexed_token_in_source(lexed, flags, data, |bytes| {
                            arena
                                .copy_bytes_slice(bytes)
                                .map_err(ExpansionFailure::Allocation)
                        }) {
                        ::std::result::Result::Ok(()) => return Ok(SourceTextExit::Token),
                        ::std::result::Result::Err(__cppgm_error) => {
                            ::std::hint::cold_path();
                            return ::std::result::Result::Err(__cppgm_error);
                        }
                    }
                }
            });
            match crate::compat::cpp_try!(exit) {
                SourceTextExit::Token => return Ok(self.token_ref(peek)),
                SourceTextExit::VariadicName(ident_ref) => {
                    return Self::variadic_name_token(
                        self.token_ref(peek),
                        self.allow_va_args_,
                        self.names_,
                        ident_ref,
                    );
                }
                SourceTextExit::Directive(begin) => {
                    return Ok(self.handle_directive_start(begin, peek));
                }
                SourceTextExit::EndOfFile(begin) => {
                    if crate::compat::cpp_try!(self.handle_text_eof(begin, peek)) {
                        return Ok(self.token_ref(peek));
                    }
                    flags |= kLeadingSpace | kStartOfLine;
                    owner = self.frames_.last_mut().unwrap();
                }
            }
        }
    }

    /// The tail of a lexed `__VA_ARGS__` or `__VA_OPT__` token, already in
    /// its output slot: outside a variadic macro's replacement list it is an
    /// error.
    #[cold]
    #[inline(never)]
    fn variadic_name_token<'t>(
        token: &'t StablePPToken<'tu>,
        allow_va_args: bool,
        names: &'env PreprocessorNames<'tu>,
        ident_ref: &'tu Identifier,
    ) -> Result<&'t StablePPToken<'tu>, ExpansionFailure> {
        if !allow_va_args {
            return Err(Self::variadic_macro_name_error(
                names,
                ident_ref,
                token.begin(),
            ));
        }
        Ok(token)
    }

    pub fn next_in_line(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        self.read_line_token_into(false)
    }

    #[inline(never)]
    fn read_line_token_into(
        &mut self,
        peek: bool,
    ) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        // The output slot is chosen before the loan, so the loan captures one
        // slot and the token is returned from it directly.
        let token = if peek {
            &mut self.peeked_
        } else {
            &mut self.token_
        };
        let exit = source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, frame| {
            let mut flags = 0;
            loop {
                let lexed =
                    crate::compat::cpp_try!(lexer.next_lexed().map_err(ExpansionFailure::Source));
                if lexed.kind == PPTokenKind::WhitespaceSequence {
                    flags |= kLeadingSpace;
                    continue;
                }
                if lexed.kind == PPTokenKind::NewLine || lexed.kind == PPTokenKind::EndOfFile {
                    frame.at_line_start().set(true);
                    *token = StablePPToken::new(
                        PPTokenHead {
                            kind: PPTokenKind::NewLine,
                            flags,
                            punctuator: lexed.punctuator,
                            spelling_flags: lexed.spelling_flags,
                            begin: lexed.begin,
                            end: lexed.end,
                        },
                        b"",
                        None,
                        0,
                        lexed.origin,
                    );
                    return Ok(SourceTextExit::Token);
                }
                bump_tokens_read(&mut self.tokens_read_);
                if lexed.kind == PPTokenKind::Identifier {
                    token.record.write_lexed_head(&lexed, flags);
                    // Read the table from its field here, as in `lex_text_into`.
                    let identifiers = self.identifiers_;
                    let identifier = crate::compat::cpp_try!(
                        identifiers
                            .intern_node(lexed.bytes())
                            .map_err(ExpansionFailure::Intern)
                    );
                    self.last_identifier_ = Some(identifier);
                    let ident_ref = identifier.as_ref();
                    token.set_spelling(ident_ref.spelling_bytes());
                    token.set_identifier(Some(ident_ref));
                    if VariadicMacroName(ident_ref) {
                        ::std::hint::cold_path();
                        return Ok(SourceTextExit::VariadicName(ident_ref));
                    }
                    return Ok(SourceTextExit::Token);
                }
                let data = frame.file().data().buffer().data();
                let arena = &self.arena_;
                match token
                    .record
                    .write_lexed_token_in_source(lexed, flags, data, |bytes| {
                        arena
                            .copy_bytes_slice(bytes)
                            .map_err(ExpansionFailure::Allocation)
                    }) {
                    ::std::result::Result::Ok(()) => return Ok(SourceTextExit::Token),
                    ::std::result::Result::Err(__cppgm_error) => {
                        ::std::hint::cold_path();
                        return ::std::result::Result::Err(__cppgm_error);
                    }
                }
            }
        });
        match crate::compat::cpp_try!(exit) {
            SourceTextExit::VariadicName(ident_ref) => {
                Self::variadic_name_token(&*token, self.allow_va_args_, self.names_, ident_ref)
            }
            _ => Ok(&*token),
        }
    }

    pub fn skip_line(&mut self) -> Result<(), ExpansionFailure> {
        if self.line_mode_ && self.line_ended_ {
            return Ok(());
        }
        self.has_peeked_ = false;
        source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, frame| {
            lexer
                .skip_plain_line_rest()
                .map_err(ExpansionFailure::Source)?;
            loop {
                let kind =
                    crate::compat::cpp_try!(lexer.next().map_err(ExpansionFailure::Source)).kind;
                if kind == PPTokenKind::NewLine || kind == PPTokenKind::EndOfFile {
                    break;
                }
            }
            frame.at_line_start().set(true);
            self.line_ended_ = true;
            Ok(())
        })
    }

    pub fn begin_line_input(&mut self, first: Option<&StablePPToken<'tu>>) {
        self.line_mode_ = true;
        self.line_ended_ = false;
        self.has_peeked_ = first.is_some();
        if let Some(first) = first {
            self.peeked_ = *first;
        }
    }

    pub fn end_line_input(&mut self) -> Result<(), ExpansionFailure> {
        if !self.line_ended_ {
            crate::compat::cpp_try!(self.skip_line());
        }
        self.line_mode_ = false;
        self.has_peeked_ = false;
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn lex_line_into(&mut self, peek: bool) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        if self.line_ended_ {
            let location = self.directive_location_;
            let out = self.output_token(peek);
            *out = EndToken(location);
            return Ok(out);
        }
        let token = crate::compat::cpp_try!(self.read_line_token_into(peek));
        if token.kind() == PPTokenKind::NewLine {
            let begin = token.begin();
            self.line_ended_ = true;
            self.directive_location_ = begin;
            let out = self.output_token(peek);
            *out = EndToken(begin);
            return Ok(out);
        }
        Ok(self.token_ref(peek))
    }

    pub fn skip_to_directive(&mut self) -> Result<bool, ExpansionFailure> {
        source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, frame| {
            let mut line_start = frame.at_line_start().get();
            loop {
                if line_start {
                    lexer.skip_plain_lines().map_err(ExpansionFailure::Source)?;
                }
                let lexed = crate::compat::cpp_try!(
                    lexer.next().copied().map_err(ExpansionFailure::Source)
                );
                match lexed.kind {
                    PPTokenKind::WhitespaceSequence => continue,
                    PPTokenKind::NewLine => {
                        line_start = true;
                        continue;
                    }
                    PPTokenKind::EndOfFile => {
                        frame.at_line_start().set(true);
                        return Ok(false);
                    }
                    _ => (),
                }
                if line_start && lexed.punctuator == kHashPunctuator {
                    frame.at_line_start().set(false);
                    self.directive_location_ = lexed.begin;
                    return Ok(true);
                }
                line_start = false;
            }
        })
    }

    #[cold]
    #[inline(never)]
    fn leave_file(&mut self) -> Result<(), ExpansionFailure> {
        let frame = self.frames_.last().unwrap().get();
        // Failure keeps the frame alive and on the stack, matching C++.
        crate::compat::cpp_try!(self.observer_.leaving_file(frame));
        self.frames_.pop();
        self.observer_
            .current_frame_changed(self.frames_.last().map(|f| f.get()));
        Ok(())
    }
}

impl From<crate::compat::BadAlloc> for ExpansionFailure {
    fn from(error: crate::compat::BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

impl From<EmbeddedResourceFailure> for ExpansionFailure {
    fn from(error: EmbeddedResourceFailure) -> Self {
        match error {
            EmbeddedResourceFailure::Allocation(error) => Self::Allocation(error),
            EmbeddedResourceFailure::Preprocess(error) => Self::Preprocess(error),
        }
    }
}
