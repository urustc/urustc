//! Translation of dev/src/syntax/ast_declarations.h.

use super::ast_expressions_h::*;
use super::ast_names_h::*;
use super::ast_statements_h::*;
use super::ast_types_h::*;
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use super::visibility_pragma_h::VisibilityPragma;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::StableSliceCell;
use crate::compat::node::{Node, OptChild, OptIdent, SpellingLink};
use crate::construction::write_uninit_field;
use std::cell::Cell;
use std::mem::MaybeUninit;

/// The declaration family, whose tag heads every declaration record.
pub struct Decls;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclKind(pub u8);
impl DeclKind {
    pub const Empty: Self = Self(0);
    pub const Namespace: Self = Self(1);
    pub const NamespaceAlias: Self = Self(2);
    pub const UsingDirective: Self = Self(3);
    pub const UsingDeclaration: Self = Self(4);
    pub const Alias: Self = Self(5);
    pub const ExplicitInstantiation: Self = Self(6);
    pub const Template: Self = Self(7);
    pub const Class: Self = Self(8);
    pub const Enum: Self = Self(9);
    pub const StaticAssert: Self = Self(10);
    pub const SpecialMember: Self = Self(11);
    pub const Function: Self = Self(12);
    pub const Simple: Self = Self(13);
    pub const Linkage: Self = Self(14);
    pub const BitField: Self = Self(15);
    pub const Access: Self = Self(16);
    pub const Asm: Self = Self(17);
    pub const DeductionGuide: Self = Self(18);
    pub const Concept: Self = Self(19);
    pub const ConstrainedTemplate: Self = Self(20);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decl {
    pub kind: DeclKind,
    pub pragma_visibility: VisibilityPragma,
    pub location: u32,
}

// Namespace-scope basic asm, with analysis-owned assembly text.
#[repr(C)]
pub struct AsmDecl {
    pub base_: Decl,
    pub text: SpellingLink,
    assembly: StableSliceCell<u8>,
}

impl AsmDecl {
    pub(crate) fn assembly_storage(&self) -> &StableSliceCell<u8> {
        &self.assembly
    }

    pub fn assembly_source(&self) -> *const u8 {
        self.assembly.begin().cast_const()
    }

    pub fn assembly_size(&self) -> u32 {
        self.assembly.len()
    }

    pub fn assembly_bytes(&self) -> &[u8] {
        self.assembly.as_slice()
    }
}

const _: () = {
    #[repr(C)]
    struct OriginalAssemblyLayout {
        base: Decl,
        text: TokenSpelling,
        source: Cell<*const u8>,
        size: Cell<u32>,
    }
    assert!(size_of::<AsmDecl>() == size_of::<OriginalAssemblyLayout>());
    assert!(align_of::<AsmDecl>() == align_of::<OriginalAssemblyLayout>());
    assert!(
        std::mem::offset_of!(AsmDecl, assembly)
            == std::mem::offset_of!(OriginalAssemblyLayout, source)
    );
};

impl CppDefault for AsmDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            assembly,
            MaybeUninit::new(StableSliceCell::none())
        );
        storage
    }
}

#[repr(C)]
pub struct NamespaceDecl {
    pub base_: Decl,
    pub name: OptIdent<Identifier>,
    pub is_inline: bool,
    pub declarations: OptChildList<Decl>,
    // The kept attributes (GNU abi_tag) before or after the name.
    pub attributes: OptRef<Attribute>,
}

#[repr(C)]
pub struct NamespaceAliasDecl {
    pub base_: Decl,
    pub name: OptIdent<Identifier>,
    pub target: OptRef<Name>,
}

// using-directive and using-declaration.
#[repr(C)]
pub struct UsingDecl {
    pub base_: Decl,
    pub target: OptRef<Name>,
    pub typename_keyword: bool,
    // A using-declaration with Clang's using_if_exists attribute.
    pub if_exists: bool,
    pub pack: bool,
    pub expanded_pack: bool,
    pub using_enum: bool,
    pub expanded: OptRefList<Name>,
    pub following: OptChild<UsingDecl>,
}

