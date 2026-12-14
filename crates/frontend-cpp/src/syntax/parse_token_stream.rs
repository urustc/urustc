//! Translation of dev/src/syntax/parse_token_stream.h.
use super::arena_h::MonotonicArena;
use super::c_float_pragmas_h::CFloatPragmas;
use super::fundamental_type_h::{FundamentalType, kFundamentalTypeCount};
use super::identifier_table_h::Identifier;
use super::post_tokenizer_h::{ParserPostTokenizer, PostTokenFailure, PostTokenThrown};
use super::source_buffer_h::SourceFailure;
use super::telemetry_h::{Counter, SmallCounter};
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::arena_slice::CountedBytes;
use crate::compat::storage_slot::StorageSlot;
use crate::compat::{BadAlloc, RuntimeError};
use std::cell::{Cell, RefCell};
use std::ffi::CStr;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseTokenKind(pub u8);
impl ParseTokenKind {
    pub const Simple: Self = Self(0);
    pub const Identifier: Self = Self(1);
    pub const Literal: Self = Self(2);
    pub const UserDefinedLiteral: Self = Self(3);
    pub const ImaginaryLiteral: Self = Self(4);
    pub const FloatingLiteral: Self = Self(5);
    pub const BitIntLiteral: Self = Self(6);
    pub const EndOfFile: Self = Self(7);
}

pub type ParseTokenFlag = u8;
pub const kFirstShiftHalf: ParseTokenFlag = 1;
pub const kSecondShiftHalf: ParseTokenFlag = 2;
pub const kQuietSystemToken: ParseTokenFlag = 32;
pub const kStringLiteral: ParseTokenFlag = 128;
pub const kImaginaryTypeMask: ParseTokenFlag = 31;
pub const kWideImaginaryLiteral: ParseTokenFlag = 64;
pub const kUnsignedBitIntLiteral: ParseTokenFlag = 1;
pub const kStoredBitIntLiteral: ParseTokenFlag = 2;
const _: () = assert!(kFundamentalTypeCount <= kImaginaryTypeMask as u32 + 1);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseToken {
    pub kind: ParseTokenKind,
    pub simple: TokenKind, // Also stores bit_int_width for BitIntLiteral.
    pub flags: u8,
    pub location: u32,
    pub spelling: TokenSpelling,
    // The source's pointer-sized union. Pointer arms retain their provenance
    // through typed casts. Immediate arms are address-only raw values.
    pub identifier: *const Identifier,
}

impl ParseToken {
    #[inline]
    pub fn is(&self, kind_: TokenKind) -> bool {
        self.kind == ParseTokenKind::Simple && self.simple == kind_
    }
    #[inline]
    pub fn is_identifier(&self) -> bool {
        self.kind == ParseTokenKind::Identifier
    }
    #[inline]
    pub fn is_literal(&self) -> bool {
        self.kind == ParseTokenKind::Literal
            || self.kind == ParseTokenKind::UserDefinedLiteral
            || self.kind == ParseTokenKind::ImaginaryLiteral
            || self.kind == ParseTokenKind::FloatingLiteral
            || self.kind == ParseTokenKind::BitIntLiteral
    }
    #[inline]
    pub fn is_end(&self) -> bool {
        self.kind == ParseTokenKind::EndOfFile
    }
    #[inline]
    pub fn imaginary_type(&self) -> FundamentalType {
        FundamentalType(self.flags & kImaginaryTypeMask)
    }
}

/// A token retained in the live window or copied into a deferred run.
/// The variant tag takes the spare byte of the C++ eight-byte head. Each
/// variant then has the same seven head bytes and at most one payload word.
/// Keeping the spelling as a slice preserves its producer or arena loan.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub(super) struct StoredHead {
    pub(super) kind: ParseTokenKind,
    pub(super) simple: TokenKind,
    pub(super) flags: u8,
    pub(super) location: u32,
}

