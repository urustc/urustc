//! Translation of dev/src/sema/vtable_records.h.
//! Arena records retain typed arena links and slices without borrowing records
//! across analysis demands.
#![forbid(unsafe_code)]
use super::entity_records_h::{BaseClass, ClassEntity};
use super::function_records_h::FunctionEntity;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_link::{Link, ValueLink};
use crate::compat::arena_slice::{ArenaSlice, ListLink, PackedCellSlice};
use crate::compat::node::DraftVal;
use crate::compat::node::Must as _;
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlotKind(pub u8);
impl SlotKind {
    pub const Function: Self = Self(0);
    pub const CompleteDestructor: Self = Self(1);
    pub const DeletingDestructor: Self = Self(2);
}
impl Zeroed for SlotKind {
    const ZEROED: Self = Self::Function;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualBase {
    pub(super) base: ValueLink<BaseClass>,
    pub direct: bool,
}
impl VirtualBase {
    #[inline(always)]
    pub fn base_ptr(&self) -> *mut BaseClass {
        self.base.ptr().cast_mut()
    }

    pub fn base_record(&self) -> &BaseClass {
        self.base.get().must()
    }
}
const _: () = assert!(
    size_of::<VirtualBase>() == 2 * size_of::<usize>()
        && align_of::<VirtualBase>() == size_of::<usize>()
);

impl Zeroed for VirtualBase {
    const ZEROED: Self = Self {
        base: ValueLink::null(),
        direct: false,
    };
}

impl CppDefault for VirtualBase {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualSlot {
    pub function: crate::compat::arena_link::RefValueLink<FunctionEntity>,
    pub kind: SlotKind,
    pub introducer: crate::compat::arena_link::RefValueLink<FunctionEntity>,
    pub adjusted: crate::compat::arena_link::RefValueLink<FunctionEntity>,
}
const _: () = assert!(
    size_of::<VirtualSlot>() == 4 * size_of::<usize>()
        && align_of::<VirtualSlot>() == size_of::<usize>()
);

impl Zeroed for VirtualSlot {
    const ZEROED: Self = Self {
        function: ValueLink::null(),
        kind: SlotKind::Function,
        introducer: ValueLink::null(),
        adjusted: ValueLink::null(),
    };
}

impl CppDefault for VirtualSlot {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct VirtualFacts {
    // `vtable.data` + `vtable.len` store the materialized slot array once built;
    // `vtable.aux` stores the logical `vtable_size` computed during `virtual_facts`.
    pub vtable: PackedCellSlice<VirtualSlot, Cell<u32>>,
    pub primary_base: Link<BaseClass>,
    pub key_function: crate::compat::arena_link::RefLink<FunctionEntity>,
    pub deleting_deallocator: crate::compat::arena_link::RefLink<FunctionEntity>,
    pub secondary_bases: Cell<bool>,
    pub pure_count: Cell<u32>,
    pub group: Link<VtableGroup>,
    // The class's virtual bases, direct and indirect, in inheritance graph
    // order (Itanium 2.4: depth first, left to right, first occurrence),
    // recorded at completion, and its non-virtual alignment once laid out
    // (a class with a virtual base is dynamic: only such a class has them).
    pub(super) virtual_bases: ListLink<VirtualBase>,
    pub nvalign: Cell<u64>,
}
const _: () = {
    assert!(std::mem::size_of::<VirtualFacts>() == urc_memory::host_layout(56, 80));
    assert!(std::mem::align_of::<VirtualFacts>() == 8);
    assert!(std::mem::offset_of!(VirtualFacts, virtual_bases) == urc_memory::host_layout(36, 56));
    assert!(std::mem::offset_of!(VirtualFacts, nvalign) == urc_memory::host_layout(48, 72));
};

impl Zeroed for VirtualFacts {
    const ZEROED: Self = Self {
        vtable: PackedCellSlice::empty(Cell::new(0)),
        primary_base: Link::null(),
        key_function: Link::null(),
        deleting_deallocator: Link::null(),
        secondary_bases: Cell::new(false),
        pure_count: Cell::new(0),
        group: Link::null(),
        virtual_bases: ListLink::none(),
        nvalign: Cell::new(0),
    };
}

impl CppDefault for VirtualFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl VirtualFacts {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        virtual_bases: ArenaSlice<'a, VirtualBase>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set_list(|f| &f.virtual_bases, virtual_bases);
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn vtable_size(&self) -> u32 {
        self.vtable.aux.get()
    }

