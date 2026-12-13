use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    node::Must as _,
};
use crate::*;
use urc_memory::{
    arena_slice::PackedTokenRecord,
    lent_lookahead::{LentDemand, LentLookahead, LentRecordCursor, LentSequence},
};

#[derive(Clone, Copy)]
pub struct RetainedToken<'a>(pp_token_h::StablePPToken<'a>);

impl<'a> RetainedToken<'a> {
    #[inline(always)]
    pub fn record(&self) -> &pp_token_h::PPToken {
        self.0.record.as_raw_ref()
    }

    #[inline(always)]
    pub fn spelling(&self) -> &'a [u8] {
        self.0.spelling()
    }
}

trait StableCursor<'a, E> {
    fn demand(&mut self) -> Result<RetainedToken<'a>, E>;
}

impl<'a, 'env, 'tu: 'a> StableCursor<'a, ExpansionFailure>
    for preprocessor_h::PreprocessorCursor<'env, 'tu>
{
    #[inline(always)]
    fn demand(&mut self) -> Result<RetainedToken<'a>, ExpansionFailure> {
        Ok(RetainedToken(*self.next_stable()?))
    }
}

pub struct RetainedTokens<'a, E = ExpansionFailure> {
    cursor: &'a mut (dyn StableCursor<'a, E> + 'a),
}

impl<'a> RetainedTokens<'a, ExpansionFailure> {
    pub fn new<'env, 'tu: 'a>(
        cursor: &'a mut preprocessor_h::PreprocessorCursor<'env, 'tu>,
    ) -> Self {
        Self { cursor }
    }
}

impl<'a, E> RetainedTokens<'a, E> {
    #[inline(always)]
    pub fn demand(&mut self) -> Result<RetainedToken<'a>, E> {
        self.cursor.demand()
    }
}

#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum WriterRange {
    Source,
    Suffix,
    NumericPrefix,
    LiteralData,
}

/// A post token whose source, user-defined suffix and literal data ranges
/// were each found empty or inside a byte region borrowed for `'a`.
#[derive(Clone, Copy)]
pub struct WriterToken<'a> {
    token: &'a post_token_h::PostToken,
    source: &'a [u8],
    suffix: &'a [u8],
    data: &'a [u8],
    identifier: Option<&'a Identifier>,
}

/// The bytes of `(text, length)` inside one of `regions`, or `None`. An
/// empty range is empty bytes wherever (or whether) it points.
fn certified_range<'a>(text: *const u8, length: u32, regions: &[&'a [u8]]) -> Option<&'a [u8]> {
    if length == 0 {
        return Some(&[]);
    }
    let length = length as usize;
    regions.iter().find_map(|region| {
        let offset = text.addr().wrapping_sub(region.as_ptr().addr());
        if offset <= region.len() && length <= region.len() - offset {
            Some(&region[offset..offset + length])
        } else {
            None
        }
    })
}

impl<'a> WriterToken<'a> {
    /// Certify `token` against `regions`: `None` unless each of its source,
    /// suffix and literal data ranges is empty or lies inside one region.
    /// `identifier` is the typed identifier the token's value is expected
    /// to hold; it is kept only for an identifier token whose value holds
    /// exactly it.
    #[inline]
    pub fn certify(
        token: &'a post_token_h::PostToken,
        regions: &[&'a [u8]],
        identifier: Option<&'a Identifier>,
    ) -> Option<Self> {
        let identifier = identifier.filter(|id| {
            token.kind == post_token_h::PostTokenKind::Identifier
                && std::ptr::eq(*id, token.value.identifier())
        });
        Some(Self {
            token,
            source: certified_range(token.source.text, token.source.length, regions)?,
            suffix: certified_range(token.ud_suffix.text, token.ud_suffix.length, regions)?,
            data: certified_range(token.data, token.size, regions)?,
            identifier,
        })
    }

    /// The identifier an identifier token holds, typed; `None` for every
    /// other category and for an identifier token without a table entry.
    #[inline]
    pub fn identifier(&self) -> Option<&'a Identifier> {
        self.identifier
    }

