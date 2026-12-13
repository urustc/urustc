//! Translation of dev/src/lower/program_lowering.h.
//! Original declarations and owner state; out-of-line bodies keep their mapped files.
#![forbid(unsafe_code)]

use crate::compat::{BadAlloc, RuntimeError};
use std::ffi::CStr;

#[derive(Debug)]
pub struct LoweringError {
    message: RuntimeError,
    location_: u32,
}
impl LoweringError {
    /// RuntimeError takes its own copy of the message's bytes (up to its
    /// terminator), so a temporary string may be passed.
    pub fn new(location: u32, message: &CStr) -> Result<Self, BadAlloc> {
        let message = RuntimeError::new(message.to_bytes())?;
        Ok(Self {
            message,
            location_: location,
        })
    }
    pub fn location(&self) -> u32 {
        self.location_
    }
    // std::runtime_error's inherited view, not another mapped C++ body.
    pub fn what(&self) -> &CStr {
        self.message.what()
    }
}

use super::abi_encoder_h::{AbiEncoder, AbiTarget, EncoderError};
use super::abi_graph_h::{AbiGraph, AbiItems, AbiNode, AbiNodeData, AbiNodeKind, GraphError};
use super::abi_mangle_h::{
    AbiArrayBound, AbiBuiltinTypeKind, AbiTemplateParamDeclKind, AbiTerminalKind,
};
use super::analyzer_h::Analyzer;
use super::ast_types_h::Initializer;
use super::debug_info_h::{DebugFailure, DebugInfo};
use super::entity_records_h::{BaseClass, ClassEntity, Entity, VariableEntity};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_lowering_h::{FunctionLowering, FunctionLoweringState, InitLoweringState};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::{FloatingRepresentation, FundamentalType};
use super::identifier_table_h::Identifier;
use super::lowir_instruction_h::{SignatureId, SymbolId, kNoId};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{DataItem, DefinitionSink, Program, SymbolMetadata};
use super::lowir_types_h::{Type, TypeKind};
use super::pointer_map_h::PointerMap;
use super::preprocessor_h::SourcePositions;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind};
use super::semantic_unit_h::SemanticGraph;
use super::source_inlining_h::SourceInlining;
use super::vtable_records_h::SlotKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, RefNode};
use crate::compat::owned::Owned;
use crate::compat::recycled_slot::{
    CheckedOutFlatMap, CheckedOutVec, RecycledFlatMapPool, RecycledVecPool,
};
use crate::compat::reentrant::Slot;
use crate::compat::zeroed::Zeroed;
use crate::compat::{
    CppDefault,
    bit_vector::BitVector,
    byte_string::ByteString,
    hash_map::{PathKey, UnorderedMap},
    nullable_owned::NullableOwned,
};
use std::cell::{OnceCell, RefCell};
use std::convert::Infallible;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ops::Deref;

/// Borrowed variable identity that preserves whole-record `GraphRef` provenance
/// whenever available (required for extended `VariableEntity` records such as
/// template parameter objects) while also accepting plain `&'u VariableEntity`
/// entries from `Analyzer::demanded_variable_at`.
#[derive(Clone, Copy)]
pub(super) enum VariableRef<'u> {
    Handle(GraphRef<'u, VariableEntity>),
    Plain(&'u VariableEntity),
}

impl<'u> VariableRef<'u> {
    #[inline(always)]
    pub(super) fn as_ref(self) -> &'u VariableEntity {
        match self {
            Self::Handle(h) => h.get(),
            Self::Plain(r) => r,
        }
    }

    #[inline(always)]
    pub(super) fn as_ptr(self) -> *const VariableEntity {
        match self {
            Self::Handle(h) => h.as_ptr().cast_const(),
            Self::Plain(r) => std::ptr::from_ref(r),
        }
    }

    #[inline(always)]
    pub(super) fn handle(self) -> Option<GraphRef<'u, VariableEntity>> {
        match self {
            Self::Handle(h) => Some(h),
            Self::Plain(_) => None,
        }
    }
}

impl Deref for VariableRef<'_> {
    type Target = VariableEntity;
    #[inline(always)]
    fn deref(&self) -> &VariableEntity {
        self.as_ref()
    }
}

impl<'u> From<GraphRef<'u, VariableEntity>> for VariableRef<'u> {
    #[inline(always)]
    fn from(h: GraphRef<'u, VariableEntity>) -> Self {
        Self::Handle(h)
    }
}

