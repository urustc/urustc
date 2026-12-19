use super::ast_names_h::*;
use super::ast_types_h::*;
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuTrait;
use super::identifier_table_h::Identifier;
use super::string_literal_value_h::StringLiteralValue;
use super::token_kind_h::TokenKind;
use crate::compat::CppDefault;
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{CountedByteHeader, CountedByteLink};
use crate::compat::node::{IndexOrMember, Node, OptChild, OptIdent, SpellingLink};
use crate::construction::write_uninit_field;
use std::cell::Cell;
use std::{mem::MaybeUninit, ptr};

// Rust representation of the one std::pair instantiation in this header.
// parameter_packs is a logically const borrowed slice: never write its data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterPack {
    pub first: *const Identifier,
    pub second: u32,
}
impl CppDefault for ParameterPack {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            first,
            MaybeUninit::new(std::ptr::null())
        );
        write_uninit_field!(Self, &mut storage, second, MaybeUninit::new(0));
        storage
    }
}

/// The expression family, whose tag heads every expression record.
pub struct Exprs;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExprKind(pub u8);
impl ExprKind {
    pub const Id: Self = Self(0);
    pub const Literal: Self = Self(1);
    pub const KeywordLiteral: Self = Self(2);
    pub const LabelAddress: Self = Self(3);
    pub const Paren: Self = Self(4);
    pub const Binary: Self = Self(5);
    pub const Assign: Self = Self(6);
    pub const Conditional: Self = Self(7);
    pub const Unary: Self = Self(8);
    pub const Postfix: Self = Self(9);
    pub const Call: Self = Self(10);
    pub const FunctionalCast: Self = Self(11);
    pub const Subscript: Self = Self(12);
    pub const Member: Self = Self(13);
    pub const Cast: Self = Self(14);
    pub const Sizeof: Self = Self(15);
    pub const SizeofPack: Self = Self(16);
    pub const TypeTrait: Self = Self(17);
    pub const New: Self = Self(18);
    pub const Delete: Self = Self(19);
    pub const Lambda: Self = Self(20);
    pub const BracedInit: Self = Self(21);
    pub const PackExpansion: Self = Self(22);
    pub const Throw: Self = Self(23);
    pub const Statement: Self = Self(24);
    pub const BuiltinTrait: Self = Self(25);
    pub const Fold: Self = Self(26);
    pub const Selection: Self = Self(27);
    pub const Requires: Self = Self(28);
    pub const Concept: Self = Self(29);
    pub const Coroutine: Self = Self(30);
}

#[repr(C)]
pub struct Expr {
    pub kind: ExprKind,
    // Published by signature keying on dependent calls with empty ordinary lookup.
    pub adl_only: Cell<bool>,
    // Set after the node is returned (a cell: lanes' request E1-K5).
    pub explicit_c_extension: Cell<bool>,
    pub quiet_c_extensions: bool,
    pub location: u32,
    // Set once by semantic analysis (in semantics mode): what the
    // expression means. The tree is otherwise immutable (but see
    // MemberExpr::base).
    pub facts: Link<sema::ExprFacts>,
}

#[repr(C)]
pub struct IdExpr {
    pub base_: Expr,
    pub name: OptRef<Name>,
}

#[repr(C)]
pub struct LiteralExpr {
    pub base_: Expr,
    // The literal's source; for a concatenated string literal the pieces
    // separated by single spaces.
    pub spelling: SpellingLink,
    // Dumped with its token kind (`literal TT_LITERAL:0`), as the course
    // reference prints the lone-literal default of an unnamed `int`
    // template parameter.
    // Set after the node is returned (a cell: lanes' request D2-R8).
    pub token_form: Cell<bool>,
    pub imaginary: bool,
    pub floating: bool,
    pub has_string_value: bool,
    pub bit_int: bool,
}

#[repr(C)]
pub struct StringLiteralExpr {
    pub base_: LiteralExpr,
    pub value: CountedByteLink<FundamentalType, bool>,
}

impl LiteralExpr {
    #[inline(always)]
    pub fn encoded_string(
        this: Node<'_, Self>,
    ) -> Option<(&CountedByteHeader<FundamentalType, bool>, &[u8])> {
        this.downcast::<StringLiteralExpr>()
            .and_then(|string| string.get().value.get())
    }

    pub fn string_value(this: Node<'_, Self>) -> *const StringLiteralValue {
        // The flag test is the C++ one (StringLiteralExpr's matches).
        match this.downcast::<StringLiteralExpr>() {
            Some(string) => string.get().value.as_ptr().cast(),
            None => ptr::null(),
        }
    }
}

#[repr(C)]
pub struct FloatingLiteralExpr {
    pub base_: LiteralExpr,
    pub bits: Link<[u64; 2]>,
    pub r#type: FundamentalType,
}

impl FloatingLiteralExpr {
    #[inline(always)]
    pub fn bits_words(&self) -> [u64; 2] {
        *self.bits.get().expect("floating literal bits")
    }

    #[inline(always)]
    pub fn bits_bytes(&self) -> [u8; 16] {
        let [low, high] = self.bits_words();
        let lo = low.to_ne_bytes();
        let hi = high.to_ne_bytes();
        [
            lo[0], lo[1], lo[2], lo[3], lo[4], lo[5], lo[6], lo[7], hi[0], hi[1], hi[2], hi[3],
            hi[4], hi[5], hi[6], hi[7],
        ]
    }
}

#[repr(C)]
pub struct BitIntLiteralExpr {
    pub base_: LiteralExpr,
    pub low: u64,
    pub width: u8,
    pub is_unsigned: bool,
}

#[repr(C)]
pub struct WideBitIntLiteralExpr {
    pub base_: BitIntLiteralExpr,
    pub high: u64,
}

impl LiteralExpr {
    pub fn integer_high_bits(this: Node<'_, Self>) -> u64 {
        if let Some(integer) = this.downcast::<BitIntLiteralExpr>()
            && let Some(wide) = integer.downcast::<WideBitIntLiteralExpr>()
        {
            return wide.high;
        }
        0
    }
}

