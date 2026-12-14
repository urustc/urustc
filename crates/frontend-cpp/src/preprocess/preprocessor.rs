#![forbid(unsafe_code)]
//! Translation of dev/src/preprocess/preprocessor.h.

use super::arena_h::{ArenaNode, MonotonicArena};
use super::c_float_pragmas_h::{CFloatPragma, CPragmaSetting};
use super::controlling_expression_h::{ControllingExpressionEvaluator, MacroDefinitionQueryBase};
use super::feature_probes_h::FeatureModes;
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::identifier_table_h::{Identifier, IdentifierTable};
use super::macro_definition_h::{
    DefinitionFailure, DefinitionTokens, DefinitionTokensBase, MacroDefinition,
    MacroDefinitionParser,
};
use super::macro_expander_h::{
    ExpansionFailure, MacroExpander, MacroExpansionCounters, MacroExpansionState,
};
use super::number_literal_h::NumberDialect;
use super::pp_lexer_h::MacroSpellingScratch;
use super::pp_token_cursor_h::PPTokenCursorBase;
use super::pp_token_h::{PPToken, StablePPToken};
use super::preprocessor_names_h::PreprocessorNames;
use super::source_files_h::{FileIdentity, SourceFileHandle, SourceFiles, SourceInclusion};
use super::source_language_h::CEdition;
use super::source_stack_h::SourceStack;
use super::telemetry_h::Counter;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::CompactBytes;
use crate::compat::bit_vector::BitVector;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::hash_map::UnorderedMap;
use crate::compat::ordered_map::OrderedMap;
use crate::compat::{BadAlloc, CppDefault};
use std::{
    cell::{Cell, Ref, RefCell},
    ffi::CStr,
};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtensionWarnings {
    Disabled,
    Pedantic,
    Errors,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceOption {
    Default,
    Enabled,
    Disabled,
}

#[derive(Clone, Copy)]
pub struct SourceLexOptions {
    pub trigraphs: SourceOption,
    pub splice_errors: SourceOption,
    pub warnings_as_errors: bool,
    pub suppress_warnings: bool,
    pub warn_spaced_splices: bool,
}

impl Default for SourceLexOptions {
    fn default() -> Self {
        Self {
            trigraphs: SourceOption::Default,
            splice_errors: SourceOption::Default,
            warnings_as_errors: false,
            suppress_warnings: false,
            warn_spaced_splices: true,
        }
    }
}

// Rust destroys members forward. Physically reverse owning fields, retaining
// every original name and its scope. new evaluates initializers in C++ order.
pub struct PreprocessorOptions {
    pub source_lex: SourceLexOptions,
    pub command_line: ByteString,
    pub warn_system_headers: bool,
    pub extension_warnings: ExtensionWarnings,
    pub strict: bool,
    pub c_edition: CEdition,
    pub cxx_edition: u8,
    pub modes: FeatureModes,
    pub builtin_declarations: ByteString,
    pub host_predefines: ByteString,
    pub missing_headers_note: ByteString,
    pub system_include_paths: Vec<ByteString>,
    pub sse_level: u8,
    pub popcnt: bool,
    pub sse2: bool,
    pub sse: bool,
    pub ms_anonymous_structs: bool,
    pub short_wchar: bool,
    pub plain_char_unsigned: bool,
    pub literals: NumberDialect,
    pub keep_comments: bool,
    pub assembler: bool,
    pub hosted: bool,
    pub embed_paths: Vec<ByteString>,
    pub quote_include_paths: Vec<ByteString>,
    pub include_paths: Vec<ByteString>,
    pub time: ByteString,
    pub date: ByteString,
    pub author: ByteString,
    pub target: super::target_model_h::Target,
    pub atomics_enabled: bool,
    pub c_contract_by_default: bool,
    pub c_freestanding: bool,
    pub language: super::source_language_h::SourceLanguage,
}

impl Default for PreprocessorOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl PreprocessorOptions {
    pub fn new() -> Self {
        Self {
            language: super::source_language_h::SourceLanguage::Cxx,
            target: super::target_model_h::Target::Linux,
            c_freestanding: false,
            c_contract_by_default: false,
            atomics_enabled: true,
            author: ByteString::new(),
            date: ByteString::new(),
            time: ByteString::new(),
            include_paths: Vec::new(),
            quote_include_paths: Vec::new(),
            embed_paths: Vec::new(),
            hosted: false,
            assembler: false,
            keep_comments: false,
            literals: NumberDialect::Cxx11,
            plain_char_unsigned: false,
            short_wchar: false,
            ms_anonymous_structs: false,
            sse: true,
            sse2: true,
            popcnt: false,
            sse_level: 0,
            system_include_paths: Vec::new(),
            missing_headers_note: ByteString::new(),
            host_predefines: ByteString::new(),
            builtin_declarations: ByteString::new(),
            modes: FeatureModes::default(),
            cxx_edition: 11,
            c_edition: CEdition::C17,
            strict: false,
            extension_warnings: ExtensionWarnings::Disabled,
            warn_system_headers: false,
            source_lex: SourceLexOptions::default(),
            command_line: ByteString::new(),
        }
    }
}

impl PreprocessorOptions {
    pub fn iso_c_before_c99(&self) -> bool {
        self.language == super::source_language_h::SourceLanguage::C
            && self.strict
            && self.c_edition < CEdition::C99
    }

    pub fn diagnose_pre_c23_binary_literals(&self) -> bool {
        self.language == super::source_language_h::SourceLanguage::C
            && self.c_edition < CEdition::C23
            && self.extension_warnings != ExtensionWarnings::Disabled
    }

    pub fn gnu_c(&self) -> bool {
        self.language == super::source_language_h::SourceLanguage::C && !self.strict
    }

    pub fn diagnose_cxx_extensions(&self) -> bool {
        self.strict || self.extension_warnings != ExtensionWarnings::Disabled
    }
}

pub trait SourcePositions {
    fn file_of(&self, location: u32) -> Result<ByteString, StringError>;
    fn line_of(&self, location: u32) -> Result<u64, BadAlloc>;
    fn column_of(&self, location: u32) -> Result<u64, BadAlloc>;
    fn in_system_header(&self, location: u32) -> bool;
    fn allow_cxx_extension(
        &self,
        location: u32,
        edition: u8,
        message: &CStr,
        suppressible_in_headers: bool,
    ) -> Result<bool, ExpansionFailure>;
    fn allow_c_extension(
        &self,
        location: u32,
        edition: CEdition,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure>;
    fn allow_gnu_c_extension(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<bool, ExpansionFailure>;
    fn diagnose_c23_literal_ucn(&self, location: u32) -> Result<(), ExpansionFailure>;
    fn diagnose_c23_binary_literal(&self, token: &PPToken) -> Result<(), ExpansionFailure>;
    fn diagnose_c90_hex_float(&self, location: u32) -> Result<(), ExpansionFailure>;
}

// Protected nonvirtual base destruction follows the concrete members.
pub(crate) struct SourcePositionsBase;
impl Drop for SourcePositionsBase {
    fn drop(&mut self) {}
}

pub trait VisibilityPragmaObserver {
    fn note_visibility_pragma(&self, pragma: VisibilityPragma) -> Result<(), BadAlloc>;
}

pub trait CFloatPragmaObserver {
    fn note_c_float_pragma(
        &self,
        pragma: CFloatPragma,
        setting: CPragmaSetting,
    ) -> Result<(), BadAlloc>;
}

#[repr(C)]
pub struct PreprocessorCounters {
    pub source_tokens: Counter,
    pub directives: Counter,
    pub skipped_directives: Counter,
    pub includes: Counter,
    pub guarded_skips: Counter,
    pub files: Counter,
    pub source_bytes: Counter,
    pub identifiers: Counter,
    pub arena_bytes: Counter,
    pub expansion: MacroExpansionCounters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Conditional {
    pub(super) location: u32,
    pub(super) taken: bool,
    pub(super) in_else: bool,
}

pub(super) struct MacroQuery<'env, 'tu> {
    pub(super) identifiers_: &'env IdentifierTable<'tu>,
    pub(super) base_: MacroDefinitionQueryBase,
}

impl<'env, 'tu> MacroQuery<'env, 'tu> {
    pub(super) fn new(identifiers: &'env IdentifierTable<'tu>) -> Self {
        Self {
            identifiers_: identifiers,
            base_: MacroDefinitionQueryBase,
        }
    }
}

pub(super) struct LineTokens<'p, 's, 'e, 'env, 'tu> {
    core_: &'p PreprocessorCore<'env, 'tu>,
    pub(super) source_: &'s mut SourceStack<'e, 'tu>,
    base_: DefinitionTokensBase,
}

impl<'p, 's, 'e, 'env, 'tu> LineTokens<'p, 's, 'e, 'env, 'tu> {
    pub(super) fn new(
        core: &'p PreprocessorCore<'env, 'tu>,
        source: &'s mut SourceStack<'e, 'tu>,
    ) -> Self {
        if core.shared_.modes_.language == 0 {
            source.capture_macro_spelling(Some(core.shared_.macro_spelling_));
        }
        Self {
            core_: core,
            source_: source,
            base_: DefinitionTokensBase,
        }
    }

    #[inline(always)]
    pub(super) fn core(&self) -> &'p PreprocessorCore<'env, 'tu> {
        self.core_
    }
}

impl Drop for LineTokens<'_, '_, '_, '_, '_> {
    fn drop(&mut self) {
        if self.core_.shared_.modes_.language == 0 {
            self.source_.capture_macro_spelling(None);
        }
    }
}

impl<'tu> DefinitionTokens<'tu> for LineTokens<'_, '_, '_, '_, 'tu> {
    fn next(&mut self) -> Result<StablePPToken<'tu>, DefinitionFailure> {
        self.source_
            .next_in_line()
            .copied()
            .map_err(DefinitionFailure::Expansion)
    }

    fn copy_written_macro_spelling(
        &mut self,
        arena: MonotonicArena<'tu>,
    ) -> Result<&'tu [u8], DefinitionFailure> {
        self.source_.copy_written_macro_spelling(arena)
    }

    fn check_va_opt(&self, location: u32) -> Result<(), DefinitionFailure> {
        self.check_va_opt_at(location)
            .map_err(DefinitionFailure::Expansion)
    }

    fn allow_va_args(&mut self, allow: bool) -> Result<(), DefinitionFailure> {
        self.source_.allow_va_args(allow);
        Ok(())
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MacroPragma {
    None,
    Push,
    Pop,
}

// Live nodes can move from a saved stack to the free list and back. Their
// addresses stay stable in the monotonic arena, and reuse changes only these
// two interior cells.
pub(super) struct SavedMacro<'tu> {
    pub(super) binding: Link<MacroDefinition>,
    pub(super) next: Cell<Option<ArenaNode<'tu, SavedMacro<'tu>>>>,
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct SavedMacroLink<'tu>(pub(super) Option<ArenaNode<'tu, SavedMacro<'tu>>>);

impl CppDefault for SavedMacroLink<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

const _: () = {
    assert!(size_of::<SavedMacro<'static>>() == 2 * size_of::<usize>());
    assert!(size_of::<SavedMacroLink<'static>>() == size_of::<*mut ()>());
};

#[derive(Default)]
pub(super) struct SavedMacroHash;

impl FlatMapHash<u32> for SavedMacroHash {
    fn hash(&self, id: &u32) -> u64 {
        u64::from(*id)
    }
}

/// Shared translation-unit preprocessor state borrowed across the stack layers
/// inside `Preprocessor::with_preprocessor_owned`. Owns no `'env`-branded drop
/// glue so sibling references remain valid for all of `'env`.
pub(super) struct PreprocessorShared<'env, 'tu> {
    // Owning directive buffers in reverse C++ declaration order so both early
    // unwind and `release_directive_buffers` release in exact C++ order.
    pub(super) extension_group_changes_: RefCell<OrderedMap<u32, u8>>,
    pub(super) saved_extension_groups_: RefCell<Vec<u8>>,
    pub(super) ignored_extension_groups_: Cell<u8>,
    pub(super) suppress_warnings_: bool,
    pub(super) warnings_as_errors_: bool,
    pub(super) warn_system_headers_: bool,
    pub(super) splice_errors_: bool,
    pub(super) extension_warnings_: ExtensionWarnings,
    pub(super) free_saved_macros_: Cell<Option<ArenaNode<'tu, SavedMacro<'tu>>>>,
    pub(super) saved_macros_: RefCell<FlatMap<u32, SavedMacroLink<'tu>, SavedMacroHash>>,
    pub(super) pack_stack_: RefCell<Vec<u32>>,
    pub(super) pack_: Cell<u32>,
    pub(super) finished_: Cell<bool>,
    pub(super) guarded_skips_: Cell<Counter>,
    pub(super) includes_: Cell<Counter>,
    pub(super) skipped_directives_: Cell<Counter>,
    pub(super) directives_: Cell<Counter>,
    pub(super) line_tokens_: RefCell<Vec<StablePPToken<'tu>>>,
    // Unit is a zero-sized map payload: same cached-hash node, key, bucket,
    // growth and destruction as the original unique-key unordered_set.
    pub(super) once_files_: RefCell<UnorderedMap<FileIdentity, ()>>,
    pub(super) skipped_sections_: RefCell<BitVector>,
    pub(super) conditionals_: RefCell<Vec<Conditional>>,
    pub(super) wasm_attributes_: bool,
    pub(super) modes_: FeatureModes,
    pub(super) assembler_: bool,
    pub(super) hosted_: bool,
    pub(super) missing_headers_note_: RefCell<ByteString>,
    pub(super) system_paths_: Cell<usize>,
    pub(super) angle_paths_: Cell<usize>,
    pub(super) embed_dependencies_: RefCell<Vec<(ByteString, bool)>>,
    pub(super) embed_paths_: RefCell<Vec<ByteString>>,
    pub(super) include_paths_: RefCell<Vec<ByteString>>,
    pub(super) builtin_end_: Cell<u32>,
    pub(super) builtin_begin_: Cell<u32>,
    pub(super) host_predefines_end_: Cell<u32>,
    pub(super) host_predefines_begin_: Cell<u32>,
    pub(super) command_line_end_: Cell<u32>,
    pub(super) command_line_begin_: Cell<u32>,
    pub(super) base_file_literal_: Cell<Option<CompactBytes<'tu>>>,
    pub(super) predefined_: Cell<Option<SourceFileHandle<'tu>>>,
    pub(super) current_file_: Cell<Option<SourceFileHandle<'tu>>>,
    pub(super) current_inclusion_: Cell<u32>,
    pub(super) current_search_index_: Cell<i32>,
    pub(super) current_base_: Cell<u32>,
    pub(super) macro_spelling_: &'tu RefCell<MacroSpellingScratch>,
    pub(super) macro_state_: MacroExpansionState,
    pub(super) files_: &'env SourceFiles<'tu>,
    pub(super) names_: &'env PreprocessorNames<'tu>,
    pub(super) identifiers_: &'env IdentifierTable<'tu>,
    pub(super) arena_: MonotonicArena<'tu>,
    pub(super) visibility_pragma_observer_: Cell<Option<&'env dyn VisibilityPragmaObserver>>,
    pub(super) visibility_pragma_stack_: &'env RefCell<Vec<VisibilityPragma>>,
    pub(super) visibility_pragma_: Cell<VisibilityPragma>,
    pub(super) float_pragma_observer_: Cell<Option<&'env dyn CFloatPragmaObserver>>,
}

impl<'env, 'tu> PreprocessorShared<'env, 'tu> {
    pub(super) fn extension_group(edition: u8) -> u8 {
        (1u32 << ((i32::from(edition) - 11) / 3)) as u8
    }

    #[inline(always)]
    pub(super) fn position_fields(&self) -> PositionFields<'_, 'env, 'tu> {
        PositionFields { shared: self }
    }

    /// Release directive-owned buffers before `PreprocessorCursor::expander_`
    /// drops, matching C++ reverse member destruction order.
    pub(super) fn release_directive_buffers(&self) {
        drop(std::mem::take(
            &mut *self.extension_group_changes_.borrow_mut(),
        ));
        drop(std::mem::take(
            &mut *self.saved_extension_groups_.borrow_mut(),
        ));
        drop(std::mem::replace(
            &mut *self.saved_macros_.borrow_mut(),
            FlatMap::new(),
        ));
        drop(std::mem::take(&mut *self.pack_stack_.borrow_mut()));
        drop(std::mem::take(&mut *self.line_tokens_.borrow_mut()));
        drop(std::mem::replace(
            &mut *self.once_files_.borrow_mut(),
            UnorderedMap::new(),
        ));
        drop(std::mem::replace(
            &mut *self.skipped_sections_.borrow_mut(),
            BitVector::new(),
        ));
        drop(std::mem::take(&mut *self.conditionals_.borrow_mut()));
        drop(std::mem::replace(
            &mut *self.missing_headers_note_.borrow_mut(),
            ByteString::new(),
        ));
        drop(std::mem::take(&mut *self.embed_dependencies_.borrow_mut()));
        drop(std::mem::take(&mut *self.embed_paths_.borrow_mut()));
        drop(std::mem::take(&mut *self.include_paths_.borrow_mut()));
        drop(std::mem::take(&mut *self.macro_spelling_.borrow_mut()));
    }
}

/// The owner fields that the const position and extension queries read.
#[derive(Clone, Copy)]
pub struct PositionFields<'p, 'env, 'tu> {
    shared: &'p PreprocessorShared<'env, 'tu>,
}

impl<'p, 'env, 'tu> PositionFields<'p, 'env, 'tu> {
    #[inline(always)]
    pub(super) fn files(self) -> &'env SourceFiles<'tu> {
        self.shared.files_
    }
    #[inline(always)]
    pub(super) fn modes(self) -> &'p FeatureModes {
        &self.shared.modes_
    }
    #[inline(always)]
    pub(super) fn extension_group_changes(self) -> Ref<'p, OrderedMap<u32, u8>> {
        self.shared.extension_group_changes_.borrow()
    }
    #[inline(always)]
    pub(super) fn extension_warnings(self) -> ExtensionWarnings {
        self.shared.extension_warnings_
    }
    #[inline(always)]
    pub(super) fn warn_system_headers(self) -> bool {
        self.shared.warn_system_headers_
    }
    #[inline(always)]
    pub(super) fn splice_errors(self) -> bool {
        self.shared.splice_errors_
    }
    #[inline(always)]
    pub(super) fn inclusion_at(self, location: u32) -> Ref<'env, SourceInclusion<'tu>> {
        self.files().inclusion_at(location)
    }
}

