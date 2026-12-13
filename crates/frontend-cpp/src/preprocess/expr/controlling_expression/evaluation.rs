//! Translation of dev/src/preprocess/expr/controlling_expression.cpp.
use super::controlling_expression_h::*;
use super::fundamental_type_h::FundamentalType;
use super::number_literal_h::{
    BitIntSuffixLength, ClassifyBitInt, ClassifyNumber, HasNumberSyntax, NumberDialect,
    NumberLiteralKind, number_syntax,
};
use super::pp_arithmetic_h::*;
use super::pp_lexer_h::PPLexer;
use super::pp_token_h::*;
use super::source_buffer_h::SourceFailure;
use super::text_literal_h::{CharacterDialect, EvaluateCharacterLiteralForEdition};
use super::token_kind_h::{FindSimpleToken, TokenKind};
use crate::compat::vector;

fn IsUnsignedLiteralType(r#type: FundamentalType) -> bool {
    matches!(
        r#type,
        FundamentalType::UnsignedChar
            | FundamentalType::UnsignedShortInt
            | FundamentalType::UnsignedInt
            | FundamentalType::UnsignedLongInt
            | FundamentalType::UnsignedLongLongInt
            | FundamentalType::Char8T
            | FundamentalType::Char16T
            | FundamentalType::Char32T
    )
}

fn SpellingIs(pp: &ExpressionTokenRecord<'_>, text: &[u8]) -> bool {
    let length = text.len();
    pp.span.len() as usize == length && (length == 0 || pp.span.bytes() == text)
}

fn IsPunctuator(pp: &ExpressionTokenRecord<'_>, c: u8) -> bool {
    pp.span.head.kind == PPTokenKind::PreprocessingOpOrPunc
        && pp.span.len() == 1
        && pp.span.bytes()[0] == c
}

impl<'a, E: From<SourceFailure>> ControllingExpressionEvaluator<'a, E> {
    // Rust has no default arguments: omitted literals must be Cxx11, not the
    // independent ClassifyNumber default (Gnu).
    pub fn new(
        macros: &'a dyn MacroDefinitionQuery,
        literals: NumberDialect,
        plain_char_unsigned: bool,
    ) -> Self {
        Self {
            macros_: macros,
            binary_literal_diagnostics_: None,
            literals_: literals,
            conditional_escapes_: false,
            cxx_edition_: 11,
            short_wchar_: false,
            allow_defined_: true,
            true_keyword_: true,
            plain_char_unsigned_: plain_char_unsigned,
            state_: std::cell::RefCell::new(EvaluationState {
                token_: Token {
                    kind: TokenClass::Operand,
                    op: PPOperator::Plus,
                    value: PPValue {
                        bits: 0,
                        is_unsigned: false,
                    },
                },
                at_line_end_: false,
                end_of_file_: false,
                failed_: false,
                unevaluated_: 0,
                values_: Vec::new(),
                pending_: Vec::new(),
            }),
        }
    }

    pub fn evaluate_cursor(
        &self,
        cursor: &mut dyn ExpressionTokenCursor<E>,
    ) -> Result<ControllingExpressionResult, E> {
        let mut state = self.state_.borrow_mut();
        let mut evaluation = Evaluation {
            settings: self,
            state: &mut state,
        };
        evaluation.state.at_line_end_ = false;
        evaluation.state.failed_ = false;
        evaluation.state.unevaluated_ = 0;
        evaluation.state.values_.clear();
        evaluation.state.pending_.clear();

        let mut result = ControllingExpressionResult {
            status: ControllingExpressionStatus::Empty,
            value: PPValue {
                bits: 0,
                is_unsigned: false,
            },
            end_of_file: false,
        };
        crate::compat::cpp_try!(evaluation.read_token(cursor));
        if evaluation.state.token_.kind == TokenClass::End {
            result.status = ControllingExpressionStatus::Empty;
        } else {
            crate::compat::cpp_try!(evaluation.parse(cursor));
            while !evaluation.state.at_line_end_ {
                crate::compat::cpp_try!(evaluation.with_pulled(cursor, |_, _| Ok(())));
            }
            result.status = if evaluation.state.failed_ {
                ControllingExpressionStatus::Invalid
            } else {
                ControllingExpressionStatus::Valid
            };
            if !evaluation.state.failed_ {
                result.value = *evaluation.state.values_.last().unwrap();
            }
        }
        result.end_of_file = evaluation.state.end_of_file_;
        Ok(result)
    }

