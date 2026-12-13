//! Translation of dev/src/preprocess/lexer/pp_token.h.

use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PPTokenKind(pub u8);

impl PPTokenKind {
    pub const WhitespaceSequence: Self = Self(0);
    pub const NewLine: Self = Self(1);
    pub const HeaderName: Self = Self(2);
    pub const Identifier: Self = Self(3);
    pub const PPNumber: Self = Self(4);
    pub const CharacterLiteral: Self = Self(5);
    pub const UserDefinedCharacterLiteral: Self = Self(6);
    pub const StringLiteral: Self = Self(7);
    pub const UserDefinedStringLiteral: Self = Self(8);
    pub const PreprocessingOpOrPunc: Self = Self(9);
    pub const NonWhitespaceCharacter: Self = Self(10);
    pub const EndOfFile: Self = Self(11);
    pub const Placemarker: Self = Self(12);
    pub const SharedExpansion: Self = Self(13);
    pub const Comment: Self = Self(14);
}

pub type PPTokenFlag = u8;
pub const kLeadingSpace: PPTokenFlag = 1;
pub const kStartOfLine: PPTokenFlag = 2;
pub const kPainted: PPTokenFlag = 4;
pub const kArgument: PPTokenFlag = 8;
pub const kReplacedArgument: PPTokenFlag = 16;
pub const kFollowsInContext: PPTokenFlag = 32;
pub const kFromArgument: PPTokenFlag = 64;
pub const kQuietSystemMacro: PPTokenFlag = 128;

pub type PPTokenSpellingFlag = u8;
pub const kC23LiteralUcn: PPTokenSpellingFlag = 1;
pub const kWrittenMacroSpelling: PPTokenSpellingFlag = 2;

pub const kNoPunctuator: u8 = 0;
pub const kHashPunctuator: u8 = 0xFE;
pub const kHashHashPunctuator: u8 = 0xFF;

pub const fn PunctuatorOf(kind: TokenKind) -> u8 {
    kind.0.wrapping_add(1)
}

pub fn IsPunctuator(punctuator: u8, kind: TokenKind) -> bool {
    punctuator == PunctuatorOf(kind)
}

/// Nonowning C++ record. Reading spelling requires the producer's validity
/// window: a lexer token and its spelling last only until the next demand.
pub type PPToken = crate::compat::arena_slice::RawTokenRecord<PPTokenKind, Identifier>;

/// The lexer's own current `PPToken`; it lends each finished token with its
/// spelling (`LexedPPToken`).
pub type PPTokenSlot = crate::compat::arena_slice::LexerTokenSlot<PPTokenKind, Identifier>;

/// A token the lexer just finished, valid with its spelling until the next
/// lexer demand.
pub type LexedPPToken<'l> = crate::compat::arena_slice::LexedToken<'l, PPTokenKind, Identifier>;

/// 12-byte scalar header matching offsets 0..12 of `PPToken`.
pub type PPTokenHead = crate::compat::arena_slice::PackedFlatHead<PPTokenKind>;

/// 8-byte scalar tail matching offsets 32..40 of `PPToken`.
pub type PPTokenTail = crate::compat::arena_slice::PackedFlatTail;

/// Stabilized 40-byte `Copy` preprocessing token carrying borrowed `'a`
/// spelling bytes and optional `&'a Identifier`. Exact layout match to `PPToken`.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct StablePPToken<'a> {
    pub record:
        crate::compat::arena_slice::PackedTokenRecord<'a, PPTokenHead, Identifier, PPTokenTail>,
}

