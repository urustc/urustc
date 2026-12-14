//! Translation of dev/src/sema/entity_records.h.
//! Arena records retain raw graph identities and source-owned syntax pointers.
//! No reference may span a demand that mutates a reachable record.
#![forbid(unsafe_code)]
use super::ast_expressions_h::Expr;
use super::ast_types_h::Initializer;
use super::binding_records_h::{BindingEntity, BindingFields};
use super::function_records_h::{
    AllocationRole, BuiltinFunction, CopyKind, FunctionEffect, FunctionEntity, FunctionFields,
};
use super::gnu_builtins_h::GnuBuiltin;
use super::identifier_table_h::Identifier;
use super::semantic_graph_h::{Binding, Scope};
use super::semantic_types_h::{Access, ConstantCell, Type};
use super::template_records_h::{
    AliasTemplateEntity, AliasTemplateFields, ClassTemplateFacts, ConceptEntity, ConceptFields,
    ConstraintPredicate, ConstraintPredicateFields, EnumTemplateFacts, PendingSubstitution,
    TemplateHead, VariableTemplateFacts,
};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualFacts;
use crate::compat::CppDefault;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::arena_link::{CStrLink, IdentityLink, Link, SameArenaLink, ValueLink};
use crate::compat::arena_slice::PackedCellSlice;
use crate::compat::bit_field::{BitField, BitFlag};
use crate::compat::byte_string::BorrowedCStr;
use crate::compat::derived::{
    EntityBase, EntityFamily, EntityMatch, EntityRecord as Record, ExactTagMatch, FamilySlot,
    GraphRef, KindTag, SafeDerived, StackEntity, VariantSlot,
};
use crate::compat::node::DraftVal;
use crate::compat::typed_key::LengthPrefixedTypedKeyLink;
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntityKind(pub u8);
impl EntityKind {
    pub const Namespace: Self = Self(0);
    pub const NamespaceAlias: Self = Self(1);
    pub const Class: Self = Self(2);
    pub const Enum: Self = Self(3);
    pub const Typedef: Self = Self(4);
    pub const Variable: Self = Self(5);
    pub const Function: Self = Self(6);
    pub const Enumerator: Self = Self(7);
    pub const Parameter: Self = Self(8);
    pub const TemplateParameter: Self = Self(9);
    pub const AliasTemplate: Self = Self(10);
    pub const Concept: Self = Self(11);
    pub const ConstraintPredicate: Self = Self(12);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FactState(pub u8);
impl FactState {
    pub const NotStarted: Self = Self(0);
    pub const InProgress: Self = Self(1);
    pub const Done: Self = Self(2);
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConstantState(pub u8);
impl ConstantState {
    pub const Unknown: Self = Self(0);
    pub const Evaluating: Self = Self(1);
    pub const Value: Self = Self(2);
    pub const None: Self = Self(3);
    pub const Floating: Self = Self(4);
    pub const Object: Self = Self(5);
}

/// The family of entity records. A record's kind (an `EntityKind`) and, for
/// the records that extend a kind's record, its variant are stamped in its
/// `Entity` base by the arena allocation that builds the whole record
/// (`compat::derived`), so the tag always names the record the base heads and
/// a checked downcast is a compare of it.
pub struct Entities;
impl EntityFamily for Entities {
    type Kind = EntityKind;

    #[inline(always)]
    fn kind(raw: u8) -> EntityKind {
        EntityKind(raw)
    }
}

// The variants of a kind: the records that extend the kind's own record.
const BINDING: u8 = 1;
const C_ANONYMOUS_FIELD: u8 = 2;
const PREDEFINED_NAME: u8 = 3;
const TEMPLATE_PARAMETER_OBJECT: u8 = 4;
const WIDE_ENUMERATOR: u8 = 1;

/// Which of an entity's two flags (`Entity::flags`) says that a C object or
/// parameter was explicitly declared with register storage. The other flag
/// is unused and stays false.
pub const C_REGISTER_STORAGE: usize = 0;

#[repr(C)]
pub struct EntityLinks {
    pub name: IdentityLink<Identifier>,
    // The scope the entity is a member of.
    pub owner: SameArenaLink<Scope>,
    // The entity's type: declared (and completed, for arrays), or the class
    // or enumeration type itself.
    pub r#type: Link<Type>,
}

/// Shared-reference invariant: after construction every field is a `Cell`
/// or a `Link` (the kind is written only while the record is built), and
/// no code ever creates a `&mut` to an entity or to any record that embeds one as its base. Any number of `&Entity` may
/// therefore be live while the graph is updated through other shared
/// references or raw identities, and safe code may take it by reference.
///
/// Lending a record with &* or as_ref also needs it live and of that type:
/// graph records are permanent arena allocations, a link read with get or
/// a raw graph pointer names a live one (Link::set's contract), and a
/// pointer read as a derived record names that record, as the C++
/// static_cast does. The same holds for Scope and Binding (their types
/// state the shared-reference invariant).
/// An unchecked access whose SAFETY comment says "shared sema records"
/// relies on these facts.
///
/// `kind()` is the kind the entity's record was made for; `flags()` holds
/// `C_REGISTER_STORAGE`, and the links are reached directly (`entity.name`).
pub type Entity = EntityBase<Entities, EntityLinks>;
const _: () = assert!(size_of::<Entity>() == 4 * size_of::<usize>());

#[inline(always)]
fn zeroed_entity() -> ([bool; 2], EntityLinks) {
    (
        [false; 2],
        EntityLinks {
            name: IdentityLink::null(),
            owner: SameArenaLink::null(),
            r#type: Link::null(),
        },
    )
}

/// The entity records `Analyzer::new_entity_node` allocates: `alloc_in`
/// builds the zeroed record of `kind` in the arena and panics, before any
/// request, on a kind that is not the record's.
pub trait EntityRecord: Sized + 'static {
    fn alloc_in<'g>(
        arena: MonotonicArena<'g>,
        kind: EntityKind,
    ) -> Result<ArenaNode<'g, Self>, crate::compat::BadAlloc>;

    fn entity_base(&self) -> &Entity;
}

/// Makes `$record` the record of the kinds `$kind`: the family's slot for
/// each, and `EntityRecord` over the zeroed `$parts`.
macro_rules! kind_record {
    ($record:ty, [$($kind:ident),+], $parts:expr, |$this:ident| $base:expr) => {
        $(
            impl FamilySlot<{ EntityKind::$kind.0 }> for Entities {
                type Record = $record;
            }
        )+
        impl EntityRecord for $record {
            #[inline(always)]
            fn alloc_in<'g>(
                arena: MonotonicArena<'g>,
                kind: EntityKind,
            ) -> Result<ArenaNode<'g, Self>, crate::compat::BadAlloc> {
                const KINDS: ExactTagMatch<Entities, $record> =
                    ExactTagMatch::EMPTY$(.with::<{ EntityKind::$kind.0 }>())+;
                arena.alloc_entity(KindTag::from_raw(kind.0), KINDS, $parts)
            }

            #[inline(always)]
            fn entity_base(&self) -> &Entity {
                let $this = self;
                $base
            }
        }
    };
}

/// Makes every record of the kinds `$kind` a `$record` to a checked
/// downcast: the kind's own record and each of its variants begin with one.
macro_rules! derived_kinds {
    ($record:ty, [$($kind:ident),+]) => {
        impl SafeDerived<Entities> for $record {
            const MATCH: EntityMatch<Entities, Self> =
                EntityMatch::NONE$(.kind::<{ EntityKind::$kind.0 }>())+;
        }
    };
}

