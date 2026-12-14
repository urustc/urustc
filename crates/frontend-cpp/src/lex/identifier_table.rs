//! Translation of dev/src/lex/identifier_table.h.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::source_language_h::{CEdition, SourceLanguage};
use super::token_kind_h::TokenKind;
use super::tool_errors_h::LimitError;
use crate::compat::{
    BadAlloc, arena_link::Link, arena_slots::HashedSpelling, map_slots::CopySlotTable,
    node::DraftVal,
};
use std::cell::Cell;
use std::ffi::CStr;

// The C++ forward declaration resolves to its separately mapped definition.
pub use super::macro_definition_h::MacroDefinition;

// Interned records are shared: code holds &'a Identifier for the lifetime of
// the table's arena. The preprocessor state that changes after interning (the
// C++ mutable or non-const-reached members) is in Cells, which have the plain
// field's size and layout. The spelling, length, hash and id are set once, by
// intern or a static probe, and private. HashedSpelling owns the invariant
// for reads of both the length-counted bytes and the C spelling.
#[repr(C, align(8))]
pub struct Identifier {
    spelling: HashedSpelling,
    pub r#macro: Link<MacroDefinition>,
    pub parameter_slot: Cell<u16>,
    pub role: Cell<u8>,
    // Set by intern; the parser assigns the GNU keyword spellings.
    keyword: Cell<u8>,
    id: u32,
    // Newest open macro replacement context; zero when none is open.
    pub macro_open_serial: Cell<u32>,
}
const _: () = {
    assert!(size_of::<Identifier>() == urc_memory::host_layout(32, 40));
    assert!(std::mem::offset_of!(Identifier, r#macro) == urc_memory::host_layout(12, 16));
};

impl Identifier {
    pub fn simple_token(&self, kind: &mut TokenKind) -> bool {
        let keyword = self.keyword.get();
        if keyword == 0 {
            return false;
        }
        *kind = TokenKind(keyword - 1);
        true
    }

    /// The record intern writes, its preprocessor state cleared.
    #[inline(always)]
    pub(crate) fn from_spelling(spelling: HashedSpelling, id: u32, keyword: u8) -> Self {
        Self {
            spelling,
            r#macro: Link::null(),
            parameter_slot: Cell::new(0),
            role: Cell::new(0),
            keyword: Cell::new(keyword),
            id,
            macro_open_serial: Cell::new(0),
        }
    }

    /// Allocate the record and its terminated copy before the keyword demand.
    /// Only a shared arena record leaves, never an unbound raw spelling.
    #[inline(always)]
    pub(crate) fn publish<'a>(
        arena: MonotonicArena<'a>,
        text: &[u8],
        hash: u32,
        id: u32,
        classify: impl FnOnce() -> u8,
    ) -> Result<ArenaNode<'a, Self>, InternError> {
        let record = crate::compat::cpp_try!(
            arena
                .allocate_uninit::<Self>()
                .map_err(InternError::Allocation)
        );
        // Failure retains the arena record already requested, as in C++.
        let spelling = crate::compat::cpp_try!(
            arena
                .copy_hashed_spelling(text, hash)
                .map_err(InternError::Allocation)
        );
        let keyword = classify();
        let mut identifier = DraftVal::new(Self::from_spelling(HashedSpelling::EMPTY, id, keyword));
        identifier.set_hashed_spelling(|i| &i.spelling, spelling);
        Ok(record.write_draft(identifier))
    }

    /// A record backed by static text, used by the standalone observers.
    pub fn from_static(text: &'static CStr, length: u32, hash: u32, id: u32, keyword: u8) -> Self {
        Self::from_spelling(HashedSpelling::from_static(text, length, hash), id, keyword)
    }

    /// The null-terminated spelling (C++ `spelling`).
    #[inline(always)]
    pub fn spelling(&self) -> *const u8 {
        self.spelling.as_ptr()
    }

    #[inline(always)]
    pub fn length(&self) -> u32 {
        self.spelling.length()
    }

    #[inline(always)]
    pub fn hash(&self) -> u32 {
        self.spelling.hash()
    }

    #[inline(always)]
    pub fn keyword(&self) -> u8 {
        self.keyword.get()
    }

    #[inline(always)]
    pub fn set_keyword(&self, keyword: u8) {
        self.keyword.set(keyword);
    }

    /// The address of the length member, an identity key distinct from the
    /// record's own address (C++ `&identifier->length`).
    #[inline(always)]
    pub fn length_key(&self) -> *const u32 {
        self.spelling.length_key()
    }

    #[inline(always)]
    pub fn id(&self) -> u32 {
        self.id
    }

    /// The spelling's length bytes.
    #[inline(always)]
    pub fn spelling_bytes(&self) -> &[u8] {
        self.spelling.bytes()
    }

    /// The spelling with its trailing null, as the C++ reads `spelling`
    /// (strlen stops at the first null).
    #[inline(always)]
    pub fn spelling_cstr(&self) -> &CStr {
        self.spelling_suffix_cstr(0)
    }

    /// The original C string beginning at a byte within the spelling, or
    /// immediately after its recorded bytes. Earlier zeros are not consulted.
    #[inline(always)]
    pub fn spelling_suffix_cstr(&self, start: usize) -> &CStr {
        self.spelling.cstr_from(start)
    }
}

pub struct IdentifierTable<'a> {
    pub(super) arena_: MonotonicArena<'a>,
    pub(super) language_: SourceLanguage,
    pub(super) cxx20_: bool,
    pub(super) c_edition_: CEdition,
    pub(super) gnu_c_: bool,
    pub(super) slots_: CopySlotTable<ArenaNode<'a, Identifier>>,
}

impl IdentifierTable<'_> {
    pub fn language(&self) -> SourceLanguage {
        self.language_
    }

    pub fn size(&self) -> u32 {
        self.slots_.count()
    }
}

/// Lifetime-erased interner interface so `&'tu IdentifierTable<'tu>` can be
/// borrowed at a shorter scope `'g` without adding a second lifetime parameter
/// to `Analyzer<'g>`.
pub trait IdentifierInterner {
    fn intern_bytes(&self, bytes: &[u8]) -> Result<&Identifier, InternError>;
}

impl IdentifierInterner for IdentifierTable<'_> {
    #[inline(always)]
    fn intern_bytes(&self, bytes: &[u8]) -> Result<&Identifier, InternError> {
        IdentifierTable::intern_bytes(self, bytes)
    }
}

// C++ propagation of bad_alloc or the phase-independent LimitError. Result
// carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum InternError as InternErrorKind {
        Allocation(BadAlloc),
        Limit(LimitError),
    }
}
