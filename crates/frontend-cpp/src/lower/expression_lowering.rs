//! Source-order translation of dev/src/lower/expression_lowering.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{FloatingLiteralExpr, SizeofExpr};
use super::entity_records_h::ClassEntity;
use super::expression_facts_h::{kRuntimeSize, kRuntimeSizeOperand, kRuntimeTypeEvaluation};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{BaseAccess, FunctionLowering, Place, RValue, ThrowScanItem};
use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_types_h::{Type, TypeKind, ValueKind};
use super::program_lowering_h::LoweringError;
use super::target_model_h::{bit_int_alignment, is_aarch64, is_wasm, needs_aggregate_shape};
use crate::ast_expressions_h::{IsChainable, IsComparisonOperator, WithoutParentheses};
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node};
use crate::compat::vector;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn this_pointer(&self, location: u32) -> Result<Value, EmissionFailure> {
        if self.this_slot_.get() == kNoId {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"`this` outside a non-static member function",
            ))
            .into());
        }
        let mut holder: Place = crate::compat::zeroed::zeroed();
        holder.storage = Value::slot(self.this_slot_.get());
        let pointer = self.program_.pointer_type();
        let value = crate::compat::cpp_try!(self.load(pointer, &holder)).value;
        if self.tables_pending_.get() || self.vtt_param_.get().kind != ValueKind::None {
            crate::compat::cpp_try!(self.this_values_.push(value));
        }
        Ok(value)
    }

    #[inline(never)]
    pub fn to_base(
        &self,
        mut object: Value,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        location: u32,
        access: BaseAccess,
    ) -> Result<Value, EmissionFailure> {
        if ptr::eq(from, to) {
            return Ok(object);
        }
        let route = crate::compat::cpp_try!(self.lowering_.base_route(from, to, location));
        let mut offset = route.offset;
        if let Some(via) = route.via {
            if access == BaseAccess::Nullable {
                let pointer = RValue {
                    value: object,
                    r#type: self.program_.pointer_type(),
                };
                return Ok(crate::compat::cpp_try!(
                    self.virtual_base_pointer(&pointer, from, to, false, location)
                )
                .value);
            }
            if access == BaseAccess::Complete {
                offset = offset.wrapping_add(crate::compat::cpp_try!(
                    self.lowering_.virtual_base_offset(from, via)
                ));
            } else {
                object = crate::compat::cpp_try!(self.virtual_base_address(object, from, via));
            }
        }
        let displacement =
            crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), offset));
        Ok(crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            0,
            object,
            &displacement,
        ))
        .value)
    }
}

use super::ast_expressions_h::{
    BinaryExpr, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind, FunctionalCastExpr,
    MemberExpr, SubscriptExpr,
};
use super::expression_facts_h::{
    ConversionForm, ValueCategory, kBoundMember, kOperatorCall, kReferenceCast, kRuntimeCheck,
};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};

fn BindsDirectly(operand: Node<'_, Expr>) -> bool {
    let Some(conversion) = operand.get().facts.get().must().conversion.borrow() else {
        return true;
    };
    conversion.form == ConversionForm::Reference
        && !conversion.temporary
        && conversion.constructor.is_null()
}

fn ReferenceCastOperand<'a>(expr: Node<'a, Expr>) -> Option<Node<'a, Expr>> {
    if let Some(cast) = expr.downcast::<CastExpr>() {
        return cast.get().operand.get();
    }
    if let Some(cast) = expr.downcast::<FunctionalCastExpr>() {
        if let Some(braced) = cast.get().braced.get() {
            return Some(braced.upcast());
        }
        return if cast.arguments.len() == 1 {
            cast.get().arguments.get(0).must().get()
        } else {
            None
        };
    }
    if let Some(call) = expr.downcast::<CallExpr>() {
        return if call.get().callee.get().must().facts.is_null() && call.arguments.len() == 1 {
            call.get().arguments.get(0).must().get()
        } else {
            None
        };
    }
    None
}