#[repr(u8)]
#[derive(Clone, Copy)]
pub(super) enum StoredValue<'a> {
    Plain(StoredHead),
    Name(StoredHead, Option<&'a Identifier>),
    Immediate(StoredHead, usize),
    Word(StoredHead, &'a u64),
    Pair(StoredHead, &'a [u64; 2]),
    String(StoredHead, CountedBytes<'a, FundamentalType, bool>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoredToken<'a> {
    pub(super) value: StoredValue<'a>,
    pub(super) spelling: &'a [u8],
}

const _: () = assert!(
    size_of::<StoredToken<'_>>() == size_of::<ParseToken>()
        && align_of::<StoredToken<'_>>() == align_of::<ParseToken>()
);

impl<'a> StoredToken<'a> {
    #[inline(always)]
    pub(super) fn head(&self) -> StoredHead {
        use StoredValue::*;
        match self.value {
            Plain(head)
            | Name(head, _)
            | Immediate(head, _)
            | Word(head, _)
            | Pair(head, _)
            | String(head, _) => head,
        }
    }

    #[inline(always)]
    pub(super) fn identifier(&self) -> Option<&'a Identifier> {
        if let StoredValue::Name(_, id) = self.value {
            id
        } else {
            None
        }
    }

    /// The scalar copy used by grammar code that only compares identities
    /// or reads the token's head. Payload reads use the typed variant.
    #[inline(always)]
    pub(super) fn record(&self) -> ParseToken {
        use StoredValue::*;
        let head = self.head();
        ParseToken {
            kind: head.kind,
            simple: head.simple,
            flags: head.flags,
            location: head.location,
            spelling: TokenSpelling {
                text: self.spelling.as_ptr(),
                length: self.spelling.len() as u32,
            },
            identifier: match self.value {
                Plain(_) => std::ptr::null(),
                Name(_, name) => name.map_or(std::ptr::null(), std::ptr::from_ref),
                Immediate(_, bits) => std::ptr::without_provenance(bits),
                Word(_, word) => std::ptr::from_ref(word).cast(),
                Pair(_, pair) => std::ptr::from_ref(pair).cast(),
                String(_, record) => record.as_ptr().cast(),
            },
        }
    }
}

/// Only the cursor metadata lives in the stream's replay stack. The
/// run arena and its active span belong to the scoped replay in the stage.
/// Preserve the size of the source's pointer, count and origin record.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct TokenRun {
    _reserved: usize,
    length: u32,
    pub(super) origin: u64,
}

impl TokenRun {
    #[inline(always)]
    pub(super) const fn new(length: u32, origin: u64) -> Self {
        Self {
            _reserved: 0,
            length,
            origin,
        }
    }

    #[inline(always)]
    pub(super) const fn len(&self) -> u32 {
        self.length
    }
}

#[derive(Debug)]
pub struct ParseError {
    pub runtime_error: RuntimeError,
    location_: u32,
}
impl ParseError {
    #[inline]
    pub fn new(location: u32, message: &CStr) -> Result<Self, BadAlloc> {
        Ok(Self {
            runtime_error: RuntimeError::new(message.to_bytes())?,
            location_: location,
        })
    }
    #[inline]
    pub fn location(&self) -> u32 {
        self.location_
    }
}

// Preserve the C++ exception categories without catching/resetting the stream.
// Result carries the zero-sized marker; the thrown object is the kind, which
// rests in the slot selected by the producer's error type.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ParseTokenFailure<E: ParseTokenThrown + PostTokenThrown> as ParseTokenFailureKind {
        Input(PostTokenFailure<E>),
        Allocation(BadAlloc),
        Parse(ParseError),
    }
}
crate::compat::thrown_slot!(SourceFailure => ParseTokenFailureKind<SourceFailure>);
crate::compat::thrown_slot!(
    super::macro_expander_h::ExpansionFailure
        => ParseTokenFailureKind<super::macro_expander_h::ExpansionFailure>
);
// The validation probes drive the parser with a unit producer error.
crate::compat::thrown_slot!(() => ParseTokenFailureKind<()>);
impl<E: ParseTokenThrown> From<BadAlloc> for ParseTokenFailure<E> {
    #[inline]
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}

/// The two pragma observers run inside a producer demand. They share just
/// the histories and the ordinal of that demand, not the token window.
#[derive(Default)]
pub(super) struct PragmaLog {
    pub(super) ordinal: Cell<u64>,
    pub(super) float_changes: RefCell<Vec<FloatPragmaChange>>,
    pub(super) visibility_changes: RefCell<Vec<VisibilityChange>>,
}

/// The log is borrowed by the preprocessor, but its vector allocations
/// belong to the stream. Release them at the stream's destruction boundary
/// before the pack history and token window, including on early return.
pub(super) struct PragmaHistory<'a>(pub(super) &'a PragmaLog);

impl Drop for PragmaHistory<'_> {
    fn drop(&mut self) {
        drop(self.0.float_changes.take());
        drop(self.0.visibility_changes.take());
    }
}

