//! Translation of dev/src/sema/declaration_records.h.
//! Scratch identities preserve their analyzer owner's lifetime; no graph borrow
//! spans a demand. Scalar storage remains indeterminate until source assignment.
#![forbid(unsafe_code)]
use super::ast_declarations_h::FunctionBody;
use super::ast_expressions_h::Expr;
use super::ast_names_h::{Name, NameComponentKind};
use super::ast_types_h::{DeclSpecifier, DeclaratorSuffix, ParameterClause};
use super::entity_records_h::{BaseClass, ClassEntity, DataMember, Entity, VariableEntity};
use super::function_records_h::FunctionEntity;
use super::identifier_table_h::Identifier;
use super::semantic_graph_h::{Binding, Scope};
use super::semantic_types_h::Type;
use crate::compat::arena_h::{ArenaNode, InArena, MonotonicArena};
use crate::compat::arena_link::{SameArenaLink, ValueLink};
use crate::compat::arena_slice::{ArenaSlice, OptChildList};
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::GraphRef;
use crate::compat::node::{DraftVal, Node, OptChild, RefNode};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, CppDefault};
use std::mem::MaybeUninit;

// What a decl-specifier-seq said.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Specifiers<'a> {
    // The type with its cv-qualifiers, the `auto` placeholder, or null when
    // no type specifier was written (constructors and similar).
    pub r#type: Option<&'a Type>,
    pub deduction: Option<&'a Type>,
    pub cv: u8,
    pub auto_type: bool,
    pub is_typedef: bool,
    pub is_friend: bool,
    pub is_extern: bool,
    pub is_static: bool,
    pub is_register: bool,
    pub quiet_c_extensions: bool,
    pub c_auto_storage: bool,
    pub is_constexpr: bool,
    pub is_consteval: bool,
    pub is_constinit: bool,
    pub is_inline: bool,
    pub is_virtual: bool,
    pub is_thread_local: bool,
    pub is_mutable: bool,
    pub is_explicit: bool,
    // A class-specifier or an enum-specifier with a body.
    pub defines: bool,
    // Another decl-specifier precedes the class or enum specifier.
    pub leading_specifiers: bool,
    // An elaborated-type-specifier or opaque-enum-declaration.
    pub elaborated: bool,
    // The GNU alignment of the typedef-name naming the type (0: none; see
    // Analyzer::alias_alignments_).
    pub alias_alignment: u32,
    pub location: u32,
    // explicit(constant-expression) (C++20's, which the course's grammar
    // accepts): its condition.
    pub explicit_condition: Option<Node<'a, Expr>>,
    // The class or enumeration a class-specifier, enum-specifier or
    // elaborated-type-specifier of the sequence named, and the line its
    // declaration printed (an unnamed class's waits for a declarator).
    pub declared: Option<ArenaNode<'a, Entity>>,
    pub declared_binding: Option<ArenaNode<'a, Binding>>,
    pub type_specifier: Option<RefNode<'a, DeclSpecifier>>,
    // NameLookup::dependent_uses before the sequence was analyzed: a
    // block-scope declaration whose analysis changed it declares a
    // dependent binding (see Binding::dependent).
    pub uses: u64,
    // Only present when the sequence contains GNU mode attributes.
    pub mode_specifiers: ArenaSlice<'a, DeclSpecifier>,
}
impl<'a> Specifiers<'a> {
    #[inline(always)]
    pub(super) const fn zeroed() -> Self {
        Self {
            r#type: None,
            deduction: None,
            cv: 0,
            auto_type: false,
            is_typedef: false,
            is_friend: false,
            is_extern: false,
            is_static: false,
            is_register: false,
            quiet_c_extensions: false,
            c_auto_storage: false,
            is_constexpr: false,
            is_consteval: false,
            is_constinit: false,
            is_inline: false,
            is_virtual: false,
            is_thread_local: false,
            is_mutable: false,
            is_explicit: false,
            defines: false,
            leading_specifiers: false,
            elaborated: false,
            alias_alignment: 0,
            location: 0,
            explicit_condition: None,
            declared: None,
            declared_binding: None,
            type_specifier: None,
            uses: 0,
            mode_specifiers: ArenaSlice::empty(),
        }
    }

    // C89 implicit declarations start with the value-initialized specifiers.
    #[inline]
    pub(super) fn implicit_external(ty: Option<&'a Type>) -> Self {
        let mut s = Self::zeroed();
        s.r#type = ty;
        s.is_extern = true;
        s
    }
}

impl CppDefault for Specifiers<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Actions introduced by a variably modified type, in source evaluation order.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RuntimeTypeEvaluationKind {
    ArrayBound,
    Operand,
    Sequence,
    Repeated,
}

