//! Translation of dev/src/lex/post_tokenizer.cpp.
#![forbid(unsafe_code)]
use super::fundamental_type_h::{FundamentalType, FundamentalTypeSizeForTarget};
use super::identifier_table_h::Identifier;
use super::number_literal_h::{
    BitIntSuffixLength, ClassifyBitInt, ClassifyNumberForTarget, HasNumberSyntax, NumberDialect,
    NumberLiteral, NumberLiteralKind, ScanFloatingValueForTarget, number_syntax,
};
use super::post_token_h::{LiteralForm, PostToken, PostTokenKind, PostTokenValue};
use super::post_tokenizer_h::{PostTokenFailure, PostTokenState, PostTokenThrown, PostTokenizer};
use super::pp_token_h::{
    PPToken, PPTokenKind, kC23LiteralUcn, kHashHashPunctuator, kHashPunctuator, kNoPunctuator,
    kQuietSystemMacro,
};
use super::string_concatenation_h::StringLiteralSequence;
use super::text_literal_h::{CharacterDialect, EncodingPrefix, EvaluateCharacterLiteralForEdition};
use super::token_kind_h::{FindSimpleToken, IsCxx20Keyword, TokenKind};
use super::token_spelling_h::TokenSpelling;
use crate::compat::byte_string::ByteString;
use crate::token_input::{
    DiscardInput, InputKeep, KeepInput, KeptInput, LatePostTokenStart, ParserKeep, PostInputRecord,
    StringDemand, TokenDemand,
};
use std::ptr;

/// The spelling of an empty string literal whose user-defined suffix is
/// emitted as a separate token; one address, so its range can be certified.
pub(super) static EMPTY_STRING_SPELLING: [u8; 2] = *b"\"\"";

enum IdentifierSpelling<'token> {
    Input(PostInputRecord<'token>),
    Split,
}

impl<'a, E: PostTokenThrown, I> PostTokenizer<'a, E, I> {
    pub(crate) fn from_producer(
        input: I,
        literals: NumberDialect,
        target: super::target_model_h::Target,
        conditional_escapes: bool,
        cxx_edition: u8,
    ) -> Self {
        let token = PostToken {
            kind: PostTokenKind::Simple,
            simple: TokenKind(0),
            form: LiteralForm::Integer,
            r#type: FundamentalType(0),
            begin: 0,
            end: 0,
            source: TokenSpelling {
                text: ptr::null(),
                length: 0,
            },
            value: PostTokenValue::from_identifier(ptr::null()),
            multicharacter: false,
            quiet_system_macro: false,
            numeric_string_escapes: false,
            ud_suffix: TokenSpelling {
                text: ptr::null(),
                length: 0,
            },
            data: ptr::null(),
            size: 0,
            elements: 0,
        };
        let floating_text = ByteString::new();
        let strings = StringLiteralSequence::new();
        let mut state = PostTokenState {
            positions_: None,
            literals_: literals,
            target_: target,
            conditional_escapes_: conditional_escapes,
            c23_: false,
            short_wchar_: false,
            cxx_edition_: cxx_edition,
            token_: token,
            split_suffix_: TokenSpelling {
                text: ptr::null(),
                length: 0,
            },
            split_suffix_begin_: 0,
            split_suffix_end_: 0,
            after_operator_: false,
            defer_imaginary_values_: false,
            iso_c_before_c99_: false,
            diagnose_binary_literals_: false,
            scalar_: [0; 16],
            floating_text_: floating_text,
            strings_: strings,
            failure_: std::marker::PhantomData,
        };
        state
            .strings_
            .set_reserved_suffixes(HasNumberSyntax(literals, number_syntax::ReservedSuffix));
        state.strings_.set_conditional_escapes(conditional_escapes);
        Self {
            state_: state,
            input_: input,
        }
    }
}