/// Makes `$record` the record of variant `$variant` of `$kind`, and only
/// those records a `$record` to a checked downcast.
macro_rules! variant_record {
    ($record:ty, $kind:ident, $variant:ident) => {
        impl VariantSlot<{ EntityKind::$kind.0 }, $variant> for Entities {
            type Variant = $record;
        }
        impl SafeDerived<Entities> for $record {
            const MATCH: EntityMatch<Entities, Self> =
                EntityMatch::NONE.variant::<{ EntityKind::$kind.0 }, $variant>();
        }
    };
}

kind_record!(Entity, [Typedef, Parameter], zeroed_entity(), |entity| {
    entity
});

#[repr(C)]
pub struct NamespaceList {
    pub scope: Link<Scope>,
    pub next: Link<NamespaceList>,
    pub ordinal: Cell<u32>,
}
const _: () = assert!(size_of::<NamespaceList>() == 3 * size_of::<usize>());
impl NamespaceList {
    #[inline(always)]
    pub fn alloc_in<'g>(
        arena: MonotonicArena<'g>,
        scope: GraphRef<'g, Scope>,
        next: Option<&'g NamespaceList>,
        ordinal: u32,
    ) -> Result<ArenaNode<'g, Self>, crate::compat::BadAlloc> {
        let node = arena.alloc_node(Self {
            scope: Link::null(),
            next: Link::null(),
            ordinal: Cell::new(ordinal),
        })?;
        node.set_link_graph(|n| &n.scope, Some(scope));
        node.set_link_ref(|n| &n.next, next);
        Ok(node)
    }
}
impl CppDefault for NamespaceList {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct ClassList {
    pub entity: SameArenaLink<ClassEntity>,
    pub next: SameArenaLink<ClassList>,
}
const _: () = assert!(size_of::<ClassList>() == 2 * size_of::<usize>());
impl CppDefault for ClassList {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct NamespaceFields {
    pub scope: SameArenaLink<Scope>,
    // Enclosing namespaces (0 for the global namespace).
    pub depth: Cell<u32>,
    // The argument-dependent lookup that last associated it (3.4.2p2).
    pub association_mark: Cell<u32>,
    pub is_inline: Cell<bool>,
    // Unnamed, or nested in an unnamed namespace: its members have internal
    // linkage (3.5p4).
    pub internal: Cell<bool>,
    // Inline member namespaces, searched with this one by qualified lookup
    // (7.3.1p8).
    pub inline_members: Link<NamespaceList>,
}
pub type NamespaceEntity = Record<Entity, NamespaceFields>;
const _: () = assert!(size_of::<NamespaceEntity>() == urc_memory::host_layout(36, 64));
#[inline(always)]
fn zeroed_namespace() -> NamespaceFields {
    NamespaceFields {
        scope: SameArenaLink::null(),
        depth: Cell::new(0),
        association_mark: Cell::new(0),
        is_inline: Cell::new(false),
        internal: Cell::new(false),
        inline_members: Link::null(),
    }
}
kind_record!(
    NamespaceEntity,
    [Namespace],
    (zeroed_entity(), zeroed_namespace()),
    |record| &record.base
);
derived_kinds!(NamespaceEntity, [Namespace]);

#[repr(C)]
pub struct NamespaceAliasFields {
    pub target: Link<NamespaceEntity>,
}
pub type NamespaceAliasEntity = Record<Entity, NamespaceAliasFields>;
const _: () = assert!(size_of::<NamespaceAliasEntity>() == 5 * size_of::<usize>());
#[inline(always)]
fn zeroed_namespace_alias() -> NamespaceAliasFields {
    NamespaceAliasFields {
        target: Link::null(),
    }
}
kind_record!(
    NamespaceAliasEntity,
    [NamespaceAlias],
    (zeroed_entity(), zeroed_namespace_alias()),
    |record| &record.base
);
derived_kinds!(NamespaceAliasEntity, [NamespaceAlias]);

#[repr(C)]
pub struct BaseClass {
    pub base: ValueLink<ClassEntity>,
    pub is_virtual: Cell<bool>,
    // The base-specifier's access (11.2p2: private for a class, public
    // for a struct, by default).
    pub access: Cell<Access>,
    // The base-specifier depends on a template parameter (14.6.2p3: its
    // scope is not searched by unqualified lookup, in the template or any
    // of its specializations).
    pub dependent: Cell<bool>,
    // The base subobject's offset in bytes, once the class is laid out.
    pub offset: Cell<u64>,
    pub next: Link<BaseClass>,
}
const _: () = assert!(size_of::<BaseClass>() == urc_memory::host_layout(24, 32));
impl BaseClass {
    #[inline(always)]
    pub fn alloc_in<'g>(
        arena: MonotonicArena<'g>,
        base: GraphRef<'g, ClassEntity>,
        is_virtual: bool,
        access: Access,
        dependent: bool,
    ) -> Result<ArenaNode<'g, Self>, crate::compat::BadAlloc> {
        let mut draft = DraftVal::<'g, Self>::new(Self {
            base: ValueLink::null(),
            is_virtual: Cell::new(is_virtual),
            access: Cell::new(access),
            dependent: Cell::new(dependent),
            offset: Cell::new(0),
            next: Link::null(),
        });
        draft.set_value_link_graph(|b| &b.base, Some(base));
        arena.alloc_draft(draft)
    }

    #[inline(always)]
    pub fn class(&self) -> &ClassEntity {
        self.base.get().expect("base class")
    }

    #[inline(always)]
    pub fn entity(&self) -> &Entity {
        &self.class().base
    }

    #[inline(always)]
    pub fn handle(&self) -> GraphRef<'_, ClassEntity> {
        self.base.handle().expect("base class")
    }
}
impl CppDefault for BaseClass {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct DataMember {
    pub variable: Link<Entity>,
    // A bit-field's width; `bit_field` distinguishes width 0.
    pub width: Cell<u64>,
    pub bit_field: Cell<bool>,
    // The access its declaration gives it (standard-layout classes, 9p7).
    pub access: Cell<Access>,
    // [[no_unique_address]] (C++20's potentially-overlapping member, here
    // an extension): laid out as a base is, an empty one taking no space.
    pub overlapping: Cell<bool>,
    // GNU packed on the member itself (as a packed class packs each of its
    // members).
    pub packed: Cell<bool>,
    // The member's offset in bits, once the class is laid out.
    pub offset: Cell<u64>,
    // Its position among the class's non-static data members.
    pub ordinal: Cell<u32>,
    pub c_alignment: Cell<u32>,
    pub next: Link<DataMember>,
    // A bit-field's storage unit, once the class is laid out (Analyzer::
    // assign_bit_units): its first byte in the class and its size in bytes;
    // `unit_shared` when another unit or subobject overlaps it (it is only
    // read-modify-written, never stored blind or transferred whole);
    // `unit_split` the bytes of a packed field no single access holds, read
    // and written piecewise (0 otherwise).
    pub unit_offset: Cell<u64>,
    pub unit_bytes: Cell<u8>,
    pub unit_split: Cell<u8>,
    pub unit_shared: Cell<bool>,
}
const _: () = assert!(size_of::<DataMember>() == 64);
impl CppDefault for DataMember {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct InheritedConstructorBase {
    pub base: crate::compat::arena_link::RefLink<ClassEntity>,
    pub next: SameArenaLink<InheritedConstructorBase>,
}
const _: () = assert!(size_of::<InheritedConstructorBase>() == 2 * size_of::<usize>());

impl CppDefault for InheritedConstructorBase {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubobjectMutability {
    Unknown,
    None,
    Mutable,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubobjectValues {
    Unknown,
    None,
    Present,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CConstexprSubobjects {
    Unchecked,
    Allowed,
    Forbidden,
}

/// Shared by reference under Entity's shared-reference invariant: its
/// fields are `Cell`s and `Link`s and nothing creates a `&mut` to it.
#[repr(C)]
pub struct ClassFields {
    // The class-key of the first declaration, which the type's spelling uses.
    pub key: Cell<TokenKind>,
    // A local class: how many classes of its name its function declared
    // before it (the Itanium discriminator, 5.1.6; saturates); a closure
    // type: how many closure types of its parameter types its context
    // declared before it (the Itanium closure number plus one, 5.1.8).
    pub local_discriminator: Cell<u16>,
    // The class or a base declares a conversion function (12.3.2): the
    // filter before collecting them for a user-defined conversion.
    pub has_conversion_functions: Cell<bool>,
    // Semantics mode: the declaration state of the implicit copy and move
    // members (Done at once for a class that never gets them), and the copy
    // and move kinds its user-declared ones have (bits by CopyKind, known
    // at completion).
    pub copy_members: Cell<FactState>,
    pub declared_copy_kinds: Cell<u8>,
    // Whether it is a literal type (3.9p10), once established (see
    // Analyzer::literal_type): 0 unknown, 1 yes, 2 no, 3 being established.
    pub literal_state: Cell<u8>,
    pub subobject_mutability: Cell<SubobjectMutability>,
    pub subobject_values: Cell<SubobjectValues>,
    pub mutable_subobject_presence: Cell<SubobjectMutability>,
    // Declared with the class-virt-specifier final (9p3: it is no base).
    pub is_final: Cell<bool>,
    // It has a virtual table pointer (Itanium 2.4's dynamic class): it is
    // polymorphic or has a virtual base; known once complete.
    pub dynamic: Cell<bool>,
    // Some member has a brace-or-equal-initializer, directly or through
    // an anonymous member. In an anonymous class this also identifies
    // a variant member with an initializer (9.5p8).
    pub members_initialized: Cell<bool>,
    // A default member initializer is being typed (CWG1397).
    pub member_initializer_active: Cell<bool>,
    // This definition has a dependent base in its hierarchy, including a
    // local class in a function template. Set while analyzing its bases.
    pub dependent_bases: Cell<bool>,
    // An unnamed class's presentation name (for a typedef-named or
    // declarator-named class this is also `name`).
    pub label: CStrLink,
    // The member scope, once the class is being defined.
    pub scope: SameArenaLink<Scope>,
    pub complete: Cell<bool>,
    pub anonymous: Cell<bool>,
    pub polymorphic: Cell<bool>,
    // No non-static data members but zero-width bit-fields, no virtual
    // functions or bases, no non-empty bases (the Itanium ABI's empty
    // class), known once complete.
    pub empty: Cell<bool>,
    pub user_declared_constructor: Cell<bool>,
    // 8.5.1p1 disqualifies it as an aggregate: a user-provided constructor,
    // a private or protected non-static data member or a member's
    // brace-or-equal-initializer (bases and virtual functions apart).
    pub not_aggregate: Cell<bool>,
    // C++17 permits public, non-virtual base subobjects as aggregate elements.
    pub aggregate_bases: Cell<bool>,
    // Its declarations make it no POD for the purpose of layout (Itanium
    // ABI 1.1, C++03 9p4 as GCC and Clang read it for C++11): a
    // user-provided constructor, copy assignment operator or destructor, a
    // private or protected non-static data member, a member initializer or
    // a reference member. Bases, virtual functions and members of non-POD
    // class type are layout's to add.
    pub non_pod: Cell<bool>,
    // Layout facts: some empty class is a subobject (the class, a base or
    // a member's), and the non-virtual size (sizeof without the tail
    // padding a derived class may reuse; sizeof for a POD).
    pub contains_empty: Cell<bool>,
    pub nvsize: Cell<u64>,
    pub bases: Link<BaseClass>,
    pub last_base: SameArenaLink<BaseClass>,
    pub members: Link<DataMember>,
    pub last_member: SameArenaLink<DataMember>,
    pub base_count: Cell<u32>,
    pub member_count: Cell<u32>,
    // The defined implicit default constructor's scope (12.1p6), if any.
    pub implicit_default_constructor: Link<Scope>,
    pub layout: Cell<FactState>,
    // Layout fact: some subobject is volatile or a union (the class itself,
    // a base or a member), so zeroing it takes separate stores.
    pub contains_volatile_or_union: Cell<bool>,
    pub contains_volatile: Cell<bool>,
    // GNU packed: its members are laid out packed. The layout clears it
    // when a member of a non-POD class stays unpacked (as GCC does), so no
    // class containing this one packs it either.
    pub packed: Cell<bool>,
    // GNU may_alias: accesses to its members may read any object.
    pub may_alias: Cell<bool>,
    // A const object of the class may be default-initialized (8.5p6, CWG
    // 253), once established (see check_const_default).
    pub const_default_constructible: Cell<bool>,
    // C record constraints, accumulated in declaration order.
    pub c_has_named_member: Cell<bool>,
    pub c_contains_flexible_array: Cell<bool>,
    pub c_contains_nested_flexible_array: Cell<bool>,
    // The aggregate initialization that last value-initialized the class
    // as a member without an initializer (see aggregate_element).
    pub c_constexpr_subobjects: Cell<CConstexprSubobjects>,
    pub empty_list_mark: Cell<u32>,
    pub size: Cell<u64>,
    pub alignment: Cell<u64>,
    // Traversal mark of derivation queries (sema/conversions.h), and the
    // argument-dependent lookup that last associated the class (3.4.2p2).
    pub derivation_visit: Cell<u32>,
    pub association_mark: Cell<u32>,
    // Semantics mode: an unnamed class's stable presentation name
    // (`__local_typeN`, in definition order), the implicitly declared
    // default and copy constructors once needed (12.1p5, 12.8p7), and an
    // anonymous union's unnamed object (9.5p5).
    pub local_label: CStrLink,
    pub default_constructor: SameArenaLink<FunctionEntity>,
    pub storage: crate::compat::arena_link::RefLink<Binding>,
    // The implicitly declared copy and move constructors and assignment
    // operators (12.8p7, p9, p18, p20), declared on first demand (see
    // Analyzer::implicit_copy_members; null: user-declared, or a move
    // defined as deleted, which overload resolution ignores, p11, p23 as
    // amended by CWG 1402).
    pub copy_constructor: SameArenaLink<FunctionEntity>,
    pub move_constructor: SameArenaLink<FunctionEntity>,
    pub copy_assignment: SameArenaLink<FunctionEntity>,
    pub move_assignment: SameArenaLink<FunctionEntity>,
    // The destructor (12.4): the user-declared one, or the implicitly
    // declared one the class's completion declares.
    pub destructor: SameArenaLink<FunctionEntity>,
    // The classes whose friend declarations name it (11.3; the classes and
    // functions it befriends are in Analyzer::friendships_).
    pub befriending: SameArenaLink<ClassList>,
    // The alignment its alignment-specifiers request (7.6.2; 0 for none),
    // and the maximum alignment #pragma pack gives its members and bases
    // (0 for none).
    pub alignment_request: Cell<u32>,
    pub pack: Cell<u32>,
    // Only GNU aligned attributes request it: one weaker than the class's
    // natural alignment is ignored (GCC) rather than ill-formed (7.6.2p5).
    pub alignment_request_gnu: Cell<bool>,
    pub c_definition_active: Cell<bool>,
    // The definition's alignment, independent of a forward tag declaration.
    pub c_definition_alignment: Cell<u32>,
    // The direct bases whose constructors using-declarations inherit.
    pub inherits_constructors: SameArenaLink<InheritedConstructorBase>,
    // Semantics mode, a polymorphic class once complete: its virtual
    // facts (null for another class).
    pub virtuals: SameArenaLink<VirtualFacts>,
    // Templates: a class template, a member class of a templated
    // class, a specialization or a member class of one (null otherwise;
    // sema/template_records.h).
    pub templ: SameArenaLink<ClassTemplateFacts>,
}
pub type ClassEntity = Record<Entity, ClassFields>;
const _: () = assert!(size_of::<ClassEntity>() == urc_memory::host_layout(200, 288));
#[inline(always)]
fn zeroed_class() -> ClassFields {
    ClassFields {
        key: Cell::new(TokenKind(0)),
        local_discriminator: Cell::new(0),
        has_conversion_functions: Cell::new(false),
        copy_members: Cell::new(FactState::NotStarted),
        declared_copy_kinds: Cell::new(0),
        literal_state: Cell::new(0),
        subobject_mutability: Cell::new(SubobjectMutability::Unknown),
        subobject_values: Cell::new(SubobjectValues::Unknown),
        mutable_subobject_presence: Cell::new(SubobjectMutability::Unknown),
        is_final: Cell::new(false),
        dynamic: Cell::new(false),
        members_initialized: Cell::new(false),
        member_initializer_active: Cell::new(false),
        dependent_bases: Cell::new(false),
        label: CStrLink::null(),
        scope: SameArenaLink::null(),
        complete: Cell::new(false),
        anonymous: Cell::new(false),
        polymorphic: Cell::new(false),
        empty: Cell::new(false),
        user_declared_constructor: Cell::new(false),
        not_aggregate: Cell::new(false),
        aggregate_bases: Cell::new(false),
        non_pod: Cell::new(false),
        contains_empty: Cell::new(false),
        nvsize: Cell::new(0),
        bases: Link::null(),
        last_base: SameArenaLink::null(),
        members: Link::null(),
        last_member: SameArenaLink::null(),
        base_count: Cell::new(0),
        member_count: Cell::new(0),
        implicit_default_constructor: Link::null(),
        layout: Cell::new(FactState::NotStarted),
        contains_volatile_or_union: Cell::new(false),
        contains_volatile: Cell::new(false),
        packed: Cell::new(false),
        may_alias: Cell::new(false),
        const_default_constructible: Cell::new(false),
        c_has_named_member: Cell::new(false),
        c_contains_flexible_array: Cell::new(false),
        c_contains_nested_flexible_array: Cell::new(false),
        c_constexpr_subobjects: Cell::new(CConstexprSubobjects::Unchecked),
        empty_list_mark: Cell::new(0),
        size: Cell::new(0),
        alignment: Cell::new(0),
        derivation_visit: Cell::new(0),
        association_mark: Cell::new(0),
        local_label: CStrLink::null(),
        default_constructor: SameArenaLink::null(),
        storage: Link::null(),
        copy_constructor: SameArenaLink::null(),
        move_constructor: SameArenaLink::null(),
        copy_assignment: SameArenaLink::null(),
        move_assignment: SameArenaLink::null(),
        destructor: SameArenaLink::null(),
        befriending: SameArenaLink::null(),
        alignment_request: Cell::new(0),
        pack: Cell::new(0),
        alignment_request_gnu: Cell::new(false),
        c_definition_active: Cell::new(false),
        c_definition_alignment: Cell::new(0),
        inherits_constructors: SameArenaLink::null(),
        virtuals: SameArenaLink::null(),
        templ: SameArenaLink::null(),
    }
}
kind_record!(
    ClassEntity,
    [Class],
    (zeroed_entity(), zeroed_class()),
    |record| &record.base
);
derived_kinds!(ClassEntity, [Class]);

#[repr(C)]
pub struct EnumFields {
    pub scoped: Cell<bool>,
    // The enum-base was given (7.2p5); otherwise the underlying type is
    // chosen from the enumerator values when the definition is complete.
    pub fixed: Cell<bool>,
    pub defined: Cell<bool>,
    // Some enumerator is negative: without a fixed underlying type the
    // values of the enumeration then include negative ones (7.2p7).
    pub negative: Cell<bool>,
    pub definition_active: Cell<bool>,
    pub label: CStrLink,
    pub underlying: Link<Type>,
    // The enumerators' lookup scope (scoped enumerations); unscoped
    // enumerators are declared in the enclosing scope.
    pub scope: SameArenaLink<Scope>,
    pub definition: Link<super::ast_declarations_h::EnumSpecifier>,
    // A member enumeration of a templated class defined out of it, or of an
    // instance (null otherwise; sema/template_records.h).
    pub templ: SameArenaLink<EnumTemplateFacts>,
}
pub type EnumEntity = Record<Entity, EnumFields>;
const _: () = assert!(size_of::<EnumEntity>() == urc_memory::host_layout(44, 80));
#[inline(always)]
fn zeroed_enum() -> EnumFields {
    EnumFields {
        scoped: Cell::new(false),
        fixed: Cell::new(false),
        defined: Cell::new(false),
        negative: Cell::new(false),
        definition_active: Cell::new(false),
        label: CStrLink::null(),
        underlying: Link::null(),
        scope: SameArenaLink::null(),
        definition: Link::null(),
        templ: SameArenaLink::null(),
    }
}
kind_record!(
    EnumEntity,
    [Enum],
    (zeroed_entity(), zeroed_enum()),
    |record| &record.base
);
derived_kinds!(EnumEntity, [Enum]);

#[repr(C)]
pub struct VariableFields {
    pub defined: Cell<bool>,
    pub is_extern: Cell<bool>,
    pub is_static: Cell<bool>,
    // A non-static data member.
    pub member: Cell<bool>,
    // A const integral or reference variable's constant value, or a
    // constexpr floating one's (5.19p2), evaluated at its declaration.
    pub constant: Cell<ConstantState>,
    pub is_constexpr: Cell<bool>,
    // Not const in a const object (7.1.1p10, 9.3.2p3).
    pub is_mutable: Cell<bool>,
    // A bit-field member (9.6).
    pub bit_field: Cell<bool>,
    // Namespace-scope linkage facts of the first declaration: internal
    // linkage (3.5p3-p4), C language linkage (7.5), thread storage
    // duration (3.7.2).
    pub internal_linkage: Cell<bool>,
    pub c_linkage: Cell<bool>,
    // bit 0: is_thread_local
    // C++17's inline variable (hosted compilations): external even when
    // const, one object however many units define it (a weak definition
    // in each, initialized once, as a template's static data member is).
    // bit 1: is_inline
    // The inline definition belongs to the class declaration itself.
    // bit 2: inline_member_definition
    // GCC's __constinit: constant initialization, without const qualification.
    // bit 3: is_constinit
    // A non-static data member's brace-or-equal-initializer may throw (it
    // calls a function or constructor that is not non-throwing, 15.4p14).
    // bit 4: throwing_initializer
    // The typed default initializer binds a reference subobject to a temporary.
    // bit 5: temporary_reference_initializer
    // A class template instance's non-static data member whose
    // brace-or-equal-initializer is analyzed only when a constructor uses
    // it (14.7.1p1 as CWG 1396 reads it; see instantiate_member_initializer),
    // and whether a constructor's plan has used it.
    // bit 6: initializer_pending
    // bit 7: initializer_used
    // A non-static data member's brace-or-equal-initializer has been typed
    // (see Analyzer::member_default_initializer).
    // bit 8: initializer_typed
    // A static data member's in-class initializer evaluated again once the
    // outermost class is complete (see record_constant_initializer): until
    // then a constant expression reads its provisional value (see
    // ConstantInterpreter::provisional_value).
    // bit 9: constant_deferred
    // A C file-scope definition without an initializer, awaiting a full definition.
    // bit 10: c_tentative
    // bit 11: c_stack_pointer
    // A function's predefined __func__ (8.4.1p8), __FUNCTION__ or
    // __PRETTY_FUNCTION__: a PredefinedNameEntity. This flag and the three
    // below that name a variant are fixed when the record is built.
    // bit 12: predefined_name
    // A structured binding (a BindingEntity, sema/binding_records.h).
    // bit 13: structured_binding
    // C++14's variable introduced by an initialized lambda capture.
    // bit 14: init_capture
    // C++20's canonical const object denoted by a class-valued parameter:
    // a TemplateParameterObject.
    // bit 15: template_parameter_object
    // A C anonymous member's field seen from the enclosing record: a
    // CAnonymousField.
    // bit 16: c_anonymous_field
    // bit 17: c_scope_cleanup
    // bit 18: uninitialized
    // One-based physical register for a local assembly operand, zero if absent.
    // bit 19-23: asm_gpr
    // The C++ bit-fields above share one unit (see compat::bit_field).
    pub(super) bits: Cell<u32>,
    // The alignment a member's alignment-specifiers request (7.6.2).
    pub alignment_request: Cell<u32>,
    pub value: ConstantCell,
    // Semantics mode: the constructor its definition runs (a class object
    // default-, direct-, copy- or list-initialized by a constructor), or for
    // a non-static data member the one its brace-or-equal-initializer runs;
    // null when no constructor runs (aggregates, a class prvalue that
    // initializes the object itself, non-class types).
    pub constructor: crate::compat::arena_link::RefLink<FunctionEntity>,
    // A data member's brace-or-equal-initializer: a non-static member's
    // (9.2p4), typed in the complete class (9.2p2); a static member's
    // in-class one (9.4.2p3), which its namespace-scope definition takes.
    pub member_initializer: Link<Initializer>,
    // A non-static data member's layout record in its class.
    pub data_member: Link<DataMember>,
    // A static data member of a templated class or of an instance (null
    // otherwise; sema/template_records.h).
    pub templ: SameArenaLink<VariableTemplateFacts>,
}
// The C++ size: its bit-fields share one unit (`bits`), so every arena
// request for the record, and the reserved-bytes counter, match the C++.
pub type VariableEntity = Record<Entity, VariableFields>;
const _: () = assert!(size_of::<VariableEntity>() == urc_memory::host_layout(72, 104));
impl VariableFields {
    #[inline(always)]
    pub fn is_thread_local(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 0)
    }

    #[inline(always)]
    pub fn is_inline(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 1)
    }