#[repr(C)]
pub struct AliasDecl {
    pub base_: Decl,
    pub name: OptIdent<Identifier>,
    pub r#type: OptRef<TypeId>,
    // The attributes after its identifier (GNU aligned among them).
    pub attributes: OptRef<Attribute>,
    // The declaration semantic analysis made of it.
    pub declared: Link<sema::Binding>,
}

#[repr(C)]
pub struct ExplicitInstantiationDecl {
    pub base_: Decl,
    pub is_extern: bool,
    pub declaration: OptChild<Decl>,
}

#[repr(C)]
pub struct TemplateDecl {
    pub base_: Decl,
    pub parameters: OptRef<TemplateParameterList>,
    pub declaration: OptChild<Decl>,
}

// A class-specifier or elaborated class declaration standing alone.
#[repr(C)]
pub struct ClassDecl {
    pub base_: Decl,
    pub specifier: DeclSpecifier,
}

#[repr(C)]
pub struct EnumDecl {
    pub base_: Decl,
    pub enum_specifier: OptRef<EnumSpecifier>,
}

#[repr(C)]
pub struct StaticAssertDecl {
    pub base_: Decl,
    pub condition: OptChild<Expr>,
    pub has_message: bool,
    // The message token is a user-defined string literal (2.14.8).
    pub user_defined_message: bool,
    // A condition independent of its template arguments can share its
    // successful semantic check across instantiations. Failed or dependent
    // conditions retain the ordinary instantiation-time checks.
    pub independent_condition: Cell<bool>,
    pub condition_checked: Cell<bool>,
    pub message: SpellingLink,
}

#[repr(C)]
pub struct MemInitializer {
    pub name: OptRef<Name>,
    pub braced: bool,
    pub pack: bool,
    pub arguments: OptChildList<Expr>,
    pub list: OptChild<BracedInitList>,
    pub location: u32,
}

#[repr(C)]
pub struct CtorInitializer {
    pub initializers: ListLink<MemInitializer>,
    pub location: u32,
}

// compound-statement or function-try-block, with the ctor-initializer.
#[repr(C)]
pub struct FunctionBody {
    // Cell links (contract 6.5): a deferred body is filled after its
    // declaration is linked, through a LateRecord token.
    pub ctor_initializer: crate::compat::node::OptRefCell<CtorInitializer>,
    pub body: crate::compat::node::OptChildCell<CompoundStmt>,
    // A function-try-block's statement (15p1): `body` and the handlers;
    // null for an ordinary body.
    pub try_block: crate::compat::node::OptChildCell<TryStmt>,
    // The first call of a reserved `__builtin_` name no builtin registry
    // holds (hosted compilations; see Analyzer::define_function). Written
    // when the body's parse ends, after the record is linked: a cell filled
    // through the body's LateRecord token.
    pub reserved_call: crate::compat::node::OptIdentCell<Identifier>,
}

#[repr(C)]
pub struct InitDeclarator {
    pub declarator: OptRef<Declarator>,
    pub initializer: OptRef<Initializer>,
    // The declaration semantic analysis made of it.
    pub declared: Link<sema::Binding>,
    // The ordinals among the unit's tokens of the declarator's first token
    // and of the token after the init-declarator (a simple-declaration's;
    // 0 elsewhere).
    pub first_token: u32,
    pub end_token: u32,
}

#[repr(C)]
pub struct SimpleDecl {
    pub base_: Decl,
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarators: ListLink<InitDeclarator>,
    // The attributes before or among the decl-specifiers.
    pub attributes: OptRef<Attribute>,
    // A structured binding declaration (C++17's 11.5, an extension here;
    // syntax/parser_declarations.cpp): the first declarator is the object
    // e's, `ref [a, b]` with the initializer (none in a range-based for,
    // whose for-range-declaration declares e), the others the names alone.
    pub decomposition: bool,
}