#[repr(C)]
pub struct ImaginaryLiteralExpr {
    pub base_: LiteralExpr,
    pub component_type: FundamentalType,
    // An integer component or the end of the floating value text.
    pub value: u64,
}

// true, false, nullptr, this.
#[repr(C)]
pub struct KeywordLiteralExpr {
    pub base_: Expr,
    pub keyword: TokenKind,
}

// An Expr and its inner expression, as the leaf builds one from the two
// (compat::ast_node::WithChild).
pub type ParenExpr = crate::compat::ast_node::WithChild<Expr, Expr>;

/// The expression inside any parentheses.
pub(super) fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

pub(super) fn IsComparisonOperator(op: TokenKind) -> bool {
    op == TokenKind::OP_EQ
        || op == TokenKind::OP_NE
        || op == TokenKind::OP_LT
        || op == TokenKind::OP_GT
        || op == TokenKind::OP_LE
        || op == TokenKind::OP_GE
}
pub(super) fn IsChainable(op: TokenKind) -> bool {
    match op {
        TokenKind::OP_PLUS
        | TokenKind::OP_MINUS
        | TokenKind::OP_STAR
        | TokenKind::OP_DIV
        | TokenKind::OP_MOD
        | TokenKind::OP_AMP
        | TokenKind::OP_BOR
        | TokenKind::OP_XOR
        | TokenKind::OP_LSHIFT
        | TokenKind::OP_RSHIFT => true,
        _ => IsComparisonOperator(op),
    }
}

// Binary operators including `,`, `.*` and `->*`; Assign uses it too.
#[repr(C)]
pub struct BinaryExpr {
    pub base_: Expr,
    pub op: TokenKind,
    // Spelled as an alternative token (`and` stays `and` in the dump).
    pub alternative: bool,
    pub left: OptChild<Expr>,
    pub right: OptChild<Expr>,
}

#[repr(C)]
pub struct ConditionalExpr {
    pub base_: Expr,
    pub condition: OptChild<Expr>,
    pub then_expr: OptChild<Expr>,
    pub else_expr: OptChild<Expr>,
}

// Prefix operators; Postfix (`++`, `--`) uses it too.
#[repr(C)]
pub struct UnaryExpr {
    pub base_: Expr,
    pub op: TokenKind,
    pub alternative: bool,
    pub operand: OptChild<Expr>,
}

#[repr(C)]
pub struct CallExpr {
    pub base_: Expr,
    pub callee: Link<Expr>,
    pub arguments: OptChildListCell<Expr>,
}

// A function-style cast whose type the parser knows (5.2.3): simple type
// keywords (one in C++11; the course also accepts sequences such as
// `unsigned long(e)`), a named type or a decltype-specifier. `braced` holds
// T{...}.
#[repr(C)]
pub struct FunctionalCastExpr {
    pub base_: Expr,
    pub compound_type: OptRef<TypeId>,
    pub compound_static: Cell<bool>,
    pub compound_static_copy: Cell<bool>,
    pub compound_storage: u8,
    pub r#type: ListLink<DeclSpecifier>,
    pub arguments: OptChildList<Expr>,
    pub braced: OptChild<BracedInitList>,
    // Semantics mode: a parenthesized expression-list that
    // aggregate-initializes the class (the course's direct aggregate
    // construction, as C++20's P0960), as the braced list the analysis made
    // of it; and the list the object is initialized from.
    pub aggregate: Link<BracedInitList>,
}

impl FunctionalCastExpr {
    pub const Static: u8 = 1;
    pub const ThreadLocal: u8 = 2;
    pub const Register: u8 = 4;
    pub const Constexpr: u8 = 8;

    pub fn compound_has(&self, storage: u8) -> bool {
        self.compound_storage & storage != 0
    }

    /// The braced list, or the aggregate the analysis made when there is none;
    /// aggregate is read only when braced is null, as in the C++.
    pub fn list(&self) -> *const BracedInitList {
        if !self.braced.is_null() {
            self.braced.ptr()
        } else {
            self.aggregate.ptr().cast_const()
        }
    }
}

#[repr(C)]
pub struct SubscriptExpr {
    pub base_: Expr,
    pub base: OptChild<Expr>,
    // An expression or braced-init-list.
    pub index: OptChild<Expr>,
}

#[repr(C)]
pub struct MemberExpr {
    pub base_: Expr,
    // OP_DOT or OP_ARROW.
    pub op: TokenKind,
    // For E1->E2 with E1 of class type, semantic analysis replaces E1 by
    // the call E1.operator->() it builds (13.5.6).
    pub base: Link<Expr>,
    pub member: OptRef<Name>,
}

#[repr(C)]
pub struct CastExpr {
    pub base_: Expr,
    // KW_STATIC_CAST, KW_DYNAMIC_CAST, KW_REINTERPET_CAST, KW_CONST_CAST, or
    // OP_LPAREN for a C-style cast.
    pub cast: TokenKind,
    pub r#type: OptRef<TypeId>,
    pub operand: OptChild<Expr>,
}

#[repr(C)]
pub struct SizeofExpr {
    pub base_: Expr,
    pub r#type: OptRef<TypeId>,
    pub operand: OptChild<Expr>,
    // The operand was parenthesized: `sizeof(expr)`.
    pub parenthesized: bool,
}

#[repr(C)]
pub struct SizeofPackExpr {
    pub base_: Expr,
    pub pack: OptIdent<Identifier>,
}

// typeid, alignof and the noexcept operator.
#[repr(C)]
pub struct TypeTraitExpr {
    pub base_: Expr,
    pub keyword: TokenKind,
    pub c_standard_alignof: bool,
    pub r#type: OptRef<TypeId>,
    pub operand: OptChild<Expr>,
}

