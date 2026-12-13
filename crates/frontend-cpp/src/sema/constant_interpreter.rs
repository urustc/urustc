//! Translation of dev/src/sema/constant_interpreter.h.
//! Method declarations resolve in the separate constant_*.cpp mappings.
//! All evaluation state stays with its original owner; pool addresses and
//! lifetime-checked graph handles eliminate raw pointer dereferences.
#![forbid(unsafe_code)]

use super::analyzer_h::{Analyzer, Message};
use super::ast_statements_h::Stmt;
use super::constant_frames_h::{ConstFrame, ConstLocal, ConstObject, ConstantStacks};
use super::constant_memo_h::ConstantMemo;
use super::constant_storage_h::ConstantStorage;
use super::constant_values_h::{ConstPlace, ConstValue, ConstValueDraft, RootKind};
use super::entity_records_h::VariableEntity;
use super::function_records_h::FunctionEntity;
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::Type;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::reentrant::Slot;
use crate::compat::rewind_pool::{
    PoolKind, PoolMark, PoolMut, PoolRef, PoolSlice, PoolSliceMut, RewindPool, TaggedPoolAddr,
};

pub type Stacks<'a> = ConstantStacks<'a>;
type Object<'a> = ConstObject<'a>;
type Local<'a> = ConstLocal<'a>;
type ConstEvalResult<'a> = super::constant_frames_h::ConstResult<'a>;
type Frame<'a> = ConstFrame<'a>;
type Argument<'a> = super::constant_frames_h::ConstArgument<'a>;
type Swap<'a> = super::constant_frames_h::ConstSwap<'a>;
type Region = super::constant_frames_h::ConstRegion;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Next,
    Break,
    Continue,
    Return,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum ObjectStorage {
    Complete,
    Prefix,
    Tracked,
    Temporary,
}

