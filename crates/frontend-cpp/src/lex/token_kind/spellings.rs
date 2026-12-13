//! Translation of dev/src/lex/token_kind.cpp.
// Spelling table adapted from CPPGM PA2; (C) 2013 CPPGM Foundation. See NOTICE.

use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use std::ffi::CStr;
use std::sync::OnceLock;

const kTokenKindNames: &[&CStr] = &[
    c"KW_ALIGNAS",
    c"KW_ALIGNOF",
    c"KW_ASM",
    c"KW_AUTO",
    c"KW_BOOL",
    c"KW_BREAK",
    c"KW_CASE",
    c"KW_CATCH",
    c"KW_CHAR",
    c"KW_CHAR8_T",
    c"KW_CHAR16_T",
    c"KW_CHAR32_T",
    c"KW_CLASS",
    c"KW_CONST",
    c"KW_CONSTEXPR",
    c"KW_CONST_CAST",
    c"KW_CONTINUE",
    c"KW_DECLTYPE",
    c"KW_DEFAULT",
    c"KW_DELETE",
    c"KW_DO",
    c"KW_DOUBLE",
    c"KW_DYNAMIC_CAST",
    c"KW_ELSE",
    c"KW_ENUM",
    c"KW_EXPLICIT",
    c"KW_EXPORT",
    c"KW_EXTERN",
    c"KW_FALSE",
    c"KW_FLOAT",
    c"KW_FOR",
    c"KW_FRIEND",
    c"KW_GOTO",
    c"KW_IF",
    c"KW_INLINE",
    c"KW_INT",
    c"KW_LONG",
    c"KW_MUTABLE",
    c"KW_NAMESPACE",
    c"KW_NEW",
    c"KW_NOEXCEPT",
    c"KW_NULLPTR",
    c"KW_OPERATOR",
    c"KW_PRIVATE",
    c"KW_PROTECTED",
    c"KW_PUBLIC",
    c"KW_REGISTER",
    c"KW_REINTERPET_CAST",
    c"KW_RETURN",
    c"KW_SHORT",
    c"KW_SIGNED",
    c"KW_SIZEOF",
    c"KW_STATIC",
    c"KW_STATIC_ASSERT",
    c"KW_STATIC_CAST",
    c"KW_STRUCT",
    c"KW_SWITCH",
    c"KW_TEMPLATE",
    c"KW_THIS",
    c"KW_THREAD_LOCAL",
    c"KW_THROW",
    c"KW_TRUE",
    c"KW_TRY",
    c"KW_TYPEDEF",
    c"KW_TYPEID",
    c"KW_TYPENAME",
    c"KW_UNION",
    c"KW_UNSIGNED",
    c"KW_USING",
    c"KW_VIRTUAL",
    c"KW_VOID",
    c"KW_VOLATILE",
    c"KW_WCHAR_T",
    c"KW_WHILE",
    c"OP_LBRACE",
    c"OP_RBRACE",
    c"OP_LSQUARE",
    c"OP_RSQUARE",
    c"OP_LPAREN",
    c"OP_RPAREN",
    c"OP_BOR",
    c"OP_XOR",
    c"OP_COMPL",
    c"OP_AMP",
    c"OP_LNOT",
    c"OP_SEMICOLON",
    c"OP_COLON",
    c"OP_DOTS",
    c"OP_QMARK",
    c"OP_COLON2",
    c"OP_DOT",
    c"OP_DOTSTAR",
    c"OP_PLUS",
    c"OP_MINUS",
    c"OP_STAR",
    c"OP_DIV",
    c"OP_MOD",
    c"OP_ASS",
    c"OP_LT",
    c"OP_GT",
    c"OP_PLUSASS",
    c"OP_MINUSASS",
    c"OP_STARASS",
    c"OP_DIVASS",
    c"OP_MODASS",
    c"OP_XORASS",
    c"OP_BANDASS",
    c"OP_BORASS",
    c"OP_LSHIFT",
    c"OP_RSHIFT",
    c"OP_RSHIFTASS",
    c"OP_LSHIFTASS",
    c"OP_EQ",
    c"OP_NE",
    c"OP_LE",
    c"OP_GE",
    c"OP_LAND",
    c"OP_LOR",
    c"OP_INC",
    c"OP_DEC",
    c"OP_COMMA",
    c"OP_ARROWSTAR",
    c"OP_ARROW",
    c"KW_REQUIRES",
    c"KW_CONCEPT",
    c"KW_CONSTEVAL",
    c"KW_CONSTINIT",
    c"KW_CO_AWAIT",
    c"KW_CO_RETURN",
    c"KW_CO_YIELD",
    c"OP_SPACESHIP",
    c"KW_RESTRICT",
    c"KW_TYPEOF",
    c"KW_TYPEOF_UNQUAL",
];