fn CastTemporaryOperand<'a>(e: Node<'a, Expr>) -> Option<Node<'a, Expr>> {
    if e.get().facts.get().must().flags() & (kReferenceCast | kRuntimeCheck) != kReferenceCast {
        return None;
    }
    let operand = ReferenceCastOperand(e)?;
    let binding = WithoutParentheses(operand)
        .get()
        .facts
        .get()
        .must()
        .conversion
        .borrow()?;
    if binding.form == ConversionForm::Reference
        && (!binding.constructor.is_null() || binding.temporary)
    {
        Some(operand)
    } else {
        None
    }
}

fn ArrayOperand<'a>(expr: Node<'a, SubscriptExpr>) -> Option<Node<'a, Expr>> {
    for operand in [expr.get().base.get(), expr.get().index.get()] {
        let Some(operand) = operand else {
            continue;
        };
        if WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .and_then(|facts| facts.r#type.get())
            .is_some_and(|ty| ty.kind == SemanticKind::Array)
        {
            return Some(operand);
        }
    }
    None
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn extension_path(&self, mut expr: Node<'u, Expr>) -> Result<(), EmissionFailure> {
        let binding = WithoutParentheses(expr)
            .get()
            .facts
            .get()
            .must()
            .conversion
            .borrow();
        if let Some(binding) = binding
            && (!binding.constructor.is_null()
                || (binding.form == ConversionForm::Reference && binding.temporary))
        {
            return Ok(());
        }
        loop {
            let e = WithoutParentheses(expr);
            let facts = e.get().facts.get().must();
            let ty = facts.r#type.get().must();
            if facts.category() == ValueCategory::PRValue
                && !ty.is_reference()
                && (ty.unqualified_type().class_entity().is_some()
                    || (ty.kind == SemanticKind::Array
                        && (e.kind == ExprKind::FunctionalCast || e.kind == ExprKind::BracedInit)))
            {
                crate::compat::cpp_try!(self.persistent_path_.push(e));
                return Ok(());
            }
            if e.kind == ExprKind::BracedInit && ty.is_reference() {
                expr = e
                    .cast::<BracedInitList>()
                    .get()
                    .elements
                    .get(0)
                    .must()
                    .get()
                    .must();
            } else if let Some(member) = e.downcast::<MemberExpr>()
                && member.op == super::token_kind_h::TokenKind::OP_DOT
                && facts.flags() & kOperatorCall == 0
            {
                expr = member.get().base.node().must();
            } else if let Some(binary) = e.downcast::<BinaryExpr>()
                && binary.op == super::token_kind_h::TokenKind::OP_DOTSTAR
                && facts.flags() & (kOperatorCall | kBoundMember) == 0
            {
                expr = binary.get().left.get().must();
            } else if let Some(sub) = e.downcast::<SubscriptExpr>()
                && facts.flags() & kOperatorCall == 0
                && let Some(array) = ArrayOperand(sub)
            {
                expr = array;
            } else if let Some(made) = CastTemporaryOperand(e) {
                crate::compat::cpp_try!(self.persistent_path_.push(WithoutParentheses(made)));
                return Ok(());
            } else if facts.flags() & kReferenceCast != 0
                && facts.target().is_some_and(SemanticType::is_reference)
                && let Some(operand) = ReferenceCastOperand(e)
                && BindsDirectly(WithoutParentheses(operand))
            {
                expr = operand;
            } else if let Some(cond) = e.downcast::<ConditionalExpr>()
                && facts.category() != ValueCategory::PRValue
            {
                crate::compat::cpp_try!(self.extension_path(cond.get().then_expr.get().must()));
                expr = cond.get().else_expr.get().must();
            } else if let Some(binary) = e.downcast::<BinaryExpr>()
                && binary.op == super::token_kind_h::TokenKind::OP_COMMA
                && facts.flags() & kOperatorCall == 0
            {
                expr = binary.get().right.get().must();
            } else {
                return Ok(());
            }
        }
    }

    pub fn binding_temporary(&self, expr: Option<Node<'u, Expr>>) -> Option<&'u SemanticType> {
        let expr = expr?;
        let binding = WithoutParentheses(expr)
            .get()
            .facts
            .get()
            .must()
            .conversion
            .borrow();
        if Self::conversion_function(binding) {
            let returned = binding
                .must()
                .constructor
                .borrow()
                .must()
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            return if !returned.is_reference() && Self::destroyed_temporary(returned) {
                Some(returned)
            } else {
                None
            };
        }
        if let Some(binding) = binding
            && !binding.constructor.is_null()
            && let Some(result) = binding.result.borrow()
            && Self::destroyed_temporary(result)
        {
            return Some(result);
        }
        let operand = if binding.is_none_or(|b| b.constructor.is_null() && !b.temporary) {
            CastTemporaryOperand(WithoutParentheses(expr))
        } else {
            None
        };
        if operand.is_some() {
            self.binding_temporary(operand)
        } else {
            None
        }
    }

    pub fn extends_temporary(&self, expr: Node<'u, Expr>) -> Result<bool, EmissionFailure> {
        if self.binding_temporary(Some(expr)).is_some() {
            return Ok(true);
        }
        let mark = self.persistent_path_.len();
        crate::compat::cpp_try!(self.extension_path(expr));
        let mut found = false;
        let mut i = mark;
        while i < self.persistent_path_.len() && !found {
            let e = self.persistent_path_.at(i);
            found = Self::destroyed_temporary(e.get().facts.get().must().r#type.get().must())
                || Self::destroyed_list_array(e)
                || self.binding_temporary(Some(e)).is_some();
            i += 1;
        }
        self.persistent_path_.truncate(mark);
        Ok(found)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn to_derived(
        &self,
        object: Value,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let offset = crate::compat::cpp_try!(self.lowering_.base_offset(to, from, location));
        if offset == 0 {
            return Ok(object);
        }
        let offset = crate::compat::cpp_try!(
            self.integer(Type::scalar(TypeKind::I64), 0u64.wrapping_sub(offset))
        );
        Ok(
            crate::compat::cpp_try!(self.index(Type::scalar(TypeKind::I8), 0, object, &offset))
                .value,
        )
    }

    #[inline(never)]
    pub fn pointer_to_base(
        &self,
        value: &RValue,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        location: u32,
        nonnull: bool,
        reserve: bool,
    ) -> Result<RValue, EmissionFailure> {
        if ptr::eq(from, to) {
            return Ok(*value);
        }
        let route = crate::compat::cpp_try!(self.lowering_.base_route(from, to, location));
        if route.via.is_some() {
            if !nonnull && reserve {
                crate::compat::cpp_try!(self.generated_slot(
                    super::lowir_local_kinds_h::SlotKind::Basecast,
                    self.program_.pointer_type(),
                ));
            }
            return self.virtual_base_pointer(value, from, to, nonnull, location);
        }
        self.adjusted_pointer(value, route.offset, route.offset != 0 && !nonnull)
    }

    pub fn pointer_to_derived(
        &self,
        value: &RValue,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        location: u32,
        nonnull: bool,
    ) -> Result<RValue, EmissionFailure> {
        let offset = crate::compat::cpp_try!(self.lowering_.base_offset(to, from, location));
        if offset == 0 {
            return Ok(*value);
        }
        self.adjusted_pointer(value, 0u64.wrapping_sub(offset), !nonnull)
    }

    pub fn adjusted_pointer(
        &self,
        value: &RValue,
        delta: u64,
        null_test: bool,
    ) -> Result<RValue, EmissionFailure> {
        use super::lowir_local_kinds_h::BlockKind;
        use super::lowir_local_kinds_h::SlotKind;
        use super::lowir_types_h::ComparePredicate;
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = Type::scalar(TypeKind::I64);
        let mut adjusted = RValue {
            r#type: value.r#type,
            value: Value::none(),
        };
        if !null_test {
            let offset = crate::compat::cpp_try!(self.integer(i64, delta));
            adjusted.value = crate::compat::cpp_try!(self.index(i8, 0, value.value, &offset)).value;
            return Ok(adjusted);
        }
        let pointer = self.program_.pointer_type();
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Basecast, pointer)
        ));
        let null_block = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastNull));
        let adjust = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastEnd));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        let absent =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, pointer, value, &zero));
        crate::compat::cpp_try!(self.branch(&absent, null_block, adjust));
        crate::compat::cpp_try!(self.place(null_block));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        crate::compat::cpp_try!(self.store(pointer, &zero, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(adjust));
        let offset = crate::compat::cpp_try!(self.integer(i64, delta));
        adjusted.value = crate::compat::cpp_try!(self.index(i8, 0, value.value, &offset)).value;
        crate::compat::cpp_try!(self.store(pointer, &adjusted, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        self.load(pointer, &result)
    }
}

fn IsSigned(ty: &SemanticType) -> bool {
    let mut kind = super::integral_arithmetic_h::IntegralKind::new(0, false, false, false);
    super::integral_arithmetic_h::IntegralKindOf(ty, &mut kind) && kind.is_signed && kind.bits > 1
}

fn signed_no_wrap(code: super::lowir_types_h::BinaryOp, storage: Type, is_unsigned: bool) -> u8 {
    use super::lowir_types_h::{BinaryOp, IF_NO_WRAP};
    let k = storage.kind();
    let arithmetic = code == BinaryOp::Add || code == BinaryOp::Sub || code == BinaryOp::Mul;
    if !is_unsigned && arithmetic && (k == TypeKind::I32 || k == TypeKind::I64) {
        IF_NO_WRAP.0
    } else {
        0
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn arithmetic_op(
        &self,
        token: u32,
        ty: &'u SemanticType,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        use super::lowir_types_h::BinaryOp;
        use super::program_lowering_h::{SoftFloat, SoftFloatOf};
        use super::token_kind_h::TokenKind;
        let op = TokenKind(token as u8);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        let soft = storage.is_object() && SoftFloatOf(ty) != SoftFloat::None;
        let is_unsigned = !storage.is_float() && !soft && !IsSigned(ty);
        let code = match op {
            TokenKind::OP_PLUS => BinaryOp::Add,
            TokenKind::OP_MINUS => BinaryOp::Sub,
            TokenKind::OP_STAR => BinaryOp::Mul,
            TokenKind::OP_DIV => {
                if is_unsigned {
                    BinaryOp::UDiv
                } else {
                    BinaryOp::Div
                }
            }
            TokenKind::OP_MOD => {
                if is_unsigned {
                    BinaryOp::UMod
                } else {
                    BinaryOp::Mod
                }
            }
            TokenKind::OP_AMP => BinaryOp::And,
            TokenKind::OP_BOR => BinaryOp::Or,
            TokenKind::OP_XOR => BinaryOp::Xor,
            TokenKind::OP_LSHIFT => BinaryOp::Shl,
            TokenKind::OP_RSHIFT => {
                if is_unsigned {
                    BinaryOp::UShr
                } else {
                    BinaryOp::Shr
                }
            }
            _ => {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"an operator outside the procedural lowering slice",
                ))
                .into());
            }
        };
        if soft {
            return self.soft_arithmetic(code, SoftFloatOf(ty), left, right);
        }
        let value = crate::compat::cpp_try!(self.binary(
            code,
            storage,
            left,
            right,
            signed_no_wrap(code, storage, is_unsigned),
        ));
        self.normalize_bit_int(&value, ty)
    }
}

