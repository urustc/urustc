//! Translation of dev/src/syntax/parser_state.h.
#![forbid(unsafe_code)]
use super::arena_h::{Arena, Mark, MonotonicArena};
use super::ast_h::*;
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuTrait;
use super::gnu_names_h::GnuNames;
use super::identifier_table_h::{Identifier, IdentifierInterner, IdentifierTable, InternError};
use super::name_conflicts_h::{NameConflicts, StatementConflict};
use super::name_scopes_h::{Change, NameBinding, NameScopes, ScopeKind, ScopeRef};
use super::parse_token_stream_h::{
    ParseToken, ParseTokenFailure, ParseTokenKind, ParseTokenStream, ParseTokenThrown, PragmaLog,
    StoredToken, StoredValue, TokenRun, kFirstShiftHalf,
};
use super::pointer_map_h::PointerMap;
use super::scratch_list_h::ScratchStack;
use super::source_buffer_h::SourceFailure;
use super::telemetry_h::{Counter, SmallCounter};
use super::token_kind_h::TokenKind;
use crate::compat::arena_slice::CountedBytes;
use crate::compat::node::{DerivedNode, Must as _};
use crate::compat::reentrant::Slot;
use crate::compat::stage::RunSlot;
use crate::compat::storage_slot::StorageSlot;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;

#[derive(Clone, Copy)]
pub struct ParserCounters {
    pub tokens: Counter,
    pub checkpoints: Counter,
    pub rewinds: Counter,
    pub deferred_bodies: Counter,
    pub lookups: Counter,
    pub bindings: u32,
    pub peak_window: SmallCounter,
    pub peak_nesting: SmallCounter,
    pub arena_bytes: Counter,
    pub deferred_tokens: Counter,
    pub peak_run_bytes: Counter,
    pub deferred_lambdas: Counter,
    pub kept_searches: SmallCounter,
}

// Typed propagation of the original token/input, allocation and interning
// exceptions; no parser boundary catches or normalizes these categories.
// Result carries the zero-sized marker; the thrown object is the kind, which
// rests in the slot selected by the producer's error type.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ParserFailure<E: ParserThrown + ParseTokenThrown> as ParserFailureKind {
        Tokens(ParseTokenFailure<E>),
        Intern(InternError),
        Allocation(BadAlloc),
        String(crate::compat::byte_string::StringError),
    }
}
crate::compat::thrown_slot!(SourceFailure => ParserFailureKind<SourceFailure>);
crate::compat::thrown_slot!(
    super::macro_expander_h::ExpansionFailure
        => ParserFailureKind<super::macro_expander_h::ExpansionFailure>
);
// The validation probes drive the parser with a unit producer error.
crate::compat::thrown_slot!(() => ParserFailureKind<()>);
impl<E: ParserThrown> From<BadAlloc> for ParserFailure<E> {
    #[inline]
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl<E: ParserThrown> From<InternError> for ParserFailure<E> {
    #[inline]
    fn from(error: InternError) -> Self {
        Self::Intern(error)
    }
}
impl<E: ParserThrown> From<ParseTokenFailure<E>> for ParserFailure<E> {
    #[inline]
    fn from(error: ParseTokenFailure<E>) -> Self {
        Self::Tokens(error)
    }
}

/// The parser shares the preprocessor's table for a shorter scope. The
/// table's arena brand stays private to it. Only a borrow of the interned
/// record, never a handle that can set arena links, crosses this boundary.
trait ParserIdentifiers: IdentifierInterner {
    fn resident(&self, identifier: &Identifier) -> Option<&Identifier>;
}

impl ParserIdentifiers for IdentifierTable<'_> {
    #[inline]
    fn resident(&self, identifier: &Identifier) -> Option<&Identifier> {
        IdentifierTable::resident(self, identifier)
    }
}