#[repr(C)]
pub struct NewExpr {
    pub base_: Expr,
    pub global: bool,
    pub has_placement: bool,
    pub parenthesized_type: bool,
    pub placement: OptChildList<Expr>,
    pub r#type: OptRef<TypeId>,
    pub initializer: OptRef<Initializer>,
    // Set by semantic analysis: the constructor that initializes the
    // allocated class object (each element of an array), if any (the
    // facts' entity is the allocation function), and an array's element
    // count, the first bound (null for a single object).
    pub constructor: crate::compat::arena_link::RefLink<sema::FunctionEntity>,
    pub count: Link<Expr>,
    // The deallocation function freeing the storage when an element's
    // construction throws (5.3.4p19-p20), for an array of class objects.
    pub deallocation: crate::compat::arena_link::RefLink<sema::FunctionEntity>,
    pub implicit_alignment: Cell<u32>,
}

#[repr(C)]
pub struct DeleteExpr {
    pub base_: Expr,
    pub global: bool,
    pub array: bool,
    pub operand: OptChild<Expr>,
}

#[repr(C)]
pub struct LambdaCapture {
    // Identifier by copy/reference, KW_THIS, or OP_STAR for *this.
    pub kind: TokenKind,
    pub by_reference: bool,
    pub pack: bool,
    pub name: OptIdent<Identifier>,
    pub initializer: OptRef<Initializer>,
}

#[repr(C)]
pub struct LambdaConstraints {
    pub head: OptChild<Expr>,
    pub trailing: OptChild<Expr>,
}

#[repr(C)]
pub struct LambdaExpr {
    pub base_: Expr,
    // OP_AMP or OP_ASS when has_default.
    pub capture_default: TokenKind,
    // Original seven bool bitfields, in source declaration order.
    pub flags: u8,
    pub explicit_template_parameter_count: u32,
    pub captures: ListLink<LambdaCapture>,
    pub parameters: OptRef<ParameterClause>,
    pub noexcept_operand: OptChild<Expr>,
    pub throw_types: OptRefList<TypeId>,
    pub trailing: OptRef<TypeId>,
    // A cell link (contract 6.5): a lambda queued in a region is filled at
    // the region's commit, through a LateRecord token.
    pub body: crate::compat::node::OptChildCell<CompoundStmt>,
    // GNU attributes of the lambda-declarator (noinline, used, pure, const:
    // the call operator's).
    pub attributes: OptRef<Attribute>,
    // The unit token ordinals of the parameter clause's `(` (the body's
    // when there is none) and of the body's `{`: the closure's LowIR name
    // (ProgramLowering::append_closure_label).
    pub clause_token: u32,
    pub body_token: u32,
    // C++20's template-parameter-list after the lambda-introducer (hosted
    // compilations): the call operator is a member function template.
    pub template_parameters: OptRef<TemplateParameterList>,
    pub constraints: OptRef<LambdaConstraints>,
    pub generic_parameters: OptRef<ParameterClause>,
    // An instantiation's copy whose parameter clause expanded function
    // parameter packs: the clause it copied, and each pack's name and
    // number of elements (see Analyzer::function_pack_scope).
    pub pattern_parameters: OptRef<ParameterClause>,
    pub parameter_packs: ListLink<ParameterPack>,
}

#[repr(C)]
pub struct CDesignator {
    pub target: IndexOrMember<Identifier, Expr>,
    pub location: u32,
}

const _: () = assert!(
    std::mem::size_of::<CDesignator>() == 3 * size_of::<usize>()
        && std::mem::align_of::<CDesignator>() == size_of::<usize>()
);

#[repr(C)]
pub struct CDesignatedEntry {
    pub path: ListLink<CDesignator>,
    pub element: u32,
}

impl CppDefault for CDesignator {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for CDesignatedEntry {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
pub struct BracedInitList {
    pub base_: Expr,
    // The four members the analysis rewrites in place (the C++ whole-list
    // assignment of Analyzer::aggregate_initialize) are paired in one cell so
    // `designators` stays coupled to `elements.len()`.
    pub items: crate::compat::arena_slice::PairedOptChildListCell<Expr, OptIdent<Identifier>>,
    pub c_designators: ListLink<CDesignatedEntry>,
    // Aligned with the explicit clauses after C++ designator resolution.
    // Empty for a positional list. Bases are always omitted when nonempty.
    pub member_ordinals: crate::compat::arena_slice::StableSliceCell<u32>,
    pub union_member: Link<sema::DataMember>,
    pub result_source: Link<Expr>,
}

impl BracedInitList {
    #[inline]
    pub fn includes_member(&self, clause: u32, member: &sema::DataMember) -> bool {
        let ordinals = self.member_ordinals.as_slice();
        ordinals.is_empty() || ordinals.get(clause as usize) == Some(&member.ordinal.get())
    }
}

impl std::ops::Deref for BracedInitList {
    type Target = crate::compat::arena_slice::PairedOptChildListCell<Expr, OptIdent<Identifier>>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

pub fn ArrayCopySource(initializer: &Initializer) -> *const Expr {
    // An initializer with a typed array-copy source has it first in a
    // parenthesized or braced payload; the indexing panics where the C++
    // would read past an empty list.
    if initializer.kind == InitializerKind::Parenthesized {
        return initializer.arguments.as_slice()[0].ptr();
    }
    let source = initializer.expression.get().expect("expression");
    if source.kind == ExprKind::BracedInit {
        source.cast::<BracedInitList>().get().elements.as_slice()[0].ptr()
    } else {
        source.as_ptr()
    }
}

#[repr(C)]
pub struct PackExpansionExpr {
    pub base_: Expr,
    pub pattern: OptChild<Expr>,
}

// `( pattern op ... )`, `( ... op pattern )`, `( pattern op ... op init )`
// or `( init op ... op pattern )` (C++17's 5.1.6): an instantiation expands
// it into applications of the operator over the pack. Only a template
// definition can reach analysis with the fold still present.
#[repr(C)]
pub struct FoldExpr {
    pub base_: Expr,
    pub op: TokenKind,
    pub pattern: OptChild<Expr>,
    // The binary fold's other operand, else null.
    pub init: OptChild<Expr>,
    // The pattern is the left operand (a right fold: E1 op (... op En)).
    pub right: bool,
}

#[repr(C)]
pub struct ThrowExpr {
    pub base_: Expr,
    pub operand: OptChild<Expr>,
}

// A GNU type trait or transform: its type-ids (an instantiation's copy has
// its pack expansions expanded). The analysis also makes Declval operands
// of a semantic `type` (no type-ids) when it checks a trait.
#[repr(C)]
pub struct CoroutineExpr {
    pub base_: Expr,
    pub operation: TokenKind,
    pub operand: OptChild<Expr>,
}

#[repr(C)]
pub struct BuiltinTraitExpr {
    pub base_: Expr,
    pub r#trait: GnuTrait,
    pub types: OptRefList<TypeId>,
    pub r#type: Link<sema::Type>,
    // IntegerPack: N.
    pub operand: OptChild<Expr>,
}

// A GNU statement expression `( compound-statement )` inside a function:
// the block's statements in order; when the last is an expression
// statement, its value (lvalue-to-rvalue, array and function decay; a
// class object copy-initialized) is the expression's prvalue, else it is
// void.
#[repr(C)]
pub struct StatementExpr {
    pub base_: Expr,
    pub body: OptChild<CompoundStmt>,
}

impl CppDefault for Expr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            adl_only,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            explicit_c_extension,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            quiet_c_extensions,
            MaybeUninit::new(false)
        );
        write_uninit_field!(Self, &mut storage, facts, MaybeUninit::new(Link::null()));
        storage
    }
}