struct SimpleSpelling {
    text: &'static CStr,
    kind: TokenKind,
}

const kSimpleSpellings: &[SimpleSpelling] = &[
    SimpleSpelling {
        text: c"alignas",
        kind: TokenKind::KW_ALIGNAS,
    },
    SimpleSpelling {
        text: c"alignof",
        kind: TokenKind::KW_ALIGNOF,
    },
    SimpleSpelling {
        text: c"asm",
        kind: TokenKind::KW_ASM,
    },
    SimpleSpelling {
        text: c"auto",
        kind: TokenKind::KW_AUTO,
    },
    SimpleSpelling {
        text: c"bool",
        kind: TokenKind::KW_BOOL,
    },
    SimpleSpelling {
        text: c"break",
        kind: TokenKind::KW_BREAK,
    },
    SimpleSpelling {
        text: c"case",
        kind: TokenKind::KW_CASE,
    },
    SimpleSpelling {
        text: c"catch",
        kind: TokenKind::KW_CATCH,
    },
    SimpleSpelling {
        text: c"char",
        kind: TokenKind::KW_CHAR,
    },
    SimpleSpelling {
        text: c"char16_t",
        kind: TokenKind::KW_CHAR16_T,
    },
    SimpleSpelling {
        text: c"char8_t",
        kind: TokenKind::KW_CHAR8_T,
    },
    SimpleSpelling {
        text: c"char32_t",
        kind: TokenKind::KW_CHAR32_T,
    },
    SimpleSpelling {
        text: c"class",
        kind: TokenKind::KW_CLASS,
    },
    SimpleSpelling {
        text: c"const",
        kind: TokenKind::KW_CONST,
    },
    SimpleSpelling {
        text: c"constexpr",
        kind: TokenKind::KW_CONSTEXPR,
    },
    SimpleSpelling {
        text: c"const_cast",
        kind: TokenKind::KW_CONST_CAST,
    },
    SimpleSpelling {
        text: c"continue",
        kind: TokenKind::KW_CONTINUE,
    },
    SimpleSpelling {
        text: c"decltype",
        kind: TokenKind::KW_DECLTYPE,
    },
    SimpleSpelling {
        text: c"default",
        kind: TokenKind::KW_DEFAULT,
    },
    SimpleSpelling {
        text: c"delete",
        kind: TokenKind::KW_DELETE,
    },
    SimpleSpelling {
        text: c"do",
        kind: TokenKind::KW_DO,
    },
    SimpleSpelling {
        text: c"double",
        kind: TokenKind::KW_DOUBLE,
    },
    SimpleSpelling {
        text: c"dynamic_cast",
        kind: TokenKind::KW_DYNAMIC_CAST,
    },
    SimpleSpelling {
        text: c"else",
        kind: TokenKind::KW_ELSE,
    },
    SimpleSpelling {
        text: c"enum",
        kind: TokenKind::KW_ENUM,
    },
    SimpleSpelling {
        text: c"explicit",
        kind: TokenKind::KW_EXPLICIT,
    },
    SimpleSpelling {
        text: c"export",
        kind: TokenKind::KW_EXPORT,
    },
    SimpleSpelling {
        text: c"extern",
        kind: TokenKind::KW_EXTERN,
    },
    SimpleSpelling {
        text: c"false",
        kind: TokenKind::KW_FALSE,
    },
    SimpleSpelling {
        text: c"float",
        kind: TokenKind::KW_FLOAT,
    },
    SimpleSpelling {
        text: c"for",
        kind: TokenKind::KW_FOR,
    },
    SimpleSpelling {
        text: c"friend",
        kind: TokenKind::KW_FRIEND,
    },
    SimpleSpelling {
        text: c"goto",
        kind: TokenKind::KW_GOTO,
    },
    SimpleSpelling {
        text: c"if",
        kind: TokenKind::KW_IF,
    },
    SimpleSpelling {
        text: c"inline",
        kind: TokenKind::KW_INLINE,
    },
    SimpleSpelling {
        text: c"int",
        kind: TokenKind::KW_INT,
    },
    SimpleSpelling {
        text: c"long",
        kind: TokenKind::KW_LONG,
    },
    SimpleSpelling {
        text: c"mutable",
        kind: TokenKind::KW_MUTABLE,
    },
    SimpleSpelling {
        text: c"namespace",
        kind: TokenKind::KW_NAMESPACE,
    },
    SimpleSpelling {
        text: c"new",
        kind: TokenKind::KW_NEW,
    },
    SimpleSpelling {
        text: c"noexcept",
        kind: TokenKind::KW_NOEXCEPT,
    },
    SimpleSpelling {
        text: c"nullptr",
        kind: TokenKind::KW_NULLPTR,
    },
    SimpleSpelling {
        text: c"operator",
        kind: TokenKind::KW_OPERATOR,
    },
    SimpleSpelling {
        text: c"private",
        kind: TokenKind::KW_PRIVATE,
    },
    SimpleSpelling {
        text: c"protected",
        kind: TokenKind::KW_PROTECTED,
    },
    SimpleSpelling {
        text: c"public",
        kind: TokenKind::KW_PUBLIC,
    },
    SimpleSpelling {
        text: c"register",
        kind: TokenKind::KW_REGISTER,
    },
    SimpleSpelling {
        text: c"reinterpret_cast",
        kind: TokenKind::KW_REINTERPET_CAST,
    },
    SimpleSpelling {
        text: c"return",
        kind: TokenKind::KW_RETURN,
    },
    SimpleSpelling {
        text: c"short",
        kind: TokenKind::KW_SHORT,
    },
    SimpleSpelling {
        text: c"signed",
        kind: TokenKind::KW_SIGNED,
    },
    SimpleSpelling {
        text: c"sizeof",
        kind: TokenKind::KW_SIZEOF,
    },
    SimpleSpelling {
        text: c"static",
        kind: TokenKind::KW_STATIC,
    },
    SimpleSpelling {
        text: c"static_assert",
        kind: TokenKind::KW_STATIC_ASSERT,
    },
    SimpleSpelling {
        text: c"static_cast",
        kind: TokenKind::KW_STATIC_CAST,
    },
    SimpleSpelling {
        text: c"struct",
        kind: TokenKind::KW_STRUCT,
    },
    SimpleSpelling {
        text: c"switch",
        kind: TokenKind::KW_SWITCH,
    },
    SimpleSpelling {
        text: c"template",
        kind: TokenKind::KW_TEMPLATE,
    },
    SimpleSpelling {
        text: c"this",
        kind: TokenKind::KW_THIS,
    },
    SimpleSpelling {
        text: c"thread_local",
        kind: TokenKind::KW_THREAD_LOCAL,
    },
    SimpleSpelling {
        text: c"throw",
        kind: TokenKind::KW_THROW,
    },
    SimpleSpelling {
        text: c"true",
        kind: TokenKind::KW_TRUE,
    },
    SimpleSpelling {
        text: c"try",
        kind: TokenKind::KW_TRY,
    },
    SimpleSpelling {
        text: c"typedef",
        kind: TokenKind::KW_TYPEDEF,
    },
    SimpleSpelling {
        text: c"typeid",
        kind: TokenKind::KW_TYPEID,
    },
    SimpleSpelling {
        text: c"typename",
        kind: TokenKind::KW_TYPENAME,
    },
    SimpleSpelling {
        text: c"union",
        kind: TokenKind::KW_UNION,
    },
    SimpleSpelling {
        text: c"unsigned",
        kind: TokenKind::KW_UNSIGNED,
    },
    SimpleSpelling {
        text: c"using",
        kind: TokenKind::KW_USING,
    },
    SimpleSpelling {
        text: c"virtual",
        kind: TokenKind::KW_VIRTUAL,
    },
    SimpleSpelling {
        text: c"void",
        kind: TokenKind::KW_VOID,
    },
    SimpleSpelling {
        text: c"volatile",
        kind: TokenKind::KW_VOLATILE,
    },
    SimpleSpelling {
        text: c"wchar_t",
        kind: TokenKind::KW_WCHAR_T,
    },
    SimpleSpelling {
        text: c"while",
        kind: TokenKind::KW_WHILE,
    },
    SimpleSpelling {
        text: c"{",
        kind: TokenKind::OP_LBRACE,
    },
    SimpleSpelling {
        text: c"<%",
        kind: TokenKind::OP_LBRACE,
    },
    SimpleSpelling {
        text: c"}",
        kind: TokenKind::OP_RBRACE,
    },
    SimpleSpelling {
        text: c"%>",
        kind: TokenKind::OP_RBRACE,
    },
    SimpleSpelling {
        text: c"[",
        kind: TokenKind::OP_LSQUARE,
    },
    SimpleSpelling {
        text: c"<:",
        kind: TokenKind::OP_LSQUARE,
    },
    SimpleSpelling {
        text: c"]",
        kind: TokenKind::OP_RSQUARE,
    },
    SimpleSpelling {
        text: c":>",
        kind: TokenKind::OP_RSQUARE,
    },
    SimpleSpelling {
        text: c"(",
        kind: TokenKind::OP_LPAREN,
    },
    SimpleSpelling {
        text: c")",
        kind: TokenKind::OP_RPAREN,
    },
    SimpleSpelling {
        text: c"|",
        kind: TokenKind::OP_BOR,
    },
    SimpleSpelling {
        text: c"bitor",
        kind: TokenKind::OP_BOR,
    },
    SimpleSpelling {
        text: c"^",
        kind: TokenKind::OP_XOR,
    },
    SimpleSpelling {
        text: c"xor",
        kind: TokenKind::OP_XOR,
    },
    SimpleSpelling {
        text: c"~",
        kind: TokenKind::OP_COMPL,
    },
    SimpleSpelling {
        text: c"compl",
        kind: TokenKind::OP_COMPL,
    },
    SimpleSpelling {
        text: c"&",
        kind: TokenKind::OP_AMP,
    },
    SimpleSpelling {
        text: c"bitand",
        kind: TokenKind::OP_AMP,
    },
    SimpleSpelling {
        text: c"!",
        kind: TokenKind::OP_LNOT,
    },
    SimpleSpelling {
        text: c"not",
        kind: TokenKind::OP_LNOT,
    },
    SimpleSpelling {
        text: c";",
        kind: TokenKind::OP_SEMICOLON,
    },
    SimpleSpelling {
        text: c":",
        kind: TokenKind::OP_COLON,
    },
    SimpleSpelling {
        text: c"...",
        kind: TokenKind::OP_DOTS,
    },
    SimpleSpelling {
        text: c"?",
        kind: TokenKind::OP_QMARK,
    },
    SimpleSpelling {
        text: c"::",
        kind: TokenKind::OP_COLON2,
    },
    SimpleSpelling {
        text: c".",
        kind: TokenKind::OP_DOT,
    },
    SimpleSpelling {
        text: c".*",
        kind: TokenKind::OP_DOTSTAR,
    },
    SimpleSpelling {
        text: c"+",
        kind: TokenKind::OP_PLUS,
    },
    SimpleSpelling {
        text: c"-",
        kind: TokenKind::OP_MINUS,
    },
    SimpleSpelling {
        text: c"*",
        kind: TokenKind::OP_STAR,
    },
    SimpleSpelling {
        text: c"/",
        kind: TokenKind::OP_DIV,
    },
    SimpleSpelling {
        text: c"%",
        kind: TokenKind::OP_MOD,
    },
    SimpleSpelling {
        text: c"=",
        kind: TokenKind::OP_ASS,
    },
    SimpleSpelling {
        text: c"<",
        kind: TokenKind::OP_LT,
    },
    SimpleSpelling {
        text: c">",
        kind: TokenKind::OP_GT,
    },
    SimpleSpelling {
        text: c"+=",
        kind: TokenKind::OP_PLUSASS,
    },
    SimpleSpelling {
        text: c"-=",
        kind: TokenKind::OP_MINUSASS,
    },
    SimpleSpelling {
        text: c"*=",
        kind: TokenKind::OP_STARASS,
    },
    SimpleSpelling {
        text: c"/=",
        kind: TokenKind::OP_DIVASS,
    },
    SimpleSpelling {
        text: c"%=",
        kind: TokenKind::OP_MODASS,
    },
    SimpleSpelling {
        text: c"^=",
        kind: TokenKind::OP_XORASS,
    },
    SimpleSpelling {
        text: c"xor_eq",
        kind: TokenKind::OP_XORASS,
    },
    SimpleSpelling {
        text: c"&=",
        kind: TokenKind::OP_BANDASS,
    },
    SimpleSpelling {
        text: c"and_eq",
        kind: TokenKind::OP_BANDASS,
    },
    SimpleSpelling {
        text: c"|=",
        kind: TokenKind::OP_BORASS,
    },
    SimpleSpelling {
        text: c"or_eq",
        kind: TokenKind::OP_BORASS,
    },
    SimpleSpelling {
        text: c"<<",
        kind: TokenKind::OP_LSHIFT,
    },
    SimpleSpelling {
        text: c">>",
        kind: TokenKind::OP_RSHIFT,
    },
    SimpleSpelling {
        text: c">>=",
        kind: TokenKind::OP_RSHIFTASS,
    },
    SimpleSpelling {
        text: c"<<=",
        kind: TokenKind::OP_LSHIFTASS,
    },
    SimpleSpelling {
        text: c"==",
        kind: TokenKind::OP_EQ,
    },
    SimpleSpelling {
        text: c"!=",
        kind: TokenKind::OP_NE,
    },
    SimpleSpelling {
        text: c"not_eq",
        kind: TokenKind::OP_NE,
    },
    SimpleSpelling {
        text: c"<=",
        kind: TokenKind::OP_LE,
    },
    SimpleSpelling {
        text: c">=",
        kind: TokenKind::OP_GE,
    },
    SimpleSpelling {
        text: c"&&",
        kind: TokenKind::OP_LAND,
    },
    SimpleSpelling {
        text: c"and",
        kind: TokenKind::OP_LAND,
    },
    SimpleSpelling {
        text: c"||",
        kind: TokenKind::OP_LOR,
    },
    SimpleSpelling {
        text: c"or",
        kind: TokenKind::OP_LOR,
    },
    SimpleSpelling {
        text: c"++",
        kind: TokenKind::OP_INC,
    },
    SimpleSpelling {
        text: c"--",
        kind: TokenKind::OP_DEC,
    },
    SimpleSpelling {
        text: c",",
        kind: TokenKind::OP_COMMA,
    },
    SimpleSpelling {
        text: c"->*",
        kind: TokenKind::OP_ARROWSTAR,
    },
    SimpleSpelling {
        text: c"->",
        kind: TokenKind::OP_ARROW,
    },
    SimpleSpelling {
        text: c"requires",
        kind: TokenKind::KW_REQUIRES,
    },
    SimpleSpelling {
        text: c"concept",
        kind: TokenKind::KW_CONCEPT,
    },
    SimpleSpelling {
        text: c"consteval",
        kind: TokenKind::KW_CONSTEVAL,
    },
    SimpleSpelling {
        text: c"constinit",
        kind: TokenKind::KW_CONSTINIT,
    },
    SimpleSpelling {
        text: c"co_await",
        kind: TokenKind::KW_CO_AWAIT,
    },
    SimpleSpelling {
        text: c"co_return",
        kind: TokenKind::KW_CO_RETURN,
    },
    SimpleSpelling {
        text: c"co_yield",
        kind: TokenKind::KW_CO_YIELD,
    },
    SimpleSpelling {
        text: c"<=>",
        kind: TokenKind::OP_SPACESHIP,
    },
];

