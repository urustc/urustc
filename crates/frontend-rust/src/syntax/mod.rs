//! Typed syntax: expression fragments and crates.
//!
//! [`parse_expression`] parses one expression fragment and [`parse_crate`]
//! a whole crate from a bounded the lexer token cursor into an [`Ast`]: one
//! append-only arena of compact [`Node`]s in postorder construction order.
//! A node refers to its children by [`NodeId`]; child sequences live in one
//! shared list arena ([`ListId`]), so no node owns another and building a
//! list costs one copy out of a reused scratch stack. Payloads that do not
//! fit a node (method calls, `let` statements, items, generic parameters,
//! function-pointer types, field definitions, enum variants, use trees)
//! live in their own dense arrays, so uncommon syntax does not inflate the
//! ordinary nodes.
//!
//! In a fragment, literals are decoded by literal decoding when the
//! grammar demands them. In a crate they stay deferred tokens until
//! configuration decides which syntax is active (see [`config`]). Decoded
//! text that differs from the source is kept in one byte arena. Macro
//! invocations capture their delimited input as a token trees forest;
//! attributes are captured into one shared attribute forest. Ordinary
//! source never builds a forest.

mod attrs;
mod builtin;
pub mod config;
pub mod copy;
mod cursor;
mod error;
mod expr;
mod fragment;
pub mod generated;
mod generics;
mod item;
mod parser;
mod pat;
mod path;
mod stmt;
mod ty;

use std::num::NonZeroU32;

use crate::lexer::{Span, TokenKind};
use crate::literal::{FloatTy, IntLit, Literal};
use crate::tree::{Delim, Forest, NodeKind, Style};

pub use cursor::{Tok, classify, classify_bytes};
pub use error::ParseError;
pub use expr::can_begin_expr;
pub use fragment::{Fragment, FragmentArena, FragmentRoot, parse_fragment};

/// The index of a node in [`Ast::nodes`]. Children always precede their
/// parents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(NonZeroU32);

impl NodeId {
    pub(super) fn new(index: usize) -> NodeId {
        // The node count is bounded by the source length, which fits u32.
        let raw = u32::try_from(index + 1).expect("node count fits u32");
        NodeId(NonZeroU32::new(raw).expect("index + 1 is nonzero"))
    }

    pub fn index(self) -> u32 {
        self.0.get() - 1
    }

    /// The node at a raw index a later phase recorded from [`NodeId::index`].
    #[inline]
    pub fn from_index(index: u32) -> NodeId {
        NodeId(NonZeroU32::new(index.wrapping_add(1)).expect("a node index"))
    }
}

/// A child list: the offset of its length word in the list arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListId(u32);

impl ListId {
    /// The shared empty list.
    pub const EMPTY: ListId = ListId(0);
}

/// An index into [`Ast::literals`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LitId(pub u32);

/// An index into [`Ast::captures`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureId(pub u32);

/// An index into the method-call payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodId(u32);

/// An index into the `let` statement payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LetId(u32);

/// An item ID: the index of the item in [`Ast::items`], in completion
/// order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemId(pub u32);

/// An index into the generic parameter payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenericId(u32);

/// An index into the function-pointer type payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FnTypeId(u32);

/// An index into the field definition payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldId(u32);

/// An index into the enum variant payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VariantId(u32);

/// An index into the use-tree payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseTreeId(u32);

/// An optional span. Labels are never empty, so an empty span means none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptSpan(Span);

impl OptSpan {
    pub const NONE: OptSpan = OptSpan(Span { lo: 0, hi: 0 });

    pub fn some(span: Span) -> OptSpan {
        debug_assert!(span.lo < span.hi);
        OptSpan(span)
    }

    pub fn get(self) -> Option<Span> {
        (self.0.lo < self.0.hi).then_some(self.0)
    }
}

/// One syntax node: 24 bytes (unit test `node_is_compact`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    /// Half-open normalized source bytes.
    pub span: Span,
    pub kind: Kind,
}

/// A bound's constness ([`Kind::Bound`]): none written.
pub const BOUND_PLAIN: u8 = 0;
/// `[const]` (or `~const`): const where its context is.
pub const BOUND_MAYBE_CONST: u8 = 1;
/// `const`: always const.
pub const BOUND_CONST: u8 = 2;

/// An `asm!` operand's kind (rustc's `InlineAsmOperand`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsmDir {
    In,
    Out,
    LateOut,
    InOut,
    InLateOut,
    Const,
    Sym,
    Label,
}

impl AsmDir {
    pub fn is_output(self) -> bool {
        matches!(
            self,
            AsmDir::Out | AsmDir::LateOut | AsmDir::InOut | AsmDir::InLateOut
        )
    }
}

/// The `options(..)` bits of an `asm!` (rustc's `InlineAsmOptions`).
pub mod asm_option {
    pub const PURE: u16 = 1 << 0;
    pub const NOMEM: u16 = 1 << 1;
    pub const READONLY: u16 = 1 << 2;
    pub const PRESERVES_FLAGS: u16 = 1 << 3;
    pub const NORETURN: u16 = 1 << 4;
    pub const NOSTACK: u16 = 1 << 5;
    pub const MAY_UNWIND: u16 = 1 << 6;
    pub const ATT_SYNTAX: u16 = 1 << 7;
    pub const RAW: u16 = 1 << 8;
    /// [`super::Kind::InlineAsm`]'s `flag` marks a repeated option word
    /// (the reference's "duplicate assembly option").
    pub const FLAG_DUPLICATE: u16 = 1 << 15;
    /// `flag` marks an option outside the reference's profile
    /// (`may_unwind`).
    pub const FLAG_UNSUPPORTED: u16 = 1 << 14;
    /// `flag` marks a `clobber_abi(..)` word naming an ABI an earlier
    /// one named (the reference's static "duplicate assembly clobber
    /// ABI", after the operands' checks); an option flag takes `flag`
    /// over it.
    pub const FLAG_CLOBBER: u16 = 1 << 13;
    /// The option flag bits.
    pub const FLAGS: u16 = FLAG_DUPLICATE | FLAG_UNSUPPORTED;
    /// `clobber_abi`'s ABIs (rustc's `InlineAsmClobberAbi`, x86-64):
    /// SysV (`"C"`, `"system"`, `"sysv64"`) and Win64 (`"win64"`,
    /// `"efiapi"`). AArch64's one ABI is the first.
    pub const CLOBBER_SYSV: u16 = 1 << 9;
    pub const CLOBBER_WIN64: u16 = 1 << 10;
    pub const CLOBBERS: u16 = CLOBBER_SYSV | CLOBBER_WIN64;
    /// A `global_asm!` block: a module's anonymous constant's
    /// initializer, of `const` and `sym` operands only.
    pub const GLOBAL: u16 = 1 << 11;
    /// A `naked_asm!` block: a naked function's whole body, of `const`
    /// and `sym` operands only, that does not return.
    pub const NAKED: u16 = 1 << 12;
    /// Blocks whose operands are only `const` and `sym` ones.
    pub const MODULE_BLOCKS: u16 = GLOBAL | NAKED;
    /// The option words `global_asm!` and `naked_asm!` permit.
    pub const MODULE_OPTIONS: u16 = ATT_SYNTAX | RAW;
    /// The option words in rustc's order.
    pub const NAMES: [(&str, u16); 9] = [
        ("pure", PURE),
        ("nomem", NOMEM),
        ("readonly", READONLY),
        ("preserves_flags", PRESERVES_FLAGS),
        ("noreturn", NORETURN),
        ("nostack", NOSTACK),
        ("may_unwind", MAY_UNWIND),
        ("att_syntax", ATT_SYNTAX),
        ("raw", RAW),
    ];
}

