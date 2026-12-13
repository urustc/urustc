//! Translation of dev/src/syntax/parser.h.
#![forbid(unsafe_code)]
use super::ast_h::{Attribute, DeclSpecifier, Name, Slice, TemplateArgument};
use super::c_float_pragmas_h::CFloatPragmas;
use super::identifier_table_h::{Identifier, InternError};
use super::name_scopes_h::{NameCategory, ScopeRef};
use super::parser_state_h::{ParserFailure, ParserState, ParserThrown};
use super::pointer_map_h::PointerMap;
use super::preprocessor_h::SourcePositions;
use super::source_buffer_h::SourceFailure;
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::RefNode;
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::MaybeUninit;

/// A parser and all storage whose validity depends on a parse region.
pub struct ParserOwner<'a, E: ParserThrown = SourceFailure>(
    pub(super) crate::compat::stage::ManagedStage<'a, Parser<'a, E>>,
);
impl<'a, E: ParserThrown> std::ops::Deref for ParserOwner<'a, E> {
    type Target = Parser<'a, E>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<E: ParserThrown> std::ops::DerefMut for ParserOwner<'_, E> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.state_mut()
    }
}

// Rust embeds the C++ base. Derived members precede it in reverse source order
// so local label storage and failed_selection_inits_ are destroyed before ParserState.
pub struct Parser<'a, E = SourceFailure> {
    pub(super) local_label_count_: Cell<u32>,
    pub(super) local_label_bindings_: Slot<Vec<LocalLabelBinding<'a>>>,
    pub(super) local_label_indices_: Slot<PointerMap>,
    pub(super) failed_selection_inits_: Slot<Vec<u64>>,
    pub(super) reserved_call_: Cell<Option<&'a Identifier>>,
    pub(super) c_float_pragmas_: Cell<CFloatPragmas>,
    pub(super) c_contract_by_default_: bool,
    pub(super) c_before_c99_: bool,
    pub(super) c23_va_start_: *const Identifier,
    pub(super) source_positions_: Option<&'a dyn SourcePositions>,
    pub(super) in_c_extension_: Cell<bool>,
    pub(super) state: ParserState<'a, E>,
}

#[derive(Clone, Copy)]
pub(super) struct LocalLabelBinding<'a> {
    pub(super) name: &'a Identifier,
    pub(super) identity: &'a Identifier,
    pub(super) previous: u32,
}

pub(super) struct LocalLabelScope<'p, 'a, E> {
    parser: &'p Parser<'a, E>,
    pub(super) first: usize,
    restore: fn(&Parser<'a, E>, usize) -> Result<(), BadAlloc>,
}

impl<'p, 'a, E: ParserThrown> LocalLabelScope<'p, 'a, E> {
    /// restore performs the parser's label cleanup (restore_local_labels).
    pub(super) fn new(
        parser: &'p Parser<'a, E>,
        restore: fn(&Parser<'a, E>, usize) -> Result<(), BadAlloc>,
    ) -> Self {
        Self {
            parser,
            first: parser.local_label_bindings_.len(),
            restore,
        }
    }
}

impl<E> Drop for LocalLabelScope<'_, '_, E> {
    fn drop(&mut self) {
        if self.parser.local_label_bindings_.len() != self.first
            && (self.restore)(self.parser, self.first).is_err()
        {
            // PointerMap::set may grow even for an existing key. The C++
            // destructor is noexcept, so failure during restoration terminates.
            std::process::abort();
        }
    }
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn quiet_c_extensions(
        &self,
        token: &super::parse_token_stream_h::ParseToken,
    ) -> bool {
        self.in_c_extension_.get()
            || token.flags & super::parse_token_stream_h::kQuietSystemToken != 0
    }

    pub(super) fn set_c_contract_default(&mut self, enabled: bool) {
        self.c_contract_by_default_ = enabled;
    }

    pub(super) fn set_c_edition(
        &mut self,
        edition: CEdition,
        intern: impl FnOnce(&[u8]) -> Result<&'a Identifier, InternError>,
    ) -> Result<(), ParserFailure<E>> {
        self.c_before_c99_ = edition < CEdition::C99;
        self.c23_va_start_ = if edition >= CEdition::C23 {
            intern(b"__builtin_c23_va_start")?
        } else {
            std::ptr::null()
        };
        Ok(())
    }

    pub(super) fn set_source_positions(&mut self, positions: &'a dyn SourcePositions) {
        self.source_positions_ = Some(positions);
    }