    /// The imaginary literal's deferred value; `None` for other tokens.
    #[inline]
    pub fn imaginary_value(&self) -> Option<u64> {
        let token = self.token;
        (token.kind == post_token_h::PostTokenKind::Literal
            && token.form == post_token_h::LiteralForm::Imaginary)
            .then(|| token.value.imaginary_value())
    }

    #[inline]
    pub fn record(&self) -> &'a post_token_h::PostToken {
        self.token
    }

    /// The source spelling, for every category.
    #[inline]
    pub fn source(&self) -> &'a [u8] {
        self.source
    }

    /// The user-defined suffix spelling, for every category.
    #[inline]
    pub fn ud_suffix(&self) -> &'a [u8] {
        self.suffix
    }

    /// The literal data, for every category.
    #[inline]
    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    /// One writer range of a category that defines it.
    #[inline]
    pub fn bytes(&self, range: WriterRange) -> &'a [u8] {
        use post_token_h::{LiteralForm, PostTokenKind};
        let token = self.token;
        match range {
            WriterRange::Source => {
                assert!(matches!(
                    token.kind,
                    PostTokenKind::Simple
                        | PostTokenKind::Identifier
                        | PostTokenKind::Literal
                        | PostTokenKind::UserDefinedLiteral
                        | PostTokenKind::Invalid
                ));
                self.source
            }
            WriterRange::Suffix => {
                assert!(token.kind == PostTokenKind::UserDefinedLiteral);
                self.suffix
            }
            WriterRange::NumericPrefix => {
                assert!(
                    token.kind == PostTokenKind::UserDefinedLiteral
                        && matches!(token.form, LiteralForm::Integer | LiteralForm::Floating)
                );
                let length = token.source.length.wrapping_sub(token.ud_suffix.length);
                &self.source[..length as usize]
            }
            WriterRange::LiteralData => {
                assert!(
                    (token.kind == PostTokenKind::Literal && !token.multicharacter)
                        || (token.kind == PostTokenKind::UserDefinedLiteral
                            && !matches!(token.form, LiteralForm::Integer | LiteralForm::Floating))
                );
                self.data
            }
        }
    }
}

use macro_expander_h::ExpansionFailure;
use post_tokenizer_h::{PostTokenFailure, PostTokenizer};
use preprocess_error_h::PreprocessError;
use preprocessor_h::{Preprocessor, PreprocessorCore, PreprocessorCounters, PreprocessorOptions};
use source_buffer_h::SourceError;

use identifier_table_h::{Identifier, IdentifierInterner, InternError};
use number_literal_h::NumberDialect;
use post_tokenizer_h::PostTokenThrown;
use pp_token_cursor_h::PPTokenCursor;
use pp_token_h::{PPToken, PPTokenHead, PPTokenKind, PPTokenTail};
use source_buffer_h::SourceFailure;
use target_model_h::Target;

/// The post-tokenizer's producer: preprocessing token records lent for one
/// demand each.
pub type PPRecordInput<'a, E> =
    dyn LentRecordCursor<Head = PPTokenHead, Id = Identifier, Tail = PPTokenTail, Failure = E> + 'a;

/// One lent preprocessing token record (the layout of `PPToken`).
pub type PPInputRecord<'r> = PackedTokenRecord<'r, PPTokenHead, Identifier, PPTokenTail>;

impl<'env, 'tu> LentRecordCursor for preprocessor_h::PreprocessorCursor<'env, 'tu> {
    type Head = PPTokenHead;
    type Id = Identifier;
    type Tail = PPTokenTail;
    type Failure = ExpansionFailure;

    #[inline(always)]
    fn next_lent(&mut self) -> Result<&PPInputRecord<'_>, ExpansionFailure> {
        Ok(&crate::compat::cpp_try!(self.next_stable()).record)
    }
}

/// The lexer lends every token it finishes with its spelling and never sets
/// an identifier, so the token's packed view is the lent record.
impl LentRecordCursor for pp_lexer_h::PPLexer<'_, '_> {
    type Head = PPTokenHead;
    type Id = Identifier;
    type Tail = PPTokenTail;
    type Failure = SourceFailure;

    #[inline]
    fn next_lent(&mut self) -> Result<&PPInputRecord<'_>, SourceFailure> {
        Ok(crate::compat::cpp_try!(self.next_lexed()).as_packed_ref())
    }
}

