//! Translation of dev/src/sema/template_records.h.
//! Arena records retain graph identities and source-owned syntax links.
//! No reference may span a demand that mutates a reachable record.
#![forbid(unsafe_code)]
use super::ast_declarations_h::{ClassSpecifier, EnumSpecifier};
use super::ast_expressions_h::Expr;
use super::ast_names_h::Name;
use super::ast_types_h::{Initializer, TypeId};
pub use super::class_templates_cpp::{HasDefault, IsDependentMember};
use super::entity_records_h::{
    ClassEntity, Entity, EnumEntity, FactState, TemplateParameterEntity, VariableEntity,
};
use super::semantic_graph_h::{Binding, Scope};
use super::semantic_types_h::Type;
use super::small_list_h::SmallList;
use crate::compat::CppDefault;
use crate::compat::arena_link::{Link, SameArenaLink};
use crate::compat::arena_slice::{NullableArenaArrayRecord, PackedCellSlice, ParallelLinkGroup3};
use crate::compat::derived::EntityRecord;
use crate::compat::zeroed::Zeroed;
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TemplateRole(pub u8);
impl TemplateRole {
    pub const Template: Self = Self(0);
    pub const Pattern: Self = Self(1);
    pub const Specialization: Self = Self(2);
    pub const MemberInstance: Self = Self(3);
    pub const Partial: Self = Self(4);
}

/// A template's parameter list and its defaults.
///
/// `parameters` packs the parameter array pointer, parameter count (`len`),
/// first-declaration ordinal (`aux`), and the three parallel default arrays
/// (`defaults`, `default_values`, `default_scopes`) in 40 bytes, preserving the
/// exact 72-byte C++ record size while providing safe slice reads via
/// `ParallelLinkGroup3`.
#[repr(C)]
pub struct TemplateHead {
    // Packed parameter slice (`len` = parameter count, `aux` = the declaration
    // ordinal of the first declaration: a function template's default
    // arguments' definition context (8.3.6p4) and that of the default template
    // arguments it gives) paired with its three parallel default arrays:
    // `a` = default type-ids, `b` = default value expressions, and
    // `c` = each default's definition-context scope (14.6.4.2).
    pub parameters: ParallelLinkGroup3<
        TemplateParameterEntity,
        Cell<u32>,
        Link<TypeId>,
        Link<Expr>,
        SameArenaLink<Scope>,
    >,
    pub argument_defaults: SameArenaLink<Scope>,
    // The position of its parameter pack, if one is last (a class
    // template's pack is, 14.1p11), else `parameter_count()`.
    pub trailing_pack: Cell<u32>,
    // A function or alias template's: its parameters' kinds, positions and
    // non-type parameters' types, as an interned Pack (equivalent heads,
    // 14.5.6.1p6, have one shape); null for other templates.
    pub shape: Link<Type>,
    pub deduction_origins: SameArenaLink<DeductionHeadOrigins>,
}
impl TemplateHead {
    #[inline(always)]
    pub fn parameter_count(&self) -> u32 {
        self.parameters.len()
    }

    #[inline(always)]
    pub fn parameter_list(&self) -> &[&TemplateParameterEntity] {
        self.parameters.primary()
    }

    #[inline(always)]
    pub fn ordinal(&self) -> u32 {
        self.parameters.aux().get()
    }

    #[inline(always)]
    pub fn set_ordinal(&self, ordinal: u32) {
        self.parameters.aux().set(ordinal);
    }

    #[inline(always)]
    pub fn default_types(&self) -> &[Link<TypeId>] {
        self.parameters.slice_a()
    }

    #[inline(always)]
    pub fn default_values(&self) -> &[Link<Expr>] {
        self.parameters.slice_b()
    }