const kMaxSimpleSpellingLength: u32 = 16;

fn HashSpelling(spelling: &[u8], length: u32) -> u32 {
    let mut hash = 2166136261u32;
    for i in 0..length {
        hash = (hash ^ spelling[i as usize] as u32).wrapping_mul(16777619);
    }
    hash
}

const kSimpleSpellingCount: u32 = kSimpleSpellings.len() as u32;
const kSlots: u32 = 512;
const kMask: u32 = kSlots - 1;
const kEmpty: u8 = 0xFF;

#[derive(Clone, Copy)]
struct Slot {
    entry: u8,
    // None represents the source's uninitialized length of an empty slot.
    length: Option<u8>,
}

struct SimpleSpellingIndex {
    slots_: [Slot; kSlots as usize],
}

impl SimpleSpellingIndex {
    fn new() -> Self {
        let mut result = Self {
            slots_: [Slot {
                entry: kEmpty,
                length: None,
            }; kSlots as usize],
        };
        for slot in &mut result.slots_ {
            slot.entry = kEmpty;
        }
        for entry in 0..kSimpleSpellingCount {
            let text = kSimpleSpellings[entry as usize].text;
            let length = text.to_bytes().len() as u32;
            let mut index = HashSpelling(text.to_bytes(), length) & kMask;
            while result.slots_[index as usize].entry != kEmpty {
                index = index.wrapping_add(1) & kMask;
            }
            result.slots_[index as usize].entry = entry as u8;
            result.slots_[index as usize].length = Some(length as u8);
        }
        result
    }

