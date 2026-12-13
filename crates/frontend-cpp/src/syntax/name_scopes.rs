// Translation of dev/src/syntax/name_scopes.h.
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::identifier_table_h::Identifier;
use super::telemetry_h::Counter;
use crate::compat::CppDefault;
use crate::compat::arena_h::{ArenaNode, ArenaRef, ExtTag, ExtendedRecord};
use crate::compat::node::RefNode;
use crate::compat::stage::Reservations;
use std::{cell::Cell, mem::MaybeUninit};

pub type ScopeRef<'a> = ArenaNode<'a, Scope<'a>>;
pub type EdgeRef<'a> = ArenaNode<'a, ScopeEdge<'a>>;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NameCategory(pub u8);
impl NameCategory {
    pub const None: Self = Self(0);
    pub const Value: Self = Self(1);
    pub const Type: Self = Self(2);
    pub const TypeTemplate: Self = Self(3);
    pub const FunctionTemplate: Self = Self(4);
    pub const Namespace: Self = Self(5);
    pub const Concept: Self = Self(6);
}
pub fn CategoryBit(category: NameCategory) -> u8 {
    (1u32 << category.0) as u8
}
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScopeKind(pub u8);
impl ScopeKind {
    pub const Namespace: Self = Self(0);
    pub const Class: Self = Self(1);
    pub const Enum: Self = Self(2);
    pub const Template: Self = Self(3);
    pub const Function: Self = Self(4);
    pub const Block: Self = Self(5);
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeEdge<'a> {
    pub target: ScopeRef<'a>,
    pub at: Option<ScopeRef<'a>>,
    pub next: Option<EdgeRef<'a>>,
    pub dependent: bool,
    pub specialization: bool,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<ScopeEdge<'_>>() == 32);

/// NameScopes initializes the prefix before publishing it. Only the Cells
/// change while the scope is reachable.
#[repr(C)]
pub struct Scope<'a> {
    pub(super) kind_tag: ScopeKindTag<'a>,
    pub memo: Cell<bool>,
    pub specialization: Cell<bool>,
    pub uncertain_bases: Cell<bool>,
    pub parameter_dependent_bases: Cell<bool>,
    pub parameter_bases: Cell<u32>,
    pub fixed_bases: Cell<u32>,
    pub id: u32,
    pub specialization_visit: Cell<u32>,
    pub name_bits: Cell<u64>,
    pub parent: Cell<Option<ScopeRef<'a>>>,
    pub name: Option<&'a Identifier>,
    pub edges: Cell<Option<EdgeRef<'a>>>,
    pub member_of: Cell<Option<ScopeRef<'a>>>,
    pub visit: Cell<u32>,
    pub depth: Cell<u32>,
}
impl<'a> Scope<'a> {
    #[inline(always)]
    pub fn kind(&self) -> ScopeKind {
        ScopeKind(self.kind_tag.raw())
    }