use super::ast_expressions_h::{
    BuiltinTraitExpr, KeywordLiteralExpr, LiteralExpr, TypeTraitExpr, UnaryExpr,
};
use super::constant_values_h::{ArgumentPointer, RootKind, ValueKind as ConstKind};
use super::entity_records_h::{
    ConstantState, Entity, EntityKind, EnumeratorEntity, VariableEntity,
};
use super::expression_facts_h::{
    Conversion, ExprFacts, ValueConversion, kBaseCast, kBitField, kDerivedCast, kFolded,
    kImplicitThis, kIntrinsic, kSpecializationQuery, kStaticConstant, kUserConverted, kUserLiteral,
};
use super::function_lowering_h::{ConversionContext, DebugScope};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::gnu_builtins_h::GnuTrait;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{TypeKind as SK, kAtomic, kVolatile};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseCount;
use std::ptr;

fn NonNullPointer(expr: Node<'_, Expr>) -> bool {
    let e = WithoutParentheses(expr);
    if let Some(literal) = e.downcast::<KeywordLiteralExpr>() {
        return literal.keyword == TokenKind::KW_THIS;
    }
    e.downcast::<UnaryExpr>().is_some_and(|unary| {
        unary.op == TokenKind::OP_AMP && unary.base_.facts.get().must().flags() & kOperatorCall == 0
    })
}
fn IsConditional(expr: Node<'_, Expr>) -> bool {
    WithoutParentheses(expr).kind == ExprKind::Conditional
}
fn IsPointerType(ty: &SemanticType) -> bool {
    ty.unqualified_type().kind == SK::Pointer
}
fn IsNullptrType(mut ty: &SemanticType) -> bool {
    ty = ty.unqualified_type();
    ty.kind == SK::Fundamental && ty.fundamental == FundamentalType::NullptrT
}
fn IsBoolType(mut ty: &SemanticType) -> bool {
    ty = ty.unqualified_type();
    ty.kind == SK::Fundamental && ty.fundamental == FundamentalType::Bool
}