    #[inline(always)]
    pub fn inline_member_definition(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 2)
    }

    #[inline(always)]
    pub fn is_constinit(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 3)
    }

    #[inline(always)]
    pub fn throwing_initializer(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 4)
    }

    #[inline(always)]
    pub fn temporary_reference_initializer(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 5)
    }

    #[inline(always)]
    pub fn initializer_pending(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 6)
    }

    #[inline(always)]
    pub fn initializer_used(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 7)
    }

    #[inline(always)]
    pub fn initializer_typed(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 8)
    }

    #[inline(always)]
    pub fn constant_deferred(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 9)
    }

    #[inline(always)]
    pub fn c_tentative(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 10)
    }

    #[inline(always)]
    pub fn c_stack_pointer(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 11)
    }

    #[inline(always)]
    pub fn init_capture(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 14)
    }

    #[inline(always)]
    pub fn c_scope_cleanup(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 17)
    }

    #[inline(always)]
    pub fn uninitialized(&self) -> BitFlag<'_, u32> {
        BitFlag::new(&self.bits, 18)
    }

    /// C++ `uint8_t asm_gpr : 5;` (a store keeps the low five bits).
    #[inline(always)]
    pub fn asm_gpr(&self) -> u8 {
        BitField::new(&self.bits, 19, 5).get() as u8
    }

    #[inline(always)]
    pub fn set_asm_gpr(&self, value: u8) {
        BitField::new(&self.bits, 19, 5).set(u32::from(value));
    }

    /// The zeroed fields of a plain variable (`variant` zero) or of the
    /// variable a variant's record begins with.
    #[inline(always)]
    fn zeroed(variant: u8) -> Self {
        Self {
            defined: Cell::new(false),
            is_extern: Cell::new(false),
            is_static: Cell::new(false),
            member: Cell::new(false),
            constant: Cell::new(ConstantState::Unknown),
            is_constexpr: Cell::new(false),
            is_mutable: Cell::new(false),
            bit_field: Cell::new(false),
            internal_linkage: Cell::new(false),
            c_linkage: Cell::new(false),
            bits: Cell::new(
                (u32::from(variant == PREDEFINED_NAME) << 12)
                    | (u32::from(variant == BINDING) << 13)
                    | (u32::from(variant == TEMPLATE_PARAMETER_OBJECT) << 15)
                    | (u32::from(variant == C_ANONYMOUS_FIELD) << 16),
            ),
            alignment_request: Cell::new(0),
            value: ConstantCell::null(),
            constructor: Link::null(),
            member_initializer: Link::null(),
            data_member: Link::null(),
            templ: SameArenaLink::null(),
        }
    }

    /// Whether this variable was allocated as a `PredefinedNameEntity`.
    #[inline(always)]
    pub fn is_predefined_name(&self) -> bool {
        BitFlag::new(&self.bits, 12).get()
    }

    /// Whether this variable was allocated as a `TemplateParameterObject`.
    #[inline(always)]
    pub fn is_template_parameter_object(&self) -> bool {
        BitFlag::new(&self.bits, 15).get()
    }

    #[inline(always)]
    pub fn is_structured_binding(&self) -> bool {
        BitFlag::new(&self.bits, 13).get()
    }

    /// Whether this variable was allocated as a `CAnonymousField`.
    #[inline(always)]
    pub fn is_c_anonymous_field(&self) -> bool {
        BitFlag::new(&self.bits, 16).get()
    }
}
kind_record!(
    VariableEntity,
    [Variable],
    (zeroed_entity(), VariableFields::zeroed(0)),
    |record| &record.base
);
derived_kinds!(VariableEntity, [Variable]);