#[inline(always)]
fn skip_post_whitespace(pp: &PPInputRecord<'_>) -> bool {
    pp.span.head.kind == PPTokenKind::WhitespaceSequence
        || pp.span.head.kind == PPTokenKind::NewLine
}

/// The current input and the one source lookahead, owned as a pair. The
/// producer itself is stationary outside the tokenizer's owned output buffers.
pub struct PostTokenSource<'a, E> {
    cursor: LentLookahead<'a, PPRecordInput<'a, E>>,
    identifiers: Option<&'a dyn IdentifierInterner>,
}

pub(crate) struct PostInputDemand<'s, 'a, E>(LentDemand<'s, 'a, PPRecordInput<'a, E>>);

pub(crate) struct PostStringDemand<'s, 'a, E> {
    seq: LentSequence<'s, 'a, PPRecordInput<'a, E>>,
    first_addr: usize,
    first_begin: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct PostInputRecord<'s>(&'s PPInputRecord<'s>);

impl<'s> PostInputRecord<'s> {
    #[inline(always)]
    pub(crate) fn record(self) -> &'s PPToken {
        self.0.as_raw_ref()
    }

    #[inline(always)]
    pub(crate) fn bytes(self) -> &'s [u8] {
        self.0.span.bytes()
    }

    #[inline(always)]
    pub(crate) fn identifier(self) -> Option<&'s Identifier> {
        if self.0.span.head.kind == PPTokenKind::Identifier {
            self.0.identifier
        } else {
            None
        }
    }
}

/// The parser keeps input bytes and identifiers across demands. Every
/// record lent by this cursor borrows them for the entire parser scope.
/// The writer also accepts scratch-backed records via `LentRecordCursor`.
pub trait ParserCursor<'a, E> {
    fn next_record(&mut self) -> Result<&PPInputRecord<'a>, E>;
    fn source_tokens(&self) -> crate::telemetry_h::Counter;
}

impl<'a, 'tu: 'a> ParserCursor<'a, ExpansionFailure>
    for preprocessor_h::PreprocessorCursor<'_, 'tu>
{
    #[inline(always)]
    fn next_record(&mut self) -> Result<&PPInputRecord<'a>, ExpansionFailure> {
        Ok(&crate::compat::cpp_try!(self.next_stable()).record)
    }

    fn source_tokens(&self) -> crate::telemetry_h::Counter {
        self.source_tokens_read()
    }
}

pub struct ParserInput<'a, E> {
    cursor: &'a mut dyn ParserCursor<'a, E>,
    identifiers: &'a dyn IdentifierInterner,
    lookahead: Option<StableRecord<'a>>,
}

/// The producer may return a new token in the same slot. Keep its address
/// for the late read of the first token's begin in a string sequence.
#[derive(Clone, Copy)]
struct StableRecord<'a> {
    record: PPInputRecord<'a>,
    address: usize,
}

impl<'a, E: PostTokenThrown> ParserInput<'a, E> {
    #[inline(always)]
    fn pull(&mut self) -> Result<StableRecord<'a>, PostTokenFailure<E>> {
        loop {
            let record =
                crate::compat::cpp_try!(self.cursor.next_record().map_err(PostTokenFailure::Input));
            if !skip_post_whitespace(record) {
                return Ok(StableRecord {
                    record: *record,
                    address: std::ptr::from_ref(record).addr(),
                });
            }
        }
    }

    pub(crate) fn source_tokens(&self) -> crate::telemetry_h::Counter {
        self.cursor.source_tokens()
    }
}

pub(crate) trait TokenDemand<'d, E>: Sized {
    fn read(&self) -> PostInputRecord<'_>;
    fn string(self) -> impl StringDemand<'d, E>;
}

pub(crate) trait StringDemand<'d, E>: Sized {
    fn read(&self) -> PostInputRecord<'_>;
    fn advance(self) -> Result<Self, PostTokenFailure<E>>
    where
        E: PostTokenThrown;
    fn retain_lookahead(self) -> LatePostTokenStart<'d>;
}

pub(crate) struct ParserDemand<'d, 'a, E> {
    input: &'d mut ParserInput<'a, E>,
    current: StableRecord<'a>,
}