// Physical reverse member order reproduces C++ member destruction order.
/// The interpreter of one constant evaluation. **Constant evaluation
/// objects**: a ConstantInterpreter (and a ConstantEvaluator) is a local of
/// the function that makes it; its address is never stored and it is never
/// lent to other code, so nothing but its own method chain (and, between its
/// calls, the function that made it) reaches it while a method runs.
pub struct ConstantInterpreter<'e, 'a> {
    mutable_generation_: u32,
    mutable_owner_: u32,
    storage_: NullableOwned<ConstantStorage<'a>>,
    zero_array_classes_: PointerMap,
    base_misses_: PointerMap,
    folding_: bool,
    checking_destruction_: bool,
    cxx20_: bool,
    c_static_initializer_: bool,
    c_constexpr_initializer_: bool,
    c_fold_const_objects_: bool,
    c_fold_address_constants_: bool,
    c_constant_expression_: bool,
    incomplete_class_: bool,
    source_site_function_: Option<&'a FunctionEntity>,
    source_site_uses_: u32,
    source_site_: u32,
    seeking_: Option<Node<'a, Stmt>>,
    constructing_value_: TaggedPoolAddr,
    constructing_: Option<&'a VariableEntity>,
    // None until fail records a diagnostic.
    failure_: Option<Message>,
    failure_location_: u32,
    memo_: NullableOwned<ConstantMemo<'a>>,
    steps_: u64,
    step_limit_: u64,
    enclosing_swaps_: usize,
    first_frame_: usize,
    first_local_: usize,
    first_object_: usize,
    frames_: &'e Slot<Vec<Frame<'a>>>,
    locals_: &'e Slot<Vec<Local<'a>>>,
    objects_: &'e Slot<Vec<Object<'a>>>,
    stacks_: &'e Stacks<'a>,
    mark_: PoolMark,
    arena_: &'e Slot<RewindPool<ConstValueDraft<'a>>>,
    analyzer_: &'e Analyzer<'a>,
}
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    const kValueBudget: u64 = 1u64 << 22;
    const kArrayExpansionBytes: u64 = 1u64 << 24;
    const kSubobjectDepth: u32 = 256;
    const kNoSourceSite: u32 = 0xffffffff;

    pub(super) fn uses_source_site(&self) -> bool {
        self.source_site_uses_ != 0
    }

    fn mutable_root(&mut self, place: &ConstPlace<'a>) {
        self.mutable_owner_ = if place.root == RootKind::Object {
            place.object
        } else {
            PointerMap::kMissing
        };
        self.mutable_generation_ = place.generation;
    }

    pub fn failure_location(&self) -> u32 {
        self.failure_location_
    }
    pub fn failure(&self) -> Option<Message> {
        self.failure_
    }
    pub fn met_incomplete_class(&self) -> bool {
        self.incomplete_class_
    }

    #[inline(never)]
    pub(super) fn pool_get(&self, addr: TaggedPoolAddr) -> ConstValueDraft<'a> {
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.get_copy(addr),
            Some(PoolKind::Mutable) => *self.storage_.get().must().mutable_arena.get(addr),
            Some(PoolKind::Immutable) => *self.storage_.get().must().immutable_arena.get(addr),
            None => panic!("pool_get on null TaggedPoolAddr"),
        }
    }

    #[inline(never)]
    pub(super) fn pool_set(&mut self, addr: TaggedPoolAddr, value: ConstValueDraft<'a>) {
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.set(addr, value),
            Some(PoolKind::Mutable) => {
                *self.storage_.get_mut().must().mutable_arena.get_mut(addr) = value;
            }
            Some(PoolKind::Immutable) => panic!("cannot write into immutable constant pool"),
            None => panic!("pool_set on null TaggedPoolAddr"),
        }
    }

    #[inline(never)]
    pub(super) fn pool_ref(&self, addr: TaggedPoolAddr) -> PoolRef<'_, ConstValueDraft<'a>> {
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.borrow_ref(addr),
            Some(PoolKind::Mutable) => {
                PoolRef::from_ref(self.storage_.get().must().mutable_arena.get(addr))
            }
            Some(PoolKind::Immutable) => {
                PoolRef::from_ref(self.storage_.get().must().immutable_arena.get(addr))
            }
            None => panic!("pool_with_ref on null TaggedPoolAddr"),
        }
    }

    #[inline(never)]
    pub(super) fn pool_mut(&mut self, addr: TaggedPoolAddr) -> PoolMut<'_, ConstValueDraft<'a>> {
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.borrow_mut(addr),
            Some(PoolKind::Mutable) => {
                PoolMut::from_mut(self.storage_.get_mut().must().mutable_arena.get_mut(addr))
            }
            Some(PoolKind::Immutable) => panic!("cannot mutably borrow immutable constant pool"),
            None => panic!("pool_with_mut on null TaggedPoolAddr"),
        }
    }

    #[inline(never)]
    pub(super) fn pool_slice(
        &self,
        addr: TaggedPoolAddr,
        len: usize,
    ) -> PoolSlice<'_, ConstValueDraft<'a>> {
        if len == 0 {
            return PoolSlice::from_slice(&[]);
        }
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.borrow_slice(addr, len),
            Some(PoolKind::Mutable) => {
                PoolSlice::from_slice(self.storage_.get().must().mutable_arena.slice(addr, len))
            }
            Some(PoolKind::Immutable) => {
                PoolSlice::from_slice(self.storage_.get().must().immutable_arena.slice(addr, len))
            }
            None => panic!("pool_with_slice on null TaggedPoolAddr"),
        }
    }

    #[inline(never)]
    pub(super) fn pool_slice_mut(
        &mut self,
        addr: TaggedPoolAddr,
        len: usize,
    ) -> PoolSliceMut<'_, ConstValueDraft<'a>> {
        if len == 0 {
            return PoolSliceMut::from_slice_mut(&mut []);
        }
        match addr.kind() {
            Some(PoolKind::Scratch) => self.arena_.borrow_slice_mut(addr, len),
            Some(PoolKind::Mutable) => PoolSliceMut::from_slice_mut(
                self.storage_
                    .get_mut()
                    .must()
                    .mutable_arena
                    .slice_mut(addr, len),
            ),
            Some(PoolKind::Immutable) => {
                panic!("cannot mutably borrow immutable constant pool slice")
            }
            None => panic!("pool_with_slice_mut on null TaggedPoolAddr"),
        }
    }

    #[inline(always)]
    pub(super) fn pool_with_ref<R>(
        &self,
        addr: TaggedPoolAddr,
        f: impl FnOnce(&ConstValueDraft<'a>) -> R,
    ) -> R {
        let guard = self.pool_ref(addr);
        f(&guard)
    }

    #[inline(always)]
    pub(super) fn pool_with_mut<R>(
        &mut self,
        addr: TaggedPoolAddr,
        f: impl FnOnce(&mut ConstValueDraft<'a>) -> R,
    ) -> R {
        let mut guard = self.pool_mut(addr);
        f(&mut guard)
    }

    #[inline(always)]
    pub(super) fn pool_with_slice<R>(
        &self,
        addr: TaggedPoolAddr,
        len: usize,
        f: impl FnOnce(&[ConstValueDraft<'a>]) -> R,
    ) -> R {
        let guard = self.pool_slice(addr, len);
        f(&guard)
    }

    #[inline(always)]
    pub(super) fn pool_with_slice_mut<R>(
        &mut self,
        addr: TaggedPoolAddr,
        len: usize,
        f: impl FnOnce(&mut [ConstValueDraft<'a>]) -> R,
    ) -> R {
        let mut guard = self.pool_slice_mut(addr, len);
        f(&mut guard)
    }
}

#[derive(PartialEq, Eq)]
enum CArrayInitialization {
    InPlace,
    Stored,
    Failed,
}

#[derive(Clone, Copy)]
pub(super) enum StorageView<'a> {
    Missing,
    Zero(&'a Type),
    Published(&'a ConstValue),
    Slot(TaggedPoolAddr),
}

impl StorageView<'_> {
    #[inline(always)]
    pub(super) fn found(self) -> bool {
        !matches!(self, Self::Missing)
    }
}

/// The C++ Folding guard over the interpreter's own folding_ flag: sets it
/// for a scope and restores the saved value when the scope ends, lending the
/// interpreter to the scope's code meanwhile.
struct FoldingScope<'s, 'e, 'a> {
    interpreter: &'s mut ConstantInterpreter<'e, 'a>,
    saved: bool,
}
impl<'s, 'e, 'a> FoldingScope<'s, 'e, 'a> {
    fn new(interpreter: &'s mut ConstantInterpreter<'e, 'a>, enabled: bool) -> Self {
        let saved = interpreter.folding_;
        interpreter.folding_ = enabled;
        Self { interpreter, saved }
    }
}
impl<'e, 'a> std::ops::Deref for FoldingScope<'_, 'e, 'a> {
    type Target = ConstantInterpreter<'e, 'a>;
    fn deref(&self) -> &Self::Target {
        self.interpreter
    }
}
impl std::ops::DerefMut for FoldingScope<'_, '_, '_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.interpreter
    }
}
impl Drop for FoldingScope<'_, '_, '_> {
    fn drop(&mut self) {
        self.interpreter.folding_ = self.saved;
    }
}

