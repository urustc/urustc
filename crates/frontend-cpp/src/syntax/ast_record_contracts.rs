//! Layout contracts for the parser's AST records.
//! Those records are also shared with source-only parser observers, so keep
//! each concrete implementation in the compiler crate that defines the types.

use super::ast_h::*;
use crate::compat::ast_node::{
    AstExact, AstMatch, AstNode, Atom, AtomRef, ExactPath, Extends, Root, VariantSlot, Variants,
    WithChildKinds,
};
use crate::compat::derived::{FamilySlot, KindTag};
use crate::compat::node::Must as _;
use crate::compat::node::{DerivedNode, HeadArms, HeadMembers, Node, TaggedHead};
use std::mem::offset_of;

// The tagged heads' arms, as data (`TaggedHead::ARMS`): each member is a
// test of `kind` (or `destructor_decltype`), and the first case whose members
// pass selects its arm, in the order of the C++ switch.

const NAME_KIND: usize = offset_of!(NameComponentHead, kind);

// match kind { Identifier | LiteralOperator => 0, Conversion => 1,
//   Destructor if destructor_decltype => 2, Destructor => 0, Decltype => 2 }
impl TaggedHead for NameComponentHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(
            NAME_KIND,
            NameComponentKind::Identifier.0,
        ))
        .atom(Atom::byte_equals(
            NAME_KIND,
            NameComponentKind::LiteralOperator.0,
        ))
        .atom(Atom::byte_equals(
            NAME_KIND,
            NameComponentKind::Conversion.0,
        ))
        .atom(Atom::byte_equals(
            NAME_KIND,
            NameComponentKind::Destructor.0,
        ))
        .atom(Atom::flag(offset_of!(
            NameComponentHead,
            destructor_decltype
        )))
        .atom(Atom::byte_equals(NAME_KIND, NameComponentKind::Decltype.0))
        .case(0, &[0])
        .case(0, &[1])
        .case(1, &[2])
        .case(2, &[3, 4])
        .case(0, &[3])
        .case(2, &[5]);

    #[inline(always)]
    fn arm_atom(&self, index: usize) -> Option<AtomRef<'_>> {
        match index {
            4 => Some(AtomRef::Flag(&self.destructor_decltype)),
            _ => Some(AtomRef::Byte(&self.kind.0)),
        }
    }
}

const SPEC_KIND: usize = offset_of!(DeclSpecHead, kind);

// match kind { Mode => 0, Name | Elaborated | ConstrainedAuto => 1,
//   Keyword | Decltype | Vector => 2, Class => 3, Enum => 4 }
impl TaggedHead for DeclSpecHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Mode.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Name.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Elaborated.0))
        .atom(Atom::byte_equals(
            SPEC_KIND,
            DeclSpecKind::ConstrainedAuto.0,
        ))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Keyword.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Decltype.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Vector.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Class.0))
        .atom(Atom::byte_equals(SPEC_KIND, DeclSpecKind::Enum.0))
        .case(0, &[0])
        .case(1, &[1])
        .case(1, &[2])
        .case(1, &[3])
        .case(2, &[4])
        .case(2, &[5])
        .case(2, &[6])
        .case(3, &[7])
        .case(4, &[8]);

    #[inline(always)]
    fn arm_atom(&self, _index: usize) -> Option<AtomRef<'_>> {
        Some(AtomRef::Byte(&self.kind.0))
    }
}

const ATTRIBUTE_KIND: usize = offset_of!(AttributeHead, kind);

// match kind { Mode => 0, Alignas => 1 }; reads `kind` only.
impl TaggedHead for AttributeHead {
    const ARMS: HeadArms = HeadArms::NONE
        .atom(Atom::byte_equals(ATTRIBUTE_KIND, AttributeKind::Mode.0))
        .atom(Atom::byte_equals(ATTRIBUTE_KIND, AttributeKind::Alignas.0))
        .case(0, &[0])
        .case(1, &[1]);

    #[inline(always)]
    fn arm_atom(&self, _index: usize) -> Option<AtomRef<'_>> {
        Some(AtomRef::Byte(&self.kind.0))
    }
}

#[cfg(test)]
mod tagged_head_tests {
    use super::*;
    use crate::compat::node::HeadArm;
    use crate::compat::zeroed::Zeroed;

