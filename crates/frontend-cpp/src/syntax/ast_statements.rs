//! Translation of dev/src/syntax/ast_statements.h.

use super::ast_expressions_h::*;
use super::ast_names_h::*;
use super::ast_types_h::*;
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::node::{ChildPrefix, Node, OptChild, OptIdent, SpellingLink};
use crate::construction::write_uninit_field;
use std::cell::Cell;
use std::mem::MaybeUninit;

/// The statement family, whose tag heads every statement record.
pub struct Stmts;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StmtKind(pub u8);
impl StmtKind {
    pub const Compound: Self = Self(0);
    pub const Expression: Self = Self(1);
    pub const Declaration: Self = Self(2);
    pub const If: Self = Self(3);
    pub const Switch: Self = Self(4);
    pub const While: Self = Self(5);
    pub const Do: Self = Self(6);
    pub const For: Self = Self(7);
    pub const RangeFor: Self = Self(8);
    pub const Case: Self = Self(9);
    pub const Default: Self = Self(10);
    pub const Labeled: Self = Self(11);
    pub const Break: Self = Self(12);
    pub const Continue: Self = Self(13);
    pub const Goto: Self = Self(14);
    pub const Return: Self = Self(15);
    pub const Throw: Self = Self(16);
    pub const Try: Self = Self(17);
    pub const Ambiguous: Self = Self(18);
    pub const Asm: Self = Self(19);
}

pub const kCoroutineOperation: u8 = 1;
pub const kOrdinaryReturn: u8 = 2;

#[repr(C)]
#[derive(Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    // A compound statement the parser made of a C++17 selection statement's
    // init-statement and the statement (`{ init-statement if (...) ... }`,
    // see Parser::with_selection_init): no block of the source, its names
    // are the selection statement's (see Analyzer::compound).
    pub selection_init: bool,
    // Syntax from this function alone, recorded on its outer compound.
    // Set after the compound statement is returned (a cell: lanes' request
    // E2-7; Stmt is no longer Copy).
    pub function_body_syntax: Cell<u8>,
    pub c_float_settings: u8,
    pub location: u32,
}

impl Stmt {
    pub const FenvAccess: u8 = 1;
    pub const FloatContract: u8 = 2;
    pub const ComplexLimitedRange: u8 = 4;
}

/// A linked statement list with the closing location in the slice's tail.
pub type CompoundItems = crate::compat::arena_slice::LocatedChildList<Stmt>;

#[repr(C)]
pub struct CompoundStmt {
    pub base_: Stmt,
    pub items: CompoundItems,
}

/// Lend the compound's linked children in source order, keeping their
/// whole-node identities for the kind-selected projections.
pub(super) fn compound_statements<'a>(
    compound: Node<'a, CompoundStmt>,
) -> impl Iterator<Item = Node<'a, Stmt>> {
    compound.get().items.iter()
}

#[repr(C)]
pub struct ExpressionStmt {
    pub base_: Stmt,
    pub expression: OptChild<Expr>,
}

#[repr(C)]
pub struct DeclarationStmt {
    pub base_: Stmt,
    pub declaration: OptChild<Decl>,
}

#[repr(C)]
pub struct ConditionDeclaration {
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    pub initializer: OptRef<Initializer>,
    // The declaration semantic analysis made of it, and the conversion of
    // the declared variable's value the condition applies (to bool, or the
    // promotion of a switch condition).
    pub declared: Link<sema::Binding>,
    pub conversion: Link<sema::Conversion>,
}

// An expression or a condition declaration (6.4).
#[repr(C)]
pub struct Condition {
    pub expression: OptChild<Expr>,
    pub declaration: OptRef<ConditionDeclaration>,
}

#[repr(C)]
pub struct IfStmt {
    pub base_: Stmt,
    pub condition: Condition,
    pub then_branch: OptChild<Stmt>,
    pub else_branch: OptChild<Stmt>,
    // `if constexpr` (C++17 6.4.1p2, a GNU extension in C++11 that hosted
    // headers use).
    pub is_constexpr: bool,
    // Set by semantic analysis of an `if constexpr` outside a template
    // definition: its condition's value (1 false, 2 true). The branch it
    // does not select is discarded: neither analyzed (instantiated) nor
    // lowered.
    pub constexpr_value: Cell<u8>,
}