impl<'u> From<&'u VariableEntity> for VariableRef<'u> {
    #[inline(always)]
    fn from(r: &'u VariableEntity) -> Self {
        Self::Plain(r)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RuntimeFunction {
    BadTypeid,
    BadCast,
    DynamicCast,
    AllocateException,
    Throw,
    Rethrow,
    BeginCatch,
    EndCatch,
    CallUnexpected,
    BadArrayNewLength,
    Count,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SoftFloat {
    None,
    Half,
    Quad,
    BFloat,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SoftFloatHelper {
    AddTF,
    SubTF,
    MulTF,
    DivTF,
    NegTF,
    EqTF,
    NeTF,
    LtTF,
    LeTF,
    GtTF,
    GeTF,
    ExtendSFTF,
    ExtendDFTF,
    ExtendXFTF,
    TruncTFSF,
    TruncTFDF,
    TruncTFXF,
    FloatSITF,
    FloatUnsSITF,
    FloatDITF,
    FloatUnsDITF,
    FloatTITF,
    FloatUnsTITF,
    FixTFSI,
    FixUnsTFSI,
    FixTFDI,
    FixUnsTFDI,
    FixTFTI,
    FixUnsTFTI,
    Sqrt,
    SqrtF,
    Rint,
    RintF,
    ExtendHFSF,
    ExtendHFDF,
    ExtendHFXF,
    ExtendHFTF,
    TruncSFHF,
    TruncDFHF,
    TruncXFHF,
    TruncTFHF,
    FloatTIHF,
    FloatUnsTIHF,
    FixHFTI,
    FixUnsHFTI,
    TruncSFBF,
    TruncDFBF,
    TruncXFBF,
    TruncTFBF,
    Count,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeInfoKind {
    Class,
    SingleInheritance,
    MultipleInheritance,
    Fundamental,
    Pointer,
    PointerToMember,
    Function,
    Array,
    Enum,
    Count,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryVariant {
    Complete,
    Base,
    Deleting,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Locality {
    External,
    Internal,
    Local,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GuardCall {
    Acquire,
    Release,
    Abort,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FamilyKind {
    ConstructorForm,
    AssignmentForm,
    Entries,
}
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StaticValueKind {
    Integer,
    Floating,
    Address,
    Null,
    Soft,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovedField {
    pub offset: u64,
    pub bytes: u64,
    pub r#type: Type,
}
#[derive(Clone, Copy)]
pub struct ConstantImage {
    pub symbol: SymbolId,
    pub zero: bool,
}

#[repr(C)]
#[derive(Default)]
pub struct StaticData {
    pub items: Vec<DataItem>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullPiece<'u> {
    pub offset: u64,
    pub r#type: &'u SemanticType,
    pub complete: bool,
    pub end: u64,
    pub reach: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullSpan {
    pub first: u32,
    pub count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticPlacement {
    pub offset: u64,
    pub size: u64,
    pub item: DataItem,
}
#[derive(Clone, Copy)]
pub struct StaticBitByte {
    pub offset: u64,
    pub value: u8,
}

pub struct StaticBits {
    pub size: u64,
    pub bytes: Vec<StaticBitByte>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticValue<'u> {
    pub kind: StaticValueKind,
    pub bits: u64,
    pub high: u64,
    pub floating: super::constant_values_h::ConstFloating,
    pub symbol: SymbolId,
    pub offset: i64,
    pub root: Option<&'u ClassEntity>,
    pub stride: u64,
}
impl Zeroed for StaticValue<'_> {
    const ZEROED: Self = Self {
        kind: StaticValueKind::Integer,
        bits: 0,
        high: 0,
        floating: super::constant_values_h::ConstFloating {
            value: crate::compat::long_double::LongDouble::ZERO,
        },
        symbol: 0,
        offset: 0,
        root: None,
        stride: 0,
    };
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Finalizer {
    pub global: SymbolId,
    pub destructor: SymbolId,
    pub array: bool,
    pub count: u64,
    pub element_size: u64,
    pub guard: SymbolId,
    pub constructed: SymbolId,
    pub reference_temporary: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableAddress {
    pub symbol: SymbolId,
    pub addend: i64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseRoute<'u> {
    pub via: Option<&'u ClassEntity>,
    pub offset: u64,
}
impl CppDefault for BaseRoute<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryNames<'u> {
    pub variable: Option<&'u VariableEntity>,
    pub symbol: SymbolId,
    pub sequence: u32,
}
impl Default for TemporaryNames<'_> {
    fn default() -> Self {
        Self {
            variable: None,
            symbol: kNoId,
            sequence: 0,
        }
    }
}
impl CppDefault for TemporaryNames<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self::default())
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateHelper<'u> {
    pub entity: &'u ClassEntity,
    pub count: u32,
    pub cv: u32,
    pub symbol: SymbolId,
    pub previous: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingDeclaration {
    pub symbol: SymbolId,
    pub function: bool,
    pub variant: EntryVariant,
    pub signature: SignatureId,
    pub typed: bool,
    pub r#type: Type,
    pub metadata: SymbolMetadata,
    pub defined_here: bool,
}

#[derive(Clone, Copy)]
pub(super) struct ComplexHelper {
    pub(super) symbol: SymbolId,
    pub(super) fenv_signature: SignatureId,
}

impl Default for ComplexHelper {
    fn default() -> Self {
        Self {
            symbol: kNoId,
            fenv_signature: kNoId,
        }
    }
}

#[derive(Default)]
pub(super) struct SignatureIdHash;

impl FlatMapHash<SignatureId> for SignatureIdHash {
    fn hash(&self, key: &SignatureId) -> u64 {
        u64::from(*key)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResultAdjustment<'u> {
    pub from: Option<&'u ClassEntity>,
    pub via: Option<&'u ClassEntity>,
    pub offset: i64,
    pub reference: bool,
}
impl Zeroed for ResultAdjustment<'_> {
    const ZEROED: Self = Self {
        from: None,
        via: None,
        offset: 0,
        reference: false,
    };
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionPair {
    pub first: *const FunctionEntity,
    pub second: *const FunctionEntity,
}
impl CppDefault for FunctionPair {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl FunctionPair {
    pub fn equals_functionpair(&self, other: &Self) -> bool {
        self.first == other.first && self.second == other.second
    }
}
impl PartialEq for FunctionPair {
    fn eq(&self, other: &Self) -> bool {
        self.equals_functionpair(other)
    }
}
#[derive(Default)]
pub struct FunctionPairHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownAdjustment<'u> {
    pub adjustment: ResultAdjustment<'u>,
    pub needed: bool,
}
impl CppDefault for KnownAdjustment<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItaniumRow<'u> {
    pub vbase: Option<&'u ClassEntity>,
    pub function: Option<&'u FunctionEntity>,
    pub holder: Option<&'u ClassEntity>,
    pub level: Option<&'u ClassEntity>,
    pub offset: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItaniumRows {
    pub first: u32,
    pub prefix: u32,
    pub full: u32,
    pub count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableContext<'u> {
    pub complete: &'u ClassEntity,
    pub cls: &'u ClassEntity,
    pub offset: u64,
    pub construction: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisAdjustment {
    pub offset: i64,
    pub vcall: i64,
    pub unused: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Thunk<'u> {
    pub symbol: SymbolId,
    pub target: SymbolId,
    pub this_index: u32,
    pub adjustment: ThisAdjustment,
    pub has_result: bool,
    pub result: ResultAdjustment<'u>,
    pub jump: bool,
    pub signature: SignatureId,
    pub internal: bool,
    pub strong: bool,
    pub function: &'u FunctionEntity,
    pub variant: EntryVariant,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassPair {
    pub cls: *const ClassEntity,
    pub base: *const Entity,
}
impl CppDefault for ClassPair {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl ClassPair {
    pub fn equals_classpair(&self, other: &Self) -> bool {
        self.cls == other.cls && self.base == other.base
    }
}
impl PartialEq for ClassPair {
    fn eq(&self, other: &Self) -> bool {
        self.equals_classpair(other)
    }
}
#[derive(Default)]
pub struct ClassPairHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBasePlace {
    pub position: u32,
    pub row: u32,
    pub vtt: u32,
}
impl CppDefault for VirtualBasePlace {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOutcome {
    pub dynamic: bool,
    pub table_only: bool,
    pub evaluated: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Demanded<'u> {
    pub function: &'u FunctionEntity,
    pub variant: EntryVariant,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureKey {
    pub name: *const c_void,
    pub signature: *const c_void,
}
impl CppDefault for SignatureKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl SignatureKey {
    pub fn equals_signaturekey(&self, other: &Self) -> bool {
        self.name == other.name && self.signature == other.signature
    }
}
impl PartialEq for SignatureKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_signaturekey(other)
    }
}
#[derive(Default)]
pub struct SignatureHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VcallKey {
    pub cls: *const ClassEntity,
    pub name: *const c_void,
    pub signature: *const c_void,
}
impl CppDefault for VcallKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl VcallKey {
    pub fn equals_vcallkey(&self, other: &Self) -> bool {
        self.cls == other.cls && self.name == other.name && self.signature == other.signature
    }
}
impl PartialEq for VcallKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_vcallkey(other)
    }
}
#[derive(Default)]
pub struct VcallHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentKey {
    pub owner: *const ClassEntity,
    pub offset: u64,
    pub cls: *const ClassEntity,
}
impl CppDefault for SegmentKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl SegmentKey {
    pub fn equals_segmentkey(&self, other: &Self) -> bool {
        self.owner == other.owner && self.offset == other.offset && self.cls == other.cls
    }
}
impl PartialEq for SegmentKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_segmentkey(other)
    }
}
#[derive(Default)]
pub struct SegmentHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HintFacts {
    pub public_count: u32,
    pub virtual_path: bool,
    pub offset: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HintStep<'u> {
    pub cls: &'u ClassEntity,
    pub offset: u64,
    pub public_path: bool,
    pub virtual_path: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FamilyMember {
    pub symbol: SymbolId,
    pub identity: u32,
    pub kind: FamilyKind,
    pub rank: u8,
    pub offset: i64,
    pub vcall: i64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThunkKey {
    pub function: *const FunctionEntity,
    pub adjustment: i64,
    pub vcall: i64,
    pub variant: EntryVariant,
    pub internal: bool,
    pub result_from: *const ClassEntity,
    pub result_via: *const ClassEntity,
    pub result_offset: i64,
}
impl CppDefault for ThunkKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl ThunkKey {
    pub fn equals_thunkkey(&self, other: &Self) -> bool {
        self.function == other.function
            && self.adjustment == other.adjustment
            && self.vcall == other.vcall
            && self.variant == other.variant
            && self.internal == other.internal
            && self.result_from == other.result_from
            && self.result_via == other.result_via
            && self.result_offset == other.result_offset
    }
}
impl PartialEq for ThunkKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_thunkkey(other)
    }
}
#[derive(Default)]
pub struct ThunkHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefinitionThunk<'u> {
    pub kind: SlotKind,
    pub through: Option<&'u ClassEntity>,
    pub adjustment: ThisAdjustment,
    pub introducer: Option<&'u FunctionEntity>,
    pub next: u32,
    pub previous: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefinitionKey {
    pub function: *const FunctionEntity,
    pub introducer: *const FunctionEntity,
    pub offset: i64,
    pub vcall: i64,
    pub kind: SlotKind,
    pub through: *const ClassEntity,
}
impl CppDefault for DefinitionKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl DefinitionKey {
    pub fn equals_definitionkey(&self, other: &Self) -> bool {
        self.function == other.function
            && self.introducer == other.introducer
            && self.offset == other.offset
            && self.vcall == other.vcall
            && self.kind == other.kind
            && self.through == other.through
    }
}
impl PartialEq for DefinitionKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_definitionkey(other)
    }
}
#[derive(Default)]
pub struct DefinitionHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlaceKey {
    pub rows: u32,
    pub base: *const Entity,
}
impl CppDefault for PlaceKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl PlaceKey {
    pub fn equals_placekey(&self, other: &Self) -> bool {
        self.rows == other.rows && self.base == other.base
    }
}
impl PartialEq for PlaceKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_placekey(other)
    }
}
#[derive(Default)]
pub struct PlaceHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubobjectKey {
    pub offset: u64,
    pub cls: *const ClassEntity,
}
impl CppDefault for SubobjectKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl SubobjectKey {
    pub fn equals_subobjectkey(&self, other: &Self) -> bool {
        self.offset == other.offset && self.cls == other.cls
    }
}
impl PartialEq for SubobjectKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_subobjectkey(other)
    }
}
#[derive(Default)]
pub struct SubobjectHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructionKey {
    pub complete: *const ClassEntity,
    pub cls: *const ClassEntity,
    pub offset: u64,
}
impl CppDefault for ConstructionKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl ConstructionKey {
    pub fn equals_constructionkey(&self, other: &Self) -> bool {
        self.complete == other.complete && self.cls == other.cls && self.offset == other.offset
    }
}
impl PartialEq for ConstructionKey {
    fn eq(&self, other: &Self) -> bool {
        self.equals_constructionkey(other)
    }
}
#[derive(Default)]
pub struct ConstructionHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryAlias {
    pub object: NameId,
    pub target: SymbolId,
    pub equivalent: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeadDeclaration {
    pub key: u32,
    pub node: AbiNode,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodingUnderway<'u> {
    pub function: &'u FunctionEntity,
    pub underived: AbiNode,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalName {
    pub function: *const FunctionEntity,
    pub name: *const Identifier,
}
impl CppDefault for LocalName {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl LocalName {
    pub fn equals_localname(&self, other: &Self) -> bool {
        self.function == other.function && self.name == other.name
    }
}
impl PartialEq for LocalName {
    fn eq(&self, other: &Self) -> bool {
        self.equals_localname(other)
    }
}
#[derive(Default)]
pub struct LocalNameHash;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalStatic {
    pub symbol: SymbolId,
    pub guard: SymbolId,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringObject {
    pub hash: u32,
    pub symbol: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct PendingCodeLabel<'u> {
    pub(super) function: SymbolId,
    pub(super) symbol: SymbolId,
    pub(super) label: &'u Identifier,
}
#[derive(Clone, Copy)]
pub(super) struct CConstantDefinition<'u> {
    pub(super) variable: GraphRef<'u, VariableEntity>,
    pub(super) initializer: Option<RefNode<'u, Initializer>>,
    pub(super) location: u32,
}
#[derive(Clone, Copy)]
pub(super) struct SourceAliasRow<'u> {
    pub(super) entity: GraphRef<'u, Entity>,
    pub(super) target: GraphRef<'u, Entity>,
}

/// Safe `RefCell`-backed wrapper around `AbiGraph` using `.try_borrow().must()`
/// / `.try_borrow_mut().must()` (avoiding `#[track_caller]` overhead).
#[repr(transparent)]
pub struct AbiGraphSlot(RefCell<AbiGraph>);

impl AbiGraphSlot {
    #[inline]
    pub fn new(graph: AbiGraph) -> Self {
        Self(RefCell::new(graph))
    }

    #[inline]
    pub fn with_graph<R>(&self, f: impl FnOnce(&AbiGraph) -> R) -> R {
        f(&self.0.try_borrow().must())
    }

    #[inline]
    pub fn with_graph_mut<R>(&self, f: impl FnOnce(&mut AbiGraph) -> R) -> R {
        f(&mut self.0.try_borrow_mut().must())
    }

    /// Construct a fresh `AbiEncoder` bound to this graph's stationary address
    /// (preserving `AbiEncoder::encode`'s `debug_assert!(ptr::eq(...))`).
    pub fn new_encoder(&self) -> Result<Owned<AbiEncoder>, BadAlloc> {
        let graph = self.0.as_ptr().cast_const();
        Owned::try_new_with(|| Ok::<_, BadAlloc>(AbiEncoder::new(graph, std::ptr::null_mut())))
    }

    /// Encode `target` using the persistent `encoder` slot and this graph.
    #[inline(never)]
    pub fn encode_with(
        &self,
        encoder: &RefCell<NullableOwned<AbiEncoder>>,
        target: &AbiTarget,
        out: &mut ByteString,
    ) -> Result<(), EncoderError> {
        let graph = self.0.try_borrow().must();
        let mut enc_slot = encoder.try_borrow_mut().must();
        let enc = enc_slot.get_mut().must();
        enc.encode(&graph, None, target, out)
    }

    #[inline(never)]
    pub fn list_item(&self, id: AbiNode, index: usize) -> AbiNode {
        self.0.try_borrow().must().list(id)[index]
    }

    #[inline(never)]
    pub fn copy_list_to(&self, id: AbiNode, out: &mut Vec<AbiNode>) -> Result<(), BadAlloc> {
        let graph = self.0.try_borrow().must();
        crate::compat::vector::assign_copy(out, graph.list(id))
    }

    #[inline(never)]
    pub fn abbreviated_template_id(
        &self,
        templ: AbiNode,
        args: AbiItems<'_>,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .abbreviated_template_id(templ, args)
    }
    #[inline(never)]
    pub fn argument_pack(&self, args: &[AbiNode]) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().argument_pack(args)
    }
    #[inline(never)]
    pub fn array(
        &self,
        element: AbiNode,
        bound_kind: AbiArrayBound,
        bound_value: i64,
        bound_expression: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .array(element, bound_kind, bound_value, bound_expression)
    }
    #[inline(never)]
    pub fn builtin(&self, kind: AbiBuiltinTypeKind) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().builtin(kind)
    }
    #[inline(never)]
    pub fn cast(&self, code: u16, ty: AbiNode, operand: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().cast(code, ty, operand)
    }
    #[inline(never)]
    pub fn closure_name(
        &self,
        signature: &[AbiNode],
        number: u32,
        variadic: bool,
        explicit_parameters: u32,
    ) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().closure_name(
            signature,
            number,
            variadic,
            explicit_parameters,
        )
    }
    #[inline(never)]
    pub fn complex_pair(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().complex_pair(ty)
    }
    #[inline(never)]
    pub fn conversion_name(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().conversion_name(ty)
    }
    #[inline(never)]
    pub fn ctor_dtor_name(
        &self,
        kind: AbiTerminalKind,
        inherited: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .ctor_dtor_name(kind, inherited)
    }
    #[inline(never)]
    pub fn data_member_prefix(
        &self,
        parent: AbiNode,
        member: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .data_member_prefix(parent, member)
    }
    #[inline(never)]
    pub fn declared_argument(
        &self,
        declarations: &[AbiNode],
        argument: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .declared_argument(declarations, argument)
    }
    #[inline(never)]
    pub fn decltype_of(
        &self,
        expression: AbiNode,
        id_expression: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .decltype_of(expression, id_expression)
    }
    #[inline(never)]
    pub fn decomposition_name(&self, names: &[AbiNode]) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().decomposition_name(names)
    }
    #[inline(never)]
    pub fn entity_argument(
        &self,
        entity: AbiNode,
        address_of: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .entity_argument(entity, address_of)
    }
    #[inline(never)]
    pub fn entity_reference(&self, entity: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().entity_reference(entity)
    }
    #[inline(never)]
    pub fn expression_argument(&self, expression: AbiNode) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .expression_argument(expression)
    }
    #[inline(never)]
    pub fn expression_list(
        &self,
        code: u16,
        ty: AbiNode,
        expressions: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .expression_list(code, ty, expressions)
    }
    #[inline(never)]
    pub fn external_symbol(&self, mangled_name: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().external_symbol(mangled_name)
    }
    #[inline(never)]
    pub fn floating_literal(&self, ty: AbiNode, bits: u64) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().floating_literal(ty, bits)
    }
    #[inline(never)]
    pub fn function_encoding(
        &self,
        name: AbiNode,
        result: AbiNode,
        params: &[AbiNode],
        variadic: bool,
        qualifiers: u32,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .function_encoding(name, result, params, variadic, qualifiers)
    }
    #[inline(never)]
    pub fn function_scope(
        &self,
        encoding: AbiNode,
        default_argument: u32,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .function_scope(encoding, default_argument)
    }
    #[inline(never)]
    pub fn function_type(
        &self,
        result: AbiNode,
        params: &[AbiNode],
        variadic: bool,
        qualifiers: u32,
        nonthrowing: bool,
        exception: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().function_type(
            result,
            params,
            variadic,
            qualifiers,
            nonthrowing,
            exception,
        )
    }
    #[inline]
    pub fn kind(&self, id: AbiNode) -> AbiNodeKind {
        self.0.try_borrow().must().kind(id)
    }
    #[inline]
    pub fn list_size(&self, id: AbiNode) -> u32 {
        self.0.try_borrow().must().list_size(id)
    }
    #[inline(never)]
    pub fn literal(
        &self,
        ty: AbiNode,
        value: i64,
        unsigned_value: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .literal(ty, value, unsigned_value)
    }
    #[inline(never)]
    pub fn literal_operator_name(&self, suffix: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().literal_operator_name(suffix)
    }
    #[inline(never)]
    pub fn lvalue_reference(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().lvalue_reference(ty)
    }
    #[inline(never)]
    pub fn member_pointer(
        &self,
        class_type: AbiNode,
        member_type: AbiNode,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .member_pointer(class_type, member_type)
    }
    #[inline(never)]
    pub fn name(
        &self,
        parent: AbiNode,
        unqualified: AbiNode,
        tags: AbiItems<'_>,
        discriminator: u32,
        internal_linkage: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().name(
            parent,
            unqualified,
            tags,
            discriminator,
            internal_linkage,
        )
    }
    #[inline]
    pub fn node(&self, id: AbiNode) -> AbiNodeData {
        *self.0.try_borrow().must().node(id)
    }
    #[inline(never)]
    pub fn note_implicit_tags(
        &self,
        derived: AbiNode,
        underived: AbiNode,
    ) -> Result<(), GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .note_implicit_tags(derived, underived)
    }
    #[inline(never)]
    pub fn operation(
        &self,
        code: u16,
        operands: &[AbiNode],
        prefix: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .operation(code, operands, prefix)
    }
    #[inline(never)]
    pub fn operator_name(&self, fixed_kind: AbiTerminalKind) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().operator_name(fixed_kind)
    }
    #[inline(never)]
    pub fn pack_expansion(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().pack_expansion(ty)
    }
    #[inline(never)]
    pub fn pointer(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().pointer(ty)
    }
    #[inline(never)]
    pub fn qualified(&self, ty: AbiNode, cv: u32) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().qualified(ty, cv)
    }
    #[inline(never)]
    pub fn raw_function_scope(&self, fragment: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().raw_function_scope(fragment)
    }
    #[inline(never)]
    pub fn reset(&self) -> Result<(), GraphError> {
        self.0.try_borrow_mut().must().reset()
    }
    #[inline(never)]
    pub fn rvalue_reference(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().rvalue_reference(ty)
    }
    #[inline(never)]
    pub fn std_scope(&self) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().std_scope()
    }
    #[inline(never)]
    pub fn string(&self, text: &[u8]) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().string(text)
    }
    #[inline(never)]
    pub fn subobject(
        &self,
        referent: AbiNode,
        root: AbiNode,
        offset: i64,
        one_past: bool,
        variants: &[u32],
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .subobject(referent, root, offset, one_past, variants)
    }
    #[inline(never)]
    pub fn tagged_namespace(
        &self,
        parent: AbiNode,
        unqualified: AbiNode,
        tags: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .tagged_namespace(parent, unqualified, tags)
    }
    #[inline(never)]
    pub fn template_id(&self, templ: AbiNode, args: AbiItems<'_>) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().template_id(templ, args)
    }
    #[inline(never)]
    pub fn template_param(
        &self,
        index: u32,
        substitutable: bool,
        level: u32,
        kind: u32,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .template_param(index, substitutable, level, kind)
    }
    #[inline(never)]
    pub fn template_param_decl(
        &self,
        kind: AbiTemplateParamDeclKind,
        pack: bool,
        ty: AbiNode,
        head: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .template_param_decl(kind, pack, ty, head)
    }
    #[inline(never)]
    pub fn type_literal(&self, ty: AbiNode) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().type_literal(ty)
    }
    #[inline(never)]
    pub fn unnamed_type_name(&self, number: u32) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().unnamed_type_name(number)
    }
    #[inline(never)]
    pub fn unresolved_name(
        &self,
        source_name: AbiNode,
        args: &[AbiNode],
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .unresolved_name(source_name, args)
    }
    #[inline(never)]
    pub fn unresolved_prefix(
        &self,
        unresolved_type: AbiNode,
        levels: &[AbiNode],
        global: bool,
    ) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .unresolved_prefix(unresolved_type, levels, global)
    }
    #[inline(never)]
    pub fn vendor_qualified(&self, ty: AbiNode, qualifier: AbiNode) -> Result<AbiNode, GraphError> {
        self.0
            .try_borrow_mut()
            .must()
            .vendor_qualified(ty, qualifier)
    }
    #[inline(never)]
    pub fn with_tags(&self, tagged: AbiNode, tags: AbiItems<'_>) -> Result<AbiNode, GraphError> {
        self.0.try_borrow_mut().must().with_tags(tagged, tags)
    }

    #[inline(never)]
    pub fn collect_tags(
        &self,
        node: AbiNode,
        tags: &RefVec<AbiNode>,
        written_in_scopes: bool,
    ) -> Result<(), GraphError> {
        tags.with_mut(|vec| {
            self.0
                .try_borrow_mut()
                .must()
                .collect_tags(node, vec, written_in_scopes)
        })
    }
}

