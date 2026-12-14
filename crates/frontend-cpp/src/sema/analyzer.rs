//! Translation of dev/src/sema/analyzer.h.
//! All original owner state and inline method boundaries remain here;
//! out-of-line bodies stay in their separate frozen source mappings.
//! Owner references and monotonic arena handles retain `'a`. The represented
//! fields retain source order except physical reversal for C++ member drop order.
#![forbid(unsafe_code)]
use super::analysis_records_h::{
    BodyContext, Candidate, CopyFrame, LambdaFrame, PendingAccess, PendingGoto, PendingLabel,
    QualifiedNameWords,
};
use super::analyzer_keys_h::{
    DecltypeHash, DecltypeKey, EntityPair, EntityPairHash, FunctionOrderHash, FunctionOrderKey,
    LocalNumberHash, LocalNumberKey, PlaceholderHash, PlaceholderKey, SpecializationHash,
    SpecializationKey, SubstitutionHash, SubstitutionKey,
};
use super::ast_expressions_h::{BinaryExpr, BracedInitList, CallExpr, Expr, LiteralExpr};
use super::ast_names_h::TemplateParameterList;
use super::ast_types_h::{
    Attribute, DeclaratorSuffix, FunctionQualifier, Initializer, ParameterClause,
};
use super::constant_frames_h::ConstantStacks;
use super::constant_values_h::{ConstValue, ConstValueDraft};
use super::conversions_h::Operand;
use super::declaration_records_h::{
    EmptySubobject, LayoutFrame, NamePrefix, PendingExpr, PendingPrototype, SwitchContext,
};
use super::entity_records_h::{
    BaseClass, ClassEntity, DataMember, Entity, EnumeratorEntity, TemplateParameterEntity,
    VariableEntity,
};
use super::expression_facts_h::{Conversion, ConversionDraft, DemandList, ExprFacts};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::{Identifier, IdentifierInterner, InternError, InternErrorKind};
use super::instantiation_context_h::InstantiationScratch;
use super::lookup_h::{NameLookup, OverloadVariant};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::SemanticError;
use super::semantic_graph_h::{Binding, FunctionList, Scope};
use super::semantic_types_h::{Access, Type};
use super::semantic_unit_h::SemanticGraph;
use super::small_list_h::SmallList;
use super::stack_budget_h::stack_bytes_used;
use super::template_records_h::{ClassTemplateFacts, TypeList};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use super::vtable_records_h::{VirtualBase, VirtualSlot, VtableEntry, VtableSegment};
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::derived::GraphRef;
use crate::compat::map_slots::FnvU64SliceHash;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode};
use crate::compat::owned::MonotonicOwnedVec;
use crate::compat::reentrant::{
    ScopedCellSliceChain, ScopedMutChain, ScopedMutSlot, ScopedStackChain, ScopedStackSlot, Slot,
};
use crate::compat::rewind_pool::RewindPool;
use crate::compat::storage_slot::VecPair;
use crate::compat::typed_key::TypedKeyWord;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::ffi::{CStr, c_char};
use std::num::NonZeroU32;

/// `CppDefault`-compatible optional expression node handle for `SmallList`.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub(super) struct OptExprNode<'a>(pub(super) Option<Node<'a, Expr>>);

impl CppDefault for OptExprNode<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

// Standard unevaluated operands count in the low bits. A constant probe
// suppresses odr-use while retaining the ordinary operand grammar.
pub(super) const kConstantProbeOperand: u32 = 1 << 16;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct NameTypeUse(pub u8);
impl NameTypeUse {
    pub(super) const Type: Self = Self(0);
    pub(super) const TemplateArgument: Self = Self(1);
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DeclaratorUse {
    Declaration,
    Parameter,
    TypeId,
    TypeQuery,
}

#[derive(Clone, Copy, Default)]
pub(super) struct CAlignmentDeclaration {
    pub(super) strongest: u32,
    pub(super) second: u32,
    pub(super) definition: u64,
}

#[derive(Clone, Copy)]
pub(super) struct CForInitializer<'a> {
    pub(super) scope: Option<&'a Scope>,
    pub(super) location: u32,
}

#[derive(Clone, Copy)]
pub(super) struct CFunctionLinkage<'a> {
    pub(super) r#type: &'a Type,
    pub(super) file_declared: bool,
}

#[derive(Clone, Copy)]
pub(super) struct CVariableLinkage<'a> {
    pub(super) variable: ArenaNode<'a, VariableEntity>,
    pub(super) r#type: &'a Type,
    pub(super) file_declared: bool,
}

#[derive(Clone, Copy)]
pub(super) struct TentativeDefinition<'a> {
    pub(super) variable: ArenaNode<'a, VariableEntity>,
    pub(super) location: u32,
}

impl FlatMapHash<super::analyzer_keys_h::DefaultKey> for super::analyzer_keys_h::DefaultKeyHash {
    fn hash(&self, key: &super::analyzer_keys_h::DefaultKey) -> u64 {
        super::analyzer_keys_h::DefaultKeyHash::hash(self, key) as u64
    }
}

// Rust's map trait delegates to the separately mapped original hash bodies.
impl FlatMapHash<super::analyzer_keys_h::ChainKey> for super::analyzer_keys_h::ChainHash {
    fn hash(&self, key: &super::analyzer_keys_h::ChainKey) -> u64 {
        super::analyzer_keys_h::ChainHash::hash(self, key) as u64
    }
}
impl FlatMapHash<super::analyzer_keys_h::VirtualBaseKey>
    for super::analyzer_keys_h::VirtualBaseHash
{
    fn hash(&self, key: &super::analyzer_keys_h::VirtualBaseKey) -> u64 {
        super::analyzer_keys_h::VirtualBaseHash::hash(self, key) as u64
    }
}

impl FlatMapHash<PlaceholderKey> for PlaceholderHash {
    fn hash(&self, key: &PlaceholderKey) -> u64 {
        PlaceholderHash::hash(self, key) as u64
    }
}
impl FlatMapHash<LocalNumberKey> for LocalNumberHash {
    fn hash(&self, key: &LocalNumberKey) -> u64 {
        LocalNumberHash::hash(self, key) as u64
    }
}
impl FlatMapHash<EntityPair> for EntityPairHash {
    fn hash(&self, key: &EntityPair) -> u64 {
        EntityPairHash::hash(self, key) as u64
    }
}
impl FlatMapHash<FunctionOrderKey> for FunctionOrderHash {
    fn hash(&self, key: &FunctionOrderKey) -> u64 {
        FunctionOrderHash::hash(self, key) as u64
    }
}
#[derive(Clone, Copy)]
pub(super) struct DefaultArgumentDemand<'a> {
    pub(super) expression: Node<'a, Expr>,
    pub(super) head: Option<ArenaNode<'a, DemandList>>,
    pub(super) tail: Option<ArenaNode<'a, DemandList>>,
}

// Typed propagation of the source's semantic and allocation exceptions.
// The C++ exception object travels outside the normal return path. The value
// carried by Result is therefore a zero-sized marker, and the thrown object
// rests in a per-thread slot from the throw to its catch or destruction.
#[derive(Debug)]
pub enum AnalyzerFailureKind {
    Semantic(SemanticError),
    Allocation(BadAlloc),
    Length(crate::compat::RuntimeError),
    Limit(super::tool_errors_h::LimitError),
    Internal(super::internal_error_h::InternalError),
    Position(super::macro_expander_h::ExpansionFailure),
}
// The raw-pointer marker keeps the token on the thread that owns its slot.

/// A diagnostic message as the C++ passes one, a `const char*` to a
/// terminated string, kept thin so that a literal costs one constant.
///
/// A Message's text is a terminated string valid for as long as the Message
/// or any copy of it is used: new takes a C string literal or other static;
/// from_ptr is the raw form, whose caller vouches for that. So text() may
/// lend it safely.
///
/// Every Message text is a C string literal or a pointer to one stored
/// earlier (a recorded substitution failure, an evaluator's failure, a
/// deferred use's message, the C constraint table), so it is static,
/// terminated and never written.
/// An unchecked access whose SAFETY comment says "diagnostic literal"
/// relies on these facts.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Message(crate::compat::byte_string::StaticCStr);