/// The C++ SourceSite guard over the interpreter's own source_site_: saves
/// it, sets site when entering a body or when no site is set, and restores
/// the saved value when the scope ends, lending the interpreter to the
/// scope's code meanwhile.
struct SourceSiteScope<'s, 'e, 'a> {
    interpreter: &'s mut ConstantInterpreter<'e, 'a>,
    saved: u32,
}
impl<'s, 'e, 'a> SourceSiteScope<'s, 'e, 'a> {
    fn new(
        interpreter: &'s mut ConstantInterpreter<'e, 'a>,
        site: u32,
        entering_body: bool,
    ) -> Self {
        let saved = interpreter.source_site_;
        if entering_body || interpreter.source_site_ == ConstantInterpreter::kNoSourceSite {
            interpreter.source_site_ = site;
        }
        Self { interpreter, saved }
    }
}
impl<'e, 'a> std::ops::Deref for SourceSiteScope<'_, 'e, 'a> {
    type Target = ConstantInterpreter<'e, 'a>;
    fn deref(&self) -> &Self::Target {
        self.interpreter
    }
}
impl std::ops::DerefMut for SourceSiteScope<'_, '_, '_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.interpreter
    }
}
impl Drop for SourceSiteScope<'_, '_, '_> {
    fn drop(&mut self) {
        self.interpreter.source_site_ = self.saved;
    }
}

// Each implementation stays in its mapped file. Nesting gives those files
// access to private evaluation state and keeps other modules on the API.
#[path = "c_constant_expressions.rs"]
pub(crate) mod c_constant_expressions_cpp;
#[path = "c_static_initialization.rs"]
pub mod c_static_initialization_cpp;
#[path = "constant_allocation.rs"]
pub mod constant_allocation_cpp;
#[path = "constant_array_storage.rs"]
pub mod constant_array_storage_cpp;
#[path = "constant_class_storage.rs"]
pub mod constant_class_storage_cpp;
#[path = "constant_closures.rs"]
pub mod constant_closures_cpp;
#[path = "constant_comparisons.rs"]
pub mod constant_comparisons_cpp;
#[path = "constant_complex.rs"]
pub mod constant_complex_cpp;
#[path = "constant_construction.rs"]
pub mod constant_construction_cpp;
#[path = "constant_destruction.rs"]
pub mod constant_destruction_cpp;
#[path = "constant_expressions.rs"]
pub mod constant_expressions_cpp;
#[path = "constant_frames.rs"]
pub mod constant_frames_h;
#[path = "constant_interpreter/execution.rs"]
pub mod constant_interpreter_cpp;
#[path = "constant_statements.rs"]
pub mod constant_statements_cpp;