struct ParserStringDemand<'d, 'a, E> {
    demand: ParserDemand<'d, 'a, E>,
    first_addr: usize,
    first_begin: u32,
}

impl<'d, 'a, E> TokenDemand<'d, E> for ParserDemand<'d, 'a, E> {
    #[inline(always)]
    fn read(&self) -> PostInputRecord<'_> {
        PostInputRecord(&self.current.record)
    }

    #[inline(always)]
    fn string(self) -> impl StringDemand<'d, E> {
        ParserStringDemand {
            first_addr: self.current.address,
            first_begin: self.current.record.span.head.begin,
            demand: self,
        }
    }
}

impl<'d, 'a, E> StringDemand<'d, E> for ParserStringDemand<'d, 'a, E> {
    #[inline(always)]
    fn read(&self) -> PostInputRecord<'_> {
        self.demand.read()
    }

    #[inline(always)]
    fn advance(mut self) -> Result<Self, PostTokenFailure<E>>
    where
        E: PostTokenThrown,
    {
        self.demand.current = self.demand.input.pull()?;
        if self.demand.current.address == self.first_addr {
            self.first_begin = self.demand.current.record.span.head.begin;
        }
        Ok(self)
    }

    #[inline(always)]
    fn retain_lookahead(self) -> LatePostTokenStart<'d> {
        self.demand.input.lookahead = Some(self.demand.current);
        LatePostTokenStart(self.first_begin, std::marker::PhantomData)
    }
}

/// The consumed input borrows the current demand on the writer path or
/// the entire source scope on the parser path.
pub(crate) trait InputKeep<'d, 'a: 'd, E: PostTokenThrown + 'd> {
    type Source: 'd;
    type Demand: TokenDemand<'d, E>;
    type Kept;
    fn demand(source: &'d mut Self::Source) -> Result<Self::Demand, PostTokenFailure<E>>;
    fn intern<'s>(
        source: &mut Self::Source,
        text: impl FnOnce() -> &'s [u8],
    ) -> Result<Option<&'a Identifier>, InternError>;
    fn none() -> Self::Kept;
    fn keep(demand: Self::Demand) -> Self::Kept;
    fn split(identifier: Option<&'a Identifier>) -> Self::Kept;
}

#[derive(Clone, Copy, Default)]
pub(crate) struct KeptInput<'d> {
    pub(crate) bytes: Option<&'d [u8]>,
    pub(crate) identifier: Option<&'d Identifier>,
}

pub(crate) enum DiscardInput {}
pub(crate) enum KeepInput {}
pub(crate) enum ParserKeep {}

impl<'d, 'a: 'd, E: PostTokenThrown + 'a> InputKeep<'d, 'a, E> for DiscardInput {
    type Source = PostTokenSource<'a, E>;
    type Demand = PostInputDemand<'d, 'a, E>;
    type Kept = ();

    #[inline(always)]
    fn demand(source: &'d mut Self::Source) -> Result<Self::Demand, PostTokenFailure<E>> {
        source.demand()
    }

    #[inline(always)]
    fn intern<'s>(
        source: &mut Self::Source,
        text: impl FnOnce() -> &'s [u8],
    ) -> Result<Option<&'a Identifier>, InternError> {
        source.intern(text)
    }

    #[inline(always)]
    fn none() {}

    #[inline(always)]
    fn keep(_: Self::Demand) {}

    #[inline(always)]
    fn split(_: Option<&'a Identifier>) {}
}

impl<'d, 'a: 'd, E: PostTokenThrown + 'a> InputKeep<'d, 'a, E> for KeepInput {
    type Source = PostTokenSource<'a, E>;
    type Demand = PostInputDemand<'d, 'a, E>;
    type Kept = KeptInput<'d>;

    #[inline(always)]
    fn demand(source: &'d mut Self::Source) -> Result<Self::Demand, PostTokenFailure<E>> {
        source.demand()
    }

