//! Translation of dev/src/lower/function_lowering.h.
//! Original owner/nested declarations and inline bodies. Out-of-line bodies
//! remain in their frozen implementation mappings.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{BinaryExpr, ConditionalExpr, Expr};
use super::ast_statements_h::{Stmt, TryStmt};
use super::coroutine_frame_h::CoroutineBody;
use super::debug_info_h::DebugFailure;
use super::entity_records_h::{BaseClass, ClassEntity, DataMember, Entity, VariableEntity};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_records_h::FunctionEntity;
use super::lowir_builder_h::OwnedBodyBuilder;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{MemoryOrder, Type, TypeKind, ValueKind};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{Finalizer, ProgramHandle, RefVec, UnitLowering};
use super::semantic_types_h::Type as SemanticType;
use super::semantic_unit_h::ThrowSpecification;
use crate::compat::CppDefault;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::reentrant::{ScopedMutSlot, ScopedStackSlot, Slot};
use crate::compat::zeroed::Zeroed;
use std::cell::RefCell;
use std::convert::Infallible;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ops::Deref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RValue {
    pub value: Value,
    pub r#type: Type,
}
#[derive(Clone, Copy)]
pub(super) struct RuntimeArrayStride {
    pub(super) bound: *const Expr,
    pub(super) multiplier: u64,
}

#[derive(Clone, Copy)]
pub(super) struct AutoInitLocal<'u> {
    pub(super) r#type: &'u SemanticType,
    pub(super) storage: Value,
    pub(super) bytes: u64,
    pub(super) alignment: u64,
    pub(super) parent: u32,
    pub(super) last_descendant: u32,
}

#[derive(Clone, Copy)]
pub(super) struct AutoInitEdge {
    pub(super) instruction: InstId,
    pub(super) from: u32,
}

#[derive(Default)]
pub(super) struct AutoInitFlow<'u> {
    pub(super) edges: Vec<AutoInitEdge>,
    pub(super) labels: Vec<u32>,
    pub(super) locals: Vec<AutoInitLocal<'u>>,
}