/// Stack-allocated scratch `VariableEntity` (used by constant evaluation of
/// class template arguments): a whole record, as an arena's is.
#[repr(transparent)]
pub struct ScratchVariable(StackEntity<VariableEntity>);
const _: () = assert!(size_of::<ScratchVariable>() == size_of::<VariableEntity>());

impl ScratchVariable {
    #[inline(always)]
    pub fn new() -> Self {
        const KINDS: ExactTagMatch<Entities, VariableEntity> =
            ExactTagMatch::EMPTY.with::<{ EntityKind::Variable.0 }>();
        Self(StackEntity::new(
            KindTag::from_raw(EntityKind::Variable.0),
            KINDS,
            (zeroed_entity(), VariableFields::zeroed(0)),
        ))
    }

    #[inline(always)]
    pub fn variable(&self) -> &VariableEntity {
        &self.0
    }
}

impl Default for ScratchVariable {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl std::ops::Deref for ScratchVariable {
    type Target = VariableEntity;

    #[inline(always)]
    fn deref(&self) -> &VariableEntity {
        &self.0
    }
}

// A structured binding: allocated with the Variable kind, as the C++ record is.
variant_record!(BindingEntity, Variable, BINDING);
impl EntityRecord for BindingEntity {
    #[inline(always)]
    fn alloc_in<'g>(
        arena: MonotonicArena<'g>,
        kind: EntityKind,
    ) -> Result<ArenaNode<'g, Self>, crate::compat::BadAlloc> {
        assert!(
            kind == EntityKind::Variable,
            "BindingEntity requires EntityKind::Variable"
        );
        arena.alloc_entity_variant::<{ EntityKind::Variable.0 }, BINDING, Self>((
            (zeroed_entity(), VariableFields::zeroed(BINDING)),
            BindingFields {
                decomposition: Link::null(),
                index: Cell::new(0),
                referenced: Link::null(),
                member: Link::null(),
                initializer: Link::null(),
            },
        ))
    }

    #[inline(always)]
    fn entity_base(&self) -> &Entity {
        &self.base.base
    }
}

