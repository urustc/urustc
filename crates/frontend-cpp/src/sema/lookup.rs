//! Translation of dev/src/sema/lookup.h.
//! Graph identities are arena-owned over monotonic lifetime `'g`.
//! All storage is safe and bounded; no raw slot pointers escape.
#![forbid(unsafe_code)]
#[path = "lookup/resolution.rs"]
pub mod lookup_cpp;

use super::entity_records_h::{BaseClass, Entity};
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::function_records_h::FunctionEntity;
use super::semantic_graph_h::{Binding, FunctionList, NameEntry, Scope};
use super::semantic_types_h::Type;
use super::telemetry_h::Counter;
use crate::compat::arena_h::{ArenaGrowBuf, ArenaNode, ExtendedRecord, MonotonicArena};
use crate::compat::reentrant::{self, ScopedChain};
use crate::compat::storage_slot::Keyed;
use crate::compat::zeroed_slots::{
    MonotonicKeyedEntries, PairSlot, PowerOfTwoZeroedSlots, QuadSlot,
};
use crate::compat::{CppDefault, bit_vector::BitVector};
use std::{
    cell::Cell,
    mem::{self, MaybeUninit},
    ptr,
};

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LookupFilter(pub u8);
impl LookupFilter {
    pub const Ordinary: Self = Self(0);
    pub const Elaborated: Self = Self(1);
    pub const Prefix: Self = Self(2);
    pub const Namespace: Self = Self(3);
}
pub const kSeveralVirtualBases: u32 = 0xffffffff;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupResult<'g> {
    pub binding: Option<ArenaNode<'g, Binding>>,
    pub functions: Option<ArenaNode<'g, FunctionList>>,
    pub ambiguous: bool,
    pub injected_template: bool,
    pub shared: bool,
    pub redeclared: bool,
    pub virtual_base: u32,
}
const _: () =
    assert!(std::mem::size_of::<LookupResult<'static>>() == urc_memory::host_layout(16, 24));
impl Default for LookupResult<'_> {
    #[inline(always)]
    fn default() -> Self {
        Self {
            binding: None,
            functions: None,
            ambiguous: false,
            injected_template: false,
            shared: false,
            redeclared: false,
            virtual_base: 0,
        }
    }
}
impl<'g> LookupResult<'g> {
    #[inline(always)]
    pub fn found(&self) -> bool {
        self.binding.is_some()
    }
}

pub(super) type SlotRow = PairSlot<u64, u32>;
pub(super) type OverloadRow<'g> =
    QuadSlot<Option<&'g Scope>, u32, *const Type, Option<ArenaNode<'g, FunctionList>>>;
pub(super) type LookupResultRow<'g> =
    QuadSlot<Option<ArenaNode<'g, Binding>>, Option<ArenaNode<'g, FunctionList>>, [bool; 4], u32>;
pub(super) type MemberRow<'g> =
    QuadSlot<Option<&'g Scope>, u32, PairSlot<u8, u32>, LookupResultRow<'g>>;
const _: () = {
    assert!(std::mem::size_of::<SlotRow>() == 16);
    assert!(std::mem::size_of::<OverloadRow<'static>>() == 4 * size_of::<usize>());
    assert!(std::mem::size_of::<LookupResultRow<'static>>() == urc_memory::host_layout(16, 24));
    assert!(std::mem::size_of::<MemberRow<'static>>() == urc_memory::host_layout(32, 48));
};

/// The analyzer's name lookup (lookup.h). Every method takes `&self`: the
/// members that change after construction are `Cell`s, `ScopedChain`,
/// `reentrant::Slot`s and `PowerOfTwoZeroedSlots` storages. All graph and
/// arena records live in the monotonic arena branded `'g`, and no reference
/// into a growing member outlives its call. `slots_` is placed last so its
/// field destructor runs strictly after every other owning member dropped in
/// `Drop::drop` (exact C++ reverse declaration destruction order).
// Owning fields are declared in reverse C++ declaration order so Rust's
// forward drop order matches C++ destruction without a custom Drop impl.
pub struct NameLookup<'g> {
    parameter_prefix_: ScopedChain<ParameterPrefixEntry<'g>>,
    arena_: MonotonicArena<'g>,
    count_: Cell<u32>,
    visit_: Cell<u32>,
    lookups_: Cell<Counter>,
    limited_lookups_: Cell<Counter>,
    dependent_uses_: Cell<u64>,
    value_parameter_uses_: Cell<u64>,
    limit_: Cell<u32>,
    c_source_: Cell<bool>,
    overload_count_: Cell<u32>,
    member_count_: Cell<u32>,
    base_visit_: Cell<u32>,
    union_visit_: Cell<u32>,
    base_stack_: reentrant::Slot<Vec<&'g Scope>>,
    frames_: reentrant::Slot<Vec<BaseFrame<'g>>>,
    cached_names_: reentrant::Slot<BitVector>,
    member_epochs_: reentrant::Slot<Vec<u32>>,
    member_names_: reentrant::Slot<BitVector>,
    members_: PowerOfTwoZeroedSlots<MemberRow<'g>, false>,
    imported_functions_: reentrant::Slot<
        FlatMap<
            ImportedFunctionKey,
            Option<ArenaNode<'g, ImportedFunction<'g>>>,
            ImportedFunctionHash,
        >,
    >,
    variants_by_entity_: reentrant::Slot<
        FlatMap<*const FunctionEntity, ArenaNode<'g, OverloadVariant<'g>>, FunctionHash>,
    >,
    overload_variants_: reentrant::Slot<
        FlatMap<TemplateOverloadKey<'g>, ArenaNode<'g, OverloadVariant<'g>>, TemplateOverloadHash>,
    >,
    template_overloads_: reentrant::Slot<
        FlatMap<TemplateOverloadKey<'g>, ArenaNode<'g, FunctionList>, TemplateOverloadHash>,
    >,
    overloads_: PowerOfTwoZeroedSlots<OverloadRow<'g>, false>,
    next_level_: reentrant::Slot<Vec<&'g Scope>>,
    level_: reentrant::Slot<Vec<&'g Scope>>,
    frontier_: reentrant::Slot<Vec<&'g Scope>>,
    pending_: reentrant::Slot<Vec<Keyed<&'g Scope, u32>>>,
    friends_: reentrant::Slot<FlatMap<u64, ArenaNode<'g, FunctionList>, KeyHash>>,
    newer_: reentrant::Slot<Vec<ArenaNode<'g, FunctionList>>>,
    checkpoints_: reentrant::Slot<FlatMap<u32, Checkpoints<'g>, KeyHash>>,
    default_parameter_roots_: reentrant::Slot<Vec<ArenaNode<'g, Scope>>>,
    default_parameter_root_index_: reentrant::Slot<super::pointer_map_h::PointerMap>,
    table_: MonotonicKeyedEntries<NameEntry<'g>>,
}

#[derive(Clone, Copy)]
pub(super) struct ParameterPrefixEntry<'g> {
    pub(super) scope: &'g Scope,
    pub(super) parameters: &'g Scope,
    pub(super) count: u32,
}

#[repr(C)]
pub struct OverloadVariant<'g> {
    pub node: Cell<Option<ArenaNode<'g, FunctionList>>>,
    pub next: Cell<Option<ArenaNode<'g, OverloadVariant<'g>>>>,
}
const _: () = assert!(std::mem::size_of::<OverloadVariant<'static>>() == 2 * size_of::<usize>());
impl CppDefault for OverloadVariant<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct FunctionHash;
impl FlatMapHash<*const FunctionEntity> for FunctionHash {
    fn hash(&self, function: &*const FunctionEntity) -> u64 {
        function.addr() as u64
    }
}

#[repr(C)]
pub(super) struct ImportedExtra<'g> {
    pub(super) previous: Cell<Option<ArenaNode<'g, FunctionList>>>,
    pub(super) same_entity: Cell<Option<ArenaNode<'g, ImportedFunction<'g>>>>,
}

