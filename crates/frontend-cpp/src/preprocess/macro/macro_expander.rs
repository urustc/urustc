// Translation of dev/src/preprocess/macro/macro_expander.h.

use super::arena_h::MonotonicArena;
use super::hide_sets_h::HideSets;
use super::identifier_table_h::{Identifier, IdentifierTable, InternError};
use super::macro_definition_h::MacroDefinition;
use super::macro_expander_cpp::StableEmbedTokens;
use super::pp_token_h::{StablePPToken, kArgument};
use super::preprocess_error_h::PreprocessError;
use super::preprocessor_names_h::PreprocessorNames;
use super::source_buffer_h::SourceFailure;
use super::source_files_h::SourceFilesFailure;
use super::source_language_h::CEdition;
use super::telemetry_h::Counter;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use std::cell::Cell;

/// Text up to a directive, a directive's remaining line, or translation-unit
/// end. Returned tokens are stabilized for `'a`.
pub trait ExpansionInput<'a> {
    fn next(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure>;
    fn peek(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure>;
    fn next_header_operand(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure>;
    fn continue_macro_arguments(
        &mut self,
        environment: &dyn ExpansionEnvironment<'a>,
    ) -> Result<bool, ExpansionFailure> {
        environment.continue_macro_arguments()
    }
}

// Rust traits have no protected nonvirtual destructor. A concrete implementor
// places this empty base after its members, as with PPTokenCursorBase.
pub(crate) struct ExpansionInputBase;
impl Drop for ExpansionInputBase {
    fn drop(&mut self) {}
}

pub trait ExpansionEnvironment<'a> {
    fn presumed_line(&self, location: u32) -> Result<u64, ExpansionFailure>;
    fn presumed_file_literal(&self, location: u32) -> Result<&'a [u8], ExpansionFailure>;
    fn base_file_literal(&self) -> Result<&'a [u8], ExpansionFailure>;
    fn can_include(
        &self,
        name: &ByteString,
        angle: bool,
        next: bool,
    ) -> Result<bool, ExpansionFailure>;
    fn has_embed(
        &self,
        operand: StableEmbedTokens<'_, 'a>,
        location: u32,
    ) -> Result<u32, ExpansionFailure>;
    fn has_feature(
        &self,
        spelling: &[u8],
        length: u32,
        extension: bool,
    ) -> Result<bool, ExpansionFailure>;
    fn builtin_version(
        &self,
        spelling: &[u8],
        length: u32,
        location: u32,
    ) -> Result<u32, ExpansionFailure> {
        Ok(
            super::macro_expander_cpp::ExpansionEnvironment_builtin_version(
                spelling, length, location,
            ),
        )
    }
    fn has_target_attribute(
        &self,
        _spelling: &[u8],
        _length: u32,
    ) -> Result<bool, ExpansionFailure> {
        Ok(false)
    }
    fn check_variadic_omission(
        &self,
        invocation: &StablePPToken<'a>,
        definition: u32,
    ) -> Result<(), ExpansionFailure>;
    fn continue_macro_arguments(&self) -> Result<bool, ExpansionFailure>;
}

pub(crate) struct ExpansionEnvironmentBase;
impl Drop for ExpansionEnvironmentBase {
    fn drop(&mut self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroExpansionCounters {
    pub invocations: Counter,
    pub produced_tokens: Counter,
    pub shared_replacement_tokens: Counter,
    pub argument_tokens: Counter,
    pub argument_expansions: Counter,
    pub nested_collections: Counter,
    pub pastes: Counter,
    pub stringizes: Counter,
    pub raw_operands_hidden: Counter,
    pub peak_contexts: Counter,
    pub peak_context_tokens: Counter,
    pub peak_invocations: Counter,
}

impl Default for MacroExpansionCounters {
    fn default() -> Self {
        #[cfg(not(feature = "telemetry-off"))]
        let zero = 0;
        #[cfg(feature = "telemetry-off")]
        let zero = Counter::from_value(0);
        Self {
            invocations: zero,
            produced_tokens: zero,
            shared_replacement_tokens: zero,
            argument_tokens: zero,
            argument_expansions: zero,
            nested_collections: zero,
            pastes: zero,
            stringizes: zero,
            raw_operands_hidden: zero,
            peak_contexts: zero,
            peak_context_tokens: zero,
            peak_invocations: zero,
        }
    }
}

// Every expander sharing the state and the binding directives update it
// while others hold its address, so each member is a cell (same layout) and a
// shared view of the state is always valid.
#[repr(C)]
#[derive(Default)]
pub struct MacroExpansionState {
    pub counters: MacroExpansionCounterCells,
    pub counter: Cell<u64>,
    pub binding_revision: Cell<u64>,
    pub serial: Cell<u32>,
}

/// Shared counter and binding cells borrowed for `'a`.
pub type ExpansionStateLink<'a> = &'a MacroExpansionState;

/// The shared state's MacroExpansionCounters, one cell per counter (the same
/// layout): an expander updates a single counter in place while the other
/// expanders and the directives hold the state's address.
#[repr(C)]
pub struct MacroExpansionCounterCells {
    pub invocations: Cell<Counter>,
    pub produced_tokens: Cell<Counter>,
    pub shared_replacement_tokens: Cell<Counter>,
    pub argument_tokens: Cell<Counter>,
    pub argument_expansions: Cell<Counter>,
    pub nested_collections: Cell<Counter>,
    pub pastes: Cell<Counter>,
    pub stringizes: Cell<Counter>,
    pub raw_operands_hidden: Cell<Counter>,
    pub peak_contexts: Cell<Counter>,
    pub peak_context_tokens: Cell<Counter>,
    pub peak_invocations: Cell<Counter>,
}

impl MacroExpansionCounterCells {
    pub fn new(counters: MacroExpansionCounters) -> Self {
        Self {
            invocations: Cell::new(counters.invocations),
            produced_tokens: Cell::new(counters.produced_tokens),
            shared_replacement_tokens: Cell::new(counters.shared_replacement_tokens),
            argument_tokens: Cell::new(counters.argument_tokens),
            argument_expansions: Cell::new(counters.argument_expansions),
            nested_collections: Cell::new(counters.nested_collections),
            pastes: Cell::new(counters.pastes),
            stringizes: Cell::new(counters.stringizes),
            raw_operands_hidden: Cell::new(counters.raw_operands_hidden),
            peak_contexts: Cell::new(counters.peak_contexts),
            peak_context_tokens: Cell::new(counters.peak_context_tokens),
            peak_invocations: Cell::new(counters.peak_invocations),
        }
    }

    /// A copy of every counter.
    pub fn get(&self) -> MacroExpansionCounters {
        MacroExpansionCounters {
            invocations: self.invocations.get(),
            produced_tokens: self.produced_tokens.get(),
            shared_replacement_tokens: self.shared_replacement_tokens.get(),
            argument_tokens: self.argument_tokens.get(),
            argument_expansions: self.argument_expansions.get(),
            nested_collections: self.nested_collections.get(),
            pastes: self.pastes.get(),
            stringizes: self.stringizes.get(),
            raw_operands_hidden: self.raw_operands_hidden.get(),
            peak_contexts: self.peak_contexts.get(),
            peak_context_tokens: self.peak_context_tokens.get(),
            peak_invocations: self.peak_invocations.get(),
        }
    }
}

impl Default for MacroExpansionCounterCells {
    fn default() -> Self {
        Self::new(MacroExpansionCounters::default())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ExpansionContext {
    pub(super) chain: u32,
    pub(super) root: u32,
    pub(super) previous_open: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BarrierContext {
    pub(super) outer: u32,
    pub(super) disabled_top: u32,
    pub(super) disabled_root: u32,
}

// The C++ union has two views of the same three initialized u32 words.
// Keep its width, alignment and field order without using a Rust union.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct ContextState([u32; 3]);

impl ContextState {
    #[inline(always)]
    pub(super) fn from_expansion(value: ExpansionContext) -> Self {
        Self([value.chain, value.root, value.previous_open])
    }

    #[inline(always)]
    pub(super) fn from_barrier(value: BarrierContext) -> Self {
        Self([value.outer, value.disabled_top, value.disabled_root])
    }

    #[inline(always)]
    pub(super) fn expansion(self) -> ExpansionContext {
        ExpansionContext {
            chain: self.0[0],
            root: self.0[1],
            previous_open: self.0[2],
        }
    }

    #[inline(always)]
    pub(super) fn barrier(self) -> BarrierContext {
        BarrierContext {
            outer: self.0[0],
            disabled_top: self.0[1],
            disabled_root: self.0[2],
        }
    }
}

const _: () = assert!(
    size_of::<ContextState>() == size_of::<ExpansionContext>()
        && size_of::<ContextState>() == size_of::<BarrierContext>()
        && align_of::<ContextState>() == align_of::<ExpansionContext>()
        && align_of::<ContextState>() == align_of::<BarrierContext>()
);

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Context<'a> {
    pub(super) begin: u32,
    pub(super) cursor: u32,
    pub(super) end: u32,
    // Expansion serial, or the last serial at barrier creation. Serials never
    // decrease up the live stack; contexts are popped only on reading past end.
    pub(super) serial: u32,
    pub(super) r#macro: Option<&'a MacroDefinition>,
    pub(super) disabled: u32,
    pub(super) inherited: u32,
    pub(super) state: ContextState,
    pub(super) has_shared: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Arguments {
    pub(super) count: u32,
    pub(super) bounds: u32,
    pub(super) expanded: u32,
    pub(super) token_mark: u32,
    pub(super) expanded_mark: u32,
    pub(super) disabled: u32,
    pub(super) outer: u32,
    pub(super) disabled_top: u32,
    pub(super) disabled_root: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Nesting {
    pub(super) parent: u32,
    pub(super) chain: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Invocation<'a> {
    pub(super) r#macro: &'a MacroDefinition,
    pub(super) head: StablePPToken<'a>,
    pub(super) nesting: Nesting,
    pub(super) list_disabled: u32,
    pub(super) inherited: u32,
    pub(super) arguments: Arguments,
    pub(super) argument: u32,
    pub(super) replacement: u32,
    pub(super) pending_spacing: u8,
}

pub(super) struct SharedRead {
    pub(super) cursor: u32,
    pub(super) end: u32,
    pub(super) first_spacing: u8,
    pub(super) first: bool,
}

/// Persistent pull-cursor state, with the same three LIFO token buffers,
/// argument ranges/restoration marks, open contexts and invocation records.
pub struct MacroExpander<'env, 'tu> {
    pub(super) arena_: MonotonicArena<'tu>,
    pub(super) identifiers_: &'env IdentifierTable<'tu>,
    pub(super) names_: &'env PreprocessorNames<'tu>,
    pub(super) environment_: &'env dyn ExpansionEnvironment<'tu>,
    pub(super) controlling_expression_: bool,
    pub(super) embed_operand_: bool,
    pub(super) binary_exponents_: bool,
    pub(super) digit_separators_: bool,
    pub(super) hosted_recursion_: bool,
    pub(super) conditional_escapes_: bool,
    pub(super) assembler_: bool,
    pub(super) unicode_literal_prefixes_: bool,
    pub(super) c_edition_: CEdition,
    pub(super) digraphs_: bool,
    pub(super) cxx_edition_: u8,
    pub(super) pending_spacing_: u8,
    pub(super) building_head_: StablePPToken<'tu>,
    pub(super) building_serial_: u32,
    pub(super) building_chain_: u32,
    pub(super) building_can_share_: bool,
    pub(super) building_has_shared_: bool,
    pub(super) read_serial_: u32,
    pub(super) read_chain_: u32,
    pub(super) read_root_: u32,
    pub(super) read_disabled_: u32,
    pub(super) current_: StablePPToken<'tu>,
    pub(super) state_: ExpansionStateLink<'env>,
    // Rust drops fields forward. Reverse the storage declaration order of
    // owning members to preserve C++ destruction without a manual destructor.
    pub(super) scratch_: ByteString,
    pub(super) materialized_tokens_: Vec<StablePPToken<'tu>>,
    pub(super) shared_reads_: Vec<SharedRead>,
    pub(super) shared_tokens_: Vec<StablePPToken<'tu>>,
    pub(super) expanded_bounds_: Vec<u32>,
    pub(super) expanded_tokens_: Vec<StablePPToken<'tu>>,
    pub(super) invocations_: Vec<Invocation<'tu>>,
    pub(super) argument_bounds_: Vec<u32>,
    pub(super) link_stack_: Vec<u32>,
    pub(super) argument_links_: Vec<u32>,
    pub(super) argument_tokens_: Vec<StablePPToken<'tu>>,
    pub(super) context_tokens_: Vec<StablePPToken<'tu>>,
    pub(super) contexts_: Vec<Context<'tu>>,
    pub(super) hide_sets_: HideSets<'tu>,
}

impl<'env, 'tu> MacroExpander<'env, 'tu> {
    pub fn set_controlling_expression(&mut self, enabled: bool) {
        self.controlling_expression_ = enabled;
    }

    pub fn set_binary_exponents(&mut self, enabled: bool) {
        self.binary_exponents_ = enabled;
    }

    pub fn set_conditional_escapes(&mut self, on: bool) {
        self.conditional_escapes_ = on;
    }
    pub fn set_cxx_edition(&mut self, edition: u8) {
        self.cxx_edition_ = edition;
    }
    pub fn set_unicode_literal_prefixes(&mut self, on: bool) {
        self.unicode_literal_prefixes_ = on;
    }
    pub fn set_c_edition(&mut self, edition: CEdition) {
        self.c_edition_ = edition;
    }
    pub fn set_digraphs(&mut self, on: bool) {
        self.digraphs_ = on;
    }
    pub fn set_assembler(&mut self, enabled: bool) {
        self.assembler_ = enabled;
    }
    pub fn set_embed_operand(&mut self, enabled: bool) -> bool {
        let previous = self.embed_operand_;
        self.embed_operand_ = enabled;
        previous
    }
    pub fn set_digit_separators(&mut self, enabled: bool) {
        self.digit_separators_ = enabled;
    }

    pub fn set_hosted_recursion(&mut self, enabled: bool) {
        self.hosted_recursion_ = enabled;
    }

    pub fn counters(&self) -> MacroExpansionCounters {
        self.state_.counters.get()
    }

    pub(super) const kTopProbe: usize = 4;

    pub(super) fn passes_disabled(head: &StablePPToken<'_>, parent: u32) -> bool {
        (head.flags() & kArgument) == 0 && (parent != 0 || head.origin() == 0)
    }

    pub(super) fn in_open_chain(&self, name: &Identifier, root: u32) -> bool {
        name.macro_open_serial.get() != 0 && name.macro_open_serial.get() >= root
    }

    pub(super) fn tokens_of(&self, context: &Context<'tu>) -> &Vec<StablePPToken<'tu>> {
        if context.r#macro.is_some() {
            &self.context_tokens_
        } else {
            &self.argument_tokens_
        }
    }
}

// Rust cannot forward-declare inherent functions. The non-inline constructor
// and next/read/peek_is_left_paren/pop_context/find_open_context/nesting_of/
// chain_root/begin_inherited/start_expansion/hidden/disabled_here, invocation
// collection and completion, push_expansion/push_barrier, substitute/emit,
// stringize/paste_tokens/remove_placemarkers, builtin/probe replacement and
// set_number declarations are implemented only in macro_expander_cpp.rs.
// Those bodies live in that separate mapping; no implementation is duplicated here.

// Explicit exception propagation across the two abstract C++ interfaces.
// These variants retain the original exception payloads and catch boundaries.
// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ExpansionFailure as ExpansionFailureKind {
        Allocation(BadAlloc),
        String(StringError),
        Source(SourceFailure),
        Files(SourceFilesFailure),
        Intern(InternError),
        Preprocess(PreprocessError),
    }
}