#[repr(C)]
pub struct FunctionDecl {
    pub base_: Decl,
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    pub body: FunctionBody,
    pub attributes: OptRef<Attribute>,
    // The declaration semantic analysis made of it.
    pub declared: Link<sema::Binding>,
}

// A constructor, destructor or conversion function declared without a
// type (the grammar's special-member-declaration/-definition).
#[repr(C)]
pub struct SpecialMemberDecl {
    pub base_: Decl,
    pub definition: bool,
    // The member-function-specifiers (inline, virtual, explicit, constexpr,
    // friend, static) as keyword specifiers.
    pub specifiers: ListLink<DeclSpecifier>,
    pub name: OptRef<Name>,
    pub declarator: OptRef<Declarator>,
    pub initializer: OptRef<Initializer>,
    pub body: FunctionBody,
    // A cell (contract R8): try_special_member links the leading attributes
    // after the declaration is published (its body may be deferred).
    pub attributes: crate::compat::node::OptRefCell<Attribute>,
    // The declaration semantic analysis made of it.
    pub declared: Link<sema::Binding>,
}

const _: () = assert!(
    std::mem::size_of::<SpecialMemberDecl>() == urc_memory::host_layout(56, 104)
        && std::mem::align_of::<SpecialMemberDecl>() == size_of::<usize>()
        && std::mem::offset_of!(SpecialMemberDecl, attributes) == urc_memory::host_layout(48, 88)
        && std::mem::offset_of!(SpecialMemberDecl, declared) == urc_memory::host_layout(52, 96)
);

#[repr(C)]
pub struct LinkageDecl {
    pub base_: Decl,
    // The string-literal's contents without quotes ("C", "C++").
    pub language: SpellingLink,
    // `extern "C" { ... }` rather than a single declaration, which is
    // treated as if it had the extern specifier (7.5p7).
    pub braced: bool,
    pub declarations: OptChildList<Decl>,
}

#[repr(C)]
pub struct BitFieldWidth {
    pub index: u32,
    pub width: OptChild<Expr>,
}

#[repr(C)]
pub struct BitFieldDecl {
    pub base_: SimpleDecl,
    // Ordered subset of declarators that have widths.
    pub widths: ListLink<BitFieldWidth>,
}

impl BitFieldDecl {
    pub fn take_width_node<'a>(
        field: Node<'a, Self>,
        index: u32,
        next: &mut u32,
    ) -> Option<Node<'a, Expr>> {
        match field.get().widths.get(*next) {
            Some(entry) if entry.index == index => {
                *next += 1;
                entry.width.get()
            }
            _ => None,
        }
    }

    pub fn take_width(field: Node<'_, Self>, index: u32, next: &mut u32) -> *const Expr {
        Self::take_width_node(field, index, next)
            .map_or(std::ptr::null(), |node| node.as_ptr().cast_const())
    }
}

#[repr(C)]
pub struct AccessDecl {
    pub base_: Decl,
    pub access: TokenKind,
}

#[repr(C)]
pub struct BaseSpecifier {
    pub is_virtual: bool,
    // `virtual` was written before the access-specifier.
    pub virtual_first: bool,
    pub has_access: bool,
    pub pack: bool,
    pub access: TokenKind,
    pub name: OptRef<Name>,
    pub location: u32,
    // Set by the analysis of a template definition: the base names a type
    // that depends on a template parameter (14.6.2p3: unqualified lookup
    // does not search it, in the template or in an instantiation, whose
    // copy of the specifier keeps the fact).
    pub dependent: Cell<bool>,
}