impl CppDefault for RuntimeArrayStride {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct RuntimeArrayTypeHash;

impl FlatMapHash<*const SemanticType> for RuntimeArrayTypeHash {
    fn hash(&self, ty: &*const SemanticType) -> u64 {
        ty.addr() as u64
    }
}

impl CppDefault for RValue {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Place {
    pub storage: Value,
    pub is_volatile: bool,
    pub has_known: bool,
    pub known: RValue,
    pub is_atomic: bool,
    pub untyped: bool,
    pub byte_object: bool,
    pub bit_int_width: u8,
    pub bit_int_signed: bool,
}
impl CppDefault for Place {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self::ZEROED)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConversionContext {
    Operand,
    Additive,
    Comparison,
    Unary,
    Initialization,
    Argument,
    Return,
    Assignment,
    CompoundAssignment,
    Cast,
    MemberInitialization,
    BitFieldAssignment,
    ArrayElement,
    BesideSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Local {
    pub slot: SlotId,
    pub reference: bool,
    pub captured: bool,
    pub address: Value,
    pub depth: usize,
}
impl CppDefault for Local {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self {
            slot: 0,
            reference: false,
            captured: false,
            address: Value::ZEROED,
            depth: 0,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTargets {
    pub break_target: BlockId,
    pub continue_target: BlockId,
    pub cleanup_depth: usize,
    pub context_depth: usize,
}
impl CppDefault for JumpTargets {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cleanup<'u> {
    pub storage: Value,
    pub r#type: Option<&'u SemanticType>,
    pub variable: Option<GraphRef<'u, Entity>>,
    pub unwind: BlockId,
    pub shared_return: BlockId,
    pub conditional: BlockId,
    pub temporary: bool,
    pub guarded: bool,
    pub flag: SlotId,
    pub result: bool,
    pub saved_elements: u32,
    pub eh_marked: BlockId,
    pub eh_unmarked: BlockId,
    pub member: bool,
    pub counted: bool,
    pub deallocator: Option<&'u FunctionEntity>,
    pub aborts_guard: bool,
    pub eh_stack: u32,
    pub lexical: BlockId,
    pub lexical_stack: u32,
    pub branched: bool,
    pub made_at: Value,
    // A runtime array uses storage for the mark restored at scope exit.
    pub restores_stack: bool,
    pub scope_cleanup: bool,
}
impl<'u> Cleanup<'u> {
    #[inline(always)]
    pub(super) fn object_type(&self) -> &'u SemanticType {
        self.r#type.must()
    }
}

impl CppDefault for Cleanup<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementCount {
    pub slot: SlotId,
    pub made: u64,
    pub total: u64,
    pub rows: bool,
    pub row_slot: SlotId,
    pub repeated: bool,
}
impl Zeroed for ElementCount {
    const ZEROED: Self = Self {
        slot: 0,
        made: 0,
        total: 0,
        rows: false,
        row_slot: 0,
        repeated: false,
    };
}
impl CppDefault for ElementCount {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhContext<'u> {
    pub is_try: bool,
    pub catch_unwind_throws: bool,
    pub floor: usize,
    pub statement: Option<Node<'u, TryStmt>>,
    pub dispatch: BlockId,
    pub entry: BlockId,
    pub end: BlockId,
    pub chain: [BlockId; 2],
    pub landing: BlockId,
    pub stack: u32,
    pub chain_stack: u32,
    pub lexical: BlockId,
    pub lexical_stack: u32,
    pub chain_first: u32,
    pub chain_count: u32,
    pub unwinds: bool,
    pub end_throws: bool,
    pub return_exit: BlockId,
    pub key: *const c_void,
}
impl CppDefault for EhContext<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClauseSet<'u> {
    pub statement: Option<Node<'u, TryStmt>>,
}
impl CppDefault for ClauseSet<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChainAction {
    None,
    TryEntry,
    HandlerExit,
    Dispatch,
    LexicalHandlerExit,
    LexicalTryEntry,
    LexicalDispatch,
    BodyEntry,
    ReturnExit,
    ReturnObject,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMark {
    pub block: BlockId,
    pub after: InstId,
    pub declared: bool,
    pub depth: usize,
    pub regioned: bool,
}
impl CppDefault for CallMark {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTemporaries {
    pub root: bool,
    pub member_template: bool,
    pub throwing_destructor: bool,
}
impl CppDefault for CallTemporaries {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveNode<'u> {
    pub variable: &'u Entity,
    pub parent: u32,
}
impl CppDefault for LiveNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddressPathRoot {
    Storage,
    This,
    Value,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressPath {
    pub root: AddressPathRoot,
    pub base: Value,
    pub first_step: usize,
}
impl CppDefault for AddressPath {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PathStepKind {
    Field,
    Base,
    Element,
    ScaledElement,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PathStep {
    pub kind: PathStepKind,
    pub amount: u64,
    pub element: Type,
    pub size: u64,
    pub untyped: bool,
}
impl CppDefault for PathStep {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField<'u> {
    pub variable: Option<&'u VariableEntity>,
    pub unit_offset: u64,
    pub shift: u32,
    pub width: u32,
    pub is_signed: bool,
    pub unit_unsigned: bool,
    pub shared: bool,
    pub split: u32,
    pub declared: Type,
    pub unit: Type,
}
impl Zeroed for BitField<'_> {
    const ZEROED: Self = Self {
        variable: None,
        unit_offset: 0,
        shift: 0,
        width: 0,
        is_signed: false,
        unit_unsigned: false,
        shared: false,
        split: 0,
        declared: Type::ZEROED,
        unit: Type::ZEROED,
    };
}
impl CppDefault for BitField<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BitFieldUpdateKind {
    Assign,
    Compound,
    Increment,
    Capture,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldUpdate<'u> {
    pub kind: BitFieldUpdateKind,
    pub op: u32,
    pub decrement: bool,
    pub prefix: bool,
    pub source: Option<Node<'u, BinaryExpr>>,
    pub r#type: Option<&'u SemanticType>,
    pub operation: Option<&'u SemanticType>,
    pub evaluated: bool,
    pub right: RValue,
    pub location: u32,
}
impl Zeroed for BitFieldUpdate<'_> {
    const ZEROED: Self = Self {
        kind: BitFieldUpdateKind::Assign,
        op: 0,
        decrement: false,
        prefix: false,
        source: None,
        r#type: None,
        operation: None,
        evaluated: false,
        right: RValue::ZEROED,
        location: 0,
    };
}
impl CppDefault for BitFieldUpdate<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub struct AsmOutputCase<'u> {
    pub field: Option<BitField<'u>>,
    pub place: Place,
    pub r#type: Type,
}

pub struct AsmOutputCapture<'u> {
    pub pending: Vec<BitFieldUpdate<'u>>,
    pub cases: Vec<AsmOutputCase<'u>>,
    pub pointer_slot: Value,
    pub selector_slot: Value,
    pub result_slot: Value,
    pub empty: RValue,
    pub read: bool,
}

impl Default for AsmOutputCapture<'_> {
    fn default() -> Self {
        Self {
            cases: Vec::new(),
            pending: Vec::new(),
            pointer_slot: Value::none(),
            selector_slot: Value::none(),
            result_slot: Value::none(),
            empty: RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            },
            read: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchLabels<'u> {
    pub statement: Node<'u, Stmt>,
    pub block: BlockId,
}
impl CppDefault for SwitchLabels<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainTargets {
    pub right: BlockId,
    pub if_true: BlockId,
    pub if_false: BlockId,
}
impl CppDefault for ChainTargets {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Choice<'u> {
    pub expr: Node<'u, ConditionalExpr>,
    pub storage: Type,
    pub slot: Place,
    pub else_block: BlockId,
    pub end: BlockId,
    pub nested_then: bool,
    pub local: bool,
    pub unreachable_nested: bool,
}
impl CppDefault for Choice<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subobject<'u> {
    pub base: Option<&'u BaseClass>,
    pub member: Option<&'u DataMember>,
    pub element: i64,
    pub deallocation: bool,
}
impl Zeroed for Subobject<'_> {
    const ZEROED: Self = Self {
        base: None,
        member: None,
        element: 0,
        deallocation: false,
    };
}
impl CppDefault for Subobject<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBase<'u> {
    pub place: Place,
    pub member: Option<&'u DataMember>,
}
impl CppDefault for ArrayBase<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainBlock<'u> {
    pub block: BlockId,
    pub terminal: bool,
    pub unwinding: bool,
    pub catch_unwind_throws: bool,
    pub cleanup: Cleanup<'u>,
    pub tail: BlockId,
    pub below: BlockId,
    pub action: ChainAction,
    pub has_try: bool,
    pub pops: u32,
    pub statement: Option<Node<'u, TryStmt>>,
    pub chain_first: u32,
    pub chain_count: u32,
}
impl CppDefault for ChainBlock<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCleanup<'u> {
    pub block: BlockId,
    pub subobject: Subobject<'u>,
    pub tail: BlockId,
    pub entry: BlockId,
    pub contexts: usize,
}
impl CppDefault for DeferredCleanup<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitElement<'u> {
    pub expr: Option<Node<'u, Expr>>,
    pub r#type: &'u SemanticType,
    pub offset: u64,
    pub has_unit: bool,
    pub unit: u64,
}
impl CppDefault for InitElement<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoop {
    pub bits: Type,
    pub expected: SlotId,
    pub retry: BlockId,
    pub runtime: bool,
    pub object_address: Value,
    pub expected_address: Value,
    pub desired_address: Value,
}
impl CppDefault for AtomicLoop {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub(super) struct AtomicAccess {
    pub object: Value,
    pub expected: Value,
    pub desired: Value,
    pub result: Value,
    pub order: MemoryOrder,
    pub failure: MemoryOrder,
}
impl Default for AtomicAccess {
    fn default() -> Self {
        Self {
            object: Value::none(),
            expected: Value::none(),
            desired: Value::none(),
            result: Value::none(),
            order: MemoryOrder::SeqCst,
            failure: MemoryOrder::Relaxed,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructionAction<'u> {
    pub address: Value,
    pub r#type: &'u SemanticType,
    pub handler: BlockId,
    pub base: Option<&'u BaseClass>,
}
impl CppDefault for ConstructionAction<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChainKind {
    Unwind,
    Conditional,
    Return,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementScope {
    pub active: bool,
    pub first: usize,
    pub handlers: usize,
    pub full_expression: bool,
    pub construction: bool,
    pub region_open: bool,
    pub eager_pending: bool,
    pub nothrow_segment: bool,
    pub stale_region: bool,
    pub deferred_region: bool,
    pub region_segment: bool,
    pub hidden_eh: bool,
    pub segment_temporaries: bool,
    pub tracked: bool,
    pub share: bool,
}
impl CppDefault for ElementScope {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementKey {
    pub markers: u32,
    pub regions: u32,
    pub open: bool,
    pub cleanups: usize,
    pub contexts: usize,
    pub explicit_regions: u32,
}
impl CppDefault for ElementKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BaseAccess {
    Table,
    Complete,
    Nullable,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayNewShape<'u> {
    pub element: &'u SemanticType,
    pub count: Option<Node<'u, Expr>>,
    pub count_type: Option<&'u SemanticType>,
    pub per_element: u64,
    pub element_size: u64,
    pub stride: u64,
    pub cookie_bytes: u64,
    pub value: u64,
    pub listed: u64,
    pub largest: u64,
    pub cookie: bool,
    pub constant: bool,
}
impl CppDefault for ArrayNewShape<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FallbackPatch {
    pub zero: InstId,
    pub ret: InstId,
}
impl CppDefault for FallbackPatch {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrackedLifetimes {
    pub active: bool,
    pub made: bool,
    pub construction: bool,
    pub block: BlockId,
    pub after: InstId,
    pub first_reset: InstId,
    pub head: BlockId,
    pub floor: usize,
    pub markers: usize,
}
impl CppDefault for TrackedLifetimes {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HiddenBase {
    pub active: bool,
    pub vtt_index: u32,
    pub vtt_pushed: bool,
}
impl CppDefault for HiddenBase {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Default)]
pub struct StaticTemporaries {
    pub made: Vec<Finalizer>,
    pub reference: bool,
}
impl CppDefault for StaticTemporaries {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self::default())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticInitialization<'u> {
    pub variable: &'u VariableEntity,
    pub global: SymbolId,
    pub guard: SymbolId,
    pub location: u32,
    pub aborting: usize,
    pub guard_api: bool,
    pub capture_temporaries: bool,
}
impl CppDefault for StaticInitialization<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextReturns {
    pub variable: *const Entity,
    pub context: *const c_void,
    pub count: u32,
}
impl CppDefault for ContextReturns {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementHandler<'u> {
    pub cleanup: Cleanup<'u>,
    pub block: BlockId,
    pub shared: bool,
}
impl CppDefault for ElementHandler<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementSlot {
    pub slot: SlotId,
    pub r#type: Type,
}
impl CppDefault for ElementSlot {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateBlock {
    pub block: BlockId,
    pub selector: u32,
}
impl CppDefault for TerminateBlock {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhElement {
    pub object: usize,
    pub context: usize,
    pub key: i32,
}
impl CppDefault for EhElement {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainMemo {
    pub blocks: [BlockId; 2],
    pub stack: u32,
    pub lexical: BlockId,
    pub lexical_stack: u32,
}
impl CppDefault for ChainMemo {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct LanewiseCall<'u> {
    pub(super) operation: super::gnu_builtins_h::VectorLanewiseOp,
    pub(super) scalar: bool,
    pub(super) masked: bool,
    pub(super) result: &'u SemanticType,
    pub(super) count: u32,
    pub(super) types: [Option<&'u SemanticType>; 4],
    pub(super) addresses: [Value; 4],
    pub(super) values: [RValue; 4],
}
impl<'u> LanewiseCall<'u> {
    #[inline(always)]
    pub(super) fn lanes(&self) -> u64 {
        self.result.unqualified_type().bound
    }
    #[inline(always)]
    pub(super) fn lane(&self) -> &'u SemanticType {
        self.result.unqualified_type().element_type().must()
    }
}

#[derive(Clone, Copy)]
pub(super) enum ThrowScanItem<'u> {
    Expr(Option<Node<'u, Expr>>),
    ParameterMarker,
}

/// Safe `RefCell`-backed slot owning a detached `OwnedBodyBuilder`.
/// Every borrow uses `.try_borrow().must()` / `.try_borrow_mut().must()`
/// (no `#[track_caller]`).
#[repr(transparent)]
pub struct BodyBuilderSlot(RefCell<OwnedBodyBuilder>);

impl BodyBuilderSlot {
    #[inline]
    pub fn new(builder: OwnedBodyBuilder) -> Self {
        Self(RefCell::new(builder))
    }

    pub(super) fn take_builder(&mut self) -> OwnedBodyBuilder {
        std::mem::replace(self.0.get_mut(), OwnedBodyBuilder::empty())
    }

    #[inline]
    pub fn detail(&self) -> usize {
        self.0.try_borrow().must().detail()
    }

    #[inline]
    pub fn is_attached(&self) -> bool {
        self.0.try_borrow().must().is_attached()
    }

    #[inline(never)]
    pub fn reattach_to_program(&self, program: &ProgramHandle<'_>) {
        let mut builder = self.0.try_borrow_mut().must();
        if !builder.is_attached() {
            program.with_program_mut(|p| builder.reattach_to(p));
        }
    }

    #[inline(never)]
    pub fn detach_from_program(&self, program: &ProgramHandle<'_>) {
        let mut builder = self.0.try_borrow_mut().must();
        if builder.is_attached() {
            program.with_program_mut(|p| builder.detach_from(p));
        }
    }

    /// Temporarily attach this builder's `FunctionBody` back into `program`,
    /// drop both borrows so `f()` may freely borrow `program`, then detach the
    /// body back into this slot on normal return or unwind.
    pub fn with_attached_body<R>(&self, program: &ProgramHandle<'_>, f: impl FnOnce() -> R) -> R {
        let was_attached = self.is_attached();
        if !was_attached {
            self.reattach_to_program(program);
        }
        struct Detach<'a, 'b> {
            slot: &'a BodyBuilderSlot,
            program: &'a ProgramHandle<'b>,
            was_attached: bool,
        }
        impl Drop for Detach<'_, '_> {
            fn drop(&mut self) {
                if !self.was_attached {
                    self.slot.detach_from_program(self.program);
                }
            }
        }
        let _guard = Detach {
            slot: self,
            program,
            was_attached,
        };
        f()
    }

    #[inline]
    pub fn with_body<R>(&self, f: impl FnOnce(&FunctionBody) -> R) -> R {
        f(self.0.try_borrow().must().body_ref())
    }

    #[inline]
    pub fn with_body_mut<R>(&self, f: impl FnOnce(&mut FunctionBody) -> R) -> R {
        f(self.0.try_borrow_mut().must().body_mut())
    }

    #[inline]
    pub fn with_builder<R>(&self, f: impl FnOnce(&OwnedBodyBuilder) -> R) -> R {
        f(&self.0.try_borrow().must())
    }

    #[inline]
    pub fn with_builder_mut<R>(&self, f: impl FnOnce(&mut OwnedBodyBuilder) -> R) -> R {
        f(&mut self.0.try_borrow_mut().must())
    }

    #[inline]
    pub(super) fn tracked_storage_address(&self, address: Value) -> Value {
        let guard = self.0.try_borrow().must();
        let body = guard.body_ref();
        let def = body.temps[address.index as usize].def;
        if def == kNoId
            || body.instructions[def as usize].op != super::lowir_types_h::Opcode::Addr
            || !body.instructions[def as usize].ops[0].is(ValueKind::Slot)
        {
            return address;
        }
        body.instructions[def as usize].ops[0]
    }
    #[inline]
    pub(super) fn tracking_marker_target(&self, marker: InstId) -> Value {
        self.0.try_borrow().must().body_ref().instructions[marker as usize].ops[0]
    }
    #[inline]
    pub(super) fn set_tracking_marker_target(&self, marker: InstId, target: Value) {
        self.0.try_borrow_mut().must().body_mut().instructions[marker as usize].ops[0] = target;
    }
    #[inline]
    pub(super) fn tracking_layout_len(&self) -> usize {
        self.0.try_borrow().must().body_ref().layout.len()
    }
    #[inline]
    pub(super) fn tracking_layout_block(&self, index: usize) -> BlockId {
        self.0.try_borrow().must().body_ref().layout[index]
    }
    #[inline]
    pub(super) fn rotate_tracking_layout(&self, start: usize, prior_len: usize) {
        self.0.try_borrow_mut().must().body_mut().layout[start..].rotate_left(prior_len - start);
    }
    #[inline]
    pub fn literal_low(&self, index: usize) -> u64 {
        self.0.try_borrow().must().body_ref().literals[index].low
    }
    #[inline]
    pub fn set_literal_low(&self, index: usize, low: u64) {
        self.0.try_borrow_mut().must().body_mut().literals[index].low = low;
    }
    #[inline]
    pub fn parameter_count(&self) -> u32 {
        self.0.try_borrow().must().body_ref().parameter_count
    }
    #[inline]
    pub fn temp_type(&self, index: usize) -> Type {
        self.0.try_borrow().must().body_ref().temps[index].r#type
    }
    #[inline]
    pub fn slot_type(&self, index: usize) -> Type {
        self.0.try_borrow().must().body_ref().slots[index].r#type
    }
    #[inline]
    pub fn instructions_len(&self) -> usize {
        self.0.try_borrow().must().body_ref().instructions.len()
    }
    #[inline]
    pub fn instruction(&self, index: usize) -> Instruction {
        self.0.try_borrow().must().body_ref().instructions[index]
    }
    #[inline]
    pub fn set_instruction(&self, index: usize, inst: Instruction) {
        self.0.try_borrow_mut().must().body_mut().instructions[index] = inst;
    }
    #[inline]
    pub fn parameter(&self, index: u32) -> TempId {
        self.0.try_borrow().must().parameter(index)
    }
    #[inline(never)]
    pub fn place_block(&self, block: BlockId) -> Result<(), crate::compat::BadAlloc> {
        self.0.try_borrow_mut().must().place_block(block)
    }
    #[inline]
    pub fn set_insertion_block(&self, block: BlockId) {
        self.0.try_borrow_mut().must().set_insertion_block(block)
    }
    #[inline]
    pub fn insertion_block(&self) -> BlockId {
        self.0.try_borrow().must().insertion_block()
    }
    #[inline(never)]
    pub fn integer(&self, value: i64) -> Result<Value, crate::compat::BadAlloc> {
        self.0.try_borrow_mut().must().integer(value)
    }
    #[inline]
    pub fn last_instruction(&self, block: BlockId) -> InstId {
        self.0.try_borrow().must().last_instruction(block)
    }
    #[inline]
    pub fn set_current_location(&self, location: DebugLocation) {
        self.0
            .try_borrow_mut()
            .must()
            .set_current_location(location)
    }
    #[inline]
    pub fn current_location(&self) -> DebugLocation {
        self.0.try_borrow().must().current_location()
    }
    #[inline(never)]
    pub fn add_slot(
        &self,
        name: NameId,
        r#type: Type,
        kind: super::lowir_local_kinds_h::SlotKind,
        index: u16,
    ) -> Result<SlotId, crate::compat::BadAlloc> {
        self.0
            .try_borrow_mut()
            .must()
            .add_slot_direct(name, r#type, kind, index)
    }
    #[inline(never)]
    pub fn add_block(
        &self,
        name: NameId,
        kind: BlockKind,
    ) -> Result<BlockId, crate::compat::BadAlloc> {
        self.0.try_borrow_mut().must().add_block_direct(name, kind)
    }
    #[inline(never)]
    pub fn literal(
        &self,
        kind: ValueKind,
        float_kind: TypeKind,
        bits: Literal,
    ) -> Result<Value, crate::compat::BadAlloc> {
        self.0
            .try_borrow_mut()
            .must()
            .literal_direct(kind, float_kind, bits)
    }
    #[inline(never)]
    pub fn add_operands(&self, values: &[Value]) -> Result<u32, crate::compat::BadAlloc> {
        self.0.try_borrow_mut().must().add_operands_direct(values)
    }
    #[inline(never)]
    pub fn append(&self, inst: Instruction) -> Result<InstId, crate::compat::BadAlloc> {
        self.0.try_borrow_mut().must().append_direct(inst)
    }
    #[inline(never)]
    pub fn insert_after(
        &self,
        block_id: BlockId,
        after: InstId,
        inst: Instruction,
    ) -> Result<InstId, crate::compat::BadAlloc> {
        self.0
            .try_borrow_mut()
            .must()
            .insert_after_direct(block_id, after, inst)
    }
    #[inline(never)]
    pub fn append_value(
        &self,
        inst: Instruction,
        result_type: Type,
        name: NameId,
    ) -> Result<TempId, crate::compat::BadAlloc> {
        self.0
            .try_borrow_mut()
            .must()
            .append_value_direct(inst, result_type, name)
    }
    #[inline(never)]
    pub fn call(
        &self,
        result: Type,
        callee: Value,
        args: &[Value],
        signature: SignatureId,
        name: NameId,
        flags: u16,
    ) -> Result<TempId, crate::compat::BadAlloc> {
        self.0
            .try_borrow_mut()
            .must()
            .call_direct(result, callee, args, signature, name, flags)
    }
    #[inline(never)]
    pub fn finish(&self) {
        self.0.try_borrow_mut().must().finish_direct()
    }
}

/// `'u`-free snapshot of a `ChainBlock` that survives across units in
/// `__cppgm_init`. Only blocks with no dangling semantic-graph references
/// (`r#type`, `variable`, `deallocator`, `statement` all `None`) are valid
/// across unit boundaries (C++ would otherwise dereference freed unit storage).
#[derive(Clone, Copy)]
pub(super) struct InitLexicalBlock {
    pub(super) block: BlockId,
    pub(super) terminal: bool,
    pub(super) unwinding: bool,
    pub(super) catch_unwind_throws: bool,
    pub(super) cleanup_storage: Value,
    pub(super) cleanup_unwind: BlockId,
    pub(super) cleanup_shared_return: BlockId,
    pub(super) cleanup_conditional: BlockId,
    pub(super) cleanup_temporary: bool,
    pub(super) cleanup_guarded: bool,
    pub(super) cleanup_flag: SlotId,
    pub(super) cleanup_result: bool,
    pub(super) cleanup_saved_elements: u32,
    pub(super) cleanup_eh_marked: BlockId,
    pub(super) cleanup_eh_unmarked: BlockId,
    pub(super) cleanup_member: bool,
    pub(super) cleanup_counted: bool,
    pub(super) cleanup_aborts_guard: bool,
    pub(super) cleanup_eh_stack: u32,
    pub(super) cleanup_lexical: BlockId,
    pub(super) cleanup_lexical_stack: u32,
    pub(super) cleanup_branched: bool,
    pub(super) cleanup_made_at: Value,
    pub(super) cleanup_restores_stack: bool,
    pub(super) cleanup_scope_cleanup: bool,
    pub(super) tail: BlockId,
    pub(super) below: BlockId,
    pub(super) action: ChainAction,
    pub(super) pops: u32,
    pub(super) chain_first: u32,
    pub(super) chain_count: u32,
}

impl InitLexicalBlock {
    fn from_chain_block(src: ChainBlock<'_>) -> Self {
        assert!(
            src.cleanup.r#type.is_none()
                && src.cleanup.variable.is_none()
                && src.cleanup.deallocator.is_none()
                && !src.has_try
                && src.statement.is_none(),
            "cross-unit initializer lexical block retains unit semantic reference"
        );
        Self {
            block: src.block,
            terminal: src.terminal,
            unwinding: src.unwinding,
            catch_unwind_throws: src.catch_unwind_throws,
            cleanup_storage: src.cleanup.storage,
            cleanup_unwind: src.cleanup.unwind,
            cleanup_shared_return: src.cleanup.shared_return,
            cleanup_conditional: src.cleanup.conditional,
            cleanup_temporary: src.cleanup.temporary,
            cleanup_guarded: src.cleanup.guarded,
            cleanup_flag: src.cleanup.flag,
            cleanup_result: src.cleanup.result,
            cleanup_saved_elements: src.cleanup.saved_elements,
            cleanup_eh_marked: src.cleanup.eh_marked,
            cleanup_eh_unmarked: src.cleanup.eh_unmarked,
            cleanup_member: src.cleanup.member,
            cleanup_counted: src.cleanup.counted,
            cleanup_aborts_guard: src.cleanup.aborts_guard,
            cleanup_eh_stack: src.cleanup.eh_stack,
            cleanup_lexical: src.cleanup.lexical,
            cleanup_lexical_stack: src.cleanup.lexical_stack,
            cleanup_branched: src.cleanup.branched,
            cleanup_made_at: src.cleanup.made_at,
            cleanup_restores_stack: src.cleanup.restores_stack,
            cleanup_scope_cleanup: src.cleanup.scope_cleanup,
            tail: src.tail,
            below: src.below,
            action: src.action,
            pops: src.pops,
            chain_first: src.chain_first,
            chain_count: src.chain_count,
        }
    }

    fn into_chain_block<'u>(self) -> ChainBlock<'u> {
        ChainBlock {
            block: self.block,
            terminal: self.terminal,
            unwinding: self.unwinding,
            catch_unwind_throws: self.catch_unwind_throws,
            cleanup: Cleanup {
                storage: self.cleanup_storage,
                r#type: None,
                variable: None,
                unwind: self.cleanup_unwind,
                shared_return: self.cleanup_shared_return,
                conditional: self.cleanup_conditional,
                temporary: self.cleanup_temporary,
                guarded: self.cleanup_guarded,
                flag: self.cleanup_flag,
                result: self.cleanup_result,
                saved_elements: self.cleanup_saved_elements,
                eh_marked: self.cleanup_eh_marked,
                eh_unmarked: self.cleanup_eh_unmarked,
                member: self.cleanup_member,
                counted: self.cleanup_counted,
                deallocator: None,
                aborts_guard: self.cleanup_aborts_guard,
                eh_stack: self.cleanup_eh_stack,
                lexical: self.cleanup_lexical,
                lexical_stack: self.cleanup_lexical_stack,
                branched: self.cleanup_branched,
                made_at: self.cleanup_made_at,
                restores_stack: self.cleanup_restores_stack,
                scope_cleanup: self.cleanup_scope_cleanup,
            },
            tail: self.tail,
            below: self.below,
            action: self.action,
            has_try: false,
            pops: self.pops,
            statement: None,
            chain_first: self.chain_first,
            chain_count: self.chain_count,
        }
    }
}

/// Persistent `'u`-free state of `__cppgm_init` retained on `Persistent<'a>`
/// between `lower_unit` calls and into `ProgramLowering::finish()`.
pub(super) struct InitLoweringState {
    pub(super) builder: OwnedBodyBuilder,
    pub(super) terminated: bool,
    pub(super) slot_scope: u32,
    pub(super) debug_function: SymbolId,
    pub(super) debug: bool,
    pub(super) debug_scope: u32,
    pub(super) c_float_settings: u8,
    pub(super) result_type: Type,
    pub(super) pending_terminates: Vec<TerminateBlock>,
    pub(super) terminate_landing: BlockId,
    pub(super) lexical_terminate: BlockId,
    pub(super) lexical_body: BlockId,
    pub(super) lexical_resume: BlockId,
    pub(super) lexical_resume_stack: u32,
    pub(super) eh_stack_count: u32,
    pub(super) eh_resume_block: BlockId,
    pub(super) eh_resume_stack: u32,
    pub(super) folded_targets: Vec<BlockId>,
    pub(super) untyped_addresses: Vec<u8>,
    pub(super) selector_count: u32,
    pub(super) lexical_dispatch: Vec<BlockId>,
    pub(super) landing_dispatch: Vec<BlockId>,
    pub(super) local_static_ordinal: u32,
    pub(super) exception_slot: SlotId,
    pub(super) rethrow_handlers: bool,
    pub(super) terminate_wrapped: bool,
    pub(super) handler_selectors: PointerMap,
    pub(super) return_slot: SlotId,
    pub(super) return_terminal: BlockId,
    pub(super) resume_block: BlockId,
    pub(super) lexical_pending: Vec<InitLexicalBlock>,
}

/// All per-function lowering state, with NO reference back to `UnitLowering` or
/// `ProgramLowering`. Hosted either on the stack inside `FunctionLoweringScope`
/// or inside `ActiveUnit::init_` (`OnceCell<Owned<FunctionLoweringState<'u>>>`).
/// Physical reversal preserves C++ implicit member destruction order.
pub struct FunctionLoweringState<'u> {
    pub(super) clause_chains_: Slot<Vec<ClauseSet<'u>>>,
    pub(super) landing_dispatch_: Slot<Vec<BlockId>>,
    pub(super) rethrow_handlers_: Slot<bool>,
    pub(super) selector_count_: Slot<u32>,
    pub(super) handler_selectors_: Slot<PointerMap>,
    pub(super) chain_memo_marks_: Slot<Vec<usize>>,
    pub(super) chain_memos_: Slot<Vec<ChainMemo>>,
    pub(super) lexical_body_: Slot<BlockId>,
    pub(super) lexical_resume_stack_: Slot<u32>,
    pub(super) lexical_resume_: Slot<BlockId>,
    pub(super) eh_resume_stack_: Slot<u32>,
    pub(super) eh_resume_block_: Slot<BlockId>,
    pub(super) eh_stack_count_: Slot<u32>,
    pub(super) eh_elements_: Slot<Vec<EhElement>>,
    pub(super) innermost_try_: Slot<usize>,
    pub(super) eh_contexts_: Slot<Vec<EhContext<'u>>>,
    pub(super) subobjects_: Slot<Vec<Subobject<'u>>>,
    pub(super) forced_temporaries_: Slot<bool>,
    pub(super) returning_result_: Slot<bool>,
    pub(super) returned_result_: Slot<Cleanup<'u>>,
    pub(super) unexpected_specification_: Slot<Option<ThrowSpecification<'u>>>,
    pub(super) guard_returns_: Slot<bool>,
    pub(super) exception_slot_: Slot<SlotId>,
    pub(super) terminate_landing_: Slot<BlockId>,
    pub(super) destructor_progress_: Slot<SlotId>,
    pub(super) destructor_cleanup_: Slot<BlockId>,
    pub(super) destructor_epilogue_: Slot<BlockId>,
    pub(super) destructor_region_: Slot<bool>,
    pub(super) lexical_terminate_: Slot<BlockId>,
    pub(super) pending_terminates_: Slot<Vec<TerminateBlock>>,
    pub(super) deferred_: Slot<Vec<DeferredCleanup<'u>>>,
    pub(super) constructor_cleanup_: Slot<BlockId>,
    pub(super) constructor_region_: Slot<bool>,
    pub(super) deleting_: bool,
    pub(super) base_entry_: bool,
    pub(super) segment_after_: Slot<InstId>,
    pub(super) segment_block_: Slot<BlockId>,
    pub(super) eager_pending_: Slot<bool>,
    pub(super) markers_: Slot<u32>,
    pub(super) element_key_: Slot<ElementKey>,
    pub(super) element_slots_made_: Slot<Vec<ElementSlot>>,
    pub(super) element_slots_: Slot<Vec<ElementSlot>>,
    pub(super) element_shared_: Slot<Vec<ElementHandler<'u>>>,
    pub(super) element_sharing_: Slot<bool>,
    pub(super) element_scratch_: Slot<Vec<ElementHandler<'u>>>,
    pub(super) element_handlers_: Slot<Vec<ElementHandler<'u>>>,
    pub(super) element_scopes_: Slot<u32>,
    pub(super) explicit_regions_: Slot<u32>,
    pub(super) reopened_choices_: Slot<u32>,
    pub(super) split_block_: Slot<BlockId>,
    pub(super) clean_arguments_: Slot<PointerMap>,
    pub(super) clean_scratch_: Slot<Vec<Node<'u, Expr>>>,
    pub(super) record_clean_: Slot<bool>,
    pub(super) eager_call_: Slot<bool>,
    pub(super) stale_region_: Slot<bool>,
    pub(super) declared_construction_: Slot<bool>,
    pub(super) declaring_: Slot<bool>,
    pub(super) deferred_region_: Slot<bool>,
    pub(super) hidden_eh_: Slot<bool>,
    pub(super) hidden_context_: Slot<bool>,
    pub(super) segment_temporaries_: Slot<bool>,
    pub(super) segment_floor_: Slot<usize>,
    pub(super) nothrow_segment_: Slot<bool>,
    pub(super) full_expression_: Slot<bool>,
    pub(super) construction_depth_: Slot<usize>,
    pub(super) construction_after_: Slot<InstId>,
    pub(super) construction_block_: Slot<BlockId>,
    pub(super) construction_: Slot<bool>,
    pub(super) region_segment_: Slot<bool>,
    pub(super) region_open_: Slot<bool>,
    pub(super) late_blocks_: Slot<Vec<ChainBlock<'u>>>,
    pub(super) conditional_resume_: Slot<BlockId>,
    pub(super) virtual_tracked_: Slot<Vec<u8>>,
    pub(super) virtual_copies_: Slot<Vec<u32>>,
    pub(super) chain_spare_: Slot<Vec<ChainBlock<'u>>>,
    pub(super) chain_blocks_: Slot<Vec<ChainBlock<'u>>>,
    pub(super) call_marks_: Slot<Vec<CallMark>>,
    pub(super) throw_scan_: Slot<Vec<ThrowScanItem<'u>>>,
    pub(super) live_nodes_: Slot<Vec<LiveNode<'u>>>,
    pub(super) scan_floor_: Slot<u32>,
    pub(super) label_floors_: Slot<PointerMap>,
    pub(super) body_scanned_: Slot<bool>,
    pub(super) scan_context_: Slot<*const c_void>,
    pub(super) context_returns_: Slot<Vec<ContextReturns>>,
    pub(super) scan_contexts_: Slot<u32>,
    pub(super) label_contexts_: Slot<PointerMap>,
    pub(super) label_live_: Slot<PointerMap>,
    pub(super) return_counts_: Slot<PointerMap>,
    pub(super) return_slot_: Slot<SlotId>,
    pub(super) return_terminal_: Slot<BlockId>,
    pub(super) resume_block_: Slot<BlockId>,
    pub(super) choices_: Slot<Vec<Choice<'u>>>,
    pub(super) targets_: Slot<Vec<ChainTargets>>,
    pub(super) spine_: Slot<Vec<Node<'u, BinaryExpr>>>,
    pub(super) variadic_facts_: Slot<Vec<(usize, u32)>>,
    pub(super) arguments_: RefVec<Value>,
    pub(super) scratch_: RefVec<Value>,
    pub(super) auto_init_current_: Slot<u32>,
    pub(super) auto_init_flow_: RefCell<NullableOwned<AutoInitFlow<'u>>>,
    pub(super) labels_: Slot<PointerMap>,
    pub(super) label_memo_: Slot<PointerMap>,
    pub(super) switch_blocks_: Slot<PointerMap>,
    pub(super) switch_first_: Slot<usize>,
    pub(super) switch_labels_: Slot<Vec<SwitchLabels<'u>>>,
    pub(super) parameter_slots_: Slot<Vec<SlotId>>,
    pub(super) element_values_: Slot<Vec<Value>>,
    pub(super) member_scratch_: Slot<Vec<&'u DataMember>>,
    pub(super) bit_limit_: Slot<u64>,
    pub(super) bit_high_: Slot<u64>,
    pub(super) bit_unit_: Slot<u64>,
    pub(super) path_steps_: Slot<Vec<PathStep>>,
    pub(super) cleanups_: Slot<Vec<Cleanup<'u>>>,
    pub(super) jumps_: Slot<Vec<JumpTargets>>,
    pub(super) locals_: Slot<Vec<Local>>,
    pub(super) local_index_: Slot<PointerMap>,
    pub(super) unreachable_storage_: Slot<bool>,
    pub(super) conditional_slot_: Slot<Value>,
    pub(super) aggregate_extension_: Slot<Option<GraphRef<'u, Entity>>>,
    pub(super) scope_extension_: Slot<Option<GraphRef<'u, Entity>>>,
    pub(super) persistent_path_: Slot<Vec<Node<'u, Expr>>>,
    pub(super) static_temporaries_: ScopedStackSlot<StaticTemporaries>,
    pub(super) local_static_ordinal_: Slot<u32>,
    pub(super) static_local_: Slot<bool>,
    pub(super) static_initializer_: Slot<bool>,
    pub(super) counted_item_: Slot<bool>,
    pub(super) element_count_: ScopedMutSlot<ElementCount>,
    pub(super) member_regions_: Slot<bool>,
    pub(super) completed_landing_: Slot<bool>,
    pub(super) completion_address_: Slot<Value>,
    pub(super) reopened_construction_: Slot<bool>,
    pub(super) region_entry_: Slot<BlockId>,
    pub(super) aggregate_serial_: Slot<u32>,
    pub(super) open_serial_: Slot<u32>,
    pub(super) region_depth_: Slot<usize>,
    pub(super) member_landing_: Slot<bool>,
    pub(super) destroying_: Slot<bool>,
    pub(super) aggregate_members_: Slot<usize>,
    pub(super) static_object_: Slot<bool>,
    pub(super) terminated_: Slot<bool>,
    pub(super) is_main_: bool,
    pub(super) slot_scope_: u32,
    pub(super) result_type_: Type,
    pub(super) call_object_class_: Slot<Option<&'u ClassEntity>>,
    pub(super) virtual_inits_: Slot<Vec<u32>>,
    pub(super) virtual_order_: Slot<Vec<&'u BaseClass>>,
    pub(super) this_values_: Slot<Vec<Value>>,
    pub(super) tables_pending_: Slot<bool>,
    pub(super) hidden_base_: Slot<HiddenBase>,
    pub(super) vtt_rows_: Slot<Vec<(&'u ClassEntity, RValue)>>,
    pub(super) vtt_table_: Slot<RValue>,
    pub(super) vtt_table_block_: Slot<BlockId>,
    pub(super) vtt_param_: Slot<Value>,
    pub(super) untyped_addresses_: Slot<Vec<u8>>,
    pub(super) debug_scope_: Slot<u32>,
    pub(super) debug_function_: SymbolId,
    pub(super) debug_: bool,
    pub(super) c_float_settings_: Slot<u8>,
    pub(super) builder_: BodyBuilderSlot,
    pub(super) guard_after_: Slot<InstId>,
    pub(super) guard_block_: Slot<BlockId>,
    pub(super) unreachable_operands_: Slot<u32>,
    pub(super) tracked_markers_: Slot<Vec<InstId>>,
    pub(super) result_root_: Slot<Option<&'u ClassEntity>>,
    pub(super) tracked_: Slot<TrackedLifetimes>,
    pub(super) guarded_branches_: Slot<u32>,
    pub(super) guard_scopes_: Slot<u32>,
    pub(super) choice_root_: Slot<Option<Node<'u, Expr>>>,
    pub(super) regions_opened_: Slot<u32>,
    pub(super) source_site_: Slot<u32>,
    pub(super) zero_data_only_: Slot<bool>,
    pub(super) overlapping_empty_: Slot<bool>,
    pub(super) passing_empty_: Slot<bool>,
    pub(super) returned_local_: Slot<Option<GraphRef<'u, Entity>>>,
    pub(super) result_destination_: Slot<Value>,
    pub(super) initializer_object_: Slot<Value>,
    pub(super) initializer_class_: Slot<Option<&'u ClassEntity>>,
    pub(super) closure_this_class_: Slot<Option<&'u ClassEntity>>,
    pub(super) closure_this_offset_: Slot<u64>,
    pub(super) closure_this_copied_: Slot<bool>,
    pub(super) closure_this_: Slot<bool>,
    pub(super) this_slot_: Slot<SlotId>,
    pub(super) coroutine_final_suspend_: Slot<BlockId>,
    pub(super) coroutine_body_: ScopedStackSlot<CoroutineBody>,
    pub(super) function_: Slot<Option<&'u FunctionEntity>>,
    pub(super) fallback_patches_: Slot<Vec<FallbackPatch>>,
    pub(super) runtime_strides_:
        Slot<FlatMap<*const SemanticType, RuntimeArrayStride, RuntimeArrayTypeHash>>,
    pub(super) replayed_type_bounds_: Slot<PointerMap>,
    // Bound-expression identity to the slot holding its byte extent.
    pub(super) runtime_sizes_: Slot<PointerMap>,
    pub(super) compound_slots_: Slot<PointerMap>,
    pub(super) terminate_wrapped_: Slot<bool>,
    pub(super) body_terminal_stack_: Slot<u32>,
    pub(super) body_terminal_target_: Slot<BlockId>,
    pub(super) body_terminals_: Slot<[BlockId; 2]>,
    pub(super) body_depth_: Slot<usize>,
    pub(super) constructor_entry_: Slot<BlockId>,
    pub(super) body_entry_: Slot<BlockId>,
    pub(super) declared_start_after_: Slot<InstId>,
    pub(super) declared_start_block_: Slot<BlockId>,
    pub(super) extension_root_: Slot<Option<Node<'u, Expr>>>,
    pub(super) body_target_: Slot<BlockId>,
    pub(super) body_detached_: Slot<bool>,
    pub(super) lexical_placing_: Slot<bool>,
    pub(super) lexical_dispatch_: Slot<Vec<BlockId>>,
    pub(super) lexical_pending_: Slot<Vec<ChainBlock<'u>>>,
    pub(super) temporaries_made_: Slot<u32>,
    pub(super) result_here_: Slot<bool>,
    pub(super) defer_landings_: Slot<bool>,
    pub(super) region_end_kind_: Slot<BlockKind>,
    pub(super) dropped_chains_: Slot<usize>,
    pub(super) speculated_target_: Slot<Value>,
    pub(super) speculated_callee_: Slot<Value>,
    pub(super) folded_targets_: Slot<Vec<BlockId>>,
    pub(super) copied_address_: Slot<Value>,
    pub(super) construction_pending_: Slot<Vec<usize>>,
    pub(super) construction_resume_: Slot<BlockId>,
    pub(super) construction_actions_: Slot<Vec<ConstructionAction<'u>>>,
    pub(super) construction_chain_: Slot<bool>,
}

impl ElementKey {
    const EMPTY: Self = ElementKey {
        markers: 0,
        regions: 0,
        open: false,
        cleanups: 0,
        contexts: 0,
        explicit_regions: 0,
    };
}
impl TrackedLifetimes {
    fn inactive(position: u32) -> Self {
        TrackedLifetimes {
            active: false,
            made: false,
            construction: false,
            block: position,
            after: position,
            first_reset: position,
            head: position,
            floor: 0,
            markers: 0,
        }
    }
}
impl<'u> FunctionLoweringState<'u> {
    #[inline(never)]
    pub(super) fn take_init_state(&mut self) -> InitLoweringState {
        let lexical_pending = std::mem::take(self.lexical_pending_.get_mut())
            .into_iter()
            .map(InitLexicalBlock::from_chain_block)
            .collect();
        InitLoweringState {
            builder: self.builder_.take_builder(),
            terminated: self.terminated_.get(),
            slot_scope: self.slot_scope_,
            debug_function: self.debug_function_,
            debug: self.debug_,
            debug_scope: self.debug_scope_.get(),
            c_float_settings: self.c_float_settings_.get(),
            result_type: self.result_type_,
            pending_terminates: std::mem::take(self.pending_terminates_.get_mut()),
            terminate_landing: self.terminate_landing_.get(),
            lexical_terminate: self.lexical_terminate_.get(),
            lexical_body: self.lexical_body_.get(),
            lexical_resume: self.lexical_resume_.get(),
            lexical_resume_stack: self.lexical_resume_stack_.get(),
            eh_stack_count: self.eh_stack_count_.get(),
            eh_resume_block: self.eh_resume_block_.get(),
            eh_resume_stack: self.eh_resume_stack_.get(),
            folded_targets: std::mem::take(self.folded_targets_.get_mut()),
            untyped_addresses: std::mem::take(self.untyped_addresses_.get_mut()),
            selector_count: self.selector_count_.get(),
            lexical_dispatch: std::mem::take(self.lexical_dispatch_.get_mut()),
            landing_dispatch: std::mem::take(self.landing_dispatch_.get_mut()),
            local_static_ordinal: self.local_static_ordinal_.get(),
            exception_slot: self.exception_slot_.get(),
            rethrow_handlers: self.rethrow_handlers_.get(),
            terminate_wrapped: self.terminate_wrapped_.get(),
            handler_selectors: std::mem::replace(
                self.handler_selectors_.get_mut(),
                PointerMap::new(),
            ),
            return_slot: self.return_slot_.get(),
            return_terminal: self.return_terminal_.get(),
            resume_block: self.resume_block_.get(),
            lexical_pending,
        }
    }

    #[inline(never)]
    pub(super) fn from_init_state(init: InitLoweringState) -> Self {
        Self::from_initial_values(init, None, false, None)
    }
    pub(super) fn from_initial_values(
        init: InitLoweringState,
        variant: Option<super::program_lowering_h::EntryVariant>,
        is_main: bool,
        function: Option<&'u FunctionEntity>,
    ) -> Self {
        use super::program_lowering_h::EntryVariant;
        let lexical_pending = init
            .lexical_pending
            .into_iter()
            .map(InitLexicalBlock::into_chain_block)
            .collect();
        Self {
            clause_chains_: Slot::new(Vec::new()),
            landing_dispatch_: Slot::new(init.landing_dispatch),
            rethrow_handlers_: Slot::new(init.rethrow_handlers),
            selector_count_: Slot::new(init.selector_count),
            handler_selectors_: Slot::new(init.handler_selectors),
            chain_memo_marks_: Slot::new(Vec::new()),
            chain_memos_: Slot::new(Vec::new()),
            lexical_body_: Slot::new(init.lexical_body),
            lexical_resume_stack_: Slot::new(init.lexical_resume_stack),
            lexical_resume_: Slot::new(init.lexical_resume),
            eh_resume_stack_: Slot::new(init.eh_resume_stack),
            eh_resume_block_: Slot::new(init.eh_resume_block),
            eh_stack_count_: Slot::new(init.eh_stack_count),
            eh_elements_: Slot::new(Vec::new()),
            innermost_try_: Slot::new(usize::MAX),
            eh_contexts_: Slot::new(Vec::new()),
            subobjects_: Slot::new(Vec::new()),
            forced_temporaries_: Slot::new(false),
            returning_result_: Slot::new(false),
            returned_result_: Slot::new(Cleanup::ZEROED),
            unexpected_specification_: Slot::new(None),
            guard_returns_: Slot::new(variant.is_some()),
            exception_slot_: Slot::new(init.exception_slot),
            terminate_landing_: Slot::new(init.terminate_landing),
            destructor_progress_: Slot::new(kNoId),
            destructor_cleanup_: Slot::new(kNoId),
            destructor_epilogue_: Slot::new(kNoId),
            destructor_region_: Slot::new(false),
            lexical_terminate_: Slot::new(init.lexical_terminate),
            pending_terminates_: Slot::new(init.pending_terminates),
            deferred_: Slot::new(Vec::new()),
            constructor_cleanup_: Slot::new(kNoId),
            constructor_region_: Slot::new(false),
            deleting_: variant == Some(EntryVariant::Deleting),
            base_entry_: variant == Some(EntryVariant::Base),
            segment_after_: Slot::new(kNoId),
            segment_block_: Slot::new(kNoId),
            eager_pending_: Slot::new(false),
            markers_: Slot::new(0),
            element_key_: Slot::new(ElementKey::EMPTY),
            element_slots_made_: Slot::new(Vec::new()),
            element_slots_: Slot::new(Vec::new()),
            element_shared_: Slot::new(Vec::new()),
            element_sharing_: Slot::new(false),
            element_scratch_: Slot::new(Vec::new()),
            element_handlers_: Slot::new(Vec::new()),
            element_scopes_: Slot::new(0),
            explicit_regions_: Slot::new(0),
            reopened_choices_: Slot::new(0),
            split_block_: Slot::new(kNoId),
            clean_arguments_: Slot::new(PointerMap::new()),
            clean_scratch_: Slot::new(Vec::new()),
            record_clean_: Slot::new(false),
            eager_call_: Slot::new(false),
            stale_region_: Slot::new(false),
            declared_construction_: Slot::new(false),
            declaring_: Slot::new(false),
            deferred_region_: Slot::new(false),
            hidden_eh_: Slot::new(false),
            hidden_context_: Slot::new(false),
            segment_temporaries_: Slot::new(false),
            segment_floor_: Slot::new(0),
            nothrow_segment_: Slot::new(false),
            full_expression_: Slot::new(false),
            construction_depth_: Slot::new(0),
            construction_after_: Slot::new(kNoId),
            construction_block_: Slot::new(kNoId),
            construction_: Slot::new(false),
            region_segment_: Slot::new(false),
            region_open_: Slot::new(false),
            late_blocks_: Slot::new(Vec::new()),
            conditional_resume_: Slot::new(kNoId),
            virtual_tracked_: Slot::new(Vec::new()),
            virtual_copies_: Slot::new(Vec::new()),
            chain_spare_: Slot::new(Vec::new()),
            chain_blocks_: Slot::new(Vec::new()),
            call_marks_: Slot::new(Vec::new()),
            throw_scan_: Slot::new(Vec::new()),
            live_nodes_: Slot::new(Vec::new()),
            scan_floor_: Slot::new(0),
            label_floors_: Slot::new(PointerMap::new()),
            body_scanned_: Slot::new(false),
            scan_context_: Slot::new(std::ptr::null()),
            context_returns_: Slot::new(Vec::new()),
            scan_contexts_: Slot::new(0),
            label_contexts_: Slot::new(PointerMap::new()),
            label_live_: Slot::new(PointerMap::new()),
            return_counts_: Slot::new(PointerMap::new()),
            return_slot_: Slot::new(init.return_slot),
            return_terminal_: Slot::new(init.return_terminal),
            resume_block_: Slot::new(init.resume_block),
            choices_: Slot::new(Vec::new()),
            targets_: Slot::new(Vec::new()),
            spine_: Slot::new(Vec::new()),
            variadic_facts_: Slot::new(Vec::new()),
            arguments_: RefVec::new(Vec::new()),
            scratch_: RefVec::new(Vec::new()),
            auto_init_current_: Slot::new(0),
            auto_init_flow_: RefCell::new(NullableOwned::default()),
            labels_: Slot::new(PointerMap::new()),
            label_memo_: Slot::new(PointerMap::new()),
            switch_blocks_: Slot::new(PointerMap::new()),
            switch_first_: Slot::new(0),
            switch_labels_: Slot::new(Vec::new()),
            parameter_slots_: Slot::new(Vec::new()),
            element_values_: Slot::new(Vec::new()),
            member_scratch_: Slot::new(Vec::new()),
            bit_limit_: Slot::new(if variant.is_some() { u64::MAX } else { 0 }),
            bit_high_: Slot::new(0),
            bit_unit_: Slot::new(0),
            path_steps_: Slot::new(Vec::new()),
            cleanups_: Slot::new(Vec::new()),
            jumps_: Slot::new(Vec::new()),
            locals_: Slot::new(Vec::new()),
            local_index_: Slot::new(PointerMap::new()),
            unreachable_storage_: Slot::new(false),
            conditional_slot_: Slot::new(Value::none()),
            aggregate_extension_: Slot::new(None),
            scope_extension_: Slot::new(None),
            persistent_path_: Slot::new(Vec::new()),
            static_temporaries_: ScopedStackSlot::new(),
            local_static_ordinal_: Slot::new(init.local_static_ordinal),
            static_local_: Slot::new(false),
            static_initializer_: Slot::new(false),
            counted_item_: Slot::new(false),
            element_count_: ScopedMutSlot::new(),
            member_regions_: Slot::new(false),
            completed_landing_: Slot::new(false),
            completion_address_: Slot::new(Value::none()),
            reopened_construction_: Slot::new(false),
            region_entry_: Slot::new(kNoId),
            aggregate_serial_: Slot::new(0),
            open_serial_: Slot::new(0),
            region_depth_: Slot::new(0),
            member_landing_: Slot::new(false),
            destroying_: Slot::new(false),
            aggregate_members_: Slot::new(usize::MAX),
            static_object_: Slot::new(false),
            terminated_: Slot::new(init.terminated),
            is_main_: is_main,
            slot_scope_: init.slot_scope,
            result_type_: init.result_type,
            call_object_class_: Slot::new(None),
            virtual_inits_: Slot::new(Vec::new()),
            virtual_order_: Slot::new(Vec::new()),
            this_values_: Slot::new(Vec::new()),
            tables_pending_: Slot::new(false),
            hidden_base_: Slot::new(HiddenBase {
                active: false,
                vtt_index: 0,
                vtt_pushed: false,
            }),
            vtt_rows_: Slot::new(Vec::new()),
            vtt_table_: Slot::new(RValue::ZEROED),
            vtt_table_block_: Slot::new(kNoId),
            vtt_param_: Slot::new(Value::none()),
            untyped_addresses_: Slot::new(init.untyped_addresses),
            debug_scope_: Slot::new(init.debug_scope),
            debug_function_: init.debug_function,
            debug_: init.debug,
            c_float_settings_: Slot::new(init.c_float_settings),
            builder_: BodyBuilderSlot::new(init.builder),
            guard_after_: Slot::new(kNoId),
            guard_block_: Slot::new(kNoId),
            unreachable_operands_: Slot::new(0),
            tracked_markers_: Slot::new(Vec::new()),
            result_root_: Slot::new(None),
            tracked_: Slot::new(TrackedLifetimes::inactive(if variant.is_some() {
                0
            } else {
                kNoId
            })),
            guarded_branches_: Slot::new(0),
            guard_scopes_: Slot::new(0),
            choice_root_: Slot::new(None),
            regions_opened_: Slot::new(0),
            source_site_: Slot::new(FunctionLowering::<'_, '_, '_>::kNoSourceSite),
            zero_data_only_: Slot::new(false),
            overlapping_empty_: Slot::new(false),
            passing_empty_: Slot::new(false),
            returned_local_: Slot::new(None),
            result_destination_: Slot::new(Value::none()),
            initializer_object_: Slot::new(Value::none()),
            initializer_class_: Slot::new(None),
            closure_this_class_: Slot::new(None),
            closure_this_offset_: Slot::new(0),
            closure_this_copied_: Slot::new(false),
            closure_this_: Slot::new(false),
            this_slot_: Slot::new(kNoId),
            coroutine_final_suspend_: Slot::new(kNoId),
            coroutine_body_: ScopedStackSlot::new(),
            function_: Slot::new(function),
            fallback_patches_: Slot::new(Vec::new()),
            runtime_strides_: Slot::new(FlatMap::new()),
            replayed_type_bounds_: Slot::new(PointerMap::new()),
            runtime_sizes_: Slot::new(PointerMap::new()),
            compound_slots_: Slot::new(PointerMap::new()),
            terminate_wrapped_: Slot::new(init.terminate_wrapped),
            body_terminal_stack_: Slot::new(0),
            body_terminal_target_: Slot::new(kNoId),
            body_terminals_: Slot::new([kNoId; 2]),
            body_depth_: Slot::new(0),
            constructor_entry_: Slot::new(kNoId),
            body_entry_: Slot::new(kNoId),
            declared_start_after_: Slot::new(kNoId),
            declared_start_block_: Slot::new(kNoId),
            extension_root_: Slot::new(None),
            body_target_: Slot::new(kNoId),
            body_detached_: Slot::new(false),
            lexical_placing_: Slot::new(false),
            lexical_dispatch_: Slot::new(init.lexical_dispatch),
            lexical_pending_: Slot::new(lexical_pending),
            temporaries_made_: Slot::new(0),
            result_here_: Slot::new(false),
            defer_landings_: Slot::new(false),
            region_end_kind_: Slot::new(BlockKind::CallUnwindEnd),
            dropped_chains_: Slot::new(0),
            speculated_target_: Slot::new(Value::none()),
            speculated_callee_: Slot::new(Value::none()),
            folded_targets_: Slot::new(init.folded_targets),
            copied_address_: Slot::new(Value::none()),
            construction_pending_: Slot::new(Vec::new()),
            construction_resume_: Slot::new(kNoId),
            construction_actions_: Slot::new(Vec::new()),
            construction_chain_: Slot::new(false),
        }
    }
}

/// Non-cyclic, `Copy` handle pairing `&UnitLowering`, `&ProgramHandle`, and
/// `&FunctionLoweringState<'u>`. Demangles to `<...::FunctionLowering>::method`
/// identically for link-order parity.
#[derive(Clone, Copy)]
pub struct FunctionLowering<'p, 'a, 'u> {
    pub(super) lowering_: &'p UnitLowering<'p, 'a, 'u>,
    pub(super) program_: &'p ProgramHandle<'a>,
    pub(super) state_: &'p FunctionLoweringState<'u>,
}

impl<'p, 'a, 'u> Deref for FunctionLowering<'p, 'a, 'u> {
    type Target = FunctionLoweringState<'u>;
    #[inline(always)]
    fn deref(&self) -> &FunctionLoweringState<'u> {
        self.state_
    }
}

/// Scoped owner of a `FunctionLoweringState<'u>` that automatically reattaches
/// its `OwnedBodyBuilder` back to `Program` on drop (normal return or error).
pub struct FunctionLoweringScope<'p, 'a, 'u> {
    pub(super) lowering_: &'p UnitLowering<'p, 'a, 'u>,
    pub(super) state_: FunctionLoweringState<'u>,
}

impl<'p, 'a, 'u> FunctionLoweringScope<'p, 'a, 'u> {
    #[inline(always)]
    pub fn lowering(&self) -> FunctionLowering<'_, 'a, 'u> {
        FunctionLowering {
            lowering_: self.lowering_,
            program_: &self.lowering_.program_,
            state_: &self.state_,
        }
    }
}

impl Drop for FunctionLoweringScope<'_, '_, '_> {
    #[inline(always)]
    fn drop(&mut self) {
        self.state_
            .builder_
            .reattach_to_program(&self.lowering_.program_);
    }
}

// The noncopyable C++ nested classes hold a `Copy` FunctionLowering handle.
pub struct DebugScope<'p, 'a, 'u> {
    pub(super) saved_: DebugLocation,
    pub(super) active_: bool,
    pub(super) lowering_: FunctionLowering<'p, 'a, 'u>,
}
impl<'p, 'a, 'u> DebugScope<'p, 'a, 'u> {
    pub fn new(
        lowering: &FunctionLowering<'p, 'a, 'u>,
        location: u32,
    ) -> Result<Self, DebugFailure> {
        let mut saved = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        let active = lowering.debug_;
        if active {
            saved = lowering.builder_.current_location();
            let mut here = lowering.lowering_.debug_location(location)?;
            here.scope = lowering.debug_scope_.get();
            if here.present() {
                lowering.builder_.set_current_location(here);
            }
        }
        // Construct Drop only after success: a throwing C++ constructor never
        // invokes its own destructor.
        Ok(Self {
            saved_: saved,
            active_: active,
            lowering_: *lowering,
        })
    }
}
impl Drop for DebugScope<'_, '_, '_> {
    fn drop(&mut self) {
        if self.active_ {
            self.lowering_.builder_.set_current_location(self.saved_);
        }
    }
}

// The saved values come from new before the optional debug publication.
pub struct LexicalScope<'p, 'a, 'u> {
    active_: bool,
    auto_init_parent_: u32,
    saved_: u32,
    lowering_: FunctionLowering<'p, 'a, 'u>,
}
impl<'p, 'a, 'u> LexicalScope<'p, 'a, 'u> {
    /// The member initializers of C++ LexicalScope::LexicalScope.
    #[inline(always)]
    pub(super) fn from_parts(
        active: bool,
        auto_init_parent: u32,
        saved: u32,
        lowering: FunctionLowering<'p, 'a, 'u>,
    ) -> Self {
        Self {
            active_: active,
            auto_init_parent_: auto_init_parent,
            saved_: saved,
            lowering_: lowering,
        }
    }
    #[inline(always)]
    pub(super) fn active(&self) -> bool {
        self.active_
    }
    #[inline(always)]
    pub(super) fn auto_init_parent(&self) -> u32 {
        self.auto_init_parent_
    }
    #[inline(always)]
    pub(super) fn saved(&self) -> u32 {
        self.saved_
    }
    #[inline(always)]
    pub(super) fn lowering(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lowering_
    }
}

impl DebugScope<'_, '_, '_> {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}
impl LexicalScope<'_, '_, '_> {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    /// The semantic function this body lowers: None for a helper body
    /// started without one.
    #[inline(always)]
    pub fn function(&self) -> Option<&'u FunctionEntity> {
        self.function_.get()
    }
    /// Each demand reads the corresponding published constructor-plan row.
    /// Construct the range once, as in the lowering's original stack walk.
    pub(super) fn constructor_plan_rows(
        &self,
    ) -> impl Iterator<Item = &'u super::function_records_h::SubobjectInit> {
        let function = self.function().must();
        function.init_slice().iter()
    }

    /// The syntax body admitted by the original null/use guards, in order.
    pub(super) fn emitted_compound_body(
        &self,
    ) -> Option<Node<'u, super::ast_statements_h::CompoundStmt>> {
        let function = self.function().must();
        let body = function.body.borrow()?;
        if !super::function_records_h::UsesFunctionBody(function) {
            return None;
        }
        body.body.get()
    }

    pub(super) fn fenv_access(&self) -> bool {
        self.c_float_settings_.get() & super::ast_statements_h::Stmt::FenvAccess != 0
    }

    pub(super) fn float_contract(&self) -> bool {
        self.c_float_settings_.get() & super::ast_statements_h::Stmt::FloatContract != 0
    }

    pub(super) fn normalize_bit_int(
        &self,
        value: &RValue,
        r#type: &SemanticType,
    ) -> Result<RValue, super::function_lowering_cpp::EmissionFailure> {
        if r#type.kind == super::semantic_types_h::TypeKind::BitInt {
            self.normalize_bit_int_width(
                value,
                r#type.bound as u32,
                r#type.fundamental == super::fundamental_type_h::FundamentalType::Int,
            )
        } else {
            Ok(*value)
        }
    }

    pub const kNoLive: u32 = 0xffffffff;
    pub const kNoSourceSite: u32 = 0xffffffff;
    pub(super) fn untyped_address(&self, address: Value) -> bool {
        address.kind == ValueKind::Temp
            && (address.index as usize) < self.untyped_addresses_.len()
            && self.untyped_addresses_.at(address.index as usize) != 0
    }
    pub(super) fn tracked_region(&self) -> bool {
        self.tracked_.get().active
            && !self.tracked_.get().construction
            && self.aggregate_members_.get() == usize::MAX
    }
    pub(super) fn chain_empty(&self) -> bool {
        self.cleanups_.len() <= std::cmp::max(self.segment_floor_.get(), self.region_floor())
    }
    pub(super) fn function_try_block(&self) -> bool {
        self.function()
            .must()
            .body
            .borrow()
            .is_some_and(|body| !body.try_block.is_null())
    }
    pub(super) fn constructor_function_try_block(&self) -> bool {
        self.function()
            .is_some_and(|function| function.constructor.get() && self.function_try_block())
    }
    pub(super) fn function_try_subobjects(&self) -> bool {
        self.function_try_subobjects_at(self.innermost_try_.get())
    }
}