    #[inline(always)]
    pub fn default_scopes(&self) -> &[SameArenaLink<Scope>] {
        self.parameters.slice_c()
    }
}
impl Zeroed for TemplateHead {
    const ZEROED: Self = Self {
        parameters: ParallelLinkGroup3::empty(Cell::new(0)),
        argument_defaults: SameArenaLink::null(),
        trailing_pack: Cell::new(0),
        shape: Link::null(),
        deduction_origins: SameArenaLink::null(),
    };
}
impl CppDefault for TemplateHead {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = {
    assert!(std::mem::size_of::<TemplateHead>() == urc_memory::host_layout(40, 72));
    assert!(std::mem::offset_of!(TemplateHead, parameters) == 0);
    assert!(
        std::mem::offset_of!(TemplateHead, argument_defaults) == urc_memory::host_layout(24, 40)
    );
};

#[repr(C)]
pub struct DeductionHeadOrigins {
    pub owner: crate::compat::arena_link::RefLink<ClassEntity>,
    pub outer: SameArenaLink<TemplateHead>,
    pub inner: SameArenaLink<TemplateHead>,
}
const _: () = assert!(
    std::mem::size_of::<DeductionHeadOrigins>() == 3 * size_of::<usize>()
        && std::mem::align_of::<DeductionHeadOrigins>() == size_of::<usize>()
);
impl Zeroed for DeductionHeadOrigins {
    const ZEROED: Self = Self {
        owner: Link::null(),
        outer: SameArenaLink::null(),
        inner: SameArenaLink::null(),
    };
}
impl CppDefault for DeductionHeadOrigins {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstraintNodeKind {
    Atom,
    Conjunction,
    Disjunction,
}

#[repr(C)]
pub struct ConstraintNode {
    pub kind: ConstraintNodeKind,
    pub left: Link<ConstraintNode>,
    pub right: Link<ConstraintNode>,
}
const _: () = assert!(
    size_of::<ConstraintNode>() == 3 * size_of::<usize>()
        && align_of::<ConstraintNode>() == size_of::<usize>()
);

impl Zeroed for ConstraintNode {
    const ZEROED: Self = Self {
        kind: ConstraintNodeKind::Atom,
        left: Link::null(),
        right: Link::null(),
    };
}
impl CppDefault for ConstraintNode {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct ConstraintNormalization {
    pub state: Cell<FactState>,
    pub node: Link<ConstraintNode>,
}
impl Zeroed for ConstraintNormalization {
    const ZEROED: Self = Self {
        state: Cell::new(FactState::NotStarted),
        node: Link::null(),
    };
}
impl CppDefault for ConstraintNormalization {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct TypeConstraint {
    pub name: Link<Name>,
    pub index: Cell<u32>,
}
const _: () = assert!(
    size_of::<TypeConstraint>() == 2 * size_of::<usize>()
        && align_of::<TypeConstraint>() == size_of::<usize>()
);
impl Zeroed for TypeConstraint {
    const ZEROED: Self = Self {
        name: Link::null(),
        index: Cell::new(0),
    };
}
impl CppDefault for TypeConstraint {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct ConstraintPredicateFields {
    pub trailing: Link<Expr>,
    pub prototype: Link<Scope>,
    pub this_type: Link<Type>,
    pub head: SameArenaLink<TemplateHead>,
    pub parameters: Link<Scope>,
    pub definition: Link<Expr>,
    // Packed `TypeConstraint` slice (`len` = count, `aux` = location).
    pub type_constraints: PackedCellSlice<TypeConstraint, Cell<u32>>,
    pub normalized: Link<ConstraintNode>,
    pub normalization_state: Cell<FactState>,
}
pub type ConstraintPredicate = EntityRecord<Entity, ConstraintPredicateFields>;
const _: () = assert!(size_of::<ConstraintPredicate>() == urc_memory::host_layout(60, 112));
impl ConstraintPredicateFields {
    #[inline(always)]
    pub fn type_constraint_list(&self) -> &[TypeConstraint] {
        self.type_constraints.as_slice()
    }

    #[inline(always)]
    pub fn location(&self) -> u32 {
        self.type_constraints.aux.get()
    }

