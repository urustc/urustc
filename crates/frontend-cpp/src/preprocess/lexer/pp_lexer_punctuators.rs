//! Translation of dev/src/preprocess/lexer/pp_lexer_punctuators.cpp.

use super::pp_lexer_h::PPLexer;
use super::pp_token_h::*;
use super::source_buffer_h::SourceFailure;
use super::token_kind_h::TokenKind;
use super::translation_reader_h::{SourceChar, TranslationReader};

struct PunctuatorSpelling {
    text: Option<&'static [u8]>,
    punctuator: u8,
}

static kLeftBrace: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"{"),
        punctuator: PunctuatorOf(TokenKind::OP_LBRACE),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kRightBrace: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"}"),
        punctuator: PunctuatorOf(TokenKind::OP_RBRACE),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kLeftBracket: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"["),
        punctuator: PunctuatorOf(TokenKind::OP_LSQUARE),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kRightBracket: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"]"),
        punctuator: PunctuatorOf(TokenKind::OP_RSQUARE),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kLeftParen: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"("),
        punctuator: PunctuatorOf(TokenKind::OP_LPAREN),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kRightParen: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b")"),
        punctuator: PunctuatorOf(TokenKind::OP_RPAREN),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kSemicolon: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b";"),
        punctuator: PunctuatorOf(TokenKind::OP_SEMICOLON),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kQuestion: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"?"),
        punctuator: PunctuatorOf(TokenKind::OP_QMARK),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kComma: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b","),
        punctuator: PunctuatorOf(TokenKind::OP_COMMA),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kTilde: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"~"),
        punctuator: PunctuatorOf(TokenKind::OP_COMPL),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kHash: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"##"),
        punctuator: kHashHashPunctuator,
    },
    PunctuatorSpelling {
        text: Some(b"#"),
        punctuator: kHashPunctuator,
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kColon: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"::"),
        punctuator: PunctuatorOf(TokenKind::OP_COLON2),
    },
    PunctuatorSpelling {
        text: Some(b":>"),
        punctuator: PunctuatorOf(TokenKind::OP_RSQUARE),
    },
    PunctuatorSpelling {
        text: Some(b":"),
        punctuator: PunctuatorOf(TokenKind::OP_COLON),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kC90Colon: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"::"),
        punctuator: PunctuatorOf(TokenKind::OP_COLON2),
    },
    PunctuatorSpelling {
        text: Some(b":"),
        punctuator: PunctuatorOf(TokenKind::OP_COLON),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kDot: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"..."),
        punctuator: PunctuatorOf(TokenKind::OP_DOTS),
    },
    PunctuatorSpelling {
        text: Some(b".*"),
        punctuator: PunctuatorOf(TokenKind::OP_DOTSTAR),
    },
    PunctuatorSpelling {
        text: Some(b"."),
        punctuator: PunctuatorOf(TokenKind::OP_DOT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kPlus: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"++"),
        punctuator: PunctuatorOf(TokenKind::OP_INC),
    },
    PunctuatorSpelling {
        text: Some(b"+="),
        punctuator: PunctuatorOf(TokenKind::OP_PLUSASS),
    },
    PunctuatorSpelling {
        text: Some(b"+"),
        punctuator: PunctuatorOf(TokenKind::OP_PLUS),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kMinus: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"->*"),
        punctuator: PunctuatorOf(TokenKind::OP_ARROWSTAR),
    },
    PunctuatorSpelling {
        text: Some(b"--"),
        punctuator: PunctuatorOf(TokenKind::OP_DEC),
    },
    PunctuatorSpelling {
        text: Some(b"-="),
        punctuator: PunctuatorOf(TokenKind::OP_MINUSASS),
    },
    PunctuatorSpelling {
        text: Some(b"->"),
        punctuator: PunctuatorOf(TokenKind::OP_ARROW),
    },
    PunctuatorSpelling {
        text: Some(b"-"),
        punctuator: PunctuatorOf(TokenKind::OP_MINUS),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kStar: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"*="),
        punctuator: PunctuatorOf(TokenKind::OP_STARASS),
    },
    PunctuatorSpelling {
        text: Some(b"*"),
        punctuator: PunctuatorOf(TokenKind::OP_STAR),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kSlash: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"/="),
        punctuator: PunctuatorOf(TokenKind::OP_DIVASS),
    },
    PunctuatorSpelling {
        text: Some(b"/"),
        punctuator: PunctuatorOf(TokenKind::OP_DIV),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kPercent: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"%:%:"),
        punctuator: kHashHashPunctuator,
    },
    PunctuatorSpelling {
        text: Some(b"%="),
        punctuator: PunctuatorOf(TokenKind::OP_MODASS),
    },
    PunctuatorSpelling {
        text: Some(b"%>"),
        punctuator: PunctuatorOf(TokenKind::OP_RBRACE),
    },
    PunctuatorSpelling {
        text: Some(b"%:"),
        punctuator: kHashPunctuator,
    },
    PunctuatorSpelling {
        text: Some(b"%"),
        punctuator: PunctuatorOf(TokenKind::OP_MOD),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kC90Percent: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"%="),
        punctuator: PunctuatorOf(TokenKind::OP_MODASS),
    },
    PunctuatorSpelling {
        text: Some(b"%"),
        punctuator: PunctuatorOf(TokenKind::OP_MOD),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kCaret: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"^="),
        punctuator: PunctuatorOf(TokenKind::OP_XORASS),
    },
    PunctuatorSpelling {
        text: Some(b"^"),
        punctuator: PunctuatorOf(TokenKind::OP_XOR),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kAmpersand: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"&&"),
        punctuator: PunctuatorOf(TokenKind::OP_LAND),
    },
    PunctuatorSpelling {
        text: Some(b"&="),
        punctuator: PunctuatorOf(TokenKind::OP_BANDASS),
    },
    PunctuatorSpelling {
        text: Some(b"&"),
        punctuator: PunctuatorOf(TokenKind::OP_AMP),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kBar: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"||"),
        punctuator: PunctuatorOf(TokenKind::OP_LOR),
    },
    PunctuatorSpelling {
        text: Some(b"|="),
        punctuator: PunctuatorOf(TokenKind::OP_BORASS),
    },
    PunctuatorSpelling {
        text: Some(b"|"),
        punctuator: PunctuatorOf(TokenKind::OP_BOR),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kExclamation: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"!="),
        punctuator: PunctuatorOf(TokenKind::OP_NE),
    },
    PunctuatorSpelling {
        text: Some(b"!"),
        punctuator: PunctuatorOf(TokenKind::OP_LNOT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kEquals: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"=="),
        punctuator: PunctuatorOf(TokenKind::OP_EQ),
    },
    PunctuatorSpelling {
        text: Some(b"="),
        punctuator: PunctuatorOf(TokenKind::OP_ASS),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kLess: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"<<="),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFTASS),
    },
    PunctuatorSpelling {
        text: Some(b"<<"),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFT),
    },
    PunctuatorSpelling {
        text: Some(b"<="),
        punctuator: PunctuatorOf(TokenKind::OP_LE),
    },
    PunctuatorSpelling {
        text: Some(b"<%"),
        punctuator: PunctuatorOf(TokenKind::OP_LBRACE),
    },
    PunctuatorSpelling {
        text: Some(b"<:"),
        punctuator: PunctuatorOf(TokenKind::OP_LSQUARE),
    },
    PunctuatorSpelling {
        text: Some(b"<"),
        punctuator: PunctuatorOf(TokenKind::OP_LT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kC90Less: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"<<="),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFTASS),
    },
    PunctuatorSpelling {
        text: Some(b"<<"),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFT),
    },
    PunctuatorSpelling {
        text: Some(b"<="),
        punctuator: PunctuatorOf(TokenKind::OP_LE),
    },
    PunctuatorSpelling {
        text: Some(b"<"),
        punctuator: PunctuatorOf(TokenKind::OP_LT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kLess20: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b"<=>"),
        punctuator: PunctuatorOf(TokenKind::OP_SPACESHIP),
    },
    PunctuatorSpelling {
        text: Some(b"<<="),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFTASS),
    },
    PunctuatorSpelling {
        text: Some(b"<<"),
        punctuator: PunctuatorOf(TokenKind::OP_LSHIFT),
    },
    PunctuatorSpelling {
        text: Some(b"<="),
        punctuator: PunctuatorOf(TokenKind::OP_LE),
    },
    PunctuatorSpelling {
        text: Some(b"<%"),
        punctuator: PunctuatorOf(TokenKind::OP_LBRACE),
    },
    PunctuatorSpelling {
        text: Some(b"<:"),
        punctuator: PunctuatorOf(TokenKind::OP_LSQUARE),
    },
    PunctuatorSpelling {
        text: Some(b"<"),
        punctuator: PunctuatorOf(TokenKind::OP_LT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];
static kGreater: &[PunctuatorSpelling] = &[
    PunctuatorSpelling {
        text: Some(b">>="),
        punctuator: PunctuatorOf(TokenKind::OP_RSHIFTASS),
    },
    PunctuatorSpelling {
        text: Some(b">>"),
        punctuator: PunctuatorOf(TokenKind::OP_RSHIFT),
    },
    PunctuatorSpelling {
        text: Some(b">="),
        punctuator: PunctuatorOf(TokenKind::OP_GE),
    },
    PunctuatorSpelling {
        text: Some(b">"),
        punctuator: PunctuatorOf(TokenKind::OP_GT),
    },
    PunctuatorSpelling {
        text: None,
        punctuator: 0,
    },
];

fn PunctuatorCandidates(
    first: i32,
    cxx20: bool,
    digraphs: bool,
) -> Option<&'static [PunctuatorSpelling]> {
    match first {
        123 => Some(kLeftBrace),
        125 => Some(kRightBrace),
        91 => Some(kLeftBracket),
        93 => Some(kRightBracket),
        40 => Some(kLeftParen),
        41 => Some(kRightParen),
        59 => Some(kSemicolon),
        63 => Some(kQuestion),
        44 => Some(kComma),
        126 => Some(kTilde),
        35 => Some(kHash),
        58 => Some(if digraphs { kColon } else { kC90Colon }),
        46 => Some(kDot),
        43 => Some(kPlus),
        45 => Some(kMinus),
        42 => Some(kStar),
        47 => Some(kSlash),
        37 => Some(if digraphs { kPercent } else { kC90Percent }),
        94 => Some(kCaret),
        38 => Some(kAmpersand),
        124 => Some(kBar),
        33 => Some(kExclamation),
        61 => Some(kEquals),
        60 => Some(if cxx20 {
            kLess20
        } else if digraphs {
            kLess
        } else {
            kC90Less
        }),
        62 => Some(kGreater),
        _ => None,
    }
}

