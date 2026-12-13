//! Translation of dev/src/lex/post_tokenizer.h.
use super::identifier_table_h::InternError;
use super::macro_expander_h::ExpansionFailure;
use super::number_literal_h::NumberDialect;
use super::post_token_h::PostToken;
use super::preprocessor_h::SourcePositions;
use super::source_buffer_h::SourceFailure;
use super::string_concatenation_h::StringLiteralSequence;
use super::token_spelling_h::TokenSpelling;
use crate::compat::byte_string::{ByteString, StringError};
use crate::token_input::{ParserInput, PostTokenSource};

// A single exception sum preserves producer failures separately from local
// string/allocation and identifier-interning exceptions; no catch or reset.
// Result carries the zero-sized marker; the thrown object is the kind, which
// rests in the slot selected by the producer's error type.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum PostTokenFailure<E: PostTokenThrown> as PostTokenFailureKind {
        Input(E),
        Diagnostic(ExpansionFailure),
        String(StringError),
        Intern(InternError),
    }
}
crate::compat::thrown_slot!(SourceFailure => PostTokenFailureKind<SourceFailure>);
crate::compat::thrown_slot!(ExpansionFailure => PostTokenFailureKind<ExpansionFailure>);
// The validation probes drive the tokenizer with a unit producer error.
crate::compat::thrown_slot!(() => PostTokenFailureKind<()>);

pub type ParserPostTokenizer<'a, E> = PostTokenizer<'a, E, ParserInput<'a, E>>;

pub struct PostTokenizer<'a, E = SourceFailure, I = PostTokenSource<'a, E>> {
    pub(super) state_: PostTokenState<'a, E>,
    pub(super) input_: I,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    std::mem::size_of::<PostTokenizer<'static>>() == 344
        && std::mem::align_of::<PostTokenizer<'static>>() == 8
);

pub(super) struct PostTokenState<'a, E> {
    // Reverse the two owning members for C++ reverse member destruction.
    pub(super) strings_: StringLiteralSequence,
    pub(super) floating_text_: ByteString,
    pub(super) scalar_: [u8; 16],
    pub(super) diagnose_binary_literals_: bool,
    pub(super) iso_c_before_c99_: bool,
    pub(super) defer_imaginary_values_: bool,
    pub(super) after_operator_: bool,
    pub(super) split_suffix_end_: u32,
    pub(super) split_suffix_begin_: u32,
    pub(super) split_suffix_: TokenSpelling,
    pub(super) token_: PostToken,
    pub(super) target_: super::target_model_h::Target,
    pub(super) cxx_edition_: u8,
    pub(super) short_wchar_: bool,
    pub(super) c23_: bool,
    pub(super) conditional_escapes_: bool,
    pub(super) literals_: NumberDialect,
    pub(super) positions_: Option<&'a dyn SourcePositions>,
    pub(super) failure_: std::marker::PhantomData<fn() -> E>,
}
// The language options and source span updates act on owned state only.

impl<'a, E: PostTokenThrown, I> PostTokenizer<'a, E, I> {
    pub fn set_c23(&mut self, enabled: bool) {
        self.state_.c23_ = enabled;
    }

    pub fn set_short_wchar(&mut self, enabled: bool) {
        self.state_.short_wchar_ = enabled;
        self.state_.strings_.set_short_wchar(enabled);
    }

    pub fn defer_imaginary_values(&mut self) {
        self.state_.defer_imaginary_values_ = true;
    }

    pub(crate) fn deferred_imaginary_values(&self) -> bool {
        self.state_.defer_imaginary_values_
    }

    pub fn set_source_positions(
        &mut self,
        positions: &'a dyn SourcePositions,
        iso_c_before_c99: bool,
        diagnose_binary_literals: bool,
    ) {
        self.state_.positions_ = Some(positions);
        self.state_.iso_c_before_c99_ = iso_c_before_c99;
        self.state_.diagnose_binary_literals_ = diagnose_binary_literals;
    }
}
