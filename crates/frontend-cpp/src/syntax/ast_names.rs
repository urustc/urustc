//! Translation of dev/src/syntax/ast_names.h.

pub use super::ast_declarations_h::{ClassSpecifier, Decl, EnumSpecifier};
pub use super::ast_expressions_h::{BracedInitList, Expr};
pub use super::ast_statements_h::{CompoundStmt, Stmt};
pub use super::ast_types_h::{Declarator, ParameterDeclaration, TemplateParameterList, TypeId};
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use crate::compat::CppDefault;
use crate::compat::node::OptChild;
use std::cell::Cell;
use std::mem::MaybeUninit;

// Semantic forward declarations share their owning mapped record identities.
// Records whose source bodies remain pending retain opaque declarations here.
pub mod sema {
    pub use crate::asm_statements_h::AsmProgram;
    pub use crate::entity_records_h::DataMember;
    pub use crate::expression_facts_h::Conversion;
    pub use crate::expression_facts_h::ExprFacts;
    pub use crate::function_records_h::FunctionEntity;
    pub use crate::semantic_graph_h::Binding;
    pub use crate::semantic_types_h::Type;
    pub use crate::statement_facts_h::RangeForFacts;
}

pub use crate::compat::arena_slice::{
    ArenaSlice, ArrayLinkCell, ChildList, ListLink, OptChildList, OptChildListCell, OptRefList,
    Slice, SliceIter,
};
pub use crate::compat::node::{NodeHead, OptRef, RefNode};

// A template-argument: a type-id or an assignment-expression (14.3p2
// resolves the ambiguity to the type-id), optionally a pack expansion.
#[repr(C)]
pub struct TemplateArgument {
    pub r#type: OptRef<TypeId>,
    pub expression: OptChild<Expr>,
    pub pack: bool,
    // One-based typed fact for a body-local value fixed by analysis; copied
    // with the syntax on instantiation. No default member initializer in C++.
    pub fixed_value: Cell<u32>,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameComponentKind(pub u8);
impl NameComponentKind {
    pub const Identifier: Self = Self(0);
    pub const Operator: Self = Self(1);
    pub const Conversion: Self = Self(2);
    pub const LiteralOperator: Self = Self(3);
    pub const Destructor: Self = Self(4);
    pub const Decltype: Self = Self(5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameComponentHead {
    pub kind: NameComponentKind,
    // Preceded by the `template` keyword (14.2p4).
    pub template_keyword: bool,
    // A template-id: followed by `<` template-argument-list? `>`.
    pub has_arguments: bool,
    // Operator: the array forms `new[]` and `delete[]`.
    pub array_form: bool,
    // Operator: the operator's token; OP_LPAREN for `()`, OP_LSQUARE for
    // `[]`, OP_RSHIFT for `>>`, KW_NEW/KW_DELETE for allocation functions.
    pub op: TokenKind,
    // Operator: spelled as an alternative token (`and` for `&&`).
    pub alternative: bool,
    // Destructor: of a decltype-specifier rather than a class name.
    pub destructor_decltype: bool,
    // An instantiation's copy of a template-id whose argument list had a
    // pack expansion, now its elements (see SyntaxCloner::expanded_arguments).
    pub expanded: bool,
    pub location: u32,
}

#[repr(C)]
pub struct NameComponent {
    pub head: crate::compat::node::TaggedPtr<NameComponentHead, Identifier, TypeId, Expr>,
    pub arguments: ListLink<TemplateArgument>,
}

const _: () = assert!(
    std::mem::size_of::<NameComponent>() == urc_memory::host_layout(24, 40)
        && std::mem::align_of::<NameComponent>() == size_of::<usize>()
);

impl std::ops::Deref for NameComponent {
    type Target = NameComponentHead;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.head
    }
}

impl NameComponent {
    #[inline(always)]
    pub fn update_head(&mut self, f: impl FnOnce(&mut NameComponentHead)) {
        self.head.update_head(f);
    }

    #[inline(always)]
    pub fn identifier(&self) -> Option<&Identifier> {
        self.head.get_a()
    }

    #[inline(always)]
    pub fn conversion(&self) -> Option<RefNode<'_, TypeId>> {
        self.head.get_r1()
    }

    #[inline(always)]
    pub fn decltype_operand(&self) -> Option<crate::compat::node::Node<'_, Expr>> {
        self.head.get_n2()
    }

    #[inline(always)]
    pub fn identifier_ptr(&self) -> *const Identifier {
        self.head.ptr_a()
    }

    #[inline(always)]
    pub fn conversion_ptr(&self) -> *mut TypeId {
        self.head.ptr_n1()
    }

    #[inline(always)]
    pub fn decltype_operand_ptr(&self) -> *mut Expr {
        self.head.ptr_n2()
    }
}