    fn find(&self, spelling: &[u8], length: u32) -> Option<&'static SimpleSpelling> {
        let mut index = HashSpelling(spelling, length) & kMask;
        loop {
            let slot = &self.slots_[index as usize];
            if slot.entry == kEmpty {
                return None;
            }
            let entry = &kSimpleSpellings[slot.entry as usize];
            if slot.length.unwrap() as u32 == length
                && entry.text.to_bytes() == &spelling[..length as usize]
            {
                return Some(entry);
            }
            index = index.wrapping_add(1) & kMask;
        }
    }
}

const _: () = assert!(kTokenKindNames.len() == TokenKind::Count.0 as usize);
const _: () = assert!(kSimpleSpellingCount * 2 <= 512 && kSimpleSpellingCount < 0xFF);
const kKindCount: usize = kTokenKindNames.len();

struct KindSpellings {
    primary_: [&'static CStr; kKindCount],
    alternative_: [Option<&'static CStr>; kKindCount],
}

impl KindSpellings {
    fn new() -> Self {
        let mut result = Self {
            primary_: [c""; kKindCount],
            alternative_: [None; kKindCount],
        };
        for kind in 0..kKindCount {
            result.primary_[kind] = c"";
            result.alternative_[kind] = None;
        }
        for entry in kSimpleSpellings {
            let kind = entry.kind.0 as usize;
            if result.primary_[kind].to_bytes_with_nul()[0] == 0 {
                result.primary_[kind] = entry.text;
            } else if result.alternative_[kind].is_none() {
                result.alternative_[kind] = Some(entry.text);
            }
        }
        result.primary_[TokenKind::KW_RESTRICT.0 as usize] = c"restrict";
        result.primary_[TokenKind::KW_TYPEOF.0 as usize] = c"typeof";
        result.primary_[TokenKind::KW_TYPEOF_UNQUAL.0 as usize] = c"typeof_unqual";
        result
    }

    fn spelling(&self, kind: TokenKind, alternative: bool) -> &'static CStr {
        let index = kind.0 as usize;
        if alternative && self.alternative_[index].is_some() {
            self.alternative_[index].unwrap()
        } else {
            self.primary_[index]
        }
    }
}

pub fn TokenKindName(kind: TokenKind) -> &'static CStr {
    kTokenKindNames[kind.0 as usize]
}