impl<'a, E: PostTokenThrown> super::post_tokenizer_h::ParserPostTokenizer<'a, E> {
    #[inline(always)]
    pub(super) fn next_parser(
        &mut self,
    ) -> Result<(&PostTokenState<'a, E>, KeptInput<'a>), PostTokenFailure<E>> {
        let (_, kept) = crate::compat::cpp_try!(self.state_.next::<ParserKeep>(&mut self.input_));
        Ok((&self.state_, kept))
    }
}

impl<'a, E: PostTokenThrown> PostTokenizer<'a, E> {
    /// The returned descriptor stays current until the next tokenizer demand.
    #[inline(always)]
    pub fn next_token(&mut self) -> Result<&PostToken, PostTokenFailure<E>> {
        match self.state_.next::<DiscardInput>(&mut self.input_) {
            Ok((token, ())) => Ok(token),
            Err(error) => Err(error),
        }
    }

    /// The next token with every byte region its ranges can address (the
    /// consumed input record's spelling, empty when no record was consumed
    /// alone, the string sequence's spellings and units, the scalar value
    /// and the empty string literal's spelling) and the identifier it was
    /// given, typed.
    #[inline]
    pub(crate) fn next_with_regions(&mut self) -> Result<TokenRegions<'_>, PostTokenFailure<E>> {
        let (_, input) = crate::compat::cpp_try!(self.state_.next::<KeepInput>(&mut self.input_));
        let state = &self.state_;
        let regions = [
            input.bytes.unwrap_or_default(),
            state.strings_.spellings_.as_bytes(),
            state.strings_.bytes(),
            &state.scalar_,
            &EMPTY_STRING_SPELLING,
        ];
        Ok((&state.token_, regions, input.identifier))
    }
}

impl<'a, E: PostTokenThrown> PostTokenState<'a, E> {
    #[inline(always)]
    fn next<'t, 'i, K: InputKeep<'i, 'a, E>>(
        &'t mut self,
        input: &'i mut K::Source,
    ) -> Result<(&'t PostToken, K::Kept), PostTokenFailure<E>>
    where
        'a: 'i,
        E: 'i,
    {
        let kept = if self.split_suffix_.length != 0 {
            crate::compat::cpp_try!(self.emit_split_suffix::<K>(input))
        } else {
            let pp = crate::compat::cpp_try!(K::demand(input));
            crate::compat::cpp_try!(self.convert::<K>(pp))
        };
        self.after_operator_ = self.token_.kind == PostTokenKind::Simple
            && self.token_.simple == TokenKind::KW_OPERATOR;
        // Refresh the same address in the inline scalar owner.
        if self.token_.data.addr() == self.scalar_.as_ptr().addr() {
            self.token_.data = self.scalar_.as_ptr();
        }
        Ok((&self.token_, kept))
    }

    // A retained user-defined suffix is emitted after the string token.
    // Keep its table lookup and checked byte view in a separate demand.
    #[cold]
    #[inline(never)]
    fn emit_split_suffix<'i, K: InputKeep<'i, 'a, E>>(
        &mut self,
        input: &'i mut K::Source,
    ) -> Result<K::Kept, PostTokenFailure<E>>
    where
        'a: 'i,
        E: 'i,
    {
        self.start_token(
            PostTokenKind::Invalid,
            self.split_suffix_,
            self.split_suffix_begin_,
            self.split_suffix_end_,
        );
        self.token_.quiet_system_macro = false;
        self.split_suffix_.length = 0;
        // Reborrow the inline string storage after the mutable helper.
        self.token_.source.text = self.strings_.ud_suffix().text;
        let length = self.token_.source.length;
        let identifier = crate::compat::cpp_try!(
            K::intern(input, || self.strings_.ud_suffix_bytes(length))
                .map_err(PostTokenFailure::Intern)
        );
        self.convert_identifier(identifier, IdentifierSpelling::Split);
        Ok(K::split(identifier))
    }