/// Safe `RefCell`-backed `Vec<T>` slot for scratch vectors that callers need to
/// pass as `&[T]` slices (e.g. `abi_scratch_`, `arguments_`, `scratch_`) or
/// mutate in place (`abi_type_tags_`, `abi_used_tags_`, `string_units_`).
/// Uses `.try_borrow().must()` / `.try_borrow_mut().must()` (no `#[track_caller]`).
#[repr(transparent)]
pub struct RefVec<T>(RefCell<Vec<T>>);

impl<T> RefVec<T> {
    #[inline(always)]
    pub const fn new(vec: Vec<T>) -> Self {
        Self(RefCell::new(vec))
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.0.try_borrow().must().len()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.try_borrow().must().is_empty()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.0.try_borrow_mut().must().clear();
    }

    #[inline(always)]
    pub fn truncate(&self, len: usize) {
        self.0.try_borrow_mut().must().truncate(len);
    }

    #[inline]
    pub fn push(&self, value: T) -> Result<(), BadAlloc> {
        crate::compat::vector::push(&mut self.0.try_borrow_mut().must(), value)
    }

    #[inline(always)]
    pub fn pop(&self) -> Option<T> {
        self.0.try_borrow_mut().must().pop()
    }

    #[inline]
    pub fn reserve(&self, capacity: usize) -> Result<(), BadAlloc> {
        crate::compat::vector::reserve_move(&mut self.0.try_borrow_mut().must(), capacity)
    }

