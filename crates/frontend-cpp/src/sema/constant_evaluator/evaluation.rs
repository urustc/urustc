//! Translation of dev/src/sema/constant_evaluator.cpp.
//! Integral expression traversal, first failure, skipped operand typing and
//! persistent variable-value publication and all original Analyzer entry points.
//! Expression typing/interpreter/template collaborators keep separate mappings.
#![forbid(unsafe_code)]

use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, BuiltinTraitExpr, CastExpr, ConditionalExpr, Expr, ExprKind,
    FunctionalCastExpr, IdExpr, KeywordLiteralExpr, LiteralExpr, MemberExpr, ParenExpr,
    SelectionExpr, SizeofExpr, SizeofPackExpr, SubscriptExpr, TypeTraitExpr, UnaryExpr,
};
use super::ast_types_h::{Initializer, InitializerKind, TypeId};
use super::binding_records_h::BindingEntity;
use super::constant_evaluator_h::{ConstantEvaluator, ScopeArg};
use super::constant_interpreter_h::ConstantInterpreter;
use super::constant_values_h::{
    ConstValue, ConstValueDraft, IntegerValue, ValueKind, WideBits, kValueZeroed,
};
use super::conversions_h::{IsIntegralOrUnscopedEnum, MemberClassOf};
use super::declaration_records_h::DeferredBody;
use super::entity_records_h::{
    ClassEntity, ConstantState, Entity, EntityKind, EnumeratorEntity, VariableEntity,
};
use super::expression_facts_h::{
    ExprFacts, ValueCategory, kDirectCall, kFolded, kIntrinsic, kReferenceCast,
    kRuntimeTypeEvaluation, kUserLiteral, kValueDependentUse, kWideFolded,
};
use super::function_records_h::{BuiltinFunction, FunctionEntity};
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_cpp::{
    constant_holds_bits, constant_is_representable, join_wide_bits, wide_constant_fits,
};
use super::integral_arithmetic_h::{
    CommonType, ConvertIntegral, IntegralCompare, IntegralKind, IntegralKindOf, IntegralOperation,
    IntegralShift, IsIntegralType, IsScopedEnumeration, IsWideIntegral, PromotedType,
};
use super::lookup_h::LookupFilter;
use super::number_literal_h::{ClassifyNumberForTarget, NumberDialect, NumberLiteralKind};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Access, Constant, ConstantCell, Type, TypeKind, kConst, kVolatile};
use super::string_literals_cpp::ReadLinkedStringCodeUnits;
use super::string_literals_h::CCharacterType;
use super::template_dependence_cpp::templated_class_scope;
use super::template_records_h::IsDependentMember;
use super::text_literal_h::{
    CharacterDialect, EncodingPrefix, EvaluateCharacterLiteralForEdition, SplitTextLiteral,
    TextLiteralParts,
};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use crate::compat::arena_h::{ArenaNode, InArena};
use crate::compat::derived::GraphRef;
use crate::compat::long_double::LongDouble;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::vector;
use std::ptr;

/// Shared zero-overhead read view over both stored arena [`ConstValue`] and
/// draft scratch [`ConstValueDraft`] so `HeldAsConstant` and `WideOf` accept
/// either form without copying.
pub trait ConstValueView {
    fn const_high_bits(&self) -> u64;
    fn const_type(&self) -> Option<&Type>;
    fn const_bits(&self) -> u64;
}

impl ConstValueView for ConstValue {
    #[inline(always)]
    fn const_high_bits(&self) -> u64 {
        self.high_bits()
    }

    #[inline(always)]
    fn const_type(&self) -> Option<&Type> {
        self.r#type()
    }

    #[inline(always)]
    fn const_bits(&self) -> u64 {
        self.bits()
    }
}

impl ConstValueView for ConstValueDraft<'_> {
    #[inline(always)]
    fn const_high_bits(&self) -> u64 {
        self.high_bits()
    }

    #[inline(always)]
    fn const_type(&self) -> Option<&Type> {
        self.r#type()
    }

    #[inline(always)]
    fn const_bits(&self) -> u64 {
        self.bits()
    }
}

pub fn HeldAsWideConstant(value: &Constant<'_>, to: IntegralKind) -> bool {
    wide_constant_fits(|| value.bits, to, || IsSignedConstant(value))
}

pub fn IsSignedConstant(value: &Constant<'_>) -> bool {
    super::integral_arithmetic_cpp::IsSignedType(value.r#type)
}

pub fn Representable(value: &Constant<'_>, to: IntegralKind) -> bool {
    let from_signed = IsSignedConstant(value);
    constant_is_representable(|| value.bits, from_signed, to)
}

pub fn HeldAsConstant<V: ConstValueView + ?Sized>(value: &V) -> bool {
    constant_holds_bits(
        value.const_high_bits(),
        value.const_type(),
        value.const_bits(),
    )
}

pub fn WideOf<V: ConstValueView + ?Sized>(value: &V) -> WideBits {
    join_wide_bits(value.const_high_bits(), value.const_bits())
}

fn KindOf(r#type: &Type) -> IntegralKind {
    let mut kind = IntegralKind::new(32, true, false, false);
    IntegralKindOf(r#type, &mut kind);
    kind
}

fn promoted_type_ref<'a>(types: &'a TypeTable<'a>, ty: &'a Type) -> &'a Type {
    let result = PromotedType(types, ty);
    let unq = ty.unqualified_type();
    if ptr::eq(result, unq) {
        return unq;
    }
    if let Some(entity) = unq.enum_entity()
        && let Some(underlying) = entity.underlying.get()
        && ptr::eq(result, underlying)
    {
        return underlying;
    }
    for f in [FundamentalType::Int, FundamentalType::UnsignedInt] {
        if let Some(cand) = types.fundamental_ref(f)
            && ptr::eq(result, cand)
        {
            return cand;
        }
    }
    unreachable!("PromotedType returned unexpected type")
}

fn common_type_ref<'a>(types: &'a TypeTable<'a>, a: &'a Type, b: &'a Type) -> &'a Type {
    let result = CommonType(types, a, b);
    if ptr::eq(result, a) {
        return a;
    }
    if ptr::eq(result, b) {
        return b;
    }
    for f in [
        FundamentalType::UnsignedInt,
        FundamentalType::UnsignedLongInt,
        FundamentalType::UnsignedLongLongInt,
        FundamentalType::UnsignedInt128,
    ] {
        if let Some(cand) = types.fundamental_ref(f)
            && ptr::eq(result, cand)
        {
            return cand;
        }
    }
    if a.kind == TypeKind::Fundamental
        && let Some(cand) = types.fundamental_ref(a.fundamental)
        && ptr::eq(result, cand)
    {
        return cand;
    }
    if b.kind == TypeKind::Fundamental
        && let Some(cand) = types.fundamental_ref(b.fundamental)
        && ptr::eq(result, cand)
    {
        return cand;
    }
    unreachable!("CommonType returned unexpected type")
}

fn IsComparison(op: TokenKind) -> bool {
    op == TokenKind::OP_EQ
        || op == TokenKind::OP_NE
        || op == TokenKind::OP_LT
        || op == TokenKind::OP_GT
        || op == TokenKind::OP_LE
        || op == TokenKind::OP_GE
}

fn DesignatesWithoutEffects(mut expr: Node<'_, Expr>, depth: u32) -> bool {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    if depth > 64 {
        return false;
    }
    match expr.kind {
        ExprKind::Id | ExprKind::Literal | ExprKind::KeywordLiteral => true,
        ExprKind::Member => DesignatesWithoutEffects(
            expr.cast::<MemberExpr>().get().base.node().must(),
            depth.wrapping_add(1),
        ),
        ExprKind::Subscript => {
            let subscript = expr.cast::<SubscriptExpr>().get();
            DesignatesWithoutEffects(subscript.base.get().must(), depth.wrapping_add(1))
                && DesignatesWithoutEffects(subscript.index.get().must(), depth.wrapping_add(1))
        }
        _ => false,
    }
}

fn Minimum(bits: u32) -> i64 {
    if bits == 64 {
        i64::MIN
    } else {
        1i64.wrapping_shl(bits - 1).wrapping_neg()
    }
}

/// The expression inside any parentheses.
fn WithoutParentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn SingleInitializer<'a>(initializer: Option<&'a Initializer>) -> Option<Node<'a, Expr>> {
    let initializer = initializer?;
    match initializer.kind {
        InitializerKind::Assign => {
            let expr = initializer.expression.get().must();
            if let Some(list) = expr.downcast::<BracedInitList>() {
                let elements = list.get().elements.as_slice();
                return if elements.len() == 1 {
                    elements[0].get()
                } else {
                    None
                };
            }
            Some(expr)
        }
        InitializerKind::Braced => {
            let list = initializer.expression.get().must().cast::<BracedInitList>();
            let elements = list.get().elements.as_slice();
            if elements.len() == 1 {
                elements[0].get()
            } else {
                None
            }
        }
        InitializerKind::Parenthesized => {
            let arguments = initializer.arguments.as_slice();
            if arguments.len() == 1 {
                arguments[0].get()
            } else {
                None
            }
        }
        _ => None,
    }
}

impl<'e, 'a> ConstantEvaluator<'e, 'a> {
    #[inline(never)]
    pub fn new(analyzer: &'e Analyzer<'a>, scope: Option<ArenaNode<'a, Scope>>) -> Self {
        Self {
            analyzer_: analyzer,
            scope_: scope,
            skipping_: 0,
            failure_location_: 0,
            failure_: None,
            spine_: Vec::new(),
        }
    }