/// A node's tag and fields. Names and labels are source spans; their
/// quoted spelling is the source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Literal(LitId),
    /// A plain name; its spelling is the span's source text.
    Name,
    Path {
        absolute: bool,
        segments: ListId,
    },
    /// Parenthesized expression, type or pattern.
    Group(NodeId),
    Tuple(ListId),
    Array(ListId),
    Repeat {
        value: NodeId,
        count: NodeId,
    },
    Unary {
        op: UnOp,
        operand: NodeId,
    },
    Binary {
        op: BinOp,
        left: NodeId,
        right: NodeId,
    },
    Range {
        inclusive: bool,
        start: Option<NodeId>,
        end: Option<NodeId>,
    },
    Cast {
        value: NodeId,
        ty: NodeId,
    },
    /// `builtin # offset_of(TYPE, FIELD.FIELD..)`: the field path's
    /// `Name` nodes, each spelled by its field name or tuple index.
    OffsetOf {
        ty: NodeId,
        fields: ListId,
    },
    /// `builtin # asm(..)`, the expansion of `asm!` (rustc's
    /// `parse_asm_args`): its template expressions, its `AsmOperand`
    /// nodes in source order and its [`asm_option`] bits. With one of
    /// the [`asm_option::FLAGS`] bits, `flag` is the offset of the first
    /// flagged word. A block with label operands is an `i32`, the number
    /// of the exit it left by: 0 for its end, `k` for its `k`th label.
    InlineAsm {
        templates: ListId,
        operands: ListId,
        options: u16,
        flag: u32,
    },
    /// An `asm!` operand, spanning its `NAME =` (if any). `reg` is the
    /// register class `Name` or explicit register `Literal` of a
    /// register operand; `value` the input, output place (`None` for
    /// `_`), constant or symbol path; `out` the output of a `split`
    /// `IN => OUT` (`None` for `=> _`). A label operand has neither: its
    /// block is an arm of the `match` around the `InlineAsm`.
    AsmOperand {
        dir: AsmDir,
        split: bool,
        reg: Option<NodeId>,
        value: Option<NodeId>,
        out: Option<NodeId>,
    },
    Call {
        callee: NodeId,
        args: ListId,
    },
    MethodCall(MethodId),
    Index {
        value: NodeId,
        index: NodeId,
    },
    Field {
        value: NodeId,
        name: Span,
    },
    Struct {
        path: NodeId,
        fields: ListId,
        base: Option<NodeId>,
    },
    FieldInit {
        name: Span,
        value: NodeId,
    },
    Block {
        flavor: BlockFlavor,
        stmts: ListId,
        tail: Option<NodeId>,
    },
    TryBlock(NodeId),
    EmptyStatement,
    /// An expression statement; `semi` when the parser consumed its
    /// `;` (rustc's `StmtKind::Semi`), which spans cannot show once the
    /// expression is generated syntax.
    Statement {
        expr: NodeId,
        semi: bool,
    },
    Let(LetId),
    LetCondition {
        pat: NodeId,
        value: NodeId,
    },
    If {
        cond: NodeId,
        then: NodeId,
        els: Option<NodeId>,
    },
    Loop(NodeId),
    While {
        cond: NodeId,
        body: NodeId,
    },
    For {
        pat: NodeId,
        iter: NodeId,
        body: NodeId,
    },
    Label {
        label: Span,
        body: NodeId,
    },
    Return(Option<NodeId>),
    /// `yield [value]`.
    Yield(Option<NodeId>),
    Break {
        label: OptSpan,
        value: Option<NodeId>,
    },
    Continue(OptSpan),
    Match {
        scrutinee: NodeId,
        arms: ListId,
    },
    Arm {
        pat: NodeId,
        guard: Option<NodeId>,
        body: NodeId,
    },
    Closure {
        is_move: bool,
        is_async: bool,
        /// A `static` (immovable) coroutine closure.
        is_static: bool,
        params: ListId,
        ret: Option<NodeId>,
        body: NodeId,
    },
    ConstClosure(NodeId),
    Parameter {
        pat: NodeId,
        ty: Option<NodeId>,
    },
    Macro {
        path: NodeId,
        capture: CaptureId,
    },
    Binding {
        mutable: bool,
        by_ref: bool,
        name: Span,
        sub: Option<NodeId>,
    },
    /// `_` as a pattern, or as the target of a destructuring assignment.
    Wildcard,
    RestPattern,
    InferType,
    NeverType,
    Pattern {
        flavor: PatFlavor,
        path: Option<NodeId>,
        children: ListId,
    },
    ReferencePattern {
        mutable: bool,
        pat: NodeId,
    },
    Type {
        flavor: TyFlavor,
        children: ListId,
    },
    // ----- crates -----
    /// The crate root and its items.
    Crate(ListId),
    Item(ItemId),
    /// A syntax owner with attributes: the capture IDs `first..end` and
    /// the owned node.
    Attributed {
        first: u32,
        end: u32,
        owned: NodeId,
    },
    /// A literal token whose value configuration has not demanded yet.
    DeferredLiteral(TokenKind),
    /// A path segment or base type with generic arguments, and the output
    /// type of a function-trait argument list `Fn(A) -> B`; `paren` when
    /// the arguments were written in parentheses (not printed).
    Applied {
        base: NodeId,
        args: ListId,
        output: Option<NodeId>,
        paren: bool,
    },
    /// `<TYPE as TRAIT>::rest` or `<TYPE>::rest`.
    Qualified {
        ty: NodeId,
        trait_path: Option<NodeId>,
        rest: NodeId,
    },
    /// An associated item constraint `Name = Type` or `Name: Bounds`.
    Constraint {
        target: NodeId,
        eq: Option<NodeId>,
        bounds: ListId,
    },
    /// A bound: `?` relaxation, the `for<...>` binder (and whether one was
    /// written, which an empty `for<>` leaves visible) and the trait path
    /// or lifetime.
    Bound {
        maybe: bool,
        has_binder: bool,
        /// Its constness (`const_trait_impl`): [`BOUND_PLAIN`],
        /// [`BOUND_MAYBE_CONST`] (`[const]` or `~const`) or
        /// [`BOUND_CONST`] (`const`).
        constness: u8,
        binders: ListId,
        value: NodeId,
    },
    Generic(GenericId),
    /// A where-clause predicate.
    Where {
        has_binder: bool,
        binders: ListId,
        subject: NodeId,
        bounds: ListId,
    },
    FunctionType(FnTypeId),
    /// `impl Bounds` or `dyn Bounds`.
    TraitType {
        is_impl: bool,
        bounds: ListId,
    },
    /// `use<T, 'a>`: the captured parameter names.
    PreciseCapture(ListId),
    FieldDef(FieldId),
    Variant(VariantId),
    UseTree(UseTreeId),
    StructPattern {
        path: NodeId,
        fields: ListId,
        rest: bool,
    },
    PatternField {
        name: Span,
        pat: NodeId,
    },
    PatternRange {
        start: Option<NodeId>,
        end: Option<NodeId>,
        inclusive: bool,
    },
    /// `&'a self` or `&'a mut self`.
    Receiver {
        mutable: bool,
        lifetime: Span,
    },
    /// The name of a generic method call: its span covers the `::` before
    /// the arguments, as the reference records, and `name` is the name.
    MethodName {
        name: Span,
    },
    /// `receiver.name::<args>(call args)`; `method` is the applied name.
    GenericMethodCall {
        receiver: NodeId,
        method: NodeId,
        args: ListId,
    },
    /// A C-variadic parameter `...`.
    Variadic,
    // ----- expansion -----
    /// The output of a macro invocation in item or statement position:
    /// its items or statements and, for statements, an optional final
    /// expression. Also the argument list of an eager builtin.
    Expansion {
        items: ListId,
        tail: Option<NodeId>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Negate,
    Not,
    Deref,
    Borrow,
    BorrowMut,
    RawConst,
    RawMut,
    Try,
    Await,
}