#[repr(C)]
pub struct ClassSpecifier {
    pub key: TokenKind,
    pub r#final: bool,
    pub has_base_clause: bool,
    pub pragma_visibility: VisibilityPragma,
    pub name: OptRef<Name>,
    pub bases: ListLink<BaseSpecifier>,
    pub members: OptChildList<Decl>,
    pub location: u32,
    // Ordinals in the unit's token sequence of the class-key and of the
    // token after the closing brace (the course dump's unnamed-class names).
    pub first_token: u64,
    pub end_token: u64,
    // An anonymous union's unnamed object (9.5p5), in semantics mode.
    pub storage: Link<sema::Binding>,
    // The attributes after the class-key (alignas), and the packing in
    // effect where the class is defined (#pragma pack; 0 for none).
    pub attributes: OptRef<Attribute>,
    pub pack: u32,
}

#[repr(C)]
pub struct Enumerator {
    pub name: OptIdent<Identifier>,
    pub value: OptChild<Expr>,
    pub location: u32,
}

#[repr(C)]
pub struct EnumSpecifier {
    // KW_CLASS or KW_STRUCT for a scoped enumeration.
    pub scoped: bool,
    pub has_body: bool,
    pub key: TokenKind,
    // Null for an unnamed enumeration; qualified when it defines a member
    // enumeration out of its class (7.2p4).
    pub name: OptRef<Name>,
    pub underlying: OptRef<TypeId>,
    // Cells (contract R8, request S-8): parse_enum_specifier records the
    // definition in its enum scope before it reads the enumerator-list, and
    // writes these three members after that, through the published record.
    pub enumerators: crate::compat::arena_slice::ListLinkCell<Enumerator>,
    // GNU abi_tag after the enum-key (pa28), the attributes kept there.
    pub attributes: crate::compat::node::OptRefCell<Attribute>,
    // The enumerator-list ends with a comma.
    pub trailing_comma: Cell<bool>,
    pub location: u32,
}

const _: () = assert!(
    std::mem::size_of::<EnumSpecifier>() == urc_memory::host_layout(32, 56)
        && std::mem::align_of::<EnumSpecifier>() == size_of::<usize>()
        && std::mem::offset_of!(EnumSpecifier, enumerators) == 3 * size_of::<usize>()
        && std::mem::offset_of!(EnumSpecifier, attributes) == 5 * size_of::<usize>()
        && std::mem::offset_of!(EnumSpecifier, trailing_comma) == 6 * size_of::<usize>()
        && std::mem::offset_of!(EnumSpecifier, location) == urc_memory::host_layout(28, 52)
);

#[repr(C)]
pub struct TranslationUnit {
    pub declarations: OptChildList<Decl>,
    pub assembly_declarations: u32,
    pub has_inline_assembly: bool,
}

impl CppDefault for Decl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            pragma_visibility,
            MaybeUninit::new(VisibilityPragma::default())
        );
        storage
    }
}

impl CppDefault for NamespaceDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        storage
    }
}

impl CppDefault for NamespaceAliasDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for UsingDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(Self, &mut storage, pack, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, expanded_pack, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, using_enum, MaybeUninit::new(false));
        write_uninit_field!(
            Self,
            &mut storage,
            expanded,
            MaybeUninit::new(OptRefList::none())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            following,
            MaybeUninit::new(OptChild::null())
        );
        storage
    }
}

impl CppDefault for AliasDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for ExplicitInstantiationDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for TemplateDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for ClassDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(Self, &mut storage, specifier, DeclSpecifier::cpp_default());
        storage
    }
}

impl CppDefault for EnumDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for StaticAssertDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            independent_condition,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            condition_checked,
            MaybeUninit::new(Cell::new(false))
        );
        storage
    }
}

impl CppDefault for MemInitializer {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for CtorInitializer {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for FunctionBody {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            reserved_call,
            MaybeUninit::new(crate::compat::node::OptIdentCell::null())
        );
        storage
    }
}

impl CppDefault for InitDeclarator {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        write_uninit_field!(Self, &mut storage, first_token, MaybeUninit::new(0));
        write_uninit_field!(Self, &mut storage, end_token, MaybeUninit::new(0));
        storage
    }
}

impl CppDefault for SimpleDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, decomposition, MaybeUninit::new(false));
        storage
    }
}

