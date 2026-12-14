//! Translation of dev/src/sema/subobject_address.h.
#![forbid(unsafe_code)]

use super::entity_records_h::DataMember;
use super::semantic_types_h::Type;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{EitherSlice, EitherSliceDraft};
use crate::compat::node::DraftVal;
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;
use std::ptr;

#[repr(C)]
pub struct UnionSelection {
    pub outer: Link<UnionSelection>,
    pub member: Link<DataMember>,
    pub offset: i64,
}
impl Zeroed for UnionSelection {
    const ZEROED: Self = Self {
        outer: Link::null(),
        member: Link::null(),
        offset: 0,
    };
}
impl CppDefault for UnionSelection {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionSelectionKey<'a> {
    pub outer: Option<&'a UnionSelection>,
    pub member: Option<&'a DataMember>,
    pub offset: i64,
}
impl PartialEq for UnionSelectionKey<'_> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        opt_ptr_eq(self.outer, other.outer)
            && opt_ptr_eq(self.member, other.member)
            && self.offset == other.offset
    }
}
impl Eq for UnionSelectionKey<'_> {}
impl CppDefault for UnionSelectionKey<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl UnionSelection {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        key: &UnionSelectionKey<'a>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_node(Self {
            outer: Link::null(),
            member: Link::null(),
            offset: key.offset,
        }));
        node.set_link_ref(|u| &u.outer, key.outer);
        node.set_link_ref(|u| &u.member, key.member);
        Ok(node)
    }

    #[inline(always)]
    pub fn key(&self) -> UnionSelectionKey<'_> {
        UnionSelectionKey {
            outer: self.outer.get(),
            member: self.member.get(),
            offset: self.offset,
        }
    }
}

#[repr(C)]
pub struct SubobjectNameStep {
    pub member: Link<DataMember>,
    pub index: u64,
}
impl Zeroed for SubobjectNameStep {
    const ZEROED: Self = Self {
        member: Link::null(),
        index: 0,
    };
}
impl CppDefault for SubobjectNameStep {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubobjectNameStepDraft<'a> {
    pub member: Option<&'a DataMember>,
    pub index: u64,
}
impl CppDefault for SubobjectNameStepDraft<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubobjectAddressKey<'a> {
    pub referent: Option<&'a Type>,
    pub variant: Option<&'a UnionSelection>,
    pub offset: i64,
    pub one_past: bool,
    pub storage: Option<&'a Type>,
}
impl PartialEq for SubobjectAddressKey<'_> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        opt_ptr_eq(self.referent, other.referent)
            && opt_ptr_eq(self.variant, other.variant)
            && self.offset == other.offset
            && self.one_past == other.one_past
            && opt_ptr_eq(self.storage, other.storage)
    }
}
impl Eq for SubobjectAddressKey<'_> {}
impl CppDefault for SubobjectAddressKey<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl SubobjectAddressKey<'_> {
    #[inline(always)]
    pub fn whole_object(&self) -> bool {
        opt_ptr_eq(self.referent, self.storage)
            && self.variant.is_none()
            && self.offset == 0
            && !self.one_past
    }
}

const SUBOBJECT_PATH_UNDESCRIBED: u8 = 0;
const SUBOBJECT_PATH_DESCRIBED: u8 = 1;
const SUBOBJECT_PATH_UNNAMED: u8 = 2;

#[repr(C)]
pub struct SubobjectAddress {
    pub referent: Link<Type>,
    pub variant: Link<UnionSelection>,
    pub offset: i64,
    pub one_past: bool,
    name_path_state: Cell<u8>,
    pub storage: Link<Type>,
    name_path: EitherSlice<SubobjectNameStep, ()>,
}

