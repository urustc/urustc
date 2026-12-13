// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of the separate frozen posttoken scaffold.
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::hash_map::{PathKey, UnorderedMap};
use crate::compat::ordered_map::OrderedMap;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EFundamentalType(pub i32);
impl EFundamentalType {
    pub const FT_SIGNED_CHAR: Self = Self(0);
    pub const FT_SHORT_INT: Self = Self(1);
    pub const FT_INT: Self = Self(2);
    pub const FT_LONG_INT: Self = Self(3);
    pub const FT_LONG_LONG_INT: Self = Self(4);
    pub const FT_UNSIGNED_CHAR: Self = Self(5);
    pub const FT_UNSIGNED_SHORT_INT: Self = Self(6);
    pub const FT_UNSIGNED_INT: Self = Self(7);
    pub const FT_UNSIGNED_LONG_INT: Self = Self(8);
    pub const FT_UNSIGNED_LONG_LONG_INT: Self = Self(9);
    pub const FT_WCHAR_T: Self = Self(10);
    pub const FT_CHAR: Self = Self(11);
    pub const FT_CHAR16_T: Self = Self(12);
    pub const FT_CHAR32_T: Self = Self(13);
    pub const FT_BOOL: Self = Self(14);
    pub const FT_FLOAT: Self = Self(15);
    pub const FT_DOUBLE: Self = Self(16);
    pub const FT_LONG_DOUBLE: Self = Self(17);
    pub const FT_VOID: Self = Self(18);
    pub const FT_NULLPTR_T: Self = Self(19);
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ETokenType(pub i32);
impl ETokenType {
    pub const KW_ALIGNAS: Self = Self(0);
    pub const KW_ALIGNOF: Self = Self(1);
    pub const KW_ASM: Self = Self(2);
    pub const KW_AUTO: Self = Self(3);
    pub const KW_BOOL: Self = Self(4);
    pub const KW_BREAK: Self = Self(5);
    pub const KW_CASE: Self = Self(6);
    pub const KW_CATCH: Self = Self(7);
    pub const KW_CHAR: Self = Self(8);
    pub const KW_CHAR16_T: Self = Self(9);
    pub const KW_CHAR32_T: Self = Self(10);
    pub const KW_CLASS: Self = Self(11);
    pub const KW_CONST: Self = Self(12);
    pub const KW_CONSTEXPR: Self = Self(13);
    pub const KW_CONST_CAST: Self = Self(14);
    pub const KW_CONTINUE: Self = Self(15);
    pub const KW_DECLTYPE: Self = Self(16);
    pub const KW_DEFAULT: Self = Self(17);
    pub const KW_DELETE: Self = Self(18);
    pub const KW_DO: Self = Self(19);
    pub const KW_DOUBLE: Self = Self(20);
    pub const KW_DYNAMIC_CAST: Self = Self(21);
    pub const KW_ELSE: Self = Self(22);
    pub const KW_ENUM: Self = Self(23);
    pub const KW_EXPLICIT: Self = Self(24);
    pub const KW_EXPORT: Self = Self(25);
    pub const KW_EXTERN: Self = Self(26);
    pub const KW_FALSE: Self = Self(27);
    pub const KW_FLOAT: Self = Self(28);
    pub const KW_FOR: Self = Self(29);
    pub const KW_FRIEND: Self = Self(30);
    pub const KW_GOTO: Self = Self(31);
    pub const KW_IF: Self = Self(32);
    pub const KW_INLINE: Self = Self(33);
    pub const KW_INT: Self = Self(34);
    pub const KW_LONG: Self = Self(35);
    pub const KW_MUTABLE: Self = Self(36);
    pub const KW_NAMESPACE: Self = Self(37);
    pub const KW_NEW: Self = Self(38);
    pub const KW_NOEXCEPT: Self = Self(39);
    pub const KW_NULLPTR: Self = Self(40);
    pub const KW_OPERATOR: Self = Self(41);
    pub const KW_PRIVATE: Self = Self(42);
    pub const KW_PROTECTED: Self = Self(43);
    pub const KW_PUBLIC: Self = Self(44);
    pub const KW_REGISTER: Self = Self(45);
    pub const KW_REINTERPET_CAST: Self = Self(46);
    pub const KW_RETURN: Self = Self(47);
    pub const KW_SHORT: Self = Self(48);
    pub const KW_SIGNED: Self = Self(49);
    pub const KW_SIZEOF: Self = Self(50);
    pub const KW_STATIC: Self = Self(51);
    pub const KW_STATIC_ASSERT: Self = Self(52);
    pub const KW_STATIC_CAST: Self = Self(53);
    pub const KW_STRUCT: Self = Self(54);
    pub const KW_SWITCH: Self = Self(55);
    pub const KW_TEMPLATE: Self = Self(56);
    pub const KW_THIS: Self = Self(57);
    pub const KW_THREAD_LOCAL: Self = Self(58);
    pub const KW_THROW: Self = Self(59);
    pub const KW_TRUE: Self = Self(60);
    pub const KW_TRY: Self = Self(61);
    pub const KW_TYPEDEF: Self = Self(62);
    pub const KW_TYPEID: Self = Self(63);
    pub const KW_TYPENAME: Self = Self(64);
    pub const KW_UNION: Self = Self(65);
    pub const KW_UNSIGNED: Self = Self(66);
    pub const KW_USING: Self = Self(67);
    pub const KW_VIRTUAL: Self = Self(68);
    pub const KW_VOID: Self = Self(69);
    pub const KW_VOLATILE: Self = Self(70);
    pub const KW_WCHAR_T: Self = Self(71);
    pub const KW_WHILE: Self = Self(72);
    pub const OP_LBRACE: Self = Self(73);
    pub const OP_RBRACE: Self = Self(74);
    pub const OP_LSQUARE: Self = Self(75);
    pub const OP_RSQUARE: Self = Self(76);
    pub const OP_LPAREN: Self = Self(77);
    pub const OP_RPAREN: Self = Self(78);
    pub const OP_BOR: Self = Self(79);
    pub const OP_XOR: Self = Self(80);
    pub const OP_COMPL: Self = Self(81);
    pub const OP_AMP: Self = Self(82);
    pub const OP_LNOT: Self = Self(83);
    pub const OP_SEMICOLON: Self = Self(84);
    pub const OP_COLON: Self = Self(85);
    pub const OP_DOTS: Self = Self(86);
    pub const OP_QMARK: Self = Self(87);
    pub const OP_COLON2: Self = Self(88);
    pub const OP_DOT: Self = Self(89);
    pub const OP_DOTSTAR: Self = Self(90);
    pub const OP_PLUS: Self = Self(91);
    pub const OP_MINUS: Self = Self(92);
    pub const OP_STAR: Self = Self(93);
    pub const OP_DIV: Self = Self(94);
    pub const OP_MOD: Self = Self(95);
    pub const OP_ASS: Self = Self(96);
    pub const OP_LT: Self = Self(97);
    pub const OP_GT: Self = Self(98);
    pub const OP_PLUSASS: Self = Self(99);
    pub const OP_MINUSASS: Self = Self(100);
    pub const OP_STARASS: Self = Self(101);
    pub const OP_DIVASS: Self = Self(102);
    pub const OP_MODASS: Self = Self(103);
    pub const OP_XORASS: Self = Self(104);
    pub const OP_BANDASS: Self = Self(105);
    pub const OP_BORASS: Self = Self(106);
    pub const OP_LSHIFT: Self = Self(107);
    pub const OP_RSHIFT: Self = Self(108);
    pub const OP_RSHIFTASS: Self = Self(109);
    pub const OP_LSHIFTASS: Self = Self(110);
    pub const OP_EQ: Self = Self(111);
    pub const OP_NE: Self = Self(112);
    pub const OP_LE: Self = Self(113);
    pub const OP_GE: Self = Self(114);
    pub const OP_LAND: Self = Self(115);
    pub const OP_LOR: Self = Self(116);
    pub const OP_INC: Self = Self(117);
    pub const OP_DEC: Self = Self(118);
    pub const OP_COMMA: Self = Self(119);
    pub const OP_ARROWSTAR: Self = Self(120);
    pub const OP_ARROW: Self = Self(121);
}
pub const fn FundamentalTypeOf_signed_char() -> EFundamentalType {
    EFundamentalType::FT_SIGNED_CHAR
}
pub const fn FundamentalTypeOf_short_int() -> EFundamentalType {
    EFundamentalType::FT_SHORT_INT
}
pub const fn FundamentalTypeOf_int() -> EFundamentalType {
    EFundamentalType::FT_INT
}
pub const fn FundamentalTypeOf_long_int() -> EFundamentalType {
    EFundamentalType::FT_LONG_INT
}
pub const fn FundamentalTypeOf_long_long_int() -> EFundamentalType {
    EFundamentalType::FT_LONG_LONG_INT
}
pub const fn FundamentalTypeOf_unsigned_char() -> EFundamentalType {
    EFundamentalType::FT_UNSIGNED_CHAR
}
pub const fn FundamentalTypeOf_unsigned_short_int() -> EFundamentalType {
    EFundamentalType::FT_UNSIGNED_SHORT_INT
}
pub const fn FundamentalTypeOf_unsigned_int() -> EFundamentalType {
    EFundamentalType::FT_UNSIGNED_INT
}
pub const fn FundamentalTypeOf_unsigned_long_int() -> EFundamentalType {
    EFundamentalType::FT_UNSIGNED_LONG_INT
}
pub const fn FundamentalTypeOf_unsigned_long_long_int() -> EFundamentalType {
    EFundamentalType::FT_UNSIGNED_LONG_LONG_INT
}
pub const fn FundamentalTypeOf_wchar_t() -> EFundamentalType {
    EFundamentalType::FT_WCHAR_T
}
pub const fn FundamentalTypeOf_char() -> EFundamentalType {
    EFundamentalType::FT_CHAR
}
pub const fn FundamentalTypeOf_char16_t() -> EFundamentalType {
    EFundamentalType::FT_CHAR16_T
}
pub const fn FundamentalTypeOf_char32_t() -> EFundamentalType {
    EFundamentalType::FT_CHAR32_T
}
pub const fn FundamentalTypeOf_bool() -> EFundamentalType {
    EFundamentalType::FT_BOOL
}
pub const fn FundamentalTypeOf_float() -> EFundamentalType {
    EFundamentalType::FT_FLOAT
}
pub const fn FundamentalTypeOf_double() -> EFundamentalType {
    EFundamentalType::FT_DOUBLE
}
pub const fn FundamentalTypeOf_long_double() -> EFundamentalType {
    EFundamentalType::FT_LONG_DOUBLE
}
pub const fn FundamentalTypeOf_void() -> EFundamentalType {
    EFundamentalType::FT_VOID
}
pub const fn FundamentalTypeOf_nullptr_t() -> EFundamentalType {
    EFundamentalType::FT_NULLPTR_T
}
// Reverse physical field order retains reverse translation-unit destruction.
pub struct Globals {
    pub TokenTypeToStringMap: OrderedMap<ETokenType, ByteString>,
    pub StringToTokenTypeMap: UnorderedMap<PathKey, ETokenType>,
    pub FundamentalTypeToStringMap: OrderedMap<EFundamentalType, ByteString>,
}
// Each input gets a separate local. Build all input strings before the
// first insertion and let Rust destroy the locals in reverse order, including
// on a failed allocation. The uncaught path terminates before unwinding.
macro_rules! spelling_map {
    ($uncaught:ident, $kind:ident, $( $item:ident: $key:path => $text:literal ),+ $(,)?) => {{
        $(
            let $item = match ByteString::from_bytes($text) {
                Ok(s) => s,
                Err(e) if $uncaught => crate::compat::process::terminate(e),
                Err(e) => return Err(e),
            };
        )+
        let mut map = $kind::new();
        $(
            spelling_map! { @insert $kind, map, $uncaught, $key, $item }
        )+
        Ok(map)
    }};
    (@insert OrderedMap, $map:ident, $uncaught:ident, $key:path, $item:ident) => {
        if $uncaught {
            let result = $map.insert_end_with($key, || { ByteString::from_bytes($item.as_bytes()) });
            if let Err(error) = result {
                crate::compat::process::terminate(error);
            }
        } else {
            $map.insert_end_with($key, || { ByteString::from_bytes($item.as_bytes()) })?;
        }
    };
    (@insert UnorderedMap, $map:ident, $uncaught:ident, $key:path, $item:ident) => {
        if $uncaught {
            $map.emplace_static($item.as_bytes(), $key);
        } else {
            $map.emplace($item.as_bytes(), $key)?;
        }
    };
}

impl Globals {
    fn build_FundamentalTypeToStringMap(
        uncaught: bool,
    ) -> Result<OrderedMap<EFundamentalType, ByteString>, StringError> {
        spelling_map!(uncaught, OrderedMap,
            item0: EFundamentalType::FT_SIGNED_CHAR => b"signed char",
            item1: EFundamentalType::FT_SHORT_INT => b"short int",
            item2: EFundamentalType::FT_INT => b"int",
            item3: EFundamentalType::FT_LONG_INT => b"long int",
            item4: EFundamentalType::FT_LONG_LONG_INT => b"long long int",
            item5: EFundamentalType::FT_UNSIGNED_CHAR => b"unsigned char",
            item6: EFundamentalType::FT_UNSIGNED_SHORT_INT => b"unsigned short int",
            item7: EFundamentalType::FT_UNSIGNED_INT => b"unsigned int",
            item8: EFundamentalType::FT_UNSIGNED_LONG_INT => b"unsigned long int",
            item9: EFundamentalType::FT_UNSIGNED_LONG_LONG_INT => b"unsigned long long int",
            item10: EFundamentalType::FT_WCHAR_T => b"wchar_t",
            item11: EFundamentalType::FT_CHAR => b"char",
            item12: EFundamentalType::FT_CHAR16_T => b"char16_t",
            item13: EFundamentalType::FT_CHAR32_T => b"char32_t",
            item14: EFundamentalType::FT_BOOL => b"bool",
            item15: EFundamentalType::FT_FLOAT => b"float",
            item16: EFundamentalType::FT_DOUBLE => b"double",
            item17: EFundamentalType::FT_LONG_DOUBLE => b"long double",
            item18: EFundamentalType::FT_VOID => b"void",
            item19: EFundamentalType::FT_NULLPTR_T => b"nullptr_t",
        )
    }
    fn build_StringToTokenTypeMap(
        uncaught: bool,
    ) -> Result<UnorderedMap<PathKey, ETokenType>, StringError> {
        spelling_map!(uncaught, UnorderedMap,
            item0: ETokenType::KW_ALIGNAS => b"alignas",
            item1: ETokenType::KW_ALIGNOF => b"alignof",
            item2: ETokenType::KW_ASM => b"asm",
            item3: ETokenType::KW_AUTO => b"auto",
            item4: ETokenType::KW_BOOL => b"bool",
            item5: ETokenType::KW_BREAK => b"break",
            item6: ETokenType::KW_CASE => b"case",
            item7: ETokenType::KW_CATCH => b"catch",
            item8: ETokenType::KW_CHAR => b"char",
            item9: ETokenType::KW_CHAR16_T => b"char16_t",
            item10: ETokenType::KW_CHAR32_T => b"char32_t",
            item11: ETokenType::KW_CLASS => b"class",
            item12: ETokenType::KW_CONST => b"const",
            item13: ETokenType::KW_CONSTEXPR => b"constexpr",
            item14: ETokenType::KW_CONST_CAST => b"const_cast",
            item15: ETokenType::KW_CONTINUE => b"continue",
            item16: ETokenType::KW_DECLTYPE => b"decltype",
            item17: ETokenType::KW_DEFAULT => b"default",
            item18: ETokenType::KW_DELETE => b"delete",
            item19: ETokenType::KW_DO => b"do",
            item20: ETokenType::KW_DOUBLE => b"double",
            item21: ETokenType::KW_DYNAMIC_CAST => b"dynamic_cast",
            item22: ETokenType::KW_ELSE => b"else",
            item23: ETokenType::KW_ENUM => b"enum",
            item24: ETokenType::KW_EXPLICIT => b"explicit",
            item25: ETokenType::KW_EXPORT => b"export",
            item26: ETokenType::KW_EXTERN => b"extern",
            item27: ETokenType::KW_FALSE => b"false",
            item28: ETokenType::KW_FLOAT => b"float",
            item29: ETokenType::KW_FOR => b"for",
            item30: ETokenType::KW_FRIEND => b"friend",
            item31: ETokenType::KW_GOTO => b"goto",
            item32: ETokenType::KW_IF => b"if",
            item33: ETokenType::KW_INLINE => b"inline",
            item34: ETokenType::KW_INT => b"int",
            item35: ETokenType::KW_LONG => b"long",
            item36: ETokenType::KW_MUTABLE => b"mutable",
            item37: ETokenType::KW_NAMESPACE => b"namespace",
            item38: ETokenType::KW_NEW => b"new",
            item39: ETokenType::KW_NOEXCEPT => b"noexcept",
            item40: ETokenType::KW_NULLPTR => b"nullptr",
            item41: ETokenType::KW_OPERATOR => b"operator",
            item42: ETokenType::KW_PRIVATE => b"private",
            item43: ETokenType::KW_PROTECTED => b"protected",
            item44: ETokenType::KW_PUBLIC => b"public",
            item45: ETokenType::KW_REGISTER => b"register",
            item46: ETokenType::KW_REINTERPET_CAST => b"reinterpret_cast",
            item47: ETokenType::KW_RETURN => b"return",
            item48: ETokenType::KW_SHORT => b"short",
            item49: ETokenType::KW_SIGNED => b"signed",
            item50: ETokenType::KW_SIZEOF => b"sizeof",
            item51: ETokenType::KW_STATIC => b"static",
            item52: ETokenType::KW_STATIC_ASSERT => b"static_assert",
            item53: ETokenType::KW_STATIC_CAST => b"static_cast",
            item54: ETokenType::KW_STRUCT => b"struct",
            item55: ETokenType::KW_SWITCH => b"switch",
            item56: ETokenType::KW_TEMPLATE => b"template",
            item57: ETokenType::KW_THIS => b"this",
            item58: ETokenType::KW_THREAD_LOCAL => b"thread_local",
            item59: ETokenType::KW_THROW => b"throw",
            item60: ETokenType::KW_TRUE => b"true",
            item61: ETokenType::KW_TRY => b"try",
            item62: ETokenType::KW_TYPEDEF => b"typedef",
            item63: ETokenType::KW_TYPEID => b"typeid",
            item64: ETokenType::KW_TYPENAME => b"typename",
            item65: ETokenType::KW_UNION => b"union",
            item66: ETokenType::KW_UNSIGNED => b"unsigned",
            item67: ETokenType::KW_USING => b"using",
            item68: ETokenType::KW_VIRTUAL => b"virtual",
            item69: ETokenType::KW_VOID => b"void",
            item70: ETokenType::KW_VOLATILE => b"volatile",
            item71: ETokenType::KW_WCHAR_T => b"wchar_t",
            item72: ETokenType::KW_WHILE => b"while",
            item73: ETokenType::OP_LBRACE => b"{",
            item74: ETokenType::OP_LBRACE => b"<%",
            item75: ETokenType::OP_RBRACE => b"}",
            item76: ETokenType::OP_RBRACE => b"%>",
            item77: ETokenType::OP_LSQUARE => b"[",
            item78: ETokenType::OP_LSQUARE => b"<:",
            item79: ETokenType::OP_RSQUARE => b"]",
            item80: ETokenType::OP_RSQUARE => b":>",
            item81: ETokenType::OP_LPAREN => b"(",
            item82: ETokenType::OP_RPAREN => b")",
            item83: ETokenType::OP_BOR => b"|",
            item84: ETokenType::OP_BOR => b"bitor",
            item85: ETokenType::OP_XOR => b"^",
            item86: ETokenType::OP_XOR => b"xor",
            item87: ETokenType::OP_COMPL => b"~",
            item88: ETokenType::OP_COMPL => b"compl",
            item89: ETokenType::OP_AMP => b"&",
            item90: ETokenType::OP_AMP => b"bitand",
            item91: ETokenType::OP_LNOT => b"!",
            item92: ETokenType::OP_LNOT => b"not",
            item93: ETokenType::OP_SEMICOLON => b";",
            item94: ETokenType::OP_COLON => b":",
            item95: ETokenType::OP_DOTS => b"...",
            item96: ETokenType::OP_QMARK => b"?",
            item97: ETokenType::OP_COLON2 => b"::",
            item98: ETokenType::OP_DOT => b".",
            item99: ETokenType::OP_DOTSTAR => b".*",
            item100: ETokenType::OP_PLUS => b"+",
            item101: ETokenType::OP_MINUS => b"-",
            item102: ETokenType::OP_STAR => b"*",
            item103: ETokenType::OP_DIV => b"/",
            item104: ETokenType::OP_MOD => b"%",
            item105: ETokenType::OP_ASS => b"=",
            item106: ETokenType::OP_LT => b"<",
            item107: ETokenType::OP_GT => b">",
            item108: ETokenType::OP_PLUSASS => b"+=",
            item109: ETokenType::OP_MINUSASS => b"-=",
            item110: ETokenType::OP_STARASS => b"*=",
            item111: ETokenType::OP_DIVASS => b"/=",
            item112: ETokenType::OP_MODASS => b"%=",
            item113: ETokenType::OP_XORASS => b"^=",
            item114: ETokenType::OP_XORASS => b"xor_eq",
            item115: ETokenType::OP_BANDASS => b"&=",
            item116: ETokenType::OP_BANDASS => b"and_eq",
            item117: ETokenType::OP_BORASS => b"|=",
            item118: ETokenType::OP_BORASS => b"or_eq",
            item119: ETokenType::OP_LSHIFT => b"<<",
            item120: ETokenType::OP_RSHIFT => b">>",
            item121: ETokenType::OP_RSHIFTASS => b">>=",
            item122: ETokenType::OP_LSHIFTASS => b"<<=",
            item123: ETokenType::OP_EQ => b"==",
            item124: ETokenType::OP_NE => b"!=",
            item125: ETokenType::OP_NE => b"not_eq",
            item126: ETokenType::OP_LE => b"<=",
            item127: ETokenType::OP_GE => b">=",
            item128: ETokenType::OP_LAND => b"&&",
            item129: ETokenType::OP_LAND => b"and",
            item130: ETokenType::OP_LOR => b"||",
            item131: ETokenType::OP_LOR => b"or",
            item132: ETokenType::OP_INC => b"++",
            item133: ETokenType::OP_DEC => b"--",
            item134: ETokenType::OP_COMMA => b",",
            item135: ETokenType::OP_ARROWSTAR => b"->*",
            item136: ETokenType::OP_ARROW => b"->",
        )
    }
    fn build_TokenTypeToStringMap(
        uncaught: bool,
    ) -> Result<OrderedMap<ETokenType, ByteString>, StringError> {
        spelling_map!(uncaught, OrderedMap,
            item0: ETokenType::KW_ALIGNAS => b"KW_ALIGNAS",
            item1: ETokenType::KW_ALIGNOF => b"KW_ALIGNOF",
            item2: ETokenType::KW_ASM => b"KW_ASM",
            item3: ETokenType::KW_AUTO => b"KW_AUTO",
            item4: ETokenType::KW_BOOL => b"KW_BOOL",
            item5: ETokenType::KW_BREAK => b"KW_BREAK",
            item6: ETokenType::KW_CASE => b"KW_CASE",
            item7: ETokenType::KW_CATCH => b"KW_CATCH",
            item8: ETokenType::KW_CHAR => b"KW_CHAR",
            item9: ETokenType::KW_CHAR16_T => b"KW_CHAR16_T",
            item10: ETokenType::KW_CHAR32_T => b"KW_CHAR32_T",
            item11: ETokenType::KW_CLASS => b"KW_CLASS",
            item12: ETokenType::KW_CONST => b"KW_CONST",
            item13: ETokenType::KW_CONSTEXPR => b"KW_CONSTEXPR",
            item14: ETokenType::KW_CONST_CAST => b"KW_CONST_CAST",
            item15: ETokenType::KW_CONTINUE => b"KW_CONTINUE",
            item16: ETokenType::KW_DECLTYPE => b"KW_DECLTYPE",
            item17: ETokenType::KW_DEFAULT => b"KW_DEFAULT",
            item18: ETokenType::KW_DELETE => b"KW_DELETE",
            item19: ETokenType::KW_DO => b"KW_DO",
            item20: ETokenType::KW_DOUBLE => b"KW_DOUBLE",
            item21: ETokenType::KW_DYNAMIC_CAST => b"KW_DYNAMIC_CAST",
            item22: ETokenType::KW_ELSE => b"KW_ELSE",
            item23: ETokenType::KW_ENUM => b"KW_ENUM",
            item24: ETokenType::KW_EXPLICIT => b"KW_EXPLICIT",
            item25: ETokenType::KW_EXPORT => b"KW_EXPORT",
            item26: ETokenType::KW_EXTERN => b"KW_EXTERN",
            item27: ETokenType::KW_FALSE => b"KW_FALSE",
            item28: ETokenType::KW_FLOAT => b"KW_FLOAT",
            item29: ETokenType::KW_FOR => b"KW_FOR",
            item30: ETokenType::KW_FRIEND => b"KW_FRIEND",
            item31: ETokenType::KW_GOTO => b"KW_GOTO",
            item32: ETokenType::KW_IF => b"KW_IF",
            item33: ETokenType::KW_INLINE => b"KW_INLINE",
            item34: ETokenType::KW_INT => b"KW_INT",
            item35: ETokenType::KW_LONG => b"KW_LONG",
            item36: ETokenType::KW_MUTABLE => b"KW_MUTABLE",
            item37: ETokenType::KW_NAMESPACE => b"KW_NAMESPACE",
            item38: ETokenType::KW_NEW => b"KW_NEW",
            item39: ETokenType::KW_NOEXCEPT => b"KW_NOEXCEPT",
            item40: ETokenType::KW_NULLPTR => b"KW_NULLPTR",
            item41: ETokenType::KW_OPERATOR => b"KW_OPERATOR",
            item42: ETokenType::KW_PRIVATE => b"KW_PRIVATE",
            item43: ETokenType::KW_PROTECTED => b"KW_PROTECTED",
            item44: ETokenType::KW_PUBLIC => b"KW_PUBLIC",
            item45: ETokenType::KW_REGISTER => b"KW_REGISTER",
            item46: ETokenType::KW_REINTERPET_CAST => b"KW_REINTERPET_CAST",
            item47: ETokenType::KW_RETURN => b"KW_RETURN",
            item48: ETokenType::KW_SHORT => b"KW_SHORT",
            item49: ETokenType::KW_SIGNED => b"KW_SIGNED",
            item50: ETokenType::KW_SIZEOF => b"KW_SIZEOF",
            item51: ETokenType::KW_STATIC => b"KW_STATIC",
            item52: ETokenType::KW_STATIC_ASSERT => b"KW_STATIC_ASSERT",
            item53: ETokenType::KW_STATIC_CAST => b"KW_STATIC_CAST",
            item54: ETokenType::KW_STRUCT => b"KW_STRUCT",
            item55: ETokenType::KW_SWITCH => b"KW_SWITCH",
            item56: ETokenType::KW_TEMPLATE => b"KW_TEMPLATE",
            item57: ETokenType::KW_THIS => b"KW_THIS",
            item58: ETokenType::KW_THREAD_LOCAL => b"KW_THREAD_LOCAL",
            item59: ETokenType::KW_THROW => b"KW_THROW",
            item60: ETokenType::KW_TRUE => b"KW_TRUE",
            item61: ETokenType::KW_TRY => b"KW_TRY",
            item62: ETokenType::KW_TYPEDEF => b"KW_TYPEDEF",
            item63: ETokenType::KW_TYPEID => b"KW_TYPEID",
            item64: ETokenType::KW_TYPENAME => b"KW_TYPENAME",
            item65: ETokenType::KW_UNION => b"KW_UNION",
            item66: ETokenType::KW_UNSIGNED => b"KW_UNSIGNED",
            item67: ETokenType::KW_USING => b"KW_USING",
            item68: ETokenType::KW_VIRTUAL => b"KW_VIRTUAL",
            item69: ETokenType::KW_VOID => b"KW_VOID",
            item70: ETokenType::KW_VOLATILE => b"KW_VOLATILE",
            item71: ETokenType::KW_WCHAR_T => b"KW_WCHAR_T",
            item72: ETokenType::KW_WHILE => b"KW_WHILE",
            item73: ETokenType::OP_LBRACE => b"OP_LBRACE",
            item74: ETokenType::OP_RBRACE => b"OP_RBRACE",
            item75: ETokenType::OP_LSQUARE => b"OP_LSQUARE",
            item76: ETokenType::OP_RSQUARE => b"OP_RSQUARE",
            item77: ETokenType::OP_LPAREN => b"OP_LPAREN",
            item78: ETokenType::OP_RPAREN => b"OP_RPAREN",
            item79: ETokenType::OP_BOR => b"OP_BOR",
            item80: ETokenType::OP_XOR => b"OP_XOR",
            item81: ETokenType::OP_COMPL => b"OP_COMPL",
            item82: ETokenType::OP_AMP => b"OP_AMP",
            item83: ETokenType::OP_LNOT => b"OP_LNOT",
            item84: ETokenType::OP_SEMICOLON => b"OP_SEMICOLON",
            item85: ETokenType::OP_COLON => b"OP_COLON",
            item86: ETokenType::OP_DOTS => b"OP_DOTS",
            item87: ETokenType::OP_QMARK => b"OP_QMARK",
            item88: ETokenType::OP_COLON2 => b"OP_COLON2",
            item89: ETokenType::OP_DOT => b"OP_DOT",
            item90: ETokenType::OP_DOTSTAR => b"OP_DOTSTAR",
            item91: ETokenType::OP_PLUS => b"OP_PLUS",
            item92: ETokenType::OP_MINUS => b"OP_MINUS",
            item93: ETokenType::OP_STAR => b"OP_STAR",
            item94: ETokenType::OP_DIV => b"OP_DIV",
            item95: ETokenType::OP_MOD => b"OP_MOD",
            item96: ETokenType::OP_ASS => b"OP_ASS",
            item97: ETokenType::OP_LT => b"OP_LT",
            item98: ETokenType::OP_GT => b"OP_GT",
            item99: ETokenType::OP_PLUSASS => b"OP_PLUSASS",
            item100: ETokenType::OP_MINUSASS => b"OP_MINUSASS",
            item101: ETokenType::OP_STARASS => b"OP_STARASS",
            item102: ETokenType::OP_DIVASS => b"OP_DIVASS",
            item103: ETokenType::OP_MODASS => b"OP_MODASS",
            item104: ETokenType::OP_XORASS => b"OP_XORASS",
            item105: ETokenType::OP_BANDASS => b"OP_BANDASS",
            item106: ETokenType::OP_BORASS => b"OP_BORASS",
            item107: ETokenType::OP_LSHIFT => b"OP_LSHIFT",
            item108: ETokenType::OP_RSHIFT => b"OP_RSHIFT",
            item109: ETokenType::OP_RSHIFTASS => b"OP_RSHIFTASS",
            item110: ETokenType::OP_LSHIFTASS => b"OP_LSHIFTASS",
            item111: ETokenType::OP_EQ => b"OP_EQ",
            item112: ETokenType::OP_NE => b"OP_NE",
            item113: ETokenType::OP_LE => b"OP_LE",
            item114: ETokenType::OP_GE => b"OP_GE",
            item115: ETokenType::OP_LAND => b"OP_LAND",
            item116: ETokenType::OP_LOR => b"OP_LOR",
            item117: ETokenType::OP_INC => b"OP_INC",
            item118: ETokenType::OP_DEC => b"OP_DEC",
            item119: ETokenType::OP_COMMA => b"OP_COMMA",
            item120: ETokenType::OP_ARROWSTAR => b"OP_ARROWSTAR",
            item121: ETokenType::OP_ARROW => b"OP_ARROW",
        )
    }
    pub fn new() -> Result<Self, StringError> {
        Self::build(false)
    }
    pub fn initialize() -> Self {
        Self::build(true).unwrap()
    }
    fn build(uncaught: bool) -> Result<Self, StringError> {
        let FundamentalTypeToStringMap = Self::build_FundamentalTypeToStringMap(uncaught)?;
        let StringToTokenTypeMap = Self::build_StringToTokenTypeMap(uncaught)?;
        let TokenTypeToStringMap = Self::build_TokenTypeToStringMap(uncaught)?;
        Ok(Self {
            TokenTypeToStringMap,
            StringToTokenTypeMap,
            FundamentalTypeToStringMap,
        })
    }
}

pub fn ValueToHexChar(c: i32) -> Result<u8, ToolFailure> {
    Ok(match c {
        0 => b'0',
        1 => b'1',
        2 => b'2',
        3 => b'3',
        4 => b'4',
        5 => b'5',
        6 => b'6',
        7 => b'7',
        8 => b'8',
        9 => b'9',
        10 => b'A',
        11 => b'B',
        12 => b'C',
        13 => b'D',
        14 => b'E',
        15 => b'F',
        _ => {
            return Err(ToolFailure::Logic(RuntimeError::new(
                b"ValueToHexChar of nonhex value",
            )?));
        }
    })
}
pub fn HexDump(data: &[u8]) -> Result<ByteString, ToolFailure> {
    let nbytes = data.len();
    let mut s = ByteString::from_count(nbytes.wrapping_mul(2), b'?')?;
    for (i, data_byte) in data[..nbytes].iter().enumerate() {
        s.as_mut_bytes()[2 * i] = ValueToHexChar(((*data_byte & 0xf0) >> 4) as i32)?;
        s.as_mut_bytes()[2 * i + 1] = ValueToHexChar((*data_byte & 0x0f) as i32)?;
    }
    Ok(s)
}
pub struct DebugPostTokenOutputStream<'a> {
    pub globals: &'a Globals,
    pub cout: &'a mut dyn OutputStream,
}
impl DebugPostTokenOutputStream<'_> {
    pub fn emit_invalid(&mut self, source: &[u8]) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"invalid ");
        self.cout.insert_bytes(source);
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_simple(
        &mut self,
        source: &[u8],
        token_type: ETokenType,
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"simple ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        let value = self
            .globals
            .TokenTypeToStringMap
            .find_ref(&token_type)
            .ok_or_else(|| RuntimeError::new(b"map::at"))
            .map_err(|e| match e {
                Ok(e) => ToolFailure::OutOfRange(e),
                Err(e) => ToolFailure::Allocation(e),
            })?;
        self.cout.insert_bytes(value.as_bytes());
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_identifier(&mut self, source: &[u8]) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"identifier ");
        self.cout.insert_bytes(source);
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_literal(
        &mut self,
        source: &[u8],
        r#type: EFundamentalType,
        data: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        let value = self
            .globals
            .FundamentalTypeToStringMap
            .find_ref(&r#type)
            .ok_or_else(|| RuntimeError::new(b"map::at"))
            .map_err(|e| match e {
                Ok(e) => ToolFailure::OutOfRange(e),
                Err(e) => ToolFailure::Allocation(e),
            })?;
        self.cout.insert_bytes(value.as_bytes());
        self.cout.insert_bytes(b" ");
        let dump = HexDump(data)?;
        self.cout.insert_bytes(dump.as_bytes());
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_literal_array(
        &mut self,
        source: &[u8],
        num_elements: usize,
        r#type: EFundamentalType,
        data: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" array of ");
        self.cout.insert_size(num_elements);
        self.cout.insert_bytes(b" ");
        let value = self
            .globals
            .FundamentalTypeToStringMap
            .find_ref(&r#type)
            .ok_or_else(|| RuntimeError::new(b"map::at"))
            .map_err(|e| match e {
                Ok(e) => ToolFailure::OutOfRange(e),
                Err(e) => ToolFailure::Allocation(e),
            })?;
        self.cout.insert_bytes(value.as_bytes());
        self.cout.insert_bytes(b" ");
        let dump = HexDump(data)?;
        self.cout.insert_bytes(dump.as_bytes());
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_user_defined_literal_character(
        &mut self,
        source: &[u8],
        ud_suffix: &[u8],
        r#type: EFundamentalType,
        data: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"user-defined-literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        self.cout.insert_bytes(ud_suffix);
        self.cout.insert_bytes(b" character ");
        let value = self
            .globals
            .FundamentalTypeToStringMap
            .find_ref(&r#type)
            .ok_or_else(|| RuntimeError::new(b"map::at"))
            .map_err(|e| match e {
                Ok(e) => ToolFailure::OutOfRange(e),
                Err(e) => ToolFailure::Allocation(e),
            })?;
        self.cout.insert_bytes(value.as_bytes());
        self.cout.insert_bytes(b" ");
        let dump = HexDump(data)?;
        self.cout.insert_bytes(dump.as_bytes());
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_user_defined_literal_string_array(
        &mut self,
        source: &[u8],
        ud_suffix: &[u8],
        num_elements: usize,
        r#type: EFundamentalType,
        data: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"user-defined-literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        self.cout.insert_bytes(ud_suffix);
        self.cout.insert_bytes(b" string array of ");
        self.cout.insert_size(num_elements);
        self.cout.insert_bytes(b" ");
        let value = self
            .globals
            .FundamentalTypeToStringMap
            .find_ref(&r#type)
            .ok_or_else(|| RuntimeError::new(b"map::at"))
            .map_err(|e| match e {
                Ok(e) => ToolFailure::OutOfRange(e),
                Err(e) => ToolFailure::Allocation(e),
            })?;
        self.cout.insert_bytes(value.as_bytes());
        self.cout.insert_bytes(b" ");
        let dump = HexDump(data)?;
        self.cout.insert_bytes(dump.as_bytes());
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_user_defined_literal_integer(
        &mut self,
        source: &[u8],
        ud_suffix: &[u8],
        prefix: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"user-defined-literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        self.cout.insert_bytes(ud_suffix);
        self.cout.insert_bytes(b" integer ");
        self.cout.insert_bytes(prefix);
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_user_defined_literal_floating(
        &mut self,
        source: &[u8],
        ud_suffix: &[u8],
        prefix: &[u8],
    ) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"user-defined-literal ");
        self.cout.insert_bytes(source);
        self.cout.insert_bytes(b" ");
        self.cout.insert_bytes(ud_suffix);
        self.cout.insert_bytes(b" floating ");
        self.cout.insert_bytes(prefix);
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
    pub fn emit_eof(&mut self) -> Result<(), ToolFailure> {
        self.cout.insert_bytes(b"eof");
        self.cout.insert_char(b'\n');
        self.cout.flush();
        Ok(())
    }
}
// istringstream owns its copied string until extraction completes. Rust
// represents an indeterminate C++ local explicitly rather than reading it.
pub fn PA2Decode_float(s: &[u8]) -> Result<Option<f32>, StringError> {
    let mut iss = crate::compat::float_input::FloatInput::new(s)?;
    Ok(iss.extract_float())
}
pub fn PA2Decode_double(s: &[u8]) -> Result<Option<f64>, StringError> {
    let mut iss = crate::compat::float_input::FloatInput::new(s)?;
    Ok(iss.extract_double())
}
pub fn PA2Decode_long_double(
    s: &[u8],
) -> Result<Option<crate::compat::long_double::LongDouble>, StringError> {
    let mut iss = crate::compat::float_input::FloatInput::new(s)?;
    Ok(iss.extract_long_double())
}

pub fn HasBatchStdinArg(argv: &Arguments<'_>) -> Result<bool, StringError> {
    for i in 1..argv.len() {
        if ByteString::from_bytes(argv.get(i).to_bytes())?.as_bytes() == b"--batch-stdin" {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn RunNotImplementedBatchMode(cin: &mut StandardInput, cout: &mut dyn OutputStream) -> i32 {
    let mut line = ByteString::new();
    while cin.getline(&mut line, cout) {
        cout.insert_bytes(b"EXIT_NOT_IMPLEMENTED");
        cout.insert_char(b'\n');
        cout.flush();
    }
    0
}

pub fn main(
    _globals: &Globals,
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result: Result<i32, ToolFailure> = (|| {
        if HasBatchStdinArg(argv)? {
            return Ok(RunNotImplementedBatchMode(cin, cout));
        }
        let output = DebugPostTokenOutputStream {
            globals: _globals,
            cout,
        };
        let _ = output;
        Err(ToolFailure::NotImplemented(NotImplementedException::new()?))
    })();
    match result {
        Ok(status) => status,
        Err(error) => {
            let status = if matches!(error, ToolFailure::NotImplemented(_)) {
                CPPGM_EXIT_NOT_IMPLEMENTED
            } else {
                1
            };
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, error.what().to_bytes());
            cerr.endl(cout);
            status
        }
    }
}

#[derive(Debug)]
pub enum ToolFailure {
    NotImplemented(NotImplementedException),
    Allocation(BadAlloc),
    Length(RuntimeError),
    Logic(RuntimeError),
    OutOfRange(RuntimeError),
}
impl From<BadAlloc> for ToolFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for ToolFailure {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            StringError::Length(error) => Self::Length(error),
        }
    }
}
impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::NotImplemented(error) => error.logic_error.what(),
            Self::Allocation(_) => c"std::bad_alloc",
            Self::Length(error) | Self::Logic(error) | Self::OutOfRange(error) => error.what(),
        }
    }
}
