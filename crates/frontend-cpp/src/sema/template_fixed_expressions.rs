//! Translation of dev/src/sema/template_fixed_expressions.cpp.
//! Literal/sizeof facts feed the original bounded expression walk, built-in
//! operator validation and nondependent call viability checks.
#![forbid(unsafe_code)]
use super::analysis_records_h::QualifiedNameFrame;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message, NameTypeUse};
use super::ast_expressions_h::*;
use super::ast_names_h::{Name, NameComponentKind, TemplateArgument};
use super::ast_types_h::TypeId;
use super::conversions_h::{IsArithmetic, Operand};
use super::expression_facts_h::{ConversionDraft, ValueCategory, kNullLiteral};
use super::function_records_h::{BuiltinFunction, FunctionEntity};
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuBuiltin;
use super::integral_arithmetic_cpp::IsIntegralType;
use super::lookup_h::{LookupFilter, LookupResult};
use super::number_literal_cpp::ClassifyNumberForTarget;
use super::number_literal_h::{NumberDialect, NumberLiteralKind};
use super::semantic_graph_h::{Binding, BindingKind, Scope};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::text_literal_cpp::EvaluateCharacterLiteralForEdition;
use super::text_literal_h::{CharacterDialect, EncodingPrefix, SplitTextLiteral, TextLiteralParts};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_link::Link;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode, SpellingLink};

#[derive(Clone, Copy)]
pub(super) struct FixedFacts<'a> {
    pub(super) r#type: Option<&'a Type>,
    pub(super) category: ValueCategory,
    pub(super) null_constant: bool,
    pub(super) constant: bool,
}

fn WithoutParens<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn Unknown<'a>() -> FixedFacts<'a> {
    FixedFacts {
        r#type: None,
        category: ValueCategory::PRValue,
        null_constant: false,
        constant: false,
    }
}

fn Value<'a>(r#type: Option<&'a Type>, constant: bool) -> FixedFacts<'a> {
    FixedFacts {
        r#type,
        category: ValueCategory::PRValue,
        null_constant: false,
        constant,
    }
}

fn Plain(facts: &FixedFacts<'_>) -> bool {
    let Some(ty) = facts.r#type else {
        return false;
    };
    let kind = ty.unqualified_type().kind;
    kind == TypeKind::Fundamental || kind == TypeKind::Pointer || kind == TypeKind::Array
}

fn IsVoidType(r#type: &Type) -> bool {
    let r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::Void
}

fn IsNullptrType(r#type: &Type) -> bool {
    let r#type = r#type.unqualified_type();
    r#type.kind == TypeKind::Fundamental && r#type.fundamental == FundamentalType::NullptrT
}

fn WithoutAssociations(r#type: &Type, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    let r#type = r#type.unqualified_type();
    match r#type.kind {
        TypeKind::Fundamental => true,
        TypeKind::Pointer | TypeKind::Array => match r#type.pointee().or(r#type.array_element()) {
            Some(element) => WithoutAssociations(element, depth.wrapping_add(1)),
            None => false,
        },
        _ => false,
    }
}

fn Opaque(kind: ExprKind) -> bool {
    matches!(
        kind,
        ExprKind::Concept
            | ExprKind::Requires
            | ExprKind::Id
            | ExprKind::SizeofPack
            | ExprKind::TypeTrait
            | ExprKind::New
            | ExprKind::Delete
            | ExprKind::Lambda
            | ExprKind::Statement
            | ExprKind::BuiltinTrait
            | ExprKind::Fold
    )
}