impl ElementKey {
    pub fn equals(&self, o: &Self) -> bool {
        self.markers == o.markers
            && self.regions == o.regions
            && self.open == o.open
            && self.cleanups == o.cleanups
            && self.contexts == o.contexts
            && self.explicit_regions == o.explicit_regions
    }
}
impl PartialEq for ElementKey {
    fn eq(&self, o: &Self) -> bool {
        self.equals(o)
    }
}

// Borrowed flag member: the guard borrows the member's slot shared, so no
// owner reference is held across the calls made during its life.
pub struct OverlapScope<'g> {
    pub(super) flag_: &'g Slot<bool>,
    pub(super) saved_: bool,
}
impl Drop for OverlapScope<'_> {
    fn drop(&mut self) {
        self.flag_.set(self.saved_);
    }
}

// Lane lower-nodes: the all-zero values that `std::mem::zeroed()` gave these records
// (compat::zeroed); every member is a number, a flag or a record of them.
impl Zeroed for RValue {
    const ZEROED: Self = Self {
        value: Zeroed::ZEROED,
        r#type: Zeroed::ZEROED,
    };
}
impl Zeroed for Place {
    const ZEROED: Self = Self {
        storage: Zeroed::ZEROED,
        is_volatile: false,
        has_known: false,
        known: Zeroed::ZEROED,
        is_atomic: false,
        untyped: false,
        byte_object: false,
        bit_int_width: 0,
        bit_int_signed: false,
    };
}
impl Zeroed for Cleanup<'_> {
    const ZEROED: Self = Self {
        storage: Zeroed::ZEROED,
        r#type: None,
        variable: None,
        unwind: 0,
        shared_return: 0,
        conditional: 0,
        temporary: false,
        guarded: false,
        flag: 0,
        result: false,
        saved_elements: 0,
        eh_marked: 0,
        eh_unmarked: 0,
        member: false,
        counted: false,
        deallocator: None,
        aborts_guard: false,
        eh_stack: 0,
        lexical: 0,
        lexical_stack: 0,
        branched: false,
        made_at: Zeroed::ZEROED,
        restores_stack: false,
        scope_cleanup: false,
    };
}
impl Zeroed for ChainBlock<'_> {
    const ZEROED: Self = Self {
        block: 0,
        terminal: false,
        unwinding: false,
        catch_unwind_throws: false,
        cleanup: Zeroed::ZEROED,
        tail: 0,
        below: 0,
        action: ChainAction::None,
        has_try: false,
        pops: 0,
        statement: None,
        chain_first: 0,
        chain_count: 0,
    };
}
