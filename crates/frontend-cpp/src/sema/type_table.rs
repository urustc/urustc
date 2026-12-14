//! Translation of dev/src/sema/type_table.h.
//! The monotonic arena is borrowed for `'g`, not owned. It outlives all demands
//! and returned types without rewind. Scratch persists for nested canonicalization.
#![forbid(unsafe_code)]
use super::flat_map_h::FlatMap;
use super::fundamental_type_h::{
    FundamentalType, FundamentalTypeSizeForTarget, kFundamentalTypeCount,
};
use super::semantic_types_h::Type;
use super::subobject_address_h::{
    SubobjectAddress, SubobjectAddressKey, UnionSelection, UnionSelectionKey,
};
use super::target_model_h::{DataLayout, Target, data_layout, is_i386};
use super::type_table_cpp::InternedTypeKey;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::node::Must as _;
use std::{cell::Cell, mem, ptr};

/// The interning table of a unit's types. `insert_storage` + `finish_insert` is
/// the only place a `Type` is published, in the table's monotonic `'g` arena,
/// setting the record's `canonical` and `unqualified` links to published records
/// of this table before any reference to the record leaves it. Every method
/// takes `&self`: the members that change after construction are `Cell`s,
/// `reentrant::Slot`s, or `PowerOfTwoZeroedSlots`, which keeps its power-of-two
/// mask privately and lends bounded `Cell` windows without runtime checks on
/// probes, so `&TypeTable<'g>` may be shared by every holder of the table.
///
/// An occupied slot in `slots_` holds `Some(&'g Type)` published by this table
/// alongside its 32-bit hash. `count_` only decides when insertion grows the
/// table.
// Owning fields are ordered in reverse C++ declaration order so Rust's forward
// field drop order destroys `c_unqualified_arrays_` -> `subobject_addresses_`
// -> `union_selections_` -> `scratch_` -> `slots_` without a custom Drop impl.
pub struct TypeTable<'g> {
    pub(super) arena_: MonotonicArena<'g>,
    pub(super) target_: Target,
    pub(super) count_: Cell<u32>,
    pub(super) fundamentals_: [Cell<Option<&'g Type>>; kFundamentalTypeCount as usize],
    pub(super) c_unqualified_arrays_: crate::compat::reentrant::Slot<
        FlatMap<InternedTypeKey<'g>, InternedTypeKey<'g>, InternedTypeHash>,
    >,
    pub(super) subobject_addresses_: crate::compat::reentrant::Slot<
        FlatMap<SubobjectAddressKey<'g>, ArenaNode<'g, SubobjectAddress>, SubobjectAddressHash>,
    >,
    pub(super) union_selections_: crate::compat::reentrant::Slot<
        FlatMap<UnionSelectionKey<'g>, ArenaNode<'g, UnionSelection>, UnionSelectionHash>,
    >,
    pub(super) scratch_: crate::compat::reentrant::Slot<Vec<&'g Type>>,
    pub(super) slots_: SlotStorage<'g>,
}

#[derive(Default)]
pub(super) struct UnionSelectionHash;

#[derive(Default)]
pub(super) struct SubobjectAddressHash;

#[derive(Default)]
pub(super) struct InternedTypeHash;

pub(super) type Slot<'g> = crate::compat::zeroed_slots::PairSlot<u32, Option<ArenaNode<'g, Type>>>;
const _: () = assert!(
    mem::size_of::<Slot<'_>>() == 2 * size_of::<usize>()
        && mem::align_of::<Slot<'_>>() == size_of::<usize>()
);

impl<'g> TypeTable<'g> {
    #[inline]
    pub const fn target(&self) -> Target {
        self.target_
    }

    #[inline]
    pub const fn layout(&self) -> DataLayout {
        data_layout(self.target_)
    }

    #[inline]
    pub fn fundamental_size(&self, ty: FundamentalType) -> u32 {
        FundamentalTypeSizeForTarget(ty, self.target_)
    }

    #[inline]
    pub fn fundamental(&self, r#type: FundamentalType) -> *const Type {
        self.fundamentals_[r#type.0 as usize]
            .get()
            .map_or(ptr::null(), ptr::from_ref)
    }

    #[inline]
    pub fn fundamental_ref(&self, r#type: FundamentalType) -> Option<&'g Type> {
        self.fundamentals_[r#type.0 as usize].get()
    }

    #[inline]
    pub(super) fn fundamental_record(&self, kind: FundamentalType) -> Option<&'g Type> {
        self.fundamental_ref(kind)
    }

    #[inline]
    pub fn size_type(&self) -> *const Type {
        self.fundamental(if is_i386(self.target_) {
            FundamentalType::UnsignedInt
        } else {
            FundamentalType::UnsignedLongInt
        })
    }

    #[inline]
    pub fn size_type_ref(&self) -> &'g Type {
        self.fundamental_ref(if is_i386(self.target_) {
            FundamentalType::UnsignedInt
        } else {
            FundamentalType::UnsignedLongInt
        })
        .must()
    }

    #[inline]
    pub fn size(&self) -> u32 {
        self.count_.get()
    }
}

// These rows have valid all-zero fields (`None` for `Option<&'g Type>`) and no
// destructor. The interner allocates its power-of-two slots before publishing
// the table and has no empty owner.
pub(super) type SlotStorage<'g> =
    crate::compat::zeroed_slots::PowerOfTwoZeroedSlots<Slot<'g>, false>;