pub(super) struct PreprocessorPositions<'env, 'tu> {
    shared_: &'env PreprocessorShared<'env, 'tu>,
    pub(super) base: SourcePositionsBase,
}

impl<'env, 'tu> PreprocessorPositions<'env, 'tu> {
    pub(super) fn new(shared: &'env PreprocessorShared<'env, 'tu>) -> Self {
        Self {
            shared_: shared,
            base: SourcePositionsBase,
        }
    }

    #[inline(always)]
    pub(super) fn fields(&self) -> PositionFields<'_, 'env, 'tu> {
        self.shared_.position_fields()
    }
}

/// Shared non-cursor preprocessor services (positions, diagnostics, counters,
/// directives, macro bindings, pragma observers) that coexist with an active
/// exclusive `PreprocessorCursor` without aliasing `Preprocessor`.
pub(crate) struct PreprocessorCore<'env, 'tu> {
    pub(super) shared_: &'env PreprocessorShared<'env, 'tu>,
    pub(super) macro_query_: &'env MacroQuery<'env, 'tu>,
    pub(super) positions_: &'env PreprocessorPositions<'env, 'tu>,
    pub(super) evaluator_: &'env ControllingExpressionEvaluator<'env, ExpansionFailure>,
    pub(super) definition_parser_: &'env MacroDefinitionParser<'tu>,
}