    #[inline(always)]
    pub fn set_vtable_size(&self, size: u32) {
        self.vtable.aux.set(size);
    }

    #[inline(always)]
    pub fn has_vtable(&self) -> bool {
        !self.vtable.is_null()
    }

    #[inline(always)]
    pub fn vtable_slice(&self) -> &[VirtualSlot] {
        self.vtable.as_slice()
    }

    #[inline(always)]
    pub fn vtable_opt_slice(&self) -> Option<&[VirtualSlot]> {
        self.vtable.as_opt_slice()
    }

    #[inline(always)]
    pub fn vtable_ptr(&self) -> *const VirtualSlot {
        self.vtable.as_ptr()
    }

    #[inline(always)]
    pub fn pure_count(&self) -> u32 {
        self.pure_count.get()
    }

    #[inline(always)]
    pub fn set_pure_count(&self, count: u32) {
        self.pure_count.set(count);
    }

    #[inline(always)]
    pub fn virtual_bases_slice(&self) -> &[VirtualBase] {
        self.virtual_bases.as_slice()
    }

    #[inline(always)]
    pub fn virtual_bases_len(&self) -> u32 {
        self.virtual_bases.len()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VtableSegment {
    pub cls: crate::compat::arena_link::RefValueLink<ClassEntity>,
    pub base: ValueLink<BaseClass>,
    pub parent: u32,
    pub first_entry: u32,
    pub shared: bool,
    pub within: u32,
}
const _: () = assert!(
    size_of::<VtableSegment>() == urc_memory::host_layout(24, 32)
        && align_of::<VtableSegment>() == size_of::<usize>()
);

impl Zeroed for VtableSegment {
    const ZEROED: Self = Self {
        cls: ValueLink::null(),
        base: ValueLink::null(),
        parent: 0,
        first_entry: 0,
        shared: false,
        within: 0,
    };
}

impl CppDefault for VtableSegment {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VtableEntry {
    pub function: crate::compat::arena_link::RefValueLink<FunctionEntity>,
    pub kind: SlotKind,
    pub overrider: u32,
}
const _: () = assert!(
    size_of::<VtableEntry>() == urc_memory::host_layout(12, 16)
        && align_of::<VtableEntry>() == size_of::<usize>()
);

impl Zeroed for VtableEntry {
    const ZEROED: Self = Self {
        function: ValueLink::null(),
        kind: SlotKind::Function,
        overrider: 0,
    };
}

impl CppDefault for VtableEntry {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct VtableGroup {
    pub segments: ListLink<VtableSegment>,
    pub entries: ListLink<VtableEntry>,
}
const _: () = assert!(
    size_of::<VtableGroup>() == 4 * size_of::<usize>()
        && align_of::<VtableGroup>() == size_of::<usize>()
);

impl Zeroed for VtableGroup {
    const ZEROED: Self = Self {
        segments: ListLink::none(),
        entries: ListLink::none(),
    };
}

impl CppDefault for VtableGroup {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl VtableGroup {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        segments: ArenaSlice<'a, VtableSegment>,
        entries: ArenaSlice<'a, VtableEntry>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set_list(|g| &g.segments, segments);
        draft.set_list(|g| &g.entries, entries);
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn segments_slice(&self) -> &[VtableSegment] {
        self.segments.as_slice()
    }

    #[inline(always)]
    pub fn entries_slice(&self) -> &[VtableEntry] {
        self.entries.as_slice()
    }
}

pub fn VirtualBaseCount(cls: &ClassEntity) -> u32 {
    if let Some(virtuals) = cls.virtuals.get() {
        virtuals.virtual_bases.len()
    } else {
        0
    }
}

pub fn VirtualBases(cls: &ClassEntity) -> *const VirtualBase {
    if let Some(virtuals) = cls.virtuals.get() {
        virtuals.virtual_bases.as_ptr().cast_const()
    } else {
        std::ptr::null()
    }
}

/// The initialized, immutable virtual-base array published with the class.
pub fn VirtualBaseView(cls: &ClassEntity) -> &[VirtualBase] {
    cls.virtuals
        .get()
        .map_or(&[], |virtuals| virtuals.virtual_bases.as_slice())
}

pub fn NonVirtualAlignment(cls: &ClassEntity) -> u64 {
    if let Some(virtuals) = cls.virtuals.get()
        && !virtuals.virtual_bases.is_empty()
    {
        virtuals.nvalign.get()
    } else {
        cls.alignment.get()
    }
}