struct PunctuatorLookahead<'r, 'a, 's> {
    reader_: &'r TranslationReader<'a, 's>,
    count_: usize,
    chars_: [SourceChar; 4],
}

impl<'r, 'a, 's> PunctuatorLookahead<'r, 'a, 's> {
    fn new(reader: &'r TranslationReader<'a, 's>, first: SourceChar) -> Self {
        let mut out = Self {
            reader_: reader,
            count_: 1,
            chars_: [SourceChar {
                code_point: 0,
                begin: 0,
                end: 0,
            }; 4],
        };
        out.chars_[0] = first;
        out
    }

    #[inline(always)]
    fn at(&mut self, index: usize) -> Result<SourceChar, SourceFailure> {
        if index >= 4 {
            return Ok(SourceChar {
                code_point: -1,
                begin: 0,
                end: 0,
            });
        }
        while self.count_ <= index {
            let prev = self.count_.wrapping_sub(1);
            if prev >= 4 || self.count_ >= 4 {
                break;
            }
            self.chars_[self.count_] =
                crate::compat::cpp_try!(self.reader_.logical(self.chars_[prev].end, false));
            self.count_ += 1;
        }
        Ok(self.chars_[index])
    }

    #[inline(always)]
    fn spells(&mut self, text: &[u8]) -> Result<bool, SourceFailure> {
        for (i, &byte) in text.iter().enumerate() {
            if crate::compat::cpp_try!(self.at(i)).code_point != i32::from(byte) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

const kPlainByte: [bool; 256] = {
    let mut table = [false; 256];
    let mut i = 1usize;
    while i < 0x80 {
        table[i] = i != b'\\' as usize && i != b'?' as usize;
        i += 1;
    }
    table
};

#[inline(always)]
fn is_plain_byte(byte: u8) -> bool {
    kPlainByte[byte as usize]
}

impl PPLexer<'_, '_> {
    pub(crate) fn try_lex_punctuator(&mut self) -> Result<u8, SourceFailure> {
        if self.cur_.end.wrapping_sub(self.cur_.begin) != 1 {
            return self.try_lex_punctuator_slow();
        }
        let at = self.cur_.begin;
        let (length, punctuator) = match self.cur_.code_point {
            0x7B => (1u32, PunctuatorOf(TokenKind::OP_LBRACE)),
            0x7D => (1, PunctuatorOf(TokenKind::OP_RBRACE)),
            0x5B => (1, PunctuatorOf(TokenKind::OP_LSQUARE)),
            0x5D => (1, PunctuatorOf(TokenKind::OP_RSQUARE)),
            0x28 => (1, PunctuatorOf(TokenKind::OP_LPAREN)),
            0x29 => (1, PunctuatorOf(TokenKind::OP_RPAREN)),
            0x3B => (1, PunctuatorOf(TokenKind::OP_SEMICOLON)),
            0x3F => (1, PunctuatorOf(TokenKind::OP_QMARK)),
            0x2C => (1, PunctuatorOf(TokenKind::OP_COMMA)),
            0x7E => (1, PunctuatorOf(TokenKind::OP_COMPL)),
            c => {
                let Some(rest) = self.reader_.bytes_.get(at as usize..) else {
                    return self.try_lex_punctuator_slow();
                };
                match c {
                    0x23 => match rest {
                        [_, b'#', ..] => (2, kHashHashPunctuator),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, kHashPunctuator),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x3A => match rest {
                        [_, b':', ..] => (2, PunctuatorOf(TokenKind::OP_COLON2)),
                        [_, b'>', ..] if self.digraphs_ => (2, PunctuatorOf(TokenKind::OP_RSQUARE)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_COLON)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x2E => match rest {
                        [_, b'*', ..] => (2, PunctuatorOf(TokenKind::OP_DOTSTAR)),
                        [_, b'.', b'.', ..] => (3, PunctuatorOf(TokenKind::OP_DOTS)),
                        [_, b'.', b2, ..] if is_plain_byte(*b2) => {
                            (1, PunctuatorOf(TokenKind::OP_DOT))
                        }
                        [_, b1, ..] if *b1 != b'.' && is_plain_byte(*b1) => {
                            (1, PunctuatorOf(TokenKind::OP_DOT))
                        }
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x2B => match rest {
                        [_, b'+', ..] => (2, PunctuatorOf(TokenKind::OP_INC)),
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_PLUSASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_PLUS)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x2D => match rest {
                        [_, b'-', ..] => (2, PunctuatorOf(TokenKind::OP_DEC)),
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_MINUSASS)),
                        [_, b'>', b'*', ..] => (3, PunctuatorOf(TokenKind::OP_ARROWSTAR)),
                        [_, b'>', b2, ..] if is_plain_byte(*b2) => {
                            (2, PunctuatorOf(TokenKind::OP_ARROW))
                        }
                        [_, b1, ..] if *b1 != b'>' && is_plain_byte(*b1) => {
                            (1, PunctuatorOf(TokenKind::OP_MINUS))
                        }
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x2A => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_STARASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_STAR)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x2F => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_DIVASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_DIV)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x25 => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_MODASS)),
                        [_, b'>', ..] if self.digraphs_ => (2, PunctuatorOf(TokenKind::OP_RBRACE)),
                        [_, b':', b'%', b':', ..] if self.digraphs_ => (4, kHashHashPunctuator),
                        [_, b':', b'%', b3, ..] if self.digraphs_ && is_plain_byte(*b3) => {
                            (2, kHashPunctuator)
                        }
                        [_, b':', b2, ..]
                            if self.digraphs_ && *b2 != b'%' && is_plain_byte(*b2) =>
                        {
                            (2, kHashPunctuator)
                        }
                        [_, b1, ..] if is_plain_byte(*b1) && (!self.digraphs_ || *b1 != b':') => {
                            (1, PunctuatorOf(TokenKind::OP_MOD))
                        }
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x5E => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_XORASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_XOR)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x26 => match rest {
                        [_, b'&', ..] => (2, PunctuatorOf(TokenKind::OP_LAND)),
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_BANDASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_AMP)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x7C => match rest {
                        [_, b'|', ..] => (2, PunctuatorOf(TokenKind::OP_LOR)),
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_BORASS)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_BOR)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x21 => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_NE)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_LNOT)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x3D => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_EQ)),
                        [_, b1, ..] if is_plain_byte(*b1) => (1, PunctuatorOf(TokenKind::OP_ASS)),
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    0x3C => {
                        let less_digraphs = self.cxx20_ || self.digraphs_;
                        match rest {
                            [_, b'<', b'=', ..] => (3, PunctuatorOf(TokenKind::OP_LSHIFTASS)),
                            [_, b'<', b2, ..] if is_plain_byte(*b2) => {
                                (2, PunctuatorOf(TokenKind::OP_LSHIFT))
                            }
                            [_, b'=', ..] if !self.cxx20_ => (2, PunctuatorOf(TokenKind::OP_LE)),
                            [_, b'=', b'>', ..] => (3, PunctuatorOf(TokenKind::OP_SPACESHIP)),
                            [_, b'=', b2, ..] if is_plain_byte(*b2) => {
                                (2, PunctuatorOf(TokenKind::OP_LE))
                            }
                            [_, b'%', ..] if less_digraphs => {
                                (2, PunctuatorOf(TokenKind::OP_LBRACE))
                            }
                            [_, b':', b':', b3, ..] if less_digraphs && is_plain_byte(*b3) => {
                                if *b3 != b':' && *b3 != b'>' {
                                    (1, PunctuatorOf(TokenKind::OP_LT))
                                } else {
                                    (2, PunctuatorOf(TokenKind::OP_LSQUARE))
                                }
                            }
                            [_, b':', b2, ..]
                                if less_digraphs && *b2 != b':' && is_plain_byte(*b2) =>
                            {
                                (2, PunctuatorOf(TokenKind::OP_LSQUARE))
                            }
                            [_, b1, ..]
                                if is_plain_byte(*b1)
                                    && !matches!(*b1, b'<' | b'=')
                                    && (!less_digraphs || !matches!(*b1, b'%' | b':')) =>
                            {
                                (1, PunctuatorOf(TokenKind::OP_LT))
                            }
                            _ => return self.try_lex_punctuator_slow(),
                        }
                    }
                    0x3E => match rest {
                        [_, b'=', ..] => (2, PunctuatorOf(TokenKind::OP_GE)),
                        [_, b'>', b'=', ..] => (3, PunctuatorOf(TokenKind::OP_RSHIFTASS)),
                        [_, b'>', b2, ..] if is_plain_byte(*b2) => {
                            (2, PunctuatorOf(TokenKind::OP_RSHIFT))
                        }
                        [_, b1, ..] if *b1 != b'>' && is_plain_byte(*b1) => {
                            (1, PunctuatorOf(TokenKind::OP_GT))
                        }
                        _ => return self.try_lex_punctuator_slow(),
                    },
                    _ => return Ok(kNoPunctuator),
                }
            }
        };
        let end = at.wrapping_add(length);
        self.clean_end_ = end;
        self.token_end_ = end;
        self.cur_ = self.reader_.logical(end, false)?;
        Ok(punctuator)
    }

    #[cold]
    #[inline(never)]
    fn try_lex_punctuator_slow(&mut self) -> Result<u8, SourceFailure> {
        let candidates = PunctuatorCandidates(self.cur_.code_point, self.cxx20_, self.digraphs_);
        let Some(candidates) = candidates else {
            return Ok(kNoPunctuator);
        };

        if let [first, second, ..] = candidates
            && second.text.is_none()
        {
            self.take(self.cur_)?;
            return Ok(first.punctuator);
        }

        // The reader has immutable image/size/translation fields. Copy its view
        // so lookahead can coexist with mutation of the other lexer members.
        let reader = TranslationReader {
            bytes_: self.reader_.bytes_,
            size_: self.reader_.size_,
            translate_: self.reader_.translate_,
            crlf_splices_: self.reader_.crlf_splices_,
            trigraphs_: self.reader_.trigraphs_,
            spaced_splices_: self.reader_.spaced_splices_,
            spaced_splice_offsets_: self.reader_.spaced_splice_offsets_,
        };
        let mut ahead = PunctuatorLookahead::new(&reader, self.cur_);
        if crate::compat::cpp_try!(ahead.spells(b"<::"))
            && crate::compat::cpp_try!(ahead.at(3)).code_point != b':' as i32
            && crate::compat::cpp_try!(ahead.at(3)).code_point != b'>' as i32
        {
            crate::compat::cpp_try!(self.take(self.cur_));
            return Ok(PunctuatorOf(TokenKind::OP_LT));
        }
        for candidate in candidates {
            let Some(text) = candidate.text else {
                break;
            };
            if !crate::compat::cpp_try!(ahead.spells(text)) {
                continue;
            }
            let length = text.len();
            if length == 0 {
                continue;
            }
            for i in 0..length - 1 {
                crate::compat::cpp_try!(self.append(crate::compat::cpp_try!(ahead.at(i))));
            }
            crate::compat::cpp_try!(self.take(crate::compat::cpp_try!(ahead.at(length - 1))));
            return Ok(candidate.punctuator);
        }
        Ok(kNoPunctuator)
    }

    #[inline(always)]
    fn spelling_length(&self) -> u32 {
        if self.dirty_ {
            self.scratch_.len() as u32
        } else {
            self.clean_end_.wrapping_sub(self.token_begin_)
        }
    }

    #[inline(always)]
    fn spelling_bytes(&self) -> &[u8] {
        if self.dirty_ {
            self.scratch_.as_bytes()
        } else {
            self.reader_
                .bytes_
                .get(self.token_begin_ as usize..self.clean_end_ as usize)
                .unwrap_or(&[])
        }
    }

    #[inline(always)]
    pub(crate) fn current_spelling(&self) -> (&[u8], u32) {
        (self.spelling_bytes(), self.spelling_length())
    }

    pub(crate) fn is_encoding_prefix(&self) -> bool {
        let spelling = self.spelling_bytes();
        if self.unicode_literal_prefixes_ {
            matches!(spelling, b"u8" | b"u" | b"U" | b"L")
        } else {
            spelling == b"L"
        }
    }

    pub(crate) fn is_character_prefix(&self) -> bool {
        let spelling = self.spelling_bytes();
        if !self.unicode_literal_prefixes_ {
            return spelling == b"L";
        }
        match spelling {
            b"u" | b"U" | b"L" => true,
            b"u8" => {
                self.utf8_character_literals_
                    || (self.c_source_
                        && self.c_edition_ >= super::source_language_h::CEdition::C23)
            }
            _ => false,
        }
    }

    pub(crate) fn is_raw_string_prefix(&self) -> bool {
        matches!(self.spelling_bytes(), b"R" | b"u8R" | b"uR" | b"UR" | b"LR")
    }

    pub(crate) fn identifier_like_operator(&self) -> u8 {
        let length = self.spelling_length();
        if !matches!(length, 2 | 3 | 5 | 6) {
            return kNoPunctuator;
        }
        // The C++ tests the length before reading the spelling bytes.
        match self.spelling_bytes() {
            b"new" => PunctuatorOf(TokenKind::KW_NEW),
            b"delete" => PunctuatorOf(TokenKind::KW_DELETE),
            b"and" => PunctuatorOf(TokenKind::OP_LAND),
            b"and_eq" => PunctuatorOf(TokenKind::OP_BANDASS),
            b"bitand" => PunctuatorOf(TokenKind::OP_AMP),
            b"bitor" => PunctuatorOf(TokenKind::OP_BOR),
            b"compl" => PunctuatorOf(TokenKind::OP_COMPL),
            b"not" => PunctuatorOf(TokenKind::OP_LNOT),
            b"not_eq" => PunctuatorOf(TokenKind::OP_NE),
            b"or" => PunctuatorOf(TokenKind::OP_LOR),
            b"or_eq" => PunctuatorOf(TokenKind::OP_BORASS),
            b"xor" => PunctuatorOf(TokenKind::OP_XOR),
            b"xor_eq" => PunctuatorOf(TokenKind::OP_XORASS),
            _ => kNoPunctuator,
        }
    }
}