    #[inline(always)]
    fn intern<'s>(
        source: &mut Self::Source,
        text: impl FnOnce() -> &'s [u8],
    ) -> Result<Option<&'a Identifier>, InternError> {
        source.intern(text)
    }

    #[inline(always)]
    fn none() -> Self::Kept {
        KeptInput::default()
    }

    #[inline(always)]
    fn keep(demand: Self::Demand) -> Self::Kept {
        let record = PostInputRecord(demand.0.into_read());
        KeptInput {
            bytes: Some(record.bytes()),
            identifier: record.identifier(),
        }
    }

    #[inline(always)]
    fn split(identifier: Option<&'a Identifier>) -> Self::Kept {
        KeptInput {
            bytes: None,
            identifier,
        }
    }
}

impl<'d, 'a: 'd, E: PostTokenThrown + 'a> InputKeep<'d, 'a, E> for ParserKeep {
    type Source = ParserInput<'a, E>;
    type Demand = ParserDemand<'d, 'a, E>;
    type Kept = KeptInput<'a>;

    #[inline(always)]
    fn demand(source: &'d mut Self::Source) -> Result<Self::Demand, PostTokenFailure<E>> {
        let current = match source.lookahead.take() {
            Some(kept) => kept,
            None => source.pull()?,
        };
        Ok(ParserDemand {
            input: source,
            current,
        })
    }

    #[inline(always)]
    fn intern<'s>(
        source: &mut Self::Source,
        text: impl FnOnce() -> &'s [u8],
    ) -> Result<Option<&'a Identifier>, InternError> {
        source.identifiers.intern_bytes(text()).map(Some)
    }

    #[inline(always)]
    fn none() -> Self::Kept {
        KeptInput::default()
    }

    #[inline(always)]
    fn keep(demand: Self::Demand) -> Self::Kept {
        let record = demand.current.record;
        KeptInput {
            bytes: Some(record.span.bytes()),
            identifier: record.identifier,
        }
    }

    #[inline(always)]
    fn split(identifier: Option<&'a Identifier>) -> Self::Kept {
        // The string sequence's scratch suffix is the spelling just
        // interned. Keep the table copy across later tokenizer demands.
        KeptInput {
            bytes: identifier.map(Identifier::spelling_bytes),
            identifier,
        }
    }
}

impl<'a, E: PostTokenThrown> PostTokenSource<'a, E> {
    #[inline(always)]
    pub(crate) fn demand(&mut self) -> Result<PostInputDemand<'_, 'a, E>, PostTokenFailure<E>> {
        self.cursor
            .demand_skipping(skip_post_whitespace, PostTokenFailure::Input)
            .map(PostInputDemand)
    }
}

impl<'s, 'a, E> TokenDemand<'s, E> for PostInputDemand<'s, 'a, E> {
    #[inline(always)]
    fn read(&self) -> PostInputRecord<'_> {
        PostInputRecord(self.0.read())
    }

    #[inline(always)]
    fn string(self) -> impl StringDemand<'s, E> {
        let first = self.0.read();
        let first_addr = std::ptr::from_ref(first).addr();
        let first_begin = first.span.head.begin;
        PostStringDemand {
            seq: self.0.into_sequence(),
            first_addr,
            first_begin,
        }
    }
}

pub(crate) struct LatePostTokenStart<'s>(u32, std::marker::PhantomData<&'s ()>);

impl LatePostTokenStart<'_> {
    #[inline(always)]
    pub(crate) fn begin(&self) -> u32 {
        self.0
    }
}

impl<'s, E> StringDemand<'s, E> for PostStringDemand<'s, '_, E> {
    #[inline(always)]
    fn read(&self) -> PostInputRecord<'_> {
        PostInputRecord(self.seq.read())
    }

    /// Consumes the demand: after a failed pull the current record is no
    /// longer readable, so only success hands the sequence back.
    #[inline(always)]
    fn advance(mut self) -> Result<Self, PostTokenFailure<E>>
    where
        E: PostTokenThrown,
    {
        self.seq = self
            .seq
            .advance_skipping(skip_post_whitespace, PostTokenFailure::Input)?;
        let rec = self.seq.read();
        if std::ptr::from_ref(rec).addr() == self.first_addr {
            self.first_begin = rec.span.head.begin;
        }
        Ok(self)
    }

    #[inline(always)]
    fn retain_lookahead(self) -> LatePostTokenStart<'s> {
        self.seq.retain_lookahead();
        LatePostTokenStart(self.first_begin, std::marker::PhantomData)
    }
}