impl CppDefault for IdExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for LiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            token_form,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(Self, &mut storage, imaginary, MaybeUninit::new(false));
        write_uninit_field!(Self, &mut storage, floating, MaybeUninit::new(false));
        write_uninit_field!(
            Self,
            &mut storage,
            has_string_value,
            MaybeUninit::new(false)
        );
        write_uninit_field!(Self, &mut storage, bit_int, MaybeUninit::new(false));
        storage
    }
}

impl CppDefault for StringLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, LiteralExpr::cpp_default());
        storage
    }
}

impl CppDefault for FloatingLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, LiteralExpr::cpp_default());
        storage
    }
}

impl CppDefault for BitIntLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, LiteralExpr::cpp_default());
        storage
    }
}

impl CppDefault for WideBitIntLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, BitIntLiteralExpr::cpp_default());
        storage
    }
}

impl CppDefault for ImaginaryLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, LiteralExpr::cpp_default());
        storage
    }
}

impl CppDefault for KeywordLiteralExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for BinaryExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for ConditionalExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for UnaryExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for CallExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for FunctionalCastExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            compound_type,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            compound_static,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(
            Self,
            &mut storage,
            compound_static_copy,
            MaybeUninit::new(Cell::new(false))
        );
        write_uninit_field!(Self, &mut storage, compound_storage, MaybeUninit::new(0));
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            aggregate,
            MaybeUninit::new(Link::null())
        );
        storage
    }
}

impl CppDefault for SubscriptExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for MemberExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for CastExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for SizeofExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for SizeofPackExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for TypeTraitExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for NewExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            implicit_alignment,
            MaybeUninit::new(Cell::new(0))
        );
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            constructor,
            MaybeUninit::new(Link::null())
        );
        write_uninit_field!(Self, &mut storage, count, MaybeUninit::new(Link::null()));
        write_uninit_field!(
            Self,
            &mut storage,
            deallocation,
            MaybeUninit::new(Link::null())
        );
        storage
    }
}

impl CppDefault for DeleteExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for LambdaCapture {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl CppDefault for LambdaExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        // Initialize the bitfield carrier so each later masked write can
        // preserve the other bits without reading uninitialized Rust data.
        write_uninit_field!(Self, &mut storage, flags, MaybeUninit::new(0));
        write_uninit_field!(
            Self,
            &mut storage,
            explicit_template_parameter_count,
            MaybeUninit::new(0)
        );
        write_uninit_field!(
            Self,
            &mut storage,
            constraints,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            generic_parameters,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            attributes,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(Self, &mut storage, clause_token, MaybeUninit::new(0));
        write_uninit_field!(Self, &mut storage, body_token, MaybeUninit::new(0));
        write_uninit_field!(
            Self,
            &mut storage,
            template_parameters,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            pattern_parameters,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            parameter_packs,
            MaybeUninit::new(ListLink::none())
        );
        storage
    }
}

impl CppDefault for BracedInitList {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(
            Self,
            &mut storage,
            items,
            MaybeUninit::new(crate::compat::arena_slice::PairedOptChildListCell::empty())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            c_designators,
            MaybeUninit::new(ListLink::none())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            result_source,
            MaybeUninit::new(Link::null())
        );
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            member_ordinals,
            MaybeUninit::new(crate::compat::arena_slice::StableSliceCell::none())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            union_member,
            MaybeUninit::new(Link::null())
        );
        storage
    }
}

impl CppDefault for PackExpansionExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for FoldExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for ThrowExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for CoroutineExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for BuiltinTraitExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

impl CppDefault for StatementExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        storage
    }
}