#[repr(C)]
pub struct AnonymousFieldLinks {
    pub object: Link<VariableEntity>,
    pub field: Link<VariableEntity>,
}
pub type CAnonymousField = Record<VariableEntity, AnonymousFieldLinks>;
const _: () = assert!(size_of::<CAnonymousField>() == urc_memory::host_layout(80, 120));
variant_record!(CAnonymousField, Variable, C_ANONYMOUS_FIELD);

/// Allocate the alias of `field`, a member of the anonymous member `object`,
/// in `scope`: a copy of the field's facts under its name.
#[inline(always)]
pub(super) fn alloc_anonymous_field_alias_in<'g>(
    arena: MonotonicArena<'g>,
    field: ArenaNode<'g, VariableEntity>,
    scope: ArenaNode<'g, Scope>,
    object: ArenaNode<'g, VariableEntity>,
) -> Result<ArenaNode<'g, CAnonymousField>, crate::compat::BadAlloc> {
    let src = field.as_ref();
    assert!(
        !src.is_structured_binding(),
        "anonymous field alias cannot copy a structured binding"
    );
    assert!(
        !src.is_predefined_name(),
        "anonymous field alias cannot copy a predefined name"
    );
    let alias = arena
        .alloc_entity_variant::<{ EntityKind::Variable.0 }, C_ANONYMOUS_FIELD, CAnonymousField>(
            (
                (
                    (
                        [src.base.flags()[C_REGISTER_STORAGE].get(), false],
                        EntityLinks {
                            name: IdentityLink::null(),
                            owner: SameArenaLink::null(),
                            r#type: Link::null(),
                        },
                    ),
                    VariableFields {
                        defined: Cell::new(src.defined.get()),
                        is_extern: Cell::new(src.is_extern.get()),
                        is_static: Cell::new(src.is_static.get()),
                        member: Cell::new(src.member.get()),
                        constant: Cell::new(src.constant.get()),
                        is_constexpr: Cell::new(src.is_constexpr.get()),
                        is_mutable: Cell::new(src.is_mutable.get()),
                        bit_field: Cell::new(src.bit_field.get()),
                        internal_linkage: Cell::new(src.internal_linkage.get()),
                        c_linkage: Cell::new(src.c_linkage.get()),
                        // The variant flags name a CAnonymousField; the rest are copied.
                        bits: Cell::new(
                            (src.bits.get() & !((1 << 12) | (1 << 13) | (1 << 15) | (1 << 16)))
                                | (1 << 16),
                        ),
                        alignment_request: Cell::new(src.alignment_request.get()),
                        value: ConstantCell::null(),
                        constructor: Link::null(),
                        member_initializer: Link::null(),
                        data_member: Link::null(),
                        templ: SameArenaLink::null(),
                    },
                ),
                AnonymousFieldLinks {
                    object: Link::null(),
                    field: Link::null(),
                },
            ),
        )?;
    alias.as_ref().base.value.set_bits(src.value.bits.get());
    alias.set_identity_link(|a| &a.base.value.r#type, src.value.type_ref());
    alias.set_identity_link(|a| &a.base.base.name, src.base.name.borrow());
    alias.set_same_link(|a| &a.base.base.owner, Some(scope));
    field.copy_link(|f| &f.base.r#type, alias, |a| &a.base.base.r#type);
    field.copy_link(|f| &f.constructor, alias, |a| &a.base.constructor);
    field.copy_link(
        |f| &f.member_initializer,
        alias,
        |a| &a.base.member_initializer,
    );
    field.copy_link(|f| &f.data_member, alias, |a| &a.base.data_member);
    field.copy_same_link(|f| &f.templ, alias, |a| &a.base.templ);
    alias.set_link(|a| &a.field, Some(field));
    alias.set_link(|a| &a.object, Some(object));
    Ok(alias)
}

#[inline(always)]
pub fn AnonymousFieldOf(
    member: GraphRef<'_, VariableEntity>,
) -> Option<GraphRef<'_, CAnonymousField>> {
    member.downcast::<CAnonymousField>()
}