    // The C++ switches, as the heads' `arm` functions spelled them before the
    // heads declared their arms: every kind byte selects the same arm.
    #[test]
    fn declared_arms_are_the_cxx_switches() {
        for kind in 0..=u8::MAX {
            for destructor_decltype in [false, true] {
                let mut head = NameComponentHead::ZEROED;
                head.kind = NameComponentKind(kind);
                head.destructor_decltype = destructor_decltype;
                let switch = match head.kind {
                    NameComponentKind::Identifier | NameComponentKind::LiteralOperator => 0,
                    NameComponentKind::Conversion => 1,
                    NameComponentKind::Destructor if head.destructor_decltype => 2,
                    NameComponentKind::Destructor => 0,
                    NameComponentKind::Decltype => 2,
                    _ => 255,
                };
                assert_eq!(
                    head.arm(),
                    switch,
                    "name component {kind} {destructor_decltype}"
                );
            }
            let mut head = DeclSpecHead::ZEROED;
            head.kind = DeclSpecKind(kind);
            let switch = match head.kind {
                DeclSpecKind::Mode => 0,
                DeclSpecKind::Name | DeclSpecKind::Elaborated | DeclSpecKind::ConstrainedAuto => 1,
                DeclSpecKind::Keyword | DeclSpecKind::Decltype | DeclSpecKind::Vector => 2,
                DeclSpecKind::Class => 3,
                DeclSpecKind::Enum => 4,
                _ => 255,
            };
            assert_eq!(head.arm(), switch, "decl specifier {kind}");
            let mut head = AttributeHead::ZEROED;
            head.kind = AttributeKind(kind);
            let switch = match head.kind {
                AttributeKind::Mode => 0,
                AttributeKind::Alignas => 1,
                _ => 255,
            };
            assert_eq!(head.arm(), switch, "attribute {kind}");
        }
    }
}

// Lane syntax-forms: the kind and location members ParserState::make_kind
// writes, by record type (the projection the parser's closures spelled out):
// each root's own members; a derived record has its root's, at offset zero.
// The bare roots (Stmt Break and Continue, Decl Empty) are the roots' exact
// kinds below.
impl HeadMembers for Expr {
    type Kind = ExprKind;
    const KIND: usize = std::mem::offset_of!(Expr, kind);
    const LOCATION: usize = std::mem::offset_of!(Expr, location);
}
impl HeadMembers for Stmt {
    type Kind = StmtKind;
    const KIND: usize = std::mem::offset_of!(Stmt, kind);
    const LOCATION: usize = std::mem::offset_of!(Stmt, location);
}
impl HeadMembers for Decl {
    type Kind = DeclKind;
    const KIND: usize = std::mem::offset_of!(Decl, kind);
    const LOCATION: usize = std::mem::offset_of!(Decl, location);
}
// FloatingLiteralExpr, ImaginaryLiteralExpr, BitIntLiteralExpr, and
// WideBitIntLiteralExpr get NodeHead through DerivedNode's base-at-zero proof,
// checked against their fields below.
const _: fn(&FloatingLiteralExpr) -> (&ExprKind, &u32) =
    |n| (&n.base_.base_.kind, &n.base_.base_.location);
const _: fn(&ImaginaryLiteralExpr) -> (&ExprKind, &u32) =
    |n| (&n.base_.base_.kind, &n.base_.base_.location);
const _: fn(&BitIntLiteralExpr) -> (&ExprKind, &u32) =
    |n| (&n.base_.base_.kind, &n.base_.base_.location);
const _: fn(&WideBitIntLiteralExpr) -> (&ExprKind, &u32) =
    |n| (&n.base_.base_.base_.kind, &n.base_.base_.base_.location);

// Declaration records (compat::ast_node). The table is the one the parser's
// make_kind pairs, the analyzer's builders and the syntax cloner's dispatch
// use (lanes/tools/kindtable.py checks it): UsingDeclaration and
// UsingDirective are UsingDecl, ConstrainedTemplate is ConstrainedTemplateDecl,
// which embeds a TemplateDecl first, BitField is BitFieldDecl, which embeds a
// SimpleDecl first, the others one to one; Empty is a bare Decl record.
macro_rules! family_slots {
    ($family:ty, $kinds:ident { $($kind:ident => $record:ty),* $(,)? }) => {$(
        impl FamilySlot<{ $kinds::$kind.0 }> for $family {
            type Record = $record;
        }
    )*};
}

// A record of base `$base` that is exactly the record of each tag in the
// first set and the base of the record of each tag in the second.
macro_rules! ast_node {
    ($record:ty: $base:ty = $family:ty, $kinds:ident { $($kind:ident),+ } $(+ { $($sub:ident),+ })?) => {
        impl AstNode for $record {
            type Level = Extends;
            type Base = $base;
            #[inline(always)]
            fn base(&self) -> &$base {
                &self.base_
            }
            const MATCH: AstMatch<$family, Self> = AstMatch::NONE
                $(.kind::<{ $kinds::$kind.0 }>())+
                $($(.kind_with_base::<{ $kinds::$sub.0 }>())+)?;
            const EXACT: AstExact<$family, Self> =
                AstExact::NONE $(.kind::<{ $kinds::$kind.0 }>())+;
        }
    };
}