impl UnOp {
    pub fn name(self) -> &'static str {
        match self {
            UnOp::Negate => "negate",
            UnOp::Not => "not",
            UnOp::Deref => "deref",
            UnOp::Borrow => "borrow",
            UnOp::BorrowMut => "borrow-mut",
            UnOp::RawConst => "raw-const",
            UnOp::RawMut => "raw-mut",
            UnOp::Try => "try",
            UnOp::Await => "await",
        }
    }
}

/// Binary, comparison and assignment operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    BitXor,
    BitAnd,
    BitOr,
    Shl,
    Shr,
    Eq,
    Lt,
    Le,
    Ne,
    Ge,
    Gt,
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
    BitXorAssign,
    BitAndAssign,
    BitOrAssign,
    ShlAssign,
    ShrAssign,
}

impl BinOp {
    /// The operator that a compound assignment applies.
    pub fn compound_base(self) -> Option<BinOp> {
        use BinOp::*;
        Some(match self {
            AddAssign => Add,
            SubAssign => Sub,
            MulAssign => Mul,
            DivAssign => Div,
            RemAssign => Rem,
            BitXorAssign => BitXor,
            BitAndAssign => BitAnd,
            BitOrAssign => BitOr,
            ShlAssign => Shl,
            ShrAssign => Shr,
            _ => return None,
        })
    }

    /// Whether the operator is a compound assignment.
    pub fn is_compound(self) -> bool {
        self.compound_base().is_some()
    }

    /// Whether the operator is an assignment, compound or not.
    pub fn assigns(self) -> bool {
        self == BinOp::Assign || self.is_compound()
    }

    pub fn spelling(self) -> &'static str {
        use BinOp::*;
        match self {
            Add => "+",
            Sub => "-",
            Mul => "*",
            Div => "/",
            Rem => "%",
            And => "&&",
            Or => "||",
            BitXor => "^",
            BitAnd => "&",
            BitOr => "|",
            Shl => "<<",
            Shr => ">>",
            Eq => "==",
            Lt => "<",
            Le => "<=",
            Ne => "!=",
            Ge => ">=",
            Gt => ">",
            Assign => "=",
            AddAssign => "+=",
            SubAssign => "-=",
            MulAssign => "*=",
            DivAssign => "/=",
            RemAssign => "%=",
            BitXorAssign => "^=",
            BitAndAssign => "&=",
            BitOrAssign => "|=",
            ShlAssign => "<<=",
            ShrAssign => ">>=",
        }
    }

    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            BinOp::Eq | BinOp::Lt | BinOp::Le | BinOp::Ne | BinOp::Ge | BinOp::Gt
        )
    }

    pub fn is_lazy(self) -> bool {
        matches!(self, BinOp::And | BinOp::Or)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockFlavor {
    Plain,
    Unsafe,
    Const,
    Async,
    AsyncMove,
    /// `gen { .. }` and `gen move { .. }`.
    Gen,
    GenMove,
    /// A `label` operand's block of `asm!`: a safe context, even within
    /// an `unsafe` block, of type `()` or `!`.
    Label,
}

impl BlockFlavor {
    pub fn name(self) -> &'static str {
        match self {
            BlockFlavor::Plain => "Plain",
            BlockFlavor::Unsafe => "Unsafe",
            BlockFlavor::Const => "Const",
            BlockFlavor::Async => "Async",
            BlockFlavor::AsyncMove => "AsyncMove",
            BlockFlavor::Gen => "Gen",
            BlockFlavor::GenMove => "GenMove",
            BlockFlavor::Label => "Label",
        }
    }

    /// Whether the block is a suspended body of its own: an async or
    /// generator block, a value whose statements run when it is polled
    /// or resumed.
    pub fn is_coroutine(self) -> bool {
        matches!(
            self,
            BlockFlavor::Async | BlockFlavor::AsyncMove | BlockFlavor::Gen | BlockFlavor::GenMove
        )
    }

    /// Whether an async or generator block captures by value.
    pub fn is_move(self) -> bool {
        matches!(self, BlockFlavor::AsyncMove | BlockFlavor::GenMove)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatFlavor {
    Tuple,
    Slice,
    Variant,
    Or,
}

impl PatFlavor {
    pub fn name(self) -> &'static str {
        match self {
            PatFlavor::Tuple => "Tuple",
            PatFlavor::Slice => "Slice",
            PatFlavor::Variant => "Variant",
            PatFlavor::Or => "Or",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TyFlavor {
    Tuple,
    Slice,
    Array,
    Ref,
    RefMut,
    PointerConst,
    PointerMut,
    /// A pattern type `BASE is !null` (`pattern_type!`): one child, the
    /// base.
    NotNull,
    /// A pattern type `BASE is RANGES`: two children, the base and its
    /// pattern, a `PatternRange` or an `Or` of two.
    PatRange,
}

impl TyFlavor {
    pub fn name(self) -> &'static str {
        match self {
            TyFlavor::Tuple => "Tuple",
            TyFlavor::Slice => "Slice",
            TyFlavor::Array => "Array",
            TyFlavor::Ref => "Ref",
            TyFlavor::RefMut => "RefMut",
            TyFlavor::PointerConst => "PointerConst",
            TyFlavor::PointerMut => "PointerMut",
            TyFlavor::NotNull => "NotNull",
            TyFlavor::PatRange => "PatRange",
        }
    }
}

/// `receiver.name(args)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodCall {
    pub receiver: NodeId,
    pub name: Span,
    pub args: ListId,
}

/// `let pat: ty = init else { ... };`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LetStmt {
    pub pat: NodeId,
    pub ty: Option<NodeId>,
    pub init: Option<NodeId>,
    pub els: Option<NodeId>,
    /// A `super let` (`super_let`): the name is lexical, but its
    /// storage follows the enclosing expression's temporary scope.
    pub super_let: bool,
}

/// A visibility: private, `pub`, or restricted to a path node. Packed in
/// one word: 0 is private, 1 public, and `n + 2` restricted to node `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vis(u32);

impl Vis {
    pub const PRIVATE: Vis = Vis(0);
    pub const PUBLIC: Vis = Vis(1);

    pub fn restricted(path: NodeId) -> Vis {
        Vis(path.index() + 2)
    }

    /// `None` for private, `Some(None)` for public, `Some(Some(path))`
    /// when restricted.
    pub fn get(self) -> Option<Option<NodeId>> {
        match self.0 {
            0 => None,
            1 => Some(None),
            n => Some(Some(NodeId::new((n - 2) as usize))),
        }
    }
}

/// The shape of a struct or variant body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Unit,
    Tuple,
    Record,
}

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Shape::Unit => "Unit",
            Shape::Tuple => "Tuple",
            Shape::Record => "Record",
        }
    }
}

/// `safe` or `unsafe` on a function or external static.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Safety {
    Default,
    Unsafe,
    Safe,
}

