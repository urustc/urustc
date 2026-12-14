//! Sparse initializer records and syntax queries from dev/src/sema/c_initializer.h.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{BracedInitList, Expr, FunctionalCastExpr, LiteralExpr, ParenExpr};
use super::entity_records_h::DataMember;
use super::semantic_types_h::Type;
use crate::compat::arena_h::{ArenaNode, ExtTag, ExtendedRecord, MonotonicArena};
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{EitherSlice, EitherSliceDraft, PackedCellSlice};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;

pub(super) use super::c_designated_initialization_cpp::{CInitializerOf, CInitializerOperand};

#[inline(always)]
pub(super) fn c_initializer_operand(value: Node<'_, Expr>) -> Node<'_, Expr> {
    let mut value = value;
    while let Some(paren) = value.downcast::<ParenExpr>() {
        value = paren.get().inner.get();
    }
    value
}

pub(super) fn CInitializerString(expr: Option<Node<'_, Expr>>) -> Option<Node<'_, LiteralExpr>> {
    let mut expr = c_initializer_operand(expr?);
    if let Some(braced) = expr.downcast::<BracedInitList>() {
        let [child] = braced.get().elements.as_slice() else {
            return None;
        };
        expr = c_initializer_operand(child.get().must());
    }
    expr.downcast::<LiteralExpr>()
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CInitializerProjection {
    None,
    Fields,
    NestedFields,
    Rectangles,
}
impl Zeroed for CInitializerProjection {
    const ZEROED: Self = Self::None;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CInitializerFieldKind {
    Value,
    SelectVariant,
    PreserveVariant,
    ResetVariant,
}
impl Zeroed for CInitializerFieldKind {
    const ZEROED: Self = Self::Value;
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CInitializerFieldMeta {
    pub kind: CInitializerFieldKind,
    pub through_union: bool,
}
impl Zeroed for CInitializerFieldMeta {
    const ZEROED: Self = Self {
        kind: CInitializerFieldKind::Value,
        through_union: false,
    };
}

#[repr(C)]
pub struct CInitializerRecordChild {
    pub initializer: Link<CInitializer>,
    pub member: Link<DataMember>,
    pub index: u64,
}
impl Zeroed for CInitializerRecordChild {
    const ZEROED: Self = Self {
        initializer: Link::null(),
        member: Link::null(),
        index: 0,
    };
}
impl CppDefault for CInitializerRecordChild {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct CInitializerArrayChild {
    pub initializer: Link<CInitializer>,
    pub limit: u64,
    pub index: u64,
}
impl Zeroed for CInitializerArrayChild {
    const ZEROED: Self = Self {
        initializer: Link::null(),
        limit: 0,
        index: 0,
    };
}
impl CppDefault for CInitializerArrayChild {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct CInitializer {
    pub r#type: Link<Type>,
    pub value: Link<Expr>,
    pub children: EitherSlice<CInitializerRecordChild, CInitializerArrayChild>,
    pub starts_value: Cell<bool>,
    pub has_spans: bool,
    pub repeat_value: bool,
    pub projection: CInitializerProjection,
    pub has_storage_extent: bool,
    pub ext_extent: ExtTag<CInitializer, u64, 1>,
    pub ext_fields: ExtTag<CInitializer, EitherSlice<CInitializerFieldSpans, ()>, 2>,
    pub ext_regions: ExtTag<CInitializer, EitherSlice<CInitializerRectangle, ()>, 3>,
}
impl Zeroed for CInitializer {
    const ZEROED: Self = Self {
        r#type: Link::null(),
        value: Link::null(),
        children: EitherSlice::empty(),
        starts_value: Cell::new(false),
        has_spans: false,
        repeat_value: false,
        projection: CInitializerProjection::None,
        has_storage_extent: false,
        ext_extent: ExtTag::new_base(0),
        ext_fields: ExtTag::new_base(0),
        ext_regions: ExtTag::new_base(0),
    };
}
impl CppDefault for CInitializer {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct CInitializerFieldSpans {
    pub member: Link<DataMember>,
    pub owner: Link<Type>,
    pub offset: u64,
    pub spans: PackedCellSlice<CInitializerArrayChild, CInitializerFieldMeta>,
}
impl Zeroed for CInitializerFieldSpans {
    const ZEROED: Self = Self {
        member: Link::null(),
        owner: Link::null(),
        offset: 0,
        spans: PackedCellSlice::empty(CInitializerFieldMeta::ZEROED),
    };
}
impl CppDefault for CInitializerFieldSpans {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl CInitializerFieldSpans {
    #[inline(always)]
    pub fn spans(&self) -> &[CInitializerArrayChild] {
        self.spans.as_slice()
    }

    #[inline(always)]
    pub fn kind(&self) -> CInitializerFieldKind {
        self.spans.aux.kind
    }

    #[inline(always)]
    pub fn through_union(&self) -> bool {
        self.spans.aux.through_union
    }
}

#[repr(C)]
pub struct CInitializerRectangle {
    pub initializer: Link<CInitializer>,
    pub row: u64,
    pub row_limit: u64,
    pub column: u64,
    pub column_limit: u64,
}
impl Zeroed for CInitializerRectangle {
    const ZEROED: Self = Self {
        initializer: Link::null(),
        row: 0,
        row_limit: 0,
        column: 0,
        column_limit: 0,
    };
}
impl CppDefault for CInitializerRectangle {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub type CInitializerWithStorageExtent = ExtendedRecord<CInitializer, u64>;
pub type CInitializerWithFields =
    ExtendedRecord<CInitializer, EitherSlice<CInitializerFieldSpans, ()>>;
pub type CInitializerWithRegions =
    ExtendedRecord<CInitializer, EitherSlice<CInitializerRectangle, ()>>;

const _: () = {
    assert!(std::mem::size_of::<CInitializer>() == urc_memory::host_layout(28, 40));
    assert!(std::mem::align_of::<CInitializer>() == size_of::<usize>());
    assert!(std::mem::size_of::<CInitializerRecordChild>() == urc_memory::host_layout(16, 24));
    assert!(std::mem::size_of::<CInitializerArrayChild>() == 24);
    assert!(std::mem::size_of::<CInitializerFieldSpans>() == urc_memory::host_layout(32, 40));
    assert!(std::mem::size_of::<CInitializerRectangle>() == 40);
    assert!(
        std::mem::size_of::<CInitializerWithStorageExtent>() == urc_memory::host_layout(40, 48)
    );
    assert!(std::mem::size_of::<CInitializerWithFields>() == urc_memory::host_layout(40, 56));
    assert!(std::mem::size_of::<CInitializerWithRegions>() == urc_memory::host_layout(40, 56));
};

impl CInitializer {
    #[inline(always)]
    pub fn replaces_value(&self) -> bool {
        self.starts_value.get() || !self.value.is_null()
    }

    #[inline(always)]
    pub fn record_children(&self) -> &[CInitializerRecordChild] {
        self.children.as_left().unwrap_or(&[])
    }

    #[inline(always)]
    pub fn array_children(&self) -> &[CInitializerArrayChild] {
        self.children.as_right().unwrap_or(&[])
    }

    #[inline(always)]
    pub fn storage_extent(node: GraphRef<'_, Self>) -> Option<u64> {
        node.extended_extra::<u64, 1>(|c| &c.ext_extent).copied()
    }

    #[inline(always)]
    pub fn field_spans(node: GraphRef<'_, Self>) -> Option<&[CInitializerFieldSpans]> {
        node.extended_extra::<EitherSlice<CInitializerFieldSpans, ()>, 2>(|c| &c.ext_fields)
            .and_then(EitherSlice::as_left)
    }

    #[inline(always)]
    pub fn rectangles(node: GraphRef<'_, Self>) -> Option<&[CInitializerRectangle]> {
        node.extended_extra::<EitherSlice<CInitializerRectangle, ()>, 3>(|c| &c.ext_regions)
            .and_then(EitherSlice::as_left)
    }

    #[inline(always)]
    pub fn alloc_plain<'a>(
        arena: MonotonicArena<'a>,
        draft: DraftVal<'a, Self>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn alloc_with_extent<'a>(
        arena: MonotonicArena<'a>,
        make_base: impl FnOnce() -> DraftVal<'a, Self>,
        extent: u64,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        arena.alloc_extended_draft::<Self, u64, 1>(
            make_base,
            |c| &c.ext_extent,
            DraftVal::from_copy(extent),
        )
    }

    #[inline(always)]
    pub fn alloc_with_fields<'a>(
        arena: MonotonicArena<'a>,
        make_base: impl FnOnce() -> DraftVal<'a, Self>,
        fields: &'a [CInitializerFieldSpans],
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut extra = DraftVal::<EitherSlice<CInitializerFieldSpans, ()>>::zeroed();
        extra.set_either_slice(|s| s, EitherSliceDraft::from_left(fields));
        arena.alloc_extended_draft::<Self, EitherSlice<CInitializerFieldSpans, ()>, 2>(
            make_base,
            |c| &c.ext_fields,
            extra,
        )
    }

    #[inline(always)]
    pub fn alloc_with_regions<'a>(
        arena: MonotonicArena<'a>,
        make_base: impl FnOnce() -> DraftVal<'a, Self>,
        regions: &'a [CInitializerRectangle],
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut extra = DraftVal::<EitherSlice<CInitializerRectangle, ()>>::zeroed();
        extra.set_either_slice(|s| s, EitherSliceDraft::from_left(regions));
        arena.alloc_extended_draft::<Self, EitherSlice<CInitializerRectangle, ()>, 3>(
            make_base,
            |c| &c.ext_regions,
            extra,
        )
    }
}

pub(super) fn StaticCompoundInitializer(
    expr: Option<Node<'_, Expr>>,
) -> Option<Node<'_, BracedInitList>> {
    let literal = c_initializer_operand(expr?).downcast::<FunctionalCastExpr>()?;
    if literal.compound_static.get() || literal.compound_static_copy.get() {
        literal.get().braced.get()
    } else {
        None
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for CInitializer {
    type Reach = crate::compat::arena_link::reach::Whole;
}

impl crate::compat::node::DraftCopy for CInitializerFieldSpans {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            member: crate::compat::arena_link::Link::null(),
            owner: crate::compat::arena_link::Link::null(),
            offset: src.offset,
            spans: crate::compat::arena_slice::PackedCellSlice::empty(src.spans.aux),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.member);
        links.link(|r| &r.owner);
        links.link(|r| &r.spans);
    }
}

impl crate::compat::node::DraftCopy for CInitializerRecordChild {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            initializer: crate::compat::arena_link::Link::null(),
            member: crate::compat::arena_link::Link::null(),
            index: src.index,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.initializer);
        links.link(|r| &r.member);
    }
}
