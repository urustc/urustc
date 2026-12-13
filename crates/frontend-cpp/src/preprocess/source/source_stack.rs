//! Translation of dev/src/preprocess/source/source_stack.h.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::embedded_resource_h::EmbeddedResource;
use super::identifier_table_h::{Identifier, IdentifierTable};
use super::macro_expander_h::{ExpansionFailure, ExpansionInputBase};
use super::pp_lexer_h::{MacroSpellingScratch, PPLexer};
use super::pp_token_h::StablePPToken;
use super::preprocessor_names_h::PreprocessorNames;
use super::source_files_h::{SourceFileHandle, SourceFiles, SourceInclusion};
use super::source_language_h::CEdition;
use super::telemetry_h::Counter;
use crate::compat::owned::Owned;
use std::cell::{Ref, RefCell, RefMut};

pub use crate::source_frames::GuardState;
pub type SourceFrame<'a> = crate::source_frames::SourceFrameStorage<
    SourceFileHandle<'a>,
    SourceFrameLexer<'a>,
    Option<&'a Identifier>,
>;

/// The stack's handle of one frame: shared views and lexer loans only.
pub type OwnedSourceFrame<'a> = crate::source_frames::SourceFrameOwner<
    SourceFileHandle<'a>,
    SourceFrameLexer<'a>,
    Option<&'a Identifier>,
>;

/// The frame's lexer: it reads the stationary source image for 'a and
/// reports spaced splices into its own frame's sink (`PPLexer<'a, 's>`).
pub struct SourceFrameLexer<'a>(std::marker::PhantomData<&'a ()>);

impl<'a> crate::source_frames::FrameLexerFamily for SourceFrameLexer<'a> {
    type At<'s> = PPLexer<'a, 's>;
}