impl Message {
    #[inline(always)]
    pub const fn new(text: &'static std::ffi::CStr) -> Self {
        Self(crate::compat::byte_string::StaticCStr::new(text))
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const c_char {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn text(&self) -> &'static std::ffi::CStr {
        self.0.as_c_str()
    }
}

pub struct AnalyzerFailure(std::marker::PhantomData<*const ()>);
thread_local! {
    static ANALYZER_EXCEPTION: std::cell::Cell<Option<AnalyzerFailureKind>> =
        const { std::cell::Cell::new(None) };
}
#[allow(non_snake_case)]
impl AnalyzerFailure {
    #[cold]
    #[inline(never)]
    fn throw(kind: AnalyzerFailureKind) -> Self {
        let previous = ANALYZER_EXCEPTION.with(|slot| slot.replace(Some(kind)));
        assert!(previous.is_none(), "one analyzer exception is in flight");
        Self(std::marker::PhantomData)
    }
    #[cold]
    pub fn Semantic(error: SemanticError) -> Self {
        Self::throw(AnalyzerFailureKind::Semantic(error))
    }
    #[cold]
    pub fn Allocation(error: BadAlloc) -> Self {
        Self::throw(AnalyzerFailureKind::Allocation(error))
    }
    #[cold]
    pub fn Length(error: crate::compat::RuntimeError) -> Self {
        Self::throw(AnalyzerFailureKind::Length(error))
    }
    #[cold]
    pub fn Limit(error: super::tool_errors_h::LimitError) -> Self {
        Self::throw(AnalyzerFailureKind::Limit(error))
    }
    #[cold]
    pub fn Internal(error: super::internal_error_h::InternalError) -> Self {
        Self::throw(AnalyzerFailureKind::Internal(error))
    }
    #[cold]
    pub fn Position(error: super::macro_expander_h::ExpansionFailure) -> Self {
        Self::throw(AnalyzerFailureKind::Position(error))
    }
    // The catch site receives the thrown object and ends the marker.
    #[cold]
    pub fn into_kind(self) -> AnalyzerFailureKind {
        std::mem::forget(self);
        ANALYZER_EXCEPTION.with(std::cell::Cell::take).must()
    }
}
impl Drop for AnalyzerFailure {
    #[cold]
    fn drop(&mut self) {
        drop(ANALYZER_EXCEPTION.with(std::cell::Cell::take));
    }
}
impl std::fmt::Debug for AnalyzerFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = ANALYZER_EXCEPTION.with(std::cell::Cell::take);
        let result = kind.fmt(formatter);
        ANALYZER_EXCEPTION.with(|slot| slot.set(kind));
        result
    }
}
impl From<super::macro_expander_h::ExpansionFailure> for AnalyzerFailure {
    fn from(error: super::macro_expander_h::ExpansionFailure) -> Self {
        use super::macro_expander_h::{ExpansionFailure, ExpansionFailureKind};
        match error.into_kind() {
            ExpansionFailureKind::Allocation(error) => error.into(),
            ExpansionFailureKind::String(error) => error.into(),
            error => Self::Position(ExpansionFailure::throw(error)),
        }
    }
}
impl From<BadAlloc> for AnalyzerFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<InternError> for AnalyzerFailure {
    fn from(error: InternError) -> Self {
        match error.into_kind() {
            InternErrorKind::Allocation(error) => Self::Allocation(error),
            InternErrorKind::Limit(error) => Self::Limit(error),
        }
    }
}
impl From<crate::compat::byte_string::StringError> for AnalyzerFailure {
    fn from(error: crate::compat::byte_string::StringError) -> Self {
        match error {
            crate::compat::byte_string::StringError::Allocation(error) => Self::Allocation(error),
            crate::compat::byte_string::StringError::Length(error) => Self::Length(error),
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AnalysisMode(pub(super) u8);
impl AnalysisMode {
    pub const Types: Self = Self(0);
    pub const Semantics: Self = Self(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct SubstitutionFailure {
    pub(super) message: Option<Message>,
    pub(super) location: u32,
    pub(super) transient: bool,
}
const _: () = assert!(
    std::mem::size_of::<SubstitutionFailure>() == urc_memory::host_layout(12, 16)
        && std::mem::align_of::<SubstitutionFailure>() == size_of::<usize>()
);
impl SubstitutionFailure {
    // Source SubstitutionFailure() aggregate value-initialization.
    #[inline(always)]
    pub(super) const fn empty() -> Self {
        Self {
            message: None,
            location: 0,
            transient: false,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ActiveSpecializationHeader {
    pub(super) primary: *const super::entity_records_h::Entity,
    pub(super) classes: usize,
}
#[derive(Clone, Copy)]
pub(super) enum SubstitutionContext<'a> {
    Class(&'a ClassEntity),
    Function(&'a FunctionEntity),
}
impl<'a> SubstitutionContext<'a> {
    #[inline(always)]
    pub(super) fn entity_ptr(self) -> *const super::entity_records_h::Entity {
        match self {
            Self::Class(cls) => std::ptr::from_ref(&cls.base),
            Self::Function(function) => std::ptr::from_ref(&function.base),
        }
    }
}

/// Access-check point: an arena scope, or a transient class/function context
/// synthesized by `settle_declaration_access`, `substitute_member`, or
/// `substituted_value` without constructing a stack `Scope`.
#[derive(Clone, Copy)]
pub(super) enum AccessPoint<'a> {
    Scope(&'a Scope),
    Class {
        parent: Option<&'a Scope>,
        class: &'a ClassEntity,
    },
    Function {
        parent: Option<&'a Scope>,
        function: &'a FunctionEntity,
    },
}

impl<'a> AccessPoint<'a> {
    #[inline(always)]
    pub(super) fn from_context(context: SubstitutionContext<'a>) -> Self {
        match context {
            SubstitutionContext::Class(class) => Self::Class {
                parent: class.base.owner.get(),
                class,
            },
            SubstitutionContext::Function(function) => Self::Function {
                parent: function.base.owner.get(),
                function,
            },
        }
    }

    #[inline(always)]
    pub(super) fn parent(self) -> Option<Self> {
        match self {
            Self::Scope(scope) => scope.parent.get().map(Self::Scope),
            Self::Class { parent, .. } | Self::Function { parent, .. } => parent.map(Self::Scope),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingExplicit<'a> {
    pub(super) condition: Node<'a, Expr>,
    pub(super) scope: ArenaNode<'a, Scope>,
}

#[derive(Clone, Copy)]
pub(super) enum AliasFact<'a> {
    Alias(ArenaNode<'a, super::template_records_h::AliasTemplateEntity>),
    Type(&'a Type),
}

// `first` = declared, `second` = implicit; drops `first` before `second`
// (exact C++ reverse member destruction order and 48B layout).
pub(super) type ClassDeductionSet<'a> = VecPair<ArenaNode<'a, FunctionEntity>>;

#[derive(Clone, Copy)]
pub(super) struct ConstraintOverloadKey {
    pub(super) primary: *const FunctionList,
    pub(super) hash: u64,
}

impl PartialEq for ConstraintOverloadKey {
    fn eq(&self, other: &Self) -> bool {
        self.primary == other.primary && self.hash == other.hash
    }
}
impl Eq for ConstraintOverloadKey {}

impl crate::compat::CppDefault for ConstraintOverloadKey {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct ConstraintOverloadHash;

impl FlatMapHash<ConstraintOverloadKey> for ConstraintOverloadHash {
    fn hash(&self, key: &ConstraintOverloadKey) -> u64 {
        (key.primary.addr() as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ key.hash
    }
}

pub(super) struct ConstraintOverload<'a> {
    pub(super) node: ArenaNode<'a, FunctionList>,
    pub(super) next: Option<&'a ConstraintOverload<'a>>,
}

impl crate::compat::CppDefault for ConstraintOverload<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

#[derive(Clone, Copy)]
pub(super) struct DeductionDefaultHeader<'a> {
    pub(super) pattern: &'a ClassEntity,
    pub(super) frame: &'a Scope,
}

#[derive(Clone, Copy)]
pub(super) struct MemberTemplateKey {
    pub(super) scope: *const Scope,
    pub(super) name: *const Identifier,
    pub(super) head: *const Type,
    pub(super) signature: u32,
}

impl PartialEq for MemberTemplateKey {
    fn eq(&self, other: &Self) -> bool {
        self.scope == other.scope
            && self.name == other.name
            && self.head == other.head
            && self.signature == other.signature
    }
}

impl CppDefault for MemberTemplateKey {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct MemberTemplateHash;

pub(super) struct MemberTemplate<'a> {
    pub(super) signature: Option<&'a Type>,
    pub(super) function: GraphRef<'a, FunctionEntity>,
    pub(super) next: Cell<Option<ArenaNode<'a, MemberTemplate<'a>>>>,
}

impl CppDefault for MemberTemplate<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct MemberTemplateSet<'a> {
    pub(super) own: Option<ArenaNode<'a, MemberTemplate<'a>>>,
    pub(super) imported: Option<ArenaNode<'a, MemberTemplate<'a>>>,
}

impl CppDefault for MemberTemplateSet<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

// Every member of the analyzer but its four owners (below) is a
// reentrant::Slot (constant_stacks_ is a record whose members are all Slots,
// "constant stacks shared"), so the analyzer is shared by reference while the records
// that hold its address (the class
// completer, the constant evaluators, instantiation and deduction contexts
// and the others with a *mut Analyzer) re-enter it: &*a lends the live
// analyzer for a call, and such borrows coexist because every write goes
// through a Slot. No &mut Analyzer is made except by the leaves befriends
// and begin_declaration_access, which do not re-enter the analyzer and run
// while no other borrow of it is used. A block that reads or writes a member
// in place through Slot::raw holds no reference into that member across a
// call that can reach the same member. An element pointer formed from a
// member vector stays within its elements (or one past them), as the C++
// operator[] on the same std::vector does, and is formed again after any
// call that can grow or shrink the vector.
// An unchecked access whose SAFETY comment says "analyzer member slots"
// relies on these facts.
//
// Analyzer owners. `graph_`, `types_`, `names_`, `identifiers_` and `arena_`
// are borrowed references / monotonic arena handles set when the analyzer is
// built and never changed again. Every referenced owner outlives `'a`, and
// post-construction mutation inside them goes through `Cell`s, `Slot`s and
// monotonic arena bump allocation, so shared `&'a` references coexist cleanly.
// `body_` is not an owner: it is the current body context, null outside a body,
// and stays a `Slot`. An access whose SAFETY comment says "analyzer owners"
// relies on these facts.
pub struct Analyzer<'a> {
    // Physical reverse declaration order preserves every C++ member destruction.
    // `scratch_pool_` drops first (matching the former `Drop for Analyzer`).
    pub(super) scratch_pool_: MonotonicOwnedVec<InstantiationScratch<'a>>,
    pub(super) namings_: Slot<Vec<&'a ClassEntity>>,
    pub(super) naming_index_: Slot<PointerMap>,
    pub(super) explicits_: Slot<Vec<PendingExplicit<'a>>>,
    pub(super) alias_facts_: Slot<Vec<AliasFact<'a>>>,
    pub(super) alias_index_: Slot<PointerMap>,
    pub(super) type_id_alignment_: Slot<u32>,
    pub(super) named_binding_: Slot<Option<&'a Binding>>,
    pub(super) fact_free_defaults_: Slot<PointerMap>,
    pub(super) unbound_defaults_: Slot<
        FlatMap<
            super::analyzer_keys_h::DefaultKey,
            &'a Type,
            super::analyzer_keys_h::DefaultKeyHash,
        >,
    >,
    pub(super) representation_bits_: Slot<Vec<u64>>,
    pub(super) representation_index_: Slot<PointerMap>,
    pub(super) aligned_variables_: Slot<PointerMap>,
    pub(super) alias_alignments_: Slot<PointerMap>,
    pub(super) explicit_index_: Slot<PointerMap>,
    pub(super) synthesized_values_: Slot<Vec<&'a Type>>,
    pub(super) synthesized_templates_: Slot<Vec<&'a Type>>,
    pub(super) alias_specializations_:
        Slot<FlatMap<SpecializationKey<'a>, ArenaNode<'a, Binding>, SpecializationHash>>,
    pub(super) template_name_placeholders_:
        Slot<FlatMap<PlaceholderKey, ArenaNode<'a, TemplateParameterEntity>, PlaceholderHash>>,
    pub(super) template_template_parameters_:
        Slot<FlatMap<KeySlice<'a, u64>, ArenaNode<'a, TemplateParameterEntity>, FnvU64SliceHash>>,
    pub(super) function_orderings_: Slot<FlatMap<FunctionOrderKey, bool, FunctionOrderHash>>,
    pub(super) partial_orderings_: Slot<FlatMap<EntityPair, bool, EntityPairHash>>,
    pub(super) partial_argument_predecessors_: Slot<Vec<ArenaNode<'a, ClassEntity>>>,
    pub(super) partial_argument_predecessor_index_: Slot<PointerMap>,
    pub(super) partial_arguments_:
        Slot<FlatMap<SpecializationKey<'a>, ArenaNode<'a, ClassEntity>, SpecializationHash>>,
    pub(super) partial_index_:
        Slot<FlatMap<SpecializationKey<'a>, ArenaNode<'a, Entity>, SpecializationHash>>,
    pub(super) deduced_defaults_:
        Slot<FlatMap<SpecializationKey<'a>, &'a Type, SpecializationHash>>,
    pub(super) specializing_:
        ScopedCellSliceChain<ActiveSpecializationHeader, Option<&'a Type>, ()>,
    pub(super) template_clauses_: Slot<Vec<Node<'a, Expr>>>,
    pub(super) template_clause_index_: Slot<PointerMap>,
    pub(super) constraint_subsumptions_: Slot<FlatMap<EntityPair, bool, EntityPairHash>>,
    pub(super) constraint_overloads_:
        Slot<FlatMap<ConstraintOverloadKey, &'a ConstraintOverload<'a>, ConstraintOverloadHash>>,
    pub(super) indexed_constraint_overloads_: Slot<Vec<Option<&'a OverloadVariant<'a>>>>,
    pub(super) constraint_overload_groups_: Slot<PointerMap>,
    pub(super) constraint_normalizations_: Slot<
        FlatMap<
            SpecializationKey<'a>,
            ArenaNode<'a, super::template_records_h::ConstraintNormalization>,
            SpecializationHash,
        >,
    >,
    pub(super) constraint_atoms_: Slot<
        FlatMap<KeySlice<'a, u64>, &'a super::template_records_h::ConstraintNode, FnvU64SliceHash>,
    >,
    pub(super) template_constraints_:
        Slot<Vec<ArenaNode<'a, super::template_records_h::ConstraintPredicate>>>,
    pub(super) placeholder_constraints_: Slot<Vec<RefNode<'a, super::ast_types_h::DeclSpecifier>>>,
    pub(super) placeholder_constraint_index_: Slot<PointerMap>,
    pub(super) function_constraint_index_: Slot<PointerMap>,
    pub(super) template_constraint_index_: Slot<PointerMap>,
    pub(super) concept_evaluations_: Slot<
        FlatMap<
            SpecializationKey<'a>,
            &'a super::template_records_h::ConceptEvaluation,
            SpecializationHash,
        >,
    >,
    pub(super) specializations_:
        Slot<FlatMap<SpecializationKey<'a>, ArenaNode<'a, Entity>, SpecializationHash>>,
    pub(super) conversion_count_: Slot<usize>,
    pub(super) conversion_slots_: Slot<Vec<Option<&'a Conversion>>>,
    pub(super) aggregate_arguments_: Slot<Option<Node<'a, BracedInitList>>>,
    pub(super) empty_list_epoch_: Slot<u32>,
    pub(super) default_ordinals_: Slot<Vec<u32>>,
    pub(super) default_ordinal_index_: Slot<PointerMap>,
    pub(super) added_default_ordinals_: Slot<Vec<u32>>,
    pub(super) added_defaults_: Slot<PointerMap>,
    pub(super) association_epoch_: Slot<u32>,
    pub(super) adl_classes_: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_pending_: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_enclosing_: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_namespaces_: Slot<Vec<GraphRef<'a, Scope>>>,
    pub(super) adl_functions_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) candidate_epoch_: Slot<u32>,
    pub(super) converter_scratch_: Slot<Vec<&'a FunctionEntity>>,
    pub(super) operator_set_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) operator_keys_: Slot<Vec<Option<&'a Identifier>>>,
    pub(super) ref_qualified_members_: Slot<u32>,
    pub(super) operand_options_: Slot<Vec<&'a Type>>,
    pub(super) user_candidates_: Slot<Vec<UserCandidate<'a>>>,
    pub(super) conversion_seen_: Slot<PointerMap>,
    pub(super) conversion_hiding_: [Slot<PointerMap>; 2],
    pub(super) conversion_path_: Slot<Vec<ConversionStep<'a>>>,
    pub(super) conversion_set_scratch_: Slot<Vec<ArenaNode<'a, Binding>>>,
    pub(super) conversion_set_list_: Slot<Vec<&'a [ArenaNode<'a, Binding>]>>,
    pub(super) conversion_sets_: Slot<PointerMap>,
    pub(super) conversion_scratch_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) copy_frames_: Slot<Vec<CopyFrame<'a>>>,
    pub(super) overload_set_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) candidates_: Slot<Vec<Candidate<'a>>>,
    pub(super) synthesized_: Slot<Vec<&'a Type>>,
    pub(super) class_instantiations_: Slot<Vec<ClassInstantiation<'a>>>,
    pub(super) defaulted_constexprs_: Slot<Vec<DefaultedConstexpr<'a>>>,
    pub(super) checked_contextual_exceptions_: Slot<PointerMap>,
    pub(super) contextual_exception_comparisons_: Slot<Vec<Vec<PendingExceptionComparison<'a>>>>,
    pub(super) contextual_exception_index_: Slot<PointerMap>,
    pub(super) exception_comparisons_: Slot<Vec<PendingExceptionComparison<'a>>>,
    pub(super) noexcepts_: Slot<Vec<PendingNoexcept<'a>>>,
    pub(super) pending_member_scopes_: Slot<Vec<PendingMemberInitializer<'a>>>,
    pub(super) pending_member_initializers_: Slot<PointerMap>,
    pub(super) noexcept_index_: Slot<PointerMap>,
    // A record of Slots ("constant stacks shared", constant_frames_h.rs).
    pub(super) constant_stacks_: ConstantStacks<'a>,
    pub(super) constant_scratch_: Slot<RewindPool<ConstValueDraft<'a>>>,
    pub(super) text_literals_: Slot<Vec<Node<'a, LiteralExpr>>>,
    pub(super) text_literal_index_: Slot<PointerMap>,
    pub(super) source_immediates_: Slot<Vec<DraftVal<'a, ExprFacts>>>,
    pub(super) source_immediate_index_: Slot<PointerMap>,
    pub(super) source_location_fields_: Slot<[Option<&'a DataMember>; 4]>,
    pub(super) source_location_type_: Slot<Option<&'a Type>>,
    pub(super) library_nans_: Slot<[Option<ArenaNode<'a, FunctionEntity>>; 3]>,
    pub(super) literal_values_: Slot<Vec<&'a ConstValue>>,
    pub(super) literal_index_: Slot<PointerMap>,
    pub(super) stored_references_: Slot<PointerMap>,
    pub(super) scalar_initializers_: Slot<Vec<&'a ConstValue>>,
    pub(super) c_static_values_: Slot<Vec<&'a ConstValue>>,
    pub(super) c_static_value_index_: Slot<PointerMap>,
    pub(super) scalar_initializer_index_: Slot<PointerMap>,
    pub(super) evaluated_: Slot<Vec<&'a ConstValue>>,
    pub(super) evaluated_index_: Slot<PointerMap>,
    pub(super) pending_member_enums_: Slot<Vec<ArenaNode<'a, super::entity_records_h::EnumEntity>>>,
    pub(super) inherited_heads_: Slot<FlatMap<EntityPair, u32, EntityPairHash>>,
    pub(super) inherited_specializations_: Slot<Vec<InheritedSpecialization<'a>>>,
    pub(super) selected_specializations_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) demanded_definitions_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) named_instantiations_: Slot<Vec<NamedInstantiation<'a>>>,
    pub(super) explicit_class_instantiations_: Slot<Vec<&'a ClassEntity>>,
    pub(super) explicit_instantiations_: Slot<Vec<&'a FunctionEntity>>,
    pub(super) parameter_objects_: Slot<Vec<ArenaNode<'a, VariableEntity>>>,
    pub(super) parameter_object_index_: Slot<PointerMap>,
    pub(super) demanded_variables_: Slot<Vec<&'a VariableEntity>>,
    pub(super) converting_only_: Slot<bool>,
    pub(super) explicit_arguments_: ScopedStackSlot<Option<TypeList<'a>>>,
    pub(super) standard_only_: Slot<bool>,
    pub(super) alignment_type_: Slot<Option<&'a Type>>,
    pub(super) eliding_direct_: Slot<bool>,
    pub(super) direct_class_: Slot<Option<&'a ClassEntity>>,
    pub(super) argument_scratch_: Slot<Vec<ConversionDraft<'a>>>,
    pub(super) sequences_: Slot<Vec<ConversionDraft<'a>>>,
    pub(super) case_values_: Slot<Vec<u64>>,
    pub(super) label_chain_: Slot<Vec<&'a Scope>>,
    pub(super) goto_chain_: Slot<Vec<&'a Scope>>,
    pub(super) closure_context_numbers_: Slot<
        FlatMap<
            super::analyzer_keys_h::ClosureContextKey,
            u32,
            super::analyzer_keys_h::ClosureContextHash,
        >,
    >,
    pub(super) local_numbers_: Slot<FlatMap<LocalNumberKey, u32, LocalNumberHash>>,
    pub(super) gotos_: Slot<Vec<PendingGoto<'a>>>,
    pub(super) labels_: Slot<Vec<PendingLabel<'a>>>,
    pub(super) binary_spine_: Slot<Vec<Node<'a, BinaryExpr>>>,
    pub(super) group_candidates_: Slot<Vec<DraftVal<'a, VtableEntry>>>,
    pub(super) group_members_: Slot<Vec<u32>>,
    pub(super) group_starts_: Slot<Vec<u32>>,
    pub(super) group_subobjects_: Slot<Vec<GroupSubobject<'a>>>,
    pub(super) group_depths_: Slot<PointerMap>,
    pub(super) group_shared_: Slot<PointerMap>,
    pub(super) group_chain_: Slot<PointerMap>,
    pub(super) group_entries_: Slot<Vec<DraftVal<'a, VtableEntry>>>,
    pub(super) group_segments_: Slot<Vec<DraftVal<'a, VtableSegment>>>,
    pub(super) virtual_base_marks_: Slot<PointerMap>,
    pub(super) virtual_base_scratch_: Slot<Vec<DraftVal<'a, VirtualBase>>>,
    pub(super) grouped_classes_: Slot<Vec<&'a ClassEntity>>,
    pub(super) slot_level_chain_: Slot<Vec<&'a ClassEntity>>,
    pub(super) slot_level_store_: Slot<Vec<Option<&'a ClassEntity>>>,
    pub(super) slot_level_index_: Slot<PointerMap>,
    pub(super) virtual_base_indexed_: Slot<PointerMap>,
    pub(super) virtual_base_index_: Slot<
        FlatMap<
            super::analyzer_keys_h::VirtualBaseKey,
            bool,
            super::analyzer_keys_h::VirtualBaseHash,
        >,
    >,
    pub(super) chain_walk_: Slot<Vec<&'a ClassEntity>>,
    pub(super) chain_overriders_: Slot<
        FlatMap<
            super::analyzer_keys_h::ChainKey,
            Option<ArenaNode<'a, FunctionEntity>>,
            super::analyzer_keys_h::ChainHash,
        >,
    >,
    pub(super) share_chain_: Slot<PointerMap>,
    pub(super) share_next_: Slot<Vec<u32>>,
    pub(super) share_heads_: Slot<PointerMap>,
    pub(super) share_levels_: Slot<PointerMap>,
    pub(super) share_offsets_: Slot<Vec<u64>>,
    pub(super) claimants_: Slot<PointerMap>,
    pub(super) claim_virtual_nodes_: Slot<PointerMap>,
    pub(super) claim_frames_: Slot<Vec<ClaimFrame<'a>>>,
    pub(super) claim_nodes_: Slot<Vec<ClaimNode<'a>>>,
    pub(super) claim_entries_: Slot<Vec<ClaimEntry<'a>>>,
    pub(super) claim_heads_: Slot<PointerMap>,
    pub(super) claim_vbases_: Slot<PointerMap>,
    pub(super) layout_claims_: Slot<bool>,
    pub(super) has_indirect_stack_: Slot<Vec<&'a ClassEntity>>,
    pub(super) has_indirect_: Slot<PointerMap>,
    pub(super) indirect_primary_set_: Slot<PointerMap>,
    pub(super) itanium_walk_: Slot<Vec<&'a BaseClass>>,
    pub(super) itanium_stack_: Slot<Vec<&'a ClassEntity>>,
    pub(super) itanium_expanded_: Slot<PointerMap>,
    pub(super) itanium_seen_: Slot<PointerMap>,
    pub(super) itanium_nearly_empty_: Slot<PointerMap>,
    pub(super) itanium_primaries_: Slot<Vec<&'a ClassEntity>>,
    pub(super) itanium_primary_index_: Slot<PointerMap>,
    pub(super) slot_work_: Slot<Vec<DraftVal<'a, VirtualSlot>>>,
    pub(super) slot_chain_: Slot<Vec<&'a ClassEntity>>,
    pub(super) virtual_signatures_: Slot<PointerMap>,
    pub(super) virtual_names_: Slot<PointerMap>,
    pub(super) override_visits_: Slot<PointerMap>,
    pub(super) member_addresses_: Slot<Vec<MemberAddress<'a>>>,
    pub(super) member_address_index_: Slot<PointerMap>,
    pub(super) argument_demanded_: Slot<FlatMap<EntityPair, bool, EntityPairHash>>,
    pub(super) top_argument_demand_head_: Slot<u32>,
    pub(super) argument_demand_heads_: Slot<PointerMap>,
    pub(super) argument_demands_: Slot<Vec<ArgumentDemand<'a>>>,
    pub(super) base_leads_target_: Slot<Option<&'a ClassEntity>>,
    pub(super) base_leads_: Slot<PointerMap>,
    pub(super) base_frames_: Slot<Vec<BaseWalkFrame<'a>>>,
    pub(super) access_target_: Slot<Option<&'a ClassEntity>>,
    pub(super) access_classes_: Slot<Vec<&'a ClassEntity>>,
    pub(super) access_declarations_: Slot<Vec<(&'a ClassEntity, &'a Binding)>>,
    pub(super) access_frontier_: Slot<PointerMap>,
    pub(super) using_names_: Slot<crate::compat::bit_vector::BitVector>,
    pub(super) access_location_: Slot<u32>,
    pub(super) access_unreached_: Slot<PointerMap>,
    pub(super) member_paths_: Slot<PointerMap>,
    pub(super) access_paths_: Slot<PointerMap>,
    pub(super) direct_base_classes_: Slot<PointerMap>,
    pub(super) direct_bases_: Slot<FlatMap<EntityPair, &'a BaseClass, EntityPairHash>>,
    pub(super) table_facts_: Slot<Vec<u8>>,
    pub(super) table_stack_: Slot<Vec<(&'a ClassEntity, Option<&'a BaseClass>)>>,
    pub(super) table_order_: Slot<Vec<&'a ClassEntity>>,
    pub(super) chain_bottom_list_: Slot<Vec<&'a ClassEntity>>,
    pub(super) chain_bottoms_: Slot<PointerMap>,
    pub(super) base_tables_: Slot<PointerMap>,
    pub(super) base_table_: Slot<FlatMap<EntityPair, u8, EntityPairHash>>,
    pub(super) simple_hierarchies_: Slot<PointerMap>,
    pub(super) base_path_memo_: Slot<PointerMap>,
    pub(super) nothrow_targets_: Slot<PointerMap>,
    pub(super) exception_overrides_: Slot<Vec<ExceptionOverride<'a>>>,
    pub(super) pending_throws_: Slot<Vec<PendingThrow<'a>>>,
    pub(super) pending_overrides_: Slot<Vec<PendingOverride<'a>>>,
    pub(super) override_stack_: Slot<Vec<OverrideStep<'a>>>,
    pub(super) override_key_: Slot<Option<&'a Identifier>>,
    pub(super) final_key_: Slot<Option<&'a Identifier>>,
    pub(super) value_key_: Slot<Option<&'a Identifier>>,
    pub(super) decltype_key_: Slot<Option<&'a Identifier>>,
    pub(super) invoker_key_: Slot<Option<&'a Identifier>>,
    pub(super) range_for_identifiers_: Slot<[Option<&'a Identifier>; 10]>,
    pub(super) this_key_: Slot<Option<&'a Identifier>>,
    pub(super) pretyped_: Slot<[Option<Node<'a, Expr>>; 2]>,
    pub(super) auto_deduced_: Slot<Option<&'a Type>>,
    pub(super) repeated_type_bounds_: ScopedStackSlot<SmallList<OptExprNode<'a>, 8>>,
    pub(super) c_definition_suffix_: Slot<Option<RefNode<'a, DeclaratorSuffix>>>,
    pub(super) placeholder_suffix_: Slot<Option<RefNode<'a, DeclaratorSuffix>>>,
    pub(super) auto_declarator_: Slot<bool>,
    pub(super) plan_deleted_: Slot<bool>,
    pub(super) potentially_throwing_: Slot<u32>,
    pub(super) incomplete_classes_seen_: Slot<u32>,
    pub(super) substitution_location_: Slot<u32>,
    pub(super) failure_: Slot<SubstitutionFailure>,
    pub(super) decltype_call_: Slot<Option<Node<'a, Expr>>>,
    pub(super) default_argument_scope_: Slot<Option<&'a Scope>>,
    pub(super) lambda_frames_: ScopedStackChain<LambdaFrame<'a>>,
    pub(super) capture_scan_: Slot<Option<NonZeroU32>>,
    pub(super) pending_lambda_: Slot<Option<NonZeroU32>>,
    pub(super) deducing_call_: Slot<Option<&'a FunctionEntity>>,
    pub(super) substitution_context_: Slot<Option<SubstitutionContext<'a>>>,
    pub(super) deduced_element_: Slot<i32>,
    pub(super) ordering_template_defaults_: ScopedStackSlot<TypeList<'a>>,
    pub(super) placeholders_made_: Slot<u32>,
    pub(super) soft_substitution_: Slot<u32>,
    pub(super) member_callee_: Slot<Option<Node<'a, Expr>>>,
    pub(super) callee_name_: Slot<bool>,
    pub(super) template_arguments_: Slot<u32>,
    pub(super) copy_subobject_answers_: Slot<PointerMap>,
    pub(super) trivial_default_classes_: Slot<PointerMap>,
    pub(super) trivial_shape_classes_: Slot<PointerMap>,
    pub(super) trait_literal_classes_: Slot<PointerMap>,
    pub(super) catch_parameters_: Slot<PointerMap>,
    pub(super) builtin_list_keys_: Slot<[Option<&'a Identifier>; 2]>,
    pub(super) type_pack_element_: Slot<Option<&'a super::template_records_h::AliasTemplateEntity>>,
    pub(super) type_pack_element_key_: Slot<Option<&'a Identifier>>,
    pub(super) bad_alloc_key_: Slot<Option<&'a Identifier>>,
    pub(super) initializer_list_key_: Slot<Option<&'a Identifier>>,
    pub(super) std_key_: Slot<Option<&'a Identifier>>,
    pub(super) type_info_: Slot<Option<&'a ClassEntity>>,
    pub(super) deferring_: Slot<u32>,
    pub(super) deferred_uses_: Slot<Vec<DeferredUse<'a>>>,
    pub(super) deferring_reserved_: Slot<u32>,
    pub(super) immediate_conversions_: Slot<Vec<&'a ConstValue>>,
    pub(super) immediate_conversion_index_: Slot<PointerMap>,
    pub(super) outstanding_immediate_names_: Slot<u32>,
    pub(super) immediate_names_: Slot<Vec<ImmediateName<'a>>>,
    pub(super) immediate_name_index_: Slot<PointerMap>,
    pub(super) unevaluated_: Slot<u32>,
    pub(super) c_legacy_initializer_: Slot<CLegacyInitializer>,
    pub(super) c_constexpr_initializer_: Slot<bool>,
    pub(super) c_static_initializer_: Slot<bool>,
    pub(super) flexible_given_: Slot<bool>,
    pub(super) flexible_class_: Slot<Option<&'a ClassEntity>>,
    pub(super) flexible_list_: Slot<Option<Node<'a, BracedInitList>>>,
    pub(super) initializing_: Slot<Option<RefNode<'a, Initializer>>>,
    pub(super) current_epoch_: Slot<u32>,
    pub(super) root_epoch_: Slot<u32>,
    pub(super) demand_epoch_: Slot<u32>,
    pub(super) demanding_: Slot<Option<ArenaNode<'a, FunctionEntity>>>,
    pub(super) switch_statement_: ScopedStackSlot<SwitchContext<'a>>,
    pub(super) body_: ScopedMutChain<BodyContext<'a>>,
    pub(super) conversions_: super::conversions_h::ConversionRules<'a, AnalyzerFailure>,
    pub(super) conflict_hint_: Slot<EmptySubobject<'a>>,
    pub(super) conflict_root_: Slot<Option<&'a ClassEntity>>,
    pub(super) layout_budget_: Slot<u64>,
    pub(super) empty_record_tail_: Slot<u64>,
    pub(super) empty_record_limit_: Slot<u64>,
    pub(super) max_empty_offset_: Slot<u64>,
    pub(super) empty_count_: Slot<u32>,
    pub(super) bit_run_fields_: Slot<Vec<BitRunField<'a>>>,
    pub(super) bit_runs_: Slot<Vec<BitRun>>,
    pub(super) layout_frames_: Slot<Vec<LayoutFrame<'a>>>,
    pub(super) empty_work_: Slot<Vec<EmptySubobject<'a>>>,
    pub(super) empty_subobjects_: Slot<Vec<EmptySubobject<'a>>>,
    pub(super) expression_work_: Slot<Vec<PendingExpr<'a>>>,
    pub(super) enumerator_scratch_: Slot<Vec<ArenaNode<'a, EnumeratorEntity>>>,
    pub(super) parameter_scratch_: Slot<Vec<&'a Type>>,
    pub(super) pending_prototype_: Slot<PendingPrototype<'a>>,
    pub(super) decltype_auto_placeholder_: Slot<Option<&'a Type>>,
    pub(super) auto_placeholder_: Slot<Option<&'a Type>>,
    pub(super) delete_array_key_: Slot<Option<&'a Identifier>>,
    pub(super) new_array_key_: Slot<Option<&'a Identifier>>,
    pub(super) assign_key_: Slot<Option<&'a Identifier>>,
    pub(super) builtin_names_: Slot<Vec<u8>>,
    pub(super) int128_key_: Slot<Option<&'a Identifier>>,
    pub(super) complex_keys_: Slot<[Option<&'a Identifier>; 3]>,
    pub(super) pretty_function_: Slot<Option<&'a Identifier>>,
    pub(super) function_name_: Slot<Option<&'a Identifier>>,
    pub(super) func_: Slot<Option<&'a Identifier>>,
    pub(super) nullptr_t_: Slot<Option<&'a Identifier>>,
    pub(super) conversion_key_: Slot<Option<&'a Identifier>>,
    pub(super) destructor_key_: Slot<Option<&'a Identifier>>,
    pub(super) constructor_key_: Slot<Option<&'a Identifier>>,
    pub(super) stack_budget_: Slot<usize>,
    pub(super) stack_base_: Slot<usize>,
    pub(super) c_function_constraints_: Slot<Vec<CFunctionConstraint<'a>>>,
    pub(super) c_inline_constraint_: ScopedMutSlot<CFunctionConstraint<'a>>,
    pub(super) c_tentative_definitions_: Slot<Vec<TentativeDefinition<'a>>>,
    pub(super) c_alignment_declarations_: Slot<Vec<CAlignmentDeclaration>>,
    pub(super) c_alignment_index_: Slot<PointerMap>,
    pub(super) c_variable_linkages_: Slot<Vec<CVariableLinkage<'a>>>,
    pub(super) c_variable_linkage_index_: Slot<PointerMap>,
    pub(super) c_function_linkages_: Slot<Vec<CFunctionLinkage<'a>>>,
    pub(super) c_function_linkage_index_: Slot<PointerMap>,
    pub(super) c_functions_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) c_function_index_: Slot<PointerMap>,
    pub(super) block_linkage_index_: Slot<PointerMap>,
    pub(super) block_linkages_: Slot<Vec<BlockLinkage<'a>>>,
    pub(super) c_for_initializer_: Slot<CForInitializer<'a>>,
    pub(super) linkage_specified_: Slot<bool>,
    pub(super) linkage_extern_: Slot<bool>,
    pub(super) c_language_: Slot<bool>,
    pub(super) short_wchar_: Slot<bool>,
    pub(super) c_freestanding_: Slot<bool>,
    pub(super) c_explicit_extension_: Slot<bool>,
    pub(super) c_ms_anonymous_structs_: Slot<bool>,
    pub(super) c_pedantic_: Slot<bool>,
    pub(super) c23_: Slot<bool>,
    pub(super) c_before_c99_: Slot<bool>,
    pub(super) c_source_: Slot<bool>,
    pub(super) base_object_: Slot<Option<&'a ClassEntity>>,
    pub(super) lambda_bodies_: Slot<u32>,
    pub(super) captured_: Slot<FlatMap<EntityPair, bool, EntityPairHash>>,
    pub(super) friendships_: Slot<FlatMap<EntityPair, bool, EntityPairHash>>,
    pub(super) pending_access_: Slot<Vec<PendingAccess<'a>>>,
    pub(super) fixed_access_depth_: Slot<u32>,
    pub(super) fixed_access_probe_: Slot<Option<bool>>,
    pub(super) access_deferral_: Slot<Option<&'a Scope>>,
    pub(super) lone_class_attributes_: Slot<Option<RefNode<'a, Attribute>>>,
    pub(super) redeclared_: Slot<bool>,
    pub(super) declaration_class_: Slot<Option<&'a Scope>>,
    pub(super) last_prefix_: Slot<NamePrefix<'a>>,
    pub(super) naming_class_: Slot<Option<&'a ClassEntity>>,
    pub(super) last_functions_: Slot<Option<ArenaNode<'a, FunctionList>>>,
    pub(super) last_callee_function_: Cell<Option<ArenaNode<'a, FunctionEntity>>>,
    pub(super) declarator_flags_: Cell<u8>,
    pub(super) expression_scope_: Slot<Option<ArenaNode<'a, Scope>>>,
    pub(super) member_scope_: Slot<Option<&'a Scope>>,
    pub(super) current_access_: Slot<TokenKind>,
    pub(super) suppress_implicit_: Slot<bool>,
    pub(super) anonymous_enums_: Slot<u32>,
    pub(super) captured_pack_bindings_: Slot<PointerMap>,
    pub(super) alias_pack_parameters_: Slot<PointerMap>,
    pub(super) pack_expansion_memo_: Slot<PointerMap>,
    // Sparse whole-pack captures, owned by the analyzer through deferred replay.
    pub(super) pending_whole_arguments_: Slot<Vec<&'a Type>>,
    pub(super) decltype_substitutions_:
        Slot<FlatMap<SubstitutionKey<'a>, Option<&'a Type>, SubstitutionHash>>,
    pub(super) ordering_argument_memo_: Slot<PointerMap>,
    pub(super) keyed_sizeof_pack_: Slot<bool>,
    pub(super) keyed_dependent_: Slot<bool>,
    pub(super) named_parameters_: ScopedMutSlot<u64>,
    pub(super) qualified_names_: Slot<Vec<QualifiedNameWords<'a>>>,
    pub(super) decltype_words_: Slot<Vec<TypedKeyWord<'a, Type, Entity, Identifier>>>,
    pub(super) representatives_: Slot<Vec<&'a TemplateParameterEntity>>,
    pub(super) placeholder_representatives_: Slot<PointerMap>,
    pub(super) default_argument_frames_: Slot<
        FlatMap<
            super::analyzer_keys_h::DefaultKey,
            ArenaNode<'a, Scope>,
            super::analyzer_keys_h::DefaultKeyHash,
        >,
    >,
    pub(super) default_argument_demands_: Slot<Vec<Option<ArenaNode<'a, DemandList>>>>,
    pub(super) default_argument_demand_index_: Slot<PointerMap>,
    pub(super) default_argument_demand_: ScopedMutSlot<DefaultArgumentDemand<'a>>,
    pub(super) default_argument_scopes_: Slot<Vec<ArenaNode<'a, Scope>>>,
    pub(super) default_argument_scope_index_: Slot<PointerMap>,
    pub(super) parameter_positions_: Slot<PointerMap>,
    pub(super) partial_deduced_: Slot<Vec<&'a [Option<&'a Type>]>>,
    pub(super) partial_deduced_index_: Slot<PointerMap>,
    pub(super) member_partial_patterns_: Slot<Vec<ArenaNode<'a, ClassEntity>>>,
    pub(super) member_partial_definitions_: Slot<PointerMap>,
    pub(super) outside_paired_classes_: Slot<PointerMap>,
    pub(super) outside_members_: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) outside_member_index_: Slot<PointerMap>,
    pub(super) member_templates_:
        Slot<FlatMap<MemberTemplateKey, MemberTemplateSet<'a>, MemberTemplateHash>>,
    pub(super) member_template_type_hashes_: Slot<PointerMap>,
    pub(super) decltype_equivalents_:
        Slot<FlatMap<DecltypeKey<'a>, ArenaNode<'a, TemplateParameterEntity>, DecltypeHash>>,
    pub(super) keyed_callee_: Slot<bool>,
    pub(super) keyed_callee_lookup_: Slot<bool>,
    pub(super) constraint_keying_: Slot<bool>,
    pub(super) equivalence_keying_: Slot<bool>,
    pub(super) decltype_placeholders_:
        Slot<FlatMap<DecltypeKey<'a>, ArenaNode<'a, TemplateParameterEntity>, DecltypeHash>>,
    pub(super) placeholders_:
        Slot<FlatMap<PlaceholderKey, ArenaNode<'a, Binding>, PlaceholderHash>>,
    pub(super) positional_: Slot<Vec<Vec<ArenaNode<'a, TemplateParameterEntity>>>>,
    pub(super) instantiation_depth_: Slot<u32>,
    pub(super) fixed_template_values_: Slot<Vec<FixedTemplateValue<'a>>>,
    pub(super) template_entities_: Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    pub(super) specialization_levels_: Slot<u32>,
    pub(super) lexical_limit_: Slot<bool>,
    pub(super) explicit_specialization_: Slot<bool>,
    pub(super) access_scope_: Slot<Option<&'a Scope>>,
    pub(super) access_point_: Slot<Option<AccessPoint<'a>>>,
    pub(super) namespace_friend_class_: Slot<Option<&'a Scope>>,
    pub(super) placeholder_home_: Slot<Option<ArenaNode<'a, Scope>>>,
    pub(super) owner_specifiers_: Slot<bool>,
    pub(super) template_owner_: Slot<Option<ArenaNode<'a, ClassEntity>>>,
    pub(super) template_scope_: Slot<Option<ArenaNode<'a, Scope>>>,
    pub(super) template_list_: Slot<Option<RefNode<'a, TemplateParameterList>>>,
    pub(super) template_depth_: Slot<u32>,
    pub(super) unnamed_class_depth_: Slot<u32>,
    pub(super) class_depth_: Slot<u32>,
    pub(super) constexpr_queries_: Slot<u32>,
    pub(super) constexpr_constructor_facts_: Slot<PointerMap>,
    pub(super) constexpr_members_: Slot<PointerMap>,
    pub(super) deferred_constexpr_: Slot<PointerMap>,
    pub(super) deferred_: Slot<Vec<super::declaration_records_h::DeferredBody<'a>>>,
    pub(super) arena_: crate::compat::arena_h::MonotonicArena<'a>,
    pub(super) identifiers_: &'a dyn IdentifierInterner,
    pub(super) names_: &'a NameLookup<'a>,
    pub(super) types_: &'a TypeTable<'a>,
    pub(super) positions_: Slot<Option<&'a dyn super::preprocessor_h::SourcePositions>>,
    pub(super) ignore_narrowing_: Slot<bool>,
    pub(super) exceptions_: Slot<bool>,
    pub(super) deduction_default_context_: ScopedCellSliceChain<
        DeductionDefaultHeader<'a>,
        Option<&'a Type>,
        Option<ArenaNode<'a, ClassEntity>>,
    >,
    pub(super) class_deduction_sets_: Slot<Vec<ClassDeductionSet<'a>>>,
    pub(super) class_deduction_index_: Slot<PointerMap>,
    pub(super) strict_cxx11_: Slot<bool>,
    pub(super) cxx20_: Slot<bool>,
    pub(super) cxx17_: Slot<bool>,
    pub(super) cxx14_: Slot<bool>,
    pub(super) number_dialect_: Slot<super::number_literal_h::NumberDialect>,
    pub(super) constexpr_step_limit_: Slot<u64>,
    pub(super) cxx_edition_: Slot<u8>,
    pub(super) atomics_enabled_: Slot<bool>,
    pub(super) host_objects_: Slot<bool>,
    pub(super) hosted_: Slot<bool>,
    pub(super) mode_: Slot<AnalysisMode>,
    pub(super) graph_: &'a SemanticGraph<'a>,
    pub(super) precise_dependence_: Slot<bool>,
    pub(super) scratch_level_: Slot<u32>,
}

impl crate::compat::reentrant::SharedOwnerTarget for Analyzer<'_> {}
pub(super) type EnclosingSpecializations<'a> = SmallList<&'a ClassTemplateFacts, 4>;
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ArgumentDemand<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) previous: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BaseWalkFrame<'a> {
    pub(super) top: &'a ClassEntity,
    pub(super) bottom: &'a ClassEntity,
    pub(super) next: Option<&'a BaseClass>,
    pub(super) path: Access,
    pub(super) best: Access,
    pub(super) found: bool,
}
impl<'a> Analyzer<'a> {
    pub fn set_number_dialect(&self, dialect: super::number_literal_h::NumberDialect) {
        self.number_dialect_.set(dialect);
    }

    pub const default_constexpr_step_limit: u64 = 1u64 << 24;

    pub fn set_constexpr_step_limit(&self, limit: u64) {
        self.constexpr_step_limit_.set(limit);
    }

    pub fn set_atomics_enabled(&self, on: bool) {
        self.atomics_enabled_.set(on);
    }

    /// The demand at the one-based list index (`argument_demands_[index - 1]`),
    /// returned by copy so no borrow into the vector escapes.
    #[inline(always)]
    pub(super) fn argument_demand(&self, index: u32) -> ArgumentDemand<'a> {
        self.argument_demands_.at(index.wrapping_sub(1) as usize)
    }

    pub(super) const kRangeForIdentifiers: u32 = 10;
    pub(super) const kInstantiationDepthLimit: u32 = 2048;
    pub(super) const kNoAccess: u32 = 0xff;
    pub(super) const kBasePathCount: u32 = 3;
    pub(super) const kVirtualBasePath: u32 = 4;
    pub(super) const kNonVirtualBasePath: u32 = 8;

    /// Safe arena-node form of `print_in`: appends `binding` to `scope`'s
    /// printed binding chain without changing `binding.next`.
    pub(super) fn print_in_node(scope: ArenaNode<'a, Scope>, binding: ArenaNode<'a, Binding>) {
        if let Some(last) = scope.get_same_link(|s| &s.last_binding) {
            last.set_same_link(|b| &b.next, Some(binding));
        } else {
            scope.set_same_link(|s| &s.bindings, Some(binding));
        }
        scope.set_same_link(|s| &s.last_binding, Some(binding));
    }

    /// Push a linked `BodyContext<'a>` into `self.body_` (clearing any active
    /// enclosing `switch_statement_`) for the dynamic extent of `body`.
    #[inline(always)]
    pub(super) fn with_body_context<R>(
        &self,
        context: BodyContext<'a>,
        body: impl FnOnce() -> R,
    ) -> R {
        self.switch_statement_
            .with_cleared(|| self.body_.with_frame(context, body))
    }

    /// Push a linked `BodyContext<'a>` (clearing any active enclosing
    /// `switch_statement_`) when `Some(context)`, invoking `body(pushed)` from
    /// a single call site so large closures are not duplicated.
    #[inline(always)]
    pub(super) fn with_optional_body_context<R>(
        &self,
        context: Option<BodyContext<'a>>,
        body: impl FnOnce(bool) -> R,
    ) -> R {
        self.switch_statement_
            .with_cleared(|| self.body_.with_optional_frame(context, body))
    }

    /// Push a linked `BodyContext<'a>` and return `(body(), final_context)`.
    #[inline(always)]
    pub(super) fn with_body_context_out<R>(
        &self,
        context: BodyContext<'a>,
        body: impl FnOnce() -> R,
    ) -> (R, BodyContext<'a>) {
        self.switch_statement_
            .with_cleared(|| self.body_.with_frame_out(context, body))
    }

    /// Push an isolated root `BodyContext<'a>` (`previous = null`, clearing any
    /// active `switch_statement_`) for the dynamic extent of `body`.
    #[inline(always)]
    pub(super) fn with_isolated_body_context<R>(
        &self,
        context: BodyContext<'a>,
        body: impl FnOnce() -> R,
    ) -> R {
        self.switch_statement_
            .with_cleared(|| self.body_.with_isolated_frame(context, body))
    }

    /// Push an isolated root `BodyContext<'a>` and return `(body(), final_context)`.
    #[inline(always)]
    pub(super) fn with_isolated_body_context_out<R>(
        &self,
        context: BodyContext<'a>,
        body: impl FnOnce() -> R,
    ) -> (R, BodyContext<'a>) {
        self.switch_statement_
            .with_cleared(|| self.body_.with_isolated_frame_out(context, body))
    }

    /// Push `make()` into `self.body_` only when no body context is active.
    #[inline(always)]
    pub(super) fn with_body_context_if_null<R>(
        &self,
        make: impl FnOnce() -> BodyContext<'a>,
        body: impl FnOnce() -> R,
    ) -> R {
        self.body_.with_frame_if_null(make, body)
    }

    /// Copy out the active `BodyContext<'a>`, if any.
    #[inline(always)]
    pub(super) fn body_top(&self) -> Option<BodyContext<'a>> {
        self.body_.top()
    }

    /// Copy out the enclosing (parent) `BodyContext<'a>`, if any.
    #[inline(always)]
    pub(super) fn body_enclosing(&self) -> Option<BodyContext<'a>> {
        self.body_.enclosing()
    }

    /// Read a single `Copy` field from the enclosing `BodyContext<'a>` without copying.
    #[inline(always)]
    pub(super) fn body_enclosing_field<F: Copy>(
        &self,
        proj: impl for<'h> FnOnce(&'h BodyContext<'a>) -> &'h F,
    ) -> Option<F> {
        self.body_.enclosing_field(proj)
    }

    /// Walk linked `BodyContext<'a>` frames from innermost to outermost.
    #[inline(always)]
    pub(super) fn for_each_body_frame<R>(
        &self,
        f: impl FnMut(BodyContext<'a>) -> std::ops::ControlFlow<R>,
    ) -> Option<R> {
        self.body_.for_each_frame(f)
    }

    /// Walk linked `BodyContext<'a>` frames projecting a single `Copy` field.
    #[inline(always)]
    pub(super) fn for_each_body_field<F: Copy, R>(
        &self,
        proj: impl for<'h> FnMut(&'h BodyContext<'a>) -> &'h F,
        f: impl FnMut(F) -> std::ops::ControlFlow<R>,
    ) -> Option<R> {
        self.body_.for_each_field(proj, f)
    }

    /// Mutably borrow the active `BodyContext<'a>` in place without copying, if any.
    /// Panics if `f` reentrantly accesses `self.body_`.
    #[inline(always)]
    pub(super) fn update_body<R>(&self, f: impl FnOnce(&mut BodyContext<'a>) -> R) -> Option<R> {
        self.body_.with_top_mut(f)
    }

    /// Read a single `Copy` field from the active `BodyContext<'a>` without copying.
    #[inline(always)]
    pub(super) fn body_field<F: Copy>(
        &self,
        proj: impl for<'h> FnOnce(&'h BodyContext<'a>) -> &'h F,
    ) -> Option<F> {
        self.body_.read_field(proj)
    }

    /// Write a single field of the active `BodyContext<'a>` without copying.
    #[inline(always)]
    pub(super) fn set_body_field<F>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut BodyContext<'a>) -> &'h mut F,
        value: F,
    ) -> bool {
        self.body_.write_field(proj, value)
    }

    /// Mutate a single field of the active `BodyContext<'a>` in place without copying.
    #[inline(always)]
    pub(super) fn modify_body_field<F, R>(
        &self,
        proj: impl for<'h> FnOnce(&'h mut BodyContext<'a>) -> &'h mut F,
        f: impl FnOnce(&mut F) -> R,
    ) -> Option<R> {
        self.body_.modify_field(proj, f)
    }

    /// Read-only borrow of the active `BodyContext<'a>` without copying.
    /// Panics if `f` reentrantly accesses `self.body_`.
    #[inline(always)]
    pub(super) fn with_body_ref<R>(&self, f: impl FnOnce(&BodyContext<'a>) -> R) -> Option<R> {
        self.body_.with_top_ref(f)
    }

    /// The current body context's `this_type`, if inside a body with one.
    #[inline(always)]
    pub(super) fn body_this_type(&self) -> Option<&'a Type> {
        self.body_.read_field(|body| &body.this_type).flatten()
    }

    /// Whether a switch statement is currently active in this body.
    #[inline(always)]
    pub(super) fn has_switch(&self) -> bool {
        !self.switch_statement_.is_null()
    }

    /// Push a stack-resident `SwitchContext<'a>` for the extent of `body`.
    #[inline(always)]
    pub(super) fn with_switch_statement<R>(
        &self,
        context: SwitchContext<'a>,
        body: impl FnOnce() -> R,
    ) -> R {
        self.switch_statement_.with_frame(context, body)
    }

    /// Push a stack-resident `SwitchContext<'a>`, returning `(body(), final_context)`.
    #[inline(always)]
    pub(super) fn with_switch_statement_out<R>(
        &self,
        context: SwitchContext<'a>,
        body: impl FnOnce() -> R,
    ) -> (R, SwitchContext<'a>) {
        self.switch_statement_.with_frame_out(context, body)
    }

    /// Borrow the active `SwitchContext<'a>` mutably without copying.
    #[inline(always)]
    pub(super) fn switch_mut<R>(&self, f: impl FnOnce(&mut SwitchContext<'a>) -> R) -> Option<R> {
        self.switch_statement_.with_top_mut(f)
    }

    /// Borrow the active `SwitchContext<'a>` read-only without copying.
    #[inline(always)]
    pub(super) fn switch_ref<R>(&self, f: impl FnOnce(&SwitchContext<'a>) -> R) -> Option<R> {
        self.switch_statement_.with_top_mut(|s| f(s))
    }

    /// Push a stack-resident `LambdaFrame<'a>` onto `self.lambda_frames_`.
    #[inline(always)]
    pub(super) fn with_lambda_frame<R>(
        &self,
        frame: LambdaFrame<'a>,
        body: impl FnOnce(NonZeroU32) -> R,
    ) -> R {
        self.lambda_frames_.with_frame(frame, body)
    }

    /// Push a stack-resident `LambdaFrame<'a>` and return `(body(id), final_frame)`.
    #[inline(always)]
    pub(super) fn with_lambda_frame_out<R>(
        &self,
        frame: LambdaFrame<'a>,
        body: impl FnOnce(NonZeroU32) -> R,
    ) -> (R, LambdaFrame<'a>) {
        self.lambda_frames_.with_frame_out(frame, body)
    }

    #[inline(always)]
    pub(super) fn lambda_frame_ref<R>(
        &self,
        id: NonZeroU32,
        f: impl FnOnce(&LambdaFrame<'a>) -> R,
    ) -> Option<R> {
        self.lambda_frames_.with_id_ref(id, f)
    }

    #[inline(always)]
    pub(super) fn lambda_frame_mut<R>(
        &self,
        id: NonZeroU32,
        f: impl FnOnce(&mut LambdaFrame<'a>) -> R,
    ) -> Option<R> {
        self.lambda_frames_.with_id_mut(id, f)
    }

    #[inline(always)]
    pub(super) fn capture_scan_ref<R>(&self, f: impl FnOnce(&LambdaFrame<'a>) -> R) -> Option<R> {
        self.capture_scan_
            .get()
            .and_then(|id| self.lambda_frames_.with_id_ref(id, f))
    }

    #[inline(always)]
    pub(super) fn capture_scan_mut<R>(
        &self,
        f: impl FnOnce(&mut LambdaFrame<'a>) -> R,
    ) -> Option<R> {
        self.capture_scan_
            .get()
            .and_then(|id| self.lambda_frames_.with_id_mut(id, f))
    }

    /// Push a `DefaultArgumentDemand<'a>` capture frame for `expression`,
    /// recording any collected demand chain on exit (including error exits).
    #[inline(always)]
    pub(super) fn with_default_argument_demand<R>(
        &self,
        expression: Node<'a, Expr>,
        body: impl FnOnce() -> R,
    ) -> R {
        let initial = DefaultArgumentDemand {
            expression,
            head: None,
            tail: None,
        };
        let (out, demand) = self.default_argument_demand_.with_frame_out(initial, body);
        if demand.head.is_some() {
            use crate::compat::{byte_string::StringError, process};
            let index = self.default_argument_demands_.len() as u32;
            if let Err(error) = self.default_argument_demands_.push(demand.head) {
                process::terminate(StringError::Allocation(error));
            }
            if let Err(error) = self
                .default_argument_demand_index_
                .set(demand.expression.as_ptr().cast(), index)
            {
                process::terminate(StringError::Allocation(error));
            }
        }
        out
    }

    pub(super) fn IsStandIn(entity: Option<&ClassEntity>) -> bool {
        entity.is_some_and(|entity| {
            entity
                .templ
                .get()
                .is_some_and(|facts| !facts.template_name.is_null())
        })
    }

    #[inline(never)]
    pub(super) fn aliased_type(&self, r#type: &'a Type) -> Result<&'a Type, BadAlloc> {
        if r#type.unqualified_type().kind != super::semantic_types_h::TypeKind::Class {
            Ok(r#type)
        } else {
            self.aliased_class_type(r#type)
        }
    }
    pub(super) fn check_stack(&self, location: u32) -> Result<(), AnalyzerFailure> {
        let marker = 0u8;
        if stack_bytes_used(self.stack_base_.get(), std::ptr::addr_of!(marker).addr())
            > self.stack_budget_.get()
        {
            return Err(self.error(location, Message::new(c"constructs nested too deeply")));
        }
        Ok(())
    }

    pub(super) fn deferred_reserved_call(&self) -> bool {
        self.failure_
            .get()
            .message
            .is_some_and(|message| message.as_ptr() == super::analyzer_cpp::kDeferredCall.as_ptr())
    }

    pub(super) fn consume_deferred_call(&self) {
        self.failure_.set(SubstitutionFailure::empty());
    }
    pub fn failed(&self) -> bool {
        self.failure_.get().message.is_some()
    }
}

impl<'a> Analyzer<'a> {
    pub fn set_host_objects(&self, on: bool) {
        self.host_objects_.set(on);
    }

    pub fn c_source(&self) -> bool {
        self.c_source_.get()
    }

    pub fn atomics_enabled(&self) -> bool {
        self.atomics_enabled_.get()
    }

    pub(super) fn c_freestanding(&self) -> bool {
        self.c_freestanding_.get()
    }

    /// The expression's facts identity (null before typing).
    pub(super) fn facts_of(expr: &Expr) -> *mut ExprFacts {
        expr.facts.ptr()
    }

    #[inline(always)]
    pub(super) fn facts_of_ref(expr: &Expr) -> Option<&ExprFacts> {
        expr.facts.get()
    }

    /// The operand view of facts, truncating flags as the source uint16_t
    /// cast does.
    #[inline(always)]
    pub(super) fn operand_of(facts: &ExprFacts) -> Operand<'_> {
        Operand {
            r#type: facts.r#type.get(),
            category: facts.category(),
            flags: facts.flags() as u16,
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn semantic(&self) -> bool {
        self.mode_.get() == AnalysisMode::Semantics
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn require_complete(
        &self,
        entity: Option<&'a ClassEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        // Keep the null and complete short circuits before the completion
        // demand.
        let Some(entity) = entity else {
            return Ok(false);
        };
        Ok(entity.complete.get() || self.complete_class(entity)?)
    }
}

// Original Analyzer nested layout/claim records retain their field order.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct GroupSubobject<'a> {
    pub(super) cls: &'a ClassEntity,
    pub(super) segment: u32,
    pub(super) within: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct OverrideStep<'a> {
    pub(super) entity: &'a ClassEntity,
    pub(super) primary: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BitRunField<'a> {
    pub(super) member: &'a super::entity_records_h::DataMember,
    pub(super) bit: u64,
    pub(super) width: u64,
    pub(super) storage: u64,
    pub(super) unit_begin: u64,
    pub(super) unit_bytes: u64,
    pub(super) split: u64,
    pub(super) packed: bool,
    pub(super) shared: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BitRun {
    pub(super) first: usize,
    pub(super) last: usize,
    pub(super) lo: u64,
    pub(super) hi: u64,
    pub(super) open: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ClaimNode<'a> {
    pub(super) cls: &'a ClassEntity,
    pub(super) edge: Option<&'a BaseClass>,
    pub(super) parent: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ClaimFrame<'a> {
    pub(super) node: u32,
    pub(super) next: Option<&'a BaseClass>,
    pub(super) claim_after: Option<&'a ClassEntity>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ClaimEntry<'a> {
    pub(super) vbase: &'a BaseClass,
    pub(super) relative: u64,
    pub(super) next: u32,
}
impl<'a> Analyzer<'a> {
    pub(super) fn hosted(&self) -> bool {
        self.hosted_.get()
    }
    pub(super) fn check_class_size(
        &self,
        bytes: u64,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if bytes >> 60 != 0 {
            return Err(self.error(
                location,
                Message::new(c"a class too large (its size reaches 2^60 bytes)"),
            ));
        }
        Ok(())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingOverride<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) location: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingThrow<'a> {
    pub(super) function: ArenaNode<'a, FunctionEntity>,
    pub(super) qualifier: RefNode<'a, FunctionQualifier>,
    pub(super) scope: ArenaNode<'a, Scope>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ExceptionOverride<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) found: &'a FunctionEntity,
    pub(super) location: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingNoexcept<'a> {
    pub(super) operand: Node<'a, Expr>,
    pub(super) scope: ArenaNode<'a, Scope>,
    pub(super) parameters: Option<RefNode<'a, ParameterClause>>,
    pub(super) function: ArenaNode<'a, FunctionEntity>,
    pub(super) unit: bool,
    pub(super) in_class_instantiation: bool,
    pub(super) ordinal: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingExceptionComparison<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) suffix: Option<RefNode<'a, DeclaratorSuffix>>,
    pub(super) parameters: Option<RefNode<'a, ParameterClause>>,
    pub(super) scope: ArenaNode<'a, Scope>,
    pub(super) location: u32,
    pub(super) ordinal: u32,
    pub(super) lexical: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ClassInstantiation<'a> {
    pub(super) entity: ArenaNode<'a, ClassEntity>,
    pub(super) pattern: RefNode<'a, super::ast_declarations_h::ClassSpecifier>,
    pub(super) copy: RefNode<'a, super::ast_declarations_h::ClassSpecifier>,
    pub(super) declared: u32,
    pub(super) linked: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct FixedTemplateValue<'a> {
    pub(super) value: Option<&'a Type>,
    pub(super) target: Option<&'a Type>,
    pub(super) unknown: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DeferredUseKind {
    Function,
    Local,
    This,
    Variable,
    Error,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DeferredUse<'a> {
    pub(super) kind: DeferredUseKind,
    pub(super) call: bool,
    pub(super) expr: Option<Node<'a, Expr>>,
    pub(super) facts: Option<&'a ExprFacts>,
    pub(super) entity: Option<GraphRef<'a, super::entity_records_h::Entity>>,
    pub(super) function: Option<&'a FunctionEntity>,
    pub(super) function_node: Option<ArenaNode<'a, FunctionEntity>>,
    pub(super) scope: Option<ArenaNode<'a, Scope>>,
    pub(super) message: Option<Message>,
    pub(super) location: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct MemberAddress<'a> {
    pub(super) naming: Option<&'a ClassEntity>,
    pub(super) scope: Option<&'a Scope>,
    pub(super) functions: Option<&'a FunctionList>,
}
impl<'a> Analyzer<'a> {
    pub(super) fn deferring(&self) -> bool {
        self.deferring_.get() != 0 && self.deferring_.get() == self.unevaluated_.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct AtomicForm {
    pub(super) kind: super::function_records_h::Intrinsic,
    pub(super) roles: &'static [u8],
    pub(super) result: u8,
    pub(super) implied: u8,
    pub(super) weak: u8,
    pub(super) trailing: bool,
    pub(super) any_object: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct BlockLinkage<'a> {
    pub(super) space: &'a Scope,
    pub(super) entity: GraphRef<'a, Entity>,
    pub(super) c_linkage: bool,
    pub(super) next: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct NamedInstantiation<'a> {
    pub(super) function: ArenaNode<'a, FunctionEntity>,
    pub(super) location: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct InheritedSpecialization<'a> {
    pub(super) inheriting: ArenaNode<'a, FunctionEntity>,
    pub(super) next: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingMemberInitializer<'a> {
    pub(super) scope: ArenaNode<'a, Scope>,
    pub(super) limit: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct DefaultedConstexpr<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) location: u32,
}

#[derive(Clone, Copy)]
pub(super) enum ConversionSet<'a> {
    Cached(&'a [ArenaNode<'a, Binding>]),
    Scratch,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ConversionStep<'a> {
    pub(super) cls: &'a ClassEntity,
    pub(super) own: Option<&'a FunctionList>,
    pub(super) base: Option<&'a BaseClass>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct UserCandidate<'a> {
    pub(super) function: ArenaNode<'a, FunctionEntity>,
    pub(super) first: ConversionDraft<'a>,
    pub(super) second: ConversionDraft<'a>,
}

impl FlatMapHash<super::analyzer_keys_h::ClosureContextKey>
    for super::analyzer_keys_h::ClosureContextHash
{
    fn hash(&self, key: &super::analyzer_keys_h::ClosureContextKey) -> u64 {
        super::analyzer_keys_h::ClosureContextHash::hash(self, key) as u64
    }
}

impl<'a> Analyzer<'a> {
    pub fn set_hosted(&self, on: bool) {
        self.hosted_.set(on);
    }
    pub fn set_exceptions(&self, on: bool) {
        self.exceptions_.set(on);
    }
    pub fn set_ignore_narrowing(&self, on: bool) {
        self.ignore_narrowing_.set(on);
    }
    /// Observes the unit's source positions, which live for 'a.
    pub fn set_source_positions(
        &self,
        positions: Option<&'a dyn super::preprocessor_h::SourcePositions>,
    ) {
        self.positions_.set(positions);
    }
    pub(super) fn source_positions(
        &self,
    ) -> Option<&'a dyn super::preprocessor_h::SourcePositions> {
        self.positions_.get()
    }
    pub(super) fn grouped_classes_len(&self) -> usize {
        self.grouped_classes_.len()
    }
    pub(super) fn grouped_class_at(&self, index: usize) -> &'a ClassEntity {
        self.grouped_classes_.at(index)
    }
    pub(super) fn callee_nothrow(&self, callee: Node<'a, Expr>) -> Result<bool, AnalyzerFailure> {
        self.nothrow_target(callee)
    }
    pub(super) fn demanded_variables_len(&self) -> usize {
        self.demanded_variables_.len()
    }
    pub(super) fn demanded_variable_at(&self, index: usize) -> &'a VariableEntity {
        self.demanded_variables_.at(index)
    }
    /// The naming class recorded for a call (None when none was): the call
    /// is only an address key.
    pub(super) fn call_naming_class_ref(
        &self,
        call: Node<'_, CallExpr>,
    ) -> Option<&'a ClassEntity> {
        let index = self.naming_index_.find(call.as_ptr().cast());
        if index != PointerMap::kMissing {
            Some(self.namings_.at(index as usize))
        } else {
            None
        }
    }
    pub(super) fn call_naming_class(&self, call: *const CallExpr) -> *const ClassEntity {
        let index = self.naming_index_.find(call.cast());
        if index != PointerMap::kMissing {
            std::ptr::from_ref(self.namings_.at(index as usize))
        } else {
            std::ptr::null()
        }
    }
    /// The naming class recorded for a member access (None when none was):
    /// the access is only an address key.
    pub(super) fn member_naming_class_ref(
        &self,
        access: Node<'_, Expr>,
    ) -> Option<&'a ClassEntity> {
        let index = self.naming_index_.find(access.as_ptr().cast());
        if index != PointerMap::kMissing {
            Some(self.namings_.at(index as usize))
        } else {
            None
        }
    }
    pub(super) fn member_naming_class(&self, access: *const Expr) -> *const ClassEntity {
        let index = self.naming_index_.find(access.cast());
        if index != PointerMap::kMissing {
            std::ptr::from_ref(self.namings_.at(index as usize))
        } else {
            std::ptr::null()
        }
    }
    pub(super) fn dependent(&self, r#type: &Type) -> bool {
        self.dependent_type(r#type)
    }
    pub(super) fn explicit_instantiations_len(&self) -> usize {
        self.explicit_instantiations_.len()
    }
    pub(super) fn explicit_instantiation_at(&self, index: usize) -> &'a FunctionEntity {
        self.explicit_instantiations_.at(index)
    }
    pub(super) fn convert_operand(
        &self,
        expr: Node<'a, Expr>,
        target: &'a Type,
    ) -> Result<Option<&'a Conversion>, AnalyzerFailure> {
        self.convert_node(expr, target, false, true)
    }
    pub(super) fn odr_use_constants(
        &self,
        expr: Node<'a, Expr>,
        binding: Option<&ConversionDraft<'_>>,
    ) -> Result<(), AnalyzerFailure> {
        if self.unevaluated_.get() == 0
            && expr
                .facts
                .get()
                .is_some_and(|facts| facts.potential_result())
        {
            return self.potential_use(expr, binding, false);
        }
        if binding.is_none_or(|binding| {
            binding.form == super::expression_facts_h::ConversionForm::Reference
                && !binding.temporary
                && binding.constructor.is_none()
        }) && self.unevaluated_.get() == 0
        {
            self.odr_use_constant_operand(expr)?;
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn declaration_scope(
        &self,
        mut scope: &'a super::semantic_graph_h::Scope,
    ) -> &'a super::semantic_graph_h::Scope {
        while scope.kind == super::semantic_graph_h::ScopeKind::TemplateParameters {
            let Some(parent) = scope.parent.get() else {
                break;
            };
            scope = parent;
        }
        if scope.default_parameters() {
            self.default_parameter_declaration_scope(scope)
        } else {
            scope
        }
    }

    pub(super) fn default_parameter_declaration_scope_node(
        &self,
        mut scope: ArenaNode<'a, super::semantic_graph_h::Scope>,
    ) -> ArenaNode<'a, super::semantic_graph_h::Scope> {
        use super::semantic_graph_h::ScopeKind;
        while scope.kind == ScopeKind::TemplateParameters || scope.default_parameters() {
            let next = if scope.default_parameters() {
                self.names_
                    .default_parameter_root_node(scope)
                    .get_same_link(|s| &s.parent)
            } else {
                scope.get_same_link(|s| &s.parent)
            };
            let Some(next) = next else {
                break;
            };
            scope = next;
        }
        scope
    }

    /// Arena-node form of [`Self::declaration_scope`], preserving `ArenaNode<'a, Scope>`.
    pub(super) fn declaration_scope_node(
        &self,
        mut scope: ArenaNode<'a, super::semantic_graph_h::Scope>,
    ) -> ArenaNode<'a, super::semantic_graph_h::Scope> {
        while scope.kind == super::semantic_graph_h::ScopeKind::TemplateParameters {
            let Some(parent) = scope.get_same_link(|s| &s.parent) else {
                break;
            };
            scope = parent;
        }
        if scope.default_parameters() {
            self.default_parameter_declaration_scope_node(scope)
        } else {
            scope
        }
    }
}

impl<'a> Analyzer<'a> {
    pub(crate) fn auto_placeholder(&self) -> *const Type {
        self.auto_placeholder_
            .get()
            .map_or(std::ptr::null(), std::ptr::from_ref)
    }

    pub(crate) fn decltype_auto_placeholder(&self) -> *const Type {
        self.decltype_auto_placeholder_
            .get()
            .map_or(std::ptr::null(), std::ptr::from_ref)
    }

    #[inline(always)]
    pub(super) fn auto_placeholder_ref(&self) -> Option<&'a Type> {
        self.auto_placeholder_.get()
    }

    #[inline(always)]
    pub(super) fn decltype_auto_placeholder_ref(&self) -> Option<&'a Type> {
        self.decltype_auto_placeholder_.get()
    }
}

#[derive(Clone, Copy)]
pub(super) struct ImmediateName<'a> {
    pub(super) expression: Node<'a, Expr>,
    pub(super) allowed: bool,
}

#[derive(Clone, Copy)]
pub(super) struct CFunctionConstraint<'a> {
    pub(super) function: &'a FunctionEntity,
    pub(super) location: u32,
    pub(super) definition_required: bool,
    pub(super) message: Option<&'static CStr>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CLegacyInitializer {
    None,
    Static,
    AutomaticAggregate,
}

impl<'a> Analyzer<'a> {
    /// Push a class-template deduction default context onto the LIFO chain for
    /// the dynamic extent of `body`. The cached specialization cell stays on
    /// this stack frame and is unlinked before it goes out of scope.
    #[inline(always)]
    pub(super) fn with_deduction_default_context<R>(
        &self,
        pattern: &'a ClassEntity,
        arguments: &[Option<&'a Type>],
        frame: &'a Scope,
        body: impl FnOnce() -> R,
    ) -> R {
        self.deduction_default_context_.with_frame(
            DeductionDefaultHeader { pattern, frame },
            arguments,
            None,
            body,
        )
    }
}