    #[inline]
    fn convert<'d, K: InputKeep<'d, 'a, E>>(
        &mut self,
        demand: K::Demand,
    ) -> Result<K::Kept, PostTokenFailure<E>>
    where
        'a: 'd,
        E: 'd,
    {
        let token = demand.read();
        let pp = token.record();
        self.start_token(
            PostTokenKind::Invalid,
            TokenSpelling {
                text: pp.spelling,
                length: pp.length,
            },
            pp.begin,
            pp.end,
        );
        self.token_.quiet_system_macro = (pp.flags & kQuietSystemMacro) != 0;
        match pp.kind {
            PPTokenKind::Identifier => {
                self.convert_identifier(token.identifier(), IdentifierSpelling::Input(token))
            }
            PPTokenKind::PreprocessingOpOrPunc => self.convert_operator(token),
            PPTokenKind::PPNumber => {
                crate::compat::cpp_try!(self.convert_number(pp, token.bytes()))
            }
            PPTokenKind::CharacterLiteral | PPTokenKind::UserDefinedCharacterLiteral => {
                crate::compat::cpp_try!(self.convert_character(pp, token.bytes()))
            }
            PPTokenKind::StringLiteral | PPTokenKind::UserDefinedStringLiteral => {
                crate::compat::cpp_try!(self.convert_string_sequence(demand.string()));
                return Ok(K::none());
            }
            PPTokenKind::EndOfFile => {
                self.token_.kind = PostTokenKind::EndOfFile;
                self.token_.source.length = 0;
            }
            _ => {}
        }
        Ok(K::keep(demand))
    }

    fn start_token(&mut self, kind: PostTokenKind, spelling: TokenSpelling, begin: u32, end: u32) {
        self.token_.kind = kind;
        self.token_.begin = begin;
        self.token_.end = end;
        self.token_.source = spelling;
        self.token_.value = PostTokenValue::from_identifier(ptr::null());
        self.token_.multicharacter = false;
        self.token_.ud_suffix = TokenSpelling {
            text: ptr::null(),
            length: 0,
        };
        self.token_.data = ptr::null();
        self.token_.size = 0;
        self.token_.elements = 0;
    }

    fn convert_identifier(
        &mut self,
        identifier: Option<&Identifier>,
        spelling: IdentifierSpelling<'_>,
    ) {
        if matches!(spelling, IdentifierSpelling::Split) {
            self.token_.source.text = self.strings_.ud_suffix().text;
        }
        let mut kind = TokenKind(0);
        let mut keyword = if let Some(identifier) = identifier {
            identifier.simple_token(&mut kind)
        } else {
            let length = self.token_.source.length;
            let text = match spelling {
                IdentifierSpelling::Input(input) => input.bytes(),
                IdentifierSpelling::Split => self.strings_.ud_suffix_bytes(length),
            };
            FindSimpleToken(text, length, &mut kind)
        };
        if identifier.is_none() && keyword && IsCxx20Keyword(kind) && self.cxx_edition_ < 20 {
            keyword = false;
        }
        if keyword {
            self.token_.kind = PostTokenKind::Simple;
            self.token_.simple = kind;
        } else {
            self.token_.kind = PostTokenKind::Identifier;
            self.token_.value =
                PostTokenValue::from_identifier(identifier.map_or(ptr::null(), ptr::from_ref));
        }
    }

    fn convert_operator(&mut self, input: PostInputRecord<'_>) {
        let punctuator = input.record().punctuator;
        let mut kind = TokenKind(0);
        if punctuator == kHashPunctuator || punctuator == kHashHashPunctuator {
            return;
        }
        if punctuator != kNoPunctuator {
            kind = TokenKind(punctuator.wrapping_sub(1));
        } else if !FindSimpleToken(input.bytes(), self.token_.source.length, &mut kind) {
            return;
        }
        self.token_.kind = PostTokenKind::Simple;
        self.token_.simple = kind;
    }

    // text is pp's spelling; neither classification nor floating scan demands
    // another input token.
    fn convert_number(&mut self, pp: &PPToken, text: &[u8]) -> Result<(), PostTokenFailure<E>> {
        let suffix = BitIntSuffixLength(text, pp.length, self.literals_);
        if suffix != 0 {
            let bits = ClassifyBitInt(text, pp.length - suffix, suffix, self.literals_);
            if bits.width == 0 {
                return Ok(());
            }
            self.token_.kind = PostTokenKind::Literal;
            self.token_.form = LiteralForm::BitInt;
            self.token_.r#type = if bits.is_unsigned {
                FundamentalType::UnsignedInt
            } else {
                FundamentalType::Int
            };
            self.token_.data = self.scalar_.as_ptr();
            self.token_.elements = u32::from(bits.width);
            self.token_.size = if bits.width > 64 { 16 } else { 8 };
            self.scalar_[..8].copy_from_slice(&bits.low.to_ne_bytes());
            if bits.width > 64 {
                self.scalar_[8..16].copy_from_slice(&bits.high.to_ne_bytes());
            }
            return Ok(());
        }
        let number = crate::compat::cpp_try!(
            ClassifyNumberForTarget(text, pp.length, self.literals_, self.target_)
                .map_err(PostTokenFailure::String)
        );
        match number.kind {
            NumberLiteralKind::Integer => {
                if number.binary && self.diagnose_binary_literals_ {
                    crate::compat::cpp_try!(
                        self.positions_
                            .unwrap()
                            .diagnose_c23_binary_literal(pp)
                            .map_err(PostTokenFailure::Diagnostic)
                    );
                }
                self.set_scalar(LiteralForm::Integer, number.r#type, number.integer)
            }
            NumberLiteralKind::Floating => {
                crate::compat::cpp_try!(self.check_hex_float(pp, text));
                if !crate::compat::cpp_try!(
                    ScanFloatingValueForTarget(
                        text,
                        number.suffix_begin,
                        number.r#type,
                        &mut self.floating_text_,
                        &mut self.scalar_,
                        self.target_,
                    )
                    .map_err(PostTokenFailure::String)
                ) && self.cxx_edition_ != 0
                {
                    return Ok(());
                }
                self.token_.kind = PostTokenKind::Literal;
                self.token_.form = LiteralForm::Floating;
                self.token_.r#type = number.r#type;
                self.token_.data = self.scalar_.as_ptr();
                self.token_.size = FundamentalTypeSizeForTarget(number.r#type, self.target_);
            }
            NumberLiteralKind::UserDefinedInteger => {
                self.token_.kind = PostTokenKind::UserDefinedLiteral;
                self.token_.form = LiteralForm::Integer;
                self.set_ud_suffix(number.suffix_begin);
            }
            NumberLiteralKind::UserDefinedFloating => {
                self.token_.kind = PostTokenKind::UserDefinedLiteral;
                self.token_.form = LiteralForm::Floating;
                self.set_ud_suffix(number.suffix_begin);
            }
            NumberLiteralKind::ImaginaryInteger => {
                if number.binary && self.diagnose_binary_literals_ {
                    crate::compat::cpp_try!(
                        self.positions_
                            .unwrap()
                            .diagnose_c23_binary_literal(pp)
                            .map_err(PostTokenFailure::Diagnostic)
                    );
                }
                crate::compat::cpp_try!(self.convert_imaginary(pp, text, &number));
            }
            NumberLiteralKind::ImaginaryFloating => {
                crate::compat::cpp_try!(self.convert_imaginary(pp, text, &number));
            }
            _ => {}
        }
        Ok(())
    }

    fn check_hex_float(&self, pp: &PPToken, text: &[u8]) -> Result<(), PostTokenFailure<E>> {
        if !self.iso_c_before_c99_
            || text[0] != b'0'
            || (text[1] != b'x' && text[1] != b'X')
            || pp.flags & kQuietSystemMacro != 0
        {
            return Ok(());
        }
        self.positions_
            .unwrap()
            .diagnose_c90_hex_float(pp.begin)
            .map_err(PostTokenFailure::Diagnostic)
    }

    fn convert_imaginary(
        &mut self,
        pp: &PPToken,
        text: &[u8],
        number: &NumberLiteral,
    ) -> Result<(), PostTokenFailure<E>> {
        let floating = number.kind == NumberLiteralKind::ImaginaryFloating;
        if floating {
            crate::compat::cpp_try!(self.check_hex_float(pp, text));
        }
        if !self.defer_imaginary_values_ {
            if floating {
                crate::compat::cpp_try!(
                    ScanFloatingValueForTarget(
                        text,
                        number.suffix_begin,
                        number.r#type,
                        &mut self.floating_text_,
                        &mut self.scalar_,
                        self.target_,
                    )
                    .map_err(PostTokenFailure::String)
                );
            } else {
                self.set_scalar(LiteralForm::Imaginary, number.r#type, number.integer);
            }
            self.token_.size = FundamentalTypeSizeForTarget(number.r#type, self.target_);
            self.token_.data = self.scalar_.as_ptr();
        }
        self.token_.kind = PostTokenKind::Literal;
        self.token_.form = LiteralForm::Imaginary;
        self.token_.r#type = number.r#type;
        self.token_.value.imaginary_value = if floating {
            u64::from(number.suffix_begin)
        } else {
            number.integer
        };
        Ok(())
    }

    // text is pp's spelling; evaluation does not demand input.
    fn convert_character(&mut self, pp: &PPToken, text: &[u8]) -> Result<(), PostTokenFailure<E>> {
        if pp.spelling_flags & kC23LiteralUcn != 0
            && let Some(positions) = self.positions_
        {
            crate::compat::cpp_try!(
                positions
                    .diagnose_c23_literal_ucn(pp.begin)
                    .map_err(PostTokenFailure::Diagnostic)
            );
        }
        let value = EvaluateCharacterLiteralForEdition(
            text,
            pp.length,
            if HasNumberSyntax(self.literals_, number_syntax::GnuCharacter) {
                CharacterDialect::Gnu
            } else {
                CharacterDialect::Course
            },
            self.conditional_escapes_,
            if self.c23_ { 20 } else { self.cxx_edition_ },
            self.short_wchar_,
        );
        if !value.valid {
            return Ok(());
        }
        let ty = if self.c23_ && value.r#type == FundamentalType::Char8T {
            FundamentalType::UnsignedChar
        } else {
            value.r#type
        };
        self.set_scalar(LiteralForm::Character, ty, u64::from(value.code_point));
        self.token_.multicharacter = value.multicharacter;
        if value.suffix_begin != pp.length {
            self.token_.kind = PostTokenKind::UserDefinedLiteral;
            self.set_ud_suffix(value.suffix_begin);
        }
        Ok(())
    }

    fn convert_string_sequence<'d>(
        &mut self,
        mut input: impl StringDemand<'d, E>,
    ) -> Result<(), PostTokenFailure<E>> {
        let first = input.read();
        if first.record().spelling_flags & kC23LiteralUcn != 0
            && let Some(positions) = self.positions_
        {
            crate::compat::cpp_try!(
                positions
                    .diagnose_c23_literal_ucn(first.record().begin)
                    .map_err(PostTokenFailure::Diagnostic)
            );
        }
        self.strings_.clear();
        crate::compat::cpp_try!(
            self.strings_
                .add(first.bytes(), first.record().length)
                .map_err(PostTokenFailure::String)
        );
        let mut end = first.record().end;
        loop {
            input = crate::compat::cpp_try!(input.advance());
            let current = input.read();
            let pp = current.record();
            if pp.kind != PPTokenKind::StringLiteral
                && pp.kind != PPTokenKind::UserDefinedStringLiteral
            {
                break;
            }
            if pp.spelling_flags & kC23LiteralUcn != 0
                && let Some(positions) = self.positions_
            {
                crate::compat::cpp_try!(
                    positions
                        .diagnose_c23_literal_ucn(pp.begin)
                        .map_err(PostTokenFailure::Diagnostic)
                );
            }
            crate::compat::cpp_try!(
                self.strings_
                    .add(current.bytes(), pp.length)
                    .map_err(PostTokenFailure::String)
            );
            end = pp.end;
        }
        let first = input.retain_lookahead();
        crate::compat::cpp_try!(self.finish_string_sequence(first.begin(), end));
        let split = self.split_literal_operator_suffix(first);
        // The helper's mutable receiver borrow invalidates inline views.
        // Refresh the same addresses without disturbing invalid-token fields.
        if !split {
            self.token_.source = self.strings_.source();
        }
        if self.token_.kind != PostTokenKind::Invalid {
            self.token_.data = self.strings_.data();
            if !split {
                self.token_.ud_suffix = self.strings_.ud_suffix();
            }
        }
        Ok(())
    }

    fn split_literal_operator_suffix(&mut self, first: LatePostTokenStart<'_>) -> bool {
        if !HasNumberSyntax(self.literals_, number_syntax::ReservedSuffix)
            || !self.after_operator_
            || self.token_.kind == PostTokenKind::Invalid
            || self.strings_.encoding_prefix() != EncodingPrefix::None
            || self.token_.elements != 1
        {
            return false;
        }
        self.split_suffix_ = self.token_.ud_suffix;
        self.split_suffix_begin_ = first.begin().wrapping_add(2);
        self.split_suffix_end_ = self
            .split_suffix_begin_
            .wrapping_add(self.split_suffix_.length);
        self.token_.kind = PostTokenKind::Literal;
        self.token_.source = TokenSpelling {
            text: EMPTY_STRING_SPELLING.as_ptr(),
            length: 2,
        };
        self.token_.ud_suffix = TokenSpelling {
            text: ptr::null(),
            length: 0,
        };
        true
    }

    fn finish_string_sequence(&mut self, begin: u32, end: u32) -> Result<(), PostTokenFailure<E>> {
        let well_formed = crate::compat::cpp_try!(
            self.strings_
                .concatenate()
                .map_err(PostTokenFailure::String)
        );
        self.token_.begin = begin;
        self.token_.end = end;
        self.token_.source = self.strings_.source();
        if !well_formed {
            return Ok(());
        }
        let suffix = self.strings_.ud_suffix();
        self.token_.kind = if suffix.length == 0 {
            PostTokenKind::Literal
        } else {
            PostTokenKind::UserDefinedLiteral
        };
        self.token_.form = LiteralForm::String;
        self.token_.r#type = self.strings_.element_type();
        if self.strings_.encoding_prefix() == EncodingPrefix::Utf8 {
            if self.c23_ {
                self.token_.r#type = FundamentalType::UnsignedChar;
            } else if self.cxx_edition_ >= 20 {
                self.token_.r#type = FundamentalType::Char8T;
            }
        }
        self.token_.ud_suffix = suffix;
        self.token_.data = self.strings_.data();
        self.token_.size = self.strings_.size();
        self.token_.elements = self.strings_.element_count();
        self.token_.numeric_string_escapes = self.strings_.numeric_escapes();
        Ok(())
    }

    fn set_scalar(&mut self, form: LiteralForm, r#type: FundamentalType, value: u64) {
        let size = FundamentalTypeSizeForTarget(r#type, self.target_);
        for i in 0..size {
            self.scalar_[i as usize] = (value >> (8 * i)) as u8;
        }
        self.token_.kind = PostTokenKind::Literal;
        self.token_.form = form;
        self.token_.r#type = r#type;
        self.token_.data = self.scalar_.as_ptr();
        self.token_.size = size;
    }

    fn set_ud_suffix(&mut self, suffix_begin: u32) {
        self.token_.ud_suffix = TokenSpelling {
            text: self.token_.source.text.wrapping_add(suffix_begin as usize),
            length: self.token_.source.length.wrapping_sub(suffix_begin),
        };
    }
}

type TokenRegions<'a> = (&'a PostToken, [&'a [u8]; 5], Option<&'a Identifier>);