impl CppDefault for FunctionDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(Self, &mut storage, body, FunctionBody::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for SpecialMemberDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        write_uninit_field!(Self, &mut storage, body, FunctionBody::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(crate::compat::node::OptRefCell::null())
        );
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for LinkageDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for BitFieldWidth {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for BitFieldDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, SimpleDecl::cpp_default());
        storage
    }
}

impl CppDefault for AccessDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

impl CppDefault for BaseSpecifier {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            dependent,
            MaybeUninit::new(Cell::new(false))
        );
        storage
    }
}

impl CppDefault for ClassSpecifier {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            pragma_visibility,
            MaybeUninit::new(VisibilityPragma::default())
        );
        write_uninit_field!(Self, &mut storage, storage, MaybeUninit::new(Link::null()));
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, pack, MaybeUninit::new(0));
        storage
    }
}

impl CppDefault for Enumerator {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for EnumSpecifier {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for TranslationUnit {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            assembly_declarations,
            MaybeUninit::new(0)
        );
        write_uninit_field!(
            Self,
            &mut storage,
            has_inline_assembly,
            MaybeUninit::new(false)
        );
        storage
    }
}

#[repr(C)]
pub struct ConceptDecl {
    pub base_: Decl,
    pub name: OptIdent<Identifier>,
    pub constraint: OptChild<Expr>,
}
impl CppDefault for ConceptDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

#[repr(C)]
pub struct ConstrainedTemplateDecl {
    pub base_: TemplateDecl,
    pub constraint: OptChild<Expr>,
}
impl CppDefault for ConstrainedTemplateDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, TemplateDecl::cpp_default());
        storage
    }
}

#[repr(C)]
pub struct DeductionGuideDecl {
    pub base_: Decl,
    pub name: OptIdent<Identifier>,
    pub parameters: OptRef<ParameterClause>,
    pub result: OptRef<TypeId>,
    pub is_explicit: bool,
}
impl CppDefault for DeductionGuideDecl {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Decl::cpp_default());
        storage
    }
}

// The ordinary template layout stays unchanged; only the tag-selected derived
// node owns a requires-clause.
pub fn IsTemplateDeclaration(kind: DeclKind) -> bool {
    kind == DeclKind::Template || kind == DeclKind::ConstrainedTemplate
}
pub fn TemplateConstraintNode<'a>(decl: Node<'a, TemplateDecl>) -> Option<Node<'a, Expr>> {
    decl.downcast::<ConstrainedTemplateDecl>()
        .and_then(|constrained| constrained.get().constraint.get())
}

pub fn TemplateConstraint(decl: Node<'_, TemplateDecl>) -> *const Expr {
    TemplateConstraintNode(decl).map_or(std::ptr::null(), |node| node.as_ptr().cast_const())
}

