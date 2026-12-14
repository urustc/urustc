//! Translation of dev/src/preprocess/macro/macro_definition.h.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::identifier_table_h::Identifier;
use super::pp_token_h::{PPTokenHead, PPTokenTail, StablePPToken};
use super::preprocess_error_h::PreprocessError;
use super::source_buffer_h::SourceFailure;
use crate::compat::BadAlloc;
use crate::compat::arena_link::RequiredLink;
use crate::compat::arena_slice::{
    PackedBytes, PackedLinkedTriple, PackedTokenRecord, StoredLinkedTriple, StoredTokenRecord,
};
use std::cell::{Cell, RefCell};

// Fixed-underlying C++ enums also permit unnamed byte values.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BuiltinMacro(pub u8);
impl BuiltinMacro {
    pub const None: Self = Self(0);
    pub const File: Self = Self(1);
    pub const BaseFile: Self = Self(2);
    pub const Line: Self = Self(3);
    pub const Counter: Self = Self(4);
    pub const HasCppAttribute: Self = Self(5);
    pub const HasCAttribute: Self = Self(6);
    pub const HasAttribute: Self = Self(7);
    pub const HasInclude: Self = Self(8);
    pub const HasIncludeNext: Self = Self(9);
    pub const HasEmbed: Self = Self(10);
    pub const HasBuiltin: Self = Self(11);
    pub const HasFeature: Self = Self(12);
    pub const HasExtension: Self = Self(13);
    pub const HasWarning: Self = Self(14);
    pub const HasDeclspecAttribute: Self = Self(15);
    pub const HasConstexprBuiltin: Self = Self(16);
    pub const HasRmwBuiltin: Self = Self(17);
    pub const BuildingModule: Self = Self(18);
    pub const IsIdentifier: Self = Self(19);
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ReplacementRole(pub u8);
impl ReplacementRole {
    pub const Token: Self = Self(0);
    pub const Parameter: Self = Self(1);
    pub const RawParameter: Self = Self(2);
    pub const Stringize: Self = Self(3);
    pub const StringizedParameter: Self = Self(4);
    pub const Paste: Self = Self(5);
    pub const CommaPaste: Self = Self(6);
    pub const VaOpt: Self = Self(7);
    pub const StringizeVaOpt: Self = Self(8);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementTail {
    pub hide_set: u32,
    pub origin: u32,
    pub role: ReplacementRole,
    pub parameter: u32,
}

/// Draft replacement token with `'a` lifetimes (48 bytes, `Copy`), placed
/// directly into the monotonic arena as `ReplacementToken` via `EraseInArena`.
pub type DraftReplacementToken<'a> =
    PackedTokenRecord<'a, PPTokenHead, Identifier, ReplacementTail>;

/// Non-`Copy` arena-stored replacement token with the exact 48-byte C++ layout.
#[repr(transparent)]
pub struct ReplacementToken(StoredTokenRecord<PPTokenHead, Identifier, ReplacementTail>);

const _: () = {
    assert!(size_of::<DraftReplacementToken<'static>>() == urc_memory::host_layout(40, 48));
    assert!(size_of::<ReplacementToken>() == urc_memory::host_layout(40, 48));
    assert!(align_of::<ReplacementToken>() == size_of::<usize>());
};

impl ReplacementToken {
    #[inline(always)]
    pub fn token(&self) -> StablePPToken<'_> {
        let unpacked = self.0.unpack();
        StablePPToken {
            record: PackedTokenRecord {
                span: unpacked.span,
                identifier: unpacked.identifier,
                tail: PPTokenTail {
                    hide_set: unpacked.tail.hide_set,
                    origin: unpacked.tail.origin,
                },
            },
        }
    }

    #[inline(always)]
    pub const fn role(&self) -> ReplacementRole {
        self.0.tail().role
    }

    #[inline(always)]
    pub const fn parameter(&self) -> u32 {
        self.0.tail().parameter
    }
}

pub const kParameterExpanded: u8 = 1;
pub const kParameterRaw: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroOrigin {
    pub location: u32,
    pub written_first: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroFlags {
    pub function_like: bool,
    pub variadic: bool,
    pub has_va_opt: bool,
    pub has_paste: bool,
    pub builtin: BuiltinMacro,
}

pub type MacroDefinitionDraft<'a> = PackedLinkedTriple<
    'a,
    Identifier,
    MacroOrigin,
    StoredTokenRecord<PPTokenHead, Identifier, ReplacementTail>,
    u32,
    RequiredLink<Identifier>,
    u8,
    MacroFlags,
>;

pub type MacroDefinition = StoredLinkedTriple<
    Identifier,
    MacroOrigin,
    StoredTokenRecord<PPTokenHead, Identifier, ReplacementTail>,
    u32,
    RequiredLink<Identifier>,
    u8,
    MacroFlags,
>;

const _: () = {
    assert!(size_of::<MacroDefinition>() == urc_memory::host_layout(40, 56));
    assert!(align_of::<MacroDefinition>() == size_of::<usize>());
};

/// Safe accessors matching the original C++ `MacroDefinition` members.
#[inline(always)]
pub fn macro_body_token(
    slot: &StoredTokenRecord<PPTokenHead, Identifier, ReplacementTail>,
) -> StablePPToken<'_> {
    let unpacked = slot.unpack();
    StablePPToken {
        record: PackedTokenRecord {
            span: unpacked.span,
            identifier: unpacked.identifier,
            tail: PPTokenTail {
                hide_set: unpacked.tail.hide_set,
                origin: unpacked.tail.origin,
            },
        },
    }
}

/// Returned token records are stabilized for `'a` (their spellings and
/// identifiers live for `'a`).
pub trait DefinitionTokens<'a> {
    fn next(&mut self) -> Result<StablePPToken<'a>, DefinitionFailure>;
    fn copy_written_macro_spelling(
        &mut self,
        arena: MonotonicArena<'a>,
    ) -> Result<&'a [u8], DefinitionFailure>;
    fn check_va_opt(&self, location: u32) -> Result<(), DefinitionFailure>;
    fn allow_va_args(&mut self, allow: bool) -> Result<(), DefinitionFailure>;
}

// The protected, nonvirtual base destructor follows concrete members.
pub struct DefinitionTokensBase;
impl Drop for DefinitionTokensBase {
    fn drop(&mut self) {}
}

/// Exact 16-byte written-spelling record (`slot: u32`, `len: u32`, `ptr: NonNull<u8>`).
pub(super) type WrittenSpelling<'a> = PackedBytes<'a, u32>;

const _: () = assert!(size_of::<WrittenSpelling<'static>>() == urc_memory::host_layout(12, 16));

// Each Parameter, RawParameter and Stringize entry of body_ names a slot of
// parameters_ (parameter < parameters_.len()): assign_function_like_roles
// gives those roles (assign_paste_roles turns Parameter into RawParameter)
// only from a nonzero parameter_slot, which parse_parameters sets to one past
// the identifier's index in parameters_ and parse's slot guard clears; parse
// refills both vectors for each definition.
pub struct MacroDefinitionParser<'a> {
    pub(super) arena_: MonotonicArena<'a>,
    pub(super) va_args_: &'a Identifier,
    pub(super) hosted_: bool,
    pub(super) assembler_: bool,
    // Rust drops fields forward. Keep written, parameters and body in destruction order.
    // Cells let ParameterSlotsGuard observe the live vector through parsing,
    // without an overlapping mutable reference to the parser or its vector.
    pub(super) written_: RefCell<Vec<WrittenSpelling<'a>>>,
    pub(super) parameters_: RefCell<Vec<&'a Identifier>>,
    pub(super) body_: RefCell<Vec<DraftReplacementToken<'a>>>,
    pub(super) variadic_: Cell<bool>,
}

impl<'a> MacroDefinitionParser<'a> {
    /// The arena handle owns all returned records until drop.
    pub fn new(
        arena: MonotonicArena<'a>,
        va_args: ArenaNode<'a, Identifier>,
        hosted: bool,
        assembler: bool,
    ) -> Self {
        Self {
            arena_: arena,
            va_args_: va_args.as_ref(),
            hosted_: hosted,
            assembler_: assembler,
            written_: RefCell::new(Vec::new()),
            parameters_: RefCell::new(Vec::new()),
            body_: RefCell::new(Vec::new()),
            variadic_: Cell::new(false),
        }
    }
}

#[derive(Debug)]
pub enum DefinitionFailure {
    Allocation(BadAlloc),
    Preprocess(PreprocessError),
    Source(SourceFailure),
    // LineTokens forwards SourceStack's complete exception set without a
    // catch, allocation, reset, or loss of the original payload.
    Expansion(super::macro_expander_h::ExpansionFailure),
}
impl From<BadAlloc> for DefinitionFailure {
    fn from(value: BadAlloc) -> Self {
        Self::Allocation(value)
    }
}