    #[inline(always)]
    pub fn set_location(&self, location: u32) {
        self.type_constraints.aux.set(location);
    }
}

// A concept adds nothing to the predicate its record begins with.
#[repr(C)]
pub struct ConceptFields {}
pub type ConceptEntity = EntityRecord<ConstraintPredicate, ConceptFields>;
const _: () = assert!(size_of::<ConceptEntity>() == urc_memory::host_layout(60, 112));

#[repr(C)]
pub struct ConceptEvaluation {
    pub state: Cell<FactState>,
    pub satisfied: Cell<bool>,
}
impl Zeroed for ConceptEvaluation {
    const ZEROED: Self = Self {
        state: Cell::new(FactState::NotStarted),
        satisfied: Cell::new(false),
    };
}
impl CppDefault for ConceptEvaluation {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstraintStatus {
    Unsatisfied,
    Satisfied,
    Dependent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Substitution<'s, 'a> {
    pub depth: u32,
    pub arguments: &'s [Option<&'a Type>],
    pub elements: &'s [i32],
    pub bound_element: Option<u32>,
}
impl CppDefault for Substitution<'_, '_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct ClassTemplateFacts {
    pub role: Cell<TemplateRole>,
    pub dependent: Cell<bool>,
    pub primary_arguments: Cell<bool>,
    // A specialization declared by `template<>` (14.7.3): its definition,
    // if any, is its own, never instantiated.
    pub explicit_specialization: Cell<bool>,
    // A specialization named by an explicit instantiation definition, and
    // by an explicit instantiation declaration, which suppresses its
    // non-inline members' implicit instantiation (14.7.2p10).
    pub explicit_instantiation: Cell<bool>,
    pub extern_instantiation: Cell<bool>,
    // A template standing for an alias template (CWG 1558): an alias
    // template-id whose aliased type does not name all of its dependent
    // arguments is a dependent specialization of it (canonical arguments),
    // which substitution forms again, so a dropped argument's invalid
    // substitution is the substitution's failure; the alias template, and
    // each specialization's aliased type (what deduction and names see of
    // it), are rare facts kept aside (see Analyzer::stand_in_alias and
    // Analyzer::aliased_of). Unknown slots keep the written expansions.
    // A direct class forwarding alias can retain an associated pattern.
    pub alias_stand_in: Cell<bool>,
    // A template's partial specializations that no argument indexes (the
    // first, each linking the next), and the argument positions (below 64)
    // that index the others: a partial specialization whose argument at
    // such a position depends on no parameter is found by that argument,
    // one whose argument there is a class template's specialization by
    // that template (see Analyzer::partial_index_key); a specialization's
    // matched partial specialization, or the member template of the class
    // template whose definition outside it an instance's member template's
    // specialization instantiated (null for the primary's own definition).
    // An instance's member-partial declaration also uses partial to name
    // the original analyzed definition, whose body remains deferred.
    pub partials: SameArenaLink<ClassEntity>,
    pub next_partial: SameArenaLink<ClassEntity>,
    pub partial_positions: Cell<u64>,
    pub partial: SameArenaLink<ClassEntity>,
    pub definition_state: Cell<FactState>,
    pub head: SameArenaLink<TemplateHead>,
    pub definition: Link<ClassSpecifier>,
    pub definition_parameters: SameArenaLink<Scope>,
    pub pattern: SameArenaLink<ClassEntity>,
    pub enclosing: SameArenaLink<ClassEntity>,
    // Source pointer, count and definition ordinal share this exact layout.
    pub(super) argument_record: NullableArenaArrayRecord<Type>,
    pub binding: SameArenaLink<Binding>,
    // The depth of the instantiation that made the entity (its own
    // instantiation runs one deeper; Annex B bounds the nesting).
    pub depth: Cell<u32>,
    // A specialization: the argument-dependent lookup that last walked its
    // template arguments (3.4.2p2; see Analyzer::associated).
    pub argument_mark: Cell<u32>,
    // A template standing for a dependent template-name: the
    // template template-parameter or dependent member template-name its
    // specializations (`TT<A...>`, dependent, arguments as written) apply.
    pub template_name: Link<TemplateParameterEntity>,
}
const _: () = assert!(
    std::mem::size_of::<ClassTemplateFacts>() == urc_memory::host_layout(80, 128)
        && std::mem::align_of::<ClassTemplateFacts>() == 8
);
impl ClassTemplateFacts {
    #[inline(always)]
    pub fn argument_pointer(&self) -> *const *const Type {
        self.argument_record.as_ptr()
    }