    #[inline(always)]
    fn scope_node(&self) -> ArenaNode<'a, Scope> {
        self.scope_.must()
    }

    #[inline(always)]
    fn scope_ref(&self) -> &'a Scope {
        self.scope_node().as_ref()
    }

    pub(super) fn fail(&mut self, location: u32, why: Message) -> bool {
        if self.failure_.is_none() {
            self.failure_location_ = location;
            self.failure_ = Some(why);
        }
        false
    }

    pub(super) fn boolean(&self, value: bool) -> Constant<'a> {
        Constant {
            bits: u64::from(value),
            r#type: self.analyzer_.types_.fundamental_ref(FundamentalType::Bool),
        }
    }

    fn needs_enum_overload(&self, operand: &Constant<'a>) -> bool {
        operand.r#type.must().unqualified_type().kind == TypeKind::Enum
            && self.analyzer_.semantic()
            && self.analyzer_.template_depth_.get() != 0
    }

    pub(super) fn check_integral(
        &self,
        value: &Constant<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if IsScopedEnumeration(value.r#type.must()) {
            return Err(Analyzer::error(
                self.analyzer_,
                location,
                Message::new(
                    c"a scoped enumeration value does not convert implicitly to an integer",
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn to_bool(
        &self,
        value: &Constant<'a>,
        location: u32,
        result: &mut bool,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(self.check_integral(value, location));
        *result = value.bits != 0;
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn compare(
        &self,
        op: TokenKind,
        left: &Constant<'a>,
        right: &Constant<'a>,
        location: u32,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let is_signed;
        let mut a = left.bits;
        let mut b = right.bits;
        let left_type = left.r#type.must();
        let right_type = right.r#type.must();
        if IsScopedEnumeration(left_type) || IsScopedEnumeration(right_type) {
            if !ptr::eq(left_type.unqualified_type(), right_type.unqualified_type()) {
                return Err(Analyzer::error(
                    self.analyzer_,
                    location,
                    Message::new(c"comparison between a scoped enumeration and another type"),
                ));
            }
            is_signed = IsSignedConstant(left);
        } else {
            let types = self.analyzer_.types_;
            let a_type = promoted_type_ref(types, left_type);
            let b_type = promoted_type_ref(types, right_type);
            let common = common_type_ref(types, a_type, b_type);
            let kind = KindOf(common);
            is_signed = kind.is_signed;
            a = ConvertIntegral(a, kind);
            b = ConvertIntegral(b, kind);
        }
        *value = self.boolean(IntegralCompare(op, is_signed, a, b));
        Ok(true)
    }

    pub(super) fn shift(
        &mut self,
        op: TokenKind,
        left: &Constant<'a>,
        right: &Constant<'a>,
        location: u32,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let types = self.analyzer_.types_;
        let r#type = promoted_type_ref(types, left.r#type.must());
        value.r#type = Some(r#type);
        let mut bits = 0;
        let shifted = IntegralShift(
            op,
            KindOf(r#type),
            left.bits,
            KindOf(promoted_type_ref(types, right.r#type.must())),
            right.bits,
            &mut bits,
            self.analyzer_.c_before_c99_.get(),
        );
        value.bits = bits;
        if !shifted {
            return Ok(self.skipping_ != 0
                || self.fail(location, Message::new(c"a shift outside its defined range")));
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn arithmetic(
        &mut self,
        op: TokenKind,
        left: &Constant<'a>,
        right: &Constant<'a>,
        location: u32,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if IsComparison(op) {
            return self.compare(op, left, right, location, value);
        }
        crate::compat::cpp_try!(self.check_integral(left, location));
        crate::compat::cpp_try!(self.check_integral(right, location));
        if op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT {
            return self.shift(op, left, right, location, value);
        }
        if op != TokenKind::OP_PLUS
            && op != TokenKind::OP_MINUS
            && op != TokenKind::OP_STAR
            && op != TokenKind::OP_DIV
            && op != TokenKind::OP_MOD
            && op != TokenKind::OP_AMP
            && op != TokenKind::OP_BOR
            && op != TokenKind::OP_XOR
        {
            return Ok(self.fail(
                location,
                Message::new(c"operator is not allowed in a constant expression"),
            ));
        }
        let types = self.analyzer_.types_;
        let a_type = promoted_type_ref(types, left.r#type.must());
        let b_type = promoted_type_ref(types, right.r#type.must());
        let r#type = common_type_ref(types, a_type, b_type);
        value.r#type = Some(r#type);
        let mut bits = 0;
        let operated = IntegralOperation(op, KindOf(r#type), left.bits, right.bits, &mut bits);
        value.bits = bits;
        if !operated {
            return Ok(self.skipping_ != 0
                || self.fail(
                    location,
                    Message::new(c"an arithmetic operation with an undefined result"),
                ));
        }
        Ok(true)
    }

    pub(super) fn evaluate(
        &mut self,
        expr: Node<'a, Expr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.eval(expr, value)
    }

    pub(super) fn type_of(
        &mut self,
        expr: Node<'a, Expr>,
        r#type: &mut Option<&'a Type>,
    ) -> Result<bool, AnalyzerFailure> {
        self.skipping_ = self.skipping_.wrapping_add(1);
        let mut value = Constant::zero();
        let typed = crate::compat::cpp_try!(self.eval(expr, &mut value));
        self.skipping_ = self.skipping_.wrapping_sub(1);
        if typed {
            *r#type = value.r#type;
        }
        Ok(typed)
    }

    #[inline(never)]
    pub(super) fn eval(
        &mut self,
        expr: Node<'a, Expr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(Analyzer::check_stack(self.analyzer_, expr.location));
        let facts = expr.get().facts.get();
        if let Some(facts) = facts
            && let Some(ty) = facts.r#type.get()
            && IsWideIntegral(ty)
            && facts.flags() & kFolded == 0
        {
            return Ok(self.fail(
                expr.location,
                Message::new(c"a 128-bit integer value (not evaluated)"),
            ));
        }
        if let Some(member) = expr.downcast::<MemberExpr>()
            && !DesignatesWithoutEffects(member.get().base.node().must(), 0)
        {
            return Ok(self.fail(
                expr.location,
                Message::new(c"a member access whose object expression has effects"),
            ));
        }
        if let Some(facts) = facts
            && let Some(ty) = facts.r#type.get()
            && (facts.flags() & kFolded != 0
                || expr.kind == ExprKind::Sizeof
                || expr.kind == ExprKind::SizeofPack
                || expr.kind == ExprKind::TypeTrait
                || (expr.kind == ExprKind::Literal
                    && IsIntegralType(ty)
                    && facts.flags() & kUserLiteral == 0))
        {
            if facts.flags() & kWideFolded != 0 {
                return Ok(self.fail(
                    expr.location,
                    Message::new(c"a 128-bit integer value is out of range for this constant"),
                ));
            }
            *value = Constant {
                bits: facts.value(),
                r#type: Some(ty),
            };
            return Ok(true);
        }
        match expr.kind {
            ExprKind::Literal => {
                if facts.is_some_and(|f| f.flags() & kUserLiteral != 0) {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"a user-defined literal is not a constant expression here"),
                    ));
                }
                self.literal(expr.cast::<LiteralExpr>(), value)
            }
            ExprKind::KeywordLiteral => {
                let keyword = expr.cast::<KeywordLiteralExpr>().keyword;
                if keyword == TokenKind::KW_NULLPTR && self.skipping_ != 0 {
                    *value = Constant {
                        bits: 0,
                        r#type: self
                            .analyzer_
                            .types_
                            .fundamental_ref(FundamentalType::NullptrT),
                    };
                    return Ok(true);
                }
                if keyword != TokenKind::KW_TRUE && keyword != TokenKind::KW_FALSE {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"not an integral constant expression"),
                    ));
                }
                *value = self.boolean(keyword == TokenKind::KW_TRUE);
                Ok(true)
            }
            ExprKind::Paren => self.eval(expr.cast::<ParenExpr>().get().inner.get(), value),
            ExprKind::Concept | ExprKind::Requires => {
                let facts =
                    crate::compat::cpp_try!(self.analyzer_.typed(Some(expr), self.scope_node()));
                let Some(facts) = facts.filter(|f| f.flags() & kValueDependentUse == 0) else {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(if expr.kind == ExprKind::Concept {
                            c"a value-dependent concept-id"
                        } else {
                            c"a value-dependent requires-expression"
                        }),
                    ));
                };
                *value = self.boolean(facts.value() != 0);
                Ok(true)
            }
            ExprKind::Selection => {
                let selection = expr.cast::<SelectionExpr>();
                if selection.selected.is_null()
                    && crate::compat::cpp_try!(self.analyzer_.typed(Some(expr), self.scope_node()))
                        .is_none()
                {
                    return Ok(false);
                }
                self.eval(selection.get().selected.node().must(), value)
            }
            ExprKind::Id => self.identifier(expr.cast::<IdExpr>(), value),
            ExprKind::Binary => self.chain(expr.cast::<BinaryExpr>(), value),
            ExprKind::Unary => self.unary(expr.cast::<UnaryExpr>(), value),
            ExprKind::Conditional => self.conditional(expr.cast::<ConditionalExpr>(), value),
            ExprKind::Cast => {
                let cast_expr = expr.cast::<CastExpr>();
                if facts.is_some_and(|f| f.flags() & kRuntimeTypeEvaluation != 0)
                    && self.skipping_ == 0
                {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"cast with an evaluated variably modified type name"),
                    ));
                }
                if cast_expr.cast != TokenKind::KW_STATIC_CAST
                    && cast_expr.cast != TokenKind::OP_LPAREN
                {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"cast is not allowed in a constant expression"),
                    ));
                }
                let target = crate::compat::cpp_try!(
                    self.cast_target(expr, cast_expr.get().r#type.get().map(RefNode::get))
                );
                self.cast(target, cast_expr.get().operand.get(), expr.location, value)
            }
            ExprKind::FunctionalCast => {
                self.functional_cast(expr.cast::<FunctionalCastExpr>(), value)
            }
            ExprKind::Subscript => self.string_element(expr.cast::<SubscriptExpr>(), value),
            ExprKind::SizeofPack => {
                let mut count = 0;
                if !crate::compat::cpp_try!(self.analyzer_.pack_size(
                    expr.cast::<SizeofPackExpr>().get().pack.get().must(),
                    self.scope_ref(),
                    &mut count,
                )) {
                    return Ok(
                        self.fail(expr.location, Message::new(c"a value-dependent sizeof..."))
                    );
                }
                *value = Constant {
                    bits: count,
                    r#type: self
                        .analyzer_
                        .types_
                        .fundamental_ref(FundamentalType::UnsignedLongInt),
                };
                Ok(true)
            }
            ExprKind::Sizeof => self.size_of(expr.cast::<SizeofExpr>(), value),
            ExprKind::BuiltinTrait => {
                if !crate::compat::cpp_try!(self.analyzer_.trait_constant(
                    expr.cast::<BuiltinTraitExpr>(),
                    self.scope_node(),
                    value,
                )) {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"a type trait of a dependent type"),
                    ));
                }
                Ok(true)
            }
            ExprKind::TypeTrait => {
                let r#trait = expr.cast::<TypeTraitExpr>();
                if r#trait.keyword != TokenKind::KW_ALIGNOF {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"not an integral constant expression"),
                    ));
                }
                let mut r#type = None;
                if let Some(written) = r#trait.get().r#type.get() {
                    r#type = crate::compat::cpp_try!(
                        self.analyzer_.type_id(written.get(), self.scope_node())
                    );
                } else if !crate::compat::cpp_try!(
                    self.operand_type(r#trait.get().operand.get().must(), &mut r#type)
                ) {
                    return Ok(false);
                }
                // An invalid type-id in a substitution (14.8.2p8) is its failure.
                let Some(mut r#type) = r#type else {
                    return Ok(false);
                };
                if r#type.is_reference() {
                    r#type = r#type.element_type().must();
                }
                if self.analyzer_.template_depth_.get() != 0
                    && self.analyzer_.dependent_type(r#type)
                {
                    return Ok(self.fail(expr.location, Message::new(c"a value-dependent alignof")));
                }
                let (mut size, mut alignment) = (0, 0);
                if !crate::compat::cpp_try!(self.analyzer_.type_size(
                    r#type,
                    &mut size,
                    &mut alignment,
                    expr.location,
                )) {
                    return Ok(self.fail(
                        expr.location,
                        Message::new(c"alignment of a dependent type"),
                    ));
                }
                *value = Constant {
                    bits: alignment,
                    r#type: self
                        .analyzer_
                        .types_
                        .fundamental_ref(FundamentalType::UnsignedLongInt),
                };
                Ok(true)
            }
            _ => Ok(self.fail(
                expr.location,
                Message::new(c"not an integral constant expression"),
            )),
        }
    }

    pub(super) fn string_element(
        &mut self,
        expr: Node<'a, SubscriptExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let base = WithoutParentheses(expr.get().base.get().must());
        let Some(literal) = base.downcast::<LiteralExpr>() else {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        };
        let mut scratch = Vec::new();
        let decoded = crate::compat::cpp_try!(ReadLinkedStringCodeUnits(literal, &mut scratch));
        let Some((units, facts)) = decoded else {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        };
        if !units.has_units() || !facts.suffix.is_empty() {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        }
        let mut index = Constant::zero();
        let index_expr = expr.get().index.get().must();
        if !crate::compat::cpp_try!(self.eval(index_expr, &mut index)) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.check_integral(&index, index_expr.location));
        if (IsSignedConstant(&index) && (index.bits as i64) < 0)
            || index.bits >= units.size() as u64
        {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"a string literal subscript outside its array"),
            ));
        }
        let element = facts.element;
        let r#type = self
            .analyzer_
            .types_
            .fundamental_ref(if self.analyzer_.c_source_.get() {
                CCharacterType(element, self.analyzer_.types_.target())
            } else {
                element
            })
            .must();
        *value = Constant {
            bits: ConvertIntegral(units.unit(index.bits as usize), KindOf(r#type)),
            r#type: Some(r#type),
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn literal(
        &mut self,
        expr: Node<'a, LiteralExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if expr.imaginary {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        }
        let spelling = &expr.spelling;
        let text = spelling.bytes();
        let mut parts = TextLiteralParts {
            prefix: EncodingPrefix::None,
            raw: false,
            quote: 0,
            body_begin: 0,
            body_end: 0,
            suffix_begin: 0,
        };
        if SplitTextLiteral(text, spelling.length(), &mut parts) {
            if parts.quote != b'\'' as i8 {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"a string literal is not an integral constant"),
                ));
            }
            let character = EvaluateCharacterLiteralForEdition(
                text,
                spelling.length(),
                CharacterDialect::Gnu,
                true,
                self.analyzer_.cxx_edition_.get(),
                self.analyzer_.short_wchar_.get(),
            );
            if !character.valid || character.suffix_begin != spelling.length() {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"not an integral constant expression"),
                ));
            }
            let fundamental = if self.analyzer_.c_source_.get() {
                if parts.prefix == EncodingPrefix::None {
                    FundamentalType::Int
                } else {
                    CCharacterType(character.r#type, self.analyzer_.types_.target())
                }
            } else {
                character.r#type
            };
            let r#type = self.analyzer_.types_.fundamental_ref(fundamental).must();
            *value = Constant {
                bits: ConvertIntegral(character.code_point as u64, KindOf(r#type)),
                r#type: Some(r#type),
            };
            return Ok(true);
        }
        let number = crate::compat::cpp_try!(ClassifyNumberForTarget(
            text,
            spelling.length(),
            NumberDialect::Gnu,
            self.analyzer_.types_.target(),
        ));
        if number.kind == NumberLiteralKind::Floating {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"floating-point constant evaluation is not supported here"),
            ));
        }
        if number.kind != NumberLiteralKind::Integer {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        }
        *value = Constant {
            bits: number.integer,
            r#type: self.analyzer_.types_.fundamental_ref(number.r#type),
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn identifier(
        &mut self,
        expr: Node<'a, IdExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(entity) = expr.get().base_.facts.get().and_then(|f| f.entity.handle()) {
            return self.entity_value(entity, expr.base_.location, value);
        }
        let result = crate::compat::cpp_try!(self.analyzer_.lookup_name(
            expr.get().name.get().must().get(),
            self.scope_node(),
            LookupFilter::Ordinary,
        ));
        let Some(binding) = result.binding else {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"a name whose lookup failed"),
            ));
        };
        if IsDependentMember(binding.as_ref()) && self.analyzer_.template_depth_.get() != 0 {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"a value-dependent constant"),
            ));
        }
        match binding.kind {
            BindingKind::Type
            | BindingKind::TypeAlias
            | BindingKind::Namespace
            | BindingKind::NamespaceAlias => Err(Analyzer::error(
                self.analyzer_,
                expr.base_.location,
                Message::new(c"name does not denote a value"),
            )),
            BindingKind::Variable => {
                let entity = binding.as_ref().entity.handle().must();
                let variable = entity.cast::<VariableEntity>();
                if variable.member.get()
                    && self.skipping_ == 0
                    && self.analyzer_.unevaluated_.get() == 0
                    && self.analyzer_.semantic()
                {
                    let home = MemberClassOf(&variable.get().base).must();
                    if !(home.anonymous.get() && !home.storage.is_null())
                        && !crate::compat::cpp_try!(self.analyzer_.implicit_object(home))
                    {
                        return Err(Analyzer::error(
                            self.analyzer_,
                            expr.base_.location,
                            Message::new(c"non-static data member used without an object"),
                        ));
                    }
                }
                self.entity_value(entity, expr.base_.location, value)
            }
            _ => self.entity_value(
                binding.as_ref().entity.handle().must(),
                expr.base_.location,
                value,
            ),
        }
    }

    pub(super) fn entity_value(
        &mut self,
        entity: GraphRef<'a, Entity>,
        location: u32,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        match entity.kind() {
            EntityKind::Enumerator => {
                let enumerator = entity.cast::<EnumeratorEntity>().get();
                if !enumerator.argument.is_null() || enumerator.value_dependent.get() {
                    return Ok(self.fail(
                        location,
                        Message::new(c"not an integral constant expression"),
                    ));
                }
                let enum_value = enumerator.value.get();
                if enumerator.is_wide() && IsWideIntegral(enum_value.r#type.must()) {
                    return Ok(self.fail(
                        location,
                        Message::new(c"a 128-bit integer value is out of range for this constant"),
                    ));
                }
                *value = enum_value;
                Ok(true)
            }
            EntityKind::Variable | EntityKind::Parameter => {
                let is_variable = entity.kind() == EntityKind::Variable;
                if is_variable
                    && crate::compat::cpp_try!(
                        self.analyzer_
                            .variable_constant(entity.cast::<VariableEntity>().get(), value)
                    )
                {
                    return Ok(true);
                }
                let entity_type = entity.get().r#type.get().must();
                let r#type = if entity_type.is_reference() {
                    entity_type.element_type().must()
                } else {
                    entity_type
                };
                if self.skipping_ != 0
                    && (IsIntegralType(r#type) || r#type.unqualified_type().kind == TypeKind::Enum)
                {
                    *value = Constant {
                        bits: 0,
                        r#type: Some(r#type.unqualified_type()),
                    };
                    return Ok(true);
                }
                Ok(self.fail(
                    location,
                    Message::new(if is_variable {
                        c"variable is not usable in a constant expression"
                    } else {
                        c"a parameter is not usable in a constant expression"
                    }),
                ))
            }
            _ => Ok(self.fail(
                location,
                Message::new(c"not an integral constant expression"),
            )),
        }
    }

    pub(super) fn cast_target(
        &mut self,
        expr: Node<'a, Expr>,
        r#type: Option<&'a TypeId>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(facts) = expr.get().facts.get() else {
            return self.analyzer_.type_id(r#type.must(), self.scope_node());
        };
        Ok(if facts.flags() & kReferenceCast != 0 {
            facts.target()
        } else {
            facts.r#type.get()
        })
    }

    #[inline(never)]
    pub(super) fn chain(
        &mut self,
        expr: Node<'a, BinaryExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let base = self.spine_.len();
        let mut node = expr.upcast();
        // The left spine is walked over kind Binary alone, as the C++ does:
        // an assignment (kind Assign) shares BinaryExpr's record and is
        // evaluated as the spine's leaf.
        while node.kind == ExprKind::Binary
            && let Some(binary) = node.downcast::<BinaryExpr>()
        {
            crate::compat::cpp_try!(vector::push(&mut self.spine_, binary));
            node = binary.get().left.get().must();
        }
        let mut current = Constant::zero();
        let mut ok = crate::compat::cpp_try!(self.eval(node, &mut current));
        let mut i = self.spine_.len();
        while ok && i > base {
            i -= 1;
            let left = current;
            let binary = self.spine_[i];
            ok = crate::compat::cpp_try!(self.combine(binary, &left, &mut current));
        }
        self.spine_.truncate(base);
        if ok {
            *value = current;
        }
        Ok(ok)
    }

    #[inline(never)]
    pub(super) fn logical(
        &mut self,
        node: Node<'a, BinaryExpr>,
        left: &Constant<'a>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut left_value = false;
        crate::compat::cpp_try!(self.to_bool(
            left,
            node.get().left.get().must().location,
            &mut left_value,
        ));
        let decided = if node.op == TokenKind::OP_LOR {
            left_value
        } else {
            !left_value
        };
        let mut right = Constant::zero();
        let right_expr = node.get().right.get().must();
        if decided {
            let dependent = self.analyzer_.names_.dependent_uses();
            let values = self.analyzer_.names_.value_parameter_uses();
            self.skipping_ = self.skipping_.wrapping_add(1);
            let failure = self.failure_;
            let typed = crate::compat::cpp_try!(self.eval(right_expr, &mut right));
            self.skipping_ = self.skipping_.wrapping_sub(1);
            if self.analyzer_.template_depth_.get() != 0
                && (self.analyzer_.names_.dependent_uses() != dependent
                    || self.analyzer_.names_.value_parameter_uses() != values
                    || (!typed
                        && crate::compat::cpp_try!(self.analyzer_.instantiation_dependent(
                            Some(right_expr),
                            self.scope_ref(),
                            false,
                        ))))
            {
                return Ok(false);
            }
            if typed {
                if self.needs_enum_overload(&right) {
                    return Ok(self.fail(
                        node.base_.location,
                        Message::new(c"an operator on an enumeration needs overload resolution"),
                    ));
                }
                crate::compat::cpp_try!(self.check_integral(&right, right_expr.location));
            }
            self.failure_ = failure;
            *value = self.boolean(left_value);
            return Ok(true);
        }
        if !crate::compat::cpp_try!(self.eval(right_expr, &mut right)) {
            return Ok(false);
        }
        if self.needs_enum_overload(&right) {
            return Ok(self.fail(
                node.base_.location,
                Message::new(c"an operator on an enumeration needs overload resolution"),
            ));
        }
        let mut right_value = false;
        crate::compat::cpp_try!(self.to_bool(&right, right_expr.location, &mut right_value));
        *value = self.boolean(right_value);
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn combine(
        &mut self,
        node: Node<'a, BinaryExpr>,
        left: &Constant<'a>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.needs_enum_overload(left) {
            return Ok(self.fail(
                node.base_.location,
                Message::new(c"an operator on an enumeration needs overload resolution"),
            ));
        }
        if node.op == TokenKind::OP_LAND || node.op == TokenKind::OP_LOR {
            return self.logical(node, left, value);
        }
        let mut right = Constant::zero();
        if !crate::compat::cpp_try!(self.eval(node.get().right.get().must(), &mut right)) {
            return Ok(false);
        }
        if self.needs_enum_overload(&right) {
            return Ok(self.fail(
                node.base_.location,
                Message::new(c"an operator on an enumeration needs overload resolution"),
            ));
        }
        if node.op == TokenKind::OP_COMMA {
            *value = right;
            return Ok(true);
        }
        self.arithmetic(node.op, left, &right, node.base_.location, value)
    }

    #[inline(never)]
    pub(super) fn unary(
        &mut self,
        expr: Node<'a, UnaryExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if expr.op == TokenKind::OP_AMP {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"operator is not allowed in a constant expression"),
            ));
        }
        let mut operand = Constant::zero();
        let operand_expr = expr.get().operand.get().must();
        if !crate::compat::cpp_try!(self.eval(operand_expr, &mut operand)) {
            return Ok(false);
        }
        if self.needs_enum_overload(&operand) {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"an operator on an enumeration needs overload resolution"),
            ));
        }
        if expr.op == TokenKind::OP_LNOT {
            let mut truth = false;
            crate::compat::cpp_try!(self.to_bool(&operand, operand_expr.location, &mut truth));
            *value = self.boolean(!truth);
            return Ok(true);
        }
        if expr.op != TokenKind::OP_PLUS
            && expr.op != TokenKind::OP_MINUS
            && expr.op != TokenKind::OP_COMPL
        {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"operator is not allowed in a constant expression"),
            ));
        }
        crate::compat::cpp_try!(self.check_integral(&operand, expr.base_.location));
        let r#type = promoted_type_ref(self.analyzer_.types_, operand.r#type.must());
        let kind = KindOf(r#type);
        let bits = ConvertIntegral(operand.bits, kind);
        value.r#type = Some(r#type);
        if expr.op == TokenKind::OP_PLUS {
            value.bits = bits;
        } else if expr.op == TokenKind::OP_COMPL {
            value.bits = ConvertIntegral(!bits, kind);
        } else {
            if kind.is_signed && bits as i64 == Minimum(kind.bits) {
                return Ok(self.skipping_ != 0
                    || self.fail(
                        expr.base_.location,
                        Message::new(c"signed overflow in a constant expression"),
                    ));
            }
            value.bits = ConvertIntegral(0u64.wrapping_sub(bits), kind);
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn conditional(
        &mut self,
        expr: Node<'a, ConditionalExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut condition = Constant::zero();
        let cond_expr = expr.get().condition.get().must();
        if !crate::compat::cpp_try!(self.eval(cond_expr, &mut condition)) {
            return Ok(false);
        }
        let mut truth = false;
        crate::compat::cpp_try!(self.to_bool(&condition, cond_expr.location, &mut truth));
        // A GNU omitted middle operand (`a ?: b`) is the condition's value.
        let (selected, other) = if truth {
            (expr.get().then_expr.get(), expr.get().else_expr.get())
        } else {
            (expr.get().else_expr.get(), expr.get().then_expr.get())
        };
        let mut chosen = Constant::zero();
        let mut unchosen = Constant::zero();
        match selected {
            None => chosen = condition,
            Some(selected) => {
                if !crate::compat::cpp_try!(self.eval(selected, &mut chosen)) {
                    return Ok(false);
                }
            }
        }
        self.skipping_ = self.skipping_.wrapping_add(1);
        let mut typed = true;
        match other {
            None => unchosen = condition,
            Some(other) => typed = crate::compat::cpp_try!(self.eval(other, &mut unchosen)),
        }
        self.skipping_ = self.skipping_.wrapping_sub(1);
        if !typed {
            return Ok(false);
        }
        let chosen_type = chosen.r#type.must();
        let unchosen_type = unchosen.r#type.must();
        if ptr::eq(
            chosen_type.unqualified_type(),
            unchosen_type.unqualified_type(),
        ) {
            *value = chosen;
            return Ok(true);
        }
        crate::compat::cpp_try!(self.check_integral(
            &chosen,
            selected.map_or(cond_expr.location, |selected| selected.location)
        ));
        crate::compat::cpp_try!(self.check_integral(
            &unchosen,
            other.map_or(cond_expr.location, |other| other.location)
        ));
        let types = self.analyzer_.types_;
        let a = promoted_type_ref(types, chosen_type);
        let b = promoted_type_ref(types, unchosen_type);
        let r#type = common_type_ref(types, a, b);
        *value = Constant {
            bits: ConvertIntegral(chosen.bits, KindOf(r#type)),
            r#type: Some(r#type),
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn cast(
        &mut self,
        r#type: Option<&'a Type>,
        operand: Option<Node<'a, Expr>>,
        location: u32,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        // An invalid target type-id in a substitution (14.8.2p8) is its failure.
        let Some(r#type) = r#type else {
            return Ok(false);
        };
        let target = r#type.unqualified_type();
        let mut kind = IntegralKind::new(0, false, false, false);
        if !IntegralKindOf(target, &mut kind) {
            return Ok(self.fail(
                location,
                Message::new(c"cast to a type that is not integral"),
            ));
        }
        let mut source = Constant {
            bits: 0,
            r#type: Some(target),
        };
        if let Some(operand) = operand
            && !crate::compat::cpp_try!(self.eval(operand, &mut source))
        {
            return Ok(false);
        }
        let mut source_kind = IntegralKind::new(0, false, false, false);
        if !IntegralKindOf(source.r#type.must(), &mut source_kind) {
            return Ok(self.fail(
                location,
                Message::new(c"not an integral constant expression"),
            ));
        }
        *value = Constant {
            bits: ConvertIntegral(source.bits, kind),
            r#type: Some(target),
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn functional_cast(
        &mut self,
        expr: Node<'a, FunctionalCastExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut target = if !expr.base_.facts.is_null() {
            crate::compat::cpp_try!(self.cast_target(expr.upcast(), None))
        } else {
            None
        };
        if target.is_none() {
            let spec_type = crate::compat::cpp_try!(
                self.analyzer_
                    .specifiers_type(&expr.get().r#type, self.scope_node())
            );
            let Some(spec_type) = spec_type else {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"not an integral constant expression"),
                ));
            };
            if self
                .analyzer_
                .auto_placeholder_ref()
                .is_some_and(|auto_ty| ptr::eq(spec_type, auto_ty))
            {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"not an integral constant expression"),
                ));
            }
            target = Some(spec_type);
        }
        if let Some(braced) = expr.get().braced.get() {
            let elements = braced.get().elements.as_slice();
            if elements.len() > 1 {
                return Ok(self.fail(
                    expr.base_.location,
                    Message::new(c"not an integral constant expression"),
                ));
            }
            let operand = if elements.is_empty() {
                None
            } else {
                elements[0].get()
            };
            return self.cast(target, operand, expr.base_.location, value);
        }
        let arguments = expr.get().arguments.as_slice();
        if arguments.len() > 1 {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"not an integral constant expression"),
            ));
        }
        let operand = if arguments.is_empty() {
            None
        } else {
            arguments[0].get()
        };
        self.cast(target, operand, expr.base_.location, value)
    }

    pub(super) fn operand_type(
        &mut self,
        expr: Node<'a, Expr>,
        r#type: &mut Option<&'a Type>,
    ) -> Result<bool, AnalyzerFailure> {
        let inner = WithoutParentheses(expr);
        // Kind Id exactly, as the C++ tests: a concept-id (kind Concept)
        // shares IdExpr's record and is typed as an expression below.
        if inner.kind == ExprKind::Id
            && let Some(id) = inner.downcast::<IdExpr>()
        {
            let result = crate::compat::cpp_try!(self.analyzer_.lookup_name(
                id.get().name.get().must().get(),
                self.scope_node(),
                LookupFilter::Ordinary,
            ));
            let Some(binding) = result.binding else {
                return Ok(self.fail(inner.location, Message::new(c"a name whose lookup failed")));
            };
            match binding.kind {
                BindingKind::Type | BindingKind::TypeAlias => {
                    *r#type = crate::compat::cpp_try!(
                        self.analyzer_
                            .binding_type(binding.as_ref(), inner.location)
                    );
                    return Ok(true);
                }
                BindingKind::Variable => {
                    *r#type = binding.as_ref().entity.get().must().r#type.get();
                    return Ok(true);
                }
                BindingKind::Parameter | BindingKind::Function => {
                    *r#type = binding.as_ref().r#type.get();
                    return Ok(true);
                }
                _ => {}
            }
        }
        self.type_of(expr, r#type)
    }

    #[inline(never)]
    pub(super) fn size_of(
        &mut self,
        expr: Node<'a, SizeofExpr>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut r#type = None;
        if let Some(written) = expr.get().r#type.get() {
            r#type =
                crate::compat::cpp_try!(self.analyzer_.type_id(written.get(), self.scope_node()));
        } else if !crate::compat::cpp_try!(
            self.operand_type(expr.get().operand.get().must(), &mut r#type)
        ) {
            return Ok(false);
        }
        // An invalid type-id in a substitution (14.8.2p8) is its failure.
        let Some(mut r#type) = r#type else {
            return Ok(false);
        };
        if r#type.is_reference() {
            r#type = r#type.element_type().must();
        }
        if self.analyzer_.template_depth_.get() != 0 && self.analyzer_.dependent_type(r#type) {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"a value-dependent sizeof"),
            ));
        }
        let (mut size, mut alignment) = (0, 0);
        if !crate::compat::cpp_try!(self.analyzer_.type_size(
            r#type,
            &mut size,
            &mut alignment,
            expr.base_.location,
        )) {
            return Ok(self.fail(
                expr.base_.location,
                Message::new(c"size of a dependent type"),
            ));
        }
        *value = Constant {
            bits: size,
            r#type: self
                .analyzer_
                .types_
                .fundamental_ref(FundamentalType::UnsignedLongInt),
        };
        Ok(true)
    }
}

