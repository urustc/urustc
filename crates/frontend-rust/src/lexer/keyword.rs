//! Edition-2024 keywords.
//!
//! The lexer produces keywords as ordinary identifier tokens. Grammar owners
//! classify them with [`keyword`] when a position demands an identifier.
//! Weak keywords (`macro_rules`, `union`, `safe`, `raw`, `'static`) are
//! identifiers and are not listed.

/// A strict or reserved keyword of edition 2024, or `_`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    // Strict keywords.
    As,
    Async,
    Await,
    Break,
    Const,
    Continue,
    Crate,
    Dyn,
    Else,
    Enum,
    Extern,
    False,
    Fn,
    For,
    If,
    Impl,
    In,
    Let,
    Loop,
    Match,
    Mod,
    Move,
    Mut,
    Pub,
    Ref,
    Return,
    SelfLower,
    SelfUpper,
    Static,
    Struct,
    Super,
    Trait,
    True,
    Type,
    Unsafe,
    Use,
    Where,
    While,
    // Reserved keywords.
    Abstract,
    Become,
    Box,
    Do,
    Final,
    Gen,
    Macro,
    Override,
    Priv,
    Try,
    Typeof,
    Unsized,
    Virtual,
    Yield,
    /// `_`, which the lexer spells as an identifier.
    Underscore,
    /// `$crate`, which only macro transcription spells (PA8): a path
    /// segment, never an identifier.
    DollarCrate,
}

impl Keyword {
    /// Keywords that can be path segments: `crate`, `self`, `Self`,
    /// `super` and `$crate`.
    pub fn is_path_segment(self) -> bool {
        matches!(
            self,
            Keyword::Crate
                | Keyword::SelfLower
                | Keyword::SelfUpper
                | Keyword::Super
                | Keyword::DollarCrate
        )
    }

    /// Whether `r#` can name this keyword as an identifier. Path-segment
    /// keywords and `_` cannot be raw.
    pub fn can_be_raw(self) -> bool {
        !self.is_path_segment() && self != Keyword::Underscore
    }

    /// Whether this is a keyword in `edition`: `gen` from 2024, `async`,
    /// `await`, `dyn` and `try` from 2018, the others in every edition
    /// (PA41).
    pub fn reserved_in(self, edition: crate::edition::Edition) -> bool {
        use crate::edition::Edition;
        match self {
            Keyword::Gen => edition >= Edition::E2024,
            Keyword::Async | Keyword::Await | Keyword::Dyn | Keyword::Try => {
                edition >= Edition::E2018
            }
            _ => true,
        }
    }
}

/// The keyword spelled by an identifier token, if any (length-dispatched with
/// instant `> 8` and non-lowercase-initial fast rejects).
#[inline]
pub fn keyword(spelling: &[u8]) -> Option<Keyword> {
    use Keyword::*;
    let len = spelling.len();
    if len == 0 || len > 8 {
        return None;
    }
    let b0 = spelling[0];
    if b0 < b'a' {
        return match len {
            1 if b0 == b'_' => Some(Underscore),
            4 if spelling == b"Self" => Some(SelfUpper),
            6 if spelling == b"$crate" => Some(DollarCrate),
            _ => None,
        };
    }
    Some(match len {
        2 => match spelling {
            b"as" => As,
            b"do" => Do,
            b"fn" => Fn,
            b"if" => If,
            b"in" => In,
            _ => return None,
        },
        3 => match spelling {
            b"box" => Box,
            b"dyn" => Dyn,
            b"for" => For,
            b"gen" => Gen,
            b"let" => Let,
            b"mod" => Mod,
            b"mut" => Mut,
            b"pub" => Pub,
            b"ref" => Ref,
            b"try" => Try,
            b"use" => Use,
            _ => return None,
        },
        4 => match spelling {
            b"else" => Else,
            b"enum" => Enum,
            b"impl" => Impl,
            b"loop" => Loop,
            b"move" => Move,
            b"priv" => Priv,
            b"self" => SelfLower,
            b"true" => True,
            b"type" => Type,
            _ => return None,
        },
        5 => match spelling {
            b"async" => Async,
            b"await" => Await,
            b"break" => Break,
            b"const" => Const,
            b"crate" => Crate,
            b"false" => False,
            b"final" => Final,
            b"macro" => Macro,
            b"match" => Match,
            b"super" => Super,
            b"trait" => Trait,
            b"where" => Where,
            b"while" => While,
            b"yield" => Yield,
            _ => return None,
        },
        6 => match spelling {
            b"become" => Become,
            b"extern" => Extern,
            b"return" => Return,
            b"static" => Static,
            b"struct" => Struct,
            b"typeof" => Typeof,
            b"unsafe" => Unsafe,
            _ => return None,
        },
        7 => match spelling {
            b"unsized" => Unsized,
            b"virtual" => Virtual,
            _ => return None,
        },
        8 => match spelling {
            b"abstract" => Abstract,
            b"continue" => Continue,
            b"override" => Override,
            _ => return None,
        },
        _ => return None,
    })
}