/// One item: its header and kind payload. Modifiers (`default`, `final`)
/// are sparse and kept in [`Ast::item_modifier`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: OptSpan,
    pub vis: Vis,
    pub generics: ListId,
    pub where_clause: ListId,
    pub kind: ItemKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Function(FnSig),
    Struct {
        shape: Shape,
        fields: ListId,
    },
    Enum {
        variants: ListId,
    },
    Union {
        fields: ListId,
    },
    Trait {
        /// `const trait` (`const_trait_impl`).
        is_const: bool,
        is_unsafe: bool,
        /// `auto trait` (custom auto traits).
        is_auto: bool,
        /// `trait NAME = BOUNDS;` (unstable trait aliases): no items,
        /// its bounds are what a use of it names.
        is_alias: bool,
        bounds: ListId,
        items: ListId,
    },
    Impl {
        /// `const impl` or `impl const` (`const_trait_impl`).
        is_const: bool,
        is_unsafe: bool,
        negative: bool,
        trait_path: Option<NodeId>,
        ty: NodeId,
        items: ListId,
    },
    Const {
        ty: NodeId,
        value: Option<NodeId>,
    },
    Static {
        mutable: bool,
        safety: Safety,
        ty: NodeId,
        value: Option<NodeId>,
    },
    TypeAlias {
        bounds: ListId,
        ty: Option<NodeId>,
    },
    /// An inline module's items, or `None` for `mod name;`.
    Module {
        items: Option<ListId>,
    },
    Use(NodeId),
    ExternCrate {
        alias: OptSpan,
    },
    ExternBlock {
        is_unsafe: bool,
        abi: Option<NodeId>,
        items: ListId,
    },
    MacroRules(CaptureId),
    /// `macro NAME(MATCHER) { BODY }` or `macro NAME { RULES }`
    /// (`decl_macro`): the single rule's matcher, and the body or
    /// rules.
    MacroDef {
        params: Option<CaptureId>,
        body: CaptureId,
    },
    MacroInvocation(NodeId),
    /// An opaque external `type NAME;`, with its `type` keyword for the
    /// later `extern_types` gate.
    ForeignType {
        keyword: Span,
    },
}

/// A function signature and body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FnSig {
    pub is_const: bool,
    pub is_async: bool,
    pub safety: Safety,
    /// `extern`, with or without an ABI string.
    pub is_extern: bool,
    pub abi: Option<NodeId>,
    pub params: ListId,
    pub result: Option<NodeId>,
    pub body: Option<NodeId>,
}

/// A `final` or `default` item modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKind {
    Final,
    Default,
}

impl ModifierKind {
    pub fn name(self) -> &'static str {
        match self {
            ModifierKind::Final => "final",
            ModifierKind::Default => "default",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemModifier {
    pub item: ItemId,
    pub kind: ModifierKind,
    pub keyword: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericKind {
    Lifetime,
    Type,
    Const,
}

impl GenericKind {
    pub fn name(self) -> &'static str {
        match self {
            GenericKind::Lifetime => "Lifetime",
            GenericKind::Type => "Type",
            GenericKind::Const => "Const",
        }
    }
}

/// A generic parameter: a lifetime, type or const parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenericParam {
    pub kind: GenericKind,
    pub name: Span,
    /// The type of a const parameter.
    pub ty: Option<NodeId>,
    pub bounds: ListId,
    pub default: Option<NodeId>,
}

/// A function-pointer type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FnType {
    pub is_unsafe: bool,
    pub is_extern: bool,
    pub has_binder: bool,
    pub abi: Option<NodeId>,
    pub binders: ListId,
    pub params: ListId,
    pub result: Option<NodeId>,
}

/// A struct, union or variant field, or a function-pointer parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldDef {
    pub name: OptSpan,
    pub vis: Vis,
    pub ty: NodeId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VariantDef {
    pub name: Span,
    pub vis: Vis,
    pub shape: Shape,
    pub fields: ListId,
    pub discriminant: Option<NodeId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseTree {
    pub prefix: Option<NodeId>,
    pub children: ListId,
    pub glob: bool,
    /// A braced group, possibly empty: `a::{}` imports nothing but still
    /// names its prefix, unlike `a`.
    pub nested: bool,
    pub alias: OptSpan,
}

/// One attribute source capture: `#[...]`, `#![...]` or a documentation
/// comment. Its tokens are the attribute forest nodes `first..after`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrCapture {
    pub span: Span,
    pub style: Style,
    pub first: u32,
    pub after: u32,
}

/// An attributed syntax owner: its node and the first node ID of its
/// subtree. Postorder construction makes the subtree the IDs
/// `start..=node`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub start: u32,
    pub node: NodeId,
}

/// Decoded literal text: a source range when escapes left the bytes
/// unchanged, otherwise a range of the AST's text arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    start: u32,
    len: u32,
    in_source: bool,
}

/// A decoded literal value, owned by the AST.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LitValue {
    Int(IntLit),
    Float { decimal: Text, ty: Option<FloatTy> },
    Bool(bool),
    Char(char),
    Byte(u8),
    Str(Text),
    ByteStr(Text),
    CStr(Text),
}

/// A macro invocation's delimited input, delimiters included, and its
/// token forest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    pub span: Span,
    pub forest: Forest,
}

impl Capture {
    pub fn delim(&self) -> Delim {
        match self.forest.node(0).kind {
            NodeKind::Group(delim) => delim,
            NodeKind::Token(_) => unreachable!("a capture starts with its delimiter group"),
        }
    }
}

/// A parsed expression fragment.
#[derive(Debug)]
pub struct Ast {
    nodes: Vec<Node>,
    /// Child lists, each a length word followed by node indices.
    lists: Vec<u32>,
    methods: Vec<MethodCall>,
    lets: Vec<LetStmt>,
    literals: Vec<LitValue>,
    /// Decoded literal bytes that differ from the source.
    text: Vec<u8>,
    captures: Vec<Capture>,
    items: Vec<Item>,
    /// `default` and `final` modifiers, in item order.
    item_modifiers: Vec<ItemModifier>,
    generics: Vec<GenericParam>,
    fn_types: Vec<FnType>,
    fields: Vec<FieldDef>,
    variants: Vec<VariantDef>,
    use_trees: Vec<UseTree>,
    attr_captures: Vec<AttrCapture>,
    /// The tokens of every attribute capture.
    attr_forest: Forest,
    /// Attributed owners in construction (postorder) order.
    owners: Vec<Owner>,
    /// Deferred literal nodes in ascending ID order.
    deferred: Vec<u32>,
    /// Macro invocations in type or pattern position, in ascending node
    /// order; every other invocation is an item, statement or expression.
    macro_pos: Vec<(u32, MacroPos)>,
    /// Inclusive range patterns written with the obsolete `...`, in
    /// ascending node order.
    pub(crate) ellipsis_ranges: Vec<u32>,
    /// Tuple and record patterns of a type-qualified path, in ascending
    /// node order: each needs a feature.
    pub(crate) qualified_patterns: Vec<u32>,
    /// Items whose owner refuses their definition or its absence, in
    /// ascending node order: errors where configuration keeps them.
    pub(crate) unfit: Vec<Unfit>,
    /// Edition 2015's anonymous trait parameters, in ascending node
    /// order.
    pub(crate) anonymous_params: Vec<u32>,
    /// Trait object types written without `dyn` as bounds (`A + B`,
    /// `for<'a> F`), in ascending node order; a bare trait path is known
    /// only once it resolves ([`crate::names::Crate::bare_objects`]).
    pub(crate) bare_objects: Vec<u32>,
    /// Argument-position `impl Trait`: `(impl node, synthetic generic
    /// node)` pairs, sorted by the impl node, and the same pairs as
    /// `(generic, impl)` sorted by the generic node
    /// ([`Ast::add_impl_params`]).
    impl_params: Vec<(u32, u32)>,
    impl_generics: Vec<(u32, u32)>,
    /// Parameter lists holding an attributed parameter, in creation
    /// order; [`Ast::settle_params`] unwraps them after configuration.
    attributed_params: Vec<ListId>,
    /// Call argument lists holding an attributed argument, likewise.
    attributed_args: Vec<ListId>,
    root: Option<NodeId>,
}

/// An item that breaks its owner's definition rule: a missing body or
/// value, a definition in an external block, or an external type with
/// generics, bounds or a where clause.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Unfit {
    /// The item's node.
    pub node: u32,
    /// Where the error is reported: at the token after the item, or at an
    /// installed `item` fragment.
    pub offset: u32,
    pub kind: error::ErrorKind,
    /// Whether it is judged once the crate is expanded, if it is still
    /// there: an `item` fragment brought it, or an attribute macro may
    /// replace it.
    pub late: bool,
}