    #[inline(always)]
    pub fn swap(&self, other: &mut Vec<T>) {
        std::mem::swap(&mut *self.0.try_borrow_mut().must(), other);
    }

    #[inline(always)]
    pub fn with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R {
        f(self.0.try_borrow().must().as_slice())
    }

    #[inline(always)]
    pub fn with_range<R>(
        &self,
        range: impl std::slice::SliceIndex<[T], Output = [T]>,
        f: impl FnOnce(&[T]) -> R,
    ) -> R {
        f(&self.0.try_borrow().must()[range])
    }

    #[inline(always)]
    pub fn with_mut<R>(&self, f: impl FnOnce(&mut Vec<T>) -> R) -> R {
        f(&mut self.0.try_borrow_mut().must())
    }
}

impl<T: Copy> RefVec<T> {
    #[inline(always)]
    pub fn at(&self, index: usize) -> T {
        self.0.try_borrow().must()[index]
    }

    #[inline(always)]
    pub fn set_at(&self, index: usize, value: T) {
        self.0.try_borrow_mut().must()[index] = value;
    }

    #[inline(always)]
    pub fn last(&self) -> Option<T> {
        self.0.try_borrow().must().last().copied()
    }

    #[inline]
    pub fn resize(&self, len: usize, value: T) -> Result<(), BadAlloc> {
        crate::compat::vector::resize(&mut self.0.try_borrow_mut().must(), len, value)
    }

    #[inline]
    pub fn assign(&self, count: usize, value: T) -> Result<(), BadAlloc> {
        crate::compat::vector::assign(&mut self.0.try_borrow_mut().must(), count, value)
    }

    #[inline]
    pub fn assign_copy(&self, source: &[T]) -> Result<(), BadAlloc> {
        crate::compat::vector::assign_copy(&mut self.0.try_borrow_mut().must(), source)
    }

    #[inline]
    pub fn insert_copy(&self, values: &[T]) -> Result<(), BadAlloc> {
        crate::compat::vector::insert_copy(&mut self.0.try_borrow_mut().must(), values)
    }
}