pub struct ParseTokenStream<'a, E = SourceFailure> {
    // Rust drops members forwards; these owners retain the C++ reverse
    // member destruction order. All other members are nonowning/trivial.
    pub(super) pragmas_: &'a PragmaLog,
    // The cursor and the buffered vectors are shared by grammar handles.
    // A slot only returns a record by copy, so compaction and growth never
    // cross a loan of a record. The producer is borrowed only on demand.
    pub(super) pack_changes_: StorageSlot<Vec<PackChange>>,
    pub(super) replays_: StorageSlot<Vec<Replay>>,
    pub(super) window_: StorageSlot<Vec<StoredToken<'a>>>,
    pub(super) input_: RefCell<&'a mut ParserPostTokenizer<'a, E>>,
    pub(super) spellings_: MonotonicArena<'a>,
    pub(super) c_source_: bool,
    pub(super) position_: Cell<u32>,
    pub(super) retained_: Cell<u32>,
    pub(super) base_: Cell<u64>,
    pub(super) finished_: Cell<bool>,
    pub(super) end_: StoredToken<'a>,
    pub(super) tokens_read_: Cell<Counter>,
    pub(super) peak_window_: Cell<SmallCounter>,
    pub(super) pack_state_: Option<&'a Cell<u32>>,
    pub(super) last_pack_: Cell<u32>,
    pub(super) ignored_: [*const Identifier; 4],
    pub(super) ignored_count_: u32,
    pub(super) prelude_begin_: u32,
    pub(super) prelude_end_: u32,
    pub(super) prelude_done_: Cell<bool>,
    pub(super) prelude_tokens_: Cell<u64>,
    pub(super) literal_name_: *const Identifier,
    pub(super) literal_spelling_: &'a [u8],
}
#[derive(Clone, Copy)]
pub(super) struct Replay {
    pub(super) run: TokenRun,
    pub(super) saved_position: u32,
}
const _: () = assert!(size_of::<Replay>() == urc_memory::host_layout(24, 32));
#[derive(Clone, Copy)]
pub(super) struct PackChange {
    pub(super) ordinal: u64,
    pub(super) pack: u32,
}
pub(super) struct VisibilityChange {
    pub(super) ordinal: u64,
    pub(super) visibility: VisibilityPragma,
}
pub(super) struct FloatPragmaChange {
    pub(super) ordinal: u64,
    pub(super) settings: CFloatPragmas,
}

impl<'a, E: ParseTokenThrown> ParseTokenStream<'a, E> {
    #[inline]
    pub fn position(&self) -> u32 {
        self.position_.get()
    }
    #[inline]
    pub fn rewind(&self, position: u32) {
        self.position_.set(position);
    }
    #[inline]
    pub fn absolute_position(&self) -> u64 {
        (if self.replays_.is_empty() {
            self.base_.get()
        } else {
            self.replays_.last().unwrap().run.origin
        })
        .wrapping_add(u64::from(self.position_.get()))
    }
    #[inline]
    pub fn unit_position(&self) -> u64 {
        let position = self.absolute_position();
        if position >= self.prelude_tokens_.get() {
            position - self.prelude_tokens_.get()
        } else {
            0
        }
    }
    #[inline]
    pub fn set_prelude(&mut self, begin: u32, end: u32) {
        self.prelude_begin_ = begin;
        self.prelude_end_ = end;
    }
    #[inline]
    pub fn retain(&self) {
        self.retained_.set(self.retained_.get().wrapping_add(1));
    }
    #[inline]
    pub fn release(&self) {
        self.retained_.set(self.retained_.get().wrapping_sub(1));
    }
    #[inline]
    pub fn tokens_read(&self) -> Counter {
        self.tokens_read_.get()
    }
    #[inline]
    pub fn peak_window(&self) -> SmallCounter {
        self.peak_window_.get()
    }
    #[inline]
    pub fn ignore(&mut self, identifier: *const Identifier) {
        self.ignored_[self.ignored_count_ as usize] = identifier;
        self.ignored_count_ = self.ignored_count_.wrapping_add(1);
    }
    #[inline]
    pub fn read_as_literal(&mut self, identifier: *const Identifier, literal: &'a [u8]) {
        self.literal_name_ = identifier;
        self.literal_spelling_ = literal;
    }
    /// C++ `observe_pack(const unsigned*)`: the preprocessor's live pack
    /// value, read after each producer demand (`None` for C++ null).
    #[inline]
    pub fn observe_pack(&mut self, state: Option<&'a Cell<u32>>) {
        self.pack_state_ = state;
    }
    /// The producer, for its setters between demands (C++ reaches the
    /// unit's member directly; a borrow of the stream's loan here).
    #[inline]
    pub fn input_mut(&mut self) -> &mut ParserPostTokenizer<'a, E> {
        self.input_.get_mut()
    }
    #[inline]
    pub fn visibility_at(&self, ordinal: u64) -> VisibilityPragma {
        if self.pragmas_.visibility_changes.borrow().is_empty() {
            VisibilityPragma::default()
        } else {
            self.observed_visibility_at(ordinal)
        }
    }
}
