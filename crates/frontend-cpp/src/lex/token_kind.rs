//! Translation of dev/src/lex/token_kind.h.
// Token kinds adapted from CPPGM PA2; (C) 2013 CPPGM Foundation. See NOTICE.

/// C++ fixed-underlying enum: every u8 representation is valid, including the
/// unnamed values produced by static_cast in Identifier::simple_token.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenKind(pub u8);

impl TokenKind {
    pub const KW_ALIGNAS: Self = Self(0);
    pub const KW_ALIGNOF: Self = Self(1);
    pub const KW_ASM: Self = Self(2);
    pub const KW_AUTO: Self = Self(3);
    pub const KW_BOOL: Self = Self(4);
    pub const KW_BREAK: Self = Self(5);
    pub const KW_CASE: Self = Self(6);
    pub const KW_CATCH: Self = Self(7);
    pub const KW_CHAR: Self = Self(8);
    pub const KW_CHAR8_T: Self = Self(9);
    pub const KW_CHAR16_T: Self = Self(10);
    pub const KW_CHAR32_T: Self = Self(11);
    pub const KW_CLASS: Self = Self(12);
    pub const KW_CONST: Self = Self(13);
    pub const KW_CONSTEXPR: Self = Self(14);
    pub const KW_CONST_CAST: Self = Self(15);
    pub const KW_CONTINUE: Self = Self(16);
    pub const KW_DECLTYPE: Self = Self(17);
    pub const KW_DEFAULT: Self = Self(18);
    pub const KW_DELETE: Self = Self(19);
    pub const KW_DO: Self = Self(20);
    pub const KW_DOUBLE: Self = Self(21);
    pub const KW_DYNAMIC_CAST: Self = Self(22);
    pub const KW_ELSE: Self = Self(23);
    pub const KW_ENUM: Self = Self(24);
    pub const KW_EXPLICIT: Self = Self(25);
    pub const KW_EXPORT: Self = Self(26);
    pub const KW_EXTERN: Self = Self(27);
    pub const KW_FALSE: Self = Self(28);
    pub const KW_FLOAT: Self = Self(29);
    pub const KW_FOR: Self = Self(30);
    pub const KW_FRIEND: Self = Self(31);
    pub const KW_GOTO: Self = Self(32);
    pub const KW_IF: Self = Self(33);
    pub const KW_INLINE: Self = Self(34);
    pub const KW_INT: Self = Self(35);
    pub const KW_LONG: Self = Self(36);
    pub const KW_MUTABLE: Self = Self(37);
    pub const KW_NAMESPACE: Self = Self(38);
    pub const KW_NEW: Self = Self(39);
    pub const KW_NOEXCEPT: Self = Self(40);
    pub const KW_NULLPTR: Self = Self(41);
    pub const KW_OPERATOR: Self = Self(42);
    pub const KW_PRIVATE: Self = Self(43);
    pub const KW_PROTECTED: Self = Self(44);
    pub const KW_PUBLIC: Self = Self(45);
    pub const KW_REGISTER: Self = Self(46);
    pub const KW_REINTERPET_CAST: Self = Self(47);
    pub const KW_RETURN: Self = Self(48);
    pub const KW_SHORT: Self = Self(49);
    pub const KW_SIGNED: Self = Self(50);
    pub const KW_SIZEOF: Self = Self(51);
    pub const KW_STATIC: Self = Self(52);
    pub const KW_STATIC_ASSERT: Self = Self(53);
    pub const KW_STATIC_CAST: Self = Self(54);
    pub const KW_STRUCT: Self = Self(55);
    pub const KW_SWITCH: Self = Self(56);
    pub const KW_TEMPLATE: Self = Self(57);
    pub const KW_THIS: Self = Self(58);
    pub const KW_THREAD_LOCAL: Self = Self(59);
    pub const KW_THROW: Self = Self(60);
    pub const KW_TRUE: Self = Self(61);
    pub const KW_TRY: Self = Self(62);
    pub const KW_TYPEDEF: Self = Self(63);
    pub const KW_TYPEID: Self = Self(64);
    pub const KW_TYPENAME: Self = Self(65);
    pub const KW_UNION: Self = Self(66);
    pub const KW_UNSIGNED: Self = Self(67);
    pub const KW_USING: Self = Self(68);
    pub const KW_VIRTUAL: Self = Self(69);
    pub const KW_VOID: Self = Self(70);
    pub const KW_VOLATILE: Self = Self(71);
    pub const KW_WCHAR_T: Self = Self(72);
    pub const KW_WHILE: Self = Self(73);
    pub const OP_LBRACE: Self = Self(74);
    pub const OP_RBRACE: Self = Self(75);
    pub const OP_LSQUARE: Self = Self(76);
    pub const OP_RSQUARE: Self = Self(77);
    pub const OP_LPAREN: Self = Self(78);
    pub const OP_RPAREN: Self = Self(79);
    pub const OP_BOR: Self = Self(80);
    pub const OP_XOR: Self = Self(81);
    pub const OP_COMPL: Self = Self(82);
    pub const OP_AMP: Self = Self(83);
    pub const OP_LNOT: Self = Self(84);
    pub const OP_SEMICOLON: Self = Self(85);
    pub const OP_COLON: Self = Self(86);
    pub const OP_DOTS: Self = Self(87);
    pub const OP_QMARK: Self = Self(88);
    pub const OP_COLON2: Self = Self(89);
    pub const OP_DOT: Self = Self(90);
    pub const OP_DOTSTAR: Self = Self(91);
    pub const OP_PLUS: Self = Self(92);
    pub const OP_MINUS: Self = Self(93);
    pub const OP_STAR: Self = Self(94);
    pub const OP_DIV: Self = Self(95);
    pub const OP_MOD: Self = Self(96);
    pub const OP_ASS: Self = Self(97);
    pub const OP_LT: Self = Self(98);
    pub const OP_GT: Self = Self(99);
    pub const OP_PLUSASS: Self = Self(100);
    pub const OP_MINUSASS: Self = Self(101);
    pub const OP_STARASS: Self = Self(102);
    pub const OP_DIVASS: Self = Self(103);
    pub const OP_MODASS: Self = Self(104);
    pub const OP_XORASS: Self = Self(105);
    pub const OP_BANDASS: Self = Self(106);
    pub const OP_BORASS: Self = Self(107);
    pub const OP_LSHIFT: Self = Self(108);
    pub const OP_RSHIFT: Self = Self(109);
    pub const OP_RSHIFTASS: Self = Self(110);
    pub const OP_LSHIFTASS: Self = Self(111);
    pub const OP_EQ: Self = Self(112);
    pub const OP_NE: Self = Self(113);
    pub const OP_LE: Self = Self(114);
    pub const OP_GE: Self = Self(115);
    pub const OP_LAND: Self = Self(116);
    pub const OP_LOR: Self = Self(117);
    pub const OP_INC: Self = Self(118);
    pub const OP_DEC: Self = Self(119);
    pub const OP_COMMA: Self = Self(120);
    pub const OP_ARROWSTAR: Self = Self(121);
    pub const OP_ARROW: Self = Self(122);
    pub const KW_REQUIRES: Self = Self(123);
    pub const KW_CONCEPT: Self = Self(124);
    pub const KW_CONSTEVAL: Self = Self(125);
    pub const KW_CONSTINIT: Self = Self(126);
    pub const KW_CO_AWAIT: Self = Self(127);
    pub const KW_CO_RETURN: Self = Self(128);
    pub const KW_CO_YIELD: Self = Self(129);
    pub const OP_SPACESHIP: Self = Self(130);
    pub const KW_RESTRICT: Self = Self(131);
    pub const KW_TYPEOF: Self = Self(132);
    pub const KW_TYPEOF_UNQUAL: Self = Self(133);
    pub const Count: Self = Self(134);
}

