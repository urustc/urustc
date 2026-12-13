//! Translation of dev/src/sema/constant_storage.h.
#![forbid(unsafe_code)]

use super::constant_values_h::{ConstPlace, ConstValueDraft};
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::Type;
use crate::compat::rewind_pool::{PoolMark, RewindPool, TaggedPoolAddr};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConstAllocationKind {
    Object,
    Array,
    Allocator,
}

#[derive(Clone, Copy)]
pub(super) struct ConstAllocation<'a> {
    pub value: TaggedPoolAddr,
    pub r#type: Option<&'a Type>,
    pub generation: u32,
    pub kind: ConstAllocationKind,
}

// Reverse physical member order preserves C++ destruction order.
pub(super) struct ConstantStorage<'a> {
    pub live_allocations: u32,
    pub heap_values: u64,
    pub heap: Vec<ConstAllocation<'a>>,
    pub has_dependent_temporaries: bool,
    pub temporaries: Vec<Destruction<'a>>,
    pub destructions: Vec<Destruction<'a>>,
    pub allocations: Vec<Allocation>,
    pub complete: PointerMap,
    pub values: Vec<ConstValueDraft<'a>>,
    pub classes: [PointerMap; 2],
    pub mutable_arena: RewindPool<ConstValueDraft<'a>>,
    pub immutable_arena: RewindPool<ConstValueDraft<'a>>,
}

#[derive(Clone, Copy)]
pub(super) struct Destruction<'a> {
    pub place: ConstPlace<'a>,
    pub location: u32,
    pub owner: u32,
    pub retained: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Allocation {
    pub object: u32,
    pub generation: u32,
    pub mark: PoolMark,
}