impl crate::compat::zeroed::Zeroed for BaseSpecifier {
    const ZEROED: Self = Self {
        is_virtual: crate::compat::zeroed::Zeroed::ZEROED,
        virtual_first: crate::compat::zeroed::Zeroed::ZEROED,
        has_access: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        access: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        dependent: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for Enumerator {
    const ZEROED: Self = Self {
        name: crate::compat::zeroed::Zeroed::ZEROED,
        value: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for InitDeclarator {
    const ZEROED: Self = Self {
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        initializer: crate::compat::zeroed::Zeroed::ZEROED,
        declared: crate::compat::zeroed::Zeroed::ZEROED,
        first_token: crate::compat::zeroed::Zeroed::ZEROED,
        end_token: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for MemInitializer {
    const ZEROED: Self = Self {
        name: crate::compat::zeroed::Zeroed::ZEROED,
        braced: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        arguments: crate::compat::zeroed::Zeroed::ZEROED,
        list: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for CtorInitializer {
    const ZEROED: Self = Self {
        initializers: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for FunctionBody {
    const ZEROED: Self = Self {
        ctor_initializer: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        try_block: crate::compat::zeroed::Zeroed::ZEROED,
        reserved_call: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ClassSpecifier {
    const ZEROED: Self = Self {
        key: crate::compat::zeroed::Zeroed::ZEROED,
        r#final: crate::compat::zeroed::Zeroed::ZEROED,
        has_base_clause: crate::compat::zeroed::Zeroed::ZEROED,
        pragma_visibility: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        bases: crate::compat::zeroed::Zeroed::ZEROED,
        members: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        first_token: crate::compat::zeroed::Zeroed::ZEROED,
        end_token: crate::compat::zeroed::Zeroed::ZEROED,
        storage: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for EnumSpecifier {
    const ZEROED: Self = Self {
        scoped: crate::compat::zeroed::Zeroed::ZEROED,
        has_body: crate::compat::zeroed::Zeroed::ZEROED,
        key: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        underlying: crate::compat::zeroed::Zeroed::ZEROED,
        enumerators: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        trailing_comma: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for VisibilityPragma {
    const ZEROED: Self = Self {
        value: crate::compat::zeroed::Zeroed::ZEROED,
        specified: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeclKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Decl {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        pragma_visibility: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ConceptDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        constraint: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SimpleDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarators: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        decomposition: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for ClassSpecifier {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for EnumSpecifier {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for InitDeclarator {
    type Reach = crate::compat::arena_link::reach::Narrow;
}
impl crate::compat::arena_link::LinkTarget for MemInitializer {
    type Reach = crate::compat::arena_link::reach::Narrow;
}

// Member-wise draft copies (see `DraftCopy`).
impl crate::compat::node::DraftCopy for SimpleDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            specifiers: ListLink::none(),
            declarators: ListLink::none(),
            attributes: crate::compat::node::OptRef::null(),
            decomposition: src.decomposition,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|d| &d.specifiers);
        links.link(|d| &d.declarators);
        links.link(|d| &d.attributes);
    }
}

impl crate::compat::node::DraftCopy for InitDeclarator {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            declarator: crate::compat::node::OptRef::null(),
            initializer: crate::compat::node::OptRef::null(),
            declared: Link::null(),
            first_token: src.first_token,
            end_token: src.end_token,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|d| &d.declarator);
        links.link(|d| &d.initializer);
        links.link(|d| &d.declared);
    }
}

impl crate::compat::node::DraftCopy for BaseSpecifier {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            is_virtual: src.is_virtual,
            virtual_first: src.virtual_first,
            has_access: src.has_access,
            pack: src.pack,
            access: src.access,
            name: crate::compat::node::OptRef::null(),
            location: src.location,
            dependent: Cell::new(src.dependent.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|b| &b.name);
    }
}

impl crate::compat::node::DraftCopy for AliasDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            name: crate::compat::node::OptIdent::null(),
            r#type: crate::compat::node::OptRef::null(),
            attributes: crate::compat::node::OptRef::null(),
            declared: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.r#type);
        links.link(|r| &r.attributes);
        links.link(|r| &r.declared);
    }
}

impl crate::compat::node::DraftCopy for BitFieldDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            widths: crate::compat::arena_slice::ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.widths);
    }
}

impl crate::compat::node::DraftCopy for BitFieldWidth {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            index: src.index,
            width: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.width);
    }
}

impl crate::compat::node::DraftCopy for ClassDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            specifier: crate::compat::node::DraftCopy::copy_plain(&src.specifier),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.specifier);
    }
}

impl crate::compat::node::DraftCopy for ClassSpecifier {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            key: src.key,
            r#final: src.r#final,
            has_base_clause: src.has_base_clause,
            pragma_visibility: src.pragma_visibility,
            name: crate::compat::node::OptRef::null(),
            bases: crate::compat::arena_slice::ListLink::none(),
            members: crate::compat::arena_slice::OptChildList::none(),
            location: src.location,
            first_token: src.first_token,
            end_token: src.end_token,
            storage: crate::compat::arena_link::Link::null(),
            attributes: crate::compat::node::OptRef::null(),
            pack: src.pack,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.bases);
        links.link(|r| &r.members);
        links.link(|r| &r.storage);
        links.link(|r| &r.attributes);
    }
}

impl crate::compat::node::DraftCopy for ConceptDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            name: crate::compat::node::OptIdent::null(),
            constraint: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.constraint);
    }
}