// C11 generic-selection association, stored in the parser scratch stack.
#[repr(C)]
pub struct GenericAssociation {
    pub r#type: OptRef<TypeId>,
    pub expression: OptChild<Expr>,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequirementKind(pub u8);
impl RequirementKind {
    pub const Simple: Self = Self(0);
    pub const Type: Self = Self(1);
    pub const Compound: Self = Self(2);
    pub const Nested: Self = Self(3);
}
#[repr(C)]
pub struct Requirement {
    pub kind: RequirementKind,
    pub is_noexcept: bool,
    pub location: u32,
    pub r#type: OptRef<TypeId>,
    pub expression: OptChild<Expr>,
    pub return_constraint: OptRef<Name>,
}
impl CppDefault for Requirement {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
#[repr(C)]
pub struct RequiresExpr {
    pub base_: Expr,
    pub parameters: OptRef<ParameterClause>,
    pub requirements: ListLink<Requirement>,
    pub pattern_parameters: OptRef<ParameterClause>,
    pub parameter_packs: ListLink<ParameterPack>,
}
impl CppDefault for RequiresExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(
            Self,
            &mut storage,
            pattern_parameters,
            MaybeUninit::new(OptRef::null())
        );
        write_uninit_field!(
            Self,
            &mut storage,
            parameter_packs,
            MaybeUninit::new(ListLink::none())
        );
        storage
    }
}

// New frozen payloads retain first-field Expr inheritance and raw identity.
#[repr(C)]
pub struct LabelAddressExpr {
    pub base_: Expr,
    pub label: OptIdent<Identifier>,
    pub function: crate::compat::arena_link::RefLink<sema::FunctionEntity>,
}
// The selection form: a byte, which the selection records are told apart
// by (compat::ast_node variants), as the C++ enum's values.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SelectionKind(pub u8);
impl SelectionKind {
    pub const Generic: Self = Self(0);
    pub const Choose: Self = Self(1);
}

#[repr(C)]
pub struct SelectionExpr {
    pub base_: Expr,
    pub control: OptChild<Expr>,
    pub selected: Link<Expr>,
    pub selection: SelectionKind,
}

#[repr(C)]
pub struct GenericExpr {
    pub base_: SelectionExpr,
    pub associations: ListLink<GenericAssociation>,
}

#[repr(C)]
pub struct ChooseExpr {
    pub base_: SelectionExpr,
    pub then_expr: OptChild<Expr>,
    pub else_expr: OptChild<Expr>,
}
impl CppDefault for GenericAssociation {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
impl CppDefault for LabelAddressExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(Self, &mut storage, function, MaybeUninit::new(Link::null()));
        storage
    }
}
impl CppDefault for SelectionExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, Expr::cpp_default());
        write_uninit_field!(Self, &mut storage, selected, MaybeUninit::new(Link::null()));
        storage
    }
}
impl CppDefault for GenericExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, SelectionExpr::cpp_default());
        storage
    }
}
impl CppDefault for ChooseExpr {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::uninit();
        write_uninit_field!(Self, &mut storage, base_, SelectionExpr::cpp_default());
        storage
    }
}
impl CppDefault for LambdaConstraints {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::new(Self {
            head: OptChild::null(),
            trailing: OptChild::null(),
        })
    }
}
impl LambdaExpr {
    // The original seven bool bitfields share the initialized flags carrier.
    pub fn has_default(&self) -> bool {
        self.flags & (1 << 0) != 0
    }
    pub fn set_has_default(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 0)) | (value as u8);
    }
    pub fn has_declarator(&self) -> bool {
        self.flags & (1 << 1) != 0
    }
    pub fn set_has_declarator(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 1)) | ((value as u8) << 1);
    }
    pub fn is_mutable(&self) -> bool {
        self.flags & (1 << 2) != 0
    }
    pub fn set_is_mutable(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 2)) | ((value as u8) << 2);
    }
    pub fn is_constexpr(&self) -> bool {
        self.flags & (1 << 3) != 0
    }
    pub fn set_is_constexpr(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 3)) | ((value as u8) << 3);
    }
    pub fn is_consteval(&self) -> bool {
        self.flags & (1 << 4) != 0
    }
    pub fn set_is_consteval(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 4)) | ((value as u8) << 4);
    }
    pub fn has_noexcept(&self) -> bool {
        self.flags & (1 << 5) != 0
    }
    pub fn set_has_noexcept(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 5)) | ((value as u8) << 5);
    }
    pub fn has_throw(&self) -> bool {
        self.flags & (1 << 6) != 0
    }
    pub fn set_has_throw(&mut self, value: bool) {
        self.flags = (self.flags & !(1 << 6)) | ((value as u8) << 6);
    }
}

