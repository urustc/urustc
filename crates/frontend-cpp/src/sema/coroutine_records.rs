//! Translation of dev/src/sema/coroutine_records.h.
#![forbid(unsafe_code)]
use super::ast_expressions_h::Expr;
use super::ast_types_h::Initializer;
use super::entity_records_h::{Entity, VariableEntity};
use super::function_records_h::FunctionEntity;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_link::{Link, ValueLink};
use crate::compat::arena_slice::PackedCellSlice;
use crate::compat::node::{DraftVal, Node, OptChild, OptRef};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(C)]
pub struct CoroutineParameterCopy {
    pub parameter: ValueLink<Entity>,
    pub constructor: crate::compat::arena_link::RefValueLink<FunctionEntity>,
    pub initializer: OptRef<Initializer>,
}

const _: () = assert!(
    std::mem::size_of::<CoroutineParameterCopy>() == 3 * size_of::<usize>()
        && std::mem::align_of::<CoroutineParameterCopy>() == size_of::<usize>()
);

impl Zeroed for CoroutineParameterCopy {
    const ZEROED: Self = Self {
        parameter: ValueLink::null(),
        constructor: ValueLink::null(),
        initializer: OptRef::null(),
    };
}

impl CppDefault for CoroutineParameterCopy {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct CoroutineAwait {
    pub source: OptChild<Expr>,
    pub awaiter: crate::compat::arena_link::RefLink<VariableEntity>,
    pub ready: OptChild<Expr>,
    pub suspend: OptChild<Expr>,
    pub resume: OptChild<Expr>,
    pub transfer: OptChild<Expr>,
}

const _: () = assert!(
    std::mem::size_of::<CoroutineAwait>() == 6 * size_of::<usize>()
        && std::mem::align_of::<CoroutineAwait>() == size_of::<usize>()
);

impl Zeroed for CoroutineAwait {
    const ZEROED: Self = Self {
        source: OptChild::null(),
        awaiter: Link::null(),
        ready: OptChild::null(),
        suspend: OptChild::null(),
        resume: OptChild::null(),
        transfer: OptChild::null(),
    };
}

impl CppDefault for CoroutineAwait {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CoroutineAwait {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        source: Option<Node<'a, Expr>>,
        awaiter: Option<&'a VariableEntity>,
        ready: Option<Node<'a, Expr>>,
        suspend: Option<Node<'a, Expr>>,
        resume: Option<Node<'a, Expr>>,
        transfer: Option<Node<'a, Expr>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set_child(|a| &a.source, source);
        draft.set_link_ref(|a| &a.awaiter, awaiter);
        draft.set_child(|a| &a.ready, ready);
        draft.set_child(|a| &a.suspend, suspend);
        draft.set_child(|a| &a.resume, resume);
        draft.set_child(|a| &a.transfer, transfer);
        arena.alloc_draft(draft)
    }
}

#[repr(C)]
pub struct CoroutineFacts {
    pub promise: Link<VariableEntity>,
    pub object: Link<VariableEntity>,
    pub promise_initializer: Link<Initializer>,
    pub parameter_copies: PackedCellSlice<CoroutineParameterCopy>,
    pub allocate: Link<FunctionEntity>,
    pub deallocate: Link<FunctionEntity>,
    pub allocation_arguments: PackedCellSlice<OptChild<Expr>>,
    pub return_on_allocation_failure: Link<Expr>,
    pub handle: Link<VariableEntity>,
    pub return_object: Link<Expr>,
    pub unhandled_exception: Link<Expr>,
    pub return_void: Link<Expr>,
    pub initial: Link<CoroutineAwait>,
    pub r#final: Link<CoroutineAwait>,
    // An await operand can contain another await that updates this flag
    // while the enclosing analysis still borrows the published record.
    pub resume_transfer: Cell<bool>,
}

const _: () = assert!(
    std::mem::size_of::<CoroutineFacts>() == 17 * size_of::<usize>()
        && std::mem::align_of::<CoroutineFacts>() == size_of::<usize>()
);

impl Zeroed for CoroutineFacts {
    const ZEROED: Self = Self {
        promise: Link::null(),
        object: Link::null(),
        promise_initializer: Link::null(),
        parameter_copies: PackedCellSlice::empty(()),
        allocate: Link::null(),
        deallocate: Link::null(),
        allocation_arguments: PackedCellSlice::empty(()),
        return_on_allocation_failure: Link::null(),
        handle: Link::null(),
        return_object: Link::null(),
        unhandled_exception: Link::null(),
        return_void: Link::null(),
        initial: Link::null(),
        r#final: Link::null(),
        resume_transfer: Cell::new(false),
    };
}

impl CppDefault for CoroutineFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