/// The parser's ordinary fields. The managed stage owns the syntax
/// arena, branded records and the corresponding portions of checkpoints.
pub struct ParserState<'a, E = SourceFailure> {
    pub(super) gnu_names_: GnuNames,
    c_extension_: *const Identifier,
    func_: *const Identifier,
    extended_types_: [*const Identifier; 10],
    unnamed_namespace_: Option<&'a Identifier>,
    coroutine_keywords_: [*const Identifier; 3],
    override_: *const Identifier,
    final_: *const Identifier,
    pub(super) cxx20_: bool,
    pub(super) cxx17_: bool,
    pub(super) cxx14_: bool,
    pub(super) hosted_: bool,
    pub(super) lexical_hints_: bool,
    pub(super) c_source_: bool,
    pub(super) deferred_count_: Cell<Counter>,
    pub(super) rewinds_: Cell<Counter>,
    checkpoints_: Cell<Counter>,
    pub(super) error_location_: Cell<u32>,
    pub(super) error_position_: Cell<u64>,
    pub(super) stack_budget_: usize,
    pub(super) stack_base_: Cell<usize>,
    pub(super) peak_nesting_: Cell<SmallCounter>,
    pub(super) nesting_: Cell<u32>,
    pub(super) abandoned_error_location_: Cell<u32>,
    pub(super) abandoned_error_position_: Cell<u64>,
    pub(super) abandoning_lists_: Cell<bool>,
    pub(super) open_lists_base_: Cell<usize>,
    pub(super) open_lists_: Slot<Vec<TemplateListKey>>,
    pub(super) speculation_: Cell<u32>,
    tentative_depth_: Cell<u32>,
    conflicts_: NameConflicts,
    pub(super) template_parameter_mentions_: Cell<u32>,
    pub(super) assembly_environment_: Cell<u32>,
    pub(super) has_inline_assembly_: Cell<bool>,
    // Out of the reverse C++ order, as the checkpoint bytes below:
    // assembly_environment_, pack_mentions_ and parameter_mentions_ follow
    // each other as in a Checkpoint.
    pub(super) pack_mentions_: Cell<u32>,
    pub(super) parameter_mentions_: Cell<u32>,
    pub(super) template_query_result_: Cell<bool>,
    pub(super) template_query_depth_: Cell<u32>,
    pub(super) template_query_id_: Cell<u32>,
    pub(super) alternatives_active_: Cell<bool>,
    pub(super) naming_declared_: Cell<bool>,
    pub(super) friend_declarator_: Cell<bool>,
    // Out of the reverse C++ order (these cells have no destructor): the five
    // bytes a Checkpoint saves sit together, in the Checkpoint's own byte
    // order, so save and restore copy them as one run. A Cell has no niche,
    // so the layout keeps these in declaration order among the byte fields.
    pub(super) function_body_syntax_: Cell<u8>,
    pub(super) definite_type_: Cell<u8>,
    pub(super) angle_: Cell<bool>,
    pub(super) pending_template_: Cell<bool>,
    pub(super) special_member_clause_: Cell<bool>,
    pub(super) parameter_bases_: std::cell::RefCell<Vec<Vec<u32>>>,
    pub(super) type_id_record_: Cell<u8>,
    pub(super) type_id_scope_: Cell<Option<ScopeRef<'a>>>,
    pub(super) declarator_member_of_: Cell<Option<ScopeRef<'a>>>,
    pub(super) parameter_scope_: Cell<Option<ScopeRef<'a>>>,
    pub(super) function_scope_: Cell<Option<ScopeRef<'a>>>,
    pub(super) class_names_: Slot<Vec<Option<&'a Identifier>>>,
    pub(super) angle_fences_: StorageSlot<Vec<AngleFence>>,
    pub(super) closers_: Slot<Vec<TokenKind>>,
    pub(super) failed_template_lists_: Slot<Vec<TemplateListKey>>,
    pub(super) peak_run_bytes_: Cell<Counter>,
    pub(super) deferred_tokens_: Cell<Counter>,
    pub(super) deferred_lambdas_: Cell<Counter>,
    pub(super) captures_: ScratchStack<LambdaCapture>,
    pub(super) template_params_: ScratchStack<*mut TemplateParameter>,
    pub(super) bit_fields_: ScratchStack<BitFieldWidth>,
    pub(super) enumerators_: ScratchStack<Enumerator>,
    pub(super) bases_: ScratchStack<BaseSpecifier>,
    pub(super) handlers_: ScratchStack<Handler>,
    pub(super) mem_inits_: ScratchStack<MemInitializer>,
    pub(super) init_declarators_: ScratchStack<InitDeclarator>,
    pub(super) type_ids_: ScratchStack<*mut TypeId>,
    pub(super) params_: ScratchStack<*mut ParameterDeclaration>,
    pub(super) qualifiers_: ScratchStack<FunctionQualifier>,
    pub(super) suffixes_: ScratchStack<DeclaratorSuffix>,
    pub(super) cvs_: ScratchStack<TokenKind>,
    pub(super) pointers_: ScratchStack<PtrOperator>,
    pub(super) template_args_: ScratchStack<TemplateArgument>,
    pub(super) components_: ScratchStack<NameComponent>,
    pub(super) specs_: ScratchStack<DeclSpecifier>,
    // Private (review K3-2): ListFrame::new's contract relies on the frames
    // collect_generic_associations makes being the stack's only ones.
    // The C++ `generic_associations_` stack: the raw parse opens its
    // ListFrame (collect_generic_associations), a staged parse a RecordFrame
    // (`ScratchStack::with_records`).
    pub(super) generic_associations_: ScratchStack<GenericAssociation>,
    pub(super) exprs_: ScratchStack<*mut Expr>,
    pub(super) stmts_: ScratchStack<*mut Stmt>,
    pub(super) decls_: ScratchStack<*mut Decl>,
    pub(super) scopes_: ParserScopes<'a>,
    identifiers_: &'a dyn ParserIdentifiers,
    // Unit setup retains exclusive access. Grammar handles reborrow the
    // stream for reading. Only a miss needs to borrow the producer.
    tokens_: &'a mut ParseTokenStream<'a, E>,
    pub(super) replay_: RunSlot<StoredToken<'a>>,
}
const _: () = assert!(size_of::<&'static dyn ParserIdentifiers>() == 2 * size_of::<*mut u8>());

#[derive(Clone, Copy)]
pub struct AttributeToken {
    pub name_space: *const Identifier,
    pub name: *const Identifier,
    pub scoped: bool,
    pub const_keyword: bool,
}

/// [`AttributeToken`] with its identities typed, for staged code (lanes'
/// request S-1): filled by `ParserState::parse_attribute_token_ref`.
#[derive(Clone, Copy)]
pub struct AttributeTokenRef<'a> {
    pub name_space: Option<&'a Identifier>,
    pub name: Option<&'a Identifier>,
    pub scoped: bool,
    pub const_keyword: bool,
}