family_slots!(Decls, DeclKind {
    Empty => Decl,
    Namespace => NamespaceDecl,
    NamespaceAlias => NamespaceAliasDecl,
    UsingDirective => UsingDecl,
    UsingDeclaration => UsingDecl,
    Alias => AliasDecl,
    ExplicitInstantiation => ExplicitInstantiationDecl,
    Template => TemplateDecl,
    Class => ClassDecl,
    Enum => EnumDecl,
    StaticAssert => StaticAssertDecl,
    SpecialMember => SpecialMemberDecl,
    Function => FunctionDecl,
    Simple => SimpleDecl,
    Linkage => LinkageDecl,
    BitField => BitFieldDecl,
    Access => AccessDecl,
    Asm => AsmDecl,
    DeductionGuide => DeductionGuideDecl,
    Concept => ConceptDecl,
    ConstrainedTemplate => ConstrainedTemplateDecl,
});

impl AstNode for Decl {
    type Level = Root;
    type Base = KindTag<Decls>;
    #[inline(always)]
    fn base(&self) -> &KindTag<Decls> {
        KindTag::from_ref(&self.kind.0)
    }
    const EXACT: AstExact<Decls, Self> = AstExact::NONE.kind::<{ DeclKind::Empty.0 }>();
}

ast_node!(AsmDecl: Decl = Decls, DeclKind { Asm });
ast_node!(NamespaceDecl: Decl = Decls, DeclKind { Namespace });
ast_node!(NamespaceAliasDecl: Decl = Decls, DeclKind { NamespaceAlias });
ast_node!(UsingDecl: Decl = Decls, DeclKind { UsingDeclaration, UsingDirective });
ast_node!(AliasDecl: Decl = Decls, DeclKind { Alias });
ast_node!(ExplicitInstantiationDecl: Decl = Decls, DeclKind { ExplicitInstantiation });
ast_node!(TemplateDecl: Decl = Decls, DeclKind { Template } + { ConstrainedTemplate });
ast_node!(ClassDecl: Decl = Decls, DeclKind { Class });
ast_node!(EnumDecl: Decl = Decls, DeclKind { Enum });
ast_node!(StaticAssertDecl: Decl = Decls, DeclKind { StaticAssert });
ast_node!(SimpleDecl: Decl = Decls, DeclKind { Simple } + { BitField });
ast_node!(FunctionDecl: Decl = Decls, DeclKind { Function });
ast_node!(SpecialMemberDecl: Decl = Decls, DeclKind { SpecialMember });
ast_node!(LinkageDecl: Decl = Decls, DeclKind { Linkage });
ast_node!(AccessDecl: Decl = Decls, DeclKind { Access });
ast_node!(ConceptDecl: Decl = Decls, DeclKind { Concept });
ast_node!(DeductionGuideDecl: Decl = Decls, DeclKind { DeductionGuide });
ast_node!(BitFieldDecl: SimpleDecl = Decls, DeclKind { BitField });
ast_node!(ConstrainedTemplateDecl: TemplateDecl = Decls, DeclKind { ConstrainedTemplate });

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.

// Expression records (compat::ast_node). The table is the one the parser's
// make_kind calls, the cloner's dispatch and the analyzer's node builders
// follow: a linked node whose kind is on the left was allocated as the
// record on the right, or as a record that extends it (the literal and
// selection records below, told apart by LiteralExpr's flags and
// SelectionExpr's form as the C++ tells them). A bare `Expr` that carries a
// kind, as the analyzer's stack-local probes do with `Id`, is not a linked
// node and never has a handle.
family_slots!(Exprs, ExprKind {
    Id => IdExpr,
    Literal => LiteralExpr,
    KeywordLiteral => KeywordLiteralExpr,
    LabelAddress => LabelAddressExpr,
    Paren => ParenExpr,
    Binary => BinaryExpr,
    Assign => BinaryExpr,
    Conditional => ConditionalExpr,
    Unary => UnaryExpr,
    Postfix => UnaryExpr,
    Call => CallExpr,
    FunctionalCast => FunctionalCastExpr,
    Subscript => SubscriptExpr,
    Member => MemberExpr,
    Cast => CastExpr,
    Sizeof => SizeofExpr,
    SizeofPack => SizeofPackExpr,
    TypeTrait => TypeTraitExpr,
    New => NewExpr,
    Delete => DeleteExpr,
    Lambda => LambdaExpr,
    BracedInit => BracedInitList,
    PackExpansion => PackExpansionExpr,
    Throw => ThrowExpr,
    Statement => StatementExpr,
    BuiltinTrait => BuiltinTraitExpr,
    Fold => FoldExpr,
    Selection => SelectionExpr,
    Requires => RequiresExpr,
    Concept => IdExpr,
    Coroutine => CoroutineExpr,
});