    #[inline(always)]
    pub fn argument_count(&self) -> u32 {
        self.argument_record.count()
    }

    #[inline(always)]
    pub fn definition_ordinal(&self) -> &Cell<u32> {
        self.argument_record.extra()
    }

    pub fn argument_types(&self) -> Option<&[Option<&Type>]> {
        self.argument_record.records()
    }
}
impl Zeroed for ClassTemplateFacts {
    const ZEROED: Self = Self {
        role: Cell::new(TemplateRole::Template),
        dependent: Cell::new(false),
        primary_arguments: Cell::new(false),
        explicit_specialization: Cell::new(false),
        explicit_instantiation: Cell::new(false),
        extern_instantiation: Cell::new(false),
        alias_stand_in: Cell::new(false),
        partials: SameArenaLink::null(),
        next_partial: SameArenaLink::null(),
        partial_positions: Cell::new(0),
        partial: SameArenaLink::null(),
        definition_state: Cell::new(FactState::NotStarted),
        head: SameArenaLink::null(),
        definition: Link::null(),
        definition_parameters: SameArenaLink::null(),
        pattern: SameArenaLink::null(),
        enclosing: SameArenaLink::null(),
        argument_record: NullableArenaArrayRecord::empty(),
        binding: SameArenaLink::null(),
        depth: Cell::new(0),
        argument_mark: Cell::new(0),
        template_name: Link::null(),
    };
}
impl CppDefault for ClassTemplateFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct VariableTemplateFacts {
    pub pattern: SameArenaLink<VariableEntity>,
    pub state: Cell<FactState>,
    pub demanded: Cell<bool>,
    // An explicit instantiation definition names it (14.7.2p1, p8): its
    // unit defines it, used or not.
    pub explicit_definition: Cell<bool>,
    // A variable template declared with auto whose initializer is
    // dependent: the decl-specifiers' cv and (`auto_type`) the declared
    // type holding auto, from which each specialization deduces its type
    // when its initializer is instantiated (see variable_specialization).
    pub auto_cv: Cell<u8>,
    // A pattern member defined out of its class: the declaration ordinal
    // where (its definition context, 14.6.4.2; 0 for an in-class one, whose
    // class's is its).
    pub definition_ordinal: Cell<u32>,
    pub initializer: Link<Initializer>,
    // A pattern member defined out of its class as an array: the bound its
    // definition writes (null for none), which completes an instance's
    // member declared with an omitted one (3.9p6, 8.3.4p3).
    pub bound: Link<Expr>,
    pub parameters: SameArenaLink<Scope>,
    pub scope: SameArenaLink<Scope>,
    // Source arguments pointer, argument_count and location share this exact
    // 16-byte layout (preserving the exact 112-byte C++ record size).
    pub(super) argument_record: NullableArenaArrayRecord<Type>,
    // Variable templates (PA15, sema/variable_templates.cpp): a template's
    // (or a partial specialization's) head and its partial
    // specializations, unindexed and indexed as a class template's (see
    // ClassTemplateFacts::partials); a partial specialization's argument
    // pattern, or a specialization's canonical arguments (`pattern` its
    // template), and the binding its template-ids name.
    pub head: SameArenaLink<TemplateHead>,
    pub partials: SameArenaLink<VariableEntity>,
    pub next_partial: SameArenaLink<VariableEntity>,
    pub partial_positions: Cell<u64>,
    pub binding: SameArenaLink<Binding>,
    pub auto_type: Link<Type>,
}
const _: () = assert!(
    std::mem::size_of::<VariableTemplateFacts>() == urc_memory::host_layout(72, 112)
        && std::mem::align_of::<VariableTemplateFacts>() == 8
);
impl VariableTemplateFacts {
    #[inline(always)]
    pub fn location(&self) -> &Cell<u32> {
        self.argument_record.extra()
    }

    #[inline(always)]
    pub fn argument_pointer(&self) -> *const *const Type {
        self.argument_record.as_ptr()
    }

    #[inline(always)]
    pub fn argument_count(&self) -> u32 {
        self.argument_record.count()
    }