pub fn TokenKindSpelling_alternative(kind: TokenKind, alternative: bool) -> &'static CStr {
    static SPELLINGS: OnceLock<KindSpellings> = OnceLock::new();
    let spellings = SPELLINGS.get_or_init(KindSpellings::new);
    spellings.spelling(kind, alternative)
}

pub fn TokenKindSpelling(kind: TokenKind) -> &'static CStr {
    TokenKindSpelling_alternative(kind, false)
}

/// spelling supplies length readable bytes unless length exceeds 16 (no read).
/// The output kind is untouched on failure.
pub fn FindSimpleToken(spelling: &[u8], length: u32, kind: &mut TokenKind) -> bool {
    static INDEX: OnceLock<SimpleSpellingIndex> = OnceLock::new();
    let index = INDEX.get_or_init(SimpleSpellingIndex::new);
    if length > kMaxSimpleSpellingLength {
        return false;
    }
    let entry = index.find(spelling, length);
    let Some(entry) = entry else {
        return false;
    };
    *kind = entry.kind;
    true
}

fn FindCTypeof(
    mut spelling: &[u8],
    mut length: u32,
    edition: CEdition,
    gnu: bool,
    kind: &mut TokenKind,
) -> bool {
    let reserved = spelling[0] == b'_' && spelling[1] == b'_';
    if reserved {
        spelling = &spelling[2..];
        length -= 2;
        if spelling[(length - 2) as usize] == b'_' && spelling[(length - 1) as usize] == b'_' {
            length -= 2;
        }
    }
    if length == 6 && (reserved || gnu || edition >= CEdition::C23) && &spelling[..6] == b"typeof" {
        *kind = TokenKind::KW_TYPEOF;
        return true;
    }
    if length == 13 && (reserved || edition >= CEdition::C23) && &spelling[..13] == b"typeof_unqual"
    {
        *kind = TokenKind::KW_TYPEOF_UNQUAL;
        return true;
    }
    false
}