impl AstNode for Expr {
    type Level = Root;
    type Base = KindTag<Exprs>;
    #[inline(always)]
    fn base(&self) -> &KindTag<Exprs> {
        KindTag::from_ref(&self.kind.0)
    }
}

ast_node!(IdExpr: Expr = Exprs, ExprKind { Id, Concept });
ast_node!(KeywordLiteralExpr: Expr = Exprs, ExprKind { KeywordLiteral });
ast_node!(LabelAddressExpr: Expr = Exprs, ExprKind { LabelAddress });
ast_node!(BinaryExpr: Expr = Exprs, ExprKind { Binary, Assign });
ast_node!(ConditionalExpr: Expr = Exprs, ExprKind { Conditional });
ast_node!(UnaryExpr: Expr = Exprs, ExprKind { Unary, Postfix });
ast_node!(CallExpr: Expr = Exprs, ExprKind { Call });
ast_node!(FunctionalCastExpr: Expr = Exprs, ExprKind { FunctionalCast });
ast_node!(SubscriptExpr: Expr = Exprs, ExprKind { Subscript });
ast_node!(MemberExpr: Expr = Exprs, ExprKind { Member });
ast_node!(CastExpr: Expr = Exprs, ExprKind { Cast });
ast_node!(SizeofExpr: Expr = Exprs, ExprKind { Sizeof });
ast_node!(SizeofPackExpr: Expr = Exprs, ExprKind { SizeofPack });
ast_node!(TypeTraitExpr: Expr = Exprs, ExprKind { TypeTrait });
ast_node!(NewExpr: Expr = Exprs, ExprKind { New });
ast_node!(DeleteExpr: Expr = Exprs, ExprKind { Delete });
ast_node!(LambdaExpr: Expr = Exprs, ExprKind { Lambda });
ast_node!(BracedInitList: Expr = Exprs, ExprKind { BracedInit });
ast_node!(PackExpansionExpr: Expr = Exprs, ExprKind { PackExpansion });
ast_node!(ThrowExpr: Expr = Exprs, ExprKind { Throw });
ast_node!(StatementExpr: Expr = Exprs, ExprKind { Statement });
ast_node!(BuiltinTraitExpr: Expr = Exprs, ExprKind { BuiltinTrait });
ast_node!(FoldExpr: Expr = Exprs, ExprKind { Fold });
ast_node!(RequiresExpr: Expr = Exprs, ExprKind { Requires });
ast_node!(CoroutineExpr: Expr = Exprs, ExprKind { Coroutine });

impl WithChildKinds<Exprs> for ParenExpr {
    const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.kind::<{ ExprKind::Paren.0 }>();
    const EXACT: AstExact<Exprs, Self> = AstExact::NONE.kind::<{ ExprKind::Paren.0 }>();
}

// The literal records: LiteralExpr's flags, read as the C++ tests them
// (floating && !imaginary for a floating literal, the one flag for the
// others), tell them apart; BitIntLiteralExpr's width (> 64) the wide form.
const LITERAL_FLOATING: u8 = 1 << 0;
const LITERAL_IMAGINARY: u8 = 1 << 1;
const LITERAL_STRING: u8 = 1 << 2;
const LITERAL_BIT_INT: u8 = 1 << 3;
const LITERAL_FLAGS: u8 = LITERAL_FLOATING | LITERAL_IMAGINARY | LITERAL_STRING | LITERAL_BIT_INT;
const LITERAL_PLAIN_FORM: u8 = 0;
const LITERAL_FLOATING_FORM: u8 = 1;
const LITERAL_IMAGINARY_FORM: u8 = 2;
const LITERAL_STRING_FORM: u8 = 3;
const LITERAL_BIT_INT_FORM: u8 = 4;
const BIT_INT_NARROW_FORM: u8 = 0;
const BIT_INT_WIDE_FORM: u8 = 1;

impl AstNode for LiteralExpr {
    type Level = Extends;
    type Base = Expr;
    #[inline(always)]
    fn base(&self) -> &Expr {
        &self.base_
    }
    const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.kind::<{ ExprKind::Literal.0 }>();
    const EXACT: AstExact<Exprs, Self> =
        ExactPath::tag::<{ ExprKind::Literal.0 }>().plain::<LITERAL_PLAIN_FORM>();
    const VARIANTS: Option<Variants> = Some(
        Variants::NONE
            .atom(Atom::flag(offset_of!(LiteralExpr, floating)))
            .atom(Atom::flag(offset_of!(LiteralExpr, imaginary)))
            .atom(Atom::flag(offset_of!(LiteralExpr, has_string_value)))
            .atom(Atom::flag(offset_of!(LiteralExpr, bit_int)))
            .case(LITERAL_PLAIN_FORM, LITERAL_FLAGS, 0)
            .case(
                LITERAL_FLOATING_FORM,
                LITERAL_FLOATING | LITERAL_IMAGINARY,
                LITERAL_FLOATING,
            )
            .case(LITERAL_IMAGINARY_FORM, LITERAL_IMAGINARY, LITERAL_IMAGINARY)
            .case(LITERAL_STRING_FORM, LITERAL_STRING, LITERAL_STRING)
            .case(LITERAL_BIT_INT_FORM, LITERAL_BIT_INT, LITERAL_BIT_INT),
    );
    #[inline(always)]
    fn atom(&self, index: usize) -> Option<AtomRef<'_>> {
        match index {
            0 => Some(AtomRef::Flag(&self.floating)),
            1 => Some(AtomRef::Flag(&self.imaginary)),
            2 => Some(AtomRef::Flag(&self.has_string_value)),
            3 => Some(AtomRef::Flag(&self.bit_int)),
            _ => None,
        }
    }
}