    pub fn evaluate_embed_limit_cursor(
        &self,
        cursor: &mut dyn ExpressionTokenCursor<E>,
    ) -> Result<ControllingExpressionResult, E> {
        let mut limit = ControllingExpressionEvaluator::new(
            self.macros_,
            self.literals_,
            self.plain_char_unsigned_,
        );
        limit.set_conditional_escapes(self.conditional_escapes_);
        limit.set_short_wchar(self.short_wchar_);
        limit.set_cxx_edition(self.cxx_edition_);
        limit.set_true_keyword(self.true_keyword_);
        limit.allow_defined_ = false;
        limit.evaluate_cursor(cursor)
    }
}

struct LexerExpressionCursor<'l, 'src, 'sink>(&'l mut PPLexer<'src, 'sink>);

impl ExpressionTokenCursor<SourceFailure> for LexerExpressionCursor<'_, '_, '_> {
    fn next_expression_token(&mut self) -> Result<&ExpressionTokenRecord<'_>, SourceFailure> {
        let lexed = self.0.next_lexed()?;
        Ok(lexed.as_packed_ref())
    }
}

impl<'a> ControllingExpressionEvaluator<'a, SourceFailure> {
    /// Evaluate directly using the standalone lexer's exclusive loan.
    pub fn evaluate_lexer<'src: 'a>(
        &self,
        lexer: &mut PPLexer<'src, '_>,
    ) -> Result<ControllingExpressionResult, SourceFailure> {
        let mut cursor = LexerExpressionCursor(lexer);
        self.evaluate_cursor(&mut cursor)
    }
}

struct Evaluation<'e, 'a, E> {
    settings: &'e ControllingExpressionEvaluator<'a, E>,
    state: &'e mut EvaluationState,
}

