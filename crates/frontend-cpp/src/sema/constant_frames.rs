//! Translation of dev/src/sema/constant_frames.h.
//! Analyzer-owned stacks survive nested evaluations; records borrow graph and
//! rewind-pool storage via lifetime-checked handles and `TaggedPoolAddr`s.
#![forbid(unsafe_code)]

use crate::ast_expressions_h::Expr;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::node::Node;
use crate::compat::reentrant::Slot;
use crate::compat::rewind_pool::{PoolMark, TaggedPoolAddr};
use crate::compat::zeroed::Zeroed;
use crate::constant_values_h::{ConstPlace, ConstValueDraft};
use crate::entity_records_h::{DataMember, Entity};
use crate::expression_facts_h::{Conversion, ExprFacts};
use crate::function_records_h::FunctionEntity;
use crate::pointer_map_h::PointerMap;
use crate::semantic_types_h::Type;
use std::mem::MaybeUninit;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstObject<'a> {
    pub value: TaggedPoolAddr,
    pub r#type: Option<&'a Type>,
    pub generation: u32,
    // One-based position in the full-expression cleanup stack.
    pub temporary: u32,
}
impl CppDefault for ConstObject<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstLocal<'a> {
    pub entity: Option<GraphRef<'a, Entity>>,
    pub place: ConstPlace<'a>,
}
impl CppDefault for ConstLocal<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstResult<'a> {
    pub target: Option<ConstPlace<'a>>,
    pub place: ConstPlace<'a>,
    pub value: ConstValueDraft<'a>,
    pub held: TaggedPoolAddr,
}
impl<'a> ConstResult<'a> {
    #[inline(always)]
    pub const fn zero() -> Self {
        Self {
            target: None,
            place: ConstPlace::zero(),
            value: ConstValueDraft::zero(),
            held: TaggedPoolAddr::NULL,
        }
    }
}
impl CppDefault for ConstResult<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstFrame<'a> {
    pub function: Option<&'a FunctionEntity>,
    pub has_this: bool,
    pub self_place: ConstPlace<'a>,
    pub first_local: usize,
    pub peak_depth: usize,
}
impl CppDefault for ConstFrame<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstArgument<'a> {
    pub expr: Option<Node<'a, Expr>>,
    pub conversion: Option<&'a Conversion>,
    pub bound: bool,
    pub place: ConstPlace<'a>,
    pub valued: bool,
    pub value: ConstValueDraft<'a>,
}
impl<'a> ConstArgument<'a> {
    #[inline(always)]
    pub const fn zero() -> Self {
        Self {
            expr: None,
            conversion: None,
            bound: false,
            place: ConstPlace::zero(),
            valued: false,
            value: ConstValueDraft::zero(),
        }
    }
}
impl CppDefault for ConstArgument<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstSwap<'a> {
    pub node: Node<'a, Expr>,
    pub converted: Option<&'a ExprFacts>,
    pub original: Option<&'a ExprFacts>,
}
impl CppDefault for ConstSwap<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct MemberSpan {
    pub start: i64,
    pub size: i64,
    pub member: Link<DataMember>,
}
const _: () =
    assert!(std::mem::size_of::<MemberSpan>() == 24 && std::mem::align_of::<MemberSpan>() == 8);
impl Zeroed for MemberSpan {
    const ZEROED: Self = Self {
        start: 0,
        size: 0,
        member: Link::null(),
    };
}
impl CppDefault for MemberSpan {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanTable<'a> {
    pub spans: &'a [MemberSpan],
    pub empties: &'a [MemberSpan],
    pub empty_extent: i64,
}
const _: () = assert!(
    std::mem::size_of::<SpanTable<'_>>() == urc_memory::host_layout(24, 40)
        && std::mem::align_of::<SpanTable<'_>>() == 8
);
impl CppDefault for SpanTable<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstRegion {
    pub objects: usize,
    pub locals: usize,
    pub mark: PoolMark,
    pub mutable_allocations: usize,
}
impl CppDefault for ConstRegion {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Reverse physical order gives Rust the source reverse declaration drop order.
/// The evaluations' stacks. **Constant stacks shared**: the analyzer holds one
/// (`Analyzer::constant_stacks_`) for every evaluation of its unit, and a nested
/// evaluation started from the analyzer while an outer one runs pushes onto and
/// pops from the same stacks and reads the outer's objects.
pub struct ConstantStacks<'a> {
    pub(super) span_tables: Slot<Vec<SpanTable<'a>>>,
    pub(super) span_index: Slot<PointerMap>,
    pub(super) generation: Slot<u32>,
    pub(super) active: Slot<usize>,
    swaps: Slot<Vec<ConstSwap<'a>>>,
    pub(super) frames: Slot<Vec<ConstFrame<'a>>>,
    pub(super) locals: Slot<Vec<ConstLocal<'a>>>,
    pub(super) objects: Slot<Vec<ConstObject<'a>>>,
}
impl<'a> ConstantStacks<'a> {
    pub fn new() -> Self {
        let objects = Slot::new(Vec::new());
        let locals = Slot::new(Vec::new());
        let frames = Slot::new(Vec::new());
        let swaps = Slot::new(Vec::new());
        let active = Slot::new(0);
        let generation = Slot::new(0);
        let span_index = Slot::new(PointerMap::new());
        let span_tables = Slot::new(Vec::new());
        Self {
            span_tables,
            span_index,
            generation,
            active,
            swaps,
            frames,
            locals,
            objects,
        }
    }

    #[inline(always)]
    pub(super) fn swap_count(&self) -> usize {
        self.swaps.len()
    }

    #[inline(always)]
    pub(super) fn swap_at(&self, index: usize) -> ConstSwap<'a> {
        self.swaps.at(index)
    }

    #[inline(always)]
    pub(super) fn last_swap(&self) -> Option<ConstSwap<'a>> {
        self.swaps.last()
    }

    #[inline(always)]
    pub(super) fn pop_swap(&self) -> Option<ConstSwap<'a>> {
        self.swaps.pop()
    }

    #[inline(always)]
    pub(super) fn push_swap(&self, swap: ConstSwap<'a>) -> Result<(), crate::compat::BadAlloc> {
        self.swaps.push(swap)
    }

    #[inline(always)]
    pub(super) fn truncate_swaps(&self, len: usize) {
        self.swaps.truncate(len);
    }
}
impl Default for ConstantStacks<'_> {
    fn default() -> Self {
        Self::new()
    }
}
impl CppDefault for ConstantStacks<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self::new())
    }
}
