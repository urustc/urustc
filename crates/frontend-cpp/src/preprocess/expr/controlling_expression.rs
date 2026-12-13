//! Translation of dev/src/preprocess/expr/controlling_expression.h.
use super::identifier_table_h::Identifier;
use super::macro_expander_h::ExpansionFailure;
use super::number_literal_h::NumberDialect;
use super::pp_arithmetic_h::{PPOperator, PPValue};
use super::pp_token_h::{PPTokenHead, PPTokenTail};
use super::preprocessor_h::SourcePositions;
use super::source_buffer_h::SourceFailure;

/// Zero-copy borrowed token type returned by [`ExpressionTokenCursor`].
pub type ExpressionTokenRecord<'d> =
    crate::compat::arena_slice::PackedTokenRecord<'d, PPTokenHead, Identifier, PPTokenTail>;

/// Safe pull cursor yielding borrowed packed expression tokens (8-byte pointer
/// return, avoiding copying 56-byte token+slice structs across trait calls).
pub trait ExpressionTokenCursor<E> {
    fn next_expression_token(&mut self) -> Result<&ExpressionTokenRecord<'_>, E>;
}

pub trait MacroDefinitionQuery {
    fn is_defined(&self, spelling: &[u8], length: u32) -> Result<bool, SourceFailure>;
}

// An implementor places this empty base after its members. Rust traits cannot
// express the C++ protected, nonvirtual destructor.
pub struct MacroDefinitionQueryBase;
impl Drop for MacroDefinitionQueryBase {
    fn drop(&mut self) {}
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControllingExpressionStatus(pub u8);
impl ControllingExpressionStatus {
    pub const Empty: Self = Self(0);
    pub const Valid: Self = Self(1);
    pub const Invalid: Self = Self(2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControllingExpressionResult {
    pub status: ControllingExpressionStatus,
    pub value: PPValue,
    pub end_of_file: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TokenClass {
    Operand,
    Defined,
    Operator,
    QuestionMark,
    Colon,
    LeftParen,
    RightParen,
    End,
    Invalid,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Token {
    pub(super) kind: TokenClass,
    pub(super) op: PPOperator,
    pub(super) value: PPValue,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PendingKind {
    Operator,
    Condition,
    Alternative,
    Group,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Pending {
    pub(super) kind: PendingKind,
    pub(super) op: PPOperator,
}

// E transports the concrete producer exception set without catching or
// allocating; every state field and the per-call saved cursor stay unchanged.
pub struct ControllingExpressionEvaluator<'a, E = SourceFailure> {
    pub(super) macros_: &'a dyn MacroDefinitionQuery,
    // The standalone evaluator uses a different producer error type. Carry the
    // conversion with the optional positions receiver, only installed by the
    // preprocessor whose error set contains those exceptions.
    pub(super) binary_literal_diagnostics_: ExpansionContext<'a, E>,
    pub(super) literals_: NumberDialect,
    pub(super) conditional_escapes_: bool,
    pub(super) cxx_edition_: u8,
    pub(super) short_wchar_: bool,
    pub(super) allow_defined_: bool,
    pub(super) true_keyword_: bool,
    pub(super) plain_char_unsigned_: bool,
    // The cursor can query an embed limit while the outer parse is active.
    // Only the work fields are uniquely borrowed during that parse.
    pub(super) state_: std::cell::RefCell<EvaluationState>,
}

pub(super) struct EvaluationState {
    pub(super) token_: Token,
    pub(super) at_line_end_: bool,
    pub(super) end_of_file_: bool,
    pub(super) failed_: bool,
    pub(super) unevaluated_: u32,
    // Rust drops fields in declaration order; reverse these two owners to
    // preserve C++ destruction order. Both retain capacity across evaluations.
    pub(super) pending_: Vec<Pending>,
    pub(super) values_: Vec<PPValue>,
}

impl<'a, E> ControllingExpressionEvaluator<'a, E> {
    pub fn set_conditional_escapes(&mut self, on: bool) {
        self.conditional_escapes_ = on;
    }
    pub fn set_cxx20(&mut self, on: bool) {
        self.set_cxx_edition(if on { 20 } else { 11 });
    }
    pub fn set_cxx_edition(&mut self, edition: u8) {
        self.cxx_edition_ = edition;
    }
    pub fn set_short_wchar(&mut self, on: bool) {
        self.short_wchar_ = on;
    }
    pub fn set_true_keyword(&mut self, on: bool) {
        self.true_keyword_ = on;
    }

    pub fn set_binary_literal_diagnostics(&mut self, positions: &'a dyn SourcePositions)
    where
        E: From<ExpansionFailure>,
    {
        self.binary_literal_diagnostics_ = Some((positions, E::from));
    }
}

type ExpansionContext<'a, E> = Option<(&'a dyn SourcePositions, fn(ExpansionFailure) -> E)>;