#[repr(u8)]
pub enum RuntimeTypeEvaluationPayload {
    ArrayBound(ValueLink<Type>),
    Operand(OptChild<Expr>),
    Sequence(ValueLink<RuntimeTypeEvaluation>),
    Repeated(ValueLink<RepeatedTypeEvaluation>),
}

#[repr(C)]
pub struct RuntimeTypeEvaluation {
    pub payload: RuntimeTypeEvaluationPayload,
    pub next: SameArenaLink<RuntimeTypeEvaluation>,
}

const _: () = assert!(
    std::mem::size_of::<RuntimeTypeEvaluation>() == 3 * size_of::<usize>()
        && std::mem::align_of::<RuntimeTypeEvaluation>() == size_of::<usize>()
);

impl Zeroed for RuntimeTypeEvaluation {
    const ZEROED: Self = Self {
        payload: RuntimeTypeEvaluationPayload::ArrayBound(ValueLink::null()),
        next: SameArenaLink::null(),
    };
}

impl CppDefault for RuntimeTypeEvaluation {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl RuntimeTypeEvaluation {
    #[inline(always)]
    pub fn kind(&self) -> RuntimeTypeEvaluationKind {
        match &self.payload {
            RuntimeTypeEvaluationPayload::ArrayBound(_) => RuntimeTypeEvaluationKind::ArrayBound,
            RuntimeTypeEvaluationPayload::Operand(_) => RuntimeTypeEvaluationKind::Operand,
            RuntimeTypeEvaluationPayload::Sequence(_) => RuntimeTypeEvaluationKind::Sequence,
            RuntimeTypeEvaluationPayload::Repeated(_) => RuntimeTypeEvaluationKind::Repeated,
        }
    }

    #[inline(always)]
    pub fn alloc_array_bound<'a>(
        arena: MonotonicArena<'a>,
        array: &'a Type,
        next: Option<ArenaNode<'a, Self>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::new(Self {
            payload: RuntimeTypeEvaluationPayload::ArrayBound(ValueLink::null()),
            next: SameArenaLink::null(),
        });
        draft.set_value_link_ref(
            |e| match &e.payload {
                RuntimeTypeEvaluationPayload::ArrayBound(link) => link,
                _ => unreachable!(),
            },
            Some(array),
        );
        draft.set_same_link(|e| &e.next, next);
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn alloc_operand<'a>(
        arena: MonotonicArena<'a>,
        operand: Node<'a, Expr>,
        next: Option<ArenaNode<'a, Self>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::new(Self {
            payload: RuntimeTypeEvaluationPayload::Operand(OptChild::null()),
            next: SameArenaLink::null(),
        });
        draft.set_child(
            |e| match &e.payload {
                RuntimeTypeEvaluationPayload::Operand(child) => child,
                _ => unreachable!(),
            },
            Some(operand),
        );
        draft.set_same_link(|e| &e.next, next);
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn alloc_sequence<'a>(
        arena: MonotonicArena<'a>,
        sequence: Option<&'a Self>,
        next: Option<ArenaNode<'a, Self>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::new(Self {
            payload: RuntimeTypeEvaluationPayload::Sequence(ValueLink::null()),
            next: SameArenaLink::null(),
        });
        draft.set_value_link_ref(
            |e| match &e.payload {
                RuntimeTypeEvaluationPayload::Sequence(link) => link,
                _ => unreachable!(),
            },
            sequence,
        );
        draft.set_same_link(|e| &e.next, next);
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn alloc_repeated<'a>(
        arena: MonotonicArena<'a>,
        repeated: &'a RepeatedTypeEvaluation,
        next: Option<ArenaNode<'a, Self>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::new(Self {
            payload: RuntimeTypeEvaluationPayload::Repeated(ValueLink::null()),
            next: SameArenaLink::null(),
        });
        draft.set_value_link_ref(
            |e| match &e.payload {
                RuntimeTypeEvaluationPayload::Repeated(link) => link,
                _ => unreachable!(),
            },
            Some(repeated),
        );
        draft.set_same_link(|e| &e.next, next);
        arena.alloc_draft(draft)
    }
}

#[repr(C)]
pub struct RepeatedTypeEvaluation {
    pub sequence: ValueLink<RuntimeTypeEvaluation>,
    pub bounds: OptChildList<Expr>,
}

const _: () = assert!(
    std::mem::size_of::<RepeatedTypeEvaluation>() == 3 * size_of::<usize>()
        && std::mem::align_of::<RepeatedTypeEvaluation>() == size_of::<usize>()
);