// C++20's canonical const object of a class-valued template parameter, with
// the argument type it denotes.
#[repr(C)]
pub struct TemplateParameterObjectFields {
    pub argument: Link<Type>,
}
pub type TemplateParameterObject = Record<VariableEntity, TemplateParameterObjectFields>;
const _: () = assert!(size_of::<TemplateParameterObject>() == urc_memory::host_layout(80, 112));
variant_record!(TemplateParameterObject, Variable, TEMPLATE_PARAMETER_OBJECT);

/// Allocate a template-parameter object in `arena` with its `argument`.
#[inline(always)]
pub fn alloc_template_parameter_object_in<'g>(
    arena: MonotonicArena<'g>,
    argument: Option<&'g Type>,
) -> Result<ArenaNode<'g, VariableEntity>, crate::compat::BadAlloc> {
    let object = arena
        .alloc_entity_variant::<{ EntityKind::Variable.0 }, TEMPLATE_PARAMETER_OBJECT, TemplateParameterObject>((
            (
                zeroed_entity(),
                VariableFields::zeroed(TEMPLATE_PARAMETER_OBJECT),
            ),
            TemplateParameterObjectFields {
                argument: Link::null(),
            },
        ))?;
    object.set_link_ref(|o| &o.argument, argument);
    Ok(object.upcast())
}

/// The argument of a variable that is a `TemplateParameterObject`.
#[inline(always)]
pub fn template_parameter_object_argument(
    variable: GraphRef<'_, VariableEntity>,
) -> Option<&Link<Type>> {
    variable
        .downcast::<TemplateParameterObject>()
        .map(|object| &object.get().argument)
}

// A function's predefined name, with its text (null while the text depends
// on a template's arguments).
#[repr(C)]
pub struct PredefinedNameFields {
    pub text: CStrLink,
}
pub type PredefinedNameEntity = Record<VariableEntity, PredefinedNameFields>;
const _: () = assert!(size_of::<PredefinedNameEntity>() == urc_memory::host_layout(80, 112));
variant_record!(PredefinedNameEntity, Variable, PREDEFINED_NAME);

/// Allocate a predefined-name variable in `arena` with its `text`.
#[inline(always)]
pub fn alloc_predefined_name_in<'g>(
    arena: MonotonicArena<'g>,
    text: Option<BorrowedCStr<'g>>,
) -> Result<ArenaNode<'g, VariableEntity>, crate::compat::BadAlloc> {
    let name = arena
        .alloc_entity_variant::<{ EntityKind::Variable.0 }, PREDEFINED_NAME, PredefinedNameEntity>(
            (
                (zeroed_entity(), VariableFields::zeroed(PREDEFINED_NAME)),
                PredefinedNameFields {
                    text: CStrLink::null(),
                },
            ),
        )?;
    name.set_cstr_link(|n| &n.text, text);
    Ok(name.upcast())
}