/// Persistent program-wide lowering state retained across translation units.
/// Physical reverse order preserves reverse C++ member destruction.
pub struct Persistent<'a> {
    pub(super) stack_budget_: usize,
    pub(super) stack_base_: Slot<usize>,
    pub(super) may_alias_kinds_: Slot<u64>,
    pub(super) exceptions_: Slot<bool>,
    pub(super) popcnt_: Slot<bool>,
    pub(super) visibility_inlines_hidden_: Slot<bool>,
    pub(super) default_visibility_: Slot<super::ir_symbol_model_h::SymbolVisibility>,
    pub(super) zero_automatic_variables_: Slot<bool>,
    pub(super) strict_aliasing_: Slot<bool>,
    pub(super) optimized_c_source_: Slot<bool>,
    pub(super) optimizing_: Slot<bool>,
    pub(super) macho_objects_: Slot<bool>,
    pub(super) host_objects_: Slot<bool>,
    pub(super) c_constant_demand_: Slot<bool>,
    pub(super) object_mode_: Slot<bool>,
    pub(super) merge_inline_variables_: Slot<bool>,
    pub(super) debug_file_name_: Slot<NameId>,
    pub(super) debug_file_: Slot<ByteString>,
    pub(super) debug_types_: Slot<bool>,
    pub(super) debug_locations_: Slot<bool>,
    pub(super) stream_: RefCell<Option<&'a mut (dyn LoweringDefinitionSink + 'a)>>,
    pub(super) slot_epoch_: Slot<u32>,
    pub(super) slot_name_marks_: Slot<Vec<u32>>,
    pub(super) fenv_library_signatures_: Slot<FlatMap<SignatureId, SignatureId, SignatureIdHash>>,
    pub(super) nothrow_call_signatures_: Slot<PointerMap>,
    pub(super) call_signatures_: Slot<PointerMap>,
    pub(super) overload_ordinals_: Slot<PointerMap>,
    pub(super) symbol_objects_: Slot<Vec<NameId>>,
    pub(super) argument_names_: Slot<Vec<NameId>>,
    pub(super) vtt_name_: Slot<NameId>,
    pub(super) range_for_names_: [NameId; 4],
    pub(super) unnamed_slot_name_: NameId,
    pub(super) other_name_: NameId,
    pub(super) ret_name_: NameId,
    pub(super) this_name_: NameId,
    pub(super) entry_name_: NameId,
    pub(super) reference_targets_pool_: RecycledVecPool,
    pub(super) reference_index_: Slot<PointerMap>,
    pub(super) linkage_extern_: Slot<bool>,
    pub(super) predefined_symbols_: Slot<PointerMap>,
    pub(super) string_units_: RefVec<u64>,
    pub(super) string_object_count_: Slot<u32>,
    pub(super) string_objects_: Slot<Vec<StringObject>>,
    pub(super) constexpr_images_: RefCell<UnorderedMap<PathKey, SymbolId>>,
    pub(super) thread_local_inits_: Slot<Vec<SymbolId>>,
    pub(super) thread_local_guard_: Slot<SymbolId>,
    pub(super) thread_local_init_: Slot<SymbolId>,
    pub(super) noop_coroutine_: Slot<SymbolId>,
    pub(super) guard_functions_: Slot<[SymbolId; 3]>,
    pub(super) dso_handle_: Slot<SymbolId>,
    pub(super) complex_helpers_: Slot<Vec<ComplexHelper>>,
    pub(super) soft_float_helpers_: Slot<Vec<SymbolId>>,
    pub(super) memset_: Slot<SymbolId>,
    pub(super) trap_: Slot<SymbolId>,
    pub(super) fegetround_: Slot<SymbolId>,
    pub(super) thread_atexit_: Slot<SymbolId>,
    pub(super) cxa_atexit_: Slot<SymbolId>,
    pub(super) atexit_: Slot<SymbolId>,
    pub(super) local_statics_: Slot<Vec<LocalStatic>>,
    pub(super) local_static_index_: Slot<PointerMap>,
    pub(super) compound_globals_: Slot<PointerMap>,
    pub(super) constant_temporaries_: Slot<PointerMap>,
    pub(super) owned_temporaries_: Slot<Vec<(SymbolId, SymbolId)>>,
    pub(super) initializer_list_backings_: Slot<u32>,
    pub(super) static_temporaries_: Slot<u32>,
    pub(super) string_literals_: Slot<u32>,
    pub(super) finalizers_: Slot<Vec<Finalizer>>,
    pub(super) init_symbol_: Slot<SymbolId>,
    pub(super) init_state_: RefCell<Option<InitLoweringState>>,
    pub(super) class_spellings_: RefCell<Vec<ByteString>>,
    pub(super) class_spelling_index_: Slot<PointerMap>,
    pub(super) label_identities_: Slot<PointerMap>,
    pub(super) shared_locals_: Slot<PointerMap>,
    pub(super) local_classes_linked_: Slot<bool>,
    pub(super) local_class_next_: Slot<Vec<u32>>,
    pub(super) local_class_heads_: Slot<PointerMap>,
    pub(super) local_name_counts_: Slot<FlatMap<LocalName, u32, LocalNameHash>>,
    pub(super) local_discriminators_: Slot<PointerMap>,
    pub(super) anonymous_total_: Slot<u32>,
    pub(super) anonymous_counts_: Slot<PointerMap>,
    pub(super) anonymous_ordinals_: Slot<PointerMap>,
    pub(super) weak_references_: Slot<Vec<SymbolId>>,
    pub(super) unnamed_ordinals_: Slot<PointerMap>,
    pub(super) localities_: Slot<PointerMap>,
    pub(super) abi_level_dependent_: Slot<bool>,
    pub(super) abi_bound_pattern_: Slot<bool>,
    pub(super) abi_own_level_: Slot<u32>,
    pub(super) encodings_underway_pool_: RecycledVecPool,
    pub(super) abi_used_tags_: RefVec<AbiNode>,
    pub(super) abi_type_tags_: RefVec<AbiNode>,
    pub(super) abi_scratch_: RefVec<AbiNode>,
    pub(super) head_declarations_: Slot<Vec<HeadDeclaration>>,
    pub(super) head_declaration_index_: Slot<PointerMap>,
    pub(super) parameter_declarations_: Slot<PointerMap>,
    pub(super) placeholder_nodes_: Slot<PointerMap>,
    pub(super) class_names_: Slot<PointerMap>,
    pub(super) abi_types_: Slot<PointerMap>,
    pub(super) encoder_: RefCell<NullableOwned<AbiEncoder>>,
    pub(super) abi_graph_: AbiGraphSlot,
    pub(super) pending_: Slot<Vec<PendingDeclaration>>,
    pub(super) pending_entities_pool_: RecycledVecPool,
    pub(super) pending_index_: Slot<Vec<u32>>,
    pub(super) next_suffix_: Slot<Vec<u32>>,
    pub(super) by_object_: Slot<Vec<SymbolId>>,
    pub(super) secondary_roles_: Slot<BitVector>,
    pub(super) source_object_aliases_pool_: RecycledVecPool,
    pub(super) entry_aliases_: Slot<Vec<EntryAlias>>,
    pub(super) owner_chain_: Slot<PointerMap>,
    pub(super) owner_heads_: Slot<PointerMap>,
    pub(super) context_owner_store_: Slot<Vec<u32>>,
    pub(super) context_owners_: Slot<FlatMap<ConstructionKey, u32, ConstructionHash>>,
    pub(super) construction_points_: Slot<Vec<i64>>,
    pub(super) construction_symbols_: Slot<Vec<SymbolId>>,
    pub(super) construction_tables_: Slot<FlatMap<ConstructionKey, u32, ConstructionHash>>,
    pub(super) vtt_walked_: Slot<PointerMap>,
    pub(super) vtt_subobjects_: Slot<FlatMap<SubobjectKey, u32, SubobjectHash>>,
    pub(super) vtt_order_store_: Slot<Vec<u32>>,
    pub(super) vtt_orders_: Slot<PointerMap>,
    pub(super) vtt_segment_store_: Slot<Vec<u32>>,
    pub(super) vtt_segments_: Slot<PointerMap>,
    pub(super) vtt_base_positions_: Slot<PointerMap>,
    pub(super) vtts_: Slot<PointerMap>,
    pub(super) vtt_sizes_: Slot<PointerMap>,
    pub(super) order_listed_: Slot<Vec<u8>>,
    pub(super) order_positions_: Slot<PointerMap>,
    pub(super) order_stack_pool_: RecycledVecPool,
    pub(super) virtual_order_store_pool_: RecycledVecPool,
    pub(super) virtual_orders_: Slot<PointerMap>,
    pub(super) holder_walk_pool_: RecycledVecPool,
    pub(super) virtual_holders_: Slot<FlatMap<PlaceKey, u32, PlaceHash>>,
    pub(super) nonvirtual_store_pool_: RecycledVecPool,
    pub(super) nonvirtual_lists_: Slot<PointerMap>,
    pub(super) base_routes_pool_: RecycledFlatMapPool,
    pub(super) virtual_base_places_: Slot<FlatMap<PlaceKey, VirtualBasePlace, PlaceHash>>,
    pub(super) vbase_row_store_pool_: RecycledVecPool,
    pub(super) vbase_rows_: Slot<PointerMap>,
    pub(super) external_points_: Slot<Vec<u64>>,
    pub(super) external_groups_: Slot<PointerMap>,
    pub(super) segment_offsets_: Slot<Vec<u64>>,
    pub(super) offset_tables_: Slot<PointerMap>,
    pub(super) view_symbols_: Slot<Vec<SymbolId>>,
    pub(super) view_tables_: Slot<PointerMap>,
    pub(super) construction_sensitive_: Slot<PointerMap>,
    pub(super) definition_thunk_seen_: Slot<FlatMap<DefinitionKey, u32, DefinitionHash>>,
    pub(super) definition_thunks_pool_: RecycledVecPool,
    pub(super) definition_thunk_heads_: Slot<PointerMap>,
    pub(super) definition_thunk_classes_: Slot<PointerMap>,
    pub(super) thunk_symbols_: Slot<FlatMap<ThunkKey, u32, ThunkHash>>,
    pub(super) pending_thunk_: Slot<usize>,
    pub(super) thunks_pool_: RecycledVecPool,
    pub(super) pending_helper_: Slot<usize>,
    pub(super) terminate_pending_: Slot<bool>,
    pub(super) std_terminate_: Slot<SymbolId>,
    pub(super) terminate_helper_: Slot<SymbolId>,
    pub(super) empty_list_constructs_: Slot<PointerMap>,
    pub(super) constructor_free_: Slot<PointerMap>,
    pub(super) aggregate_shapes_: Slot<PointerMap>,
    pub(super) object_classes_: Slot<PointerMap>,
    pub(super) direct_classes_: Slot<PointerMap>,
    pub(super) local_identities_: Slot<u32>,
    pub(super) identities_: Slot<PointerMap>,
    pub(super) family_members_: Slot<Vec<FamilyMember>>,
    pub(super) completed_: Slot<Vec<SymbolId>>,
    pub(super) rooted_destructors_: Slot<PointerMap>,
    pub(super) contained_destructors_: Slot<PointerMap>,
    pub(super) inert_destructors_: Slot<PointerMap>,
    pub(super) tls_wrappers_: Slot<PointerMap>,
    pub(super) helper_index_: Slot<PointerMap>,
    pub(super) aggregate_helpers_pool_: RecycledVecPool,
    pub(super) pure_virtual_: Slot<SymbolId>,
    pub(super) hint_stack_pool_: RecycledVecPool,
    pub(super) hint_facts_: Slot<Vec<HintFacts>>,
    pub(super) hint_index_: Slot<PointerMap>,
    pub(super) hint_overflow_: Slot<bool>,
    pub(super) hint_facts_taken_: Slot<bool>,
    pub(super) cast_hints_: Slot<FlatMap<ClassPair, i64, ClassPairHash>>,
    pub(super) flag_marks_: Slot<PointerMap>,
    pub(super) flag_stack_pool_: RecycledVecPool,
    pub(super) null_piece_store_pool_: RecycledVecPool,
    pub(super) null_spans_: Slot<Vec<NullSpan>>,
    pub(super) null_piece_spans_: Slot<PointerMap>,
    pub(super) changeable_classes_: Slot<PointerMap>,
    pub(super) data_member_pointer_classes_: Slot<PointerMap>,
    pub(super) element_temporaries_: Slot<PointerMap>,
    pub(super) caller_destroyed_types_: Slot<PointerMap>,
    pub(super) group_segments_: Slot<FlatMap<SegmentKey, u32, SegmentHash>>,
    pub(super) itanium_row_values_: Slot<Vec<i64>>,
    pub(super) itanium_signatures_: Slot<FlatMap<SignatureKey, u8, SignatureHash>>,
    pub(super) itanium_row_base_: Slot<u32>,
    pub(super) itanium_chain_pool_: RecycledVecPool,
    pub(super) itanium_vcall_positions_: Slot<FlatMap<VcallKey, u32, VcallHash>>,
    pub(super) itanium_vbase_positions_: Slot<FlatMap<ClassPair, u32, ClassPairHash>>,
    pub(super) itanium_row_store_pool_: RecycledVecPool,
    pub(super) itanium_row_heads_: Slot<Vec<ItaniumRows>>,
    pub(super) itanium_row_lists_: Slot<PointerMap>,
    pub(super) defined_informations_: Slot<PointerMap>,
    pub(super) thrown_types_: Slot<PointerMap>,
    pub(super) exception_informations_: Slot<PointerMap>,
    pub(super) type_informations_: Slot<PointerMap>,
    pub(super) void_information_: Slot<SymbolId>,
    pub(super) runtime_functions_: Slot<[SymbolId; RuntimeFunction::Count as usize]>,
    pub(super) rtti_vtables_: Slot<[SymbolId; TypeInfoKind::Count as usize]>,
    pub(super) virtual_signatures_: Slot<PointerMap>,
    pub(super) typeinfo_names_: Slot<PointerMap>,
    pub(super) base_misses_: Slot<PointerMap>,
    pub(super) typeinfos_: Slot<PointerMap>,
    pub(super) vtables_: Slot<PointerMap>,
    pub(super) deleting_symbols_: Slot<PointerMap>,
    pub(super) base_symbols_: Slot<PointerMap>,
    pub(super) queued_deleting_: Slot<PointerMap>,
    pub(super) queued_base_: Slot<PointerMap>,
    pub(super) queued_: Slot<PointerMap>,
    pub(super) source_inlining_: RefCell<NullableOwned<SourceInlining>>,
    pub(super) held_definitions_: Slot<Vec<SymbolId>>,
    pub(super) pending_copies_pool_: RecycledVecPool,
    pub(super) inline_copies_: Slot<PointerMap>,
    pub(super) demanded_pool_: RecycledVecPool,
    pub(super) defer_c_constants_: Slot<bool>,
    pub(super) demanded_c_constants_: Slot<Vec<(u32, SymbolId)>>,
    pub(super) c_constant_definitions_pool_: RecycledVecPool,
    pub(super) c_constant_index_: Slot<PointerMap>,
    pub(super) symbols_: Slot<PointerMap>,
    pub(super) counters_: LoweringCounters,
    pub(super) program_: ProgramHandle<'a>,
    pub(super) assembly_environment_base_: Slot<u32>,
    pub(super) c_array_images_: RefCell<NullableOwned<super::c_initializer_data_cpp::CArrayImages>>,
    pub(super) result_adjustments_pool_: RecycledFlatMapPool,
    pub(super) code_labels_pool_: RecycledVecPool,
}