macro_rules! variant_slots {
    ($base:ty { $($variant:expr => $record:ty),* $(,)? }) => {$(
        impl VariantSlot<{ $variant }> for $base {
            type Record = $record;
        }
    )*};
}

variant_slots!(LiteralExpr {
    LITERAL_PLAIN_FORM => LiteralExpr,
    LITERAL_FLOATING_FORM => FloatingLiteralExpr,
    LITERAL_IMAGINARY_FORM => ImaginaryLiteralExpr,
    LITERAL_STRING_FORM => StringLiteralExpr,
    LITERAL_BIT_INT_FORM => BitIntLiteralExpr,
});

macro_rules! variant_node {
    ($record:ty: $base:ty, $variant:expr) => {
        impl AstNode for $record {
            type Level = Extends;
            type Base = $base;
            #[inline(always)]
            fn base(&self) -> &$base {
                &self.base_
            }
            const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.variant::<{ $variant }>();
            const EXACT: AstExact<Exprs, Self> = ExactPath::tag::<{ ExprKind::Literal.0 }>()
                .variant::<{ $variant }>()
                .exact();
        }
    };
}

variant_node!(FloatingLiteralExpr: LiteralExpr, LITERAL_FLOATING_FORM);
variant_node!(ImaginaryLiteralExpr: LiteralExpr, LITERAL_IMAGINARY_FORM);
variant_node!(StringLiteralExpr: LiteralExpr, LITERAL_STRING_FORM);

impl AstNode for BitIntLiteralExpr {
    type Level = Extends;
    type Base = LiteralExpr;
    #[inline(always)]
    fn base(&self) -> &LiteralExpr {
        &self.base_
    }
    const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.variant::<LITERAL_BIT_INT_FORM>();
    const EXACT: AstExact<Exprs, Self> = ExactPath::tag::<{ ExprKind::Literal.0 }>()
        .variant::<LITERAL_BIT_INT_FORM>()
        .plain::<BIT_INT_NARROW_FORM>();
    const VARIANTS: Option<Variants> = Some(
        Variants::NONE
            .atom(Atom::byte_above(offset_of!(BitIntLiteralExpr, width), 64))
            .case(BIT_INT_NARROW_FORM, 1, 0)
            .case(BIT_INT_WIDE_FORM, 1, 1),
    );
    #[inline(always)]
    fn atom(&self, index: usize) -> Option<AtomRef<'_>> {
        match index {
            0 => Some(AtomRef::Byte(&self.width)),
            _ => None,
        }
    }
}

variant_slots!(BitIntLiteralExpr {
    BIT_INT_NARROW_FORM => BitIntLiteralExpr,
    BIT_INT_WIDE_FORM => WideBitIntLiteralExpr,
});

impl AstNode for WideBitIntLiteralExpr {
    type Level = Extends;
    type Base = BitIntLiteralExpr;
    #[inline(always)]
    fn base(&self) -> &BitIntLiteralExpr {
        &self.base_
    }
    const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.variant::<BIT_INT_WIDE_FORM>();
    const EXACT: AstExact<Exprs, Self> = ExactPath::tag::<{ ExprKind::Literal.0 }>()
        .variant::<LITERAL_BIT_INT_FORM>()
        .variant::<BIT_INT_WIDE_FORM>()
        .exact();
}

// The selection records: SelectionExpr's form tells them apart; a
// SelectionExpr is never allocated alone.
const SELECTION_GENERIC: u8 = 0;
const SELECTION_CHOOSE: u8 = 1;