impl<'a, E> PostTokenSource<'a, E> {
    #[inline]
    pub(crate) fn intern<'s>(
        &mut self,
        text: impl FnOnce() -> &'s [u8],
    ) -> Result<Option<&'a Identifier>, InternError> {
        match self.identifiers {
            Some(table) => table.intern_bytes(text()).map(Some),
            None => Ok(None),
        }
    }
}

impl<'a, E: PostTokenThrown> post_tokenizer_h::ParserPostTokenizer<'a, E> {
    pub fn for_parser(
        cursor: &'a mut dyn ParserCursor<'a, E>,
        identifiers: &'a dyn IdentifierInterner,
        literals: NumberDialect,
        target: Target,
        conditional_escapes: bool,
        cxx_edition: u8,
    ) -> Self {
        let source = ParserInput {
            cursor,
            identifiers,
            lookahead: None,
        };
        Self::from_producer(source, literals, target, conditional_escapes, cxx_edition)
    }
}

impl<'a, E: PostTokenThrown> PostTokenizer<'a, E> {
    pub fn new(
        input: &'a mut PPRecordInput<'a, E>,
        identifiers: Option<&'a dyn IdentifierInterner>,
        literals: NumberDialect,
    ) -> Self {
        Self::new_with_options(input, identifiers, literals, Target::Linux, false, false)
    }

    pub fn new_with_options(
        input: &'a mut PPRecordInput<'a, E>,
        identifiers: Option<&'a dyn IdentifierInterner>,
        literals: NumberDialect,
        target: Target,
        conditional_escapes: bool,
        cxx20: bool,
    ) -> Self {
        Self::for_edition(
            input,
            identifiers,
            literals,
            target,
            conditional_escapes,
            if cxx20 { 20 } else { 11 },
        )
    }

    /// The producer is lent to the tokenizer for its life; the table, when
    /// present, is shared with it.
    pub fn for_edition(
        input: &'a mut PPRecordInput<'a, E>,
        identifiers: Option<&'a dyn IdentifierInterner>,
        literals: NumberDialect,
        target: Target,
        conditional_escapes: bool,
        cxx_edition: u8,
    ) -> Self {
        let source = PostTokenSource {
            cursor: LentLookahead::new(input),
            identifiers,
        };
        Self::from_producer(source, literals, target, conditional_escapes, cxx_edition)
    }

    /// Produce the next token certified for [`PostTokenWriter::write_produced`].
    #[inline]
    pub fn next_writer(&mut self) -> Result<WriterToken<'_>, PostTokenFailure<E>> {
        assert!(!self.deferred_imaginary_values());
        self.next_certified()
    }

    /// Produce the next token with its byte ranges certified. Every range
    /// the tokenizer publishes addresses the consumed input record or its
    /// own buffers; any other would be an invalid C++ pointer.
    #[inline]
    pub fn next_certified(&mut self) -> Result<WriterToken<'_>, PostTokenFailure<E>> {
        let (token, regions, identifier) = crate::compat::cpp_try!(self.next_with_regions());
        Ok(WriterToken::certify(token, &regions, identifier).must())
    }
}

impl<'a> PostTokenizer<'a, SourceFailure> {
    pub(crate) fn from_lexer<'src: 'a, 'sink: 'a>(
        lexer: &'a mut pp_lexer_h::PPLexer<'src, 'sink>,
        literals: NumberDialect,
        target: Target,
        conditional_escapes: bool,
        cxx_edition: u8,
    ) -> Self {
        Self::for_edition(
            lexer,
            None,
            literals,
            target,
            conditional_escapes,
            cxx_edition,
        )
    }
}

impl<'a> PostTokenizer<'a, ExpansionFailure> {
    /// Configure the driver stream without exposing the preprocessor's internal cursor split.
    pub fn for_output<'env: 'a, 'tu: 'a>(
        preprocessor: &'a mut Preprocessor<'env, 'tu>,
        options: &PreprocessorOptions,
    ) -> Self {
        use crate::{
            number_literal_h::NumberStreamDialect,
            source_language_h::{CEdition, SourceLanguage},
        };
        let (cursor, core) = preprocessor.split();
        let mut tokens = PostTokenizer::from_preprocessor(
            cursor,
            NumberStreamDialect(options.literals),
            options.target,
            options.gnu_c(),
            options.cxx_edition,
        );
        tokens.set_short_wchar(options.short_wchar);
        tokens.set_c23(options.language == SourceLanguage::C && options.c_edition >= CEdition::C23);
        tokens.set_source_positions(core.positions(), options.iso_c_before_c99(), false);
        tokens
    }