impl<'env, 'tu> PreprocessorCore<'env, 'tu> {
    #[inline(always)]
    pub(crate) fn positions(&self) -> &'env dyn SourcePositions {
        self.positions_
    }

    #[inline(always)]
    pub(crate) fn identifiers(&self) -> &'env IdentifierTable<'tu> {
        self.shared_.identifiers_
    }

    #[inline(always)]
    pub(crate) fn identifiers_ptr(&self) -> *mut IdentifierTable<'tu> {
        std::ptr::from_ref(self.shared_.identifiers_).cast_mut()
    }

    #[inline(always)]
    pub(crate) fn pack_state_ptr(&self) -> *const u32 {
        self.shared_.pack_.as_ptr().cast_const()
    }

    /// The `#pragma pack` state, shared for the environment's lifetime.
    #[inline(always)]
    pub(crate) fn pack_state(&self) -> &'env Cell<u32> {
        &self.shared_.pack_
    }

    #[inline(always)]
    pub(crate) fn builtin_begin(&self) -> u32 {
        self.shared_.builtin_begin_.get()
    }

    #[inline(always)]
    pub(crate) fn builtin_end(&self) -> u32 {
        self.shared_.builtin_end_.get()
    }

    pub(crate) fn observe_c_float_pragma(&self, observer: &'env dyn CFloatPragmaObserver) {
        self.shared_.float_pragma_observer_.set(Some(observer));
    }

    pub(crate) fn observe_visibility_pragma(&self, observer: &'env dyn VisibilityPragmaObserver) {
        self.shared_.visibility_pragma_observer_.set(Some(observer));
    }
}