/// Active per-unit lowering state borrowing both the persistent lowering
/// (`'p`) and the live semantic graph / analyzer for unit lifetime `'u`.
/// Covariant in `'p` so `&'s UnitLowering<'p, 'a, 'u>` coerces to
/// `&'s UnitLowering<'s, 'a, 'u>`.
pub struct ActiveUnit<'p, 'a, 'u> {
    pub(super) persistent_: &'p ProgramLowering<'a>,
    pub(super) analyzer_: Option<&'p Analyzer<'u>>,
    pub(super) graph_: Option<&'p SemanticGraph<'u>>,
    pub(super) positions_: Slot<Option<&'u dyn SourcePositions>>,
    pub(super) source_debug_: RefCell<NullableOwned<DebugInfo>>,
    pub(super) init_: OnceCell<Owned<FunctionLoweringState<'u>>>,
    pub(super) first_pending_: usize,
    pub(super) static_scope_: Slot<Option<ArenaNode<'u, Scope>>>,
    pub(super) temporary_owner_: Slot<Option<&'u VariableEntity>>,
    pub(super) temporary_names_: Slot<TemporaryNames<'u>>,
    pub(super) hint_class_: Slot<Option<&'u ClassEntity>>,
    pub(super) reference_targets_: CheckedOutVec<'p, StaticValue<'u>>,
    pub(super) encodings_underway_: CheckedOutVec<'p, EncodingUnderway<'u>>,
    pub(super) order_stack_: CheckedOutVec<'p, &'u ClassEntity>,
    pub(super) virtual_order_store_: CheckedOutVec<'p, &'u BaseClass>,
    pub(super) holder_walk_: CheckedOutVec<'p, &'u ClassEntity>,
    pub(super) nonvirtual_store_: CheckedOutVec<'p, Option<&'u BaseClass>>,
    pub(super) vbase_row_store_: CheckedOutVec<'p, Option<&'u ClassEntity>>,
    pub(super) definition_thunks_: CheckedOutVec<'p, DefinitionThunk<'u>>,
    pub(super) thunks_: CheckedOutVec<'p, Thunk<'u>>,
    pub(super) aggregate_helpers_: CheckedOutVec<'p, AggregateHelper<'u>>,
    pub(super) hint_stack_: CheckedOutVec<'p, HintStep<'u>>,
    pub(super) flag_stack_: CheckedOutVec<'p, &'u ClassEntity>,
    pub(super) null_piece_store_: CheckedOutVec<'p, NullPiece<'u>>,
    pub(super) itanium_chain_: CheckedOutVec<'p, (&'u ClassEntity, bool)>,
    pub(super) itanium_row_store_: CheckedOutVec<'p, ItaniumRow<'u>>,
    pub(super) pending_copies_: CheckedOutVec<'p, (&'u FunctionEntity, SymbolId)>,
    pub(super) demanded_: CheckedOutVec<'p, Demanded<'u>>,
    pub(super) c_constant_definitions_: CheckedOutVec<'p, CConstantDefinition<'u>>,
    pub(super) code_labels_: CheckedOutVec<'p, PendingCodeLabel<'u>>,
    pub(super) pending_entities_: CheckedOutVec<'p, Option<&'u FunctionEntity>>,
    pub(super) source_object_aliases_: CheckedOutVec<'p, SourceAliasRow<'u>>,
    pub(super) base_routes_: CheckedOutFlatMap<'p, ClassPair, BaseRoute<'u>, ClassPairHash>,
    pub(super) result_adjustments_:
        CheckedOutFlatMap<'p, FunctionPair, KnownAdjustment<'u>, FunctionPairHash>,
}

impl Drop for ActiveUnit<'_, '_, '_> {
    fn drop(&mut self) {
        if let Some(init) = self.init_.get() {
            init.get()
                .builder_
                .reattach_to_program(&self.persistent_.program_);
        }
    }
}

/// Program-wide lowering driver (`S = Persistent<'a>`) and per-unit active view
/// (`UnitLowering<'p, 'a, 'u> = ProgramLowering<'a, ActiveUnit<'p, 'a, 'u>>`).
/// Both demangle to `<...::ProgramLowering<...>>::method` for link-order parity.
#[repr(transparent)]
pub struct ProgramLowering<'a, S = Persistent<'a>>(pub(super) S, PhantomData<&'a ()>);

pub type UnitLowering<'p, 'a, 'u> = ProgramLowering<'a, ActiveUnit<'p, 'a, 'u>>;

impl<'a> Deref for ProgramLowering<'a, Persistent<'a>> {
    type Target = Persistent<'a>;
    #[inline(always)]
    fn deref(&self) -> &Persistent<'a> {
        &self.0
    }
}

impl<'p, 'a, 'u> Deref for ProgramLowering<'a, ActiveUnit<'p, 'a, 'u>> {
    type Target = ActiveUnit<'p, 'a, 'u>;
    #[inline(always)]
    fn deref(&self) -> &ActiveUnit<'p, 'a, 'u> {
        &self.0
    }
}

impl<'p, 'a, 'u> Deref for ActiveUnit<'p, 'a, 'u> {
    type Target = ProgramLowering<'a>;
    #[inline(always)]
    fn deref(&self) -> &ProgramLowering<'a> {
        self.persistent_
    }
}

// Source counters retain every declaration, including the telemetry-off arm.
use super::telemetry_h::Counter;
#[derive(Clone)]
pub struct LoweringCounters {
    pub units: std::cell::Cell<Counter>,
    pub functions: std::cell::Cell<Counter>,
    pub declarations: std::cell::Cell<Counter>,
    pub globals: std::cell::Cell<Counter>,
    pub instructions: std::cell::Cell<Counter>,
    pub blocks: std::cell::Cell<Counter>,
    pub slots: std::cell::Cell<Counter>,
    pub mangled_names: std::cell::Cell<Counter>,
    pub vtables: std::cell::Cell<Counter>,
    pub override_steps: std::cell::Cell<Counter>,
    pub virtual_slots: std::cell::Cell<Counter>,
    pub specializations: std::cell::Cell<Counter>,
    pub instantiated_classes: std::cell::Cell<Counter>,
    pub instantiated_functions: std::cell::Cell<Counter>,
    pub instantiated_arguments: std::cell::Cell<Counter>,
    pub instantiated_variables: std::cell::Cell<Counter>,
    pub value_substitutions: std::cell::Cell<Counter>,
    pub partial_candidates: std::cell::Cell<Counter>,
    pub substitution_failures: std::cell::Cell<Counter>,
    pub limited_lookups: std::cell::Cell<Counter>,
    pub constant_evaluations: std::cell::Cell<Counter>,
    pub constant_steps: std::cell::Cell<Counter>,
    pub constant_call_builds: std::cell::Cell<Counter>,
    pub constant_call_reuses: std::cell::Cell<Counter>,
    pub function_order_builds: std::cell::Cell<Counter>,
    pub function_order_reuses: std::cell::Cell<Counter>,
    pub base_steps: std::cell::Cell<Counter>,
}
impl Default for LoweringCounters {
    fn default() -> Self {
        #[cfg(not(feature = "telemetry-off"))]
        let zero: Counter = 0;
        #[cfg(feature = "telemetry-off")]
        let zero = Counter::from_value(0);
        Self {
            units: std::cell::Cell::new(zero),
            functions: std::cell::Cell::new(zero),
            declarations: std::cell::Cell::new(zero),
            globals: std::cell::Cell::new(zero),
            instructions: std::cell::Cell::new(zero),
            blocks: std::cell::Cell::new(zero),
            slots: std::cell::Cell::new(zero),
            mangled_names: std::cell::Cell::new(zero),
            vtables: std::cell::Cell::new(zero),
            override_steps: std::cell::Cell::new(zero),
            virtual_slots: std::cell::Cell::new(zero),
            specializations: std::cell::Cell::new(zero),
            instantiated_classes: std::cell::Cell::new(zero),
            instantiated_functions: std::cell::Cell::new(zero),
            instantiated_arguments: std::cell::Cell::new(zero),
            instantiated_variables: std::cell::Cell::new(zero),
            value_substitutions: std::cell::Cell::new(zero),
            partial_candidates: std::cell::Cell::new(zero),
            substitution_failures: std::cell::Cell::new(zero),
            limited_lookups: std::cell::Cell::new(zero),
            constant_evaluations: std::cell::Cell::new(zero),
            constant_steps: std::cell::Cell::new(zero),
            constant_call_builds: std::cell::Cell::new(zero),
            constant_call_reuses: std::cell::Cell::new(zero),
            function_order_builds: std::cell::Cell::new(zero),
            function_order_reuses: std::cell::Cell::new(zero),
            base_steps: std::cell::Cell::new(zero),
        }
    }
}