/// The grammar position of a type or pattern macro invocation, or of a
/// call forwarded through an `expr` fragment, which stays an expression
/// even in statement position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroPos {
    Ty,
    Pat,
    Expr,
}

impl Ast {
    /// An empty placeholder `Ast` with zero heap allocations.
    pub(super) fn empty() -> Ast {
        Ast {
            nodes: Vec::new(),
            lists: Vec::new(),
            methods: Vec::new(),
            lets: Vec::new(),
            literals: Vec::new(),
            text: Vec::new(),
            captures: Vec::new(),
            items: Vec::new(),
            item_modifiers: Vec::new(),
            generics: Vec::new(),
            fn_types: Vec::new(),
            fields: Vec::new(),
            variants: Vec::new(),
            use_trees: Vec::new(),
            attr_captures: Vec::new(),
            attr_forest: Forest::empty(),
            owners: Vec::new(),
            deferred: Vec::new(),
            macro_pos: Vec::new(),
            ellipsis_ranges: Vec::new(),
            anonymous_params: Vec::new(),
            bare_objects: Vec::new(),
            impl_params: Vec::new(),
            impl_generics: Vec::new(),
            attributed_params: Vec::new(),
            attributed_args: Vec::new(),
            qualified_patterns: Vec::new(),
            unfit: Vec::new(),
            root: None,
        }
    }

    fn with_capacity(source_len: usize) -> Ast {
        // Heavily documented Rust source (such as `core`) averages ~1 node per
        // 24 bytes; reserving 1/4 over-allocates ~90 MB upfront.
        Ast {
            nodes: Vec::with_capacity(source_len / 12 + 16),
            lists: {
                let mut lists = Vec::with_capacity(source_len / 24 + 16);
                lists.push(0);
                lists
            },
            methods: Vec::new(),
            lets: Vec::new(),
            literals: Vec::new(),
            text: Vec::new(),
            captures: Vec::new(),
            items: Vec::new(),
            item_modifiers: Vec::new(),
            generics: Vec::new(),
            fn_types: Vec::new(),
            fields: Vec::new(),
            variants: Vec::new(),
            use_trees: Vec::new(),
            attr_captures: Vec::new(),
            attr_forest: Forest::empty(),
            owners: Vec::new(),
            deferred: Vec::new(),
            macro_pos: Vec::new(),
            ellipsis_ranges: Vec::new(),
            qualified_patterns: Vec::new(),
            unfit: Vec::new(),
            anonymous_params: Vec::new(),
            bare_objects: Vec::new(),
            impl_params: Vec::new(),
            impl_generics: Vec::new(),
            attributed_params: Vec::new(),
            attributed_args: Vec::new(),
            root: None,
        }
    }

    /// Records that parameter list `list` holds an attributed parameter.
    pub(crate) fn note_attributed_params(&mut self, list: ListId) {
        self.attributed_params.push(list);
    }

    /// Whether `list` is a parameter list holding an attributed parameter.
    pub(crate) fn has_attributed_params(&self, list: ListId) -> bool {
        !self.attributed_params.is_empty()
            && self
                .attributed_params
                .binary_search_by_key(&list.0, |l| l.0)
                .is_ok()
    }

    /// Records that call argument list `list` holds an attributed
    /// argument.
    pub(crate) fn note_attributed_args(&mut self, list: ListId) {
        self.attributed_args.push(list);
    }

    /// Whether `list` is a call argument list holding an attributed
    /// argument.
    pub(crate) fn has_attributed_args(&self, list: ListId) -> bool {
        !self.attributed_args.is_empty()
            && self
                .attributed_args
                .binary_search_by_key(&list.0, |l| l.0)
                .is_ok()
    }

    /// Whether macro output `kind` has no statement, or its last is an
    /// expression without `;` that is not its final expression
    /// ([`Self::settle_tails`]).
    pub fn ends_open(&self, kind: Kind) -> bool {
        let Kind::Expansion { items, tail: None } = kind else {
            return false;
        };
        let Some(&last) = self.list(items).last() else {
            return true;
        };
        let mut at = NodeId::from_index(last);
        while let Kind::Attributed { owned, .. } = self.node(at).kind {
            at = owned;
        }
        matches!(self.node(at).kind, Kind::Statement { semi: false, .. })
    }

    /// Once configuration is final, settles the final expression of every
    /// block and statement expansion: rustc's block has the statements
    /// configuration and expansion leave, and its value is the last one
    /// when that is an expression without `;` (`lower_stmts`). A
    /// configured-out tail (std's `rtprintpanic!` ends in `#[cfg(panic =
    /// "immediate-abort")] { .. }`) is dropped, and so is a macro output
    /// without statements; the last statement left takes its place
    /// (`cfg_if!`'s `#[cfg(..)] id! { value } cfg_if! { .. }`, whose last
    /// invocation expands to nothing), its node a group of its expression.
    /// An output followed by `;` is rustc's empty statement, and stays.
    /// `disabled` is configuration's verdict on a node; the `retired`
    /// nodes, ascending, stay as they were parsed: an installed output
    /// shares its statements with the node it was parsed as.
    pub fn settle_tails(&mut self, mut retired: Vec<u32>, disabled: impl Fn(&Ast, NodeId) -> bool) {
        // The outputs without statements, descending.
        let mut empty: Vec<u32> = Vec::new();
        let mut blocks: Vec<u32> = Vec::new();
        // An output's nodes follow the invocation's, which it replaces, so
        // the outputs in an output are settled before it, and all before
        // the blocks.
        for at in (0..self.nodes.len()).rev() {
            if retired.last() == Some(&(at as u32)) {
                retired.pop();
                continue;
            }
            match self.nodes[at].kind {
                Kind::Expansion { items, tail } => {
                    let settled = self.settled_tail(items, tail, &empty, &disabled);
                    self.nodes[at].kind = Kind::Expansion {
                        items: settled.0,
                        tail: settled.1,
                    };
                    let gone = |&raw: &u32| self.leaves_none(raw, &empty, &disabled);
                    if settled.1.is_none() && self.list(items).iter().all(gone) {
                        empty.push(at as u32);
                    }
                }
                Kind::Block { stmts, tail, .. } => {
                    let settles = match tail {
                        Some(tail) => matches!(
                            self.node(tail).kind,
                            Kind::Attributed { .. } | Kind::Expansion { .. }
                        ),
                        None => stmts != ListId::EMPTY,
                    };
                    if settles {
                        blocks.push(at as u32);
                    }
                }
                _ => {}
            }
        }
        for at in blocks {
            let node = &self.nodes[at as usize];
            let Kind::Block {
                flavor,
                stmts,
                tail,
            } = node.kind
            else {
                unreachable!("a block");
            };
            let (stmts, tail) = self.settled_tail(stmts, tail, &empty, &disabled);
            self.nodes[at as usize].kind = Kind::Block {
                flavor,
                stmts,
                tail,
            };
        }
    }

    /// The statements and final expression that `stmts` and `tail` leave
    /// ([`Self::settle_tails`]). One found among `stmts` ends them in a
    /// list of its own: an installed output shares its list with the node
    /// it was parsed as.
    fn settled_tail(
        &mut self,
        stmts: ListId,
        tail: Option<NodeId>,
        empty: &[u32],
        disabled: &impl Fn(&Ast, NodeId) -> bool,
    ) -> (ListId, Option<NodeId>) {
        if tail.is_some_and(|t| !self.leaves_none(t.index(), empty, disabled)) {
            return (stmts, tail);
        }
        let items = self.list(stmts);
        let left = |&raw: &u32| !self.leaves_none(raw, empty, disabled);
        let Some(at) = items.iter().rposition(left) else {
            return (stmts, None);
        };
        let last = NodeId::from_index(items[at]);
        let mut inner = last;
        while let Kind::Attributed { owned, .. } = self.node(inner).kind {
            inner = owned;
        }
        let kept = items[..at].to_vec();
        match self.node(inner).kind {
            Kind::Statement { expr, semi: false } => {
                self.nodes[inner.index() as usize].kind = Kind::Group(expr);
            }
            Kind::Expansion { .. } => {}
            _ => return (stmts, None),
        }
        (self.push_list(&kept), Some(last))
    }