/// Exclusive preprocessing token cursor owning the active `MacroExpander`
/// and `SourceStack` (dropped in C++ order: expander first, then source stack).
pub struct PreprocessorCursor<'env, 'tu> {
    pub(super) expander_: MacroExpander<'env, 'tu>,
    pub(super) source_: SourceStack<'env, 'tu>,
    pub(super) core_: &'env PreprocessorCore<'env, 'tu>,
    pub(super) pragma_operator_: &'tu Identifier,
    pub(super) base_: PPTokenCursorBase,
}

/// Stack-scoped translation-unit preprocessor handle yielded by
/// `Preprocessor::with_preprocessor` and `Preprocessor::with_preprocessor_owned`.
pub struct Preprocessor<'env, 'tu> {
    pub(super) cursor_base_: PreprocessorCursor<'env, 'tu>,
    pub(super) core_: &'env PreprocessorCore<'env, 'tu>,
}

impl<'env, 'tu> Preprocessor<'env, 'tu> {
    #[inline(always)]
    pub fn next_stable(&mut self) -> Result<&StablePPToken<'tu>, ExpansionFailure> {
        self.cursor_base_.next_stable()
    }

    #[inline(always)]
    pub fn cursor_mut(&mut self) -> &mut PreprocessorCursor<'env, 'tu> {
        &mut self.cursor_base_
    }

    #[inline(always)]
    pub(crate) fn cursor_raw(&mut self) -> *mut PreprocessorCursor<'env, 'tu> {
        std::ptr::from_mut(&mut self.cursor_base_)
    }

    #[inline(always)]
    pub(crate) fn core(&self) -> &'env PreprocessorCore<'env, 'tu> {
        self.core_
    }

    #[inline(always)]
    pub(crate) fn split(
        &mut self,
    ) -> (
        &mut PreprocessorCursor<'env, 'tu>,
        &'env PreprocessorCore<'env, 'tu>,
    ) {
        (&mut self.cursor_base_, self.core_)
    }

    #[inline(always)]
    pub fn positions(&self) -> &'env dyn SourcePositions {
        self.core_.positions()
    }

    #[inline(always)]
    pub fn identifiers_ptr(&self) -> *mut IdentifierTable<'tu> {
        self.core_.identifiers_ptr()
    }

    #[inline(always)]
    pub fn pack_state_ptr(&self) -> *const u32 {
        self.core_.pack_state_ptr()
    }

    /// The `#pragma pack` state, shared for the environment's lifetime.
    #[inline(always)]
    pub fn pack_state(&self) -> &'env Cell<u32> {
        self.core_.pack_state()
    }

    #[inline(always)]
    pub fn builtin_begin(&self) -> u32 {
        self.core_.builtin_begin()
    }

    #[inline(always)]
    pub fn builtin_end(&self) -> u32 {
        self.core_.builtin_end()
    }

    pub fn observe_c_float_pragma(&self, observer: &'env dyn CFloatPragmaObserver) {
        self.core_.observe_c_float_pragma(observer);
    }

    pub fn observe_visibility_pragma(&self, observer: &'env dyn VisibilityPragmaObserver) {
        self.core_.observe_visibility_pragma(observer);
    }
}