fn DecayedType<'u>(
    types: &super::type_table_h::TypeTable<'u>,
    ty: &'u SemanticType,
) -> Result<&'u SemanticType, crate::compat::BadAlloc> {
    if ty.kind == SK::Array {
        return types.pointer(ty.element_type().must());
    }
    if ty.kind == SK::Function {
        return types.pointer(ty);
    }
    Ok(ty.unqualified_type())
}

fn IsLiteralExpression(expr: Node<'_, Expr>) -> bool {
    let e = WithoutParentheses(expr);
    if (e.kind == ExprKind::Id || e.kind == ExprKind::Member)
        && let Some(facts) = e.get().facts.get()
        && facts.flags() & kStaticConstant != 0
    {
        return facts
            .r#type
            .get()
            .is_some_and(|ty| ty.kind == SK::Fundamental && !super::conversions_h::IsFloating(ty));
    }
    if let Some(literal) = e.downcast::<KeywordLiteralExpr>() {
        let keyword = literal.keyword;
        return keyword == TokenKind::KW_TRUE || keyword == TokenKind::KW_FALSE;
    }
    e.kind == ExprKind::Literal
        && e.get()
            .facts
            .get()
            .and_then(|facts| facts.r#type.get())
            .is_some_and(|ty| ty.kind == SK::Fundamental && !super::conversions_h::IsFloating(ty))
}

fn ConvertedType<'u>(
    types: &super::type_table_h::TypeTable<'u>,
    facts: &'u ExprFacts,
) -> Result<&'u SemanticType, crate::compat::BadAlloc> {
    if let Some(conversion) = facts.conversion.borrow()
        && conversion.constructor.is_null()
        && conversion.form != ConversionForm::Reference
        && let Some(result) = conversion.result.borrow()
    {
        return Ok(result.unqualified_type());
    }
    Ok(crate::compat::cpp_try!(DecayedType(types, facts.r#type.get().must())).unqualified_type())
}

fn ComparisonType(operand: Type, common: Type) -> Type {
    if operand.is_integer()
        && common.is_integer()
        && super::lowir_types_h::integer_bits(operand.kind())
            == super::lowir_types_h::integer_bits(common.kind())
    {
        common
    } else {
        operand
    }
}

fn IsSizeQuery(expr: Node<'_, Expr>) -> bool {
    let e = WithoutParentheses(expr);
    if let Some(facts) = e.get().facts.get()
        && (facts.flags() & kSpecializationQuery != 0
            || (e.kind == ExprKind::Sizeof && facts.flags() & kRuntimeSize != 0))
    {
        return false;
    }
    e.kind == ExprKind::Sizeof
        || e.kind == ExprKind::SizeofPack
        || e.downcast::<TypeTraitExpr>()
            .is_some_and(|t| t.keyword == TokenKind::KW_ALIGNOF)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn side_effect_free(expr: Node<'u, Expr>, read: bool, depth: u32) -> bool {
        let e = WithoutParentheses(expr);
        if depth > 64 {
            return false;
        }
        let Some(ty) = e.get().facts.get().and_then(|facts| facts.r#type.get()) else {
            return false;
        };
        if read && ty.cv & (kVolatile | kAtomic) != 0 {
            return false;
        }
        match e.kind {
            ExprKind::Id | ExprKind::Literal | ExprKind::KeywordLiteral => true,
            ExprKind::Member => {
                let member = e.cast::<MemberExpr>();
                Self::side_effect_free(
                    member.get().base.node().must(),
                    member.op == TokenKind::OP_ARROW,
                    depth.wrapping_add(1),
                )
            }
            ExprKind::Subscript => {
                let subscript = e.cast::<SubscriptExpr>();
                let base = WithoutParentheses(subscript.get().base.get().must());
                let array = base
                    .get()
                    .facts
                    .get()
                    .and_then(|facts| facts.r#type.get())
                    .is_some_and(|ty| ty.kind == SK::Array);
                Self::side_effect_free(base, !array, depth.wrapping_add(1))
                    && Self::side_effect_free(
                        subscript.get().index.get().must(),
                        true,
                        depth.wrapping_add(1),
                    )
            }
            _ => false,
        }
    }

    pub fn member_object(&self, expr: Node<'u, MemberExpr>) -> Result<(), EmissionFailure> {
        let base = expr.get().base.node().must();
        if !Self::side_effect_free(base, expr.op == TokenKind::OP_ARROW, 0) {
            crate::compat::cpp_try!(self.discard(base));
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn result_type_function(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<Type, EmissionFailure> {
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if !returned.is_reference()
            && crate::compat::cpp_try!(self.lowering_.indirect_result_function(function))
        {
            return Ok(Type::scalar(TypeKind::Void));
        }
        self.result_type_signature(returned, function.base.r#type.get().must())
    }

    pub fn result_type_signature(
        &self,
        returned: &'u SemanticType,
        function: &'u SemanticType,
    ) -> Result<Type, EmissionFailure> {
        if returned.is_reference() {
            return Ok(self.program_.pointer_type());
        }
        if crate::compat::cpp_try!(self.lowering_.indirect_result_type(returned, function)) {
            return Ok(Type::scalar(TypeKind::Void));
        }
        Ok(crate::compat::cpp_try!(
            self.lowering_.storage_type(returned)
        ))
    }

    pub fn copy_result(
        &self,
        value: &RValue,
        ty: &'u SemanticType,
        destination: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if destination.kind == ValueKind::None && super::complex_lowering_cpp::ObjectValueType(ty) {
            return Ok(());
        }
        if destination.kind == ValueKind::None {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a class result without a destination",
            ))
            .into());
        }
        if ty
            .unqualified_type()
            .class_entity()
            .is_some_and(|entity| entity.empty.get())
        {
            return Ok(());
        }
        self.copy_object(Some(ty), value.value, destination, location)
    }
}

use super::ast_expressions_h::BracedInitList;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::Literal;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{ComparePredicate, Opcode};
use super::program_lowering_h::{EntryVariant, SoftFloat, SoftFloatOf};
use super::symbol_lowering_cpp::SymbolFailure;

use super::expression_facts_h::{
    kDirectCall, kLiteralCallCharacter, kLiteralCallCooked, kLiteralCallRaw, kLiteralCallString,
    kPseudoDestructor, kVirtualCall,
};
use super::function_records_h::BuiltinFunction;
use super::gnu_builtins_h::GnuBuiltin;
use super::lowir_literals_h::float_literal;
use super::number_literal_h::UserIntegerValue;
use crate::compat::long_double::LongDouble;

#[path = "expression_lowering/operators.rs"]
mod operators;
#[path = "expression_lowering/value_categories.rs"]
mod value_categories;
use operators::contraction_product;
#[path = "expression_lowering/member_calls.rs"]
mod member_calls;