    /// Whether statement or tail `raw` leaves no statement: configuration
    /// disabled it, or it is one of the `empty` outputs.
    fn leaves_none(
        &self,
        raw: u32,
        empty: &[u32],
        disabled: &impl Fn(&Ast, NodeId) -> bool,
    ) -> bool {
        let mut at = NodeId::from_index(raw);
        loop {
            match self.node(at).kind {
                Kind::Attributed { .. } if disabled(self, at) => return true,
                Kind::Attributed { owned, .. } => at = owned,
                Kind::Statement { expr, semi: false } => at = expr,
                Kind::Statement { expr, .. } => return disabled(self, expr),
                Kind::Expansion { .. } => {
                    let at = at.index();
                    return empty.binary_search_by(|e| at.cmp(e)).is_ok();
                }
                _ => return false,
            }
        }
    }

    /// Once configuration is final, rewrites every parameter list that
    /// holds an attributed parameter in place: an enabled parameter keeps
    /// its bare node and a disabled one leaves the list, so later phases
    /// see only `Kind::Parameter` entries. A call argument list loses its
    /// disabled arguments only, an enabled one keeping its attributes
    /// (std's `add_to_ancillary_data(.., #[cfg(..)] libc::SCM_CREDENTIALS,
    /// ..)`). `active` is the configured owner of a node, `None` when
    /// disabled.
    pub fn settle_params(&mut self, active: impl Fn(&Ast, NodeId) -> Option<NodeId>) {
        let params = std::mem::take(&mut self.attributed_params)
            .into_iter()
            .map(|l| (l, true));
        let args = std::mem::take(&mut self.attributed_args)
            .into_iter()
            .map(|l| (l, false));
        let lists: Vec<(ListId, bool)> = params.chain(args).collect();
        let mut kept = Vec::new();
        for (list, unwrap) in lists {
            kept.clear();
            for &raw in self.list(list) {
                if let Some(node) = active(self, NodeId::from_index(raw)) {
                    kept.push(if unwrap { node.index() } else { raw });
                }
            }
            let at = list.0 as usize;
            self.lists[at] = kept.len() as u32;
            self.lists[at + 1..at + 1 + kept.len()].copy_from_slice(&kept);
        }
    }

    /// Whether inclusive range pattern `node` was written with the
    /// obsolete `...`.
    pub fn is_ellipsis_range(&self, node: NodeId) -> bool {
        self.ellipsis_ranges.binary_search(&node.index()).is_ok()
    }

    /// Whether parameter `node` is an anonymous trait parameter.
    pub fn is_anonymous_param(&self, node: NodeId) -> bool {
        self.anonymous_params.binary_search(&node.index()).is_ok()
    }

    /// Whether trait type `node` was written without `dyn`.
    pub fn is_bare_object(&self, node: NodeId) -> bool {
        self.bare_objects.binary_search(&node.index()).is_ok()
    }

    /// Whether the tree has an anonymous trait parameter.
    pub fn has_anonymous_params(&self) -> bool {
        !self.anonymous_params.is_empty()
    }

    /// The `...` range patterns from node `from` on.
    pub fn ellipsis_ranges_from(&self, from: u32) -> &[u32] {
        let at = self.ellipsis_ranges.partition_point(|&id| id < from);
        &self.ellipsis_ranges[at..]
    }

    /// The items that break their owner's definition rule from node `from`
    /// on.
    pub(crate) fn unfit_from(&self, from: u32) -> &[Unfit] {
        let at = self.unfit.partition_point(|unfit| unfit.node < from);
        &self.unfit[at..]
    }

    /// The offset of `...` range pattern `node`'s operator in `text`, the
    /// text its spans index: the first `...` between its bounds.
    pub fn ellipsis_offset(&self, text: &str, node: NodeId) -> u32 {
        let span = self.node(node).span;
        let Kind::PatternRange {
            start: Some(start), ..
        } = self.node(node).kind
        else {
            return span.lo;
        };
        let from = self.node(start).span.hi as usize;
        let to = (span.hi as usize).min(text.len());
        text.get(from..to)
            .and_then(|gap| gap.find("..."))
            .map_or(span.lo, |at| (from + at) as u32)
    }