const _: () = {
    assert!(
        std::mem::size_of::<UnionSelection>() == urc_memory::host_layout(16, 24)
            && std::mem::align_of::<UnionSelection>() == 8
    );
    assert!(
        std::mem::size_of::<UnionSelectionKey<'_>>() == urc_memory::host_layout(16, 24)
            && std::mem::align_of::<UnionSelectionKey<'_>>() == 8
    );
    assert!(
        std::mem::size_of::<SubobjectNameStep>() == 16
            && std::mem::align_of::<SubobjectNameStep>() == 8
    );
    assert!(
        std::mem::size_of::<SubobjectNameStepDraft<'_>>() == 16
            && std::mem::align_of::<SubobjectNameStepDraft<'_>>() == 8
    );
    assert!(
        std::mem::size_of::<SubobjectAddressKey<'_>>() == urc_memory::host_layout(24, 40)
            && std::mem::align_of::<SubobjectAddressKey<'_>>() == 8
    );
    assert!(
        std::mem::size_of::<SubobjectAddress>() == urc_memory::host_layout(40, 56)
            && std::mem::align_of::<SubobjectAddress>() == 8
    );
};

#[inline(always)]
fn opt_ptr_eq<T>(a: Option<&T>, b: Option<&T>) -> bool {
    a.map_or(ptr::null(), ptr::from_ref) == b.map_or(ptr::null(), ptr::from_ref)
}

impl SubobjectAddress {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        key: &SubobjectAddressKey<'a>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_node(Self {
            referent: Link::null(),
            variant: Link::null(),
            offset: key.offset,
            one_past: key.one_past,
            name_path_state: Cell::new(SUBOBJECT_PATH_UNDESCRIBED),
            storage: Link::null(),
            name_path: EitherSlice::empty(),
        }));
        node.set_link_ref(|a| &a.referent, key.referent);
        node.set_link_ref(|a| &a.variant, key.variant);
        node.set_link_ref(|a| &a.storage, key.storage);
        Ok(node)
    }

    #[inline(always)]
    pub fn key(&self) -> SubobjectAddressKey<'_> {
        SubobjectAddressKey {
            referent: self.referent.get(),
            variant: self.variant.get(),
            offset: self.offset,
            one_past: self.one_past,
            storage: self.storage.get(),
        }
    }

    #[inline(always)]
    pub fn whole_object(&self) -> bool {
        self.referent.ptr() == self.storage.ptr()
            && self.variant.is_null()
            && self.offset == 0
            && !self.one_past
    }

    #[inline(always)]
    pub fn is_undescribed(&self) -> bool {
        self.name_path_state.get() == SUBOBJECT_PATH_UNDESCRIBED
    }

    #[inline(always)]
    pub fn is_unnamed(&self) -> bool {
        self.name_path_state.get() == SUBOBJECT_PATH_UNNAMED
    }

    #[inline(always)]
    pub fn set_unnamed(&self) {
        self.name_path_state.set(SUBOBJECT_PATH_UNNAMED);
    }

    /// Copy `steps` into `arena` (preserving C++ `Arena::copy_array`'s exact
    /// allocation request) and publish the described path on `target`.
    #[inline]
    pub fn set_described_path_in<'a>(
        arena: MonotonicArena<'a>,
        target: &'a Self,
        steps: &[SubobjectNameStepDraft<'a>],
    ) -> Result<(), BadAlloc> {
        let copied = crate::compat::cpp_try!(arena.alloc_draft_slice_with(steps.len(), |i| {
            let mut d = DraftVal::<SubobjectNameStep>::zeroed();
            d.set_link_ref(|s| &s.member, steps[i].member);
            d.set(|s| &s.index, steps[i].index);
            d
        }))
        .publish_slice();
        arena
            .own_ref(target)
            .set_either_slice(|a| &a.name_path, EitherSliceDraft::from_left(copied));
        target.name_path_state.set(SUBOBJECT_PATH_DESCRIBED);
        Ok(())
    }

    #[inline(always)]
    pub fn described_path(&self) -> Option<&[SubobjectNameStep]> {
        if self.name_path_state.get() == SUBOBJECT_PATH_DESCRIBED {
            self.name_path.as_left()
        } else {
            None
        }
    }
}

#[inline(always)]
pub fn SubobjectOf(argument: &Type) -> Option<&SubobjectAddress> {
    argument.params.as_extra()
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for UnionSelection {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