pub trait SourceFrameObserver<'a> {
    fn leaving_file(&self, frame: &SourceFrame<'a>) -> Result<(), ExpansionFailure>;
    fn current_frame_changed(&self, _frame: Option<&SourceFrame<'a>>) {}
    fn continue_macro_arguments(
        &self,
        _source: &mut SourceStack<'_, 'a>,
    ) -> Result<bool, ExpansionFailure> {
        Ok(false)
    }
}

pub(crate) struct SourceFrameObserverBase;
impl Drop for SourceFrameObserverBase {
    fn drop(&mut self) {}
}

pub(super) enum TextState {
    Source,
    Directive,
    End,
    Embed,
}

/// The frame and lexer allocations stay stable even when frames_ grows.
pub struct SourceStack<'env, 'tu> {
    pub(super) files_: &'env SourceFiles<'tu>,
    pub(super) identifiers_: &'env IdentifierTable<'tu>,
    pub(super) arena_: MonotonicArena<'tu>,
    pub(super) names_: &'env PreprocessorNames<'tu>,
    pub(super) observer_: &'env dyn SourceFrameObserver<'tu>,
    pub(super) resource_: Option<Owned<EmbeddedResource<'tu>>>,
    pub(super) frames_: Vec<OwnedSourceFrame<'tu>>,
    pub(super) token_: StablePPToken<'tu>,
    pub(super) peeked_: StablePPToken<'tu>,
    pub(super) last_identifier_: Option<ArenaNode<'tu, Identifier>>,
    pub(super) has_peeked_: bool,
    pub(super) line_mode_: bool,
    pub(super) line_ended_: bool,
    pub(super) text_state_: TextState,
    pub(super) allow_va_args_: bool,
    pub(super) hosted_: bool,
    pub(super) keep_comments_: bool,
    pub(super) report_splices_: bool,
    pub(super) conditional_escapes_: bool,
    pub(super) cxx_edition_: u8,
    pub(super) assembler_: bool,
    pub(super) unicode_literal_prefixes_: bool,
    pub(super) c_edition_: CEdition,
    pub(super) line_comments_: bool,
    pub(super) digraphs_: bool,
    pub(super) digit_separators_: bool,
    pub(super) binary_exponents_: bool,
    pub(super) directive_location_: u32,
    pub(super) tokens_read_: Counter,
    pub(super) input_base_: ExpansionInputBase,
}

impl<'env, 'tu> SourceStack<'env, 'tu> {
    pub fn depth(&self) -> usize {
        self.frames_.len()
    }

    pub fn current(&self) -> &SourceFrame<'tu> {
        self.frames_.last().unwrap().get()
    }

    /// The arena node of the most recently stabilized identifier token.
    #[inline(always)]
    pub fn last_identifier(&self) -> Option<ArenaNode<'tu, Identifier>> {
        self.last_identifier_
    }

    /// The current inclusion borrowed for a read.
    pub fn current_inclusion_view(&self) -> Ref<'_, SourceInclusion<'tu>> {
        let inclusion = self.current().inclusion;
        self.files_.inclusion(inclusion)
    }

    pub fn current_inclusion_mut(&self) -> RefMut<'_, SourceInclusion<'tu>> {
        let inclusion = self.current().inclusion;
        self.files_.inclusion_mut(inclusion)
    }

    pub fn capture_macro_spelling(&mut self, scratch: Option<&'tu RefCell<MacroSpellingScratch>>) {
        crate::source_frames::source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, _| {
            lexer.capture_macro_spelling(scratch)
        });
    }

    pub fn copy_written_macro_spelling(
        &mut self,
        arena: MonotonicArena<'tu>,
    ) -> Result<&'tu [u8], super::macro_definition_h::DefinitionFailure> {
        crate::source_frames::source_frame_lex(self.frames_.last_mut().unwrap(), |lexer, _| {
            lexer
                .with_written_macro_spelling(|bytes| arena.copy_bytes_slice(bytes))
                .map_err(super::macro_definition_h::DefinitionFailure::Source)?
                .map_err(super::macro_definition_h::DefinitionFailure::Allocation)
        })
    }

    pub fn at_directive(&self) -> bool {
        matches!(self.text_state_, TextState::Directive)
    }

    pub fn at_end(&self) -> bool {
        matches!(self.text_state_, TextState::End)
    }

    pub fn directive_location(&self) -> u32 {
        self.directive_location_
    }

    pub fn begin_directive(&mut self) {
        self.text_state_ = TextState::Source;
    }

    pub fn request_header_name(&mut self) {
        // Its request mutates only context's Cell; no lexer borrow spans this
        // call.
        self.current()
            .with_lexer(|lexer| lexer.request_header_name());
    }

    pub fn allow_va_args(&mut self, allow: bool) {
        self.allow_va_args_ = allow;
    }

    pub fn set_hosted(&mut self, enabled: bool) {
        self.hosted_ = enabled;
    }

    pub fn set_keep_comments(&mut self, enabled: bool) {
        self.keep_comments_ = enabled;
    }

    pub fn set_report_splices(&mut self, on: bool) {
        self.report_splices_ = on;
    }

    pub fn digit_separators(&self) -> bool {
        self.digit_separators_
    }

    pub fn binary_exponents(&self) -> bool {
        self.binary_exponents_
    }

    pub fn set_conditional_escapes(&mut self, on: bool) {
        self.conditional_escapes_ = on;
    }
    pub fn set_cxx20(&mut self, on: bool) {
        self.set_cxx_edition(if on { 20 } else { 11 });
    }
    pub fn set_cxx_edition(&mut self, edition: u8) {
        self.cxx_edition_ = edition;
    }
    pub fn set_assembler(&mut self, on: bool) {
        self.assembler_ = on;
    }
    pub fn set_unicode_literal_prefixes(&mut self, on: bool) {
        self.unicode_literal_prefixes_ = on;
    }
    pub fn set_c_edition(&mut self, edition: CEdition) {
        self.c_edition_ = edition;
    }
    pub fn set_line_comments(&mut self, on: bool) {
        self.line_comments_ = on;
    }
    pub fn set_digraphs(&mut self, on: bool) {
        self.digraphs_ = on;
    }
    pub fn set_number_syntax(&mut self, separators: bool, exponents: bool) {
        self.digit_separators_ = separators;
        self.binary_exponents_ = exponents;
    }

    pub fn tokens_read(&self) -> Counter {
        self.tokens_read_
    }
}