    /// For an enum scope, its definition's place in the parser's table of
    /// enum definitions plus one (0: none), see
    /// ParserState::enum_definition; None for any other scope.
    #[inline(always)]
    pub fn enum_definition_index(scope: ScopeRef<'a>) -> Option<u32> {
        scope.extended_extra::<u32, 2>(|s| &s.kind_tag).copied()
    }
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Scope<'_>>() == 72);
/// A scope's kind; kind 2 marks an [`EnumScope`] (sealed by `push_enum`),
/// whose extra is its definition's index plus one (see
/// Scope::enum_definition_index).
pub(super) type ScopeKindTag<'a> = ExtTag<Scope<'a>, u32, 2>;
impl CppDefault for Scope<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
/// An enum scope: a scope plus its definition's index (see
/// Scope::enum_definition_index). C++ holds the definition's pointer here;
/// the index keeps the record's size and lets a restore drop a region's
/// definition (RegionUndo) while the scope itself, in the scope arena,
/// outlives the region.
pub type EnumScope<'a> = ExtendedRecord<Scope<'a>, u32>;
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<EnumScope<'_>>() == 80);
impl CppDefault for ScopeEdge<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBinding<'a> {
    pub category: NameCategory,
    pub pack: bool,
    pub parameter: bool,
    pub conflicted: bool,
    pub alternatives: u8,
    pub flags: u8,
    pub scope: Option<ScopeRef<'a>>,
}
impl<'a> Default for NameBinding<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> NameBinding<'a> {
    pub fn new() -> Self {
        Self {
            category: NameCategory::None,
            pack: false,
            parameter: false,
            conflicted: false,
            alternatives: 0,
            flags: 0,
            scope: None,
        }
    }
    pub fn with_category(
        category: NameCategory,
        pack: bool,
        scope: Option<ScopeRef<'a>>,
        parameter: bool,
        tag: bool,
    ) -> Self {
        Self {
            category,
            pack,
            parameter,
            conflicted: false,
            alternatives: 0,
            flags: if tag { Self::kTag } else { 0 },
            scope,
        }
    }
    pub const kApproximate: u8 = 1;
    pub const kDependent: u8 = 2;
    pub const kSpecialization: u8 = 4;
    pub const kTag: u8 = 8;
    pub fn approximate(&self) -> bool {
        self.flags & Self::kApproximate != 0
    }
    pub fn dependent(&self) -> bool {
        self.flags & Self::kDependent != 0
    }
    pub fn specialization(&self) -> bool {
        self.flags & Self::kSpecialization != 0 || self.specialization_record() != 0
    }
    pub fn specialization_record(&self) -> u8 {
        if self.conflicted {
            0
        } else {
            self.alternatives
        }
    }
}

