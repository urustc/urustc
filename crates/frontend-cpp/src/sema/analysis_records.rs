//! Translation of dev/src/sema/analysis_records.h.
#![forbid(unsafe_code)]
use super::ast_expressions_h::LambdaExpr;
use super::coroutine_records_h::CoroutineFacts;
use super::entity_records_h::{BaseClass, ClassEntity, DataMember, Entity};
use super::function_records_h::{ClosureFacts, FunctionEntity};
use super::identifier_table_h::Identifier;
use super::semantic_graph_h::{Binding, Scope};
use super::semantic_types_h::Type;
use super::small_list_h::SmallList;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::Node;
use crate::compat::zeroed::Zeroed;
use crate::compat::{CppDefault, byte_string::StringError, process, reentrant::Slot};
use std::mem::MaybeUninit;
use std::num::NonZeroU32;
// The declared function body belongs to analyzer_calls.cpp, whose other bodies
// remain pending. This re-export preserves the header declaration identity.
pub use super::analyzer_calls_cpp::DeferredBuiltinName;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QualifiedNameWords<'a> {
    pub first: u32,
    pub end: u32,
    pub arguments: u32,
    pub count: u32,
    pub pattern: Option<&'a ClassEntity>,
}
const _: () = assert!(
    std::mem::size_of::<QualifiedNameWords<'_>>() == urc_memory::host_layout(20, 24)
        && std::mem::align_of::<QualifiedNameWords<'_>>() == size_of::<usize>()
);
impl CppDefault for QualifiedNameWords<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyContext<'a> {
    pub function: Option<&'a FunctionEntity>,
    pub result: Option<&'a Type>,
    pub this_type: Option<&'a Type>,
    pub coroutine: Option<ArenaNode<'a, CoroutineFacts>>,
    pub loops: u32,
    pub handled: u32,
    pub first_label: usize,
    pub first_goto: usize,
    pub pattern: bool,
    pub static_local_initializer: bool,
    pub deduce_result: bool,
    pub deduced: bool,
    pub undeduced: bool,
    pub placeholder: Option<&'a Type>,
    pub lambda: Option<NonZeroU32>,
    pub try_parent: Option<ArenaNode<'a, Scope>>,
    pub default_argument_parent: Option<ArenaNode<'a, Scope>>,
    pub constructor_handlers: bool,
    pub constexpr_lambda_ineligible: bool,
    pub closure_context: Option<GraphRef<'a, Entity>>,
    pub default_argument: u32,
}
impl BodyContext<'_> {
    #[inline(always)]
    pub const fn zeroed() -> Self {
        Self {
            function: None,
            result: None,
            this_type: None,
            coroutine: None,
            loops: 0,
            handled: 0,
            first_label: 0,
            first_goto: 0,
            pattern: false,
            static_local_initializer: false,
            deduce_result: false,
            deduced: false,
            undeduced: false,
            placeholder: None,
            lambda: None,
            try_parent: None,
            default_argument_parent: None,
            constructor_handlers: false,
            constexpr_lambda_ineligible: false,
            closure_context: None,
            default_argument: 0,
        }
    }
}
impl CppDefault for BodyContext<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingGoto<'a> {
    pub label: &'a Identifier,
    pub location: u32,
    pub scope: Option<&'a Scope>,
    pub initialized: u32,
}
impl CppDefault for PendingGoto<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Candidate<'a> {
    pub function: Option<ArenaNode<'a, FunctionEntity>>,
    pub first: u32,
    pub from_template: bool,
    // Bit 0 marks a rewritten comparison and bit 1 marks a reversed one.
    pub comparison: u8,
    pub incompatible_pointer: bool,
}
const _: () = assert!(
    std::mem::size_of::<Candidate<'_>>() == urc_memory::host_layout(12, 16)
        && std::mem::align_of::<Candidate<'_>>() == size_of::<usize>()
);
impl Candidate<'_> {
    #[inline(always)]
    pub const fn zeroed() -> Self {
        Self {
            function: None,
            first: 0,
            from_template: false,
            comparison: 0,
            incompatible_pointer: false,
        }
    }
}
impl Zeroed for Candidate<'_> {
    const ZEROED: Self = Self::zeroed();
}
impl CppDefault for Candidate<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingAccess<'a> {
    pub binding: &'a Binding,
    pub naming: &'a ClassEntity,
    pub object: Option<&'a ClassEntity>,
    pub scope: &'a Scope,
    pub location: u32,
}
impl CppDefault for PendingAccess<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFrame<'a> {
    pub entity: ArenaNode<'a, ClassEntity>,
    pub base: Option<&'a BaseClass>,
    pub member: Option<&'a DataMember>,
}
impl CppDefault for CopyFrame<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
pub type PendingLabel<'a> = PendingGoto<'a>;
#[repr(C)]
pub struct LambdaFrame<'a> {
    pub closure: Option<ArenaNode<'a, ClassEntity>>,
    pub facts: Option<ArenaNode<'a, ClosureFacts>>,
    pub expr: Option<Node<'a, LambdaExpr>>,
    pub this_captured: bool,
    pub this_copied: bool,
    pub sealed: bool,
    pub captures: SmallList<GraphRef<'a, Entity>, 8>,
}
impl LambdaFrame<'_> {
    /// The unsealed local frame. sealed_frame writes the inactive scalar
    /// fields before any reader receives a token to a published frame.
    pub(super) fn unsealed() -> Self {
        Self {
            closure: None,
            facts: None,
            expr: None,
            this_captured: false,
            this_copied: false,
            sealed: false,
            captures: SmallList::new(),
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution(pub u8);
impl Resolution {
    pub const Selected: Self = Self(0);
    pub const NoViable: Self = Self(1);
    pub const Ambiguous: Self = Self(2);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ordering(pub u8);
impl Ordering {
    pub const Call: Self = Self(0);
    pub const CallInserting: Self = Self(1);
    pub const FunctionType: Self = Self(2);
}

pub struct QualifiedNameFrame<'s, 'a> {
    records: &'s Slot<Vec<QualifiedNameWords<'a>>>,
    pub first: usize,
}
impl<'s, 'a> QualifiedNameFrame<'s, 'a> {
    pub fn new(records: &'s Slot<Vec<QualifiedNameWords<'a>>>) -> Self {
        Self {
            records,
            first: records.len(),
        }
    }
}
impl Drop for QualifiedNameFrame<'_, '_> {
    fn drop(&mut self) {
        // Keep the source resize, including value initialization if it grows.
        if let Err(error) = self.records.resize(
            self.first,
            QualifiedNameWords {
                first: 0,
                end: 0,
                arguments: 0,
                count: 0,
                pattern: None,
            },
        ) {
            process::terminate(StringError::Allocation(error));
        }
    }
}