    pub fn from_preprocessor<'env: 'a, 'tu: 'a>(
        cursor: &'a mut preprocessor_h::PreprocessorCursor<'env, 'tu>,
        literals: NumberDialect,
        target: Target,
        conditional_escapes: bool,
        cxx_edition: u8,
    ) -> Self {
        Self::for_edition(
            cursor,
            None,
            literals,
            target,
            conditional_escapes,
            cxx_edition,
        )
    }
}

/// The standalone source-lexer loan also certifies the writer-facing ranges.
pub struct StandalonePostTokenizer<'a>(PostTokenizer<'a, SourceFailure>);

impl<'a> StandalonePostTokenizer<'a> {
    pub fn new<'src: 'a, 'sink: 'a>(
        lexer: &'a mut pp_lexer_h::PPLexer<'src, 'sink>,
        literals: NumberDialect,
        edition: u8,
    ) -> Self {
        Self(PostTokenizer::from_lexer(
            lexer,
            literals,
            Target::Linux,
            false,
            edition,
        ))
    }

    pub fn next_token(
        &mut self,
    ) -> Result<StandalonePostToken<'_>, PostTokenFailure<SourceFailure>> {
        self.0.next_writer().map(StandalonePostToken)
    }
}

pub struct StandalonePostToken<'a>(WriterToken<'a>);

impl StandalonePostToken<'_> {
    pub fn kind(&self) -> post_token_h::PostTokenKind {
        self.0.record().kind
    }

    pub fn write_to(
        &self,
        writer: &mut post_token_writer_h::PostTokenWriter<'_>,
    ) -> Result<(), StringError> {
        writer.write_produced(self.0)
    }
}

/// The standalone driver owns one stationary preprocessor. A phase-7 stream
/// exclusively borrows this facade, preventing overlapping cursor demands.
pub struct StandalonePreprocessor<'p, 'env, 'tu> {
    owner: &'p mut Preprocessor<'env, 'tu>,
    options: &'p PreprocessorOptions,
}

pub struct StandalonePreprocessTokens<'t> {
    tokens: PostTokenizer<'t, ExpansionFailure>,
}

impl<'p, 'env, 'tu> StandalonePreprocessor<'p, 'env, 'tu> {
    pub fn tokens<'t>(&'t mut self) -> StandalonePreprocessTokens<'t> {
        let options = self.options;
        let (cursor, _core) = self.owner.split();
        let tokens = PostTokenizer::from_preprocessor(
            cursor,
            options.literals,
            options.target,
            options.gnu_c(),
            options.cxx_edition,
        );
        StandalonePreprocessTokens { tokens }
    }

    pub fn describe_preprocess(
        &self,
        error: &PreprocessError,
    ) -> Result<ByteString, ExpansionFailure> {
        self.owner.describe_preprocess(error)
    }

    pub fn describe_source(&self, error: &SourceError) -> Result<ByteString, ExpansionFailure> {
        self.owner.describe_source(error)
    }

    pub fn counters(&self) -> PreprocessorCounters {
        self.owner.counters()
    }
}

impl StandalonePreprocessTokens<'_> {
    pub fn next_token(&mut self) -> Result<WriterToken<'_>, PostTokenFailure<ExpansionFailure>> {
        self.tokens.next_writer()
    }
}

pub fn with_standalone_preprocessor<T, E: From<ExpansionFailure>>(
    options: &PreprocessorOptions,
    path: &ByteString,
    run: impl FnOnce(&mut StandalonePreprocessor<'_, '_, '_>) -> Result<T, E>,
) -> Result<T, E> {
    Preprocessor::with_preprocessor(options, path, None, E::from, |owner| {
        run(&mut StandalonePreprocessor { owner, options })
    })
}