impl<'a> Analyzer<'a> {
    #[inline(always)]
    pub(super) fn integral_constant(
        &self,
        expr: Node<'a, Expr>,
        scope: impl ScopeArg<'a>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.integral_constant_in_scope(expr, scope.into_opt_scope(), value)
    }

    #[inline(never)]
    fn integral_constant_in_scope(
        &self,
        expr: Node<'a, Expr>,
        scope: Option<ArenaNode<'a, Scope>>,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut kind = IntegralKind::new(0, false, false, false);
        Ok(
            crate::compat::cpp_try!(self.constant_value(Some(expr), scope, value, false,))
                && value.r#type.is_some_and(|ty| IntegralKindOf(ty, &mut kind)),
        )
    }

    pub(super) fn variable_constant(
        &self,
        variable: &'a VariableEntity,
        value: &mut Constant<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if variable.constant.get() == ConstantState::Unknown
            && !variable.templ.is_null()
            && (variable.base.r#type.get().must().cv & kConst != 0 || variable.is_constexpr.get())
        {
            crate::compat::cpp_try!(self.instantiate_variable(variable));
        }
        if variable.constant.get() != ConstantState::Value {
            return Ok(false);
        }
        *value = variable.value.get();
        Ok(true)
    }

    pub(super) fn variable_value(
        &self,
        variable: &'a VariableEntity,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        if variable.constant.get() == ConstantState::Unknown
            && !variable.templ.is_null()
            && (variable.base.r#type.get().must().cv & kConst != 0
                || variable.is_constexpr.get()
                || variable.base.r#type.get().must().is_reference())
        {
            crate::compat::cpp_try!(self.instantiate_variable(variable));
        }
        if variable.constant.get() != ConstantState::Value
            && variable.constant.get() != ConstantState::Object
        {
            return Ok(None);
        }
        self.evaluated_value(variable)
    }

    #[inline(never)]
    pub(super) fn evaluated_value(
        &self,
        variable: &'a VariableEntity,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let key = ptr::from_ref(variable).cast();
        let index = self.evaluated_index_.find(key);
        if index != PointerMap::kMissing {
            return Ok(Some(self.evaluated_.at(index as usize)));
        }
        if variable.constant.get() != ConstantState::Value
            || variable.base.r#type.get().must().is_reference()
        {
            return Ok(None);
        }
        let stored = variable.value.get();
        let value = crate::compat::cpp_try!(
            self.arena_
                .alloc_erased(IntegerValue(stored.r#type, stored.bits))
        )
        .as_ref();
        crate::compat::cpp_try!(self.set_evaluated(variable, value));
        Ok(Some(value))
    }

    pub(super) fn read_through_storage(&self, variable: *const VariableEntity) -> bool {
        self.stored_references_.find(variable.cast()) != PointerMap::kMissing
    }

    pub(super) fn set_evaluated(
        &self,
        variable: &'a VariableEntity,
        value: &'a ConstValue,
    ) -> Result<(), AnalyzerFailure> {
        let key = ptr::from_ref(variable).cast();
        let index = self.evaluated_index_.find(key);
        if index != PointerMap::kMissing {
            self.evaluated_.set_at(index as usize, value);
            return Ok(());
        }
        crate::compat::cpp_try!(self.evaluated_index_.set(key, self.evaluated_.len() as u32));
        crate::compat::cpp_try!(self.evaluated_.push(value));
        Ok(())
    }

    pub(super) fn constant_operand(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        resolved: bool,
    ) -> Result<(), AnalyzerFailure> {
        self.with_body_context_if_null(BodyContext::zeroed, || {
            if resolved {
                crate::compat::cpp_try!(self.typed_value(Some(expr), scope));
            } else {
                crate::compat::cpp_try!(self.typed(Some(expr), scope));
            }
            Ok(())
        })
    }

    /// Apply the optional semantic conversion, then read exactly the
    /// initialized result of a required constant evaluation.
    pub(super) fn evaluate_attribute_integer(
        &self,
        expression: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<(bool, u64)>, AnalyzerFailure> {
        if self.semantic() {
            crate::compat::cpp_try!(self.integral_constant_operand(expression, scope, None));
        }
        let mut value = Constant::zero();
        if !crate::compat::cpp_try!(self.constant_value(
            Some(expression),
            Some(scope),
            &mut value,
            true,
        )) {
            return Ok(None);
        }
        Ok(Some((
            IsIntegralOrUnscopedEnum(value.r#type.must()),
            value.bits,
        )))
    }

    #[inline(always)]
    pub(super) fn constant_value(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
        value: &mut Constant<'a>,
        required: bool,
    ) -> Result<bool, AnalyzerFailure> {
        self.constant_value_in_scope(expr, scope, value, required)
    }

    #[inline(never)]
    fn constant_value_in_scope(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
        value: &mut Constant<'a>,
        required: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let expr = expr.must();
        if self.deferred_reserved_call() {
            return Ok(false);
        }
        if self.semantic() && !WithoutParentheses(expr).facts.is_null() {
            let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
            let mut result = ConstValueDraft::zero();
            if crate::compat::cpp_try!(interpreter.evaluate(expr, false, &mut result))
                && result.kind == ValueKind::Integer
                && HeldAsConstant(&result)
            {
                *value = Constant {
                    bits: result.bits(),
                    r#type: result.r#type(),
                };
                return Ok(true);
            }
            if required {
                let failure = interpreter.failure();
                return Err(Self::error(
                    self,
                    if failure.is_some() {
                        interpreter.failure_location()
                    } else {
                        expr.location
                    },
                    failure.unwrap_or_else(|| {
                        Message::new(if result.kind == ValueKind::Integer {
                            c"a 128-bit constant beyond the 64-bit integral constants"
                        } else {
                            c"not an integral constant expression"
                        })
                    }),
                ));
            }
            return Ok(false);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .constant_evaluations
                .set(self.graph_.constant_evaluations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .constant_evaluations
                .update(|mut counter| *counter.pre_increment());
        }
        let mut evaluator = ConstantEvaluator::new(self, scope);
        if crate::compat::cpp_try!(evaluator.evaluate(expr, value)) {
            return Ok(true);
        }
        if required {
            return Err(Self::error(
                self,
                evaluator.failure_location(),
                evaluator.failure().must(),
            ));
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn converted_constant(
        &self,
        expr: Option<Node<'a, Expr>>,
        value: &mut Constant<'a>,
        required: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let expr = expr.must();
        if self.deferred_reserved_call() {
            return Ok(false);
        }
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut result = ConstValueDraft::zero();
        if crate::compat::cpp_try!(interpreter.evaluate(expr, true, &mut result))
            && result.kind == ValueKind::Integer
            && HeldAsConstant(&result)
        {
            *value = Constant {
                bits: result.bits(),
                r#type: result.r#type(),
            };
            return Ok(true);
        }
        if required {
            let failure = interpreter.failure();
            return Err(Self::error(
                self,
                if failure.is_some() {
                    interpreter.failure_location()
                } else {
                    expr.location
                },
                failure.unwrap_or_else(|| Message::new(c"not an integral constant expression")),
            ));
        }
        Ok(false)
    }

    #[inline(never)]
    pub(super) fn integral_constant_wide(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
        value: &mut Constant<'a>,
        high: &mut u64,
    ) -> Result<bool, AnalyzerFailure> {
        let expr = expr.must();
        let mut kind = IntegralKind::new(0, false, false, false);
        if self.semantic() && !WithoutParentheses(expr).facts.is_null() {
            let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
            let mut result = ConstValueDraft::zero();
            if !crate::compat::cpp_try!(interpreter.evaluate(expr, false, &mut result))
                || result.kind != ValueKind::Integer
                || !result
                    .r#type()
                    .is_some_and(|ty| IntegralKindOf(ty, &mut kind))
            {
                return Ok(false);
            }
            *value = Constant {
                bits: result.bits(),
                r#type: result.r#type(),
            };
            *high = if kind.bits > 64 {
                result.high_bits()
            } else if kind.is_signed && (result.bits() as i64) < 0 {
                u64::MAX
            } else {
                0
            };
            return Ok(true);
        }
        let mut out = Constant::zero();
        if !crate::compat::cpp_try!(self.integral_constant(expr, scope, &mut out)) {
            return Ok(false);
        }
        *value = out;
        IntegralKindOf(out.r#type.must(), &mut kind);
        *high = if kind.is_signed && (out.bits as i64) < 0 {
            u64::MAX
        } else {
            0
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn floating_constant(
        &self,
        expr: Option<Node<'a, Expr>>,
        _scope: Option<ArenaNode<'a, Scope>>,
        value: &mut LongDouble,
    ) -> Result<bool, AnalyzerFailure> {
        let expr = expr.must();
        if !self.semantic() || WithoutParentheses(expr).facts.is_null() {
            return Ok(false);
        }
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut result = ConstValueDraft::zero();
        if !crate::compat::cpp_try!(interpreter.evaluate(expr, false, &mut result)) {
            return Ok(false);
        }
        if result.kind == ValueKind::Floating {
            *value = result.floating().value;
            return Ok(true);
        }
        let mut kind = IntegralKind::new(0, false, false, false);
        let Some(result_type) = result.r#type() else {
            return Ok(false);
        };
        if result.kind != ValueKind::Integer
            || !IntegralKindOf(result_type, &mut kind)
            || IsScopedEnumeration(result_type)
        {
            return Ok(false);
        }
        *value = if kind.is_signed {
            LongDouble::from_signed(result.bits() as i64)
        } else {
            LongDouble::from_unsigned(result.bits())
        };
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn constexpr_definition(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if !function.instantiated.get()
            && function.base.owner.get().is_some_and(|owner| {
                owner.kind == ScopeKind::Class
                    && !owner.entity.get_as::<ClassEntity>().must().complete.get()
            })
        {
            return Ok(false);
        }
        if function.implicit.get()
            || ((function.defaulted.get() || function.synthesized.get())
                && function.init_opt_slice().is_some())
        {
            return Ok(true);
        }
        if function.instantiated.get() {
            crate::compat::cpp_try!(self.instantiate_definition_ref(function));
            return Ok(!function.scope.is_null() && !function.body.is_null());
        }
        if !function.scope.is_null() && !function.body.is_null() {
            return Ok(true);
        }
        let i = self
            .deferred_constexpr_
            .find(ptr::from_ref(function).cast());
        if i == PointerMap::kMissing || i as usize >= self.deferred_.len() {
            return Ok(false);
        }
        let body = self.deferred_.at(i as usize);
        let Some(body_function) = body.function else {
            return Ok(false);
        };
        let Some(body_ast) = body.body else {
            return Ok(false);
        };
        if !ptr::eq(body_function.as_ref(), function)
            || body.member.is_some()
            || function.templated.get()
        {
            return Ok(false);
        }
        let mut cleared = body;
        cleared.body = None;
        cleared.parameters = None;
        cleared.function = None;
        cleared.member = None;
        cleared.r#type = None;
        self.deferred_.set_at(i as usize, cleared);
        let saved_template = self.template_depth_.get();
        self.template_depth_.set(0);
        let parent_scope = body.parent.must();
        let reserved = crate::compat::cpp_try!(self.reserved_wrapper(body_ast.get(), parent_scope));
        if reserved {
            body_function.unanalyzed_body().set(true);
        }
        crate::compat::cpp_try!(self.wrapper_body(
            body_function,
            body.r#type,
            (body.parameters, body_ast),
            body.print,
            body.parent,
            reserved,
        ));
        self.template_depth_.set(saved_template);
        Ok(!function.body.is_null())
    }

    #[inline(never)]
    pub(super) fn constant_initialization(
        &self,
        variable: &'a VariableEntity,
        initializer: Option<&'a Initializer>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut value = None;
        Ok(
            if crate::compat::cpp_try!(interpreter.initialize(
                variable,
                initializer,
                &mut value,
                false,
                variable.is_constinit().get(),
            )) {
                value
            } else {
                None
            },
        )
    }

    #[inline(never)]
    pub fn constant_scalar_initializer(
        &self,
        expr: Node<'a, Expr>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        const kNoScalarInitializer: u32 = PointerMap::kMissing - 1;

        let Some(facts) = expr.get().facts.get() else {
            return Ok(None);
        };
        if facts.r#type.is_null() || self.deferred_reserved_call() {
            return Ok(None);
        }
        let direct = WithoutParentheses(expr);
        if direct.kind == ExprKind::Call
            && let Some(direct_facts) = direct.get().facts.get()
            && direct_facts.flags() & (kIntrinsic | kFolded) == 0
            && direct_facts.flags() & kDirectCall != 0
            && let Some(function) = direct_facts.entity.get_as::<FunctionEntity>()
            && function.builtin.get() == BuiltinFunction::None
            && !ConstantInterpreter::constexpr_candidate(function)
        {
            return Ok(None);
        }
        let key = expr.as_ptr().cast_const().cast();
        let found = self.scalar_initializer_index_.find(key);
        if found != PointerMap::kMissing {
            return Ok(if found == kNoScalarInitializer {
                None
            } else {
                Some(self.scalar_initializers_.at(found as usize))
            });
        }
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let value = crate::compat::cpp_try!(interpreter.evaluate_initializer(expr));
        if !interpreter.met_incomplete_class() {
            if let Some(published) = value {
                crate::compat::cpp_try!(
                    self.scalar_initializer_index_
                        .set(key, self.scalar_initializers_.len() as u32)
                );
                crate::compat::cpp_try!(self.scalar_initializers_.push(published));
            } else {
                crate::compat::cpp_try!(
                    self.scalar_initializer_index_
                        .set(key, kNoScalarInitializer)
                );
            }
        }
        Ok(value)
    }

    pub(super) fn record_fixed_class_initializer(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        initializer: &'a Initializer,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let var_type = variable.as_ref().base.r#type.get().must();
        let cls = var_type.unqualified_type().class_entity().must();
        if templated_class_scope(cls.scope.get()) {
            return Ok(());
        }
        let expression = initializer.expression.get();
        if initializer.kind == InitializerKind::Assign
            && let Some(cast) = expression.and_then(Node::downcast::<FunctionalCastExpr>)
        {
            if !cast.arguments.is_empty()
                || cast
                    .get()
                    .braced
                    .get()
                    .is_some_and(|braced| !braced.elements.is_empty())
            {
                return Ok(());
            }
            let spec_type =
                crate::compat::cpp_try!(self.specifiers_type(&cast.get().r#type, scope));
            let spec_cls = spec_type.and_then(|ty| ty.unqualified_type().class_entity());
            if !spec_cls.is_some_and(|spec_cls| ptr::eq(spec_cls, cls)) {
                return Ok(());
            }
        } else if !expression
            .and_then(Node::downcast::<BracedInitList>)
            .is_some_and(|list| list.elements.is_empty())
        {
            return Ok(());
        }
        let location = initializer.location;
        let Some(constructor) = crate::compat::cpp_try!(self.default_constructor(cls, location))
        else {
            return Ok(());
        };
        if (!constructor.implicit.get() && !constructor.public_special_access.get())
            || !crate::compat::cpp_try!(self.constexpr_constructor(Some(constructor.as_ref()), 0))
        {
            return Ok(());
        }
        let depth = self.template_depth_.get();
        self.template_depth_.set(0);
        crate::compat::cpp_try!(self.initialize_variable(
            variable,
            var_type,
            initializer,
            scope,
            location,
        ));
        crate::compat::cpp_try!(self.record_constant_initializer(
            variable.as_in_arena(),
            Some(initializer),
            Some(scope),
        ));
        self.template_depth_.set(depth);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn record_constant_initializer(
        &self,
        variable: InArena<'a, VariableEntity>,
        initializer: Option<&'a Initializer>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let declaration = variable.as_ref();
        if declaration.member.get() {
            return Ok(());
        }
        let mut initialized: Option<&'a ConstValue> = None;
        let immediate = declaration
            .constructor
            .get()
            .is_some_and(|ctor| ctor.is_consteval().get())
            && !self.immediate_context()
            && self.unevaluated_.get() == 0;
        if (declaration.is_constinit().get() || immediate) && self.semantic() {
            if immediate
                && self.outstanding_immediate_names_.get() != 0
                && let Some(init) = initializer
            {
                if let Some(expression) = init.expression.get() {
                    crate::compat::cpp_try!(self.allow_immediate_names(Some(expression)));
                }
                for i in 0..init.arguments.len() {
                    crate::compat::cpp_try!(
                        self.allow_immediate_names(init.arguments.get(i).must().get(),)
                    );
                }
            }
            initialized =
                crate::compat::cpp_try!(self.constant_initialization(declaration, initializer));
            let Some(init_value) = initialized else {
                return Err(Self::error(
                    self,
                    initializer.map_or(0, |init| init.location),
                    Message::new(if immediate {
                        c"an immediate constructor invocation is not a constant expression"
                    } else {
                        c"a __constinit variable is not constant-initialized"
                    }),
                ));
            };
            crate::compat::cpp_try!(self.set_evaluated(declaration, init_value));
        }
        let r#type = declaration.base.r#type.get().must();
        // C23's checked array initializer supplies storage without
        // publishing an array as a named constant value.
        if self.c_source_.get() && declaration.is_constexpr.get() && r#type.kind == TypeKind::Array
        {
            return Ok(());
        }
        let reference = r#type.is_reference();
        let object = if reference {
            r#type.element_type().must()
        } else {
            r#type
        };
        let expr = SingleInitializer(initializer);
        let mut kind = IntegralKind::new(0, false, false, false);
        let const_integral = !reference
            && object.cv & kConst != 0
            && object.cv & kVolatile == 0
            && IntegralKindOf(object, &mut kind);
        if !declaration.is_constexpr.get() && !const_integral && !reference {
            return Ok(());
        }
        if !self.semantic() {
            if !IntegralKindOf(object, &mut kind)
                || object.cv & kConst == 0
                || object.cv & kVolatile != 0
            {
                return Ok(());
            }
            let Some(expr) = expr else {
                return Ok(());
            };
            declaration.constant.set(ConstantState::Evaluating);
            let mut value = Constant::zero();
            let inner = WithoutParentheses(expr);
            let constant;
            // Kind Id exactly, as the C++ tests: a reference bound to a
            // concept-id (kind Concept) is evaluated as an expression.
            if reference
                && inner.kind == ExprKind::Id
                && let Some(id) = inner.downcast::<IdExpr>()
            {
                let found = crate::compat::cpp_try!(self.lookup_name(
                    id.get().name.get().must().get(),
                    scope.must(),
                    LookupFilter::Ordinary,
                ))
                .binding;
                let designated =
                    found.and_then(|binding| binding.as_ref().entity.get_as::<VariableEntity>());
                constant = match designated {
                    Some(target) => {
                        crate::compat::cpp_try!(self.variable_constant(target, &mut value))
                    }
                    None => false,
                };
            } else {
                constant = crate::compat::cpp_try!(self.constant_value(
                    Some(expr),
                    scope,
                    &mut value,
                    false,
                ));
            }
            declaration.constant.set(ConstantState::None);
            if !constant {
                return Ok(());
            }
            let value_type = value.r#type.must();
            if (IsScopedEnumeration(object) || IsScopedEnumeration(value_type))
                && !ptr::eq(value_type.unqualified_type(), object.unqualified_type())
            {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(c"a scoped enumeration value does not convert implicitly"),
                ));
            }
            if object.unqualified_type().kind == TypeKind::Enum
                && !ptr::eq(value_type.unqualified_type(), object.unqualified_type())
            {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(c"an integer does not convert implicitly to an enumeration"),
                ));
            }
            ConstantCell::set_in_arena(
                variable,
                |v| &v.value,
                Constant {
                    bits: ConvertIntegral(value.bits, kind),
                    r#type: Some(object.unqualified_type()),
                },
            );
            declaration.constant.set(ConstantState::Value);
            return Ok(());
        }
        declaration.constant.set(ConstantState::Evaluating);
        let mut interpreter = crate::compat::cpp_try!(ConstantInterpreter::new(self));
        let mut value: Option<&'a ConstValue> = None;
        let constant = initialized.is_some()
            || crate::compat::cpp_try!(interpreter.initialize(
                declaration,
                initializer,
                &mut value,
                true,
                false,
            ));
        if initialized.is_some() {
            value = initialized;
        }
        declaration.constant.set(ConstantState::None);
        if reference
            && declaration.is_constexpr.get()
            && expr.is_some_and(|expr| WithoutParentheses(expr).kind == ExprKind::Conditional)
        {
            crate::compat::cpp_try!(
                self.stored_references_
                    .set(ptr::from_ref(declaration).cast(), 1)
            );
        }
        let mut held = object;
        while held.kind == TypeKind::Array {
            held = held.element_type().must();
        }
        if interpreter.met_incomplete_class()
            && declaration.is_constexpr.get()
            && self.class_depth_.get() != 0
            && declaration.base.owner.get().must().kind == ScopeKind::Class
            && (held.unqualified_type().kind == TypeKind::MemberPointer
                || held.unqualified_type().kind == TypeKind::Class)
        {
            declaration.constant_deferred().set(true);
            crate::compat::cpp_try!(self.deferred_.push(DeferredBody {
                function: None,
                r#type: None,
                parameters: None,
                body: None,
                print: scope,
                parent: scope,
                member: None,
                constant: Some(variable),
            }));
            return Ok(());
        }
        if !constant {
            if declaration.is_constexpr.get() {
                let failure = interpreter.failure();
                return Err(Self::error(
                    self,
                    if failure.is_some() {
                        interpreter.failure_location()
                    } else {
                        initializer.map_or(0, |init| init.location)
                    },
                    failure.unwrap_or_else(|| {
                        Message::new(c"a constexpr variable is not constant-initialized")
                    }),
                ));
            }
            return Ok(());
        }
        if let Some(evaluated) = value {
            let whole = evaluated.kind() == ValueKind::Integer && HeldAsConstant(evaluated);
            if reference || !whole || evaluated.flags() & kValueZeroed != 0 {
                crate::compat::cpp_try!(self.set_evaluated(declaration, evaluated));
            }
            declaration.constant.set(ConstantState::Object);
            if !reference && whole {
                ConstantCell::set_in_arena(
                    variable,
                    |v| &v.value,
                    Constant {
                        bits: evaluated.bits(),
                        r#type: evaluated.r#type(),
                    },
                );
                declaration.constant.set(ConstantState::Value);
            }
        } else {
            // `initialize(..., transient = true, ...)` skipped publishing a
            // non-zeroed single-word integer into the permanent semantic arena;
            // read its scalar bits and type from the interpreter's scratch slot.
            let evaluated = interpreter.transient_value();
            declaration.constant.set(ConstantState::Object);
            if !reference && evaluated.kind == ValueKind::Integer && HeldAsConstant(&evaluated) {
                ConstantCell::set_in_arena(
                    variable,
                    |v| &v.value,
                    Constant {
                        bits: evaluated.bits(),
                        r#type: evaluated.r#type(),
                    },
                );
                declaration.constant.set(ConstantState::Value);
            }
        }
        Ok(())
    }

    pub(super) fn decltype_result(
        &self,
        operand: Node<'a, Expr>,
        facts: &'a ExprFacts,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if (operand.kind == ExprKind::Id || operand.kind == ExprKind::Member)
            && let Some(entity) = facts.entity.handle()
        {
            if let Some(variable) = entity.downcast::<VariableEntity>() {
                if let Some(binding) = variable.downcast::<BindingEntity>() {
                    return Ok(binding.get().referenced.get());
                }
                if variable.is_template_parameter_object() {
                    return Ok(Some(
                        variable.get().base.r#type.get().must().unqualified_type(),
                    ));
                }
            }
            return Ok(entity.get().r#type.get());
        }
        if facts.category() == ValueCategory::LValue {
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.reference(facts.r#type.get().must(), false)
            )));
        }
        if facts.category() == ValueCategory::XValue {
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.reference(facts.r#type.get().must(), true)
            )));
        }
        Ok(facts.r#type.get())
    }

    #[inline(never)]
    pub(super) fn decltype_type(
        &self,
        operand: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let operand_node = operand.must();
        let scope_node = scope.must();
        let mut expr = operand_node;
        let mut parenthesized = false;
        while let Some(paren) = expr.downcast::<ParenExpr>() {
            expr = paren.get().inner.get();
            parenthesized = true;
        }
        if self.template_depth_.get() != 0 && expr.kind != ExprKind::Id {
            return self.dependent_expression(
                operand_node,
                scope_node,
                false,
                (None, self.semantic()),
                None,
                false,
            );
        }
        // The kind is tested exactly, as the C++ does: a concept-id (kind
        // Concept) shares IdExpr's record but is typed as an expression below.
        if expr.kind == ExprKind::Id
            && let Some(identifier) = expr.downcast::<IdExpr>()
        {
            return self.decltype_identifier(
                operand_node,
                scope_node,
                expr,
                identifier,
                parenthesized,
            );
        }
        if self.semantic() && self.template_depth_.get() == 0 {
            let mut call = expr;
            while let Some(binary) = call.downcast::<BinaryExpr>() {
                if binary.op != TokenKind::OP_COMMA {
                    break;
                }
                call = WithoutParentheses(binary.get().right.get().must());
            }
            let facts = crate::compat::cpp_try!(self.with_body_context_if_null(
                BodyContext::zeroed,
                || -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
                    let saved_call = self.decltype_call_.get();
                    self.decltype_call_.set(
                        if call.kind == ExprKind::Call || call.kind == ExprKind::BuiltinTrait {
                            Some(call)
                        } else {
                            None
                        },
                    );
                    self.unevaluated_
                        .set(self.unevaluated_.get().wrapping_add(1));
                    let facts =
                        crate::compat::cpp_try!(self.typed_value(Some(operand_node), scope_node));
                    self.unevaluated_
                        .set(self.unevaluated_.get().wrapping_sub(1));
                    self.decltype_call_.set(saved_call);
                    Ok(facts)
                },
            ));
            let Some(facts) = facts else {
                return Ok(None);
            };
            if call.kind != ExprKind::Call && call.kind != ExprKind::BuiltinTrait {
                crate::compat::cpp_try!(
                    self.check_temporary_destruction(Some(facts), operand_node.location)
                );
            }
            if !parenthesized
                && expr.kind == ExprKind::Member
                && let Some(entity) = facts.entity.get()
                && entity.kind() == EntityKind::Variable
            {
                return Ok(entity.r#type.get());
            }
            if facts.category() == ValueCategory::LValue {
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.reference(facts.r#type.get().must(), false)
                )));
            }
            if facts.category() == ValueCategory::XValue {
                return Ok(Some(crate::compat::cpp_try!(
                    self.types_.reference(facts.r#type.get().must(), true)
                )));
            }
            return Ok(facts.r#type.get());
        }
        let mut evaluator = ConstantEvaluator::new(self, Some(scope_node));
        let mut r#type = None;
        if !crate::compat::cpp_try!(evaluator.type_of(operand_node, &mut r#type)) {
            return Err(Self::error(
                self,
                operand_node.location,
                Message::new(c"unsupported decltype operand"),
            ));
        }
        Ok(r#type)
    }

    fn decltype_identifier(
        &self,
        operand_node: Node<'a, Expr>,
        scope_node: ArenaNode<'a, Scope>,
        expr: Node<'a, Expr>,
        identifier: Node<'a, IdExpr>,
        parenthesized: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let armed = self.template_depth_.get() != 0;
        let saved_probe = self.fixed_access_probe_.get();
        let saved_probe_depth = self.fixed_access_depth_.get();
        if armed {
            self.fixed_access_probe_.set(Some(false));
            self.fixed_access_depth_
                .set(self.instantiation_depth_.get());
        }
        let result = self.lookup_name(
            identifier.get().name.get().must().get(),
            scope_node,
            LookupFilter::Ordinary,
        );
        let access_dependent = if armed {
            let hit = self.fixed_access_probe_.get().unwrap_or(false);
            self.fixed_access_probe_.set(saved_probe);
            self.fixed_access_depth_.set(saved_probe_depth);
            hit
        } else {
            false
        };
        let result = crate::compat::cpp_try!(result);
        if self.failed() {
            return Ok(None);
        }
        let binding = result.binding;
        if self.template_depth_.get() != 0
            && self.semantic()
            && (access_dependent || {
                let binding = binding.must();
                binding.declared_in.get().is_some_and(|declared_in| {
                    declared_in.kind == ScopeKind::Class
                        && (binding.access.get() != Access::Public
                            || self
                                .last_prefix_
                                .get()
                                .scope
                                .is_some_and(|ps| !ptr::eq(ps.get(), declared_in)))
                })
            })
        {
            self.fixed_access_probe_.set(Some(access_dependent));
            self.fixed_access_depth_
                .set(self.instantiation_depth_.get());
            let ty = self.dependent_expression(
                operand_node,
                scope_node,
                false,
                (None, true),
                None,
                false,
            );
            self.fixed_access_probe_.set(saved_probe);
            self.fixed_access_depth_.set(saved_probe_depth);
            return ty;
        }
        if self.template_depth_.get() != 0
            && (self.last_prefix_.get().dependent.is_some()
                || binding
                    .must()
                    .entity
                    .get()
                    .is_some_and(|entity| entity.kind() == EntityKind::TemplateParameter))
        {
            return self.dependent_decltype(operand_node, scope_node);
        }
        let binding = binding.must();
        let mut r#type: &'a Type;
        match binding.kind {
            BindingKind::Variable => {
                let entity = binding.as_ref().entity.handle().must();
                r#type = entity.get().r#type.get().must();
                let variable = entity.cast::<VariableEntity>();
                if !parenthesized && variable.is_template_parameter_object() {
                    return Ok(Some(r#type.unqualified_type()));
                }
                if parenthesized
                    && variable.member.get()
                    && crate::compat::cpp_try!(
                        self.implicit_object(
                            entity
                                .get()
                                .owner
                                .get()
                                .must()
                                .entity
                                .get_as::<ClassEntity>()
                                .must()
                        )
                    )
                {
                    let object = self.body_this_type().must().element_type().must();
                    let mask = if variable.is_mutable.get() {
                        !kConst
                    } else {
                        u8::MAX
                    };
                    r#type =
                        crate::compat::cpp_try!(self.types_.qualified(r#type, object.cv & mask));
                }
                if let Some(structured) = variable.downcast::<BindingEntity>() {
                    r#type = structured.get().referenced.get().must();
                    if parenthesized && r#type.is_reference() {
                        r#type = r#type.element_type().must();
                    }
                }
            }
            BindingKind::Parameter => {
                r#type = binding.as_ref().r#type.get().must();
                if r#type.kind == TypeKind::Expansion {
                    r#type = r#type.element_type().must();
                }
            }
            BindingKind::Function => {
                let name = identifier.get().name.get().must().get();
                let last = name.last_component();
                let uses = self.names_.dependent_uses();
                let values = self.names_.value_parameter_uses();
                let functions = result.functions;
                let set = if last.has_arguments {
                    crate::compat::cpp_try!(
                        self.explicit_specializations(last, functions, scope_node,)
                    )
                } else {
                    functions
                };
                if self.failed() {
                    return Ok(None);
                }
                let function = if let Some(set) = set {
                    set.as_ref()
                        .binding
                        .get()
                        .must()
                        .entity
                        .get_as::<FunctionEntity>()
                        .must()
                } else {
                    binding.as_ref().entity.get_as::<FunctionEntity>().must()
                };
                if last.has_arguments
                    && self.template_depth_.get() != 0
                    && (self.dependent_type(function.base.r#type.get().must())
                        || ((self.cxx14_.get() || function.placeholder_result.get())
                            && (self.names_.dependent_uses() != uses
                                || self.names_.value_parameter_uses() != values)))
                {
                    return self.dependent_decltype(operand_node, scope_node);
                }
                if set.is_some_and(|s| !s.next.is_null()) || function.templated.get() {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.location,
                        Message::new(c"decltype of an overloaded function"),
                        false,
                    ));
                    return Ok(None);
                }
                if self.semantic() && self.template_depth_.get() == 0 {
                    if !crate::compat::cpp_try!(self.require_deduced(function, expr.location)) {
                        return Ok(None);
                    }
                } else if self.cxx17_.get() {
                    crate::compat::cpp_try!(self.function_nothrow(function));
                }
                r#type = function.base.r#type.get().must().canonical_type();
            }
            BindingKind::Enumerator => {
                return Ok(binding
                    .as_ref()
                    .entity
                    .get_as::<EnumeratorEntity>()
                    .must()
                    .value
                    .get()
                    .r#type);
            }
            _ => {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"decltype operand is not an expression"),
                    false,
                ));
                return Ok(None);
            }
        }
        if self.template_depth_.get() != 0
            && (binding.kind == BindingKind::Variable || binding.kind == BindingKind::Parameter)
            && self.dependent_type(r#type)
        {
            return self.dependent_decltype(operand_node, scope_node);
        }
        if parenthesized
            && self.body_field(|body| &body.lambda).flatten().is_some()
            && (binding.kind == BindingKind::Variable || binding.kind == BindingKind::Parameter)
        {
            r#type = crate::compat::cpp_try!(
                self.captured_type(binding.as_ref().entity.handle().must(), r#type,)
            );
        }
        Ok(Some(if parenthesized {
            crate::compat::cpp_try!(self.types_.reference(r#type, false))
        } else {
            r#type
        }))
    }
}

/// Safe entry points for the scalar floating policy, forwarding directly to
/// `constant_floating_cpp`.
pub(super) mod floating_payload {
    use crate::compat::BadAlloc;
    use crate::compat::node::Must as _;
    use crate::constant_floating_cpp as policy;
    use crate::constant_values_h::ConstValueDraft;
    use crate::semantic_types_h::Type;
    use crate::token_kind_h::TokenKind;

    pub fn Binary128Zero(value: &ConstValueDraft<'_>) -> bool {
        policy::binary128_zero(value)
    }

    pub fn ConstantFloatingSignaling(value: &ConstValueDraft<'_>) -> Result<bool, BadAlloc> {
        policy::floating_signaling(value)
    }

    #[inline(never)]
    pub fn CStaticFloatingZeroDivision<'a>(
        left: &ConstValueDraft<'a>,
        right: &ConstValueDraft<'a>,
        result: &mut ConstValueDraft<'a>,
    ) -> Result<bool, BadAlloc> {
        let next = policy::static_floating_zero_division(left, right, || left.r#type().must())?;
        let Some(next) = next else {
            return Ok(false);
        };
        *result = next;
        Ok(true)
    }

    #[inline(never)]
    pub fn ConstantSine<'a>(value: &ConstValueDraft<'a>) -> Result<ConstValueDraft<'a>, BadAlloc> {
        policy::constant_sine(value, || value.r#type().must())
    }

    #[inline(never)]
    pub fn ConvertBinary128<'a>(
        value: &mut ConstValueDraft<'a>,
        target: &'a Type,
    ) -> Result<bool, BadAlloc> {
        let next = policy::convert_binary128(value, target, || value.r#type().must())?;
        let Some(next) = next else {
            return Ok(false);
        };
        *value = next;
        Ok(true)
    }

    pub fn Binary128Fits<'a>(
        value: &ConstValueDraft<'a>,
        target: &'a Type,
    ) -> Result<bool, BadAlloc> {
        policy::binary128_fits(value, target)
    }

    pub fn Binary128Operation<'a>(
        operation: TokenKind,
        r#type: Option<&'a Type>,
        left: &ConstValueDraft<'a>,
        right: &ConstValueDraft<'a>,
        result: &mut ConstValueDraft<'a>,
    ) -> Result<bool, BadAlloc> {
        let next = policy::binary128_operation(operation, r#type, left, right)?;
        let Some(next) = next else {
            return Ok(false);
        };
        *result = next;
        Ok(true)
    }

    pub fn Binary128Comparison(
        operation: TokenKind,
        left: &ConstValueDraft<'_>,
        right: &ConstValueDraft<'_>,
    ) -> bool {
        policy::binary128_comparison(operation, left, right)
    }
}