pub(super) type ImportedFunction<'g> = ExtendedRecord<FunctionList, ImportedExtra<'g>>;
const _: () = assert!(std::mem::size_of::<ImportedFunction<'static>>() == 4 * size_of::<usize>());

#[derive(Clone, Copy)]
pub(super) struct ImportedFunctionKey {
    pub(super) name: u64,
    pub(super) entity: *const Entity,
}

impl PartialEq for ImportedFunctionKey {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.entity == other.entity
    }
}

impl CppDefault for ImportedFunctionKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub(super) struct ImportedFunctionHash;

impl NameLookup<'_> {
    pub const kNoLimit: u32 = 0xffffffff;
    pub fn set_c_source(&self, on: bool) {
        self.c_source_.set(on);
    }
    pub fn limit(&self) -> u32 {
        self.limit_.get()
    }
    pub fn set_limit(&self, limit: u32) {
        self.limit_.set(limit);
    }
    pub fn dependent_uses(&self) -> u64 {
        self.dependent_uses_.get()
    }
    pub fn set_dependent_uses(&self, uses: u64) {
        self.dependent_uses_.set(uses);
    }
    pub fn note_dependent_use(&self) {
        self.dependent_uses_
            .set(self.dependent_uses_.get().wrapping_add(1));
    }
    pub fn value_parameter_uses(&self) -> u64 {
        self.value_parameter_uses_.get()
    }
    pub fn set_value_parameter_uses(&self, uses: u64) {
        self.value_parameter_uses_.set(uses);
    }
    pub fn note_value_parameter_use(&self) {
        self.value_parameter_uses_
            .set(self.value_parameter_uses_.get().wrapping_add(1));
    }
    pub fn lookups(&self) -> Counter {
        self.lookups_.get()
    }
    pub fn limited_lookups(&self) -> Counter {
        self.limited_lookups_.get()
    }
    pub fn names(&self) -> u32 {
        self.count_.get()
    }
    pub fn cached_member_lookups(&self) -> u32 {
        self.member_count_.get()
    }
}

#[derive(Clone, Copy)]
pub(super) struct TemplateOverloadKey<'g> {
    scope: &'g Scope,
    name_id: u32,
    pub(super) r#type: *const Type,
    pub(super) shape: *const Type,
}
impl PartialEq for TemplateOverloadKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self.scope, other.scope)
            && self.name_id == other.name_id
            && self.r#type == other.r#type
            && self.shape == other.shape
    }
}
impl CppDefault for TemplateOverloadKey<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[derive(Default)]
pub(super) struct TemplateOverloadHash;

pub(super) type Checkpoints<'g> = ArenaGrowBuf<'g, ArenaNode<'g, FunctionList>>;
const _: () =
    assert!(std::mem::size_of::<Checkpoints<'static>>() == urc_memory::host_layout(12, 16));

#[derive(Default)]
pub(super) struct KeyHash;
impl FlatMapHash<u64> for KeyHash {
    fn hash(&self, key: &u64) -> u64 {
        *key
    }
}
// A second monomorphization of the same C++ functor for the checkpoints map.
impl FlatMapHash<u32> for KeyHash {
    fn hash(&self, key: &u32) -> u64 {
        *key as u64
    }
}
#[derive(Clone, Copy)]
pub(super) struct BaseFrame<'g> {
    pub scope: &'g Scope,
    pub next: Option<&'g BaseClass>,
    pub found: LookupResult<'g>,
    pub via_virtual: bool,
}