fn FixedLiteral<'a>(
    spelling: &SpellingLink,
    types: &TypeTable<'a>,
    cxx_edition: u8,
) -> Result<FixedFacts<'a>, AnalyzerFailure> {
    let text = spelling.bytes();
    let length = spelling.length();
    let mut parts = TextLiteralParts {
        prefix: EncodingPrefix::None,
        raw: false,
        quote: 0,
        body_begin: 0,
        body_end: 0,
        suffix_begin: 0,
    };
    if SplitTextLiteral(text, length, &mut parts) {
        if parts.quote != b'\'' as i8 {
            return Ok(Unknown());
        }
        let character = EvaluateCharacterLiteralForEdition(
            text,
            length,
            CharacterDialect::Gnu,
            true,
            cxx_edition,
            false,
        );
        if !character.valid || character.suffix_begin != length {
            return Ok(Unknown());
        }
        let mut out = Value(types.fundamental_ref(character.r#type), true);
        out.null_constant = character.code_point == 0;
        return Ok(out);
    }
    let number = crate::compat::cpp_try!(ClassifyNumberForTarget(
        text,
        length,
        NumberDialect::Gnu,
        types.target(),
    ));
    let mut out = Unknown();
    if number.kind == NumberLiteralKind::Integer {
        out = Value(types.fundamental_ref(number.r#type), true);
        out.null_constant = number.integer == 0;
    } else if number.kind == NumberLiteralKind::Floating {
        out = Value(types.fundamental_ref(number.r#type), true);
    }
    Ok(out)
}

fn Seeded(mut e: Node<'_, Expr>, mut depth: u32) -> bool {
    loop {
        if depth > 200 {
            return true;
        }
        match e.kind {
            ExprKind::Literal | ExprKind::KeywordLiteral | ExprKind::Sizeof => return true,
            ExprKind::Paren => e = e.cast::<ParenExpr>().get().inner.get(),
            ExprKind::Unary | ExprKind::Postfix => {
                let Some(operand) = e.cast::<UnaryExpr>().get().operand.get() else {
                    return false;
                };
                e = operand;
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>().get();
                if let Some(left) = binary.left.get()
                    && Seeded(left, depth.wrapping_add(1))
                {
                    return true;
                }
                let Some(right) = binary.right.get() else {
                    return false;
                };
                e = right;
            }
            ExprKind::Subscript => {
                let subscript = e.cast::<SubscriptExpr>().get();
                if let Some(base) = subscript.base.get()
                    && Seeded(base, depth.wrapping_add(1))
                {
                    return true;
                }
                let Some(index) = subscript.index.get() else {
                    return false;
                };
                e = index;
            }
            ExprKind::Member => {
                let Some(base) = e.cast::<MemberExpr>().get().base.node() else {
                    return false;
                };
                e = base;
            }
            ExprKind::Cast => {
                let Some(operand) = e.cast::<CastExpr>().get().operand.get() else {
                    return false;
                };
                e = operand;
            }
            ExprKind::PackExpansion => {
                let Some(pattern) = e.cast::<PackExpansionExpr>().get().pattern.get() else {
                    return false;
                };
                e = pattern;
            }
            ExprKind::Throw => {
                let Some(operand) = e.cast::<ThrowExpr>().get().operand.get() else {
                    return false;
                };
                e = operand;
            }
            ExprKind::Conditional => {
                let conditional = e.cast::<ConditionalExpr>().get();
                if conditional
                    .condition
                    .get()
                    .is_some_and(|c| Seeded(c, depth.wrapping_add(1)))
                    || conditional
                        .then_expr
                        .get()
                        .is_some_and(|t| Seeded(t, depth.wrapping_add(1)))
                {
                    return true;
                }
                let Some(else_expr) = conditional.else_expr.get() else {
                    return false;
                };
                e = else_expr;
            }
            ExprKind::Call => {
                let call = e.cast::<CallExpr>().get();
                for arg in call.arguments.as_slice() {
                    if let Some(arg) = arg.get()
                        && Seeded(arg, depth.wrapping_add(1))
                    {
                        return true;
                    }
                }
                let Some(callee) = call.callee.node() else {
                    return false;
                };
                e = callee;
            }
            ExprKind::FunctionalCast => {
                let cast = e.cast::<FunctionalCastExpr>().get();
                if let Some(braced) = cast.braced.get()
                    && Seeded(braced.upcast(), depth.wrapping_add(1))
                {
                    return true;
                }
                for arg in cast.arguments.as_slice() {
                    if let Some(arg) = arg.get()
                        && Seeded(arg, depth.wrapping_add(1))
                    {
                        return true;
                    }
                }
                return false;
            }
            ExprKind::BracedInit => {
                let list = e.cast::<BracedInitList>().get();
                for elem in list.elements.as_slice() {
                    if let Some(elem) = elem.get()
                        && Seeded(elem, depth.wrapping_add(1))
                    {
                        return true;
                    }
                }
                return false;
            }
            _ => return false,
        }
        depth = depth.wrapping_add(1);
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn validate_fixed_expression(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(());
        };
        if !Seeded(expr, 0) {
            return Ok(());
        }
        let mut facts = Unknown();
        self.fixed_expression(Some(expr), scope.as_ref(), 0, &mut facts)
    }

    fn fixed_decayed(&self, facts: &FixedFacts<'a>) -> Result<&'a Type, AnalyzerFailure> {
        let r#type = facts.r#type.must();
        if r#type.kind == TypeKind::Array {
            return Ok(crate::compat::cpp_try!(
                self.types_.pointer(r#type.element_type().must())
            ));
        }
        if r#type.kind == TypeKind::Function {
            return Ok(crate::compat::cpp_try!(self.types_.pointer(r#type)));
        }
        Ok(r#type.unqualified_type())
    }

    pub(super) fn fixed_expression(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: &'a Scope,
        depth: u32,
        out: &mut FixedFacts<'a>,
    ) -> Result<(), AnalyzerFailure> {
        *out = Unknown();
        let Some(expr) = expr else {
            return Ok(());
        };
        if depth > 200 || Opaque(expr.kind) {
            return Ok(());
        }
        let e = WithoutParens(expr);
        let mut first = Unknown();
        let mut second = Unknown();
        match e.kind {
            ExprKind::Literal => {
                let lit = e.cast::<LiteralExpr>();
                *out = if let Some(floating) = lit.downcast::<FloatingLiteralExpr>() {
                    Value(self.types_.fundamental_ref(floating.r#type), true)
                } else {
                    crate::compat::cpp_try!(FixedLiteral(
                        &lit.get().spelling,
                        self.types_,
                        self.cxx_edition_.get(),
                    ))
                };
            }
            ExprKind::KeywordLiteral => {
                let keyword = e.cast::<KeywordLiteralExpr>().keyword;
                if keyword == TokenKind::KW_TRUE || keyword == TokenKind::KW_FALSE {
                    *out = Value(self.types_.fundamental_ref(FundamentalType::Bool), true);
                    out.null_constant = keyword == TokenKind::KW_FALSE;
                } else if keyword == TokenKind::KW_NULLPTR {
                    *out = Value(self.types_.fundamental_ref(FundamentalType::NullptrT), true);
                    out.null_constant = true;
                }
            }
            ExprKind::Sizeof => {
                let size = e.cast::<SizeofExpr>().get();
                if let Some(operand) = size.operand.get() {
                    crate::compat::cpp_try!(self.fixed_expression(
                        Some(operand),
                        scope,
                        depth.wrapping_add(1),
                        &mut first,
                    ));
                }
                *out = Value(
                    self.types_
                        .fundamental_ref(FundamentalType::UnsignedLongInt),
                    true,
                );
            }
            ExprKind::Unary | ExprKind::Postfix => {
                crate::compat::cpp_try!(self.fixed_expression(
                    e.cast::<UnaryExpr>().get().operand.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_operator(e, &first, &second, out));
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>().get();
                crate::compat::cpp_try!(self.fixed_expression(
                    binary.left.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_expression(
                    binary.right.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut second,
                ));
                crate::compat::cpp_try!(self.fixed_operator(e, &first, &second, out));
            }
            ExprKind::Subscript => {
                let subscript = e.cast::<SubscriptExpr>().get();
                crate::compat::cpp_try!(self.fixed_expression(
                    subscript.base.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_expression(
                    subscript.index.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut second,
                ));
                crate::compat::cpp_try!(self.fixed_operator(e, &first, &second, out));
            }
            ExprKind::Member => {
                crate::compat::cpp_try!(self.fixed_expression(
                    e.cast::<MemberExpr>().get().base.node(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_operator(e, &first, &second, out));
            }
            ExprKind::Call => {
                crate::compat::cpp_try!(self.fixed_call(e.cast::<CallExpr>(), scope, depth, out));
            }
            ExprKind::Conditional => {
                let conditional = e.cast::<ConditionalExpr>().get();
                crate::compat::cpp_try!(self.fixed_expression(
                    conditional.condition.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_expression(
                    conditional.then_expr.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
                crate::compat::cpp_try!(self.fixed_expression(
                    conditional.else_expr.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
            }
            ExprKind::Cast => crate::compat::cpp_try!(self.fixed_expression(
                e.cast::<CastExpr>().get().operand.get(),
                scope,
                depth.wrapping_add(1),
                &mut first,
            )),
            ExprKind::FunctionalCast => {
                let cast = e.cast::<FunctionalCastExpr>().get();
                if let Some(braced) = cast.braced.get() {
                    crate::compat::cpp_try!(self.fixed_expression(
                        Some(braced.upcast()),
                        scope,
                        depth.wrapping_add(1),
                        &mut first,
                    ));
                }
                for arg in cast.arguments.as_slice() {
                    crate::compat::cpp_try!(self.fixed_expression(
                        arg.get(),
                        scope,
                        depth.wrapping_add(1),
                        &mut first,
                    ));
                }
            }
            ExprKind::BracedInit => {
                let list = e.cast::<BracedInitList>().get();
                for elem in list.elements.as_slice() {
                    crate::compat::cpp_try!(self.fixed_expression(
                        elem.get(),
                        scope,
                        depth.wrapping_add(1),
                        &mut first,
                    ));
                }
            }
            ExprKind::PackExpansion => {
                crate::compat::cpp_try!(self.fixed_expression(
                    e.cast::<PackExpansionExpr>().get().pattern.get(),
                    scope,
                    depth.wrapping_add(1),
                    &mut first,
                ));
            }
            ExprKind::Throw => {
                if let Some(operand) = e.cast::<ThrowExpr>().get().operand.get() {
                    crate::compat::cpp_try!(self.fixed_expression(
                        Some(operand),
                        scope,
                        depth.wrapping_add(1),
                        &mut first,
                    ));
                }
            }
            _ => (),
        }
        Ok(())
    }

    pub(super) fn fixed_operator(
        &self,
        expr: Node<'a, Expr>,
        left: &FixedFacts<'a>,
        right: &FixedFacts<'a>,
        out: &mut FixedFacts<'a>,
    ) -> Result<(), AnalyzerFailure> {
        *out = Unknown();
        if let Some(member) = expr.downcast::<MemberExpr>() {
            if !Plain(left)
                || member.member.get().must().last_component().kind == NameComponentKind::Destructor
            {
                return Ok(());
            }
            if member.op == TokenKind::OP_ARROW {
                let pointer = crate::compat::cpp_try!(self.fixed_decayed(left));
                if pointer.kind == TypeKind::Pointer
                    && pointer.element_type().must().unqualified_type().kind
                        != TypeKind::Fundamental
                    && pointer.element_type().must().unqualified_type().kind != TypeKind::Pointer
                {
                    return Ok(());
                }
            }
            return Err(Self::error(
                self,
                expr.location,
                Message::new(
                    c"member access to an object of non-class type in a template definition",
                ),
            ));
        }
        let right = if matches!(expr.kind, ExprKind::Unary | ExprKind::Postfix) {
            None
        } else {
            Some(right)
        };
        let binary = right.is_some() && expr.kind != ExprKind::Subscript;
        let op = if expr.kind == ExprKind::Subscript {
            TokenKind::OP_LSQUARE
        } else if binary {
            expr.cast::<BinaryExpr>().op
        } else {
            expr.cast::<UnaryExpr>().op
        };
        if op == TokenKind::OP_COMMA {
            *out = *right.must();
            out.null_constant =
                out.r#type.is_some_and(IsIntegralType) && out.category == ValueCategory::PRValue;
            out.constant = out.constant && left.constant;
            return Ok(());
        }
        if expr.kind == ExprKind::Assign {
            if !Plain(left) {
                return Ok(());
            }
            let left_type = left.r#type.must();
            if left_type.kind != TypeKind::Array
                && (left.category != ValueCategory::LValue || (left_type.cv & kConst) != 0)
            {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(
                        c"assignment to a value that is not a modifiable lvalue in a template definition",
                    ),
                ));
            }
            *out = *left;
            out.null_constant = false;
            out.constant = false;
            return Ok(());
        }
        if !Plain(left) || right.is_some_and(|right| !Plain(right)) {
            return Ok(());
        }
        let constant = left.constant && right.is_none_or(|right| right.constant);
        let lt = crate::compat::cpp_try!(self.fixed_decayed(left));
        let Some(right) = right else {
            let mut failure: Option<Message> = None;
            match op {
                TokenKind::OP_STAR => {
                    if lt.kind != TypeKind::Pointer {
                        failure = Some(Message::new(
                            c"indirection through an operand that is not a pointer in a template definition",
                        ));
                    } else {
                        *out = FixedFacts {
                            r#type: lt.element_type(),
                            category: ValueCategory::LValue,
                            null_constant: false,
                            constant: false,
                        };
                    }
                }
                TokenKind::OP_AMP => {
                    if left.category != ValueCategory::LValue {
                        failure = Some(Message::new(
                            c"the address of a value that is not an lvalue in a template definition",
                        ));
                    } else {
                        *out = Value(
                            Some(crate::compat::cpp_try!(
                                self.types_.pointer(left.r#type.must())
                            )),
                            false,
                        );
                    }
                }
                TokenKind::OP_INC | TokenKind::OP_DEC => {
                    let left_type = left.r#type.must();
                    if left.category != ValueCategory::LValue
                        || (left_type.cv & kConst) != 0
                        || left_type.kind == TypeKind::Array
                        || (!IsArithmetic(lt) && lt.kind != TypeKind::Pointer)
                    {
                        failure = Some(Message::new(
                            c"increment of an operand that is not a modifiable arithmetic or pointer lvalue in a template definition",
                        ));
                    } else if expr.kind == ExprKind::Postfix {
                        *out = Value(Some(lt), false);
                    } else {
                        *out = FixedFacts {
                            r#type: left.r#type,
                            category: ValueCategory::LValue,
                            null_constant: false,
                            constant: false,
                        };
                    }
                }
                TokenKind::OP_LNOT => {
                    if IsVoidType(lt) {
                        failure = Some(Message::new(
                            c"logical negation of a void operand in a template definition",
                        ));
                    } else {
                        *out = Value(self.types_.fundamental_ref(FundamentalType::Bool), constant);
                    }
                }
                TokenKind::OP_PLUS | TokenKind::OP_MINUS | TokenKind::OP_COMPL => {
                    if op == TokenKind::OP_PLUS && lt.kind == TypeKind::Pointer {
                        *out = Value(Some(lt), false);
                    } else if if op == TokenKind::OP_COMPL {
                        !IsIntegralType(lt)
                    } else {
                        !IsArithmetic(lt)
                    } {
                        failure = Some(Message::new(
                            c"an operand of a unary arithmetic operator that it does not take in a template definition",
                        ));
                    } else {
                        *out = Value(Some(self.promoted(lt)), constant);
                    }
                }
                _ => (),
            }
            if let Some(failure) = failure {
                return Err(Self::error(self, expr.location, failure));
            }
            out.null_constant = out.constant && out.r#type.is_some_and(IsIntegralType);
            return Ok(());
        };
        let rt = crate::compat::cpp_try!(self.fixed_decayed(right));
        if op == TokenKind::OP_LSQUARE {
            let pointer = if lt.kind == TypeKind::Pointer { lt } else { rt };
            let index = if lt.kind == TypeKind::Pointer { rt } else { lt };
            if pointer.kind != TypeKind::Pointer || !IsIntegralType(index) {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(
                        c"subscript operands that are not a pointer and an integer in a template definition",
                    ),
                ));
            }
            *out = FixedFacts {
                r#type: pointer.element_type(),
                category: ValueCategory::LValue,
                null_constant: false,
                constant: false,
            };
            return Ok(());
        }
        let pointers = lt.kind == TypeKind::Pointer || rt.kind == TypeKind::Pointer;
        let l_null = left.null_constant || IsNullptrType(lt);
        let r_null = right.null_constant || IsNullptrType(rt);
        let mut valid = !IsVoidType(lt) && !IsVoidType(rt);
        let mut result: Option<&'a Type> = None;
        match op {
            TokenKind::OP_STAR | TokenKind::OP_DIV => {
                valid = valid && IsArithmetic(lt) && IsArithmetic(rt);
                result = if valid {
                    Some(crate::compat::cpp_try!(self.usual_arithmetic(lt, rt)))
                } else {
                    None
                };
            }
            TokenKind::OP_MOD | TokenKind::OP_AMP | TokenKind::OP_BOR | TokenKind::OP_XOR => {
                valid = valid && IsIntegralType(lt) && IsIntegralType(rt);
                result = if valid {
                    Some(crate::compat::cpp_try!(self.usual_arithmetic(lt, rt)))
                } else {
                    None
                };
            }
            TokenKind::OP_LSHIFT | TokenKind::OP_RSHIFT => {
                valid = valid && IsIntegralType(lt) && IsIntegralType(rt);
                result = if valid { Some(self.promoted(lt)) } else { None };
            }
            TokenKind::OP_PLUS => {
                if IsArithmetic(lt) && IsArithmetic(rt) {
                    result = Some(crate::compat::cpp_try!(self.usual_arithmetic(lt, rt)));
                } else if lt.kind == TypeKind::Pointer && IsIntegralType(rt) {
                    result = Some(lt);
                } else if rt.kind == TypeKind::Pointer && IsIntegralType(lt) {
                    result = Some(rt);
                } else {
                    valid = false;
                }
            }
            TokenKind::OP_MINUS => {
                if IsArithmetic(lt) && IsArithmetic(rt) {
                    result = Some(crate::compat::cpp_try!(self.usual_arithmetic(lt, rt)));
                } else if lt.kind == TypeKind::Pointer && IsIntegralType(rt) {
                    result = Some(lt);
                } else if lt.kind == TypeKind::Pointer && rt.kind == TypeKind::Pointer {
                    result = self.types_.fundamental_ref(FundamentalType::LongInt);
                } else {
                    valid = false;
                }
            }
            TokenKind::OP_LT
            | TokenKind::OP_GT
            | TokenKind::OP_LE
            | TokenKind::OP_GE
            | TokenKind::OP_EQ
            | TokenKind::OP_NE => {
                if !(IsArithmetic(lt) && IsArithmetic(rt))
                    && !((pointers || IsNullptrType(lt) || IsNullptrType(rt))
                        && (lt.kind == TypeKind::Pointer || l_null)
                        && (rt.kind == TypeKind::Pointer || r_null))
                {
                    valid = false;
                }
                result = self.types_.fundamental_ref(FundamentalType::Bool);
            }
            TokenKind::OP_LAND | TokenKind::OP_LOR => {
                result = self.types_.fundamental_ref(FundamentalType::Bool);
            }
            _ => return Ok(()),
        }
        if !valid {
            return Err(Self::error(
                self,
                expr.location,
                Message::new(
                    c"operands a built-in binary operator does not take in a template definition",
                ),
            ));
        }
        let arithmetic = result.is_some() && !pointers;
        *out = Value(result, constant && arithmetic);
        out.null_constant = out.constant && result.is_some_and(IsIntegralType);
        Ok(())
    }

    pub(super) fn fixed_call(
        &self,
        call: Node<'a, CallExpr>,
        scope: &'a Scope,
        depth: u32,
        out: &mut FixedFacts<'a>,
    ) -> Result<(), AnalyzerFailure> {
        *out = Unknown();
        const kMaximum: usize = 16;
        let mut arguments = [Unknown(); kMaximum];
        let call_ref = call.get();
        let call_args = call_ref.arguments.as_slice();
        let mut known = call_args.len() <= kMaximum;
        let mut constant = false;
        for (i, arg_slot) in call_args.iter().enumerate() {
            let mut argument = Unknown();
            crate::compat::cpp_try!(self.fixed_expression(
                arg_slot.get(),
                scope,
                depth.wrapping_add(1),
                &mut argument,
            ));
            if i < kMaximum {
                arguments[i] = argument;
            }
            known = known
                && Plain(&argument)
                && argument.r#type.is_some_and(|ty| WithoutAssociations(ty, 0));
            constant = constant || argument.constant;
        }
        known = known && constant;
        let callee = call_ref.callee.node().must();
        if callee.kind != ExprKind::Id {
            let mut callee_facts = Unknown();
            crate::compat::cpp_try!(self.fixed_expression(
                Some(callee),
                scope,
                depth.wrapping_add(1),
                &mut callee_facts,
            ));
            return Ok(());
        }
        let id = callee.cast::<IdExpr>();
        if !known {
            return Ok(());
        }
        let name = id.get().name.get().must();
        if name.qualified()
            || name.last_component().kind != NameComponentKind::Identifier
            || name.last_component().has_arguments
        {
            return Ok(());
        }
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            scope,
            name.get().last_component().identifier().must(),
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found.binding else {
            return Ok(());
        };
        if found.ambiguous || binding.kind != BindingKind::Function || found.functions.is_none() {
            return Ok(());
        }
        let mut viable = 0u32;
        let mut result: Option<&'a Type> = None;
        let mut functions = found.functions.map(ArenaNode::as_ref);
        while let Some(node) = functions {
            let binding = node.binding.get().must();
            let Some(function) = binding
                .entity
                .handle()
                .and_then(|entity| entity.downcast::<FunctionEntity>())
            else {
                return Ok(());
            };
            let r#type = function.get().base.r#type.get().map(Type::canonical_type);
            if function.templated.get()
                || function.member.get()
                || function.builtin.get() != BuiltinFunction::None
                || function.gnu_builtin.get() != GnuBuiltin::None
                || r#type.is_none_or(|ty| ty.kind != TypeKind::Function || self.dependent_type(ty))
            {
                return Ok(());
            }
            let r#type = r#type.must();
            if call_args.len() > r#type.param_count() as usize && !r#type.variadic {
                functions = node.next.get();
                continue;
            }
            let mut accepted = true;
            let param_list = r#type.param_list();
            for (j, &parameter) in param_list.iter().enumerate() {
                if !accepted {
                    break;
                }
                if j >= call_args.len() {
                    accepted = function
                        .default_arguments_slice()
                        .is_some_and(|defaults| !defaults[j].is_null());
                    continue;
                }
                let object = if parameter.is_reference() {
                    parameter.element_type().must()
                } else {
                    parameter
                };
                if object.unqualified_type().kind != TypeKind::Fundamental
                    && object.unqualified_type().kind != TypeKind::Pointer
                {
                    continue;
                }
                let mut conversion = ConversionDraft::zeroed();
                let argument = &arguments[j];
                let operand = Operand {
                    r#type: argument.r#type,
                    category: argument.category,
                    flags: if argument.null_constant {
                        kNullLiteral as u16
                    } else {
                        0
                    },
                };
                accepted = crate::compat::cpp_try!(self.conversions().implicit(
                    &operand,
                    parameter,
                    false,
                    &mut conversion,
                ));
            }
            if !accepted {
                functions = node.next.get();
                continue;
            }
            viable = viable.wrapping_add(1);
            result = r#type.element_type();
            functions = node.next.get();
        }
        if viable == 0 {
            return Err(Self::error(
                self,
                call_ref.base_.location,
                Message::new(
                    c"no function the nondependent call can call in a template definition",
                ),
            ));
        }
        if viable != 1 {
            return Ok(());
        }
        let result_type = result.must();
        if result_type.is_reference() {
            *out = FixedFacts {
                r#type: result_type.element_type(),
                category: if result_type.kind == TypeKind::LValueReference
                    || result_type.element_type().must().kind == TypeKind::Function
                {
                    ValueCategory::LValue
                } else {
                    ValueCategory::XValue
                },
                null_constant: false,
                constant: false,
            };
        } else {
            *out = Value(Some(result_type), false);
        }
        Ok(())
    }
}

// The key builder owns the transient names and word vectors. This loan
// admits the same stationary analyzer and scope once for the cold walker,
// which otherwise works with linked syntax and checked scope projections.
pub(super) struct Dependence<'g, 'a> {
    analyzer: &'g Analyzer<'a>,
    scope: ArenaNode<'a, Scope>,
}

impl<'g, 'a> Dependence<'g, 'a> {
    pub(super) fn analyzer(&self) -> &'g Analyzer<'a> {
        self.analyzer
    }

    pub(super) fn scope(&self) -> Option<&'g Scope> {
        Some(self.scope.as_ref())
    }

    pub(super) fn instantiation_dependent(
        &self,
        operand: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        Ok(self
            .analyzer
            .instantiation_dependent(Some(operand), self.scope.as_ref(), false)?)
    }

    pub(super) fn type_id_dependent(
        &self,
        id: RefNode<'a, TypeId>,
    ) -> Result<bool, AnalyzerFailure> {
        let ty = self.analyzer.type_id(id.get(), self.scope)?;
        Ok(ty.is_none_or(|ty| self.analyzer.dependent_type(ty)))
    }

    pub(super) fn functional_type_dependent(
        &self,
        cast: Node<'a, FunctionalCastExpr>,
    ) -> Result<bool, AnalyzerFailure> {
        let a = self.analyzer;
        if !a.cxx17_.get()
            || a.deduction_template(cast.get().r#type.as_slice(), self.scope)?
                .is_none()
        {
            let ty = a.specifiers_type(&cast.get().r#type, self.scope)?;
            return Ok(ty.is_none_or(|ty| a.dependent_type(ty)));
        }
        Ok(false)
    }

    pub(super) fn is_fixed_expression(
        &self,
        operand: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        let a = self.analyzer;
        let _qualified = QualifiedNameFrame::new(&a.qualified_names_);
        let base = a.decltype_words_.len();
        let sizeof_pack = a.keyed_sizeof_pack_.get();
        let callee_lookup = a.keyed_callee_lookup_.get();
        let callee = a.keyed_callee_.get();
        let (keyed, _named) = a.named_parameters_.with_frame_out(0u64, || {
            a.placeholder_words(
                operand,
                self.scope,
                Some(self.scope.as_ref()),
                false,
                None,
                None,
            )
        });
        let keyed = crate::compat::cpp_try!(keyed);
        let fixed = keyed && (a.decltype_words_.at_u64(base) & 1) == 0;
        a.decltype_words_.truncate(base);
        a.keyed_sizeof_pack_.set(sizeof_pack);
        a.keyed_callee_lookup_.set(callee_lookup);
        a.keyed_callee_.set(callee);
        // Keep the qualified-name frame through the final dependence query.
        Ok(fixed && !crate::compat::cpp_try!(self.type_dependent(Some(operand))))
    }

    pub(super) fn unqualified(
        &self,
        name: RefNode<'a, Name>,
    ) -> Result<DependenceLookup<'g, 'a>, AnalyzerFailure> {
        let last = name.get().last_component();
        assert!(last.kind == NameComponentKind::Identifier);
        let result = self.analyzer.names_.unqualified(
            self.scope.as_ref(),
            last.identifier().must(),
            LookupFilter::Ordinary,
        )?;
        Ok(DependenceLookup {
            analyzer: self.analyzer,
            result,
        })
    }

    pub(super) fn prefix(
        &self,
        name: RefNode<'a, Name>,
    ) -> Result<Option<DependencePrefix<'g, 'a>>, AnalyzerFailure> {
        let prefix = self
            .analyzer
            .name_prefix_of(name.get(), self.scope, false)?;
        if self.analyzer.failed() || prefix.dependent.is_some() {
            return Ok(None);
        }
        let Some(scope) = prefix.scope else {
            return Ok(None);
        };
        Ok(Some(DependencePrefix {
            analyzer: self.analyzer,
            scope: scope.get(),
        }))
    }

    pub(super) fn fixed_argument(
        &self,
        argument: &'a TemplateArgument,
    ) -> Result<bool, AnalyzerFailure> {
        if argument.r#type.is_null() || argument.pack {
            return Ok(false);
        }
        let a = self.analyzer;
        let mut expansion = false;
        let name = Analyzer::PlainTemplateName(argument, &mut expansion);
        if expansion {
            return Ok(false);
        }
        let ty = if let Some(name) = name {
            a.named_type(name.get(), self.scope, NameTypeUse::TemplateArgument)?
        } else {
            a.type_id(argument.r#type.get().must().get(), self.scope)?
        };
        Ok(!a.failed() && ty.is_some_and(|ty| !a.dependent_type(ty)))
    }

    pub(super) fn determine_fixed_type(&self, node: Node<'a, Expr>) -> Result<(), AnalyzerFailure> {
        self.analyzer.decltype_type(Some(node), Some(self.scope))?;
        Ok(())
    }
}

pub(super) struct DependencePrefix<'g, 'a> {
    analyzer: &'g Analyzer<'a>,
    scope: &'a Scope,
}

impl<'g, 'a> DependencePrefix<'g, 'a> {
    pub(super) fn scope(&self) -> &'g Scope {
        self.scope
    }

    pub(super) fn qualified(
        self,
        name: RefNode<'a, Name>,
    ) -> Result<DependenceLookup<'g, 'a>, AnalyzerFailure> {
        let last = name.get().last_component();
        assert!(last.kind == NameComponentKind::Identifier);
        let result = self.analyzer.names_.qualified(
            self.scope,
            last.identifier().must(),
            LookupFilter::Ordinary,
        )?;
        Ok(DependenceLookup {
            analyzer: self.analyzer,
            result,
        })
    }
}

pub(super) struct DependenceLookup<'g, 'a> {
    analyzer: &'g Analyzer<'a>,
    result: LookupResult<'a>,
}

impl<'g, 'a> DependenceLookup<'g, 'a> {
    pub(super) fn found(&self) -> bool {
        self.result.found()
    }

    pub(super) fn ambiguous(&self) -> bool {
        self.result.ambiguous
    }

    pub(super) fn binding(&self) -> Option<&'g Binding> {
        self.result.binding.map(ArenaNode::as_ref)
    }

    fn linked_type_dependent(&self, ty: &Link<Type>) -> bool {
        self.analyzer.dependent_type(ty.get().must())
    }

    pub(super) fn entity_type_dependent(&self) -> bool {
        let binding = self.binding().must();
        let entity = binding.entity.get().must();
        self.linked_type_dependent(&entity.r#type)
    }

    pub(super) fn parameter_type_dependent(&self) -> bool {
        self.linked_type_dependent(&self.binding().must().r#type)
    }

    pub(super) fn function_type_dependent(&self, call: bool) -> bool {
        let mut node = self.result.functions.map(ArenaNode::as_ref);
        while let Some(current) = node {
            let function = current
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if (!call || !function.templated.get())
                && self.linked_type_dependent(&function.base.r#type)
            {
                return true;
            }
            node = current.next.get();
        }
        self.result.functions.is_none() && self.entity_type_dependent()
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn TemplatedClassScope(scope: Option<&Scope>) -> bool {
        super::template_dependence_cpp::templated_class_scope(scope)
    }

    #[inline(never)]
    pub(super) fn type_dependent(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        Dependence {
            analyzer: self,
            scope,
        }
        .type_dependent(expr)
    }

    #[inline(never)]
    pub(super) fn is_fixed_expression(
        &self,
        operand: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        Dependence {
            analyzer: self,
            scope,
        }
        .is_fixed_expression(operand.must())
    }

    #[inline(never)]
    pub(super) fn check_fixed_operands(
        &self,
        operand: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
        level: u32,
    ) -> Result<(), AnalyzerFailure> {
        if level > 64 {
            return Ok(());
        }
        Dependence {
            analyzer: self,
            scope,
        }
        .check_fixed_operands(operand.must(), level)
    }
}