/// The then branch unless an `if constexpr` discarded it; the returned
/// address is borrowed.
pub fn LiveThen(stmt: &IfStmt) -> *const Stmt {
    if stmt.constexpr_value.get() == 1 {
        std::ptr::null()
    } else {
        stmt.then_branch.ptr()
    }
}

/// The else branch unless an `if constexpr` discarded it; as in the C++
/// ternary, else_branch is not read for a discarded else branch.
pub fn LiveElse(stmt: &IfStmt) -> *const Stmt {
    if stmt.constexpr_value.get() == 2 {
        std::ptr::null()
    } else {
        stmt.else_branch.ptr()
    }
}

// The branches of an if statement that analysis and lowering visit (null
// for none): an `if constexpr`'s discarded one is left out.

// switch and while.
#[repr(C)]
pub struct ConditionalLoopStmt {
    pub base_: Stmt,
    pub condition: Condition,
    pub body: OptChild<Stmt>,
}

#[repr(C)]
pub struct DoStmt {
    pub base_: Stmt,
    pub body: OptChild<Stmt>,
    pub condition: OptChild<Expr>,
}

#[repr(C)]
pub struct ForStmt {
    pub base_: Stmt,
    // for-init-statement: a simple-declaration or an optional expression.
    pub init_declaration: OptChild<Decl>,
    pub init_expression: OptChild<Expr>,
    pub condition: OptRef<Condition>,
    pub iteration: OptChild<Expr>,
    pub body: OptChild<Stmt>,
}

#[repr(C)]
pub struct RangeForStmt {
    pub base_: Stmt,
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    // An expression or braced-init-list.
    pub range: OptChild<Expr>,
    pub body: OptChild<Stmt>,
    // Semantics mode: the statement's equivalent (6.5.4p1).
    pub facts: Link<sema::RangeForFacts>,
    pub array_decomposition_by_value: bool,
}

#[repr(C)]
pub struct CaseRangeEnd {
    pub expression: OptChild<Expr>,
    pub converted: Cell<u64>,
    pub converted_high: Cell<u64>,
}

#[repr(C)]
pub struct CaseStmt {
    pub base_: Stmt,
    pub value: OptChild<Expr>,
    pub range_end: OptRef<CaseRangeEnd>,
    pub body: OptChild<Stmt>,
    // Semantics mode: the label's value converted to the switch's promoted
    // condition type (6.4.2p2).
    pub converted: Cell<u64>,
    pub converted_high: Cell<u64>,
}

// default: and identifier: labels.
#[repr(C)]
pub struct LabeledStmt {
    pub base_: Stmt,
    pub label: OptIdent<Identifier>,
    pub body: OptChild<Stmt>,
}

// goto.
#[repr(C)]
pub struct GotoStmt {
    pub base_: Stmt,
    pub label: OptIdent<Identifier>,
    pub target: OptChild<Expr>,
    // The written name of a GNU asm goto operand with a block-local destination.
    pub asm_spelling: OptIdent<Identifier>,
}

// A GNU asm statement's operand: `[ name ]`? constraint ( expression ).
#[repr(C)]
pub struct AsmOperand {
    pub name: OptIdent<Identifier>,
    pub constraint: SpellingLink,
    pub expression: OptChild<Expr>,
    pub location: u32,
}

// A GNU (extended) asm statement, `asm volatile? ( string-literal ( :
// outputs ( : inputs ( : clobbers )? )? )? ) ;` -- C++11's asm-definition
// (7.4) its simplest form: the template, operands and clobbers as written.
#[repr(C)]
pub struct AsmStmt {
    pub base_: Stmt,
    pub assembly_environment: u32,
    pub text: SpellingLink,
    pub is_volatile: bool,
    pub is_extended: bool,
    pub is_inline: bool,
    pub is_goto: bool,
    pub labels: OptChildList<GotoStmt>,
    pub outputs: ListLink<AsmOperand>,
    pub inputs: ListLink<AsmOperand>,
    pub clobbers: ListLink<SpellingLink>,
    // The typed assembly packet (sema/asm_statements.h).
    pub program: Link<sema::AsmProgram>,
}