impl Zeroed for RepeatedTypeEvaluation {
    const ZEROED: Self = Self {
        sequence: ValueLink::null(),
        bounds: OptChildList::none(),
    };
}

impl CppDefault for RepeatedTypeEvaluation {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl RepeatedTypeEvaluation {
    #[inline(always)]
    pub fn alloc_in<'a>(
        arena: MonotonicArena<'a>,
        sequence: &'a RuntimeTypeEvaluation,
        bounds: ArenaSlice<'a, OptChild<Expr>>,
    ) -> Result<ArenaNode<'a, Self>, BadAlloc> {
        let mut draft = DraftVal::<'a, Self>::zeroed();
        draft.set_value_link_ref(|r| &r.sequence, Some(sequence));
        draft.set_opt_child_list(|r| &r.bounds, bounds);
        arena.alloc_draft(draft)
    }
}

// A declarator's type and declarator-id.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclaratorInfo<'a> {
    pub r#type: Option<&'a Type>,
    // Null for an abstract declarator.
    pub name: Option<RefNode<'a, Name>>,
    // The scope a qualified declarator-id's nested-name-specifier names.
    pub qualifier: Option<ArenaNode<'a, Scope>>,
    // Where names after the declarator-id are looked up (3.4.3p3): the
    // declaration's scope, or the qualifier (bridged to the declaration's
    // template parameters).
    pub after: Option<ArenaNode<'a, Scope>>,
    // When the declarator declares a function: the parameter clause of that
    // function (not of a function type nested in its return type), and the
    // suffix holding it with its qualifiers and exception specification.
    pub parameters: Option<RefNode<'a, ParameterClause>>,
    pub function_suffix: Option<RefNode<'a, DeclaratorSuffix>>,
    // The suffix ending the whole declarator when it holds virt-specifiers
    // (9.2: a member-declarator's virt-specifier-seq follows its
    // declarator, the function's own suffix or, for `void (*f())() final`,
    // its return type's).
    pub virt_suffix: Option<RefNode<'a, DeclaratorSuffix>>,
    // When the declarator declares an array: its bound as written (null
    // for an omitted one).
    pub bound: Option<Node<'a, Expr>>,
    pub runtime_bounds: Option<ArenaNode<'a, RuntimeTypeEvaluation>>,
    pub location: u32,
    // A GNU asm label's symbol name (null for none).
    pub asm_label: Option<BorrowedCStr<'a>>,
    pub overloadable: bool,
}
impl<'a> DeclaratorInfo<'a> {
    #[inline(always)]
    pub(super) const fn zeroed() -> Self {
        Self {
            r#type: None,
            name: None,
            qualifier: None,
            after: None,
            parameters: None,
            function_suffix: None,
            virt_suffix: None,
            bound: None,
            runtime_bounds: None,
            location: 0,
            asm_label: None,
            overloadable: false,
        }
    }

    #[inline]
    pub(super) fn implicit_name(name: Option<RefNode<'a, Name>>, location: u32) -> Self {
        Self {
            r#type: None,
            name,
            qualifier: None,
            after: None,
            parameters: None,
            function_suffix: None,
            virt_suffix: None,
            bound: None,
            runtime_bounds: None,
            location,
            asm_label: None,
            overloadable: false,
        }
    }
}