pub struct Checkpoint<'a> {
    pub position: u32,
    pub function_body_syntax: u8,
    pub log: u32,
    pub environment: u64,
    pub scope: ScopeRef<'a>,
    pub lambdas: usize,
    pub classes: usize,
    pub function_scope: Option<ScopeRef<'a>>,
    pub angle: bool,
    pub pending_template: bool,
    pub definite_type: u8,
    pub special_member_clause: bool,
    pub assembly_environment: u32,
    pub pack_mentions: u32,
    pub parameter_mentions: u32,
    pub conflict: StatementConflict,
}
#[derive(Clone, Copy)]
pub struct DeferredBody<'a> {
    pub(super) scope: ScopeRef<'a>,
    pub(super) allow_ctor_initializer: bool,
}
#[derive(Clone, Copy)]
pub struct DeferredLambda<'a> {
    pub(super) begin: u32,
    pub(super) end: u32,
    pub(super) scope: ScopeRef<'a>,
    pub(super) log: u32,
    pub(super) definite_type: u8,
    pub(super) special_member_clause: bool,
}
#[derive(Clone, Copy)]
pub(super) struct TemplateListKey {
    pub(super) position: u64,
    pub(super) environment: u64,
    pub(super) scope: u32,
    pub(super) context: u32,
}
#[derive(Clone, Copy)]
pub(super) struct AngleFence {
    pub(super) begin: u64,
    pub(super) end: u64,
    pub(super) found: bool,
}

impl<'a, E: ParserThrown> ParserState<'a, E> {
    #[inline]
    pub fn error_location(&self) -> u32 {
        self.error_location_.get()
    }
    // The constructor's token stream and syntax arena are reached through
    // this state's methods only, each of which borrows them for one call and
    // keeps no reference afterwards (new's contract keeps both live,
    // stationary and disjoint from this state). The state is re-entered
    // (methods take &self), so no accessor lends a reference that could
    // outlive a call: these copy values out.
    #[inline(always)]
    pub(super) fn stream_position(&self) -> u32 {
        self.tokens().position()
    }
    #[inline(always)]
    pub(super) fn stream_absolute_position(&self) -> u64 {
        self.tokens().absolute_position()
    }
    #[inline(always)]
    pub(super) fn stream_tokens_read(&self) -> Counter {
        self.tokens().tokens_read()
    }
    #[inline(always)]
    pub(super) fn stream_peak_window(&self) -> SmallCounter {
        self.tokens().peak_window()
    }
    /// The constructor's token stream as a copied handle; see StateTokens.
    #[inline(always)]
    pub fn tokens(&self) -> StateTokens<'_, 'a, E> {
        StateTokens(self)
    }

    /// The name scopes.
    #[inline(always)]
    pub(super) fn scopes(&self) -> &ParserScopes<'a> {
        &self.scopes_
    }
}
impl<'a, E> ParserState<'a, E> {
    #[inline(always)]
    pub(super) fn stream_ref(&self) -> &ParseTokenStream<'a, E> {
        self.tokens_
    }
    /// Unit setup has exclusive access to the parser before any demands.
    #[inline(always)]
    pub fn tokens_mut(&mut self) -> &mut ParseTokenStream<'a, E> {
        self.tokens_
    }
    /// Unit statistics follow the exclusive chain of loans back to the
    /// corresponding owner. No token demand is made.
    pub(super) fn source_tokens(&self) -> Counter
    where
        E: ParserThrown,
    {
        self.stream_ref().input_.borrow().input_.source_tokens()
    }

    pub(super) fn spelling_bytes(&self) -> u64 {
        self.stream_ref().spellings_.bytes_reserved() as u64
    }
    /// Intern through the shared table without exposing its arena brand.
    #[inline(always)]
    pub(super) fn interner(&self) -> &'a dyn IdentifierInterner {
        self.identifiers_
    }
    /// The interned `__extension__` (null outside GNU modes), as an address
    /// to compare with (only `new` stores the identifier members).
    #[inline(always)]
    pub(super) fn c_extension_ident(&self) -> *const Identifier {
        self.c_extension_
    }
    /// The interned `__func__`, as c_extension_ident.
    #[inline(always)]
    pub(super) fn func_ident(&self) -> *const Identifier {
        self.func_
    }
    /// The interned extended type names, as c_extension_ident.
    #[inline(always)]
    pub(super) fn extended_type_idents(&self) -> &[*const Identifier; 10] {
        &self.extended_types_
    }
    /// The key of unnamed namespaces, as c_extension_ident.
    #[inline(always)]
    pub(super) fn unnamed_namespace_ident(&self) -> *const Identifier {
        std::ptr::from_ref(self.unnamed_namespace())
    }
    /// The key of unnamed namespaces as a reference.
    #[inline(always)]
    pub(super) fn unnamed_namespace(&self) -> &'a Identifier {
        self.unnamed_namespace_.must()
    }
    /// The innermost class being defined's name (C++ `class_names_.back()`
    /// read with a null default): `None` for no class or an unnamed one.
    #[inline(always)]
    pub(super) fn class_name_top(&self) -> Option<&'a Identifier> {
        self.class_names_.last().flatten()
    }
    /// C++ `class_names_.push_back(name)` (null for an unnamed class).
    #[inline(always)]
    pub(super) fn push_class_name(&self, name: Option<&'a Identifier>) -> Result<(), BadAlloc> {
        self.class_names_.push(name)
    }
    /// The interned `co_await`, `co_yield`, `co_return`, as c_extension_ident.
    #[inline(always)]
    pub(super) fn coroutine_keyword_idents(&self) -> &[*const Identifier; 3] {
        &self.coroutine_keywords_
    }
    /// The interned `override`, as c_extension_ident.
    #[inline(always)]
    pub(super) fn override_ident(&self) -> *const Identifier {
        self.override_
    }
    /// The interned `final`, as c_extension_ident.
    #[inline(always)]
    pub(super) fn final_ident(&self) -> *const Identifier {
        self.final_
    }
    #[inline(always)]
    pub(super) fn conflicts(&self) -> &NameConflicts {
        &self.conflicts_
    }
    /// The number of regions open now (C++ `tentative_depth_`), read only.
    #[inline(always)]
    pub(super) fn tentative_depth(&self) -> u32 {
        self.tentative_depth_.get()
    }
}