/// The text of a variable that is a `PredefinedNameEntity`.
#[inline(always)]
pub fn predefined_name_text(variable: GraphRef<'_, VariableEntity>) -> Option<&CStrLink> {
    variable
        .downcast::<PredefinedNameEntity>()
        .map(|name| &name.get().text)
}

#[repr(C)]
pub struct EnumeratorFields {
    pub enumeration: Link<EnumEntity>,
    pub value: ConstantCell,
    pub argument: Link<Type>,
    // A template definition's value-dependent enumerator: `value` is only
    // its position until an instantiation (14.6.2.3).
    pub value_dependent: Cell<bool>,
    // A WideEnumeratorEntity, which holds the value's high word; fixed when
    // the record is built.
    wide: bool,
}
pub type EnumeratorEntity = Record<Entity, EnumeratorFields>;
const _: () = assert!(size_of::<EnumeratorEntity>() == urc_memory::host_layout(48, 72));
impl EnumeratorFields {
    #[inline(always)]
    fn zeroed(variant: u8) -> Self {
        Self {
            enumeration: Link::null(),
            value: ConstantCell::null(),
            argument: Link::null(),
            value_dependent: Cell::new(false),
            wide: variant == WIDE_ENUMERATOR,
        }
    }

    /// Whether this enumerator was allocated as a `WideEnumeratorEntity`.
    #[inline(always)]
    pub fn is_wide(&self) -> bool {
        self.wide
    }
}
kind_record!(
    EnumeratorEntity,
    [Enumerator],
    (zeroed_entity(), EnumeratorFields::zeroed(0)),
    |record| &record.base
);
derived_kinds!(EnumeratorEntity, [Enumerator]);

#[repr(C)]
pub struct WideEnumeratorFields {
    pub high: Cell<u64>,
}
pub type WideEnumeratorEntity = Record<EnumeratorEntity, WideEnumeratorFields>;
const _: () = assert!(size_of::<WideEnumeratorEntity>() == urc_memory::host_layout(56, 80));
variant_record!(WideEnumeratorEntity, Enumerator, WIDE_ENUMERATOR);

/// Allocate a wide enumerator in `arena` with the high 64-bit word of its
/// value.
#[inline(always)]
pub fn alloc_wide_enumerator_in<'g>(
    arena: MonotonicArena<'g>,
    high: u64,
) -> Result<ArenaNode<'g, EnumeratorEntity>, crate::compat::BadAlloc> {
    let wide = arena
        .alloc_entity_variant::<{ EntityKind::Enumerator.0 }, WIDE_ENUMERATOR, WideEnumeratorEntity>((
            (zeroed_entity(), EnumeratorFields::zeroed(WIDE_ENUMERATOR)),
            WideEnumeratorFields {
                high: Cell::new(high),
            },
        ))?;
    Ok(wide.upcast())
}

/// The high 64-bit word of an enumerator that is a `WideEnumeratorEntity`.
#[inline(always)]
pub fn wide_enumerator_high(enumerator: GraphRef<'_, EnumeratorEntity>) -> Option<u64> {
    enumerator
        .downcast::<WideEnumeratorEntity>()
        .map(|wide| wide.high.get())
}

#[repr(C)]
pub struct TemplateParameterFields {
    pub template_template: Cell<bool>,
    // A non-type parameter (or its positional entity), or a value
    // placeholder.
    pub non_type: Cell<bool>,
    // A template parameter pack (14.5.3p1).
    pub pack: Cell<bool>,
    // A decltype or value placeholder: the depth of the template heads
    // around its expression (see Analyzer::unsubstituted_depth).
    pub head_depth: Cell<u8>,
    pub depth: Cell<u16>,
    pub index: Cell<u16>,
    pub canonical: SameArenaLink<TemplateParameterEntity>,
    // A non-type parameter's declared type; a value placeholder's pointer
    // or reference parameter type, which its argument converts to (PA18,
    // 14.3.2p5; null for another or an unknown one).
    pub value_type: Link<Type>,
    pub qualifier: Link<Type>,
    pub expression: Link<Expr>,
    pub expression_scope: SameArenaLink<Scope>,
    // A decltype or value placeholder: the template parameter packs its
    // expression names outside nested pack expansions (a Pack of their
    // canonical types; null for none), which an expansion of a type naming
    // it expands (14.5.3p5), and those its nested expansions name (each
    // element of an expansion of one binds every element's name, see
    // Analyzer::substituted_value); and the non-type parameter its
    // expression names when it is just that name (an array bound deducing
    // it, 14.8.2.5p8), canonically.
    pub packs: Link<Type>,
    pub nested_packs: Link<Type>,
    pub named: crate::compat::arena_link::RefLink<TemplateParameterEntity>,
    // A template template-parameter: its own template parameter
    // list (a canonical one's, that of the first declaration of its
    // shape). A template template-parameter, or a dependent member
    // template-name `Q::template name` (`qualifier` non-null), as the
    // template of a dependent template-id: the class template that stands
    // for it (see Analyzer::stand_in_template), made on first use.
    pub template_head: SameArenaLink<TemplateHead>,
    pub stand_in: SameArenaLink<ClassEntity>,
    // A value (or decltype) placeholder substituted with arguments some of
    // which are still dependent: the placeholder and the
    // substitution it waits to apply (see Analyzer::substitute_value).
    pub pending: Link<PendingSubstitution>,
    // A keyed placeholder's structural key (sema/placeholder_words.h), its
    // word count first: the resolved structure of its operand, which the
    // lowering mangles (Itanium 5.1.6); null for an operand of its own.
    pub key: LengthPrefixedTypedKeyLink<Type, Entity, Identifier>,
    // A placeholder's declaration ordinal (its expression's definition
    // context, 14.6.4.2), and the type of `this` where it was made (a
    // member function's trailing return type, 5.1.1p3; null elsewhere).
    pub ordinal: Cell<u32>,
    // sizeof_packs: a placeholder whose operand (or a placeholder in it)
    // applies sizeof... to a parameter pack, nests an expansion of one, or
    // is not covered by its key: substituted for one element of an
    // expansion, it needs the whole pack too (see
    // Analyzer::substitute_value); friend_keyed: made for a friend
    // declaration in a class keyed in its namespace (see
    // Analyzer::namespace_friend_class_), whose scope gives no access;
    // fixed: a value placeholder whose operand names nothing dependent and
    // is not type-dependent, whose value (`fixed_value`, once evaluated for
    // the parameter type `fixed_target`) is the same in every
    // instantiation (see Analyzer::template_value).
    pub sizeof_packs: Cell<bool>,
    pub friend_keyed: Cell<bool>,
    pub fixed: Cell<bool>,
    pub fixed_value: Link<Type>,
    pub fixed_target: Link<Type>,
    pub this_type: Link<Type>,
    // A keyed placeholder: the positions (below 63) of the declarator
    // parameters its operand names, bit 63 set when they are known (see
    // Analyzer::note_named_parameter). An equivalent operand of another
    // template shares the first declaration's scope (14.5.6.1p5), whose
    // other parameters' types its substitution leaves alone.
    pub named_parameters: Cell<u64>,
}
pub type TemplateParameterEntity = Record<Entity, TemplateParameterFields>;
const _: () = assert!(size_of::<TemplateParameterEntity>() == urc_memory::host_layout(104, 176));
#[inline(always)]
fn zeroed_template_parameter() -> TemplateParameterFields {
    TemplateParameterFields {
        template_template: Cell::new(false),
        non_type: Cell::new(false),
        pack: Cell::new(false),
        head_depth: Cell::new(0),
        depth: Cell::new(0),
        index: Cell::new(0),
        canonical: SameArenaLink::null(),
        value_type: Link::null(),
        qualifier: Link::null(),
        expression: Link::null(),
        expression_scope: SameArenaLink::null(),
        packs: Link::null(),
        nested_packs: Link::null(),
        named: Link::null(),
        template_head: SameArenaLink::null(),
        stand_in: SameArenaLink::null(),
        pending: Link::null(),
        key: LengthPrefixedTypedKeyLink::null(),
        ordinal: Cell::new(0),
        sizeof_packs: Cell::new(false),
        friend_keyed: Cell::new(false),
        fixed: Cell::new(false),
        fixed_value: Link::null(),
        fixed_target: Link::null(),
        this_type: Link::null(),
        named_parameters: Cell::new(0),
    }
}
kind_record!(
    TemplateParameterEntity,
    [TemplateParameter],
    (zeroed_entity(), zeroed_template_parameter()),
    |record| &record.base
);
derived_kinds!(TemplateParameterEntity, [TemplateParameter]);