impl crate::compat::node::DraftCopy for ConstrainedTemplateDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            constraint: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.constraint);
    }
}

impl crate::compat::node::DraftCopy for TemplateDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            parameters: crate::compat::node::OptRef::null(),
            declaration: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.parameters);
        links.link(|r| &r.declaration);
    }
}

impl crate::compat::node::DraftCopy for CtorInitializer {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            initializers: crate::compat::arena_slice::ListLink::none(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.initializers);
    }
}

impl crate::compat::node::DraftCopy for DeductionGuideDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            name: crate::compat::node::OptIdent::null(),
            parameters: crate::compat::node::OptRef::null(),
            result: crate::compat::node::OptRef::null(),
            is_explicit: src.is_explicit,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.parameters);
        links.link(|r| &r.result);
    }
}

impl crate::compat::node::DraftCopy for EnumDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            enum_specifier: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.enum_specifier);
    }
}

impl crate::compat::node::DraftCopy for Enumerator {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            name: crate::compat::node::OptIdent::null(),
            value: crate::compat::node::OptChild::null(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.value);
    }
}

impl crate::compat::node::DraftCopy for EnumSpecifier {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            scoped: src.scoped,
            has_body: src.has_body,
            key: src.key,
            name: crate::compat::node::OptRef::null(),
            underlying: crate::compat::node::OptRef::null(),
            enumerators: crate::compat::arena_slice::ListLinkCell::none(),
            attributes: crate::compat::node::OptRefCell::null(),
            trailing_comma: Cell::new(src.trailing_comma.get()),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.underlying);
        links.link(|r| &r.enumerators);
        links.link(|r| &r.attributes);
    }
}

impl crate::compat::node::DraftCopy for ExplicitInstantiationDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            is_extern: src.is_extern,
            declaration: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.declaration);
    }
}

impl crate::compat::node::DraftCopy for FunctionBody {
    #[inline(always)]
    fn copy_plain(_: &Self) -> Self {
        Self {
            ctor_initializer: crate::compat::node::OptRefCell::null(),
            body: crate::compat::node::OptChildCell::null(),
            try_block: crate::compat::node::OptChildCell::null(),
            reserved_call: crate::compat::node::OptIdentCell::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.ctor_initializer);
        links.link(|r| &r.body);
        links.link(|r| &r.try_block);
        links.link(|r| &r.reserved_call);
    }
}

impl crate::compat::node::DraftCopy for FunctionDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            specifiers: crate::compat::arena_slice::ListLink::none(),
            declarator: crate::compat::node::OptRef::null(),
            body: crate::compat::node::DraftCopy::copy_plain(&src.body),
            attributes: crate::compat::node::OptRef::null(),
            declared: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.record(|r| &r.body);
        links.link(|r| &r.attributes);
        links.link(|r| &r.declared);
    }
}

impl crate::compat::node::DraftCopy for LinkageDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            language: crate::compat::node::SpellingLink::empty(),
            braced: src.braced,
            declarations: crate::compat::arena_slice::OptChildList::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.language);
        links.link(|r| &r.declarations);
    }
}

impl crate::compat::node::DraftCopy for MemInitializer {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            name: crate::compat::node::OptRef::null(),
            braced: src.braced,
            pack: src.pack,
            arguments: crate::compat::arena_slice::OptChildList::none(),
            list: crate::compat::node::OptChild::null(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.arguments);
        links.link(|r| &r.list);
    }
}

impl crate::compat::node::DraftCopy for NamespaceDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            name: crate::compat::node::OptIdent::null(),
            is_inline: src.is_inline,
            declarations: crate::compat::arena_slice::OptChildList::none(),
            attributes: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.declarations);
        links.link(|r| &r.attributes);
    }
}