/// One demand's copied token and its typed payload. Neither borrows the
/// window, which may grow or compact on the next demand.
#[derive(Clone, Copy)]
pub(super) struct TokenPayload<'a> {
    token: ParseToken,
    stored: StoredToken<'a>,
}

impl std::ops::Deref for TokenPayload<'_> {
    type Target = ParseToken;
    #[inline(always)]
    fn deref(&self) -> &ParseToken {
        &self.token
    }
}

impl<'a> TokenPayload<'a> {
    #[inline(always)]
    pub(super) fn spelling(&self) -> &'a [u8] {
        self.stored.spelling
    }

    #[inline(always)]
    pub(super) fn imaginary_component(&self) -> u64 {
        if let StoredValue::Word(_, value) = self.stored.value
            && self.kind == ParseTokenKind::ImaginaryLiteral
        {
            *value
        } else {
            self.token.identifier.addr() as u64
        }
    }

    #[inline(always)]
    pub(super) fn identifier(&self) -> Option<&'a Identifier> {
        self.stored.identifier()
    }

    #[inline(always)]
    pub(super) fn bit_int_width(&self) -> u8 {
        self.token.simple.0
    }

    #[inline(always)]
    pub(super) fn bit_int_low(&self) -> u64 {
        match self.stored.value {
            StoredValue::Word(head, word) if head.kind == ParseTokenKind::BitIntLiteral => *word,
            StoredValue::Pair(head, pair) if head.kind == ParseTokenKind::BitIntLiteral => pair[0],
            _ => self.token.identifier.addr() as u64,
        }
    }

    #[inline(always)]
    pub(super) fn bit_int_high(&self) -> u64 {
        if let StoredValue::Pair(head, pair) = self.stored.value
            && head.kind == ParseTokenKind::BitIntLiteral
        {
            pair[1]
        } else {
            0
        }
    }

    #[inline(always)]
    pub(super) fn floating_bits(&self) -> Option<&'a [u64; 2]> {
        if let StoredValue::Pair(head, pair) = self.stored.value
            && head.kind == ParseTokenKind::FloatingLiteral
        {
            Some(pair)
        } else {
            None
        }
    }

    #[inline(always)]
    pub(super) fn string_value(&self) -> Option<CountedBytes<'a, FundamentalType, bool>> {
        if let StoredValue::String(_, value) = self.stored.value {
            Some(value)
        } else {
            None
        }
    }
}

/// The state's copied handle holds only a shared borrow. No reference to
/// a buffered record survives a demand or a call back into the grammar.
pub struct StateTokens<'s, 'a, E>(&'s ParserState<'a, E>);
// A copy names the same stream under the same borrow (no bound on E, which
// derive would add).
impl<E> Clone for StateTokens<'_, '_, E> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<E> Copy for StateTokens<'_, '_, E> {}
impl<E: ParserThrown> StateTokens<'_, '_, E> {
    /// As ParserState::tok.
    #[inline(always)]
    pub fn tok(self, ahead: u32) -> Result<ParseToken, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, StoredToken::record)?)
    }
    /// As ParserState::at.
    #[inline(always)]
    pub fn at(self, kind: TokenKind, ahead: u32) -> Result<bool, ParserFailure<E>> {
        Ok(self
            .demand()
            .observe(ahead, |token| token.record().is(kind))?)
    }
    /// As ParserState::at_identifier.
    #[inline(always)]
    pub fn at_identifier(self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| {
            token.head().kind == ParseTokenKind::Identifier
        })?)
    }
    /// As ParserState::at_identifier_named.
    #[inline(always)]
    pub(super) fn at_identifier_named(
        self,
        identifier: *const Identifier,
    ) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(0, |token| {
            token.head().kind == ParseTokenKind::Identifier
                && token
                    .identifier()
                    .map_or(std::ptr::null(), std::ptr::from_ref)
                    == identifier
        })?)
    }
    /// As ParserState::next.
    #[inline(always)]
    pub fn next(self) {
        self.0.stream_ref().advance();
    }
    /// As ParserState::at_close_angle.
    #[inline(always)]
    pub fn at_close_angle(self) -> Result<bool, ParserFailure<E>> {
        self.at(TokenKind::OP_GT, 0)
    }
    /// As ParserState::at_shift_right.
    #[inline(always)]
    pub fn at_shift_right(self) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(0, |token| {
            token.record().is(TokenKind::OP_GT) && token.head().flags & kFirstShiftHalf != 0
        })?)
    }
    /// As ParserState::location.
    #[inline(always)]
    pub fn location(self) -> Result<u32, ParserFailure<E>> {
        Ok(self.demand().observe(0, |token| token.head().location)?)
    }
    /// Holds the window for a checkpoint (C++ `tokens_.retain()`).
    #[inline(always)]
    pub(super) fn retain(self) {
        self.0.stream_ref().retain();
    }
    #[inline(always)]
    pub(super) fn position(self) -> u32 {
        self.0.stream_ref().position()
    }
    /// C++ `tokens_.rewind(position)` (item E: `parse_deferred_lambdas`
    /// rewinds to a deferred body and back to where it resumes). A store of
    /// the position only: every read of the stream checks its index (a
    /// replayed run's token, the window, or a fill past it), so any position
    /// is memory-safe, and a wrong one is a wrong parse.
    #[inline(always)]
    pub(super) fn rewind(self, position: u32) {
        self.0.stream_ref().rewind(position);
    }
    #[inline(always)]
    pub(super) fn absolute_position(self) -> u64 {
        self.0.stream_ref().absolute_position()
    }
    #[inline(always)]
    pub(super) fn tokens_read(self) -> Counter {
        self.0.stream_ref().tokens_read()
    }
    #[inline(always)]
    pub(super) fn peak_window(self) -> SmallCounter {
        self.0.stream_ref().peak_window()
    }
    /// Lets the window go after a checkpoint (C++ `tokens_.release()`). A
    /// counter store: an unpaired release only changes when the window
    /// compacts, and every read of the stream checks its index.
    #[inline(always)]
    pub(super) fn release(self) {
        self.0.stream_ref().release();
    }
    /// C++ `tokens_.unit_position()`: the absolute position less the prelude.
    #[inline(always)]
    pub(super) fn unit_position(self) -> u64 {
        self.0.stream_ref().unit_position()
    }
    /// C++ `tokens_.visibility_at(ordinal)`: the visibility pragma in force at
    /// an absolute token position, from the changes the stream has observed
    /// so far (so a read before the stream reaches a pragma does not see it).
    #[inline(always)]
    pub(super) fn visibility_at(
        self,
        ordinal: u64,
    ) -> super::visibility_pragma_h::VisibilityPragma {
        self.0.stream_ref().visibility_at(ordinal)
    }
    /// C++ `tokens_.pack_at(ordinal)`: the `#pragma pack` value in force at
    /// an absolute token position, from the changes observed so far.
    #[inline(always)]
    pub(super) fn pack_at(self, ordinal: u64) -> u32 {
        self.0.stream_ref().pack_at(ordinal)
    }
    /// C++ `tokens_.apply_c_float_pragmas(pragmas)`: one demand for the
    /// current token, then the published C floating pragmas applied to
    /// `pragmas`. The demand, the only fallible step, precedes all writes.
    #[inline(always)]
    pub(super) fn apply_c_float_pragmas(
        self,
        pragmas: &mut super::c_float_pragmas_h::CFloatPragmas,
    ) -> Result<(), ParserFailure<E>> {
        let mut demand = self.demand();
        crate::compat::cpp_try!(demand.observe(0, |_| ()));
        demand.stream().apply_published_c_float(pragmas);
        Ok(())
    }
}
impl<'s, 'a, E: ParserThrown> StateTokens<'s, 'a, E> {
    #[inline(always)]
    fn demand(self) -> ParseDemand<'s, 'a, E> {
        ParseDemand {
            stream: self.0.stream_ref(),
            replay: &self.0.replay_,
        }
    }