pub fn FindCKeyword(
    spelling: &[u8],
    length: u32,
    edition: CEdition,
    gnu: bool,
    kind: &mut TokenKind,
) -> bool {
    if FindSimpleToken(spelling, length, kind) {
        match *kind {
            TokenKind::KW_AUTO => {
                if edition < CEdition::C23 {
                    *kind = TokenKind::KW_REGISTER;
                }
                return true;
            }
            TokenKind::KW_INLINE => return gnu || edition >= CEdition::C99,
            TokenKind::KW_ASM => return gnu,
            TokenKind::KW_ALIGNAS
            | TokenKind::KW_ALIGNOF
            | TokenKind::KW_BOOL
            | TokenKind::KW_CONSTEXPR
            | TokenKind::KW_FALSE
            | TokenKind::KW_NULLPTR
            | TokenKind::KW_STATIC_ASSERT
            | TokenKind::KW_THREAD_LOCAL
            | TokenKind::KW_TRUE => return edition >= CEdition::C23,
            TokenKind::KW_BREAK
            | TokenKind::KW_CASE
            | TokenKind::KW_CHAR
            | TokenKind::KW_CONST
            | TokenKind::KW_CONTINUE
            | TokenKind::KW_DEFAULT
            | TokenKind::KW_DO
            | TokenKind::KW_DOUBLE
            | TokenKind::KW_ELSE
            | TokenKind::KW_ENUM
            | TokenKind::KW_EXTERN
            | TokenKind::KW_FLOAT
            | TokenKind::KW_FOR
            | TokenKind::KW_GOTO
            | TokenKind::KW_IF
            | TokenKind::KW_INT
            | TokenKind::KW_LONG
            | TokenKind::KW_REGISTER
            | TokenKind::KW_RETURN
            | TokenKind::KW_SHORT
            | TokenKind::KW_SIGNED
            | TokenKind::KW_SIZEOF
            | TokenKind::KW_STATIC
            | TokenKind::KW_STRUCT
            | TokenKind::KW_SWITCH
            | TokenKind::KW_TYPEDEF
            | TokenKind::KW_UNION
            | TokenKind::KW_UNSIGNED
            | TokenKind::KW_VOID
            | TokenKind::KW_VOLATILE
            | TokenKind::KW_WHILE => return true,
            _ => (),
        }
    }
    if length == 8
        && spelling[0] == b'r'
        && edition >= CEdition::C99
        && &spelling[..8] == b"restrict"
    {
        *kind = TokenKind::KW_RESTRICT;
        return true;
    }
    if length >= 6
        && (spelling[0] == b't' || spelling[0] == b'_')
        && FindCTypeof(spelling, length, edition, gnu, kind)
    {
        return true;
    }
    let words = [
        (b"_Bool".as_slice(), TokenKind::KW_BOOL),
        (b"_Static_assert".as_slice(), TokenKind::KW_STATIC_ASSERT),
        (b"_Alignas".as_slice(), TokenKind::KW_ALIGNAS),
        (b"_Alignof".as_slice(), TokenKind::KW_ALIGNOF),
        (b"_Thread_local".as_slice(), TokenKind::KW_THREAD_LOCAL),
    ];
    if length > 1 && spelling[0] == b'_' {
        for word in words {
            if word.0.len() == length as usize && word.0 == &spelling[..length as usize] {
                *kind = word.1;
                return true;
            }
        }
    }
    false
}

pub fn IsAssignmentOperator(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::OP_ASS
            | TokenKind::OP_PLUSASS
            | TokenKind::OP_MINUSASS
            | TokenKind::OP_STARASS
            | TokenKind::OP_DIVASS
            | TokenKind::OP_MODASS
            | TokenKind::OP_XORASS
            | TokenKind::OP_BANDASS
            | TokenKind::OP_BORASS
            | TokenKind::OP_LSHIFTASS
            | TokenKind::OP_RSHIFTASS
    )
}