impl<'a, E: From<SourceFailure>> Evaluation<'_, 'a, E> {
    #[inline(always)]
    fn with_pulled<R>(
        &mut self,
        cursor: &mut dyn ExpressionTokenCursor<E>,
        f: impl FnOnce(&mut Self, &ExpressionTokenRecord<'_>) -> Result<R, E>,
    ) -> Result<R, E> {
        loop {
            let pp = crate::compat::cpp_try!(cursor.next_expression_token());
            let kind = pp.span.head.kind;
            if kind != PPTokenKind::WhitespaceSequence {
                if kind == PPTokenKind::NewLine || kind == PPTokenKind::EndOfFile {
                    self.state.at_line_end_ = true;
                    self.state.end_of_file_ = kind == PPTokenKind::EndOfFile;
                }
                return f(self, pp);
            }
        }
    }

    fn read_token(&mut self, cursor: &mut dyn ExpressionTokenCursor<E>) -> Result<(), E> {
        self.with_pulled(cursor, |this, pp| this.read_token_from(pp))
    }

    fn read_token_from(&mut self, pp: &ExpressionTokenRecord<'_>) -> Result<(), E> {
        self.state.token_.kind = TokenClass::Invalid;
        match pp.span.head.kind {
            PPTokenKind::NewLine | PPTokenKind::EndOfFile => {
                self.state.token_.kind = TokenClass::End;
            }
            PPTokenKind::Identifier => {
                if SpellingIs(pp, b"defined") {
                    if self.settings.allow_defined_ {
                        self.state.token_.kind = TokenClass::Defined;
                    }
                    return Ok(());
                }
                self.state.token_.kind = TokenClass::Operand;
                self.state.token_.value = PPValue {
                    bits: u64::from(SpellingIs(pp, b"true") && self.settings.true_keyword_),
                    is_unsigned: false,
                };
            }
            PPTokenKind::PreprocessingOpOrPunc => self.classify_operator(pp),
            PPTokenKind::PPNumber => crate::compat::cpp_try!(self.classify_number(pp)),
            PPTokenKind::CharacterLiteral => self.classify_character(pp),
            _ => {}
        }
        Ok(())
    }

    fn classify_operator(&mut self, token: &ExpressionTokenRecord<'_>) {
        let mut kind = TokenKind(0);
        let punctuator = token.span.head.punctuator;
        if punctuator == kHashPunctuator || punctuator == kHashHashPunctuator {
            return;
        }
        if punctuator != kNoPunctuator {
            kind = TokenKind(punctuator - 1);
        } else {
            let spelling = token.span.bytes();
            if !FindSimpleToken(spelling, token.span.len(), &mut kind) {
                return;
            }
        }
        self.state.token_.kind = TokenClass::Operator;
        match kind {
            TokenKind::OP_PLUS => self.state.token_.op = PPOperator::Add,
            TokenKind::OP_MINUS => self.state.token_.op = PPOperator::Subtract,
            TokenKind::OP_LNOT => self.state.token_.op = PPOperator::LogicalNot,
            TokenKind::OP_COMPL => self.state.token_.op = PPOperator::Complement,
            TokenKind::OP_STAR => self.state.token_.op = PPOperator::Multiply,
            TokenKind::OP_DIV => self.state.token_.op = PPOperator::Divide,
            TokenKind::OP_MOD => self.state.token_.op = PPOperator::Modulo,
            TokenKind::OP_LSHIFT => self.state.token_.op = PPOperator::ShiftLeft,
            TokenKind::OP_RSHIFT => self.state.token_.op = PPOperator::ShiftRight,
            TokenKind::OP_LT => self.state.token_.op = PPOperator::Less,
            TokenKind::OP_GT => self.state.token_.op = PPOperator::Greater,
            TokenKind::OP_LE => self.state.token_.op = PPOperator::LessEqual,
            TokenKind::OP_GE => self.state.token_.op = PPOperator::GreaterEqual,
            TokenKind::OP_EQ => self.state.token_.op = PPOperator::Equal,
            TokenKind::OP_NE => self.state.token_.op = PPOperator::NotEqual,
            TokenKind::OP_AMP => self.state.token_.op = PPOperator::BitAnd,
            TokenKind::OP_XOR => self.state.token_.op = PPOperator::BitXor,
            TokenKind::OP_BOR => self.state.token_.op = PPOperator::BitOr,
            TokenKind::OP_LAND => self.state.token_.op = PPOperator::LogicalAnd,
            TokenKind::OP_LOR => self.state.token_.op = PPOperator::LogicalOr,
            TokenKind::OP_QMARK => self.state.token_.kind = TokenClass::QuestionMark,
            TokenKind::OP_COLON => self.state.token_.kind = TokenClass::Colon,
            TokenKind::OP_LPAREN => self.state.token_.kind = TokenClass::LeftParen,
            TokenKind::OP_RPAREN => self.state.token_.kind = TokenClass::RightParen,
            _ => self.state.token_.kind = TokenClass::Invalid,
        }
    }

    fn classify_number(&mut self, token: &ExpressionTokenRecord<'_>) -> Result<(), E> {
        let pp = token.as_raw_ref();
        let spelling = token.span.bytes();
        let suffix = BitIntSuffixLength(spelling, pp.length, self.settings.literals_);
        if suffix != 0 {
            let bits = ClassifyBitInt(
                spelling,
                pp.length - suffix,
                suffix,
                self.settings.literals_,
            );
            if bits.width == 0 || bits.width > 64 {
                return Ok(());
            }
            if let Some((diagnostics, convert)) = self.settings.binary_literal_diagnostics_
                && pp.flags & kQuietSystemMacro == 0
            {
                let message = c"wb and WB literal suffixes require C23";
                if !crate::compat::cpp_try!(
                    diagnostics
                        .allow_c_extension(
                            pp.begin,
                            super::source_language_h::CEdition::C23,
                            message,
                        )
                        .map_err(convert)
                ) {
                    let error = crate::compat::cpp_try!(
                        super::preprocess_error_h::PreprocessError::new(pp.begin, message)
                            .map_err(SourceFailure::Allocation)
                    );
                    return Err(convert(error.into()));
                }
            }
            self.state.token_.kind = TokenClass::Operand;
            self.state.token_.value = PPValue {
                bits: bits.low,
                is_unsigned: bits.is_unsigned,
            };
            return Ok(());
        }
        let number = crate::compat::cpp_try!(
            ClassifyNumber(spelling, pp.length, self.settings.literals_)
                .map_err(SourceFailure::String)
        );
        if number.kind != NumberLiteralKind::Integer {
            return Ok(());
        }
        if number.binary
            && let Some((diagnostics, convert)) = self.settings.binary_literal_diagnostics_
        {
            crate::compat::cpp_try!(diagnostics.diagnose_c23_binary_literal(pp).map_err(convert));
        }
        self.state.token_.kind = TokenClass::Operand;
        self.state.token_.value = PPValue {
            bits: number.integer,
            is_unsigned: IsUnsignedLiteralType(number.r#type),
        };
        Ok(())
    }

    fn classify_character(&mut self, token: &ExpressionTokenRecord<'_>) {
        let length = token.span.len();
        let spelling = token.span.bytes();
        let character = EvaluateCharacterLiteralForEdition(
            spelling,
            length,
            if HasNumberSyntax(self.settings.literals_, number_syntax::GnuCharacter) {
                CharacterDialect::Gnu
            } else {
                CharacterDialect::Course
            },
            self.settings.conditional_escapes_,
            self.settings.cxx_edition_,
            self.settings.short_wchar_,
        );
        if !character.valid || character.multicharacter || character.suffix_begin != length {
            return;
        }
        self.state.token_.kind = TokenClass::Operand;
        let mut bits = character.code_point as u64;
        let unsigned_char =
            character.r#type == FundamentalType::Char && self.settings.plain_char_unsigned_;
        if character.r#type == FundamentalType::Char && !unsigned_char && bits >= 0x80 {
            bits |= !0xFFu64;
        }
        self.state.token_.value = PPValue {
            bits,
            is_unsigned: unsigned_char || IsUnsignedLiteralType(character.r#type),
        };
    }

    fn read_defined_operand(&mut self, cursor: &mut dyn ExpressionTokenCursor<E>) -> Result<(), E> {
        enum DefinedFirst {
            Parenthesized,
            Invalid,
            Checked(bool),
        }
        let first = crate::compat::cpp_try!(self.with_pulled(cursor, |this, name| {
            if IsPunctuator(name, b'(') {
                return Ok(DefinedFirst::Parenthesized);
            }
            if name.span.head.kind != PPTokenKind::Identifier {
                return Ok(DefinedFirst::Invalid);
            }
            let defined = crate::compat::cpp_try!(
                this.settings
                    .macros_
                    .is_defined(name.span.bytes(), name.span.len())
            );
            Ok(DefinedFirst::Checked(defined))
        }));
        let (parenthesized, defined) = match first {
            DefinedFirst::Invalid => {
                self.state.failed_ = true;
                return Ok(());
            }
            DefinedFirst::Checked(defined) => (false, defined),
            DefinedFirst::Parenthesized => {
                let checked = crate::compat::cpp_try!(self.with_pulled(cursor, |this, name| {
                    if name.span.head.kind != PPTokenKind::Identifier {
                        return Ok(None);
                    }
                    let defined = crate::compat::cpp_try!(
                        this.settings
                            .macros_
                            .is_defined(name.span.bytes(), name.span.len())
                    );
                    Ok(Some(defined))
                }));
                let Some(defined) = checked else {
                    self.state.failed_ = true;
                    return Ok(());
                };
                (true, defined)
            }
        };
        if parenthesized
            && !crate::compat::cpp_try!(
                self.with_pulled(cursor, |_, tok| Ok(IsPunctuator(tok, b')')))
            )
        {
            self.state.failed_ = true;
            return Ok(());
        }
        crate::compat::cpp_try!(
            vector::push(
                &mut self.state.values_,
                PPValue {
                    bits: if defined { 1 } else { 0 },
                    is_unsigned: false,
                },
            )
            .map_err(SourceFailure::Allocation)
        );
        Ok(())
    }

    fn parse(&mut self, cursor: &mut dyn ExpressionTokenCursor<E>) -> Result<(), E> {
        let mut want_operand = true;
        loop {
            if want_operand {
                want_operand = crate::compat::cpp_try!(self.shift_in_operand_position(cursor));
            } else if self.state.token_.kind == TokenClass::End {
                self.finish();
                return Ok(());
            } else {
                want_operand = crate::compat::cpp_try!(self.shift_in_operator_position());
            }
            if self.state.failed_ {
                return Ok(());
            }
            crate::compat::cpp_try!(self.read_token(cursor));
        }
    }

    fn shift_in_operand_position(
        &mut self,
        cursor: &mut dyn ExpressionTokenCursor<E>,
    ) -> Result<bool, E> {
        match self.state.token_.kind {
            TokenClass::Operand => {
                crate::compat::cpp_try!(
                    vector::push(&mut self.state.values_, self.state.token_.value)
                        .map_err(SourceFailure::Allocation)
                );
                Ok(false)
            }
            TokenClass::Defined => {
                crate::compat::cpp_try!(self.read_defined_operand(cursor));
                Ok(false)
            }
            TokenClass::Operator => {
                if self.state.token_.op == PPOperator::Add {
                    crate::compat::cpp_try!(
                        vector::push(
                            &mut self.state.pending_,
                            Pending {
                                kind: PendingKind::Operator,
                                op: PPOperator::Plus,
                            },
                        )
                        .map_err(SourceFailure::Allocation)
                    );
                } else if self.state.token_.op == PPOperator::Subtract {
                    crate::compat::cpp_try!(
                        vector::push(
                            &mut self.state.pending_,
                            Pending {
                                kind: PendingKind::Operator,
                                op: PPOperator::Minus,
                            },
                        )
                        .map_err(SourceFailure::Allocation)
                    );
                } else if IsPPUnaryOperator(self.state.token_.op) {
                    crate::compat::cpp_try!(
                        vector::push(
                            &mut self.state.pending_,
                            Pending {
                                kind: PendingKind::Operator,
                                op: self.state.token_.op,
                            },
                        )
                        .map_err(SourceFailure::Allocation)
                    );
                } else {
                    self.state.failed_ = true;
                }
                Ok(true)
            }
            TokenClass::LeftParen => {
                crate::compat::cpp_try!(
                    vector::push(
                        &mut self.state.pending_,
                        Pending {
                            kind: PendingKind::Group,
                            op: PPOperator::Plus,
                        },
                    )
                    .map_err(SourceFailure::Allocation)
                );
                Ok(true)
            }
            _ => {
                self.state.failed_ = true;
                Ok(true)
            }
        }
    }

    fn shift_in_operator_position(&mut self) -> Result<bool, E> {
        match self.state.token_.kind {
            TokenClass::Operator => {
                if IsPPUnaryOperator(self.state.token_.op) {
                    self.state.failed_ = true;
                } else {
                    crate::compat::cpp_try!(self.shift_binary(self.state.token_.op));
                }
                Ok(true)
            }
            TokenClass::QuestionMark => {
                crate::compat::cpp_try!(self.shift_condition());
                Ok(true)
            }
            TokenClass::Colon => {
                self.shift_alternative();
                Ok(true)
            }
            TokenClass::RightParen => {
                self.close_group();
                Ok(false)
            }
            _ => {
                self.state.failed_ = true;
                Ok(false)
            }
        }
    }

    fn shift_binary(&mut self, op: PPOperator) -> Result<(), E> {
        let precedence = PPOperatorPrecedence(op);
        while !self.state.pending_.is_empty()
            && self.state.pending_.last().unwrap().kind == PendingKind::Operator
            && PPOperatorPrecedence(self.state.pending_.last().unwrap().op) >= precedence
        {
            self.reduce_top();
        }
        let left = self.state.values_.last().unwrap().bits;
        if (op == PPOperator::LogicalAnd && left == 0) || (op == PPOperator::LogicalOr && left != 0)
        {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_add(1);
        }
        crate::compat::cpp_try!(
            vector::push(
                &mut self.state.pending_,
                Pending {
                    kind: PendingKind::Operator,
                    op,
                },
            )
            .map_err(SourceFailure::Allocation)
        );
        Ok(())
    }

    fn shift_condition(&mut self) -> Result<(), E> {
        while !self.state.pending_.is_empty()
            && self.state.pending_.last().unwrap().kind == PendingKind::Operator
        {
            self.reduce_top();
        }
        if self.state.values_.last().unwrap().bits == 0 {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_add(1);
        }
        crate::compat::cpp_try!(
            vector::push(
                &mut self.state.pending_,
                Pending {
                    kind: PendingKind::Condition,
                    op: PPOperator::Plus,
                },
            )
            .map_err(SourceFailure::Allocation)
        );
        Ok(())
    }

    fn shift_alternative(&mut self) {
        self.reduce_operators();
        if self.state.pending_.is_empty()
            || self.state.pending_.last().unwrap().kind != PendingKind::Condition
        {
            self.state.failed_ = true;
            return;
        }
        self.state.pending_.last_mut().unwrap().kind = PendingKind::Alternative;
        if self.state.values_[self.state.values_.len() - 2].bits == 0 {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_sub(1);
        } else {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_add(1);
        }
    }

    fn close_group(&mut self) {
        self.reduce_operators();
        if self.state.pending_.is_empty()
            || self.state.pending_.last().unwrap().kind != PendingKind::Group
        {
            self.state.failed_ = true;
            return;
        }
        self.state.pending_.pop();
    }

    fn finish(&mut self) {
        self.reduce_operators();
        if !self.state.pending_.is_empty() {
            self.state.failed_ = true;
        }
    }

    fn reduce_operators(&mut self) {
        while !self.state.pending_.is_empty()
            && (self.state.pending_.last().unwrap().kind == PendingKind::Operator
                || self.state.pending_.last().unwrap().kind == PendingKind::Alternative)
        {
            self.reduce_top();
        }
    }

    fn reduce_top(&mut self) {
        let top = *self.state.pending_.last().unwrap();
        self.state.pending_.pop();
        if top.kind == PendingKind::Alternative {
            self.reduce_conditional();
            return;
        }
        // ApplyPPUnary/ApplyPPBinary initialize both fields before any return.
        let mut result = PPValue {
            bits: 0,
            is_unsigned: false,
        };
        if IsPPUnaryOperator(top.op) {
            if !ApplyPPUnary(top.op, *self.state.values_.last().unwrap(), &mut result) {
                self.fail_unless_unevaluated();
            }
            *self.state.values_.last_mut().unwrap() = result;
            return;
        }
        let right = *self.state.values_.last().unwrap();
        self.state.values_.pop();
        let left = *self.state.values_.last().unwrap();
        if !ApplyPPBinary(top.op, left, right, &mut result) {
            self.fail_unless_unevaluated();
        }
        *self.state.values_.last_mut().unwrap() = result;
        if (top.op == PPOperator::LogicalAnd && left.bits == 0)
            || (top.op == PPOperator::LogicalOr && left.bits != 0)
        {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_sub(1);
        }
    }

    fn reduce_conditional(&mut self) {
        let if_false = *self.state.values_.last().unwrap();
        self.state.values_.pop();
        let if_true = *self.state.values_.last().unwrap();
        self.state.values_.pop();
        let condition = self.state.values_.last_mut().unwrap();
        if condition.bits != 0 {
            self.state.unevaluated_ = self.state.unevaluated_.wrapping_sub(1);
        }
        let is_unsigned = if_true.is_unsigned || if_false.is_unsigned;
        *condition = if condition.bits != 0 {
            if_true
        } else {
            if_false
        };
        condition.is_unsigned = is_unsigned;
    }

    fn fail_unless_unevaluated(&mut self) {
        if self.state.unevaluated_ == 0 {
            self.state.failed_ = true;
        }
    }
}