pub const kNamedParametersKnown: u64 = 1u64 << 63;
pub const kHeadsNone: u8 = 0xfe;
pub const kHeadsSeveral: u8 = 0xff;

pub fn IsPlaceholder(parameter: &TemplateParameterEntity) -> bool {
    !parameter.qualifier.is_null() || !parameter.expression.is_null()
}

pub fn DirectBoundParameter(bound: &Type) -> Option<&TemplateParameterEntity> {
    let parameter = bound.entity.get_as::<TemplateParameterEntity>()?;
    if IsPlaceholder(parameter) {
        parameter.named.get()
    } else {
        Some(parameter)
    }
}

// The records of the remaining kinds, defined beside their facts
// (function_records.h, template_records.h).

#[inline(always)]
fn zeroed_function() -> FunctionFields {
    FunctionFields {
        label: CStrLink::null(),
        defined: Cell::new(false),
        templated: Cell::new(false),
        member: Cell::new(false),
        is_virtual: Cell::new(false),
        constructor: Cell::new(false),
        destructor: Cell::new(false),
        deleted: Cell::new(false),
        trivial: Cell::new(false),
        signature: Link::null(),
        scope: SameArenaLink::null(),
        is_static: Cell::new(false),
        is_constexpr: Cell::new(false),
        implicit: Cell::new(false),
        inline_member: Cell::new(false),
        is_explicit: Cell::new(false),
        defaulted: Cell::new(false),
        no_inline: Cell::new(false),
        exception_spec: Cell::new(false),
        body: IdentityLink::null(),
        default_arguments: PackedCellSlice::empty(Cell::new(0)),
        demands: Link::null(),
        last_demand: SameArenaLink::null(),
        demand_mark: Cell::new(0),
        candidate_mark: Cell::new(0),
        demand_node: Link::null(),
        parameters: Link::null(),
        template_parameters: SameArenaLink::null(),
        primary: SameArenaLink::null(),
        befriending: SameArenaLink::null(),
        internal_linkage: Cell::new(false),
        c_linkage: Cell::new(false),
        is_inline: Cell::new(false),
        nothrow: Cell::new(false),
        builtin: Cell::new(BuiltinFunction::None),
        gnu_builtin: Cell::new(GnuBuiltin::None),
        builtin_variant: Cell::new(0),
        public_special_access: Cell::new(false),
        builtin_shapes: CStrLink::null(),
        builtin_scalar: Cell::new(false),
        builtin_masked: Cell::new(false),
        is_operator: Cell::new(false),
        operator_token: Cell::new(TokenKind(0)),
        operator_array: Cell::new(false),
        bits: Cell::new(0),
        noexcept_pending: Cell::new(false),
        definition_demanded: Cell::new(false),
        overrides_other_base: Cell::new(false),
        denotes: SameArenaLink::null(),
        inherited: Link::null(),
        inits: PackedCellSlice::empty(Cell::new(0)),
        copy_kind: Cell::new(CopyKind::None),
        synthesized: Cell::new(false),
        conversion: Cell::new(false),
        allocation: Cell::new(AllocationRole::None),
        alignment_parameter: Cell::new(0),
        placeholder_result: Cell::new(false),
        names_enclosing_statics: Cell::new(false),
        effects: Cell::new(FunctionEffect::Default),
        returns_nonnull: Cell::new(false),
        noalias_result: Cell::new(false),
        cold: Cell::new(false),
        inherits_full: Cell::new(false),
        inherits_virtual: Cell::new(false),
        friend_defaults: Cell::new(false),
        temporary_reference_initializer: Cell::new(false),
        definition_ordinal: Cell::new(0),
        definition_location: Cell::new(0),
        delegation: Link::null(),
        delegate: Link::null(),
        instantiated: Cell::new(false),
        explicit_instantiation: Cell::new(false),
        extern_instantiation: Cell::new(false),
        explicit_specialization: Cell::new(false),
        instantiation: Cell::new(FactState::NotStarted),
        pure: Cell::new(false),
        is_override: Cell::new(false),
        is_final: Cell::new(false),
        overridden: Link::null(),
        templ: SameArenaLink::null(),
    }
}
kind_record!(
    FunctionEntity,
    [Function],
    (zeroed_entity(), zeroed_function()),
    |record| &record.base
);
derived_kinds!(FunctionEntity, [Function]);

#[inline(always)]
fn zeroed_alias_template() -> AliasTemplateFields {
    AliasTemplateFields {
        head: SameArenaLink::null(),
        discarded: Cell::new(0),
        stand_in: SameArenaLink::null(),
    }
}
kind_record!(
    AliasTemplateEntity,
    [AliasTemplate],
    (zeroed_entity(), zeroed_alias_template()),
    |record| &record.base
);
derived_kinds!(AliasTemplateEntity, [AliasTemplate]);

#[inline(always)]
fn zeroed_constraint_predicate() -> ConstraintPredicateFields {
    ConstraintPredicateFields {
        trailing: Link::null(),
        prototype: Link::null(),
        this_type: Link::null(),
        head: SameArenaLink::null(),
        parameters: Link::null(),
        definition: Link::null(),
        type_constraints: PackedCellSlice::empty(Cell::new(0)),
        normalized: Link::null(),
        normalization_state: Cell::new(FactState::NotStarted),
    }
}
kind_record!(
    ConstraintPredicate,
    [ConstraintPredicate],
    (zeroed_entity(), zeroed_constraint_predicate()),
    |record| &record.base
);
// A concept is a constraint predicate (its record begins with one).
derived_kinds!(ConstraintPredicate, [ConstraintPredicate, Concept]);

kind_record!(
    ConceptEntity,
    [Concept],
    (
        (zeroed_entity(), zeroed_constraint_predicate()),
        ConceptFields {}
    ),
    |record| &record.base.base
);
derived_kinds!(ConceptEntity, [Concept]);

// Link reach (urc_memory::arena_link::LinkTarget). The entity records
// (`Entity` and every `Record<..>` over it) are leaf types whose reach the
// leaf fixes as `Whole`; these plain records are read through `&` only, so
// their links may be written from any shared reference.
impl crate::compat::arena_link::LinkTarget for DataMember {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for BaseClass {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for NamespaceList {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