// return and throw statements.
#[repr(C)]
pub struct ValueStmt {
    pub base_: Stmt,
    pub value: OptChild<Expr>,
}

#[repr(C)]
pub struct ExceptionDeclaration {
    pub ellipsis: bool,
    pub specifiers: ListLink<DeclSpecifier>,
    pub declarator: OptRef<Declarator>,
    // Semantics mode: the type the handler catches (15.3p2's adjustments
    // made) and the variable it declares (an unnamed class object's too;
    // null for other unnamed ones).
    pub r#type: Link<sema::Type>,
    pub declared: Link<sema::Binding>,
}

#[repr(C)]
pub struct Handler {
    pub exception: ExceptionDeclaration,
    pub body: OptChild<CompoundStmt>,
}

#[repr(C)]
pub struct TryStmt {
    pub base_: Stmt,
    pub body: OptChild<CompoundStmt>,
    pub handlers: ListLink<Handler>,
}

// A statement whose reading turns on the category of a name in a
// template-id's members that the template's specializations declare
// differently (the parser shares their members, see
// NameScopes::add_specialization), or of a name the parser can only guess
// (Parser::guessed_component): the readings that parse, the first
// taking the name with the category the parser found and each other one
// with another of its categories; the name (in the first) and its
// component; and the reading semantic analysis chose by looking the name up
// in the specialization the template-id selects, or, where the prefix
// depends on template parameters, the one taking it for a value (14.6p2),
// in the template's instantiations too (`dependent`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadingCategory(pub u8);
impl ReadingCategory {
    pub const Value: Self = Self(0);
    pub const Type: Self = Self(1);
    pub const Template: Self = Self(2);
    pub const Unknown: Self = Self(3);
}

#[repr(C)]
pub struct AmbiguousStmt {
    pub base_: Stmt,
    // One per category a member name can have (Value, Type, TypeTemplate,
    // FunctionTemplate).
    pub prefix: ChildPrefix<Stmt, ReadingCategory, 4>,
    pub name: OptRef<Name>,
    pub component: u32,
    pub dependent: Cell<bool>,
    pub chosen: Cell<u8>,
}

const _: () = {
    assert!(std::mem::offset_of!(AmbiguousStmt, prefix) == 8);
    assert!(std::mem::offset_of!(AmbiguousStmt, name) == urc_memory::host_layout(32, 48));
};

impl AmbiguousStmt {
    pub const kMaxReadings: u32 = 4;
}

/// Follow one label without entering another statement visitor.
pub fn LabelBody(stmt: Node<'_, Stmt>) -> Option<Node<'_, Stmt>> {
    match stmt.kind {
        StmtKind::Case => stmt.cast::<CaseStmt>().get().body.get(),
        StmtKind::Default | StmtKind::Labeled => stmt.cast::<LabeledStmt>().get().body.get(),
        _ => None,
    }
}

pub fn Unlabeled(mut stmt: Node<'_, Stmt>) -> Node<'_, Stmt> {
    while let Some(body) = LabelBody(stmt) {
        stmt = body;
    }
    stmt
}

// Parsing and cloning both publish arena nodes from the body outwards.
pub(crate) enum PendingLabel<C, L> {
    Case(C),
    NamedOrDefault(L),
}

/// The statement selected during analysis, or the original ordinary statement.
pub fn ChosenReading(stmt: Node<'_, Stmt>) -> Node<'_, Stmt> {
    if let Some(ambiguous) = stmt.downcast::<AmbiguousStmt>() {
        AmbiguousStmt::reading(ambiguous)
    } else {
        stmt
    }
}

/// The final expression statement of a GNU statement expression, past labels.
pub fn StatementExprValue(expr: Node<'_, StatementExpr>) -> Option<Node<'_, ExpressionStmt>> {
    let body = expr.get().body.get().expect("statement expression body");
    let mut last = ChosenReading(body.get().items.iter().next_back()?);
    while last.kind == StmtKind::Labeled {
        let label = last.cast::<LabeledStmt>();
        last = ChosenReading(label.get().body.get().expect("labeled statement body"));
    }
    last.downcast::<ExpressionStmt>()
}

// A statement as semantic analysis read it.

// A GNU statement expression's last statement past its labels (as GCC
// reads `({ ... done: e; })`): the expression statement whose value it
// has, else null.

// Break and Continue have no operands beyond the Stmt header.

// Stmt is not Copy (its function_body_syntax is a cell), so its member-wise
// copy is written out: it holds no links.
impl crate::compat::node::DraftCopy for Stmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        src.clone()
    }
}

impl CppDefault for Stmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, selection_init, MaybeUninit::new(false));
        write_uninit_field!(
            Self,
            &mut storage,
            function_body_syntax,
            MaybeUninit::new(Cell::new(0))
        );
        write_uninit_field!(Self, &mut storage, c_float_settings, MaybeUninit::new(0));
        storage
    }
}