impl AstNode for SelectionExpr {
    type Level = Extends;
    type Base = Expr;
    #[inline(always)]
    fn base(&self) -> &Expr {
        &self.base_
    }
    const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.kind::<{ ExprKind::Selection.0 }>();
    const VARIANTS: Option<Variants> = Some(
        Variants::NONE
            .atom(Atom::byte_equals(
                offset_of!(SelectionExpr, selection),
                SelectionKind::Generic.0,
            ))
            .atom(Atom::byte_equals(
                offset_of!(SelectionExpr, selection),
                SelectionKind::Choose.0,
            ))
            .case(SELECTION_GENERIC, 1 << 0, 1 << 0)
            .case(SELECTION_CHOOSE, 1 << 1, 1 << 1),
    );
    #[inline(always)]
    fn atom(&self, index: usize) -> Option<AtomRef<'_>> {
        match index {
            0 | 1 => Some(AtomRef::Byte(&self.selection.0)),
            _ => None,
        }
    }
}

variant_slots!(SelectionExpr {
    SELECTION_GENERIC => GenericExpr,
    SELECTION_CHOOSE => ChooseExpr,
});

macro_rules! selection_node {
    ($record:ty, $variant:expr) => {
        impl AstNode for $record {
            type Level = Extends;
            type Base = SelectionExpr;
            #[inline(always)]
            fn base(&self) -> &SelectionExpr {
                &self.base_
            }
            const MATCH: AstMatch<Exprs, Self> = AstMatch::NONE.variant::<{ $variant }>();
            const EXACT: AstExact<Exprs, Self> = ExactPath::tag::<{ ExprKind::Selection.0 }>()
                .variant::<{ $variant }>()
                .exact();
        }
    };
}

selection_node!(GenericExpr, SELECTION_GENERIC);
selection_node!(ChooseExpr, SELECTION_CHOOSE);

// Statement records (compat::ast_node). The table is the one the parser's
// make_kind pairs, the analyzer's builders and the syntax cloner's dispatch
// use (lanes/tools/kindtable.py checks it): Switch and While are
// ConditionalLoopStmt, Labeled and Default LabeledStmt, Return and Throw
// ValueStmt, the others one to one; Break and Continue are bare Stmt records.
family_slots!(Stmts, StmtKind {
    Compound => CompoundStmt,
    Expression => ExpressionStmt,
    Declaration => DeclarationStmt,
    If => IfStmt,
    Switch => ConditionalLoopStmt,
    While => ConditionalLoopStmt,
    Do => DoStmt,
    For => ForStmt,
    RangeFor => RangeForStmt,
    Case => CaseStmt,
    Default => LabeledStmt,
    Labeled => LabeledStmt,
    Break => Stmt,
    Continue => Stmt,
    Goto => GotoStmt,
    Return => ValueStmt,
    Throw => ValueStmt,
    Try => TryStmt,
    Ambiguous => AmbiguousStmt,
    Asm => AsmStmt,
});

impl AstNode for Stmt {
    type Level = Root;
    type Base = KindTag<Stmts>;
    #[inline(always)]
    fn base(&self) -> &KindTag<Stmts> {
        KindTag::from_ref(&self.kind.0)
    }
    const EXACT: AstExact<Stmts, Self> = AstExact::NONE
        .kind::<{ StmtKind::Break.0 }>()
        .kind::<{ StmtKind::Continue.0 }>();
}

ast_node!(CompoundStmt: Stmt = Stmts, StmtKind { Compound });
ast_node!(ExpressionStmt: Stmt = Stmts, StmtKind { Expression });
ast_node!(DeclarationStmt: Stmt = Stmts, StmtKind { Declaration });
ast_node!(IfStmt: Stmt = Stmts, StmtKind { If });
ast_node!(ConditionalLoopStmt: Stmt = Stmts, StmtKind { Switch, While });
ast_node!(DoStmt: Stmt = Stmts, StmtKind { Do });
ast_node!(ForStmt: Stmt = Stmts, StmtKind { For });
ast_node!(RangeForStmt: Stmt = Stmts, StmtKind { RangeFor });
ast_node!(CaseStmt: Stmt = Stmts, StmtKind { Case });
ast_node!(LabeledStmt: Stmt = Stmts, StmtKind { Labeled, Default });
ast_node!(GotoStmt: Stmt = Stmts, StmtKind { Goto });
ast_node!(ValueStmt: Stmt = Stmts, StmtKind { Return, Throw });
ast_node!(TryStmt: Stmt = Stmts, StmtKind { Try });
ast_node!(AmbiguousStmt: Stmt = Stmts, StmtKind { Ambiguous });
ast_node!(AsmStmt: Stmt = Stmts, StmtKind { Asm });