pub const kMovedFields: usize = 3;
pub const kLocalIdentity: u32 = 0x80000000;
pub const kLocalObject: SymbolId = kNoId - 1;

pub fn SoftFloatOf(mut r#type: &SemanticType) -> SoftFloat {
    r#type = r#type.unqualified_type();
    if r#type.kind != SemanticTypeKind::Fundamental {
        return SoftFloat::None;
    }
    if r#type.layout_flags.binary128() {
        return SoftFloat::Quad;
    }
    if FloatingRepresentation(r#type.fundamental) == FundamentalType::Float16 {
        SoftFloat::Half
    } else if r#type.fundamental == FundamentalType::Float128
        || r#type.fundamental == FundamentalType::GnuFloat128
    {
        SoftFloat::Quad
    } else if r#type.fundamental == FundamentalType::BFloat16 {
        SoftFloat::BFloat
    } else {
        SoftFloat::None
    }
}
impl FlatMapHash<DefinitionKey> for DefinitionHash {
    fn hash(&self, key: &DefinitionKey) -> u64 {
        (key.function as u64).wrapping_mul(0x9E3779B97F4A7C15)
            ^ (key.introducer as u64).wrapping_mul(31)
            ^ (key.offset as u64).wrapping_mul(0xBF58476D1CE4E5B9)
            ^ key.vcall as u64
            ^ ((key.kind.0 as u64) << 3)
            ^ (key.through as u64).wrapping_mul(7)
    }
}
impl FlatMapHash<LocalName> for LocalNameHash {
    fn hash(&self, key: &LocalName) -> u64 {
        (key.function as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.name as u64
    }
}

impl<'a> ProgramLowering<'a> {
    #[inline(always)]
    pub(super) fn from_persistent(persistent: Persistent<'a>) -> Self {
        Self(persistent, PhantomData)
    }

    pub(super) fn enter_unit<'p, 'u>(
        &'p self,
        graph: &'p SemanticGraph<'u>,
        analyzer: &'p Analyzer<'u>,
    ) -> UnitLowering<'p, 'a, 'u> {
        let active = ActiveUnit {
            persistent_: self,
            analyzer_: Some(analyzer),
            graph_: Some(graph),
            positions_: Slot::new(None),
            source_debug_: RefCell::new(NullableOwned::default()),
            init_: OnceCell::new(),
            first_pending_: self.pending_.len(),
            static_scope_: Slot::new(None),
            temporary_owner_: Slot::new(None),
            temporary_names_: Slot::new(TemporaryNames::default()),
            hint_class_: Slot::new(None),
            reference_targets_: self.reference_targets_pool_.checkout(),
            encodings_underway_: self.encodings_underway_pool_.checkout(),
            order_stack_: self.order_stack_pool_.checkout(),
            virtual_order_store_: self.virtual_order_store_pool_.checkout(),
            holder_walk_: self.holder_walk_pool_.checkout(),
            nonvirtual_store_: self.nonvirtual_store_pool_.checkout(),
            vbase_row_store_: self.vbase_row_store_pool_.checkout(),
            definition_thunks_: self.definition_thunks_pool_.checkout(),
            thunks_: self.thunks_pool_.checkout(),
            aggregate_helpers_: self.aggregate_helpers_pool_.checkout(),
            hint_stack_: self.hint_stack_pool_.checkout(),
            flag_stack_: self.flag_stack_pool_.checkout(),
            null_piece_store_: self.null_piece_store_pool_.checkout(),
            itanium_chain_: self.itanium_chain_pool_.checkout(),
            itanium_row_store_: self.itanium_row_store_pool_.checkout(),
            pending_copies_: self.pending_copies_pool_.checkout(),
            demanded_: self.demanded_pool_.checkout(),
            c_constant_definitions_: self.c_constant_definitions_pool_.checkout(),
            code_labels_: self.code_labels_pool_.checkout(),
            pending_entities_: self.pending_entities_pool_.checkout(),
            source_object_aliases_: self.source_object_aliases_pool_.checkout(),
            base_routes_: self.base_routes_pool_.checkout(),
            result_adjustments_: self.result_adjustments_pool_.checkout(),
        };
        ProgramLowering(active, PhantomData)
    }