impl CppDefault for CompoundStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(Self, &mut storage, items, CompoundItems::cpp_default());
        storage
    }
}

impl CppDefault for ExpressionStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for DeclarationStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for ConditionDeclaration {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        write_uninit_field!(
            Self,
            &mut storage,
            conversion,
            MaybeUninit::new(Link::null())
        );
        storage
    }
}

impl CppDefault for Condition {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for IfStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(Self, &mut storage, condition, Condition::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            constexpr_value,
            MaybeUninit::new(Cell::new(0))
        );
        storage
    }
}

impl CppDefault for ConditionalLoopStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(Self, &mut storage, condition, Condition::cpp_default());
        storage
    }
}

impl CppDefault for DoStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for ForStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for RangeForStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(Self, &mut storage, facts, MaybeUninit::new(Link::null()));
        write_uninit_field!(
            Self,
            &mut storage,
            array_decomposition_by_value,
            MaybeUninit::new(false)
        );
        storage
    }
}

impl CppDefault for CaseRangeEnd {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            converted,
            MaybeUninit::new(Cell::new(0))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            converted_high,
            MaybeUninit::new(Cell::new(0))
        );
        storage
    }
}

impl CppDefault for CaseStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            range_end,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            converted,
            MaybeUninit::new(Cell::new(0))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            converted_high,
            MaybeUninit::new(Cell::new(0))
        );
        storage
    }
}

impl CppDefault for LabeledStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for GotoStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            target,
            MaybeUninit::new(OptChild::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            asm_spelling,
            MaybeUninit::new(OptIdent::null())
        );
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for AsmOperand {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for AsmStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            assembly_environment,
            MaybeUninit::new(0)
        );
        write_uninit_field!(Self, &mut storage, is_extended, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, is_inline, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, is_goto, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(Self, &mut storage, program, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for ValueStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for ExceptionDeclaration {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, r#type, MaybeUninit::new(Link::null()));
        write_uninit_field!(Self, &mut storage, declared, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for Handler {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            exception,
            ExceptionDeclaration::cpp_default()
        );
        storage
    }
}

impl CppDefault for TryStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        storage
    }
}