impl AmbiguousStmt {
    /// The linked statement at an index of the published reading prefix.
    pub fn reading_at(this: Node<'_, Self>, index: usize) -> Node<'_, Stmt> {
        this.get().prefix.reading(index)
    }

    pub fn reading(this: Node<'_, Self>) -> Node<'_, Stmt> {
        Self::reading_at(this, this.chosen.get() as usize)
    }
}

// Stationary SyntaxUnit owner boundary. The grammar and exception policies
// remain in their mapped files. Only publication and projections of the
// self-referential parser/preprocessor members are admitted here.
use super::arena_h::Arena;
use super::internal_error_h::InternalError;
use super::macro_expander_h::ExpansionFailure;
use super::parse_token_stream_h::{ParseTokenStream, PragmaHistory, PragmaLog};
use super::parser_h::ParserOwner as Parser;
use super::post_tokenizer_h::ParserPostTokenizer;
use super::preprocessor_h::{Preprocessor, PreprocessorCore, PreprocessorOptions};
use super::syntax_unit_h::{SyntaxUnit, SyntaxUnitFailure};
use crate::compat::byte_string::ByteString;
use std::ffi::CStr;
use std::marker::PhantomData;

impl<'a, 'env: 'a, 'tu> SyntaxUnit<'a, 'env, 'tu> {
    pub(super) fn connect(&mut self, options: &PreprocessorOptions, pragmas: &'env PragmaLog) {
        let core = self.preprocessor_;
        let post = self.parser_.tokens_mut().input_mut();
        post.defer_imaginary_values();
        post.set_source_positions(
            core.positions(),
            options.iso_c_before_c99(),
            options.diagnose_pre_c23_binary_literals(),
        );
        self.parser_.set_source_positions(core.positions());
        self.parser_
            .tokens_mut()
            .observe_pack(Some(core.pack_state()));
        core.observe_visibility_pragma(pragmas);
    }

    pub(super) fn connect_c(
        &mut self,
        options: &PreprocessorOptions,
        pragmas: &'env PragmaLog,
    ) -> Result<(), SyntaxUnitFailure> {
        let core = self.preprocessor_;
        let post = self.parser_.tokens_mut().input_mut();
        post.set_c23(options.c_edition >= super::source_language_h::CEdition::C23);
        post.set_short_wchar(options.short_wchar);
        core.observe_c_float_pragma(pragmas);
        self.parser_
            .set_c_contract_default(options.c_contract_by_default);
        crate::compat::cpp_try!(self.parser_.set_c_edition(options.c_edition, |name| {
            core.identifiers().intern_bytes(name)
        }));
        Ok(())
    }

    pub(super) fn connect_prelude(&mut self) {
        let core = self.preprocessor_;
        self.parser_
            .tokens_mut()
            .set_prelude(core.builtin_begin(), core.builtin_end());
    }
}

/// Read-only reporting. Its private constructor certifies the period
/// between parser demands, during which the position ranges cannot move.
pub(super) struct SyntaxReport<'s, 'env, 'tu> {
    pub(super) preprocessor: &'env PreprocessorCore<'env, 'tu>,
    _borrow: PhantomData<&'s PreprocessorCore<'env, 'tu>>,
}

impl SyntaxReport<'_, '_, '_> {
    pub(super) fn describe(
        &self,
        location: u32,
        message: &CStr,
    ) -> Result<ByteString, SyntaxUnitFailure> {
        Ok(self.preprocessor.describe_location(location, message)?)
    }
}

pub(super) struct SyntaxParseParts<'s, 'a, 'env, 'tu> {
    pub(super) parser: &'s Parser<'a, ExpansionFailure>,
    pub(super) report: SyntaxReport<'s, 'env, 'tu>,
    pub(super) error: &'s mut ByteString,
    pub(super) tree: &'s Option<RefNode<'a, TranslationUnit>>,
}

/// Sealed proof of a successfully parsed, immutable [`TranslationUnit`]
/// owned by a live stationary [`SyntaxUnit`].
#[derive(Clone, Copy)]
pub struct ParsedTree<'s>(RefNode<'s, TranslationUnit>);

impl<'s> ParsedTree<'s> {
    #[inline(always)]
    pub fn as_ptr(self) -> *const TranslationUnit {
        self.0.as_ptr().cast_const()
    }

    #[inline(always)]
    pub fn as_node(self) -> RefNode<'s, TranslationUnit> {
        self.0
    }
}