impl CppDefault for DeclaratorInfo<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// The name a declaration declares: the lookup key and, for constructors,
// operators, conversion functions and destructors, the printed label.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclaredName<'a> {
    pub key: Option<&'a Identifier>,
    pub label: Option<BorrowedCStr<'a>>,
    pub kind: NameComponentKind,
}
impl CppDefault for DeclaredName<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// What a nested-name-specifier names: a namespace, class or scoped
// enumeration scope, or an unscoped enumeration (no scope of its own); or,
// in a template, a type that depends on a template parameter (whose
// members are known only in instantiations, 14.6.2).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamePrefix<'a> {
    pub scope: Option<GraphRef<'a, Scope>>,
    pub entity: Option<crate::compat::derived::GraphRef<'a, Entity>>,
    pub dependent: Option<&'a Type>,
}
impl NamePrefix<'_> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            scope: None,
            entity: None,
            dependent: None,
        }
    }
}
impl CppDefault for NamePrefix<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// A member function body, waiting for its outermost class to be complete
// (a complete-class context, 9.2p2).
// A member function's body, or (without a body) the default arguments of
// one of its declarations, waiting for the outermost class (9.2p2).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredBody<'a> {
    pub function: Option<ArenaNode<'a, FunctionEntity>>,
    pub r#type: Option<&'a Type>,
    pub parameters: Option<RefNode<'a, ParameterClause>>,
    pub body: Option<RefNode<'a, FunctionBody>>,
    // Where the function scope is printed, and where its lookup continues.
    pub print: Option<ArenaNode<'a, Scope>>,
    pub parent: Option<ArenaNode<'a, Scope>>,
    // Semantics mode: a non-static data member's brace-or-equal-initializer
    // (with a null function), typed in its complete class.
    pub member: Option<ArenaNode<'a, VariableEntity>>,
    // A constexpr static data member whose in-class initializer converts to
    // a base of a class being defined (with a null function): its constant
    // evaluated once the class is complete.
    pub constant: Option<InArena<'a, VariableEntity>>,
}
const _: () = assert!(
    std::mem::size_of::<DeferredBody<'_>>() == size_of::<[usize; 8]>()
        && std::mem::align_of::<DeferredBody<'_>>() == size_of::<usize>()
);
impl DeferredBody<'_> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            function: None,
            r#type: None,
            parameters: None,
            body: None,
            print: None,
            parent: None,
            member: None,
            constant: None,
        }
    }
}
impl CppDefault for DeferredBody<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// How constructors are considered for a class object's initialization:
// direct-initialization (13.3.1.3), copy-initialization by the converting
// constructors (13.3.1.3), from an expression of another type (13.3.1.4:
// the argument by standard conversions only, 13.3.3.1p4), and direct- and
// copy-list-initialization (13.3.1.7).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConstructionKind(pub u8);
impl ConstructionKind {
    pub const Direct: Self = Self(0);
    pub const Copy: Self = Self(1);
    pub const Converting: Self = Self(2);
    pub const DirectList: Self = Self(3);
    pub const CopyList: Self = Self(4);
}

// A trailing return type's prototype scope and the clause it belongs to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPrototype<'a> {
    pub clause: Option<RefNode<'a, ParameterClause>>,
    pub scope: Option<ArenaNode<'a, Scope>>,
}
impl PendingPrototype<'_> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            clause: None,
            scope: None,
        }
    }
}
impl CppDefault for PendingPrototype<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// An empty class subobject of the class being laid out, or a class
// subobject whose empty subobjects a layout search visits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptySubobject<'a> {
    pub r#type: Option<&'a ClassEntity>,
    pub offset: u64,
    // A complete object (a member's), whose virtual bases the walk visits.
    pub complete: bool,
}
impl EmptySubobject<'_> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self {
            r#type: None,
            offset: 0,
            complete: false,
        }
    }
}
impl CppDefault for EmptySubobject<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// What a search of a component's empty class subobjects does with them.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EmptyWalk(pub u8);
impl EmptyWalk {
    // Finds one of the type and offset of one placed before.
    pub const Conflict: Self = Self(0);
    // Records them all (an empty base's or empty member's).
    pub const Record: Self = Self(1);
    // Records those a later component can meet (a non-empty base's or a
    // member's): below Analyzer::empty_record_limit_, where an empty base
    // or empty potentially-overlapping member is tried first, or at or
    // past Analyzer::empty_record_tail_, the data size its placement
    // leaves (later components start there).
    pub const RecordReachable: Self = Self(2);
}

// A class waiting in Analyzer::lay_out for the classes its layout reads:
// the next base and member to look at.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutFrame<'a> {
    pub entity: &'a ClassEntity,
    pub base: Option<&'a BaseClass>,
    pub member: Option<&'a DataMember>,
}
impl CppDefault for LayoutFrame<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseValueRange {
    pub first: u128,
    pub last: u128,
}

// A switch statement being analyzed (semantics mode): its promoted
// condition type, whether it has a default label, and where its case values
// start on the analysis's stack of them.
#[repr(C)]
pub struct SwitchContext<'a> {
    pub r#type: Option<&'a Type>,
    pub has_default: bool,
    pub first_value: usize,
    pub wide_values: Vec<u128>,
    pub ranges: Vec<CaseValueRange>,
    // Automatic variables of the switch body in scope at this point whose
    // declarations a jump to a later label would bypass (6.7p3), and the
    // try blocks and handlers being analyzed where it began (15p2).
    pub initialized: u32,
    pub handled: u32,
}
impl CppDefault for SwitchContext<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// An expression operand waiting in the name walk's work list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingExpr<'a> {
    pub expr: Node<'a, Expr>,
    // An unevaluated operand (5p8): names are checked, nothing is odr-used.
    pub unevaluated: bool,
}
impl CppDefault for PendingExpr<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for RepeatedTypeEvaluation {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for RuntimeTypeEvaluation {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