    #[inline(never)]
    pub(super) fn enter_synthetic_unit<'p>(&'p self) -> UnitLowering<'p, 'a, 'static> {
        let active = ActiveUnit {
            persistent_: self,
            analyzer_: None,
            graph_: None,
            positions_: Slot::new(None),
            source_debug_: RefCell::new(NullableOwned::default()),
            init_: OnceCell::new(),
            first_pending_: self.pending_.len(),
            static_scope_: Slot::new(None),
            temporary_owner_: Slot::new(None),
            temporary_names_: Slot::new(TemporaryNames::default()),
            hint_class_: Slot::new(None),
            reference_targets_: self.reference_targets_pool_.checkout(),
            encodings_underway_: self.encodings_underway_pool_.checkout(),
            order_stack_: self.order_stack_pool_.checkout(),
            virtual_order_store_: self.virtual_order_store_pool_.checkout(),
            holder_walk_: self.holder_walk_pool_.checkout(),
            nonvirtual_store_: self.nonvirtual_store_pool_.checkout(),
            vbase_row_store_: self.vbase_row_store_pool_.checkout(),
            definition_thunks_: self.definition_thunks_pool_.checkout(),
            thunks_: self.thunks_pool_.checkout(),
            aggregate_helpers_: self.aggregate_helpers_pool_.checkout(),
            hint_stack_: self.hint_stack_pool_.checkout(),
            flag_stack_: self.flag_stack_pool_.checkout(),
            null_piece_store_: self.null_piece_store_pool_.checkout(),
            itanium_chain_: self.itanium_chain_pool_.checkout(),
            itanium_row_store_: self.itanium_row_store_pool_.checkout(),
            pending_copies_: self.pending_copies_pool_.checkout(),
            demanded_: self.demanded_pool_.checkout(),
            c_constant_definitions_: self.c_constant_definitions_pool_.checkout(),
            code_labels_: self.code_labels_pool_.checkout(),
            pending_entities_: self.pending_entities_pool_.checkout(),
            source_object_aliases_: self.source_object_aliases_pool_.checkout(),
            base_routes_: self.base_routes_pool_.checkout(),
            result_adjustments_: self.result_adjustments_pool_.checkout(),
        };
        ProgramLowering(active, PhantomData)
    }

    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn counters_const(&self) -> &LoweringCounters {
        &self.counters_
    }
    pub fn counters_mut(&self) -> &LoweringCounters {
        &self.counters_
    }
    pub fn set_debug_locations(&self, on: bool) {
        self.debug_locations_.set(on);
    }
    pub fn set_debug_types(&self, on: bool) {
        self.debug_types_.set(on);
    }
    pub fn assembly_environment(&self, source: u32) -> u32 {
        self.assembly_environment_base_.get().wrapping_add(source)
    }
    pub fn streaming(&self) -> bool {
        self.stream_.try_borrow().must().is_some()
    }
    pub(super) fn stream_append(
        &self,
        symbol: SymbolId,
    ) -> Result<bool, super::allocation_cpp::Error> {
        let mut guard = self.stream_.try_borrow_mut().must();
        let Some(stream) = guard.as_deref_mut() else {
            return Ok(false);
        };
        self.program_
            .with_program_mut(|program| stream.append(program, symbol))?;
        Ok(true)
    }
    pub(super) fn stream_reorder(
        &self,
        appends: &[u32],
    ) -> Result<bool, super::allocation_cpp::Error> {
        let mut guard = self.stream_.try_borrow_mut().must();
        let Some(stream) = guard.as_deref_mut() else {
            return Ok(false);
        };
        stream.reorder(appends)?;
        Ok(true)
    }
    pub(super) fn stream_needs_boundaries(&self) -> bool {
        self.stream_
            .try_borrow()
            .must()
            .as_deref()
            .is_some_and(LoweringDefinitionSink::needs_boundaries)
    }
    pub(super) fn stream_reads_jump_thunks(&self) -> bool {
        self.stream_
            .try_borrow()
            .must()
            .as_deref()
            .is_some_and(LoweringDefinitionSink::reads_jump_thunks)
    }
    pub fn set_object_mode(&self, on: bool) {
        self.object_mode_.set(on);
    }
    pub fn merge_inline_variables(&self) {
        self.merge_inline_variables_.set(true);
    }
    pub fn set_c_constant_demand(&self, on: bool) {
        self.c_constant_demand_.set(on);
    }
    pub fn object_mode(&self) -> bool {
        self.object_mode_.get()
    }
    pub fn set_host_objects(&self, on: bool) {
        self.host_objects_.set(on);
    }
    pub fn set_macho_objects(&self, on: bool) {
        self.macho_objects_.set(on);
    }
    pub fn darwin_host_objects(&self) -> bool {
        self.host_objects_.get() && self.macho_objects_.get()
    }
    pub fn set_strict_aliasing(&self, on: bool) {
        self.strict_aliasing_.set(on);
    }
    pub fn set_symbol_visibility(
        &self,
        visibility: super::ir_symbol_model_h::SymbolVisibility,
        inlines_hidden: bool,
    ) {
        self.default_visibility_.set(visibility);
        self.visibility_inlines_hidden_.set(inlines_hidden);
    }
    pub fn set_zero_automatic_variables(&self, on: bool) {
        self.zero_automatic_variables_.set(on);
    }
    pub fn set_popcnt(&self, on: bool) {
        self.popcnt_.set(on);
    }
    pub fn set_exceptions(&self, on: bool) {
        self.exceptions_.set(on);
    }
    pub fn exceptions(&self) -> bool {
        self.exceptions_.get()
    }
    pub fn popcnt(&self) -> bool {
        self.popcnt_.get()
    }
    pub fn states_type(&self, kind: TypeKind) -> bool {
        self.strict_aliasing_.get() && (self.may_alias_kinds_.get() >> kind.0 as u32 & 1) == 0
    }
    pub fn host_objects(&self) -> bool {
        self.host_objects_.get()
    }
    pub(super) fn platform_exception_lifetimes(&self) -> bool {
        self.host_objects_.get() || super::target_model_h::is_wasm(self.program_.target())
    }
    pub fn set_optimizing(&self, on: bool) {
        self.optimizing_.set(on);
    }
    pub fn set_optimized_c_source(&self, on: bool) {
        self.optimized_c_source_.set(on);
    }
    pub fn optimizing(&self) -> bool {
        self.optimizing_.get()
    }
    pub fn caller_destroyed_types(&self) -> &Slot<PointerMap> {
        &self.caller_destroyed_types_
    }
    pub fn element_temporaries_memo(&self) -> &Slot<PointerMap> {
        &self.element_temporaries_
    }
    pub fn null_data_member() -> i64 {
        -1
    }
    pub fn local_static_symbol(&self, variable: &VariableEntity) -> SymbolId {
        let found = self
            .local_static_index_
            .find(std::ptr::from_ref(variable).cast());
        if found == PointerMap::kMissing {
            kNoId
        } else {
            self.local_statics_.at(found as usize).symbol
        }
    }
    pub fn entry_name(&self) -> NameId {
        self.entry_name_
    }
    pub fn this_name(&self) -> NameId {
        self.this_name_
    }
    pub fn ret_name(&self) -> NameId {
        self.ret_name_
    }
    pub fn other_name(&self) -> NameId {
        self.other_name_
    }
    pub fn unnamed_slot_name(&self) -> NameId {
        self.unnamed_slot_name_
    }
    pub fn range_for_name(&self, name: NameId) -> bool {
        name == self.range_for_names_[0]
            || name == self.range_for_names_[1]
            || name == self.range_for_names_[2]
            || name == self.range_for_names_[3]
    }
    pub fn new_slot_scope(&self) -> u32 {
        self.slot_epoch_.set(self.slot_epoch_.get().wrapping_add(1));
        self.slot_epoch_.get()
    }
    pub fn stack_base(&self) -> usize {
        self.stack_base_.get()
    }
    pub fn stack_budget(&self) -> usize {
        self.stack_budget_
    }
    pub fn thread_local_wrapper(&self, variable: &VariableEntity) -> u32 {
        self.tls_wrappers_.find(std::ptr::from_ref(variable).cast())
    }
    /// intern for a borrowed spelling (the C++ passes its length).
    pub fn intern_bytes(&self, text: &[u8]) -> Result<NameId, BadAlloc> {
        self.program_.intern_bytes(text)
    }
    pub fn set_definition_stream(&self, stream: Option<&'a mut (dyn LoweringDefinitionSink + 'a)>) {
        *self.stream_.try_borrow_mut().must() = stream;
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(always)]
    pub(super) fn persistent(&self) -> &'p ProgramLowering<'a> {
        self.0.persistent_
    }

    #[inline(always)]
    pub(super) fn has_analyzer(&self) -> bool {
        self.0.analyzer_.is_some()
    }

    #[inline(always)]
    pub(super) fn analyzer(&self) -> &'p Analyzer<'u> {
        self.0.analyzer_.must()
    }

    #[inline(always)]
    pub(super) fn unit_graph(&self) -> &'p SemanticGraph<'u> {
        self.0.graph_.must()
    }

    #[inline(always)]
    pub fn debug_locations(&self) -> bool {
        self.0.positions_.get().is_some()
    }

    #[inline(always)]
    pub(super) fn pending_entity(&self, index: usize) -> Option<&'u FunctionEntity> {
        let rel = index.checked_sub(self.0.first_pending_)?;
        if rel < self.0.pending_entities_.len() {
            self.0.pending_entities_.at(rel)
        } else {
            None
        }
    }

    #[inline(always)]
    pub(super) fn clear_pending_entity(&self, index: usize) {
        if let Some(rel) = index.checked_sub(self.0.first_pending_)
            && rel < self.0.pending_entities_.len()
        {
            self.0.pending_entities_.set_at(rel, None);
        }
    }

    pub(super) fn begin_temporary_names(
        &self,
        variable: Option<&'u VariableEntity>,
        symbol: SymbolId,
    ) -> TemporaryNames<'u> {
        let saved = self.0.temporary_names_.get();
        self.0.temporary_names_.set(TemporaryNames {
            variable,
            symbol,
            sequence: 0,
        });
        saved
    }

    pub(super) fn end_temporary_names(&self, saved: &TemporaryNames<'u>) {
        self.0.temporary_names_.set(*saved);
    }

    pub(super) fn demand_source_debug(
        &self,
        demand: impl FnOnce(&mut DebugInfo, &Self) -> Result<(), DebugFailure>,
    ) -> Result<(), DebugFailure> {
        let mut slot = self.0.source_debug_.try_borrow_mut().must();
        if let Some(debug) = slot.get_mut() {
            demand(debug, self)
        } else {
            Ok(())
        }
    }

    /// Restore persistent `__cppgm_init` state (if any) into this unit's `OnceCell`
    /// and return a `Copy` `FunctionLowering` handle to it.
    #[inline(never)]
    pub(super) fn restore_init_if_present(
        &self,
    ) -> Result<Option<FunctionLowering<'_, 'a, 'u>>, BadAlloc> {
        if let Some(state) = self.0.init_.get() {
            return Ok(Some(FunctionLowering {
                lowering_: self,
                program_: &self.0.persistent_.program_,
                state_: state.get(),
            }));
        }
        let saved = self
            .0
            .persistent_
            .init_state_
            .try_borrow_mut()
            .must()
            .take();
        let Some(saved) = saved else {
            return Ok(None);
        };
        let state = Owned::try_new_with(|| {
            Ok::<_, BadAlloc>(FunctionLoweringState::from_init_state(saved))
        })?;
        let state = self.0.init_.get_or_init(|| state);
        Ok(Some(FunctionLowering {
            lowering_: self,
            program_: &self.0.persistent_.program_,
            state_: state.get(),
        }))
    }

    /// Install a freshly created `__cppgm_init` state into this unit's `OnceCell`.
    pub(super) fn install_init_state(
        &self,
        state: FunctionLoweringState<'u>,
    ) -> Result<FunctionLowering<'_, 'a, 'u>, BadAlloc> {
        let owned = Owned::try_new_with(|| Ok::<_, BadAlloc>(state))?;
        let installed = self.0.init_.get_or_init(|| owned);
        Ok(FunctionLowering {
            lowering_: self,
            program_: &self.0.persistent_.program_,
            state_: installed.get(),
        })
    }

    /// Persist `__cppgm_init` state back to `Persistent::init_state_` at unit end.
    #[inline(never)]
    pub(super) fn save_init_state(&mut self) {
        if let Some(mut owned) = self.0.init_.take() {
            let saved = owned.get_mut().take_init_state();
            *self.0.persistent_.init_state_.try_borrow_mut().must() = Some(saved);
        }
    }

    /// Take and drop `__cppgm_init` state after `finish_initializer()` reattaches its body.
    #[inline(never)]
    pub(super) fn take_and_reattach_init(&mut self) {
        if let Some(owned) = self.0.init_.take() {
            owned
                .get()
                .builder_
                .reattach_to_program(&self.0.persistent_.program_);
        }
    }
}

// Rust's associated error type is erased at the original borrowed virtual
// interface. Both existing DefinitionStream and ObjectBuilder remain usable;
// forwarding performs exactly one original demand and allocates no adapter.
pub trait LoweringDefinitionSink {
    fn append(
        &mut self,
        program: &mut Program,
        function: SymbolId,
    ) -> Result<(), super::allocation_cpp::Error>;
    fn reorder(&mut self, appends: &[u32]) -> Result<(), super::allocation_cpp::Error>;
    fn needs_boundaries(&self) -> bool;
    fn reads_jump_thunks(&self) -> bool;
}
impl<T> LoweringDefinitionSink for T
where
    T: DefinitionSink,
    T::Error: Into<super::allocation_cpp::Error>,
{
    fn append(
        &mut self,
        program: &mut Program,
        function: SymbolId,
    ) -> Result<(), super::allocation_cpp::Error> {
        DefinitionSink::append(self, program, function).map_err(Into::into)
    }
    fn reorder(&mut self, appends: &[u32]) -> Result<(), super::allocation_cpp::Error> {
        DefinitionSink::reorder(self, appends).map_err(Into::into)
    }
    fn needs_boundaries(&self) -> bool {
        DefinitionSink::needs_boundaries(self)
    }
    fn reads_jump_thunks(&self) -> bool {
        DefinitionSink::reads_jump_thunks(self)
    }
}

pub use program_handle::ProgramHandle;

#[path = "program_lowering/program_handle.rs"]
mod program_handle;