impl CppDefault for AmbiguousStmt {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Stmt::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            dependent,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(Self, &mut storage, chosen, MaybeUninit::new(Cell::new(0)));
        storage
    }
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for AsmOperand {
    const ZEROED: Self = Self {
        name: crate::compat::zeroed::Zeroed::ZEROED,
        constraint: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for ExceptionDeclaration {
    const ZEROED: Self = Self {
        ellipsis: crate::compat::zeroed::Zeroed::ZEROED,
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        declared: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for Handler {
    const ZEROED: Self = Self {
        exception: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for StmtKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Stmt {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        selection_init: crate::compat::zeroed::Zeroed::ZEROED,
        function_body_syntax: crate::compat::zeroed::Zeroed::ZEROED,
        c_float_settings: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CompoundStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        items: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ExpressionStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeclarationStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        declaration: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for Condition {
    const ZEROED: Self = Self {
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        declaration: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for IfStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
        then_branch: crate::compat::zeroed::Zeroed::ZEROED,
        else_branch: crate::compat::zeroed::Zeroed::ZEROED,
        is_constexpr: crate::compat::zeroed::Zeroed::ZEROED,
        constexpr_value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ConditionalLoopStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ForStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        init_declaration: crate::compat::zeroed::Zeroed::ZEROED,
        init_expression: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
        iteration: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ValueStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::node::DraftCopy for AmbiguousStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            prefix: crate::compat::node::ChildPrefix::empty(),
            name: crate::compat::node::OptRef::null(),
            component: src.component,
            dependent: std::cell::Cell::new(src.dependent.get()),
            chosen: std::cell::Cell::new(src.chosen.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.prefix);
        links.link(|r| &r.name);
    }
}

impl crate::compat::node::DraftCopy for AsmOperand {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            name: crate::compat::node::OptIdent::null(),
            constraint: crate::compat::node::SpellingLink::empty(),
            expression: crate::compat::node::OptChild::null(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.constraint);
        links.link(|r| &r.expression);
    }
}

impl crate::compat::node::DraftCopy for AsmStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            assembly_environment: src.assembly_environment,
            text: crate::compat::node::SpellingLink::empty(),
            is_volatile: src.is_volatile,
            is_extended: src.is_extended,
            is_inline: src.is_inline,
            is_goto: src.is_goto,
            labels: crate::compat::arena_slice::OptChildList::none(),
            outputs: crate::compat::arena_slice::ListLink::none(),
            inputs: crate::compat::arena_slice::ListLink::none(),
            clobbers: crate::compat::arena_slice::ListLink::none(),
            program: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.text);
        links.link(|r| &r.labels);
        links.link(|r| &r.outputs);
        links.link(|r| &r.inputs);
        links.link(|r| &r.clobbers);
        links.link(|r| &r.program);
    }
}

impl crate::compat::node::DraftCopy for CaseRangeEnd {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            expression: crate::compat::node::OptChild::null(),
            converted: std::cell::Cell::new(src.converted.get()),
            converted_high: std::cell::Cell::new(src.converted_high.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.expression);
    }
}

impl crate::compat::node::DraftCopy for CaseStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            value: crate::compat::node::OptChild::null(),
            range_end: crate::compat::node::OptRef::null(),
            body: crate::compat::node::OptChild::null(),
            converted: std::cell::Cell::new(src.converted.get()),
            converted_high: std::cell::Cell::new(src.converted_high.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.value);
        links.link(|r| &r.range_end);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for CompoundStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            items: crate::compat::arena_slice::LocatedChildList::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.items);
    }
}

impl crate::compat::node::DraftCopy for Condition {
    #[inline(always)]
    fn copy_plain(_: &Self) -> Self {
        Self {
            expression: crate::compat::node::OptChild::null(),
            declaration: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.expression);
        links.link(|r| &r.declaration);
    }
}

impl crate::compat::node::DraftCopy for ConditionalLoopStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            condition: crate::compat::node::DraftCopy::copy_plain(&src.condition),
            body: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.condition);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for ConditionDeclaration {
    #[inline(always)]
    fn copy_plain(_: &Self) -> Self {
        Self {
            specifiers: crate::compat::arena_slice::ListLink::none(),
            declarator: crate::compat::node::OptRef::null(),
            initializer: crate::compat::node::OptRef::null(),
            declared: crate::compat::arena_link::Link::null(),
            conversion: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.link(|r| &r.initializer);
        links.link(|r| &r.declared);
        links.link(|r| &r.conversion);
    }
}

impl crate::compat::node::DraftCopy for DeclarationStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            declaration: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.declaration);
    }
}

impl crate::compat::node::DraftCopy for DoStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            body: crate::compat::node::OptChild::null(),
            condition: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.body);
        links.link(|r| &r.condition);
    }
}

impl crate::compat::node::DraftCopy for ExpressionStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            expression: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.expression);
    }
}

impl crate::compat::node::DraftCopy for ForStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            init_declaration: crate::compat::node::OptChild::null(),
            init_expression: crate::compat::node::OptChild::null(),
            condition: crate::compat::node::OptRef::null(),
            iteration: crate::compat::node::OptChild::null(),
            body: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.init_declaration);
        links.link(|r| &r.init_expression);
        links.link(|r| &r.condition);
        links.link(|r| &r.iteration);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for GotoStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            label: crate::compat::node::OptIdent::null(),
            target: crate::compat::node::OptChild::null(),
            asm_spelling: crate::compat::node::OptIdent::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.label);
        links.link(|r| &r.target);
        links.link(|r| &r.asm_spelling);
    }
}