    /// One tok(ahead) copy together with its typed identifier, if any.
    #[inline(always)]
    pub(super) fn tok_ident(
        self,
        ahead: u32,
    ) -> Result<(ParseToken, Option<&'a Identifier>), ParserFailure<E>> {
        Ok(self
            .demand()
            .observe(ahead, |token| (token.record(), token.identifier()))?)
    }

    #[inline(always)]
    pub(super) fn spelling_at(self, ahead: u32) -> Result<&'a [u8], ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| token.spelling)?)
    }

    #[inline(always)]
    pub(super) fn tok_payload(self, ahead: u32) -> Result<TokenPayload<'a>, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| TokenPayload {
            token: token.record(),
            stored: *token,
        })?)
    }

    #[inline(always)]
    pub fn identifier_at(self, ahead: u32) -> Result<Option<&'a Identifier>, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, StoredToken::identifier)?)
    }

    #[inline(always)]
    pub fn spelled_lower_at(self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| {
            token.spelling.first().is_some_and(u8::is_ascii_lowercase)
        })?)
    }

    #[inline(always)]
    pub fn spelled_word_at(self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| {
            token
                .spelling
                .first()
                .is_some_and(|&first| first.is_ascii_alphabetic() || first == b'_')
        })?)
    }

    #[inline(always)]
    pub fn spelled_alternative_at(self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        Ok(self.demand().observe(ahead, |token| {
            super::token_kind_h::IsAlternativeSpelling(token.spelling, token.spelling.len() as u32)
        })?)
    }
}
impl<'a, E: ParserThrown> ParserState<'a, E> {
    /// The constructor's contract covers every demand: tokens_ is the live
    /// stationary stream, disjoint from this state. The result is a copy whose
    /// spelling and identifier stay borrowed from their upstream owners.
    #[inline(always)]
    pub fn tok(&self, ahead: u32) -> Result<ParseToken, ParserFailure<E>> {
        self.tokens().tok(ahead)
    }
    /// The constructor's producer contract covers the demand, as for tok.
    #[inline(always)]
    pub fn at(&self, kind: TokenKind, ahead: u32) -> Result<bool, ParserFailure<E>> {
        self.tokens().at(kind, ahead)
    }
    /// The constructor's producer contract covers the demand, as for tok.
    #[inline(always)]
    pub fn at_identifier(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        self.tokens().at_identifier(ahead)
    }
    /// The identifier the token `ahead` names, when it is an identifier
    /// token (C++ `at_identifier(ahead)` then `tok(ahead).identifier`): the
    /// safe form of the token's raw member.
    #[inline(always)]
    pub fn identifier_at(&self, ahead: u32) -> Result<Option<&'a Identifier>, ParserFailure<E>> {
        self.tokens().identifier_at(ahead)
    }
    /// Whether the spelling of the token `ahead` starts with a lower-case
    /// letter (an alternative token such as `and`): the C++ test of
    /// `tok(ahead).spelling`.
    #[inline(always)]
    pub fn spelled_lower_at(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        self.tokens().spelled_lower_at(ahead)
    }
    /// Whether the spelling of the token `ahead` starts like a word (a
    /// letter or `_`): the C++ test of `*tok(ahead).spelling.text` for a
    /// literal operator's keyword suffix.
    #[inline(always)]
    pub fn spelled_word_at(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        self.tokens().spelled_word_at(ahead)
    }
    /// Whether the token `ahead` is spelled as an alternative token (C++
    /// `IsAlternativeSpelling(tok(ahead).spelling)`).
    #[inline(always)]
    pub fn spelled_alternative_at(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        self.tokens().spelled_alternative_at(ahead)
    }
    /// The identifier table's intern (C++ `identifiers_->intern(p, n)`).
    #[inline(always)]
    pub(super) fn intern_bytes(&self, bytes: &[u8]) -> Result<&'a Identifier, ParserFailure<E>> {
        Ok(crate::compat::cpp_try!(
            self.identifiers_.intern_bytes(bytes)
        ))
    }
    /// An identifier a linked record holds, at the table's lifetime (C++
    /// keeps the pointer itself): the table's own entry, found by address
    /// from the identifier's stored hash; nothing is hashed or interned.
    /// Every identifier the grammar stores is one of this table's (a token's,
    /// which the producer interned here, or the parser's own intern), so the
    /// program stops only for an identifier from elsewhere.
    #[inline(never)]
    pub fn table_identifier(&self, identifier: &Identifier) -> &'a Identifier {
        self.identifiers_.resident(identifier).must()
    }
    /// A name component's identifier at the table's lifetime
    /// ([`ParserState::table_identifier`]; `None` for a component without
    /// one).
    #[inline(always)]
    pub fn component_identifier(&self, component: &NameComponent) -> Option<&'a Identifier> {
        component
            .identifier()
            .map(|identifier| self.table_identifier(identifier))
    }
    /// The identifier a token names as a literal operator's suffix: an
    /// identifier token's own, otherwise its spelling interned (C++
    /// `tok(ahead).is_identifier() ? tok(ahead).identifier :
    /// identifiers_.intern(tok(ahead).spelling)`).
    pub fn suffix_identifier_at(
        &self,
        ahead: u32,
    ) -> Result<Option<&'a Identifier>, ParserFailure<E>> {
        let token = self.tokens().tok_payload(ahead)?;
        if token.is_identifier() {
            return Ok(token.identifier());
        }
        Ok(Some(crate::compat::cpp_try!(
            self.intern_bytes(token.spelling())
        )))
    }
    /// As tok; identifier is compared by identity only.
    #[inline(always)]
    pub(super) fn at_identifier_named(
        &self,
        identifier: *const Identifier,
    ) -> Result<bool, ParserFailure<E>> {
        self.tokens().at_identifier_named(identifier)
    }
    /// Advances the constructor's stream.
    #[inline(always)]
    pub fn next(&self) {
        self.tokens().next();
    }
    #[inline(always)]
    pub fn at_close_angle(&self) -> Result<bool, ParserFailure<E>> {
        self.at(TokenKind::OP_GT, 0)
    }
    /// The constructor's producer contract covers the demand, as for tok.
    #[inline(always)]
    pub fn at_shift_right(&self) -> Result<bool, ParserFailure<E>> {
        self.tokens().at_shift_right()
    }
    /// The constructor's producer contract covers the demand, as for tok.
    #[inline(always)]
    pub fn location(&self) -> Result<u32, ParserFailure<E>> {
        self.tokens().location()
    }
    #[inline]
    pub fn reads_alternatives(&self) -> bool {
        self.scopes_.has_conflicts() || (self.scopes_.uncertain() && !self.in_template_definition())
    }
}
impl TemplateListKey {
    #[inline]
    pub(super) fn less(&self, other: &Self) -> bool {
        if self.position != other.position {
            return self.position < other.position;
        }
        if self.environment != other.environment {
            return self.environment < other.environment;
        }
        if self.scope != other.scope {
            return self.scope < other.scope;
        }
        self.context < other.context
    }
}
impl<E: ParserThrown> ParserState<'_, E> {
    // Non-inline declarations resolve in their frozen implementation modules:
    // parser_names.cpp: current_instantiation, record_parameter_base,
    // parameter_base_lookup, argument_class, specialization_record, typedef_record.
    // parser_specifiers.cpp: scope_pending. They remain pending with those files;
    // Rust has no standalone inherent method declaration without a body.
    // parse_deferred_lambdas is the derived grammar callback supplied to commit.
    pub const kPackBase: u32 = 0x80000000;
    pub const kDefiniteType: u8 = 1;
    pub const kTypeOnly: u8 = 2;
    #[inline]
    pub(super) fn template_list_key(&self, call_follows: bool) -> TemplateListKey {
        let context = u32::from(self.conflicts_.take.get().0)
            | (u32::from(self.alternatives_active_.get()) << 8)
            | (u32::from(call_follows) << 9);
        TemplateListKey {
            position: self.stream_absolute_position(),
            environment: self.scopes_.environment(),
            scope: self.scopes_.current().id,
            context,
        }
    }
    /// As tok; an identifier token carries a live interned identity.
    #[inline]
    pub fn at_name_identifier(&self, ahead: u32) -> Result<bool, ParserFailure<E>> {
        let tokens = self.tokens();
        let token = tokens.tok_payload(ahead)?;
        if token.is_identifier() && token.identifier == self.c_extension_ {
            return Ok(false);
        }
        let name = if token.is_identifier() {
            self.gnu_names_.kind(token.identifier().must())
        } else {
            GnuNames::kTypeof
        };
        if self.c_source_ && name == GnuTrait::AddAtomic.0.wrapping_add(1) {
            return Ok(false);
        }
        Ok(name == 0
            || name == GnuNames::kComplex
            || (name < GnuNames::kFirstSpecial
                && !tokens.at(TokenKind::OP_LPAREN, ahead.wrapping_add(1))?))
    }
}

