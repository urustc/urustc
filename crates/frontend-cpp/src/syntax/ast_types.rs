//! Translation of dev/src/syntax/ast_types.h.

use super::ast_names_h::*;
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::node::{Node, OptChild, OptIdent, TaggedPtr};
use std::cell::Cell;
use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclSpecKind(pub u8);
impl DeclSpecKind {
    pub const Keyword: Self = Self(0);
    pub const Constinit: Self = Self(1);
    pub const AtomicQualifier: Self = Self(2);
    pub const Name: Self = Self(3);
    pub const Decltype: Self = Self(4);
    pub const DecltypeAuto: Self = Self(5);
    pub const Class: Self = Self(6);
    pub const Elaborated: Self = Self(7);
    pub const Enum: Self = Self(8);
    pub const Vector: Self = Self(9);
    pub const Mode: Self = Self(10);
    pub const ConstrainedAuto: Self = Self(11);
    pub const CAutoType: Self = Self(12);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclSpecHead {
    pub kind: DeclSpecKind,
    // Keyword: the keyword; Elaborated: the class-key.
    pub keyword: TokenKind,
    pub quiet_c_extensions: bool,
    pub location: u32,
}

#[repr(C)]
pub struct DeclSpecifier {
    pub head: TaggedPtr<DeclSpecHead, Identifier, Name, Expr, ClassSpecifier, EnumSpecifier>,
}

const _: () = assert!(
    std::mem::size_of::<DeclSpecifier>() == urc_memory::host_layout(12, 16)
        && std::mem::align_of::<DeclSpecifier>() == size_of::<usize>()
);

impl std::ops::Deref for DeclSpecifier {
    type Target = DeclSpecHead;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.head
    }
}

impl DeclSpecifier {
    #[inline(always)]
    pub fn update_head(&mut self, f: impl FnOnce(&mut DeclSpecHead)) {
        self.head.update_head(f);
    }

    #[inline(always)]
    pub fn mode(&self) -> Option<&Identifier> {
        self.head.get_a()
    }

    #[inline(always)]
    pub fn name(&self) -> Option<RefNode<'_, Name>> {
        self.head.get_r1()
    }

    #[inline(always)]
    pub fn operand(&self) -> Option<Node<'_, Expr>> {
        self.head.get_n2()
    }

    #[inline(always)]
    pub fn class_specifier(&self) -> Option<RefNode<'_, ClassSpecifier>> {
        self.head.get_r3()
    }

    #[inline(always)]
    pub fn enum_specifier(&self) -> Option<RefNode<'_, EnumSpecifier>> {
        self.head.get_r4()
    }

    #[inline(always)]
    pub fn mode_ptr(&self) -> *const Identifier {
        self.head.ptr_a()
    }

    #[inline(always)]
    pub fn name_ptr(&self) -> *mut Name {
        self.head.ptr_n1()
    }

    #[inline(always)]
    pub fn operand_ptr(&self) -> *mut Expr {
        self.head.ptr_n2()
    }

    #[inline(always)]
    pub fn class_specifier_ptr(&self) -> *mut ClassSpecifier {
        self.head.ptr_n3()
    }

    #[inline(always)]
    pub fn enum_specifier_ptr(&self) -> *mut EnumSpecifier {
        self.head.ptr_n4()
    }
}

// An attribute later stages use (the others are parsed and dropped): an
// alignment-specifier (7.6.2, alignas(expression) or alignas(type-id), and
// GNU aligned(N)), and GNU noinline and packed.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeKind(pub u8);
impl AttributeKind {
    pub const Alignas: Self = Self(0);
    pub const NoInline: Self = Self(1);
    pub const Packed: Self = Self(2);
    pub const AsmLabel: Self = Self(3);
    pub const Weak: Self = Self(4);
    pub const Section: Self = Self(5);
    pub const Visibility: Self = Self(6);
    pub const AbiTag: Self = Self(7);
    pub const MayAlias: Self = Self(8);
    pub const Pure: Self = Self(9);
    pub const Const: Self = Self(10);
    pub const UsingIfExists: Self = Self(11);
    pub const NoUniqueAddress: Self = Self(12);
    pub const VectorSize: Self = Self(13);
    pub const ExtVectorType: Self = Self(14);
    pub const ExcludeFromExplicitInstantiation: Self = Self(15);
    pub const AlwaysInline: Self = Self(16);
    pub const Overloadable: Self = Self(17);
    pub const Unavailable: Self = Self(18);
    pub const GnuInline: Self = Self(19);
    pub const Used: Self = Self(20);
    pub const NoReturn: Self = Self(21);
    pub const ReturnsNonNull: Self = Self(22);
    pub const Malloc: Self = Self(23);
    pub const Cold: Self = Self(24);
    pub const Mode: Self = Self(25);
    pub const Naked: Self = Self(26);
    pub const WasmImportModule: Self = Self(27);
    pub const WasmImportName: Self = Self(28);
    pub const WasmExportName: Self = Self(29);
    pub const ObjectAlias: Self = Self(30);
    pub const Startup: Self = Self(31);
    pub const Shutdown: Self = Self(32);
    pub const TransparentUnion: Self = Self(33);
    pub const Uninitialized: Self = Self(34);
    pub const Cleanup: Self = Self(35);
}