// Member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for GenericAssociation {
    const ZEROED: Self = Self {
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LambdaCapture {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        by_reference: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
        name: crate::compat::zeroed::Zeroed::ZEROED,
        initializer: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for RequirementKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Requirement {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        is_noexcept: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        expression: crate::compat::zeroed::Zeroed::ZEROED,
        return_constraint: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
impl crate::compat::zeroed::Zeroed for ExprKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for Expr {
    const ZEROED: Self = Self {
        kind: crate::compat::zeroed::Zeroed::ZEROED,
        adl_only: crate::compat::zeroed::Zeroed::ZEROED,
        explicit_c_extension: crate::compat::zeroed::Zeroed::ZEROED,
        quiet_c_extensions: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
        facts: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for FunctionalCastExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        compound_type: crate::compat::zeroed::Zeroed::ZEROED,
        compound_static: crate::compat::zeroed::Zeroed::ZEROED,
        compound_static_copy: crate::compat::zeroed::Zeroed::ZEROED,
        compound_storage: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        arguments: crate::compat::zeroed::Zeroed::ZEROED,
        braced: crate::compat::zeroed::Zeroed::ZEROED,
        aggregate: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for KeywordLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        keyword: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for RequiresExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        requirements: crate::compat::zeroed::Zeroed::ZEROED,
        pattern_parameters: crate::compat::zeroed::Zeroed::ZEROED,
        parameter_packs: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for BinaryExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        op: crate::compat::zeroed::Zeroed::ZEROED,
        alternative: crate::compat::zeroed::Zeroed::ZEROED,
        left: crate::compat::zeroed::Zeroed::ZEROED,
        right: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LambdaExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        capture_default: crate::compat::zeroed::Zeroed::ZEROED,
        flags: crate::compat::zeroed::Zeroed::ZEROED,
        explicit_template_parameter_count: crate::compat::zeroed::Zeroed::ZEROED,
        captures: crate::compat::zeroed::Zeroed::ZEROED,
        parameters: crate::compat::zeroed::Zeroed::ZEROED,
        noexcept_operand: crate::compat::zeroed::Zeroed::ZEROED,
        throw_types: crate::compat::zeroed::Zeroed::ZEROED,
        trailing: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
        attributes: crate::compat::zeroed::Zeroed::ZEROED,
        clause_token: crate::compat::zeroed::Zeroed::ZEROED,
        body_token: crate::compat::zeroed::Zeroed::ZEROED,
        template_parameters: crate::compat::zeroed::Zeroed::ZEROED,
        constraints: crate::compat::zeroed::Zeroed::ZEROED,
        generic_parameters: crate::compat::zeroed::Zeroed::ZEROED,
        pattern_parameters: crate::compat::zeroed::Zeroed::ZEROED,
        parameter_packs: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        spelling: crate::compat::zeroed::Zeroed::ZEROED,
        token_form: crate::compat::zeroed::Zeroed::ZEROED,
        imaginary: crate::compat::zeroed::Zeroed::ZEROED,
        floating: crate::compat::zeroed::Zeroed::ZEROED,
        has_string_value: crate::compat::zeroed::Zeroed::ZEROED,
        bit_int: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ConditionalExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        condition: crate::compat::zeroed::Zeroed::ZEROED,
        then_expr: crate::compat::zeroed::Zeroed::ZEROED,
        else_expr: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for UnaryExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        op: crate::compat::zeroed::Zeroed::ZEROED,
        alternative: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CallExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        callee: crate::compat::zeroed::Zeroed::ZEROED,
        arguments: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SubscriptExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        base: crate::compat::zeroed::Zeroed::ZEROED,
        index: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for MemberExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        op: crate::compat::zeroed::Zeroed::ZEROED,
        base: crate::compat::zeroed::Zeroed::ZEROED,
        member: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CastExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        cast: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for BracedInitList {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        items: crate::compat::zeroed::Zeroed::ZEROED,
        c_designators: crate::compat::zeroed::Zeroed::ZEROED,
        member_ordinals: crate::compat::zeroed::Zeroed::ZEROED,
        union_member: crate::compat::zeroed::Zeroed::ZEROED,
        result_source: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for GnuTrait {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for BuiltinTraitExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        r#trait: crate::compat::zeroed::Zeroed::ZEROED,
        types: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// Link reach (urc_memory::arena_link::LinkTarget): `Whole` targets are read
// back as handles (downcast, extensions), so their links take handles only;
// `Narrow` targets are read as plain references and may be linked from any `&`.
impl crate::compat::arena_link::LinkTarget for Expr {
    type Reach = crate::compat::arena_link::reach::Whole;
}
impl crate::compat::arena_link::LinkTarget for BracedInitList {
    type Reach = crate::compat::arena_link::reach::Whole;
}
impl crate::compat::arena_link::LinkTarget for LambdaExpr {
    type Reach = crate::compat::arena_link::reach::Whole;
}

// Member-wise draft copies (the syntax cloner's node copies): plain members
// from the source, link members null in `copy_plain` and copied by the leaf
// from the source in `copy_links`.
impl crate::compat::node::DraftCopy for Expr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            adl_only: Cell::new(src.adl_only.get()),
            explicit_c_extension: Cell::new(src.explicit_c_extension.get()),
            quiet_c_extensions: src.quiet_c_extensions,
            location: src.location,
            facts: Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|e| &e.facts);
    }
}

impl crate::compat::node::DraftCopy for IdExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            name: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|e| &e.base_);
        links.link(|e| &e.name);
    }
}

impl crate::compat::node::DraftCopy for CallExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            callee: Link::null(),
            arguments: crate::compat::arena_slice::OptChildListCell::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|e| &e.base_);
        links.link(|e| &e.callee);
        links.link(|e| &e.arguments);
    }
}

impl crate::compat::node::DraftCopy for BinaryExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            op: src.op,
            alternative: src.alternative,
            left: OptChild::null(),
            right: OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|e| &e.base_);
        links.link(|e| &e.left);
        links.link(|e| &e.right);
    }
}

impl crate::compat::node::DraftCopy for BitIntLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            low: src.low,
            width: src.width,
            is_unsigned: src.is_unsigned,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
    }
}

impl crate::compat::node::DraftCopy for LiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            spelling: crate::compat::node::SpellingLink::empty(),
            token_form: Cell::new(src.token_form.get()),
            imaginary: src.imaginary,
            floating: src.floating,
            has_string_value: src.has_string_value,
            bit_int: src.bit_int,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.spelling);
    }
}

impl crate::compat::node::DraftCopy for BracedInitList {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            items: crate::compat::arena_slice::PairedOptChildListCell::empty(),
            c_designators: crate::compat::arena_slice::ListLink::none(),
            member_ordinals: crate::compat::arena_slice::StableSliceCell::none(),
            union_member: crate::compat::arena_link::Link::null(),
            result_source: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.items);
        links.link(|r| &r.c_designators);
        links.link(|r| &r.member_ordinals);
        links.link(|r| &r.union_member);
        links.link(|r| &r.result_source);
    }
}

impl crate::compat::node::DraftCopy for BuiltinTraitExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            r#trait: src.r#trait,
            types: crate::compat::arena_slice::OptRefList::none(),
            r#type: crate::compat::arena_link::Link::null(),
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.types);
        links.link(|r| &r.r#type);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for CastExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            cast: src.cast,
            r#type: crate::compat::node::OptRef::null(),
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.r#type);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for CDesignatedEntry {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            path: crate::compat::arena_slice::ListLink::none(),
            element: src.element,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.path);
    }
}

impl crate::compat::node::DraftCopy for CDesignator {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            target: crate::compat::node::IndexOrMember::empty(),
            location: src.location,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.target);
    }
}