    #[inline]
    pub(super) fn at_c_extension(&self) -> Result<bool, ParserFailure<E>> {
        Ok(self.state.c_source_
            && self
                .state
                .at_identifier_named(self.state.c_extension_ident())?)
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct TypeIdContext(pub u8);
impl TypeIdContext {
    pub(super) const General: Self = Self(0);
    pub(super) const TrailingReturn: Self = Self(1);
    pub(super) const CGenericAssociation: Self = Self(2);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CAlignment {
    Forbidden,
    Declaration,
    EndAttributes,
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct DeclContext(pub u8);
impl DeclContext {
    pub(super) const Namespace: Self = Self(0);
    pub(super) const Class: Self = Self(1);
    pub(super) const Block: Self = Self(2);
    pub(super) const CParameter: Self = Self(3);
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct DeclaratorMode(pub u8);
impl DeclaratorMode {
    pub(super) const Named: Self = Self(0);
    pub(super) const Parameter: Self = Self(1);
    pub(super) const Abstract: Self = Self(2);
    pub(super) const New: Self = Self(3);
    pub(super) const Conversion: Self = Self(4);
}

/// How the info records below hold their links into the tree (step K,
/// item C, contract 6.7). The raw grammar uses [`Raw`] (the default: raw
/// pointers, as the C++); a staged file uses [`Linked<'s>`], whose links are
/// handles of brand `'s`, so a record that a region fills cannot keep a node
/// of that region past it. The two forms have one layout (a handle is a
/// non-null pointer, `None` is null; `ArenaSlice` is a transparent
/// `Slice`): the migration seam (`compat/parser_bindings/staged.rs`) hands a
/// record of one form to a function of the other by a pointer cast, under
/// the contract written there. The trait is sealed by its private supertrait.
pub(super) trait InfoLinks: info_links::Sealed {
    /// A link to a `Name` (`SpecifierInfo::type_name`).
    type Name: Copy;
    /// A link to an `Attribute` list.
    type Attribute: Copy;
    /// An arena array of declaration specifiers.
    type Specifiers: Copy;
    const NO_NAME: Self::Name;
    const NO_ATTRIBUTE: Self::Attribute;
}
mod info_links {
    pub trait Sealed {}
}

/// The raw grammar's links: the C++ pointers.
pub(super) enum Raw {}
impl info_links::Sealed for Raw {}
impl InfoLinks for Raw {
    type Name = *const Name;
    type Attribute = *mut Attribute;
    type Specifiers = Slice<DeclSpecifier>;
    const NO_NAME: *const Name = std::ptr::null();
    const NO_ATTRIBUTE: *mut Attribute = std::ptr::null_mut();
}

/// A staged file's links, at brand `'s` (invariant, as the handles').
pub(super) struct Linked<'s>(PhantomData<fn(&'s ()) -> &'s ()>);
impl info_links::Sealed for Linked<'_> {}
impl<'s> InfoLinks for Linked<'s> {
    type Name = Option<RefNode<'s, Name>>;
    type Attribute = Option<RefNode<'s, Attribute>>;
    type Specifiers = ArenaSlice<'s, DeclSpecifier>;
    const NO_NAME: Option<RefNode<'s, Name>> = None;
    const NO_ATTRIBUTE: Option<RefNode<'s, Attribute>> = None;
}

pub(super) struct CParameterPrefix<L: InfoLinks = Raw> {
    pub(super) opening: u32,
    pub(super) first_parameter: u32,
    pub(super) attributes: L::Attribute,
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct NameMode(pub u8);
impl NameMode {
    pub(super) const Expression: Self = Self(0);
    pub(super) const Declarator: Self = Self(1);
    pub(super) const Member: Self = Self(2);
    pub(super) const Type: Self = Self(3);
    pub(super) const Namespace: Self = Self(4);
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct PrefixState(pub u8);
impl PrefixState {
    pub(super) const Unqualified: Self = Self(0);
    pub(super) const Known: Self = Self(1);
    pub(super) const Dependent: Self = Self(2);
    pub(super) const Unknown: Self = Self(3);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct NameInfo<'a> {
    pub(super) category: NameCategory,
    pub(super) prefix: PrefixState,
    pub(super) prefix_specialization: bool,
    pub(super) prefix_dependent: bool,
    pub(super) template_member: bool,
    pub(super) prefix_approximate: bool,
    pub(super) prefix_uncertain: bool,
    pub(super) approximate: bool,
    pub(super) dependent: bool,
    pub(super) specialization: bool,
    // Keep the C++ layout. The actual prefix arguments are borrowed in
    // PrefixArguments next to this record during name resolution.
    prefix_argument_count: u32,
    pub(super) scope: Option<ScopeRef<'a>>,
    pub(super) prefix_scope: Option<ScopeRef<'a>>,
    prefix_arguments: *const TemplateArgument,
}

impl CppDefault for NameInfo<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub(super) struct SpecifierInfo<'a, L: InfoLinks = Raw> {
    pub(super) has_type: bool,
    pub(super) c_auto_type: bool,
    pub(super) c_auto_storage: bool,
    pub(super) has_typedef: bool,
    pub(super) has_friend: bool,
    pub(super) defines_type: bool,
    pub(super) type_scope: Option<ScopeRef<'a>>,
    pub(super) type_template_member: bool,
    pub(super) type_name: L::Name,
    pub(super) type_name_info: NameInfo<'a>,
    pub(super) type_mentions: bool,
    pub(super) only_int: bool,
    pub(super) sign_only: bool,
    pub(super) complex_only: bool,
}
impl<L: InfoLinks> Clone for SpecifierInfo<'_, L> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<L: InfoLinks> Copy for SpecifierInfo<'_, L> {}
impl<L: InfoLinks> CppDefault for SpecifierInfo<'_, L> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub(super) struct DeclarationList<'info, 'a, L: InfoLinks = Raw> {
    pub(super) specifiers: L::Specifiers,
    pub(super) info: &'info SpecifierInfo<'a, L>,
    pub(super) attributes: L::Attribute,
    pub(super) location: u32,
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct TemplateIdChoice(pub u8);
impl TemplateIdChoice {
    pub(super) const No: Self = Self(0);
    pub(super) const Yes: Self = Self(1);
    pub(super) const Maybe: Self = Self(2);
    pub(super) const MaybeCall: Self = Self(3);
}

impl<'a, E: ParserThrown> Parser<'a, E> {
    pub(super) fn collect_attributes(
        this: &Self,
        list: *mut *mut Attribute,
        standard: *mut bool,
        alignment: CAlignment,
        collect_attribute_specifiers: impl FnOnce(
            &Self,
            *mut *mut Attribute,
            *mut bool,
            CAlignment,
        ) -> Result<bool, ParserFailure<E>>,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(!this.state.at_attribute(0)?
            || collect_attribute_specifiers(this, list, standard, alignment)?)
    }

    pub(super) fn name_starts_here(&self) -> Result<bool, ParserFailure<E>> {
        let tokens = self.state.tokens();
        Ok(self.state.at_name_identifier(0)?
            || (tokens.at(TokenKind::OP_COLON2, 0)? && tokens.at_identifier(1)?))
    }

    pub(super) fn is_coroutine_keyword(
        this: &Self,
        token: &super::parse_token_stream_h::ParseToken,
        kind: TokenKind,
        keyword: *const Identifier,
        coroutine_operator: impl FnOnce(&Self, *const Identifier) -> Result<bool, ParserFailure<E>>,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(token.is(kind)
            || (this.state.hosted_
                && token.is_identifier()
                && token.identifier == keyword
                && coroutine_operator(this, keyword)?))
    }
}

// Non-inline member declarations remain owned by their frozen implementation
// files. Rust has no separate inherent method declarations: the full original
// declaration catalogue and defaults are retained in this source's review,
// with their implementation owners. No grammar stubs are supplied here.

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for PrefixState {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for NameInfo<'_> {
    const ZEROED: Self = Self {
        category: crate::compat::zeroed::Zeroed::ZEROED,
        prefix: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_specialization: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_dependent: crate::compat::zeroed::Zeroed::ZEROED,
        template_member: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_approximate: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_uncertain: crate::compat::zeroed::Zeroed::ZEROED,
        approximate: crate::compat::zeroed::Zeroed::ZEROED,
        dependent: crate::compat::zeroed::Zeroed::ZEROED,
        specialization: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_argument_count: crate::compat::zeroed::Zeroed::ZEROED,
        scope: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_scope: crate::compat::zeroed::Zeroed::ZEROED,
        prefix_arguments: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl<L: InfoLinks> crate::compat::zeroed::Zeroed for SpecifierInfo<'_, L> {
    const ZEROED: Self = Self {
        has_type: crate::compat::zeroed::Zeroed::ZEROED,
        c_auto_type: crate::compat::zeroed::Zeroed::ZEROED,
        c_auto_storage: crate::compat::zeroed::Zeroed::ZEROED,
        has_typedef: crate::compat::zeroed::Zeroed::ZEROED,
        has_friend: crate::compat::zeroed::Zeroed::ZEROED,
        defines_type: crate::compat::zeroed::Zeroed::ZEROED,
        type_scope: crate::compat::zeroed::Zeroed::ZEROED,
        type_template_member: crate::compat::zeroed::Zeroed::ZEROED,
        type_name: L::NO_NAME,
        type_name_info: crate::compat::zeroed::Zeroed::ZEROED,
        type_mentions: crate::compat::zeroed::Zeroed::ZEROED,
        only_int: crate::compat::zeroed::Zeroed::ZEROED,
        sign_only: crate::compat::zeroed::Zeroed::ZEROED,
        complex_only: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