    /// Whether macro node `node` is in type or pattern position.
    pub fn macro_pos(&self, node: NodeId) -> Option<MacroPos> {
        let at = self.macro_pos.partition_point(|&(id, _)| id < node.index());
        self.macro_pos
            .get(at)
            .filter(|&&(id, _)| id == node.index())
            .map(|&(_, pos)| pos)
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.index() as usize]
    }

    /// Node `id`, if there is one.
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.index() as usize)
    }

    /// Overwrites node `id` (an expanded invocation's slot takes its
    /// output's root).
    pub fn set_node(&mut self, id: NodeId, node: Node) {
        self.nodes[id.index() as usize] = node;
    }

    /// Appends a synthetic type parameter for each argument-position
    /// `impl Trait` node of `nodes` to function item `item`: a generic
    /// node spanning the `impl` type whose bounds are its bounds, added
    /// after the item's own parameters in `nodes` order. The item's
    /// parameter list is rebuilt once; [`Self::finish_impl_params`] sorts
    /// the pairs once every item has its parameters.
    pub fn add_impl_params(&mut self, item: ItemId, nodes: &[NodeId]) {
        let mut list = self.list(self.items[item.0 as usize].generics).to_vec();
        for &node in nodes {
            let Kind::TraitType {
                is_impl: true,
                bounds,
            } = self.node(node).kind
            else {
                unreachable!("an impl type");
            };
            let span = self.node(node).span;
            let generic = self.push_generic(GenericParam {
                kind: GenericKind::Type,
                name: span,
                ty: None,
                bounds,
                default: None,
            });
            let param = self.push(span, Kind::Generic(generic));
            list.push(param.index());
            self.impl_params.push((node.index(), param.index()));
            // Generic nodes are created in increasing order.
            self.impl_generics.push((param.index(), node.index()));
        }
        self.items[item.0 as usize].generics = self.push_list(&list);
    }

    /// Sorts the `(impl node, generic node)` pairs by the impl node.
    pub fn finish_impl_params(&mut self) {
        self.impl_params.sort_unstable();
    }

    /// Whether any argument-position `impl` type has a synthetic
    /// parameter.
    pub fn has_impl_params(&self) -> bool {
        !self.impl_generics.is_empty()
    }

    /// The synthetic generic node of argument-position `impl` type `node`.
    pub fn impl_param(&self, node: NodeId) -> Option<NodeId> {
        let at = self
            .impl_params
            .binary_search_by_key(&node.index(), |&(n, _)| n)
            .ok()?;
        Some(NodeId::from_index(self.impl_params[at].1))
    }

    /// Every `(impl node, synthetic generic node)` pair.
    pub fn impl_param_pairs(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.impl_params.iter().copied()
    }

    /// The argument-position `impl` type a synthetic generic node stands
    /// for ([`Ast::add_impl_params`]).
    pub fn impl_param_source(&self, generic: NodeId) -> Option<NodeId> {
        let at = self
            .impl_generics
            .binary_search_by_key(&generic.index(), |&(g, _)| g)
            .ok()?;
        Some(NodeId::from_index(self.impl_generics[at].1))
    }

    /// The number of attributed owners so far.
    pub fn owner_count(&self) -> usize {
        self.owners.len()
    }

    /// The first node of attributed owner `node`'s subtree: owners are
    /// recorded in construction order, so by ascending node ID.
    pub fn owner_start(&self, node: NodeId) -> Option<u32> {
        let at = self
            .owners
            .binary_search_by_key(&node.index(), |owner| owner.node.index())
            .ok()?;
        Some(self.owners[at].start)
    }

    /// Drops the token trees of macro invocations no later phase reads:
    /// all but `named`, which attributes still evaluate, and with
    /// `keep_macro_defs` those of the macro definitions, which library
    /// metadata spells.
    pub fn release_post_expand(
        &mut self,
        keep_macro_defs: bool,
        named: impl Iterator<Item = CaptureId>,
    ) {
        let mut kept: Vec<CaptureId> = named.collect();
        if keep_macro_defs {
            for item in &self.items {
                match item.kind {
                    ItemKind::MacroRules(body) => kept.push(body),
                    ItemKind::MacroDef { params, body } => {
                        kept.extend(params.into_iter().chain([body]))
                    }
                    _ => {}
                }
            }
        }
        if kept.is_empty() {
            self.captures = Vec::new();
            return;
        }
        let mut keep = vec![false; self.captures.len()];
        for id in kept {
            keep[id.0 as usize] = true;
        }
        for (capture, keep) in self.captures.iter_mut().zip(keep) {
            if !keep {
                capture.forest = Forest::empty();
            }
        }
    }

    pub fn root(&self) -> NodeId {
        self.root.expect("a parsed fragment has a root")
    }

    /// The node indices of a list.
    pub fn list(&self, list: ListId) -> &[u32] {
        let at = list.0 as usize;
        let len = self.lists[at] as usize;
        &self.lists[at + 1..at + 1 + len]
    }

    pub fn method(&self, id: MethodId) -> &MethodCall {
        &self.methods[id.0 as usize]
    }

    pub fn let_stmt(&self, id: LetId) -> &LetStmt {
        &self.lets[id.0 as usize]
    }

    /// Every `let` statement, in parse order.
    pub fn lets(&self) -> &[LetStmt] {
        &self.lets
    }

    pub fn literal(&self, id: LitId) -> &LitValue {
        &self.literals[id.0 as usize]
    }

    /// Whether some literal has a float suffix in `widths`.
    pub fn has_float_suffix(&self, widths: &[FloatTy]) -> bool {
        self.literals
            .iter()
            .any(|lit| matches!(lit, LitValue::Float { ty: Some(t), .. } if widths.contains(t)))
    }

    /// Whether the file has a C string literal (the source `CStr`).
    pub fn has_c_strings(&self) -> bool {
        self.literals
            .iter()
            .any(|lit| matches!(lit, LitValue::CStr(_)))
    }

    /// Whether some expression is a range.
    pub fn has_ranges(&self) -> bool {
        self.nodes
            .iter()
            .any(|n| matches!(n.kind, Kind::Range { .. }))
    }

    /// Whether some expression is a `for` loop.
    pub fn has_for_loops(&self) -> bool {
        self.nodes
            .iter()
            .any(|n| matches!(n.kind, Kind::For { .. }))
    }

    /// Whether some expression is a closure.
    pub fn has_closures(&self) -> bool {
        self.nodes
            .iter()
            .any(|n| matches!(n.kind, Kind::Closure { .. }))
    }

    /// Whether some expression is an `async` closure.
    pub fn has_async_closures(&self) -> bool {
        (self.nodes.iter()).any(|n| matches!(n.kind, Kind::Closure { is_async: true, .. }))
    }

    /// Whether the file writes an `async` function or closure, or an
    /// `async` or `gen` block.
    pub fn has_generated_blocks(&self) -> bool {
        self.has_async_closures()
            || (self.nodes.iter())
                .any(|n| matches!(n.kind, Kind::Block { flavor, .. } if flavor.is_coroutine()))
            || (self.items.iter())
                .any(|i| matches!(i.kind, ItemKind::Function(sig) if sig.is_async))
    }

    /// Whether some expression is a `?` operator.
    pub fn has_try_operators(&self) -> bool {
        self.nodes
            .iter()
            .any(|n| matches!(n.kind, Kind::Unary { op: UnOp::Try, .. }))
    }

    /// Whether some expression is a closed inclusive range `a..=b`.
    pub fn has_inclusive_ranges(&self) -> bool {
        self.nodes.iter().any(|n| {
            matches!(
                n.kind,
                Kind::Range {
                    start: Some(_),
                    end: Some(_),
                    inclusive: true
                }
            )
        })
    }

    pub fn captures(&self) -> &[Capture] {
        &self.captures
    }

    pub fn capture(&self, id: CaptureId) -> &Capture {
        &self.captures[id.0 as usize]
    }

    pub fn item(&self, id: ItemId) -> &Item {
        &self.items[id.0 as usize]
    }

    /// The `default` or `final` modifier of an item, if any.
    pub fn item_modifier(&self, id: ItemId) -> Option<ItemModifier> {
        self.item_modifiers
            .binary_search_by_key(&id.0, |modifier| modifier.item.0)
            .ok()
            .map(|at| self.item_modifiers[at])
    }

    pub fn generic(&self, id: GenericId) -> &GenericParam {
        &self.generics[id.0 as usize]
    }

    pub fn fn_type(&self, id: FnTypeId) -> &FnType {
        &self.fn_types[id.0 as usize]
    }

    pub fn field(&self, id: FieldId) -> &FieldDef {
        &self.fields[id.0 as usize]
    }

    pub fn variant(&self, id: VariantId) -> &VariantDef {
        &self.variants[id.0 as usize]
    }

    pub fn use_tree(&self, id: UseTreeId) -> &UseTree {
        &self.use_trees[id.0 as usize]
    }

    pub fn attr_captures(&self) -> &[AttrCapture] {
        &self.attr_captures
    }

    pub fn attr_forest(&self) -> &Forest {
        &self.attr_forest
    }

    /// The bytes of decoded literal text.
    pub fn text<'a>(&'a self, src: &'a str, text: Text) -> &'a [u8] {
        let range = text.start as usize..(text.start + text.len) as usize;
        if text.in_source {
            &src.as_bytes()[range]
        } else {
            &self.text[range]
        }
    }

    /// The bounds of half-open range expression `node` when both are
    /// integer literals as written (`1..3`, `0usize..4`; not grouped or
    /// computed): an array index within the length is a constant
    /// subslice (`sequence-equality/rest-metadata`).
    fn literal_range(&self, node: NodeId) -> Option<(u128, u128)> {
        let Kind::Range {
            inclusive: false,
            start: Some(start),
            end: Some(end),
        } = self.node(node).kind
        else {
            return None;
        };
        let bound = |at: NodeId| match self.node(at).kind {
            Kind::Literal(id) => match *self.literal(id) {
                LitValue::Int(int) => Some(int.magnitude),
                _ => None,
            },
            _ => None,
        };
        Some((bound(start)?, bound(end)?))
    }

    /// The elements before and after the subslice of an array of `len`
    /// that range expression `node` of literals lies within.
    pub fn constant_range(&self, node: NodeId, len: u64) -> Option<(u32, u32)> {
        let (lo, hi) = self.literal_range(node)?;
        let suffix = u128::from(len).checked_sub(hi)?;
        match lo <= hi {
            true => Some((u32::try_from(lo).ok()?, u32::try_from(suffix).ok()?)),
            false => None,
        }
    }

    /// The literal decoding view of a stored literal.
    pub fn literal_value<'a>(&'a self, src: &'a str, id: LitId) -> Literal<'a> {
        let utf8 =
            |text| std::str::from_utf8(self.text(src, text)).expect("decoded string text is UTF-8");
        match *self.literal(id) {
            LitValue::Int(int) => Literal::Int(int),
            LitValue::Float { decimal, ty } => Literal::Float(crate::literal::FloatLit {
                decimal: utf8(decimal),
                ty,
            }),
            LitValue::Bool(value) => Literal::Bool(value),
            LitValue::Char(c) => Literal::Char(c),
            LitValue::Byte(b) => Literal::Byte(b),
            LitValue::Str(text) => Literal::Str(utf8(text)),
            LitValue::ByteStr(text) => Literal::ByteStr(self.text(src, text)),
            LitValue::CStr(text) => Literal::CStr(self.text(src, text)),
        }
    }

    // ----- construction (parser only) ---------------------------------------

    fn push(&mut self, span: Span, kind: Kind) -> NodeId {
        let id = NodeId::new(self.nodes.len());
        self.nodes.push(Node { span, kind });
        id
    }

    /// Makes expression `expr` of block `block`'s statement `at` the
    /// block's tail, its statements ending before it (configuration's
    /// `retail_blocks`: the statements after it are disabled).
    pub fn retail_block(&mut self, block: NodeId, at: usize, expr: NodeId) {
        let Kind::Block { flavor, stmts, .. } = self.nodes[block.index() as usize].kind else {
            unreachable!("a block");
        };
        if stmts != ListId::EMPTY {
            self.lists[stmts.0 as usize] = at as u32;
        }
        self.nodes[block.index() as usize].kind = Kind::Block {
            flavor,
            stmts,
            tail: Some(expr),
        };
    }

    /// Keeps call `call`'s operands `keep`, a subsequence of them in
    /// order (a legacy const call's const operands leave it).
    pub fn keep_call_args(&mut self, call: NodeId, keep: &[u32]) {
        let Kind::Call { args, .. } = self.nodes[call.index() as usize].kind else {
            unreachable!("a call");
        };
        if args != ListId::EMPTY {
            let at = args.0 as usize;
            self.lists[at] = keep.len() as u32;
            self.lists[at + 1..at + 1 + keep.len()].copy_from_slice(keep);
        }
    }

    fn push_list(&mut self, items: &[u32]) -> ListId {
        if items.is_empty() {
            return ListId::EMPTY;
        }
        let at = ListId(u32::try_from(self.lists.len()).expect("list arena fits u32"));
        self.lists.push(items.len() as u32);
        self.lists.extend_from_slice(items);
        at
    }

    fn push_method(&mut self, method: MethodCall) -> MethodId {
        self.methods.push(method);
        MethodId(self.methods.len() as u32 - 1)
    }

    fn push_let(&mut self, stmt: LetStmt) -> LetId {
        self.lets.push(stmt);
        LetId(self.lets.len() as u32 - 1)
    }

    fn push_literal(&mut self, value: LitValue) -> LitId {
        self.literals.push(value);
        LitId(self.literals.len() as u32 - 1)
    }

    pub(crate) fn push_capture(&mut self, capture: Capture) -> CaptureId {
        self.captures.push(capture);
        CaptureId(self.captures.len() as u32 - 1)
    }

    fn push_item(&mut self, item: Item) -> ItemId {
        self.items.push(item);
        ItemId(self.items.len() as u32 - 1)
    }

    fn push_generic(&mut self, param: GenericParam) -> GenericId {
        self.generics.push(param);
        GenericId(self.generics.len() as u32 - 1)
    }

    fn push_fn_type(&mut self, ty: FnType) -> FnTypeId {
        self.fn_types.push(ty);
        FnTypeId(self.fn_types.len() as u32 - 1)
    }

    fn push_field(&mut self, field: FieldDef) -> FieldId {
        self.fields.push(field);
        FieldId(self.fields.len() as u32 - 1)
    }

    fn push_variant(&mut self, variant: VariantDef) -> VariantId {
        self.variants.push(variant);
        VariantId(self.variants.len() as u32 - 1)
    }

    fn push_use_tree(&mut self, tree: UseTree) -> UseTreeId {
        self.use_trees.push(tree);
        UseTreeId(self.use_trees.len() as u32 - 1)
    }

    /// Decodes a literal token through literal decoding and adds its
    /// value to the literal table.
    #[inline]
    fn decode_literal(
        &mut self,
        src: &str,
        token: crate::lexer::Token,
        scratch: &mut Vec<u8>,
    ) -> Result<LitId, crate::literal::LiteralError> {
        let value = match crate::literal::decode(src, token, scratch)? {
            Some(value) => value,
            None => unreachable!("is_literal admits only decodable tokens"),
        };
        let value = match value {
            Literal::Int(int) => LitValue::Int(int),
            Literal::Float(float) => LitValue::Float {
                decimal: self.store_text(src, float.decimal.as_bytes()),
                ty: float.ty,
            },
            Literal::Bool(value) => LitValue::Bool(value),
            Literal::Char(c) => LitValue::Char(c),
            Literal::Byte(b) => LitValue::Byte(b),
            Literal::Str(text) => LitValue::Str(self.store_text(src, text.as_bytes())),
            Literal::ByteStr(bytes) => LitValue::ByteStr(self.store_text(src, bytes)),
            Literal::CStr(bytes) => LitValue::CStr(self.store_text(src, bytes)),
        };
        Ok(self.push_literal(value))
    }

    /// Stores decoded literal bytes: a source range when `bytes` lies in
    /// `src`, otherwise a copy in the text arena.
    fn store_text(&mut self, src: &str, bytes: &[u8]) -> Text {
        let base = src.as_ptr() as usize;
        let at = bytes.as_ptr() as usize;
        if at >= base && at + bytes.len() <= base + src.len() {
            return Text {
                start: (at - base) as u32,
                len: bytes.len() as u32,
                in_source: true,
            };
        }
        let start = self.text.len() as u32;
        self.text.extend_from_slice(bytes);
        Text {
            start,
            len: bytes.len() as u32,
            in_source: false,
        }
    }
}