#[repr(C)]
pub struct AttributeHead {
    pub kind: AttributeKind,
    // Alignas: GNU aligned(N) rather than an alignment-specifier.
    pub gnu: bool,
    // After a decl-specifier or an array declarator's `]`, where an
    // attribute-specifier-seq appertains to the type (7.1p1, 8.3.4p1).
    // Set after the attribute is linked (a cell: lanes' request D1-1).
    pub on_type: std::cell::Cell<bool>,
    // Spelled as an attribute-specifier `[[...]]` (7.6.1), not GNU's.
    pub standard: bool,
    // After the class-key of an elaborated-type-specifier: the class's
    // (a declaration of it alone takes them), not the declaration's.
    pub on_class: bool,
    // AbiTag: an argument after the first of its attribute.
    pub continued: bool,
    // An alignment-specifier pack expansion.
    pub pack: bool,
    // A GNU type modifier at the start of a parenthesized C declarator.
    // Set after the attribute is linked (a cell: lanes' request D1-1).
    pub c_declarator_prefix: std::cell::Cell<bool>,
    pub expression: OptChild<Expr>,
}

#[repr(C)]
pub struct Attribute {
    pub head: TaggedPtr<AttributeHead, Identifier, TypeId>,
    pub location: u32,
    // Written after the attribute is linked (tail appends): a cell link
    // (contract 6.5, 6.6). Staged code stores through LateFill tokens.
    pub next: crate::compat::node::OptRefCell<Attribute>,
}

const _: () = assert!(
    std::mem::size_of::<Attribute>() == urc_memory::host_layout(24, 40)
        && std::mem::align_of::<Attribute>() == size_of::<usize>()
);

impl std::ops::Deref for Attribute {
    type Target = AttributeHead;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.head
    }
}

impl Attribute {
    #[inline(always)]
    pub fn update_head(&mut self, f: impl FnOnce(&mut AttributeHead)) {
        self.head.update_head(f);
    }

    #[inline(always)]
    pub fn mode(&self) -> Option<&Identifier> {
        self.head.get_a()
    }

    #[inline(always)]
    pub fn r#type(&self) -> Option<RefNode<'_, TypeId>> {
        self.head.get_r1()
    }

    #[inline(always)]
    pub fn mode_ptr(&self) -> *const Identifier {
        self.head.ptr_a()
    }

    #[inline(always)]
    pub fn type_ptr(&self) -> *mut TypeId {
        self.head.ptr_n1()
    }
}

// type-specifier-seq abstract-declarator?
#[repr(C)]
pub struct TypeId {
    // Re-specified after the type-id is linked (an alias-declaration's
    // head, request D2-R8): a cell with `ListLink`'s layout and readers.
    pub specifiers: crate::compat::arena_slice::ListLinkCell<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    pub location: u32,
}

// The C++ layout, unchanged by the cell.
const _: () = assert!(
    std::mem::size_of::<TypeId>() == 4 * size_of::<usize>()
        && std::mem::align_of::<TypeId>() == size_of::<usize>()
        && std::mem::offset_of!(TypeId, specifiers) == 0
        && std::mem::offset_of!(TypeId, declarator) == 2 * size_of::<usize>()
        && std::mem::offset_of!(TypeId, location) == 3 * size_of::<usize>()
);