const _: () = {
    assert!(size_of::<StablePPToken<'static>>() == size_of::<PPToken>());
    assert!(align_of::<StablePPToken<'static>>() == align_of::<PPToken>());
};

impl<'a> StablePPToken<'a> {
    #[inline(always)]
    pub const fn new(
        head: PPTokenHead,
        spelling: &'a [u8],
        identifier: Option<&'a Identifier>,
        hide_set: u32,
        origin: u32,
    ) -> Self {
        Self {
            record: crate::compat::arena_slice::PackedTokenRecord {
                span: crate::compat::arena_slice::PackedBytes::new(head, spelling),
                identifier,
                tail: PPTokenTail { hide_set, origin },
            },
        }
    }

    #[inline(always)]
    pub const fn end_of_file(location: u32) -> Self {
        Self::new(
            PPTokenHead {
                kind: PPTokenKind::EndOfFile,
                flags: 0,
                punctuator: 0,
                spelling_flags: 0,
                begin: location,
                end: location,
            },
            b"",
            None,
            0,
            0,
        )
    }

    #[inline(always)]
    pub const fn shared_expansion(
        punctuator: u8,
        begin: u32,
        end: u32,
        length: u32,
        origin: u32,
    ) -> Self {
        Self {
            record: crate::compat::arena_slice::PackedTokenRecord {
                span: crate::compat::arena_slice::PackedBytes::new_count(
                    PPTokenHead {
                        kind: PPTokenKind::SharedExpansion,
                        flags: 0,
                        punctuator,
                        spelling_flags: 0,
                        begin,
                        end,
                    },
                    length,
                ),
                identifier: None,
                tail: PPTokenTail {
                    hide_set: 0,
                    origin,
                },
            },
        }
    }

    #[inline(always)]
    pub const fn kind(&self) -> PPTokenKind {
        self.record.span.head.kind
    }
    #[inline(always)]
    pub fn set_kind(&mut self, kind: PPTokenKind) {
        self.record.span.head.kind = kind;
    }
    #[inline(always)]
    pub const fn flags(&self) -> u8 {
        self.record.span.head.flags
    }
    #[inline(always)]
    pub fn flags_mut(&mut self) -> &mut u8 {
        &mut self.record.span.head.flags
    }
    #[inline(always)]
    pub fn set_flags(&mut self, flags: u8) {
        self.record.span.head.flags = flags;
    }
    #[inline(always)]
    pub const fn punctuator(&self) -> u8 {
        self.record.span.head.punctuator
    }
    #[inline(always)]
    pub fn set_punctuator(&mut self, punctuator: u8) {
        self.record.span.head.punctuator = punctuator;
    }
    #[inline(always)]
    pub const fn spelling_flags(&self) -> u8 {
        self.record.span.head.spelling_flags
    }
    #[inline(always)]
    pub fn set_spelling_flags(&mut self, flags: u8) {
        self.record.span.head.spelling_flags = flags;
    }
    #[inline(always)]
    pub const fn begin(&self) -> u32 {
        self.record.span.head.begin
    }
    #[inline(always)]
    pub fn set_begin(&mut self, begin: u32) {
        self.record.span.head.begin = begin;
    }
    #[inline(always)]
    pub const fn end(&self) -> u32 {
        self.record.span.head.end
    }
    #[inline(always)]
    pub fn set_end(&mut self, end: u32) {
        self.record.span.head.end = end;
    }
    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.record.span.len()
    }
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.record.span.is_empty()
    }
    #[inline(always)]
    pub const fn spelling(&self) -> &'a [u8] {
        self.record.span.bytes()
    }
    #[inline(always)]
    pub fn set_spelling(&mut self, bytes: &'a [u8]) {
        self.record.span.set_bytes(bytes);
    }
    #[inline(always)]
    pub const fn identifier(&self) -> Option<&'a Identifier> {
        self.record.identifier
    }
    #[inline(always)]
    pub fn set_identifier(&mut self, identifier: Option<&'a Identifier>) {
        self.record.identifier = identifier;
    }
    #[inline(always)]
    pub const fn hide_set(&self) -> u32 {
        self.record.tail.hide_set
    }
    #[inline(always)]
    pub fn set_hide_set(&mut self, hide_set: u32) {
        self.record.tail.hide_set = hide_set;
    }
    #[inline(always)]
    pub const fn origin(&self) -> u32 {
        self.record.tail.origin
    }
    #[inline(always)]
    pub fn set_origin(&mut self, origin: u32) {
        self.record.tail.origin = origin;
    }
    #[inline(always)]
    pub const fn as_raw(&self) -> &PPToken {
        self.record.as_raw_ref()
    }
    #[inline(always)]
    pub const fn to_raw(self) -> PPToken {
        PPToken {
            kind: self.record.span.head.kind,
            flags: self.record.span.head.flags,
            punctuator: self.record.span.head.punctuator,
            spelling_flags: self.record.span.head.spelling_flags,
            begin: self.record.span.head.begin,
            end: self.record.span.head.end,
            length: self.record.span.len(),
            spelling: self.record.span.as_ptr(),
            identifier: match self.record.identifier {
                Some(id) => std::ptr::from_ref(id).cast_mut(),
                None => std::ptr::null_mut(),
            },
            hide_set: self.record.tail.hide_set,
            origin: self.record.tail.origin,
        }
    }
}