impl crate::compat::node::DraftCopy for Handler {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            exception: crate::compat::node::DraftCopy::copy_plain(&src.exception),
            body: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.exception);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for ExceptionDeclaration {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            ellipsis: src.ellipsis,
            specifiers: crate::compat::arena_slice::ListLink::none(),
            declarator: crate::compat::node::OptRef::null(),
            r#type: crate::compat::arena_link::Link::null(),
            declared: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.link(|r| &r.r#type);
        links.link(|r| &r.declared);
    }
}

impl crate::compat::node::DraftCopy for IfStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            condition: crate::compat::node::DraftCopy::copy_plain(&src.condition),
            then_branch: crate::compat::node::OptChild::null(),
            else_branch: crate::compat::node::OptChild::null(),
            is_constexpr: src.is_constexpr,
            constexpr_value: std::cell::Cell::new(src.constexpr_value.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.condition);
        links.link(|r| &r.then_branch);
        links.link(|r| &r.else_branch);
    }
}

impl crate::compat::node::DraftCopy for LabeledStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            label: crate::compat::node::OptIdent::null(),
            body: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.label);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for RangeForStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            specifiers: crate::compat::arena_slice::ListLink::none(),
            declarator: crate::compat::node::OptRef::null(),
            range: crate::compat::node::OptChild::null(),
            body: crate::compat::node::OptChild::null(),
            facts: crate::compat::arena_link::Link::null(),
            array_decomposition_by_value: src.array_decomposition_by_value,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.specifiers);
        links.link(|r| &r.declarator);
        links.link(|r| &r.range);
        links.link(|r| &r.body);
        links.link(|r| &r.facts);
    }
}

impl crate::compat::node::DraftCopy for TryStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            body: crate::compat::node::OptChild::null(),
            handlers: crate::compat::arena_slice::ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.body);
        links.link(|r| &r.handlers);
    }
}

impl crate::compat::node::DraftCopy for ValueStmt {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: src.base_.clone(),
            value: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.value);
    }
}

// Member-wise zero values (step K, item D): every member's Zeroed,
// the value Staged::draft/node writes (C++ make<T>() and its member
// initializers; members C++ leaves indeterminate are zero too).
impl crate::compat::zeroed::Zeroed for AmbiguousStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        prefix: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        component: crate::compat::zeroed::Zeroed::ZEROED,
        dependent: crate::compat::zeroed::Zeroed::ZEROED,
        chosen: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for AsmStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        assembly_environment: crate::compat::zeroed::Zeroed::ZEROED,
        text: crate::compat::zeroed::Zeroed::ZEROED,
        is_volatile: crate::compat::zeroed::Zeroed::ZEROED,
        is_extended: crate::compat::zeroed::Zeroed::ZEROED,
        is_inline: crate::compat::zeroed::Zeroed::ZEROED,
        is_goto: crate::compat::zeroed::Zeroed::ZEROED,
        labels: crate::compat::zeroed::Zeroed::ZEROED,
        outputs: crate::compat::zeroed::Zeroed::ZEROED,
        inputs: crate::compat::zeroed::Zeroed::ZEROED,
        clobbers: crate::compat::zeroed::Zeroed::ZEROED,
        program: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CaseRangeEnd {
    const ZEROED: Self = Self {
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        converted: crate::compat::zeroed::Zeroed::ZEROED,
        converted_high: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CaseStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        value: crate::compat::zeroed::Zeroed::ZEROED,
        range_end: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        converted: crate::compat::zeroed::Zeroed::ZEROED,
        converted_high: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ConditionDeclaration {
    const ZEROED: Self = Self {
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        initializer: crate::compat::zeroed::Zeroed::ZEROED,
        declared: crate::compat::zeroed::Zeroed::ZEROED,
        conversion: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DoStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for GotoStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        label: crate::compat::zeroed::Zeroed::ZEROED,
        target: crate::compat::zeroed::Zeroed::ZEROED,
        asm_spelling: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LabeledStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        label: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for RangeForStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        specifiers: crate::compat::zeroed::Zeroed::ZEROED,
        declarator: crate::compat::zeroed::Zeroed::ZEROED,
        range: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        facts: crate::compat::zeroed::Zeroed::ZEROED,
        array_decomposition_by_value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TryStmt {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        handlers: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
