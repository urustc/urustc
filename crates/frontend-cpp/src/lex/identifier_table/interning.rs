#![forbid(unsafe_code)]
//! Translation of dev/src/lex/identifier_table.cpp.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::identifier_table_h::{Identifier, IdentifierTable, InternError, MacroDefinition};
use super::source_language_h::{CEdition, SourceLanguage};
use super::token_kind_h::{FindCKeyword, FindSimpleToken, IsCxx20Keyword, TokenKind};
use super::tool_errors_h::LimitError;
use crate::compat::BadAlloc;
use crate::compat::map_slots::CopySlotTable;

const kInitialSlots: usize = 1024;

#[inline(always)]
fn HashSpelling(spelling: &[u8]) -> u32 {
    const kMultiplier: u64 = 0x9E3779B97F4A7C15;
    let len = spelling.len();
    let mut hash = ((len as u32).wrapping_add(1) as u64).wrapping_mul(kMultiplier);
    let mut tail = spelling;
    // A nonempty final group uses the same first and last four bytes
    // even when its length is exactly one word.
    while let Some((word, rest)) = tail.split_first_chunk::<8>() {
        if rest.is_empty() {
            break;
        }
        hash = (hash ^ u64::from_ne_bytes(*word)).wrapping_mul(kMultiplier);
        hash ^= hash >> 32;
        tail = rest;
    }
    let rest = if tail.len() >= 4 {
        let low = u32::from_ne_bytes(*tail.first_chunk::<4>().unwrap());
        let high = u32::from_ne_bytes(*tail.last_chunk::<4>().unwrap());
        (u64::from(high) << 32) | u64::from(low)
    } else if !tail.is_empty() {
        let n = tail.len();
        u64::from(tail[0]) | (u64::from(tail[n >> 1]) << 8) | (u64::from(tail[n - 1]) << 16)
    } else {
        0
    };
    hash = (hash ^ rest).wrapping_mul(kMultiplier);
    (hash >> 32) as u32
}

#[inline(always)]
fn eq_spelling(a: &[u8], b: &[u8]) -> bool {
    let n = a.len();
    if b.len() != n {
        return false;
    }
    if n >= 8 {
        if n <= 16 {
            return a.first_chunk::<8>() == b.first_chunk::<8>()
                && a.last_chunk::<8>() == b.last_chunk::<8>();
        }
        let (mut ac, mut bc) = (a, b);
        while let (Some((aw, ar)), Some((bw, br))) =
            (ac.split_first_chunk::<8>(), bc.split_first_chunk::<8>())
        {
            if u64::from_ne_bytes(*aw) != u64::from_ne_bytes(*bw) {
                return false;
            }
            ac = ar;
            bc = br;
            if ac.len() <= 8 {
                break;
            }
        }
        return a.last_chunk::<8>() == b.last_chunk::<8>();
    }
    if n >= 4 {
        return a.first_chunk::<4>() == b.first_chunk::<4>()
            && a.last_chunk::<4>() == b.last_chunk::<4>();
    }
    if n == 0 {
        return true;
    }
    a[0] == b[0] && a[n - 1] == b[n - 1] && (n < 3 || a[1] == b[1])
}

impl<'a> IdentifierTable<'a> {
    /// The table owns only its slots; records and spellings live in the arena,
    /// whose monotonic brand 'a keeps them live and in place.
    pub fn new(arena: MonotonicArena<'a>) -> Result<Self, BadAlloc> {
        Self::new_for_language(arena, SourceLanguage::Cxx, false)
    }

    /// Rust default-argument adapter above retains existing callers.
    pub fn new_for_language(
        arena: MonotonicArena<'a>,
        language: SourceLanguage,
        cxx20: bool,
    ) -> Result<Self, BadAlloc> {
        Self::new_for_mode(arena, language, cxx20, CEdition::C17, false)
    }

    pub fn new_for_mode(
        arena: MonotonicArena<'a>,
        language: SourceLanguage,
        cxx20: bool,
        c_edition: CEdition,
        gnu_c: bool,
    ) -> Result<Self, BadAlloc> {
        let slots = crate::compat::cpp_try!(CopySlotTable::new(kInitialSlots));
        Ok(Self {
            arena_: arena,
            language_: language,
            cxx20_: cxx20,
            c_edition_: c_edition,
            gnu_c_: gnu_c,
            slots_: slots,
        })
    }

    #[doc(hidden)]
    #[inline(never)]
    pub fn intern_node(&self, text: &[u8]) -> Result<ArenaNode<'a, Identifier>, InternError> {
        let hash = HashSpelling(text);
        if let Some(found) = self.slots_.find(hash, |found| {
            found.hash() == hash && eq_spelling(found.spelling_bytes(), text)
        }) {
            return Ok(found);
        }
        self.intern_slow(text, hash)
    }

    #[cold]
    #[inline(never)]
    fn intern_slow(
        &self,
        text: &[u8],
        hash: u32,
    ) -> Result<ArenaNode<'a, Identifier>, InternError> {
        let length = text.len() as u32;
        let count = self.slots_.count();
        if count == 0x7FFFFFFF {
            return Err(InternError::Limit(crate::compat::cpp_try!(
                LimitError::from_cstr(c"too many identifiers in one translation unit")
                    .map_err(InternError::Allocation)
            )));
        }
        let identifier =
            crate::compat::cpp_try!(Identifier::publish(self.arena_, text, hash, count, || {
                let mut kind = TokenKind(0);
                let keyword = if self.language_ == SourceLanguage::C {
                    FindCKeyword(text, length, self.c_edition_, self.gnu_c_, &mut kind)
                } else {
                    FindSimpleToken(text, length, &mut kind)
                };
                if keyword && (!IsCxx20Keyword(kind) || self.cxx20_) {
                    kind.0.wrapping_add(1)
                } else {
                    0
                }
            }));

        crate::compat::cpp_try!(
            self.slots_
                .insert(hash, identifier, |id| id.hash())
                .map_err(InternError::Allocation)
        );
        Ok(identifier)
    }

    #[doc(hidden)]
    #[inline(always)]
    pub fn intern_borrowed(&self, text: &[u8]) -> Result<&'a Identifier, InternError> {
        self.intern_node(text).map(ArenaNode::as_ref)
    }

    /// intern for a borrowed spelling; the length is text.len() as u32, as
    /// the C++ callers pass it.
    #[inline(always)]
    pub fn intern_bytes(&self, text: &[u8]) -> Result<&'a Identifier, InternError> {
        let length = text.len() as u32;
        self.intern_borrowed(&text[..length as usize])
    }

    /// The table's own reference to `identifier` when it is one of this
    /// table's entries, else `None` (no C++ counterpart: the C++ keeps the
    /// pointer itself). Probes from the identifier's stored hash and compares
    /// addresses: no spelling is hashed or compared and nothing is interned.
    #[inline]
    pub fn resident(&self, identifier: &Identifier) -> Option<&'a Identifier> {
        self.slots_
            .find(identifier.hash(), |found| {
                std::ptr::eq(found.as_ref(), identifier)
            })
            .map(ArenaNode::as_ref)
    }

    pub fn current_macros(&self, out: &mut Vec<&'a MacroDefinition>) -> Result<(), BadAlloc> {
        self.slots_.for_each(|identifier| {
            if let Some(definition) = identifier.as_ref().r#macro.get() {
                crate::compat::vector::push(out, definition)?;
            }
            Ok(())
        })
    }
}