    #[inline(always)]
    pub fn argument_types(&self) -> Option<&[Option<&Type>]> {
        self.argument_record.records()
    }
}
impl Zeroed for VariableTemplateFacts {
    const ZEROED: Self = Self {
        pattern: SameArenaLink::null(),
        state: Cell::new(FactState::NotStarted),
        demanded: Cell::new(false),
        explicit_definition: Cell::new(false),
        auto_cv: Cell::new(0),
        definition_ordinal: Cell::new(0),
        initializer: Link::null(),
        bound: Link::null(),
        parameters: SameArenaLink::null(),
        scope: SameArenaLink::null(),
        argument_record: NullableArenaArrayRecord::empty(),
        head: SameArenaLink::null(),
        partials: SameArenaLink::null(),
        next_partial: SameArenaLink::null(),
        partial_positions: Cell::new(0),
        binding: SameArenaLink::null(),
        auto_type: Link::null(),
    };
}
impl CppDefault for VariableTemplateFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct EnumTemplateFacts {
    pub definition: Link<EnumSpecifier>,
    pub parameters: SameArenaLink<Scope>,
    pub waiting: Link<EnumEntity>,
    pub pattern: SameArenaLink<EnumEntity>,
    pub enclosing: crate::compat::arena_link::RefLink<ClassEntity>,
    pub next: Link<EnumEntity>,
    // The pattern's definition context (14.6.4.2): the declaration
    // ordinal where it is defined.
    pub definition_ordinal: Cell<u32>,
}
const _: () = assert!(
    std::mem::size_of::<EnumTemplateFacts>() == 7 * size_of::<usize>()
        && std::mem::align_of::<EnumTemplateFacts>() == size_of::<usize>()
);
impl Zeroed for EnumTemplateFacts {
    const ZEROED: Self = Self {
        definition: Link::null(),
        parameters: SameArenaLink::null(),
        waiting: Link::null(),
        pattern: SameArenaLink::null(),
        enclosing: Link::null(),
        next: Link::null(),
        definition_ordinal: Cell::new(0),
    };
}
impl CppDefault for EnumTemplateFacts {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct PendingSubstitution {
    pub placeholder: crate::compat::arena_link::RefLink<TemplateParameterEntity>,
    // The canonical arguments, as a Pack.
    pub arguments: Link<Type>,
    pub depth: u32,
    // One-based index into Analyzer::pending_whole_arguments_, or zero.
    pub whole_index: u32,
    // The substitution of another depth applied before this one (its
    // expression names parameters of both), or null.
    pub earlier: Link<PendingSubstitution>,
}
const _: () = assert!(
    std::mem::size_of::<PendingSubstitution>() == urc_memory::host_layout(20, 32)
        && std::mem::align_of::<PendingSubstitution>() == size_of::<usize>()
);
impl Zeroed for PendingSubstitution {
    const ZEROED: Self = Self {
        placeholder: Link::null(),
        arguments: Link::null(),
        depth: 0,
        whole_index: 0,
        earlier: Link::null(),
    };
}
impl CppDefault for PendingSubstitution {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct AliasTemplateFields {
    pub head: SameArenaLink<TemplateHead>,
    // The positions below 64 the alias may drop, including through an empty expansion.
    pub discarded: Cell<u64>,
    pub stand_in: SameArenaLink<ClassEntity>,
}
pub type AliasTemplateEntity = EntityRecord<Entity, AliasTemplateFields>;
const _: () = assert!(size_of::<AliasTemplateEntity>() == urc_memory::host_layout(40, 56));

pub type TypeList<'a> = SmallList<Option<&'a Type>, 4>;
pub type PackList = SmallList<u32, 4>;

/// Whether the optional binding denotes a primary class template.
pub fn IsClassTemplate(binding: Option<&Binding>) -> bool {
    let Some(class) = binding
        .and_then(|binding| binding.entity.handle())
        .and_then(|entity| entity.downcast::<ClassEntity>())
    else {
        return false;
    };
    class
        .get()
        .templ
        .get()
        .is_some_and(|facts| facts.role.get() == TemplateRole::Template)
}

// AddressParameterType and AddressArgument are declared here; their bodies
// belong to template_addresses.cpp.

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for ConstraintNode {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for PendingSubstitution {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