impl crate::compat::node::DraftCopy for SpecialMemberDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            definition: src.definition,
            specifiers: crate::compat::arena_slice::ListLink::none(),
            name: crate::compat::node::OptRef::null(),
            declarator: crate::compat::node::OptRef::null(),
            initializer: crate::compat::node::OptRef::null(),
            body: crate::compat::node::DraftCopy::copy_plain(&src.body),
            attributes: crate::compat::node::OptRefCell::null(),
            declared: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.name);
        links.link(|r| &r.declarator);
        links.link(|r| &r.initializer);
        links.record(|r| &r.body);
        links.link(|r| &r.attributes);
        links.link(|r| &r.declared);
    }
}

impl crate::compat::node::DraftCopy for StaticAssertDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            condition: crate::compat::node::OptChild::null(),
            has_message: src.has_message,
            user_defined_message: src.user_defined_message,
            independent_condition: std::cell::Cell::new(src.independent_condition.get()),
            condition_checked: std::cell::Cell::new(src.condition_checked.get()),
            message: crate::compat::node::SpellingLink::empty(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.condition);
        links.link(|r| &r.message);
    }
}

impl crate::compat::node::DraftCopy for UsingDecl {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_,
            target: crate::compat::node::OptRef::null(),
            typename_keyword: src.typename_keyword,
            if_exists: src.if_exists,
            pack: src.pack,
            expanded_pack: src.expanded_pack,
            using_enum: src.using_enum,
            expanded: crate::compat::arena_slice::OptRefList::none(),
            following: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.target);
        links.link(|r| &r.expanded);
        links.link(|r| &r.following);
    }
}

// Member-wise zero values (step K, item D): every member's Zeroed,
// the value Staged::draft/node writes (C++ make<T>() and its member
// initializers; members C++ leaves indeterminate are zero too).
impl crate::compat::zeroed::Zeroed for AccessDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        access: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for AliasDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        declared: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for AsmDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        text: crate::compat::zeroed::Zeroed::ZEROED,
        assembly: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for BitFieldDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        widths: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ClassDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        specifier: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeductionGuideDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        result: crate::compat::zeroed::Zeroed::ZEROED,
        is_explicit: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for EnumDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        enum_specifier: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ExplicitInstantiationDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        is_extern: crate::compat::zeroed::Zeroed::ZEROED,
        declaration: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LinkageDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        language: crate::compat::zeroed::Zeroed::ZEROED,
        braced: crate::compat::zeroed::Zeroed::ZEROED,
        declarations: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for NamespaceAliasDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        target: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for NamespaceDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        is_inline: crate::compat::zeroed::Zeroed::ZEROED,
        declarations: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SpecialMemberDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        definition: crate::compat::zeroed::Zeroed::ZEROED,
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        initializer: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        declared: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for StaticAssertDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
        has_message: crate::compat::zeroed::Zeroed::ZEROED,
        user_defined_message: crate::compat::zeroed::Zeroed::ZEROED,
        independent_condition: crate::compat::zeroed::Zeroed::ZEROED,
        condition_checked: crate::compat::zeroed::Zeroed::ZEROED,
        message: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TranslationUnit {
    const ZEROED: Self = Self {
        declarations: crate::compat::zeroed::Zeroed::ZEROED,
        assembly_declarations: crate::compat::zeroed::Zeroed::ZEROED,
        has_inline_assembly: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for UsingDecl {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        target: crate::compat::zeroed::Zeroed::ZEROED,
        typename_keyword: crate::compat::zeroed::Zeroed::ZEROED,
        if_exists: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        expanded_pack: crate::compat::zeroed::Zeroed::ZEROED,
        using_enum: crate::compat::zeroed::Zeroed::ZEROED,
        expanded: crate::compat::zeroed::Zeroed::ZEROED,
        following: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for BitFieldWidth {
    const ZEROED: Self = Self {
        index: crate::compat::zeroed::Zeroed::ZEROED,
        width: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
