//! Translation of dev/src/sema/constant_c_array.h.
#![forbid(unsafe_code)]

use super::c_initializer_h::{CInitializer, CInitializerProjection};
use super::constant_values_h::ConstValue;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::mem::MaybeUninit;

#[repr(C)]
pub struct CArrayPatch {
    pub value: Link<ConstValue>,
    pub lower: Link<CArrayPatch>,
    pub upper: Link<CArrayPatch>,
}
const _: () = assert!(
    std::mem::size_of::<CArrayPatch>() == 3 * size_of::<usize>()
        && std::mem::align_of::<CArrayPatch>() == size_of::<usize>()
);

impl Zeroed for CArrayPatch {
    const ZEROED: Self = Self {
        value: Link::null(),
        lower: Link::null(),
        upper: Link::null(),
    };
}

impl CArrayPatch {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        value: Option<&'a ConstValue>,
        lower: Option<&'a Self>,
        upper: Option<&'a Self>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_zeroed_node::<Self>());
        node.set_link_ref(|p| &p.value, value);
        node.set_link_ref(|p| &p.lower, lower);
        node.set_link_ref(|p| &p.upper, upper);
        Ok(node)
    }
}

#[repr(C)]
pub struct CArrayConstant {
    pub initializer: Link<CInitializer>,
    pub prefix: Link<ConstValue>,
    pub patches: Link<CArrayPatch>,
    pub previous: Link<CArrayConstant>,
    pub same_variants: Link<CArrayConstant>,
}
const _: () = assert!(
    std::mem::size_of::<CArrayConstant>() == 5 * size_of::<usize>()
        && std::mem::align_of::<CArrayConstant>() == size_of::<usize>()
);

impl Zeroed for CArrayConstant {
    const ZEROED: Self = Self {
        initializer: Link::null(),
        prefix: Link::null(),
        patches: Link::null(),
        previous: Link::null(),
        same_variants: Link::null(),
    };
}

impl CArrayConstant {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        initializer: Option<GraphRef<'a, CInitializer>>,
        prefix: Option<&'a ConstValue>,
        patches: Option<&'a CArrayPatch>,
        previous: Option<&'a Self>,
        same_variants: Option<&'a Self>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let node = crate::compat::cpp_try!(arena.alloc_zeroed_node::<Self>());
        node.set_link_graph(|c| &c.initializer, initializer);
        node.set_link_ref(|c| &c.prefix, prefix);
        node.set_link_ref(|c| &c.patches, patches);
        node.set_link_ref(|c| &c.previous, previous);
        node.set_link_ref(|c| &c.same_variants, same_variants);
        Ok(node)
    }

    #[inline(always)]
    pub fn variant_source(&self) -> &Self {
        self.same_variants.get().unwrap_or(self)
    }

    #[inline(always)]
    pub fn has_layers(&self) -> bool {
        !self.previous.is_null()
            || self
                .initializer
                .get()
                .is_some_and(|plan| plan.projection != CInitializerProjection::None)
    }
}

pub fn VisitCArrayPatches<'a, E>(
    patch: Option<&'a CArrayPatch>,
    first: u64,
    limit: u64,
    visit: &mut impl FnMut(u64, u64, &'a ConstValue) -> Result<bool, E>,
) -> Result<bool, E> {
    let Some(patch) = patch else {
        return Ok(true);
    };
    if let Some(value) = patch.value.get() {
        return visit(first, limit, value);
    }
    let mid = first + (limit - first) / 2;
    Ok(VisitCArrayPatches(patch.lower.get(), first, mid, visit)?
        && VisitCArrayPatches(patch.upper.get(), mid, limit, visit)?)
}

impl CppDefault for CArrayConstant {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for CArrayPatch {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for CArrayConstant {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for CArrayPatch {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