impl crate::compat::node::DraftCopy for ChooseExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            then_expr: crate::compat::node::OptChild::null(),
            else_expr: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.then_expr);
        links.link(|r| &r.else_expr);
    }
}

impl crate::compat::node::DraftCopy for SelectionExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            control: crate::compat::node::OptChild::null(),
            selected: crate::compat::arena_link::Link::null(),
            selection: src.selection,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.control);
        links.link(|r| &r.selected);
    }
}

impl crate::compat::node::DraftCopy for ConditionalExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            condition: crate::compat::node::OptChild::null(),
            then_expr: crate::compat::node::OptChild::null(),
            else_expr: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.condition);
        links.link(|r| &r.then_expr);
        links.link(|r| &r.else_expr);
    }
}

impl crate::compat::node::DraftCopy for CoroutineExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            operation: src.operation,
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for DeleteExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            global: src.global,
            array: src.array,
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for FloatingLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            bits: crate::compat::arena_link::Link::null(),
            r#type: src.r#type,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.bits);
    }
}

impl crate::compat::node::DraftCopy for FoldExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            op: src.op,
            pattern: crate::compat::node::OptChild::null(),
            init: crate::compat::node::OptChild::null(),
            right: src.right,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.pattern);
        links.link(|r| &r.init);
    }
}

impl crate::compat::node::DraftCopy for FunctionalCastExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            compound_type: crate::compat::node::OptRef::null(),
            compound_static: std::cell::Cell::new(src.compound_static.get()),
            compound_static_copy: std::cell::Cell::new(src.compound_static_copy.get()),
            compound_storage: src.compound_storage,
            r#type: crate::compat::arena_slice::ListLink::none(),
            arguments: crate::compat::arena_slice::OptChildList::none(),
            braced: crate::compat::node::OptChild::null(),
            aggregate: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.compound_type);
        links.link(|r| &r.r#type);
        links.link(|r| &r.arguments);
        links.link(|r| &r.braced);
        links.link(|r| &r.aggregate);
    }
}

impl crate::compat::node::DraftCopy for GenericAssociation {
    #[inline(always)]
    fn copy_plain(_: &Self) -> Self {
        Self {
            r#type: crate::compat::node::OptRef::null(),
            expression: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.r#type);
        links.link(|r| &r.expression);
    }
}

impl crate::compat::node::DraftCopy for GenericExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            associations: crate::compat::arena_slice::ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.associations);
    }
}

impl crate::compat::node::DraftCopy for ImaginaryLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            component_type: src.component_type,
            value: src.value,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
    }
}

impl crate::compat::node::DraftCopy for KeywordLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            keyword: src.keyword,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
    }
}

impl crate::compat::node::DraftCopy for LabelAddressExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            label: crate::compat::node::OptIdent::null(),
            function: crate::compat::arena_link::Link::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.label);
        links.link(|r| &r.function);
    }
}

impl crate::compat::node::DraftCopy for LambdaCapture {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            by_reference: src.by_reference,
            pack: src.pack,
            name: crate::compat::node::OptIdent::null(),
            initializer: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.name);
        links.link(|r| &r.initializer);
    }
}

impl crate::compat::node::DraftCopy for LambdaConstraints {
    #[inline(always)]
    fn copy_plain(_: &Self) -> Self {
        Self {
            head: crate::compat::node::OptChild::null(),
            trailing: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.head);
        links.link(|r| &r.trailing);
    }
}

impl crate::compat::node::DraftCopy for LambdaExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            capture_default: src.capture_default,
            flags: src.flags,
            explicit_template_parameter_count: src.explicit_template_parameter_count,
            captures: crate::compat::arena_slice::ListLink::none(),
            parameters: crate::compat::node::OptRef::null(),
            noexcept_operand: crate::compat::node::OptChild::null(),
            throw_types: crate::compat::arena_slice::OptRefList::none(),
            trailing: crate::compat::node::OptRef::null(),
            body: crate::compat::node::OptChildCell::null(),
            attributes: crate::compat::node::OptRef::null(),
            clause_token: src.clause_token,
            body_token: src.body_token,
            template_parameters: crate::compat::node::OptRef::null(),
            constraints: crate::compat::node::OptRef::null(),
            generic_parameters: crate::compat::node::OptRef::null(),
            pattern_parameters: crate::compat::node::OptRef::null(),
            parameter_packs: crate::compat::arena_slice::ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.captures);
        links.link(|r| &r.parameters);
        links.link(|r| &r.noexcept_operand);
        links.link(|r| &r.throw_types);
        links.link(|r| &r.trailing);
        links.link(|r| &r.body);
        links.link(|r| &r.attributes);
        links.link(|r| &r.template_parameters);
        links.link(|r| &r.constraints);
        links.link(|r| &r.generic_parameters);
        links.link(|r| &r.pattern_parameters);
        links.link(|r| &r.parameter_packs);
    }
}

impl crate::compat::node::DraftCopy for MemberExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            op: src.op,
            base: crate::compat::arena_link::Link::null(),
            member: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.base);
        links.link(|r| &r.member);
    }
}

impl crate::compat::node::DraftCopy for NewExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            global: src.global,
            has_placement: src.has_placement,
            parenthesized_type: src.parenthesized_type,
            placement: crate::compat::arena_slice::OptChildList::none(),
            r#type: crate::compat::node::OptRef::null(),
            initializer: crate::compat::node::OptRef::null(),
            constructor: crate::compat::arena_link::Link::null(),
            count: crate::compat::arena_link::Link::null(),
            deallocation: crate::compat::arena_link::Link::null(),
            implicit_alignment: std::cell::Cell::new(src.implicit_alignment.get()),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.placement);
        links.link(|r| &r.r#type);
        links.link(|r| &r.initializer);
        links.link(|r| &r.constructor);
        links.link(|r| &r.count);
        links.link(|r| &r.deallocation);
    }
}

impl crate::compat::node::DraftCopy for PackExpansionExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            pattern: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.pattern);
    }
}