/// Arena-backed lexical/class/namespace scope graph for `'a`.
///
/// Scope and edge records live in `scope_arena_`, which nothing rewinds, so
/// a `ScopeRef<'a>` or `EdgeRef<'a>` stays a valid reference for all of `'a`
/// (step F4, contract 7.4 (b)); a scope a rewound region made is then
/// unreachable through the graph (the undo log unlinks it) but still valid
/// memory. C++ allocates them in the syntax arena, which tentatives rewind;
/// to keep that arena's requests, blocks and counters exact, each record
/// makes a request of the same size and alignment there too, at the same
/// point (`arena_`), which nothing reads.
pub struct NameScopes<'a> {
    arena_: Reservations<'a>,
    scope_arena_: ArenaRef<'a>,
    slots_: Vec<Slot<'a>>,
    slot_mask_: u32,
    log_: Vec<LogEntry<'a>>,
    count_: u32,
    next_scope_id_: u32,
    next_visit_: u32,
    logging_: u32,
    global_: ScopeRef<'a>,
    current_: Option<ScopeRef<'a>>,
    lookups_: Counter,
    c_source_: bool,
    environment_: u64,
    epoch_: u64,
    pending_: Vec<EdgeRef<'a>>,
    marks_: Vec<u8>,
    memo_: Vec<MemoSlot<'a>>,
    memo_count_: u32,
    name_epochs_: Vec<u32>,
    edge_epoch_: u32,
    categories_: FlatMap<CategoryKey, u8, CategoryKeyHash>,
    conflicts_: u32,
    any_member_conflicts_: bool,
    uncertain_: bool,
}
impl<'a> NameScopes<'a> {
    pub fn set_c_source(&mut self, on: bool) {
        self.c_source_ = on;
    }
    #[inline(always)]
    pub fn global(&self) -> ScopeRef<'a> {
        self.global_
    }
    #[inline(always)]
    pub fn current(&self) -> ScopeRef<'a> {
        self.current_.expect("current scope")
    }
    #[inline(always)]
    pub fn current_opt(&self) -> Option<ScopeRef<'a>> {
        self.current_
    }
    #[inline(always)]
    pub fn set_current(&mut self, scope: ScopeRef<'a>) {
        self.current_ = Some(scope);
    }
    #[inline(always)]
    pub fn set_current_opt(&mut self, scope: Option<ScopeRef<'a>>) {
        self.current_ = scope;
    }
    pub fn any_member_conflicts(&self) -> bool {
        self.any_member_conflicts_
    }
    pub fn has_category_conflicts(&self) -> bool {
        self.conflicts_ != 0 || self.uncertain_
    }
    pub fn has_conflicts(&self) -> bool {
        self.conflicts_ != 0
    }
    pub fn uncertain(&self) -> bool {
        self.uncertain_
    }
    pub fn note_uncertain(&mut self) {
        self.uncertain_ = true;
    }
    pub fn log_mark(&self) -> u32 {
        self.log_.len() as u32
    }
    pub fn begin_logging(&mut self) {
        self.logging_ = self.logging_.wrapping_add(1);
    }
    pub fn end_logging(&mut self) {
        self.logging_ = self.logging_.wrapping_sub(1);
        if self.logging_ == 0 {
            self.log_.clear();
        }
    }
    pub fn environment(&self) -> u64 {
        self.environment_
    }
    pub fn set_environment(&mut self, environment: u64) {
        self.environment_ = environment;
    }
    pub fn lookups(&self) -> Counter {
        self.lookups_
    }
    pub fn binding_count(&self) -> u32 {
        self.count_
    }
    pub fn kept_searches(&self) -> u32 {
        self.memo_count_
    }
}
#[derive(Clone, Copy)]
struct LogEntry<'a> {
    key: u64,
    previous: NameBinding<'a>,
    edge_scope: Option<ScopeRef<'a>>,
    previous_edges: Option<EdgeRef<'a>>,
}
#[derive(Clone, Copy)]
pub struct Change<'a> {
    entry: LogEntry<'a>,
    binding: NameBinding<'a>,
    edges: Option<EdgeRef<'a>>,
}
#[derive(Clone, Copy)]
struct Slot<'a> {
    key: u64,
    binding: NameBinding<'a>,
}
#[derive(Clone, Copy)]
struct MemoSlot<'a> {
    key: u64,
    result: NameBinding<'a>,
    name_epoch: u32,
    edge_epoch: u32,
}
struct Query<'name> {
    name: &'name Identifier,
    prefix_only: bool,
    namespace_only: bool,
    visit: u32,
    member: bool,
    memoized: bool,
    specialization: bool,
}
#[derive(Clone, Copy)]
struct CategoryKey {
    where_: u32,
    templ: u32,
    name: u32,
}
impl PartialEq for CategoryKey {
    fn eq(&self, other: &Self) -> bool {
        self.where_ == other.where_ && self.templ == other.templ && self.name == other.name
    }
}
#[derive(Default)]
struct CategoryKeyHash;
impl FlatMapHash<CategoryKey> for CategoryKeyHash {
    fn hash(&self, key: &CategoryKey) -> u64 {
        let mixed = ((key.templ as u64) << 32 | key.name as u64)
            ^ (key.where_ as u64).wrapping_mul(0xff51afd7ed558ccd);
        mixed.wrapping_mul(0x9e3779b97f4a7c15) >> 17
    }
}
impl CppDefault for CategoryKey {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
// Retain the C++ implicit reverse member destruction boundary and order.
impl Drop for NameScopes<'_> {
    fn drop(&mut self) {
        drop(std::mem::replace(&mut self.categories_, FlatMap::new()));
        drop(std::mem::take(&mut self.name_epochs_));
        drop(std::mem::take(&mut self.memo_));
        drop(std::mem::take(&mut self.marks_));
        drop(std::mem::take(&mut self.pending_));
        drop(std::mem::take(&mut self.log_));
        drop(std::mem::take(&mut self.slots_));
    }
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for NameCategory {
    const ZEROED: Self = Self(0);
}

#[path = "name_scopes/resolution.rs"]
pub mod name_scopes_cpp;