#[repr(C)]
pub struct PtrOperator {
    // OP_STAR, OP_AMP, OP_LAND, or OP_COLON2 for a pointer to member.
    pub kind: TokenKind,
    // Spelled as an alternative token (`bitand`, `and`).
    pub alternative: bool,
    // Pointer to member: the nested-name-specifier, as a name.
    pub class_name: OptRef<Name>,
    // The cv-qualifier-seq in source order.
    pub cv: ListLink<TokenKind>,
    pub atomic: bool,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionQualifierKind(pub u8);
impl FunctionQualifierKind {
    pub const Cv: Self = Self(0);
    pub const Ref: Self = Self(1);
    pub const Noexcept: Self = Self(2);
    pub const Throw: Self = Self(3);
    pub const Virt: Self = Self(4);
    pub const TrailingReturn: Self = Self(5);
    pub const Requires: Self = Self(6);
}

// One suffix of a function declarator after its parameter clause, in
// source order (cv- and ref-qualifiers, exception specifications,
// virt-specifiers, trailing return type).
#[repr(C)]
pub struct FunctionQualifier {
    pub kind: FunctionQualifierKind,
    // Cv: KW_CONST or KW_VOLATILE; Ref: OP_AMP or OP_LAND.
    pub token: TokenKind,
    // Noexcept with a parenthesized constant expression.
    pub has_operand: bool,
    pub location: u32,
    // Virt: `final` or `override`.
    pub virt: OptIdent<Identifier>,
    pub noexcept_operand: OptChild<Expr>,
    // Throw: the dynamic-exception-specification's type-ids.
    pub throw_types: OptRefList<TypeId>,
    pub trailing: OptRef<TypeId>,
}

#[repr(C)]
pub struct ParameterClause {
    pub c_identifier_list: bool,
    pub c_prototype_star: bool,
    pub parameters: OptRefList<ParameterDeclaration>,
    // Ends with `...` (C varargs), with or without a preceding comma.
    pub ellipsis: bool,
    // The ellipsis directly follows the last parameter (`int...`).
    pub ellipsis_without_comma: bool,
    pub has_defaults: bool,
    pub location: u32,
    // Set by the analysis of a template definition: a sole unnamed
    // parameter's type depends on a template parameter, so an
    // instantiation's void one is no empty list (8.3.5p4); a copy of the
    // clause keeps the fact.
    pub dependent_sole: Cell<bool>,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaratorSuffixKind(pub u8);
impl DeclaratorSuffixKind {
    pub const Function: Self = Self(0);
    pub const Array: Self = Self(1);
}

#[repr(C)]
pub struct DeclaratorSuffix {
    pub kind: DeclaratorSuffixKind,
    pub parameters: OptRef<ParameterClause>,
    pub qualifiers: ListLink<FunctionQualifier>,
    // Array: the bound, null for `[]`.
    pub bound: OptChild<Expr>,
    pub array_cv: u8,
    pub array_static: bool,
    pub array_star: bool,
    pub quiet_c_extensions: bool,
}

impl DeclaratorSuffix {
    pub const kArrayConst: u8 = 1;
    pub const kArrayVolatile: u8 = 2;
    pub const kArrayAtomic: u8 = 4;
    pub const kArrayRestrict: u8 = 8;
}

// A declarator's pack ellipsis, which precedes its name (8p4).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackPosition(pub u8);
impl PackPosition {
    pub const None: Self = Self(0);
    pub const BeforeName: Self = Self(1);
}

// ptr-operator* (declarator-id | `(` declarator `)`)? suffix*, flattened as
// written. A declarator without a declarator-id is abstract when it came
// from the abstract-declarator grammar (type-ids, some parameters).
#[repr(C)]
pub struct Declarator {
    pub r#abstract: bool,
    // Cleared after the declarator is linked (a cell: lanes' request S-2).
    pub pack: Cell<PackPosition>,
    pub c_prototype_star: bool,
    pub c_nested_type_attributes: bool,
    pub location: u32,
    pub pointers: ListLink<PtrOperator>,
    pub name: OptRef<Name>,
    pub nested: OptRef<Declarator>,
    pub suffixes: ListLink<DeclaratorSuffix>,
    // The attributes after the declarator-id, which appertain to the
    // declared entity (8.3p1), then those after its array suffixes
    // (`on_type`, 8.3.4p1), then a GNU asm label and the attributes after
    // it. Appended to after the declarator is linked (a bit-field's width,
    // request D2-R8): a cell with `OptRef`'s layout and readers.
    pub attributes: crate::compat::node::OptRefCell<Attribute>,
}

// The C++ layout, unchanged by the cell.
const _: () = assert!(
    std::mem::size_of::<Declarator>() == urc_memory::host_layout(36, 64)
        && std::mem::align_of::<Declarator>() == size_of::<usize>()
        && std::mem::offset_of!(Declarator, suffixes) == urc_memory::host_layout(24, 40)
        && std::mem::offset_of!(Declarator, attributes) == urc_memory::host_layout(32, 56)
);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitializerKind(pub u8);
impl InitializerKind {
    pub const Assign: Self = Self(0);
    pub const Braced: Self = Self(1);
    pub const Parenthesized: Self = Self(2);
    pub const Default: Self = Self(3);
    pub const Delete: Self = Self(4);
}

/// Zeroed, a valid stack-local view: no raw member or union (`compat::node`, clause 4).
#[repr(C)]
pub struct Initializer {
    pub kind: InitializerKind,
    pub array_copy: Cell<bool>,
    pub explicit_c_extension: bool,
    pub location: u32,
    // Assign: the clause; Braced: the list.
    pub expression: OptChild<Expr>,
    pub arguments: OptChildList<Expr>,
    pub array_element: Link<Expr>,
}

impl Initializer {
    pub fn new(
        kind: InitializerKind,
        expression: OptChild<Expr>,
        arguments: OptChildList<Expr>,
        location: u32,
    ) -> Self {
        Self {
            kind,
            array_copy: std::cell::Cell::new(false),
            explicit_c_extension: false,
            location,
            expression,
            arguments,
            array_element: crate::compat::arena_link::Link::null(),
        }
    }
}

#[repr(C)]
pub struct ParameterDeclaration {
    // Both written after a C identifier-list parameter is linked (its
    // declaration list fills them): cells with the layout and read API of
    // `ListLink` / `OptRef` (kernel request E2-5). Staged code stores
    // through the LateRecord token of the parameter's publication.
    pub specifiers: crate::compat::arena_slice::ListLinkCell<DeclSpecifier>,
    pub declarator: crate::compat::node::OptRefCell<Declarator>,
    pub default_argument: OptRef<Initializer>,
    pub location: u32,
    pub requirement_type_dependent: Cell<bool>,
    pub c_register_storage: Cell<bool>,
}

// The C++ layout, unchanged by the two cells.
const _: () = assert!(
    std::mem::size_of::<ParameterDeclaration>() == urc_memory::host_layout(24, 40)
        && std::mem::align_of::<ParameterDeclaration>() == size_of::<usize>()
        && std::mem::offset_of!(ParameterDeclaration, specifiers) == 0
        && std::mem::offset_of!(ParameterDeclaration, declarator) == 2 * size_of::<usize>()
        && std::mem::offset_of!(ParameterDeclaration, default_argument) == 3 * size_of::<usize>()
        && std::mem::offset_of!(ParameterDeclaration, location) == 4 * size_of::<usize>()
);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateParameterKind(pub u8);
impl TemplateParameterKind {
    pub const Type: Self = Self(0);
    pub const NonType: Self = Self(1);
    pub const Template: Self = Self(2);
    pub const ConstrainedType: Self = Self(3);
}

#[repr(C)]
pub struct TemplateParameter {
    pub kind: TemplateParameterKind,
    // Type and Template: KW_CLASS or KW_TYPENAME.
    pub key: TokenKind,
    pub pack: bool,
    pub location: u32,
    pub name: OptIdent<Identifier>,
    // Template: the template template-parameter's own parameters.
    pub parameters: OptRef<TemplateParameterList>,
    // Type and Template: the default template argument.
    pub default_type: OptRef<TypeId>,
    // NonType: parameter-declaration parts.
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    pub default_value: OptChild<Expr>,
}

impl TemplateParameter {
    /// C++ IsParameterPack. Check the record before following any declarator;
    /// only NonType has an initialized declarator link.
    pub fn is_pack(&self) -> bool {
        if self.pack {
            return true;
        }
        let mut declarator = if self.kind == TemplateParameterKind::NonType {
            self.declarator.get()
        } else {
            None
        };
        while let Some(current) = declarator {
            let current = current.get();
            if current.pack.get() != PackPosition::None {
                return true;
            }
            declarator = current.nested.get();
        }
        false
    }
}

#[repr(C)]
pub struct TemplateParameterList {
    pub parameters: OptRefList<TemplateParameter>,
    pub location: u32,
}

impl CppDefault for DeclSpecifier {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for Attribute {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for TypeId {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for PtrOperator {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for FunctionQualifier {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for ParameterClause {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterClause,
            _,
            { std::mem::offset_of!(ParameterClause, c_identifier_list) },
        >(
            &mut storage,
            |record| &record.c_identifier_list,
            MaybeUninit::new(false),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterClause,
            _,
            { std::mem::offset_of!(ParameterClause, c_prototype_star) },
        >(
            &mut storage,
            |record| &record.c_prototype_star,
            MaybeUninit::new(false),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterClause,
            _,
            { std::mem::offset_of!(ParameterClause, has_defaults) },
        >(
            &mut storage,
            |record| &record.has_defaults,
            MaybeUninit::new(false),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterClause,
            _,
            { std::mem::offset_of!(ParameterClause, dependent_sole) },
        >(
            &mut storage,
            |record| &record.dependent_sole,
            MaybeUninit::new(Cell::new(false)),
        );
        storage
    }
}

impl CppDefault for DeclaratorSuffix {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for Declarator {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for Initializer {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        crate::compat::initialized_fields::write_uninit_field_at::<
            Initializer,
            _,
            { std::mem::offset_of!(Initializer, array_copy) },
        >(
            &mut storage,
            |record| &record.array_copy,
            MaybeUninit::new(Cell::new(false)),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            Initializer,
            _,
            { std::mem::offset_of!(Initializer, explicit_c_extension) },
        >(
            &mut storage,
            |record| &record.explicit_c_extension,
            MaybeUninit::new(false),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            Initializer,
            _,
            { std::mem::offset_of!(Initializer, array_element) },
        >(
            &mut storage,
            |record| &record.array_element,
            MaybeUninit::new(Link::null()),
        );
        storage
    }
}

impl CppDefault for ParameterDeclaration {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterDeclaration,
            _,
            { std::mem::offset_of!(ParameterDeclaration, requirement_type_dependent) },
        >(
            &mut storage,
            |record| &record.requirement_type_dependent,
            MaybeUninit::new(Cell::new(false)),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            ParameterDeclaration,
            _,
            { std::mem::offset_of!(ParameterDeclaration, c_register_storage) },
        >(
            &mut storage,
            |record| &record.c_register_storage,
            MaybeUninit::new(Cell::new(false)),
        );
        storage
    }
}

impl CppDefault for TemplateParameter {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for TemplateParameterList {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub fn RequiresClause(suffix: Option<&DeclaratorSuffix>) -> *const Expr {
    if let Some(suffix) = suffix
        && suffix.kind == DeclaratorSuffixKind::Function
    {
        for qualifier in suffix.qualifiers.iter() {
            if qualifier.kind == FunctionQualifierKind::Requires {
                return qualifier.noexcept_operand.ptr();
            }
        }
    }
    std::ptr::null()
}

pub fn NameOfDeclarator(mut declarator: Option<RefNode<'_, Declarator>>) -> *const Name {
    while let Some(current) = declarator {
        if !current.name.is_null() {
            return current.name.ptr();
        }
        declarator = current.get().nested.get();
    }
    std::ptr::null()
}

pub fn TypeParameterConstraintNode<'a>(
    parameter: RefNode<'a, TemplateParameter>,
) -> Option<RefNode<'a, Name>> {
    if parameter.kind == TemplateParameterKind::ConstrainedType {
        let specifier = &parameter.get().specifiers.as_slice()[0];
        return specifier.name();
    }
    if parameter.kind == TemplateParameterKind::NonType {
        for specifier in parameter.get().specifiers.iter() {
            if specifier.kind == DeclSpecKind::ConstrainedAuto {
                return specifier.name();
            }
        }
    }
    None
}

pub fn TypeParameterConstraint(parameter: RefNode<'_, TemplateParameter>) -> *const Name {
    TypeParameterConstraintNode(parameter)
        .map_or(std::ptr::null(), |node| node.as_ptr().cast_const())
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for AttributeKind {
    const ZEROED: Self = Self(0);
}

impl CppDefault for AttributeHead {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl crate::compat::zeroed::Zeroed for AttributeHead {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        gnu: crate::compat::zeroed::Zeroed::ZEROED,
        on_type: crate::compat::zeroed::Zeroed::ZEROED,
        standard: crate::compat::zeroed::Zeroed::ZEROED,
        on_class: crate::compat::zeroed::Zeroed::ZEROED,
        continued: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        c_declarator_prefix: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for Attribute {
    const ZEROED: Self = Self {
        head: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        next: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeclaratorSuffixKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for DeclaratorSuffix {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        qualifiers: crate::compat::zeroed::Zeroed::ZEROED,
        bound: crate::compat::zeroed::Zeroed::ZEROED,
        array_cv: crate::compat::zeroed::Zeroed::ZEROED,
        array_static: crate::compat::zeroed::Zeroed::ZEROED,
        array_star: crate::compat::zeroed::Zeroed::ZEROED,
        quiet_c_extensions: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeclSpecKind {
    const ZEROED: Self = Self(0);
}

impl CppDefault for DeclSpecHead {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl crate::compat::zeroed::Zeroed for DeclSpecHead {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        keyword: crate::compat::zeroed::Zeroed::ZEROED,
        quiet_c_extensions: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeclSpecifier {
    const ZEROED: Self = Self {
        head: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for FunctionQualifierKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for FunctionQualifier {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        token: crate::compat::zeroed::Zeroed::ZEROED,
        has_operand: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        virt: crate::compat::zeroed::Zeroed::ZEROED,
        noexcept_operand: crate::compat::zeroed::Zeroed::ZEROED,
        throw_types: crate::compat::zeroed::Zeroed::ZEROED,
        trailing: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for PtrOperator {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        alternative: crate::compat::zeroed::Zeroed::ZEROED,
        class_name: crate::compat::zeroed::Zeroed::ZEROED,
        cv: crate::compat::zeroed::Zeroed::ZEROED,
        atomic: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for PackPosition {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Declarator {
    const ZEROED: Self = Self {
        r#abstract: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        c_prototype_star: crate::compat::zeroed::Zeroed::ZEROED,
        c_nested_type_attributes: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        pointers: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        nested: crate::compat::zeroed::Zeroed::ZEROED,
        suffixes: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for InitializerKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Initializer {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        array_copy: crate::compat::zeroed::Zeroed::ZEROED,
        explicit_c_extension: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        arguments: crate::compat::zeroed::Zeroed::ZEROED,
        array_element: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ParameterClause {
    const ZEROED: Self = Self {
        c_identifier_list: crate::compat::zeroed::Zeroed::ZEROED,
        c_prototype_star: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        ellipsis: crate::compat::zeroed::Zeroed::ZEROED,
        ellipsis_without_comma: crate::compat::zeroed::Zeroed::ZEROED,
        has_defaults: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        dependent_sole: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ParameterDeclaration {
    const ZEROED: Self = Self {
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        default_argument: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        requirement_type_dependent: crate::compat::zeroed::Zeroed::ZEROED,
        c_register_storage: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TemplateParameterKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for TemplateParameter {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        key: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        default_type: crate::compat::zeroed::Zeroed::ZEROED,
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        default_value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for TemplateParameterList {
    const ZEROED: Self = Self {
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TypeId {
    const ZEROED: Self = Self {
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for Initializer {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for ParameterClause {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for TypeId {
    type Reach = crate::compat::arena_link::reach::Narrow;
}

// Member-wise draft copies (see `DraftCopy`).
impl crate::compat::node::DraftCopy for DeclSpecifier {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            head: TaggedPtr::new_empty(*src.head.head()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|s| &s.head);
    }
}

impl crate::compat::node::DraftCopy for TypeId {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            specifiers: crate::compat::arena_slice::ListLinkCell::none(),
            declarator: crate::compat::node::OptRef::null(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|t| &t.specifiers);
        links.link(|t| &t.declarator);
    }
}

impl crate::compat::node::DraftCopy for Declarator {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            r#abstract: src.r#abstract,
            pack: Cell::new(src.pack.get()),
            c_prototype_star: src.c_prototype_star,
            c_nested_type_attributes: src.c_nested_type_attributes,
            location: src.location,
            pointers: ListLink::none(),
            name: crate::compat::node::OptRef::null(),
            nested: crate::compat::node::OptRef::null(),
            suffixes: ListLink::none(),
            attributes: crate::compat::node::OptRefCell::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|d| &d.pointers);
        links.link(|d| &d.name);
        links.link(|d| &d.nested);
        links.link(|d| &d.suffixes);
        links.link(|d| &d.attributes);
    }
}

impl crate::compat::node::DraftCopy for Attribute {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            head: crate::compat::node::TaggedPtr::new_empty(
                crate::compat::node::DraftCopy::copy_plain(src.head.head()),
            ),
            location: src.location,
            next: crate::compat::node::OptRefCell::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.tagged(|r| &r.head);
        links.link(|r| &r.next);
    }
}

impl crate::compat::node::DraftCopy for AttributeHead {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            gnu: src.gnu,
            on_type: std::cell::Cell::new(src.on_type.get()),
            standard: src.standard,
            on_class: src.on_class,
            continued: src.continued,
            pack: src.pack,
            c_declarator_prefix: std::cell::Cell::new(src.c_declarator_prefix.get()),
            expression: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.expression);
    }
}

impl crate::compat::node::DraftCopy for DeclaratorSuffix {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            parameters: crate::compat::node::OptRef::null(),
            qualifiers: crate::compat::arena_slice::ListLink::none(),
            bound: crate::compat::node::OptChild::null(),
            array_cv: src.array_cv,
            array_static: src.array_static,
            array_star: src.array_star,
            quiet_c_extensions: src.quiet_c_extensions,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.parameters);
        links.link(|r| &r.qualifiers);
        links.link(|r| &r.bound);
    }
}

impl crate::compat::node::DraftCopy for FunctionQualifier {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            token: src.token,
            has_operand: src.has_operand,
            location: src.location,
            virt: crate::compat::node::OptIdent::null(),
            noexcept_operand: crate::compat::node::OptChild::null(),
            throw_types: crate::compat::arena_slice::OptRefList::none(),
            trailing: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.virt);
        links.link(|r| &r.noexcept_operand);
        links.link(|r| &r.throw_types);
        links.link(|r| &r.trailing);
    }
}

impl crate::compat::node::DraftCopy for Initializer {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            array_copy: std::cell::Cell::new(src.array_copy.get()),
            explicit_c_extension: src.explicit_c_extension,
            location: src.location,
            expression: crate::compat::node::OptChild::null(),
            arguments: crate::compat::arena_slice::OptChildList::none(),
            array_element: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.expression);
        links.link(|r| &r.arguments);
        links.link(|r| &r.array_element);
    }
}

impl crate::compat::node::DraftCopy for ParameterClause {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            c_identifier_list: src.c_identifier_list,
            c_prototype_star: src.c_prototype_star,
            parameters: crate::compat::arena_slice::OptRefList::none(),
            ellipsis: src.ellipsis,
            ellipsis_without_comma: src.ellipsis_without_comma,
            has_defaults: src.has_defaults,
            location: src.location,
            dependent_sole: std::cell::Cell::new(src.dependent_sole.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.parameters);
    }
}

impl crate::compat::node::DraftCopy for ParameterDeclaration {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            specifiers: crate::compat::arena_slice::ListLinkCell::none(),
            declarator: crate::compat::node::OptRefCell::null(),
            default_argument: crate::compat::node::OptRef::null(),
            location: src.location,
            requirement_type_dependent: std::cell::Cell::new(src.requirement_type_dependent.get()),
            c_register_storage: std::cell::Cell::new(src.c_register_storage.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.link(|r| &r.default_argument);
    }
}

impl crate::compat::node::DraftCopy for PtrOperator {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            alternative: src.alternative,
            class_name: crate::compat::node::OptRef::null(),
            cv: crate::compat::arena_slice::ListLink::none(),
            atomic: src.atomic,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.class_name);
        links.link(|r| &r.cv);
    }
}

impl crate::compat::node::DraftCopy for TemplateParameter {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            key: src.key,
            pack: src.pack,
            location: src.location,
            name: crate::compat::node::OptIdent::null(),
            parameters: crate::compat::node::OptRef::null(),
            default_type: crate::compat::node::OptRef::null(),
            specifiers: crate::compat::arena_slice::ListLink::none(),
            declarator: crate::compat::node::OptRef::null(),
            default_value: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.parameters);
        links.link(|r| &r.default_type);
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.link(|r| &r.default_value);
    }
}

impl crate::compat::node::DraftCopy for TemplateParameterList {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            parameters: crate::compat::arena_slice::OptRefList::none(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.parameters);
    }
}