impl<E: ParserThrown> From<crate::compat::byte_string::StringError> for ParserFailure<E> {
    #[inline]
    fn from(error: crate::compat::byte_string::StringError) -> Self {
        Self::String(error)
    }
}

pub(super) struct FunctionBodySyntaxScope<'s> {
    state: &'s Cell<u8>,
    saved: u8,
}

impl<'s> FunctionBodySyntaxScope<'s> {
    pub(super) fn new(state: &'s Cell<u8>) -> Self {
        let saved = state.get();
        state.set(0);
        Self { state, saved }
    }
}

impl Drop for FunctionBodySyntaxScope<'_> {
    fn drop(&mut self) {
        self.state.set(self.saved);
    }
}

/// Every scope operation finishes before the next parser demand. Only
/// handles to the separately allocated graph can outlive the borrow.
#[repr(transparent)]
pub struct ParserScopes<'a>(std::cell::RefCell<NameScopes<'a>>);

impl<'a> ParserScopes<'a> {
    pub(super) fn new(scopes: NameScopes<'a>) -> Self {
        Self(std::cell::RefCell::new(scopes))
    }

    #[inline(always)]
    pub fn push_enum(
        &self,
        name: Option<&'a Identifier>,
        definition: u32,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        self.0.borrow_mut().push_enum(name, definition)
    }
    #[inline(always)]
    pub fn set_c_source(&self, on: bool) {
        self.0.borrow_mut().set_c_source(on)
    }
    #[inline(always)]
    pub fn global(&self) -> ScopeRef<'a> {
        self.0.borrow().global()
    }
    #[inline(always)]
    pub fn current(&self) -> ScopeRef<'a> {
        self.0.borrow().current()
    }
    #[inline(always)]
    pub fn set_current(&self, scope: ScopeRef<'a>) {
        self.0.borrow_mut().set_current(scope)
    }
    #[inline(always)]
    pub fn any_member_conflicts(&self) -> bool {
        self.0.borrow().any_member_conflicts()
    }
    #[inline(always)]
    pub fn has_category_conflicts(&self) -> bool {
        self.0.borrow().has_category_conflicts()
    }
    #[inline(always)]
    pub fn has_conflicts(&self) -> bool {
        self.0.borrow().has_conflicts()
    }
    #[inline(always)]
    pub fn uncertain(&self) -> bool {
        self.0.borrow().uncertain()
    }
    #[inline(always)]
    pub fn note_uncertain(&self) {
        self.0.borrow_mut().note_uncertain()
    }
    #[inline(always)]
    pub fn log_mark(&self) -> u32 {
        self.0.borrow().log_mark()
    }
    #[inline(always)]
    pub fn begin_logging(&self) {
        self.0.borrow_mut().begin_logging()
    }
    #[inline(always)]
    pub fn end_logging(&self) {
        self.0.borrow_mut().end_logging()
    }
    #[inline(always)]
    pub fn environment(&self) -> u64 {
        self.0.borrow().environment()
    }
    #[inline(always)]
    pub fn set_environment(&self, environment: u64) {
        self.0.borrow_mut().set_environment(environment)
    }
    #[inline(always)]
    pub fn lookups(&self) -> Counter {
        self.0.borrow().lookups()
    }
    #[inline(always)]
    pub fn binding_count(&self) -> u32 {
        self.0.borrow().binding_count()
    }
    #[inline(always)]
    pub fn kept_searches(&self) -> u32 {
        self.0.borrow().kept_searches()
    }
    #[inline(always)]
    pub fn enter(&self, scope: ScopeRef<'a>) -> ScopeRef<'a> {
        self.0.borrow_mut().enter(scope)
    }
    #[inline(always)]
    pub fn ever_template(&self, name: &Identifier) -> bool {
        self.0.borrow().ever_template(name)
    }
    #[inline(always)]
    pub fn note_late_primary(&self, name: Option<&Identifier>) -> Result<(), BadAlloc> {
        self.0.borrow_mut().note_late_primary(name)
    }
    #[inline(always)]
    pub fn reopen(&self, scope: ScopeRef<'a>) {
        self.0.borrow_mut().reopen(scope)
    }
    #[inline(always)]
    pub fn declare_ident(
        &self,
        scope: ScopeRef<'a>,
        name: &Identifier,
        binding: NameBinding<'a>,
    ) -> Result<(), BadAlloc> {
        self.0.borrow_mut().declare(scope, name, binding)
    }
    #[inline(always)]
    pub fn add_specialization(
        &self,
        primary: ScopeRef<'a>,
        specialization: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        self.0
            .borrow_mut()
            .add_specialization(primary, specialization)
    }
    #[inline(always)]
    pub fn note_specialization_base(&self, specialization: ScopeRef<'a>) -> Result<(), BadAlloc> {
        self.0.borrow_mut().note_specialization_base(specialization)
    }
    #[inline(always)]
    pub fn add_edge(&self, from: ScopeRef<'a>, to: ScopeRef<'a>) -> Result<(), BadAlloc> {
        self.0.borrow_mut().add_edge(from, to)
    }
    #[inline(always)]
    pub fn add_new_edge(&self, from: ScopeRef<'a>, to: ScopeRef<'a>) -> Result<(), BadAlloc> {
        self.0.borrow_mut().add_new_edge(from, to)
    }
    #[inline(always)]
    pub fn add_using_directive(
        &self,
        from: ScopeRef<'a>,
        nominated: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        self.0.borrow_mut().add_using_directive(from, nominated)
    }
    #[inline(always)]
    pub fn add_base_edge(
        &self,
        from: ScopeRef<'a>,
        to: ScopeRef<'a>,
        dependent: bool,
        specialization: bool,
        reached: &mut PointerMap,
    ) -> Result<(), BadAlloc> {
        self.0
            .borrow_mut()
            .add_base_edge(from, to, dependent, specialization, reached)
    }
    #[inline(always)]
    pub fn complete_class(&self, scope: ScopeRef<'a>, templated: bool) {
        self.0.borrow_mut().complete_class(scope, templated)
    }
    #[inline(always)]
    pub fn undo_to(&self, mark: u32) -> Result<(), BadAlloc> {
        self.0.borrow_mut().undo_to(mark)
    }
    #[inline(always)]
    pub fn detach(&self, mark: u32, changes: &mut Vec<Change<'a>>) -> Result<(), BadAlloc> {
        self.0.borrow_mut().detach(mark, changes)
    }
    #[inline(always)]
    pub fn reattach(
        &self,
        changes: &[Change<'a>],
        begin: usize,
        end: usize,
    ) -> Result<(), BadAlloc> {
        self.0.borrow_mut().reattach(changes, begin, end)
    }
    #[inline(always)]
    pub fn lookup_ident(
        &self,
        name: &Identifier,
        prefix_only: bool,
        namespace_only: bool,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        self.0
            .borrow_mut()
            .lookup(name, prefix_only, namespace_only)
    }
    #[inline(always)]
    pub fn member_conflicts(&self, name: &Identifier) -> bool {
        self.0.borrow().member_conflicts(name)
    }
    #[inline(always)]
    pub fn own_ident(&self, scope: ScopeRef<'a>, name: &Identifier) -> NameBinding<'a> {
        self.0.borrow().own(scope, name)
    }
    #[inline(always)]
    pub fn lookup_in_ident(
        &self,
        scope: ScopeRef<'a>,
        name: &Identifier,
        prefix_only: bool,
        specialization: bool,
        namespace_only: bool,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        self.0
            .borrow_mut()
            .lookup_in(scope, name, prefix_only, specialization, namespace_only)
    }
    #[inline(always)]
    pub fn unqualified_template_ident(&self, name: &Identifier) -> Result<bool, BadAlloc> {
        self.0.borrow_mut().unqualified_template(name)
    }
    #[inline(always)]
    pub fn member_categories_differ_ident(&self, primary: ScopeRef<'a>, name: &Identifier) -> bool {
        self.0.borrow().member_categories_differ(primary, name)
    }
    #[inline(always)]
    pub fn member_specialized_ident(&self, primary: ScopeRef<'a>, name: &Identifier) -> bool {
        self.0.borrow().member_specialized(primary, name)
    }
    #[inline(always)]
    pub fn push_unnamed(&self, kind: ScopeKind) -> Result<ScopeRef<'a>, BadAlloc> {
        self.0.borrow_mut().push(kind, None)
    }
    #[inline(always)]
    pub fn push_named(
        &self,
        kind: ScopeKind,
        name: Option<&'a Identifier>,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        self.0.borrow_mut().push(kind, name)
    }
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for AttributeToken {
    const ZEROED: Self = Self {
        name_space: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        scoped: crate::compat::zeroed::Zeroed::ZEROED,
        const_keyword: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// The mapped implementation is a child so its constructor can install the
// private arena pointer. The translated module keeps its existing export.
#[path = "parser_state/cursor.rs"]
pub mod parser_state_cpp;

/// A producer demand can run the registered pragma observers. They
/// access the separate shared log, leaving the producer loan exclusive.
pub(super) struct ParseDemand<'p, 'a, E> {
    stream: &'p ParseTokenStream<'a, E>,
    pub(super) replay: &'p RunSlot<StoredToken<'a>>,
}

impl<'a, E: ParseTokenThrown> ParseDemand<'_, 'a, E> {
    #[inline(always)]
    pub(super) fn stream(&self) -> &ParseTokenStream<'a, E> {
        self.stream
    }
}

impl<'a, E: ParseTokenThrown> ParseTokenStream<'a, E> {
    #[inline(never)]
    pub(super) fn new(
        input: &'a mut super::post_tokenizer_h::ParserPostTokenizer<'a, E>,
        spellings: MonotonicArena<'a>,
        c_source: bool,
        pragmas: &'a PragmaLog,
    ) -> Self {
        Self::empty(input, spellings, c_source, pragmas)
    }
}

impl super::preprocessor_h::VisibilityPragmaObserver for PragmaLog {
    fn note_visibility_pragma(
        &self,
        pragma: super::visibility_pragma_h::VisibilityPragma,
    ) -> Result<(), BadAlloc> {
        self.publish_visibility(pragma)
    }
}

impl super::preprocessor_h::CFloatPragmaObserver for PragmaLog {
    fn note_c_float_pragma(
        &self,
        pragma: super::c_float_pragmas_h::CFloatPragma,
        setting: super::c_float_pragmas_h::CPragmaSetting,
    ) -> Result<(), BadAlloc> {
        self.publish_c_float(pragma, setting)
    }
}

pub struct ParserOptions {
    pub hosted: bool,
    pub cxx14: bool,
    pub cxx17: bool,
    pub c_source: bool,
    pub lexical_hints: bool,
    pub cxx20: bool,
}