impl<'a, 'env, 'tu> SyntaxUnit<'a, 'env, 'tu> {
    pub fn with_unit<R, E: From<SyntaxUnitFailure>>(
        options: &PreprocessorOptions,
        path: &ByteString,
        run: impl for<'s, 'e, 't> FnOnce(&mut SyntaxUnit<'s, 'e, 't>) -> Result<R, E>,
    ) -> Result<R, E> {
        Self::with_unit_syntax_only(options, path, false, run)
    }

    /// Borrow the parsed translation unit after a successful parse.
    pub fn parsed_tree(&self) -> ParsedTree<'_> {
        ParsedTree(self.tree_.must())
    }

    pub fn describe(&self, location: u32, message: &CStr) -> Result<ByteString, SyntaxUnitFailure> {
        Ok(self.preprocessor_.describe_location(location, message)?)
    }

    /// Stack locals follow the C++ member order and drop in reverse on
    /// ordinary return, error and unwind. The core outlives all these loans.
    #[inline(never)]
    pub fn with_unit_syntax_only<R, E: From<SyntaxUnitFailure>>(
        options: &PreprocessorOptions,
        path: &ByteString,
        syntax_only: bool,
        run: impl for<'s, 'e, 't> FnOnce(&mut SyntaxUnit<'s, 'e, 't>) -> Result<R, E>,
    ) -> Result<R, E> {
        let pragmas = PragmaLog::default();
        Preprocessor::with_preprocessor_owned(
            options,
            path,
            None,
            |err| E::from(SyntaxUnitFailure::from(err)),
            &pragmas,
            |mut preprocessor, pragmas| {
                let (cursor, core) = preprocessor.split();
                let mut post = ParserPostTokenizer::for_parser(
                    cursor,
                    core.identifiers(),
                    options.literals,
                    options.target,
                    options.gnu_c(),
                    options.cxx_edition,
                );
                let mut spellings = super::arena_h::MonotonicArenaStorage::new();
                let mut arena = Arena::new();
                let mut scope_arena = Arena::new();
                let c_source = options.language == super::source_language_h::SourceLanguage::C;
                let mut tokens =
                    ParseTokenStream::new(&mut post, spellings.monotonic(), c_source, pragmas);
                let _history = PragmaHistory(pragmas);
                let parser = Parser::new(
                    &mut tokens,
                    core.identifiers(),
                    (&mut arena, &mut scope_arena),
                    crate::parser_state_h::ParserOptions {
                        hosted: options.hosted,
                        cxx14: options.cxx_edition >= 14,
                        cxx17: options.cxx_edition >= 17,
                        c_source,
                        lexical_hints: syntax_only,
                        cxx20: options.cxx_edition >= 20,
                    },
                )
                .map_err(|err| E::from(SyntaxUnitFailure::from(err)))?;
                let mut unit = SyntaxUnit {
                    parser_: parser,
                    tree_: None,
                    error_: ByteString::new(),
                    preprocessor_: core,
                };
                unit.configure(pragmas, options).map_err(E::from)?;
                run(&mut unit)
            },
        )
    }

    #[inline(never)]
    pub fn parse(
        &mut self,
        parse_translation_unit: &mut impl FnMut(
            &mut Parser<'a, ExpansionFailure>,
        ) -> Result<
            Option<RefNode<'a, TranslationUnit>>,
            SyntaxUnitFailure,
        >,
    ) -> Result<bool, SyntaxUnitFailure> {
        let translated = parse_translation_unit(&mut self.parser_).map(|tree| {
            self.tree_ = tree;
        });
        Self::complete_parse(
            SyntaxParseParts {
                parser: &self.parser_,
                report: SyntaxReport {
                    preprocessor: self.preprocessor_,
                    _borrow: PhantomData,
                },
                error: &mut self.error_,
                tree: &self.tree_,
            },
            translated,
        )
    }

    #[inline(never)]
    pub fn locate(&self, error: &InternalError) -> Result<InternalError, SyntaxUnitFailure> {
        Self::locate_report(error, |location, message| self.describe(location, message))
    }
}

#[cfg(test)]
mod unit_setup_tests {
    use super::{ByteString, PreprocessorOptions, SyntaxUnit};
    use crate::compat::node::Must as _;

    /// Builds a C++ and a C unit (both `connect*` paths and the prelude),
    /// fires both pragma observers, and parses, so the setup's loans and
    /// observer handles are exercised before and during token pulls.
    #[test]
    fn unit_setup_wires_and_parses() {
        let directory = std::env::temp_dir();
        for (name, c) in [("cxx.cpp", false), ("c.c", true)] {
            let path_text =
                directory.join(format!("cppgm-unit-setup-{}-{name}", std::process::id()));
            std::fs::write(
                &path_text,
                b"#pragma pack(push, 4)\n#pragma GCC visibility push(hidden)\n#pragma STDC FP_CONTRACT ON\nstruct S { int a; };\n#pragma pack(pop)\nint x = 1;\n",
            )
            .must();
            let mut options = PreprocessorOptions::new();
            if c {
                options.language = super::super::source_language_h::SourceLanguage::C;
            }
            let path = ByteString::from_bytes(path_text.to_str().must().as_bytes()).must();
            let parsed = SyntaxUnit::with_unit_syntax_only(&options, &path, true, |unit| {
                crate::parser_entry::ParseUnit::bind(crate::parser_bindings::parse_unit).parse(unit)
            });
            std::fs::remove_file(&path_text).must();
            assert!(parsed.must(), "{name} parses");
        }
    }
}