/// Parses one expression fragment of `src` (normalized source text). The
/// whole input must be the expression.
pub fn parse_expression(src: &str) -> Result<Ast, ParseError> {
    parser::Parser::new(src).expression_fragment()
}

/// Parses `src` (normalized source text) as a crate. Configuration is a
/// separate step ([`config::configure`]).
pub fn parse_crate(src: &str) -> Result<Ast, ParseError> {
    parse_crate_in(src, crate::edition::Edition::default())
}

/// [`parse_crate`] by the keyword and prefix rules of `edition`.
pub fn parse_crate_in(src: &str, edition: crate::edition::Edition) -> Result<Ast, ParseError> {
    parse_crate_with_docs(src, edition, false)
}

/// [`parse_crate_in`], optionally skipping doc-comment attribute captures.
pub fn parse_crate_with_docs(
    src: &str,
    edition: crate::edition::Edition,
    skip_docs: bool,
) -> Result<Ast, ParseError> {
    parse_crate_appended(src, src.len(), edition, skip_docs)
}

/// The crate of the inner attributes `src` starts with, which has no item:
/// what is asked of a crate before its items are read.
pub fn parse_crate_head(src: &str, edition: crate::edition::Edition) -> Result<Ast, ParseError> {
    let mut parser = parser::Parser::new_crate(src);
    parser.cursor.set_edition(edition);
    parser.crate_head()
}

/// [`parse_crate_with_docs`] of a source of `own` bytes to which items were
/// appended. The source is a crate by itself: an item or attribute it leaves
/// open is an error at its end, not one that the appended text completes.
pub fn parse_crate_appended(
    src: &str,
    own: usize,
    edition: crate::edition::Edition,
    skip_docs: bool,
) -> Result<Ast, ParseError> {
    let mut parser = parser::Parser::new_crate(&src[..own]);
    parser.cursor.set_edition(edition);
    parser.appended = (own < src.len()).then_some((src, edition));
    parser.skip_docs = skip_docs;
    if skip_docs {
        parser.has_cr = crate::source::find_byte(src.as_bytes(), 0, b'\r').is_some();
    }
    parser.crate_root()
}

#[cfg(test)]
mod crate_tests;
#[cfg(test)]
mod tests;