pub use super::token_kind_cpp::{
    FindCKeyword, FindSimpleToken, IsAssignmentOperator, TokenKindName, TokenKindSpelling,
    TokenKindSpelling_alternative,
};

/// spelling supplies at least length bytes; length zero does not read it.
pub fn IsAlternativeSpelling(spelling: &[u8], length: u32) -> bool {
    length != 0 && spelling[0] >= b'a' && spelling[0] <= b'z'
}

#[inline]
pub fn IsCxx20Keyword(kind: TokenKind) -> bool {
    kind == TokenKind::KW_CHAR8_T
        || (kind.0 >= TokenKind::KW_REQUIRES.0 && kind.0 <= TokenKind::KW_CO_YIELD.0)
}

/// The binary operation performed by a compound assignment. Other tokens pass through.
pub(super) fn compound_operator(op: TokenKind) -> TokenKind {
    match op {
        TokenKind::OP_PLUSASS => TokenKind::OP_PLUS,
        TokenKind::OP_MINUSASS => TokenKind::OP_MINUS,
        TokenKind::OP_STARASS => TokenKind::OP_STAR,
        TokenKind::OP_DIVASS => TokenKind::OP_DIV,
        TokenKind::OP_MODASS => TokenKind::OP_MOD,
        TokenKind::OP_XORASS => TokenKind::OP_XOR,
        TokenKind::OP_BANDASS => TokenKind::OP_AMP,
        TokenKind::OP_BORASS => TokenKind::OP_BOR,
        TokenKind::OP_LSHIFTASS => TokenKind::OP_LSHIFT,
        TokenKind::OP_RSHIFTASS => TokenKind::OP_RSHIFT,
        _ => op,
    }
}

#[inline]
pub fn IsComparisonOperatorToken(kind: TokenKind) -> bool {
    kind == TokenKind::OP_EQ
        || kind == TokenKind::OP_NE
        || kind == TokenKind::OP_LT
        || kind == TokenKind::OP_GT
        || kind == TokenKind::OP_LE
        || kind == TokenKind::OP_GE
        || kind == TokenKind::OP_SPACESHIP
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for TokenKind {
    const ZEROED: Self = Self(0);
}