// An id-expression, nested-name-specifier-qualified type name, or other name
// as written: an optional leading `::` and components separated by `::`.
#[repr(C)]
pub struct Name {
    pub global: bool,
    // Written as a typename-specifier (14.6p2). A cell: the parser decides
    // it after parse_name has returned the linked name.
    pub typename_keyword: Cell<bool>,
    pub components: ListLink<NameComponent>,
    pub location: u32,
    // Set by the analysis of a template definition: an id-expression whose
    // nested-name-specifier depends on a template parameter, assumed to
    // name no type (14.6p2); an instantiation where it names one is
    // ill-formed (14.6p6). A copy of the name keeps the fact.
    pub dependent_qualifier: Cell<bool>,
    // Set by a C++20 type-only context rather than a written keyword.
    // Set after the name is returned (a cell: lanes' request S-3).
    pub typename_implied: Cell<bool>,
}

impl Name {
    /// The address of the last component, computed without reading it. To
    /// access the result, the component slice must be nonempty and live in
    /// its arena.
    pub fn last(&self) -> *const NameComponent {
        self.components.at(self.components.len().wrapping_sub(1))
    }

    /// Preserves the C++ short circuit: a global name does not read
    /// components.size.
    #[inline(always)]
    pub fn qualified(&self) -> bool {
        self.global || self.components.len() > 1
    }
}

#[cold]
#[inline(never)]
fn empty_name_components() -> ! {
    panic!("name without components")
}

// Lane syntax-nodes: the C++ `*name->last()` read through the list member.
impl Name {
    /// The last component (C++ `*last()`): panics on an empty list, where
    /// the C++ dereference is undefined.
    #[inline(always)]
    pub fn last_component(&self) -> &NameComponent {
        match self.components.as_slice().last() {
            Some(last) => last,
            None => empty_name_components(),
        }
    }
}

impl CppDefault for TemplateArgument {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for NameComponent {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for Name {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        crate::compat::initialized_fields::write_uninit_field_at::<
            Name,
            _,
            { std::mem::offset_of!(Name, dependent_qualifier) },
        >(
            &mut storage,
            |record| &record.dependent_qualifier,
            MaybeUninit::new(Cell::new(false)),
        );
        crate::compat::initialized_fields::write_uninit_field_at::<
            Name,
            _,
            { std::mem::offset_of!(Name, typename_implied) },
        >(
            &mut storage,
            |record| &record.typename_implied,
            MaybeUninit::new(Cell::new(false)),
        );
        storage
    }
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for NameComponentKind {
    const ZEROED: Self = Self(0);
}

impl CppDefault for NameComponentHead {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl crate::compat::zeroed::Zeroed for NameComponentHead {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        template_keyword: crate::compat::zeroed::Zeroed::ZEROED,
        has_arguments: crate::compat::zeroed::Zeroed::ZEROED,
        array_form: crate::compat::zeroed::Zeroed::ZEROED,
        op: crate::compat::zeroed::Zeroed::ZEROED,
        alternative: crate::compat::zeroed::Zeroed::ZEROED,
        destructor_decltype: crate::compat::zeroed::Zeroed::ZEROED,
        expanded: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for NameComponent {
    const ZEROED: Self = Self {
        head: crate::compat::zeroed::Zeroed::ZEROED,
        arguments: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TemplateArgument {
    const ZEROED: Self = Self {
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        fixed_value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for Name {
    const ZEROED: Self = Self {
        global: crate::compat::zeroed::Zeroed::ZEROED,
        typename_keyword: crate::compat::zeroed::Zeroed::ZEROED,
        components: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        dependent_qualifier: crate::compat::zeroed::Zeroed::ZEROED,
        typename_implied: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for Name {
    type Reach = crate::compat::arena_link::reach::Narrow;
}

// Member-wise draft copies (see `DraftCopy`).
impl crate::compat::node::DraftCopy for Name {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            global: src.global,
            typename_keyword: Cell::new(src.typename_keyword.get()),
            components: ListLink::none(),
            location: src.location,
            dependent_qualifier: Cell::new(src.dependent_qualifier.get()),
            typename_implied: Cell::new(src.typename_implied.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|n| &n.components);
    }
}

impl crate::compat::node::DraftCopy for NameComponent {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            head: crate::compat::node::TaggedPtr::new_empty(*src.head.head()),
            arguments: ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|c| &c.head);
        links.link(|c| &c.arguments);
    }
}

impl crate::compat::node::DraftCopy for TemplateArgument {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            r#type: crate::compat::node::OptRef::null(),
            expression: OptChild::null(),
            pack: src.pack,
            fixed_value: Cell::new(src.fixed_value.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|a| &a.r#type);
        links.link(|a| &a.expression);
    }
}