impl crate::compat::node::DraftCopy for Requirement {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            kind: src.kind,
            is_noexcept: src.is_noexcept,
            location: src.location,
            r#type: crate::compat::node::OptRef::null(),
            expression: crate::compat::node::OptChild::null(),
            return_constraint: crate::compat::node::OptRef::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.link(|r| &r.r#type);
        links.link(|r| &r.expression);
        links.link(|r| &r.return_constraint);
    }
}

impl crate::compat::node::DraftCopy for RequiresExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            parameters: crate::compat::node::OptRef::null(),
            requirements: crate::compat::arena_slice::ListLink::none(),
            pattern_parameters: crate::compat::node::OptRef::null(),
            parameter_packs: crate::compat::arena_slice::ListLink::none(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.parameters);
        links.link(|r| &r.requirements);
        links.link(|r| &r.pattern_parameters);
        links.link(|r| &r.parameter_packs);
    }
}

impl crate::compat::node::DraftCopy for SizeofExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            r#type: crate::compat::node::OptRef::null(),
            operand: crate::compat::node::OptChild::null(),
            parenthesized: src.parenthesized,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.r#type);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for SizeofPackExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            pack: crate::compat::node::OptIdent::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.pack);
    }
}

impl crate::compat::node::DraftCopy for StatementExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            body: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.body);
    }
}

impl crate::compat::node::DraftCopy for StringLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            value: crate::compat::arena_slice::CountedByteLink::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.value);
    }
}

impl crate::compat::node::DraftCopy for SubscriptExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            base: crate::compat::node::OptChild::null(),
            index: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.base);
        links.link(|r| &r.index);
    }
}

impl crate::compat::node::DraftCopy for ThrowExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for TypeTraitExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            keyword: src.keyword,
            c_standard_alignof: src.c_standard_alignof,
            r#type: crate::compat::node::OptRef::null(),
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.r#type);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for UnaryExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            op: src.op,
            alternative: src.alternative,
            operand: crate::compat::node::OptChild::null(),
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
        links.link(|r| &r.operand);
    }
}

impl crate::compat::node::DraftCopy for WideBitIntLiteralExpr {
    #[inline(always)]
    fn copy_plain(src: &Self) -> Self {
        Self {
            base_: crate::compat::node::DraftCopy::copy_plain(&src.base_),
            high: src.high,
        }
    }

    #[inline(always)]
    fn copy_links(links: &mut crate::compat::node::LinkCopy<'_, Self>) {
        links.record(|r| &r.base_);
    }
}

// Member-wise zero values: every member's Zeroed,
// the value Staged::draft/node writes (C++ make<T>() and its member
// initializers; members C++ leaves indeterminate are zero too).
impl crate::compat::zeroed::Zeroed for BitIntLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        low: crate::compat::zeroed::Zeroed::ZEROED,
        width: crate::compat::zeroed::Zeroed::ZEROED,
        is_unsigned: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CoroutineExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        operation: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for DeleteExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        global: crate::compat::zeroed::Zeroed::ZEROED,
        array: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for FloatingLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        bits: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for FoldExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        op: crate::compat::zeroed::Zeroed::ZEROED,
        pattern: crate::compat::zeroed::Zeroed::ZEROED,
        init: crate::compat::zeroed::Zeroed::ZEROED,
        right: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ImaginaryLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        component_type: crate::compat::zeroed::Zeroed::ZEROED,
        value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LabelAddressExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        label: crate::compat::zeroed::Zeroed::ZEROED,
        function: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for LambdaConstraints {
    const ZEROED: Self = Self {
        head: crate::compat::zeroed::Zeroed::ZEROED,
        trailing: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for NewExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        global: crate::compat::zeroed::Zeroed::ZEROED,
        has_placement: crate::compat::zeroed::Zeroed::ZEROED,
        parenthesized_type: crate::compat::zeroed::Zeroed::ZEROED,
        placement: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        initializer: crate::compat::zeroed::Zeroed::ZEROED,
        constructor: crate::compat::zeroed::Zeroed::ZEROED,
        count: crate::compat::zeroed::Zeroed::ZEROED,
        deallocation: crate::compat::zeroed::Zeroed::ZEROED,
        implicit_alignment: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for PackExpansionExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        pattern: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SizeofExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
        parenthesized: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SizeofPackExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        pack: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for StatementExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        body: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for StringLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        value: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ThrowExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for TypeTraitExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        keyword: crate::compat::zeroed::Zeroed::ZEROED,
        c_standard_alignof: crate::compat::zeroed::Zeroed::ZEROED,
        r#type: crate::compat::zeroed::Zeroed::ZEROED,
        operand: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for SelectionKind {
    const ZEROED: Self = Self(0);
}

impl crate::compat::zeroed::Zeroed for SelectionExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        control: crate::compat::zeroed::Zeroed::ZEROED,
        selected: crate::compat::zeroed::Zeroed::ZEROED,
        selection: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for GenericExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        associations: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for ChooseExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        then_expr: crate::compat::zeroed::Zeroed::ZEROED,
        else_expr: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for WideBitIntLiteralExpr {
    const ZEROED: Self = Self {
        base_: crate::compat::zeroed::Zeroed::ZEROED,
        high: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

// Request E2-3: a designator path is drafted (`DraftVal::zeroed()`) in
// parse_c_designated_initializer; the zero designator is "no member, no
// index" (IndexOrMember's zero), at location 0.
impl crate::compat::zeroed::Zeroed for CDesignator {
    const ZEROED: Self = Self {
        target: crate::compat::zeroed::Zeroed::ZEROED,
        location: crate::compat::zeroed::Zeroed::ZEROED,
    };
}

impl crate::compat::zeroed::Zeroed for CDesignatedEntry {
    const ZEROED: Self = Self {
        path: crate::compat::zeroed::Zeroed::ZEROED,
        element: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
